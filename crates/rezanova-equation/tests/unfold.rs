// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The checker's unfolding over every recorded problem (EQUATION-TIDY2 part 3): how many answers it proves, that it
//! refutes none of them, and that no spoiled answer is ever proven: a value left out, moved or added, k one step too early or too late, a case left out,
//! and two cases with their answers exchanged.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use rezanova_contract::json::{Json, parse};
use rezanova_equation::core::decide::decide_equation;
use rezanova_equation::core::execution::Ctx;
use rezanova_equation::core::parameters::prover::{Held, all_hold, can_hold};
use rezanova_equation::core::parameters::verify::{Values, cases_of};
use rezanova_equation::core::periodic::rectangular::complex_bounds;
use rezanova_equation::core::representation::enclosure::Bounds;
use rezanova_equation::core::representation::expression::{ExprId, ExpressionStore};
use rezanova_equation::core::representation::relation::{Condition, ConditionKind, Domain, RelationProblem};
use rezanova_equation::core::representation::solution_set::{
    Endpoint, EquationOutcome, Interval, PointValue, SolutionSet, value_expression,
};
use rezanova_equation::core::unfold::families::{digits, to_float};
use rezanova_equation::core::unfold::{Verdict, check};
use rezanova_equation::new_equation::types::read_request;
use rezanova_equation::service::input::lower_equation;

/// `v` + 1.
fn moved(s: &mut ExpressionStore, v: &PointValue) -> Option<PointValue> {
    let e = value_expression(s, v).ok()?;
    let one = s.integer(1).unwrap();
    Some(PointValue::Expression(s.add2(e, one).unwrap()))
}

/// An interval with one end moved by 1, or with one end taken in or left out.
fn spoiled_interval(s: &mut ExpressionStore, i: &Interval) -> Vec<Interval> {
    let mut out = Vec::new();
    if let Endpoint::Value(v) = &i.lo {
        out.push(Interval {
            lo_closed: !i.lo_closed,
            ..i.clone()
        });
        out.extend(moved(s, v).map(|v| Interval {
            lo: Endpoint::Value(v),
            ..i.clone()
        }));
    }
    if let Endpoint::Value(v) = &i.hi {
        out.push(Interval {
            hi_closed: !i.hi_closed,
            ..i.clone()
        });
        out.extend(moved(s, v).map(|v| Interval {
            hi: Endpoint::Value(v),
            ..i.clone()
        }));
    }
    out
}

/// A set spoiled in every way that fits its kind, each with a name. `k` bounds are moved by one.
fn spoiled(s: &mut ExpressionStore, set: &SolutionSet) -> Vec<(String, SolutionSet)> {
    let mut out = Vec::new();
    match set {
        SolutionSet::Finite { variables, points } => {
            let with = |points| SolutionSet::Finite {
                variables: variables.clone(),
                points,
            };
            for i in 0..points.len() {
                let mut less = points.clone();
                less.remove(i);
                out.push(("a value left out".to_string(), with(less)));
                if let Some(v) = moved(s, &points[i][0]) {
                    let mut other = points.clone();
                    other[i] = vec![v.clone()];
                    out.push(("a value moved".to_string(), with(other)));
                    let mut more = points.clone();
                    more.push(vec![v]);
                    out.push(("a value added".to_string(), with(more)));
                }
            }
            if points.is_empty() && variables.len() == 1 {
                let v = PointValue::Expression(s.fraction(355, 113).unwrap());
                out.push(("a value where there is none".to_string(), with(vec![vec![v]])));
            }
        }
        SolutionSet::Periodic {
            variables,
            values,
            integer_parameters,
            constraints,
        } => {
            let with = |values, constraints| SolutionSet::Periodic {
                variables: variables.clone(),
                values,
                integer_parameters: integer_parameters.clone(),
                constraints,
            };
            let one = s.integer(1).unwrap();
            let v = s.add2(values[0], one).unwrap();
            out.push(("a family moved".to_string(), with(vec![v], constraints.clone())));
            for (i, c) in constraints.iter().enumerate() {
                for step in [1, -1] {
                    let step = s.integer(step).unwrap();
                    let e = s.add2(c.expr, step).unwrap();
                    let mut other = constraints.clone();
                    other[i] = Condition { expr: e, ..*c };
                    out.push(("k one step off".to_string(), with(values.clone(), other)));
                }
                let mut less = constraints.clone();
                less.remove(i);
                out.push(("a condition on k left out".to_string(), with(values.clone(), less)));
            }
            let k = s.symbol(&integer_parameters[0]).unwrap();
            let mut more = constraints.clone();
            more.push(Condition::unary(ConditionKind::Nonzero, k));
            out.push(("k ≠ 0 added".to_string(), with(values.clone(), more)));
        }
        SolutionSet::PeriodicSet(p) => {
            for i in 0..p.components.len() {
                let mut other = p.clone();
                if let Endpoint::Value(v) = &p.components[i].lo
                    && let Some(v) = moved(s, v)
                {
                    other.components[i].lo = Endpoint::Value(v.clone());
                    other.components[i].hi = Endpoint::Value(v);
                    out.push(("a family moved".to_string(), SolutionSet::PeriodicSet(other)));
                }
                for changed in spoiled_interval(s, &p.components[i]) {
                    if p.components[i].lo_closed && p.components[i].hi_closed {
                        // A value, or an interval with both ends: moved above.
                        continue;
                    }
                    let mut other = p.clone();
                    other.components[i] = changed;
                    out.push(("an end changed".to_string(), SolutionSet::PeriodicSet(other)));
                }
                if p.components.len() > 1 {
                    let mut less = p.clone();
                    less.components.remove(i);
                    out.push(("a family left out".to_string(), SolutionSet::PeriodicSet(less)));
                }
            }
            let period = value_expression(s, &p.period).unwrap();
            let two = s.integer(2).unwrap();
            let mut double = p.clone();
            double.period = PointValue::Expression(s.mul2(two, period).unwrap());
            out.push(("twice the period".to_string(), SolutionSet::PeriodicSet(double)));
        }
        SolutionSet::Intervals { variables, intervals } => {
            let with = |intervals| SolutionSet::Intervals {
                variables: variables.clone(),
                intervals,
            };
            for i in 0..intervals.len() {
                if intervals.len() > 1 {
                    let mut less = intervals.clone();
                    less.remove(i);
                    out.push(("an interval left out".to_string(), with(less)));
                }
                for other in spoiled_interval(s, &intervals[i]) {
                    let mut list = intervals.clone();
                    list[i] = other;
                    out.push(("an end changed".to_string(), with(list)));
                }
            }
        }
        SolutionSet::IntervalFamily {
            variables,
            parameter,
            from,
            to,
            lo,
            hi,
            lo_closed,
            hi_closed,
        } => {
            let one = s.integer(1).unwrap();
            let (moved_lo, moved_hi) = (s.add2(*lo, one).unwrap(), s.add2(*hi, one).unwrap());
            let later = from.as_ref().map(|n| n + &rezanova_bigint::BigInt::ONE);
            let later_known = from.is_some();
            for (name, from, lo, hi, lo_closed, hi_closed) in [
                ("an end changed", from.clone(), *lo, *hi, !lo_closed, *hi_closed),
                ("an end changed", from.clone(), *lo, *hi, *lo_closed, !hi_closed),
                ("an end changed", from.clone(), moved_lo, *hi, *lo_closed, *hi_closed),
                ("an end changed", from.clone(), *lo, moved_hi, *lo_closed, *hi_closed),
                ("k one step off", later, *lo, *hi, *lo_closed, *hi_closed),
            ] {
                let family = SolutionSet::IntervalFamily {
                    variables: variables.clone(),
                    parameter: parameter.clone(),
                    from,
                    to: to.clone(),
                    lo,
                    hi,
                    lo_closed,
                    hi_closed,
                };
                if later_known || name != "k one step off" {
                    out.push((name.to_string(), family));
                }
            }
        }
        SolutionSet::Union(sets) => {
            for i in 0..sets.len() {
                let mut less = sets.clone();
                less.remove(i);
                out.push(("a part left out".to_string(), SolutionSet::Union(less)));
                for (name, other) in spoiled(s, &sets[i]) {
                    let mut with = sets.clone();
                    with[i] = other;
                    out.push((name, SolutionSet::Union(with)));
                }
            }
        }
        _ => {}
    }
    out
}

fn spoiled_outcomes(s: &mut ExpressionStore, o: &EquationOutcome) -> Vec<(String, EquationOutcome)> {
    let EquationOutcome::Solved { set, proof } = o else {
        return Vec::new();
    };
    let solved = |set| EquationOutcome::Solved {
        set,
        proof: proof.clone(),
    };
    let SolutionSet::CaseTree(cases) = set else {
        let list = spoiled(s, set);
        return list.into_iter().map(|(n, set)| (n, solved(set))).collect();
    };
    let mut out = Vec::new();
    for i in 0..cases.len() {
        let mut less = cases.clone();
        less.remove(i);
        out.push(("a case left out".to_string(), solved(SolutionSet::CaseTree(less))));
        for (name, set) in spoiled(s, &cases[i].set) {
            let mut with = cases.clone();
            with[i].set = set;
            out.push((name, solved(SolutionSet::CaseTree(with))));
        }
        for j in 0..i {
            let mut with = cases.clone();
            with[i].set = cases[j].set.clone();
            with[j].set = cases[i].set.clone();
            out.push(("two cases exchanged".to_string(), solved(SolutionSet::CaseTree(with))));
        }
    }
    out
}

type Number = (f64, f64);

/// The digits of a number, complex or not; none where it has no value. `None` where the digits do not tell it apart from
/// its neighbours, or a letter is left.
fn digits_of(s: &mut ExpressionStore, e: ExprId, domain: Domain) -> Option<Vec<Number>> {
    if !s.free_symbols(&[e]).ok()?.is_empty() {
        return None;
    }
    let found = if domain == Domain::Real {
        digits(s, e).ok()?.map(|d| (d, 0.0))
    } else {
        let middle = |b: &Bounds| f64::midpoint(to_float(&b.lo), to_float(&b.hi));
        let bounds = complex_bounds(s, e, 128).ok()?;
        bounds.map(|(re, im)| (middle(&re), middle(&im)))
    };
    match found {
        Some((re, im)) if re.hypot(im) > 1e6 => None,
        found => Some(found.into_iter().collect()),
    }
}

/// The members of a set at exact values of the letters, with k from −`far` to `far`, as digits. `None` for a set that is
/// not a list of values, or where the digits do not tell.
fn members(s: &mut ExpressionStore, set: &SolutionSet, at: &Values, far: i64, domain: Domain) -> Option<Vec<Number>> {
    let mut out = Vec::new();
    let mut push = |s: &mut ExpressionStore, e: ExprId, with: &Values| -> Option<()> {
        let e = s.substitute(e, with).ok()?;
        out.extend(digits_of(s, e, domain)?);
        Some(())
    };
    match set {
        SolutionSet::Finite { points, .. } => {
            for p in points {
                let e = value_expression(s, &p[0]).ok()?;
                push(s, e, at)?;
            }
        }
        SolutionSet::Periodic {
            values,
            integer_parameters,
            constraints,
            ..
        } => {
            for k in -far..=far {
                let mut with = at.clone();
                with.insert(integer_parameters[0].clone(), s.integer(k).unwrap());
                if all_hold(s, constraints, &with, domain).ok()? == Some(true) {
                    push(s, values[0], &with)?;
                }
            }
        }
        SolutionSet::PeriodicSet(p) => {
            let end = |s: &mut ExpressionStore, e: &Endpoint| match e {
                Endpoint::Value(v) => value_expression(s, v).ok().and_then(|v| digits(s, v).ok().flatten()),
                Endpoint::Infinity(sign) => Some(f64::from(*sign) * f64::INFINITY),
            };
            let (lo, hi) = (end(s, &p.range.lo)?, end(s, &p.range.hi)?);
            let period = value_expression(s, &p.period).ok()?;
            for c in &p.components {
                let Endpoint::Value(v) = &c.lo else { return None };
                let v = value_expression(s, v).ok()?;
                for k in -far..=far {
                    let k = s.integer(k).unwrap();
                    let turn = s.mul2(k, period).ok()?;
                    let e = s.add2(v, turn).ok()?;
                    push(s, e, at)?;
                }
            }
            out.retain(|d| d.0 > lo - 1e-9 && d.0 < hi + 1e-9);
        }
        SolutionSet::Union(sets) => {
            for set in sets {
                out.extend(members(s, set, at, far, domain)?);
            }
        }
        _ => return None,
    }
    Some(out)
}

/// Whether a spoiled answer happens to say the same, told by digits alone: at exact values of the letters inside each
/// case of the right answer, the two have the same members. k ≥ 0 for k ≥ 1 may only repeat a value, and a > 0 and
/// a < 0 may have the same families.
fn no_change(s: &mut ExpressionStore, p: &RelationProblem, before: &EquationOutcome, after: &EquationOutcome) -> bool {
    let domain = p.domain;
    let sides: Vec<ExprId> = p.relations.iter().flat_map(|r| [r.lhs, r.rhs]).collect();
    let letters = s.free_symbols(&sides).unwrap();
    let x = ["x".to_string()];
    let (a, b) = (cases_of(before, &x).unwrap(), cases_of(after, &x).unwrap());
    let mut compared = false;
    for case in &a {
        let Ok(Held::At(mut at)) = can_hold(s, &case.conditions, domain) else {
            continue;
        };
        for (i, letter) in letters.iter().enumerate() {
            let v = s.fraction(5 * i as i64 + 3, 7).unwrap();
            at.entry(letter.clone()).or_insert(v);
        }
        let mut there = Vec::new();
        for c in &b {
            if all_hold(s, &c.conditions, &at, domain).unwrap() == Some(true) {
                there.push(c.set.clone());
            }
        }
        // The very same set, such as every x.
        if there.len() == 1 && format!("{:?}", there[0]) == format!("{:?}", case.set) {
            compared = true;
            continue;
        }
        let there = SolutionSet::Union(there);
        for (one, other) in [(&case.set, &there), (&there, &case.set)] {
            let (Some(near), Some(far)) = (members(s, one, &at, 10, domain), members(s, other, &at, 40, domain)) else {
                return false;
            };
            let close = |d: Number, e: Number| (d.0 - e.0).hypot(d.1 - e.1) <= 1e-9 * d.0.hypot(d.1).max(1.0);
            if !near.iter().all(|d| far.iter().any(|e| close(*d, *e))) {
                return false;
            }
            compared |= !near.is_empty();
        }
    }
    compared
}

/// The spoiled answers of one request: how many, how many of them are refuted, and what went wrong.
#[derive(Default)]
struct Look {
    spoiled: usize,
    refuted: usize,
    failures: Vec<String>,
}

/// `None` where the answer itself is not proven here.
fn look(request: &Json) -> Option<Look> {
    let read = read_request(request)?;
    let mut s = ExpressionStore::new(Ctx::new(read.work, read.allocation));
    let l = lower_equation(&mut s, &read).ok()?;
    let o = decide_equation(&mut s, &l.problem).ok()?;
    if !matches!(o, EquationOutcome::Solved { .. } | EquationOutcome::Empty { .. }) {
        return None;
    }
    let mut look = Look::default();
    match check(&mut s, &l.problem, &o).unwrap() {
        Verdict::Proven => {}
        Verdict::Open(_) => return None,
        Verdict::Wrong(reason) => {
            let at = s.ctx.refutation().unwrap_or_default();
            look.failures
                .push(format!("the answer itself is refuted: {reason} ({at})"));
            return Some(look);
        }
    }
    for (name, bad) in spoiled_outcomes(&mut s, &o) {
        look.spoiled += 1;
        match check(&mut s, &l.problem, &bad).unwrap() {
            Verdict::Open(_) => {}
            Verdict::Proven => {
                if !no_change(&mut s, &l.problem, &o, &bad) {
                    look.failures.push(format!("{name}: proven"));
                }
            }
            Verdict::Wrong(_) => {
                look.refuted += 1;
                if no_change(&mut s, &l.problem, &o, &bad) {
                    look.failures.push(format!("{name}: refuted, but it says the same"));
                }
            }
        }
    }
    Some(look)
}

#[test]
#[ignore = "runs optimised, in the vectors lane (tools/run-rust-core.mjs)"]
fn no_spoiled_answer_is_proven() {
    let text = include_str!("vectors/responses.tsv");
    let mut seen = BTreeSet::new();
    let mut requests = Vec::new();
    for line in text.lines() {
        let Some(json) = line.split('\t').nth(2).and_then(|j| parse(j).ok()) else {
            continue;
        };
        let Some(request) = json.get("request") else { continue };
        let key = ["rows", "targets", "domain"].map(|k| request.get(k).map(Json::to_text));
        if seen.insert(key) {
            requests.push(request.clone());
        }
    }
    let next = AtomicUsize::new(0);
    let (proven, tried, refuted) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0));
    let failures = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some(request) = requests.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let Some(found) = look(request) else { continue };
                    proven.fetch_add(1, Ordering::Relaxed);
                    tried.fetch_add(found.spoiled, Ordering::Relaxed);
                    refuted.fetch_add(found.refuted, Ordering::Relaxed);
                    if !found.failures.is_empty() {
                        let rows = request.get("rows").map(Json::to_text).unwrap_or_default();
                        failures
                            .lock()
                            .unwrap()
                            .push(format!("{rows}: {}", found.failures.join("; ")));
                    }
                }
            });
        }
    });
    let failures = failures.into_inner().unwrap();
    println!(
        "{} answers proven of {} requests, {} spoiled ones, {} of them refuted",
        proven.into_inner(),
        requests.len(),
        tried.into_inner(),
        refuted.into_inner()
    );
    assert!(
        failures.is_empty(),
        "{} answers judged wrongly:\n{}",
        failures.len(),
        failures.iter().take(40).cloned().collect::<Vec<_>>().join("\n")
    );
}
