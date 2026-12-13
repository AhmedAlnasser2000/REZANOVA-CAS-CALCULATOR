// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2b: one field for several algebraic numbers, built as a tower (user decision 14;
//! `docs/architecture/equation/w2-spec.md` §5.2). For generators γ₁, …, γₖ:
//!
//! 1. K₁ = ℚ(γ₁), θ₁ = γ₁.
//! 2. For each next γ = γⱼ, its minimal polynomial m is factored over K_{j−1} (`factor_over_k`), and the factor h
//!    vanishing at γ is picked by certified disks: m is square-free, so exactly one factor vanishes there.
//! 3. If deg h = 1, γ already lies in K_{j−1}.
//! 4. Otherwise θⱼ = θⱼ₋₁ + c·γ for c = 1, −1, 2, −2, …: H(t) = c^e·h((t − θⱼ₋₁)/c) has the conjugates of θⱼ over
//!    K_{j−1} as roots, so χ = N(H) is θⱼ's characteristic polynomial over ℚ, of the true degree D·e. When χ is
//!    square-free, θⱼ has D·e distinct conjugates and χ is its minimal polynomial. θⱼ's root is picked among χ's
//!    by the operands' regions (`combine_among`).
//! 5. γ is the root of gcd(m(y), μⱼ₋₁(θⱼ − c·y)) over ℚ(θⱼ); a gcd that is not linear moves to the next c, and a
//!    linear one proves θⱼ primitive (γ ∈ ℚ(θⱼ), then θⱼ₋₁ = θⱼ − c·γ). The earlier generators are rewritten.
//!
//! Every γᵢ = Pᵢ(θ) is checked exactly: mᵢ(Pᵢ) = 0 in K, and of y − Pᵢ and mᵢ/(y − Pᵢ) it is y − Pᵢ that vanishes at
//! γᵢ, by certified disks.

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::QQ;
use crate::core::algebra::number_field::{K, KPoly, NumberField};
use crate::core::algebra::number_field_factor::factor_over_k;
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::polynomial_division::{integer_to_rational, rational_to_primitive};
use crate::core::algebra::rational::{r_from_integer, rational};
use crate::core::algebra::trager::is_square_free_q;
use crate::core::algebraic::arithmetic::{Operation, combine_among, scale};
use crate::core::algebraic::root_of::RootOf;
use crate::core::execution::{Code, Ctx, Res, demand};
use crate::core::representation::evaluate::ExactValue;
use crate::core::representation::expression::ExpressionStore;

use super::algebraic_coefficients::disk_of as disk_of_value;
use super::number_field_zeros::{Fixed, excludes_zero, fixed_disk, fixed_of, horner};

/// One field ℚ(θ) holding every generator, and each generator as a polynomial in θ.
pub(crate) struct Primitive {
    /// ℚ(θ).
    pub field: NumberField,
    /// θ's value.
    pub theta: ExactValue,
    /// γᵢ = images[i](θ), in the generators' order.
    pub images: Vec<K>,
}

/// The index of the one polynomial in `candidates` (over ℚ(θ)) that vanishes at x, by certified disks; exactly one
/// must vanish there.
pub(super) fn vanishing(ctx: &mut Ctx, theta: &ExactValue, x: &ExactValue, candidates: &[KPoly]) -> Res<usize> {
    let mut alive: Vec<usize> = (0..candidates.len()).collect();
    let mut w: u64 = 16;
    loop {
        ctx.tick(1)?;
        let s = BigInt::ONE.shl(w + 16);
        let width = rational(ctx, BigInt::ONE, BigInt::ONE.shl(w))?;
        let t = fixed_disk(&disk_of_value(ctx, theta, &width)?, &s);
        let xd = fixed_disk(&disk_of_value(ctx, x, &width)?, &s);
        let mut next = Vec::with_capacity(alive.len());
        for &i in &alive {
            let mut cs: Vec<Fixed> = Vec::with_capacity(candidates[i].len());
            for c in &candidates[i] {
                let fixed: Vec<Fixed> = c.iter().map(|q| fixed_of(q, &s)).collect();
                cs.push(horner(ctx, &fixed, &t, &s)?);
            }
            if !excludes_zero(&horner(ctx, &cs, &xd, &s)?) {
                next.push(i);
            }
        }
        demand(
            !next.is_empty(),
            Code::VerificationFailed,
            "one factor vanishes at the generator",
        )?;
        if next.len() == 1 {
            return Ok(next[0]);
        }
        alive = next;
        w *= 2;
    }
}

/// The c tried in order: 1, −1, 2, −2, …
fn multiplier(i: u64) -> i64 {
    let k = (i / 2 + 1) as i64;
    if i.is_multiple_of(2) { k } else { -k }
}

/// A primitive element for the distinct generators `gens` (at least one).
pub(crate) fn primitive_element(store: &mut ExpressionStore, gens: &[RootOf]) -> Res<Primitive> {
    demand(
        !gens.is_empty(),
        Code::InvalidInput,
        "a primitive element of no generator",
    )?;
    let (ctx, catalog) = (&mut store.ctx, &mut store.roots);
    let mut theta_root = gens[0].clone();
    let mut field = NumberField::from_integer(ctx, gens[0].poly())?;
    let mut images: Vec<K> = vec![field.generator(ctx)?];
    for gamma in &gens[1..] {
        ctx.tick(1)?;
        let theta = ExactValue::Algebraic(theta_root.clone());
        let gamma_value = ExactValue::Algebraic(gamma.clone());
        let m = integer_to_rational(ctx, gamma.poly())?;
        let mk = field.lift(ctx, &m)?;
        let factors: Vec<KPoly> = factor_over_k(ctx, &field, &mk)?.into_iter().map(|(g, _)| g).collect();
        let h = factors[vanishing(ctx, &theta, &gamma_value, &factors)?].clone();
        if h.len() == 2 {
            // γ = −h₀ (h monic).
            let image = field.sub(ctx, &Vec::new(), &h[0])?;
            images.push(image);
            continue;
        }
        let e = (h.len() - 1) as u64;
        let mut i = 0u64;
        loop {
            ctx.tick(1)?;
            let c = multiplier(i);
            i += 1;
            let cq = r_from_integer(ctx, &BigInt::from(c))?;
            // h_c(y) = c^e·h(y/c): coefficient k times c^(e−k).
            let mut hc = Vec::with_capacity(h.len());
            for (k, coefficient) in h.iter().enumerate() {
                let mut factor = r_from_integer(ctx, &BigInt::ONE)?;
                for _ in k as u64..e {
                    factor = crate::core::algebra::rational::r_multiply(ctx, &factor, &cq)?;
                }
                let fk = field.rational(ctx, &factor)?;
                hc.push(field.mul(ctx, coefficient, &fk)?);
            }
            // H(t) = h_c(t − θ).
            let theta_k = field.generator(ctx)?;
            let minus_theta = field.sub(ctx, &Vec::new(), &theta_k)?;
            let big_h = field.shift(ctx, &hc, &minus_theta)?;
            let chi = field.norm(ctx, &big_h)?;
            if !is_square_free_q(ctx, &chi)? {
                continue;
            }
            let (_, mut mu) = rational_to_primitive(ctx, &chi)?;
            if poly::leading(&mu)?.is_negative() {
                mu = poly::neg::<crate::core::algebra::domain::ZZ>(ctx, &mu)?;
            }
            let candidates = catalog.roots(ctx, &mu)?;
            let scaled = scale(ctx, gamma, &cq)?;
            let next_root = combine_among(ctx, Operation::Add, &theta_root, &scaled, candidates)?;
            let next = NumberField::from_integer(ctx, &mu)?;
            // μⱼ₋₁(θⱼ − c·y) over ℚ(θⱼ), by Horner in the linear polynomial θⱼ − c·y.
            let t = next.generator(ctx)?;
            let minus_c = r_from_integer(ctx, &BigInt::from(-c))?;
            let minus_c = next.rational(ctx, &minus_c)?;
            let linear: KPoly = next.trim(&[t.clone(), minus_c]);
            let mut composed: KPoly = Vec::new();
            for coefficient in field.m.iter().rev() {
                composed = next.mul_poly(ctx, &composed, &linear)?;
                let cc = next.rational(ctx, coefficient)?;
                composed = next.add_poly(ctx, &composed, &[cc])?;
            }
            let mq = next.lift(ctx, &m)?;
            let g = next.gcd(ctx, &mq, &composed)?;
            if g.len() != 2 {
                continue;
            }
            // γ = −g₀ in ℚ(θⱼ); θⱼ₋₁ = θⱼ − c·γ.
            let gamma_image = next.sub(ctx, &Vec::new(), &g[0])?;
            let cg = {
                let ck = next.rational(ctx, &cq)?;
                next.mul(ctx, &ck, &gamma_image)?
            };
            let previous = next.sub(ctx, &t, &cg)?;
            let mut rewritten = Vec::with_capacity(images.len() + 1);
            for image in &images {
                rewritten.push(next.compose(ctx, image, &previous)?);
            }
            rewritten.push(gamma_image);
            images = rewritten;
            field = next;
            theta_root = next_root;
            break;
        }
    }
    let theta = ExactValue::Algebraic(theta_root);
    let ctx = &mut store.ctx;
    // Every image checked: mᵢ(Pᵢ) = 0, and y − Pᵢ (not mᵢ/(y − Pᵢ)) vanishes at γᵢ.
    for (gamma, image) in gens.iter().zip(&images) {
        let m = integer_to_rational(ctx, gamma.poly())?;
        let at = field.compose(ctx, &m, image)?;
        demand(
            at.is_empty(),
            Code::VerificationFailed,
            "a generator's image is a root of its polynomial",
        )?;
        let one = poly::one::<QQ>(ctx)?;
        let minus = field.sub(ctx, &Vec::new(), image)?;
        let linear: KPoly = field.trim(&[minus, one]);
        let mk = field.lift(ctx, &m)?;
        let rest = field.exact_quotient(ctx, &mk, &linear)?;
        let gamma_value = ExactValue::Algebraic(gamma.clone());
        let which = vanishing(ctx, &theta, &gamma_value, &[linear, rest])?;
        demand(
            which == 0,
            Code::VerificationFailed,
            "a generator's image is that generator",
        )?;
    }
    Ok(Primitive { field, theta, images })
}

#[cfg(test)]
#[path = "primitive_element_tests.rs"]
mod tests;
