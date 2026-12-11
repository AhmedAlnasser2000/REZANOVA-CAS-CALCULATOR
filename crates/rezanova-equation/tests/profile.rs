// SPDX-License-Identifier: MIT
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
