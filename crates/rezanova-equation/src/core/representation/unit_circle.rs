// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Re W = cos θ and Im W = sin θ of a non-real algebraic W on the unit circle, without resultants (port of
//! `representation/unit-circle.ts`). W's minimal polynomial P (degree d = 2m) is then self-reciprocal, so
//! W^{−m}·P(W) = Q(W + W⁻¹) with Dickson polynomials: cos θ is a root of C(x) = Q(2x), of degree m, and sin θ a root
//! of E(1 − y²)² − (1 − y²)·O(1 − y²)², of degree d. Each is factored once and the root chosen by W's certified
//! disk. |W| = 1 is certified exactly. None off the circle.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::ZZ;
use crate::core::algebra::factor::factor_z;
use crate::core::algebra::integer::imul;
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::rational::{Rational, r_add, r_divide, r_multiply, r_negate, r_subtract, rational};
use crate::core::algebraic::real_roots::compare_rational;
use crate::core::algebraic::root_of::{
    ComplexRoot, RealRoot, RootOf, refine_complex, refine_real, roots_of_irreducible,
};
use crate::core::execution::{Code, Ctx, Res, demand};

/// The real and imaginary parts of a unit-circle point, as roots.
pub fn unit_circle_parts(ctx: &mut Ctx, w: &ComplexRoot) -> Res<Option<(RootOf, RootOf)>> {
    let c = &w.poly;
    let d = c.len() - 1;
    if !d.is_multiple_of(2) || !(0..=d).all(|i| c[i] == c[d - i]) || !on_circle(ctx, w)? {
        return Ok(None);
    }
    let m = d / 2;
    // Q(s) = c_m + Σ c_{m+k}·D_k(s) with integer polynomial coefficients (ascending).
    let mut prev = vec![BigInt::from(2)];
    let mut cur = vec![BigInt::ZERO, BigInt::ONE];
    let mut q = vec![c[m].clone()];
    for k in 1..=m {
        ctx.tick(1)?;
        if k > 1 {
            let mut shifted = vec![BigInt::ZERO];
            shifted.extend(cur.iter().cloned());
            let next = add(&shifted, &scale(ctx, &prev, &BigInt::from(-1))?);
            prev = cur;
            cur = next;
        }
        q = add(&q, &scale(ctx, &cur, &c[m + k])?);
    }
    let big_c: Vec<BigInt> = q
        .iter()
        .enumerate()
        .map(|(i, v)| v * &BigInt::ONE.shl(i as u64))
        .collect();
    // E and O from C(x) = E(x²) + x·O(x²); S(y) = E(1 − y²)² − (1 − y²)·O(1 − y²)².
    let e_part: Vec<BigInt> = big_c.iter().step_by(2).cloned().collect();
    let o_part: Vec<BigInt> = big_c.iter().skip(1).step_by(2).cloned().collect();
    let e = at(ctx, &e_part)?;
    let o = at(ctx, &o_part)?;
    let ee = mul(ctx, &e, &e)?;
    let oo = mul(ctx, &o, &o)?;
    let one_minus = [BigInt::ONE, BigInt::ZERO, BigInt::from(-1)];
    let t = mul(ctx, &one_minus, &oo)?;
    let s = add(&ee, &scale(ctx, &t, &BigInt::from(-1))?);
    let re = pick(ctx, &big_c, w, true)?;
    let im = pick(ctx, &s, w, false)?;
    Ok(Some((re, im)))
}

fn add(a: &[BigInt], b: &[BigInt]) -> Vec<BigInt> {
    (0..a.len().max(b.len()))
        .map(|i| a.get(i).cloned().unwrap_or(BigInt::ZERO) + b.get(i).cloned().unwrap_or(BigInt::ZERO))
        .collect()
}

fn scale(ctx: &mut Ctx, a: &[BigInt], k: &BigInt) -> Res<Vec<BigInt>> {
    a.iter().map(|v| imul(ctx, v, k)).collect()
}

fn mul(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt]) -> Res<Vec<BigInt>> {
    let mut out = vec![BigInt::ZERO; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            let p = imul(ctx, x, y)?;
            out[i + j] = &out[i + j] + &p;
        }
    }
    Ok(out)
}

/// p(1 − y²) by Horner.
fn at(ctx: &mut Ctx, p: &[BigInt]) -> Res<Vec<BigInt>> {
    let one_minus = [BigInt::ONE, BigInt::ZERO, BigInt::from(-1)];
    let mut acc = vec![BigInt::ZERO];
    for v in p.iter().rev() {
        let m = mul(ctx, &acc, &one_minus)?;
        acc = add(&m, std::slice::from_ref(v));
    }
    Ok(acc)
}

/// The real root of p in the coordinate's interval of W's disk, refined until unique.
fn pick(ctx: &mut Ctx, p: &[BigInt], w: &ComplexRoot, real_part: bool) -> Res<RootOf> {
    let mut trimmed = p.to_vec();
    while trimmed.len() > 1 && trimmed.last().is_some_and(|v| v.is_zero()) {
        trimmed.pop();
    }
    let made = poly::make::<ZZ>(ctx, trimmed)?;
    let mut candidates: Vec<RealRoot> = Vec::new();
    for (factor, _) in factor_z(ctx, &made)?.factors {
        for r in roots_of_irreducible(ctx, &factor)? {
            if let RootOf::Real(r) = r {
                candidates.push(r);
            }
        }
    }
    let mut disk = w.clone();
    let mut bits = 16;
    loop {
        ctx.tick(1)?;
        let centre = if real_part { disk.re.clone() } else { disk.im.clone() };
        let lo = r_subtract(ctx, &centre, &disk.radius)?;
        let hi = r_add(ctx, &centre, &disk.radius)?;
        let mut kept = Vec::new();
        for r in candidates {
            if compare_rational(ctx, &r.lo, &hi)? != Ordering::Greater
                && compare_rational(ctx, &lo, &r.hi)? != Ordering::Greater
            {
                kept.push(r);
            }
        }
        candidates = kept;
        demand(
            !candidates.is_empty(),
            Code::VerificationFailed,
            "the part is among the candidate roots",
        )?;
        if candidates.len() == 1 {
            return Ok(RootOf::Real(candidates.remove(0)));
        }
        let width = rational(ctx, BigInt::ONE, BigInt::ONE.shl(bits))?;
        disk = refine_complex(ctx, &disk, &width)?;
        let mut refined = Vec::new();
        for r in &candidates {
            refined.push(refine_real(ctx, r, &width)?);
        }
        candidates = refined;
        bits *= 2;
    }
}

fn meets(ctx: &mut Ctx, r: &ComplexRoot, re: &Rational, im: &Rational, radius: &Rational) -> Res<bool> {
    let dx = r_subtract(ctx, &r.re, re)?;
    let dy = r_subtract(ctx, &r.im, im)?;
    let s = r_add(ctx, &r.radius, radius)?;
    let dx2 = r_multiply(ctx, &dx, &dx)?;
    let dy2 = r_multiply(ctx, &dy, &dy)?;
    let d = r_add(ctx, &dx2, &dy2)?;
    let s2 = r_multiply(ctx, &s, &s)?;
    Ok(compare_rational(ctx, &d, &s2)? != Ordering::Greater)
}

/// |W| = 1 exactly: the roots of P selected by the disks of W̄ and of 1/W are the same root.
fn on_circle(ctx: &mut Ctx, w: &ComplexRoot) -> Res<bool> {
    let mut pool: Vec<ComplexRoot> = roots_of_irreducible(ctx, &w.poly)?
        .into_iter()
        .filter_map(|r| match r {
            RootOf::Complex(c) => Some(c),
            RootOf::Real(_) => None,
        })
        .collect();
    let mut disk = w.clone();
    let mut bits = 16;
    loop {
        ctx.tick(1)?;
        // W ∈ disk(c, ρ) gives 1/W ∈ disk(c̄/|c|², ρ/(|c|² − ρ·B)) with B = |Re c| + |Im c| ≥ |c|, when |c|² > ρ·B.
        let rr = r_multiply(ctx, &disk.re, &disk.re)?;
        let ii = r_multiply(ctx, &disk.im, &disk.im)?;
        let n2 = r_add(ctx, &rr, &ii)?;
        let are = if disk.re.num.is_negative() {
            r_negate(ctx, &disk.re)?
        } else {
            disk.re.clone()
        };
        let aim = if disk.im.num.is_negative() {
            r_negate(ctx, &disk.im)?
        } else {
            disk.im.clone()
        };
        let b = r_add(ctx, &are, &aim)?;
        let rb = r_multiply(ctx, &disk.radius, &b)?;
        let low = r_subtract(ctx, &n2, &rb)?;
        if low.num.is_positive() {
            let neg_im = r_negate(ctx, &disk.im)?;
            let mut conjugate = Vec::new();
            for (i, r) in pool.iter().enumerate() {
                if meets(ctx, r, &disk.re, &neg_im, &disk.radius)? {
                    conjugate.push(i);
                }
            }
            let ire = r_divide(ctx, &disk.re, &n2)?;
            let iim = r_divide(ctx, &neg_im, &n2)?;
            let irad = r_divide(ctx, &disk.radius, &low)?;
            let mut inverse = Vec::new();
            for (i, r) in pool.iter().enumerate() {
                if meets(ctx, r, &ire, &iim, &irad)? {
                    inverse.push(i);
                }
            }
            // P is self-reciprocal, so 1/W is a root of P as W̄ is: each disk ends up selecting exactly one root.
            if conjugate.len() == 1 && inverse.len() == 1 {
                return Ok(conjugate[0] == inverse[0]);
            }
        }
        let width = rational(ctx, BigInt::ONE, BigInt::ONE.shl(bits))?;
        disk = refine_complex(ctx, &disk, &width)?;
        let mut refined = Vec::new();
        for r in &pool {
            refined.push(refine_complex(ctx, r, &width)?);
        }
        pool = refined;
        bits *= 2;
    }
}
