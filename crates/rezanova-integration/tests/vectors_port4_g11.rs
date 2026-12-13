// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G11 vectors (`vectors/port4-g11.jsonl` from G0's capture and the G11 referee, `vectors/port4-g11r.jsonl` from
//! TypeScript's recorded solves of the 47 saved problems; written by `tools/integration-port/vectors-port4-g11.mjs`):
//! the differential and its pole coverage, the connection and Hermite's reduction, infinity, the reduction to simple
//! poles with its residues, exactness, residues (direct, covered, split, related), trace-log primitives and their
//! derivatives, the genus-zero route and exactness on rational presentations, rebuilt in Rust and compared with
//! TypeScript's results (owner, 2026-12-12: results, not steps).

use rezanova_integration::harness::port4_g11::{answer_text, replay_port4_g11, replay_report};

const PINNED: &str = include_str!("vectors/records-digest.txt");

fn replay(vectors: &str, key: &str) {
    let tally = replay_port4_g11(vectors).unwrap_or_else(|e| panic!("{e}"));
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
fn rust_matches_typescripts_results_g11() {
    replay(include_str!("vectors/port4-g11.jsonl"), "port4-g11 ");
}

#[test]
fn rust_matches_typescripts_recorded_results_g11r() {
    replay(include_str!("vectors/port4-g11r.jsonl"), "port4-g11r ");
}

fn file(name: &str) -> String {
    let dir = std::env::var("G11_DIR").unwrap_or_else(|_| format!("{}/tests/vectors", env!("CARGO_MANIFEST_DIR")));
    std::fs::read_to_string(format!("{dir}/{name}.jsonl")).unwrap()
}

#[test]
#[ignore = "diagnosis: lists every disagreement (G11_DIR: the vectors' directory)"]
fn report_g11() {
    for name in ["port4-g11", "port4-g11r"] {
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
        for e in errors.iter().take(24) {
            println!("  {}", &e[..e.len().min(500)]);
        }
    }
}

#[test]
#[ignore = "diagnosis: Rust's answers to chosen vectors (G11_FILE, G11_LINES=1,2,3) written to G11_OUT/<line>.json"]
fn answers_g11() {
    let name = std::env::var("G11_FILE").unwrap_or_else(|_| "port4-g11r".into());
    let out = std::env::var("G11_OUT").expect("G11_OUT");
    let wanted: Vec<usize> = std::env::var("G11_LINES")
        .unwrap_or_default()
        .split(',')
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    for (i, line) in file(&name).lines().enumerate() {
        if wanted.contains(&(i + 1)) {
            let answer = answer_text(line).unwrap_or_else(|e| format!("error {e}"));
            std::fs::write(format!("{out}/{}.json", i + 1), answer).unwrap();
        }
    }
}

#[test]
#[ignore = "decision 11's measurement: the genus-zero route on G11_MEASURE's inputs (one run, release)"]
fn measure_genus_zero_g11() {
    use rezanova_integration::harness::port4_g11::measure_genus_zero;
    let path = std::env::var("G11_MEASURE").expect("G11_MEASURE");
    let start = std::time::Instant::now();
    let now = move || start.elapsed().as_secs_f64();
    println!("name\troute\tcold_s\tbest_s\tterms\tdegree\tbytes");
    for line in std::fs::read_to_string(path).unwrap().lines() {
        let name = line
            .split("\"name\": \"")
            .nth(1)
            .and_then(|s| s.split('"').next())
            .unwrap_or("?")
            .to_string();
        match measure_genus_zero(line, &now) {
            Ok(f) => println!(
                "{name}\thybrid\t{:.4}\t{:.4}\t{}\t{}\t{}",
                f.cold, f.best, f.terms, f.degree, f.bytes
            ),
            Err(e) => println!("{name}\terror\t{e}"),
        }
    }
}

#[test]
#[ignore = "measurement: Rust's time per vector (G11_FILE in G11_DIR), one line per vector: line, case, kind, cold, best"]
fn timing_g11() {
    use rezanova_integration::harness::port4_g11::time_line;
    let name = std::env::var("G11_FILE").unwrap_or_else(|_| "port4-g11".into());
    let start = std::time::Instant::now();
    let now = move || start.elapsed().as_secs_f64();
    for (i, line) in file(&name).lines().enumerate() {
        let field = |key: &str| {
            line.split(&format!("\"{key}\":\""))
                .nth(1)
                .and_then(|s| s.split('"').next())
                .unwrap_or("")
                .to_string()
        };
        let (cold, best) = time_line(line, &now).unwrap();
        println!("{}\t{}\t{}\t{cold:.5}\t{best:.5}", i + 1, field("case"), field("k"));
    }
}

#[test]
#[ignore = "the outside reviews' cases against their exact answers (G11_REVIEW: the cases' file), in Rust only"]
fn review_g11() {
    use rezanova_integration::harness::port4_g11::review_case;
    let path = std::env::var("G11_REVIEW").expect("G11_REVIEW");
    let (mut agree, mut differ) = (0, 0);
    for line in std::fs::read_to_string(path).unwrap().lines() {
        let get = |key: &str| {
            line.split(&format!("\"{key}\": \""))
                .nth(1)
                .and_then(|s| s.split('"').next())
                .unwrap_or("?")
                .to_string()
        };
        let genus_zero = line.contains("\"genus_zero\": true");
        let expected = if genus_zero {
            format!("{} elementary", get("expect"))
        } else {
            get("expect")
        };
        let got = review_case(line).unwrap_or_else(|e| format!("error {e}"));
        if got == expected {
            agree += 1;
        } else {
            differ += 1;
            println!("{}: expected {expected}, got {got}", get("name"));
        }
    }
    println!("agree {agree}, differ {differ}");
    assert_eq!(differ, 0);
}
