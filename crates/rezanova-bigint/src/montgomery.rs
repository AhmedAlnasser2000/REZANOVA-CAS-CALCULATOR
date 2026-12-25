// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Montgomery arithmetic for odd moduli (Montgomery, "Modular multiplication without trial division",
//! Mathematics of Computation 44, 1985), with the CIOS product of Koç, Acar and Kaliski (IEEE Micro 16(3), 1996),
//! and modular exponentiation for any positive modulus.

use alloc::vec::Vec;

use crate::limb::{LIMB_BITS, Limb, add_carry, mul_add2};
use crate::nat;
use crate::repr::BigInt;
use crate::residue::{Mark, reduce_once};

/// A prepared odd modulus `m > 1` for repeated Montgomery products.
///
/// For a single product or power there are [`mod_mul`](Self::mod_mul) and [`mod_pow`](Self::mod_pow). In a long chain the
/// numbers should stay in the form: [`enter`](Self::enter) gives a [`Residue`](crate::Residue), and all operations on
/// residues are methods of the context.
#[derive(Clone)]
pub struct MontgomeryCtx {
    modulus: BigInt,
    pub(crate) m: Vec<Limb>,
    /// `−m⁻¹ mod B`.
    minv: Limb,
    /// `R mod m` with `R = B^n`, padded to `n` digits: the number 1 in the form.
    pub(crate) one: Vec<Limb>,
    /// `R² mod m`, padded to `n` digits.
    pub(crate) r2: Vec<Limb>,
    pub(crate) mark: Mark,
}

/// Only the modulus: the rest depends on the digit size of the build.
impl core::fmt::Debug for MontgomeryCtx {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("MontgomeryCtx")
            .field("modulus", &self.modulus)
            .finish_non_exhaustive()
    }
}

/// Writes a normalized magnitude below `m` to `out`, padded to exactly `n` digits.
fn pad_into(out: &mut Vec<Limb>, mag: &[Limb], n: usize) {
    out.clear();
    out.extend_from_slice(mag);
    out.resize(n, 0);
}

impl MontgomeryCtx {
    /// Prepares `m`; `None` unless `m` is odd and greater than 1.
    pub fn new(m: &BigInt) -> Option<MontgomeryCtx> {
        if !m.is_odd() || *m <= BigInt::ONE {
            return None;
        }
        let (_, mag) = m.parts();
        let mv = mag.slice().to_vec();
        let n = mv.len();
        // Newton–Hensel lifting: x = m0 is an inverse modulo 8, and each step doubles the correct bits.
        let m0 = mv[0];
        let mut inv = m0;
        for _ in 0..6 {
            inv = inv.wrapping_mul((2 as Limb).wrapping_sub(m0.wrapping_mul(inv)));
        }
        debug_assert_eq!(m0.wrapping_mul(inv), 1);
        // R mod m first: its quotient has one digit, so this division is short. Then R² mod m from it, the one long
        // division that was needed before too.
        let r_bits = n as u64 * u64::from(LIMB_BITS);
        let one = BigInt::ONE.shl(r_bits).checked_rem_euclid(m)?;
        let square = one.shl(r_bits).checked_rem_euclid(m)?;
        let digits = |x: &BigInt| {
            let mut out = Vec::with_capacity(n);
            pad_into(&mut out, x.parts().1.slice(), n);
            out
        };
        Some(MontgomeryCtx {
            modulus: m.clone(),
            one: digits(&one),
            r2: digits(&square),
            m: mv,
            minv: inv.wrapping_neg(),
            mark: Mark::of(m),
        })
    }

    /// The modulus.
    pub fn modulus(&self) -> &BigInt {
        &self.modulus
    }

    /// `out = a·b·R⁻¹ mod m` for `n`-digit `a, b < m` (CIOS), with `t` as working memory. What both held does not matter.
    pub(crate) fn product_into(&self, out: &mut Vec<Limb>, a: &[Limb], b: &[Limb], t: &mut Vec<Limb>) {
        let n = self.m.len();
        t.clear();
        t.resize(n + 2, 0);
        // Plain slices of known length, so that the loops need not look at a vector's length on every step.
        let (t, a, m) = (&mut t[..n + 2], &a[..n], &self.m[..n]);
        for &bi in b.iter().take(n) {
            let mut c = 0;
            for j in 0..n {
                let (lo, hi) = mul_add2(a[j], bi, t[j], c);
                t[j] = lo;
                c = hi;
            }
            let (s, c1) = add_carry(t[n], c, 0);
            t[n] = s;
            t[n + 1] = c1;
            let mi = t[0].wrapping_mul(self.minv);
            let (_, mut c) = mul_add2(mi, m[0], t[0], 0);
            for j in 1..n {
                let (lo, hi) = mul_add2(mi, m[j], t[j], c);
                t[j - 1] = lo;
                c = hi;
            }
            let (s, c2) = add_carry(t[n], c, 0);
            t[n - 1] = s;
            t[n] = t[n + 1] + c2;
        }
        // t < 2m: one conditional subtraction.
        let over = t[n];
        reduce_once(&mut t[..n], over, m);
        out.clear();
        out.extend_from_slice(&t[..n]);
    }

    /// `out = a mod m`, padded to `n` digits. It asks for new memory only when `a` must be divided.
    pub(crate) fn reduce_into(&self, out: &mut Vec<Limb>, a: &BigInt) {
        let n = self.m.len();
        if !a.is_negative() && *a < self.modulus {
            pad_into(out, a.parts().1.slice(), n);
        } else {
            let r = a.checked_rem_euclid(&self.modulus).unwrap_or(BigInt::ZERO);
            pad_into(out, r.parts().1.slice(), n);
        }
    }

    /// The number of the digits `x`, which are in the form.
    pub(crate) fn leave_form(&self, x: &[Limb]) -> BigInt {
        let (mut out, mut t, mut unit) = (Vec::new(), Vec::new(), Vec::new());
        pad_into(&mut unit, &[1], self.m.len());
        self.product_into(&mut out, x, &unit, &mut t);
        BigInt::from_parts(false, out)
    }

    /// `(a·b) mod m` in `[0, m)`.
    pub fn mod_mul(&self, a: &BigInt, b: &BigInt) -> BigInt {
        let (mut x, mut y, mut t) = (Vec::new(), Vec::new(), Vec::new());
        self.reduce_into(&mut x, a);
        self.reduce_into(&mut y, b);
        // a·b·R⁻¹, then times R²·R⁻¹: no number enters the form.
        let mut out = Vec::new();
        self.product_into(&mut out, &x, &y, &mut t);
        self.product_into(&mut x, &out, &self.r2, &mut t);
        BigInt::from_parts(false, x)
    }

    /// `base^e mod m` in `[0, m)` for `e ≥ 0`, by a fixed window; `None` for a negative exponent.
    pub fn mod_pow(&self, base: &BigInt, e: &BigInt) -> Option<BigInt> {
        if e.is_negative() {
            return None;
        }
        let (mut x, mut form, mut t) = (Vec::new(), Vec::new(), Vec::new());
        self.reduce_into(&mut x, base);
        self.product_into(&mut form, &x, &self.r2, &mut t);
        Some(self.leave_form(&self.power(&form, e, &mut t)))
    }

    /// `base^e` for `e ≥ 0`, both in the form, by a fixed window.
    pub(crate) fn power(&self, base: &[Limb], e: &BigInt, t: &mut Vec<Limb>) -> Vec<Limb> {
        let bits = e.bit_len();
        if bits == 0 {
            return self.one.clone();
        }
        // The window only changes speed, never the result.
        let w: u64 = match bits {
            0..=8 => 1,
            9..=64 => 3,
            65..=512 => 4,
            513..=2048 => 5,
            _ => 6,
        };
        let mut table = Vec::with_capacity(1 << w);
        table.push(self.one.clone());
        table.push(base.to_vec());
        for i in 2..(1usize << w) {
            let mut next = Vec::with_capacity(self.m.len());
            self.product_into(&mut next, &table[i - 1], base, t);
            table.push(next);
        }
        let (_, emag) = e.parts();
        let emag = emag.slice();
        let digit = |k: u64| {
            let mut digit = 0usize;
            for bit in (0..w).rev() {
                digit = (digit << 1) | usize::from(nat::bit(emag, k * w + bit));
            }
            digit
        };
        let windows = bits.div_ceil(w);
        // The highest window has a bit that is set.
        let mut acc = table[digit(windows - 1)].clone();
        let mut next = Vec::with_capacity(self.m.len());
        for k in (0..windows - 1).rev() {
            for _ in 0..w {
                self.product_into(&mut next, &acc, &acc, t);
                core::mem::swap(&mut acc, &mut next);
            }
            let digit = digit(k);
            if digit != 0 {
                self.product_into(&mut next, &acc, &table[digit], t);
                core::mem::swap(&mut acc, &mut next);
            }
        }
        acc
    }
}

impl BigInt {
    /// `self^e mod m` in `[0, m)`; `None` when `m ≤ 0` or `e < 0`. Odd moduli use Montgomery products; even
    /// moduli use plain products and remainders.
    pub fn mod_pow(&self, e: &BigInt, m: &BigInt) -> Option<BigInt> {
        if !m.is_positive() || e.is_negative() {
            return None;
        }
        if m.is_one() {
            return Some(BigInt::ZERO);
        }
        if let Some(ctx) = MontgomeryCtx::new(m) {
            return ctx.mod_pow(self, e);
        }
        let base = self.checked_rem_euclid(m)?;
        let mut acc = BigInt::ONE;
        let (_, emag) = e.parts();
        let emag = emag.slice();
        for k in (0..e.bit_len()).rev() {
            acc = acc.square().checked_rem_euclid(m)?;
            if nat::bit(emag, k) {
                acc = (&acc * &base).checked_rem_euclid(m)?;
            }
        }
        Some(acc)
    }
}
