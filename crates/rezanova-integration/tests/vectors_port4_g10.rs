// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G10 vectors (`vectors/port4-g10.jsonl` from G0's capture and the G10 referee, `vectors/port4-g10r.jsonl` from
//! TypeScript's recorded solves of the 47 saved problems; written by `tools/integration-port/vectors-port4-g10.mjs`):
//! places, valuations, divisors, principal divisors, Riemann–Roch on divisors, local expansions, canonical divisors,
//! curve geometry, good reduction, place integral models and the hyperelliptic class routes, rebuilt in Rust and
//! compared with TypeScript's answers; the adopted checks (the norm identity, the genus from the discriminants, Hess's
//! weight identity) run on the way.

use rezanova_integration::harness::port4_g10::{Replayer, answer_text, replay_port4_g10, replay_report};

const PINNED: &str = include_str!("vectors/records-digest.txt");

fn replay(vectors: &str, key: &str) {
    let tally = replay_port4_g10(vectors).unwrap_or_else(|e| panic!("{e}"));
    println!("{tally:?}");
    let pinned = PINNED.lines().find_map(|l| l.strip_prefix(key)).expect("pinned counts");
    assert_eq!(tally.summary(), pinned.trim(), "identical, better, both stop");
    assert_eq!(
        tally.identical + tally.better + tally.both_stop + tally.verifiers,
        vectors.lines().count()
    );
    assert!(tally.checked > 0, "the adopted checks ran");
}

#[test]
fn rust_matches_typescripts_places_g10() {
    replay(include_str!("vectors/port4-g10.jsonl"), "port4-g10 ");
}

#[test]
fn rust_matches_typescripts_recorded_places_g10r() {
    replay(include_str!("vectors/port4-g10r.jsonl"), "port4-g10r ");
}

fn file(name: &str) -> String {
    let path = if name.contains('/') {
        name.to_string()
    } else {
        format!("{}/tests/vectors/{name}.jsonl", env!("CARGO_MANIFEST_DIR"))
    };
    std::fs::read_to_string(path).unwrap()
}

#[test]
#[ignore = "diagnosis: lists every disagreement"]
fn report_g10() {
    for name in ["port4-g10", "port4-g10r"] {
        let (tally, errors) = replay_report(&file(name));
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
        for e in errors.iter().take(16) {
            println!("  {}", &e[..e.len().min(400)]);
        }
    }
}

#[test]
#[ignore = "diagnosis: Rust's answers to chosen vectors (G10_FILE, G10_LINES=1,2,3) written to G10_OUT/<line>.json"]
fn answers_g10() {
    let name = std::env::var("G10_FILE").unwrap_or_else(|_| "port4-g10r".into());
    let out = std::env::var("G10_OUT").expect("G10_OUT");
    let inside = std::env::var("G10_INSIDE").is_ok();
    let wanted: Vec<usize> = std::env::var("G10_LINES")
        .unwrap_or_default()
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    for (i, line) in file(&name).lines().enumerate() {
        if wanted.contains(&(i + 1)) {
            let answer = answer_text(line, inside).unwrap_or_else(|e| format!("error {e}"));
            std::fs::write(format!("{out}/{}.json", i + 1), answer).unwrap();
        }
    }
}

#[test]
#[ignore = "diagnosis: the slowest vectors (G10_FILE)"]
fn timing_g10() {
    let name = std::env::var("G10_FILE").unwrap_or_else(|_| "port4-g10r".into());
    let text = file(&name);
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
#[ignore = "measurement: Rust's time for each referee case (G10_FILE), as `case<TAB>first ms<TAB>best ms`"]
fn bench_g10() {
    let name = std::env::var("G10_FILE").unwrap_or_else(|_| "port4-g10".into());
    let text = file(&name);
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
