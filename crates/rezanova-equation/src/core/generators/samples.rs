// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Simple exact sample points between closed forms, shared by the decomposition and abs branching (port of
//! `generators/samples.ts`).

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_add, r_divide, r_subtract, rational};
use crate::core::algebraic::real_roots::compare_rational;
use crate::core::execution::{Code, Ctx, EqError, Res};
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::real_order::START_BITS;

fn floor_of(r: &Rational) -> BigInt {
    if !r.num.is_negative() {
        &r.num / &r.den
    } else {
        -((&(-&r.num) + &r.den - BigInt::ONE) / &r.den)
    }
}

fn int(ctx: &mut Ctx, n: BigInt) -> Res<Rational> {
    rational(ctx, n, BigInt::ONE)
}

/// The rational with the smallest denominator in the open interval (lo, hi), lo < hi (continued fractions); `hi`
/// None is +∞. Simple samples keep later exact evaluation cheap: e^{s·ln 2} at s = 1/2 is √2, not a root of degree
/// 2³².
pub fn simplest_between(ctx: &mut Ctx, lo: &Rational, hi: Option<&Rational>) -> Res<Rational> {
    ctx.tick(1)?;
    let a = floor_of(lo);
    let next = &a + &BigInt::ONE;
    let below = match hi {
        None => true,
        Some(hi) => {
            let r = int(ctx, next.clone())?;
            compare_rational(ctx, &r, hi)? == Ordering::Less
        }
    };
    if below {
        return int(ctx, next);
    }
    let hi = hi.expect("finite");
    // (lo, hi) ⊂ [a, a + 1]: recurse on the reciprocals of the fractional parts.
    let ra = int(ctx, a.clone())?;
    let frac_lo = r_subtract(ctx, lo, &ra)?;
    let ra = int(ctx, a.clone())?;
    let frac_hi = r_subtract(ctx, hi, &ra)?;
    let one = int(ctx, BigInt::ONE)?;
    let inv_hi = r_divide(ctx, &one, &frac_hi)?;
    let inv_lo = if frac_lo.num.is_zero() {
        None
    } else {
        let one = int(ctx, BigInt::ONE)?;
        Some(r_divide(ctx, &one, &frac_lo)?)
    };
    let inner = simplest_between(ctx, &inv_hi, inv_lo.as_ref())?;
    let ra = int(ctx, a)?;
    let one = int(ctx, BigInt::ONE)?;
    let q = r_divide(ctx, &one, &inner)?;
    r_add(ctx, &ra, &q)
}

/// A simple rational strictly between closed forms a < b (enclosures refined until they separate).
pub fn rational_between(store: &mut ExpressionStore, a: ExprId, b: ExprId) -> Res<Rational> {
    // Equal ends never separate, so they are refused at once: a caller's bug, never a long run (W1a: the verifier
    // once sampled a one-point interval [c, c] until the work limit).
    if a == b || matches!((store.number_value(a), store.number_value(b)), (Some(x), Some(y)) if x == y) {
        return Err(EqError {
            code: Code::VerificationFailed,
            reason: "a sample between equal ends",
        });
    }
    let mut bits = START_BITS;
    loop {
        store.ctx.tick(1)?;
        let ea = enclose(store, a, bits)?;
        let eb = enclose(store, b, bits)?;
        if let (Enclosed::Bounds(ea), Enclosed::Bounds(eb)) = (ea, eb)
            && compare_rational(&mut store.ctx, &ea.hi, &eb.lo)? == Ordering::Less
        {
            return simplest_between(&mut store.ctx, &ea.hi, Some(&eb.lo));
        }
        bits = bits.saturating_mul(2);
    }
}

/// An integer below (side −1) or above (side +1) a closed form.
pub fn outside(store: &mut ExpressionStore, c: ExprId, side: i8) -> Res<Rational> {
    let mut bits = START_BITS;
    loop {
        if let Enclosed::Bounds(e) = enclose(store, c, bits)? {
            let v = if side < 0 {
                floor_of(&e.lo) - BigInt::ONE
            } else {
                floor_of(&e.hi) + BigInt::ONE
            };
            return int(&mut store.ctx, v);
        }
        bits = bits.saturating_mul(2);
    }
}

/// A simple rational sample in (a, b); an open end (None) is ±∞.
pub fn sample_between(store: &mut ExpressionStore, a: Option<ExprId>, b: Option<ExprId>) -> Res<ExprId> {
    match (a, b) {
        (None, None) => store.integer(0),
        (None, Some(b)) => {
            let v = outside(store, b, -1)?;
            store.number(v)
        }
        (Some(a), None) => {
            let v = outside(store, a, 1)?;
            store.number(v)
        }
        (Some(a), Some(b)) => {
            let v = rational_between(store, a, b)?;
            store.number(v)
        }
    }
}
