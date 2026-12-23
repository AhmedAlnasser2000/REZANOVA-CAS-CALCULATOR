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
use rezanova_equation::core::algebra::rational::rational;
use rezanova_equation::core::decide::{decide_equation, verify_equation_outcome};
use rezanova_equation::core::evidence::Evidence;
use rezanova_equation::core::execution::{Ctx, Res};
use rezanova_equation::core::parameters::assume::{assume_outcome, assumption_condition, verify_assumed_outcome};
use rezanova_equation::core::parameters::prover::all_hold;
use rezanova_equation::core::parameters::specialize::instantiate;
use rezanova_equation::core::parameters::verify::{Values, same_set};
use rezanova_equation::core::representation::expression::{ExprId, ExpressionStore, Node};
use rezanova_equation::core::representation::relation::{Condition, ConditionKind, Relation, RelationProblem};
use rezanova_equation::core::representation::solution_set::{
    Case, Endpoint, EquationOutcome, PointValue, RegionCell, SolutionSet,
};
use rezanova_equation::new_equation::types::read_request;
use rezanova_equation::service::input::lower_equation;

const CASES: &str = include_str!("../../../benchmarks/equation/cases.jsonl");
const REQUESTS: &str = include_str!("../../../benchmarks/equation/requests.jsonl");
const OWN: &str = include_str!("vectors/planted-requests.jsonl");
const PINNED: &str = include_str!("vectors/planted.tsv");

/// The work one check of a changed answer may take. A check that stops accepts nothing.
const CHECK_CAP: u64 = 60_000_000;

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

/// The request decided as the page decides it, without a work limit of its own.
fn decided(request: &Json) -> Option<Decided> {
    let request = read_request(request)?;
    let mut store = ExpressionStore::new(Ctx::unbounded());
    let lowered = lower_equation(&mut store, &request).ok()?;
    let full = decide_equation(&mut store, &lowered.problem).ok()?;
    let outcome = assume_outcome(&mut store, &lowered.problem, &lowered.assumptions, &full)
        .ok()?
        .outcome;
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
        let (problem, assumptions, full) = (&self.problem, &self.assumptions, &self.full);
        self.store
            .capped(CHECK_CAP, |s| {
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
            let mut sets = Vec::new();
            for answer in [a, b] {
                let before = sets.len();
                let cases = match answer {
                    SolutionSet::CaseTree(cases) => cases.clone(),
                    other => vec![Case {
                        conditions: Vec::new(),
                        set: other.clone(),
                    }],
                };
                for c in cases {
                    if all_hold(s, &c.conditions, &values, domain).expect("a sign") == Some(true) {
                        let Some(set) = instantiate(s, &c.set, &values, domain).expect("a set") else {
                            return false;
                        };
                        sets.push(set);
                    }
                }
                if sets.len() == before {
                    return false;
                }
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
            out.push((id(&case), stored[&id(&case)].clone()));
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
    let mut d = decided(line.get("request")?)?;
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
