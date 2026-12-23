// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Nonlinear polynomial systems without parameters (port of `core/systems/polynomial.ts`, W0C-1 PORT4).
//!
//! - The reduced grevlex Gröbner basis {1}: no solution (over ℂ, hence ℝ).
//! - A finite normal set: the solutions are exact points (`zero_dim.rs`). The ≠ atoms g are enforced exactly by fresh
//!   unknowns u with u·g − 1 = 0 (Rabinowitsch), so a point with g = 0 is not a solution at all.
//! - Otherwise, a lex basis (targets in their order, later ones last) splits the targets into free trailing ones U (no
//!   basis element lies in ℚ[U]) and dependent ones. The last dependent d is solved by the parameters gate with U as
//!   parameters; each earlier dependent must have exactly one basis element, with leading monomial the dependent
//!   itself (v + r(later) = 0), so v = −r. The cases become parametric sets in U (d free where the gate says every d
//!   works), constrained by the case conditions.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{r_negate, rational};
use crate::core::decision::rational_form::owners;
use crate::core::execution::{Ctx, Res};
use crate::core::parameters::cells::ParamCase;
use crate::core::parameters::mpoly::{MPoly, exps};
use crate::core::parameters::solve::decide_parametric_problem;
use crate::core::parameters::specialize::ParamAtom;
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{
    Condition, ConditionKind, Op, ProblemInput, Relation, RelationProblem, relation_problem,
};
use crate::core::representation::solution_set::{
    Endpoint, EquationOutcome, PointValue, SolutionSet, finite_set, value_expression,
};
use crate::core::representation::transform::RurClaim;
use crate::core::systems::cover::certified_basis;
use crate::core::systems::groebner::{Order, Poly, Term, groebner};
use crate::core::systems::odd_root::has_open_odd_root;
use crate::core::systems::positive::{SplitClaim, decompose_system};
use crate::core::systems::signature::Step;
use crate::core::systems::zero_dim::{quotient, zero_dimensional_points};

/// A system's cases, or why there are none.
#[derive(Clone, Debug)]
pub enum SystemResult {
    /// The cases.
    Cases(Vec<ParamCase>),
    /// The refusal's reason.
    Refused(String),
}

fn cmp(order: Order, a: &[u64], b: &[u64]) -> Ordering {
    if order == Order::Grevlex {
        let (da, db): (u64, u64) = (a.iter().sum(), b.iter().sum());
        if da != db {
            return da.cmp(&db);
        }
        for i in (0..a.len()).rev() {
            if a[i] != b[i] {
                return b[i].cmp(&a[i]);
            }
        }
        return Ordering::Equal;
    }
    for i in 0..a.len() {
        if a[i] != b[i] {
            return a[i].cmp(&b[i]);
        }
    }
    Ordering::Equal
}

/// An MPoly over [targets…] as a Poly in `width` variables (extra ones zero), with an optional exponent shift
/// (`toPoly`).
pub fn to_poly(a: &MPoly, n: usize, width: usize, order: Order, shift: Option<(usize, u64)>) -> Poly {
    let mut terms: Vec<Term> = a
        .terms
        .iter()
        .map(|(k, c)| {
            let mut e: Vec<u64> = exps(k)[..n].iter().map(|v| *v as u64).collect();
            e.resize(width, 0);
            if let Some((i, d)) = shift {
                e[i] += d;
            }
            Term { e, c: c.clone() }
        })
        .collect();
    terms.sort_by(|x, y| cmp(order, &y.e, &x.e));
    terms
}

/// Σ c·x^e as an expression over `names` (`polyExpression`).
pub fn poly_expression(store: &mut ExpressionStore, p: &[Term], names: &[String]) -> Res<ExprId> {
    let mut parts = vec![store.integer(BigInt::ZERO)?];
    for t in p {
        let mut factors = vec![store.number(t.c.clone())?];
        for (i, d) in t.e.iter().enumerate() {
            if *d != 0 {
                let x = store.symbol(&names[i])?;
                let k = store.integer(*d)?;
                factors.push(store.pow(x, k)?);
            }
        }
        parts.push(store.mul(&factors)?);
    }
    store.add(&parts)
}

/// The equations, the Rabinowitsch-extended system (u_k·g_k − 1 for each ≠ atom) and its width (`systemPolys`).
pub fn system_polys(
    store: &mut ExpressionStore,
    n: usize,
    atoms: &[ParamAtom],
    order: Order,
) -> Res<(Vec<Poly>, Vec<Poly>, usize)> {
    let eqs: Vec<&ParamAtom> = atoms.iter().filter(|a| a.op == Op::Eq).collect();
    let nes: Vec<&ParamAtom> = atoms.iter().filter(|a| a.op == Op::Ne).collect();
    let width = n + nes.len();
    let plain: Vec<Poly> = eqs
        .iter()
        .map(|a| to_poly(&a.poly, n, n, order, None))
        .filter(|p| !p.is_empty())
        .collect();
    let mut extended: Vec<Poly> = eqs
        .iter()
        .map(|a| to_poly(&a.poly, n, width, order, None))
        .filter(|p| !p.is_empty())
        .collect();
    for (k, a) in nes.iter().enumerate() {
        let mut p = to_poly(&a.poly, n, width, order, Some((n + k, 1)));
        let one = rational(&mut store.ctx, BigInt::ONE, BigInt::ONE)?;
        p.push(Term {
            e: vec![0; width],
            c: r_negate(&mut store.ctx, &one)?,
        });
        p.sort_by(|x, y| cmp(order, &y.e, &x.e));
        extended.push(p);
    }
    Ok((plain, extended, width))
}

fn is_one(g: &[Poly]) -> bool {
    g.len() == 1 && g[0].len() == 1 && g[0][0].e.iter().all(|v| *v == 0)
}

/// True for the basis {1} (the unit ideal).
pub fn is_unit(g: &[Poly]) -> bool {
    is_one(g)
}

/// What a decided system leaves the verifier (in memory only).
#[derive(Clone, Debug, Default)]
pub struct SystemClaims {
    /// W2e step 2 (decision 79): the zero-dimensional route's proven representation, when it took the modular route.
    pub rur: Option<RurClaim>,
    /// W2e step 3 (decisions 85, 86): the recipe that certified the basis of the system the verifier checks (the
    /// equations with the exclusions' extra unknowns).
    pub recipe: Option<Vec<Step>>,
    /// W2e step 4 (decisions 88, 95): a decomposed answer's split claim.
    pub split: Option<SplitClaim>,
}

/// W2e step 3 (decision 86): the reduced grevlex basis, certified from a signature run modulo a prime when one
/// certifies (with its recipe), else by Buchberger's algorithm. Both give the same basis.
fn basis(ctx: &mut Ctx, inputs: &[Poly], width: usize) -> Res<(Vec<Poly>, Option<Vec<Step>>)> {
    if let Some((b, steps)) = certified_basis(ctx, inputs, width)? {
        return Ok((b, Some(steps)));
    }
    Ok((groebner(ctx, Order::Grevlex, inputs)?, None))
}

/// The reduced grevlex basis, certified where a prime certifies, else by Buchberger's algorithm (W2e step 4).
pub fn basis_or_buchberger(ctx: &mut Ctx, inputs: &[Poly], width: usize) -> Res<Vec<Poly>> {
    Ok(basis(ctx, inputs, width)?.0)
}

/// A system of polynomial equations without parameters (`decidePolynomialSystem`).
/// W2d profile section (feature `profile` only): the work of `decide_polynomial_system`.
pub fn decide_polynomial_system(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    atoms: &[ParamAtom],
) -> Res<(SystemResult, SystemClaims)> {
    #[cfg(feature = "profile")]
    crate::core::profile::open();
    let start = store.ctx.usage().0;
    let r = decide_polynomial_system_profiled(store, problem, atoms);
    #[cfg(feature = "profile")]
    crate::core::profile::close("systems_decide", store.ctx.usage().0 - start);
    let _ = start;
    r
}

fn decide_polynomial_system_profiled(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    atoms: &[ParamAtom],
) -> Res<(SystemResult, SystemClaims)> {
    let n = problem.targets.len();
    let targets = &problem.targets;
    let (plain, extended, width) = system_polys(store, n, atoms, Order::Grevlex)?;
    let none = finite_set(targets, Vec::new())?;
    let (g, plain_recipe) = basis(&mut store.ctx, &plain, n)?;
    if is_one(&g) {
        let recipe = if width == n { plain_recipe } else { None };
        return Ok((
            SystemResult::Cases(vec![ParamCase {
                conditions: Vec::new(),
                set: none,
            }]),
            SystemClaims {
                rur: None,
                recipe,
                split: None,
            },
        ));
    }
    if quotient(&mut store.ctx, Order::Grevlex, &g, n)?.is_some() {
        let (h, recipe) = if width == n {
            (g, plain_recipe)
        } else {
            basis(&mut store.ctx, &extended, width)?
        };
        if is_one(&h) {
            return Ok((
                SystemResult::Cases(vec![ParamCase {
                    conditions: Vec::new(),
                    set: none,
                }]),
                SystemClaims {
                    rur: None,
                    recipe,
                    split: None,
                },
            ));
        }
        let Some(q) = quotient(&mut store.ctx, Order::Grevlex, &h, width)? else {
            return Ok((
                SystemResult::Refused(format!(
                    "{}: an exclusion made a finite system infinite",
                    owners::SYSTEMS
                )),
                SystemClaims::default(),
            ));
        };
        let inputs = if width == n { &plain } else { &extended };
        let r = zero_dimensional_points(store, &q, inputs, problem.domain, n)?;
        return Ok((
            SystemResult::Cases(vec![ParamCase {
                conditions: Vec::new(),
                set: finite_set(targets, r.points)?,
            }]),
            SystemClaims {
                rur: r.claim,
                recipe,
                split: None,
            },
        ));
    }
    let today = triangular(store, problem, atoms)?;
    if !matches!(today, SystemResult::Refused(_)) {
        return Ok((today, SystemClaims::default()));
    }
    // W2e step 4 (spec §8.10): where today's route refuses, the decomposition into pieces.
    let (nes, exclusions) = exclusions_of(store, targets, atoms)?;
    let (r, split) = decompose_system(store, targets, problem.domain, &plain, &nes, &exclusions)?;
    Ok((
        r,
        SystemClaims {
            split,
            ..SystemClaims::default()
        },
    ))
}

/// The ≠ atoms as polynomials in target indices and as conditions over the target names (W2e step 4).
pub fn exclusions_of(
    store: &mut ExpressionStore,
    targets: &[String],
    atoms: &[ParamAtom],
) -> Res<(Vec<Poly>, Vec<Condition>)> {
    let n = targets.len();
    let mut nes = Vec::new();
    let mut exclusions = Vec::new();
    for a in atoms.iter().filter(|a| a.op == Op::Ne) {
        let p = to_poly(&a.poly, n, n, Order::Lex, None);
        exclusions.push(Condition::unary(
            ConditionKind::Nonzero,
            poly_expression(store, &p, targets)?,
        ));
        nes.push(p);
    }
    Ok((nes, exclusions))
}

/// Why a dependent unknown cannot be written: its value is a root without a closed form.
const OPEN_ROOT: &str = "a dependent target given by a root of degree ≥ 3";

fn refuse(detail: &str) -> SystemResult {
    SystemResult::Refused(format!("{}: {detail} (follow-up ledger)", owners::SYSTEMS))
}

fn whole_line(s: &SolutionSet) -> bool {
    matches!(s, SolutionSet::Intervals { intervals, .. }
        if intervals.len() == 1
            && matches!(intervals[0].lo, Endpoint::Infinity(_))
            && matches!(intervals[0].hi, Endpoint::Infinity(_)))
}

struct Triangular<'a> {
    targets: &'a [String],
    d: usize,
    u: Vec<String>,
    linear_of: BTreeMap<usize, Poly>,
    rest: Vec<Condition>,
    pieces: Vec<SolutionSet>,
}

impl Triangular<'_> {
    fn build(
        &mut self,
        store: &mut ExpressionStore,
        conds: &[Condition],
        d_value: Option<ExprId>,
        extra: &[Condition],
    ) -> Res<()> {
        let mut values = Vec::with_capacity(self.targets.len());
        for t in self.targets {
            values.push(store.symbol(t)?);
        }
        if let Some(v) = d_value {
            values[self.d] = v;
        }
        for v in (0..self.d).rev() {
            let p = self.linear_of[&v].clone();
            let env: BTreeMap<String, ExprId> = self.targets.iter().cloned().zip(values.iter().copied()).collect();
            let r = poly_expression(store, &p[1..], self.targets)?;
            let s = store.substitute(r, &env)?;
            values[v] = store.neg(s)?;
        }
        let env: BTreeMap<String, ExprId> = self.targets.iter().cloned().zip(values.iter().copied()).collect();
        let mut constraints: Vec<Condition> = conds.to_vec();
        constraints.extend(extra.iter().copied());
        for c in &self.rest {
            let mut c = *c;
            c.expr = store.substitute(c.expr, &env)?;
            constraints.push(c);
        }
        let free_parameters = if d_value.is_none() {
            let mut f = vec![self.targets[self.d].clone()];
            f.extend(self.u.iter().cloned());
            f
        } else {
            self.u.clone()
        };
        self.pieces.push(SolutionSet::Parametric {
            variables: self.targets.to_vec(),
            values,
            free_parameters,
            constraints,
        });
        Ok(())
    }
}

fn triangular(store: &mut ExpressionStore, problem: &RelationProblem, atoms: &[ParamAtom]) -> Res<SystemResult> {
    let n = problem.targets.len();
    let targets = &problem.targets;
    let eqs: Vec<Poly> = atoms
        .iter()
        .filter(|a| a.op == Op::Eq)
        .map(|a| to_poly(&a.poly, n, n, Order::Lex, None))
        .filter(|p| !p.is_empty())
        .collect();
    let g = groebner(&mut store.ctx, Order::Lex, &eqs)?;
    let lowest = |p: &Poly| -> usize {
        p.iter()
            .map(|t| t.e.iter().position(|v| *v > 0).unwrap_or(n))
            .fold(n, usize::min)
    };
    // U = targets j..n−1 with j minimal such that no basis element lies in ℚ[U].
    let mut j = 0;
    while j < n && g.iter().any(|p| lowest(p) >= j) {
        j += 1;
    }
    if j == 0 || j == n {
        return Ok(refuse("a positive-dimensional system without free targets"));
    }
    let u: Vec<String> = targets[j..].to_vec();
    let d = j - 1;
    let hard: Vec<&Poly> = g.iter().filter(|p| lowest(p) == d).collect();
    let mut linear_of: BTreeMap<usize, Poly> = BTreeMap::new();
    for p in g.iter().filter(|q| lowest(q) < d) {
        let v = lowest(p);
        let lt = &p[0].e;
        if linear_of.contains_key(&v)
            || !lt
                .iter()
                .enumerate()
                .all(|(i, x)| if i == v { *x == 1 } else { *x == 0 })
        {
            return Ok(refuse("a positive-dimensional system that is not triangular"));
        }
        linear_of.insert(v, p.clone());
    }
    if (0..d).any(|v| !linear_of.contains_key(&v)) {
        return Ok(refuse("a positive-dimensional system that is not triangular"));
    }
    // The last dependent with the free targets as parameters.
    let mut conditions = Vec::new();
    for a in atoms.iter().filter(|a| a.op == Op::Ne) {
        let p = to_poly(&a.poly, n, n, Order::Lex, None);
        conditions.push(Condition::unary(
            ConditionKind::Nonzero,
            poly_expression(store, &p, targets)?,
        ));
    }
    let mut own_index = Vec::new();
    for (i, c) in conditions.iter().enumerate() {
        if store
            .free_symbols(&[c.expr])?
            .iter()
            .all(|s| *s == targets[d] || u.contains(s))
        {
            own_index.push(i);
        }
    }
    let own: Vec<Condition> = own_index.iter().map(|&i| conditions[i]).collect();
    let mut relations = Vec::with_capacity(hard.len());
    for p in &hard {
        let lhs = poly_expression(store, p, targets)?;
        let rhs = store.integer(BigInt::ZERO)?;
        relations.push(Relation { op: Op::Eq, lhs, rhs });
    }
    let mut input = ProblemInput::new(problem.domain, relations, vec![targets[d].clone()]);
    input.conditions = own;
    let sub = relation_problem(store, input)?;
    // EQUATION-CHECK1 part 1: refused before the work where the refusal below is certain.
    if let [p] = hard.as_slice()
        && has_open_odd_root(&mut store.ctx, p, d, n)?
    {
        return Ok(refuse(OPEN_ROOT));
    }
    let outcome = if hard.is_empty() {
        None
    } else {
        Some(decide_parametric_problem(store, &sub)?)
    };
    let cases: Vec<ParamCase> = match &outcome {
        None => vec![ParamCase {
            conditions: Vec::new(),
            set: SolutionSet::Intervals {
                variables: vec![targets[d].clone()],
                intervals: Vec::new(),
            },
        }],
        Some(EquationOutcome::Empty { .. }) => Vec::new(),
        Some(EquationOutcome::Solved {
            set: SolutionSet::CaseTree(cases),
            ..
        }) => cases.clone(),
        Some(EquationOutcome::Solved { set, .. }) => vec![ParamCase {
            conditions: Vec::new(),
            set: set.clone(),
        }],
        Some(EquationOutcome::Undecided(r))
        | Some(EquationOutcome::IncompleteImplementation(r))
        | Some(EquationOutcome::Unsupported(r)) => return Ok(SystemResult::Refused(r.clone())),
        Some(EquationOutcome::Resource(_)) => {
            return Ok(SystemResult::Refused(format!("{}: a resource stop", owners::SYSTEMS)));
        }
    };
    let rest: Vec<Condition> = conditions
        .iter()
        .enumerate()
        .filter(|(i, _)| !own_index.contains(i))
        .map(|(_, c)| *c)
        .collect();
    let mut t = Triangular {
        targets,
        d,
        u,
        linear_of,
        rest,
        pieces: Vec::new(),
    };
    for c in &cases {
        let s = &c.set;
        let cofinite = matches!(s, SolutionSet::Cofinite { .. });
        if outcome.is_none() || whole_line(s) || cofinite {
            if let SolutionSet::Cofinite { except, .. } = s
                && d > 0
                && !except.is_empty()
            {
                return Ok(refuse("a free dependent target with exclusions and further dependents"));
            }
            let mut extra = Vec::new();
            if let SolutionSet::Cofinite { except, .. } = s {
                for p in except {
                    let x = store.symbol(&targets[d])?;
                    let v = value_expression(store, &p[0])?;
                    extra.push(Condition::binary(ConditionKind::NotEqual, x, v));
                }
            }
            t.build(store, &c.conditions, None, &extra)?;
            continue;
        }
        let SolutionSet::Finite { points, .. } = s else {
            return Ok(refuse(&format!("a {} set for a dependent target", s.kind())));
        };
        for p in points {
            if matches!(p[0], PointValue::Root(_)) {
                return Ok(refuse(OPEN_ROOT));
            }
            let v = value_expression(store, &p[0])?;
            t.build(store, &c.conditions, Some(v), &[])?;
        }
    }
    if t.pieces.is_empty() {
        return Ok(SystemResult::Cases(vec![ParamCase {
            conditions: Vec::new(),
            set: finite_set(targets, Vec::new())?,
        }]));
    }
    let set = if t.pieces.len() == 1 {
        t.pieces.remove(0)
    } else {
        SolutionSet::Union(t.pieces)
    };
    Ok(SystemResult::Cases(vec![ParamCase {
        conditions: Vec::new(),
        set,
    }]))
}
