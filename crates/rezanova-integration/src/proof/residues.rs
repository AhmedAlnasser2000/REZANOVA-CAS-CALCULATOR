// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G15b: the residue divisors' certificate ([`crate::alg_residue_divisors`]) as a proof tree, a piece that
//! G15c's non-torsion proof carries inside kind 12. Its own round trips use the piece kind below, never a proof's.
//!
//! **The layout** (lists): r; D, its Bézout identity with D′; D_u, its Bézout identity with the discriminant; the
//! normal basis (η, weights, both inverses); C′ (variable, relation over Q, admission) and ι(γ); D_r's factorization
//! over C′ or nothing; the classes over D_u or nothing (values, idempotents, ideals, and for PORT4 G16's classes by
//! polynomials their polynomials and the product's factorization, else empty and nothing); the primes over D_r (p′, its admission as k's level, τ, W⁻¹,
//! χ̄'s factorization over k, D′'s inverse in k, the places' residues and ideals); the classes or the prime at
//! infinity; the Q-basis, the minor, every component's coordinates and M.

use alloc::string::String;
use alloc::vec::Vec;

use crate::alg_obstruction::NormalCertificate;
use crate::alg_places::{Classes, IdealBasis, Mat, Place, Prime, residue_field};
use crate::alg_residue_divisors::ResidueDivisors;
use crate::algebraic::{Alg, AlgebraicTower, RationalFunctions};
use crate::execution::{Ctx, Res, demand};
use crate::field::RationalField;
use crate::rational::Rational;
use crate::rational_function::Fraction;

use super::alg_wire::{self as w, matrix, read_matrix};
use super::decode::{self as d, BAD, each, items, optional, text};
use super::encode::{self as e, N, list, null, num};
use super::tree;
use super::wire::Bounds;

/// The kind of the piece's own round trips (not a proof kind).
pub const PIECE_RESIDUE_DIVISORS: u64 = 1015;

type K = AlgebraicTower<RationalFunctions>;
type C = AlgebraicTower<RationalField>;

fn nf(v: &Alg<Rational>) -> N {
    w::alg::<RationalField>(v)
}

fn nfpoly(p: &crate::poly::Poly<Alg<Rational>>) -> N {
    w::kpoly::<RationalField>(p)
}

fn polys(m: &Mat) -> N {
    matrix(m, nfpoly)
}

fn read_polys(ctx: &mut Ctx, c: &C, n: &N) -> Res<Mat> {
    read_matrix(n, |v| w::read_kpoly(ctx, c, 1, v))
}

fn ideal(i: &IdealBasis) -> N {
    list(alloc::vec![polys(&i.basis), polys(&i.into), polys(&i.from)])
}

fn read_ideal(ctx: &mut Ctx, c: &C, n: &N) -> Res<IdealBasis> {
    let x = items(n, 3, "an ideal")?;
    Ok(IdealBasis {
        basis: read_polys(ctx, c, &x[0])?,
        into: read_polys(ctx, c, &x[1])?,
        from: read_polys(ctx, c, &x[2])?,
    })
}

fn classes(k: &Classes) -> N {
    let mut parts = alloc::vec![
        list(k.values.iter().map(nf).collect()),
        list(
            k.idempotents
                .iter()
                .map(|v| list(v.iter().map(nfpoly).collect()))
                .collect()
        ),
        list(k.ideals.iter().map(ideal).collect()),
    ];
    // PORT4 G16's classes by polynomials add two items; linear classes keep G15b's three, so their bytes are unchanged.
    if !k.polynomials.is_empty() || k.factorization.is_some() {
        parts.push(list(k.polynomials.iter().map(nfpoly).collect()));
        parts.push(
            k.factorization
                .as_ref()
                .map_or_else(null, w::factorization::<RationalField>),
        );
    }
    list(parts)
}

fn read_classes(ctx: &mut Ctx, c: &C, n: &N) -> Res<Classes> {
    const WHAT: &str = "residue classes";
    let x = d::seq(n, WHAT)?;
    demand(x.len() == 3 || x.len() == 5, BAD, WHAT)?;
    let (polynomials, factorization) = if x.len() == 5 {
        let p = each(&x[3], WHAT, |p| w::read_kpoly(ctx, c, 1, p))?;
        let f = optional(&x[4], |f| w::read_factorization(ctx, c, 1, f))?;
        demand(!p.is_empty() && f.is_some(), BAD, WHAT)?;
        (p, f)
    } else {
        (Vec::new(), None)
    };
    Ok(Classes {
        values: each(&x[0], WHAT, |v| w::read_alg(ctx, c, 1, v))?,
        idempotents: each(&x[1], WHAT, |v| each(v, WHAT, |p| w::read_kpoly(ctx, c, 1, p)))?,
        ideals: each(&x[2], WHAT, |i| read_ideal(ctx, c, i))?,
        polynomials,
        factorization,
    })
}

fn prime(p: &Prime, infinity: bool) -> Res<N> {
    let evidence = if infinity {
        null()
    } else {
        w::level_evidence::<RationalField>(&p.field.level(2)?.irreducible)?
    };
    Ok(list(alloc::vec![
        nfpoly(&p.prime),
        evidence,
        list(p.generator.iter().map(nfpoly).collect()),
        matrix(&p.inverse, nf),
        w::factorization::<RationalField>(&p.factorization),
        nf(&p.derivative_inverse),
        list(
            p.places
                .iter()
                .map(|x| list(alloc::vec![nf(&x.value), ideal(&x.ideal)]))
                .collect()
        ),
    ]))
}

fn read_prime(ctx: &mut Ctx, c: &C, n: &N, infinity: bool) -> Res<Prime> {
    const WHAT: &str = "a prime's places";
    let x = items(n, 7, WHAT)?;
    let p = w::read_kpoly(ctx, c, 1, &x[0])?;
    let field = if infinity {
        demand(matches!(&*x[1], super::tree::Node::Null), BAD, WHAT)?;
        c.clone()
    } else {
        let evidence = w::read_level_evidence(ctx, c, 1, &x[1])?;
        residue_field(ctx, c, &p, evidence)?
    };
    let h = field.height();
    let generator = each(&x[2], WHAT, |v| w::read_kpoly(ctx, c, 1, v))?;
    let inverse = read_matrix(&x[3], |v| w::read_alg(ctx, &field, h, v))?;
    let factorization = w::read_factorization(ctx, &field, h, &x[4])?;
    let derivative_inverse = w::read_alg(ctx, &field, h, &x[5])?;
    let places = each(&x[6], WHAT, |y| {
        let z = items(y, 2, WHAT)?;
        Ok(Place {
            value: w::read_alg(ctx, c, 1, &z[0])?,
            ideal: read_ideal(ctx, c, &z[1])?,
        })
    })?;
    Ok(Prime {
        prime: p,
        field,
        generator,
        inverse,
        factorization,
        derivative_inverse,
        places,
    })
}

fn normal(o: &NormalCertificate) -> N {
    let scalar = |v: &Fraction<Alg<Rational>>| list(alloc::vec![nfpoly(v.numerator()), nfpoly(v.denominator())]);
    list(alloc::vec![
        list(o.normal.iter().map(w::alg::<RationalFunctions>).collect()),
        list(o.weights.iter().map(|&x| num(x)).collect()),
        polys(&o.finite_inverse),
        matrix(&o.infinity_inverse, scalar),
    ])
}

fn read_normal(ctx: &mut Ctx, t: &K, c: &C, n: &N) -> Res<NormalCertificate> {
    const WHAT: &str = "a normal basis";
    let x = items(n, 4, WHAT)?;
    let f = crate::alg_curve::curve_field(&c.top(), "u")?;
    Ok(NormalCertificate {
        normal: each(&x[0], WHAT, |v| w::read_alg(ctx, t, t.height(), v))?,
        weights: d::naturals(&x[1], WHAT)?,
        finite_inverse: read_polys(ctx, c, &x[2])?,
        infinity_inverse: read_matrix(&x[3], |v| {
            let y = items(v, 2, WHAT)?;
            let num = w::read_kpoly(ctx, c, 1, &y[0])?;
            let den = w::read_kpoly(ctx, c, 1, &y[1])?;
            let s = f.make(ctx, &num, &den)?;
            demand(
                *s.numerator() == num && *s.denominator() == den,
                BAD,
                "a reduced value of C(u)",
            )?;
            Ok(s)
        })?,
    })
}

/// The certificate as a tree.
pub fn residue_divisors(c: &ResidueDivisors) -> Res<N> {
    let level = c.splitting.level(1)?;
    let splitting = list(alloc::vec![
        e::text(&level.variable),
        w::kpoly::<RationalField>(&level.relation),
        w::level_evidence::<RationalField>(&level.irreducible)?,
    ]);
    let primes = c
        .finite_primes
        .iter()
        .map(|p| prime(p, false))
        .collect::<Res<Vec<_>>>()?;
    Ok(list(alloc::vec![
        w::alg::<RationalFunctions>(&c.remainder),
        nfpoly(&c.denominator),
        w::bezout::<RationalField>(&c.separable),
        nfpoly(&c.unramified),
        w::bezout::<RationalField>(&c.coprime),
        normal(&c.normal),
        splitting,
        nf(&c.image),
        c.ramified.as_ref().map_or_else(null, w::factorization::<RationalField>),
        c.finite_classes.as_ref().map_or_else(null, classes),
        list(primes),
        c.infinity_classes.as_ref().map_or_else(null, classes),
        match &c.infinity_prime {
            Some(p) => prime(p, true)?,
            None => null(),
        },
        e::nums(&c.basis),
        e::rank_witness(&c.witness),
        e::qmatrix(&c.coordinates),
        e::int(c.scale.clone()),
    ]))
}

/// Reads the certificate (K's tower and C given); C′ and every residue field are rebuilt with their admissions
/// checked.
pub fn read_residue_divisors(ctx: &mut Ctx, t: &K, c: &C, n: &N) -> Res<ResidueDivisors> {
    const WHAT: &str = "residue divisors";
    let x = items(n, 17, WHAT)?;
    let s = items(&x[6], 3, WHAT)?;
    let mut splitting = AlgebraicTower::new(RationalField);
    let variable = String::from(text(&s[0], WHAT)?);
    let relation = w::read_kpoly(ctx, &splitting, 0, &s[1])?;
    let evidence = w::read_level_evidence(ctx, &splitting, 0, &s[2])?;
    splitting.extend_proven(ctx, &variable, relation, evidence, &mut crate::alg_factor::check_level)?;
    let cp = &splitting;
    let ramified = optional(&x[8], |f| w::read_factorization(ctx, cp, 1, f))?;
    let finite_classes = optional(&x[9], |k| read_classes(ctx, cp, k))?;
    let finite_primes = each(&x[10], WHAT, |p| read_prime(ctx, cp, p, false))?;
    let infinity_classes = optional(&x[11], |k| read_classes(ctx, cp, k))?;
    let infinity_prime = optional(&x[12], |p| read_prime(ctx, cp, p, true))?;
    let witness = d::rank_witness(&x[14])?;
    let coordinates = d::qmatrix(&x[15], WHAT)?;
    let out = ResidueDivisors {
        remainder: w::read_alg(ctx, t, t.height(), &x[0])?,
        denominator: w::read_kpoly(ctx, c, 1, &x[1])?,
        separable: w::read_bezout(ctx, c, 1, &x[2])?,
        unramified: w::read_kpoly(ctx, c, 1, &x[3])?,
        coprime: w::read_bezout(ctx, c, 1, &x[4])?,
        normal: read_normal(ctx, t, c, &x[5])?,
        image: w::read_alg(ctx, cp, 1, &x[7])?,
        ramified,
        finite_classes,
        finite_primes,
        infinity_classes,
        infinity_prime,
        basis: d::sizes(&x[13], WHAT)?,
        witness,
        coordinates,
        scale: d::integer(&x[16], WHAT)?,
        splitting,
    };
    Ok(out)
}

/// The piece's canonical bytes.
pub fn encode_residue_divisors(ctx: &mut Ctx, c: &ResidueDivisors) -> Res<Vec<u8>> {
    let root = residue_divisors(c)?;
    tree::encode(ctx, PIECE_RESIDUE_DIVISORS, &root)
}

/// Reads the piece within `bounds`; it must re-encode to its own bytes.
pub fn decode_residue_divisors(ctx: &mut Ctx, t: &K, c: &C, bytes: &[u8], bounds: Bounds) -> Res<ResidueDivisors> {
    let root = tree::decode(ctx, PIECE_RESIDUE_DIVISORS, bytes, bounds)?;
    let out = read_residue_divisors(ctx, t, c, &root)?;
    demand(
        encode_residue_divisors(ctx, &out)? == bytes,
        BAD,
        "non-canonical residue divisors",
    )?;
    Ok(out)
}
