// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Real Lambert W solutions (port of `generators/lambert.ts`).
//!
//! u·eᵘ = K over ℝ: K > 0 → W₀(K); K = 0 → 0; −1/e < K < 0 → W₀(K) and W₋₁(K); K = −1/e → −1; K < −1/e → none.
//! K = −1/e is recognized structurally (the builder folds W(−e⁻¹) = −1); otherwise the comparison with −1/e is decided
//! by certified enclosures.
//!
//! Exact simplification, each step justified:
//! - K algebraic and nonzero: W(K) is transcendental (Lindemann–Weierstrass), kept as W;
//! - K = s·eˢ for rational s: the builder folds W(K) = s on the matching branch;
//! - K = R·ln b for rational R and a coprime-base integer b ≥ 2: s = m·ln b with m·b^m = R. A rational m must be an
//!   integer (b is not a perfect power), and the integers are bounded by monotonicity of m·b^m, so the search is exact
//!   and finite. The branch is W₀ when s ≥ −1, W₋₁ when s ≤ −1.

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{imul, ipow};
use crate::core::algebra::rational::Rational;
use crate::core::execution::{Ctx, Res};
use crate::core::insertion::InsertionMap;
use crate::core::representation::expression::{ExprId, ExpressionStore, Func};
use crate::core::representation::real_order::{compare_with_minus_inverse_e, real_sign};

use super::constants::{parse_log_linear, single_log_term};

fn integer_solutions(ctx: &mut Ctx, r: &Rational, b: &BigInt) -> Res<Vec<BigInt>> {
    let mut out = Vec::new();
    let equal = |n: &BigInt, d: &BigInt| n * &r.den == &r.num * d;
    if r.num.is_positive() {
        // m·b^m is increasing for m ≥ 1.
        let mut m = BigInt::ONE;
        loop {
            let e = m.to_u64().unwrap_or(u64::MAX);
            let p = ipow(ctx, b, e)?;
            let v = imul(ctx, &m, &p)?;
            if equal(&v, &BigInt::ONE) {
                out.push(m.clone());
            }
            if &v * &r.den > r.num {
                break;
            }
            m = &m + &BigInt::ONE;
        }
    } else if r.num.is_negative() {
        // m = −j: j/b^j = −R; j/b^j decreases once j·(b − 1) > 1.
        let (tn, td) = (-&r.num, r.den.clone());
        let mut j = BigInt::ONE;
        loop {
            let den = ipow(ctx, b, j.to_u64().unwrap_or(u64::MAX))?;
            if &j * &td == &tn * &den {
                out.push(-&j);
            }
            if &j * &(b - &BigInt::ONE) > BigInt::ONE && &j * &td < &tn * &den {
                break;
            }
            j = &j + &BigInt::ONE;
        }
    }
    Ok(out)
}

fn lambert_w(store: &mut ExpressionStore, k: ExprId, branch: i8) -> Res<ExprId> {
    store.apply(if branch == 0 { Func::Lambertw } else { Func::Lambertwm1 }, k)
}

/// Exact simplification of W_branch(K) (branch 0 or −1), or the W expression itself.
pub fn simplified_lambert(store: &mut ExpressionStore, k: ExprId, branch: i8) -> Res<ExprId> {
    let built = lambert_w(store, k, branch)?;
    if store.number_value(built).is_some() {
        return Ok(built);
    }
    let single = match parse_log_linear(store, k)? {
        Some(ll) => single_log_term(&mut store.ctx, &ll)?,
        None => None,
    };
    if let Some((coefficient, base)) = single
        && base.den.is_one()
    {
        for m in integer_solutions(&mut store.ctx, &coefficient, &base.num)? {
            store.ctx.tick(1)?;
            let mi = store.integer(m)?;
            let b = store.number(base.clone())?;
            let l = store.log(b)?;
            let s = store.mul(&[mi, l])?;
            let one = store.integer(1)?;
            let shifted = store.add(&[s, one])?;
            let position = real_sign(store, shifted)?;
            if (branch == 0 && position >= 0) || (branch == -1 && position <= 0) {
                return Ok(s);
            }
        }
    }
    Ok(built)
}

/// All real u with u·eᵘ = K, as closed forms.
pub fn lambert_roots(store: &mut ExpressionStore, k: ExprId) -> Res<Vec<ExprId>> {
    let sign = real_sign(store, k)?;
    if sign == 0 {
        return Ok(vec![store.integer(0)?]);
    }
    if sign > 0 {
        return Ok(vec![simplified_lambert(store, k, 0)?]);
    }
    let principal = lambert_w(store, k, 0)?;
    if store
        .number_value(principal)
        .is_some_and(|v| v.num == BigInt::from(-1) && v.den.is_one())
    {
        return Ok(vec![principal]);
    }
    if compare_with_minus_inverse_e(store, k)? < 0 {
        return Ok(Vec::new());
    }
    let w0 = simplified_lambert(store, k, 0)?;
    Ok(vec![w0, simplified_lambert(store, k, -1)?])
}

/// Real x with (x + s)ⁿ·e^{p·x + q} = k (n ≥ 1, p ≠ 0), as closed forms. Real n-th roots first; then y = x + s,
/// u = (p/n)·y gives u·eᵘ = K.
pub fn solve_lambert_form(
    store: &mut ExpressionStore,
    s: ExprId,
    n: u64,
    p: ExprId,
    q: ExprId,
    k: ExprId,
) -> Res<Vec<ExprId>> {
    let sk = real_sign(store, k)?;
    let minus_s = store.neg(s)?;
    if sk == 0 {
        return Ok(vec![minus_s]);
    }
    let nb = BigInt::from(n);
    let levels: Vec<ExprId> = if n == 1 {
        vec![k]
    } else if n % 2 == 1 {
        vec![if sk > 0 {
            store.root(k, &nb)?
        } else {
            let m = store.neg(k)?;
            let r = store.root(m, &nb)?;
            store.neg(r)?
        }]
    } else if sk < 0 {
        return Ok(Vec::new());
    } else {
        let r = store.root(k, &nb)?;
        vec![r, store.neg(r)?]
    };
    let ni = store.integer(n as i64)?;
    let pn = store.div(p, ni)?;
    let ni = store.integer(n as i64)?;
    let qn = store.div(q, ni)?;
    let mut out: InsertionMap<ExprId, ()> = InsertionMap::new();
    for level in levels {
        // (x + s)·e^{pn·x + qn} = level  ⇔  u·eᵘ = pn·level·e^{pn·s − qn} with u = pn·(x + s).
        let m = store.mul(&[pn, s])?;
        let d = store.sub(m, qn)?;
        let e = store.exp(d)?;
        let kk = store.mul(&[pn, level, e])?;
        for u in lambert_roots(store, kk)? {
            let d = store.div(u, pn)?;
            out.insert(store.sub(d, s)?, ());
        }
    }
    Ok(out.keys().copied().collect())
}

/// The integer search, exported for tests.
pub fn lambert_integer_solutions(ctx: &mut Ctx, r: &Rational, b: &BigInt) -> Res<Vec<BigInt>> {
    integer_solutions(ctx, r, b)
}
