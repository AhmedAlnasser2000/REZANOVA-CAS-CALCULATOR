// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Montgomery arithmetic for odd moduli (Montgomery, "Modular multiplication without trial division",
//! Mathematics of Computation 44, 1985), with the CIOS product of Koç, Acar and Kaliski (IEEE Micro 16(3), 1996),
//! and modular exponentiation for any positive modulus.

use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;

use crate::limb::{LIMB_BITS, Limb, add_carry, mul_add2};
use crate::nat;
use crate::repr::BigInt;

/// A prepared odd modulus `m > 1` for repeated Montgomery products.
#[derive(Clone, Debug)]
pub struct MontgomeryCtx {
    modulus: BigInt,
    m: Vec<Limb>,
    /// `−m⁻¹ mod B`.
    minv: Limb,
    /// `R² mod m` with `R = B^n`, padded to `n` digits.
    r2: Vec<Limb>,
}

/// Pads a normalized magnitude below `m` to exactly `n` digits.
fn padded(mag: &[Limb], n: usize) -> Vec<Limb> {
    let mut v = vec![0; n];
    v[..mag.len()].copy_from_slice(mag);
    v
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
        let r2 = BigInt::ONE
            .shl(2 * n as u64 * u64::from(LIMB_BITS))
            .checked_rem_euclid(m)?;
        let (_, r2mag) = r2.parts();
        Some(MontgomeryCtx {
            modulus: m.clone(),
            r2: padded(r2mag.slice(), n),
            m: mv,
            minv: inv.wrapping_neg(),
        })
    }

    /// The modulus.
    pub fn modulus(&self) -> &BigInt {
        &self.modulus
    }

    /// `a·b·R⁻¹ mod m` for `n`-digit `a, b < m` (CIOS).
    fn mont_mul(&self, a: &[Limb], b: &[Limb]) -> Vec<Limb> {
        let n = self.m.len();
        let mut t = vec![0; n + 2];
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
            let (_, mut c) = mul_add2(mi, self.m[0], t[0], 0);
            for j in 1..n {
                let (lo, hi) = mul_add2(mi, self.m[j], t[j], c);
                t[j - 1] = lo;
                c = hi;
            }
            let (s, c2) = add_carry(t[n], c, 0);
            t[n - 1] = s;
            t[n] = t[n + 1] + c2;
        }
        // t < 2m: one conditional subtraction.
        let top = nat::trimmed(&t[..=n]);
        let mut out = if nat::cmp(top, &self.m) != Ordering::Less {
            nat::add::sub(top, &self.m)
        } else {
            top.to_vec()
        };
        out.resize(n, 0);
        out
    }

    fn enter_mont(&self, a: &BigInt) -> Vec<Limb> {
        let r = a.checked_rem_euclid(&self.modulus).unwrap_or(BigInt::ZERO);
        let (_, mag) = r.parts();
        self.mont_mul(&padded(mag.slice(), self.m.len()), &self.r2)
    }

    fn leave_mont(&self, x: &[Limb]) -> BigInt {
        let mut one = vec![0; self.m.len()];
        one[0] = 1;
        BigInt::from_parts(false, self.mont_mul(x, &one))
    }

    /// `(a·b) mod m` in `[0, m)`.
    pub fn mod_mul(&self, a: &BigInt, b: &BigInt) -> BigInt {
        let am = self.enter_mont(a);
        let bm = self.enter_mont(b);
        self.leave_mont(&self.mont_mul(&am, &bm))
    }

    /// `base^e mod m` in `[0, m)` for `e ≥ 0`, by a fixed window; `None` for a negative exponent.
    pub fn mod_pow(&self, base: &BigInt, e: &BigInt) -> Option<BigInt> {
        if e.is_negative() {
            return None;
        }
        let bits = e.bit_len();
        if bits == 0 {
            return Some(BigInt::ONE);
        }
        // The window only changes speed, never the result.
        let w: u64 = match bits {
            0..=8 => 1,
            9..=64 => 3,
            65..=512 => 4,
            513..=2048 => 5,
            _ => 6,
        };
        let b = self.enter_mont(base);
        let one = self.enter_mont(&BigInt::ONE);
        let mut table = Vec::with_capacity(1 << w);
        table.push(one.clone());
        for i in 1..(1usize << w) {
            let next = self.mont_mul(&table[i - 1], &b);
            table.push(next);
        }
        let (_, emag) = e.parts();
        let emag = emag.slice();
        let windows = bits.div_ceil(w);
        let mut acc = one;
        for k in (0..windows).rev() {
            for _ in 0..w {
                acc = self.mont_mul(&acc, &acc);
            }
            let mut digit = 0usize;
            for bit in (0..w).rev() {
                digit = (digit << 1) | usize::from(nat::bit(emag, k * w + bit));
            }
            if digit != 0 {
                acc = self.mont_mul(&acc, &table[digit]);
            }
        }
        Some(self.leave_mont(&acc))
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
