// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Proof kind 2 (PORT2 G3a): a verified exponential antiderivative with its derivative certificate.
//!
//! **The layout,** after the header (`RZNI`, version 1, kind 2):
//! - the binding: g (t = e^g), the admission's arguments, and the integrand in Q(x)(t);
//! - the answer: the field part; the terms (modulus, weight, argument over Q(x)(t), norm); the conditions (category,
//!   path, value);
//! - the certificate: each term's inverse, log-derivative and trace, then the total derivative.
//!
//! Replay normalizes the separately supplied input to its integrand in Q(x)(t), decodes within bounds, and runs
//! [`check_exponential`]. It never reruns a producer.

use alloc::vec::Vec;

use crate::admission::FirstField;
use crate::differential::Monomial;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::execution_input::{ExecutionInput, ExponentialInput, construct_execution_input, generator_name};
use crate::exp_verify::{ExpCertificate, ExponentialProof, check_exponential};
use crate::first_primitive::{Category, FirstCondition, FirstPrimitive, LogTermCertificate, residue_ring};
use crate::first_residue::LogTerm;
use crate::normalize::{NormalizationInput, normalize_exponential};
use crate::primitive::FormalDomain;

use super::{Bounds, MAGIC, Reader, VERSION, Writer};

/// The kind of a verified exponential antiderivative.
pub const KIND_EXPONENTIAL: u64 = 2;

const CATEGORIES: [Category; 4] = [
    Category::Construction,
    Category::OuterDenominator,
    Category::CoefficientDenominator,
    Category::LogNorm,
];

fn category_code(c: Category) -> u64 {
    CATEGORIES.iter().position(|&k| k == c).unwrap_or(0) as u64
}

/// Writes conditions: a count, then each one's category code, path and value.
pub(super) fn write_conditions(w: &mut Writer, conditions: &[FirstCondition]) {
    w.varint(conditions.len() as u64);
    for c in conditions {
        w.varint(category_code(c.category));
        w.text(&c.path);
        w.exp(&c.value);
    }
}

/// Reads conditions written by [`write_conditions`].
pub(super) fn read_conditions(ctx: &mut Ctx, r: &mut Reader, field: &FirstField) -> Res<Vec<FirstCondition>> {
    let c = r.count(ctx)?;
    let mut conditions = Vec::with_capacity(c);
    for _ in 0..c {
        let code = r.varint(ctx)?;
        let Some(&category) = CATEGORIES.get(code as usize) else {
            return fail(Code::InvalidInput, "condition category");
        };
        let path = r.text(ctx)?;
        let value = r.exp(ctx, field)?;
        conditions.push(FirstCondition { category, path, value });
    }
    Ok(conditions)
}

/// The canonical bytes of an exponential proof.
pub fn encode_exponential(ctx: &mut Ctx, proof: &ExponentialProof) -> Res<Vec<u8>> {
    let (p, k) = (&proof.primitive, &proof.certificate);
    demand(
        k.terms.len() == p.terms.len(),
        Code::InvalidInput,
        "certificate term coverage",
    )?;
    let mut w = Writer::default();
    w.raw(&MAGIC);
    w.varint(VERSION);
    w.varint(KIND_EXPONENTIAL);
    w.fraction(&proof.argument);
    w.varint(proof.arguments.len() as u64);
    for a in &proof.arguments {
        w.fraction(a);
    }
    w.exp(&proof.input);
    w.exp(&p.field_part);
    w.varint(p.terms.len() as u64);
    for t in &p.terms {
        w.poly(&t.modulus);
        w.poly(&t.weight);
        w.exp_poly(&t.argument);
        w.exp(&t.norm);
    }
    write_conditions(&mut w, &proof.conditions);
    for t in &k.terms {
        w.exp_poly(&t.inverse);
        w.exp_poly(&t.log_derivative);
        w.exp(&t.trace);
    }
    w.exp(&k.derivative);
    ctx.allocate(w.bytes.len() as u64 / 8 + 1)?;
    Ok(w.bytes)
}

/// Decodes an exponential proof within `bounds`, rejecting every non-canonical encoding.
pub fn decode_exponential(ctx: &mut Ctx, o: &FormalDomain, bytes: &[u8], bounds: Bounds) -> Res<ExponentialProof> {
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
        r.varint(ctx)? == KIND_EXPONENTIAL,
        Code::InvalidInput,
        "not an exponential proof",
    )?;
    let k = &o.fractions;
    let argument = r.fraction(ctx, k)?;
    let rate = k.derivative(ctx, &argument)?;
    let field: FirstField = Monomial::exponential(k.clone(), &generator_name(o.variable()), rate)?;
    let fz = residue_ring(&field)?;
    let m = r.count(ctx)?;
    let mut arguments = Vec::with_capacity(m);
    for _ in 0..m {
        arguments.push(r.fraction(ctx, k)?);
    }
    let input = r.exp(ctx, &field)?;
    let field_part = r.exp(ctx, &field)?;
    let n = r.count(ctx)?;
    let mut terms = Vec::with_capacity(n);
    for _ in 0..n {
        let modulus = r.poly(ctx, &o.z)?;
        let weight = r.poly(ctx, &o.z)?;
        let argument = r.exp_poly(ctx, &field, &fz)?;
        let norm = r.exp(ctx, &field)?;
        terms.push(LogTerm {
            modulus,
            weight,
            argument,
            norm,
        });
    }
    let conditions = read_conditions(ctx, &mut r, &field)?;
    let mut certified = Vec::with_capacity(n);
    for _ in 0..n {
        let inverse = r.exp_poly(ctx, &field, &fz)?;
        let log_derivative = r.exp_poly(ctx, &field, &fz)?;
        let trace = r.exp(ctx, &field)?;
        certified.push(LogTermCertificate {
            inverse,
            log_derivative,
            trace,
        });
    }
    let derivative = r.exp(ctx, &field)?;
    r.finish()?;
    let proof = ExponentialProof {
        argument,
        arguments,
        input,
        primitive: FirstPrimitive { field_part, terms },
        conditions,
        certificate: ExpCertificate {
            terms: certified,
            derivative,
        },
    };
    demand(
        encode_exponential(ctx, &proof)? == bytes,
        Code::InvalidInput,
        "non-canonical proof encoding",
    )?;
    Ok(proof)
}

/// Exports a verified exponential antiderivative: checks it once more against `e`, then encodes it.
pub fn export_exponential(ctx: &mut Ctx, e: &ExponentialInput, proof: &ExponentialProof) -> Res<Vec<u8>> {
    check_exponential(ctx, e, proof)?;
    encode_exponential(ctx, proof)
}

/// Replays a saved exponential proof against the separately supplied, lowered input: normalizes the input to its
/// integrand in Q(x)(t), decodes the proof within `bounds`, and checks it. No producer runs.
pub fn replay_exponential(
    ctx: &mut Ctx,
    o: &FormalDomain,
    input: &NormalizationInput,
    bytes: &[u8],
    bounds: Bounds,
) -> Res<(ExponentialInput, ExponentialProof)> {
    let normalization = normalize_exponential(ctx, &o.fractions, input)?;
    let classified = construct_execution_input(ctx, &o.fractions, o.variable(), &normalization.classification)?;
    let ExecutionInput::Exponential(e) = classified else {
        return fail(Code::VerificationFailed, "the proof belongs to another integrand");
    };
    let proof = decode_exponential(ctx, o, bytes, bounds)?;
    check_exponential(ctx, &e, &proof)?;
    Ok((*e, proof))
}
