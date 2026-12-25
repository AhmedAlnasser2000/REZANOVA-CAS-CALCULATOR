// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Word arithmetic (PRIMES1 §3, `word/arith.rs`): Montgomery arithmetic modulo odd n below 2^64 and 2^128, plain
//! modular products and powers, binary gcd, the modular inverse, exact integer roots and the perfect-power test.
//!
//! Everything here is integer-only, allocation-free and exact at the boundaries (`u64::MAX`, `u128::MAX`). Every
//! loop runs at most a fixed number of times, stated beside it with the reason.
//!
//! The conditional corrections of the Montgomery arithmetic go through [`select_unpredictable`]: their conditions are
//! data, right half the time, and a branch on them costs more than the product it follows (Task 11: in the ECM
//! stage-2 loop, the compiler's branches made the stage 3.3 times slower on varying data than on repeated data).

use core::hint::select_unpredictable;

/// The inverse of an odd `x` modulo 2^64, by Newton's iteration y ← y·(2 − x·y).
///
/// `y = x` is right modulo 2^3 (x² ≡ 1 mod 8 for odd x), and each step doubles the correct low bits: 3 → 6 → 12 →
/// 24 → 48 → 96 ≥ 64, so five steps suffice.
pub(crate) const fn inverse_mod_2_64(x: u64) -> u64 {
    let mut y = x;
    let mut step = 0;
    // Five passes.
    while step < 5 {
        y = y.wrapping_mul(2u64.wrapping_sub(x.wrapping_mul(y)));
        step += 1;
    }
    y
}

/// The inverse of an odd `x` modulo 2^128: [`inverse_mod_2_64`] of its low word, then [`lift_inverse`].
pub(crate) const fn inverse_mod_2_128(x: u128) -> u128 {
    lift_inverse(x, inverse_mod_2_64(x as u64))
}

/// p⁻¹ mod 2^128 from `inverse` = p⁻¹ mod 2^64 of the odd p, by one more Newton step, which doubles the correct
/// bits from 64 to 128.
#[inline]
pub(crate) const fn lift_inverse(p: u128, inverse: u64) -> u128 {
    let y = inverse as u128;
    y.wrapping_mul(2u128.wrapping_sub(p.wrapping_mul(y)))
}

/// Montgomery arithmetic modulo an odd n with 1 < n < 2^64, with R = 2^64 and `u128` products.
///
/// A residue x is held as x·R mod n, in `[0, n)`. [`Mont64::mul`] and the methods built on it take and return such
/// residues, and their arguments must be below n; [`Mont64::to_m`] accepts any value and [`Mont64::from_m`] converts
/// back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Mont64 {
    /// The modulus: odd, above 1.
    n: u64,
    /// n⁻¹ mod 2^64.
    ninv: u64,
    /// R² mod n = 2^128 mod n.
    r2: u64,
}

impl Mont64 {
    /// The arithmetic modulo `n`, or `None` unless `n` is odd and above 1.
    pub(crate) fn new(n: u64) -> Option<Mont64> {
        if n.is_multiple_of(2) || n == 1 {
            return None;
        }
        // 2^128 mod n = ((2^128 − 1) mod n) + 1, which is below n because an odd n > 1 does not divide 2^128.
        let r2 = (u128::MAX % u128::from(n)) as u64 + 1;
        Some(Mont64 {
            n,
            ninv: inverse_mod_2_64(n),
            r2,
        })
    }

    /// Montgomery reduction: t·R⁻¹ mod n, for t < n·R, in its subtracting form.
    ///
    /// With m = t·n⁻¹ mod R, m·n ≡ t (mod R): the low words of t and m·n are equal, so t − m·n = (t_high −
    /// (m·n)_high)·R exactly, and it is ≡ t (mod n). Both t and m·n are below n·R, so t_high − (m·n)_high lies in
    /// (−n, n): adding n when the word subtraction borrows reduces it. This form takes one product's latency less
    /// than adding m·n for m = −t·n⁻¹ (Task 11, measured on the ladder: 1.55 against 2.4 ns per product).
    #[inline(always)]
    fn redc(&self, t: u128) -> u64 {
        let m = (t as u64).wrapping_mul(self.ninv);
        let mn_high = ((u128::from(m) * u128::from(self.n)) >> 64) as u64;
        let (r, borrow) = ((t >> 64) as u64).overflowing_sub(mn_high);
        select_unpredictable(borrow, r.wrapping_add(self.n), r)
    }

    /// The residue of 1, R mod n.
    pub(crate) fn one(&self) -> u64 {
        // R mod n = ((2^64 − 1) mod n) + 1 < n, as for `r2`.
        u64::MAX % self.n + 1
    }

    /// The residue of `a`, which may be any `u64`.
    // The plan's interface names the conversions into and out of Montgomery form `to_m` and `from_m`.
    #[allow(clippy::wrong_self_convention)]
    pub(crate) fn to_m(&self, a: u64) -> u64 {
        self.mul(a % self.n, self.r2)
    }

    /// The value in `[0, n)` that the residue `a` stands for.
    #[allow(clippy::wrong_self_convention)]
    pub(crate) fn from_m(&self, a: u64) -> u64 {
        self.redc(u128::from(a))
    }

    /// The product of two residues.
    #[inline(always)]
    pub(crate) fn mul(&self, a: u64, b: u64) -> u64 {
        debug_assert!(a < self.n && b < self.n, "a residue is not below the modulus");
        self.redc(u128::from(a) * u128::from(b))
    }

    /// The square of a residue.
    #[inline(always)]
    pub(crate) fn sqr(&self, a: u64) -> u64 {
        self.mul(a, a)
    }

    /// The sum of two residues.
    #[inline(always)]
    pub(crate) fn add(&self, a: u64, b: u64) -> u64 {
        let (sum, carry) = a.overflowing_add(b);
        select_unpredictable(carry || sum >= self.n, sum.wrapping_sub(self.n), sum)
    }

    /// The difference of two residues.
    #[inline(always)]
    pub(crate) fn sub(&self, a: u64, b: u64) -> u64 {
        let (difference, borrow) = a.overflowing_sub(b);
        select_unpredictable(borrow, difference.wrapping_add(self.n), difference)
    }

    /// `base_m` to the power `e`, left to right; e = 0 gives [`Mont64::one`].
    pub(crate) fn pow(&self, base_m: u64, e: u64) -> u64 {
        let mut acc = self.one();
        // At most 64 passes, one per bit of e.
        for i in (0..u64::BITS - e.leading_zeros()).rev() {
            acc = self.sqr(acc);
            if (e >> i) & 1 == 1 {
                acc = self.mul(acc, base_m);
            }
        }
        acc
    }
}

/// Montgomery arithmetic modulo an odd n with 1 < n < 2^128, with R = 2^128: two-word CIOS on `u64` digits with
/// `u128` intermediates.
///
/// Residues are held as for [`Mont64`], in `[0, n)`, and the same arguments must be below n.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Mont128 {
    /// The modulus: odd, above 1.
    n: u128,
    /// −n₀⁻¹ mod 2^64, for the low digit n₀ of n.
    ninv: u64,
    /// R² mod n = 2^256 mod n.
    r2: u128,
}

impl Mont128 {
    /// The arithmetic modulo `n`, or `None` unless `n` is odd and above 1.
    pub(crate) fn new(n: u128) -> Option<Mont128> {
        if n.is_multiple_of(2) || n == 1 {
            return None;
        }
        let mut m = Mont128 {
            n,
            ninv: inverse_mod_2_64(n as u64).wrapping_neg(),
            r2: 0,
        };
        // R mod n, doubled 128 times: R·2^128 = R² mod n. Plain modular doubling keeps this independent of the
        // multiplication it sets up.
        let mut r2 = m.one();
        for _ in 0..u128::BITS {
            r2 = m.add(r2, r2);
        }
        m.r2 = r2;
        Some(m)
    }

    /// The residue of 1, R mod n.
    pub(crate) fn one(&self) -> u128 {
        // R mod n = ((2^128 − 1) mod n) + 1 < n, since an odd n > 1 does not divide 2^128.
        u128::MAX % self.n + 1
    }

    /// The residue of `a`, which may be any `u128`.
    // The plan's interface names the conversions into and out of Montgomery form `to_m` and `from_m`.
    #[allow(clippy::wrong_self_convention)]
    pub(crate) fn to_m(&self, a: u128) -> u128 {
        self.mul(a % self.n, self.r2)
    }

    /// The value in `[0, n)` that the residue `a` stands for.
    #[allow(clippy::wrong_self_convention)]
    pub(crate) fn from_m(&self, a: u128) -> u128 {
        self.mul(a, 1)
    }

    /// a·b·R⁻¹ mod n for a, b < n, by CIOS (coarsely integrated operand scanning) over two 64-bit digits.
    ///
    /// The accumulator t = t₀ + t₁·2^64 + t₂·2^128 is at most 2n − 1 after each outer step: a step adds a·bᵢ, at most
    /// (n − 1)·(2^64 − 1), and m·n, at most n·(2^64 − 1), to at most 2n − 1, which gives at most (2n − 1)·2^64, and
    /// divides by 2^64. So t₂ ≤ 1, no digit sum overflows its `u128`, and one conditional subtraction finishes.
    #[inline]
    pub(crate) fn mul(&self, a: u128, b: u128) -> u128 {
        debug_assert!(a < self.n && b < self.n, "a residue is not below the modulus");
        let (a0, a1) = (a as u64, (a >> 64) as u64);
        let (n0, n1) = (self.n as u64, (self.n >> 64) as u64);
        let (mut t0, mut t1, mut t2) = (0u64, 0u64, 0u64);
        for bi in [b as u64, (b >> 64) as u64] {
            // t += a·bᵢ. Each digit sum is at most (2^64 − 1)² + 2·(2^64 − 1) = 2^128 − 1.
            let s = u128::from(a0) * u128::from(bi) + u128::from(t0);
            t0 = s as u64;
            let s = u128::from(a1) * u128::from(bi) + u128::from(t1) + (s >> 64);
            t1 = s as u64;
            let s = u128::from(t2) + (s >> 64);
            t2 = s as u64;
            let t3 = (s >> 64) as u64;
            // t = (t + m·n) / 2^64, with m chosen so that the low digit cancels.
            let m = t0.wrapping_mul(self.ninv);
            let s = u128::from(m) * u128::from(n0) + u128::from(t0);
            let s = u128::from(m) * u128::from(n1) + u128::from(t1) + (s >> 64);
            t0 = s as u64;
            let s = u128::from(t2) + (s >> 64);
            t1 = s as u64;
            t2 = t3 + (s >> 64) as u64;
        }
        let t = u128::from(t0) | (u128::from(t1) << 64);
        select_unpredictable(t2 != 0 || t >= self.n, t.wrapping_sub(self.n), t)
    }

    /// The square of a residue.
    #[inline]
    pub(crate) fn sqr(&self, a: u128) -> u128 {
        self.mul(a, a)
    }

    /// The sum of two residues.
    #[inline]
    pub(crate) fn add(&self, a: u128, b: u128) -> u128 {
        let (sum, carry) = a.overflowing_add(b);
        select_unpredictable(carry || sum >= self.n, sum.wrapping_sub(self.n), sum)
    }

    /// The difference of two residues.
    #[inline]
    pub(crate) fn sub(&self, a: u128, b: u128) -> u128 {
        let (difference, borrow) = a.overflowing_sub(b);
        select_unpredictable(borrow, difference.wrapping_add(self.n), difference)
    }

    /// `base_m` to the power `e`, left to right; e = 0 gives [`Mont128::one`].
    pub(crate) fn pow(&self, base_m: u128, e: u128) -> u128 {
        let mut acc = self.one();
        // At most 128 passes, one per bit of e.
        for i in (0..u128::BITS - e.leading_zeros()).rev() {
            acc = self.sqr(acc);
            if (e >> i) & 1 == 1 {
                acc = self.mul(acc, base_m);
            }
        }
        acc
    }
}

/// a·b mod n for any `u64` values, through a `u128` product. A zero modulus gives 0.
// This and the next four are the plain references the tests check the Montgomery arithmetic against; nothing else
// uses them.
#[cfg(test)]
pub(crate) fn mulmod64(a: u64, b: u64, n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    (u128::from(a) * u128::from(b) % u128::from(n)) as u64
}

/// a^e mod n for any `u64` values, by [`mulmod64`]; 0^0 = 1. A zero modulus gives 0.
#[cfg(test)]
pub(crate) fn powmod64(a: u64, e: u64, n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    let mut acc = 1 % n;
    // At most 64 passes, one per bit of e.
    for i in (0..u64::BITS - e.leading_zeros()).rev() {
        acc = mulmod64(acc, acc, n);
        if (e >> i) & 1 == 1 {
            acc = mulmod64(acc, a, n);
        }
    }
    acc
}

/// The full 256-bit product of two `u128` values, as (high, low) halves, by schoolbook multiplication of 64-bit
/// digits.
#[cfg(test)]
fn mul_wide128(a: u128, b: u128) -> (u128, u128) {
    let (a0, a1) = (a as u64 as u128, a >> 64);
    let (b0, b1) = (b as u64 as u128, b >> 64);
    let low = a0 * b0;
    let mid_a = a0 * b1;
    let mid_b = a1 * b0;
    let high = a1 * b1;
    // The middle column: the high half of low, plus the low halves of both middle products; at most 3·(2^64 − 1).
    let column = (low >> 64) + (mid_a as u64 as u128) + (mid_b as u64 as u128);
    let low = (low as u64 as u128) | (column << 64);
    let high = high + (mid_a >> 64) + (mid_b >> 64) + (column >> 64);
    (high, low)
}

/// a·b mod n for any `u128` values: the 256-bit schoolbook product reduced by n bit by bit. A zero modulus gives 0.
///
/// The reference for [`Mont128`]: simple rather than fast.
#[cfg(test)]
pub(crate) fn mulmod128(a: u128, b: u128, n: u128) -> u128 {
    if n == 0 {
        return 0;
    }
    let (high, low) = mul_wide128(a, b);
    // high·2^128 + low ≡ (high mod n)·2^128 + low; shift the 128 bits of low in one at a time, keeping r < n. When
    // 2r + bit passes 2^128 (bit 127 of r set), its true value is below 2n, so subtracting n modulo 2^128 is exact.
    let mut r = high % n;
    for i in (0..u128::BITS).rev() {
        let top = r >> 127;
        r = (r << 1) | ((low >> i) & 1);
        if top == 1 || r >= n {
            r = r.wrapping_sub(n);
        }
    }
    r
}

/// a^e mod n for any `u128` values, by [`mulmod128`]; 0^0 = 1. A zero modulus gives 0.
#[cfg(test)]
pub(crate) fn powmod128(a: u128, e: u128, n: u128) -> u128 {
    if n == 0 {
        return 0;
    }
    let mut acc = 1 % n;
    // At most 128 passes, one per bit of e.
    for i in (0..u128::BITS - e.leading_zeros()).rev() {
        acc = mulmod128(acc, acc, n);
        if (e >> i) & 1 == 1 {
            acc = mulmod128(acc, a, n);
        }
    }
    acc
}

/// The greatest common divisor, by the binary method; gcd(0, b) = b.
pub(crate) fn gcd64(mut a: u64, mut b: u64) -> u64 {
    if a == 0 {
        return b;
    }
    if b == 0 {
        return a;
    }
    let shift = (a | b).trailing_zeros();
    a >>= a.trailing_zeros();
    // At most 128 passes: with both values odd at the top of a pass, their product (below 2^128 at the start)
    // drops below half each time, since the larger becomes (larger − smaller)/2^j with j ≥ 1, and it is at least 1.
    for _ in 0..2 * u64::BITS {
        b >>= b.trailing_zeros();
        if a > b {
            core::mem::swap(&mut a, &mut b);
        }
        b -= a;
        if b == 0 {
            break;
        }
    }
    a << shift
}

/// The greatest common divisor, by the binary method; gcd(0, b) = b.
pub(crate) fn gcd128(mut a: u128, mut b: u128) -> u128 {
    if a == 0 {
        return b;
    }
    if b == 0 {
        return a;
    }
    let shift = (a | b).trailing_zeros();
    a >>= a.trailing_zeros();
    // At most 256 passes, by the argument in `gcd64` with a product below 2^256.
    for _ in 0..2 * u128::BITS {
        b >>= b.trailing_zeros();
        if a > b {
            core::mem::swap(&mut a, &mut b);
        }
        b -= a;
        if b == 0 {
            break;
        }
    }
    a << shift
}

/// The inverse of `a` modulo `n` in `[0, n)`, by the extended Euclidean algorithm; `None` when gcd(a, n) > 1 or
/// n = 0. Modulo 1 every value's inverse is 0.
pub(crate) fn invmod64(a: u64, n: u64) -> Option<u64> {
    if n == 0 {
        return None;
    }
    // Invariant: tᵢ·a ≡ rᵢ (mod n). The cofactors alternate in sign with |tᵢ| ≤ n, so they fit an i128.
    let (mut r0, mut r1) = (n, a % n);
    let (mut t0, mut t1) = (0i128, 1i128);
    // At most 128 steps: rᵢ₊₂ < rᵢ/2, so r₁₂₈ < n/2^64 is 0.
    for _ in 0..2 * u64::BITS {
        if r1 == 0 {
            break;
        }
        let q = r0 / r1;
        (r0, r1) = (r1, r0 - q * r1);
        (t0, t1) = (t1, t0 - i128::from(q) * t1);
    }
    if r0 != 1 {
        return None;
    }
    let n = i128::from(n);
    Some((if t0 < 0 { t0 + n } else { t0 }) as u64)
}

/// The inverse of `a` modulo `n` in `[0, n)`, by the extended Euclidean algorithm; `None` when gcd(a, n) > 1 or
/// n = 0. Modulo 1 every value's inverse is 0.
pub(crate) fn invmod128(a: u128, n: u128) -> Option<u128> {
    if n == 0 {
        return None;
    }
    if n == 1 {
        return Some(0);
    }
    // Invariant: tᵢ·a ≡ rᵢ (mod n), with t₀ = 0, t₁ = 1 and tᵢ₊₁ = tᵢ₋₁ − qᵢ·tᵢ. The tᵢ alternate in sign
    // (tᵢ > 0 for odd i, tᵢ < 0 for even i ≥ 2), so their magnitudes sᵢ = |tᵢ| obey sᵢ₊₁ = sᵢ₋₁ + qᵢ·sᵢ. Each sᵢ
    // is at most n/rᵢ₋₁ ≤ n, so neither the product nor the sum overflows a u128 (no i129 is needed).
    let (mut r0, mut r1) = (n, a % n);
    let (mut s0, mut s1) = (0u128, 1u128);
    // Whether the index of r0 is odd.
    let mut odd = false;
    // At most 256 steps: rᵢ₊₂ < rᵢ/2, so r₂₅₆ < n/2^128 is 0.
    for _ in 0..2 * u128::BITS {
        if r1 == 0 {
            break;
        }
        let q = r0 / r1;
        (r0, r1) = (r1, r0 - q * r1);
        (s0, s1) = (s1, s0 + q * s1);
        odd = !odd;
    }
    if r0 != 1 {
        return None;
    }
    // r0 = 1 has index at least 1 (index 0 is n ≥ 2). Its cofactor is s0 for an odd index and −s0 otherwise; then
    // the index is at least 2 and s0 ≤ n/2, as the last quotient is at least 2.
    Some(if odd { s0 } else { n - s0 })
}

/// ⌊√n⌋, exactly.
pub(crate) fn isqrt64(n: u64) -> u64 {
    if n < 2 {
        return n;
    }
    // Start at 2^⌈b/2⌉ for the bit length b, at least √n, and step Newton's x ← ⌊(x + ⌊n/x⌋)/2⌋ down. Every step
    // stays at least ⌊√n⌋ (AM–GM), drops while x > ⌊√n⌋, and at least halves x − √n, which starts at most
    // √n < 2^32: so ⌊√n⌋ is reached within 34 steps and a step that does not drop ends the loop. With
    // ⌊√n⌋ ≤ x ≤ 2^32 throughout, ⌊n/x⌋ < ⌊√n⌋ + 3 ≤ 2^32 + 2, so x + ⌊n/x⌋ < 2^34.
    let bits = u64::BITS - n.leading_zeros();
    let mut x = 1u64 << bits.div_ceil(2);
    for _ in 0..u64::BITS {
        let y = (x + n / x) / 2;
        if y >= x {
            break;
        }
        x = y;
    }
    x
}

/// ⌊√n⌋, exactly.
pub(crate) fn isqrt128(n: u128) -> u128 {
    iroot128(n, 2)
}

/// Whether x^k ≤ n, without overflow.
fn pow_at_most(x: u128, k: u32, n: u128) -> bool {
    x.checked_pow(k).is_some_and(|p| p <= n)
}

/// ⌊n^(1/k)⌋, exactly, for k ≥ 2; k = 0 and k = 1 give n.
pub(crate) fn iroot128(n: u128, k: u32) -> u128 {
    if k < 2 || n < 2 {
        return n;
    }
    let bits = u128::BITS - n.leading_zeros();
    if k >= bits {
        // 2^k ≥ 2^b > n, so the root is 1.
        return 1;
    }
    // Start at x = 2^⌈b/k⌉: x^k ≥ 2^b > n, and x ≤ 2·n^(1/k). Newton's step for x^k = n is
    //   x ← ⌊((k − 1)·x + ⌊n / x^(k−1)⌋) / k⌋,
    // with ⌊n / x^(k−1)⌋ = 0 when x^(k−1) overflows. Each step stays at least ⌊n^(1/k)⌋ (AM–GM; the inner floor
    // does not change the outer one), drops while x > ⌊n^(1/k)⌋, and shrinks x − n^(1/k) by a factor
    // (k − 1)/k ≤ e^(−1/k). From at most n^(1/k) < 2^(128/k), 89 steps bring it below 1 (128·ln 2 < 89), one more
    // reaches ⌊n^(1/k)⌋, and the next does not drop: so 128 steps always suffice. No sum overflows: k < b gives
    // 2^k ≤ n, so x ≥ ⌊n^(1/k)⌋ ≥ 2 and ⌊n / x^(k−1)⌋ ≤ n/2 < 2^127, while (k − 1)·x < 2^7·2^64.
    let mut x = 1u128 << bits.div_ceil(k);
    let k_wide = u128::from(k);
    for _ in 0..u128::BITS {
        let quotient = x.checked_pow(k - 1).map_or(0, |p| n / p);
        let y = ((k_wide - 1) * x + quotient) / k_wide;
        if y >= x {
            break;
        }
        x = y;
    }
    // The exact final correction: confirm x^k ≤ n < (x + 1)^k. The steps above already end there, so each
    // adjustment runs at most once and normally not at all.
    if !pow_at_most(x, k, n) {
        x -= 1;
    }
    if pow_at_most(x + 1, k, n) {
        x += 1;
    }
    x
}

/// The primes below 128, the prime exponents a perfect power below 2^128 can have.
const PRIME_EXPONENTS: [u32; 31] = [
    2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89, 97, 101, 103, 107, 109,
    113, 127,
];

/// The largest k ≥ 2 with n = b^k, as (b, k); `None` when there is none. 0 and 1 are powers of every exponent, so
/// they have no largest and give `None`.
///
/// If n = m^K with m not a perfect power, n is a perfect p-th power exactly when p divides K. Taking p-th roots for
/// each prime p in turn, as long as they are exact, therefore leaves m and multiplies up K.
pub(crate) fn perfect_power128(n: u128) -> Option<(u128, u32)> {
    if n < 4 {
        return None;
    }
    let (mut base, mut k) = (n, 1u32);
    for p in PRIME_EXPONENTS {
        // A p-th power of a base ≥ 2 has more than p bits. Every pass but the last takes an exact root, and at most
        // 6 are taken over all primes together (their exponents multiply to K < 128): the bound is never reached.
        for _ in 0..u128::BITS {
            if p >= u128::BITS - base.leading_zeros() {
                break;
            }
            let root = iroot128(base, p);
            if root.checked_pow(p) != Some(base) {
                break;
            }
            base = root;
            k *= p;
        }
    }
    (k >= 2).then_some((base, k))
}

/// x^k mod m for the residue tables, m ≤ 128.
const fn small_pow_mod(x: u32, k: u32, m: u32) -> u32 {
    let mut acc = 1 % m;
    let mut i = 0;
    // At most k ≤ 13 passes.
    while i < k {
        acc = acc * x % m;
        i += 1;
    }
    acc
}

/// The k-th powers modulo m ≤ 128 as a bit mask: bit r is set when r ≡ x^k (mod m) for some x.
const fn power_residues(m: u32, k: u32) -> u128 {
    let mut mask = 0u128;
    let mut x = 0;
    // At most 128 passes, one per residue.
    while x < m {
        mask |= 1 << small_pow_mod(x, k, m);
        x += 1;
    }
    mask
}

/// The k-th power filters of [`perfect_power_above`]: for each prime k up to 13, four slots of moduli with few k-th
/// powers (moduli m with k | m − 1 have about m/k), and their masks. Of the moduli up to 128 the rows for k = 11 and
/// 13 use only three (23, 67, 89) and two (53, 79), so those slots repeat. A k-th power passes all four.
const POWER_FILTERS: [(u32, [(u32, u128); 4]); 6] = {
    let table = [
        (2, [64, 63, 65, 11]),
        (3, [9, 7, 13, 19]),
        (5, [11, 31, 41, 61]),
        (7, [29, 43, 71, 113]),
        (11, [23, 67, 89, 23]),
        (13, [53, 79, 53, 79]),
    ];
    let mut filters = [(0, [(0, 0); 4]); 6];
    let mut i = 0;
    // 6 × 4 passes.
    while i < 6 {
        let (k, moduli) = table[i];
        filters[i].0 = k;
        let mut j = 0;
        while j < 4 {
            filters[i].1[j] = (moduli[j], power_residues(moduli[j], k));
            j += 1;
        }
        i += 1;
    }
    filters
};

/// The squares modulo 64, 63, 65 and 11 (the square row of [`POWER_FILTERS`]): together they let through about 1 in
/// 120 non-squares.
pub(crate) const SQUARE_FILTERS: [(u32, u128); 4] = POWER_FILTERS[0].1;

/// √m if `m` is a perfect square.
pub(crate) fn square_root(m: u64) -> Option<u64> {
    let passes = |(modulus, squares): (u32, u128)| (squares >> (m % u64::from(modulus))) & 1 == 1;
    // The moduli are constants, so each remainder is taken by a constant.
    let [a, b, c, d] = SQUARE_FILTERS;
    if !(passes(a) && passes(b) && passes(c) && passes(d)) {
        return None;
    }
    let root = isqrt64(m);
    (root * root == m).then_some(root)
}

/// n mod m for m ≤ 128, from n's two words (2^64 ≡ (2^64 mod m)).
fn small_residue(n: u128, m: u32) -> u32 {
    let m = u64::from(m);
    let (high, low) = ((n >> 64) as u64 % m, n as u64 % m);
    ((high * ((u64::MAX % m + 1) % m) + low) % m) as u32
}

/// [`perfect_power128`] for an n whose prime factors are all above 2^`floor_bits`, with 8 ≤ `floor_bits`: then
/// n = r^k needs r > 2^floor_bits and so k·floor_bits < bits(n), which leaves only the prime k ≤ 13, and each k-th
/// root is computed only for an n that passes the residue filters ([`POWER_FILTERS`]). The answer is
/// [`perfect_power128`]'s for such n (Task 11: about 2 µs less per pass of the factoring cascade at 60 bits).
pub(crate) fn perfect_power_above(n: u128, floor_bits: u32) -> Option<(u128, u32)> {
    if floor_bits < 8 {
        return perfect_power128(n);
    }
    if n < 4 {
        return None;
    }
    let (mut base, mut k) = (n, 1u32);
    for &(p, filters) in &POWER_FILTERS {
        // As in `perfect_power128`, at most 6 roots are taken over all exponents together.
        for _ in 0..u128::BITS {
            if p * floor_bits >= u128::BITS - base.leading_zeros() {
                break;
            }
            if !filters
                .iter()
                .all(|&(m, mask)| (mask >> small_residue(base, m)) & 1 == 1)
            {
                break;
            }
            let root = iroot128(base, p);
            if root.checked_pow(p) != Some(base) {
                break;
            }
            base = root;
            k *= p;
        }
    }
    (k >= 2).then_some((base, k))
}

/// Montgomery arithmetic at either width, for the factoring methods that run the same way at both: [`Mont64`] with
/// `u64` residues and [`Mont128`] with `u128` residues. Residue arguments must be below the modulus.
pub(crate) trait Modular {
    /// The machine word.
    type W: Copy + Eq + Ord + From<u64> + Into<u128>;
    /// The width in bits, 64 or 128.
    const BITS: u32;
    /// The modulus n.
    fn modulus(&self) -> Self::W;
    /// The residue of 1.
    fn one(&self) -> Self::W;
    /// The residue of any value.
    fn to_m(&self, a: Self::W) -> Self::W;
    /// The value in `[0, n)` a residue stands for.
    // Named as `Mont64::from_m` and `Mont128::from_m` are, after the plan's interface.
    #[allow(clippy::wrong_self_convention)]
    fn from_m(&self, a: Self::W) -> Self::W;
    /// The product of two residues.
    fn mul(&self, a: Self::W, b: Self::W) -> Self::W;
    /// The square of a residue.
    fn sqr(&self, a: Self::W) -> Self::W;
    /// The sum of two residues.
    fn add(&self, a: Self::W, b: Self::W) -> Self::W;
    /// The difference of two residues.
    fn sub(&self, a: Self::W, b: Self::W) -> Self::W;
    /// A residue to the power `e`, which is below 2^[`Modular::BITS`] (as every `e` below the modulus is).
    fn pow(&self, base: Self::W, e: u128) -> Self::W;
    /// gcd(a, n). For a residue x·R mod n this is gcd(x, n), since R is a power of 2 and n is odd.
    fn gcd(&self, a: Self::W) -> Self::W;
    /// The inverse of a value (not a residue) modulo n, or `None` when gcd(a, n) > 1.
    fn inverse(&self, a: Self::W) -> Option<Self::W>;
}

macro_rules! impl_modular {
    ($mont:ty, $w:ty, $gcd:ident, $inv:ident) => {
        impl Modular for $mont {
            type W = $w;
            const BITS: u32 = <$w>::BITS;
            fn modulus(&self) -> $w {
                self.n
            }
            fn one(&self) -> $w {
                <$mont>::one(self)
            }
            fn to_m(&self, a: $w) -> $w {
                <$mont>::to_m(self, a)
            }
            fn from_m(&self, a: $w) -> $w {
                <$mont>::from_m(self, a)
            }
            #[inline(always)]
            fn mul(&self, a: $w, b: $w) -> $w {
                <$mont>::mul(self, a, b)
            }
            #[inline(always)]
            fn sqr(&self, a: $w) -> $w {
                <$mont>::sqr(self, a)
            }
            #[inline(always)]
            fn add(&self, a: $w, b: $w) -> $w {
                <$mont>::add(self, a, b)
            }
            #[inline(always)]
            fn sub(&self, a: $w, b: $w) -> $w {
                <$mont>::sub(self, a, b)
            }
            fn pow(&self, base: $w, e: u128) -> $w {
                debug_assert!(
                    e >> (<$w>::BITS - 1) >> 1 == 0,
                    "the exponent is wider than the modulus"
                );
                <$mont>::pow(self, base, e as $w)
            }
            fn gcd(&self, a: $w) -> $w {
                $gcd(a, self.n)
            }
            fn inverse(&self, a: $w) -> Option<$w> {
                $inv(a, self.n)
            }
        }
    };
}

impl_modular!(Mont64, u64, gcd64, invmod64);
impl_modular!(Mont128, u128, gcd128, invmod128);

/// A [`Modular`] that counts what it runs, for the tests that check the factoring methods' declared costs.
#[cfg(test)]
pub(crate) mod tally {
    use super::Modular;
    use core::cell::Cell;

    /// Counts the products (`to_m` and `from_m` included), gcds and inverses run through it.
    pub(crate) struct Tallied<M> {
        inner: M,
        pub(crate) products: Cell<u64>,
        pub(crate) gcds: Cell<u64>,
        pub(crate) inverses: Cell<u64>,
    }

    impl<M> Tallied<M> {
        pub(crate) fn new(inner: M) -> Tallied<M> {
            Tallied {
                inner,
                products: Cell::new(0),
                gcds: Cell::new(0),
                inverses: Cell::new(0),
            }
        }
    }

    fn bump(c: &Cell<u64>) {
        c.set(c.get() + 1);
    }

    impl<M: Modular> Modular for Tallied<M> {
        type W = M::W;
        const BITS: u32 = M::BITS;
        fn modulus(&self) -> M::W {
            self.inner.modulus()
        }
        fn one(&self) -> M::W {
            self.inner.one()
        }
        fn to_m(&self, a: M::W) -> M::W {
            bump(&self.products);
            self.inner.to_m(a)
        }
        fn from_m(&self, a: M::W) -> M::W {
            bump(&self.products);
            self.inner.from_m(a)
        }
        fn mul(&self, a: M::W, b: M::W) -> M::W {
            bump(&self.products);
            self.inner.mul(a, b)
        }
        fn sqr(&self, a: M::W) -> M::W {
            bump(&self.products);
            self.inner.sqr(a)
        }
        fn add(&self, a: M::W, b: M::W) -> M::W {
            self.inner.add(a, b)
        }
        fn sub(&self, a: M::W, b: M::W) -> M::W {
            self.inner.sub(a, b)
        }
        fn pow(&self, base: M::W, e: u128) -> M::W {
            // Left to right: a square per bit of e and a product per set bit.
            let products = u128::BITS - e.leading_zeros() + e.count_ones();
            self.products.set(self.products.get() + u64::from(products));
            self.inner.pow(base, e)
        }
        fn gcd(&self, a: M::W) -> M::W {
            bump(&self.gcds);
            self.inner.gcd(a)
        }
        fn inverse(&self, a: M::W) -> Option<M::W> {
            bump(&self.inverses);
            self.inner.inverse(a)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Stream;
    use alloc::vec::Vec;

    /// 2^64 − 59, the largest prime below 2^64.
    const P64: u64 = u64::MAX - 58;
    /// 2^127 − 1, a Mersenne prime.
    const M127: u128 = (1 << 127) - 1;

    /// The reference gcd, by Euclid's remainders.
    fn euclid(mut a: u128, mut b: u128) -> u128 {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    }

    fn draw128(s: &mut Stream) -> u128 {
        u128::from(s.next_u64()) | (u128::from(s.next_u64()) << 64)
    }

    /// An odd modulus above 1 of a random bit length.
    fn odd64(s: &mut Stream) -> u64 {
        let width = s.below(64) as u32;
        ((s.next_u64() >> width) | 1).max(3)
    }

    fn odd128(s: &mut Stream) -> u128 {
        let width = s.below(128) as u32;
        ((draw128(s) >> width) | 1).max(3)
    }

    /// Whether `r` is the floor of the k-th root of `n`: r^k ≤ n < (r + 1)^k, with an overflow counting as above n.
    fn is_floor_root(r: u128, n: u128, k: u32) -> bool {
        let at_most = |x: u128| x.checked_pow(k).is_some_and(|p| p <= n);
        at_most(r) && !r.checked_add(1).is_some_and(at_most)
    }

    #[test]
    fn mont_new_rejects_even_and_tiny() {
        for n in [0, 1, 2, 4, 1 << 63, u64::MAX - 1] {
            assert!(Mont64::new(n).is_none(), "{n}");
            assert!(Mont128::new(u128::from(n)).is_none(), "{n}");
        }
        assert!(Mont128::new(1 << 127).is_none());
        assert!(Mont128::new(u128::MAX - 1).is_none());
        assert!(Mont64::new(3).is_some() && Mont64::new(u64::MAX).is_some());
        assert!(Mont128::new(3).is_some() && Mont128::new(u128::MAX).is_some());
    }

    #[test]
    fn mont_matches_plain() {
        let fixed64 = [P64, u64::MAX, 3, 5, (1 << 63) + 1, (1 << 32) + 15];
        let fixed128 = [
            M127,
            u128::MAX,
            u128::from(P64),
            u128::from(u64::MAX),
            3,
            (1 << 64) + 1,
            (1 << 127) + 1,
            u128::MAX - 2,
        ];
        let mut s = Stream::new(&[5], 0, 0);
        for i in 0..10_000 {
            let n = if i % 4 == 0 {
                fixed64[(i / 4) % fixed64.len()]
            } else {
                odd64(&mut s)
            };
            let (a, b) = (s.next_u64(), s.next_u64());
            let e = s.next_u64() >> s.below(64);
            let m = Mont64::new(n).unwrap();
            let (am, bm) = (m.to_m(a), m.to_m(b));
            assert!(am < n && bm < n);
            let (ar, br) = (u128::from(a % n), u128::from(b % n));
            let wide = u128::from(n);
            assert_eq!(m.from_m(am), a % n);
            assert_eq!(m.from_m(m.mul(am, bm)), mulmod64(a, b, n), "{a} {b} {n}");
            assert_eq!(m.from_m(m.sqr(am)), mulmod64(a, a, n));
            assert_eq!(u128::from(m.from_m(m.add(am, bm))), (ar + br) % wide);
            assert_eq!(u128::from(m.from_m(m.sub(am, bm))), (ar + wide - br) % wide);
            assert_eq!(m.from_m(m.pow(am, e)), powmod64(a, e, n), "{a} {e} {n}");

            let n = if i % 4 == 0 {
                fixed128[(i / 4) % fixed128.len()]
            } else {
                odd128(&mut s)
            };
            let (a, b) = (draw128(&mut s), draw128(&mut s));
            let m = Mont128::new(n).unwrap();
            let (am, bm) = (m.to_m(a), m.to_m(b));
            assert!(am < n && bm < n);
            let (ar, br) = (a % n, b % n);
            assert_eq!(m.from_m(am), ar);
            assert_eq!(m.from_m(m.mul(am, bm)), mulmod128(a, b, n), "{a} {b} {n}");
            assert_eq!(m.from_m(m.sqr(am)), mulmod128(a, a, n));
            // Each sum and difference, reduced, in two words without overflow: ar + br < 2n ≤ 2^129.
            let (sum, carry) = ar.overflowing_add(br);
            let sum = if carry || sum >= n { sum.wrapping_sub(n) } else { sum };
            assert_eq!(m.from_m(m.add(am, bm)), sum);
            let diff = if ar >= br { ar - br } else { n - (br - ar) };
            assert_eq!(m.from_m(m.sub(am, bm)), diff);
            // Every fourth case, and the first passes over the fixed boundary moduli (which fall on i % 4 == 0).
            if i % 4 == 1 || (i % 4 == 0 && i < 4 * fixed128.len()) {
                let e = draw128(&mut s) >> s.below(128);
                assert_eq!(m.from_m(m.pow(am, e)), powmod128(a, e, n), "{a} {e} {n}");
            }
        }
    }

    #[test]
    fn mont_one_and_zero_exponent() {
        for n in [3, P64, u64::MAX] {
            let m = Mont64::new(n).unwrap();
            assert_eq!(m.from_m(m.one()), 1);
            assert_eq!(m.pow(m.to_m(12345), 0), m.one());
            assert_eq!(m.pow(m.to_m(0), 0), m.one());
            assert_eq!(m.pow(m.to_m(0), 5), 0);
        }
        for n in [3, M127, u128::MAX] {
            let m = Mont128::new(n).unwrap();
            assert_eq!(m.from_m(m.one()), 1);
            assert_eq!(m.pow(m.to_m(12345), 0), m.one());
            assert_eq!(m.pow(m.to_m(0), 5), 0);
        }
        // Fermat for the primes, by Montgomery and by the plain routines.
        let m = Mont64::new(P64).unwrap();
        assert_eq!(m.pow(m.to_m(3), P64 - 1), m.one());
        let m = Mont128::new(M127).unwrap();
        assert_eq!(m.pow(m.to_m(3), M127 - 1), m.one());
        let m = Mont128::new(u128::from(P64)).unwrap();
        assert_eq!(m.pow(m.to_m(3), u128::from(P64 - 1)), m.one());
    }

    #[test]
    fn plain_oracles_known_values() {
        // mulmod64 and powmod64.
        assert_eq!(powmod64(3, P64 - 1, P64), 1);
        assert_eq!(powmod64(2, 64, u64::MAX), 1);
        assert_eq!(mulmod64(u64::MAX, u64::MAX, P64), 58 * 58);
        assert_eq!(powmod64(7, 0, 10), 1);
        assert_eq!(powmod64(7, 0, 1), 0);
        assert_eq!(powmod64(0, 0, 10), 1);
        assert_eq!(powmod64(10, 3, 1001), 1000);
        assert_eq!(mulmod64(5, 6, 0), 0);
        assert_eq!(powmod64(5, 6, 0), 0);
        // mulmod128 and powmod128, on values whose residues are known.
        assert_eq!(mulmod128(1 << 64, 1 << 64, u128::MAX), 1);
        assert_eq!(mulmod128(u128::MAX - 1, u128::MAX - 1, u128::MAX), 1);
        assert_eq!(mulmod128(1 << 126, 4, M127), 2);
        assert_eq!(mulmod128(u128::MAX, u128::MAX, M127), 1);
        assert_eq!(powmod128(2, 127, M127), 1);
        assert_eq!(powmod128(3, M127 - 1, M127), 1);
        assert_eq!(powmod128(3, u128::from(P64 - 1), u128::from(P64)), 1);
        assert_eq!(powmod128(7, 0, 1), 0);
        assert_eq!(powmod128(0, 0, 10), 1);
        assert_eq!(mulmod128(5, 6, 0), 0);
        assert_eq!(powmod128(5, 6, 0), 0);
        // Full-width moduli (odd and even), computed separately with Python's integers.
        for (a, b, n, want) in [
            (
                0x9a16b7817e635bf8c22ae652fc34e72c,
                0x501a347207de3d91469435e2842ac221,
                0xdb3bdf606486a929f5d10f871d50750f,
                0xb485414fb3165e71cc23af04f2c8cc29,
            ),
            (
                0xdde56f0f8fe14ee000f63d532b72e3bb,
                0xdea9feaf1521ab2a3480e6f70000f66a,
                0x849ffc54bdd89f1eae4e8234dbb032dc,
                0x6ecc9862ee2d89e19b5d7fdbbf774fe6,
            ),
            (
                0x4dbd9c2de76a23d64e4cd245b2f6f30e,
                0xccb7827bf7e883bf3421ab8780caca22,
                0xfa709fdcb8c41c423b1383b3f99a4911,
                0x953a3c03632cd6405b9cafb899c1f179,
            ),
            (
                0x6ff0d92e227d6b14bd492b033b730a20,
                0x214fa82da8c709d5202652095248d139,
                0x8ca1351ff2b4db88998d20b5a382e8c2,
                0x30452bc525bfa4e9e2918952c0472472,
            ),
            (u128::MAX - 1, u128::MAX - 2, u128::MAX - 158, 0x5fac),
        ] {
            assert_eq!(mulmod128(a, b, n), want, "{a} {b} {n}");
            if let Some(m) = Mont128::new(n) {
                assert_eq!(m.from_m(m.mul(m.to_m(a), m.to_m(b))), want, "{a} {b} {n}");
            }
        }
        assert_eq!(
            powmod128(
                0x3f25c1f8feb787eb0b608d10897e6df1,
                0x9b8989fe8559e4599ffa0ffc75ba2eef,
                0xddc2a288512a8f3a229e389c095beea3
            ),
            0xccd60cfab65f02e5e610e75c83a4c419
        );
        // Against one-word arithmetic: products below 2^128, and any factors with a modulus below 2^64.
        let mut s = Stream::new(&[5], 1, 0);
        for _ in 0..10_000 {
            let (a, b) = (u128::from(s.next_u64()), u128::from(s.next_u64()));
            let n = (draw128(&mut s) >> s.below(128)).max(1);
            assert_eq!(mulmod128(a, b, n), a * b % n);
            let (a, b) = (draw128(&mut s), draw128(&mut s));
            let n = u64::try_from(n >> 64).unwrap().max(1);
            let small = u128::from(mulmod64((a % u128::from(n)) as u64, (b % u128::from(n)) as u64, n));
            assert_eq!(mulmod128(a, b, u128::from(n)), small);
            let e = s.next_u64();
            assert_eq!(
                powmod128(a, u128::from(e), u128::from(n)),
                u128::from(powmod64((a % u128::from(n)) as u64, e, n))
            );
        }
    }

    #[test]
    fn gcd_matches_euclid() {
        // Consecutive Fibonacci numbers F₉₂, F₉₃: Euclid's slowest pair below 2^64.
        let (f92, f93) = (7_540_113_804_746_346_429, 12_200_160_415_121_876_738);
        let edges64 = [0, 1, 2, 3, 1 << 62, 1 << 63, P64, u64::MAX, f92, f93];
        for a in edges64 {
            for b in edges64 {
                assert_eq!(u128::from(gcd64(a, b)), euclid(u128::from(a), u128::from(b)), "{a} {b}");
            }
        }
        let edges128 = [0, 1, 2, 1 << 127, M127, u128::MAX, u128::from(u64::MAX), u128::MAX / 3];
        for a in edges128 {
            for b in edges128 {
                assert_eq!(gcd128(a, b), euclid(a, b), "{a} {b}");
            }
        }
        let mut s = Stream::new(&[5], 2, 0);
        for _ in 0..10_000 {
            // A shared factor makes the gcd non-trivial often enough to matter.
            let g = s.next_u64() >> s.below(64);
            let a = (s.next_u64() >> s.below(64)).wrapping_mul(g);
            let b = (s.next_u64() >> s.below(64)).wrapping_mul(g);
            assert_eq!(u128::from(gcd64(a, b)), euclid(u128::from(a), u128::from(b)), "{a} {b}");
            let g = draw128(&mut s) >> s.below(128);
            let a = (draw128(&mut s) >> s.below(128)).wrapping_mul(g);
            let b = (draw128(&mut s) >> s.below(128)).wrapping_mul(g);
            assert_eq!(gcd128(a, b), euclid(a, b), "{a} {b}");
        }
    }

    #[test]
    fn inverse() {
        assert_eq!(invmod64(3, 7), Some(5));
        assert_eq!(invmod64(10, 7), Some(5));
        assert_eq!(invmod64(2, u64::MAX), Some(1 << 63));
        assert_eq!(invmod64(u64::MAX - 1, u64::MAX), Some(u64::MAX - 1));
        assert_eq!(invmod64(6, 9), None);
        assert_eq!(invmod64(0, 7), None);
        assert_eq!(invmod64(14, 7), None);
        assert_eq!(invmod64(2, 1 << 63), None);
        assert_eq!(invmod64(5, 1), Some(0));
        assert_eq!(invmod64(0, 1), Some(0));
        assert_eq!(invmod64(5, 0), None);
        let mut s = Stream::new(&[5], 3, 0);
        for i in 0..10_000 {
            let n = match i % 5 {
                0 => P64,
                1 => u64::MAX,
                _ => s.next_u64() >> s.below(64),
            };
            let a = s.next_u64() >> s.below(64);
            if n == 0 {
                assert_eq!(invmod64(a, n), None);
                continue;
            }
            if euclid(u128::from(a % n), u128::from(n)) == 1 {
                let inv = invmod64(a, n).unwrap();
                assert!(inv < n);
                assert_eq!(mulmod64(inv, a, n), 1 % n, "{a} {n}");
            } else {
                assert_eq!(invmod64(a, n), None, "{a} {n}");
            }
        }
    }

    #[test]
    fn inverse_128() {
        assert_eq!(invmod128(3, 7), Some(5));
        assert_eq!(invmod128(10, 7), Some(5));
        // 2^128 − 1 is odd: 2·2^127 = 2^128 ≡ 1.
        assert_eq!(invmod128(2, u128::MAX), Some(1 << 127));
        assert_eq!(invmod128(u128::MAX - 1, u128::MAX), Some(u128::MAX - 1));
        assert_eq!(invmod128(1, u128::MAX), Some(1));
        // 3 divides 2^128 − 1.
        assert_eq!(invmod128(3, u128::MAX), None);
        assert_eq!(invmod128(u128::MAX, u128::MAX), None);
        assert_eq!(invmod128(0, u128::MAX), None);
        assert_eq!(invmod128(0, 7), None);
        assert_eq!(invmod128(14, 7), None);
        assert_eq!(invmod128(2, 1 << 127), None);
        assert_eq!(invmod128(5, 1), Some(0));
        assert_eq!(invmod128(0, 1), Some(0));
        assert_eq!(invmod128(u128::MAX, 1), Some(0));
        assert_eq!(invmod128(5, 0), None);
        // The largest prime below 2^128, and a ≥ n.
        let p = u128::MAX - 158;
        assert_eq!(invmod128(p - 1, p), Some(p - 1));
        assert_eq!(invmod128(p + 1, p), Some(1));
        assert_eq!(invmod128(u128::MAX, p), invmod128(158, p));
        let mut s = Stream::new(&[5], 4, 0);
        for i in 0..10_000 {
            let n = match i % 5 {
                0 => M127,
                1 => u128::MAX,
                2 => u128::MAX - 158,
                _ => draw128(&mut s) >> s.below(128),
            };
            let a = draw128(&mut s) >> s.below(128);
            if n == 0 {
                assert_eq!(invmod128(a, n), None);
                continue;
            }
            if euclid(a % n, n) == 1 {
                let inv = invmod128(a, n).unwrap();
                assert!(inv < n);
                assert_eq!(mulmod128(inv, a, n), 1 % n, "{a} {n}");
            } else {
                assert_eq!(invmod128(a, n), None, "{a} {n}");
            }
            // Below 2^64 both widths agree.
            if let (Ok(a), Ok(n)) = (u64::try_from(a), u64::try_from(n)) {
                assert_eq!(invmod128(a.into(), n.into()), invmod64(a, n).map(u128::from), "{a} {n}");
            }
        }
    }

    #[test]
    fn isqrt_exact() {
        for k in [1u128, (1 << 32) - 1, 1 << 32, (1 << 64) - 1] {
            let square = k * k;
            for (x, want) in [(square - 1, k - 1), (square, k), (square + 1, k)] {
                let r = isqrt128(x);
                assert_eq!(r, want, "{x}");
                assert!(is_floor_root(r, x, 2), "{x}");
                if let Ok(x) = u64::try_from(x) {
                    assert_eq!(u128::from(isqrt64(x)), want, "{x}");
                }
            }
        }
        assert_eq!(isqrt64(0), 0);
        assert_eq!(isqrt64(u64::MAX), (1 << 32) - 1);
        assert_eq!(isqrt128(0), 0);
        assert_eq!(isqrt128(u128::MAX), (1 << 64) - 1);
        let mut s = Stream::new(&[5], 4, 0);
        for _ in 0..10_000 {
            let x = s.next_u64() >> s.below(64);
            assert!(is_floor_root(u128::from(isqrt64(x)), u128::from(x), 2), "{x}");
            let x = draw128(&mut s) >> s.below(128);
            assert!(is_floor_root(isqrt128(x), x, 2), "{x}");
        }
    }

    #[test]
    fn iroot_and_powers() {
        let p = u128::from(P64);
        assert_eq!(perfect_power128(3u128.pow(40)), Some((3, 40)));
        assert_eq!(perfect_power128(1 << 63), Some((2, 63)));
        assert_eq!(perfect_power128(p * p), Some((p, 2)));
        assert_eq!(perfect_power128(6), None);
        assert_eq!(perfect_power128(1), None);
        assert_eq!(perfect_power128(0), None);
        assert_eq!(perfect_power128(2), None);
        assert_eq!(perfect_power128(3), None);
        assert_eq!(perfect_power128(4), Some((2, 2)));
        assert_eq!(perfect_power128(8), Some((2, 3)));
        assert_eq!(perfect_power128(64), Some((2, 6)));
        assert_eq!(perfect_power128(1728), Some((12, 3)));
        assert_eq!(perfect_power128(1 << 64), Some((2, 64)));
        assert_eq!(perfect_power128(1 << 127), Some((2, 127)));
        assert_eq!(perfect_power128(3u128.pow(80)), Some((3, 80)));
        assert_eq!(perfect_power128(6u128.pow(49)), Some((6, 49)));
        assert_eq!(perfect_power128(10u128.pow(38)), Some((10, 38)));
        assert_eq!(perfect_power128(4_294_967_311u128.pow(2)), Some((4_294_967_311, 2)));
        assert_eq!(
            perfect_power128(u128::from(u64::MAX).pow(2)),
            Some((u128::from(u64::MAX), 2))
        );
        assert_eq!(perfect_power128(p * p - 1), None);
        assert_eq!(perfect_power128(p * p + 1), None);
        assert_eq!(perfect_power128(M127), None);
        assert_eq!(perfect_power128(u128::MAX), None);
        assert_eq!(perfect_power128(u128::from(P64) * 3), None);

        assert_eq!(iroot128(0, 3), 0);
        assert_eq!(iroot128(1, 3), 1);
        assert_eq!(iroot128(u128::MAX, 2), (1 << 64) - 1);
        assert_eq!(iroot128(u128::MAX, 3), 6_981_463_658_331);
        assert_eq!(iroot128(u128::MAX, 127), 2);
        assert_eq!(iroot128(u128::MAX, 128), 1);
        assert_eq!(iroot128(u128::MAX, u32::MAX), 1);
        assert_eq!(iroot128(1 << 127, 127), 2);
        assert_eq!(iroot128((1 << 127) - 1, 127), 1);
        assert_eq!(iroot128(12345, 1), 12345);
        assert_eq!(iroot128(12345, 0), 12345);
        for k in 2..=130 {
            for n in [u128::MAX, M127, 1 << 127, (1 << 64) + 1, u128::from(P64), 2, 3] {
                assert!(is_floor_root(iroot128(n, k), n, k), "{n} {k}");
            }
            // Exact powers and their neighbours.
            for b in [2u128, 3, 7, 10, 255, 65_537, 4_294_967_311, u128::from(P64)] {
                if let Some(power) = b.checked_pow(k) {
                    assert_eq!(iroot128(power, k), b, "{b} {k}");
                    assert_eq!(iroot128(power - 1, k), b - 1, "{b} {k}");
                    if let Some(next) = power.checked_add(1) {
                        assert_eq!(iroot128(next, k), b, "{b} {k}");
                    }
                }
            }
        }
        let mut s = Stream::new(&[5], 5, 0);
        for _ in 0..10_000 {
            let n = draw128(&mut s) >> s.below(128);
            let k = 2 + s.below(127) as u32;
            assert!(is_floor_root(iroot128(n, k), n, k), "{n} {k}");
        }
    }

    #[test]
    fn small_prime_exponents_are_the_primes_below_128() {
        let primes: alloc::vec::Vec<u32> = (2..128).filter(|&p| (2..p).all(|d| p % d != 0)).collect();
        assert_eq!(PRIME_EXPONENTS.as_slice(), primes.as_slice());
    }

    #[test]
    fn perfect_powers_above_a_floor_match_the_full_test() {
        // Products of powers of primes above each floor, with their neighbours.
        let primes = [257u128, 263, 4099, 4111, 65_537, 1_000_003, 4_294_967_311];
        let mut s = Stream::new(&[5], 7, 0);
        for floor in [8u32, 10, 12, 16] {
            let above: Vec<u128> = primes.iter().copied().filter(|&p| p > 1 << floor).collect();
            let mut cases = Vec::new();
            for &p in &above {
                for k in 1..=15 {
                    let Some(power) = p.checked_pow(k) else { break };
                    cases.push(power);
                    for &q in &above {
                        cases.extend(power.checked_mul(q));
                        cases.extend(power.checked_mul(q).and_then(|x| x.checked_pow(2)));
                        cases.extend(power.checked_mul(q).and_then(|x| x.checked_pow(3)));
                    }
                }
            }
            // Random odd numbers with no factor up to 2^floor (the floors below 2^16 only: the search is slow).
            if floor < 16 {
                for _ in 0..300 {
                    let n = draw128(&mut s) >> s.below(100) | 1;
                    if (3..=1u128 << floor).step_by(2).all(|d| !n.is_multiple_of(d)) {
                        cases.push(n);
                    }
                }
            }
            for &n in &cases {
                assert_eq!(
                    perfect_power_above(n, floor),
                    perfect_power128(n),
                    "{n} above 2^{floor}"
                );
            }
        }
        assert_eq!(perfect_power_above(4099u128.pow(10), 12), Some((4099, 10)));
        assert_eq!(perfect_power_above(65_537u128.pow(7), 16), Some((65_537, 7)));
        assert_eq!(perfect_power_above(1 << 20, 4), Some((2, 20)));
        // Each filter mask holds exactly the k-th powers.
        for (k, filters) in POWER_FILTERS {
            for (m, mask) in filters {
                for r in 0..m {
                    let power = (0..m)
                        .any(|x| (0..k).fold(1u128, |acc, _| acc * u128::from(x) % u128::from(m)) == u128::from(r));
                    assert_eq!((mask >> r) & 1 == 1, power, "{r} mod {m}, k = {k}");
                }
            }
        }
        for _ in 0..1000 {
            let n = draw128(&mut s);
            for m in [7u32, 11, 64, 113, 127, 128] {
                assert_eq!(u128::from(small_residue(n, m)), n % u128::from(m));
            }
        }
    }
}
