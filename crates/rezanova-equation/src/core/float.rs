//! Correctly rounded double-precision functions, our own code on big integers (no TypeScript twin; user decision
//! 2026-12-07, `docs/architecture/equation/w0c1-port-spec.md` §1).
//!
//! TypeScript seeds complex root isolation (`algebraic/complex-roots.ts`) and certified numerics with the platform's
//! `Math.sin`, `Math.cos`, `Math.log2` and `2 ** y`. The proofs are exact, but the disk an answer shows depends on
//! the guess's last bits. Here each function returns the double nearest to the exact value (ties to even, which
//! never arises for these transcendental values), so the result is the same natively and in WebAssembly, whatever
//! the platform's libm does. V8 returns the same double for every input the corpus gives (checked by the PORT1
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

/// A function this module computes, for the referee's table of V8's own values.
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
}

thread_local! {
    /// The parity harness's table of the referee's own values, by function and argument bits. Empty in the product.
    static OVERRIDES: RefCell<BTreeMap<(Function, u64), f64>> = const { RefCell::new(BTreeMap::new()) };
}

/// Runs `f` with the referee's values for these arguments (the parity harness only): a vector replayed with the
/// referee's guesses must match byte for byte, whatever the referee's platform rounded.
pub fn with_referee_values<R>(table: BTreeMap<(Function, u64), f64>, f: impl FnOnce() -> R) -> R {
    OVERRIDES.with(|o| *o.borrow_mut() = table);
    let out = f();
    OVERRIDES.with(|o| o.borrow_mut().clear());
    out
}

fn referee_value(f: Function, x: f64) -> Option<f64> {
    OVERRIDES.with(|o| {
        let table = o.borrow();
        if table.is_empty() {
            None
        } else {
            table.get(&(f, x.to_bits())).copied()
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
    referee_value(Function::Sin, x).unwrap_or_else(|| sin_or_cos(x, true))
}

/// `cos x`, correctly rounded.
pub fn cos(x: f64) -> f64 {
    referee_value(Function::Cos, x).unwrap_or_else(|| sin_or_cos(x, false))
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
    if let Some(y) = referee_value(Function::Log2, x) {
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
    if let Some(v) = referee_value(Function::Exp2, y) {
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

/// Which of two doubles lies nearer the exact value of `f(x)`: `Less` when `a` does, `Greater` when `b` does, `None`
/// when they are equal or the arguments are outside the ordinary domain. The parity harness uses it to prove that
/// a result differing from the referee's platform is the correctly rounded one.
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
}
