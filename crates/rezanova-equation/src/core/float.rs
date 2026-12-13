// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Correctly rounded double-precision functions, our own code on big integers (no TypeScript twin; user decision
//! 2026-12-07, `docs/architecture/equation/w0c1-port-spec.md` §1).
//!
//! TypeScript seeds complex root isolation (`algebraic/complex-roots.ts`) and certified numerics with the platform's
//! `Math.sin`, `Math.cos`, `Math.log2` and `2 ** y`, and the systems solver's Newton guesses (`numeric/floats.ts`,
//! W0C-1 PORT4) with `Math.exp`, `log`, `tan`, `asin`, `acos`, `atan` and `pow`. The proofs are exact, but the disk
//! or box an answer shows depends on the guess's last bits. Here each function returns the double nearest to the
//! exact value (ties to even: only `pow` can meet one, and it computes such values exactly), so the result is the
//! same natively and in WebAssembly, whatever the platform's libm does. V8 returns the same double for every input the corpus gives (checked by the PORT1
//! vectors); an input where it does not is logged in the specification's §9.
//!
//! Method (Ziv's strategy): evaluate in fixed point with a rigorous error bound at `w` bits, round both ends of the
//! enclosing interval to the nearest double, and double `w` until they agree. The value is never a tie, so the loop
//! ends. The helpers `js_round`, `js_max` and the conversions follow JavaScript's `Math.round`, `Math.max`,
//! `Number(bigint)` and `BigInt(number)` exactly.
//!
//! These guesses are not metered: TypeScript does not charge them either, and they are bounded by the double's
//! precision, not by the problem.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::{BigInt, Round};

/// A function this module computes, for the recorded table of V8's own values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Function {
    /// `sin`.
    Sin,
    /// `cos`.
    Cos,
    /// `log2`.
    Log2,
    /// `2^y`.
    Exp2,
    /// `exp`.
    Exp,
    /// `log` (natural).
    Log,
    /// `tan`.
    Tan,
    /// `asin`.
    Asin,
    /// `acos`.
    Acos,
    /// `atan`.
    Atan,
    /// `pow(x, y)`, the only function of two arguments.
    Pow,
}

/// A recorded call: the function and the bits of its arguments (the second is 0 for one argument).
pub type Call = (Function, u64, u64);

thread_local! {
    /// The vectors harness's table of the recorded values, by function and argument bits. Empty in the product.
    static OVERRIDES: RefCell<BTreeMap<Call, f64>> = const { RefCell::new(BTreeMap::new()) };
}

/// Runs `f` with the recorded values for these arguments (the vectors harness only): a vector replayed with the
/// recorded guesses must match byte for byte, whatever the recording platform rounded.
pub fn with_recorded_values<R>(table: BTreeMap<Call, f64>, f: impl FnOnce() -> R) -> R {
    OVERRIDES.with(|o| *o.borrow_mut() = table);
    let out = f();
    OVERRIDES.with(|o| o.borrow_mut().clear());
    out
}

fn recorded_value(f: Function, x: f64) -> Option<f64> {
    recorded_value2(f, x, 0)
}

fn recorded_value2(f: Function, x: f64, y: u64) -> Option<f64> {
    OVERRIDES.with(|o| {
        let table = o.borrow();
        if table.is_empty() {
            None
        } else {
            table.get(&(f, x.to_bits(), y)).copied()
        }
    })
}

/// A fixed-point ball at scale `2^-s`: the value lies in `[(v − e)·2^-s, (v + e)·2^-s]`.
#[derive(Clone, Debug)]
struct Ball {
    v: BigInt,
    e: BigInt,
}

fn shr_ceil(x: &BigInt, k: u64) -> BigInt {
    // ⌈x / 2^k⌉ for x ≥ 0.
    (x + &(BigInt::ONE.shl(k) - BigInt::ONE)).shr_floor(k)
}

impl Ball {
    fn exact(v: BigInt) -> Ball {
        Ball { v, e: BigInt::ZERO }
    }

    fn int(k: i64, s: u64) -> Ball {
        Ball::exact(BigInt::from(k).shl(s))
    }

    fn add(&self, o: &Ball) -> Ball {
        Ball {
            v: &self.v + &o.v,
            e: &self.e + &o.e,
        }
    }

    fn sub(&self, o: &Ball) -> Ball {
        Ball {
            v: &self.v - &o.v,
            e: &self.e + &o.e,
        }
    }

    fn neg(&self) -> Ball {
        Ball {
            v: -&self.v,
            e: self.e.clone(),
        }
    }

    fn mul(&self, o: &Ball, s: u64) -> Ball {
        let v = (&self.v * &o.v).shr_floor(s);
        let spread = &(&(&self.v.abs() * &o.e) + &(&o.v.abs() * &self.e)) + &(&self.e * &o.e);
        Ball {
            v,
            e: &shr_ceil(&spread, s) + &BigInt::ONE,
        }
    }

    fn div_small(&self, k: u64) -> Ball {
        let kb = BigInt::from(k);
        Ball {
            v: self.v.div_rem_floor(&kb).0,
            e: &(&self.e + &(&kb - &BigInt::ONE)).div_rem_floor(&kb).0 + &BigInt::ONE,
        }
    }

    fn mul_int(&self, k: &BigInt) -> Ball {
        Ball {
            v: &self.v * k,
            e: &self.e * &k.abs(),
        }
    }

    /// `self / o` for `o.v > o.e ≥ 0`.
    fn div(&self, o: &Ball, s: u64) -> Ball {
        debug_assert!(o.v > o.e);
        let v = self.v.shl(s).div_rem_floor(&o.v).0;
        let num = (&(&self.e * &o.v) + &(&self.v.abs() * &o.e)).shl(s);
        let den = &o.v * &(&o.v - &o.e);
        let e = &(&num + &(&den - &BigInt::ONE)).div_rem_floor(&den).0 + &BigInt::ONE;
        Ball { v, e }
    }

    /// The same ball at a coarser scale `2^-(s − k)`.
    fn coarsen(&self, k: u64) -> Ball {
        Ball {
            v: self.v.shr_floor(k),
            e: &shr_ceil(&self.e, k) + &BigInt::ONE,
        }
    }

    /// The double nearest to every point of the ball scaled by `2^(shift − s)`, if they all round alike.
    fn round(&self, s: u64, shift: i64) -> Option<f64> {
        let exp = shift - s as i64;
        let lo = (&self.v - &self.e).to_f64_scaled(exp, false, Round::Nearest)?;
        let hi = (&self.v + &self.e).to_f64_scaled(exp, false, Round::Nearest)?;
        (lo.to_bits() == hi.to_bits()).then_some(lo)
    }
}

/// `x = m·2^ex` exactly, with `m` an integer (`x` finite).
fn dyadic(x: f64) -> (BigInt, i64) {
    let bits = x.to_bits();
    let negative = bits >> 63 == 1;
    let exp_field = ((bits >> 52) & 0x7FF) as i64;
    let frac = bits & ((1 << 52) - 1);
    let (m, e) = if exp_field == 0 {
        (frac, -1074)
    } else {
        (frac | (1 << 52), exp_field - 1075)
    };
    let m = BigInt::from(m);
    (if negative { -m } else { m }, e)
}

/// The exact value `m·2^ex` as a ball at scale `2^-s` (exact when it fits, else floored with error 1).
fn ball_of(m: &BigInt, ex: i64, s: u64) -> Ball {
    let at = ex + s as i64;
    if at >= 0 {
        Ball::exact(m.shl(at as u64))
    } else {
        Ball {
            v: m.shr_floor((-at) as u64),
            e: BigInt::ONE,
        }
    }
}

/// `atan(1/n)` at scale `2^-s` by its alternating series.
fn atan_inv(n: u64, s: u64) -> Ball {
    let nb = BigInt::from(n);
    let n2 = BigInt::from(n * n);
    let mut p = BigInt::ONE.shl(s).div_rem_floor(&nb).0;
    let (mut sum, mut j) = (BigInt::ZERO, 0u64);
    while !p.is_zero() {
        let t = p.div_rem_floor(&BigInt::from(2 * j + 1)).0;
        sum = if j % 2 == 0 { &sum + &t } else { &sum - &t };
        p = p.div_rem_floor(&n2).0;
        j += 1;
    }
    // Each power is within 2 units, each term within 3, and the omitted tail is below the first omitted term.
    Ball {
        v: sum,
        e: BigInt::from(3 * (j + 2)),
    }
}

/// π at scale `2^-s` (Machin: π = 16·atan(1/5) − 4·atan(1/239)).
fn pi(s: u64) -> Ball {
    atan_inv(5, s)
        .mul_int(&BigInt::from(16))
        .sub(&atan_inv(239, s).mul_int(&BigInt::from(4)))
}

/// `sin r` and `cos r` for `|r| ≤ 1` at scale `2^-s`, by their Taylor series.
fn sin_cos_series(r: &Ball, s: u64, want_sin: bool) -> Ball {
    let r2 = r.mul(r, s);
    let (mut term, mut k) = if want_sin {
        (r.clone(), 1u64)
    } else {
        (Ball::int(1, s), 0u64)
    };
    let mut sum = term.clone();
    let mut negative = true;
    loop {
        term = term.mul(&r2, s).div_small((k + 1) * (k + 2));
        k += 2;
        sum = if negative { sum.sub(&term) } else { sum.add(&term) };
        negative = !negative;
        if term.v.abs() <= BigInt::ONE {
            // The series alternates with shrinking terms: the tail is below the last term's bound.
            sum.e = &sum.e + &(&term.e + &BigInt::from(2));
            return sum;
        }
    }
}

/// `sin x` or `cos x` for a nonzero finite `x = m·2^ex` as a ball at the returned scale, evaluated at `w` bits.
fn sin_cos_ball(m: &BigInt, ex: i64, w: u64, want_sin: bool) -> (Ball, u64) {
    let lead = ex + m.bit_len() as i64;
    // Reduce by q·π/2 with π at enough bits for q's size, then evaluate at w + 16 bits.
    let wp = w + lead.max(0) as u64 + 32;
    let p = pi(wp);
    let xb = ball_of(m, ex, wp);
    // q = round(2x/π).
    let q = (&xb.v.shl(2) + &p.v).div_rem_floor(&p.v.shl(1)).0;
    // r = x − q·π/2 at scale 2^-(wp+1).
    let r = Ball {
        v: &xb.v.shl(1) - &(&q * &p.v),
        e: &xb.e.shl(1) + &(&q.abs() * &p.e),
    };
    let s = w + 16;
    let r = r.coarsen(wp + 1 - s);
    let (use_sin, negate) = match (want_sin, q.rem_euclid_small(4)) {
        (true, 0) => (true, false),
        (true, 1) => (false, false),
        (true, 2) => (true, true),
        (true, _) => (false, true),
        (false, 0) => (false, false),
        (false, 1) => (true, true),
        (false, 2) => (false, true),
        (false, _) => (true, false),
    };
    let value = sin_cos_series(&r, s, use_sin);
    (if negate { value.neg() } else { value }, s)
}

fn sin_or_cos(x: f64, want_sin: bool) -> f64 {
    if !x.is_finite() {
        return f64::NAN;
    }
    if x == 0.0 {
        return if want_sin { x } else { 1.0 };
    }
    let (m, ex) = dyadic(x);
    let lead = ex + m.bit_len() as i64;
    let mut w: u64 = 128 + (-lead).max(0) as u64;
    loop {
        let (value, s) = sin_cos_ball(&m, ex, w, want_sin);
        if let Some(d) = value.round(s, 0) {
            return d;
        }
        w *= 2;
    }
}

/// `sin x`, correctly rounded.
pub fn sin(x: f64) -> f64 {
    recorded_value(Function::Sin, x).unwrap_or_else(|| sin_or_cos(x, true))
}

/// `cos x`, correctly rounded.
pub fn cos(x: f64) -> f64 {
    recorded_value(Function::Cos, x).unwrap_or_else(|| sin_or_cos(x, false))
}

/// `2·atanh(t)` for `0 ≤ t ≤ 1/3`, at scale `2^-s`.
fn two_atanh(t: &Ball, s: u64) -> Ball {
    let t2 = t.mul(t, s);
    let mut power = t.clone();
    let mut sum = t.clone();
    let mut j = 1u64;
    loop {
        power = power.mul(&t2, s);
        let term = power.div_small(2 * j + 1);
        sum = sum.add(&term);
        j += 1;
        if power.v.abs() <= BigInt::ONE {
            // Tail ≤ power·Σ t^(2i) ≤ 9/8 of the last power's bound.
            sum.e = &sum.e + &(&power.e + &BigInt::from(2)).shl(1);
            return sum.mul_int(&BigInt::from(2));
        }
    }
}

/// `log2 x`, correctly rounded (`x > 0` finite; JavaScript's results for the other inputs).
pub fn log2(x: f64) -> f64 {
    if let Some(y) = recorded_value(Function::Log2, x) {
        return y;
    }
    if x.is_nan() || x < 0.0 {
        return f64::NAN;
    }
    if x == 0.0 {
        return f64::NEG_INFINITY;
    }
    if x.is_infinite() {
        return f64::INFINITY;
    }
    let (m, ex) = dyadic(x);
    let tz = m.trailing_zeros().unwrap_or(0);
    let (m, ex) = (m.shr_floor(tz), ex + tz as i64);
    if m.is_one() {
        return ex as f64;
    }
    let mut s: u64 = 128;
    loop {
        let value = log2_ball(&m, ex, s);
        if let Some(d) = value.round(s, 0) {
            return d;
        }
        s *= 2;
    }
}

/// `log2 x` for `x = m·2^ex`, `m` odd and not 1, as a ball at scale `2^-s`.
fn log2_ball(m: &BigInt, ex: i64, s: u64) -> Ball {
    // x = 2^k·y with 1 < y < 2.
    let k = ex + m.bit_len() as i64 - 1;
    let y = ball_of(m, ex - k, s);
    let one = Ball::int(1, s);
    let t = y.sub(&one).div(&y.add(&one), s);
    let ln_y = two_atanh(&t, s);
    ln_y.div(&ln2(s), s).add(&Ball::int(k, s))
}

fn ln2(s: u64) -> Ball {
    let third = Ball {
        v: BigInt::ONE.shl(s).div_rem_floor(&BigInt::from(3)).0,
        e: BigInt::ONE,
    };
    two_atanh(&third, s)
}

/// `2^y`, correctly rounded (JavaScript's `2 ** y`).
pub fn exp2(y: f64) -> f64 {
    if let Some(v) = recorded_value(Function::Exp2, y) {
        return v;
    }
    if y.is_nan() {
        return f64::NAN;
    }
    if y.is_infinite() {
        return if y > 0.0 { f64::INFINITY } else { 0.0 };
    }
    let n = y.floor();
    if n == y {
        // An exact power of two, rounded once (overflow to ∞, underflow to 0 or a subnormal).
        let e = n.clamp(-1_200_000.0, 1_200_000.0) as i64;
        return BigInt::ONE.to_f64_scaled(e, false, Round::Nearest).unwrap_or(0.0);
    }
    let (m, ex) = dyadic(y - n);
    let n = n.clamp(-1_200_000.0, 1_200_000.0) as i64;
    let mut s: u64 = 128;
    loop {
        if let Some(d) = exp2_fraction_ball(&m, ex, s).round(s, n) {
            return d;
        }
        s *= 2;
    }
}

/// `2^f` for the fraction `0 < f = m·2^ex < 1`, as a ball at scale `2^-s`.
fn exp2_fraction_ball(m: &BigInt, ex: i64, s: u64) -> Ball {
    let z = ball_of(m, ex, s).mul(&ln2(s), s);
    // exp(z) for 0 < z < ln 2.
    let mut term = Ball::int(1, s);
    let mut sum = term.clone();
    let mut k = 1u64;
    loop {
        term = term.mul(&z, s).div_small(k);
        sum = sum.add(&term);
        k += 1;
        if term.v.abs() <= BigInt::ONE {
            sum.e = &sum.e + &(&term.e + &BigInt::from(2)).shl(1);
            return sum;
        }
    }
}

/// `ln x` for `x = m·2^ex > 0` (`m > 0`), as a ball at scale `2^-s`.
fn ln_ball(m: &BigInt, ex: i64, s: u64) -> Ball {
    // x = 2^k·y with 1 ≤ y < 2, so 0 ≤ t = (y − 1)/(y + 1) < 1/3 and ln y = 2·atanh t.
    let k = ex + m.bit_len() as i64 - 1;
    let y = ball_of(m, ex - k, s);
    let one = Ball::int(1, s);
    let t = y.sub(&one).div(&y.add(&one), s);
    two_atanh(&t, s).add(&ln2(s).mul_int(&BigInt::from(k)))
}

/// `exp z` for a ball `z` at scale `2^-s` (|z| below about 750): a ball at scale `2^-s` and the binary shift `q`
/// with exp z = 2^q·(the ball).
fn exp_ball(z: &Ball, s: u64) -> (Ball, i64) {
    let l2 = ln2(s);
    // q = round(z / ln 2), then r = z − q·ln 2 with |r| ≤ ln 2 / 2 plus the error.
    let q = (&z.v.shl(1) + &l2.v).div_rem_floor(&l2.v.shl(1)).0;
    let r = z.sub(&l2.mul_int(&q));
    let mut term = Ball::int(1, s);
    let mut sum = term.clone();
    let mut k = 1u64;
    loop {
        term = term.mul(&r, s).div_small(k);
        sum = sum.add(&term);
        k += 1;
        if term.v.abs() <= BigInt::ONE {
            // Later terms shrink by at least half each: the tail is below twice the last term's bound.
            sum.e = &sum.e + &(&term.e + &BigInt::from(2)).shl(1);
            let q = q.to_i64().expect("a small binary exponent");
            return (sum, q);
        }
    }
}

/// `e^x`, correctly rounded (JavaScript's `Math.exp`).
pub fn exp(x: f64) -> f64 {
    if let Some(v) = recorded_value(Function::Exp, x) {
        return v;
    }
    if x.is_nan() {
        return f64::NAN;
    }
    if x == 0.0 {
        return 1.0;
    }
    // e^710 overflows and e^-746 rounds to 0 (beyond both, the reduction's shift would not fit).
    if x > 710.0 {
        return f64::INFINITY;
    }
    if x < -746.0 {
        return 0.0;
    }
    let (m, ex) = dyadic(x);
    let lead = ex + m.bit_len() as i64;
    let mut s: u64 = 128 + (-lead).max(0) as u64;
    loop {
        let (value, q) = exp_ball(&ball_of(&m, ex, s), s);
        if let Some(d) = value.round(s, q) {
            return d;
        }
        s *= 2;
    }
}

/// `ln x`, correctly rounded (JavaScript's `Math.log`).
pub fn log(x: f64) -> f64 {
    if let Some(v) = recorded_value(Function::Log, x) {
        return v;
    }
    if x.is_nan() || x < 0.0 {
        return f64::NAN;
    }
    if x == 0.0 {
        return f64::NEG_INFINITY;
    }
    if x.is_infinite() {
        return f64::INFINITY;
    }
    if x == 1.0 {
        return 0.0;
    }
    let (m, ex) = dyadic(x);
    let mut s: u64 = 128;
    loop {
        if let Some(d) = ln_ball(&m, ex, s).round(s, 0) {
            return d;
        }
        s *= 2;
    }
}

/// `tan x` for a nonzero finite `x = m·2^ex` at `w` bits, or `None` when `cos x` is not yet separated from 0.
fn tan_ball(m: &BigInt, ex: i64, w: u64) -> Option<(Ball, u64)> {
    let (sin, s) = sin_cos_ball(m, ex, w, true);
    let (cos, _) = sin_cos_ball(m, ex, w, false);
    let (sin, cos) = if cos.v.is_negative() {
        (sin.neg(), cos.neg())
    } else {
        (sin, cos)
    };
    (cos.v > cos.e).then(|| (sin.div(&cos, s), s))
}

/// `tan x`, correctly rounded (JavaScript's `Math.tan`).
pub fn tan(x: f64) -> f64 {
    if let Some(v) = recorded_value(Function::Tan, x) {
        return v;
    }
    if !x.is_finite() {
        return f64::NAN;
    }
    if x == 0.0 {
        return x;
    }
    let (m, ex) = dyadic(x);
    let lead = ex + m.bit_len() as i64;
    let mut w: u64 = 128 + (-lead).max(0) as u64;
    loop {
        if let Some((value, s)) = tan_ball(&m, ex, w)
            && let Some(d) = value.round(s, 0)
        {
            return d;
        }
        w *= 2;
    }
}

/// `atan t` for a ball with |t| ≤ 1/2 at scale `2^-s`, by its alternating series.
fn atan_series(t: &Ball, s: u64) -> Ball {
    let t2 = t.mul(t, s);
    let mut power = t.clone();
    let mut sum = t.clone();
    let mut j = 1u64;
    loop {
        power = power.mul(&t2, s);
        let term = power.div_small(2 * j + 1);
        sum = if j % 2 == 1 { sum.sub(&term) } else { sum.add(&term) };
        j += 1;
        if power.v.abs() <= BigInt::ONE {
            // Alternating with shrinking terms: the tail is below the next term, which is below this power.
            sum.e = &sum.e + &(&power.e + &BigInt::from(2));
            return sum;
        }
    }
}

/// `atan z` for a ball `0 ≤ z ≤ 1` (or slightly above): z > 2/5 reduces by atan z = π/4 + atan((z − 1)/(z + 1)).
fn atan_reduced(z: &Ball, s: u64) -> Ball {
    let two_fifths = BigInt::from(2).shl(s).div_rem_floor(&BigInt::from(5)).0;
    if z.v > two_fifths {
        let one = Ball::int(1, s);
        let t = z.sub(&one).div(&z.add(&one), s);
        pi(s).div_small(4).add(&atan_series(&t, s))
    } else {
        atan_series(z, s)
    }
}

/// `atan y` for a ball `y > 0` at scale `2^-s` (y > 1 by atan y = π/2 − atan(1/y)).
fn atan_ball(y: &Ball, s: u64) -> Ball {
    let one = Ball::int(1, s);
    if y.v > one.v {
        pi(s).div_small(2).sub(&atan_reduced(&one.div(y, s), s))
    } else {
        atan_reduced(y, s)
    }
}

/// `√a` for a ball `a ≥ 0` at scale `2^-s` (its lower end clipped at 0).
fn sqrt_ball(a: &Ball, s: u64) -> Ball {
    let lo = (&a.v - &a.e).max(BigInt::ZERO);
    let hi = &a.v + &a.e;
    let l = lo.shl(s).isqrt().expect("a non-negative radicand");
    let h = &hi.shl(s).isqrt().expect("a non-negative radicand") + &BigInt::ONE;
    Ball {
        v: (&l + &h).shr_floor(1),
        e: &(&h - &l).shr_floor(1) + &BigInt::ONE,
    }
}

/// The double nearest π·k/d (k/d = 1/2 or 1).
fn pi_part(d: u64) -> f64 {
    let mut s: u64 = 128;
    loop {
        if let Some(v) = pi(s).div_small(d).round(s, 0) {
            return v;
        }
        s *= 2;
    }
}

/// `atan x`, correctly rounded (JavaScript's `Math.atan`).
pub fn atan(x: f64) -> f64 {
    if let Some(v) = recorded_value(Function::Atan, x) {
        return v;
    }
    if x.is_nan() {
        return f64::NAN;
    }
    if x == 0.0 {
        return x;
    }
    if x.is_infinite() {
        let h = pi_part(2);
        return if x > 0.0 { h } else { -h };
    }
    let (m, ex) = dyadic(x.abs());
    let lead = ex + m.bit_len() as i64;
    let mut s: u64 = 128 + (-lead).max(0) as u64;
    loop {
        let value = atan_ball(&ball_of(&m, ex, s), s);
        let value = if x < 0.0 { value.neg() } else { value };
        if let Some(d) = value.round(s, 0) {
            return d;
        }
        s *= 2;
    }
}

/// `asin y` for `0 < y < 1` given as `m·2^ex`, at scale `2^-s`: atan(y / √(1 − y²)).
fn asin_ball(m: &BigInt, ex: i64, s: u64) -> Ball {
    let y = ball_of(m, ex, s);
    let rest = Ball::int(1, s).sub(&y.mul(&y, s));
    atan_ball(&y.div(&sqrt_ball(&rest, s), s), s)
}

/// `asin x`, correctly rounded (JavaScript's `Math.asin`).
pub fn asin(x: f64) -> f64 {
    if let Some(v) = recorded_value(Function::Asin, x) {
        return v;
    }
    if x.is_nan() || x.abs() > 1.0 {
        return f64::NAN;
    }
    if x == 0.0 {
        return x;
    }
    if x.abs() == 1.0 {
        let h = pi_part(2);
        return if x > 0.0 { h } else { -h };
    }
    let (m, ex) = dyadic(x.abs());
    let lead = ex + m.bit_len() as i64;
    let mut s: u64 = 128 + (-lead).max(0) as u64;
    loop {
        let value = asin_ball(&m, ex, s);
        let value = if x < 0.0 { value.neg() } else { value };
        if let Some(d) = value.round(s, 0) {
            return d;
        }
        s *= 2;
    }
}

/// `acos x`, correctly rounded (JavaScript's `Math.acos`): π/2 − asin x.
pub fn acos(x: f64) -> f64 {
    if let Some(v) = recorded_value(Function::Acos, x) {
        return v;
    }
    if x.is_nan() || x.abs() > 1.0 {
        return f64::NAN;
    }
    if x == 1.0 {
        return 0.0;
    }
    if x == -1.0 {
        return pi_part(1);
    }
    if x == 0.0 {
        return pi_part(2);
    }
    let (m, ex) = dyadic(x.abs());
    let mut s: u64 = 128;
    loop {
        let a = asin_ball(&m, ex, s);
        let a = if x < 0.0 { a.neg() } else { a };
        if let Some(d) = pi(s).div_small(2).sub(&a).round(s, 0) {
            return d;
        }
        s *= 2;
    }
}

/// `x` as `(odd m, e)` with `x = m·2^e` (`x` finite, nonzero).
fn odd_dyadic(x: f64) -> (BigInt, i64) {
    let (m, e) = dyadic(x);
    let tz = m.trailing_zeros().unwrap_or(0);
    (m.shr_floor(tz), e + tz as i64)
}

/// The exact integer `r` with `r^k = m` (`m > 0`), if there is one.
fn exact_root(m: &BigInt, k: u32) -> Option<BigInt> {
    let mut r = m.clone();
    for _ in 0..k {
        let s = r.isqrt()?;
        if &s * &s != r {
            return None;
        }
        r = s;
    }
    Some(r)
}

/// `a^y` for a finite `a > 0`, `a ≠ 1`, and a finite `y ≠ 0`, correctly rounded.
fn pow_positive(a: f64, y: f64) -> f64 {
    let (m, ka) = odd_dyadic(a);
    let (my, ey) = odd_dyadic(y);
    // a^y = m^y · 2^(ka·y). It is a dyadic rational (so possibly a double or a tie) only when y = p/2^q with m a
    // perfect 2^q-th power and ka·y an integer; then compute it exactly when it is small enough to be either.
    let (p, q) = if ey >= 0 {
        (my.shl(ey as u64), 0u32)
    } else {
        (my.clone(), (-ey).min(64) as u32)
    };
    if q <= 5 && ey >= -5 {
        let exponent_shift = &BigInt::from(ka) * &p;
        let whole = exponent_shift.trailing_zeros().unwrap_or(u64::MAX) >= u64::from(q);
        if whole && let Some(c) = exact_root(&m, q) {
            let shift = exponent_shift.shr_floor(u64::from(q));
            if c.is_one() {
                let e = shift
                    .to_i64()
                    .unwrap_or(if shift.is_negative() { -1_200_000 } else { 1_200_000 });
                let e = e.clamp(-1_200_000, 1_200_000);
                return BigInt::ONE.to_f64_scaled(e, false, Round::Nearest).unwrap_or(0.0);
            }
            if !p.is_negative()
                && let Some(pu) = p.to_u64()
                && c.bit_len().saturating_mul(pu) <= 128
                && let Some(e) = shift.to_i64()
            {
                return c.pow(pu).to_f64_scaled(e, false, Round::Nearest).unwrap_or(0.0);
            }
        }
    }
    // Otherwise a^y is not a tie: Ziv's loop on e^(y·ln a).
    let (am, aex) = dyadic(a);
    let ylead = ey + my.bit_len() as i64;
    let mut s: u64 = 128 + ylead.max(0) as u64;
    loop {
        let l = ln_ball(&am, aex, s);
        let z = l.mul_int(&my);
        let z = if ey >= 0 {
            Ball {
                v: z.v.shl(ey as u64),
                e: z.e.shl(ey as u64),
            }
        } else {
            z.coarsen((-ey) as u64)
        };
        let limit = |k: i64| BigInt::from(k).shl(s);
        if &z.v - &z.e > limit(710) {
            return f64::INFINITY;
        }
        if &z.v + &z.e < limit(-746) {
            return 0.0;
        }
        let (value, shift) = exp_ball(&z, s);
        if let Some(d) = value.round(s, shift) {
            return d;
        }
        s *= 2;
    }
}

/// `x^y` with JavaScript's `Math.pow` semantics, correctly rounded.
pub fn pow(x: f64, y: f64) -> f64 {
    if let Some(v) = recorded_value2(Function::Pow, x, y.to_bits()) {
        return v;
    }
    if y.is_nan() {
        return f64::NAN;
    }
    if y == 0.0 {
        return 1.0;
    }
    if x.is_nan() {
        return f64::NAN;
    }
    let integer = y.is_finite() && y.floor() == y;
    // Integers of 2^53 and above are even.
    let odd = integer && y.abs() < 9_007_199_254_740_992.0 && (y % 2.0).abs() == 1.0;
    if y.is_infinite() {
        let a = x.abs();
        if a == 1.0 {
            return f64::NAN;
        }
        return if (a > 1.0) == (y > 0.0) { f64::INFINITY } else { 0.0 };
    }
    if x.is_infinite() {
        let magnitude = if y > 0.0 { f64::INFINITY } else { 0.0 };
        return if x < 0.0 && odd { -magnitude } else { magnitude };
    }
    if x == 0.0 {
        let magnitude = if y > 0.0 { 0.0 } else { f64::INFINITY };
        return if x.is_sign_negative() && odd {
            -magnitude
        } else {
            magnitude
        };
    }
    if x < 0.0 && !integer {
        return f64::NAN;
    }
    let negative = x < 0.0 && odd;
    let a = x.abs();
    let r = if a == 1.0 { 1.0 } else { pow_positive(a, y) };
    if negative { -r } else { r }
}

/// Which of two doubles lies nearer the exact value of `f(x)`: `Less` when `a` does, `Greater` when `b` does, `None`
/// when they are equal or the arguments are outside the ordinary domain. The parity harness uses it to prove that
/// a result differing from the recording platform is the correctly rounded one.
pub fn nearer(f: Function, x: f64, a: f64, b: f64) -> Option<Ordering> {
    if !x.is_finite() || !a.is_finite() || !b.is_finite() || a == b || x == 0.0 {
        return None;
    }
    let (m, ex) = dyadic(x);
    let w: u64 = 2400;
    let (value, s, shift) = match f {
        Function::Sin | Function::Cos => {
            let (v, s) = sin_cos_ball(&m, ex, w, f == Function::Sin);
            (v, s, 0)
        }
        Function::Log2 => {
            if x < 0.0 {
                return None;
            }
            let tz = m.trailing_zeros().unwrap_or(0);
            let (m, ex) = (m.shr_floor(tz), ex + tz as i64);
            if m.is_one() {
                return None;
            }
            (log2_ball(&m, ex, w), w, 0)
        }
        Function::Exp2 => {
            let n = x.floor();
            if n == x {
                return None;
            }
            let (fm, fe) = dyadic(x - n);
            (exp2_fraction_ball(&fm, fe, w), w, n as i64)
        }
        Function::Exp => {
            if !(-746.0..=710.0).contains(&x) {
                return None;
            }
            let (v, q) = exp_ball(&ball_of(&m, ex, w), w);
            (v, w, q)
        }
        Function::Log => {
            if x < 0.0 || x == 1.0 {
                return None;
            }
            (ln_ball(&m, ex, w), w, 0)
        }
        Function::Tan => {
            let (v, s) = tan_ball(&m, ex, w)?;
            (v, s, 0)
        }
        Function::Atan => {
            let v = atan_ball(&ball_of(&m.abs(), ex, w), w);
            (if x < 0.0 { v.neg() } else { v }, w, 0)
        }
        Function::Asin | Function::Acos => {
            if x.abs() >= 1.0 {
                return None;
            }
            let v = asin_ball(&m.abs(), ex, w);
            let v = if x < 0.0 { v.neg() } else { v };
            (
                if f == Function::Acos {
                    pi(w).div_small(2).sub(&v)
                } else {
                    v
                },
                w,
                0,
            )
        }
        Function::Pow => return None,
    };
    // a and b as integers at the value's scale 2^-(s) after removing 2^shift.
    let at_scale = |d: f64| {
        let (dm, de) = dyadic(d);
        let k = de + s as i64 - shift;
        if k >= 0 { Some(dm.shl(k as u64)) } else { None }
    };
    let (av, bv) = (at_scale(a)?, at_scale(b)?);
    let da = (&av - &value.v).abs();
    let db = (&bv - &value.v).abs();
    if &da + &value.e < &db - &value.e {
        Some(Ordering::Less)
    } else if &db + &value.e < &da - &value.e {
        Some(Ordering::Greater)
    } else {
        None
    }
}

/// JavaScript's `Math.round`: the nearest integer, halves toward +∞, keeping −0.
pub fn js_round(x: f64) -> f64 {
    if !x.is_finite() || x == 0.0 {
        return x;
    }
    let r = x.floor();
    let out = if x - r >= 0.5 { r + 1.0 } else { r };
    if out == 0.0 && x < 0.0 { -0.0 } else { out }
}

/// JavaScript's `Math.max` of two numbers: NaN wins, and +0 beats −0.
pub fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a == b {
        return if a.is_sign_positive() { a } else { b };
    }
    if a > b { a } else { b }
}

/// JavaScript's `Number(bigint)`: the nearest double, ties to even.
pub fn number_of(v: &BigInt) -> f64 {
    v.to_f64()
}

/// JavaScript's `BigInt(number)` for an integral double.
pub fn bigint_of(x: f64) -> BigInt {
    BigInt::from_f64(x).expect("an integral, finite double")
}

trait RemSmall {
    fn rem_euclid_small(&self, k: u64) -> u64;
}

impl RemSmall for BigInt {
    fn rem_euclid_small(&self, k: u64) -> u64 {
        self.div_rem_euclid(&BigInt::from(k))
            .1
            .to_u64()
            .expect("a small remainder")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_cases() {
        assert_eq!(sin(0.0).to_bits(), 0.0f64.to_bits());
        assert_eq!(sin(-0.0).to_bits(), (-0.0f64).to_bits());
        assert_eq!(cos(0.0), 1.0);
        assert_eq!(log2(8.0), 3.0);
        assert_eq!(log2(0.125), -3.0);
        assert_eq!(exp2(10.0), 1024.0);
        assert_eq!(exp2(-1074.0), f64::from_bits(1));
        assert_eq!(exp2(1024.0), f64::INFINITY);
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.5), -2.0);
        assert_eq!(js_round(0.49999999999999994), 0.0);
        assert_eq!(js_round(-0.4).to_bits(), (-0.0f64).to_bits());
    }

    #[test]
    fn values_close_to_the_platform() {
        // Correctly rounded results are within one unit of any good libm; most agree exactly.
        for i in 1..400 {
            let x = i as f64 * 0.0371 - 7.0;
            for (ours, theirs) in [(sin(x), x.sin()), (cos(x), x.cos())] {
                assert!((ours - theirs).abs() <= theirs.abs() * 2.3e-16 + 1e-300, "{x}");
            }
            let y = i as f64 * 0.731 + 0.01;
            assert!((log2(y) - y.log2()).abs() <= y.log2().abs() * 2.3e-16 + 1e-300, "{y}");
            let z = i as f64 * 0.0617 - 12.0;
            assert!((exp2(z) - z.exp2()).abs() <= z.exp2() * 2.3e-16, "{z}");
        }
    }

    #[test]
    fn known_correctly_rounded_values() {
        // Node 24 (V8) returns these bits; each is the correctly rounded value.
        for (got, want) in [
            (sin(1.0), 0x3FEA_ED54_8F09_0CEE_u64),
            (cos(1.0), 0x3FE1_4A28_0FB5_068C),
            (log2(3.0), 0x3FF9_5C01_A39F_BD68),
            (exp2(0.5), 0x3FF6_A09E_667F_3BCD),
            (sin(10.0), 0xBFE1_689E_F5F3_4F52),
            (cos(1e22), 0x3FE0_BE2C_EF01_C8F4),
            (log2(10.0), 0x400A_934F_0979_A371),
            (exp2(-3.7), 0x3FB3_B2C4_7BFF_8328),
        ] {
            assert_eq!(got.to_bits(), want);
        }
    }

    #[test]
    fn the_guesses_functions_exact_cases() {
        assert_eq!(exp(0.0), 1.0);
        assert_eq!(exp(711.0), f64::INFINITY);
        assert_eq!(exp(-800.0), 0.0);
        assert_eq!(log(1.0).to_bits(), 0.0f64.to_bits());
        assert_eq!(log(0.0), f64::NEG_INFINITY);
        assert!(log(-1.0).is_nan());
        assert_eq!(tan(-0.0).to_bits(), (-0.0f64).to_bits());
        assert_eq!(atan(-0.0).to_bits(), (-0.0f64).to_bits());
        assert_eq!(atan(f64::INFINITY), std::f64::consts::FRAC_PI_2);
        assert_eq!(asin(1.0), std::f64::consts::FRAC_PI_2);
        assert_eq!(acos(1.0), 0.0);
        assert_eq!(acos(-1.0), std::f64::consts::PI);
        assert!(asin(1.5).is_nan());
        // JavaScript's Math.pow, including its special cases.
        assert!(pow(1.0, f64::NAN).is_nan());
        assert_eq!(pow(f64::NAN, 0.0), 1.0);
        assert!(pow(1.0, f64::INFINITY).is_nan());
        assert!(pow(-8.0, 1.0 / 3.0).is_nan());
        assert_eq!(pow(-0.0, -3.0), f64::NEG_INFINITY);
        assert_eq!(pow(-0.0, 3.0).to_bits(), (-0.0f64).to_bits());
        assert_eq!(pow(f64::NEG_INFINITY, 3.0), f64::NEG_INFINITY);
        assert_eq!(pow(f64::NEG_INFINITY, -2.0).to_bits(), 0.0f64.to_bits());
        assert_eq!(pow(0.5, f64::INFINITY), 0.0);
        assert_eq!(pow(-2.0, 3.0), -8.0);
        assert_eq!(pow(4.0, 0.5), 2.0);
        assert_eq!(pow(2.0, 1024.0), f64::INFINITY);
        assert_eq!(pow(10.0, 400.0), f64::INFINITY);
        assert_eq!(pow(10.0, -400.0), 0.0);
        // A tie: (2^27 − 1)^2 = 2^54 − 2^28 + 1 lies halfway between two doubles; ties go to the even one.
        assert_eq!(pow(134_217_727.0, 2.0).to_bits(), 0x434F_FFFF_F800_0000);
    }

    #[test]
    fn the_guesses_functions_close_to_the_platform() {
        let close = |ours: f64, theirs: f64, what: &str| {
            assert!(
                (ours - theirs).abs() <= theirs.abs() * 2.3e-16 + 1e-300,
                "{what}: {ours} against {theirs}"
            );
        };
        for i in 1..300 {
            let x = i as f64 * 0.0517 - 7.3;
            close(exp(x), x.exp(), "exp");
            close(tan(x), x.tan(), "tan");
            close(atan(x * 3.0), (x * 3.0).atan(), "atan");
            let y = i as f64 * 0.413 + 0.003;
            close(log(y), y.ln(), "log");
            let u = i as f64 / 301.0 * 2.0 - 1.0;
            close(asin(u), u.asin(), "asin");
            close(acos(u), u.acos(), "acos");
            close(pow(y, x), y.powf(x), "pow");
        }
    }

    #[test]
    fn the_guesses_functions_correctly_rounded_values() {
        // Node 24 (V8) returns these bits; each is the correctly rounded value.
        for (got, want) in [
            (exp(1.0), 0x4005BF0A8B145769_u64),
            (exp(-3.7), 0x3F99511FC6871044_u64),
            (exp(0.5), 0x3FFA61298E1E069C_u64),
            (exp(709.5), 0x7FE81E9B4B52D0C9_u64),
            (exp(-745.1), 0x0000000000000001_u64),
            (exp(1e-10), 0x3FF000000006DF38_u64),
            (log(10.0), 0x40026BB1BBB55516_u64),
            (log(0.1), 0xC0026BB1BBB55515_u64),
            (log(1.0000001), 0x3E7AD7F2847B6492_u64),
            (tan(1.0), 0x3FF8EB245CBEE3A6_u64),
            (tan(std::f64::consts::FRAC_PI_2), 0x434D02967C31CDB5_u64),
            (tan(-0.3), 0xBFD3CC2A44E29998_u64),
            (atan(1.0), 0x3FE921FB54442D18_u64),
            (atan(0.5), 0x3FDDAC670561BB4F_u64),
            (atan(-7.5), 0xBFF7030CF9403197_u64),
            (atan(1e300), 0x3FF921FB54442D18_u64),
            (asin(0.5), 0x3FE0C152382D7366_u64),
            (asin(-0.999), 0xBFF86AC9AD18F803_u64),
            (asin(1e-8), 0x3E45798EE2308C3A_u64),
            (acos(0.5), 0x3FF0C152382D7366_u64),
            (acos(0.9999999), 0x3F3D4EFFC851E7F2_u64),
            (acos(-0.3), 0x3FFE0200BBC96AD8_u64),
            (pow(2.0, 0.5), 0x3FF6A09E667F3BCD_u64),
            (pow(10.0, -3.3), 0x3F406C4363887513_u64),
            (pow(1.5, 40.0), 0x416517168A4523FD_u64),
            (pow(3.0, 0.25), 0x3FF50EA39FCBF166_u64),
            (pow(0.7, 123.25), 0x3BF7E60D16E7DE17_u64),
            (pow(16.0, 0.25), 0x4000000000000000_u64),
            (pow(2.0, -1074.0), 0x0000000000000001_u64),
            (pow(1e10, 1.7), 0x4376345785D89FFA_u64),
        ] {
            assert_eq!(got.to_bits(), want, "{got}");
        }
        // V8 is one unit off on these (checked at 60 and 150 digits): the exact value lies nearer ours.
        for (f, x, ours, v8) in [
            (Function::Log, 3.0, 0x3FF193EA7AAD030B_u64, 0x3FF193EA7AAD030A_u64),
            (Function::Tan, 1e22, 0xBFFA0F79C1B6B257, 0xBFFA0F79C1B6B258),
        ] {
            let got = if f == Function::Log { log(x) } else { tan(x) };
            assert_eq!(got.to_bits(), ours);
            assert_eq!(nearer(f, x, got, f64::from_bits(v8)), Some(Ordering::Less));
        }
    }
}
