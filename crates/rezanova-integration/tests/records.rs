// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT1 G5 parity (PORT2 G5 for exponentials): every corpus problem in `vectors/records.tsv` and
//! `vectors/records-exp.tsv` (written by `tools/integration-port/records.ts` and `records-exp.ts` from the frozen
//! TypeScript referee) is solved through the contract, and its compared part must equal the referee's record byte for
//! byte.
//! - **Better than the referee:** where TypeScript stopped (`resource-limit`), a Rust antiderivative is accepted
//!   and counted; a Rust stop where TypeScript answered fails.
//! - **The same answer everywhere:** the FNV-1a digest of every full result (answer, readable form, proof and usage)
//!   is pinned in `vectors/records-digest.txt`; `tools/integration-port/wasm-parity.mjs` requires the same digest
//!   from the plain and SIMD WebAssembly builds, and the 32-bit digit test run gives it natively too.
//! - **Deep trees:** chains nested far past `MAX_DEPTH` solve (every walk is a loop over flat arrays). Their depths
//!   are pinned in the same file, as multiples of `MAX_DEPTH`, so the WebAssembly check runs the same chains.

use rezanova_input::MAX_DEPTH;
use rezanova_integration::contract::json::{JSON_BOUNDS, parse};
use rezanova_integration::contract::{compared_part, solve_json};

const RECORDS: &str = include_str!("vectors/records.tsv");
const EXP_RECORDS: &str = include_str!("vectors/records-exp.tsv");
const PINNED: &str = include_str!("vectors/records-digest.txt");

fn pinned(key: &str) -> &'static str {
    PINNED
        .lines()
        .find_map(|l| l.strip_prefix(key).and_then(|r| r.strip_prefix(' ')))
        .unwrap_or_else(|| panic!("no {key} in records-digest.txt"))
}

struct Fnv(u64);

impl Fnv {
    fn eat(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x100000001b3);
        }
    }
}

const STOP: &str =
    r#"{"contract":"rezanova-integration/result","version":1,"outcome":"error","error":{"code":"resource-limit"}}"#;

/// Solves every record's problem and compares its compared part with TypeScript's; then pins the digest of every
/// full result and the counts under `prefix`.
fn replay(records: &str, prefix: &str) {
    let mut hash = Fnv(0xcbf29ce484222325);
    let (mut identical, mut better, mut failures) = (0, Vec::new(), Vec::new());
    let answer = [
        r#""outcome":"antiderivative""#,
        r#""outcome":"exponential-antiderivative""#,
        r#""outcome":"non-elementary""#,
    ];
    for line in records.lines() {
        let [name, problem, expected] = line.split('\t').collect::<Vec<_>>()[..] else {
            panic!("layout: {line}")
        };
        let result = solve_json(problem);
        hash.eat(result.as_bytes());
        hash.eat(b"\n");
        let got = compared_part(&result).unwrap();
        if got == expected {
            identical += 1;
        } else if expected == STOP && answer.iter().any(|a| got.contains(a)) {
            better.push(name);
        } else {
            failures.push(format!("{name}:\n  rust       {got}\n  typescript {expected}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} mismatch(es):\n{}",
        failures.len(),
        failures.join("\n")
    );
    let digest = format!("{:016x}", hash.0);
    let counts = [
        ("problems", records.lines().count()),
        ("identical", identical),
        ("better", better.len()),
    ];
    assert_eq!(
        digest,
        pinned(&format!("{prefix}fnv1a64")),
        "the full results' digest changed (counts {counts:?}; better: {better:?})"
    );
    for (key, value) in counts {
        assert_eq!(value.to_string(), pinned(&format!("{prefix}{key}")), "{prefix}{key}");
    }
}

#[test]
fn rust_matches_the_typescript_referee_on_the_corpus() {
    replay(RECORDS, "");
}

#[test]
fn rust_matches_the_typescript_referee_on_the_exponential_corpus() {
    replay(EXP_RECORDS, "exp-");
}

fn chain(nodes: &[String], root: usize) -> String {
    format!(
        "{{\"contract\":\"rezanova-integration/problem\",\"version\":1,\"variable\":\"x\",\"nodes\":[{}],\"root\":{root},\"supplied\":[]}}",
        nodes.join(",")
    )
}

fn leading(result: &str) -> String {
    let doc = parse(
        result,
        rezanova_integration::contract::json::JsonBounds {
            bytes: usize::MAX,
            values: usize::MAX,
            ..JSON_BOUNDS
        },
    )
    .unwrap();
    let part = doc
        .get("answer")
        .and_then(|a| a.get("rationalPart"))
        .and_then(|r| r.get("n"))
        .unwrap_or_else(|| panic!("{result}"));
    part.as_array().unwrap().last().unwrap().as_str().unwrap().to_string()
}

#[test]
fn deep_chains_solve_far_past_the_nesting_bound() {
    let negations: usize = pinned("negations").parse().unwrap();
    let additions: usize = pinned("additions").parse().unwrap();
    assert_eq!(
        (negations, additions),
        (128 * MAX_DEPTH as usize, 32 * MAX_DEPTH as usize),
        "the pinned depths follow MAX_DEPTH"
    );
    let x = r#"{"q":{"n":["0","1"],"d":["1"]}}"#.to_string();

    // x negated `negations` times (an even count): ∫ x dx = x²/2.
    let mut nodes = vec![x.clone()];
    nodes.extend((0..negations).map(|i| format!("{{\"neg\":{i}}}")));
    assert_eq!(leading(&solve_json(&chain(&nodes, negations))), "1/2");

    // x + x + … + x, `additions` levels deep: ∫ (additions + 1)·x dx.
    let mut nodes = vec![x.clone()];
    for _ in 0..additions {
        let left = nodes.len() - 1;
        nodes.push(x.clone());
        nodes.push(format!("{{\"add\":[{left},{}]}}", left + 1));
    }
    assert_eq!(
        leading(&solve_json(&chain(&nodes, nodes.len() - 1))),
        format!("{}/2", additions + 1)
    );
}
