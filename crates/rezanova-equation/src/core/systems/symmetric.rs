// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Symmetric unknowns (W3a task 2, design §5, owner's decision 4). When every row of a system stays the same under any
//! exchange of its unknowns (a transposition and a cycle generate them all, so two checks suffice), each row is
//! rewritten exactly in the elementary symmetric polynomials e₁, …, e_k by the classical algorithm on leading terms.
//! The system in e₁, …, e_k is decided as its own problem; the unknowns are then the roots of
//! T^k − e₁T^(k−1) + … ± e_k, real exactly when all k roots are, and the answer lists their distinct orderings. The
//! polynomial in T is decided as its own one-unknown problem, which gives its real roots case by case; each root's
//! multiplicity is read at a point of its case, where the number of distinct real roots, and so the multiplicities,
//! do not change. The answer is checked by the decomposition's verifier against the original rows.
//!
//! Limits: all the unknowns form the block, at most 4 of them (24 orderings), and every row is symmetric by itself.
//! A set like x > 0, y > 0, symmetric only together, is left to the general route (W3c); so is anything this step
//! cannot carry through.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, rational};
use crate::core::algebraic::root_of::{RealRoot, compare_real, real_roots};
use crate::core::cad::feasible::rational_feasible_point;
use crate::core::decide::decide_equation;
use crate::core::execution::{Ctx, Res};
use crate::core::insertion::InsertionMap;
use crate::core::parameters::cells::ParamCase;
use crate::core::parameters::mpoly::{
    MPoly, add, coefficients_in, constant, constant_value, exps, fraction_of, is_zero, key, multiply, power, subtract,
    times_monomial, to_expression,
};
use crate::core::parameters::solve::case_outcome;
use crate::core::periodic::rectangular::value_expression;
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, as_real_root, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, Op, ProblemInput, Relation, RelationProblem, relation_problem,
};
use crate::core::representation::solution_set::{EquationOutcome, PointValue, RootValue, SolutionSet};

/// The names of e₁, …, e₄ and of T inside this step (never shown: a refusal leaves the problem to other routes).
const E_NAMES: [&str; 4] = ["σ₁", "σ₂", "σ₃", "σ₄"];
const T_NAME: &str = "τ";

fn permuted(p: &MPoly, n: usize, image: impl Fn(usize) -> usize) -> BTreeMap<String, Rational> {
    p.terms
        .iter()
        .map(|(k, c)| {
            let e = exps(k);
            let mut f = e.clone();
            for i in 0..n {
                f[image(i)] = e[i];
            }
            (key(&f), c.clone())
        })
        .collect()
}

/// Whether `p` stays the same under every exchange of its first `n` variables.
fn is_symmetric(p: &MPoly, n: usize) -> bool {
    let same: BTreeMap<String, Rational> = p.terms.iter().map(|(k, c)| (k.clone(), c.clone())).collect();
    let swap = |i: usize| match i {
        0 => 1,
        1 => 0,
        i => i,
    };
    permuted(p, n, swap) == same && permuted(p, n, |i| (i + 1) % n) == same
}

/// e_k over `vars`, whose first `n` are the unknowns.
fn elementary(ctx: &mut Ctx, vars: &[String], n: usize, k: usize) -> Res<MPoly> {
    let one = rational(ctx, BigInt::ONE, BigInt::ONE)?;
    let mut terms = InsertionMap::new();
    for mask in 0u32..(1 << n) {
        if mask.count_ones() as usize == k {
            let e: Vec<i64> = (0..vars.len())
                .map(|i| i64::from(i < n && mask & (1 << i) != 0))
                .collect();
            terms.insert(key(&e), one.clone());
        }
    }
    Ok(MPoly {
        vars: vars.to_vec(),
        terms,
    })
}

/// A symmetric `f` (over the unknowns, then the letters) in e₁, …, e_n (over `vars2`: the e's, then the letters);
/// `None` when a leading exponent is not non-increasing (the row is not symmetric).
fn in_elementary(ctx: &mut Ctx, f: &MPoly, n: usize, es: &[MPoly], vars2: &[String]) -> Res<Option<MPoly>> {
    let mut f = f.clone();
    let zero = rational(ctx, BigInt::ZERO, BigInt::ONE)?;
    let mut g = constant(vars2, zero);
    while !is_zero(&f) {
        ctx.tick(1)?;
        let Some(lead) = f.terms.keys().map(|k| exps(k)[..n].to_vec()).max() else {
            break;
        };
        if lead.windows(2).any(|w| w[0] < w[1]) {
            return Ok(None);
        }
        let mut terms = InsertionMap::new();
        for (k, v) in f.terms.iter() {
            let mut e = exps(k);
            if e[..n] == lead[..] {
                e[..n].fill(0);
                terms.insert(key(&e), v.clone());
            }
        }
        let c = MPoly {
            vars: f.vars.clone(),
            terms,
        };
        let d: Vec<i64> = (0..n)
            .map(|i| lead[i] - lead.get(i + 1).copied().unwrap_or(0))
            .collect();
        let mut product = c.clone();
        for (i, &di) in d.iter().enumerate() {
            if di > 0 {
                let p = power(ctx, &es[i], &BigInt::from(di))?;
                product = multiply(ctx, &product, &p)?;
            }
        }
        f = subtract(ctx, &f, &product)?;
        let mut mono = vec![0; vars2.len()];
        mono[..n].copy_from_slice(&d);
        let c2 = MPoly {
            vars: vars2.to_vec(),
            terms: c.terms,
        };
        let t = times_monomial(ctx, &c2, &mono)?;
        g = add(ctx, &g, &t)?;
    }
    Ok(Some(g))
}

/// The problem decided through its elementary symmetric polynomials, or `None` when it is not a symmetric system this
/// step carries through (the caller then decides it another way).
pub fn decide_by_symmetry(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Option<EquationOutcome>> {
    let n = problem.targets.len();
    if problem.domain != Domain::Real
        || !(2..=4).contains(&n)
        || !problem.formulas.is_empty()
        || problem.conditions.iter().any(|c| c.kind != ConditionKind::InDomain)
    {
        return Ok(None);
    }
    let mut vars = problem.targets.clone();
    vars.extend(problem.parameters.iter().cloned());
    let mut vars2: Vec<String> = E_NAMES[..n].iter().map(|s| s.to_string()).collect();
    vars2.extend(problem.parameters.iter().cloned());
    let mut es = Vec::new();
    for k in 1..=n {
        es.push(elementary(&mut store.ctx, &vars, n, k)?);
    }
    let mut rows = Vec::new();
    for r in &problem.relations {
        let e = store.sub(r.lhs, r.rhs)?;
        let Some(f) = fraction_of(store, e, &vars)? else {
            return Ok(None);
        };
        if r.op != Op::Eq || f.den.terms.keys().any(|k| exps(k).iter().any(|&x| x != 0)) || !is_symmetric(&f.num, n) {
            return Ok(None);
        }
        let Some(g) = in_elementary(&mut store.ctx, &f.num, n, &es, &vars2)? else {
            return Ok(None);
        };
        let lhs = to_expression(store, &g)?;
        let rhs = store.integer(0)?;
        rows.push(Relation { op: Op::Eq, lhs, rhs });
    }
    let reduced = relation_problem(store, ProblemInput::new(Domain::Real, rows, vars2[..n].to_vec()))?;
    let decided = decide_equation(store, &reduced)?;
    let Some(value_cases) = finite_cases(store, decided, &reduced.targets)? else {
        return Ok(None);
    };
    let mut cases = Vec::new();
    for (conditions, points) in value_cases {
        for values in points {
            let Some(more) = root_cases(store, problem, &conditions, &values)? else {
                return Ok(None);
            };
            cases.extend(more);
        }
    }
    let mut outcome = case_outcome(store, problem, &cases)?;
    if let EquationOutcome::Solved { proof, .. } | EquationOutcome::Empty { proof } = &mut outcome {
        proof.by_cad = true;
    }
    Ok(Some(outcome))
}

/// An answer as cases of finitely many points, each value an expression in the letters, in the order of `names`;
/// `None` for anything else.
type ValueCases = Vec<(Vec<Condition>, Vec<Vec<ExprId>>)>;
fn finite_cases(store: &mut ExpressionStore, o: EquationOutcome, names: &[String]) -> Res<Option<ValueCases>> {
    let set = match o {
        EquationOutcome::Solved { set, .. } => set,
        EquationOutcome::Empty { .. } => return Ok(Some(Vec::new())),
        _ => return Ok(None),
    };
    let list = match set {
        SolutionSet::CaseTree(cases) => cases.into_iter().map(|c| (c.conditions, c.set)).collect(),
        set => vec![(Vec::new(), set)],
    };
    let mut out = Vec::new();
    for (conditions, set) in list {
        let SolutionSet::Finite { variables, points } = set else {
            return Ok(None);
        };
        let place: Option<Vec<usize>> = names.iter().map(|t| variables.iter().position(|v| v == t)).collect();
        let Some(place) = place else {
            return Ok(None);
        };
        let mut rows = Vec::new();
        for p in points {
            let mut row = Vec::new();
            for &i in &place {
                row.push(match &p[i] {
                    PointValue::Rational(q) => store.number(q.clone())?,
                    PointValue::Algebraic { root, .. } => store.algebraic(root)?,
                    PointValue::Expression(e) => *e,
                    PointValue::Root(_) => return Ok(None),
                });
            }
            rows.push(row);
        }
        out.push((conditions, rows));
    }
    Ok(Some(out))
}

/// The cases of the unknowns for one value of e₁, …, e_n under `conditions`: the real roots of
/// T^n − e₁T^(n−1) + … ± e_n with their multiplicities, all real or none, in every distinct order.
fn root_cases(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    conditions: &[Condition],
    values: &[ExprId],
) -> Res<Option<Vec<ParamCase>>> {
    let n = problem.targets.len();
    let t = store.symbol(T_NAME)?;
    let mut terms = Vec::new();
    for k in 0..=n {
        // No T⁰: a power with exponent 0 would read as the condition T ≠ 0.
        let mut factors = Vec::new();
        if k > 0 {
            factors.push(store.integer(if k % 2 == 0 { 1 } else { -1 })?);
            factors.push(values[k - 1]);
        }
        if k < n {
            let degree = store.integer((n - k) as i64)?;
            factors.push(store.pow(t, degree)?);
        }
        terms.push(store.mul(&factors)?);
    }
    let p = store.add(&terms)?;
    let zero = store.integer(0)?;
    let mut input = ProblemInput::new(
        Domain::Real,
        vec![Relation {
            op: Op::Eq,
            lhs: p,
            rhs: zero,
        }],
        vec![T_NAME.to_string()],
    );
    input.conditions = conditions.to_vec();
    let one = relation_problem(store, input)?;
    // A polynomial in T of degree 3 or more with two or more letters goes to the decomposition, whose conditions are
    // signs and whose values where roots meet are formulas (W3a task 3); a quadratic keeps its route, whose values are
    // radicals, and so does one letter.
    let decided = if n >= 3 && one.parameters.len() >= 2 {
        crate::core::cad::cases::decide_new_by_cad(store, &one)?
    } else {
        decide_equation(store, &one)?
    };
    let Some(root_list) = finite_roots(decided) else {
        return Ok(None);
    };
    let mut out = Vec::new();
    for (more, mut roots) in root_list {
        let mut all = conditions.to_vec();
        all.extend(more);
        // n root formulas of a polynomial of degree n are its n roots, where two of them meet as well: every order.
        // Fewer: their multiplicities, read at a point of the case.
        let counts = if roots.len() == n {
            vec![1; n]
        } else {
            // Which numbered root is the multiple one can change within a case (Vieta's system with a double root:
            // the smaller in one part, the larger in another), and one point cannot tell: `pattern_holds` takes a
            // multiple root only as a formula, which is that root everywhere in the case.
            let sample = match rational_feasible_point(store, &all)? {
                None => return Ok(None),
                Some(None) => continue,
                Some(Some(sample)) => sample,
            };
            let mut env = BTreeMap::new();
            for (name, v) in &sample {
                env.insert(name.clone(), value_expression(store, v)?);
            }
            let counts = match multiplicities(store, p, &roots, &env)? {
                Some(counts) => counts,
                // Irrational coordinates at the point: formulas' multiplicities by exact derivative values.
                None => match by_derivatives(store, values, n, &roots, &env)? {
                    Some(counts) => counts,
                    None => return Ok(None),
                },
            };
            // Where every root is real, one numbered root among formulas is e₁ less the others, over its count: the
            // mean e₁/n for a root of full multiplicity, a − 2d beside a double root d. `pattern_holds` then proves it.
            if counts.iter().sum::<usize>() == n {
                let numbered: Vec<usize> = (0..roots.len())
                    .filter(|&i| matches!(roots[i], PointValue::Root(_)))
                    .collect();
                if let [i] = numbered[..] {
                    let mut rest = vec![values[0]];
                    for (j, (r, &m)) in roots.iter().zip(&counts).enumerate() {
                        if let (true, Some(r)) = (j != i, formula(store, r)?) {
                            let times = store.integer(-(m as i64))?;
                            rest.push(store.mul(&[times, r])?);
                        }
                    }
                    let sum = store.add(&rest)?;
                    let count = store.integer(counts[i] as i64)?;
                    roots[i] = PointValue::Expression(store.div(sum, count)?);
                }
            }
            // What one point says must hold on the whole case, which may be merged from cells of other patterns.
            if !pattern_holds(store, p, values, n, &roots, &counts, &all, &one.parameters)? {
                return Ok(None);
            }
            counts
        };
        let points = if counts.iter().sum::<usize>() == n {
            let mut multiset = Vec::new();
            for (r, &m) in roots.iter().zip(&counts) {
                multiset.extend(std::iter::repeat_n(r.clone(), m));
            }
            orderings(&multiset)
                .into_iter()
                .map(|order| {
                    order
                        .into_iter()
                        .zip(&problem.targets)
                        .map(|(v, x)| in_unknown(store, v, x))
                        .collect::<Res<Vec<_>>>()
                })
                .collect::<Res<Vec<_>>>()?
        } else {
            Vec::new()
        };
        out.push(ParamCase {
            conditions: all,
            set: SolutionSet::Finite {
                variables: problem.targets.clone(),
                points,
            },
        });
    }
    Ok(Some(out))
}

/// The roots of T's answer, case by case; `None` for a set that is not finitely many roots.
fn finite_roots(o: EquationOutcome) -> Option<Vec<(Vec<Condition>, Vec<PointValue>)>> {
    let set = match o {
        EquationOutcome::Solved { set, .. } => set,
        EquationOutcome::Empty { .. } => return Some(vec![(Vec::new(), Vec::new())]),
        _ => return None,
    };
    let list = match set {
        SolutionSet::CaseTree(cases) => cases.into_iter().map(|c| (c.conditions, c.set)).collect(),
        set => vec![(Vec::new(), set)],
    };
    let mut out = Vec::new();
    for (conditions, set) in list {
        let SolutionSet::Finite { points, .. } = set else {
            return None;
        };
        out.push((conditions, points.into_iter().map(|p| p[0].clone()).collect()));
    }
    Some(out)
}

/// Rational coefficients in T of `e` with the letters at `env`; `None` when they are not rational there.
pub(crate) fn coefficients_at(
    store: &mut ExpressionStore,
    e: ExprId,
    variable: &str,
    env: &BTreeMap<String, ExprId>,
) -> Res<Option<Vec<Rational>>> {
    let at = store.substitute(e, env)?;
    let Some(f) = fraction_of(store, at, &[variable.to_string()])? else {
        return Ok(None);
    };
    let mut out = Vec::new();
    for c in coefficients_in(&f.num, 0) {
        out.push(constant_value(&mut store.ctx, &c)?);
    }
    Ok(Some(out))
}

/// Each root's multiplicity in `p` at the point `env` of its case; `None` when a root cannot be placed there.
fn multiplicities(
    store: &mut ExpressionStore,
    p: ExprId,
    roots: &[PointValue],
    env: &BTreeMap<String, ExprId>,
) -> Res<Option<Vec<usize>>> {
    let Some(coefficients) = coefficients_at(store, p, T_NAME, env)? else {
        return Ok(None);
    };
    let known = real_roots(&mut store.ctx, &coefficients)?;
    let mut out = Vec::new();
    let mut seen = Vec::new();
    for r in roots {
        let Some(at) = real_at(store, r, env)? else {
            return Ok(None);
        };
        let mut found = None;
        for (i, (k, m)) in known.iter().enumerate() {
            if compare_real(&mut store.ctx, k, &at)? == std::cmp::Ordering::Equal {
                found = Some((i, *m as usize));
            }
        }
        // Two formulas meeting at the point: the point lies where the case changes, and says nothing of the rest.
        let Some((i, m)) = found.filter(|(i, _)| !seen.contains(i)) else {
            return Ok(None);
        };
        seen.push(i);
        out.push(m);
    }
    Ok(Some(out))
}

/// A root of T's answer as an exact real number at the point `env`.
pub(crate) fn real_at(
    store: &mut ExpressionStore,
    r: &PointValue,
    env: &BTreeMap<String, ExprId>,
) -> Res<Option<RealRoot>> {
    let e = match r {
        PointValue::Root(v) => {
            let Some(coefficients) = coefficients_at(store, v.poly, &v.variable, env)? else {
                return Ok(None);
            };
            let list = real_roots(&mut store.ctx, &coefficients)?;
            return Ok(list.get(v.index.wrapping_sub(1)).map(|(x, _)| x.clone()));
        }
        PointValue::Rational(q) => store.number(q.clone())?,
        PointValue::Algebraic { root, .. } => store.algebraic(root)?,
        PointValue::Expression(e) => *e,
    };
    let at = store.substitute(e, env)?;
    Ok(match evaluate_exact(store, at, EvaluationDomain::Real)? {
        Evaluation::Exact(v) => Some(as_real_root(&mut store.ctx, &v)?),
        _ => None,
    })
}

/// A root of T as the value of the unknown `x`: a numbered root's polynomial is renamed to `x`.
fn in_unknown(store: &mut ExpressionStore, v: PointValue, x: &str) -> Res<PointValue> {
    Ok(match v {
        PointValue::Root(r) => {
            let symbol = store.symbol(x)?;
            let poly = store.substitute(r.poly, &BTreeMap::from([(r.variable.clone(), symbol)]))?;
            PointValue::Root(Box::new(RootValue {
                poly,
                variable: x.to_string(),
                index: r.index,
                lo: r.lo,
                hi: r.hi,
            }))
        }
        other => other,
    })
}

/// The distinct orderings of a multiset (at most 4! of them).
fn orderings(items: &[PointValue]) -> Vec<Vec<PointValue>> {
    fn go(rest: &mut Vec<(PointValue, usize)>, left: usize, now: &mut Vec<PointValue>, out: &mut Vec<Vec<PointValue>>) {
        if left == 0 {
            out.push(now.clone());
            return;
        }
        for i in 0..rest.len() {
            if rest[i].1 > 0 {
                rest[i].1 -= 1;
                now.push(rest[i].0.clone());
                go(rest, left - 1, now, out);
                now.pop();
                rest[i].1 += 1;
            }
        }
    }
    let mut groups: Vec<(PointValue, usize)> = Vec::new();
    for v in items {
        match groups.iter_mut().find(|(w, _)| format!("{w:?}") == format!("{v:?}")) {
            Some(g) => g.1 += 1,
            None => groups.push((v.clone(), 1)),
        }
    }
    let mut out = Vec::new();
    go(&mut groups, items.len(), &mut Vec::new(), &mut out);
    out
}

/// Each root formula's multiplicity in T^n − e₁T^(n−1) + … ± e_n at the point `env`: the number of derivatives that
/// vanish there, decided by exact evaluation (algebraic coordinates included); `None` when a root is not a formula or
/// a value is not exact.
fn by_derivatives(
    store: &mut ExpressionStore,
    values: &[ExprId],
    n: usize,
    roots: &[PointValue],
    env: &BTreeMap<String, ExprId>,
) -> Res<Option<Vec<usize>>> {
    let mut out = Vec::new();
    for r in roots {
        let Some(r) = formula(store, r)? else {
            return Ok(None);
        };
        let mut m = 0;
        while m < n {
            let sum = derivative_at(store, values, n, r, m)?;
            let at = store.substitute(sum, env)?;
            let zero = match evaluate_exact(store, at, EvaluationDomain::Real)? {
                Evaluation::Exact(v) => {
                    as_real_root(&mut store.ctx, &v)?.poly.len() == 2
                        && as_real_root(&mut store.ctx, &v)?.poly[0].is_zero()
                }
                _ => return Ok(None),
            };
            if !zero {
                break;
            }
            m += 1;
        }
        out.push(m);
    }
    Ok(Some(out))
}

/// A root of T's answer as an expression in the letters; `None` for a numbered root.
fn formula(store: &mut ExpressionStore, r: &PointValue) -> Res<Option<ExprId>> {
    Ok(Some(match r {
        PointValue::Rational(q) => store.number(q.clone())?,
        PointValue::Algebraic { root, .. } => store.algebraic(root)?,
        PointValue::Expression(e) => *e,
        PointValue::Root(_) => return Ok(None),
    }))
}

/// The m-th derivative of T^n − e₁T^(n−1) + … ± e_n at T = r: Σ_k (±e_k)·(n−k)!/(n−k−m)!·r^(n−k−m), e₀ = 1.
fn derivative_at(store: &mut ExpressionStore, values: &[ExprId], n: usize, r: ExprId, m: usize) -> Res<ExprId> {
    let mut terms = Vec::new();
    for k in 0..=n {
        let power = n - k;
        if power < m {
            continue;
        }
        let falling: i64 = ((power - m + 1)..=power).map(|i| i as i64).product();
        let mut factors = vec![store.integer(if k % 2 == 0 { falling } else { -falling })?];
        if k > 0 {
            factors.push(values[k - 1]);
        }
        if power > m {
            let degree = store.integer((power - m) as i64)?;
            factors.push(store.pow(r, degree)?);
        }
        terms.push(store.mul(&factors)?);
    }
    store.add(&terms)
}

/// Whether the multiplicities `counts` of `roots`, read at one point, hold on the whole case `conditions` (Gemini's
/// review of the progress handoff, bug 1; `review-evaluation.md`; `literature/multiplicity-patterns.md`): a case merged
/// from cells can hold a cell where a complex pair meets a real root, or two real roots meet, so its pattern changes.
/// - Counts adding up to more than n: two formulas met at the point, and each took the full count; nothing is read.
/// - Counts adding up to n (every root real): the written roots, each defined on the case, multiply out to p there,
///   Π (T − r)^m = p coefficient by coefficient (Vieta). Then they are p's roots with their counts at every point of
///   the case, where two formulas meet as well. A numbered root cannot be multiplied out (`literature/task3-review.md`:
///   where formulas meet inside a case, derivative tests alone pass a wrong pattern of degree 4).
/// - Counts adding up to less (no solution): the roots are never all real on the case. With k distinct real roots,
///   they are all real exactly where the principal subresultant coefficients psc₀ … psc_{n−k−1} of p and p′ all
///   vanish, so one of them nonzero on the case suffices; numbered roots are allowed.
///
/// Anything not shown refuses.
#[allow(clippy::too_many_arguments)]
fn pattern_holds(
    store: &mut ExpressionStore,
    p: ExprId,
    values: &[ExprId],
    n: usize,
    roots: &[PointValue],
    counts: &[usize],
    conditions: &[Condition],
    letters: &[String],
) -> Res<bool> {
    use crate::core::parameters::surd::Under;
    if roots.is_empty() {
        return Ok(true);
    }
    let total: usize = counts.iter().sum();
    if total > n {
        return Ok(false);
    }
    let case = Under::new(conditions, Domain::Real, letters);
    if total < n {
        for psc in principal_coefficients(store, p, letters, n - roots.len())? {
            if case.nonzero(store, psc)? {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    // Π (T − r)^m, lowest power first.
    let mut product = vec![store.integer(1)?];
    for (r, &m) in roots.iter().zip(counts) {
        let Some(r) = formula(store, r)? else {
            return Ok(false);
        };
        if case.defined(store, r)? != Some(true) {
            return Ok(false);
        }
        let minus = store.neg(r)?;
        for _ in 0..m {
            let mut next = Vec::with_capacity(product.len() + 1);
            for i in 0..=product.len() {
                let mut terms = Vec::new();
                if i > 0 {
                    terms.push(product[i - 1]);
                }
                if i < product.len() {
                    terms.push(store.mul(&[minus, product[i]])?);
                }
                next.push(store.add(&terms)?);
            }
            product = next;
        }
    }
    // The coefficient of T^(n−k) is (−1)^k e_k.
    for k in 1..=n {
        let sign = store.integer(if k % 2 == 0 { 1 } else { -1 })?;
        let e = store.mul(&[sign, values[k - 1]])?;
        let difference = store.sub(product[n - k], e)?;
        if !case.zero(store, difference)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// For j below `below`, the leading coefficient L_j of the member of degree j in the subresultant chain of p and
/// ∂p/∂T, a polynomial in the letters; fewer where a member is missing. L_j is the principal subresultant coefficient
/// psc_j except after a gap in the degrees, where L_j^δ = ± psc_j · psc_d^(δ−1) (the structure theorem of
/// subresultants: Basu, Pollack and Roy, ch. 8; Brown 1978): so L_j ≠ 0 still shows psc_j ≠ 0, which is all
/// `pattern_holds` asks.
fn principal_coefficients(
    store: &mut ExpressionStore,
    p: ExprId,
    letters: &[String],
    below: usize,
) -> Res<Vec<ExprId>> {
    use crate::core::algebra::recursive::{degree, derivative, lc, subresultant_prs};
    use crate::core::cad::recursive::from_mpoly;
    let mut vars = letters.to_vec();
    vars.push(T_NAME.to_string());
    let n = vars.len();
    let Some(f) = fraction_of(store, p, &vars)? else {
        return Ok(Vec::new());
    };
    let levels: Vec<usize> = (1..=n).collect();
    let fr = from_mpoly(&mut store.ctx, &f.num, &levels, n)?;
    let dfr = derivative(&mut store.ctx, &fr, n)?;
    if degree(&dfr) < 1 {
        return Ok(Vec::new());
    }
    let prs = subresultant_prs(&mut store.ctx, &fr, &dfr, n)?;
    let mut out = Vec::new();
    for j in 0..below {
        if let Some(member) = prs.iter().skip(2).find(|m| degree(m) == j as isize) {
            out.push(crate::core::cad::recursive::to_expression(
                store,
                &lc(member),
                n - 1,
                letters,
            )?);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::test_support::{read, store};

    /// T³ − aT² + bT − c and its discriminant a²b² − 4b³ − 4a³c + 18abc − 27c².
    fn cubic(s: &mut ExpressionStore) -> (ExprId, Vec<ExprId>, ExprId) {
        let values: Vec<ExprId> = ["a", "b", "c"].iter().map(|v| read(s, &format!("\"{v}\""))).collect();
        let p = read(
            s,
            r#"["Add",["Power","τ",3],["Multiply",-1,"a",["Power","τ",2]],["Multiply","b","τ"],["Multiply",-1,"c"]]"#,
        );
        let d = read(
            s,
            r#"["Add",["Multiply",["Power","a",2],["Power","b",2]],["Multiply",-4,["Power","b",3]],["Multiply",-4,["Power","a",3],"c"],["Multiply",18,"a","b","c"],["Multiply",-27,["Power","c",2]]]"#,
        );
        (p, values, d)
    }

    fn letters() -> Vec<String> {
        vec!["a".into(), "b".into(), "c".into()]
    }

    /// One simple real root holds on a case only where no two roots meet in it: a case that may hold a triple point
    /// (no conditions) refuses; one where the discriminant is negative passes.
    #[test]
    fn a_simple_root_holds_only_where_no_roots_meet() {
        let mut s = store();
        let (p, values, d) = cubic(&mut s);
        let a = values[0];
        let roots = [PointValue::Expression(a)];
        assert!(!pattern_holds(&mut s, p, &values, 3, &roots, &[1], &[], &letters()).unwrap());
        let minus = s.neg(d).unwrap();
        let negative = [Condition::unary(ConditionKind::Positive, minus)];
        assert!(pattern_holds(&mut s, p, &values, 3, &roots, &[1], &negative, &letters()).unwrap());
    }

    /// A triple root a/3 holds where b = a²/3 and c = a³/27, and nowhere it is not shown.
    #[test]
    fn a_triple_root_holds_only_on_its_curve() {
        let mut s = store();
        let (p, values, _) = cubic(&mut s);
        let third = read(&mut s, r#"["Multiply",["Rational",1,3],"a"]"#);
        let roots = [PointValue::Expression(third)];
        assert!(!pattern_holds(&mut s, p, &values, 3, &roots, &[3], &[], &letters()).unwrap());
        let zero = s.integer(0).unwrap();
        let b = read(&mut s, r#"["Add","b",["Multiply",["Rational",-1,3],["Power","a",2]]]"#);
        let c = read(&mut s, r#"["Add","c",["Multiply",["Rational",-1,27],["Power","a",3]]]"#);
        let on_curve = [
            Condition::binary(ConditionKind::Equal, b, zero),
            Condition::binary(ConditionKind::Equal, c, zero),
        ];
        assert!(pattern_holds(&mut s, p, &values, 3, &roots, &[3], &on_curve, &letters()).unwrap());
        // A count above 1 for a numbered root is never shown.
        let root = PointValue::Root(Box::new(RootValue {
            poly: p,
            variable: T_NAME.into(),
            index: 1,
            lo: None,
            hi: None,
        }));
        assert!(!pattern_holds(&mut s, p, &values, 3, &[root], &[3], &on_curve, &letters()).unwrap());
    }

    /// Two formulas equal at the point each take the full count there, so the counts add up to more than n: the
    /// pattern is not read, and the case refuses (review of `multiplicity-patterns.md`, gap 1). (T − a)⁴ with the root
    /// a listed twice would otherwise read as no solution, where x = y = z = t = a.
    #[test]
    fn counts_above_the_degree_refuse() {
        let mut s = store();
        let values: Vec<ExprId> = [
            r#"["Multiply",4,"a"]"#,
            r#"["Multiply",6,["Power","a",2]]"#,
            r#"["Multiply",4,["Power","a",3]]"#,
            r#"["Power","a",4]"#,
        ]
        .iter()
        .map(|v| read(&mut s, v))
        .collect();
        let p = read(
            &mut s,
            r#"["Add",["Power","τ",4],["Multiply",-4,"a",["Power","τ",3]],["Multiply",6,["Power","a",2],["Power","τ",2]],["Multiply",-4,["Power","a",3],"τ"],["Power","a",4]]"#,
        );
        let a = read(&mut s, r#""a""#);
        let twice = [PointValue::Expression(a), PointValue::Expression(a)];
        let letters = vec!["a".to_string()];
        assert!(!pattern_holds(&mut s, p, &values, 4, &twice, &[4, 4], &[], &letters).unwrap());
        assert!(pattern_holds(&mut s, p, &values, 4, &twice[..1], &[4], &[], &letters).unwrap());
    }

    /// Two double roots u and u + w of p = (T − u)²((T − u − w)² + 1 − w²) hold where w = 1, but not on a case that
    /// also holds w = 0, where the second factor has no real root and the formulas meet: there every derivative test
    /// passes, and only the product of the written roots, (T − u)²(T − u − w)² ≠ p, shows it (gap 2).
    #[test]
    fn two_double_roots_hold_only_where_they_multiply_out_to_p() {
        let mut s = store();
        let values: Vec<ExprId> = [
            r#"["Add",["Multiply",4,"u"],["Multiply",2,"w"]]"#,
            r#"["Add",["Multiply",6,["Power","u",2]],["Multiply",6,"u","w"],1]"#,
            r#"["Add",["Multiply",4,["Power","u",3]],["Multiply",6,["Power","u",2],"w"],["Multiply",2,"u"]]"#,
            r#"["Add",["Power","u",4],["Multiply",2,["Power","u",3],"w"],["Power","u",2]]"#,
        ]
        .iter()
        .map(|v| read(&mut s, v))
        .collect();
        let t = read(&mut s, r#""τ""#);
        let four = s.integer(4).unwrap();
        let mut terms = vec![s.pow(t, four).unwrap()];
        for k in 1..=4 {
            let sign = s.integer(if k % 2 == 0 { 1 } else { -1 }).unwrap();
            let degree = s.integer(4 - k as i64).unwrap();
            let power = s.pow(t, degree).unwrap();
            terms.push(s.mul(&[sign, values[k - 1], power]).unwrap());
        }
        let p = s.add(&terms).unwrap();
        let u = read(&mut s, r#""u""#);
        let shifted = read(&mut s, r#"["Add","u","w"]"#);
        let roots = [PointValue::Expression(u), PointValue::Expression(shifted)];
        let letters = vec!["u".to_string(), "w".to_string()];
        let zero = s.integer(0).unwrap();
        let both = read(&mut s, r#"["Multiply","w",["Add","w",-1]]"#);
        let either = [Condition::binary(ConditionKind::Equal, both, zero)];
        assert!(!pattern_holds(&mut s, p, &values, 4, &roots, &[2, 2], &either, &letters).unwrap());
        let one = read(&mut s, r#"["Add","w",-1]"#);
        let at_one = [Condition::binary(ConditionKind::Equal, one, zero)];
        assert!(pattern_holds(&mut s, p, &values, 4, &roots, &[2, 2], &at_one, &letters).unwrap());
    }
}
