// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W0C-1 benchmark, native side (`tools/equation-port/bench/run.mjs` runs it): each selected vector of a parity file
//! through `rezanova_equation::harness::run_line` (this crate's own floats), best of 3 timed passes after a warm-up
//! pass. Writes `name<TAB>ms` lines. Timing is for this tool only; the engine never reads a clock.
//!   cargo run --release -p rezanova-equation --example bench -- <vectors.tsv> <op> <out.tsv>

use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [file, op, out] = args.as_slice() else {
        panic!("usage: bench <vectors.tsv> <op> <out.tsv>");
    };
    let text = std::fs::read_to_string(file).expect("the vector file is readable");
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| l.split('\t').nth(1) == Some(op.as_str()))
        .collect();
    let mut best = vec![f64::INFINITY; lines.len()];
    for pass in 0..4 {
        for (i, line) in lines.iter().enumerate() {
            let t0 = Instant::now();
            rezanova_equation::harness::run_line(line).expect("the vector runs");
            let ms = t0.elapsed().as_secs_f64() * 1000.0;
            if pass > 0 {
                best[i] = best[i].min(ms);
            }
        }
    }
    let mut text = String::new();
    for (line, ms) in lines.iter().zip(&best) {
        text += &format!("{}\t{ms:.4}\n", line.split('\t').next().unwrap_or(""));
    }
    std::fs::write(out, text).expect("the output is writable");
}
