// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! GF(p) for primes below 2^62 (X1 specification, X1a): the family for transforms longer than the 31-bit Fourier
//! primes allow (the user's decision of 2026-12-15). Montgomery form with R = 2^64, reduced by high parts:
//! with `m = lo(t)·p⁻¹ mod 2^64`, `lo(m·p) = lo(t)`, so `(t − m·p)/2^64 = hi(t) − hi(m·p)` exactly, in `(−p, p)`.
//!
//! The 128-bit product comes from Rust's `u128` natively and from four 32-bit products in WebAssembly, where the
//! measured split product was the faster one (the wide-arithmetic instructions are off in today's browsers); both
//! give the same bits, and the tests check one against the other.

use super::field::PrimeField;

/// The 128-bit product `(lo, hi)` of two 64-bit words.
#[inline(always)]
pub fn wide_mul(a: u64, b: u64) -> (u64, u64) {
    #[cfg(target_arch = "wasm32")]
    {
        wide_mul_split(a, b)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let t = a as u128 * b as u128;
        (t as u64, (t >> 64) as u64)
    }
}

/// The 128-bit product from four 32 × 32-bit products.
#[inline(always)]
pub fn wide_mul_split(a: u64, b: u64) -> (u64, u64) {
    let (a0, a1) = (a & 0xffff_ffff, a >> 32);
    let (b0, b1) = (b & 0xffff_ffff, b >> 32);
    let p00 = a0 * b0;
    let p01 = a0 * b1;
    let p10 = a1 * b0;
    let p11 = a1 * b1;
    let mid = (p00 >> 32) + (p01 & 0xffff_ffff) + (p10 & 0xffff_ffff);
    (
        (p00 & 0xffff_ffff) | (mid << 32),
        p11 + (p01 >> 32) + (p10 >> 32) + (mid >> 32),
    )
}

/// GF(p) for an odd prime `p < 2^62`, in Montgomery form with R = 2^64.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fp62 {
    /// The prime.
    pub p: u64,
    /// `p⁻¹ mod 2^64`.
    pub p_inv: u64,
    /// `R² mod p = 2^128 mod p`.
    pub r2: u64,
    /// `R mod p`, the element one.
    pub r1: u64,
}

impl Fp62 {
    /// The field of the odd prime `p < 2^62` (the caller supplies a prime).
    pub fn new(p: u64) -> Fp62 {
        assert!(
            p % 2 == 1 && p > 2 && p < (1 << 62),
            "Fp62 needs an odd prime below 2^62"
        );
        let mut inv: u64 = 1;
        for _ in 0..6 {
            inv = inv.wrapping_mul(2u64.wrapping_sub(p.wrapping_mul(inv)));
        }
        let r1 = ((1u128 << 64) % p as u128) as u64;
        let r2 = (r1 as u128 * r1 as u128 % p as u128) as u64;
        Fp62 { p, p_inv: inv, r2, r1 }
    }

    /// `t·2^{−64} mod p` for `t = hi·2^64 + lo < p·2^64`.
    #[inline(always)]
    fn reduce(&self, lo: u64, hi: u64) -> u64 {
        let m = lo.wrapping_mul(self.p_inv);
        let (_, mh) = wide_mul(m, self.p);
        let r = hi.wrapping_sub(mh);
        r.wrapping_add(self.p & ((hi < mh) as u64).wrapping_neg())
    }
}

impl PrimeField for Fp62 {
    type Elem = u64;
    type Const = u64;

    #[inline(always)]
    fn modulus(&self) -> u64 {
        self.p
    }
    #[inline(always)]
    fn elem(&self, x: u64) -> u64 {
        let (lo, hi) = wide_mul(x % self.p, self.r2);
        self.reduce(lo, hi)
    }
    #[inline(always)]
    fn value(&self, a: u64) -> u64 {
        self.reduce(a, 0)
    }
    #[inline(always)]
    fn one(&self) -> u64 {
        self.r1
    }
    #[inline(always)]
    fn add(&self, a: u64, b: u64) -> u64 {
        let s = a + b; // < 2^63
        s.min(s.wrapping_sub(self.p))
    }
    #[inline(always)]
    fn sub(&self, a: u64, b: u64) -> u64 {
        let d = a.wrapping_sub(b);
        d.min(d.wrapping_add(self.p))
    }
    #[inline(always)]
    fn mul(&self, a: u64, b: u64) -> u64 {
        let (lo, hi) = wide_mul(a, b);
        self.reduce(lo, hi)
    }
    #[inline(always)]
    fn constant(&self, a: u64) -> u64 {
        a
    }
    #[inline(always)]
    fn mul_const(&self, b: u64, c: u64) -> u64 {
        self.mul(b, c)
    }
}
