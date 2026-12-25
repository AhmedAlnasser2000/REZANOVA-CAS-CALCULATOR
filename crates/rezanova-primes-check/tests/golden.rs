// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The golden cases, run natively: `run_case` must reproduce `golden/expected.txt` line by line, at both digit sizes.
//! `tools/primes-wasm-check.mjs` runs the same files through WebAssembly.

use rezanova_primes::Certificate;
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
        // A mistyped case line would otherwise be pinned as its own error.
        assert!(!expected.starts_with("error:"), "case: {case}");
        assert_eq!(run_case(case), expected, "case: {case}");
    }
}

#[test]
fn certificates_read_back_and_check() {
    // `prove` writes a certificate that `check` accepts; changing any one of its numbers makes it invalid.
    let proved = run_case("prove 18446744073709551557");
    let text = proved.split('\t').next().unwrap().strip_prefix("prime ").unwrap();
    assert_eq!(run_case(&format!("check {text}")), "valid\t0\t0");
    for (from, to) in [
        (" 13 ", " 4 "),
        ("^2 ", "^3 "),
        ("547^1", "557^1"),
        ("1557 2 ", "1559 2 "),
    ] {
        let forged = text.replacen(from, to, 1);
        assert_ne!(forged, text, "{from}");
        assert_eq!(run_case(&format!("check {forged}")), "invalid\t0\t0", "{forged}");
    }
    // Text that is no certificate is invalid, not an error.
    for case in [
        "check",
        "check ",
        "check rezanova-primes certificate v1",
        "check 7",
        "check |",
    ] {
        assert_eq!(run_case(case), "invalid\t0\t0", "{case}");
    }
}

/// Each version 2 `check` case is a certificate's text, so that its `invalid` is the checker's word and not the
/// reader's. (Version 1's cases include texts that must not read.)
#[test]
fn check_cases_read() {
    let mut cases = 0;
    for case in CASES.lines().filter_map(|case| case.strip_prefix("check ")) {
        if case.starts_with("rezanova-primes certificate v2") {
            assert!(Certificate::from_text(&case.replace(" | ", "\n")).is_some(), "{case}");
            cases += 1;
        }
    }
    assert_eq!(cases, 20);
}

#[test]
fn bad_lines_are_errors() {
    // The largest count `rng` takes, and the smallest.
    for case in ["rng 0 0 1024 7", "rng 0 0 0 7"] {
        assert!(!run_case(case).starts_with("error:"), "case: {case}");
    }
    for (case, reason) in [
        ("", "unknown op"),
        ("nope 1", "unknown op"),
        ("rng 0 0 1", "missing number"),
        ("rng 0 0 1025 7", "count too large"),
        ("rng 0 0 1 -7", "bad number"),
        ("meter", "missing number"),
        ("meter 18446744073709551616", "bad number"),
        ("meter 1 2", "extra argument"),
        ("isprime64", "missing number"),
        ("isprime64 18446744073709551616", "bad number"),
        ("isprime64 -3", "bad number"),
        ("isprime64 7 8", "extra argument"),
        ("isprime128 340282366920938463463374607431768211456", "bad number"),
        ("isprime128 1 2", "extra argument"),
        ("next64", "missing number"),
        ("next64 1 2", "extra argument"),
        ("prev64 18446744073709551616", "bad number"),
        ("count 1", "missing number"),
        ("count 1 2 3", "extra argument"),
        ("count 0 1000001", "range too wide"),
        ("factor64", "missing number"),
        ("factor64 18446744073709551616", "bad number"),
        ("factor64 -1", "bad number"),
        ("factor64 6 7", "extra argument"),
        ("factor128", "missing number"),
        ("factor128 340282366920938463463374607431768211456", "bad number"),
        ("factor128 6 7", "extra argument"),
        ("prove", "missing number"),
        ("prove 340282366920938463463374607431768211456", "bad number"),
        ("prove -7", "bad number"),
        ("prove 7 8", "extra argument"),
        ("isprime_big", "missing number"),
        ("isprime_big 0x11", "bad number"),
        ("isprime_big 7 8", "extra argument"),
        ("prove_big", "missing number"),
        ("prove_big 7 8", "extra argument"),
        ("prove_bases 340282366920938463463374607431768211456", "bad number"),
        ("prove_bases 7 8", "extra argument"),
        ("pari_out", "bad certificate"),
        ("pari_out 23", "bad certificate"),
    ] {
        assert_eq!(run_case(case), format!("error: {reason}\t0\t0"), "case: {case}");
    }
}
