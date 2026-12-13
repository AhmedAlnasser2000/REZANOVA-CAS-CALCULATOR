// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT2 G4: every exponential corpus answer has a readable form that passes the derivative check, and its coverage
//! stays at least what it was measured at (no silent fallback to root sums); the non-elementary results' conditions
//! are flagged too.

mod common;

use common::{ctx, input};
use rezanova_integration::execution_input::{ExecutionInput, construct_execution_input};
use rezanova_integration::exp_decision::{ExpKind, exp_candidate};
use rezanova_integration::normalize::normalize_exponential;
use rezanova_integration::primitive::FormalDomain;
use rezanova_integration::readable::Piece;
use rezanova_integration::readable_exp::{check_readable_exponential, readable_conditions, readable_exponential};

const VECTORS: &str = include_str!("vectors/exp-g2.tsv");

#[test]
fn every_exponential_answer_has_a_checked_readable_form() {
    let (mut answers, mut familiar, mut partly, mut exact_only, mut no_logs) = (0, 0, 0, 0, 0);
    let (mut conditions, mut always_true, mut negatives, mut negative_true) = (0, 0, 0, 0);
    for line in VECTORS.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let c = &mut ctx();
        let o = FormalDomain::new(f[1]).unwrap();
        let input = input(c, &o, f[2], f[3], f[4]);
        let n = normalize_exponential(c, &o.fractions, &input).unwrap();
        let ExecutionInput::Exponential(e) =
            construct_execution_input(c, &o.fractions, f[1], &n.classification).unwrap()
        else {
            panic!("{}: not exponential", f[0])
        };
        let candidate = exp_candidate(c, &o, &e).unwrap();
        let Some(primitive) = candidate
            .primitive
            .as_ref()
            .filter(|_| candidate.kind == ExpKind::Elementary)
        else {
            let flagged = readable_conditions(c, &o, &n, &e, &candidate.conditions).unwrap();
            negatives += flagged.len();
            negative_true += flagged.iter().filter(|c| c.always_true).count();
            continue;
        };
        let readable = readable_exponential(c, &o, &n, &e, primitive, &candidate.conditions).unwrap();
        check_readable_exponential(c, &o, &n, &e, primitive, &candidate.conditions, &readable)
            .unwrap_or_else(|err| panic!("{}: {err}", f[0]));
        answers += 1;
        let groups = readable.x_groups.iter().chain(&readable.t_groups);
        let pieces: Vec<&Piece> = groups.flat_map(|g| g.pieces.iter()).collect();
        let exact = !readable.exact.is_empty() || pieces.iter().any(|p| matches!(p, Piece::RootSum { .. }));
        let shown = pieces.iter().any(|p| !matches!(p, Piece::RootSum { .. }));
        match (exact, shown) {
            (false, false) => no_logs += 1,
            (false, true) => familiar += 1,
            (true, true) => partly += 1,
            (true, false) => exact_only += 1,
        }
        conditions += readable.conditions.len();
        always_true += readable.conditions.iter().filter(|c| c.always_true).count();
    }
    std::eprintln!(
        "answers {answers}: familiar {familiar}, partly {partly}, root sum only {exact_only}, no log part {no_logs}; conditions {conditions}, always true {always_true}; non-elementary conditions {negatives}, always true {negative_true}"
    );
    // Measured on 2026-12-04 (PORT2 G4 on 51 answers, then G5's widened corpus). The 5 root-sum answers have x next
    // to e^x in a log argument, the owner's named follow-up. A change here is either a regression or an improvement to
    // record.
    assert_eq!((answers, familiar, partly, exact_only, no_logs), (69, 27, 0, 5, 37));
    assert_eq!((conditions, always_true), (152, 111));
    assert_eq!((negatives, negative_true), (66, 47));
}
