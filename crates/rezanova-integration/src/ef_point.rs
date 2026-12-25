// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (9A G2c, decisions 19, 25 and 26): efactor's presentation over Q(c) and its good points (Javadi–Monagan, ISSAC
//! 2009, Algorithm 3; the outside review of G2c's plan).
//!
//! The field K, with algebraic levels over the symbolic constants c₁, …, c_k, is presented once over Q(c) by a
//! primitive element θ with monic characteristic polynomial χ(c, T) ([`crate::nf_present`]); f is moved to K′ = Q(c)[T]/χ
//! and its coefficients are written in θ's powers over Q(c).
//!
//! A point c₀ ∈ Z^k is **good** (the good-point theorem P2 of spec §13, checked):
//! - χ's coefficients and the coordinates of f's coefficients are defined at c₀;
//! - χ(c₀, T) is irreducible over Q, so L = Q[T]/χ(c₀, T) is a field (the tower over Q certifies it when it is built);
//! - f(c₀) keeps its degree;
//! - f(c₀) is square-free (G2b refuses it otherwise).
//!
//! Then every factorization of f over K maps to one over L with the same degrees. The point with the fewest image
//! factors is kept: an unlucky point only has more (x⁸ − c gains factors at c₀ = 2, since √2 lies in Q(2^{1/8})). Points
//! are varied, never taken along one line, because Hilbert's thin sets are infinite (x² − (c₁² + c₂²) at Pythagorean
//! points).

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::algebraic::{Alg, AlgebraicField, AlgebraicTower};
use crate::execution::{Code, Ctx, Res, fail};
use crate::field::RationalField;
use crate::integer::{iadd, imul, ipow};
use crate::nf_present::{Presentation, present, presented_value};
use crate::nf_prime::from_coordinates;
use crate::poly::Poly;
use crate::rational::Rational;
use crate::rel_factor::{NumberFieldFactorization, factor_over_number_field};
use crate::symbolic_constants::SymbolicConstants;
use crate::tower::Element;
use crate::zmv::ZPoly;

/// The good points sampled before the one with the fewest image factors is kept.
pub const GOOD_POINTS: usize = 3;
/// The points tried at most.
pub const POINT_TRIES: usize = 24;

/// f presented over Q(c): the presentation, χ's coefficients and the θ-coordinates of f′'s coefficients.
pub struct Prepared {
    /// K′ = Q(c)[T]/χ with its evidence over K's levels.
    pub presentation: Presentation<SymbolicConstants>,
    /// χ's coefficients over Q(c), lowest first (monic).
    pub chi: Vec<Element>,
    /// f′ over K′.
    pub input: Poly<Alg<Element>>,
    /// The θ-coordinates over Q(c) of f′'s coefficients, lowest first.
    pub coordinates: Vec<Vec<Element>>,
}

/// A good point with L, the image and G2b's certified factorization of it.
pub struct Point {
    /// c₀.
    pub point: Vec<BigInt>,
    /// L = Q[T]/χ(c₀, T), its relation certified irreducible when the level was built.
    pub field: AlgebraicTower<RationalField>,
    /// f′(c₀) over L.
    pub image: Poly<Alg<Rational>>,
    /// G2b's factorization of the image.
    pub factorization: NumberFieldFactorization,
}

/// Whether an error only marks a point as bad (a refusal), not a stop of the computation.
pub fn refusal(code: &Code) -> bool {
    !matches!(code, Code::Resource(_))
}

/// An integer polynomial in c at c₀.
fn evaluate(ctx: &mut Ctx, p: &ZPoly, c0: &[BigInt]) -> Res<BigInt> {
    let mut sum = BigInt::ZERO;
    for t in p.terms() {
        let mut v = t.coefficient.clone();
        for (c, &e) in c0.iter().zip(&t.powers) {
            let power = ipow(ctx, c, e)?;
            v = imul(ctx, &v, &power)?;
        }
        sum = iadd(ctx, &sum, &v)?;
    }
    Ok(sum)
}

/// A value of Q(c) at c₀; `None` when its denominator vanishes there.
pub fn value_at(ctx: &mut Ctx, e: &Element, c0: &[BigInt]) -> Res<Option<Rational>> {
    let den = evaluate(ctx, &e.den, c0)?;
    if den.is_zero() {
        return Ok(None);
    }
    let num = evaluate(ctx, &e.num, c0)?;
    Ok(Some(Rational::new(ctx, &num, &den)?))
}

/// The presentation of f over Q(c).
pub fn prepare(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<SymbolicConstants>,
    h: usize,
    f: &Poly<Alg<Element>>,
) -> Res<Prepared> {
    let k = tower.field(h)?;
    let presentation = present(ctx, tower, h)?;
    let kp = presentation.field.top();
    let ring = presentation.field.ring(1, "x")?;
    let mut cs = Vec::with_capacity(f.coefficients().len());
    for v in f.coefficients() {
        cs.push(presented_value(ctx, &k, &presentation, v)?);
    }
    let input = ring.make(ctx, cs)?;
    let mut chi = Vec::new();
    for a in presentation.field.levels()[0].modulus.coefficients() {
        match a {
            Alg::Base(e) => chi.push(e.clone()),
            Alg::Ext(_) => return fail(Code::DomainMismatch, "presentation over the constants"),
        }
    }
    let mut coordinates = Vec::with_capacity(input.coefficients().len());
    for a in input.coefficients() {
        coordinates.push(kp.coordinates(ctx, a)?);
    }
    Ok(Prepared {
        presentation,
        chi,
        input,
        coordinates,
    })
}

/// L at c₀ when χ's coefficients are defined there and χ(c₀, T) is irreducible over Q (`None` otherwise).
pub fn point_field(ctx: &mut Ctx, chi: &[Element], c0: &[BigInt]) -> Res<Option<AlgebraicTower<RationalField>>> {
    let mut cs = Vec::with_capacity(chi.len());
    for e in chi {
        let Some(v) = value_at(ctx, e, c0)? else {
            return Ok(None);
        };
        cs.push(Alg::Base(v));
    }
    let mut t = AlgebraicTower::new(RationalField);
    let relation = t.ring(0, "g")?.make(ctx, cs)?;
    match t.extend(ctx, "g", relation) {
        Ok(()) => Ok(Some(t)),
        Err(e) if refusal(&e.code) => Ok(None),
        Err(e) => Err(e),
    }
}

/// A polynomial over K′ given by θ-coordinates over Q(c), at c₀ over L; `None` when a denominator vanishes.
pub fn image_at(
    ctx: &mut Ctx,
    l: &AlgebraicField<'_, RationalField>,
    coordinates: &[Vec<Element>],
    c0: &[BigInt],
) -> Res<Option<Poly<Alg<Rational>>>> {
    let mut cs = Vec::with_capacity(coordinates.len());
    for row in coordinates {
        let mut v = Vec::with_capacity(row.len());
        for e in row {
            let Some(q) = value_at(ctx, e, c0)? else {
                return Ok(None);
            };
            v.push(q);
        }
        cs.push(from_coordinates(ctx, l, &v)?);
    }
    Ok(Some(l.tower.ring(l.h, "x")?.make(ctx, cs)?))
}

/// The good point c₀, with G2b's factorization of the image; `None` for a bad point.
pub fn at_point(ctx: &mut Ctx, prepared: &Prepared, c0: &[BigInt]) -> Res<Option<Point>> {
    let Some(field) = point_field(ctx, &prepared.chi, c0)? else {
        return Ok(None);
    };
    let l = field.top();
    let Some(image) = image_at(ctx, &l, &prepared.coordinates, c0)? else {
        return Ok(None);
    };
    if image.degree() != prepared.input.degree() {
        return Ok(None);
    }
    let factorization = match factor_over_number_field(ctx, &l, &image) {
        Ok(f) => f,
        Err(e) if refusal(&e.code) => return Ok(None),
        Err(e) => return Err(e),
    };
    Ok(Some(Point {
        point: c0.to_vec(),
        field: field.clone(),
        image,
        factorization,
    }))
}

/// The i-th candidate point in Z^k: small values away from 0 and ±1, varied coordinate by coordinate so that the
/// points never lie on one line.
pub fn candidate(i: usize, k: usize) -> Vec<BigInt> {
    const VALUES: [i64; 12] = [2, 3, 5, -2, 7, -3, 11, 4, -5, 13, 6, -7];
    (0..k)
        .map(|j| BigInt::from(VALUES[(i * (2 * j + 1) + 3 * j) % VALUES.len()] + (i / VALUES.len()) as i64 * 17))
        .collect()
}

/// Up to [`GOOD_POINTS`] good points; the one with the fewest image factors first (an irreducible image ends the
/// search at once).
pub fn sample(ctx: &mut Ctx, prepared: &Prepared, k: usize) -> Res<Vec<Point>> {
    let mut good: Vec<Point> = Vec::new();
    let mut seen: Vec<Vec<BigInt>> = Vec::new();
    for i in 0..POINT_TRIES {
        if good.len() >= GOOD_POINTS {
            break;
        }
        let c0 = candidate(i, k);
        if seen.contains(&c0) {
            continue;
        }
        seen.push(c0.clone());
        if let Some(p) = at_point(ctx, prepared, &c0)? {
            let one = p.factorization.factors.len() == 1;
            good.push(p);
            if one {
                break;
            }
        }
    }
    good.sort_by_key(|p| p.factorization.factors.len());
    Ok(good)
}
