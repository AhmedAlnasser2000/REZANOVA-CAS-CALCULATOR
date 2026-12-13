// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Depth 3 and depth 25 by the same code: the TypeScript suite's cases (`composition/depth.test.ts`), each decided
//! through the router, verified independently and described exactly.

use crate::core::execution::{Ctx, Stop};
use crate::core::representation::relation::Domain;
use crate::core::representation::solution_set::EquationOutcome;
use crate::core::test_support::{problem_in, real, store};

fn nest(f: &str, n: usize, inner: &str) -> String {
    (0..n).fold(inner.to_string(), |e, _| format!(r#"["{f}",{e}]"#))
}

fn ln_chain(n: usize) -> String {
    (0..n).fold(r#""x""#.to_string(), |e, _| format!(r#"["Ln",["Add",1,{e}]]"#))
}

fn asin_chain(n: usize) -> String {
    nest("Arcsin", n, r#"["Rational",1,10]"#)
}

fn eq(a: &str, b: &str) -> String {
    format!(r#"["Equal",{a},{b}]"#)
}

/// ln(1 + ln(1 + … ln(1 + x))) = 0 (an inversion chain).
#[test]
fn inversion_chains() {
    for n in [3, 25] {
        assert_eq!(real(&eq(&ln_chain(n), "0")), "{0}", "depth {n}");
    }
}

/// atan∘…∘atan(x) = atan∘…∘atan(2x − 1) (injective cancellation).
#[test]
fn injective_cancellation_chains() {
    for n in [3, 25] {
        let json = eq(
            &nest("Arctan", n, r#""x""#),
            &nest("Arctan", n, r#"["Add",["Multiply",2,"x"],-1]"#),
        );
        assert_eq!(real(&json), "{1}", "depth {n}");
    }
}

/// sin∘…∘sin(x) + x = 0 (the range engine).
#[test]
fn range_engine_chains() {
    for n in [3, 25] {
        let json = eq(&format!(r#"["Add",{},"x"]"#, nest("Sin", n, r#""x""#)), "0");
        assert_eq!(real(&json), "{0}", "depth {n}");
    }
}

/// sin∘…∘sin(x) = 1/10 (a periodic chain).
#[test]
fn periodic_chains() {
    for n in [3, 25] {
        let a = asin_chain(n);
        assert_eq!(
            real(&eq(&nest("Sin", n, r#""x""#), r#"["Rational",1,10]"#)),
            format!(r#"{{{a}, ["Add","Pi",["Multiply",-1,{a}]]}} + ["Multiply",2,"Pi"]ℤ"#),
            "depth {n}"
        );
    }
}

/// A typed work stop at depth 25, never a partial answer. Rust's tiny budget is in its own units, and reading the
/// depth-25 rows takes more than it, so the problem is read first and the decision given the tiny budget.
#[test]
fn reports_typed_work_stops_at_depth_25() {
    let json = eq(
        &nest("Arctan", 25, r#""x""#),
        &nest("Arctan", 25, r#"["Add",["Multiply",2,"x"],-1]"#),
    );
    let mut s = store();
    let problem = problem_in(&mut s, &json, Domain::Real, &["x"]);
    s.ctx = Ctx::new(1_000, 1_000_000_000);
    let outcome = crate::core::decide::decide_equation(&mut s, &problem).unwrap();
    assert!(
        matches!(outcome, EquationOutcome::Resource(Stop::Work)),
        "{}",
        outcome.kind()
    );
}
