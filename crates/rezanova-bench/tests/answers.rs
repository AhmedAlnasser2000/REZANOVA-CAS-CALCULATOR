// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Every case of `benchmarks/core/cases.json` gives the answer pinned in `benchmarks/core/answers.txt` (one line per
//! case: its id and the FNV-1a digest of its answer), with 64-bit and with 32-bit digits. The benchmark compares two
//! builds with each other; this test holds both to the recorded answers.

use rezanova_bench::{load_case, output, run_loaded};
use rezanova_contract::json::{Json, parse};

const CASES: &str = include_str!("../../../benchmarks/core/cases.json");
const ANSWERS: &str = include_str!("../../../benchmarks/core/answers.txt");

fn fnv1a64(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[test]
fn every_case_gives_its_pinned_answer() {
    let doc = parse(CASES).expect("cases.json is JSON");
    let cases = doc.get("cases").and_then(Json::as_array).expect("a case list");
    let mut got = String::new();
    for case in cases {
        let id = case.get("id").and_then(Json::as_str).expect("a case id");
        assert_eq!(load_case(case.to_text().as_bytes()), 0, "{id} loads");
        assert_eq!(run_loaded(), 0, "{id} runs");
        got.push_str(&format!("{id} {:016x}\n", fnv1a64(&output())));
    }
    assert_eq!(got, ANSWERS, "the answers changed");
}
