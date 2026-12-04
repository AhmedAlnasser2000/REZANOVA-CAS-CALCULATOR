//! PORT2 G2 differential vectors, written by `tools/integration-port/vectors-exp-g2.ts` from the frozen TypeScript
//! kernel and recomputed by Rust byte for byte: for each corpus integrand of one exponential family, Hermite reduction
//! in t (the special power, the field part, the Laurent part and the residual), then the residual's monic residue
//! resultant, the nonconstant-residue witness or the constant residues' square-free decomposition, and the log terms.
//!
//! The replay lives in the crate's `harness` module, so the WebAssembly harness build runs the same code.

use rezanova_integration::execution_input::{ExecutionInput, construct_execution_input};
use rezanova_integration::exp_hermite::{check_exp_hermite, exp_hermite};
use rezanova_integration::harness::exp::replay_exp_g2;
use rezanova_integration::harness::{ctx, input};
use rezanova_integration::normalize::normalize_exponential;
use rezanova_integration::primitive::FormalDomain;

const VECTORS: &str = include_str!("vectors/exp-g2.tsv");

#[test]
fn rust_matches_the_typescript_exponential_decision_byte_for_byte() {
    let checked = replay_exp_g2(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    assert!(checked >= 80, "only {checked} vectors");
}

#[test]
fn hermite_satisfies_its_identity_on_the_corpus() {
    for line in VECTORS.lines() {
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
        let h = exp_hermite(c, &e.field, &e.input).unwrap();
        check_exp_hermite(c, &e.field, &e.input, &h).unwrap_or_else(|err| panic!("{}: {}", f[0], err.reason));
    }
}
