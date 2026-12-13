// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT2 G2 differential vectors, written by `tools/integration-port/vectors-exp-g2.ts` from the frozen TypeScript
//! kernel and recomputed by Rust byte for byte: for each corpus integrand of one exponential family, Hermite reduction
//! in t (the special power, the field part, the Laurent part and the residual), then the residual's monic residue
//! resultant, the nonconstant-residue witness or the constant residues' square-free decomposition, and the log terms;
//! then the candidate: its kind, the Laurent remainder and its Risch equations, the antiderivative and the conditions.
//!
//! The replay lives in the crate's `harness` module, so the WebAssembly harness build runs the same code.

use rezanova_integration::admission::FirstElement;
use rezanova_integration::differential::Differential;
use rezanova_integration::execution::Ctx;
use rezanova_integration::execution_input::ExponentialInput;
use rezanova_integration::execution_input::{ExecutionInput, construct_execution_input};
use rezanova_integration::exp_decision::{ExpKind, exp_candidate, log_derivative};
use rezanova_integration::field::Ring;
use rezanova_integration::first_hermite::{check_first_hermite, first_hermite};
use rezanova_integration::harness::exp::replay_exp_g2;
use rezanova_integration::harness::{ctx, input};
use rezanova_integration::normalize::normalize_exponential;
use rezanova_integration::primitive::FormalDomain;
use rezanova_integration::rde::check_rde_solution;

const VECTORS: &str = include_str!("vectors/exp-g2.tsv");

#[test]
fn rust_matches_the_typescript_exponential_decision_byte_for_byte() {
    let checked = replay_exp_g2(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    assert!(checked >= 101, "only {checked} vectors");
}

/// Each corpus integrand of one exponential family: its name, domain and input.
fn corpus() -> Vec<(String, FormalDomain, Box<ExponentialInput>)> {
    VECTORS
        .lines()
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            let c = &mut ctx();
            let o = FormalDomain::new(f[1]).unwrap();
            let i = input(c, &o, f[2], f[3], f[4]).unwrap();
            let n = normalize_exponential(c, &o.fractions, &i).unwrap();
            let ExecutionInput::Exponential(e) =
                construct_execution_input(c, &o.fractions, f[1], &n.classification).unwrap()
            else {
                panic!("{}: not exponential", f[0])
            };
            (f[0].to_string(), o, e)
        })
        .collect()
}

#[test]
fn hermite_satisfies_its_identity_on_the_corpus() {
    for (name, _, e) in corpus() {
        let c = &mut ctx();
        let h = first_hermite(c, &e.field, &e.input).unwrap();
        check_first_hermite(c, &e.field, &e.input, &h).unwrap_or_else(|err| panic!("{name}: {}", err.reason));
    }
}

/// D(field part) + Σ D(log terms).
fn derivative(
    c: &mut Ctx,
    e: &ExponentialInput,
    field_part: &FirstElement,
    terms: &[rezanova_integration::first_residue::LogTerm],
) -> FirstElement {
    let mut sum = e.field.derive(c, field_part).unwrap();
    for t in terms {
        let d = log_derivative(c, &e.field, t).unwrap();
        sum = e.field.add(c, &sum, &d).unwrap();
    }
    sum
}

#[test]
fn every_elementary_candidate_differentiates_to_its_integrand() {
    let mut kinds = [0; 3];
    for (name, o, e) in corpus() {
        let c = &mut ctx();
        let candidate = exp_candidate(c, &o, &e).unwrap();
        kinds[candidate.kind as usize] += 1;
        if let Some(r) = &candidate.remainder {
            // Every Risch solution solves its equation; only the last may be missing, and only when non-elementary.
            let k = e.field.base();
            for (i, (component, rde)) in r.sum.components.iter().zip(&r.sum.solved).enumerate() {
                let group = &r.sum.groups[component.group];
                match &rde.particular {
                    Some(y) => {
                        let n = k.of_integer(c, &component.exponent).unwrap();
                        let a = k.mul(c, &n, &r.sum.derivative).unwrap();
                        check_rde_solution(c, k, &a, &group.coefficient, y)
                            .unwrap_or_else(|err| panic!("{name}: {}", err.reason));
                    }
                    None => assert!(
                        i + 1 == r.sum.solved.len() && candidate.kind == ExpKind::Laurent,
                        "{name}"
                    ),
                }
            }
            // The remainder is what the residue logs leave of the Laurent part and the residual.
            let h = &candidate.hermite;
            let residue_terms = candidate.residue.as_ref().map_or(&[][..], |r| &r.terms);
            let logs = derivative(c, &e, &e.field.zero(), residue_terms);
            let rest = e.field.add(c, &h.laurent, &h.residual).unwrap();
            assert_eq!(e.field.sub(c, &rest, &logs).unwrap(), r.value, "{name}");
        }
        match (&candidate.primitive, candidate.kind) {
            (Some(p), ExpKind::Elementary) => {
                let d = derivative(c, &e, &p.field_part, &p.terms);
                assert_eq!(
                    d, e.input,
                    "{name}: the antiderivative's derivative is not the integrand"
                );
            }
            (None, ExpKind::NonconstantResidue | ExpKind::Laurent) => {}
            _ => panic!("{name}: kind and primitive disagree"),
        }
    }
    assert_eq!(
        kinds,
        [69, 26, 6],
        "elementary, nonconstant-residue, Laurent (G5's widened corpus)"
    );
}
