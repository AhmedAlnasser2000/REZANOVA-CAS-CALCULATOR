// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Integer roots by Newton's iteration from above, and perfect powers.
//!
//! Newton's iteration `x ← ⌊((k−1)x + ⌊n/x^(k−1)⌋)/k⌋` started above `⌊n^(1/k)⌋` decreases strictly until it reaches
//! the floor root, so stopping at the first non-decrease returns exactly `⌊n^(1/k)⌋`.

use crate::repr::BigInt;

fn isqrt_u64(n: u64) -> u64 {
    if n < 2 {
        return n;
    }
    let bits = 64 - n.leading_zeros();
    let mut x = 1u64 << bits.div_ceil(2);
    loop {
        let y = (x + n / x) / 2;
        if y >= x {
            return x;
        }
        x = y;
    }
}

/// Whether `p` is prime, by trial division (used for root exponents, which are at most a bit length).
fn is_small_prime(p: u64) -> bool {
    if p < 2 {
        return false;
    }
    if p < 4 {
        return true;
    }
    if p.is_multiple_of(2) {
        return false;
    }
    let mut d = 3;
    while d * d <= p {
        if p.is_multiple_of(d) {
            return false;
        }
        d += 2;
    }
    true
}

/// Exact necessary conditions for a square, from residues modulo 64, 63, 65 and 11. A `false` is a proof that
/// `n` is not a square; a `true` decides nothing.
fn may_be_square(n: &BigInt) -> bool {
    const M: u64 = 64 * 63 * 65 * 11;
    let Some(r) = n.rem_euclid_u64(M) else { return true };
    [64u64, 63, 65, 11].iter().all(|&m| {
        let t = r % m;
        (0..m).any(|x| (x * x) % m == t)
    })
}

impl BigInt {
    /// `⌊√self⌋`; `None` for a negative value.
    pub fn isqrt(&self) -> Option<BigInt> {
        if self.is_negative() {
            return None;
        }
        if let Some(n) = self.to_u64() {
            return Some(BigInt::from(isqrt_u64(n)));
        }
        let mut x = BigInt::ONE.shl(self.bit_len().div_ceil(2));
        loop {
            let y = (&x + &(self / &x)).shr_floor(1);
            if y >= x {
                debug_assert!(&x * &x <= *self);
                return Some(x);
            }
            x = y;
        }
    }

    /// `⌊self^(1/k)⌋`; `None` for a negative value or `k = 0`.
    pub fn nth_root(&self, k: u64) -> Option<BigInt> {
        if self.is_negative() || k == 0 {
            return None;
        }
        if k == 1 || self.bit_len() <= 1 {
            return Some(self.clone());
        }
        if k == 2 {
            return self.isqrt();
        }
        let bits = self.bit_len();
        // 2 ≤ n < 2^bits ≤ 2^k gives 1 ≤ n^(1/k) < 2.
        if k >= bits {
            return Some(BigInt::ONE);
        }
        let kb = BigInt::from(k);
        let km1 = BigInt::from(k - 1);
        let mut x = BigInt::ONE.shl(bits.div_ceil(k));
        loop {
            let y = (&(&km1 * &x) + &(self / &x.pow(k - 1))) / &kb;
            if y >= x {
                debug_assert!(x.pow(k) <= *self);
                return Some(x);
            }
            x = y;
        }
    }

    /// `(r, e)` with `self = r^e` and `e` as large as possible (`e = 1` when `self` is not a perfect power);
    /// `None` for values below 2.
    pub fn perfect_power(&self) -> Option<(BigInt, u64)> {
        if *self < BigInt::from(2) {
            return None;
        }
        let mut root = self.clone();
        let mut e: u64 = 1;
        let mut p: u64 = 2;
        // If root = r^p with r ≥ 2, then root ≥ 2^p, so its bit length exceeds p.
        while p < root.bit_len() {
            if is_small_prime(p)
                && let Some(r) = exact_root(&root, p)
            {
                root = r;
                e *= p;
                continue;
            }
            p += 1;
        }
        Some((root, e))
    }
}

/// `Some(r)` when `n = r^p` exactly.
fn exact_root(n: &BigInt, p: u64) -> Option<BigInt> {
    if p == 2 && !may_be_square(n) {
        return None;
    }
    let r = n.nth_root(p)?;
    if &r.pow(p) == n { Some(r) } else { None }
}
