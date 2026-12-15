// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L53 (PORT4 G15e): the producer's p-adic numbers p^e·u over GR(p^W, f), a field for the reductions of Cai–Keller
//! §5 (owner decision 37: the producer may compute in any way; replay checks identities and bounds).
//!
//! An element is p^e·u with u ∈ GR(p^W) a unit, or zero. Products add exponents; sums align to the smaller one; a
//! division by p^k·unit subtracts k. Every result is normalized by moving p out of u, so u stays a unit. Digits of u
//! beyond the working precision are noise; an element whose exponent reaches the cap is zero, so cancellations end
//! in zero (the prototype's lesson). Elimination pivots on the least valuation.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, IntegralDomain, Ring};
use crate::gr::{Frobenius, Gr, GrE};

const FAIL: Code = Code::VerificationFailed;

/// p^e·u, or zero (`u` = 0).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pa {
    /// e.
    pub e: i64,
    /// u, a unit unless the element is zero.
    pub u: GrE,
}

/// The field (module docs).
#[derive(Clone, Debug)]
pub struct PaField {
    /// GR(p^W, f).
    pub gr: Gr,
    /// Exponents at or above the cap are zero.
    pub cap: i64,
}

fn p_valuation(c: &BigInt, p: u64) -> u32 {
    if c.is_zero() {
        return u32::MAX;
    }
    let pb = BigInt::from(p);
    let mut v = 0;
    let mut x = c.clone();
    loop {
        let (q, r) = x.div_rem_trunc(&pb);
        if !r.is_zero() {
            return v;
        }
        x = q;
        v += 1;
    }
}

impl PaField {
    /// The field over `gr` with zero at or above `cap`.
    pub fn new(gr: Gr, cap: i64) -> PaField {
        PaField { gr, cap }
    }

    fn zero_value(&self) -> Pa {
        Pa {
            e: 0,
            u: self.gr.zero(),
        }
    }

    /// p^e·u normalized.
    pub fn make(&self, ctx: &mut Ctx, e: i64, u: GrE) -> Res<Pa> {
        let p = self.gr.p();
        let v = u.0.iter().map(|c| p_valuation(c, p)).min().unwrap_or(u32::MAX);
        if v == u32::MAX || v >= self.gr.level() {
            return Ok(self.zero_value());
        }
        let e = e + v as i64;
        if e >= self.cap {
            return Ok(self.zero_value());
        }
        if v == 0 {
            return Ok(Pa { e, u });
        }
        let pv = BigInt::from(p).pow(v as u64);
        let mut cs = Vec::with_capacity(u.0.len());
        for c in &u.0 {
            ctx.tick(1)?;
            cs.push(c.div_rem_euclid(&pv).0);
        }
        Ok(Pa { e, u: GrE(cs) })
    }

    /// An integral GR element.
    pub fn of_gr(&self, ctx: &mut Ctx, u: &GrE) -> Res<Pa> {
        self.make(ctx, 0, u.clone())
    }

    /// The valuation (`None` for zero).
    pub fn valuation(&self, a: &Pa) -> Option<i64> {
        (!self.gr.is_zero(&a.u)).then_some(a.e)
    }

    /// a as an integral GR element modulo p^W (fails if a has a negative exponent).
    pub fn to_gr(&self, ctx: &mut Ctx, a: &Pa) -> Res<GrE> {
        if self.gr.is_zero(&a.u) {
            return Ok(self.gr.zero());
        }
        demand(a.e >= 0, FAIL, "an integral p-adic number")?;
        if a.e >= self.gr.level() as i64 {
            return Ok(self.gr.zero());
        }
        self.gr.times_power(ctx, &a.u, a.e as u32)
    }

    /// σ^k(a).
    pub fn sigma(&self, ctx: &mut Ctx, frob: &Frobenius, a: &Pa, k: usize) -> Res<Pa> {
        let u = frob.apply(ctx, &self.gr, &a.u, k)?;
        Ok(Pa { e: a.e, u })
    }

    fn shift(&self, ctx: &mut Ctx, u: &GrE, k: i64) -> Res<GrE> {
        if k == 0 {
            return Ok(u.clone());
        }
        if k >= self.gr.level() as i64 {
            return Ok(self.gr.zero());
        }
        self.gr.times_power(ctx, u, k as u32)
    }
}

impl Ring for PaField {
    type E = Pa;

    fn zero(&self) -> Pa {
        self.zero_value()
    }

    fn one(&self) -> Pa {
        Pa { e: 0, u: self.gr.one() }
    }

    fn of_integer(&self, ctx: &mut Ctx, n: &BigInt) -> Res<Pa> {
        let u = self.gr.of_integer(ctx, n)?;
        let v = p_valuation(n, self.gr.p());
        if v == u32::MAX {
            return Ok(self.zero_value());
        }
        // n = p^v·m: keep m's residue (exact even when p^v exceeds the level).
        let m = n.div_rem_trunc(&BigInt::from(self.gr.p()).pow(v as u64)).0;
        let mu = self.gr.of_integer(ctx, &m)?;
        let _ = u;
        self.make(ctx, v as i64, mu)
    }

    fn add(&self, ctx: &mut Ctx, a: &Pa, b: &Pa) -> Res<Pa> {
        if self.gr.is_zero(&a.u) {
            return Ok(b.clone());
        }
        if self.gr.is_zero(&b.u) {
            return Ok(a.clone());
        }
        let e = a.e.min(b.e);
        let ua = self.shift(ctx, &a.u, a.e - e)?;
        let ub = self.shift(ctx, &b.u, b.e - e)?;
        let s = self.gr.add(ctx, &ua, &ub)?;
        self.make(ctx, e, s)
    }

    fn sub(&self, ctx: &mut Ctx, a: &Pa, b: &Pa) -> Res<Pa> {
        let nb = self.neg(ctx, b)?;
        self.add(ctx, a, &nb)
    }

    fn neg(&self, ctx: &mut Ctx, a: &Pa) -> Res<Pa> {
        Ok(Pa {
            e: a.e,
            u: self.gr.neg(ctx, &a.u)?,
        })
    }

    fn mul(&self, ctx: &mut Ctx, a: &Pa, b: &Pa) -> Res<Pa> {
        if self.gr.is_zero(&a.u) || self.gr.is_zero(&b.u) {
            return Ok(self.zero_value());
        }
        let u = self.gr.mul(ctx, &a.u, &b.u)?;
        self.make(ctx, a.e + b.e, u)
    }

    fn is_zero(&self, a: &Pa) -> bool {
        self.gr.is_zero(&a.u)
    }
}

impl IntegralDomain for PaField {
    fn exact_divide(&self, ctx: &mut Ctx, a: &Pa, b: &Pa) -> Res<Pa> {
        let inv = self.inverse(ctx, b)?;
        self.mul(ctx, a, &inv)
    }
}

impl Field for PaField {
    fn inverse(&self, ctx: &mut Ctx, a: &Pa) -> Res<Pa> {
        demand(!self.gr.is_zero(&a.u), Code::DivisionByZero, "a nonzero p-adic number")?;
        let u = self.gr.inverse(ctx, &a.u)?;
        Ok(Pa { e: -a.e, u })
    }
}

/// Solves A·v = b (A square) by elimination pivoting on the least valuation; `None` when A is singular.
pub fn solve(ctx: &mut Ctx, f: &PaField, a: &[Vec<Pa>], b: &[Vec<Pa>]) -> Res<Option<Vec<Vec<Pa>>>> {
    let n = a.len();
    let k = b.first().map_or(0, Vec::len);
    let mut m: Vec<Vec<Pa>> = a
        .iter()
        .zip(b)
        .map(|(row, rhs)| {
            let mut r = row.clone();
            r.extend(rhs.iter().cloned());
            r
        })
        .collect();
    for c in 0..n {
        let mut best: Option<(usize, i64)> = None;
        for (i, row) in m.iter().enumerate().skip(c) {
            if let Some(v) = f.valuation(&row[c])
                && best.is_none_or(|(_, bv)| v < bv)
            {
                best = Some((i, v));
            }
        }
        let Some((pr, _)) = best else {
            return Ok(None);
        };
        m.swap(c, pr);
        let inv = f.inverse(ctx, &m[c][c])?;
        for v in m[c].iter_mut() {
            *v = f.mul(ctx, v, &inv)?;
        }
        for i in 0..n {
            if i == c || f.is_zero(&m[i][c]) {
                continue;
            }
            let factor = m[i][c].clone();
            for j in c..n + k {
                let t = f.mul(ctx, &factor, &m[c][j])?;
                m[i][j] = f.sub(ctx, &m[i][j], &t)?;
            }
        }
    }
    Ok(Some(m.into_iter().map(|row| row[n..].to_vec()).collect()))
}

/// The inverse of A, or a refusal.
pub fn inverse(ctx: &mut Ctx, f: &PaField, a: &[Vec<Pa>]) -> Res<Vec<Vec<Pa>>> {
    let n = a.len();
    let id: Vec<Vec<Pa>> = (0..n)
        .map(|i| (0..n).map(|j| if i == j { f.one() } else { f.zero() }).collect())
        .collect();
    match solve(ctx, f, a, &id)? {
        Some(x) => Ok(x),
        None => fail(FAIL, "an invertible p-adic matrix"),
    }
}

/// det A by elimination pivoting on the least valuation.
pub fn determinant(ctx: &mut Ctx, f: &PaField, a: &[Vec<Pa>]) -> Res<Pa> {
    let n = a.len();
    let mut m = a.to_vec();
    let mut det = f.one();
    for c in 0..n {
        let mut best: Option<(usize, i64)> = None;
        for (i, row) in m.iter().enumerate().skip(c) {
            if let Some(v) = f.valuation(&row[c])
                && best.is_none_or(|(_, bv)| v < bv)
            {
                best = Some((i, v));
            }
        }
        let Some((pr, _)) = best else {
            return Ok(f.zero());
        };
        if pr != c {
            m.swap(c, pr);
            det = f.neg(ctx, &det)?;
        }
        det = f.mul(ctx, &det, &m[c][c])?;
        let inv = f.inverse(ctx, &m[c][c])?;
        for i in c + 1..n {
            if f.is_zero(&m[i][c]) {
                continue;
            }
            let factor = f.mul(ctx, &m[i][c], &inv)?;
            for j in c..n {
                let t = f.mul(ctx, &factor, &m[c][j])?;
                m[i][j] = f.sub(ctx, &m[i][j], &t)?;
            }
        }
    }
    Ok(det)
}

/// A zero vector.
pub fn zeros(f: &PaField, n: usize) -> Vec<Pa> {
    vec![f.zero(); n]
}

#[cfg(test)]
mod tests;
