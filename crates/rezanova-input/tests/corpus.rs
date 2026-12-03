//! The Equation parity corpus (`tools/equation-parity/corpus.json`, 1,540 rows): every row either reads or gives a
//! typed error, nothing panics, and every row that reads survives the round trip. The error classes are counted and
//! pinned, so any change in what the reader accepts is a visible, reviewed change.

mod common;

use std::collections::BTreeMap;

use common::{parse_json, round_trip};
use rezanova_input::parse_math;

fn corpus() -> Vec<String> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/equation-parity/corpus.json");
    let json = parse_json(&std::fs::read_to_string(path).expect("corpus.json"));
    let cases = json.get("cases").expect("cases").as_array();
    cases
        .iter()
        .map(|c| c.get("latex").and_then(|l| l.as_str()).expect("latex").to_string())
        .collect()
}

#[test]
fn every_corpus_row_reads_or_gives_a_typed_error() {
    let rows = corpus();
    assert_eq!(rows.len(), 1540);
    let mut errors: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut read = 0;
    for row in &rows {
        match parse_math(row) {
            Ok(_) => {
                round_trip(row);
                read += 1;
            }
            Err(e) => {
                assert!(e.start <= e.end && e.end <= row.len(), "{row:?}: span {e:?}");
                errors.entry(e.kind.class().to_string()).or_default().push(row.clone());
            }
        }
    }
    for (class, rows) in &errors {
        println!("{class}: {}", rows.len());
        for row in rows {
            println!("    {row}");
        }
    }
    let counts: Vec<(&str, usize)> = errors.iter().map(|(k, v)| (k.as_str(), v.len())).collect();
    println!("read {read} of {}", rows.len());
    assert_eq!(counts, EXPECTED_ERRORS, "error classes changed");
}

/// The corpus rows the reader rejects, by class (reviewed; INPUT1 spec §8): rows typed only partly (`x=`, `=b`,
/// `\sqrt[3]`), placeholders and outputs that are not inputs (`\sin(\cdot)`, `\substack{…`, `Factor z-a=0 has
/// multiplicity 3.`), ASCII relations that are not LaTeX (`<=`, `=<`), seven unbalanced bars, and command names
/// that TeX reads as one word (`\quadx`, `\imaginaryIx`).
const EXPECTED_ERRORS: &[(&str, usize)] = &[
    ("expected-operand", 36),
    ("missing-argument", 2),
    ("unclosed", 1),
    ("unexpected", 2),
    ("unknown-command", 13),
];
