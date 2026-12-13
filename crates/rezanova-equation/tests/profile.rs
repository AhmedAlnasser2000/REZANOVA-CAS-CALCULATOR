// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2a: the profile of the slow run W2 claims, L430 over ℂ (the slow-runs plan, user 2026-12-09: each wave profiles
//! the runs it claims at its start). It runs only with the `profile` feature and only when asked:
//!
//! `cargo test --profile vectors -p rezanova-equation --features profile --test profile -- --ignored --nocapture`
//!
//! The run is the page's: the stored request in `vectors/responses-slow.tsv` through the service in product mode.
//! `REZANOVA_PROFILE_CASES` names other slow runs to profile (comma-separated); `REZANOVA_PROFILE_REPORT` writes
//! the report to a file; `REZANOVA_PROFILE_WORK` lowers the work budget for slow profilers. The report is a
//! measurement, never a test of any result.

#![cfg(feature = "profile")]

use std::fmt::Write as _;
use std::time::Instant;

use rezanova_contract::json::{Json, parse};
use rezanova_equation::core::profile;
use rezanova_equation::service::service::execute_equation;

const SLOW: &str = include_str!("vectors/responses-slow.tsv");

fn request(name: &str) -> Json {
    let line = SLOW
        .lines()
        .find(|l| l.split('\t').next() == Some(name))
        .unwrap_or_else(|| panic!("no slow run named {name}"));
    let mut text = line.split('\t').nth(2).expect("an input").to_string();
    // A smaller work budget for slow profilers such as callgrind (the page's is 2·10¹⁰).
    if let Ok(work) = std::env::var("REZANOVA_PROFILE_WORK") {
        text = text.replace("\"work\":20000000000", &format!("\"work\":{work}"));
    }
    let input = parse(&text).expect("the input is JSON");
    input.get("request").expect("a stored request").clone()
}

fn profile_one(name: &str, out: &mut String) {
    let _ = profile::take();
    let request = request(name);
    let start = Instant::now();
    let response = execute_equation(&request, &mut |_| {});
    let seconds = start.elapsed().as_secs_f64();
    let p = profile::take();
    let document = response.get("document").expect("a document");
    let outcome = document
        .get("primary")
        .and_then(|x| x.get("outcome"))
        .and_then(|x| x.get("kind"))
        .and_then(Json::as_str)
        .or_else(|| document.get("error").and_then(Json::as_str))
        .unwrap_or("?");
    let total: u64 = p.work_by_file.values().sum();
    let _ = writeln!(
        out,
        "## {name}\n\nOutcome: {outcome}. Native time: {seconds:.1} s. Work: {total}.\n"
    );
    let _ = writeln!(out, "| File | Work | Share |\n| --- | --- | --- |");
    let mut files: Vec<_> = p.work_by_file.iter().collect();
    files.sort_by(|a, b| b.1.cmp(a.1));
    for (file, w) in files.iter().take(25) {
        let short = file.rsplit("src/").next().unwrap_or(file);
        let _ = writeln!(
            out,
            "| {short} | {w} | {:.1}% |",
            **w as f64 * 100.0 / total.max(1) as f64
        );
    }
    let fwork: u64 = p.factors.iter().map(|r| r.work).sum();
    let _ = writeln!(
        out,
        "\nFactorizations over ℤ: {}, taking {fwork} units ({:.1}% of the run).\n",
        p.factors.len(),
        fwork as f64 * 100.0 / total.max(1) as f64
    );
    let _ = writeln!(
        out,
        "| Degree | Modular factors | Subsets tried | Work | Finished | x^k | Counts at 10 primes | Possible degrees |\n\
         | --- | --- | --- | --- | --- | --- | --- | --- |"
    );
    let mut heavy = p.factors.clone();
    heavy.sort_by_key(|r| std::cmp::Reverse(r.work));
    for r in heavy.iter().take(20) {
        let counts = r.counts.iter().map(usize::to_string).collect::<Vec<_>>().join(" ");
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {} | {counts} | {} |",
            r.degree, r.modular, r.subsets, r.work, r.finished, r.deflation, r.possible_degrees
        );
    }
    out.push('\n');
}

#[test]
#[ignore = "a measurement, run on request with the profile feature"]
fn profile_the_claimed_slow_runs() {
    let names = std::env::var("REZANOVA_PROFILE_CASES").unwrap_or_else(|_| String::from("L430/complex"));
    // REZANOVA_PROFILE_LLL=integral|float, REZANOVA_PROFILE_THRESHOLD=n: other factoring settings for the run.
    let mut factoring = rezanova_equation::core::algebra::factor::Factoring::default();
    if let Ok(kind) = std::env::var("REZANOVA_PROFILE_LLL") {
        factoring.lll = if kind == "float" {
            rezanova_equation::core::algebra::van_hoeij::LllKind::Float
        } else {
            rezanova_equation::core::algebra::van_hoeij::LllKind::Integral
        };
    }
    if let Ok(t) = std::env::var("REZANOVA_PROFILE_THRESHOLD") {
        factoring.threshold = t.parse().expect("a threshold");
    }
    profile::set_factoring_override(Some(factoring));
    let mut out = String::from("# W2a profile\n\n");
    for name in names.split(',').filter(|n| !n.is_empty()) {
        profile_one(name, &mut out);
    }
    if let Ok(path) = std::env::var("REZANOVA_PROFILE_REPORT") {
        std::fs::write(path, &out).expect("the report is writable");
    }
    println!("{out}");
}

/// The modular factor counts every recorded vector meets at the chosen prime (`vectors/*.tsv`), so a threshold for
/// van Hoeij's recombination can be set above every recorded run and keep its path (w2-spec.md §2, decision 6).
#[test]
#[ignore = "a measurement, run on request with the profile feature"]
fn profile_recorded_factorizations() {
    use std::collections::BTreeMap;
    let files = [
        ("base", include_str!("vectors/base.tsv")),
        ("polynomial", include_str!("vectors/polynomial.tsv")),
        ("responses", include_str!("vectors/responses.tsv")),
    ];
    let mut out = String::from("# Modular factor counts in the recorded vectors\n\n");
    let mut overall: BTreeMap<usize, u64> = BTreeMap::new();
    for (name, text) in files {
        let mut by_r: BTreeMap<usize, u64> = BTreeMap::new();
        let mut heaviest: Vec<(usize, usize, u64, String)> = Vec::new();
        for line in text.lines().filter(|l| !l.is_empty()) {
            let _ = profile::take();
            let _ = rezanova_equation::harness::run_line(line);
            let key = line.split('\t').next().unwrap_or("?").to_string();
            for r in profile::take().factors {
                *by_r.entry(r.modular).or_default() += 1;
                *overall.entry(r.modular).or_default() += 1;
                heaviest.push((r.modular, r.degree, r.subsets, key.clone()));
            }
        }
        heaviest.sort_by_key(|h| std::cmp::Reverse((h.0, h.2)));
        let _ = writeln!(out, "## {name}\n\n| r | factorizations |\n| --- | --- |");
        for (r, count) in &by_r {
            let _ = writeln!(out, "| {r} | {count} |");
        }
        let _ = writeln!(
            out,
            "\nLargest r: | r | degree | subsets | vector |\n| --- | --- | --- | --- |"
        );
        for (r, d, s, k) in heaviest.iter().take(8) {
            let _ = writeln!(out, "| {r} | {d} | {s} | {k} |");
        }
        out.push('\n');
    }
    let _ = writeln!(out, "Overall largest r: {:?}", overall.keys().next_back());
    if let Ok(path) = std::env::var("REZANOVA_PROFILE_REPORT") {
        std::fs::write(path, &out).expect("the report is writable");
    }
    println!("{out}");
}

/// W2b: where the recorded vectors and the benchmark reach Equation's zeros of polynomials with algebraic
/// coefficients, and what they cost there: the norm over the tensor product, its factorization, the roots, and the
/// assignment of roots by disks (one generator) or Liouville's bound (several). Also every tensor norm (CAD's fibers
/// included) and every exact zero decision by Liouville's bound. A measurement, never a test of any result.
#[test]
#[ignore = "a measurement, run on request with the profile feature"]
fn profile_algebraic_coefficients() {
    use std::collections::BTreeMap;
    let files = [
        ("base", include_str!("vectors/base.tsv")),
        ("polynomial", include_str!("vectors/polynomial.tsv")),
        ("responses", include_str!("vectors/responses.tsv")),
    ];
    let mut out = String::from("# W2b profile: zeros of polynomials with algebraic coefficients\n\n");
    let mut rows: Vec<(String, profile::AlgebraicRecord)> = Vec::new();
    let mut norms: Vec<(String, usize, usize, u64, bool)> = Vec::new();
    let mut liouville: Vec<(String, u64, bool)> = Vec::new();
    let mut lane_rows: Vec<(String, usize, usize, u64, u64)> = Vec::new();
    let mut tally = |key: String, p: profile::Profile, totals: &mut (usize, usize, u64, u64)| {
        let total: u64 = p.work_by_file.values().sum();
        totals.0 += 1;
        totals.2 += total;
        if !p.algebraic.is_empty() {
            totals.1 += 1;
        }
        for r in p.algebraic {
            totals.3 += r.work;
            rows.push((key.clone(), r));
        }
        for (n, size, w, open) in p.norms {
            norms.push((key.clone(), n, size, w, open));
        }
        for (w, zero) in p.liouville {
            liouville.push((key.clone(), w, zero));
        }
    };
    for (lane, text) in files {
        let mut totals = (0usize, 0usize, 0u64, 0u64);
        for line in text.lines().filter(|l| !l.is_empty()) {
            let _ = profile::take();
            let _ = rezanova_equation::harness::run_line(line);
            let key = format!("{lane}:{}", line.split('\t').next().unwrap_or("?"));
            tally(key, profile::take(), &mut totals);
        }
        lane_rows.push((lane.to_string(), totals.0, totals.1, totals.2, totals.3));
    }
    // The benchmark's cases, as its test runs them (parked and weekly cases skipped).
    let requests: BTreeMap<String, Json> = include_str!("../../../benchmarks/equation/requests.jsonl")
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let j = parse(l).expect("a request line is JSON");
            (j.get("id").and_then(Json::as_str).unwrap_or("").to_string(), j)
        })
        .collect();
    let mut totals = (0usize, 0usize, 0u64, 0u64);
    for line in include_str!("../../../benchmarks/equation/cases.jsonl")
        .lines()
        .filter(|l| !l.is_empty())
    {
        let case = parse(line).expect("a case line is JSON");
        let id = case.get("id").and_then(Json::as_str).unwrap_or("").to_string();
        if case.get("parked").is_some() || case.get("lane").and_then(Json::as_str) == Some("weekly") {
            continue;
        }
        let Some(request) = requests.get(&id).and_then(|s| s.get("request")) else {
            continue;
        };
        let _ = profile::take();
        let _ = execute_equation(request, &mut |_| {});
        tally(format!("benchmark:{id}"), profile::take(), &mut totals);
    }
    lane_rows.push((String::from("benchmark"), totals.0, totals.1, totals.2, totals.3));

    let _ = writeln!(
        out,
        "## By lane\n\n| Lane | Runs | Runs reaching the zeros | Work of all runs | Work in those zero searches | Share |\n\
         | --- | --- | --- | --- | --- | --- |"
    );
    for (lane, runs, reaching, total, alg) in &lane_rows {
        let _ = writeln!(
            out,
            "| {lane} | {runs} | {reaching} | {total} | {alg} | {:.2}% |",
            *alg as f64 * 100.0 / (*total).max(1) as f64
        );
    }
    let mut by_path: BTreeMap<&str, (usize, u64, BTreeMap<&str, u64>)> = BTreeMap::new();
    for (_, r) in &rows {
        let e = by_path.entry(if r.path.is_empty() { "?" } else { r.path }).or_default();
        e.0 += 1;
        e.1 += r.work;
        for (ph, w) in &r.phases {
            *e.2.entry(ph).or_default() += w;
        }
    }
    let _ = writeln!(
        out,
        "\n## By path\n\n| Path | Searches | Work | norm | factor | gcd | roots | assign |\n| --- | --- | --- | --- | --- | --- | --- | --- |"
    );
    for (path, (count, work, phases)) in &by_path {
        let ph = |k: &str| phases.get(k).copied().unwrap_or(0);
        let _ = writeln!(
            out,
            "| {path} | {count} | {work} | {} | {} | {} | {} | {} |",
            ph("norm"),
            ph("factor"),
            ph("gcd"),
            ph("roots"),
            ph("assign")
        );
    }
    let several: Vec<_> = rows.iter().filter(|(_, r)| r.path == "tensor").collect();
    let inflated = several
        .iter()
        .filter(|(_, r)| {
            r.field_degree
                .is_some_and(|d| r.degree > 0 && d * r.degree < r.norm_degree)
        })
        .count();
    let _ = writeln!(
        out,
        "\nSeveral generators: {} searches; the tensor norm's degree exceeds n·deg(γ₁ + 2γ₂ + …) in {inflated}.\n",
        several.len()
    );
    let _ = writeln!(
        out,
        "## The heaviest searches\n\n| Run | Path | n | Generators | Norm degree | deg(Σ iγᵢ) | Candidates | Decided | Zeros | Work | Phases |\n\
         | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |"
    );
    let mut heavy: Vec<_> = rows.iter().collect();
    heavy.sort_by_key(|(_, r)| std::cmp::Reverse(r.work));
    for (key, r) in heavy.iter().take(40) {
        let gens = r
            .generators
            .iter()
            .map(|g| format!("[{g}]"))
            .collect::<Vec<_>>()
            .join(" ");
        let phases = r
            .phases
            .iter()
            .map(|(k, v)| format!("{k} {v}"))
            .collect::<Vec<_>>()
            .join(", ");
        let fd = r.field_degree.map_or(String::from("–"), |d| d.to_string());
        let _ = writeln!(
            out,
            "| {key} | {} | {} | {gens} | {} | {fd} | {} | {} | {} | {} | {phases} |",
            r.path, r.degree, r.norm_degree, r.candidates, r.decided, r.zeros, r.work
        );
    }
    let (inside, outside): (Vec<_>, Vec<_>) = norms.iter().partition(|n| n.4);
    let sum = |v: &Vec<&(String, usize, usize, u64, bool)>| v.iter().map(|n| n.3).sum::<u64>();
    let _ = writeln!(
        out,
        "\n## Tensor norms\n\nInside zero searches: {} norms, {} units. Elsewhere (CAD's fibers): {} norms, {} units.\n",
        inside.len(),
        sum(&inside),
        outside.len(),
        sum(&outside)
    );
    let mut big: Vec<_> = norms.iter().collect();
    big.sort_by_key(|n| std::cmp::Reverse(n.3));
    let _ = writeln!(
        out,
        "| Run | n | Tensor dimension | Work | In a zero search |\n| --- | --- | --- | --- | --- |"
    );
    for (key, n, size, w, open) in big.iter().take(15) {
        let _ = writeln!(out, "| {key} | {n} | {size} | {w} | {open} |");
    }
    let zero: Vec<_> = liouville.iter().filter(|l| l.2).collect();
    let _ = writeln!(
        out,
        "\n## Exact zero decisions by Liouville's bound\n\n{} decisions, {} units; {} found a zero (refined to the bound), {} units.\n",
        liouville.len(),
        liouville.iter().map(|l| l.1).sum::<u64>(),
        zero.len(),
        zero.iter().map(|l| l.1).sum::<u64>()
    );
    let mut lv: Vec<_> = liouville.iter().collect();
    lv.sort_by_key(|l| std::cmp::Reverse(l.1));
    let _ = writeln!(out, "| Run | Work | Zero |\n| --- | --- | --- |");
    for (key, w, z) in lv.iter().take(15) {
        let _ = writeln!(out, "| {key} | {w} | {z} |");
    }
    if let Ok(path) = std::env::var("REZANOVA_PROFILE_REPORT") {
        std::fs::write(path, &out).expect("the report is writable");
    }
    println!("{out}");
}

/// W2c: the polynomials in several variables the recorded vectors and the benchmark meet where the multivariate
/// factorizer would be wired (decision 23): Lazard's projection ("cad"), the one-parameter cells ("cells") and the
/// zero-product split ("product"). Their shapes choose between the methods (decision 22); a univariate image's factor
/// count bounds how many of them could factor at all. A measurement, never a test of any result.
#[test]
#[ignore = "a measurement, run on request with the profile feature"]
fn profile_multivariate_shapes() {
    use std::collections::{BTreeMap, BTreeSet};
    let files = [
        ("base", include_str!("vectors/base.tsv")),
        ("polynomial", include_str!("vectors/polynomial.tsv")),
        ("responses", include_str!("vectors/responses.tsv")),
    ];
    const SITES: [&str; 3] = ["cad", "cells", "product"];
    let projection_files = [
        "cad/projection.rs",
        "cad/recursive.rs",
        "parameters/cells.rs",
        "parameters/bivariate.rs",
    ];
    let mut out = String::from("# W2c profile: polynomials in several variables at the wiring points\n\n");
    let mut rows: Vec<(String, profile::ShapeRecord)> = Vec::new();
    // Per lane: runs, runs reaching each site, all work, work in the projection files.
    let mut lanes: Vec<(String, usize, [usize; 3], u64, u64)> = Vec::new();
    let mut tally = |key: String, p: profile::Profile, lane: &mut (usize, [usize; 3], u64, u64)| {
        lane.0 += 1;
        let total: u64 = p.work_by_file.values().sum();
        lane.2 += total;
        lane.3 += p
            .work_by_file
            .iter()
            .filter(|(f, _)| projection_files.iter().any(|s| f.ends_with(s)))
            .map(|(_, w)| *w)
            .sum::<u64>();
        for (i, site) in SITES.iter().enumerate() {
            if p.shapes.iter().any(|s| s.site == *site) {
                lane.1[i] += 1;
            }
        }
        for s in p.shapes {
            rows.push((key.clone(), s));
        }
    };
    for (name, text) in files {
        let mut lane = (0usize, [0usize; 3], 0u64, 0u64);
        for line in text.lines().filter(|l| !l.is_empty()) {
            let _ = profile::take();
            let _ = rezanova_equation::harness::run_line(line);
            let key = format!("{name}:{}", line.split('\t').next().unwrap_or("?"));
            tally(key, profile::take(), &mut lane);
        }
        lanes.push((name.to_string(), lane.0, lane.1, lane.2, lane.3));
    }
    let requests: BTreeMap<String, Json> = include_str!("../../../benchmarks/equation/requests.jsonl")
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let j = parse(l).expect("a request line is JSON");
            (j.get("id").and_then(Json::as_str).unwrap_or("").to_string(), j)
        })
        .collect();
    let mut lane = (0usize, [0usize; 3], 0u64, 0u64);
    for line in include_str!("../../../benchmarks/equation/cases.jsonl")
        .lines()
        .filter(|l| !l.is_empty())
    {
        let case = parse(line).expect("a case line is JSON");
        let id = case.get("id").and_then(Json::as_str).unwrap_or("").to_string();
        if case.get("parked").is_some() || case.get("lane").and_then(Json::as_str) == Some("weekly") {
            continue;
        }
        let Some(request) = requests.get(&id).and_then(|s| s.get("request")) else {
            continue;
        };
        let _ = profile::take();
        let _ = execute_equation(request, &mut |_| {});
        tally(format!("benchmark:{id}"), profile::take(), &mut lane);
    }
    lanes.push((String::from("benchmark"), lane.0, lane.1, lane.2, lane.3));

    let _ = writeln!(
        out,
        "## By lane\n\n| Lane | Runs | Reaching cad | Reaching cells | Reaching product | Work of all runs | Work in the projections | Share |\n\
         | --- | --- | --- | --- | --- | --- | --- | --- |"
    );
    for (name, runs, reach, total, proj) in &lanes {
        let _ = writeln!(
            out,
            "| {name} | {runs} | {} | {} | {} | {total} | {proj} | {:.2}% |",
            reach[0],
            reach[1],
            reach[2],
            *proj as f64 * 100.0 / (*total).max(1) as f64
        );
    }
    for site in SITES {
        let all: Vec<&(String, profile::ShapeRecord)> = rows.iter().filter(|(_, s)| s.site == site).collect();
        let mut distinct: BTreeMap<&str, (&profile::ShapeRecord, BTreeSet<&str>)> = BTreeMap::new();
        for (key, s) in &all {
            distinct
                .entry(s.key.as_str())
                .or_insert((s, BTreeSet::new()))
                .1
                .insert(key.as_str());
        }
        let _ = writeln!(
            out,
            "\n## Site: {site}\n\n{} polynomials met, {} distinct.\n",
            all.len(),
            distinct.len()
        );
        let mut by_vars: BTreeMap<usize, usize> = BTreeMap::new();
        let mut by_total: BTreeMap<usize, usize> = BTreeMap::new();
        let mut by_image: BTreeMap<String, usize> = BTreeMap::new();
        let (mut max_terms, mut max_bits, mut density_sum) = (0usize, 0u64, 0.0f64);
        for (s, _) in distinct.values() {
            *by_vars.entry(s.degrees.len()).or_default() += 1;
            *by_total.entry(s.total).or_default() += 1;
            let image = match s.image_factors {
                None => String::from("no point"),
                Some(1) => String::from("1 (irreducible)"),
                Some(k) => format!("{k}"),
            };
            *by_image.entry(image).or_default() += 1;
            max_terms = max_terms.max(s.terms);
            max_bits = max_bits.max(s.bits);
            let dense: f64 = s.degrees.iter().map(|d| (*d + 1) as f64).product();
            density_sum += s.terms as f64 / dense;
        }
        let n = distinct.len().max(1) as f64;
        let _ = writeln!(
            out,
            "Largest term count {max_terms}; largest coefficient {max_bits} bits; mean density (terms over the dense box) {:.2}.\n",
            density_sum / n
        );
        let _ = writeln!(out, "| Variables present | Distinct polynomials |\n| --- | --- |");
        for (k, c) in &by_vars {
            let _ = writeln!(out, "| {k} | {c} |");
        }
        let _ = writeln!(out, "\n| Total degree | Distinct polynomials |\n| --- | --- |");
        for (k, c) in &by_total {
            let _ = writeln!(out, "| {k} | {c} |");
        }
        let _ = writeln!(
            out,
            "\n| Factors of the univariate image | Distinct polynomials |\n| --- | --- |"
        );
        for (k, c) in &by_image {
            let _ = writeln!(out, "| {k} | {c} |");
        }
        let mut candidates: Vec<_> = distinct
            .values()
            .filter(|(s, _)| s.image_factors.is_some_and(|k| k >= 2))
            .collect();
        candidates.sort_by_key(|(s, keys)| (std::cmp::Reverse(keys.len()), std::cmp::Reverse(s.total)));
        let vectors: BTreeSet<&str> = candidates.iter().flat_map(|(_, keys)| keys.iter().copied()).collect();
        let _ = writeln!(
            out,
            "\nPolynomials that may factor (image with 2 or more factors): {}, met in {} runs.\n",
            candidates.len(),
            vectors.len()
        );
        let _ = writeln!(
            out,
            "| Degrees (main first) | Total | Terms | Bits | Image factors | Runs | First run | Polynomial |\n\
             | --- | --- | --- | --- | --- | --- | --- | --- |"
        );
        for (s, keys) in candidates.iter().take(40) {
            let poly: String = s.key.chars().take(120).collect();
            let _ = writeln!(
                out,
                "| {:?} | {} | {} | {} | {} | {} | {} | `{poly}` |",
                s.degrees,
                s.total,
                s.terms,
                s.bits,
                s.image_factors.unwrap_or(0),
                keys.len(),
                keys.iter().next().copied().unwrap_or("?")
            );
        }
    }
    if let Ok(path) = std::env::var("REZANOVA_PROFILE_REPORT") {
        std::fs::write(path, &out).expect("the report is writable");
    }
    println!("{out}");
}

/// W2d planning: inclusive work in the systems route (Gröbner bases, the zero-dimensional points, the verifiers) and
/// in CAD (projection, decomposition, verification, Liouville's zero decisions), over every recorded vector and the
/// benchmark. It chose the next gate: CAD speed (W2d) before F4 (W2e), decision 33. A measurement, never a test of
/// any result.
#[test]
#[ignore = "a measurement, run on request with the profile feature"]
fn profile_systems_and_cad_sections() {
    use std::collections::BTreeMap;
    let files = [
        ("base", include_str!("vectors/base.tsv")),
        ("polynomial", include_str!("vectors/polynomial.tsv")),
        ("responses", include_str!("vectors/responses.tsv")),
    ];
    struct Lane {
        runs: usize,
        total: u64,
        sections: BTreeMap<&'static str, (u64, u64, u64)>,
        liouville: (u64, u64, u64),
    }
    let mut lanes: Vec<(String, Lane)> = Vec::new();
    let mut per_run: Vec<(String, u64, BTreeMap<&'static str, u64>, u64)> = Vec::new();
    let mut tally = |key: String, p: profile::Profile, lane: &mut Lane| {
        lane.runs += 1;
        let total: u64 = p.work_by_file.values().sum();
        lane.total += total;
        let mut mine = BTreeMap::new();
        for (name, (calls, work)) in &p.sections {
            let e = lane.sections.entry(name).or_default();
            e.0 += calls;
            e.1 += work;
            e.2 += 1;
            mine.insert(*name, *work);
        }
        let lw: u64 = p.liouville.iter().map(|x| x.0).sum();
        lane.liouville.0 += p.liouville.len() as u64;
        lane.liouville.1 += lw;
        lane.liouville.2 += p.liouville.iter().filter(|x| x.1).count() as u64;
        per_run.push((key, total, mine, lw));
    };
    for (name, text) in files {
        let mut lane = Lane {
            runs: 0,
            total: 0,
            sections: BTreeMap::new(),
            liouville: (0, 0, 0),
        };
        for line in text.lines().filter(|l| !l.is_empty()) {
            let _ = profile::take();
            let _ = rezanova_equation::harness::run_line(line);
            let key = format!("{name}:{}", line.split('\t').next().unwrap_or("?"));
            tally(key, profile::take(), &mut lane);
        }
        lanes.push((name.to_string(), lane));
    }
    let requests: BTreeMap<String, Json> = include_str!("../../../benchmarks/equation/requests.jsonl")
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let j = parse(l).expect("a request line is JSON");
            (j.get("id").and_then(Json::as_str).unwrap_or("").to_string(), j)
        })
        .collect();
    let mut lane = Lane {
        runs: 0,
        total: 0,
        sections: BTreeMap::new(),
        liouville: (0, 0, 0),
    };
    for line in include_str!("../../../benchmarks/equation/cases.jsonl")
        .lines()
        .filter(|l| !l.is_empty())
    {
        let case = parse(line).expect("a case line is JSON");
        let id = case.get("id").and_then(Json::as_str).unwrap_or("").to_string();
        if case.get("parked").is_some() || case.get("lane").and_then(Json::as_str) == Some("weekly") {
            continue;
        }
        let Some(request) = requests.get(&id).and_then(|s| s.get("request")) else {
            continue;
        };
        let _ = profile::take();
        let _ = execute_equation(request, &mut |_| {});
        tally(format!("benchmark:{id}"), profile::take(), &mut lane);
    }
    lanes.push((String::from("benchmark"), lane));

    let mut out = String::from("# W2d planning profile: the systems route and CAD\n\n");
    for (name, lane) in &lanes {
        let _ = writeln!(
            out,
            "## {name}\n\n{} runs, {} work units in all.\n\n| Section | Runs reaching it | Calls | Inclusive work | Share |\n| --- | --- | --- | --- | --- |",
            lane.runs, lane.total
        );
        for (s, (calls, work, runs)) in &lane.sections {
            let _ = writeln!(
                out,
                "| {s} | {runs} | {calls} | {work} | {:.3}% |",
                *work as f64 * 100.0 / lane.total.max(1) as f64
            );
        }
        let _ = writeln!(
            out,
            "| liouville | — | {} ({} zero) | {} | {:.3}% |\n",
            lane.liouville.0,
            lane.liouville.2,
            lane.liouville.1,
            lane.liouville.1 as f64 * 100.0 / lane.total.max(1) as f64
        );
    }
    for key in [
        "groebner",
        "groebner_tracked",
        "zero_dim_points",
        "systems_verify",
        "cad_decompose",
        "cad_verify",
    ] {
        let mut v: Vec<&(String, u64, BTreeMap<&'static str, u64>, u64)> =
            per_run.iter().filter(|r| r.2.contains_key(key)).collect();
        v.sort_by_key(|r| std::cmp::Reverse(r.2[key]));
        let _ = writeln!(
            out,
            "## Heaviest runs in {key}\n\n| Run | {key} | Run's work |\n| --- | --- | --- |"
        );
        for r in v.iter().take(12) {
            let _ = writeln!(out, "| {} | {} | {} |", r.0, r.2[key], r.1);
        }
        out.push('\n');
    }
    let mut v: Vec<&(String, u64, BTreeMap<&'static str, u64>, u64)> = per_run.iter().filter(|r| r.3 > 0).collect();
    v.sort_by_key(|r| std::cmp::Reverse(r.3));
    let _ = writeln!(
        out,
        "## Heaviest runs in Liouville's zero decisions\n\n| Run | Liouville | Run's work |\n| --- | --- | --- |"
    );
    for r in v.iter().take(12) {
        let _ = writeln!(out, "| {} | {} | {} |", r.0, r.3, r.1);
    }
    if let Ok(path) = std::env::var("REZANOVA_PROFILE_REPORT") {
        std::fs::write(path, &out).expect("the report is writable");
    }
    println!("{out}");
}
