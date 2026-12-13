// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L7 (PORT4 G2b): resultants whose coefficients are polynomials, by exact points, and the norms of Trager's
//! factorization (ports of `core/number-field-polynomial-resultant.ts` and `core/number-field-polynomial-norm.ts`;
//! owner decision, 2026-12-09: points with remainder-sequence proofs over Q-based and Q(x)-based fields alike).
//!
//! For a, b ∈ K₀[y][t], res_t(a, b) ∈ K₀[y] has degree at most D = deg_t(b)·max deg_y(a) + deg_t(a)·max deg_y(b)
//! (the Sylvester matrix's degree bound). It is evaluated at the D + 1 integer points TypeScript uses (0, 1, −1, 2,
//! −2, …), skipping a point where either input's degree in t drops, each value proven as a scalar resultant
//! ([`crate::nf_resultant`]: modularly over number fields, directly over extensions of Q(x)), and interpolated
//! (Newton's divided differences, exact). The verifier re-checks every point's proof and evaluates the interpolated
//! polynomial at every point. Only the polynomial's variable y is evaluated; the coefficients stay in K₀.
//!
//! The norm of f ∈ K[y], K = K₀(α) = K₀[t]/(m), is res_t(m(t), f̂(y, t)), where f̂'s coefficient of t^j is the
//! polynomial in y of the j-th coordinates of f's coefficients (TypeScript's conversion, checked both ways).

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::algebraic::{Alg, AlgebraicBase, AlgebraicField, AlgebraicTower};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, Ring};
use crate::nf_proof::{Norm, PointProof, PolynomialResultant, PolynomialResultantProof, Resultant};
use crate::poly::{Poly, PolyRing};

/// A scalar resultant producer over K₀.
pub type Scalar<'a, F> = &'a mut dyn FnMut(
    &mut Ctx,
    &PolyRing<F>,
    &Poly<<F as Ring>::E>,
    &Poly<<F as Ring>::E>,
) -> Res<Resultant<<F as Ring>::E>>;

/// A scalar resultant checker over K₀.
pub type ScalarCheck<'a, F> = &'a mut dyn FnMut(
    &mut Ctx,
    &PolyRing<F>,
    &Poly<<F as Ring>::E>,
    &Poly<<F as Ring>::E>,
    &Resultant<<F as Ring>::E>,
) -> Res<()>;

/// TypeScript's point sequence: 0, 1, −1, 2, −2, ….
fn point(index: u64) -> BigInt {
    if index == 0 {
        return BigInt::ZERO;
    }
    let n = BigInt::from(index.div_ceil(2));
    if index % 2 == 1 { n } else { -&n }
}

/// The value of p ∈ K₀[y] at y.
fn evaluate<F: Field>(ctx: &mut Ctx, inner: &PolyRing<F>, p: &Poly<F::E>, y: &F::E) -> Res<F::E> {
    inner.evaluate(ctx, p, y)
}

/// a(y, t) at y = point, as a polynomial in t.
pub fn specialize<F: Field>(
    ctx: &mut Ctx,
    inner: &PolyRing<F>,
    scalar: &PolyRing<F>,
    p: &Poly<Poly<F::E>>,
    y: &F::E,
) -> Res<Poly<F::E>> {
    let mut cs = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        cs.push(evaluate(ctx, inner, c, y)?);
    }
    scalar.make(ctx, cs)
}

fn degree_bound<E>(a: &Poly<Poly<E>>, b: &Poly<Poly<E>>) -> usize {
    let deg = |p: &Poly<Poly<E>>| {
        p.coefficients()
            .iter()
            .map(|c| c.degree().max(0) as usize)
            .max()
            .unwrap_or(0)
    };
    let (m, n) = (a.degree().max(0) as usize, b.degree().max(0) as usize);
    n * deg(a) + m * deg(b)
}

fn boundary<F: Field>(
    ctx: &mut Ctx,
    inner: &PolyRing<F>,
    a: &Poly<Poly<F::E>>,
    b: &Poly<Poly<F::E>>,
) -> Res<Option<Poly<F::E>>> {
    let (m, n) = (a.degree(), b.degree());
    if m < 0 || n < 0 {
        return Ok(Some(inner.zero()));
    }
    if m == 0 {
        return Ok(Some(inner.power(ctx, &a.coefficients()[0], n as u64)?));
    }
    if n == 0 {
        return Ok(Some(inner.power(ctx, &b.coefficients()[0], m as u64)?));
    }
    Ok(None)
}

/// Newton's interpolation through (points[i], values[i]), exact over K₀.
fn interpolate<F: Field>(ctx: &mut Ctx, inner: &PolyRing<F>, points: &[F::E], values: &[F::E]) -> Res<Poly<F::E>> {
    let k = &inner.base;
    let mut c = values.to_vec();
    for order in 1..c.len() {
        for i in (order..c.len()).rev() {
            ctx.tick(1)?;
            let difference = k.sub(ctx, &points[i], &points[i - order])?;
            let top = k.sub(ctx, &c[i], &c[i - 1])?;
            c[i] = k.exact_divide(ctx, &top, &difference)?;
        }
    }
    let mut out = inner.zero();
    for i in (0..c.len()).rev() {
        let minus = k.neg(ctx, &points[i])?;
        let factor = inner.make(ctx, vec![minus, k.one()])?;
        out = inner.mul(ctx, &out, &factor)?;
        let constant = inner.constant(ctx, c[i].clone())?;
        out = inner.add(ctx, &out, &constant)?;
    }
    Ok(out)
}

/// res_t(a, b) ∈ K₀[y] with its proof (TypeScript's `produceNumberFieldPolynomialResultantWithin`).
pub fn produce_polynomial_resultant<F: Field>(
    ctx: &mut Ctx,
    inner: &PolyRing<F>,
    scalar: &PolyRing<F>,
    a: &Poly<Poly<F::E>>,
    b: &Poly<Poly<F::E>>,
    produce: Scalar<'_, F>,
) -> Res<PolynomialResultant<F::E>> {
    if let Some(resultant) = boundary(ctx, inner, a, b)? {
        return Ok(PolynomialResultant {
            input_a: a.clone(),
            input_b: b.clone(),
            resultant,
            proof: PolynomialResultantProof::Boundary,
        });
    }
    let bound = degree_bound(a, b);
    ctx.allocate(4 * (bound as u64 + 1))?;
    let mut points = Vec::with_capacity(bound + 1);
    let mut index = 0u64;
    while points.len() <= bound {
        ctx.tick(1)?;
        let y = point(index);
        index += 1;
        let at = inner.base.of_integer(ctx, &y)?;
        let (sa, sb) = (
            specialize(ctx, inner, scalar, a, &at)?,
            specialize(ctx, inner, scalar, b, &at)?,
        );
        if sa.degree() != a.degree() || sb.degree() != b.degree() {
            continue;
        }
        let proof = produce(ctx, scalar, &sa, &sb)?;
        points.push(PointProof { point: y, proof });
    }
    let xs = points
        .iter()
        .map(|p| inner.base.of_integer(ctx, &p.point))
        .collect::<Res<Vec<_>>>()?;
    let ys: Vec<F::E> = points.iter().map(|p| p.proof.resultant.clone()).collect();
    let resultant = interpolate(ctx, inner, &xs, &ys)?;
    Ok(PolynomialResultant {
        input_a: a.clone(),
        input_b: b.clone(),
        resultant,
        proof: PolynomialResultantProof::Points { bound, points },
    })
}

/// Checks a polynomial resultant without producing (TypeScript's `verifyNumberFieldPolynomialResultantWithin`).
pub fn verify_polynomial_resultant<F: Field>(
    ctx: &mut Ctx,
    inner: &PolyRing<F>,
    scalar: &PolyRing<F>,
    a: &Poly<Poly<F::E>>,
    b: &Poly<Poly<F::E>>,
    proof: &PolynomialResultant<F::E>,
    check: ScalarCheck<'_, F>,
) -> Res<()> {
    demand(
        proof.input_a == *a && proof.input_b == *b,
        Code::VerificationFailed,
        "ordered polynomial resultant inputs",
    )?;
    let expected = boundary(ctx, inner, a, b)?;
    let (bound, points) = match (&proof.proof, expected) {
        (PolynomialResultantProof::Boundary, Some(v)) => {
            return demand(
                v == proof.resultant,
                Code::VerificationFailed,
                "polynomial resultant boundary",
            );
        }
        (PolynomialResultantProof::Points { bound, points }, None) => (*bound, points),
        _ => return fail(Code::VerificationFailed, "positive polynomial resultant degrees"),
    };
    demand(
        bound == degree_bound(a, b) && points.len() == bound + 1 && proof.resultant.degree() <= bound as isize,
        Code::VerificationFailed,
        "complete Sylvester degree/interpolation coverage",
    )?;
    let mut seen: Vec<&BigInt> = Vec::with_capacity(points.len());
    for p in points {
        demand(
            !seen.contains(&&p.point),
            Code::VerificationFailed,
            "distinct exact resultant points",
        )?;
        seen.push(&p.point);
        let at = inner.base.of_integer(ctx, &p.point)?;
        let (sa, sb) = (
            specialize(ctx, inner, scalar, a, &at)?,
            specialize(ctx, inner, scalar, b, &at)?,
        );
        demand(
            sa.degree() == a.degree() && sb.degree() == b.degree(),
            Code::VerificationFailed,
            "resultant degree-preserving specialization",
        )?;
        check(ctx, scalar, &sa, &sb, &p.proof)?;
        let value = evaluate(ctx, inner, &proof.resultant, &at)?;
        demand(
            value == p.proof.resultant,
            Code::VerificationFailed,
            "complete polynomial resultant evaluation identity",
        )?;
    }
    Ok(())
}

/// m(t) and f̂(y, t) for the norm of f over the field of height h (TypeScript's `normInputs` conversion).
#[allow(clippy::type_complexity)]
fn norm_inputs<B: AlgebraicBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    f: &Poly<Alg<B::E>>,
) -> Res<(Poly<Poly<Alg<B::E>>>, Poly<Poly<Alg<B::E>>>)> {
    demand(h >= 1, Code::DomainMismatch, "owned finite constant norm extension")?;
    let (k, below) = (tower.field(h)?, tower.field(h - 1)?);
    for c in f.coefficients() {
        k.check(c)?;
    }
    let inner = tower.ring(h - 1, "y")?;
    let outer = PolyRing::new(inner.clone(), "t")?;
    let m = k.modulus()?;
    let mut defining = Vec::with_capacity(m.coefficients().len());
    for c in m.coefficients() {
        defining.push(inner.constant(ctx, c.clone())?);
    }
    let d = k.degree()?;
    let zero = below.zero();
    let mut columns = Vec::with_capacity(d);
    for j in 0..d {
        let mut cs = Vec::with_capacity(f.coefficients().len());
        for c in f.coefficients() {
            cs.push(k.representative(c)?.coefficient(j).unwrap_or(&zero).clone());
        }
        columns.push(inner.make(ctx, cs)?);
    }
    Ok((outer.make(ctx, defining)?, outer.make(ctx, columns)?))
}

/// The norm of f over the field of height h down to height h − 1, each point's resultant from `produce`.
pub fn produce_norm<'t, B: AlgebraicBase>(
    ctx: &mut Ctx,
    tower: &'t AlgebraicTower<B>,
    h: usize,
    f: &Poly<Alg<B::E>>,
    produce: Scalar<'_, AlgebraicField<'t, B>>,
) -> Res<Norm<Alg<B::E>>> {
    let (defining, converted) = norm_inputs(ctx, tower, h, f)?;
    let inner = tower.ring(h - 1, "y")?;
    let scalar = tower.ring(h - 1, "t")?;
    let resultant = produce_polynomial_resultant(ctx, &inner, &scalar, &defining, &converted, produce)?;
    Ok(Norm {
        input: f.clone(),
        value: resultant.resultant.clone(),
        resultant,
    })
}

/// Checks a norm without producing: the conversion (rebuilt from f), the resultant's proof, and the value.
pub fn verify_norm<'t, B: AlgebraicBase>(
    ctx: &mut Ctx,
    tower: &'t AlgebraicTower<B>,
    h: usize,
    f: &Poly<Alg<B::E>>,
    norm: &Norm<Alg<B::E>>,
    check: ScalarCheck<'_, AlgebraicField<'t, B>>,
) -> Res<()> {
    demand(
        norm.input == *f,
        Code::VerificationFailed,
        "exact polynomial norm input",
    )?;
    let (defining, converted) = norm_inputs(ctx, tower, h, f)?;
    let inner = tower.ring(h - 1, "y")?;
    let scalar = tower.ring(h - 1, "t")?;
    verify_polynomial_resultant(ctx, &inner, &scalar, &defining, &converted, &norm.resultant, check)?;
    demand(
        norm.value == norm.resultant.resultant,
        Code::VerificationFailed,
        "ordered monic polynomial norm resultant",
    )
}

#[cfg(test)]
mod tests;
