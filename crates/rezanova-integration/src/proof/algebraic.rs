// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G15a: proofs of algebraic answers, in the tree format ([`super::tree`]; owner decisions of 2026-12-13: kinds
//! 11 and 12, the reason inside, today's bounds).
//!
//! **The layout** (lists unless said): the tower's levels bottom first (the variable, the relation over the field below,
//! the admission evidence: `linear`, `base` with the factorization over Q(x), or `trager` with Trager's factorization
//! over the level below); h; C (its relation over Q with its evidence, and c ∈ K); then the answer: the log part
//! (kind 11), or the curve and the reason (kind 12: `holomorphic` with its log part, `infinity` with the obstruction).
//! A value of K is its representative, coefficient by coefficient down to Q(x); a value of C, down to Q.
//!
//! **Replay** forbids every producer, reads the bytes within their bounds, rebuilds the tower level by level (each
//! admission checked without factoring), binds the proof to the separately supplied problem, checks it
//! ([`crate::alg_certificate::check_proof`]), and demands that the proof read re-encodes to the same bytes.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use crate::alg_certificate::{
    AlgebraicProblem, AlgebraicProof, CurveProof, ProofAnswer, ProofOrder, Reason, check_proof,
};
use crate::alg_curve::{CurveConstant, CurveScalar, curve_field};
use crate::alg_factor::check_level;
use crate::alg_maximal::{Block, Maximality, PolyMatrix, Primes};
use crate::alg_obstruction::Obstruction;
use crate::alg_proof::{LogPart, ProofConstants, ProofFactor, ProofTerm};
use crate::algebraic::{Alg, AlgebraicTower, Irreducibility, RationalFunctions};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::RationalField;
use crate::poly::{Bezout, Poly};
use crate::rational_function::Fraction;
use crate::tower::Element;

use super::alg_wire::{self as w, matrix, read_matrix};
use super::decode::{self as d, BAD, each, items, natural, tagged, text};
use super::encode::{self as e, N, list, num, signed};
use super::non_torsion::{non_torsion, read_non_torsion};
use super::tree;
use super::wire::Bounds;

/// The kind of an algebraic antiderivative.
pub const KIND_ALGEBRAIC_ELEMENTARY: u64 = 11;
/// The kind of an algebraic non-elementarity proof.
pub const KIND_ALGEBRAIC_NONELEMENTARY: u64 = 12;

type K = AlgebraicTower<RationalFunctions>;
type C = AlgebraicTower<RationalField>;

// ---------------------------------------------------------------------------------------------------------------
// Values (through [`super::alg_wire`]).

fn alg(a: &Alg<Element>) -> N {
    w::alg::<RationalFunctions>(a)
}

fn kpoly(p: &Poly<Alg<Element>>) -> N {
    w::kpoly::<RationalFunctions>(p)
}

fn nf(a: &CurveConstant) -> N {
    w::alg::<RationalField>(a)
}

fn nfpoly(p: &Poly<CurveConstant>) -> N {
    w::kpoly::<RationalField>(p)
}

fn read_alg(ctx: &mut Ctx, t: &K, h: usize, n: &N) -> Res<Alg<Element>> {
    w::read_alg(ctx, t, h, n)
}

fn read_kpoly(ctx: &mut Ctx, t: &K, h: usize, n: &N) -> Res<Poly<Alg<Element>>> {
    w::read_kpoly(ctx, t, h, n)
}

fn read_nf(ctx: &mut Ctx, c: &C, h: usize, n: &N) -> Res<CurveConstant> {
    w::read_alg(ctx, c, h, n)
}

fn read_nfpoly(ctx: &mut Ctx, c: &C, n: &N) -> Res<Poly<CurveConstant>> {
    w::read_kpoly(ctx, c, 1, n)
}

fn bezout(b: &Bezout<CurveConstant>) -> N {
    w::bezout::<RationalField>(b)
}

fn read_bezout(ctx: &mut Ctx, c: &C, n: &N) -> Res<Bezout<CurveConstant>> {
    w::read_bezout(ctx, c, 1, n)
}

fn scalar(v: &CurveScalar) -> N {
    list(alloc::vec![nfpoly(v.numerator()), nfpoly(v.denominator())])
}

fn read_scalar(ctx: &mut Ctx, c: &C, variable: &str, n: &N) -> Res<CurveScalar> {
    let x = items(n, 2, "a value of C(x)")?;
    let (num, den) = (read_nfpoly(ctx, c, &x[0])?, read_nfpoly(ctx, c, &x[1])?);
    let f = curve_field(&c.top(), variable)?;
    let v: Fraction<CurveConstant> = f.make(ctx, &num, &den)?;
    demand(
        *v.numerator() == num && *v.denominator() == den,
        BAD,
        "a reduced value of C(x)",
    )?;
    Ok(v)
}

// ---------------------------------------------------------------------------------------------------------------
// The towers.

fn tower(t: &K) -> Res<N> {
    w::tower(t)
}

fn read_tower(ctx: &mut Ctx, n: &N) -> Res<K> {
    let mut t = AlgebraicTower::new(RationalFunctions::new(ctx)?);
    w::read_levels(ctx, &mut t, n)?;
    Ok(t)
}

fn constants(c: &ProofConstants) -> Res<N> {
    let level = c.field.level(1)?;
    let evidence = match &level.irreducible {
        Irreducibility::Linear => e::text("linear"),
        Irreducibility::Base(f) => list(alloc::vec![e::text("base"), e::rational_factorization(f)]),
        _ => return fail(Code::Unsupported, "constants admitted by construction"),
    };
    Ok(list(alloc::vec![
        e::text(&level.variable),
        list(level.relation.coefficients().iter().map(nf).collect()),
        evidence,
        alg(&c.image),
    ]))
}

fn read_constants(ctx: &mut Ctx, t: &K, n: &N) -> Res<ProofConstants> {
    const WHAT: &str = "the constants";
    let x = items(n, 4, WHAT)?;
    let mut field = AlgebraicTower::new(RationalField);
    let variable = String::from(text(&x[0], WHAT)?);
    let cs = each(&x[1], WHAT, |v| read_nf(ctx, &field, 0, v))?;
    let relation = field.ring(0, &variable)?.make(ctx, cs)?;
    let irreducible = if text(&x[2], WHAT).ok() == Some("linear") {
        Irreducibility::Linear
    } else {
        let (tag, r) = tagged(&x[2], WHAT)?;
        demand(tag == "base" && r.len() == 1, BAD, WHAT)?;
        Irreducibility::Base(d::rational_factorization(ctx, &r[0])?)
    };
    field.extend_proven(ctx, &variable, relation, irreducible, &mut check_level)?;
    Ok(ProofConstants {
        image: read_alg(ctx, t, t.height(), &x[3])?,
        field,
    })
}

// ---------------------------------------------------------------------------------------------------------------
// Answers.

fn log_part(p: &LogPart) -> N {
    let terms = p
        .terms
        .iter()
        .map(|t| {
            list(alloc::vec![
                nfpoly(&t.relation),
                bezout(&t.separable),
                nfpoly(&t.weight),
                nfpoly(&t.unit),
                nfpoly(&t.unit_inverse),
                kpoly(&t.argument),
                list(
                    t.factors
                        .iter()
                        .map(|f| list(alloc::vec![kpoly(&f.value), signed(f.exponent), kpoly(&f.inverse)]))
                        .collect()
                ),
            ])
        })
        .collect();
    list(alloc::vec![alg(&p.field_part), list(terms)])
}

fn read_log_part(ctx: &mut Ctx, t: &K, c: &C, n: &N) -> Res<LogPart> {
    const WHAT: &str = "a log part";
    let h = t.height();
    let x = items(n, 2, WHAT)?;
    let terms = each(&x[1], WHAT, |term| {
        let y = items(term, 7, WHAT)?;
        Ok(ProofTerm {
            relation: read_nfpoly(ctx, c, &y[0])?,
            separable: read_bezout(ctx, c, &y[1])?,
            weight: read_nfpoly(ctx, c, &y[2])?,
            unit: read_nfpoly(ctx, c, &y[3])?,
            unit_inverse: read_nfpoly(ctx, c, &y[4])?,
            argument: read_kpoly(ctx, t, h, &y[5])?,
            factors: each(&y[6], WHAT, |f| {
                let z = items(f, 3, WHAT)?;
                Ok(ProofFactor {
                    value: read_kpoly(ctx, t, h, &z[0])?,
                    exponent: d::whole(&z[1], WHAT)?,
                    inverse: read_kpoly(ctx, t, h, &z[2])?,
                })
            })?,
        })
    })?;
    Ok(LogPart {
        field_part: read_alg(ctx, t, h, &x[0])?,
        terms,
    })
}

fn poly_matrix(m: &PolyMatrix) -> N {
    matrix(m, nfpoly)
}

fn read_poly_matrix(ctx: &mut Ctx, c: &C, n: &N) -> Res<PolyMatrix> {
    read_matrix(n, |v| read_nfpoly(ctx, c, v))
}

fn maximality(m: &Maximality) -> N {
    let primes = match &m.primes {
        Primes::Infinity => e::text("infinity"),
        Primes::Finite { unit, parts, coprime } => list(alloc::vec![
            e::text("finite"),
            nf(unit),
            list(
                parts
                    .iter()
                    .map(|(p, k)| list(alloc::vec![nfpoly(p), num(*k)]))
                    .collect()
            ),
            bezout(coprime),
        ]),
    };
    let blocks = m
        .blocks
        .iter()
        .map(|b| {
            list(alloc::vec![
                nfpoly(&b.modulus),
                poly_matrix(&b.radical),
                poly_matrix(&b.cofactor),
                poly_matrix(&b.section),
                poly_matrix(&b.retraction),
                poly_matrix(&b.left_inverse),
            ])
        })
        .collect();
    list(alloc::vec![primes, list(blocks)])
}

fn read_maximality(ctx: &mut Ctx, c: &C, n: &N) -> Res<Maximality> {
    const WHAT: &str = "a maximality certificate";
    let x = items(n, 2, WHAT)?;
    let primes = if text(&x[0], WHAT).ok() == Some("infinity") {
        Primes::Infinity
    } else {
        let (tag, r) = tagged(&x[0], WHAT)?;
        demand(tag == "finite" && r.len() == 3, BAD, WHAT)?;
        Primes::Finite {
            unit: read_nf(ctx, c, 1, &r[0])?,
            parts: each(&r[1], WHAT, |p| {
                let y = items(p, 2, WHAT)?;
                Ok((read_nfpoly(ctx, c, &y[0])?, natural(&y[1], WHAT)?))
            })?,
            coprime: read_bezout(ctx, c, &r[2])?,
        }
    };
    let blocks = each(&x[1], WHAT, |b| {
        let y = items(b, 6, WHAT)?;
        Ok(Block {
            modulus: read_nfpoly(ctx, c, &y[0])?,
            radical: read_poly_matrix(ctx, c, &y[1])?,
            cofactor: read_poly_matrix(ctx, c, &y[2])?,
            section: read_poly_matrix(ctx, c, &y[3])?,
            retraction: read_poly_matrix(ctx, c, &y[4])?,
            left_inverse: read_poly_matrix(ctx, c, &y[5])?,
        })
    })?;
    Ok(Maximality { primes, blocks })
}

fn order(o: &ProofOrder) -> N {
    list(alloc::vec![
        matrix(&o.basis, scalar),
        matrix(&o.inverse, scalar),
        maximality(&o.maximality)
    ])
}

fn read_order(ctx: &mut Ctx, c: &C, variable: &str, n: &N) -> Res<ProofOrder> {
    let x = items(n, 3, "a chart order")?;
    Ok(ProofOrder {
        basis: read_matrix(&x[0], |v| read_scalar(ctx, c, variable, v))?,
        inverse: read_matrix(&x[1], |v| read_scalar(ctx, c, variable, v))?,
        maximality: read_maximality(ctx, c, &x[2])?,
    })
}

fn obstruction(o: &Obstruction) -> N {
    list(alloc::vec![
        alg(&o.field_part),
        alg(&o.remainder),
        nfpoly(&o.denominator),
        bezout(&o.separable),
        list(o.normal.normal.iter().map(alg).collect()),
        list(o.normal.weights.iter().map(|&w| num(w)).collect()),
        poly_matrix(&o.normal.finite_inverse),
        matrix(&o.normal.infinity_inverse, scalar),
        list(o.witness.iter().map(nf).collect()),
    ])
}

fn read_obstruction(ctx: &mut Ctx, t: &K, c: &C, n: &N) -> Res<Obstruction> {
    const WHAT: &str = "an infinity obstruction";
    let h = t.height();
    let x = items(n, 9, WHAT)?;
    Ok(Obstruction {
        field_part: read_alg(ctx, t, h, &x[0])?,
        remainder: read_alg(ctx, t, h, &x[1])?,
        denominator: read_nfpoly(ctx, c, &x[2])?,
        separable: read_bezout(ctx, c, &x[3])?,
        normal: crate::alg_obstruction::NormalCertificate {
            normal: each(&x[4], WHAT, |v| read_alg(ctx, t, h, v))?,
            weights: d::naturals(&x[5], WHAT)?,
            finite_inverse: read_poly_matrix(ctx, c, &x[6])?,
            infinity_inverse: read_matrix(&x[7], |v| read_scalar(ctx, c, "u", v))?,
        },
        witness: each(&x[8], WHAT, |v| read_nf(ctx, c, 1, v))?,
    })
}

fn curve(c: &CurveProof) -> N {
    list(alloc::vec![
        alg(&c.primitive),
        matrix(&c.inverse, e::el),
        order(&c.finite),
        order(&c.infinity)
    ])
}

fn read_curve(ctx: &mut Ctx, t: &K, c: &C, n: &N) -> Res<CurveProof> {
    let x = items(n, 4, "the curve")?;
    Ok(CurveProof {
        primitive: read_alg(ctx, t, t.height(), &x[0])?,
        inverse: read_matrix(&x[1], |v| d::el(v, 1, "a value of Q(x)"))?,
        finite: read_order(ctx, c, "x", &x[2])?,
        infinity: read_order(ctx, c, "u", &x[3])?,
    })
}

fn write(proof: &AlgebraicProof) -> Res<(u64, N)> {
    let (kind, answer) = match &proof.answer {
        ProofAnswer::Elementary(p) => (KIND_ALGEBRAIC_ELEMENTARY, log_part(p)),
        ProofAnswer::NotElementary(c, reason) => {
            let reason = match reason {
                Reason::Holomorphic(p) => list(alloc::vec![e::text("holomorphic"), log_part(p)]),
                Reason::Infinity(o) => list(alloc::vec![e::text("infinity"), obstruction(o)]),
                Reason::NonTorsion(nt) => list(alloc::vec![e::text("non-torsion"), non_torsion(nt)?]),
            };
            (KIND_ALGEBRAIC_NONELEMENTARY, list(alloc::vec![curve(c), reason]))
        }
    };
    Ok((
        kind,
        list(alloc::vec![
            tower(&proof.tower)?,
            alg(&proof.input),
            constants(&proof.constants)?,
            answer
        ]),
    ))
}

/// The canonical bytes of an algebraic proof.
pub fn encode_algebraic(ctx: &mut Ctx, proof: &AlgebraicProof) -> Res<Vec<u8>> {
    let (kind, root) = write(proof)?;
    tree::encode(ctx, kind, &root)
}

/// Reads an algebraic proof within `bounds`: the tower and C rebuilt with their admissions checked, then the rest.
pub fn decode_algebraic(ctx: &mut Ctx, bytes: &[u8], bounds: Bounds) -> Res<AlgebraicProof> {
    let kind = tree::kind_of(ctx, bytes, bounds)?;
    demand(
        kind == KIND_ALGEBRAIC_ELEMENTARY || kind == KIND_ALGEBRAIC_NONELEMENTARY,
        Code::InvalidInput,
        "another proof kind",
    )?;
    let root = tree::decode(ctx, kind, bytes, bounds)?;
    let x = items(&root, 4, "an algebraic proof")?;
    let t = read_tower(ctx, &x[0])?;
    let input = read_alg(ctx, &t, t.height(), &x[1])?;
    let constants = read_constants(ctx, &t, &x[2])?;
    let c = &constants.field;
    let answer = if kind == KIND_ALGEBRAIC_ELEMENTARY {
        ProofAnswer::Elementary(read_log_part(ctx, &t, c, &x[3])?)
    } else {
        let y = items(&x[3], 2, "a negative answer")?;
        let curve = read_curve(ctx, &t, c, &y[0])?;
        let (tag, r) = tagged(&y[1], "a reason")?;
        let reason = match (tag, r.len()) {
            ("holomorphic", 1) => Reason::Holomorphic(read_log_part(ctx, &t, c, &r[0])?),
            ("infinity", 1) => Reason::Infinity(Box::new(read_obstruction(ctx, &t, c, &r[0])?)),
            ("non-torsion", 1) => Reason::NonTorsion(Box::new(read_non_torsion(ctx, &t, c, &r[0])?)),
            _ => return fail(BAD, "a reason"),
        };
        ProofAnswer::NotElementary(Box::new(curve), reason)
    };
    let proof = AlgebraicProof {
        tower: t,
        input,
        constants,
        answer,
    };
    demand(
        encode_algebraic(ctx, &proof)? == bytes,
        BAD,
        "non-canonical proof evidence",
    )?;
    Ok(proof)
}

/// Exports an algebraic proof: checks it against its problem, then encodes it.
pub fn export_algebraic(ctx: &mut Ctx, problem: &AlgebraicProblem, proof: &AlgebraicProof) -> Res<Vec<u8>> {
    check_proof(ctx, problem, proof)?;
    encode_algebraic(ctx, proof)
}

/// Replays an algebraic proof against its separately supplied problem; no producer runs.
pub fn replay_algebraic(
    ctx: &mut Ctx,
    problem: &AlgebraicProblem,
    bytes: &[u8],
    bounds: Bounds,
) -> Res<AlgebraicProof> {
    ctx.forbid_producers();
    let proof = decode_algebraic(ctx, bytes, bounds)?;
    check_proof(ctx, problem, &proof)?;
    Ok(proof)
}
