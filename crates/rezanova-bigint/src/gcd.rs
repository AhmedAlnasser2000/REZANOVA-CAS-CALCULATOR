//! Greatest common divisors: binary GCD on single words, Lehmer's algorithm (Knuth, TAOCP vol. 2, §4.5.2,
//! Algorithm L) on longer values, the extended GCD, and the modular inverse.
//!
//! Lehmer's algorithm only accelerates Euclid: each simulated quotient is accepted only when both bounds agree,
//! and every combination step is unimodular, so the result is exactly Euclid's.

use crate::repr::BigInt;

/// Binary GCD of two words.
pub(crate) fn gcd_u64(mut a: u64, mut b: u64) -> u64 {
    if a == 0 {
        return b;
    }
    if b == 0 {
        return a;
    }
    let shift = (a | b).trailing_zeros();
    a >>= a.trailing_zeros();
    loop {
        b >>= b.trailing_zeros();
        if a > b {
            core::mem::swap(&mut a, &mut b);
        }
        b -= a;
        if b == 0 {
            return a << shift;
        }
    }
}

/// One Euclid step: `(u, v) → (v, u mod v)` for `u ≥ v > 0`.
fn euclid_step(u: &BigInt, v: &BigInt) -> (BigInt, BigInt) {
    let (_, r) = u.div_rem_trunc(v);
    (v.clone(), r)
}

/// Simulates Euclid on the leading bits (Algorithm L, steps L2–L3). Returns the cosequence `(a, b, c, d)` when at
/// least one quotient was accepted, so that `(a·u + b·v, c·u + d·v)` continues Euclid exactly.
fn lehmer_cosequence(u: &BigInt, v: &BigInt) -> Option<(i64, i64, i64, i64)> {
    let shift = u.bit_len().saturating_sub(62);
    let mut uh = u.shr_floor(shift).to_i64()?;
    let mut vh = v.shr_floor(shift).to_i64()?;
    let (mut a, mut b, mut c, mut d) = (1i64, 0i64, 0i64, 1i64);
    while let (Some(n1), Some(d1), Some(n2), Some(d2)) = (
        uh.checked_add(a),
        vh.checked_add(c),
        uh.checked_add(b),
        vh.checked_add(d),
    ) {
        if d1 <= 0 || d2 <= 0 || n1 < 0 || n2 < 0 {
            break;
        }
        let q = n1 / d1;
        if q != n2 / d2 {
            break;
        }
        let step = (|| {
            let na = a.checked_sub(q.checked_mul(c)?)?;
            let nb = b.checked_sub(q.checked_mul(d)?)?;
            let nu = uh.checked_sub(q.checked_mul(vh)?)?;
            Some((na, nb, nu))
        })();
        let Some((na, nb, nu)) = step else { break };
        (a, c) = (c, na);
        (b, d) = (d, nb);
        (uh, vh) = (vh, nu);
    }
    if b == 0 { None } else { Some((a, b, c, d)) }
}

impl BigInt {
    /// The non-negative greatest common divisor; `gcd(0, 0) = 0`.
    pub fn gcd(&self, other: &BigInt) -> BigInt {
        let mut u = self.abs();
        let mut v = other.abs();
        if u < v {
            core::mem::swap(&mut u, &mut v);
        }
        loop {
            if v.is_zero() {
                return u;
            }
            if let (Some(a), Some(b)) = (u.to_u64(), v.to_u64()) {
                return BigInt::from(gcd_u64(a, b));
            }
            // Lehmer needs operands of similar size; otherwise a plain division step shrinks u quickly.
            if u.bit_len() - v.bit_len() >= 32 {
                (u, v) = euclid_step(&u, &v);
                continue;
            }
            match lehmer_cosequence(&u, &v) {
                None => (u, v) = euclid_step(&u, &v),
                Some((a, b, c, d)) => {
                    let t = &(&BigInt::from(a) * &u) + &(&BigInt::from(b) * &v);
                    let w = &(&BigInt::from(c) * &u) + &(&BigInt::from(d) * &v);
                    if t.is_negative() || w.is_negative() {
                        // Not reachable by Knuth's analysis; a plain step keeps the result exact regardless.
                        (u, v) = euclid_step(&u, &v);
                    } else if t >= w {
                        (u, v) = (t, w);
                    } else {
                        (u, v) = (w, t);
                    }
                }
            }
        }
    }

    /// The extended GCD `(g, s, t)` with `s·self + t·other = g ≥ 0`.
    pub fn ext_gcd(&self, other: &BigInt) -> (BigInt, BigInt, BigInt) {
        let (mut r0, mut r1) = (self.abs(), other.abs());
        let (mut s0, mut s1) = (BigInt::ONE, BigInt::ZERO);
        let (mut t0, mut t1) = (BigInt::ZERO, BigInt::ONE);
        while !r1.is_zero() {
            let (q, r) = r0.div_rem_trunc(&r1);
            (r0, r1) = (r1, r);
            let s2 = &s0 - &(&q * &s1);
            (s0, s1) = (s1, s2);
            let t2 = &t0 - &(&q * &t1);
            (t0, t1) = (t1, t2);
        }
        let s = if self.is_negative() { -s0 } else { s0 };
        let t = if other.is_negative() { -t0 } else { t0 };
        (r0, s, t)
    }

    /// The inverse of `self` modulo `m` in `[0, m)`; `None` when `m ≤ 0` or `gcd(self, m) ≠ 1`.
    /// Every value is invertible modulo 1, with inverse 0.
    pub fn mod_inverse(&self, m: &BigInt) -> Option<BigInt> {
        if !m.is_positive() {
            return None;
        }
        if m.is_one() {
            return Some(BigInt::ZERO);
        }
        let a = self.checked_rem_euclid(m)?;
        let (g, s, _) = a.ext_gcd(m);
        if !g.is_one() {
            return None;
        }
        s.checked_rem_euclid(m)
    }
}
