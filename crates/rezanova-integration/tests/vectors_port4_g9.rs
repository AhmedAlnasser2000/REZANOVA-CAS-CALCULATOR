// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G9 vectors (`vectors/port4-g9.jsonl` from G0's capture and the G9 referee, `vectors/port4-g9r.jsonl` from
//! TypeScript's recorded solves of the 47 saved problems; written by `tools/integration-port/vectors-port4-g9.mjs`):
//! lattices over C[x], ideals, Riemann–Roch spaces, residue algebras, coefficient systems, models, curves, base
//! changes and constant quotients, rebuilt in Rust and compared with TypeScript's answers; ideal norms and the
//! discriminants' transitivity checked on the way.

use rezanova_integration::harness::port4_g9::{Replayer, replay_port4_g9, replay_report};

const PINNED: &str = include_str!("vectors/records-digest.txt");

fn replay(vectors: &str, key: &str) {
    let tally = replay_port4_g9(vectors).unwrap_or_else(|e| panic!("{e}"));
    println!("{tally:?}");
    let pinned = PINNED.lines().find_map(|l| l.strip_prefix(key)).expect("pinned counts");
    assert_eq!(tally.summary(), pinned.trim(), "identical, better, both stop");
    assert_eq!(
        tally.identical + tally.better + tally.both_stop + tally.verifiers,
        vectors.lines().count()
    );
    assert!(tally.checked > 0, "the norm and transitivity checks ran");
}

#[test]
fn rust_matches_typescripts_curves_g9() {
    replay(include_str!("vectors/port4-g9.jsonl"), "port4-g9 ");
}

#[test]
fn rust_matches_typescripts_recorded_curves_g9r() {
    replay(include_str!("vectors/port4-g9r.jsonl"), "port4-g9r ");
}

#[test]
#[ignore = "diagnosis: lists every disagreement"]
fn report_g9() {
    for name in ["port4-g9", "port4-g9r"] {
        let text =
            std::fs::read_to_string(format!("{}/tests/vectors/{name}.jsonl", env!("CARGO_MANIFEST_DIR"))).unwrap();
        let (tally, errors) = replay_report(&text);
        println!("{name}: {tally:?} errors {}", errors.len());
        let mut kinds = std::collections::BTreeMap::new();
        for e in &errors {
            let kind = e
                .split('(')
                .nth(1)
                .and_then(|s| s.split(')').next())
                .unwrap_or("?")
                .to_string();
            *kinds.entry(kind).or_insert(0usize) += 1;
        }
        println!("  by kind: {kinds:?}");
        for e in errors.iter().take(12) {
            println!("  {}", &e[..e.len().min(400)]);
        }
    }
}

#[test]
#[ignore = "diagnosis: the slowest vectors"]
fn timing_g9() {
    let name = std::env::var("G9_FILE").unwrap_or_else(|_| "port4-g9".into());
    let text = std::fs::read_to_string(format!("{}/tests/vectors/{name}.jsonl", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let mut r = Replayer::default();
    let mut slow = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let start = std::time::Instant::now();
        let outcome = r.line(line);
        let ms = start.elapsed().as_millis();
        let kind = line
            .split("\"k\":\"")
            .nth(1)
            .and_then(|s| s.split('"').next())
            .unwrap_or("?")
            .to_string();
        if ms > 500 || outcome.is_err() {
            println!(
                "vector {} ({kind}) {ms} ms {}",
                i + 1,
                outcome
                    .err()
                    .map(|e| e[..e.len().min(160)].to_string())
                    .unwrap_or_default()
            );
        }
        slow.push((ms, i + 1, kind));
    }
    let mut kinds = std::collections::BTreeMap::new();
    for (ms, _, kind) in &slow {
        let e = kinds.entry(kind.clone()).or_insert((0u128, 0usize));
        e.0 += ms;
        e.1 += 1;
    }
    slow.sort();
    let total: u128 = slow.iter().map(|s| s.0).sum();
    println!("{:?}\ntotal {total} ms; by kind (ms, vectors) {kinds:?}", r.tally());
    println!("slowest {:?}", &slow[slow.len().saturating_sub(10)..]);
}

#[test]
#[ignore = "diagnosis: chosen vectors (G9_FILE, G9_LINES=1,2,3) with their whole errors"]
fn probe_g9() {
    let name = std::env::var("G9_FILE").unwrap_or_else(|_| "port4-g9".into());
    let path = if name.contains('/') {
        name.clone()
    } else {
        format!("{}/tests/vectors/{name}.jsonl", env!("CARGO_MANIFEST_DIR"))
    };
    let wanted: Vec<usize> = std::env::var("G9_LINES")
        .unwrap_or_default()
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    let text = std::fs::read_to_string(path).unwrap();
    let kinds: Vec<String> = std::env::var("G9_KINDS")
        .unwrap_or_default()
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|s| format!("\"k\":\"{s}\""))
        .collect();
    let mut r = Replayer::default();
    for (i, line) in text.lines().enumerate() {
        if wanted.contains(&(i + 1)) {
            println!("vector {}: {:?}", i + 1, r.line(line));
        } else if kinds.iter().any(|k| line.starts_with(&format!("{{{k}")))
            && let Err(e) = r.line(line)
        {
            println!("vector {}: {}", i + 1, &e[..e.len().min(300)]);
        }
    }
    println!("{:?}", r.tally());
}

#[test]
#[ignore = "measurement: Rust's time for each referee case (G9_FILE), as `case<TAB>first ms<TAB>best ms`"]
fn bench_g9() {
    let name = std::env::var("G9_FILE").unwrap_or_else(|_| "port4-g9".into());
    let text = std::fs::read_to_string(format!("{}/tests/vectors/{name}.jsonl", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let origin = std::time::Instant::now();
    let now = || origin.elapsed().as_secs_f64() * 1e3;
    let mut r = Replayer::default();
    for line in text.lines().filter(|l| l.contains("\"case\":")) {
        let case = line
            .split("\"case\":\"")
            .nth(1)
            .and_then(|s| s.split('"').next())
            .unwrap_or("?");
        match r.time(line, &now) {
            Ok((cold, best)) => println!("{case}\t{cold:.2}\t{best:.3}"),
            Err(e) => println!("{case}\terror {e}"),
        }
    }
}
