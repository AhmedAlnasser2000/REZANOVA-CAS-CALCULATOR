// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Native timing of chosen tiers for `tools/bigint-tune.mjs` (W0A-3 BIGINT2). Each argument is a pair
//! `kind,lower,higher,a_digits,b_digits` (kinds and tier codes as `rezanova_bigint_check::TierCase`). The two tiers
//! run interleaved in seven rounds of equal-length batches (each batch at least 10 ms), so slow drift of the host
//! affects both alike; each line prints the pair, both tiers' median nanoseconds per operation, the median of the
//! per-round ratios lower ÷ higher (above 1: the higher tier is faster), and their lower and upper quartiles (W0A-7
//! BIGINT3). A tier that cannot take the shape prints `null`.

use std::hint::black_box;
use std::time::Instant;

use rezanova_bigint_check::TierCase;

fn batch(case: &TierCase, reps: u32) -> Option<f64> {
    let t = Instant::now();
    for _ in 0..reps {
        black_box(case.run())?;
    }
    Some(t.elapsed().as_secs_f64() * 1e9 / f64::from(reps))
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// The lower and upper quartiles of seven values (the medians of the lower and upper three).
fn quartiles(mut v: Vec<f64>) -> (f64, f64) {
    v.sort_by(f64::total_cmp);
    (v[1], v[5])
}

fn pair(lo: &TierCase, hi: &TierCase) -> Option<(f64, f64, f64, f64, f64)> {
    hi.run()?;
    let mut reps = 1u32;
    while batch(lo, reps)? * f64::from(reps) < 1e7 {
        reps *= 2;
    }
    let (mut l, mut h, mut r) = (Vec::new(), Vec::new(), Vec::new());
    for round in 0..7 {
        let (x, y) = if round % 2 == 0 {
            let x = batch(lo, reps)?;
            (x, batch(hi, reps)?)
        } else {
            let y = batch(hi, reps)?;
            (batch(lo, reps)?, y)
        };
        l.push(x);
        h.push(y);
        r.push(x / y);
    }
    let (q1, q3) = quartiles(r.clone());
    Some((median(l), median(h), median(r), q1, q3))
}

fn main() {
    for point in std::env::args().skip(1) {
        let v: Vec<u32> = point.split(',').filter_map(|x| x.parse().ok()).collect();
        let [kind, lo, hi, an, bn] = v[..] else {
            eprintln!("bad pair {point}");
            std::process::exit(2);
        };
        let (Some(l), Some(h)) = (TierCase::new(kind, lo, an, bn), TierCase::new(kind, hi, an, bn)) else {
            eprintln!("bad tier in {point}");
            std::process::exit(2);
        };
        match pair(&l, &h) {
            Some((x, y, r, q1, q3)) => println!("{point},{x:.1},{y:.1},{r:.4},{q1:.4},{q3:.4}"),
            None => println!("{point},null,null,null,null,null"),
        }
    }
}
