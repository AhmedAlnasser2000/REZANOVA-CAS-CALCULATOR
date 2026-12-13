// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT2 G3a: independent verification and proof kind 2 over the exponential corpus.
//! - **Round trips:** every elementary candidate certifies and exports, replays against its own lowered input, and
//!   re-encodes to the same bytes.
//! - **Rejections:** a tampered value (answer, binding, conditions or certificate), a tampered byte, a truncated or
//!   extended file, another problem's proof, and out-of-bounds input are all rejected.
//! - **No producers on replay:** the replay path never names a producer.

mod common;

use common::{ctx, input};
use rezanova_integration::differential::Differential;
use rezanova_integration::execution::{Code, Ctx};
use rezanova_integration::execution_input::{ExecutionInput, ExponentialInput, construct_execution_input};
use rezanova_integration::exp_decision::{ExpKind, exp_candidate};
use rezanova_integration::exp_verify::{ExponentialProof, certify_exponential, check_exponential};
use rezanova_integration::field::Ring;
use rezanova_integration::first_primitive::{certify_log_term, conditions, lift, residue_ring};
use rezanova_integration::normalize::{NormalizationInput, normalize_exponential};
use rezanova_integration::primitive::FormalDomain;
use rezanova_integration::proof::exp::{
    decode_exponential, encode_exponential, export_exponential, replay_exponential,
};
use rezanova_integration::proof::{Bounds, DEFAULT_BOUNDS};
use rezanova_integration::subresultant::resultant;

const VECTORS: &str = include_str!("vectors/exp-g2.tsv");

struct Case {
    name: String,
    o: FormalDomain,
    input: NormalizationInput,
    e: ExponentialInput,
    proof: ExponentialProof,
    bytes: Vec<u8>,
}

/// Every elementary corpus integrand, certified and encoded.
fn cases() -> Vec<Case> {
    let mut out = Vec::new();
    for line in VECTORS.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if !f.contains(&"K:elementary") {
            continue;
        }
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
        assert_eq!(candidate.kind, ExpKind::Elementary);
        let proof = certify_exponential(c, &e, &candidate).unwrap_or_else(|err| panic!("{}: {}", f[0], err.reason));
        let bytes = encode_exponential(c, &proof).unwrap();
        out.push(Case {
            name: f[0].into(),
            o,
            input,
            e: *e,
            proof,
            bytes,
        });
    }
    out
}

fn replay(c: &Case, bytes: &[u8]) -> Result<ExponentialProof, Code> {
    replay_exponential(&mut ctx(), &c.o, &c.input, bytes, DEFAULT_BOUNDS)
        .map(|(_, p)| p)
        .map_err(|e| e.code)
}

#[test]
fn every_corpus_answer_certifies_exports_and_replays() {
    let cases = cases();
    assert_eq!(cases.len(), 69, "the corpus's elementary answers");
    for case in &cases {
        let c = &mut ctx();
        assert_eq!(
            encode_exponential(c, &case.proof).unwrap(),
            case.bytes,
            "{}: deterministic bytes",
            case.name
        );
        assert_eq!(
            export_exponential(c, &case.e, &case.proof).unwrap(),
            case.bytes,
            "{}: export",
            case.name
        );
        assert_eq!(replay(case, &case.bytes).unwrap(), case.proof, "{}: replay", case.name);
        let decoded = decode_exponential(c, &case.o, &case.bytes, DEFAULT_BOUNDS).unwrap();
        assert_eq!(
            encode_exponential(c, &decoded).unwrap(),
            case.bytes,
            "{}: canonical",
            case.name
        );
    }
}

/// Changes each value of a proof in turn; every change must fail the check.
#[test]
fn tampered_values_are_rejected() {
    let cases = cases();
    let with_terms: Vec<&Case> = cases
        .iter()
        .filter(|c| !c.proof.primitive.terms.is_empty())
        .take(12)
        .collect();
    assert!(
        with_terms.len() >= 8,
        "only {} answers with log terms",
        with_terms.len()
    );
    for case in with_terms {
        let (o, field) = (&case.o, &case.e.field);
        let (k, fz) = (&o.fractions, residue_ring(field).unwrap());
        let (one, x) = (
            field.one(),
            field
                .embed(&mut ctx(), k.from_poly(o.x.x(&mut ctx()).unwrap()))
                .unwrap(),
        );
        let mut mutants: Vec<(&str, ExponentialProof)> = Vec::new();
        let mut m = |label: &'static str, change: &dyn Fn(&mut ExponentialProof, &mut Ctx)| {
            let mut p = case.proof.clone();
            change(&mut p, &mut ctx());
            mutants.push((label, p));
        };
        m("added constant", &|p, c| {
            p.primitive.field_part = field.add(c, &p.primitive.field_part, &one).unwrap()
        });
        m("field part", &|p, c| {
            p.primitive.field_part = field.add(c, &p.primitive.field_part, &x).unwrap()
        });
        m("modulus", &|p, c| {
            let t = &mut p.primitive.terms[0];
            t.modulus = o.z.add(c, &t.modulus, &o.z.one()).unwrap();
        });
        m("weight", &|p, c| {
            let t = &mut p.primitive.terms[0];
            t.weight = o.z.add(c, &t.weight, &o.z.one()).unwrap();
        });
        m("argument", &|p, c| {
            let t = &mut p.primitive.terms[0];
            t.argument = fz.add(c, &t.argument, &fz.one()).unwrap();
        });
        m("scaled argument", &|p, c| {
            let t = &mut p.primitive.terms[0];
            let two = fz.of_integer(c, &2u64.into()).unwrap();
            t.argument = fz.mul(c, &t.argument, &two).unwrap();
        });
        m("norm", &|p, c| {
            let t = &mut p.primitive.terms[0];
            t.norm = field.add(c, &t.norm, &t.norm).unwrap();
        });
        m("dropped condition", &|p, _| {
            p.conditions.pop();
        });
        m("condition value", &|p, c| {
            let z = p.conditions.last_mut().unwrap();
            z.value = field.add(c, &z.value, &one).unwrap();
        });
        m("condition path", &|p, _| {
            p.conditions[0].path.push('x');
        });
        m("binding argument", &|p, c| {
            let two = k.of_integer(c, &2u64.into()).unwrap();
            p.argument = k.mul(c, &p.argument, &two).unwrap();
        });
        m("binding input", &|p, c| p.input = field.add(c, &p.input, &one).unwrap());
        m("dropped term", &|p, _| {
            p.primitive.terms.pop();
            p.certificate.terms.pop();
        });
        m("inverse", &|p, c| {
            let t = &mut p.certificate.terms[0];
            t.inverse = fz.add(c, &t.inverse, &fz.one()).unwrap();
        });
        m("log derivative", &|p, c| {
            let t = &mut p.certificate.terms[0];
            t.log_derivative = fz.add(c, &t.log_derivative, &fz.one()).unwrap();
        });
        m("trace", &|p, c| {
            let t = &mut p.certificate.terms[0];
            t.trace = field.add(c, &t.trace, &one).unwrap();
        });
        m("derivative", &|p, c| {
            p.certificate.derivative = field.add(c, &p.certificate.derivative, &one).unwrap()
        });
        for (label, p) in mutants {
            let result = check_exponential(&mut ctx(), &case.e, &p);
            assert!(result.is_err(), "{}: a tampered {label} was accepted", case.name);
        }
    }
}

/// The proof of `p`'s answer rebuilt consistently: norms, conditions and the certificate recomputed.
fn rebuilt(case: &Case, mut p: ExponentialProof) -> ExponentialProof {
    let (c, field) = (&mut ctx(), &case.e.field);
    let fz = residue_ring(field).unwrap();
    let mut derivative = field.derive(c, &p.primitive.field_part).unwrap();
    p.certificate.terms.clear();
    for t in &mut p.primitive.terms {
        let lifted = lift(c, field, &fz, &t.modulus).unwrap();
        t.norm = resultant(c, &fz, &lifted, &t.argument).unwrap();
        let certificate = certify_log_term(c, field, t).unwrap();
        derivative = field.add(c, &derivative, &certificate.trace).unwrap();
        p.certificate.terms.push(certificate);
    }
    p.certificate.derivative = derivative;
    p.conditions = conditions(c, &case.e, Some(&p.primitive)).unwrap();
    p
}

/// Answers that are correct but not canonical (an added constant, a log argument scaled by a constant) are rejected
/// by the canonical-form rules themselves, even with every other value made consistent.
#[test]
fn consistent_but_noncanonical_answers_are_rejected() {
    let cases = cases();
    let mut checked = 0;
    for case in cases.iter().filter(|c| !c.proof.primitive.terms.is_empty()).take(8) {
        let (c, field) = (&mut ctx(), &case.e.field);
        let fz = residue_ring(field).unwrap();
        let reason = |p: &ExponentialProof| check_exponential(&mut ctx(), &case.e, p).unwrap_err().reason;
        let mut constant = case.proof.clone();
        constant.primitive.field_part = field.add(c, &constant.primitive.field_part, &field.one()).unwrap();
        assert_eq!(
            reason(&rebuilt(case, constant)),
            "the field part has a constant term",
            "{}",
            case.name
        );
        let mut scaled = case.proof.clone();
        let two = fz.of_integer(c, &2u64.into()).unwrap();
        let t = &mut scaled.primitive.terms[0];
        t.argument = fz.mul(c, &t.argument, &two).unwrap();
        let reason = reason(&rebuilt(case, scaled));
        assert!(
            reason.starts_with("log argument must be monic"),
            "{}: {reason}",
            case.name
        );
        checked += 1;
    }
    assert!(checked >= 8);
}

/// Flips bit 0 of every byte, truncates at every length and appends a byte: never accepted.
#[test]
fn tampered_bytes_are_rejected() {
    let mut cases = cases();
    cases.retain(|c| !c.proof.primitive.terms.is_empty());
    cases.sort_by_key(|c| c.bytes.len());
    for case in cases.iter().take(3) {
        for i in 0..case.bytes.len() {
            let mut b = case.bytes.clone();
            b[i] ^= 1;
            assert!(
                replay(case, &b).is_err(),
                "{}: byte {i} flipped was accepted",
                case.name
            );
        }
        for n in 0..case.bytes.len() {
            assert!(
                replay(case, &case.bytes[..n]).is_err(),
                "{}: truncated to {n} was accepted",
                case.name
            );
        }
        let mut longer = case.bytes.clone();
        longer.push(0);
        assert_eq!(
            replay(case, &longer).unwrap_err(),
            Code::InvalidInput,
            "{}: trailing byte",
            case.name
        );
    }
}

#[test]
fn a_proof_does_not_replay_for_another_integrand() {
    let cases = cases();
    let a = &cases[0];
    let b = cases.iter().find(|c| c.proof.input != a.proof.input).unwrap();
    assert_eq!(replay(b, &a.bytes).unwrap_err(), Code::VerificationFailed);
}

#[test]
fn decoding_stays_within_its_bounds() {
    let cases = cases();
    let case = cases.iter().find(|c| !c.proof.primitive.terms.is_empty()).unwrap();
    let small = |bounds: Bounds| {
        replay_exponential(&mut ctx(), &case.o, &case.input, &case.bytes, bounds)
            .unwrap_err()
            .code
    };
    let n = case.bytes.len();
    assert_eq!(
        small(Bounds {
            bytes: n - 1,
            ..DEFAULT_BOUNDS
        }),
        Code::InvalidInput
    );
    assert_eq!(
        small(Bounds {
            nodes: 5,
            ..DEFAULT_BOUNDS
        }),
        Code::InvalidInput
    );
    assert_eq!(
        small(Bounds {
            depth: 1,
            ..DEFAULT_BOUNDS
        }),
        Code::InvalidInput
    );
    // A rational proof's kind is not an exponential proof's.
    for (at, value) in [(0, b'X'), (4, 2), (5, 1)] {
        let mut b = case.bytes.clone();
        b[at] = value;
        assert_eq!(replay(case, &b).unwrap_err(), Code::InvalidInput, "header byte {at}");
    }
}

/// Replay must never produce: its source may not name Hermite, residues, the Risch solver, a candidate producer or
/// an inverse computation.
#[test]
fn replay_never_runs_a_producer() {
    let sources = [
        ("proof/exp.rs", include_str!("../src/proof/exp.rs")),
        ("proof/wire.rs", include_str!("../src/proof/wire.rs")),
        ("exp_verify/check.rs", include_str!("../src/exp_verify/check.rs")),
    ];
    let producers = [
        "first_hermite",
        "first_residues",
        "integrate_sum",
        "solve_rde",
        "exp_candidate",
        "rational_candidate",
        "analyze_unit",
        "certify_log_term",
        "certify_exponential",
        "extended_gcd",
        "log_derivative(",
    ];
    for (file, text) in sources {
        for p in producers {
            assert!(!text.contains(p), "{file} names the producer {p}");
        }
    }
}
