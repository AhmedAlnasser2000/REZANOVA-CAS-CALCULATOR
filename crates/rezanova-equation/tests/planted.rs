// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! EQUATION-CHECK1 (docs/architecture/equation/check1-spec.md §7): wrong answers against the real checker. Every right
//! answer of the Equation benchmark, and of the problems in `vectors/planted-requests.jsonl` (several letters, regions,
//! assumptions), is changed in one place at a time: an end, point, condition, value or constraint moved by 1/1000 up or
//! down; a bracket or a strict sign flipped; a point, interval, cell, piece or case left out; two cases' sets exchanged.
//!
//! The rule: no wrong answer may come back `Proven`. A change can give another right answer, such as a condition left
//! out that the others imply, or a case that never holds: one that comes back `Proven` must say the same as the right
//! answer at every point of a grid. How many still come back `Tested` is pinned per problem in `vectors/planted.tsv`
//! with the right answer's own evidence, so every change of either is seen and reviewed.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use rezanova_bigint::BigInt;
use rezanova_contract::json::{Json, parse};
use rezanova_equation::core::algebra::rational::{Rational, r_add, r_multiply, rational};
use rezanova_equation::core::cad::verify::contains;
use rezanova_equation::core::decide::{decide_equation, verify_equation_outcome};
use rezanova_equation::core::evidence::Evidence;
use rezanova_equation::core::execution::{Ctx, Res};
use rezanova_equation::core::parameters::assume::{assume_outcome, assumption_condition, verify_assumed_outcome};
use rezanova_equation::core::parameters::prover::{all_hold, samples_of_one};
use rezanova_equation::core::parameters::specialize::instantiate;
use rezanova_equation::core::parameters::verify::{Values, same_set};
use rezanova_equation::core::representation::enclosure::{Enclosed, enclose};
use rezanova_equation::core::representation::evaluate::ExactValue;
use rezanova_equation::core::representation::expression::{ExprId, ExpressionStore, Node};
use rezanova_equation::core::representation::relation::{Condition, ConditionKind, Domain, Relation, RelationProblem};
use rezanova_equation::core::representation::solution_set::{
    Case, Endpoint, EquationOutcome, PointValue, RegionCell, SolutionSet, set_key, value_expression,
};
use rezanova_equation::new_equation::types::read_request;
use rezanova_equation::service::input::lower_equation;

const CASES: &str = include_str!("../../../benchmarks/equation/cases.jsonl");
const REQUESTS: &str = include_str!("../../../benchmarks/equation/requests.jsonl");
const OWN: &str = include_str!("vectors/planted-requests.jsonl");
const PINNED: &str = include_str!("vectors/planted.tsv");

/// The work the solver may take for a problem to be used here.
const DECIDE_CAP: u64 = 50_000_000;
/// The work one check of a changed answer may take. A check that stops accepts nothing.
const CHECK_CAP: u64 = 60_000_000;
/// The work the check of a right answer with other letter names may take: above the checker's own limits, so that a
/// longer proof is not read as a weaker answer.
const RENAMED_CHECK_CAP: u64 = 400_000_000;

/// The changes of a set, one at a time: the walk counts the places a change can be made at and makes the `at`-th.
struct Change<'s> {
    store: &'s mut ExpressionStore,
    at: usize,
    seen: usize,
    what: Option<String>,
}

impl Change<'_> {
    /// Whether this place is the one to change.
    fn here(&mut self, what: &str) -> bool {
        self.seen += 1;
        if self.seen - 1 == self.at {
            self.what = Some(what.to_string());
            return true;
        }
        false
    }

    fn moved(&mut self, e: ExprId, up: bool) -> ExprId {
        let ctx = &mut self.store.ctx;
        let d = rational(ctx, BigInt::from(if up { 1 } else { -1 }), BigInt::from(1000)).expect("a rational");
        let d = self.store.number(d).expect("a number");
        self.store.add(&[e, d]).expect("a sum")
    }

    fn value(&mut self, v: &mut PointValue, name: &str) {
        for up in [true, false] {
            let e = match v {
                PointValue::Rational(q) => self.store.number(q.clone()).expect("a number"),
                PointValue::Expression(e) => *e,
                PointValue::Algebraic { form: Some(f), .. } => *f,
                PointValue::Algebraic { root, form: None } => self.store.algebraic(root).expect("a root"),
                PointValue::Root(r) => {
                    // The next root in place of this one.
                    if up && self.here(&format!("{name}: the next root")) {
                        r.index += 1;
                        return;
                    }
                    continue;
                }
            };
            if self.here(&format!("{name} {}1/1000", if up { "+" } else { "-" })) {
                let m = self.moved(e, up);
                *v = match self.store.node(m) {
                    Node::Number(q) => PointValue::Rational(q.clone()),
                    _ => PointValue::Expression(m),
                };
                return;
            }
        }
    }

    fn end(&mut self, e: &mut Endpoint, closed: &mut bool, name: &str) {
        let Endpoint::Value(v) = e else { return };
        self.value(v, name);
        if self.here(&format!("{name}: the bracket")) {
            *closed = !*closed;
        }
    }

    fn condition(&mut self, c: &mut Condition, name: &str) {
        for up in [true, false] {
            if self.here(&format!("{name} {:?} {}1/1000", c.kind, if up { "+" } else { "-" })) {
                c.expr = self.moved(c.expr, up);
                return;
            }
        }
        let flipped = match c.kind {
            ConditionKind::Positive => ConditionKind::Nonnegative,
            ConditionKind::Nonnegative => ConditionKind::Positive,
            _ => return,
        };
        if self.here(&format!("{name} {:?}: the sign", c.kind)) {
            c.kind = flipped;
        }
    }

    fn expression(&mut self, e: &mut ExprId, name: &str) {
        for up in [true, false] {
            if self.here(&format!("{name} {}1/1000", if up { "+" } else { "-" })) {
                *e = self.moved(*e, up);
                return;
            }
        }
    }

    /// One of several parts left out.
    fn without<T>(&mut self, list: &mut Vec<T>, name: &str) {
        if list.len() < 2 {
            return;
        }
        for i in 0..list.len() {
            if self.here(&format!("{name} left out")) {
                list.remove(i);
                return;
            }
        }
    }

    fn cells(&mut self, cells: &mut Vec<RegionCell>, level: usize) {
        self.without(cells, "a cell");
        for c in cells {
            let point = matches!((&c.lo, &c.hi), (Endpoint::Value(a), Endpoint::Value(b)) if format!("{a:?}") == format!("{b:?}"));
            if !point {
                self.end(&mut c.lo, &mut c.lo_closed, &format!("lower end {level}"));
                self.end(&mut c.hi, &mut c.hi_closed, &format!("upper end {level}"));
            }
            if let Some(children) = &mut c.children {
                self.cells(children, level + 1);
            }
        }
    }

    fn set(&mut self, set: &mut SolutionSet) {
        match set {
            SolutionSet::Finite { points, .. } => {
                self.without(points, "a point");
                for p in points {
                    for v in p {
                        self.value(v, "a point");
                    }
                }
            }
            SolutionSet::Cofinite { except, .. } => {
                self.without(except, "an excluded point");
                for p in except {
                    for v in p {
                        self.value(v, "an excluded point");
                    }
                }
            }
            SolutionSet::Intervals { intervals, .. } => {
                self.without(intervals, "an interval");
                for i in intervals {
                    let point = matches!((&i.lo, &i.hi), (Endpoint::Value(a), Endpoint::Value(b)) if format!("{a:?}") == format!("{b:?}"));
                    if !point {
                        self.end(&mut i.lo, &mut i.lo_closed, "a lower end");
                        self.end(&mut i.hi, &mut i.hi_closed, "an upper end");
                    }
                }
            }
            SolutionSet::Union(sets) => {
                self.without(sets, "a part");
                for s in sets {
                    self.set(s);
                }
            }
            SolutionSet::CaseTree(cases) => {
                self.without(cases, "a case");
                for i in 1..cases.len() {
                    let differ = format!("{:?}", cases[i].set) != format!("{:?}", cases[i - 1].set);
                    if differ && self.here("two cases exchanged") {
                        let other = cases[i - 1].set.clone();
                        cases[i - 1].set = std::mem::replace(&mut cases[i].set, other);
                        return;
                    }
                }
                for c in cases {
                    self.without(&mut c.conditions, "a case's condition");
                    for k in &mut c.conditions {
                        self.condition(k, "a case's condition");
                    }
                    self.set(&mut c.set);
                }
            }
            SolutionSet::PeriodicSet(p) => {
                self.without(&mut p.components, "a component");
                for i in &mut p.components {
                    self.end(&mut i.lo, &mut i.lo_closed, "a component's lower end");
                    self.end(&mut i.hi, &mut i.hi_closed, "a component's upper end");
                }
                self.value(&mut p.period, "the period");
            }
            SolutionSet::Periodic {
                values, constraints, ..
            } => {
                for v in values {
                    self.expression(v, "a family's value");
                }
                for c in constraints {
                    self.condition(c, "a family's constraint");
                }
            }
            SolutionSet::Parametric {
                values, constraints, ..
            } => {
                for v in values {
                    self.expression(v, "a piece's value");
                }
                self.without(constraints, "a piece's constraint");
                for c in constraints {
                    self.condition(c, "a piece's constraint");
                }
            }
            SolutionSet::IntervalFamily { lo, hi, .. } => {
                self.expression(lo, "a family's lower end");
                self.expression(hi, "a family's upper end");
            }
            SolutionSet::Cylindrical { cells, .. } => self.cells(cells, 1),
            SolutionSet::Truth(value) => {
                if self.here("the truth value") {
                    *value = !*value;
                }
            }
            SolutionSet::RootSet { poly, .. } => self.expression(poly, "the polynomial"),
            SolutionSet::ReducedForm(_) => {}
        }
    }
}

/// `set` with its `at`-th change and that change's name; `None` past the last one.
fn changed(store: &mut ExpressionStore, set: &SolutionSet, at: usize) -> Option<(String, SolutionSet)> {
    let mut out = set.clone();
    let mut c = Change {
        store,
        at,
        seen: 0,
        what: None,
    };
    c.set(&mut out);
    c.what.map(|w| (w, out))
}

struct Decided {
    store: ExpressionStore,
    problem: RelationProblem,
    assumptions: Vec<Relation>,
    full: EquationOutcome,
    outcome: EquationOutcome,
}

/// The request decided as the page decides it, within `work`.
fn decided(request: &Json, work: u64) -> Option<Decided> {
    let request = read_request(request)?;
    let mut store = ExpressionStore::new(Ctx::new(work, u64::MAX / 4));
    let lowered = lower_equation(&mut store, &request).ok()?;
    let full = decide_equation(&mut store, &lowered.problem).ok()?;
    let outcome = assume_outcome(&mut store, &lowered.problem, &lowered.assumptions, &full)
        .ok()?
        .outcome;
    if !matches!(outcome, EquationOutcome::Solved { .. } | EquationOutcome::Empty { .. }) {
        return None;
    }
    Some(Decided {
        store,
        problem: lowered.problem,
        assumptions: lowered.assumptions,
        full,
        outcome,
    })
}

impl Decided {
    /// The page's check of `outcome`; `None` when it stops at the cap.
    fn check(&mut self, outcome: &EquationOutcome) -> Option<Res<Evidence>> {
        self.check_within(outcome, CHECK_CAP)
    }

    fn check_within(&mut self, outcome: &EquationOutcome, cap: u64) -> Option<Res<Evidence>> {
        let (problem, assumptions, full) = (&self.problem, &self.assumptions, &self.full);
        self.store
            .capped(cap, |s| {
                let r = if assumptions.is_empty() {
                    verify_equation_outcome(s, problem, outcome)
                } else {
                    verify_equation_outcome(s, problem, full)
                        .and_then(|a| Ok(a.and(verify_assumed_outcome(s, problem, assumptions, full, outcome)?)))
                };
                match r {
                    Err(e) if matches!(e.code, rezanova_equation::core::execution::Code::Resource(_)) => Err(e),
                    other => Ok(other),
                }
            })
            .expect("no stop of the whole run")
    }
}

/// The values each parameter takes when two answers are compared, with the zeros of this file's own coefficients.
const GRID: [(i64, i64); 8] = [(0, 1), (1, 1), (-1, 1), (2, 1), (5, 1), (-3, 1), (1, 2), (3, 5)];

impl Decided {
    /// Whether two answers say the same wherever the assumptions hold, on the grid (its first 4,096 points): some case
    /// holds, and the set of each case that holds is the other answer's.
    fn say_the_same(&mut self, a: &SolutionSet, b: &SolutionSet) -> bool {
        if self.problem.targets.len() > 1 && self.problem.parameters.is_empty() {
            return match a {
                SolutionSet::Cylindrical { .. } => self.hold_the_same_points(a, b),
                _ => self.have_the_same_solutions(a, b),
            };
        }
        let (s, domain) = (&mut self.store, self.problem.domain);
        let given: Vec<Condition> = self
            .assumptions
            .iter()
            .map(|r| assumption_condition(s, r).expect("a condition"))
            .collect();
        let letters = &self.problem.parameters;
        let points = GRID.len().saturating_pow(letters.len() as u32).min(4096);
        for i in 0..points {
            let mut values = Values::new();
            let mut rest = i;
            for l in letters {
                let (n, d) = GRID[rest % GRID.len()];
                values.insert(l.clone(), s.fraction(n, d).expect("a number"));
                rest /= GRID.len();
            }
            if all_hold(s, &given, &values, domain).expect("a sign") != Some(true) {
                continue;
            }
            let mut raw = Vec::new();
            for answer in [a, b] {
                let before = raw.len();
                let cases = match answer {
                    SolutionSet::CaseTree(cases) => cases.clone(),
                    other => vec![Case {
                        conditions: Vec::new(),
                        set: other.clone(),
                    }],
                };
                for c in cases {
                    if all_hold(s, &c.conditions, &values, domain).expect("a sign") == Some(true) {
                        raw.push(c.set);
                    }
                }
                if raw.len() == before {
                    return false;
                }
            }
            // The cases that hold have one stored set: it is the same whatever it says, also where it cannot be written
            // at these values (a region with letters, a root of a polynomial with letters).
            let keys: Vec<String> = raw.iter().map(|t| set_key(s, t).expect("a key")).collect();
            if keys[1..].iter().all(|k| *k == keys[0]) {
                continue;
            }
            let mut sets = Vec::new();
            for t in &raw {
                let Some(set) = instantiate(s, t, &values, domain).expect("a set") else {
                    return false;
                };
                sets.push(set);
            }
            if sets[1..]
                .iter()
                .any(|t| !same_set(s, &sets[0], t).expect("a comparison"))
            {
                return false;
            }
        }
        true
    }
}

impl Decided {
    /// Whether two regions of two unknowns, without parameters, hold the same points: for the first unknown the
    /// quarters from −3 to 3, the regions' own ends where they are exact, and points up to 3/2000 beside each end; for
    /// the second one the quarters, and the middle of every cell of either region.
    fn hold_the_same_points(&mut self, a: &SolutionSet, b: &SolutionSet) -> bool {
        let names = self.problem.targets.clone();
        if names.len() != 2 || !self.problem.parameters.is_empty() {
            return false;
        }
        let s = &mut self.store;
        let number = |s: &mut ExpressionStore, n: i64, d: i64| {
            rational(&mut s.ctx, BigInt::from(n), BigInt::from(d)).expect("a rational")
        };
        let quarters: Vec<Rational> = (-12..=12).map(|k| number(s, k, 4)).collect();
        let mut first: Vec<ExactValue> = quarters.iter().cloned().map(ExactValue::Rational).collect();
        let mut cells = Vec::new();
        for set in [a, b] {
            let SolutionSet::Cylindrical { cells: own, .. } = set else {
                return false;
            };
            cells.extend(own);
        }
        for e in cells.iter().flat_map(|c| [&c.lo, &c.hi]) {
            match e {
                Endpoint::Value(PointValue::Algebraic { root, .. }) => {
                    first.push(ExactValue::Algebraic((**root).clone()));
                }
                Endpoint::Value(PointValue::Rational(q)) => first.push(ExactValue::Rational(q.clone())),
                _ => {}
            }
            if let Some(near) = near(s, e, None) {
                for k in -6..=6 {
                    let by = number(s, k, 4000);
                    first.push(ExactValue::Rational(r_add(&mut s.ctx, &near, &by).expect("a sum")));
                }
            }
        }
        for x in &first {
            let mut second = quarters.clone();
            for c in cells.iter().flat_map(|c| c.children.iter().flatten()) {
                if let (Some(lo), Some(hi)) = (
                    near(s, &c.lo, Some((&names[0], x))),
                    near(s, &c.hi, Some((&names[0], x))),
                ) {
                    let sum = r_add(&mut s.ctx, &lo, &hi).expect("a sum");
                    let half = number(s, 1, 2);
                    second.push(r_multiply(&mut s.ctx, &sum, &half).expect("a product"));
                }
            }
            for y in second {
                let point = [x.clone(), ExactValue::Rational(y)];
                // An end without a value there (√ of a negative number) is no answer at all.
                let [Ok(p), Ok(q)] = [a, b].map(|set| contains(s, &self.problem, set, &point, &names, 0)) else {
                    return false;
                };
                if p != q {
                    return false;
                }
            }
        }
        true
    }
}

/// A system's piece: its values, its free unknowns, and what restricts them. A point has no free unknown.
type SystemPiece = (Vec<ExprId>, Vec<String>, Vec<Condition>);

impl Decided {
    fn pieces(&mut self, set: &SolutionSet) -> Option<Vec<SystemPiece>> {
        let list = match set {
            SolutionSet::Union(sets) => sets.clone(),
            other => vec![other.clone()],
        };
        let mut out = Vec::new();
        for s in list {
            match s {
                SolutionSet::Finite { points, .. } => {
                    for p in points {
                        let values = p.iter().map(|v| value_expression(&mut self.store, v).expect("a value"));
                        out.push((values.collect(), Vec::new(), Vec::new()));
                    }
                }
                SolutionSet::Parametric {
                    values,
                    free_parameters,
                    constraints,
                    ..
                } => out.push((values, free_parameters, constraints)),
                _ => return None,
            }
        }
        Some(out)
    }

    /// Whether two answers of a system have the same solutions: points of every piece of each, at the exact values where
    /// its constraints change and at the halves from −2 to 2, must be solutions of the other.
    fn have_the_same_solutions(&mut self, a: &SolutionSet, b: &SolutionSet) -> bool {
        let (Some(a), Some(b)) = (self.pieces(a), self.pieces(b)) else {
            return false;
        };
        let targets = self.problem.targets.clone();
        for (of, other) in [(&a, &b), (&b, &a)] {
            for (values, free, constraints) in of {
                let mut choices: Vec<Values> = vec![Values::new()];
                for f in free {
                    let mut list: Vec<ExprId> =
                        (-4..=4).map(|k| self.store.fraction(k, 2).expect("a number")).collect();
                    if free.len() == 1 {
                        let exact = samples_of_one(&mut self.store, constraints, f, Domain::Real).expect("samples");
                        list.extend(exact.unwrap_or_default());
                    }
                    choices = choices
                        .iter()
                        .flat_map(|c| {
                            list.iter()
                                .map(|v| c.clone().into_iter().chain([(f.clone(), *v)]).collect())
                        })
                        .collect();
                }
                for at in choices {
                    let s = &mut self.store;
                    if all_hold(s, constraints, &at, Domain::Real).expect("a sign") != Some(true) {
                        continue;
                    }
                    let mut point = Values::new();
                    for (t, v) in targets.iter().zip(values) {
                        point.insert(t.clone(), s.substitute(*v, &at).expect("a value"));
                    }
                    let held = other.iter().any(|(values, _, constraints)| {
                        let mut all = constraints.clone();
                        for (t, v) in targets.iter().zip(values) {
                            let x = s.symbol(t).expect("an unknown");
                            all.push(Condition::binary(ConditionKind::Equal, x, *v));
                        }
                        all_hold(s, &all, &point, Domain::Real).expect("a sign") == Some(true)
                    });
                    if !held {
                        return false;
                    }
                }
            }
        }
        true
    }
}

/// A rational next to an end's value, within 2⁻⁶⁰, with the first unknown at x; `None` for an infinite end or one
/// without a value there.
fn near(s: &mut ExpressionStore, e: &Endpoint, at: Option<(&String, &ExactValue)>) -> Option<Rational> {
    let Endpoint::Value(v) = e else {
        return None;
    };
    let mut e = value_expression(s, v).ok()?;
    if let Some((name, x)) = at {
        let x = value_expression(s, &PointValue::from(x.clone())).ok()?;
        e = s.substitute(e, &BTreeMap::from([(name.clone(), x)])).ok()?;
    }
    match enclose(s, e, 64).ok()? {
        Enclosed::Bounds(b) => Some(b.lo),
        _ => None,
    }
}

/// The non-parked ordinary benchmark requests and this file's own, by id.
fn requests() -> Vec<(String, Json)> {
    let id = |j: &Json| j.get("id").and_then(Json::as_str).unwrap_or("").to_string();
    let lines = |t: &str| -> Vec<Json> {
        t.lines()
            .filter(|l| !l.is_empty())
            .map(|l| parse(l).expect("JSON"))
            .collect()
    };
    let stored: BTreeMap<String, Json> = lines(REQUESTS).into_iter().map(|j| (id(&j), j)).collect();
    let mut out = Vec::new();
    for case in lines(CASES) {
        if case.get("parked").is_none() && case.get("lane").is_none() {
            // Their right answers are proven; 184 changed points of degree 64 and 40 would each stop at the cap.
            if !["w2-fact-012", "w2-fact-013"].contains(&id(&case).as_str()) {
                out.push((id(&case), stored[&id(&case)].clone()));
            }
        }
    }
    out.extend(lines(OWN).into_iter().map(|j| (id(&j), j)));
    out
}

#[test]
#[ignore = "runs optimised, in the vectors lane (tools/run-rust-core.mjs)"]
fn no_changed_answer_is_proven() {
    let only = std::env::var("REZANOVA_PLANTED_ONLY").ok();
    let list: Vec<_> = requests()
        .into_iter()
        .filter(|(id, _)| only.as_ref().is_none_or(|o| o.split(',').any(|p| id.starts_with(p))))
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let rows = std::sync::Mutex::new(Vec::new());
    let workers = std::thread::available_parallelism().map_or(1, usize::from).min(8);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some((id, line)) = list.get(i) else { break };
                    let row = one(id, line);
                    rows.lock().expect("no panic").push((i, row));
                }
            });
        }
    });
    let mut rows = rows.into_inner().expect("no panic");
    rows.sort_by_key(|(i, _)| *i);
    let (mut table, mut detail, mut proven) = (String::new(), String::new(), Vec::new());
    for (_, r) in rows.into_iter().filter_map(|(i, r)| r.map(|r| (i, r))) {
        let _ = writeln!(table, "{}", r.line);
        detail.push_str(&r.detail);
        proven.extend(r.proven);
    }
    if let Ok(path) = std::env::var("REZANOVA_PLANTED_REPORT") {
        std::fs::write(path, format!("{table}\n{detail}")).expect("the report is writable");
    }
    assert!(proven.is_empty(), "wrong answers proven:\n{}", proven.join("\n"));
    if only.is_none() {
        assert_eq!(
            table.trim(),
            PINNED.trim(),
            "the pinned evidence changed: review it, then pin it"
        );
    }
}

struct Row {
    /// id, the right answer's evidence, changes made, refused, proven as another right answer, stopped, tested.
    line: String,
    detail: String,
    proven: Vec<String>,
}

fn one(id: &str, line: &Json) -> Option<Row> {
    // The problems that take longer are left out; the others run again without that limit, for their many checks.
    decided(line.get("request")?, DECIDE_CAP)?;
    let mut d = decided(line.get("request")?, u64::MAX / 4)?;
    let outcome = d.outcome.clone();
    let own = match d.check(&outcome) {
        None => "stopped".to_string(),
        Some(Ok(e)) => format!("{e:?}").to_lowercase(),
        Some(Err(e)) => format!("{:?}: {}", e.code, e.reason),
    };
    let EquationOutcome::Solved { set, proof } = &outcome else {
        return matches!(outcome, EquationOutcome::Empty { .. }).then(|| Row {
            line: format!("{id}\t{own}\t0\t0\t0\t0\t0"),
            detail: String::new(),
            proven: Vec::new(),
        });
    };
    let (mut made, mut refused, mut stopped, mut tested, mut same) = (0, 0, 0, 0, 0);
    let (mut detail, mut proven) = (String::new(), Vec::new());
    while let Some((what, wrong)) = changed(&mut d.store, set, made) {
        made += 1;
        let other = wrong.clone();
        let wrong = EquationOutcome::Solved {
            set: wrong,
            proof: proof.clone(),
        };
        match d.check(&wrong) {
            None => stopped += 1,
            Some(Err(_)) => refused += 1,
            Some(Ok(Evidence::Tested)) => {
                tested += 1;
                let _ = writeln!(detail, "{id}: {what}");
            }
            Some(Ok(Evidence::Proven)) if d.say_the_same(set, &other) => same += 1,
            Some(Ok(Evidence::Proven)) => proven.push(format!("{id}: {what}")),
        }
    }
    Some(Row {
        line: format!("{id}\t{own}\t{made}\t{refused}\t{same}\t{stopped}\t{tested}"),
        detail,
        proven,
    })
}

/// `request` with every letter renamed by `to`. A row's letters stay in alphabetical order, as the page sends them.
fn renamed(request: &Json, to: &BTreeMap<String, String>) -> Json {
    // The first entry of a row's list is an operation, never a letter.
    fn math(j: &Json, to: &BTreeMap<String, String>) -> Json {
        match j {
            Json::String(s) => Json::String(to.get(s).unwrap_or(s).clone()),
            Json::Array(a) => Json::Array(
                a.iter()
                    .enumerate()
                    .map(|(i, x)| if i == 0 { x.clone() } else { math(x, to) })
                    .collect(),
            ),
            other => other.clone(),
        }
    }
    fn names(j: &Json, to: &BTreeMap<String, String>, sorted: bool) -> Json {
        let mut list: Vec<&str> = j.as_array().unwrap_or(&[]).iter().filter_map(Json::as_str).collect();
        for n in &mut list {
            *n = to.get(*n).map_or(*n, String::as_str);
        }
        if sorted {
            list.sort_unstable();
        }
        Json::Array(list.into_iter().map(Json::str).collect())
    }
    let field = |k: &str, v: &Json| match (k, v) {
        ("rows", Json::Array(rows)) => Json::Array(
            rows.iter()
                .map(|row| match row {
                    Json::Object(fields) => Json::Object(
                        fields
                            .iter()
                            .map(|(k, v)| match k.as_str() {
                                "json" => (k.clone(), math(v, to)),
                                "symbols" => (k.clone(), names(v, to, true)),
                                _ => (k.clone(), v.clone()),
                            })
                            .collect(),
                    ),
                    other => other.clone(),
                })
                .collect(),
        ),
        ("targets", v) => names(v, to, false),
        _ => v.clone(),
    };
    let Json::Object(fields) = request else {
        return request.clone();
    };
    // The page's own record of the problem names the letters too, and is not needed to solve it. The typed text stays:
    // a request needs it, and solving never reads it.
    let kept = fields.iter().filter(|(k, _)| k != "problem");
    Json::Object(kept.map(|(k, v)| (k.clone(), field(k, v))).collect())
}

/// The problems whose answer is less strongly proven under other names, with the renaming and what the check says then:
/// a limit of the solver, never a wrong answer. plant-k1 left the list with the conditions as signs, and related-c2
/// (x³ + ax² + bx + c = 0) when the letters took the order of their polynomials instead of their names (W3a, owner's
/// decision 17). The unknowns still enter the decomposition in the order of their names: vxy + ux² + x = 0,
/// uy² + x² = 0 is proven for (x, y) and only tested when y comes first.
const NAMES_MATTER: [(&str, &str, &str); 1] = [("w3-par-024", "moved on", "Tested")];

/// An answer does not depend on what the letters are called (check1-spec.md §7). Every problem with two letters or
/// more is solved again with its letters in reverse order, and with each letter moved on by one. It must be answered
/// within the same limit, and as strongly proven: a proof is of the whole answer, so the answers are the same. The one in
/// `NAMES_MATTER` must say what the list says: when it is proven, it leaves the list.
#[test]
#[ignore = "runs optimised, in the vectors lane (tools/run-rust-core.mjs)"]
fn letter_names_do_not_change_an_answer() {
    let list = requests();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let (tried, wrong) = (
        std::sync::atomic::AtomicUsize::new(0),
        std::sync::Mutex::new(Vec::new()),
    );
    let evidence = |request: &Json| {
        // Decided within the limit, then again without it: the check has a limit of its own.
        decided(request, DECIDE_CAP)?;
        let mut d = decided(request, u64::MAX / 4)?;
        let outcome = d.outcome.clone();
        Some(match d.check_within(&outcome, RENAMED_CHECK_CAP) {
            None => "stopped".to_string(),
            Some(Ok(e)) => format!("{e:?}"),
            Some(Err(e)) => format!("refused: {}", e.reason),
        })
    };
    let workers = std::thread::available_parallelism().map_or(1, usize::from).min(8);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some((id, line)) = list.get(i) else { break };
                    let Some(request) = line.get("request") else { continue };
                    let Some(d) = decided(request, DECIDE_CAP) else {
                        continue;
                    };
                    let mut letters: Vec<String> =
                        d.problem.targets.iter().chain(&d.problem.parameters).cloned().collect();
                    letters.sort_unstable();
                    let n = letters.len();
                    if n < 2 {
                        continue;
                    }
                    drop(d);
                    let own = evidence(request);
                    type Order = fn(usize, usize) -> usize;
                    let orders: [(&str, Order); 2] = [("reversed", |i, n| n - 1 - i), ("moved on", |i, n| (i + 1) % n)];
                    for (what, order) in orders {
                        let to = (0..n)
                            .map(|i| (letters[i].clone(), letters[order(i, n)].clone()))
                            .collect();
                        tried.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let got = evidence(&renamed(request, &to));
                        let known = NAMES_MATTER.iter().find(|(p, w, _)| *p == id.as_str() && *w == what);
                        if known.map_or(got != own, |(_, _, says)| got.as_deref() != Some(says)) {
                            wrong
                                .lock()
                                .expect("no panic")
                                .push(format!("{id}, letters {what}: {got:?}, was {own:?}"));
                        }
                    }
                }
            });
        }
    });
    let mut wrong = wrong.into_inner().expect("no panic");
    wrong.sort();
    let tried = tried.into_inner();
    assert!(tried > 100, "only {tried} renamed problems");
    assert!(wrong.is_empty(), "{} of {tried}:\n{}", wrong.len(), wrong.join("\n"));
}
