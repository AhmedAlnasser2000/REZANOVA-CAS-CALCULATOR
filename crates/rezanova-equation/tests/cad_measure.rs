// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2d: measurements for CAD speed (`docs/architecture/equation/w2-spec.md` §7.3, Gate 0). They run only with the
//! `profile` feature and only when asked:
//!
//! `cargo test --profile vectors -p rezanova-equation --features profile --test cad_measure -- --ignored --nocapture`
//!
//! - `gate0_stress_cases`: the eight stress cases (`w2-cadspeed-001`…`008`) with the page's limits: exclusive work
//!   by section, the kinds of sign decisions, the precision signs were decided at, the heaviest fibres (replayed, and
//!   W2b's field built for their coordinates), and with `GATE0_ORDERS=1` every legal verifier order for cases 5–7.
//! - `gate0_recorded_runs`: every recorded run and the benchmark's daily cases: the same sign and precision counts,
//!   the constraint's curtain fallbacks, and the decompositions homogeneity would help.
//!
//! `GATE0_REPORT` writes the report to a file. The reports are measurements, never tests of any result.

#![cfg(feature = "profile")]

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::time::Instant;

use rezanova_contract::json::{Json, parse};
use rezanova_equation::core::profile::{self, Profile};
use rezanova_equation::core::representation::evaluate::ExactValue;
use rezanova_equation::service::service::execute_equation;

const REQUESTS: &str = include_str!("../../../benchmarks/equation/requests.jsonl");
const CASES: &str = include_str!("../../../benchmarks/equation/cases.jsonl");

fn requests() -> BTreeMap<String, Json> {
    REQUESTS
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let j = parse(l).expect("a request line is JSON");
            (j.get("id").and_then(Json::as_str).unwrap_or("").to_string(), j)
        })
        .collect()
}

fn outcome(response: &Json) -> String {
    let document = response.get("document");
    let kind = document
        .and_then(|d| d.get("primary"))
        .and_then(|x| x.get("outcome"))
        .and_then(|x| x.get("kind"))
        .and_then(Json::as_str)
        .or_else(|| document.and_then(|d| d.get("error")).and_then(Json::as_str))
        .unwrap_or("?");
    kind.chars().take(80).collect()
}

fn report(out: &str) {
    if let Ok(path) = std::env::var("GATE0_REPORT") {
        std::fs::write(path, out).expect("the report is writable");
    }
    println!("{out}");
}

/// The algebraic coordinates' degrees, as "2·4" (rational ones are left out).
fn shape(alpha: &[ExactValue]) -> String {
    let degrees: Vec<String> = alpha
        .iter()
        .filter_map(|v| match v {
            ExactValue::Algebraic(r) => Some((r.poly().len() - 1).to_string()),
            ExactValue::Rational(_) => None,
        })
        .collect();
    degrees.join("·")
}

fn sections_table(out: &mut String, p: &Profile, total: u64) {
    let _ = writeln!(
        out,
        "| Section | Calls | Exclusive | Share | Inclusive |\n| --- | --- | --- | --- | --- |"
    );
    let mut rows: Vec<(&&str, &u64)> = p.exclusive.iter().collect();
    rows.sort_by_key(|r| std::cmp::Reverse(*r.1));
    for (name, exclusive) in rows {
        let (calls, inclusive) = p.sections.get(*name).copied().unwrap_or_default();
        let _ = writeln!(
            out,
            "| {name} | {calls} | {exclusive} | {:.1}% | {inclusive} |",
            *exclusive as f64 * 100.0 / total.max(1) as f64
        );
    }
}

fn counts_table(out: &mut String, counts: &BTreeMap<&'static str, (u64, u64, u64)>, total: u64) {
    let _ = writeln!(
        out,
        "| Count | Calls | Work | Share | Flagged (zero signs; fallbacks) |\n| --- | --- | --- | --- | --- |"
    );
    for (key, (calls, work, flagged)) in counts {
        let _ = writeln!(
            out,
            "| {key} | {calls} | {work} | {:.1}% | {flagged} |",
            *work as f64 * 100.0 / total.max(1) as f64
        );
    }
}

#[test]
#[ignore = "a measurement, run on request with the profile feature"]
fn gate0_stress_cases() {
    let requests = requests();
    let orders = std::env::var("GATE0_ORDERS").is_ok_and(|v| v == "1");
    let mut out = String::from("# W2d Gate 0: the eight stress cases\n\n");
    for i in 1..=8 {
        let id = format!("w2-cadspeed-00{i}");
        if std::env::var("GATE0_ONLY").is_ok_and(|o| !o.split(',').any(|x| x == id)) {
            continue;
        }
        let request = requests
            .get(&id)
            .and_then(|r| r.get("request"))
            .unwrap_or_else(|| panic!("no request for {id}"));
        let _ = profile::take();
        profile::set_try_orders(orders && (5..=8).contains(&i));
        let start = Instant::now();
        let response = execute_equation(request, &mut |_| {});
        let seconds = start.elapsed().as_secs_f64();
        profile::set_try_orders(false);
        let p = profile::take();
        let total: u64 = p.work_by_file.values().sum();
        let _ = writeln!(
            out,
            "## {id}\n\nOutcome: {}. Native time: {seconds:.1} s. Work: {total}.\n",
            outcome(&response)
        );
        sections_table(&mut out, &p, total);
        out.push('\n');
        counts_table(&mut out, &p.counts, total);
        let _ = writeln!(
            out,
            "\n**Heaviest fibres** (replayed on a fresh context; W2b's field built for the coordinates):\n\n\
             | Level | Degree in xₖ | Algebraic coordinates | Work in the run | Replay | Field degree | Field polynomial bits | Image bits | Field work |\n\
             | --- | --- | --- | --- | --- | --- | --- | --- | --- |"
        );
        for c in p.fibres.iter().take(5) {
            let (replay, finished) = profile::replay_fibre(c, 20_000_000_000);
            let field = profile::field_shape(&c.alpha, 5_000_000_000);
            let degree = rezanova_equation::core::cad::recursive::degree(&c.f);
            let _ = writeln!(
                out,
                "| {} | {degree} | {} | {} | {replay}{} | {} | {} | {} | {}{} |",
                c.k,
                shape(&c.alpha),
                c.work,
                if finished { "" } else { " (stopped)" },
                field.degree,
                field.defining_bits,
                field.image_bits,
                field.work,
                if field.finished { "" } else { " (stopped)" },
            );
        }
        if !p.orders.is_empty() {
            let _ = writeln!(
                out,
                "\n**Every order of the second decomposition** (own context, page budget, cold caches):\n\n\
                 | Order (free; bound) | Work | Finished | sotd | Projection polynomials |\n| --- | --- | --- | --- | --- |"
            );
            for (order, work, finished, sotd, polys) in &p.orders {
                let _ = writeln!(out, "| {order} | {work} | {finished} | {sotd} | {polys} |");
            }
        }
        out.push('\n');
    }
    report(&out);
}

#[test]
#[ignore = "a measurement, run on request with the profile feature"]
fn gate0_recorded_runs() {
    let files = [
        ("base", include_str!("vectors/base.tsv")),
        ("polynomial", include_str!("vectors/polynomial.tsv")),
        ("responses", include_str!("vectors/responses.tsv")),
    ];
    let mut runs: Vec<(String, Profile)> = Vec::new();
    for (name, text) in files {
        for line in text.lines().filter(|l| !l.is_empty()) {
            let _ = profile::take();
            let _ = rezanova_equation::harness::run_line(line);
            let key = format!("{name}:{}", line.split('\t').next().unwrap_or("?"));
            runs.push((key, profile::take()));
        }
    }
    let requests = requests();
    for line in CASES.lines().filter(|l| !l.is_empty()) {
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
        runs.push((format!("benchmark:{id}"), profile::take()));
    }
    let mut out = String::from("# W2d Gate 0: the recorded runs and the benchmark's daily cases\n\n");
    let total: u64 = runs.iter().map(|r| r.1.work_by_file.values().sum::<u64>()).sum();
    let mut counts: BTreeMap<&'static str, (u64, u64, u64)> = BTreeMap::new();
    for (_, p) in &runs {
        for (k, (c, w, f)) in &p.counts {
            let e = counts.entry(k).or_default();
            e.0 += c;
            e.1 += w;
            e.2 += f;
        }
    }
    let cad = runs.iter().filter(|r| !r.1.homogeneity.is_empty()).count();
    let _ = writeln!(
        out,
        "{} runs, {total} work units; {cad} reach a decomposition.\n",
        runs.len()
    );
    counts_table(&mut out, &counts, total);
    // Homogeneity (decision 42): runs with a decomposition the planned split (bound variables), region cones (free
    // variables) or weighted homogeneity (bound variables) would apply to.
    let mut bound_all = Vec::new();
    let mut bound_some = Vec::new();
    let mut cones = Vec::new();
    let mut weighted = Vec::new();
    for (key, p) in &runs {
        let h = &p.homogeneity;
        if h.iter().any(|x| x.free < x.n && x.bound == x.n - x.free) {
            bound_all.push(key.as_str());
        } else if h.iter().any(|x| x.free < x.n && x.bound > 0) {
            bound_some.push(key.as_str());
        }
        if h.iter().any(|x| x.free == x.n && x.free_set >= 2) {
            cones.push(key.as_str());
        }
        if h.iter().any(|x| x.weighted) {
            weighted.push(key.as_str());
        }
    }
    for (title, list) in [
        (
            "Quantified, homogeneous in all bound variables (the planned split)",
            &bound_all,
        ),
        ("Quantified, homogeneous in some bound variables only", &bound_some),
        ("Regions homogeneous in two or more free variables (cones)", &cones),
        ("Weighted-homogeneous in the bound variables only", &weighted),
    ] {
        let shown: Vec<&str> = list.iter().take(25).copied().collect();
        let _ = writeln!(
            out,
            "\n**{title}:** {} runs. {}{}",
            list.len(),
            shown.join(", "),
            if list.len() > shown.len() { ", …" } else { "" }
        );
    }
    report(&out);
}
