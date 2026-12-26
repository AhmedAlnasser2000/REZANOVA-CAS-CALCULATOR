// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Decide a conjunction of polynomial atoms P op 0 in one variable, over ℝ or ℂ (port of `decision/univariate.ts`).
//! Every relation and condition of a problem becomes one atom; the answer is the exact set of values satisfying all of
//! them.

use std::collections::BTreeSet;

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::ZZ;
use crate::core::algebra::factor::factor_q;
use crate::core::algebra::integer::{iexact, igcd, imul};
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::polynomial_division::{divides, rational_to_primitive};
use crate::core::algebra::rational::Rational;
use crate::core::algebraic::root_of::{RootOf, sign_at_real};
use crate::core::execution::{Code, Ctx, EqError, Res, demand};
use crate::core::insertion::InsertionMap;
use crate::core::representation::evaluate::{EvaluationDomain, ExactValue, normalize_value};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{ConditionKind, Op, RelationProblem};
use crate::core::representation::solution_set::{Endpoint, Interval, PointValue, SolutionSet, value_key};

use super::algebraic_coefficients::{norm_polynomial, sign_at, vanishes_at};
use super::number_field_zeros::{number_field_zeros, several_generator_zeros};
use super::radical_forms::attach_form;
use super::rational_form::{
    ExactPoly, LeafPoly, POLYNOMIAL_DECISION, Recognition, Refusal, exact_polynomial, multiply_forms, rational_form,
};
use super::real_set::{Piece, assemble, pieces, sorted_distinct};

/// An atom: P op 0, or false.
#[derive(Clone, Debug)]
pub enum Atom {
    /// A polynomial atom.
    Poly {
        /// The polynomial.
        poly: LeafPoly,
        /// The operator.
        op: Op,
    },
    /// Holds nowhere.
    False(String),
}

/// The decision of a leaf.
#[derive(Clone, Debug)]
pub enum LeafDecision {
    /// The exact set.
    Set(SolutionSet),
    /// No solution.
    Empty,
    /// Not this slice's.
    Refused {
        /// Why.
        refusal: Refusal,
        /// Outside every slice (rather than not implemented yet).
        unsupported: bool,
    },
}

/// A refusal while building atoms (TypeScript throws `Refused`).
#[derive(Clone, Debug)]
pub struct RefusedAtom {
    refusal: Refusal,
    unsupported: bool,
}

/// Atoms, or the refusal that stopped building them.
pub type Atoms<T> = Res<Result<T, RefusedAtom>>;

/// The atom for e op 0, from the exact rational form n/d of e (d ≠ 0 holds under the problem's conditions).
fn atom_of(store: &mut ExpressionStore, e: ExprId, op: Op, variable: &str, domain: EvaluationDomain) -> Atoms<Atom> {
    let form = match rational_form(store, e, variable)? {
        Recognition::Form(f) => f,
        Recognition::UndefinedEverywhere(reason) => return Ok(Ok(Atom::False(reason))),
        Recognition::Refused(refusal) => {
            return Ok(Err(RefusedAtom {
                refusal,
                unsupported: false,
            }));
        }
    };
    if domain == EvaluationDomain::Complex && !op.is_equality() {
        return Ok(Err(RefusedAtom {
            refusal: Refusal::new(POLYNOMIAL_DECISION, "order conditions over ℂ"),
            unsupported: true,
        }));
    }
    match exact_polynomial(store, &form.den, domain)? {
        ExactPoly::Undefined(detail) => return Ok(Ok(Atom::False(detail))),
        ExactPoly::Refused(refusal) => {
            return Ok(Err(RefusedAtom {
                refusal,
                unsupported: false,
            }));
        }
        ExactPoly::Ok(p) if p.is_zero() => return Ok(Ok(Atom::False("a denominator that is identically zero".into()))),
        ExactPoly::Ok(_) => {}
    }
    let target = if op.is_equality() {
        form.num.clone()
    } else {
        multiply_forms(store, &form.num, &form.den)?
    };
    Ok(match exact_polynomial(store, &target, domain)? {
        ExactPoly::Undefined(detail) => Ok(Atom::False(detail)),
        ExactPoly::Refused(refusal) => Err(RefusedAtom {
            refusal,
            unsupported: false,
        }),
        ExactPoly::Ok(poly) => Ok(Atom::Poly { poly, op }),
    })
}

fn condition_operator(kind: ConditionKind) -> Op {
    match kind {
        ConditionKind::Nonzero | ConditionKind::NotEqual => Op::Ne,
        ConditionKind::Positive => Op::Gt,
        ConditionKind::Nonnegative => Op::Ge,
        ConditionKind::Equal => Op::Eq,
        ConditionKind::InDomain => unreachable!("in-domain conditions are skipped"),
    }
}

/// The problem's relations and conditions as atoms.
pub fn problem_atoms(store: &mut ExpressionStore, problem: &RelationProblem) -> Atoms<Vec<Atom>> {
    let x = problem.targets[0].clone();
    let domain = problem.domain;
    let mut atoms = Vec::new();
    for r in &problem.relations {
        let e = store.sub(r.lhs, r.rhs)?;
        match atom_of(store, e, r.op, &x, domain)? {
            Ok(a) => atoms.push(a),
            Err(refused) => return Ok(Err(refused)),
        }
    }
    for c in &problem.conditions {
        if c.kind == ConditionKind::InDomain {
            continue; // its denominators are recorded as nonzero conditions
        }
        let e = match c.other {
            Some(o) => store.sub(c.expr, o)?,
            None => c.expr,
        };
        match atom_of(store, e, condition_operator(c.kind), &x, domain)? {
            Ok(a) => atoms.push(a),
            Err(refused) => return Ok(Err(refused)),
        }
    }
    Ok(Ok(atoms))
}

// ---- zeros and values ----

/// Distinct zeros of a nonzero polynomial in the domain (exact values).
pub fn zeros_of(store: &mut ExpressionStore, p: &LeafPoly, domain: EvaluationDomain) -> Res<Vec<ExactValue>> {
    #[cfg(feature = "profile")]
    {
        let LeafPoly::Algebraic(c) = p else {
            return zeros_of_inner(store, p, domain);
        };
        let start = store.ctx.usage().0;
        crate::core::profile::algebraic_begin(c);
        let out = zeros_of_inner(store, p, domain);
        let zeros = out.as_ref().map_or(0, Vec::len);
        crate::core::profile::algebraic_end(zeros, store.ctx.usage().0 - start);
        out
    }
    #[cfg(not(feature = "profile"))]
    zeros_of_inner(store, p, domain)
}

fn zeros_of_inner(store: &mut ExpressionStore, p: &LeafPoly, domain: EvaluationDomain) -> Res<Vec<ExactValue>> {
    demand(!p.is_zero(), Code::InvalidInput, "zeros of the zero polynomial")?;
    // One algebraic coefficient value (a specialized parameter): exact splitting in ℚ(γ)[y], no Liouville bound.
    if let LeafPoly::Algebraic(c) = p
        && let Some(split) = number_field_zeros(store, c, domain)?
    {
        return Ok(split);
    }
    // Several algebraic coefficients (W2b): one field through a primitive element, split exactly.
    if let LeafPoly::Algebraic(c) = p
        && let Some(split) = several_generator_zeros(store, c, domain)?
    {
        return Ok(split);
    }
    #[cfg(feature = "profile")]
    let w = store.ctx.usage().0;
    let rational = match p {
        LeafPoly::Rational(c) => c.clone(),
        LeafPoly::Algebraic(c) => {
            #[cfg(feature = "profile")]
            crate::core::profile::algebraic_path("tensor");
            norm_polynomial(store, c)?
        }
    };
    #[cfg(feature = "profile")]
    crate::core::profile::algebraic_phase("norm", store.ctx.usage().0 - w);
    if poly::degree(&rational) <= 0 {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    #[cfg(feature = "profile")]
    let w = store.ctx.usage().0;
    let factors = factor_q(&mut store.ctx, &rational)?.factors;
    #[cfg(feature = "profile")]
    crate::core::profile::algebraic_phase("factor", store.ctx.usage().0 - w);
    for (factor, _) in factors {
        #[cfg(feature = "profile")]
        let w = store.ctx.usage().0;
        let roots = store.roots.roots(&mut store.ctx, &factor)?;
        #[cfg(feature = "profile")]
        crate::core::profile::algebraic_phase("roots", store.ctx.usage().0 - w);
        for root in roots {
            if domain == EvaluationDomain::Real && !matches!(root, RootOf::Real(_)) {
                continue;
            }
            let v = normalize_value(root);
            if let LeafPoly::Algebraic(c) = p {
                #[cfg(feature = "profile")]
                let w = store.ctx.usage().0;
                let vanishes = vanishes_at(&mut store.ctx, c, &v)?;
                #[cfg(feature = "profile")]
                {
                    crate::core::profile::algebraic_phase("assign", store.ctx.usage().0 - w);
                    crate::core::profile::algebraic_roots(1, 1);
                }
                if !vanishes {
                    continue;
                }
            }
            out.push(v);
        }
    }
    Ok(out)
}

fn rational_sign(n: &BigInt) -> i8 {
    n.signum() as i8
}

/// Sign of P(p/q), q > 0, for P over ℚ, by a homogeneous integer Horner scheme.
fn sign_at_rational(ctx: &mut Ctx, c: &[Rational], x: &Rational) -> Res<i8> {
    let mut big_l = BigInt::ONE;
    for k in c {
        if !k.den.is_one() {
            let g = igcd(ctx, &big_l, &k.den)?;
            let e = iexact(ctx, &big_l, &g)?;
            big_l = imul(ctx, &e, &k.den)?;
        }
    }
    let at = |ctx: &mut Ctx, i: usize| -> Res<BigInt> {
        if c[i].den.is_one() {
            imul(ctx, &c[i].num, &big_l)
        } else {
            let e = iexact(ctx, &big_l, &c[i].den)?;
            imul(ctx, &c[i].num, &e)
        }
    };
    let mut acc = at(ctx, c.len() - 1)?;
    let mut q_power = BigInt::ONE;
    for i in (0..c.len() - 1).rev() {
        q_power = imul(ctx, &q_power, &x.den)?;
        let a = imul(ctx, &acc, &x.num)?;
        let b = at(ctx, i)?;
        let b = imul(ctx, &b, &q_power)?;
        acc = &a + &b;
    }
    Ok(rational_sign(&acc))
}

/// Sign of P at a real value (exact).
pub fn sign_of(store: &mut ExpressionStore, p: &LeafPoly, v: &ExactValue) -> Res<i8> {
    let ctx = &mut store.ctx;
    if p.is_zero() {
        return Ok(0);
    }
    match (p, v) {
        (LeafPoly::Algebraic(c), _) => sign_at(ctx, c, v),
        (LeafPoly::Rational(c), ExactValue::Rational(x)) => sign_at_rational(ctx, c, x),
        (LeafPoly::Rational(c), ExactValue::Algebraic(RootOf::Real(r))) => Ok(sign_at_real(ctx, c, r)? as i8),
        (LeafPoly::Rational(_), ExactValue::Algebraic(RootOf::Complex(_))) => Err(EqError {
            code: Code::InvalidInput,
            reason: "sign at a non-real value",
        }),
    }
}

/// Whether P(v) = 0 (exact, any domain).
pub fn vanishes(store: &mut ExpressionStore, p: &LeafPoly, v: &ExactValue) -> Res<bool> {
    let ctx = &mut store.ctx;
    if p.is_zero() {
        return Ok(true);
    }
    match (p, v) {
        (LeafPoly::Algebraic(c), _) => vanishes_at(ctx, c, v),
        (LeafPoly::Rational(c), ExactValue::Rational(x)) => Ok(sign_at_rational(ctx, c, x)? == 0),
        (LeafPoly::Rational(c), ExactValue::Algebraic(root)) => {
            let (_, primitive) = rational_to_primitive(ctx, c)?;
            divides::<ZZ>(ctx, root.poly(), &primitive)
        }
    }
}

fn holds(op: Op, sign: i8) -> bool {
    match op {
        Op::Eq => sign == 0,
        Op::Ne => sign != 0,
        Op::Lt => sign < 0,
        Op::Le => sign <= 0,
        Op::Gt => sign > 0,
        Op::Ge => sign >= 0,
    }
}

/// Whether every atom holds at the value (exact).
pub fn satisfies_all(
    store: &mut ExpressionStore,
    atoms: &[Atom],
    v: &ExactValue,
    domain: EvaluationDomain,
) -> Res<bool> {
    for a in atoms {
        let Atom::Poly { poly, op } = a else { return Ok(false) };
        let sign = if domain == EvaluationDomain::Real {
            sign_of(store, poly, v)?
        } else if vanishes(store, poly, v)? {
            0
        } else {
            1
        };
        if !holds(*op, sign) {
            return Ok(false);
        }
    }
    Ok(true)
}

// ---- decisions ----

fn polys(atoms: &[Atom]) -> Vec<(LeafPoly, Op)> {
    atoms
        .iter()
        .map(|a| match a {
            Atom::Poly { poly, op } => (poly.clone(), *op),
            Atom::False(_) => unreachable!("false atoms are decided before"),
        })
        .collect()
}

fn decide_real(store: &mut ExpressionStore, atoms: &[Atom], variable: &str) -> Res<LeafDecision> {
    let polys = polys(atoms);
    // Each atom's zeros, by canonical identity: there its sign is 0 by construction, not re-proven.
    let key = |store: &mut ExpressionStore, v: &ExactValue| -> Res<String> {
        Ok(match v {
            ExactValue::Rational(r) => format!("q{}/{}", r.num, r.den),
            ExactValue::Algebraic(root) => store.roots.canonical(&mut store.ctx, root)?.key,
        })
    };
    let mut zero_lists = Vec::with_capacity(polys.len());
    for (p, _) in &polys {
        zero_lists.push(if p.is_zero() {
            Vec::new()
        } else {
            zeros_of(store, p, EvaluationDomain::Real)?
        });
    }
    let mut own: Vec<BTreeSet<String>> = Vec::with_capacity(zero_lists.len());
    for list in &zero_lists {
        let mut set = BTreeSet::new();
        for v in list {
            set.insert(key(store, v)?);
        }
        own.push(set);
    }
    let all: Vec<ExactValue> = zero_lists.into_iter().flatten().collect();
    let critical = sorted_distinct(store, &all)?;
    let parts = pieces(store, &critical)?;
    let mut truth = Vec::with_capacity(parts.len());
    for piece in &parts {
        store.ctx.tick(1)?;
        let (v, k) = match piece {
            Piece::Open(sample) => (ExactValue::Rational(sample.clone()), None),
            Piece::Point(value) => (value.clone(), Some(key(store, value)?)),
        };
        let mut all_hold = true;
        for (i, (p, op)) in polys.iter().enumerate() {
            let sign = match &k {
                Some(k) if own[i].contains(k) => 0,
                _ => sign_of(store, p, &v)?,
            };
            if !holds(*op, sign) {
                all_hold = false;
                break;
            }
        }
        truth.push(all_hold);
    }
    let intervals = assemble(&critical, &truth);
    if intervals.is_empty() {
        return Ok(LeafDecision::Empty);
    }
    let variables = vec![variable.to_string()];
    if intervals.iter().all(|(_, single)| *single) {
        let points = intervals
            .into_iter()
            .map(|(i, _)| match i.lo {
                Endpoint::Value(v) => vec![v],
                Endpoint::Infinity(_) => unreachable!("a point interval has finite ends"),
            })
            .collect();
        return Ok(LeafDecision::Set(SolutionSet::Finite { variables, points }));
    }
    Ok(LeafDecision::Set(SolutionSet::Intervals {
        variables,
        intervals: intervals.into_iter().map(|(i, _)| i).collect(),
    }))
}

fn decide_complex(store: &mut ExpressionStore, atoms: &[Atom], variable: &str) -> Res<LeafDecision> {
    let polys = polys(atoms);
    let variables = vec![variable.to_string()];
    let equations: Vec<usize> = (0..polys.len())
        .filter(|i| polys[*i].1 == Op::Eq && !polys[*i].0.is_zero())
        .collect();
    if !equations.is_empty() {
        let mut pivot = equations[0];
        for &b in &equations[1..] {
            if polys[b].0.coefficient_count() < polys[pivot].0.coefficient_count() {
                pivot = b;
            }
        }
        // The pivot's own zeros satisfy it by construction: only the other atoms are checked.
        let others: Vec<Atom> = atoms
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != pivot)
            .map(|(_, a)| a.clone())
            .collect();
        let mut points = Vec::new();
        for v in zeros_of(store, &polys[pivot].0, EvaluationDomain::Complex)? {
            if satisfies_all(store, &others, &v, EvaluationDomain::Complex)? {
                points.push(vec![PointValue::from(v)]);
            }
        }
        return Ok(if points.is_empty() {
            LeafDecision::Empty
        } else {
            LeafDecision::Set(SolutionSet::Finite { variables, points })
        });
    }
    if polys.iter().any(|(p, op)| *op == Op::Ne && p.is_zero()) {
        return Ok(LeafDecision::Empty);
    }
    let mut except: InsertionMap<String, ExactValue> = InsertionMap::new();
    for (p, op) in &polys {
        if *op == Op::Ne {
            for v in zeros_of(store, p, EvaluationDomain::Complex)? {
                let k = value_key(store, &PointValue::from(v.clone()))?;
                except.insert(k, v);
            }
        }
    }
    let except = except
        .into_entries()
        .into_iter()
        .map(|(_, v)| vec![PointValue::from(v)])
        .collect();
    Ok(LeafDecision::Set(SolutionSet::Cofinite { variables, except }))
}

fn with_forms(store: &mut ExpressionStore, set: SolutionSet) -> Res<SolutionSet> {
    map_values(store, set, &mut |s, v| attach_form(s, v))
}

/// A transform of every value of a set.
type MapValue<'a> = dyn FnMut(&mut ExpressionStore, &PointValue) -> Res<PointValue> + 'a;

/// Points, intervals or a periodic set with `f` applied to each value; any other set as it is.
pub(crate) fn map_values(store: &mut ExpressionStore, set: SolutionSet, f: &mut MapValue) -> Res<SolutionSet> {
    let mut points_of = |store: &mut ExpressionStore, points: Vec<Vec<PointValue>>| -> Res<Vec<Vec<PointValue>>> {
        let mut out = Vec::with_capacity(points.len());
        for p in points {
            out.push(p.iter().map(|v| f(store, v)).collect::<Res<Vec<_>>>()?);
        }
        Ok(out)
    };
    Ok(match set {
        SolutionSet::Finite { variables, points } => SolutionSet::Finite {
            variables,
            points: points_of(store, points)?,
        },
        SolutionSet::Cofinite { variables, except } => SolutionSet::Cofinite {
            variables,
            except: points_of(store, except)?,
        },
        SolutionSet::Intervals {
            variables,
            mut intervals,
        } => {
            for i in &mut intervals {
                map_ends(store, i, f)?;
            }
            SolutionSet::Intervals { variables, intervals }
        }
        SolutionSet::PeriodicSet(mut p) => {
            p.period = f(store, &p.period)?;
            map_ends(store, &mut p.range, f)?;
            for i in &mut p.components {
                map_ends(store, i, f)?;
            }
            SolutionSet::PeriodicSet(p)
        }
        other => other,
    })
}

fn map_ends(store: &mut ExpressionStore, i: &mut Interval, f: &mut MapValue) -> Res<()> {
    for end in [&mut i.lo, &mut i.hi] {
        if let Endpoint::Value(v) = end {
            *v = f(store, v)?;
        }
    }
    Ok(())
}

/// Decide a leaf problem in one target (relations and conditions as atoms).
pub fn decide_leaf(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<LeafDecision> {
    demand(problem.targets.len() == 1, Code::InvalidInput, "one target expected")?;
    let atoms = match problem_atoms(store, problem)? {
        Ok(atoms) => atoms,
        Err(RefusedAtom { refusal, unsupported }) => return Ok(LeafDecision::Refused { refusal, unsupported }),
    };
    if atoms.iter().any(|a| matches!(a, Atom::False(_))) {
        return Ok(LeafDecision::Empty);
    }
    let x = problem.targets[0].clone();
    let result = if problem.domain == EvaluationDomain::Real {
        decide_real(store, &atoms, &x)?
    } else {
        decide_complex(store, &atoms, &x)?
    };
    Ok(match result {
        LeafDecision::Set(set) => LeafDecision::Set(with_forms(store, set)?),
        other => other,
    })
}
