// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The exact sign of an integer polynomial at a real algebraic point (port of `cad/sign.ts`). Rational coordinates
//! are substituted exactly; otherwise the value is enclosed by fixed-point interval Horner evaluation at doubling
//! precision until the enclosure excludes zero, or until it lies below Liouville's lower bound for nonzero values,
//! and then the value is zero (Waldschmidt, Diophantine Approximation on Linear Algebraic Groups, Prop. 3.14).

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{bit_length, imul};
use crate::core::algebra::rational::{Rational, rational};
use crate::core::algebraic::root_of::{RealRoot, refine_real};
use crate::core::cad::recursive::{RPoly, degrees, is_zero, substitute, true_level};
use crate::core::execution::{Code, Ctx, EqError, Res, Stop, demand};

/// A coordinate value: rational, or a real algebraic number.
#[derive(Clone, Debug)]
pub enum Value {
    /// An exact rational.
    Rational(Rational),
    /// A real algebraic number with its isolating interval.
    Algebraic(RealRoot),
}

/// A closed interval in units of `2^−W`.
#[derive(Clone, Debug)]
struct Box2 {
    lo: BigInt,
    hi: BigInt,
}

fn floor_div(n: &BigInt, d: &BigInt) -> BigInt {
    n.div_rem_floor(d).0
}

fn ceil_div(n: &BigInt, d: &BigInt) -> BigInt {
    -&floor_div(&-n, d)
}

/// `⌈log₂ ‖P‖₂⌉` for an integer polynomial.
fn log2_norm(ctx: &mut Ctx, coefficients: &[BigInt]) -> Res<u64> {
    let mut sum = BigInt::ZERO;
    for c in coefficients {
        sum = &sum + &imul(ctx, c, c)?;
    }
    Ok(bit_length(&sum).div_ceil(2))
}

/// The coordinate's isolating interval in units of `2^−W` (outward rounded).
fn coordinate_box(ctx: &mut Ctx, v: &Value, w: u64) -> Res<Box2> {
    let s = BigInt::ONE.shl(w);
    match v {
        Value::Rational(q) => {
            let ns = imul(ctx, &q.num, &s)?;
            Ok(Box2 {
                lo: floor_div(&ns, &q.den),
                hi: ceil_div(&ns, &q.den),
            })
        }
        Value::Algebraic(root) => {
            let width = rational(ctx, BigInt::ONE, s.clone())?;
            let r = refine_real(ctx, root, &width)?;
            let lo = imul(ctx, &r.lo.num, &s)?;
            let hi = imul(ctx, &r.hi.num, &s)?;
            Ok(Box2 {
                lo: floor_div(&lo, &r.lo.den),
                hi: ceil_div(&hi, &r.hi.den),
            })
        }
    }
}

fn box_multiply(ctx: &mut Ctx, a: &Box2, b: &Box2, w: u64) -> Res<Box2> {
    let s = BigInt::ONE.shl(w);
    let p = [
        imul(ctx, &a.lo, &b.lo)?,
        imul(ctx, &a.lo, &b.hi)?,
        imul(ctx, &a.hi, &b.lo)?,
        imul(ctx, &a.hi, &b.hi)?,
    ];
    let (mut min, mut max) = (&p[0], &p[0]);
    for v in &p[1..] {
        if v < min {
            min = v;
        }
        if v > max {
            max = v;
        }
    }
    Ok(Box2 {
        lo: floor_div(min, &s),
        hi: ceil_div(max, &s),
    })
}

/// Interval Horner evaluation of a level-n polynomial over the coordinate boxes (units `2^−W`).
fn evaluate_box(ctx: &mut Ctx, a: &RPoly, n: usize, boxes: &[Option<Box2>], w: u64) -> Res<Box2> {
    let c = match a {
        RPoly::Int(v) => {
            let v = imul(ctx, v, &BigInt::ONE.shl(w))?;
            return Ok(Box2 { lo: v.clone(), hi: v });
        }
        RPoly::List(c) => c,
    };
    if c.is_empty() {
        return Ok(Box2 {
            lo: BigInt::ZERO,
            hi: BigInt::ZERO,
        });
    }
    if c.len() == 1 {
        return evaluate_box(ctx, &c[0], n - 1, boxes, w);
    }
    let x = boxes[n - 1].as_ref().ok_or(EqError {
        code: Code::InvalidInput,
        reason: "missing coordinate enclosure",
    })?;
    let mut acc = evaluate_box(ctx, &c[c.len() - 1], n - 1, boxes, w)?;
    for i in (0..c.len() - 1).rev() {
        ctx.tick(1)?;
        let m = box_multiply(ctx, &acc, x, w)?;
        let t = evaluate_box(ctx, &c[i], n - 1, boxes, w)?;
        acc = Box2 {
            lo: &m.lo + &t.lo,
            hi: &m.hi + &t.hi,
        };
    }
    Ok(acc)
}

/// `log₂` of `1/T`, `T` the Liouville bound for a polynomial in the algebraic coordinates only.
fn liouville_bits(ctx: &mut Ctx, a: &RPoly, n: usize, point: &[Value]) -> Res<BigInt> {
    fn walk(v: &RPoly, k: usize, total: &mut BigInt) {
        match v {
            RPoly::Int(c) if k == 0 => *total = &*total + &c.abs(),
            RPoly::List(list) => {
                for c in list {
                    walk(c, k - 1, total);
                }
            }
            RPoly::Int(_) => {}
        }
    }
    let degs = degrees(a, n);
    let mut l = BigInt::ZERO;
    walk(a, n, &mut l);
    let mut used: Vec<(isize, &RealRoot)> = Vec::new();
    for (j, &d) in degs.iter().enumerate() {
        if d > 0 {
            match &point[j] {
                Value::Algebraic(root) => used.push((d, root)),
                Value::Rational(_) => {
                    return Err(EqError {
                        code: Code::InvalidInput,
                        reason: "rational coordinate left after substitution",
                    });
                }
            }
        }
    }
    let degree_of = |r: &RealRoot| BigInt::from((r.poly.len() - 1) as u64);
    let mut d_total = BigInt::ONE;
    for (_, root) in &used {
        d_total = &d_total * &degree_of(root);
    }
    let mut total = &d_total * &BigInt::from(bit_length(&l));
    for (d, root) in &used {
        let norm = log2_norm(ctx, &root.poly)?;
        let share = &d_total / &degree_of(root);
        total = &total + &(&(&share * &BigInt::from(*d as u64)) * &BigInt::from(norm));
    }
    Ok(&total + &BigInt::ONE)
}

/// The sign of `a` (level n) at a real point whose coordinate `j − 1` is `xⱼ`'s value (at least n coordinates).
/// W2d profile section (feature `profile` only): the work of `sign_at_point`, by the sign found ("sign_zero"
/// for a zero, "sign_nonzero" otherwise, "sign_stopped" when the budget stopped it).
pub fn sign_at_point(ctx: &mut Ctx, a: &RPoly, n: usize, point: &[Value]) -> Res<i32> {
    #[cfg(feature = "profile")]
    crate::core::profile::open();
    let start = ctx.usage().0;
    let r = sign_at_point_profiled(ctx, a, n, point);
    #[cfg(feature = "profile")]
    {
        let work = ctx.usage().0 - start;
        crate::core::profile::close(
            match &r {
                Ok((0, _)) => "sign_zero",
                Ok(_) => "sign_nonzero",
                Err(_) => "sign_stopped",
            },
            work,
        );
        // W2d Gate 0: the precision a sign was decided at (0 when exact by substitution).
        if let Ok((s, w)) = &r {
            crate::core::profile::count(
                match (s, w) {
                    (0, 0) | (1 | -1, 0) => "precision_exact",
                    (0, _) => "precision_zero_liouville",
                    (_, 32) => "precision_nonzero_32",
                    (_, 64) => "precision_nonzero_64",
                    (_, 128) => "precision_nonzero_128",
                    (_, 256) => "precision_nonzero_256",
                    _ => "precision_nonzero_512_up",
                },
                work,
                false,
            );
        }
    }
    let _ = start;
    r.map(|(s, _)| s)
}

/// W2d (spec §7.2.2): the sign of `a` at the point when enclosures of at most `max_bits` bits decide it (an enclosure
/// that excludes 0, or exact substitution), `None` otherwise: no zero is concluded, and Liouville's bound is not used.
pub fn sign_within(ctx: &mut Ctx, a: &RPoly, n: usize, point: &[Value], max_bits: u64) -> Res<Option<i32>> {
    demand(point.len() >= n, Code::InvalidInput, "too few coordinates")?;
    let mut p = a.clone();
    let degs = degrees(&p, n);
    for j in 1..=n {
        if degs[j - 1] > 0
            && let Value::Rational(q) = &point[j - 1]
        {
            p = substitute(ctx, &p, n, j, q)?;
        }
    }
    let (level, t) = true_level(&p, n);
    if level == 0 {
        return Ok(Some(match t {
            RPoly::Int(v) => v.signum(),
            RPoly::List(_) => 0,
        }));
    }
    if is_zero(&p) {
        return Ok(Some(0));
    }
    let used = degrees(&p, n);
    let mut w: u64 = 32;
    while w <= max_bits {
        ctx.tick(1)?;
        let mut boxes = Vec::with_capacity(n);
        for (j, v) in point[..n].iter().enumerate() {
            boxes.push(if used[j] > 0 {
                Some(coordinate_box(ctx, v, w)?)
            } else {
                None
            });
        }
        let e = evaluate_box(ctx, &p, n, &boxes, w)?;
        if e.lo.is_positive() {
            return Ok(Some(1));
        }
        if e.hi.is_negative() {
            return Ok(Some(-1));
        }
        w *= 2;
    }
    Ok(None)
}

/// The sign, with the precision it was decided at (0 when no enclosure was needed).
fn sign_at_point_profiled(ctx: &mut Ctx, a: &RPoly, n: usize, point: &[Value]) -> Res<(i32, u64)> {
    demand(point.len() >= n, Code::InvalidInput, "too few coordinates")?;
    // Rational coordinates first, exactly (a positive scaling keeps the sign).
    let mut p = a.clone();
    let degs = degrees(&p, n);
    for j in 1..=n {
        if degs[j - 1] > 0
            && let Value::Rational(q) = &point[j - 1]
        {
            p = substitute(ctx, &p, n, j, q)?;
        }
    }
    let (level, t) = true_level(&p, n);
    if level == 0 {
        return Ok((
            match t {
                RPoly::Int(v) => v.signum(),
                RPoly::List(_) => 0,
            },
            0,
        ));
    }
    if is_zero(&p) {
        return Ok((0, 0));
    }
    let mut threshold: Option<BigInt> = None;
    let used = degrees(&p, n);
    let mut w: u64 = 32;
    loop {
        ctx.tick(1)?;
        let mut boxes = Vec::with_capacity(n);
        for (j, v) in point[..n].iter().enumerate() {
            boxes.push(if used[j] > 0 {
                Some(coordinate_box(ctx, v, w)?)
            } else {
                None
            });
        }
        let e = evaluate_box(ctx, &p, n, &boxes, w)?;
        if e.lo.is_positive() {
            return Ok((1, w));
        }
        if e.hi.is_negative() {
            return Ok((-1, w));
        }
        if threshold.is_none() {
            threshold = Some(liouville_bits(ctx, &p, n, point)?);
        }
        let th = threshold.as_ref().map_or(BigInt::ZERO, BigInt::clone);
        // |value| ≤ max(|lo|, |hi|)·2^−W < 2^−threshold means the value is zero.
        let neg_lo = -&e.lo;
        let size = if neg_lo > e.hi { neg_lo } else { e.hi };
        let wb = BigInt::from(w);
        if wb > th {
            let gap = (&wb - &th).to_u64().unwrap_or(u64::MAX);
            if size < BigInt::ONE.shl(gap) {
                return Ok((0, w));
            }
        }
        w = w.checked_mul(2).ok_or(EqError {
            code: Code::Resource(Stop::Work),
            reason: "stopped: precision",
        })?;
    }
}
