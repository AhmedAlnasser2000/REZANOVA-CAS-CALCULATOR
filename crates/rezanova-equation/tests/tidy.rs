// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tidying over every recorded problem (EQUATION-TIDY2): the shorter answer is proven to say the same, agrees with the
//! first at exact values inside every case, and does not change when it is tidied again.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use rezanova_contract::json::{Json, parse};
use rezanova_equation::core::decide::decide_equation;
use rezanova_equation::core::execution::Ctx;
use rezanova_equation::core::parameters::assume::{assume_outcome, assumption_condition};
use rezanova_equation::core::parameters::prover::{Held, can_hold};
use rezanova_equation::core::parameters::same_cases::says_the_same;
use rezanova_equation::core::parameters::specialize::instantiate;
use rezanova_equation::core::parameters::verify::{cases_of, same_set};
use rezanova_equation::core::representation::expression::ExpressionStore;
use rezanova_equation::core::representation::solution_set::EquationOutcome;
use rezanova_equation::core::tidy::shorter_cases;
use rezanova_equation::new_equation::types::read_request;
use rezanova_equation::service::input::lower_equation;

/// What one request shows, or `None` when it has no solution set.
fn look(request: &Json) -> Option<Vec<String>> {
    let read = read_request(request)?;
    let mut s = ExpressionStore::new(Ctx::new(read.work, read.allocation));
    let l = lower_equation(&mut s, &read).ok()?;
    let full = decide_equation(&mut s, &l.problem).ok()?;
    let answer = assume_outcome(&mut s, &l.problem, &l.assumptions, &full).ok()?.outcome;
    if !matches!(answer, EquationOutcome::Solved { .. }) {
        return None;
    }
    let mut wrong = Vec::new();
    let domain = l.problem.domain;
    let given: Vec<_> = l
        .assumptions
        .iter()
        .map(|r| assumption_condition(&mut s, r).unwrap())
        .collect();
    let before = cases_of(&answer, &l.problem.targets).ok()?;
    let new = shorter_cases(&mut s, domain, &given, &before).unwrap();
    match says_the_same(&mut s, domain, &given, &before, &new.cases, &new.leads_to) {
        Ok(true) => {}
        other => wrong.push(format!(
            "not proven the same ({other:?})\n  {before:?}\n  {:?}",
            new.cases
        )),
    }
    for (i, (old, to)) in before.iter().zip(&new.leads_to).enumerate() {
        let mut all = given.clone();
        all.extend(old.conditions.iter().copied());
        let Held::At(mut values) = can_hold(&mut s, &all, domain).unwrap() else {
            continue;
        };
        let Some(k) = *to else {
            wrong.push(format!("case {i} can hold and is gone"));
            continue;
        };
        for (n, p) in l.problem.parameters.iter().enumerate() {
            if !values.contains_key(p) {
                values.insert(p.clone(), s.integer(n as u64 + 2).unwrap());
            }
        }
        let a = instantiate(&mut s, &old.set, &values, domain).unwrap();
        let b = instantiate(&mut s, &new.cases[k].set, &values, domain).unwrap();
        if let (Some(a), Some(b)) = (&a, &b) {
            if !same_set(&mut s, a, b).unwrap() {
                wrong.push(format!("case {i} differs at {values:?}"));
            }
        } else if a.is_some() != b.is_some() {
            wrong.push(format!("case {i} has a value in one form only"));
        }
    }
    let again = shorter_cases(&mut s, domain, &given, &new.cases).unwrap();
    if format!("{:?}", again.cases) != format!("{:?}", new.cases) {
        wrong.push("tidying twice changes it".to_string());
    }
    Some(wrong)
}

#[test]
#[ignore = "runs optimised, in the vectors lane (tools/run-rust-core.mjs)"]
fn tidying_says_the_same_everywhere() {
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
    let (next, answered) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let failures = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some(request) = requests.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let Some(wrong) = look(request) else { continue };
                    answered.fetch_add(1, Ordering::Relaxed);
                    if !wrong.is_empty() {
                        let rows = request.get("rows").map(Json::to_text).unwrap_or_default();
                        failures.lock().unwrap().push(format!("{rows}: {}", wrong.join("; ")));
                    }
                }
            });
        }
    });
    let failures = failures.into_inner().unwrap();
    println!("{} answers of {} requests", answered.into_inner(), requests.len());
    assert!(
        failures.is_empty(),
        "{} answers:\n{}",
        failures.len(),
        failures.iter().take(40).cloned().collect::<Vec<_>>().join("\n")
    );
}
