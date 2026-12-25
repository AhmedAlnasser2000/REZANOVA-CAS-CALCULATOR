// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Parameters through the decomposition (port of `core/cad/cases.ts`, W0C-1 PORT4; EQUATION-SEMIALGEBRAIC1 PR B): the
//! parameters are the outer levels and the unknowns the inner ones, so the description of the decomposition reads as
//! cases over parameter cells — written like Reduce ("If −1 < a < 1 and b > a²:"), merged where one description of the
//! unknowns holds — each with the set of the unknowns over that cell, its bounds functions of the parameters. A
//! parameter bound that is a root of degree ≥ 3 in the outer parameters has no condition form yet and is refused.

use rezanova_bigint::BigInt;

use crate::core::cad::atoms::cad_problem;
use crate::core::cad::conditions::{LetterWalk, boundary_values, letter_cells, root_counting, sign_cases};
use crate::core::cad::decompose::{Beside, CadProblem, Decomposition, decompose, decompose_beside_in_full};
use crate::core::cad::derivatives::by_derivatives;
use crate::core::cad::letter_order::{letter_orders, with_letters};
use crate::core::cad::region::{Bound, Desc, Piece, cells, describe_decomposition};
use crate::core::execution::Res;
use crate::core::parameters::cells::ParamCase;
use crate::core::parameters::solve::case_outcome;
use crate::core::parameters::tree::SEMIALGEBRAIC;
use crate::core::representation::evaluate::ExactValue;
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Condition, ConditionKind, Domain, RelationProblem, condition_key};
use crate::core::representation::solution_set::{
    Endpoint, EquationOutcome, Interval, Point, PointValue, SolutionSet, finite_set, normalize_set, resource_outcome,
    set_key,
};

/// A parameter bound with no condition form (a root of degree ≥ 3).
struct NoCondition;

fn bound_expr(store: &mut ExpressionStore, b: &Bound) -> Res<Result<ExprId, NoCondition>> {
    Ok(Ok(match &b.value {
        PointValue::Rational(q) => store.number(q.clone())?,
        PointValue::Algebraic { form: Some(f), .. } => *f,
        PointValue::Algebraic { root, .. } => store.algebraic(root)?,
        PointValue::Expression(id) => *id,
        PointValue::Root(_) => return Ok(Err(NoCondition)),
    }))
}

/// A parameter cell's conditions: p = v for a section, p ≷ its ends otherwise (`conditionsOf`).
fn conditions_of(store: &mut ExpressionStore, p: &Piece, name: &str) -> Res<Result<Vec<Condition>, NoCondition>> {
    let x = store.symbol(name)?;
    if p.point
        && let Some(lo) = &p.lo
    {
        let Ok(v) = bound_expr(store, lo)? else {
            return Ok(Err(NoCondition));
        };
        let d = store.sub(x, v)?;
        let zero = store.integer(BigInt::ZERO)?;
        return Ok(Ok(vec![Condition::binary(ConditionKind::Equal, d, zero)]));
    }
    let mut out = Vec::new();
    if let Some(lo) = &p.lo {
        let Ok(v) = bound_expr(store, lo)? else {
            return Ok(Err(NoCondition));
        };
        let kind = if p.lo_closed {
            ConditionKind::Nonnegative
        } else {
            ConditionKind::Positive
        };
        out.push(Condition::unary(kind, store.sub(x, v)?));
    }
    if let Some(hi) = &p.hi {
        let Ok(v) = bound_expr(store, hi)? else {
            return Ok(Err(NoCondition));
        };
        let kind = if p.hi_closed {
            ConditionKind::Nonnegative
        } else {
            ConditionKind::Positive
        };
        out.push(Condition::unary(kind, store.sub(v, x)?));
    }
    Ok(Ok(out))
}

/// Points when every piece is a section down to the last unknown; `None` otherwise (`pointsOf`).
fn points_of(desc: &Desc, depth: usize, prefix: &[PointValue]) -> Option<Vec<Point>> {
    match desc {
        Desc::None => Some(Vec::new()),
        Desc::All => (depth == 0).then(|| vec![prefix.to_vec()]),
        Desc::Pieces(pieces) => {
            let mut out = Vec::new();
            for p in pieces {
                if !p.point || depth == 0 {
                    return None;
                }
                let mut next = prefix.to_vec();
                next.push(p.lo.as_ref().expect("a section").value.clone());
                out.extend(points_of(&p.desc, depth - 1, &next)?);
            }
            Some(out)
        }
    }
}

/// The unknowns' set over one parameter cell (`targetSet`).
fn target_set(desc: &Desc, targets: &[String]) -> Res<SolutionSet> {
    if matches!(desc, Desc::None) {
        return finite_set(targets, Vec::new());
    }
    if let Some(points) = points_of(desc, targets.len(), &[]) {
        return finite_set(targets, points);
    }
    let list = match desc {
        Desc::Pieces(p) => cells(p),
        _ => vec![crate::core::representation::solution_set::RegionCell {
            lo: Endpoint::Infinity(-1),
            hi: Endpoint::Infinity(1),
            lo_closed: false,
            hi_closed: false,
            children: None,
        }],
    };
    if targets.len() == 1 {
        return Ok(SolutionSet::Intervals {
            variables: targets.to_vec(),
            intervals: list
                .into_iter()
                .map(|c| Interval {
                    lo: c.lo,
                    hi: c.hi,
                    lo_closed: c.lo_closed,
                    hi_closed: c.hi_closed,
                })
                .collect(),
        });
    }
    Ok(SolutionSet::Cylindrical {
        variables: targets.to_vec(),
        cells: list,
    })
}

/// A case's keys for joining: its set's key and its conditions' keys.
struct CaseKeys {
    set: String,
    conditions: Vec<String>,
}

fn case_keys(store: &mut ExpressionStore, c: &ParamCase) -> Res<CaseKeys> {
    let n = normalize_set(store, &c.set, Domain::Real)?;
    Ok(CaseKeys {
        set: set_key(store, &n)?,
        conditions: c.conditions.iter().map(|k| condition_key(store, k)).collect(),
    })
}

/// Cases with the same set whose conditions differ only in E > 0 against −E > 0 join as E ≠ 0 (`joinOpposites`). Each
/// case's keys are built once, and again only for a joined case (W3a task 1: rebuilding every key for every pair after
/// each join kept the ellipse and the line, x²/a² + y²/b² = 1 with y = mx + c, from finishing). The joins are the same,
/// in the same order.
fn join_opposites(store: &mut ExpressionStore, cases: Vec<ParamCase>) -> Res<Vec<ParamCase>> {
    let mut out = cases;
    let mut keys = Vec::with_capacity(out.len());
    for c in &out {
        keys.push(case_keys(store, c)?);
    }
    let mut changed = true;
    while changed {
        changed = false;
        'search: for i in 0..out.len() {
            for j in i + 1..out.len() {
                store.ctx.tick(1)?;
                if out[i].conditions.len() != out[j].conditions.len() || keys[i].set != keys[j].set {
                    continue;
                }
                let (a_keys, b_keys) = (&keys[i].conditions, &keys[j].conditions);
                let only_a: Vec<usize> = (0..a_keys.len()).filter(|&x| !b_keys.contains(&a_keys[x])).collect();
                let only_b: Vec<usize> = (0..b_keys.len()).filter(|&x| !a_keys.contains(&b_keys[x])).collect();
                if only_a.len() != 1 || only_b.len() != 1 {
                    continue;
                }
                let (a, b) = (&out[i], &out[j]);
                let (ca, cb) = (a.conditions[only_a[0]], b.conditions[only_b[0]]);
                if ca.kind != ConditionKind::Positive || cb.kind != ConditionKind::Positive {
                    continue;
                }
                let s = store.add(&[ca.expr, cb.expr])?;
                if !store.number_value(s).is_some_and(|v| v.num.is_zero()) {
                    continue;
                }
                let mut conditions: Vec<Condition> = a
                    .conditions
                    .iter()
                    .enumerate()
                    .filter(|(x, _)| *x != only_a[0])
                    .map(|(_, c)| *c)
                    .collect();
                conditions.push(Condition::unary(ConditionKind::Nonzero, ca.expr));
                let joined = ParamCase {
                    conditions,
                    set: a.set.clone(),
                };
                let joined_keys = CaseKeys {
                    set: keys[i].set.clone(),
                    conditions: joined.conditions.iter().map(|k| condition_key(store, k)).collect(),
                };
                out.remove(j);
                keys.remove(j);
                out[i] = joined;
                keys[i] = joined_keys;
                changed = true;
                break 'search;
            }
        }
    }
    Ok(out)
}

struct Walk<'a> {
    params: &'a [String],
    targets: &'a [String],
    cases: Vec<ParamCase>,
}

impl Walk<'_> {
    fn walk(
        &mut self,
        store: &mut ExpressionStore,
        d: &Desc,
        level: usize,
        conditions: &[Condition],
    ) -> Res<Result<(), NoCondition>> {
        store.ctx.tick(1)?;
        let pieces = match d {
            Desc::Pieces(p) if level != self.params.len() => p,
            _ => {
                // A truth fixed above the unknowns: every value of them, or none.
                let set = if level == self.params.len() {
                    target_set(d, self.targets)?
                } else if matches!(d, Desc::All) {
                    target_set(&Desc::All, self.targets)?
                } else {
                    finite_set(self.targets, Vec::new())?
                };
                self.cases.push(ParamCase {
                    conditions: conditions.to_vec(),
                    set,
                });
                return Ok(Ok(()));
            }
        };
        for piece in pieces {
            let Ok(more) = conditions_of(store, piece, &self.params[level])? else {
                return Ok(Err(NoCondition));
            };
            let mut next = conditions.to_vec();
            next.extend(more);
            if self.walk(store, &piece.desc, level + 1, &next)?.is_err() {
                return Ok(Err(NoCondition));
            }
        }
        Ok(Ok(()))
    }
}

/// Cases with sign conditions: values where roots meet, opposite cases joined, the outcome.
fn signed_outcome(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    cases: Vec<ParamCase>,
) -> Res<EquationOutcome> {
    let cases = if problem.targets.len() == 1 {
        boundary_values(store, cases, &problem.parameters, &problem.targets[0])?
    } else {
        cases
    };
    let joined = join_opposites(store, cases)?;
    case_outcome(store, problem, &joined)
}

/// Sign conditions with the root-counting polynomials of the problem's atoms beside the decomposition's own, on the
/// decomposition refined by them; `None` when there are none or the signs still cannot tell two answers apart.
fn by_root_counting(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    p: &CadProblem,
    names: &[String],
) -> Res<Option<EquationOutcome>> {
    let params = &problem.parameters;
    let extra = root_counting(&mut store.ctx, p)?;
    if extra.is_empty() {
        return Ok(None);
    }
    let settled = |_: &mut ExpressionStore, _: &[ExactValue]| -> Res<bool> { Ok(true) };
    let beside = Beside {
        polys: &extra,
        settled: &settled,
    };
    let g = decompose_beside_in_full(store, p, &beside)?;
    let g_desc = describe_decomposition(store, &g, names, params.len())?;
    let walk = LetterWalk { names, p: params.len() };
    let targets = &problem.targets;
    let mut answer = |desc: &Desc| target_set(desc, targets);
    let mut cells = Vec::new();
    if letter_cells(store, &walk, (&g.root, &[]), &g_desc, &mut answer, &mut cells)?.is_none() {
        return Ok(None);
    }
    match sign_cases(store, &g, params, cells)? {
        Some(cases) => Ok(Some(signed_outcome(store, problem, cases)?)),
        None => Ok(None),
    }
}

/// Parameters through the decomposition (`decideParametersByCad`), for today's routes: the letters in today's order
/// where today's bounds answer; where they refuse, the problem is new to W3a and its letters take the order of their
/// polynomials (owner's decision 17).
pub fn decide_parameters_by_cad(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    by_cad(store, problem, false).or_else(resource_outcome)
}

/// [`decide_parameters_by_cad`] for the problems only W3a answers (systems with letters, the symmetric step's
/// polynomial): the letters in the order of their polynomials from the start (owner's decision 17).
pub fn decide_new_by_cad(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    by_cad(store, problem, true).or_else(resource_outcome)
}

fn not_polynomial() -> EquationOutcome {
    EquationOutcome::IncompleteImplementation(format!("{SEMIALGEBRAIC}: not a polynomial problem"))
}

fn refused() -> EquationOutcome {
    EquationOutcome::IncompleteImplementation(format!(
        "{SEMIALGEBRAIC}: a parameter case bounded by a root of degree ≥ 3 in the other parameters"
    ))
}

/// The decomposition of `problem` in the order of its parameters, then its targets.
fn decomposed(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Option<Decomposed>> {
    let mut names = problem.parameters.clone();
    names.extend(problem.targets.iter().cloned());
    let Some(p) = cad_problem(store, problem, &names)? else {
        return Ok(None);
    };
    let d = decompose(store, &p, false)?;
    let desc = describe_decomposition(store, &d, &names, problem.parameters.len())?;
    Ok(Some(Decomposed { p, d, desc, names }))
}

/// A decomposition with its description, in the order of `names`.
struct Decomposed {
    p: CadProblem,
    d: Decomposition,
    desc: Desc,
    names: Vec<String>,
}

/// W3a task 3: conditions on two or more letters as signs. The regions are the merged descriptions; signs tell apart
/// those with different answers. `None` when signs cannot.
fn signed(store: &mut ExpressionStore, problem: &RelationProblem, at: &Decomposed) -> Res<Option<EquationOutcome>> {
    let params = &problem.parameters;
    let targets = &problem.targets;
    let mut answer = |desc: &Desc| target_set(desc, targets);
    let mut full = None;
    let mut cells = Vec::new();
    let walk = LetterWalk {
        names: &at.names,
        p: params.len(),
    };
    let mut lined = letter_cells(store, &walk, (&at.d.root, &[]), &at.desc, &mut answer, &mut cells)?.is_some();
    // A letter cell whose lifting stopped early is divided further: the decomposition lifted in full.
    if lined && cells.iter().any(|c| c.sample.len() < params.len()) {
        let f = decompose(store, &at.p, true)?;
        let full_desc = describe_decomposition(store, &f, &at.names, params.len())?;
        cells.clear();
        lined = letter_cells(store, &walk, (&f.root, &[]), &full_desc, &mut answer, &mut cells)?.is_some();
        full = Some(f);
    }
    if lined && let Some(cases) = sign_cases(store, full.as_ref().unwrap_or(&at.d), params, cells)? {
        return Ok(Some(signed_outcome(store, problem, cases)?));
    }
    Ok(None)
}

fn by_cad(store: &mut ExpressionStore, problem: &RelationProblem, new: bool) -> Res<EquationOutcome> {
    let params = &problem.parameters;
    // Two or more letters get their conditions as signs; one letter keeps its bounds, and so do the outer-power
    // step's inner problems (`bounds_only`).
    let signs = params.len() >= 2 && store.bounds_only == 0;
    if new && signs {
        return newly(store, problem);
    }
    let Some(at) = decomposed(store, problem)? else {
        return Ok(not_polynomial());
    };
    let mut w = Walk {
        params,
        targets: &problem.targets,
        cases: Vec::new(),
    };
    if w.walk(store, &at.desc, 0, &[])?.is_err() {
        return if signs { newly(store, problem) } else { Ok(refused()) };
    }
    // Answered today: two or more letters get today's regions with conditions as signs (design decision 5).
    if signs && let Some(outcome) = signed(store, problem, &at)? {
        return Ok(outcome);
    }
    let cases = if w.cases.is_empty() {
        vec![ParamCase {
            conditions: Vec::new(),
            set: finite_set(&problem.targets, Vec::new())?,
        }]
    } else {
        w.cases
    };
    let joined = join_opposites(store, cases)?;
    case_outcome(store, problem, &joined)
}

/// A problem today's routes refuse: its letters in the order of their polynomials (decision 17), conditions as signs,
/// and where the decomposition's own polynomials cannot tell two answers apart, the root-counting polynomials beside
/// them (design §5, Task 3, candidates and closure; decision 10: only here). Where the best order refuses, the next
/// orders are tried in rank, all of them within [`NEXT_ORDERS_CAP`] (owner, 2026-12-25: "Try next order"); the rank
/// never reads a name, so neither does the choice. Where every order refuses, derivatives are added where two answers
/// share their signs (Brown's method, `cad/derivatives.rs`; owner's decision 24), in the same orders.
fn newly(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    let orders = letter_orders(store, problem, &problem.targets)?;
    let first = with_letters(problem, orders[0].clone());
    let Some(at) = decomposed(store, &first)? else {
        return Ok(not_polynomial());
    };
    if let Some(outcome) = in_order(store, &first, &at)? {
        return Ok(outcome);
    }
    let next = store.capped(NEXT_ORDERS_CAP, |s| -> Res<Option<EquationOutcome>> {
        for order in &orders[1..] {
            let problem = with_letters(problem, order.clone());
            let Some(at) = decomposed(s, &problem)? else {
                continue;
            };
            if let Some(outcome) = in_order(s, &problem, &at)? {
                return Ok(Some(outcome));
            }
        }
        Ok(None)
    })?;
    if let Some(outcome) = next.flatten() {
        return Ok(outcome);
    }
    // No order's own polynomials tell the answers apart: Brown's derivatives, order by order (owner's decision 24).
    let derived = store.capped(DERIVATIVES_CAP, |s| -> Res<Option<EquationOutcome>> {
        for order in &orders {
            let problem = with_letters(problem, order.clone());
            let mut names = problem.parameters.clone();
            names.extend(problem.targets.iter().cloned());
            let Some(p) = cad_problem(s, &problem, &names)? else {
                continue;
            };
            let targets = &problem.targets;
            let mut answer = |desc: &Desc| target_set(desc, targets);
            if let Some(cases) = by_derivatives(s, &p, &names, &problem.parameters, &mut answer)? {
                return Ok(Some(signed_outcome(s, &problem, cases)?));
            }
        }
        Ok(None)
    })?;
    Ok(derived.flatten().unwrap_or_else(refused))
}

/// The work all the orders after the best one may take together: a problem that no order answers is still refused
/// in about the time it took before.
const NEXT_ORDERS_CAP: u64 = 500_000_000;

/// The work Brown's derivatives may take over every order together, after no order's own polynomials answer.
const DERIVATIVES_CAP: u64 = 500_000_000;

/// The answer in the letter order of `problem`: signs, then the root-counting polynomials; `None` where both refuse.
fn in_order(store: &mut ExpressionStore, problem: &RelationProblem, at: &Decomposed) -> Res<Option<EquationOutcome>> {
    if let Some(outcome) = signed(store, problem, at)? {
        return Ok(Some(outcome));
    }
    by_root_counting(store, problem, &at.p, &at.names)
}
