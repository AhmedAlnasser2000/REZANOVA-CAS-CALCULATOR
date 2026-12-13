// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Certified bounds of the elementary functions at rational points: exp, log, π, Lambert W, the trigonometric functions and their inverses, roots (part of `representation/enclosure.ts`).

use super::*;

// ---- elementary bounds at a rational point ----

/// e^q, |q| arbitrary: Taylor at y = q/2^s with |y| ≤ 1/2, then s squarings.
pub fn exp_bounds(ctx: &mut Ctx, q: &Rational, bits: u64) -> Res<Bounds> {
    if q.num.is_zero() {
        let one = int(ctx, 1)?;
        return Ok(point(&one));
    }
    let s = (bit_diff(&q.num, &q.den) + 2).max(0) as u64;
    let w = bits + s + 16;
    let scale = rational(ctx, pow2(s), BigInt::ONE)?;
    let y = r_divide(ctx, q, &scale)?;
    let ay = r_abs(ctx, &y)?;
    let stop = rational(ctx, BigInt::ONE, pow2(w))?;
    let mut sum = int(ctx, 1)?;
    let mut term = int(ctx, 1)?;
    let mut k: i64 = 0;
    loop {
        let at = r_abs(ctx, &term)?;
        if lt(ctx, &at, &stop)? {
            break;
        }
        k += 1;
        let ty = r_multiply(ctx, &term, &y)?;
        let kk = int(ctx, k)?;
        let t = r_divide(ctx, &ty, &kk)?;
        term = down(ctx, &t, w + 8)?;
        sum = r_add(ctx, &sum, &term)?;
    }
    // Remainder ≤ 2·|y|^(k+1)/(k+1)! ≤ 2·|term|·|y|/(k+1), plus one unit per rounded term.
    let two = int(ctx, 2)?;
    let at = r_abs(ctx, &term)?;
    let tay = r_multiply(ctx, &at, &ay)?;
    let num = r_multiply(ctx, &two, &tay)?;
    let k1 = int(ctx, k + 1)?;
    let first = r_divide(ctx, &num, &k1)?;
    let units = rational(ctx, BigInt::from(2 * (k + 1)), pow2(w + 8))?;
    let tail = r_add(ctx, &first, &units)?;
    let s_lo = r_subtract(ctx, &sum, &tail)?;
    let s_hi = r_add(ctx, &sum, &tail)?;
    let mut lo = down(ctx, &s_lo, w)?;
    let mut hi = up(ctx, &s_hi, w)?;
    for _ in 0..s {
        let l2 = r_multiply(ctx, &lo, &lo)?;
        lo = down(ctx, &l2, w)?;
        let h2 = r_multiply(ctx, &hi, &hi)?;
        hi = up(ctx, &h2, w)?;
    }
    Ok(Bounds {
        lo: down(ctx, &lo, bits)?,
        hi: up(ctx, &hi, bits)?,
    })
}

/// atanh z for 0 ≤ z ≤ 1/3: Σ z^(2k+1)/(2k+1), tail ≤ z^(2N+3)·(9/8)/(2N+3).
pub(super) fn atanh_bounds(ctx: &mut Ctx, z: &Rational, w: u64) -> Res<Bounds> {
    if z.num.is_zero() {
        let z0 = zero(ctx)?;
        return Ok(point(&z0));
    }
    let z2 = r_multiply(ctx, z, z)?;
    let stop = rational(ctx, BigInt::ONE, pow2(w))?;
    let mut power = z.clone();
    let mut sum = zero(ctx)?;
    let mut k: i64 = 0;
    loop {
        let d = int(ctx, 2 * k + 1)?;
        let t = r_divide(ctx, &power, &d)?;
        let t = down(ctx, &t, w + 8)?;
        sum = r_add(ctx, &sum, &t)?;
        let p = r_multiply(ctx, &power, &z2)?;
        power = down(ctx, &p, w + 8)?;
        k += 1;
        if lt(ctx, &power, &stop)? {
            break;
        }
    }
    let nine_eighths = rational(ctx, BigInt::from(9), BigInt::from(8))?;
    let pm = r_multiply(ctx, &power, &nine_eighths)?;
    let d = int(ctx, 2 * k + 1)?;
    let first = r_divide(ctx, &pm, &d)?;
    let units = rational(ctx, BigInt::from(2 * k + 2), pow2(w + 8))?;
    let tail = r_add(ctx, &first, &units)?;
    let st = r_add(ctx, &sum, &tail)?;
    Ok(Bounds {
        lo: down(ctx, &sum, w)?,
        hi: up(ctx, &st, w)?,
    })
}

/// ln q for q > 0: q = 2^m·r with 1 ≤ r < 2, ln r = 2·atanh((r−1)/(r+1)), ln 2 = 2·atanh(1/3).
pub fn log_bounds(ctx: &mut Ctx, q: &Rational, bits: u64) -> Res<Bounds> {
    let mut m = bit_diff(&q.num, &q.den);
    let mut r = if m >= 0 {
        let s = rational(ctx, pow2(m as u64), BigInt::ONE)?;
        r_divide(ctx, q, &s)?
    } else {
        let s = rational(ctx, pow2((-m) as u64), BigInt::ONE)?;
        r_multiply(ctx, q, &s)?
    };
    let one = int(ctx, 1)?;
    if lt(ctx, &r, &one)? {
        let two = int(ctx, 2)?;
        r = r_multiply(ctx, &r, &two)?;
        m -= 1;
    }
    let w = bits + bit_length(&BigInt::from(m.abs())) + 16;
    let two = int(ctx, 2)?;
    let rm = r_subtract(ctx, &r, &one)?;
    let rp = r_add(ctx, &r, &one)?;
    let z = r_divide(ctx, &rm, &rp)?;
    let a = atanh_bounds(ctx, &z, w)?;
    let third = rational(ctx, BigInt::ONE, BigInt::from(3))?;
    let l2 = atanh_bounds(ctx, &third, w)?;
    let mm = int(ctx, m)?;
    let ln2 = Bounds {
        lo: r_multiply(ctx, &two, &l2.lo)?,
        hi: r_multiply(ctx, &two, &l2.hi)?,
    };
    let scaled = if m >= 0 {
        Bounds {
            lo: r_multiply(ctx, &mm, &ln2.lo)?,
            hi: r_multiply(ctx, &mm, &ln2.hi)?,
        }
    } else {
        Bounds {
            lo: r_multiply(ctx, &mm, &ln2.hi)?,
            hi: r_multiply(ctx, &mm, &ln2.lo)?,
        }
    };
    let alo = r_multiply(ctx, &two, &a.lo)?;
    let ahi = r_multiply(ctx, &two, &a.hi)?;
    let lo = r_add(ctx, &scaled.lo, &alo)?;
    let hi = r_add(ctx, &scaled.hi, &ahi)?;
    Ok(Bounds {
        lo: down(ctx, &lo, bits)?,
        hi: up(ctx, &hi, bits)?,
    })
}

/// atan(1/k) by its alternating series: consecutive partial sums bracket the limit.
pub(super) fn atan_inverse_bounds(ctx: &mut Ctx, k: i64, w: u64) -> Res<Bounds> {
    let kb = BigInt::from(k);
    let k2 = imul(ctx, &kb, &kb)?;
    let stop = rational(ctx, BigInt::ONE, pow2(w))?;
    let mut n: i64 = 0;
    let mut power = kb;
    let mut previous;
    let mut sum = zero(ctx)?;
    loop {
        let d = imul(ctx, &BigInt::from(2 * n + 1), &power)?;
        let term = rational(ctx, BigInt::ONE, d)?;
        previous = sum.clone();
        sum = if n % 2 == 0 {
            r_add(ctx, &sum, &term)?
        } else {
            r_subtract(ctx, &sum, &term)?
        };
        if lt(ctx, &term, &stop)? && n > 0 {
            break;
        }
        power = imul(ctx, &power, &k2)?;
        n += 1;
    }
    let pair = [previous, sum];
    Ok(Bounds {
        lo: min(ctx, &pair)?,
        hi: max(ctx, &pair)?,
    })
}

/// π at precision ≥ bits, computed once per 64-bit step and context.
pub fn pi_bounds(ctx: &mut Ctx, bits: u64) -> Res<Bounds> {
    let step = bits.div_ceil(64) * 64;
    let cached = match ctx.pi_cache.get(&step) {
        Some((lo, hi)) => Bounds {
            lo: lo.clone(),
            hi: hi.clone(),
        },
        None => {
            let b = machin(ctx, step)?;
            ctx.pi_cache.insert(step, (b.lo.clone(), b.hi.clone()));
            b
        }
    };
    ctx.tick(1)?;
    Ok(Bounds {
        lo: down(ctx, &cached.lo, bits)?,
        hi: up(ctx, &cached.hi, bits)?,
    })
}

/// π = 16·atan(1/5) − 4·atan(1/239) (Machin).
pub(super) fn machin(ctx: &mut Ctx, bits: u64) -> Res<Bounds> {
    let w = bits + 8;
    let a = atan_inverse_bounds(ctx, 5, w)?;
    let b = atan_inverse_bounds(ctx, 239, w)?;
    let s = int(ctx, 16)?;
    let f = int(ctx, 4)?;
    let sa = r_multiply(ctx, &s, &a.lo)?;
    let fb = r_multiply(ctx, &f, &b.hi)?;
    let lo = r_subtract(ctx, &sa, &fb)?;
    let sa = r_multiply(ctx, &s, &a.hi)?;
    let fb = r_multiply(ctx, &f, &b.lo)?;
    let hi = r_subtract(ctx, &sa, &fb)?;
    Ok(Bounds {
        lo: down(ctx, &lo, bits)?,
        hi: up(ctx, &hi, bits)?,
    })
}

/// Bounds of u·eᵘ at a rational u.
pub(super) fn product_exp_bounds(ctx: &mut Ctx, u: &Rational, bits: u64) -> Res<Bounds> {
    let e = exp_bounds(ctx, u, bits + 8)?;
    let products = [r_multiply(ctx, u, &e.lo)?, r_multiply(ctx, u, &e.hi)?];
    let lo = min(ctx, &products)?;
    let hi = max(ctx, &products)?;
    Ok(Bounds {
        lo: down(ctx, &lo, bits + 8)?,
        hi: up(ctx, &hi, bits + 8)?,
    })
}

/// W_k(K) at a rational K inside the branch domain (W₀: K ≥ −1/e; W₋₁: −1/e ≤ K < 0, established by the caller):
/// Newton from a coarse certified bracket, then a certified tight bracket; bisection remains the fallback.
pub fn lambert_bounds(ctx: &mut Ctx, k: &Rational, branch: i8, bits: u64) -> Res<Bounds> {
    if k.num.is_zero() && branch == 0 {
        let z = zero(ctx)?;
        return Ok(point(&z));
    }
    if bits <= 24 {
        return bisect_lambert(ctx, k, branch, bits);
    }
    let coarse = bisect_lambert(ctx, k, branch, 16)?;
    let w = bits + 16;
    let two = int(ctx, 2)?;
    let s = r_add(ctx, &coarse.lo, &coarse.hi)?;
    let mut u = r_divide(ctx, &s, &two)?;
    let mut previous: Option<Rational> = None;
    loop {
        ctx.tick(1)?;
        let e = exp_bounds(ctx, &u, w)?;
        let es = r_add(ctx, &e.lo, &e.hi)?;
        let em = r_divide(ctx, &es, &two)?;
        let ue = r_multiply(ctx, &u, &em)?;
        let f = r_subtract(ctx, &ue, k)?;
        let one = int(ctx, 1)?;
        let u1 = r_add(ctx, &u, &one)?;
        let fp = r_multiply(ctx, &em, &u1)?;
        if fp.num.is_zero() {
            break;
        }
        let ratio = r_divide(ctx, &f, &fp)?;
        let step = r_abs(ctx, &ratio)?;
        // Stop when converged, or as soon as a step fails to contract (then certification decides).
        if let Some(p) = &previous
            && !lt(ctx, &step, p)?
        {
            break;
        }
        let next = r_subtract(ctx, &u, &ratio)?;
        u = down(ctx, &next, w)?;
        let tiny = rational(ctx, BigInt::ONE, pow2(bits + 4))?;
        if lt(ctx, &step, &tiny)? {
            break;
        }
        previous = Some(step);
    }
    let delta = rational(ctx, BigInt::ONE, pow2(bits + 1))?;
    let a = r_subtract(ctx, &u, &delta)?;
    let b = r_add(ctx, &u, &delta)?;
    let fa = product_exp_bounds(ctx, &a, w)?;
    let fb = product_exp_bounds(ctx, &b, w)?;
    // Increasing branch: f(a) ≤ K ≤ f(b); decreasing branch: f(a) ≥ K ≥ f(b).
    let certified = if branch == 0 {
        le(ctx, &fa.hi, k)? && le(ctx, k, &fb.lo)?
    } else {
        le(ctx, k, &fa.lo)? && le(ctx, &fb.hi, k)?
    };
    if certified {
        Ok(Bounds { lo: a, hi: b })
    } else {
        bisect_lambert(ctx, k, branch, bits)
    }
}

pub(super) fn bisect_lambert(ctx: &mut Ctx, k: &Rational, branch: i8, bits: u64) -> Res<Bounds> {
    if k.num.is_zero() && branch == 0 {
        let z = zero(ctx)?;
        return Ok(point(&z));
    }
    let minus_one = int(ctx, -1)?;
    let width = rational(ctx, BigInt::ONE, pow2(bits))?;
    let (mut a, mut b);
    if branch == 0 {
        a = minus_one;
        b = if k.num.is_negative() {
            zero(ctx)?
        } else {
            let one = int(ctx, 1)?;
            max(ctx, &[one, k.clone()])?
        };
    } else {
        b = minus_one;
        a = int(ctx, -2)?;
        let mut w = bits;
        loop {
            ctx.tick(1)?;
            let f = product_exp_bounds(ctx, &a, w)?;
            if le(ctx, k, &f.lo)? {
                break;
            }
            if lt(ctx, &f.hi, k)? {
                let two = int(ctx, 2)?;
                a = r_multiply(ctx, &a, &two)?;
            } else {
                w *= 2;
            }
        }
    }
    let mut w = bits;
    loop {
        let span = r_subtract(ctx, &b, &a)?;
        if !lt(ctx, &width, &span)? {
            break;
        }
        ctx.tick(1)?;
        let s = r_add(ctx, &a, &b)?;
        let two = int(ctx, 2)?;
        let mid = r_divide(ctx, &s, &two)?;
        let f = product_exp_bounds(ctx, &mid, w)?;
        // Increasing branch (W₀): f(mid) ≤ K ⇒ W ≥ mid. Decreasing branch (W₋₁): f(mid) ≥ K ⇒ W ≥ mid.
        let below = le(ctx, &f.hi, k)?;
        let above = le(ctx, k, &f.lo)?;
        if !below && !above {
            w *= 2;
            continue;
        }
        if if branch == 0 { below } else { above } {
            a = mid;
        } else {
            b = mid;
        }
    }
    Ok(Bounds { lo: a, hi: b })
}

// ---- trig ----

/// Σ tₖ for an alternating series whose terms decrease in absolute value (t₀ given, tₖ₊₁ = tₖ·factor(k)), to 2^−W.
pub(super) fn alternating_bounds(
    ctx: &mut Ctx,
    first: Rational,
    factor: &dyn Fn(&mut Ctx, i64) -> Res<Rational>,
    w: u64,
) -> Res<Bounds> {
    let stop = rational(ctx, BigInt::ONE, pow2(w))?;
    let unit = w + 8;
    let mut sum = zero(ctx)?;
    let mut term = first;
    let mut k: i64 = 0;
    loop {
        ctx.tick(1)?;
        sum = r_add(ctx, &sum, &term)?;
        let f = factor(ctx, k)?;
        let t = r_multiply(ctx, &term, &f)?;
        term = down(ctx, &t, unit)?;
        k += 1;
        let at = r_abs(ctx, &term)?;
        if lt(ctx, &at, &stop)? {
            break;
        }
    }
    let at = r_abs(ctx, &term)?;
    let units = rational(ctx, BigInt::from(2 * (k + 1)), pow2(unit))?;
    let slack = r_add(ctx, &at, &units)?;
    let lo = r_subtract(ctx, &sum, &slack)?;
    let hi = r_add(ctx, &sum, &slack)?;
    Ok(Bounds {
        lo: down(ctx, &lo, w)?,
        hi: up(ctx, &hi, w)?,
    })
}

/// sin y or cos y for a rational |y| ≤ 1, in fixed point with U = W + 16 fractional bits; the enclosure is the
/// fixed-point sum ± (2·terms + 8) units.
pub(super) fn trig_series(ctx: &mut Ctx, y: &Rational, sine: bool, w: u64) -> Res<Bounds> {
    let u = w + 16;
    let s = pow2(u);
    let ys = imul(ctx, &y.num, &s)?;
    let big_y = floor_div(&ys, &y.den);
    let y2 = imul(ctx, &big_y, &big_y)?.shr_floor(u);
    let mut term = if sine { big_y.clone() } else { s.clone() };
    let mut sum = BigInt::ZERO;
    let mut k: i64 = 0;
    let two = BigInt::from(2);
    loop {
        ctx.tick(1)?;
        sum = &sum + &term;
        let d = BigInt::from(if sine {
            (2 * k + 2) * (2 * k + 3)
        } else {
            (2 * k + 1) * (2 * k + 2)
        });
        let p = imul(ctx, &term, &y2)?;
        term = -(&p / &d.shl(u));
        k += 1;
        if term < two && term > -&two {
            break;
        }
    }
    let e = BigInt::from(2 * (k + 1) + 8);
    Ok(Bounds {
        lo: r_dyadic(ctx, &(&sum - &e), u)?,
        hi: r_dyadic(ctx, &(&sum + &e), u)?,
    })
}

pub(super) fn within_one(ctx: &mut Ctx, y: &Rational) -> Res<bool> {
    let a = r_abs(ctx, y)?;
    let one = int(ctx, 1)?;
    le(ctx, &a, &one)
}

pub(super) fn sin_small(ctx: &mut Ctx, y: &Rational, w: u64) -> Res<Bounds> {
    if within_one(ctx, y)? {
        return trig_series(ctx, y, true, w);
    }
    let yy = r_multiply(ctx, y, y)?;
    let y2 = r_negate(ctx, &yy)?;
    alternating_bounds(
        ctx,
        y.clone(),
        &|ctx, k| {
            let d = int(ctx, (2 * k + 2) * (2 * k + 3))?;
            r_divide(ctx, &y2, &d)
        },
        w,
    )
}

pub(super) fn cos_small(ctx: &mut Ctx, y: &Rational, w: u64) -> Res<Bounds> {
    if within_one(ctx, y)? {
        return trig_series(ctx, y, false, w);
    }
    let yy = r_multiply(ctx, y, y)?;
    let y2 = r_negate(ctx, &yy)?;
    let one = int(ctx, 1)?;
    alternating_bounds(
        ctx,
        one,
        &|ctx, k| {
            let d = int(ctx, (2 * k + 1) * (2 * k + 2))?;
            r_divide(ctx, &y2, &d)
        },
        w,
    )
}

/// q = n·π/2 + r with |r| < 1: the integer n and an enclosure of r.
pub(super) fn quarter_turns(ctx: &mut Ctx, q: &Rational, w: u64) -> Res<(BigInt, Bounds)> {
    let extra = bit_diff(&q.num, &q.den).max(0) as u64 + 8;
    let pi = pi_bounds(ctx, w + extra)?;
    let two = int(ctx, 2)?;
    let half = Bounds {
        lo: r_divide(ctx, &pi.lo, &two)?,
        hi: r_divide(ctx, &pi.hi, &two)?,
    };
    let t = r_divide(ctx, q, &half.lo)?;
    let two_b = BigInt::from(2);
    let tn = imul(ctx, &two_b, &t.num)?;
    let td = imul(ctx, &two_b, &t.den)?;
    let n = floor_div(&(&tn + &t.den), &td);
    let nn = rational(ctx, n.clone(), BigInt::ONE)?;
    let nl = r_multiply(ctx, &nn, &half.lo)?;
    let a = r_subtract(ctx, q, &nl)?;
    let nh = r_multiply(ctx, &nn, &half.hi)?;
    let b = r_subtract(ctx, q, &nh)?;
    let pair = [a, b];
    Ok((
        n,
        Bounds {
            lo: min(ctx, &pair)?,
            hi: max(ctx, &pair)?,
        },
    ))
}

pub(super) fn neg_bounds(ctx: &mut Ctx, b: &Bounds) -> Res<Bounds> {
    Ok(Bounds {
        lo: r_negate(ctx, &b.hi)?,
        hi: r_negate(ctx, &b.lo)?,
    })
}

/// sin or cos at a rational point.
pub fn sin_cos_bounds(ctx: &mut Ctx, sine: bool, q: &Rational, bits: u64) -> Res<Bounds> {
    if q.num.is_zero() {
        let v = if sine { zero(ctx)? } else { int(ctx, 1)? };
        return Ok(point(&v));
    }
    // A point with a long denominator: sin and cos are 1-Lipschitz, so the value at the rounded point, widened by
    // the rounding distance, bounds it at the same accuracy with short arithmetic.
    if bit_length(&q.den) > bits + 48 {
        let p = down(ctx, q, bits + 24)?;
        let delta = rational(ctx, BigInt::ONE, pow2(bits + 24))?;
        let b = sin_cos_bounds(ctx, sine, &p, bits + 8)?;
        let lo = r_subtract(ctx, &b.lo, &delta)?;
        let hi = r_add(ctx, &b.hi, &delta)?;
        return Ok(Bounds {
            lo: down(ctx, &lo, bits)?,
            hi: up(ctx, &hi, bits)?,
        });
    }
    let w = bits + 16;
    let (n, r) = quarter_turns(ctx, q, w)?;
    // sin is increasing on [−1, 1]; cos has its maximum 1 at 0.
    let sin_r = Bounds {
        lo: sin_small(ctx, &r.lo, w)?.lo,
        hi: sin_small(ctx, &r.hi, w)?.hi,
    };
    let cl = cos_small(ctx, &r.lo, w)?;
    let ch = cos_small(ctx, &r.hi, w)?;
    let cos_r = if !r.lo.num.is_negative() {
        Bounds { lo: ch.lo, hi: cl.hi }
    } else if !r.hi.num.is_positive() {
        Bounds { lo: cl.lo, hi: ch.hi }
    } else {
        Bounds {
            lo: min(ctx, &[cl.lo, ch.lo])?,
            hi: int(ctx, 1)?,
        }
    };
    // sin(r + n·π/2) and cos(r + n·π/2) by the quadrant n mod 4.
    let four = BigInt::from(4);
    let quadrant = ((&n % &four) + &four) % &four;
    let m = (quadrant.to_i64().unwrap_or(0) + if sine { 0 } else { 1 }) % 4;
    let b = match m {
        0 => sin_r,
        1 => cos_r,
        2 => neg_bounds(ctx, &sin_r)?,
        _ => neg_bounds(ctx, &cos_r)?,
    };
    Ok(Bounds {
        lo: down(ctx, &b.lo, bits)?,
        hi: up(ctx, &b.hi, bits)?,
    })
}

/// atan at a rational point: odd; π/2 − atan(1/q) above 1; Euler's series below.
pub fn atan_bounds(ctx: &mut Ctx, q: &Rational, bits: u64) -> Res<Bounds> {
    if q.num.is_zero() {
        let z = zero(ctx)?;
        return Ok(point(&z));
    }
    if q.num.is_negative() {
        let nq = r_negate(ctx, q)?;
        let b = atan_bounds(ctx, &nq, bits)?;
        return neg_bounds(ctx, &b);
    }
    let w = bits + 16;
    // A point with a long denominator: atan is increasing and 1-Lipschitz, so the point rounded outward bounds it.
    if bit_length(&q.den) > w + 32 {
        let dq = down(ctx, q, w + 8)?;
        let uq = up(ctx, q, w + 8)?;
        return Ok(Bounds {
            lo: atan_bounds(ctx, &dq, bits)?.lo,
            hi: atan_bounds(ctx, &uq, bits)?.hi,
        });
    }
    let one = int(ctx, 1)?;
    if lt(ctx, &one, q)? {
        let inv = r_divide(ctx, &one, q)?;
        let inner = atan_bounds(ctx, &inv, w)?;
        let pi = pi_bounds(ctx, w)?;
        let two = int(ctx, 2)?;
        let pl = r_divide(ctx, &pi.lo, &two)?;
        let lo = r_subtract(ctx, &pl, &inner.hi)?;
        let ph = r_divide(ctx, &pi.hi, &two)?;
        let hi = r_subtract(ctx, &ph, &inner.lo)?;
        return Ok(Bounds {
            lo: down(ctx, &lo, bits)?,
            hi: up(ctx, &hi, bits)?,
        });
    }
    let q2 = r_multiply(ctx, q, q)?;
    let d = r_add(ctx, &one, &q2)?;
    let y = r_divide(ctx, &q2, &d)?;
    let t0 = r_divide(ctx, q, &d)?;
    // Fixed point: a lower chain (floors) and an upper chain (ceilings) bracket the true terms by induction.
    let unit = w + 8;
    let s = pow2(unit);
    let stop = BigInt::from(256);
    let floor_s = |r: &Rational| floor_div(&(&r.num * &s), &r.den);
    let ceil_s = |r: &Rational| -floor_div(&(&(-&r.num) * &s), &r.den);
    let yd = floor_s(&y);
    let yu = ceil_s(&y);
    let mut td = floor_s(&t0);
    let mut tu = ceil_s(&t0);
    let mut sum_d = BigInt::ZERO;
    let mut sum_u = BigInt::ZERO;
    let mut k = BigInt::ZERO;
    let two = BigInt::from(2);
    let three = BigInt::from(3);
    loop {
        ctx.tick(1)?;
        sum_d = &sum_d + &td;
        sum_u = &sum_u + &tu;
        let num = &(&td * &yd) * &(&(&two * &k) + &two);
        let den = &(&(&two * &k) + &three) * &s;
        td = floor_div(&num, &den);
        let num = &(&tu * &yu) * &(&(&two * &k) + &two);
        tu = -floor_div(&(-num), &den);
        k = &k + &BigInt::ONE;
        if tu < stop {
            break;
        }
    }
    // The terms decrease with ratio ≤ y ≤ 1/2 (+ one unit): the tail is below three times the first omitted term.
    let lo = rational(ctx, sum_d, s.clone())?;
    let hi = rational(ctx, &(&sum_u + &(&three * &tu)) + &BigInt::ONE, s)?;
    Ok(Bounds {
        lo: down(ctx, &lo, bits)?,
        hi: up(ctx, &hi, bits)?,
    })
}

/// asin at a rational point of [−1, 1]: ±π/2 at the ends, else 2·atan(q/(1 + √(1 − q²))).
pub fn asin_bounds(ctx: &mut Ctx, q: &Rational, bits: u64) -> Res<Bounds> {
    let w = bits + 16;
    let one = int(ctx, 1)?;
    let two = int(ctx, 2)?;
    let aq = r_abs(ctx, q)?;
    if aq.num == aq.den {
        let pi = pi_bounds(ctx, w)?;
        let h = Bounds {
            lo: r_divide(ctx, &pi.lo, &two)?,
            hi: r_divide(ctx, &pi.hi, &two)?,
        };
        if q.num.is_positive() {
            return Ok(Bounds {
                lo: down(ctx, &h.lo, bits)?,
                hi: up(ctx, &h.hi, bits)?,
            });
        }
        let nlo = r_negate(ctx, &h.hi)?;
        let nhi = r_negate(ctx, &h.lo)?;
        return Ok(Bounds {
            lo: down(ctx, &nlo, bits)?,
            hi: up(ctx, &nhi, bits)?,
        });
    }
    // A point with a long denominator inside (−1, 1): outward-rounded points (clamped to [−1, 1]) bound it.
    if bit_length(&q.den) > w + 32 {
        let minus_one = r_negate(ctx, &one)?;
        let clamp = |ctx: &mut Ctx, r: Rational| -> Res<Rational> {
            Ok(if lt(ctx, &one, &r)? {
                one.clone()
            } else if lt(ctx, &r, &minus_one)? {
                minus_one.clone()
            } else {
                r
            })
        };
        let dq = down(ctx, q, w + 16)?;
        let a = clamp(ctx, dq)?;
        let uq = up(ctx, q, w + 16)?;
        let b = clamp(ctx, uq)?;
        return Ok(Bounds {
            lo: asin_bounds(ctx, &a, bits)?.lo,
            hi: asin_bounds(ctx, &b, bits)?.hi,
        });
    }
    let qq = r_multiply(ctx, q, q)?;
    let rest = r_subtract(ctx, &one, &qq)?;
    let s = root_bounds(ctx, &rest, 2, w)?;
    let sh = r_add(ctx, &one, &s.hi)?;
    let a = r_divide(ctx, q, &sh)?;
    let sl = r_add(ctx, &one, &s.lo)?;
    let b = r_divide(ctx, q, &sl)?;
    let lo_arg = min(ctx, &[a.clone(), b.clone()])?;
    let hi_arg = max(ctx, &[a, b])?;
    let lo = atan_bounds(ctx, &lo_arg, w)?.lo;
    let hi = atan_bounds(ctx, &hi_arg, w)?.hi;
    let lo2 = r_multiply(ctx, &two, &lo)?;
    let hi2 = r_multiply(ctx, &two, &hi)?;
    Ok(Bounds {
        lo: down(ctx, &lo2, bits)?,
        hi: up(ctx, &hi2, bits)?,
    })
}

/// sin or cos over an interval: endpoint values, plus ±1 wherever an extremum k·π/2 may lie inside.
pub fn sin_cos_box(ctx: &mut Ctx, sine: bool, a: &Bounds, bits: u64) -> Res<Bounds> {
    if r_subtract(ctx, &a.hi, &a.lo)?.num.is_zero() {
        return sin_cos_bounds(ctx, sine, &a.lo, bits);
    }
    let one = int(ctx, 1)?;
    let minus_one = int(ctx, -1)?;
    let four = int(ctx, 4)?;
    let span = r_subtract(ctx, &a.hi, &a.lo)?;
    if lt(ctx, &four, &span)? {
        return Ok(Bounds { lo: minus_one, hi: one });
    }
    let mut values = vec![
        sin_cos_bounds(ctx, sine, &a.lo, bits)?,
        sin_cos_bounds(ctx, sine, &a.hi, bits)?,
    ];
    let pi = pi_bounds(ctx, bits + 8)?;
    let two = int(ctx, 2)?;
    let mut ratios = Vec::new();
    for x in [&a.lo, &a.hi] {
        let tx = r_multiply(ctx, &two, x)?;
        ratios.push(r_divide(ctx, &tx, &pi.lo)?);
        ratios.push(r_divide(ctx, &tx, &pi.hi)?);
    }
    let rmin = min(ctx, &ratios)?;
    let rmax = max(ctx, &ratios)?;
    let from = floor_div(&rmin.num, &rmin.den);
    let to = -floor_div(&(-&rmax.num), &rmax.den);
    let mut m = from;
    let four_b = BigInt::from(4);
    while m <= to {
        ctx.tick(1)?;
        // Only where m·π/2 may lie inside the interval.
        let mm = rational(ctx, m.clone(), BigInt::ONE)?;
        let e0 = r_multiply(ctx, &mm, &pi.lo)?;
        let e1 = r_multiply(ctx, &mm, &pi.hi)?;
        let ends = [r_divide(ctx, &e0, &two)?, r_divide(ctx, &e1, &two)?];
        let emin = min(ctx, &ends)?;
        let emax = max(ctx, &ends)?;
        if !(lt(ctx, &a.hi, &emin)? || lt(ctx, &emax, &a.lo)?) {
            let r = (((&m % &four_b) + &four_b) % &four_b).to_i64().unwrap_or(0);
            // sin peaks at m ≡ 1 (+1) and m ≡ 3 (−1); cos at m ≡ 0 (+1) and m ≡ 2 (−1), with x = m·π/2.
            if sine && r % 2 == 1 {
                values.push(point(if r == 1 { &one } else { &minus_one }));
            }
            if !sine && r % 2 == 0 {
                values.push(point(if r == 0 { &one } else { &minus_one }));
            }
        }
        m = &m + &BigInt::ONE;
    }
    let los: Vec<Rational> = values.iter().map(|v| v.lo.clone()).collect();
    let his: Vec<Rational> = values.iter().map(|v| v.hi.clone()).collect();
    Ok(Bounds {
        lo: min(ctx, &los)?,
        hi: max(ctx, &his)?,
    })
}

/// sin or cos of q·π for a rational q.
pub fn pi_multiple_bounds(ctx: &mut Ctx, sine: bool, q: &Rational, bits: u64) -> Res<Bounds> {
    let pi = pi_bounds(ctx, bits + bit_diff(&q.num, &q.den).max(0) as u64 + 16)?;
    let ends = [r_multiply(ctx, q, &pi.lo)?, r_multiply(ctx, q, &pi.hi)?];
    let b = Bounds {
        lo: min(ctx, &ends)?,
        hi: max(ctx, &ends)?,
    };
    sin_cos_box(ctx, sine, &b, bits)
}

pub(super) fn trig_box(ctx: &mut Ctx, f: Func, a: &Box, bits: u64) -> Res<Boxed> {
    let one = int(ctx, 1)?;
    let minus_one = int(ctx, -1)?;
    Ok(match f {
        Func::Sin | Func::Cos => Ok(sin_cos_box(ctx, f == Func::Sin, a, bits)?),
        Func::Tan => {
            let s = sin_cos_box(ctx, true, a, bits + 8)?;
            let c0 = sin_cos_box(ctx, false, a, bits + 8)?;
            match box_inverse(ctx, &c0, bits + 8)? {
                Inverse::Zero => Err(Enclosed::Undefined("tan at a pole".into())),
                Inverse::Unknown => Err(Enclosed::Unknown),
                Inverse::Box(c) => Ok(box_mul(ctx, &s, &c, bits)?),
            }
        }
        Func::Atan => Ok(Bounds {
            lo: atan_bounds(ctx, &a.lo, bits)?.lo,
            hi: atan_bounds(ctx, &a.hi, bits)?.hi,
        }),
        Func::Asin | Func::Acos => {
            if lt(ctx, &a.hi, &minus_one)? || lt(ctx, &one, &a.lo)? {
                return Ok(Err(Enclosed::Undefined(format!("{} outside [−1, 1]", f.name()))));
            }
            if lt(ctx, &a.lo, &minus_one)? || lt(ctx, &one, &a.hi)? {
                return Ok(Err(Enclosed::Unknown));
            }
            let s = Bounds {
                lo: asin_bounds(ctx, &a.lo, bits + 8)?.lo,
                hi: asin_bounds(ctx, &a.hi, bits + 8)?.hi,
            };
            if f == Func::Asin {
                return Ok(Ok(Bounds {
                    lo: down(ctx, &s.lo, bits)?,
                    hi: up(ctx, &s.hi, bits)?,
                }));
            }
            let pi = pi_bounds(ctx, bits + 8)?;
            let two = int(ctx, 2)?;
            let pl = r_divide(ctx, &pi.lo, &two)?;
            let lo = r_subtract(ctx, &pl, &s.hi)?;
            let ph = r_divide(ctx, &pi.hi, &two)?;
            let hi = r_subtract(ctx, &ph, &s.lo)?;
            Ok(Bounds {
                lo: down(ctx, &lo, bits)?,
                hi: up(ctx, &hi, bits)?,
            })
        }
        _ => Err(Enclosed::Unsupported(format!("{} is not enclosed", f.name()))),
    })
}

/// Exact integer roots are used for small root indices; beyond this crossover exp(x·log b) is cheaper.
pub(super) const ROOT_CROSSOVER: i64 = 64;

/// Floor and ceiling bounds of r^(1/q) for r ≥ 0, q ≥ 2, at `bits` (exact integer roots).
pub fn root_bounds(ctx: &mut Ctx, r: &Rational, q: u64, bits: u64) -> Res<Bounds> {
    if r.num.is_zero() {
        let z = zero(ctx)?;
        return Ok(point(&z));
    }
    let scale = pow2(bits);
    let dp = ipow(ctx, &r.den, q - 1)?;
    let nd = imul(ctx, &r.num, &dp)?;
    let sp = ipow(ctx, &scale, q)?;
    let radicand = imul(ctx, &nd, &sp)?;
    let f = iroot(ctx, &radicand, q)?;
    let den = imul(ctx, &r.den, &scale)?;
    Ok(Bounds {
        lo: rational(ctx, f.clone(), den.clone())?,
        hi: rational(ctx, &f + &BigInt::ONE, den)?,
    })
}
