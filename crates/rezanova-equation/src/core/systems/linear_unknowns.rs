// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Linear unknowns first (W3a task 2, design §5, handoff A1). A polynomial row g·x + h = 0 whose coefficient g of an
//! unknown x holds no unknown gives two branches: where g ≠ 0, x = −h/g goes into the other rows and the system loses
//! an unknown; where g = 0 the row is h = 0 and x stays. Unknowns whose coefficient is a number come first (one branch),
//! then those whose coefficient holds only letters (lowest degree, then fewest terms). A value of degree 2 or more in
//! the other unknowns would raise their rows' degree, so it is left to the decomposition. Each branch is decided as its
//! own problem; the value of x is put back into its answer, and the cases join into one answer for the whole problem,
//! which the decomposition's verifier checks against the original rows. Anything this step cannot carry through
//! (a set kind it does not extend) leaves the problem to the decomposition whole: never a partial answer.

use std::collections::BTreeMap;

use crate::core::cad::feasible::feasible_point;
use crate::core::decide::decide_equation;
use crate::core::execution::Res;
use crate::core::parameters::cells::ParamCase;
use crate::core::parameters::mpoly::{MPoly, coefficients_in, degree_in, fraction_of, to_expression};
use crate::core::parameters::prover::{Implied, implies};
use crate::core::parameters::solve::case_outcome;
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, Op, Relation, RelationProblem, with_changes,
};
use crate::core::representation::solution_set::{Endpoint, EquationOutcome, PointValue, RegionCell, SolutionSet};

/// The order of choice: numeric coefficient first, then degree and terms of a letter coefficient, then the later unknown.
type Rank = (u8, i64, usize, std::cmp::Reverse<usize>);

/// A row g·x + h = 0 chosen for x = −h/g.
struct Choice {
    row: usize,
    target: usize,
    g: MPoly,
    h: MPoly,
}

fn is_constant(p: &MPoly) -> bool {
    p.terms.keys().all(|k| k.split(',').all(|e| e == "0"))
}

/// Total degree in the first `n` variables (the unknowns).
fn degree_in_unknowns(p: &MPoly, n: usize) -> i64 {
    p.terms
        .keys()
        .map(|k| k.split(',').take(n).map(|e| e.parse::<i64>().unwrap_or(0)).sum())
        .max()
        .unwrap_or(0)
}

/// The row and unknown to remove first, by the design's order; `None` when no row qualifies.
fn choose(store: &mut ExpressionStore, problem: &RelationProblem, vars: &[String]) -> Res<Option<Choice>> {
    let n = problem.targets.len();
    let mut polys = Vec::new();
    for r in &problem.relations {
        let e = store.sub(r.lhs, r.rhs)?;
        // Only polynomial rows: a denominator would carry a condition of its own that dropping the row loses.
        polys.push(match fraction_of(store, e, vars)? {
            Some(f) if r.op == Op::Eq && is_constant(&f.den) => Some(f.num),
            _ => None,
        });
    }
    // In a branch g = 0, a row with the same coefficient g would make a branch g ≠ 0 with no points.
    let equalities = problem.conditions.iter().any(|k| k.kind == ConditionKind::Equal);
    let mut best: Option<(Rank, Choice)> = None;
    for (row, poly) in polys.iter().enumerate() {
        let Some(poly) = poly else { continue };
        for target in 0..n {
            if degree_in(poly, target) != 1 {
                continue;
            }
            let cs = coefficients_in(poly, target);
            let (h, g) = (cs[0].clone(), cs[1].clone());
            if degree_in_unknowns(&g, n) != 0 {
                continue;
            }
            // x elsewhere and a value of degree ≥ 2 in the other unknowns: the rows' degree would rise.
            let elsewhere = polys
                .iter()
                .enumerate()
                .any(|(j, p)| j != row && p.as_ref().is_none_or(|p| degree_in(p, target) > 0));
            if elsewhere && degree_in_unknowns(&h, n) > 1 {
                continue;
            }
            // Among equals the later unknown, so that it can stand last in nested cells (written in the order of the
            // problem's unknowns).
            let later = std::cmp::Reverse(target);
            let rank = if is_constant(&g) {
                (0, 0, 0, later)
            } else {
                (1, degree_in_unknowns(&g, vars.len()), g.terms.len(), later)
            };
            if equalities && !is_constant(&g) && best.as_ref().is_none_or(|(b, _)| rank < *b) {
                let expression = to_expression(store, &g)?;
                let zero = store.integer(0)?;
                let vanishes = Condition::binary(ConditionKind::Equal, expression, zero);
                if matches!(
                    implies(store, &problem.conditions, &vanishes, problem.domain)?,
                    Implied::Yes
                ) {
                    continue;
                }
            }
            if best.as_ref().is_none_or(|(b, _)| rank < *b) {
                best = Some((rank, Choice { row, target, g, h }));
            }
        }
    }
    Ok(best.map(|(_, c)| c))
}

/// The problem decided with linear unknowns first, or `None` when no row qualifies or a branch cannot be carried
/// through (the caller then decides the problem whole).
pub fn decide_by_linear_unknowns(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
) -> Res<Option<EquationOutcome>> {
    if problem.domain != Domain::Real || !problem.formulas.is_empty() {
        return Ok(None);
    }
    let mut vars = problem.targets.clone();
    vars.extend(problem.parameters.iter().cloned());
    // Where no row is linear in an unknown, the hidden linear equations join the rows (decision 13).
    let original = problem;
    let augmented;
    let (problem, c) = match choose(store, problem, &vars)? {
        Some(c) => (problem, c),
        None => {
            let Some(with) = with_hidden_linear(store, problem, &vars)? else {
                return Ok(None);
            };
            augmented = with;
            let Some(c) = choose(store, &augmented, &vars)? else {
                return Ok(None);
            };
            (&augmented, c)
        }
    };
    let x = problem.targets[c.target].clone();
    let g = to_expression(store, &c.g)?;
    let h = to_expression(store, &c.h)?;
    let zero = store.integer(0)?;
    let minus_h = store.neg(h)?;
    let value = store.div(minus_h, g)?;
    let numeric = is_constant(&c.g);
    let env = BTreeMap::from([(x.clone(), value)]);
    // Where g ≠ 0: x = −h/g in the other rows and conditions.
    let mut relations = Vec::new();
    for (i, r) in problem.relations.iter().enumerate() {
        if i != c.row {
            let lhs = store.substitute(r.lhs, &env)?;
            let rhs = store.substitute(r.rhs, &env)?;
            relations.push(Relation { op: r.op, lhs, rhs });
        }
    }
    let mut conditions = Vec::new();
    for k in &problem.conditions {
        let expr = store.substitute(k.expr, &env)?;
        let other = match k.other {
            Some(o) => Some(store.substitute(o, &env)?),
            None => None,
        };
        conditions.push(Condition {
            kind: k.kind,
            expr,
            other,
        });
    }
    let nonzero = Condition::unary(ConditionKind::Nonzero, g);
    if !numeric {
        conditions.push(nonzero);
    }
    let targets: Vec<String> = problem.targets.iter().filter(|t| **t != x).cloned().collect();
    let reduced = with_changes(store, problem, |input| {
        input.relations = relations;
        input.conditions = conditions;
        input.targets = targets;
    })?;
    let mut cases = Vec::new();
    let Some(part) = answer_set(decide_equation(store, &reduced)?, &reduced.targets) else {
        return Ok(None);
    };
    let Some(part) = with_value(store, &part, &x, value, &problem.targets)? else {
        return Ok(None);
    };
    let guard = if numeric { Vec::new() } else { vec![nonzero] };
    push_cases(store, &mut cases, &guard, part)?;
    // Where g = 0: the row is h = 0 and x stays.
    if !numeric {
        let row = Relation {
            op: Op::Eq,
            lhs: h,
            rhs: zero,
        };
        let at_zero = Condition::binary(ConditionKind::Equal, g, zero);
        let other = with_changes(store, problem, |input| {
            input.relations[c.row] = row;
            input.conditions.push(at_zero);
        })?;
        let Some(part) = answer_set(decide_equation(store, &other)?, &problem.targets) else {
            return Ok(None);
        };
        push_cases(store, &mut cases, &[at_zero], part)?;
    }
    // Cases whose conditions cannot hold together (the branch's own condition against a case of the part) go.
    let mut kept = Vec::new();
    for case in cases {
        if case.conditions.is_empty() || !matches!(feasible_point(store, &case.conditions)?, Some(None)) {
            kept.push(case);
        }
    }
    let mut outcome = case_outcome(store, original, &kept)?;
    if let EquationOutcome::Solved { proof, .. } | EquationOutcome::Empty { proof } = &mut outcome {
        proof.by_cad = true;
    }
    Ok(Some(outcome))
}

/// The work the certified basis of the hidden linear equations may take; past it the problem goes on without them.
const HIDDEN_CAP: u64 = 200_000_000;

/// The rows with the hidden linear equations beside them (decision 13): the elements of the certified reduced Gröbner
/// basis of the polynomial equations, in a block order with the unknowns before the letters, that are linear in an
/// unknown whose coefficient holds letters only. Each lies in the ideal of the rows, so it holds wherever they do and
/// the solutions stay the same; the block order keeps the letters out of the leading terms, so an element linear in an
/// unknown is found where a degree order would hide it. `None` when there is none, or past [`HIDDEN_CAP`].
fn with_hidden_linear(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    vars: &[String],
) -> Res<Option<RelationProblem>> {
    use crate::core::systems::cover::certified_basis_in;
    use crate::core::systems::groebner::Order;
    use crate::core::systems::monomial::TermOrder;
    use crate::core::systems::polynomial::{poly_expression, to_poly};
    let n = problem.targets.len();
    let width = vars.len();
    if width == n {
        return Ok(None);
    }
    let mut inputs = Vec::new();
    for r in &problem.relations {
        if r.op != Op::Eq {
            continue;
        }
        let e = store.sub(r.lhs, r.rhs)?;
        // A row with a denominator is left out: the basis of the others still holds at every solution.
        if let Some(f) = fraction_of(store, e, vars)?
            && is_constant(&f.den)
        {
            inputs.push(to_poly(&f.num, width, width, Order::Grevlex, None));
        }
    }
    if inputs.len() < 2 {
        return Ok(None);
    }
    let rows_only = inputs.len();
    // The problem's own equations in the letters go in too: in a branch g = 0, g·x + h is then no longer a basis
    // element, and the branch does not find the same equation again (`literature/hidden-linear-block.md`).
    for k in &problem.conditions {
        if k.kind != ConditionKind::Equal {
            continue;
        }
        let e = match k.other {
            Some(o) => store.sub(k.expr, o)?,
            None => k.expr,
        };
        if let Some(f) = fraction_of(store, e, vars)?
            && is_constant(&f.den)
        {
            inputs.push(to_poly(&f.num, width, width, Order::Grevlex, None));
        }
    }
    let found = store.capped(HIDDEN_CAP, |s| {
        certified_basis_in(&mut s.ctx, &inputs, width, TermOrder::Block(n))
    })?;
    let Some(Some((basis, _))) = found else {
        return Ok(None);
    };
    let mut rows = Vec::new();
    for element in &basis {
        let e = poly_expression(store, element, vars)?;
        let Some(f) = fraction_of(store, e, vars)? else {
            continue;
        };
        // Linear in an unknown with a coefficient of letters only, which the problem's conditions do not make zero.
        let mut linear = false;
        for t in 0..n {
            if degree_in(&f.num, t) != 1 {
                continue;
            }
            let g = coefficients_in(&f.num, t)[1].clone();
            if degree_in_unknowns(&g, n) != 0 {
                continue;
            }
            let g = to_expression(store, &g)?;
            let zero = store.integer(0)?;
            let vanishes = Condition::binary(ConditionKind::Equal, g, zero);
            let known = matches!(
                implies(store, &problem.conditions, &vanishes, problem.domain)?,
                Implied::Yes
            );
            linear = linear || !known;
        }
        let known = inputs[..rows_only].iter().any(|i| i == element);
        if linear && !known {
            let zero = store.integer(0)?;
            rows.push(Relation {
                op: Op::Eq,
                lhs: e,
                rhs: zero,
            });
        }
    }
    if rows.is_empty() {
        return Ok(None);
    }
    Ok(Some(with_changes(store, problem, |input| {
        input.relations.extend(rows)
    })?))
}

/// An answer's set (∅ for an empty one); `None` for a refusal or a stop, which the whole problem then meets itself.
fn answer_set(o: EquationOutcome, targets: &[String]) -> Option<SolutionSet> {
    match o {
        EquationOutcome::Solved { set, .. } => Some(set),
        EquationOutcome::Empty { .. } => Some(SolutionSet::Finite {
            variables: targets.to_vec(),
            points: Vec::new(),
        }),
        _ => None,
    }
}

/// The cases of a branch's answer, each with the branch's conditions first.
fn push_cases(store: &mut ExpressionStore, out: &mut Vec<ParamCase>, guard: &[Condition], set: SolutionSet) -> Res<()> {
    match set {
        SolutionSet::CaseTree(cases) => {
            for case in cases {
                let mut conditions = guard.to_vec();
                // A case's own copy of a branch condition, as b = 0 beside −b = 0, is said once.
                for c in case.conditions {
                    let mut again = false;
                    for g in guard {
                        again = again || same_condition(store, g, &c)?;
                    }
                    if !again {
                        conditions.push(c);
                    }
                }
                out.push(ParamCase {
                    conditions,
                    set: case.set,
                });
            }
        }
        set => out.push(ParamCase {
            conditions: guard.to_vec(),
            set,
        }),
    }
    Ok(())
}

/// Whether two conditions say the same as they are written: of one kind, on one difference of sides, or for = and ≠
/// on its negative.
fn same_condition(store: &mut ExpressionStore, a: &Condition, b: &Condition) -> Res<bool> {
    let group = |k: ConditionKind| match k {
        ConditionKind::NotEqual => ConditionKind::Nonzero,
        k => k,
    };
    if group(a.kind) != group(b.kind) {
        return Ok(false);
    }
    let mut difference = |c: &Condition| -> Res<ExprId> {
        match c.other {
            Some(o) => store.sub(c.expr, o),
            None => Ok(c.expr),
        }
    };
    let (x, y) = (difference(a)?, difference(b)?);
    if x == y {
        return Ok(true);
    }
    if !matches!(group(a.kind), ConditionKind::Equal | ConditionKind::Nonzero) {
        return Ok(false);
    }
    Ok(store.neg(x)? == y)
}

/// `set` with the unknown `x` added last at the value `value` (an expression in the letters and the other unknowns);
/// `None` for a set kind it does not extend. Points whose coordinates no longer refer to an unknown are written in
/// the order of `order` (the problem's unknowns).
fn with_value(
    store: &mut ExpressionStore,
    set: &SolutionSet,
    x: &str,
    value: ExprId,
    order: &[String],
) -> Res<Option<SolutionSet>> {
    let section = |v: ExprId| RegionCell {
        lo: Endpoint::Value(PointValue::Expression(v)),
        hi: Endpoint::Value(PointValue::Expression(v)),
        lo_closed: true,
        hi_closed: true,
        children: None,
    };
    let add = |variables: &[String]| {
        let mut v = variables.to_vec();
        v.push(x.to_string());
        v
    };
    // Nested cells follow the order of the problem's unknowns: `x` must be the last of them.
    let last = order.last().is_some_and(|t| t == x);
    Ok(Some(match set {
        SolutionSet::Finite { points, .. } if points.is_empty() => SolutionSet::Finite {
            variables: order.to_vec(),
            points: Vec::new(),
        },
        SolutionSet::Finite { variables, points } => {
            let mut out = Vec::new();
            for p in points {
                // Known coordinates go into the value; a numbered root stays as its unknown, read from its coordinate.
                let mut env = BTreeMap::new();
                for (name, v) in variables.iter().zip(p) {
                    let e = match v {
                        PointValue::Rational(q) => Some(store.number(q.clone())?),
                        PointValue::Algebraic { root, .. } => Some(store.algebraic(root)?),
                        PointValue::Expression(e) => Some(*e),
                        PointValue::Root(_) => None,
                    };
                    if let Some(e) = e {
                        env.insert(name.clone(), e);
                    }
                }
                let v = store.substitute(value, &env)?;
                let mut q = p.clone();
                q.push(match store.node(v) {
                    Node::Number(r) => PointValue::Rational(r.clone()),
                    _ => PointValue::Expression(v),
                });
                out.push(q);
            }
            let variables = add(variables);
            let mut free = false;
            for p in &out {
                for v in p {
                    free |= match v {
                        PointValue::Expression(e) => {
                            let names = store.free_symbols(&[*e])?;
                            variables.iter().any(|t| names.contains(t))
                        }
                        PointValue::Root(_) => true,
                        _ => false,
                    };
                }
            }
            let place: Option<Vec<usize>> = order.iter().map(|t| variables.iter().position(|v| v == t)).collect();
            match place {
                Some(place) if !free && place.len() == variables.len() => SolutionSet::Finite {
                    variables: order.to_vec(),
                    points: out
                        .iter()
                        .map(|p| place.iter().map(|&i| p[i].clone()).collect())
                        .collect(),
                },
                // Coordinates that refer to other unknowns keep their order, which must then be the problem's.
                _ if !last => return Ok(None),
                _ => SolutionSet::Finite { variables, points: out },
            }
        }
        SolutionSet::Intervals { .. } | SolutionSet::Cylindrical { .. } if !last => return Ok(None),
        SolutionSet::Intervals { variables, intervals } => SolutionSet::Cylindrical {
            variables: add(variables),
            cells: intervals
                .iter()
                .map(|i| RegionCell {
                    lo: i.lo.clone(),
                    hi: i.hi.clone(),
                    lo_closed: i.lo_closed,
                    hi_closed: i.hi_closed,
                    children: Some(vec![section(value)]),
                })
                .collect(),
        },
        SolutionSet::Cylindrical { variables, cells } => {
            fn deepen(cells: &[RegionCell], leaf: &RegionCell) -> Vec<RegionCell> {
                cells
                    .iter()
                    .map(|c| RegionCell {
                        children: Some(match &c.children {
                            Some(k) => deepen(k, leaf),
                            None => vec![leaf.clone()],
                        }),
                        ..c.clone()
                    })
                    .collect()
            }
            SolutionSet::Cylindrical {
                variables: add(variables),
                cells: deepen(cells, &section(value)),
            }
        }
        SolutionSet::Parametric {
            variables,
            values,
            free_parameters,
            constraints,
        } => {
            let env: BTreeMap<String, ExprId> = variables.iter().cloned().zip(values.iter().copied()).collect();
            let mut values = values.clone();
            values.push(store.substitute(value, &env)?);
            SolutionSet::Parametric {
                variables: add(variables),
                values,
                free_parameters: free_parameters.clone(),
                constraints: constraints.clone(),
            }
        }
        SolutionSet::CaseTree(cases) => {
            let mut out = Vec::new();
            for case in cases {
                let Some(set) = with_value(store, &case.set, x, value, order)? else {
                    return Ok(None);
                };
                out.push(ParamCase {
                    conditions: case.conditions.clone(),
                    set,
                });
            }
            SolutionSet::CaseTree(out)
        }
        SolutionSet::Union(sets) => {
            let mut out = Vec::new();
            for s in sets {
                let Some(s) = with_value(store, s, x, value, order)? else {
                    return Ok(None);
                };
                out.push(s);
            }
            SolutionSet::Union(out)
        }
        _ => return Ok(None),
    }))
}
