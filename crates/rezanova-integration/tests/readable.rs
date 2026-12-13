// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT1 G4: every corpus answer has a readable form (option A's familiar main line) that passes the derivative
//! check, and the coverage stays at least what it was measured at (no silent fallback to root sums).

mod common;

use common::{ctx, input};
use rezanova_integration::decision::integrate_rational;
use rezanova_integration::primitive::FormalDomain;
use rezanova_integration::readable::{Piece, check_readable, readable_rational};

const VECTORS: &str = include_str!("vectors/g2.tsv");

#[test]
fn every_corpus_answer_has_a_checked_readable_form() {
    let (mut answers, mut familiar, mut partly, mut exact_only, mut no_logs) = (0, 0, 0, 0, 0);
    let (mut conditions, mut always_true) = (0, 0);
    for line in VECTORS.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f[6] == "unsupported" || f[6].starts_with("error:") {
            continue;
        }
        let c = &mut ctx();
        let o = FormalDomain::new(f[1]).unwrap();
        let input = input(c, &o, f[2], f[3], f[4]);
        let (normalization, candidate) = integrate_rational(c, &o, &input).unwrap();
        let readable = readable_rational(c, &o, &normalization, &candidate).unwrap();
        check_readable(c, &o, &normalization, &candidate, &readable).unwrap_or_else(|e| panic!("{}: {e}", f[0]));
        answers += 1;
        let exact = readable
            .groups
            .iter()
            .any(|g| g.pieces.iter().any(|p| matches!(p, Piece::RootSum { .. })));
        let familiar_pieces = readable
            .groups
            .iter()
            .any(|g| g.pieces.iter().any(|p| !matches!(p, Piece::RootSum { .. })));
        match (exact, familiar_pieces) {
            (false, false) => no_logs += 1,
            (false, true) => familiar += 1,
            (true, true) => partly += 1,
            (true, false) => exact_only += 1,
        }
        conditions += readable.conditions.len();
        always_true += readable.conditions.iter().filter(|c| c.always_true).count();
    }
    std::eprintln!(
        "answers {answers}: familiar {familiar}, partly familiar {partly}, root sum only {exact_only}, no log part {no_logs}; conditions {conditions}, always true {always_true}"
    );
    // Measured on 2026-12-03: PORT1 G4 on 114 answers, then G5's wider corpus (spec §4) on 172. A change here is
    // either a regression or an improvement to record.
    assert_eq!((answers, familiar, partly, exact_only, no_logs), (172, 119, 1, 15, 37));
    assert_eq!((conditions, always_true), (420, 217));
}
