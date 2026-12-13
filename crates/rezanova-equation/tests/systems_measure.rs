// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2e: measurements for polynomial systems (`docs/architecture/equation/w2-spec.md` §8.3, Gate 0). They run only with
//! the `profile` feature and only when asked:
//!
//! `cargo test --profile vectors -p rezanova-equation --features profile --test systems_measure -- --ignored --nocapture`
//!
//! - `gate0_suite`: the stress suite's cases (`benchmarks/equation/w2e-stress-requests.jsonl`) with the page's limits:
//!   outcome, native time, work, exclusive work by section, and each pass over a zero-dimensional quotient as far as it
//!   got (its size D, the basis's and the matrices' coefficient bits, the rank and signature, the eliminant). By
//!   default it runs the cases the recorded baseline (the W2e dossier's `baseline.jsonl`) has as stopped, and says
//!   whether each run's work equals the recorded one, so the baseline is never re-run to compare.
//!
//! `GATE0_ONLY` (suite ids, comma-separated) chooses the cases instead; `GATE0_WORK` raises the work limit (a
//! measurement of how far a case needs, never the page's answer); `GATE0_BASELINE` names another baseline file;
//! `GATE0_REPORT` writes the report and `GATE0_JSONL` one JSON line per case, as each case ends. `GATE0_SECONDS` cuts
//! each case at that much wall-clock time (W2e decision 81: the stress suite's three-minute ceiling), through a
//! deadline only the `profile` feature reads. The reports are measurements, never tests of any result.

#![cfg(feature = "profile")]

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::time::Instant;

use rezanova_contract::json::{Json, parse};
use rezanova_equation::core::profile::{self, Profile};
use rezanova_equation::service::service::execute_equation;

const REQUESTS: &str = include_str!("../../../benchmarks/equation/w2e-stress-requests.jsonl");
const BASELINE: &str = "../../.memory/sessions/2026-12/2026-12-12/2026-12-12__w2e-polynomial-systems/baseline.jsonl";
const PAGE_WORK: &str = "\"work\":20000000000";

/// The recorded baseline by suite id: its outcome and work.
fn baseline() -> BTreeMap<String, (String, u64)> {
    let path = std::env::var("GATE0_BASELINE").unwrap_or_else(|_| format!("{}/{BASELINE}", env!("CARGO_MANIFEST_DIR")));
    let Ok(text) = std::fs::read_to_string(&path) else {
        println!("no baseline at {path}");
        return BTreeMap::new();
    };
    text.lines()
        .filter(|l| !l.is_empty())
        .filter_map(|l| {
            let j = parse(l).ok()?;
            let id = j.get("id").and_then(Json::as_str)?;
            let outcome = j.get("outcome").and_then(Json::as_str).unwrap_or("?").to_string();
            let work = j.get("work").and_then(Json::as_f64).unwrap_or(0.0) as u64;
            Some((format!("w2e-{id}"), (outcome, work)))
        })
        .collect()
}

fn outcome(response: &Json) -> (String, Option<usize>) {
    let document = response.get("document");
    let o = document.and_then(|d| d.get("primary")).and_then(|x| x.get("outcome"));
    let kind = o
        .and_then(|x| x.get("kind"))
        .and_then(Json::as_str)
        .or_else(|| document.and_then(|d| d.get("error")).and_then(Json::as_str))
        .unwrap_or("?");
    let points = o
        .and_then(|x| x.get("set"))
        .filter(|s| s.get("kind").and_then(Json::as_str) == Some("finite"))
        .and_then(|s| s.get("points"))
        .and_then(Json::as_array)
        .map(<[Json]>::len);
    (kind.chars().take(80).collect(), points)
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
    let outside = total.saturating_sub(p.exclusive.values().sum());
    let _ = writeln!(
        out,
        "| (outside every section) | — | {outside} | {:.1}% | — |",
        outside as f64 * 100.0 / total.max(1) as f64
    );
}

const SHAPE_KEYS: [&str; 12] = [
    "width",
    "basis",
    "basis_terms",
    "basis_bits",
    "d",
    "matrix_bits",
    "hermite_bits",
    "rank",
    "real",
    "eliminant_degree",
    "eliminant_bits",
    "rur_bits",
];

fn shapes_table(out: &mut String, p: &Profile) {
    if p.systems.is_empty() {
        let _ = writeln!(out, "No pass reached a zero-dimensional quotient.");
        return;
    }
    let _ = writeln!(
        out,
        "| Pass | {} |\n| --- |{}",
        SHAPE_KEYS.join(" | "),
        " --- |".repeat(SHAPE_KEYS.len())
    );
    for r in &p.systems {
        let cells: Vec<String> = SHAPE_KEYS
            .iter()
            .map(|k| r.values.get(k).map_or_else(|| "—".to_string(), u64::to_string))
            .collect();
        let _ = writeln!(out, "| {} | {} |", r.site, cells.join(" | "));
    }
}

fn json_line(id: &str, kind: &str, points: Option<usize>, seconds: f64, total: u64, p: &Profile) -> String {
    let exclusive: Vec<(String, Json)> = p
        .exclusive
        .iter()
        .map(|(k, v)| ((*k).to_string(), Json::int(*v as i64)))
        .collect();
    let sections: Vec<(String, Json)> = p
        .sections
        .iter()
        .map(|(k, (c, w))| {
            (
                (*k).to_string(),
                Json::Array(vec![Json::int(*c as i64), Json::int(*w as i64)]),
            )
        })
        .collect();
    let counts: Vec<(String, Json)> = p
        .counts
        .iter()
        .map(|(k, (c, _, f))| {
            (
                (*k).to_string(),
                Json::Array(vec![Json::int(*c as i64), Json::int(*f as i64)]),
            )
        })
        .collect();
    let passes: Vec<Json> = p
        .systems
        .iter()
        .map(|r| {
            let mut fields = vec![("site".to_string(), Json::String(r.site.to_string()))];
            fields.extend(r.values.iter().map(|(k, v)| ((*k).to_string(), Json::int(*v as i64))));
            Json::Object(fields)
        })
        .collect();
    Json::Object(vec![
        ("id".to_string(), Json::String(id.to_string())),
        ("outcome".to_string(), Json::String(kind.to_string())),
        ("points".to_string(), points.map_or(Json::Null, |n| Json::int(n as i64))),
        ("seconds".to_string(), Json::Number((seconds * 100.0).round() / 100.0)),
        ("work".to_string(), Json::int(total as i64)),
        ("exclusive".to_string(), Json::Object(exclusive)),
        ("sections".to_string(), Json::Object(sections)),
        ("passes".to_string(), Json::Array(passes)),
        ("counts".to_string(), Json::Object(counts)),
    ])
    .to_text()
}

#[test]
#[ignore = "a measurement, run on request with the profile feature"]
fn gate0_suite() {
    let baseline = baseline();
    let only: Option<Vec<String>> = std::env::var("GATE0_ONLY")
        .ok()
        .map(|o| o.split(',').map(str::to_string).collect());
    let work = std::env::var("GATE0_WORK").ok();
    // W2e (decision 81): GATE0_SECONDS cuts each case at that much wall-clock time (a measurement's ceiling only).
    let seconds_cap: Option<u64> = std::env::var("GATE0_SECONDS").ok().and_then(|s| s.parse().ok());
    let jsonl = std::env::var("GATE0_JSONL").ok();
    if let Some(path) = &jsonl {
        std::fs::write(path, "").expect("the JSON lines are writable");
    }
    let mut out = String::from("# W2e Gate 0: the stress suite\n\n");
    for line in REQUESTS.lines().filter(|l| !l.is_empty()) {
        let line = match &work {
            Some(w) => line.replace(PAGE_WORK, &format!("\"work\":{w}")),
            None => line.to_string(),
        };
        let j = parse(&line).expect("a request line is JSON");
        let id = j.get("id").and_then(Json::as_str).unwrap_or("?").to_string();
        let chosen = match &only {
            Some(list) => list.contains(&id),
            None => baseline.get(&id).is_some_and(|b| b.0 == "stopped"),
        };
        if !chosen {
            continue;
        }
        let request = j.get("request").unwrap_or_else(|| panic!("no request for {id}"));
        let _ = profile::take();
        let start = Instant::now();
        profile::set_deadline(seconds_cap.map(|s| start + std::time::Duration::from_secs(s)));
        let response = execute_equation(request, &mut |_| {});
        let cut = profile::was_cut();
        profile::set_deadline(None);
        let seconds = start.elapsed().as_secs_f64();
        let p = profile::take();
        let total: u64 = p.work_by_file.values().sum();
        let (kind, points) = outcome(&response);
        let kind = match (cut, seconds_cap) {
            (true, Some(s)) => format!("cut at {s} s"),
            _ => kind,
        };
        let recorded = match baseline.get(&id) {
            Some((o, w)) if *w == total && work.is_none() => format!("equal to the baseline's ({o})"),
            Some((o, w)) => format!("baseline {o}, {w}"),
            None => "no baseline".to_string(),
        };
        let _ = writeln!(
            out,
            "## {id}\n\nOutcome: {kind}{}. Native time: {seconds:.1} s. Work: {total} ({recorded}).\n",
            points.map_or(String::new(), |n| format!(", {n} points"))
        );
        sections_table(&mut out, &p, total);
        out.push('\n');
        shapes_table(&mut out, &p);
        out.push('\n');
        for (key, (calls, _, flagged)) in &p.counts {
            let _ = writeln!(out, "Counted: {key}: {flagged} of {calls}.");
        }
        if !p.counts.is_empty() {
            out.push('\n');
        }
        println!("{id}: {kind}, {seconds:.1} s, work {total} ({recorded})");
        let line = json_line(&id, &kind, points, seconds, total, &p);
        if let Some(path) = &jsonl {
            use std::io::Write as _;
            let mut file = std::fs::OpenOptions::new()
                .append(true)
                .open(path)
                .expect("the JSON lines are writable");
            writeln!(file, "{line}").expect("the JSON lines are writable");
        }
    }
    if let Ok(path) = std::env::var("GATE0_REPORT") {
        std::fs::write(path, &out).expect("the report is writable");
    }
    println!("{out}");
}
