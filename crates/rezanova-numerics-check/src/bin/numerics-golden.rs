// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Writes `golden/expected.txt`, one result line per line of `golden/cases.txt`. Run it by hand after adding cases, and
//! read the difference before committing it: `cargo run -p rezanova-numerics-check --bin numerics-golden`.

use rezanova_numerics_check::run_case;
use std::path::Path;

fn main() -> std::io::Result<()> {
    let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("golden");
    let cases = std::fs::read_to_string(golden.join("cases.txt"))?;
    let mut expected = String::new();
    for case in cases.lines() {
        expected.push_str(&run_case(case));
        expected.push('\n');
    }
    std::fs::write(golden.join("expected.txt"), expected)
}
