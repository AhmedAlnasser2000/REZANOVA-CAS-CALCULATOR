// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT1 G3: independent verification and proof format v1 over the corpus.
//! - **Round trips:** every candidate certifies and exports, replays against its own lowered input, and re-encodes to
//!   the same bytes.
//! - **Rejections:** a tampered value, a tampered byte, a truncated or extended file, another problem's proof, and
//!   out-of-bounds input are all rejected.
//! - **No producers on replay:** the replay path never names a producer.

mod common;

use common::{ctx, input};
use rezanova_integration::decision::integrate_rational;
use rezanova_integration::execution::{Code, Ctx};
use rezanova_integration::field::Ring;
use rezanova_integration::normalize::NormalizationInput;
use rezanova_integration::primitive::FormalDomain;
use rezanova_integration::proof::{
    Bounds, DEFAULT_BOUNDS, RationalProof, decode_rational, encode_rational, export_rational, replay_rational,
};
use rezanova_integration::verify::{certify_rational, check_rational, residue_ring};

const VECTORS: &str = include_str!("vectors/g2.tsv");

struct Case {
    name: String,
    o: FormalDomain,
    input: NormalizationInput,
    proof: RationalProof,
    bytes: Vec<u8>,
}

/// Every corpus integrand that reaches a candidate, certified and encoded.
fn cases() -> Vec<Case> {
    let mut out = Vec::new();
    for line in VECTORS.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        if f[6] == "unsupported" || f[6].starts_with("error:") {
            continue;
        }
        let c = &mut ctx();
        let o = FormalDomain::new(f[1]).unwrap();
        let input = input(c, &o, f[2], f[3], f[4]);
        let (normalization, candidate) = integrate_rational(c, &o, &input).unwrap();
        let certificate = certify_rational(c, &o, &normalization.integrand, &candidate).unwrap();
        let proof = RationalProof { candidate, certificate };
        let bytes = encode_rational(c, &proof).unwrap();
        out.push(Case {
            name: f[0].into(),
            o,
            input,
            proof,
            bytes,
        });
    }
    out
}

fn replay(c: &Case, bytes: &[u8]) -> Result<RationalProof, Code> {
    replay_rational(&mut ctx(), &c.o, &c.input, bytes, DEFAULT_BOUNDS)
        .map(|(_, p)| p)
        .map_err(|e| e.code)
}

#[test]
fn every_corpus_answer_certifies_exports_and_replays() {
    let cases = cases();
    assert!(cases.len() >= 110, "only {} cases", cases.len());
    for case in &cases {
        let c = &mut ctx();
        assert_eq!(
            encode_rational(c, &case.proof).unwrap(),
            case.bytes,
            "{}: deterministic bytes",
            case.name
        );
        assert_eq!(
            export_rational(c, &case.o, &case.proof).unwrap(),
            case.bytes,
            "{}: export",
            case.name
        );
        assert_eq!(replay(case, &case.bytes).unwrap(), case.proof, "{}: replay", case.name);
        let decoded = decode_rational(c, &case.o, &case.bytes, DEFAULT_BOUNDS).unwrap();
        assert_eq!(
            encode_rational(c, &decoded).unwrap(),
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
        .filter(|c| !c.proof.candidate.terms.is_empty())
        .take(12)
        .collect();
    assert!(with_terms.len() >= 8);
    for case in with_terms {
        let (o, c) = (&case.o, &mut ctx());
        let ra = residue_ring(o).unwrap();
        let k = &o.fractions;
        let one = k.one();
        let mut mutants: Vec<(&str, RationalProof)> = Vec::new();
        let mut m = |label: &'static str, change: &dyn Fn(&mut RationalProof, &mut Ctx)| {
            let mut p = case.proof.clone();
            change(&mut p, &mut ctx());
            mutants.push((label, p));
        };
        m("rational part", &|p, c| {
            p.candidate.rational_part = k.add(c, &p.candidate.rational_part, &one).unwrap()
        });
        m("modulus", &|p, c| {
            let t = &mut p.candidate.terms[0];
            t.modulus = o.z.add(c, &t.modulus, &o.z.one()).unwrap();
        });
        m("weight", &|p, c| {
            let t = &mut p.candidate.terms[0];
            t.weight = o.z.add(c, &t.weight, &o.z.one()).unwrap();
        });
        m("argument", &|p, c| {
            let t = &mut p.candidate.terms[0];
            t.argument = o.arguments.add(c, &t.argument, &o.arguments.one()).unwrap();
        });
        m("norm", &|p, c| {
            let t = &mut p.candidate.terms[0];
            t.norm = o.x.add(c, &t.norm, &t.norm).unwrap();
        });
        m("input denominator", &|p, c| {
            let d = &p.candidate.conditions.input_denominator;
            p.candidate.conditions.input_denominator = o.x.add(c, d, &o.x.one()).unwrap();
        });
        m("rational denominator", &|p, c| {
            let x = o.x.x(c).unwrap();
            let d = &p.candidate.conditions.rational_denominator;
            p.candidate.conditions.rational_denominator = o.x.mul(c, d, &x).unwrap();
        });
        m("log norms", &|p, _| {
            p.candidate.conditions.log_norms.pop();
        });
        m("dropped term", &|p, _| {
            p.candidate.terms.pop();
            p.certificate.terms.pop();
        });
        m("inverse", &|p, c| {
            let t = &mut p.certificate.terms[0];
            t.inverse = ra.add(c, &t.inverse, &ra.one()).unwrap();
        });
        m("log derivative", &|p, c| {
            let t = &mut p.certificate.terms[0];
            t.log_derivative = ra.add(c, &t.log_derivative, &ra.one()).unwrap();
        });
        m("trace", &|p, c| {
            let t = &mut p.certificate.terms[0];
            t.trace = k.add(c, &t.trace, &one).unwrap();
        });
        m("derivative", &|p, c| {
            p.certificate.derivative = k.add(c, &p.certificate.derivative, &one).unwrap()
        });
        for (label, p) in mutants {
            let target = &case.proof.candidate.input;
            let result = check_rational(c, o, target, &p.candidate, &p.certificate);
            assert!(result.is_err(), "{}: a tampered {label} was accepted", case.name);
        }
    }
}

/// Flips every bit 0 of every byte, truncates at every length and appends a byte: never accepted.
#[test]
fn tampered_bytes_are_rejected() {
    let mut cases = cases();
    cases.retain(|c| !c.proof.candidate.terms.is_empty());
    cases.sort_by_key(|c| c.bytes.len());
    for case in cases.iter().take(4) {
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
    let (a, b) = (
        &cases[0],
        cases
            .iter()
            .find(|c| c.proof.candidate.input != cases[0].proof.candidate.input)
            .unwrap(),
    );
    assert_eq!(replay(b, &a.bytes).unwrap_err(), Code::VerificationFailed);
}

#[test]
fn decoding_stays_within_its_bounds() {
    let cases = cases();
    let case = cases.iter().find(|c| c.proof.candidate.terms.len() >= 2).unwrap();
    let small = |bounds: Bounds| {
        replay_rational(&mut ctx(), &case.o, &case.input, &case.bytes, bounds)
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
    for (at, value) in [(0, b'X'), (4, 2), (5, 2)] {
        let mut b = case.bytes.clone();
        b[at] = value;
        assert_eq!(replay(case, &b).unwrap_err(), Code::InvalidInput, "header byte {at}");
    }
    // A header followed by an enormous declared length fails at once, without allocating it.
    let mut huge = case.bytes[..6].to_vec();
    huge.extend_from_slice(&[0xff, 0xff, 0xff, 0xff, 0x0f]);
    assert_eq!(replay(case, &huge).unwrap_err(), Code::InvalidInput);
    let oversized = vec![0u8; DEFAULT_BOUNDS.bytes + 1];
    assert_eq!(replay(case, &oversized).unwrap_err(), Code::InvalidInput);
}

/// Replay must never produce: its source may not name Hermite, LRT, the candidate producer or an inverse
/// computation.
#[test]
fn replay_never_runs_a_producer() {
    let sources = [
        ("proof.rs", include_str!("../src/proof.rs")),
        ("proof/wire.rs", include_str!("../src/proof/wire.rs")),
        ("verify/check.rs", include_str!("../src/verify/check.rs")),
    ];
    let producers = [
        "hermite_reduce",
        "crate::hermite",
        "lrt_reduce",
        "crate::lrt",
        "rational_candidate",
        "integrate_rational",
        "analyze_unit",
        "certify_rational",
        "extended_gcd",
    ];
    for (file, text) in sources {
        for p in producers {
            assert!(!text.contains(p), "{file} names the producer {p}");
        }
    }
}
