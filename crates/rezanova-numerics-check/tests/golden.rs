// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The golden cases, run natively at both digit sizes. `tools/numerics-wasm-check.mjs` runs the same files through
//! WebAssembly.

use rezanova_numerics_check::run_case;

const CASES: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/golden/cases.txt"));
const EXPECTED: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/golden/expected.txt"));

#[test]
fn every_golden_case_matches() {
    assert!(!CASES.is_empty(), "no golden cases");
    assert_eq!(
        CASES.lines().count(),
        EXPECTED.lines().count(),
        "the two files differ in length"
    );
    for (case, expected) in CASES.lines().zip(EXPECTED.lines()) {
        assert_eq!(run_case(case), expected, "case: {case}");
    }
}

#[test]
fn known_answers() {
    // Written by hand, so the golden file cannot freeze a mistake.
    for (case, expected) in [
        ("version", "0\t0\t0"),
        ("words 0", "1\t0\t0"),
        ("words 64", "1\t0\t0"),
        ("words 65", "2\t0\t0"),
        ("size 0", "1\t0\t0"),
        ("size 18446744073709551615", "1\t0\t0"),
        ("size 18446744073709551616", "2\t0\t0"),
        ("size -18446744073709551616", "2\t0\t0"),
        ("count 3:1 4:2", "ok ok\t7\t3"),
        ("budget 10:4 7:4 3:0 1:0", "ok ok work\t0\t0"),
        ("budget 10:4 11:1 1:5 10:4", "work memory ok\t0\t0"),
        ("new 12 0", "3@2\t17\t1"),
        ("add 3@1 1@0", "7@0\t18\t2"),
        ("sub 3@1 6@0", "0@0\t18\t2"),
        ("mul -3@5 7@-9", "-21@-4\t17\t2"),
        ("cmp 1@1000000000000 3@0", "greater\t16\t0"),
        ("ratio 6 3", "1@1\t20\t4"),
        ("ratio 1 3", "none\t20\t4"),
        ("frac 5@-3", "5/8\t18\t2"),
        ("add 1@4000000000000000000 1@0", "range\t0\t0"),
    ] {
        assert_eq!(run_case(case), expected, "case: {case}");
    }
}

#[test]
fn bad_lines_are_errors() {
    for case in [
        "",
        "nope",
        "version 1",
        "words",
        "words -1",
        "words 1 2",
        "words 18446744073709551616",
        "size",
        "size x",
        "size 1 2",
        "count 3",
        "count 3:",
        "count 3:1:2",
        "budget",
        "budget 1",
        "budget 1:2 x:1",
    ] {
        assert!(run_case(case).starts_with("error: "), "case: {case}");
    }
}
