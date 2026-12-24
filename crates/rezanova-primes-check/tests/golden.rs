// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The golden cases, run natively: `run_case` must reproduce `golden/expected.txt` line by line, at both digit sizes.
//! `tools/primes-wasm-check.mjs` runs the same files through WebAssembly.

use rezanova_primes_check::run_case;

const CASES: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/golden/cases.txt"));
const EXPECTED: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/golden/expected.txt"));

#[test]
fn golden_matches() {
    assert!(CASES.lines().next().is_some(), "no golden cases");
    assert_eq!(
        CASES.lines().count(),
        EXPECTED.lines().count(),
        "cases.txt and expected.txt differ in length"
    );
    for (case, expected) in CASES.lines().zip(EXPECTED.lines()) {
        assert_eq!(run_case(case), expected, "case: {case}");
    }
}

#[test]
fn bad_lines_are_errors() {
    for (case, reason) in [
        ("", "unknown op"),
        ("nope 1", "unknown op"),
        ("rng 0 0 1", "missing number"),
        ("rng 0 0 1025 7", "count too large"),
        ("rng 0 0 1 -7", "bad number"),
        ("meter", "missing number"),
        ("meter 18446744073709551616", "bad number"),
        ("meter 1 2", "extra argument"),
    ] {
        assert_eq!(run_case(case), format!("error: {reason}\t0\t0"), "case: {case}");
    }
}
