// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A proof of an answer whose rows are polynomials over ℝ: regions, points and intervals of one or more unknowns, with
//! or without cases on the parameters (EQUATION-CHECK1 part 4, `docs/architecture/equation/check1-spec.md` §6,
//! Part 5).
//!
//! The rows are decomposed in the answer's own order, and the projection also takes the answer's own polynomials
//! (`answer_polys.rs`). On each cell then
//! - the rows are true everywhere or nowhere;
//! - every condition, end and coordinate of the answer keeps its place among the boundaries, so the answer holds
//!   everywhere or nowhere.
//!
//! One exact test per cell therefore proves the answer, and a test that fails gives a point where it is wrong. Where
//! the rows are decided before the last variable, the cell is split further only while the answer still changes over
//! it.
//!
//! When the answer is right, its polynomials are normally boundaries of the rows already. So the rows are decomposed
//! alone first: that finds most wrong answers, and proves the right ones whose polynomials it holds
//! (`Projection::holds`). Only otherwise are the rows decomposed again with the answer's polynomials beside them.
//!
//! An end that is the root of a polynomial vanishing over a whole cell, or an answer of another kind, is not proven
//! here: `false`, and the answer stays tested.

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::cad::answer_polys::{AnswerPolys, Function};
use crate::core::cad::atoms::cad_problem;
use crate::core::cad::decompose::{Beside, CadCell, decompose_beside, sector_sample};
use crate::core::cad::fiber::sign_exact;
use crate::core::cad::recursive::{coefficient, degree, is_zero, raise};
use crate::core::cad::verify::{Env, compare_end, conditions_hold, end_at, exact_end, value_expression};
use crate::core::execution::{Code, EqError, Res};
use crate::core::parameters::prover::written;
use crate::core::parameters::signs::expression_of;
use crate::core::parameters::verify::Values;
use crate::core::representation::evaluate::ExactValue;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Condition, ConditionKind, Domain, RelationProblem};
use crate::core::representation::solution_set::{Endpoint, PointValue, RegionCell, SolutionSet, set_key};

/// The work one proof may take, before the answer is tested instead. x³ + ax² + bx + c = 0 takes 3 million.
const PROOF_CAP: u64 = 40_000_000;

/// One end of a claimed cell.
struct End {
    end: Endpoint,
    closed: bool,
    /// Its polynomials ([`AnswerPolys::end`]).
    function: Function,
}

/// A claimed cell of one variable, with the cells of the next one over it; `None`: every value of the rest.
struct Part {
    lo: End,
    hi: End,
    children: Option<Vec<Part>>,
}

/// The set of one case, or of an answer without cases.
struct Claim {
    parts: Vec<Part>,
    /// The set is everything but the parts.
    all_but: bool,
}

struct Given {
    condition: Condition,
    /// The number of parameters up to its last one.
    depth: usize,
    function: Function,
}

struct Case {
    given: Vec<Given>,
    claim: Claim,
    key: String,
}

/// An answer read for the proof.
struct Answer<'a> {
    names: &'a [String],
    /// The number of parameters.
    outer: usize,
    cases: Vec<Case>,
}

/// What the answer says over a point of the first variables.
enum Over<'s> {
    /// Before the last parameter: the cases still possible.
    Cases(Vec<usize>),
    /// The parts of the next variable, and whether the set is everything but them.
    Parts(Vec<&'s Part>, bool),
    /// Every value of the rest, or none.
    Constant(bool),
}

fn fail<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::VerificationFailed,
        reason,
    })
}

/// Whether the parts are every value or none, whatever the values before them are; `None` when that is not plain.
fn plain(parts: &[&Part]) -> Option<bool> {
    let whole = |p: &&Part| {
        matches!((&p.lo.end, &p.hi.end), (Endpoint::Infinity(a), Endpoint::Infinity(b)) if a < b)
            && match &p.children {
                None => true,
                Some(c) => plain(&c.iter().collect::<Vec<_>>()) == Some(true),
            }
    };
    if parts.iter().any(whole) {
        return Some(true);
    }
    let empty = |p: &&Part| match &p.children {
        None => false,
        Some(c) => plain(&c.iter().collect::<Vec<_>>()) == Some(false),
    };
    parts.iter().all(empty).then_some(false)
}

/// The claimed set as cells; `None` for a kind of set that is not read here.
fn cells_of(set: &SolutionSet) -> Option<(Vec<RegionCell>, bool)> {
    fn point(p: &[PointValue]) -> RegionCell {
        let e = Endpoint::Value(p[0].clone());
        RegionCell {
            lo: e.clone(),
            hi: e,
            lo_closed: true,
            hi_closed: true,
            children: (p.len() > 1).then(|| vec![point(&p[1..])]),
        }
    }
    Some(match set {
        SolutionSet::Cylindrical { cells, .. } => (cells.clone(), false),
        SolutionSet::Finite { points, .. } => (points.iter().map(|p| point(p)).collect(), false),
        SolutionSet::Cofinite { variables, except } if variables.len() == 1 => {
            (except.iter().map(|p| point(p)).collect(), true)
        }
        SolutionSet::Intervals { intervals, .. } => (
            intervals
                .iter()
                .map(|i| RegionCell {
                    lo: i.lo.clone(),
                    hi: i.hi.clone(),
                    lo_closed: i.lo_closed,
                    hi_closed: i.hi_closed,
                    children: None,
                })
                .collect(),
            false,
        ),
        SolutionSet::Union(sets) => {
            let mut out = Vec::new();
            for s in sets {
                match cells_of(s)? {
                    (cells, false) => out.extend(cells),
                    (_, true) => return None,
                }
            }
            (out, false)
        }
        _ => return None,
    })
}

impl<'a> Answer<'a> {
    fn read(
        store: &mut ExpressionStore,
        problem: &RelationProblem,
        names: &'a [String],
        claimed: &SolutionSet,
    ) -> Res<Option<(Answer<'a>, AnswerPolys<'a>)>> {
        let mut polys = AnswerPolys::over(names);
        let outer = problem.parameters.len();
        let list: Vec<(Vec<Condition>, &SolutionSet)> = match claimed {
            SolutionSet::CaseTree(cases) => cases.iter().map(|c| (c.conditions.clone(), &c.set)).collect(),
            other => vec![(Vec::new(), other)],
        };
        let mut cases = Vec::with_capacity(list.len());
        for (conditions, set) in list {
            let mut given = Vec::with_capacity(conditions.len());
            for c in conditions {
                if c.kind == ConditionKind::InDomain {
                    continue;
                }
                let e = expression_of(store, &c)?;
                let free = store.free_symbols(&[e])?;
                let depth = names[..outer]
                    .iter()
                    .rposition(|n| free.contains(n))
                    .map_or(0, |i| i + 1);
                let Some(function) = polys.condition(store, e, depth)? else {
                    return Ok(None);
                };
                given.push(Given {
                    condition: c,
                    depth,
                    function,
                });
            }
            let Some((cells, all_but)) = cells_of(set) else {
                return Ok(None);
            };
            let Some(parts) = parts_of(store, &mut polys, cells, outer)? else {
                return Ok(None);
            };
            cases.push(Case {
                given,
                claim: Claim { parts, all_but },
                key: set_key(store, set)?,
            });
        }
        Ok(Some((Answer { names, outer, cases }, polys)))
    }
}

fn parts_of(
    store: &mut ExpressionStore,
    polys: &mut AnswerPolys,
    cells: Vec<RegionCell>,
    d: usize,
) -> Res<Option<Vec<Part>>> {
    let mut out = Vec::with_capacity(cells.len());
    for c in cells {
        store.ctx.tick(1)?;
        let mut ends = Vec::with_capacity(2);
        for (end, closed) in [(c.lo, c.lo_closed), (c.hi, c.hi_closed)] {
            let function = match &end {
                Endpoint::Infinity(_) => Vec::new(),
                Endpoint::Value(v) => match polys.end(store, v, d)? {
                    Some(f) => f,
                    None => return Ok(None),
                },
            };
            ends.push(End { end, closed, function });
        }
        let children = match c.children {
            None => None,
            Some(list) => match parts_of(store, polys, list, d + 1)? {
                Some(p) => Some(p),
                None => return Ok(None),
            },
        };
        let hi = ends.pop().expect("two ends");
        let lo = ends.pop().expect("two ends");
        out.push(Part { lo, hi, children });
    }
    Ok(Some(out))
}

struct Walk<'a> {
    answer: &'a Answer<'a>,
}

/// Why the walk ended early: a function whose polynomial vanishes over a cell.
type Shown = bool;

impl<'a> Walk<'a> {
    fn values(&self, store: &mut ExpressionStore, point: &[ExactValue], count: usize) -> Res<Env> {
        let mut env = Env::new();
        for (n, v) in self.answer.names.iter().zip(point).take(count) {
            let v = value_expression(store, v)?;
            env.insert(n.clone(), v);
        }
        Ok(env)
    }

    /// A contradiction at a point, the variables after it at 0.
    fn refute<T>(&self, store: &mut ExpressionStore, point: &[ExactValue], reason: &'static str) -> Res<T> {
        let mut at = point.to_vec();
        while at.len() < self.answer.names.len() {
            at.push(ExactValue::Rational(rational(
                &mut store.ctx,
                BigInt::ZERO,
                BigInt::ONE,
            )?));
        }
        let values: Values = self.values(store, &at, at.len())?;
        let text = written(store, &values)?;
        store.ctx.refute(text);
        fail(reason)
    }

    /// Whether one of the polynomials is zero for every next value over the point: then it says nothing there.
    fn vanishes(&self, store: &mut ExpressionStore, f: &Function, point: &[ExactValue]) -> Res<bool> {
        let d = point.len();
        'polys: for p in f {
            for i in (0..=degree(p).max(0) as usize).rev() {
                let c = coefficient(p, i, d + 1);
                if is_zero(&c) {
                    continue;
                }
                if d == 0 || sign_exact(store, &c, d, point, None)? != 0 {
                    continue 'polys;
                }
            }
            return Ok(true);
        }
        Ok(false)
    }

    /// What the answer says with no value chosen yet.
    fn start(&self, store: &mut ExpressionStore, shown: &mut Shown) -> Res<Over<'a>> {
        let all = (0..self.answer.cases.len()).collect();
        self.cases(store, all, &[], shown)
    }

    /// The cases whose conditions up to this point hold; at the last parameter, the one set they have.
    fn cases(
        &self,
        store: &mut ExpressionStore,
        possible: Vec<usize>,
        point: &[ExactValue],
        shown: &mut Shown,
    ) -> Res<Over<'a>> {
        let answer = self.answer;
        let mut left = Vec::with_capacity(possible.len());
        let env = self.values(store, point, point.len())?;
        for i in possible {
            let mut holds = true;
            for g in answer.cases[i].given.iter().filter(|g| g.depth == point.len()) {
                if self.vanishes(store, &g.function, point)? {
                    *shown = false;
                }
                holds = holds && conditions_hold(store, std::slice::from_ref(&g.condition), &env)?;
            }
            if holds {
                left.push(i);
            }
        }
        if point.len() < answer.outer {
            return Ok(Over::Cases(left));
        }
        let Some(&first) = left.first() else {
            return self.refute(store, point, "no case covers a parameter value");
        };
        if left.iter().any(|&i| answer.cases[i].key != answer.cases[first].key) {
            return self.refute(store, point, "cases overlap");
        }
        let claim = &answer.cases[first].claim;
        Ok(Over::Parts(claim.parts.iter().collect(), claim.all_but))
    }

    /// The ends of the parts over a point, by value.
    fn ends(
        &self,
        store: &mut ExpressionStore,
        parts: &[&Part],
        point: &[ExactValue],
        shown: &mut Shown,
    ) -> Res<Vec<(Endpoint, Endpoint)>> {
        let mut out = Vec::with_capacity(parts.len());
        for p in parts {
            let mut two = Vec::with_capacity(2);
            for e in [&p.lo, &p.hi] {
                if self.vanishes(store, &e.function, point)? {
                    *shown = false;
                }
                two.push(match end_at(store, &e.end, point, self.answer.names) {
                    Ok(v) => v,
                    Err(f) if f.code == Code::VerificationFailed => return self.refute(store, point, f.reason),
                    Err(f) => return Err(f),
                });
            }
            let hi = two.pop().expect("two ends");
            out.push((two.pop().expect("two ends"), hi));
        }
        Ok(out)
    }

    /// What the answer says once the next variable has the value v.
    fn next(
        &self,
        store: &mut ExpressionStore,
        over: &Over<'a>,
        ends: &[(Endpoint, Endpoint)],
        point: &[ExactValue],
        shown: &mut Shown,
    ) -> Res<Over<'a>> {
        let v = point.last().expect("a value");
        let (parts, all_but) = match over {
            Over::Constant(c) => return Ok(Over::Constant(*c)),
            Over::Cases(list) => return self.cases(store, list.clone(), point, shown),
            Over::Parts(parts, all_but) => (parts, *all_but),
        };
        let mut below: Vec<&'a Part> = Vec::new();
        for (p, (lo, hi)) in parts.iter().zip(ends) {
            let (a, b) = (compare_end(store, lo, v)?, compare_end(store, hi, v)?);
            if (a < 0 || a == 0 && p.lo.closed) && (b > 0 || b == 0 && p.hi.closed) {
                match &p.children {
                    None => return Ok(Over::Constant(!all_but)),
                    Some(c) => below.extend(c.iter()),
                }
            }
        }
        Ok(if below.is_empty() {
            Over::Constant(all_but)
        } else {
            Over::Parts(below, all_but)
        })
    }

    /// Whether the answer is everything or nothing over the point, whatever the variables after it are.
    fn constant(&self, over: &Over<'a>, depth: usize) -> Option<bool> {
        match over {
            Over::Constant(c) => Some(*c),
            Over::Parts(parts, all_but) => plain(parts).map(|p| p != *all_but),
            Over::Cases(list) => {
                let cases = || list.iter().map(|&i| &self.answer.cases[i]);
                if cases().any(|c| c.given.iter().any(|g| g.depth > depth)) {
                    return None;
                }
                let first = cases().next()?;
                if cases().any(|c| c.key != first.key) {
                    return None;
                }
                plain(&first.claim.parts.iter().collect::<Vec<_>>()).map(|p| p != first.claim.all_but)
            }
        }
    }

    fn over(&self, store: &mut ExpressionStore, point: &[ExactValue], shown: &mut Shown) -> Res<Over<'a>> {
        let mut over = self.start(store, shown)?;
        for d in 0..point.len() {
            let ends = match &over {
                Over::Parts(parts, _) => self.ends(store, parts, &point[..d], shown)?,
                _ => Vec::new(),
            };
            over = self.next(store, &over, &ends, &point[..=d], shown)?;
        }
        Ok(over)
    }

    /// Every cell under `cell`: the answer and the rows agree at its sample.
    fn cell(&self, store: &mut ExpressionStore, cell: &CadCell, over: &Over<'a>, shown: &mut Shown) -> Res<()> {
        store.ctx.tick(1)?;
        let Some(children) = &cell.children else {
            let rows = cell.truth == Some(true);
            return match self.constant(over, cell.level) {
                Some(answer) if answer == rows => Ok(()),
                Some(true) => self.refute(store, &cell.sample, "the answer holds a point where the rows are false"),
                Some(false) => self.refute(store, &cell.sample, "the answer misses a point where the rows are true"),
                None => {
                    *shown = false;
                    Ok(())
                }
            };
        };
        let ends = match over {
            Over::Parts(parts, _) => self.ends(store, parts, &cell.sample, shown)?,
            _ => Vec::new(),
        };
        for (i, c) in children.iter().enumerate() {
            let next = self.next(store, over, &ends, &c.sample, shown)?;
            self.cell(store, c, &next, shown)?;
            if c.children.is_none() && c.sections.is_empty() {
                let bounds = [i.checked_sub(1), Some(i + 1)].map(|j| j.and_then(|j| children.get(j)));
                self.within(store, c, bounds, over, &ends, shown)?;
            }
        }
        Ok(())
    }

    /// An open interval between two boundaries of the rows, where they are decided: the answer must not change at an
    /// end of its own inside it. Tested on both sides of the end and at it.
    fn within(
        &self,
        store: &mut ExpressionStore,
        cell: &CadCell,
        bounds: [Option<&CadCell>; 2],
        over: &Over<'a>,
        ends: &[(Endpoint, Endpoint)],
        shown: &mut Shown,
    ) -> Res<()> {
        let outer = &cell.sample[..cell.level - 1];
        let [low, high] = bounds.map(|b| b.and_then(|b| b.sample.last()));
        for e in ends.iter().flat_map(|(a, b)| [a, b]) {
            let above = low.map_or(Ok(1), |l| compare_end(store, e, l))? > 0;
            let below = high.map_or(Ok(-1), |h| compare_end(store, e, h))? < 0;
            let Some(v) = exact_end(e)?.filter(|_| above && below) else {
                continue;
            };
            let before = ExactValue::Rational(sector_sample(&mut store.ctx, low, Some(&v))?);
            let after = ExactValue::Rational(sector_sample(&mut store.ctx, Some(&v), high)?);
            for x in [before, v, after] {
                let mut point = outer.to_vec();
                point.push(x);
                let next = self.next(store, over, ends, &point, shown)?;
                let at = CadCell {
                    sample: point,
                    ..cell.clone()
                };
                self.cell(store, &at, &next, shown)?;
            }
        }
        Ok(())
    }
}

/// Whether the claimed answer is proven right (see the module comment). A point where it is wrong is a failure with its
/// exact values; `false` when no proof is reached.
pub fn prove(store: &mut ExpressionStore, problem: &RelationProblem, claimed: &SolutionSet) -> Res<bool> {
    if problem.domain != Domain::Real || problem.targets.is_empty() {
        return Ok(false);
    }
    let mut names = problem.parameters.clone();
    names.extend(problem.targets.iter().cloned());
    match store.capped(PROOF_CAP, |s| prove_within(s, problem, claimed, &names)) {
        Ok(r) => Ok(r == Some(true)),
        Err(e) if e.code == Code::NotChecked => Ok(false),
        Err(e) => Err(e),
    }
}

fn prove_within(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    claimed: &SolutionSet,
    names: &[String],
) -> Res<bool> {
    let Some(rows) = cad_problem(store, problem, names)? else {
        return Ok(false);
    };
    let Some((answer, polys)) = Answer::read(store, problem, names, claimed)? else {
        return Ok(false);
    };
    let walk = Walk { answer: &answer };
    let settled = |s: &mut ExpressionStore, point: &[ExactValue]| -> Res<bool> {
        let over = walk.over(s, point, &mut true)?;
        Ok(walk.constant(&over, point.len()).is_some())
    };
    // The bound variables are the last levels: the answer's polynomials do not hold them.
    let polys: Vec<_> = polys.all.iter().map(|p| raise(p, names.len(), rows.n)).collect();
    for beside in [&[][..], &polys] {
        let settled = &settled;
        let d = decompose_beside(store, &rows, &Beside { polys: beside, settled })?;
        let mut shown = true;
        let over = walk.start(store, &mut shown)?;
        walk.cell(store, &d.root, &over, &mut shown)?;
        if !shown {
            return Ok(false);
        }
        if !beside.is_empty() || d.projection.holds(&mut store.ctx, &polys)? {
            return Ok(true);
        }
    }
    Ok(false)
}
