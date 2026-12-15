// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Arithmetic modulo a word-size prime (X1 specification, X1a). [`PrimeField`] is what the transforms, the
//! polynomials and the chains are written against; [`Fp31`] implements it for primes below 2^31 and
//! [`super::field62::Fp62`] for primes below 2^62.
//!
//! **Representation.** An element is kept in Montgomery form, `a·R mod p` (R = 2^32 here), always in `[0, p)`; zero is
//! 0. A product needs one reduction (REDC); sums and differences are branch-free (`min(s, s − p)`, van der Hoeven,
//! Lecerf and Quintin 2016 §2.1). Multiplying by a value used many times (a twiddle, a quotient coefficient) goes
//! through a [`PrimeField::Const`]: for `Fp31` Shoup's precomputed quotient (Harvey 2014, Algorithm 2), which keeps the
//! other operand's representation, so it serves Montgomery-form data unchanged.

use alloc::vec::Vec;

/// A prime field with word-size elements.
pub trait PrimeField: Copy {
    /// An element in the field's internal form.
    type Elem: Copy + PartialEq + Eq + Default + core::fmt::Debug;
    /// A value prepared for repeated multiplication.
    type Const: Copy + core::fmt::Debug;
    /// The prime.
    fn modulus(&self) -> u64;
    /// The element of the residue of `x` (any 64-bit value).
    fn elem(&self, x: u64) -> Self::Elem;
    /// The standard residue in `[0, p)` of an element.
    fn value(&self, a: Self::Elem) -> u64;
    /// One.
    fn one(&self) -> Self::Elem;
    /// `a + b`.
    fn add(&self, a: Self::Elem, b: Self::Elem) -> Self::Elem;
    /// `a − b`.
    fn sub(&self, a: Self::Elem, b: Self::Elem) -> Self::Elem;
    /// `a·b`.
    fn mul(&self, a: Self::Elem, b: Self::Elem) -> Self::Elem;
    /// `a·b + c·d`, with one reduction where the representation allows it.
    fn mul_add(&self, a: Self::Elem, b: Self::Elem, c: Self::Elem, d: Self::Elem) -> Self::Elem {
        self.add(self.mul(a, b), self.mul(c, d))
    }
    /// `a·b − c·d`.
    fn mul_sub(&self, a: Self::Elem, b: Self::Elem, c: Self::Elem, d: Self::Elem) -> Self::Elem {
        self.sub(self.mul(a, b), self.mul(c, d))
    }
    /// `a` prepared for repeated multiplication.
    fn constant(&self, a: Self::Elem) -> Self::Const;
    /// `b·c`, with `c` prepared by [`PrimeField::constant`]; equal to `mul(b, a)`.
    fn mul_const(&self, b: Self::Elem, c: Self::Const) -> Self::Elem;
    /// Zero.
    #[inline]
    fn zero(&self) -> Self::Elem {
        Self::Elem::default()
    }
    /// Whether `a` is zero.
    #[inline]
    fn is_zero(&self, a: Self::Elem) -> bool {
        a == Self::Elem::default()
    }
    /// `−a`.
    #[inline]
    fn neg(&self, a: Self::Elem) -> Self::Elem {
        self.sub(self.zero(), a)
    }
    /// `a^e`.
    fn pow(&self, a: Self::Elem, mut e: u64) -> Self::Elem {
        let mut r = self.one();
        let mut b = a;
        while e > 0 {
            if e & 1 == 1 {
                r = self.mul(r, b);
            }
            b = self.mul(b, b);
            e >>= 1;
        }
        r
    }
    /// The forward transform of [`super::ntt::forward`] by a faster kernel where the build has one; `false` when it
    /// has none, and the portable code runs instead (same bits either way).
    fn forward_fast(&self, a: &mut [Self::Elem], twiddles: &[Self::Const]) -> bool {
        let _ = (a, twiddles);
        false
    }
    /// The generic-pattern tile of [`super::tile::principal_tile`] by a faster kernel where the build has one: `None`
    /// when it has none; otherwise the same result as the portable tile.
    fn tile_fast(
        &self,
        t: usize,
        m: usize,
        a: &[Self::Elem],
        b: &[Self::Elem],
        out: &mut [Self::Elem],
    ) -> Option<bool> {
        let _ = (t, m, a, b, out);
        None
    }
    /// The crossing row of the truncated transform: for `j < m`, `(x[u+j], x[v+j]) ← (a + w·c, a − w·c)` with
    /// `(a, c) = (x[u+j], x[v+j])` (the second only when `both`); `false` when the build has no faster kernel (the
    /// portable loop then runs; same bits either way).
    fn tft_cross(&self, x: &mut [Self::Elem], u: usize, v: usize, m: usize, w: Self::Const, both: bool) -> bool {
        let _ = (x, u, v, m, w, both);
        false
    }
    /// The inverse row: `(x[u+j], x[v+j]) ← ((a + c)·h, (a − c)·h·wi)` for `j < m`; `false` without a faster kernel.
    fn tft_uncross(&self, x: &mut [Self::Elem], u: usize, v: usize, m: usize, h: Self::Const, wi: Self::Const) -> bool {
        let _ = (x, u, v, m, h, wi);
        false
    }
    /// `1/a`, or `None` for zero (Fermat: `a^(p − 2)`).
    fn inv(&self, a: Self::Elem) -> Option<Self::Elem> {
        if self.is_zero(a) {
            None
        } else {
            Some(self.pow(a, self.modulus() - 2))
        }
    }
}

/// The inverses of all of `x` with one field inversion and 3(n − 1) products (Montgomery's trick), or `None` if one of
/// them is zero. `out` and `x` have the same length.
pub fn batch_inverse<F: PrimeField>(f: &F, x: &[F::Elem], out: &mut [F::Elem]) -> Option<()> {
    let n = x.len();
    if n == 0 {
        return Some(());
    }
    // out[i] = x_0 ⋯ x_i for now
    let mut acc = x[0];
    out[0] = acc;
    for i in 1..n {
        acc = f.mul(acc, x[i]);
        out[i] = acc;
    }
    let mut inv = f.inv(acc)?;
    for i in (1..n).rev() {
        let prefix = out[i - 1];
        out[i] = f.mul(inv, prefix);
        inv = f.mul(inv, x[i]);
    }
    out[0] = inv;
    Some(())
}

/// GF(p) for an odd prime `p < 2^31`, in Montgomery form with R = 2^32.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fp31 {
    /// The prime.
    pub p: u32,
    /// `−p⁻¹ mod 2^32`.
    pub p_neg_inv: u32,
    /// `R² mod p = 2^64 mod p`.
    pub r2: u32,
    /// `R mod p`, the element one.
    pub r1: u32,
}

/// A value prepared for repeated multiplication in [`Fp31`]: Shoup's `(w, ⌊w·2^32/p⌋)` with `w` the standard residue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shoup {
    /// The standard residue `w`.
    pub w: u32,
    /// `⌊w·2^32/p⌋`.
    pub q: u32,
}

impl Fp31 {
    /// The field of the odd prime `p < 2^31` (the caller supplies a prime; see [`super::primes`]).
    pub fn new(p: u32) -> Fp31 {
        assert!(
            p % 2 == 1 && p > 2 && p < (1 << 31),
            "Fp31 needs an odd prime below 2^31"
        );
        let mut inv: u32 = 1; // Newton's iteration for p⁻¹ mod 2^32: each step doubles the correct bits
        for _ in 0..5 {
            inv = inv.wrapping_mul(2u32.wrapping_sub(p.wrapping_mul(inv)));
        }
        let r1 = ((1u64 << 32) % p as u64) as u32;
        let r2 = (r1 as u64 * r1 as u64 % p as u64) as u32;
        Fp31 {
            p,
            p_neg_inv: inv.wrapping_neg(),
            r2,
            r1,
        }
    }

    /// Montgomery reduction of `t < p·2^32`: `t·2^{−32} mod p` in `[0, p)`.
    #[inline(always)]
    pub fn redc(&self, t: u64) -> u32 {
        let m = (t as u32).wrapping_mul(self.p_neg_inv);
        // t + m·p < p·2^32 + 2^32·p < 2^64 for p < 2^31, and the quotient is below 2p.
        let u = ((t + m as u64 * self.p as u64) >> 32) as u32;
        u.min(u.wrapping_sub(self.p))
    }

    /// Shoup's product `w·b mod p` for any `b < 2^32` (Harvey 2014, Theorem 1).
    #[inline(always)]
    pub fn shoup(&self, b: u32, c: Shoup) -> u32 {
        let q = ((c.q as u64 * b as u64) >> 32) as u32;
        let r = c.w.wrapping_mul(b).wrapping_sub(q.wrapping_mul(self.p));
        r.min(r.wrapping_sub(self.p))
    }

    /// Shoup's constant for the standard residue `w < p`.
    #[inline]
    pub fn shoup_of(&self, w: u32) -> Shoup {
        Shoup {
            w,
            q: (((w as u64) << 32) / self.p as u64) as u32,
        }
    }
}

impl PrimeField for Fp31 {
    type Elem = u32;
    type Const = Shoup;

    #[inline(always)]
    fn modulus(&self) -> u64 {
        self.p as u64
    }
    #[inline(always)]
    fn elem(&self, x: u64) -> u32 {
        self.redc((x % self.p as u64) * self.r2 as u64)
    }
    #[inline(always)]
    fn value(&self, a: u32) -> u64 {
        self.redc(a as u64) as u64
    }
    #[inline(always)]
    fn one(&self) -> u32 {
        self.r1
    }
    #[inline(always)]
    fn add(&self, a: u32, b: u32) -> u32 {
        let s = a + b; // < 2^32
        s.min(s.wrapping_sub(self.p))
    }
    #[inline(always)]
    fn sub(&self, a: u32, b: u32) -> u32 {
        let d = a.wrapping_sub(b);
        d.min(d.wrapping_add(self.p))
    }
    #[inline(always)]
    fn mul(&self, a: u32, b: u32) -> u32 {
        self.redc(a as u64 * b as u64)
    }
    #[inline(always)]
    fn mul_add(&self, a: u32, b: u32, c: u32, d: u32) -> u32 {
        // a·b + c·d < 2p² < p·2^32: one reduction.
        self.redc(a as u64 * b as u64 + c as u64 * d as u64)
    }
    #[inline(always)]
    fn mul_sub(&self, a: u32, b: u32, c: u32, d: u32) -> u32 {
        // a·b + c·(p − d) ≡ a·b − c·d, both terms below p².
        let dn = if d == 0 { 0 } else { self.p - d };
        self.redc(a as u64 * b as u64 + c as u64 * dn as u64)
    }
    #[inline]
    fn constant(&self, a: u32) -> Shoup {
        // mul(b, a) = b·a·R⁻¹: Shoup's product by w = a·R⁻¹, the standard residue of a.
        self.shoup_of(self.redc(a as u64))
    }
    #[inline(always)]
    fn mul_const(&self, b: u32, c: Shoup) -> u32 {
        self.shoup(b, c)
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    fn forward_fast(&self, a: &mut [u32], twiddles: &[Shoup]) -> bool {
        if a.len() < 8 {
            return false;
        }
        super::simd::ntt_forward(self, a, twiddles);
        true
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    fn tft_cross(&self, x: &mut [u32], u: usize, v: usize, m: usize, w: Shoup, both: bool) -> bool {
        if m < 4 || !m.is_multiple_of(4) {
            return false;
        }
        super::simd::tft_cross(self, x, u, v, m, w, both);
        true
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    fn tft_uncross(&self, x: &mut [u32], u: usize, v: usize, m: usize, h: Shoup, wi: Shoup) -> bool {
        if m < 4 || !m.is_multiple_of(4) {
            return false;
        }
        super::simd::tft_uncross(self, x, u, v, m, h, wi);
        true
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    fn tile_fast(&self, t: usize, m: usize, a: &[u32], b: &[u32], out: &mut [u32]) -> Option<bool> {
        if !t.is_multiple_of(4) {
            return None;
        }
        Some(super::simd::principal_tile_generic(self, t, m, a, b, out))
    }
}

/// The elements of a slice of 64-bit values in the field `f`.
pub fn elements<F: PrimeField>(f: &F, x: &[u64]) -> Vec<F::Elem> {
    x.iter().map(|&v| f.elem(v)).collect()
}
