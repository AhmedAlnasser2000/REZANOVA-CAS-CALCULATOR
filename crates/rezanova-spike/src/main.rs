//! `spike-native`: checks every selected spike case against TypeScript's output, then times it with the shared
//! protocol and prints one JSON result line per case. Usage:
//! `spike-native [--cases FILE] [--expected FILE] [--case ID]… [--check-only] [--bisection]`, or
//! `spike-native --op-bench` for the big-integer digit-size breakdown (one JSON line per operation and size).
//! `--bisection` narrows isolating intervals by bisection, TypeScript's method (W0A-6 SIGNREFINE1's baseline).

use std::process::ExitCode;
use std::time::Instant;

use rezanova_equation::core::execution::Refinement;
use rezanova_spike::json::{self, Json};
use rezanova_spike::kernels::{case_id, prepare};
use rezanova_spike::protocol::{summarize, tier};
use rezanova_spike::{peak_bytes, reset_peak};

fn read(path: &str) -> Result<Json, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    json::parse(&text).map_err(|e| format!("{path}: {e}"))
}

/// Peak resident set of this process in bytes (Linux `VmHWM`), when available.
fn peak_rss() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmHWM:"))?;
    let kb: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb * 1024)
}

fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

/// Nanoseconds per operation for each op and size: repetitions grow until a batch takes at least 50 ms, and the
/// median of five such batches is reported.
fn op_bench() {
    use rezanova_spike::opbench::{Op, operands, run};
    for (name, op) in [
        ("mul", Op::Mul),
        ("mul16", Op::MulLong),
        ("div", Op::Div),
        ("gcd", Op::Gcd),
        ("xgcd", Op::ExtGcd),
        ("tostr", Op::ToDecimal),
        ("parse", Op::FromDecimal),
    ] {
        for bits in [64u64, 256, 1024, 4096, 16384, 65536] {
            let o = operands(op, bits);
            let mut reps = 1u32;
            loop {
                let t = Instant::now();
                std::hint::black_box(run(op, &o, reps));
                if ms(t) >= 50.0 {
                    break;
                }
                reps *= 2;
            }
            let mut per = Vec::with_capacity(5);
            for _ in 0..5 {
                let t = Instant::now();
                std::hint::black_box(run(op, &o, reps));
                per.push(ms(t) * 1e6 / f64::from(reps));
            }
            per.sort_by(f64::total_cmp);
            println!("{{\"op\":\"{name}\",\"bits\":{bits},\"nsPerOp\":{:.2}}}", per[2]);
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--op-bench") {
        op_bench();
        return Ok(());
    }
    let (mut cases_path, mut expected_path) = (
        "../benchmarks/spike1/cases.json".to_string(),
        "../benchmarks/spike1/expected.json".to_string(),
    );
    let (mut only, mut check_only, mut refinement) = (Vec::new(), false, Refinement::default());
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--cases" => cases_path = args.get(i + 1).ok_or("--cases needs a file")?.clone(),
            "--expected" => expected_path = args.get(i + 1).ok_or("--expected needs a file")?.clone(),
            "--case" => only.push(args.get(i + 1).ok_or("--case needs an id")?.clone()),
            "--check-only" => {
                check_only = true;
                i += 1;
                continue;
            }
            // W0A-6 SIGNREFINE1's baseline: TypeScript's bisection instead of quadratic interval refinement.
            "--bisection" => {
                refinement = Refinement::Bisection;
                i += 1;
                continue;
            }
            other => return Err(format!("unknown argument {other}")),
        }
        i += 2;
    }
    let cases = read(&cases_path)?;
    let expected = read(&expected_path)?;
    let outputs = expected.get("outputs").ok_or("expected outputs missing")?;
    let list = cases.get("cases").and_then(Json::arr).ok_or("cases missing")?;
    let mut seen = 0;
    for c in list {
        let id = case_id(c).map_err(|e| format!("{e:?}"))?;
        if !only.is_empty() && !only.iter().any(|o| o == id) {
            continue;
        }
        seen += 1;
        let want = outputs
            .get(id)
            .and_then(Json::str)
            .ok_or_else(|| format!("{id}: no expected output"))?;
        let prepared = prepare(c).map_err(|e| format!("{id}: {e:?}"))?;
        reset_peak();
        let t0 = Instant::now();
        let got = prepared.run_with(refinement).map_err(|e| format!("{id}: {e:?}"))?;
        let first = ms(t0);
        let heap = peak_bytes();
        if got != want {
            return Err(format!("{id}: output differs from TypeScript's"));
        }
        if check_only {
            eprintln!("{id}: ok ({first:.1} ms)");
            continue;
        }
        let (warm, timed) = tier(first);
        for _ in 0..warm {
            prepared.run_with(refinement).map_err(|e| format!("{id}: {e:?}"))?;
        }
        let mut times = Vec::with_capacity(timed);
        let mut last = String::new();
        for _ in 0..timed {
            let t = Instant::now();
            last = prepared.run_with(refinement).map_err(|e| format!("{id}: {e:?}"))?;
            times.push(ms(t));
        }
        if last != want {
            return Err(format!("{id}: a timed run changed its output"));
        }
        let s = summarize(&times);
        let rss = peak_rss().map_or("null".to_string(), |v| v.to_string());
        let runs: Vec<String> = times.iter().map(|t| format!("{t:.4}")).collect();
        println!(
            "{{\"id\":\"{id}\",\"runtime\":\"native\",\"engine\":\"native\",\"firstMs\":{first:.4},\"n\":{},\"medianMs\":{:.4},\"p95Ms\":{:.4},\"minMs\":{:.4},\"maxMs\":{:.4},\"runsMs\":[{}],\"peakHeapBytes\":{heap},\"peakRssBytes\":{rss}}}",
            s.n,
            s.median,
            s.p95,
            s.min,
            s.max,
            runs.join(",")
        );
    }
    if seen == 0 {
        return Err("no case selected".into());
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("spike-native: {e}");
            ExitCode::FAILURE
        }
    }
}
