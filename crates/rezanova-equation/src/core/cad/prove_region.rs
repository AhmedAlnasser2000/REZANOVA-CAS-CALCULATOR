// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A proof of an answer whose rows are polynomials over ℝ: regions, points and intervals of one or more unknowns, with
//! or without cases on the parameters, and the pieces of a system with infinitely many solutions (EQUATION-CHECK1
//! parts 4 and 5, `docs/architecture/equation/check1-spec.md` §6).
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
//! A piece that is one point needs none: its coordinates are compared with the boundaries over it (`Walk::apart`).
//!
//! An end that is the root of a polynomial vanishing over a whole cell, or an answer of another kind, is not proven
//! here: `false`, and the answer stays tested.

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::cad::answer_polys::{AnswerPolys, Function};
use crate::core::cad::atoms::cad_problem;
use crate::core::cad::decompose::{Beside, CadCell, decompose_beside, sector_sample};
use crate::core::cad::fiber::sign_exact;
use crate::core::cad::letter_order::{letter_order, letter_order_with};
use crate::core::cad::recursive::{RPoly, coefficient, degree, is_zero, raise};
use crate::core::cad::verify::{
    Env, compare_end, conditions_hold, end_at, exact_end, permutations, rows_hold_at, value_expression,
};
use crate::core::execution::{Code, EqError, Res};
use crate::core::parameters::prover::written;
use crate::core::parameters::signs::expression_of;
use crate::core::parameters::verify::Values;
use crate::core::representation::evaluate::ExactValue;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Condition, ConditionKind, Domain, RelationProblem};
use crate::core::representation::solution_set::{
    Endpoint, PointValue, RegionCell, SolutionSet, set_key, value_expression as point_expression,
};

/// The work one proof may take, before the answer is tested instead. x³ + ax² + bx + c = 0 takes 3 million; the four
/// cases of x³ − ax² + bx − 1 take between 80 and 150 million (owner's choice, 2026-12-25).
const PROOF_CAP: u64 = 150_000_000;

/// The work the ranking of the letters' orders with the answer's polynomials may take, beside the proof's own.
const RANK_CAP: u64 = 20_000_000;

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

/// One of the sets a claimed set is the union of.
struct Piece {
    /// What holds for the unknowns up to [`Answer::split`]: a system's piece may give one of them by a formula, or
    /// restrict them.
    given: Vec<Given>,
    /// The cells of the unknowns after them.
    parts: Vec<Part>,
    /// Where the piece is one point.
    point: Option<Single>,
}

/// A piece that is one point.
struct Single {
    /// The unknowns' values in the walk's order.
    values: Vec<Endpoint>,
    /// The polynomials of its values and conditions, needed only where it is not found among the cells
    /// ([`Walk::apart`]).
    polys: Vec<RPoly>,
}

/// The set of one case, or of an answer without cases.
struct Claim {
    pieces: Vec<Piece>,
    /// The set is everything but the pieces.
    all_but: bool,
}

struct Given {
    condition: Condition,
    /// The number of variables up to its last one.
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
    /// The number of variables up to where the pieces' own conditions reach: the parameters, but for a system with
    /// infinitely many solutions.
    split: usize,
    cases: Vec<Case>,
}

/// What the answer says over a point of the first variables.
enum Over<'s> {
    /// Before the last parameter: the cases still possible.
    Cases(Vec<usize>),
    /// Before the pieces' last condition: the pieces still possible, and whether the set is everything but them.
    Pieces(Vec<&'s Piece>, bool),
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
    /// Reads the answer over `names`. `split`: the unknowns whose pieces have conditions of their own reach this far.
    fn read(
        store: &mut ExpressionStore,
        problem: &RelationProblem,
        (names, split): (&'a [String], usize),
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
            // A case that fixes every letter and has one solution is one point too (x³ − ax² + bx − 1 at a = b = 3).
            let values = match set {
                SolutionSet::Finite { variables, points } if outer > 0 && split == outer && points.len() == 1 => {
                    let value = |name: &String| variables.iter().position(|v| v == name).map(|i| points[0][i].clone());
                    point_of(store, names, split, &conditions, &value)?
                }
                _ => None,
            };
            let before = polys.all.len();
            let Some(mut given) = read_given(store, &mut polys, names, conditions, 0)? else {
                return Ok(None);
            };
            if given.iter().any(|g| g.depth > outer) {
                return Ok(None);
            }
            let claim = if let Some((cells, all_but)) = cells_of(set).filter(|_| split == outer) {
                let Some(mut parts) = parts_of(store, &mut polys, cells, outer)? else {
                    return Ok(None);
                };
                let point = values.map(|values| {
                    given.iter_mut().for_each(|g| g.function.clear());
                    forget(&mut parts);
                    let polys = polys.all.split_off(before);
                    Single { values, polys }
                });
                let given = Vec::new();
                Claim {
                    pieces: vec![Piece { given, parts, point }],
                    all_but,
                }
            } else {
                let Some(formulas) = formulas_of(store, set, &problem.targets)? else {
                    return Ok(None);
                };
                let at = (names, outer, split);
                let Some(pieces) = pieces_of(store, &mut polys, at, &problem.targets, formulas)? else {
                    return Ok(None);
                };
                Claim { pieces, all_but: false }
            };
            cases.push(Case {
                given,
                claim,
                key: set_key(store, set)?,
            });
        }
        Ok(Some((
            Answer {
                names,
                outer,
                split,
                cases,
            },
            polys,
        )))
    }
}

/// The conditions, each with the number of variables it reaches; `None` when one is not read here.
fn read_given(
    store: &mut ExpressionStore,
    polys: &mut AnswerPolys,
    names: &[String],
    conditions: Vec<Condition>,
    least: usize,
) -> Res<Option<Vec<Given>>> {
    let mut out = Vec::with_capacity(conditions.len());
    for c in conditions {
        if c.kind == ConditionKind::InDomain {
            continue;
        }
        let e = expression_of(store, &c)?;
        let free = store.free_symbols(&[e])?;
        let depth = names.iter().rposition(|n| free.contains(n)).map_or(0, |i| i + 1);
        let Some(function) = polys.condition(store, e, depth)? else {
            return Ok(None);
        };
        out.push(Given {
            condition: c,
            depth: depth.max(least),
            function,
        });
    }
    Ok(Some(out))
}

/// A system's piece or point: for each unknown, its value, or `None` where it is free.
struct Formulas {
    values: Vec<Option<PointValue>>,
    constraints: Vec<Condition>,
}

/// The pieces of a system's answer in the order of `variables`; `None` for another kind of set, or a piece whose free
/// names are not unknowns standing for themselves.
fn formulas_of(store: &mut ExpressionStore, set: &SolutionSet, targets: &[String]) -> Res<Option<Vec<Formulas>>> {
    let mut out = Vec::new();
    let list: Vec<&SolutionSet> = match set {
        SolutionSet::Union(sets) => sets.iter().collect(),
        other => vec![other],
    };
    for s in list {
        match s {
            SolutionSet::Finite { variables, points } if variables == targets => {
                for p in points {
                    out.push(Formulas {
                        values: p.iter().cloned().map(Some).collect(),
                        constraints: Vec::new(),
                    });
                }
            }
            SolutionSet::Parametric {
                variables,
                values,
                free_parameters,
                constraints,
            } if variables == targets => {
                let mut own = Vec::with_capacity(values.len());
                for (t, v) in targets.iter().zip(values) {
                    let itself = *v == store.symbol(t)?;
                    if itself != free_parameters.contains(t) {
                        return Ok(None);
                    }
                    own.push((!itself).then_some(PointValue::Expression(*v)));
                }
                if free_parameters.iter().any(|f| !targets.contains(f)) {
                    return Ok(None);
                }
                out.push(Formulas {
                    values: own,
                    constraints: constraints.clone(),
                });
            }
            _ => return Ok(None),
        }
    }
    Ok(Some(out))
}

/// The most unknowns whose orders are tried.
const ORDERED: usize = 5;

/// An order of the unknowns in which every piece gives each unknown by the ones before it, with the fewest unknowns up
/// to the last free or restricted one; `None` when there is none. The orders are tried from the given one on.
fn order_of(store: &mut ExpressionStore, targets: &[String], pieces: &[Formulas]) -> Res<Option<(Vec<String>, usize)>> {
    if targets.len() > ORDERED {
        return Ok(None);
    }
    // For each piece: which unknowns each value needs, and those that are free or restricted.
    let mut needs: Vec<(usize, Vec<usize>)> = Vec::new();
    let mut early = vec![false; targets.len()];
    for p in pieces {
        for (i, v) in p.values.iter().enumerate() {
            match v {
                None => early[i] = true,
                Some(v) => {
                    let e = point_expression(store, v)?;
                    let free = store.free_symbols(&[e])?;
                    needs.push((i, (0..targets.len()).filter(|&j| free.contains(&targets[j])).collect()));
                }
            }
        }
        for c in &p.constraints {
            let e = expression_of(store, c)?;
            for f in store.free_symbols(&[e])? {
                if let Some(i) = targets.iter().position(|t| *t == f) {
                    early[i] = true;
                }
            }
        }
    }
    let mut best: Option<(usize, Vec<usize>)> = None;
    for order in permutations(targets.len(), usize::MAX) {
        store.ctx.tick(1)?;
        let mut at = vec![0; order.len()];
        for (k, &i) in order.iter().enumerate() {
            at[i] = k;
        }
        if needs.iter().any(|(i, list)| list.iter().any(|j| at[*j] >= at[*i])) {
            continue;
        }
        let reach = order.iter().rposition(|&i| early[i]).map_or(0, |k| k + 1);
        if best.as_ref().is_none_or(|(r, _)| reach < *r) {
            best = Some((reach, order));
        }
    }
    Ok(best.map(|(reach, o)| (o.into_iter().map(|i| targets[i].clone()).collect(), reach)))
}

/// A system's pieces for the walk, over `names` with the first `split` read as conditions.
fn pieces_of(
    store: &mut ExpressionStore,
    polys: &mut AnswerPolys,
    (names, outer, split): (&[String], usize, usize),
    targets: &[String],
    formulas: Vec<Formulas>,
) -> Res<Option<Vec<Piece>>> {
    let mut out = Vec::with_capacity(formulas.len());
    for f in formulas {
        let value = |name: &String| f.values[targets.iter().position(|t| t == name).expect("an unknown")].clone();
        let mut conditions = f.constraints.clone();
        for name in &names[outer..split] {
            if let Some(v) = value(name) {
                let (x, e) = (store.symbol(name)?, point_expression(store, &v)?);
                conditions.push(Condition::binary(ConditionKind::Equal, x, e));
            }
        }
        let values = if outer == 0 {
            point_of(store, names, split, &conditions, &value)?
        } else {
            None
        };
        let before = polys.all.len();
        let Some(mut given) = read_given(store, polys, names, conditions, outer)? else {
            return Ok(None);
        };
        // The unknowns after them, innermost first.
        let mut cells: Option<Vec<RegionCell>> = None;
        for name in names[split..].iter().rev() {
            let (lo, hi, closed) = match value(name) {
                Some(v) => (Endpoint::Value(v.clone()), Endpoint::Value(v), true),
                None => (Endpoint::Infinity(-1), Endpoint::Infinity(1), false),
            };
            cells = Some(vec![RegionCell {
                lo,
                hi,
                lo_closed: closed,
                hi_closed: closed,
                children: cells,
            }]);
        }
        let mut parts = match cells {
            Some(cells) => match parts_of(store, polys, cells, split)? {
                Some(p) => p,
                None => return Ok(None),
            },
            None => Vec::new(),
        };
        let point = values.map(|values| {
            given.iter_mut().for_each(|g| g.function.clear());
            forget(&mut parts);
            let polys = polys.all.split_off(before);
            Single { values, polys }
        });
        out.push(Piece { given, parts, point });
    }
    Ok(Some(out))
}

/// The value of every unknown in the walk's order, where a piece's conditions and formulas give each by the ones
/// before it, so that the piece is one point.
fn point_of(
    store: &mut ExpressionStore,
    names: &[String],
    split: usize,
    conditions: &[Condition],
    value: &dyn Fn(&String) -> Option<PointValue>,
) -> Res<Option<Vec<Endpoint>>> {
    let mut out = Vec::with_capacity(names.len());
    for (k, name) in names.iter().enumerate() {
        if k >= split {
            match value(name) {
                Some(v) => out.push(Endpoint::Value(v)),
                None => return Ok(None),
            }
            continue;
        }
        let x = store.symbol(name)?;
        let mut found = None;
        for c in conditions.iter().filter(|c| c.kind == ConditionKind::Equal) {
            let Some(other) = c.other else { continue };
            let e = if c.expr == x { other } else { c.expr };
            if (c.expr == x || other == x) && !store.free_symbols(&[e])?.iter().any(|f| names[k..].contains(f)) {
                found = Some(Endpoint::Value(PointValue::Expression(e)));
                break;
            }
        }
        match found {
            Some(e) => out.push(e),
            None => return Ok(None),
        }
    }
    Ok(Some(out))
}

/// Drops the polynomials of a point's coordinates.
fn forget(parts: &mut [Part]) {
    for p in parts {
        p.lo.function.clear();
        p.hi.function.clear();
        if let Some(c) = &mut p.children {
            forget(c);
        }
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
            if self.hold(store, &answer.cases[i].given, point, &env, shown)? {
                left.push(i);
            }
        }
        if point.len() < answer.outer {
            return Ok(Over::Cases(left));
        }
        let Some(&first) = left.first() else {
            return self.refute(store, point, "no case covers these values");
        };
        if left.iter().any(|&i| answer.cases[i].key != answer.cases[first].key) {
            return self.refute(store, point, "two cases with different answers hold for these values");
        }
        let claim = &answer.cases[first].claim;
        self.pieces(store, claim.pieces.iter().collect(), claim.all_but, point, shown)
    }

    /// The pieces whose conditions up to this point hold; at the last of them, their cells together.
    fn pieces(
        &self,
        store: &mut ExpressionStore,
        possible: Vec<&'a Piece>,
        all_but: bool,
        point: &[ExactValue],
        shown: &mut Shown,
    ) -> Res<Over<'a>> {
        let env = self.values(store, point, point.len())?;
        let mut left = Vec::with_capacity(possible.len());
        for p in possible {
            if self.hold(store, &p.given, point, &env, shown)? {
                left.push(p);
            }
        }
        Ok(if left.is_empty() {
            Over::Constant(all_but)
        } else if point.len() < self.answer.split {
            Over::Pieces(left, all_but)
        } else if self.answer.split == self.answer.names.len() {
            Over::Constant(!all_but)
        } else {
            Over::Parts(left.iter().flat_map(|p| &p.parts).collect(), all_but)
        })
    }

    /// Whether the conditions that end with this point hold there.
    fn hold(
        &self,
        store: &mut ExpressionStore,
        given: &[Given],
        point: &[ExactValue],
        env: &Env,
        shown: &mut Shown,
    ) -> Res<bool> {
        let mut holds = true;
        for g in given.iter().filter(|g| g.depth == point.len()) {
            if self.vanishes(store, &g.function, point)? {
                *shown = false;
            }
            holds = holds && conditions_hold(store, std::slice::from_ref(&g.condition), env)?;
        }
        Ok(holds)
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
                    Err(f) if f.code == Code::VerificationFailed => {
                        let values: Values = self.values(store, point, point.len())?;
                        let text = written(store, &values)?;
                        store.ctx.refute(text);
                        return Err(f);
                    }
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
            Over::Pieces(list, all_but) => return self.pieces(store, list.clone(), *all_but, point, shown),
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
            // Some piece without further conditions holds every value of the rest.
            Over::Pieces(list, all_but) => {
                let whole = |p: &&Piece| {
                    p.given.iter().all(|g| g.depth <= depth) && plain(&p.parts.iter().collect::<Vec<_>>()) == Some(true)
                };
                list.iter().any(whole).then_some(!*all_but)
            }
            Over::Cases(list) => {
                let cases = || list.iter().map(|&i| &self.answer.cases[i]);
                if cases().any(|c| c.given.iter().any(|g| g.depth > depth)) {
                    return None;
                }
                let first = cases().next()?;
                if cases().any(|c| c.key != first.key) {
                    return None;
                }
                let [piece] = first.claim.pieces.as_slice() else {
                    return first.claim.pieces.is_empty().then_some(first.claim.all_but);
                };
                if !piece.given.is_empty() {
                    return None;
                }
                plain(&piece.parts.iter().collect::<Vec<_>>()).map(|p| p != first.claim.all_but)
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

    /// The pieces that are one point and not a cell of the decomposition. A point is a cell when every coordinate is
    /// one of the boundaries over the ones before it, up to where the rows are decided: the answer then changes at
    /// that cell alone, which is tested like every other, and no polynomial of the point is needed. A point where the
    /// rows are false is a failure.
    fn apart(&self, store: &mut ExpressionStore, problem: &RelationProblem, root: &CadCell) -> Res<Vec<&'a Single>> {
        let mut out = Vec::new();
        let pieces = self
            .answer
            .cases
            .iter()
            .flat_map(|c| c.claim.pieces.iter().map(move |p| (c, p)));
        for (case, piece) in pieces {
            let Some(single) = &piece.point else { continue };
            let (mut cell, mut at) = (Some(root), Vec::with_capacity(single.values.len()));
            for e in &single.values {
                let v = match end_at(store, e, &at, self.answer.names) {
                    Ok(v) => v,
                    // A value that is not defined: the piece is empty, which its conditions must say.
                    Err(f) if f.code == Code::VerificationFailed => break,
                    Err(f) => return Err(f),
                };
                if let Some(c) = cell
                    && let Some(children) = &c.children
                {
                    cell = None;
                    for c in children.iter().filter(|c| !c.sections.is_empty()) {
                        if compare_end(store, &v, c.sample.last().expect("a value"))? == 0 {
                            cell = Some(c);
                            break;
                        }
                    }
                }
                at.extend(exact_end(&v)?);
            }
            if cell.is_some() && at.len() == single.values.len() {
                continue;
            }
            out.push(single);
            if at.len() == single.values.len() {
                let env = self.values(store, &at, at.len())?;
                let own: Vec<Condition> = case.given.iter().chain(&piece.given).map(|g| g.condition).collect();
                if conditions_hold(store, &own, &env)? && !rows_hold_at(store, problem, &env)? {
                    return self.refute(store, &at, "the answer holds a point where the rows are false");
                }
            }
        }
        Ok(out)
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
    let (tail, split) = match system_order(store, problem, claimed)? {
        Order::Given => (problem.targets.clone(), problem.parameters.len()),
        Order::Own(order, reach) => (order, problem.parameters.len() + reach),
        Order::None => return Ok(false),
    };
    // The letters in the order of their polynomials, never their names (W3a, owner's decision 17), ranked by the
    // projection the proof starts from: the rows and the answer's own polynomials.
    let mut beside = |s: &mut ExpressionStore, names: &[String], n: usize| -> Res<Option<Vec<RPoly>>> {
        Ok(Answer::read(s, problem, (names, split), claimed)?
            .map(|(_, polys)| polys.all.iter().map(|p| raise(p, names.len(), n)).collect()))
    };
    // The ranking has a cap of its own; where it stops there, the rows alone rank the orders, still never the names.
    let mut names = match store.capped(RANK_CAP, |s| letter_order_with(s, problem, &tail, &mut beside))? {
        Some(order) => order,
        None => letter_order(store, problem, &tail)?,
    };
    names.extend(tail);
    match store.capped(PROOF_CAP, |s| prove_within(s, problem, claimed, (&names, split))) {
        Ok(r) => Ok(r == Some(true)),
        Err(e) if e.code == Code::NotChecked => Ok(false),
        Err(e) => Err(e),
    }
}

/// The order of the unknowns a proof walks in.
enum Order {
    /// As the problem gives them: regions, points and intervals.
    Given,
    /// A system's own, with the number of unknowns up to its pieces' last condition.
    Own(Vec<String>, usize),
    /// A system whose pieces need different ones.
    None,
}

fn system_order(store: &mut ExpressionStore, problem: &RelationProblem, claimed: &SolutionSet) -> Res<Order> {
    let sets: Vec<&SolutionSet> = match claimed {
        SolutionSet::CaseTree(cases) => cases.iter().map(|c| &c.set).collect(),
        other => vec![other],
    };
    if problem.targets.len() < 2 || sets.iter().all(|s| cells_of(s).is_some()) {
        return Ok(Order::Given);
    }
    let mut pieces = Vec::new();
    for s in sets {
        match formulas_of(store, s, &problem.targets)? {
            Some(f) => pieces.extend(f),
            None => return Ok(Order::None),
        }
    }
    Ok(match order_of(store, &problem.targets, &pieces)? {
        Some((order, reach)) => Order::Own(order, reach),
        None => Order::None,
    })
}

fn prove_within(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    claimed: &SolutionSet,
    (names, split): (&[String], usize),
) -> Res<bool> {
    let Some(rows) = cad_problem(store, problem, names)? else {
        return Ok(false);
    };
    let Some((answer, polys)) = Answer::read(store, problem, (names, split), claimed)? else {
        return Ok(false);
    };
    let walk = Walk { answer: &answer };
    let settled = |s: &mut ExpressionStore, point: &[ExactValue]| -> Res<bool> {
        let over = walk.over(s, point, &mut true)?;
        Ok(walk.constant(&over, point.len()).is_some())
    };
    // The bound variables are the last levels: the answer's polynomials do not hold them.
    let raised = |list: &[RPoly]| -> Vec<RPoly> { list.iter().map(|p| raise(p, names.len(), rows.n)).collect() };
    let (mut beside, needed) = (Vec::new(), raised(&polys.all));
    for second in [false, true] {
        let settled = &settled;
        let d = decompose_beside(
            store,
            &rows,
            &Beside {
                polys: &beside,
                settled,
            },
        )?;
        let mut shown = true;
        let over = walk.start(store, &mut shown)?;
        walk.cell(store, &d.root, &over, &mut shown)?;
        let apart = walk.apart(store, problem, &d.root)?;
        if second || apart.is_empty() && (!shown || d.projection.holds(&mut store.ctx, &needed)?) {
            return Ok(shown && apart.is_empty());
        }
        beside.extend(needed.iter().cloned());
        beside.extend(apart.iter().flat_map(|p| raised(&p.polys)));
    }
    Ok(false)
}
