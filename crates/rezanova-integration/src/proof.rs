// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L7 (G3): Rust's own proof formats. Version 1 holds a verified rational antiderivative with its derivative
//! certificate (owner decisions, 2026-12-03: compact binary; answer plus certificate), and since PORT2 G3a a verified
//! exponential antiderivative (kind 2, [`exp`]) and since G3b a non-elementarity proof (kinds 3 and 4, [`negative`]).
//! PORT3's tower proofs are kinds 5 to 10 ([`tower`]); PORT4 G15a's algebraic proofs kinds 11 and 12 ([`algebraic`],
//! with [`alg_wire`]); G15b's residue divisors a piece of kind 12 ([`residues`]); G15c's non-torsion reason of kind 12
//! ([`non_torsion`]).
//!
//! **The layout:**
//! - the header: the magic number `RZNI`, then the format version and the kind (varints);
//! - the target integrand, which binds the proof to its problem;
//! - the candidate: the rational part; the terms (modulus, weight, argument, norm); the conditions (the input
//!   denominator, the rational denominator, the log norms);
//! - the certificate: each term's inverse, log-derivative and trace, then the total derivative.
//!
//! Encoding is canonical (see [`wire`]): the same proof always gives the same bytes. The decoder rejects anything
//! else, and a decoded proof must re-encode to its own bytes.
//!
//! Replay decodes within today's bounds and runs [`check_rational`] against the target normalized from the
//! separately supplied input. It never reruns a producer: no Hermite, no LRT, no inverse computation. Old
//! TypeScript artifacts are not read; their problems are solved again (PORT-DESIGN1 §5).

pub mod alg_wire;
pub mod algebraic;
pub mod decode;
pub mod decode_answers;
pub mod decode_rde;
pub mod ef_wire;
pub mod encode;
pub mod encode_answers;
pub mod encode_rde;
pub mod exp;
pub mod negative;
pub mod non_torsion;
pub mod residues;
pub mod route_c;
pub mod route_d;
pub mod tower;
pub mod tree;
pub mod wire;

use alloc::vec::Vec;

use crate::decision::{Candidate, Conditions};
use crate::execution::{Code, Ctx, Res, demand};
use crate::execution_input::{ExecutionInput, construct_execution_input};
use crate::normalize::{Node, Normalization, NormalizationInput, normalize, normalize_exponential};
use crate::primitive::{FormalDomain, RootLogTerm};
use crate::verify::{Certificate, TermCertificate, check_rational, residue_ring};
pub use wire::{Bounds, DEFAULT_BOUNDS, Reader, Writer};

/// The first four bytes of every Rust Integration proof.
pub const MAGIC: [u8; 4] = *b"RZNI";
/// The format version this module writes and reads.
pub const VERSION: u64 = 1;
/// The kind of a verified rational antiderivative.
pub const KIND_RATIONAL: u64 = 1;

/// A rational antiderivative with its derivative certificate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RationalProof {
    /// The candidate; its `input` is the target integrand.
    pub candidate: Candidate,
    /// Its derivative certificate.
    pub certificate: Certificate,
}

/// The canonical bytes of a rational proof.
pub fn encode_rational(ctx: &mut Ctx, proof: &RationalProof) -> Res<Vec<u8>> {
    let (c, k) = (&proof.candidate, &proof.certificate);
    demand(
        k.terms.len() == c.terms.len(),
        Code::InvalidInput,
        "certificate term coverage",
    )?;
    let mut w = Writer::default();
    w.raw(&MAGIC);
    w.varint(VERSION);
    w.varint(KIND_RATIONAL);
    w.fraction(&c.input);
    w.fraction(&c.rational_part);
    w.varint(c.terms.len() as u64);
    for t in &c.terms {
        w.poly(&t.modulus);
        w.poly(&t.weight);
        w.poly2(&t.argument);
        w.poly(&t.norm);
    }
    w.poly(&c.conditions.input_denominator);
    w.poly(&c.conditions.rational_denominator);
    w.varint(c.conditions.log_norms.len() as u64);
    for n in &c.conditions.log_norms {
        w.poly(n);
    }
    for t in &k.terms {
        w.fraction_poly(&t.inverse);
        w.fraction_poly(&t.log_derivative);
        w.fraction(&t.trace);
    }
    w.fraction(&k.derivative);
    ctx.allocate(w.bytes.len() as u64 / 8 + 1)?;
    Ok(w.bytes)
}

/// Decodes a rational proof within `bounds`, rejecting every non-canonical encoding.
pub fn decode_rational(ctx: &mut Ctx, o: &FormalDomain, bytes: &[u8], bounds: Bounds) -> Res<RationalProof> {
    let mut r = Reader::new(bytes, bounds)?;
    demand(
        r.raw(ctx, MAGIC.len())? == MAGIC,
        Code::InvalidInput,
        "not a Rust Integration proof",
    )?;
    demand(
        r.varint(ctx)? == VERSION,
        Code::InvalidInput,
        "unsupported proof version",
    )?;
    demand(
        r.varint(ctx)? == KIND_RATIONAL,
        Code::InvalidInput,
        "not a rational proof",
    )?;
    let ra = residue_ring(o)?;
    let input = r.fraction(ctx, &o.fractions)?;
    let rational_part = r.fraction(ctx, &o.fractions)?;
    let n = r.count(ctx)?;
    let mut terms = Vec::with_capacity(n);
    for _ in 0..n {
        let modulus = r.poly(ctx, &o.z)?;
        let weight = r.poly(ctx, &o.z)?;
        let argument = r.poly2(ctx, &o.arguments)?;
        let norm = r.poly(ctx, &o.x)?;
        terms.push(RootLogTerm {
            modulus,
            weight,
            argument,
            norm,
        });
    }
    let input_denominator = r.poly(ctx, &o.x)?;
    let rational_denominator = r.poly(ctx, &o.x)?;
    let m = r.count(ctx)?;
    let mut log_norms = Vec::with_capacity(m);
    for _ in 0..m {
        log_norms.push(r.poly(ctx, &o.x)?);
    }
    let mut certified = Vec::with_capacity(n);
    for _ in 0..n {
        let inverse = r.fraction_poly(ctx, &ra)?;
        let log_derivative = r.fraction_poly(ctx, &ra)?;
        let trace = r.fraction(ctx, &o.fractions)?;
        certified.push(TermCertificate {
            inverse,
            log_derivative,
            trace,
        });
    }
    let derivative = r.fraction(ctx, &o.fractions)?;
    r.finish()?;
    let conditions = Conditions {
        input_denominator,
        rational_denominator,
        log_norms,
    };
    let proof = RationalProof {
        candidate: Candidate {
            input,
            rational_part,
            terms,
            conditions,
        },
        certificate: Certificate {
            terms: certified,
            derivative,
        },
    };
    demand(
        encode_rational(ctx, &proof)? == bytes,
        Code::InvalidInput,
        "non-canonical proof encoding",
    )?;
    Ok(proof)
}

/// Exports a verified rational antiderivative: checks it once more, then encodes it.
pub fn export_rational(ctx: &mut Ctx, o: &FormalDomain, proof: &RationalProof) -> Res<Vec<u8>> {
    let c = &proof.candidate;
    check_rational(ctx, o, &c.input, c, &proof.certificate)?;
    encode_rational(ctx, proof)
}

/// Replays a saved proof against the separately supplied, lowered input: normalizes the input (through the exponential
/// normalization when its exponentials cancel, PORT2 G5), decodes the proof within `bounds`, requires that it belongs
/// to this integrand, and checks its certificate. No producer runs.
pub fn replay_rational(
    ctx: &mut Ctx,
    o: &FormalDomain,
    input: &NormalizationInput,
    bytes: &[u8],
    bounds: Bounds,
) -> Res<(Normalization, RationalProof)> {
    let normalization = if input.nodes.iter().any(|n| matches!(n, Node::Exponential(_))) {
        // PORT2 G5: exponentials that cancel leave a rational integrand.
        let n = normalize_exponential(ctx, &o.fractions, input)?;
        let classified = construct_execution_input(ctx, &o.fractions, o.variable(), &n.classification)?;
        let ExecutionInput::Rational(integrand) = classified else {
            return Err(crate::execution::Error {
                code: Code::VerificationFailed,
                reason: "the proof belongs to another integrand".into(),
            });
        };
        Normalization {
            values: Vec::new(),
            restrictions: Vec::new(),
            integrand,
        }
    } else {
        normalize(ctx, &o.fractions, input)?
    };
    let proof = decode_rational(ctx, o, bytes, bounds)?;
    let bound = proof.candidate.input == normalization.integrand;
    demand(
        bound,
        Code::VerificationFailed,
        "the proof belongs to another integrand",
    )?;
    check_rational(ctx, o, &normalization.integrand, &proof.candidate, &proof.certificate)?;
    Ok((normalization, proof))
}
