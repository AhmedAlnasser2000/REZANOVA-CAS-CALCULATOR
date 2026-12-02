//! Native timing of chosen multiplication tiers for `tools/bigint-tune.mjs` (W0A-3 BIGINT2). Each argument is a
//! pair `kind,lower,higher,a_digits,b_digits` (kind 0 multiplies, 1 squares; tier codes as
//! `rezanova_bigint::tiers::ALL`). The two tiers run interleaved in seven rounds of equal-length batches (each batch
//! at least 10 ms), so slow drift of the host affects both alike; each line prints the pair, both tiers' median
//! nanoseconds per operation, and the median of the per-round ratios lower ÷ higher (above 1: the higher tier is
//! faster). A tier that cannot take the shape prints `null`.

use std::hint::black_box;
use std::time::Instant;

use rezanova_bigint::{BigInt, tiers};
use rezanova_bigint_check::operand;

fn batch(kind: u32, tier: tiers::Tier, a: &BigInt, b: &BigInt, reps: u32) -> Option<f64> {
    let t = Instant::now();
    for _ in 0..reps {
        let r = if kind == 0 {
            tiers::mul_with(tier, a, b)
        } else {
            tiers::sqr_with(tier, a)
        };
        black_box(r)?;
    }
    Some(t.elapsed().as_secs_f64() * 1e9 / f64::from(reps))
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

fn pair(kind: u32, lo: tiers::Tier, hi: tiers::Tier, a: &BigInt, b: &BigInt) -> Option<(f64, f64, f64)> {
    let mut reps = 1u32;
    while batch(kind, lo, a, b, reps)? * f64::from(reps) < 1e7 {
        reps *= 2;
    }
    let (mut l, mut h, mut r) = (Vec::new(), Vec::new(), Vec::new());
    for round in 0..7 {
        let (x, y) = if round % 2 == 0 {
            let x = batch(kind, lo, a, b, reps)?;
            (x, batch(kind, hi, a, b, reps)?)
        } else {
            let y = batch(kind, hi, a, b, reps)?;
            (batch(kind, lo, a, b, reps)?, y)
        };
        l.push(x);
        h.push(y);
        r.push(x / y);
    }
    Some((median(l), median(h), median(r)))
}

fn main() {
    for point in std::env::args().skip(1) {
        let v: Vec<u32> = point.split(',').filter_map(|x| x.parse().ok()).collect();
        let [kind, lo, hi, an, bn] = v[..] else {
            eprintln!("bad pair {point}");
            std::process::exit(2);
        };
        let (Some(lt), Some(ht)) = (tiers::from_code(lo), tiers::from_code(hi)) else {
            eprintln!("bad tier in {point}");
            std::process::exit(2);
        };
        let a = operand(an as usize, 0x9e37_79b9 ^ u64::from(an));
        let b = operand(bn as usize, 0x7f4a_7c15 ^ u64::from(bn));
        match pair(kind, lt, ht, &a, &b) {
            Some((x, y, r)) => println!("{point},{x:.1},{y:.1},{r:.4}"),
            None => println!("{point},null,null,null"),
        }
    }
}
