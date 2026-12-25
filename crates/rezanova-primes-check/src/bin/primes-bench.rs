// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Native timings for the PRIMES1 speed targets (spec §6) and for each splitting method alone by bit band. Run by
//! hand only, never in CI, from `crates/`:
//!
//! ```text
//! cargo run --release -p rezanova-primes-check --bin primes-bench [-- options]
//! cargo run --release -p rezanova-primes-check --features bench --bin primes-bench -- --methods
//! ```
//!
//! Options: `--sets a,b,…` (of `isprime64`, `semi64`, `rand64`, `prove64`, `semi96`, `semi128`, `prove32`; all by
//! default), `--rows N` (rows sampled from each frozen file, spread evenly), `--samples K` (7 by default),
//! `--stat min|median` (how an input's samples are reduced; `min` by default) and `--methods` (each method alone by
//! bit band; needs the `bench` feature).
//!
//! Each input is timed `K` times, in K rounds over all the inputs of a set (interleaved, so a slow moment of the
//! machine spreads over the inputs instead of falling on one); an input's time is the smallest of its K samples with
//! `--stat min` (the default) and the median of them with `--stat median`. The smallest is the better estimate on a
//! shared machine, where a slow moment can only add: the throughput of this one drifts by up to 1.7× over minutes,
//! which the median of a run cannot see through. The table gives the median and the 90th percentile of those times
//! over the set's inputs, each sample including one `Instant` read; the header states that read's cost and a
//! calibration figure (a fixed dependent-multiply loop), so that two runs can be compared.
//!
//! The inputs are rows of the frozen data files in `rezanova-primes/tests/data/`; the per-method inputs are
//! semiprimes drawn from a fixed ChaCha stream. Floating point appears only in this report.

use rezanova_primes::{Counting, Unmetered, factor_u64, factor_u128, is_prime_u64, prove_u64};
use std::hint::black_box;
use std::path::Path;
use std::time::Instant;

/// Rows per set when `--rows` is not given: (set, rows).
const DEFAULT_ROWS: [(&str, usize); 7] = [
    ("isprime64", 5000),
    ("semi64", 2000),
    ("rand64", 2000),
    ("prove64", 1000),
    ("semi96", 100),
    ("semi128", 30),
    ("prove32", 1000),
];

/// The spec §6 target of each set, for the report.
fn target(set: &str) -> &'static str {
    match set {
        "isprime64" => "< 1 µs",
        "semi64" => "≈ 40 µs",
        "rand64" => "< 20 µs",
        "prove64" => "< 30 µs",
        _ => "measured",
    }
}

/// What a set times.
fn describe(set: &str) -> &'static str {
    match set {
        "isprime64" => "`is_prime_u64`, random odd 64-bit (u64-random)",
        "semi64" => "`factor_u64`, 64-bit semiprimes (u64-semiprimes)",
        "rand64" => "`factor_u64`, random odd 64-bit (u64-random)",
        "prove64" => "`prove_u64`, 64-bit primes (u128-semiprimes' factors, u64-random's primes)",
        "semi96" => "`factor_u128`, 96-bit semiprimes (u96-semiprimes)",
        "semi128" => "`factor_u128`, 128-bit semiprimes (u128-semiprimes)",
        "prove32" => "`prove_u64`, 32-bit primes (u64-semiprimes' factors)",
        _ => "?",
    }
}

struct Options {
    sets: Vec<String>,
    rows: Option<usize>,
    samples: usize,
    methods: bool,
    /// Whether an input's time is the smallest of its samples rather than their median.
    smallest: bool,
}

fn options() -> Options {
    let mut o = Options {
        sets: DEFAULT_ROWS.iter().map(|(s, _)| (*s).to_string()).collect(),
        rows: None,
        samples: 7,
        methods: false,
        smallest: true,
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let value = || args.get(i + 1).cloned().unwrap_or_default();
        match args[i].as_str() {
            "--sets" => {
                o.sets = value().split(',').map(str::to_string).collect();
                i += 1;
            }
            "--rows" => {
                o.rows = value().parse().ok();
                i += 1;
            }
            "--samples" => {
                o.samples = value().parse().unwrap_or(7).max(1);
                i += 1;
            }
            "--methods" => o.methods = true,
            "--stat" => {
                o.smallest = value() != "median";
                i += 1;
            }
            "--no-targets" => o.sets.clear(),
            other => eprintln!("primes-bench: ignoring {other}"),
        }
        i += 1;
    }
    o
}

/// A frozen data file's lines.
fn data(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../rezanova-primes/tests/data")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// `rows` items spread evenly over `all`.
fn spread<T: Clone>(all: &[T], rows: usize) -> Vec<T> {
    let step = (all.len() / rows.max(1)).max(1);
    all.iter().step_by(step).take(rows).cloned().collect()
}

/// Column `col` of every line, parsed.
fn column(text: &str, col: usize) -> Vec<u128> {
    text.lines()
        .map(|l| l.split('\t').nth(col).unwrap().parse().unwrap())
        .collect()
}

/// The inputs of a set.
fn inputs(set: &str, rows: usize) -> Vec<u128> {
    match set {
        "isprime64" | "rand64" => spread(&column(&data("u64-random.tsv"), 0), rows),
        "semi64" => spread(&column(&data("u64-semiprimes.tsv"), 0), rows),
        "prove64" => {
            let semis = data("u128-semiprimes.tsv");
            let random = data("u64-random.tsv");
            let mut primes: Vec<u128> = column(&semis, 1).into_iter().chain(column(&semis, 2)).collect();
            primes.extend(
                random
                    .lines()
                    .filter(|l| l.split('\t').nth(1) == Some("1"))
                    .map(|l| l.split('\t').next().unwrap().parse::<u128>().unwrap()),
            );
            spread(&primes, rows)
        }
        "semi96" => spread(&column(&data("u96-semiprimes.tsv"), 0), rows),
        "prove32" => spread(&column(&data("u64-semiprimes.tsv"), 1), rows),
        "semi128" => spread(&column(&data("u128-semiprimes.tsv"), 0), rows),
        _ => Vec::new(),
    }
}

/// Runs one input of a set; returns the counted work when `meter` counts.
fn run(set: &str, n: u128, counting: bool) -> u64 {
    let mut c = Counting::default();
    let mut u = Unmetered;
    let m: &mut dyn rezanova_primes::Meter = if counting { &mut c } else { &mut u };
    match set {
        "isprime64" => {
            black_box(is_prime_u64(n as u64, m));
        }
        "semi64" | "rand64" => {
            black_box(factor_u64(n as u64, m));
        }
        "prove64" | "prove32" => {
            black_box(prove_u64(n as u64, m));
        }
        _ => {
            black_box(factor_u128(n, m));
        }
    }
    c.work
}

/// Each input's time in ns over `samples` interleaved rounds: the smallest sample, or their median.
fn time_inputs<T>(items: &[T], samples: usize, smallest: bool, mut f: impl FnMut(&T)) -> Vec<f64> {
    let mut times = vec![Vec::with_capacity(samples); items.len()];
    for _ in 0..samples {
        for (i, item) in items.iter().enumerate() {
            let start = Instant::now();
            f(item);
            times[i].push(start.elapsed().as_nanos() as f64);
        }
    }
    times
        .into_iter()
        .map(|mut t| {
            if smallest {
                quantile(&mut t, 0.0)
            } else {
                median(&mut t)
            }
        })
        .collect()
}

/// A fixed dependent-multiply loop, as a figure for this run's speed in ns per 1,000 multiplications.
fn calibration() -> f64 {
    let rounds = 200_000u64;
    let mut best = f64::MAX;
    for _ in 0..5 {
        let mut x = black_box(0x1234_5678_9abc_def1u64);
        let start = Instant::now();
        for _ in 0..rounds {
            x = x.wrapping_mul(0x9e37_79b9_7f4a_7c15).rotate_left(23) ^ 0x5851_f42d_4c95_7f2d;
        }
        black_box(x);
        best = best.min(start.elapsed().as_nanos() as f64 / (rounds as f64 / 1000.0));
    }
    best
}

fn median(v: &mut [f64]) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// The q-quantile (nearest rank) of `v`; q = 0 gives the smallest.
fn quantile(v: &mut [f64], q: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    let rank = ((q * v.len() as f64).ceil() as usize).clamp(1, v.len());
    v[rank - 1]
}

/// A duration for the table.
fn show(ns: f64) -> String {
    if ns < 1_000.0 {
        format!("{ns:.0} ns")
    } else if ns < 1_000_000.0 {
        format!("{:.1} µs", ns / 1e3)
    } else {
        format!("{:.2} ms", ns / 1e6)
    }
}

fn main() {
    let o = options();
    let mut overhead: Vec<f64> = (0..10_001)
        .map(|_| {
            let s = Instant::now();
            s.elapsed().as_nanos() as f64
        })
        .collect();
    println!(
        "primes-bench: {} samples per input, interleaved, taking the {} of them; one Instant read costs about {}, \
         and this run's calibration loop {:.0} ns per 1,000 dependent multiplications\n",
        o.samples,
        if o.smallest { "smallest" } else { "median" },
        show(median(&mut overhead)),
        calibration()
    );
    if !o.sets.is_empty() {
        println!("| Set | Rows | Median | p90 | Max | Median work | Target |");
        println!("|---|---:|---:|---:|---:|---:|---|");
    }
    for set in &o.sets {
        let default = DEFAULT_ROWS.iter().find(|(s, _)| s == set).map_or(100, |(_, r)| *r);
        let items = inputs(set, o.rows.unwrap_or(default));
        if items.is_empty() {
            eprintln!("primes-bench: unknown set {set}");
            continue;
        }
        let mut work: Vec<f64> = items.iter().map(|&n| run(set, n, true) as f64).collect();
        let mut t = time_inputs(&items, o.samples, o.smallest, |&n| {
            run(set, n, false);
        });
        println!(
            "| {} | {} | {} | {} | {} | {:.0} | {} |",
            describe(set),
            items.len(),
            show(median(&mut t)),
            show(quantile(&mut t, 0.9)),
            show(t.iter().copied().fold(0.0, f64::max)),
            median(&mut work),
            target(set)
        );
    }
    if o.methods {
        methods::report(o.samples);
    }
}

#[cfg(not(feature = "bench"))]
mod methods {
    pub fn report(_samples: usize) {
        eprintln!("primes-bench: --methods needs `--features bench`");
    }
}

#[cfg(feature = "bench")]
mod methods {
    use super::{median, quantile, show, time_inputs};
    use rezanova_primes::bench::{Probe, split};
    use rezanova_primes::{Stream, Unmetered, is_prime_u64};

    /// Semiprimes of `bits` bits whose smaller prime has `small` bits, from a fixed ChaCha stream.
    fn semiprimes(bits: u32, small: u32, count: usize) -> Vec<u128> {
        let mut s = Stream::new(&[u64::from(bits), u64::from(small)], 0, 0);
        let prime_from = |x: u64| (x | 1..).step_by(2).take(10_000).find(|&p| is_prime(p));
        let mut out = Vec::new();
        // Each draw keeps a product of exactly `bits` bits; a few draws are rejected.
        for _ in 0..count * 20 {
            if out.len() == count {
                break;
            }
            let p = prime_from((1 << (small - 1)) | s.below(1 << (small - 1)));
            let Some(p) = p else { continue };
            let lo = (1u128 << (bits - 1)).div_ceil(u128::from(p));
            let hi = ((1u128 << bits) - 1) / u128::from(p);
            let Ok(width) = u64::try_from(hi - lo) else { continue };
            let Some(q) = prime_from((lo as u64) + s.below(width.max(1))) else {
                continue;
            };
            let n = u128::from(p) * u128::from(q);
            if p != q && n >> (bits - 1) == 1 {
                out.push(n);
            }
        }
        out
    }

    fn is_prime(n: u64) -> bool {
        matches!(is_prime_u64(n, &mut Unmetered), rezanova_primes::Primality::Probable(_))
    }

    /// Bands of the per-method table, in bits.
    const BANDS: [u32; 11] = [24, 28, 32, 36, 40, 44, 48, 52, 56, 60, 64];

    /// Semiprimes per band and shape.
    const COUNT: usize = 100;

    pub fn report(samples: usize) {
        println!("\nEach method alone, unmetered, with the cascade's bounds; {COUNT} semiprimes per row.\n");
        println!("| Bits | Smaller prime | Method | Split | Median | p90 | Median runs or steps |");
        println!("|---:|---|---|---:|---:|---:|---:|");
        for bits in BANDS {
            for (shape, small) in [("half", bits / 2), ("third", bits / 3)] {
                let items = semiprimes(bits, small, COUNT);
                for probe in [Probe::Hart, Probe::Squfof, Probe::MicroEcm, Probe::Rho] {
                    if matches!(probe, Probe::Hart | Probe::Squfof) && bits > 62 {
                        continue;
                    }
                    let found = items.iter().filter(|&&n| split(probe, n).0.is_some()).count();
                    let mut effort: Vec<f64> = items
                        .iter()
                        .map(|&n| {
                            let (_, ledger) = split(probe, n);
                            ledger
                                .iter()
                                .map(|a| if a.runs > 1 { a.runs } else { a.params[1] })
                                .sum::<u64>() as f64
                        })
                        .collect();
                    let mut t = time_inputs(&items, samples, true, |&n| {
                        std::hint::black_box(split(probe, n));
                    });
                    println!(
                        "| {bits} | {shape} ({small} bits) | {probe:?} | {:.0} % | {} | {} | {:.0} |",
                        100.0 * found as f64 / items.len() as f64,
                        show(median(&mut t)),
                        show(quantile(&mut t, 0.9)),
                        median(&mut effort)
                    );
                }
            }
        }
    }
}
