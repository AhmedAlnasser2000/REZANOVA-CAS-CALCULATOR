// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT2 G3b: non-elementarity certificates and proof kinds 3 and 4 over the exponential corpus.
//! - **Round trips:** every non-elementary candidate (24 nonconstant residues, 5 Laurent coefficients) certifies and
//!   exports, replays against its own lowered input, and re-encodes to the same bytes.
//! - **Rejections:** a tampered value (binding, conditions, Hermite's parts, normality, the chain, the resultant, the
//!   witness, the logs, the power, every part of the Risch certificate), a tampered byte, a truncated or extended
//!   file, another problem's proof, an answer replayed as a negative and the reverse, and out-of-bounds input.
//! - **No producers on replay:** the replay path never names a producer.

mod common;

use common::{ctx, input};
use rezanova_integration::execution::{Code, Ctx};
use rezanova_integration::execution_input::{ExecutionInput, ExponentialInput, construct_execution_input};
use rezanova_integration::exp_certificate::{
    NonElementaryProof, Obstruction, certify_nonelementary, check_nonelementary,
};
use rezanova_integration::exp_decision::{ExpKind, exp_candidate};
use rezanova_integration::exp_verify::certify_exponential;
use rezanova_integration::field::Ring;
use rezanova_integration::first_residue::elimination_ring;
use rezanova_integration::normalize::{NormalizationInput, normalize_exponential};
use rezanova_integration::primitive::FormalDomain;
use rezanova_integration::proof::exp::{encode_exponential, replay_exponential};
use rezanova_integration::proof::negative::{
    decode_nonelementary, encode_nonelementary, export_nonelementary, replay_nonelementary,
};
use rezanova_integration::proof::{Bounds, DEFAULT_BOUNDS};
use rezanova_integration::rational::Rational;

const VECTORS: &str = include_str!("vectors/exp-g2.tsv");

struct Case {
    name: String,
    o: FormalDomain,
    input: NormalizationInput,
    e: ExponentialInput,
    proof: NonElementaryProof,
    bytes: Vec<u8>,
}

/// The corpus integrand of `line`, with its candidate.
fn problem(line: &str) -> (String, FormalDomain, NormalizationInput, ExponentialInput) {
    let f: Vec<&str> = line.split('\t').collect();
    let c = &mut ctx();
    let o = FormalDomain::new(f[1]).unwrap();
    let input = input(c, &o, f[2], f[3], f[4]);
    let n = normalize_exponential(c, &o.fractions, &input).unwrap();
    let ExecutionInput::Exponential(e) = construct_execution_input(c, &o.fractions, f[1], &n.classification).unwrap()
    else {
        panic!("{}: not exponential", f[0])
    };
    (f[0].into(), o, input, *e)
}

/// Every non-elementary corpus integrand, certified and encoded.
fn cases() -> Vec<Case> {
    let mut out = Vec::new();
    for line in VECTORS.lines().filter(|l| l.contains("K:non-elementary")) {
        let (name, o, input, e) = problem(line);
        let c = &mut ctx();
        let candidate = exp_candidate(c, &o, &e).unwrap();
        let proof = certify_nonelementary(c, &e, &candidate).unwrap_or_else(|err| panic!("{name}: {}", err.reason));
        let bytes = encode_nonelementary(c, &proof).unwrap();
        out.push(Case {
            name,
            o,
            input,
            e,
            proof,
            bytes,
        });
    }
    out
}

fn replay(c: &Case, bytes: &[u8]) -> Result<NonElementaryProof, Code> {
    replay_nonelementary(&mut ctx(), &c.o, &c.input, bytes, DEFAULT_BOUNDS)
        .map(|(_, p)| p)
        .map_err(|e| e.code)
}

fn is_residue(c: &Case) -> bool {
    matches!(c.proof.obstruction, Obstruction::Residue(_))
}

#[test]
fn every_corpus_proof_certifies_exports_and_replays() {
    let cases = cases();
    let residues = cases.iter().filter(|c| is_residue(c)).count();
    assert_eq!(
        (residues, cases.len() - residues),
        (26, 6),
        "the corpus's non-elementary outcomes (G5's widened corpus)"
    );
    for case in &cases {
        let c = &mut ctx();
        assert_eq!(
            encode_nonelementary(c, &case.proof).unwrap(),
            case.bytes,
            "{}: deterministic",
            case.name
        );
        assert_eq!(
            export_nonelementary(c, &case.e, &case.proof).unwrap(),
            case.bytes,
            "{}: export",
            case.name
        );
        assert_eq!(replay(case, &case.bytes).unwrap(), case.proof, "{}: replay", case.name);
        let decoded = decode_nonelementary(c, &case.o, &case.bytes, DEFAULT_BOUNDS).unwrap();
        assert_eq!(
            encode_nonelementary(c, &decoded).unwrap(),
            case.bytes,
            "{}: canonical",
            case.name
        );
    }
}

type Change<'a> = Box<dyn Fn(&mut NonElementaryProof, &mut Ctx) + 'a>;

/// Changes each value of a proof in turn; every change must fail the check.
#[test]
fn tampered_values_are_rejected() {
    let cases = cases();
    for case in cases
        .iter()
        .filter(|c| is_residue(c))
        .take(8)
        .chain(cases.iter().filter(|c| !is_residue(c)))
    {
        let (o, field) = (&case.o, &case.e.field);
        let k = &o.fractions;
        let one = field.one();
        let x = field
            .embed(&mut ctx(), k.from_poly(o.x.x(&mut ctx()).unwrap()))
            .unwrap();
        let r = field.ring();
        let kz = elimination_ring(field).unwrap().base;
        let mut mutants: Vec<(&str, Change)> = vec![
            (
                "binding input",
                Box::new(|p, c| p.input = field.add(c, &p.input, &one).unwrap()),
            ),
            ("dropped condition", Box::new(|p, _| drop(p.conditions.pop()))),
        ];
        let residue = |f: fn(&mut rezanova_integration::exp_certificate::ResidueCertificate, &mut Ctx)| -> Change {
            Box::new(move |p, c| {
                if let Obstruction::Residue(r) = &mut p.obstruction {
                    f(r, c)
                }
            })
        };
        let laurent = |f: fn(&mut rezanova_integration::exp_certificate::LaurentCertificate, &mut Ctx)| -> Change {
            Box::new(move |p, c| {
                if let Obstruction::Laurent(r) = &mut p.obstruction {
                    f(r, c)
                }
            })
        };
        if is_residue(case) {
            mutants.push(("field part", {
                let (x, field) = (x.clone(), field.clone());
                Box::new(move |p, c| {
                    if let Obstruction::Residue(r) = &mut p.obstruction {
                        r.field_part = field.add(c, &r.field_part, &x).unwrap();
                    }
                })
            }));
            mutants.push(("Laurent part", {
                let field = field.clone();
                Box::new(move |p, c| {
                    if let Obstruction::Residue(r) = &mut p.obstruction {
                        r.laurent = field.add(c, &r.laurent, &field.one()).unwrap();
                    }
                })
            }));
            mutants.push(("normality", {
                let r0 = r.clone();
                Box::new(move |p, c| {
                    if let Obstruction::Residue(r) = &mut p.obstruction {
                        r.normal.0 = r0.add(c, &r.normal.0, &r0.one()).unwrap();
                    }
                })
            }));
            mutants.push(("chain quotient", {
                let kz = kz.clone();
                Box::new(move |p, c| {
                    if let Obstruction::Residue(r) = &mut p.obstruction {
                        let q = &mut r.chain[0].quotient;
                        let mut cs = q.coefficients().to_vec();
                        cs[0] = kz.add(c, &cs[0], &kz.one()).unwrap();
                        *q = rezanova_integration::poly::PolyRing::new(kz.clone(), "t")
                            .unwrap()
                            .make(c, cs)
                            .unwrap();
                    }
                })
            }));
            mutants.push(("chain principal", {
                let kz = kz.clone();
                Box::new(move |p, c| {
                    if let Obstruction::Residue(r) = &mut p.obstruction
                        && let Some(s) = r.chain.iter_mut().find(|s| s.principal.is_some())
                    {
                        let v = s.principal.as_ref().unwrap();
                        s.principal = Some(kz.add(c, v, v).unwrap());
                    }
                })
            }));
            mutants.push(("dropped chain step", residue(|r, _| drop(r.chain.pop()))));
            mutants.push((
                "scalar",
                residue(|r, c| {
                    let k = r.scalar.clone();
                    r.scalar = rezanova_integration::admission::Qx::new(
                        rezanova_integration::poly::PolyRing::new(rezanova_integration::field::RationalField, "x")
                            .unwrap(),
                    )
                    .add(c, &k, &k)
                    .unwrap();
                }),
            ));
            mutants.push(("witness", residue(|r, _| r.witness += 1)));
            mutants.push(("earlier witness", residue(|r, _| r.witness = r.witness.wrapping_sub(1))));
        } else {
            mutants.push(("field part", {
                let (x, field) = (x.clone(), field.clone());
                Box::new(move |p, c| {
                    if let Obstruction::Laurent(r) = &mut p.obstruction {
                        r.field_part = field.add(c, &r.field_part, &x).unwrap();
                    }
                })
            }));
            mutants.push(("power", laurent(|r, _| r.power = &r.power + &1u64.into())));
            mutants.push(("negated power", laurent(|r, _| r.power = -r.power.clone())));
            mutants.push((
                "cleared",
                laurent(|r, c| {
                    let x = rezanova_integration::poly::PolyRing::new(rezanova_integration::field::RationalField, "x")
                        .unwrap();
                    r.rde.cleared.b = x.add(c, &r.rde.cleared.b, &x.one()).unwrap();
                }),
            ));
            mutants.push((
                "square-free scalar",
                laurent(|r, c| {
                    r.rde.decomposition.scalar = r.rde.decomposition.scalar.add(c, &Rational::one()).unwrap();
                }),
            ));
            mutants.push((
                "square-free cofactor",
                laurent(|r, c| {
                    let x = rezanova_integration::poly::PolyRing::new(rezanova_integration::field::RationalField, "x")
                        .unwrap();
                    r.rde.square_free.0 = x.add(c, &r.rde.square_free.0, &x.one()).unwrap();
                }),
            ));
            mutants.push((
                "polynomial equation",
                laurent(|r, c| {
                    let x = rezanova_integration::poly::PolyRing::new(rezanova_integration::field::RationalField, "x")
                        .unwrap();
                    r.rde.polynomial.c = x.add(c, &r.rde.polynomial.c, &x.one()).unwrap();
                }),
            ));
            mutants.push((
                "witness",
                laurent(|r, c| {
                    r.rde.witness[0] = r.rde.witness[0].add(c, &Rational::one()).unwrap();
                }),
            ));
            mutants.push((
                "zero witness",
                laurent(|r, _| {
                    for w in &mut r.rde.witness {
                        *w = Rational::zero();
                    }
                }),
            ));
            mutants.push((
                "split",
                laurent(|r, c| {
                    let x = rezanova_integration::poly::PolyRing::new(rezanova_integration::field::RationalField, "x")
                        .unwrap();
                    if let Some(b) = r.rde.splits.iter_mut().flatten().next() {
                        b.s = x.add(c, &b.s, &x.one()).unwrap();
                    }
                }),
            ));
            mutants.push(("log trace", {
                let field = field.clone();
                Box::new(move |p, c| {
                    if let Obstruction::Laurent(r) = &mut p.obstruction {
                        if let Some(t) = r.certificates.first_mut() {
                            t.trace = field.add(c, &t.trace, &field.one()).unwrap();
                        } else {
                            r.power = -r.power.clone();
                        }
                    }
                })
            }));
        }
        for (label, change) in mutants {
            let mut p = case.proof.clone();
            change(&mut p, &mut ctx());
            if p == case.proof {
                continue;
            }
            let result = check_nonelementary(&mut ctx(), &case.e, &p);
            assert!(result.is_err(), "{}: a tampered {label} was accepted", case.name);
        }
    }
}

/// Flips bit 0 of every byte, truncates at every length and appends a byte: never accepted.
#[test]
fn tampered_bytes_are_rejected() {
    let mut cases = cases();
    cases.sort_by_key(|c| c.bytes.len());
    let picked: Vec<&Case> = cases
        .iter()
        .filter(|c| is_residue(c))
        .take(1)
        .chain(cases.iter().filter(|c| !is_residue(c)).take(1))
        .collect();
    for case in picked {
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
fn proofs_do_not_replay_for_other_integrands_or_kinds() {
    let cases = cases();
    let a = &cases[0];
    let b = cases.iter().find(|c| c.proof.input != a.proof.input).unwrap();
    assert_eq!(replay(b, &a.bytes).unwrap_err(), Code::VerificationFailed);
    // An answer is not a negative, and a negative is not an answer.
    let line = VECTORS.lines().find(|l| l.contains("K:elementary")).unwrap();
    let (_, o, input, e) = problem(line);
    let c = &mut ctx();
    let candidate = exp_candidate(c, &o, &e).unwrap();
    assert_eq!(candidate.kind, ExpKind::Elementary);
    let certified = certify_exponential(c, &e, &candidate).unwrap();
    let answer = encode_exponential(c, &certified).unwrap();
    let code = replay_nonelementary(c, &o, &input, &answer, DEFAULT_BOUNDS)
        .unwrap_err()
        .code;
    assert_eq!(code, Code::InvalidInput);
    let code = replay_exponential(c, &a.o, &a.input, &a.bytes, DEFAULT_BOUNDS)
        .unwrap_err()
        .code;
    assert_eq!(code, Code::InvalidInput);
    assert!(certify_nonelementary(c, &e, &candidate).is_err());
}

#[test]
fn decoding_stays_within_its_bounds() {
    let cases = cases();
    let case = &cases[0];
    let small = |bounds: Bounds| {
        replay_nonelementary(&mut ctx(), &case.o, &case.input, &case.bytes, bounds)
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
    for (at, value) in [(0, b'X'), (4, 2), (5, 9)] {
        let mut b = case.bytes.clone();
        b[at] = value;
        assert_eq!(replay(case, &b).unwrap_err(), Code::InvalidInput, "header byte {at}");
    }
}

/// Replay must never produce: its source may not call Hermite, residues, a resultant or GCD computation, the Risch
/// or linear solver, a candidate producer or a certifier.
#[test]
fn replay_never_runs_a_producer() {
    let sources = [
        ("proof/negative.rs", include_str!("../src/proof/negative.rs")),
        (
            "exp_certificate/check.rs",
            include_str!("../src/exp_certificate/check.rs"),
        ),
    ];
    let producers = [
        "first_hermite(",
        "first_residues(",
        "integrate_sum(",
        "solve_rde(",
        "exp_candidate(",
        "rational_candidate(",
        "analyze_unit(",
        "certify_",
        "gcd(",
        "subresultants(",
        " resultant(",
        "square_free(",
        "solve_linear_system(",
        "pseudo_divide(",
    ];
    for (file, text) in sources {
        for p in producers {
            assert!(!text.contains(p), "{file} names the producer {p}");
        }
    }
}
