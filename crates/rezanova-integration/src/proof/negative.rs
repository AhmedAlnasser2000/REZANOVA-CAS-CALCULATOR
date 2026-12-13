// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Proof kinds 3 and 4 (PORT2 G3b): a verified proof that an integrand in Q(x)(t) has no elementary antiderivative.
//!
//! **The layout,** after the header (`RZNI`, version 1, kind 3 for a nonconstant residue or 4 for a Laurent
//! coefficient): the binding (g, the admission's arguments, the integrand), the input's conditions, then the
//! certificate ([`crate::exp_certificate`]):
//! - kind 3: Hermite's field part, Laurent part and residual; the normality cofactors; the Brown chain (each step's
//!   quotient, next remainder and principal coefficient, flagged); the resultant's scalar and monic form; the
//!   witness index;
//! - kind 4: Hermite's field part; the residue logs with their derivative certificates; the power k; the Risch
//!   equation's cleared triple, square-free decomposition with its cofactors, valuation splits (gcd and cofactors),
//!   polynomial triple and inconsistency witness.
//!
//! Replay normalizes the separately supplied input, decodes within bounds, and runs [`check_nonelementary`]. It
//! never reruns a producer.

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::admission::FirstField;
use crate::differential::Monomial;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::execution_input::{ExecutionInput, ExponentialInput, construct_execution_input, generator_name};
use crate::exp_certificate::{
    ChainStep, LaurentCertificate, NonElementaryProof, Obstruction, RdeCertificate, ResidueCertificate,
    check_nonelementary,
};
use crate::field::RationalField;
use crate::first_primitive::{LogTermCertificate, residue_ring};
use crate::first_residue::{LogTerm, elimination_ring};
use crate::normalize::{NormalizationInput, normalize_exponential};
use crate::poly::{Bezout, PolyRing};
use crate::primitive::FormalDomain;
use crate::rational::Rational;
use crate::rde::Triple;
use crate::square_free::{SquareFree, SquareFreeFactor};

use super::exp::read_conditions;
use super::{Bounds, MAGIC, Reader, VERSION, Writer};

/// The kind of a nonconstant-residue proof.
pub const KIND_NONCONSTANT_RESIDUE: u64 = 3;
/// The kind of a Laurent-coefficient proof.
pub const KIND_LAURENT: u64 = 4;

fn write_triple(w: &mut Writer, t: &Triple) {
    w.poly(&t.a);
    w.poly(&t.b);
    w.poly(&t.c);
}

fn write_rde(w: &mut Writer, c: &RdeCertificate) {
    write_triple(w, &c.cleared);
    w.rational(&c.decomposition.scalar);
    w.varint(c.decomposition.factors.len() as u64);
    for f in &c.decomposition.factors {
        w.poly(&f.factor);
        w.varint(f.multiplicity);
    }
    w.poly(&c.square_free.0);
    w.poly(&c.square_free.1);
    w.varint(c.splits.len() as u64);
    for block in &c.splits {
        w.varint(block.len() as u64);
        for b in block {
            w.poly(&b.gcd);
            w.poly(&b.s);
            w.poly(&b.t);
        }
    }
    write_triple(w, &c.polynomial);
    w.varint(c.witness.len() as u64);
    for v in &c.witness {
        w.rational(v);
    }
}

/// The canonical bytes of a non-elementarity proof.
pub fn encode_nonelementary(ctx: &mut Ctx, proof: &NonElementaryProof) -> Res<Vec<u8>> {
    let mut w = Writer::default();
    w.raw(&MAGIC);
    w.varint(VERSION);
    w.varint(match proof.obstruction {
        Obstruction::Residue(_) => KIND_NONCONSTANT_RESIDUE,
        Obstruction::Laurent(_) => KIND_LAURENT,
    });
    w.fraction(&proof.argument);
    w.varint(proof.arguments.len() as u64);
    for a in &proof.arguments {
        w.fraction(a);
    }
    w.exp(&proof.input);
    super::exp::write_conditions(&mut w, &proof.conditions);
    match &proof.obstruction {
        Obstruction::Residue(c) => {
            w.exp(&c.field_part);
            w.exp(&c.laurent);
            w.exp(&c.residual);
            w.fraction_poly(&c.normal.0);
            w.fraction_poly(&c.normal.1);
            w.varint(c.chain.len() as u64);
            for s in &c.chain {
                w.fraction_poly2(&s.quotient);
                w.fraction_poly2(&s.next);
                match &s.principal {
                    None => w.varint(0),
                    Some(p) => {
                        w.varint(1);
                        w.fraction_poly(p);
                    }
                }
            }
            w.fraction(&c.scalar);
            w.fraction_poly(&c.monic);
            w.varint(c.witness as u64);
        }
        Obstruction::Laurent(c) => {
            demand(
                c.logs.len() == c.certificates.len(),
                Code::InvalidInput,
                "certificate term coverage",
            )?;
            w.exp(&c.field_part);
            w.varint(c.logs.len() as u64);
            for (t, k) in c.logs.iter().zip(&c.certificates) {
                w.poly(&t.modulus);
                w.poly(&t.weight);
                w.exp_poly(&t.argument);
                w.exp(&t.norm);
                w.exp_poly(&k.inverse);
                w.exp_poly(&k.log_derivative);
                w.exp(&k.trace);
            }
            w.integer(&c.power);
            write_rde(&mut w, &c.rde);
        }
    }
    ctx.allocate(w.bytes.len() as u64 / 8 + 1)?;
    Ok(w.bytes)
}

fn read_triple(ctx: &mut Ctx, r: &mut Reader, x: &PolyRing<RationalField>) -> Res<Triple> {
    Ok(Triple {
        a: r.poly(ctx, x)?,
        b: r.poly(ctx, x)?,
        c: r.poly(ctx, x)?,
    })
}

fn read_rde(ctx: &mut Ctx, r: &mut Reader, x: &PolyRing<RationalField>) -> Res<RdeCertificate> {
    let cleared = read_triple(ctx, r, x)?;
    let scalar = r.rational(ctx)?;
    let n = r.count(ctx)?;
    let mut factors = Vec::with_capacity(n);
    for _ in 0..n {
        let factor = r.poly(ctx, x)?;
        let multiplicity = r.varint(ctx)?;
        factors.push(SquareFreeFactor { factor, multiplicity });
    }
    let square_free = (r.poly(ctx, x)?, r.poly(ctx, x)?);
    let blocks = r.count(ctx)?;
    let mut splits = Vec::with_capacity(blocks);
    for _ in 0..blocks {
        let m = r.count(ctx)?;
        let mut block = Vec::with_capacity(m);
        for _ in 0..m {
            let gcd = r.poly(ctx, x)?;
            let s = r.poly(ctx, x)?;
            let t = r.poly(ctx, x)?;
            block.push(Bezout { gcd, s, t });
        }
        splits.push(block);
    }
    let polynomial = read_triple(ctx, r, x)?;
    let m = r.count(ctx)?;
    let mut witness: Vec<Rational> = Vec::with_capacity(m);
    for _ in 0..m {
        witness.push(r.rational(ctx)?);
    }
    Ok(RdeCertificate {
        cleared,
        decomposition: SquareFree { scalar, factors },
        square_free,
        splits,
        polynomial,
        witness,
    })
}

/// Decodes a non-elementarity proof within `bounds`, rejecting every non-canonical encoding.
pub fn decode_nonelementary(ctx: &mut Ctx, o: &FormalDomain, bytes: &[u8], bounds: Bounds) -> Res<NonElementaryProof> {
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
    let kind = r.varint(ctx)?;
    demand(
        kind == KIND_NONCONSTANT_RESIDUE || kind == KIND_LAURENT,
        Code::InvalidInput,
        "not a non-elementarity proof",
    )?;
    let k = &o.fractions;
    let argument = r.fraction(ctx, k)?;
    let rate = k.derivative(ctx, &argument)?;
    let field: FirstField = Monomial::exponential(k.clone(), &generator_name(o.variable()), rate)?;
    let m = r.count(ctx)?;
    let mut arguments = Vec::with_capacity(m);
    for _ in 0..m {
        arguments.push(r.fraction(ctx, k)?);
    }
    let input = r.exp(ctx, &field)?;
    let conditions = read_conditions(ctx, &mut r, &field)?;
    let obstruction = if kind == KIND_NONCONSTANT_RESIDUE {
        let elimination = elimination_ring(&field)?;
        let kz = &elimination.base;
        let field_part = r.exp(ctx, &field)?;
        let laurent = r.exp(ctx, &field)?;
        let residual = r.exp(ctx, &field)?;
        let normal = (r.fraction_poly(ctx, field.ring())?, r.fraction_poly(ctx, field.ring())?);
        let n = r.count(ctx)?;
        let mut chain = Vec::with_capacity(n);
        for _ in 0..n {
            let quotient = r.fraction_poly2(ctx, &elimination)?;
            let next = r.fraction_poly2(ctx, &elimination)?;
            let principal = match r.varint(ctx)? {
                0 => None,
                1 => Some(r.fraction_poly(ctx, kz)?),
                _ => return fail(Code::InvalidInput, "chain principal flag"),
            };
            chain.push(ChainStep {
                quotient,
                next,
                principal,
            });
        }
        let scalar = r.fraction(ctx, k)?;
        let monic = r.fraction_poly(ctx, kz)?;
        let witness = r.varint(ctx)? as usize;
        Obstruction::Residue(Box::new(ResidueCertificate {
            field_part,
            laurent,
            residual,
            normal,
            chain,
            scalar,
            monic,
            witness,
        }))
    } else {
        let fz = residue_ring(&field)?;
        let field_part = r.exp(ctx, &field)?;
        let n = r.count(ctx)?;
        let (mut logs, mut certificates) = (Vec::with_capacity(n), Vec::with_capacity(n));
        for _ in 0..n {
            let modulus = r.poly(ctx, &o.z)?;
            let weight = r.poly(ctx, &o.z)?;
            let argument = r.exp_poly(ctx, &field, &fz)?;
            let norm = r.exp(ctx, &field)?;
            logs.push(LogTerm {
                modulus,
                weight,
                argument,
                norm,
            });
            let inverse = r.exp_poly(ctx, &field, &fz)?;
            let log_derivative = r.exp_poly(ctx, &field, &fz)?;
            let trace = r.exp(ctx, &field)?;
            certificates.push(LogTermCertificate {
                inverse,
                log_derivative,
                trace,
            });
        }
        let power = r.integer(ctx)?;
        let rde = read_rde(ctx, &mut r, &o.x)?;
        Obstruction::Laurent(Box::new(LaurentCertificate {
            field_part,
            logs,
            certificates,
            power,
            rde,
        }))
    };
    r.finish()?;
    let proof = NonElementaryProof {
        argument,
        arguments,
        input,
        conditions,
        obstruction,
    };
    demand(
        encode_nonelementary(ctx, &proof)? == bytes,
        Code::InvalidInput,
        "non-canonical proof encoding",
    )?;
    Ok(proof)
}

/// Exports a verified non-elementarity proof: checks it once more against `e`, then encodes it.
pub fn export_nonelementary(ctx: &mut Ctx, e: &ExponentialInput, proof: &NonElementaryProof) -> Res<Vec<u8>> {
    check_nonelementary(ctx, e, proof)?;
    encode_nonelementary(ctx, proof)
}

/// Replays a saved non-elementarity proof against the separately supplied, lowered input: normalizes the input to
/// its integrand in Q(x)(t), decodes the proof within `bounds`, and checks it. No producer runs.
pub fn replay_nonelementary(
    ctx: &mut Ctx,
    o: &FormalDomain,
    input: &NormalizationInput,
    bytes: &[u8],
    bounds: Bounds,
) -> Res<(ExponentialInput, NonElementaryProof)> {
    let normalization = normalize_exponential(ctx, &o.fractions, input)?;
    let classified = construct_execution_input(ctx, &o.fractions, o.variable(), &normalization.classification)?;
    let ExecutionInput::Exponential(e) = classified else {
        return fail(Code::VerificationFailed, "the proof belongs to another integrand");
    };
    let proof = decode_nonelementary(ctx, o, bytes, bounds)?;
    check_nonelementary(ctx, &e, &proof)?;
    Ok((*e, proof))
}
