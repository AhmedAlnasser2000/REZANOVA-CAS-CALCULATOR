// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Writes `golden/expected.txt`: one [`run_case`] result line per line of `golden/cases.txt`. Run it by hand, natively
//! with 64-bit digits, after adding cases: `cargo run -p rezanova-primes-check --bin primes-golden`.

use rezanova_primes_check::run_case;
use std::path::Path;

fn main() -> std::io::Result<()> {
    let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("golden");
    let cases = std::fs::read_to_string(golden.join("cases.txt"))?;
    let expected: String = cases.lines().map(|case| run_case(case) + "\n").collect();
    std::fs::write(golden.join("expected.txt"), expected)
}
