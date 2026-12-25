// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tidying over every recorded problem (EQUATION-TIDY2): the shorter answer is proven to say the same, agrees with the
//! first at exact values inside every case, and does not change when it is tidied again.

use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use rezanova_contract::json::{Json, parse};
use rezanova_equation::core::decide::decide_equation;
use rezanova_equation::core::execution::Ctx;
use rezanova_equation::core::parameters::assume::{assume_outcome, assumption_condition};
use rezanova_equation::core::parameters::prover::{Held, can_hold};
use rezanova_equation::core::parameters::same_cases::says_the_same;
use rezanova_equation::core::parameters::specialize::instantiate;
use rezanova_equation::core::parameters::verify::{cases_of, same_set};
use rezanova_equation::core::representation::expression::ExpressionStore;
use rezanova_equation::core::representation::solution_set::{Case, EquationOutcome};
use rezanova_equation::core::tidy::shorter_cases;
use rezanova_equation::new_equation::types::read_request;
use rezanova_equation::service::input::lower_equation;
use rezanova_equation::service::service::execute_equation;

/// The most work that tidying one answer and proving it took.
static WORK: AtomicU64 = AtomicU64::new(0);

/// What is wrong with the tidied answer of one request, or `None` when it has no solution set.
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
    let start = s.ctx.usage().0;
    let new = shorter_cases(&mut s, domain, &given, &before).unwrap();
    let said = says_the_same(&mut s, domain, &given, &before, &new.cases, &new.leads_to);
    WORK.fetch_max(s.ctx.usage().0 - start, Ordering::Relaxed);
    // An answer with constants beside letters (W3a task 4) was made shorter while the constants were letters. The
    // comparison knows nothing of e but e > 0, so it cannot prove that (2 − e)(b − d) ≠ 0 is b ≠ d; the answer is then
    // shown as it is. Only that is allowed: every other check below holds for these answers too.
    let beside_constants = matches!(&full, EquationOutcome::Solved { proof, .. } if proof.beside_constants);
    match said {
        Ok(true) => {}
        Ok(false) if beside_constants => {}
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
    for (k, case) in new.cases.iter().enumerate() {
        let mut all = given.clone();
        all.extend(case.conditions.iter().copied());
        if matches!(can_hold(&mut s, &all, domain).unwrap(), Held::Never) {
            wrong.push(format!("new case {k} can never hold"));
        }
    }
    // The order in which the conditions are written does not matter.
    let turned: Vec<Case> = before
        .iter()
        .map(|c| Case {
            conditions: c.conditions.iter().rev().copied().collect(),
            set: c.set.clone(),
        })
        .collect();
    let turned = shorter_cases(&mut s, domain, &given, &turned).unwrap();
    let written = |cases: &[Case]| -> Vec<String> {
        let one = |c: &Case| {
            let mut all: Vec<String> = c.conditions.iter().map(|c| format!("{c:?}")).collect();
            all.sort();
            format!("{all:?} {:?}", c.set)
        };
        cases.iter().map(one).collect()
    };
    if written(&turned.cases) != written(&new.cases) {
        wrong.push(format!(
            "another order gives another answer\n  {:?}\n  {:?}",
            written(&new.cases),
            written(&turned.cases)
        ));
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
    println!(
        "{} answers of {} requests, the most work {}",
        answered.into_inner(),
        requests.len(),
        WORK.load(Ordering::Relaxed)
    );
    assert!(
        failures.is_empty(),
        "{} answers:\n{}",
        failures.len(),
        failures.iter().take(40).cloned().collect::<Vec<_>>().join("\n")
    );
}

/// The problems whose answers were graded "weaker form" on 2026-12-24, and (x − a)(x − b) = c, as they read now (the
/// spec's §3).
const LETTERS: &[(&str, &[&str])] = &[
    (
        "letters-002",
        &[
            "If F = 0 and Gmn = 0:",
            "  All real numbers except 0",
            "If F = 0 and Gmn ≠ 0:",
            "  No solution",
            "If F ≠ 0 and Gmn = 0:",
            "  No solution",
            "If FGmn < 0:",
            "  No solution",
            "If FGmn > 0:",
            "  r = -√(FGmn)/F",
            "  r = √(FGmn)/F",
        ],
    ),
    (
        "letters-003",
        &[
            "If b^2 - r^2 = 0:",
            "  x = a",
            "If r^2 - b^2 > 0:",
            "  x = a + √(r^2 - b^2)",
            "  x = a - √(r^2 - b^2)",
            "If b^2 - r^2 > 0:",
            "  No solution",
        ],
    ),
    (
        "letters-005",
        &[
            "If k ≠ 0 and m(a - g) = 0:",
            "  v = 0",
            "If k = 0 and m(a - g) = 0:",
            "  All real numbers",
            "If k = 0 and m(a - g) ≠ 0:",
            "  No solution",
            "If km(a - g) > 0:",
            "  No solution",
            "If km(g - a) > 0:",
            "  v = -√(gkm - akm)/k",
            "  v = √(gkm - akm)/k",
        ],
    ),
    (
        "letters-006",
        &[
            "If u = f and u ≠ 0:",
            "  No solution",
            "If f = 0 and u ≠ 0:",
            "  No solution",
            "If u = 0:",
            "  No solution",
            "If f ≠ 0 and u ≠ f and u ≠ 0:",
            "  v = fu/(u - f)",
        ],
    ),
    (
        "letters-007",
        &[
            "If E = ghm and m ≠ 0:",
            "  v = 0",
            "If E = 0 and m = 0:",
            "  All real numbers",
            "If E ≠ 0 and m = 0:",
            "  No solution",
            "If m(E - ghm) > 0:",
            "  v = √(2Em - 2ghm^2)/m",
            "  v = -√(2Em - 2ghm^2)/m",
            "If m(ghm - E) > 0:",
            "  No solution",
        ],
    ),
    (
        "letters-009",
        &[
            "If b = a and c = 0:",
            "  All real numbers",
            "If b = a and c ≠ 0:",
            "  No solution",
            "If b ≠ a and c = 0:",
            "  x = 0",
            "If c(a - b) > 0:",
            "  x = √(ac - bc)/(a - b)",
            "  x = -√(ac - bc)/(a - b)",
            "If c(b - a) > 0:",
            "  No solution",
        ],
    ),
    (
        "letters-010",
        &[
            "If c = -(a - b)^2/4:",
            "  x = (a + b)/2",
            "If c < -(a - b)^2/4:",
            "  No solution",
            "If c > -(a - b)^2/4:",
            "  x = (a + b + √(a^2 - 2ab + b^2 + 4c))/2",
            "  x = (a + b - √(a^2 - 2ab + b^2 + 4c))/2",
        ],
    ),
    (
        "letters-011",
        &[
            "If a = 0 and c ≤ -b:",
            "  No solution",
            "If a = 0 and c > -b:",
            "  All real numbers",
            "If a < 0 and c = -b:",
            "  All real numbers except 0",
            "If a > 0 and c ≤ -b:",
            "  No solution",
            "If a < 0 and c > -b:",
            "  All real numbers",
            "If a > 0 and c > -b:",
            "  x ∈ (-√(ab + ac)/a, √(ab + ac)/a)",
            "If a < 0 and c < -b:",
            "  x ∈ (-∞, √(ab + ac)/a) ∪ (-√(ab + ac)/a, ∞)",
        ],
    ),
    (
        "letters-014",
        &[
            "If I = g(b^2 + cv) and q = 0 and kT ≠ 0:",
            "  All real numbers",
            "If I ≠ g(b^2 + cv) and q = 0 and kT ≠ 0:",
            "  No solution",
            "If kT = 0:",
            "  No solution",
            "If I = g(b^2 + cv) and J = 0 and q ≠ 0 and kT ≠ 0:",
            "  All real numbers",
            "If I ≠ g(b^2 + cv) and J = 0 and q ≠ 0 and kT ≠ 0:",
            "  No solution",
            "If J ≠ 0 and q ≠ 0 and kT ≠ 0 and J(b^2g + cgv - I - J) ≥ 0:",
            "  No solution",
            "If q ≠ 0 and J(I - b^2g - cgv + J) > 0 and kT ≠ 0:",
            "  V = kTln((I - b^2g - cgv + J)/J)/q",
        ],
    ),
];

#[test]
fn the_benchmark_answers_read_short() {
    let requests = include_str!("../../../benchmarks/equation/requests.jsonl");
    let mut met = 0;
    for line in requests.lines() {
        let case = parse(line).unwrap();
        let id = case.get("id").and_then(Json::as_str).unwrap();
        let Some((_, expected)) = LETTERS.iter().find(|(name, _)| *name == id) else {
            continue;
        };
        met += 1;
        let r = execute_equation(case.get("request").unwrap(), &mut |_| {});
        let exact = r.get("presentations").and_then(|p| p.get("exact"));
        let text = exact.and_then(|e| e.get("plainText")).and_then(Json::as_str).unwrap();
        assert_eq!(text.lines().collect::<Vec<_>>(), *expected, "{id}");
        let primary = r.get("document").and_then(|d| d.get("primary"));
        let status = primary
            .and_then(|p| p.get("provenance"))
            .and_then(|p| p.get("verification"));
        assert_eq!(status.and_then(Json::as_str), Some("independent"), "{id}");
    }
    assert_eq!(met, LETTERS.len());
}
