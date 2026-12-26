// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (9A G2c, decisions 19, 25–27): truncated power series in one constant's offset z = c_s − a_s over a stage's
//! field, the arithmetic of efactor's lifting one constant at a time (Javadi–Monagan, ISSAC 2009; Wang 1978's order;
//! decision 27): the earlier constants are evaluated at points, so every stage computes over a number field, and the
//! dependence on them is recovered by interpolation ([`crate::ef_lift`]).
//!
//! K is presented once over Q(c) by a primitive element θ with monic characteristic polynomial χ(c, T)
//! ([`crate::nf_present`]). Stage s lifts c_s with c_{s+1}, …, c_{k−1} held at the point's values a: its base field
//! is the number field Q[T]/χ(b, a_s, …, T) at a point (b, a_s, …) of the constants, and χ has the simple root θ_s (the
//! generator) there. Newton's iteration lifts it to θ(z) ∈ F_s[[z]], a free B_s[[z]]-module on θ(z)^j; an
//! element Σ b_j(c)·θ^j of K has the series Σ b_j(b, a_s + z, a_{s+1}, …)·θ(z)^j. The way back writes a series in
//! θ(z)'s powers over B_s[[z]] (a triangular solve); [`crate::ef_lift`] reads its coordinates as polynomials in c_s and
//! interpolates them in the earlier constants. Series live in the crate's multivariate ring over F_s with x first and z second, truncated below a degree σ
//! in z ([`crate::series`]). Nothing here is trusted: the factors rebuilt from it are checked by the exact product.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::algebraic::{Alg, AlgebraicBase, AlgebraicField};
use crate::execution::{Ctx, Res};
use crate::field::{Field, RationalField, Ring};
use crate::integer::{iadd, imul, ipow, iquot};
use crate::multivariate::{Mv, MvRing, Term};
use crate::rational::Rational;
use crate::series::{inverse, mul_trunc, truncate};
use crate::tower::Element;
use crate::zmv::ZPoly;

/// A stage's base field B_s: how a value of Q(c) expands in z = c_s − a_s.
pub trait StageBase: AlgebraicBase + Field + Clone {
    /// The first σ coefficients in z of e at c_s = a_s + z and c_j = a_j for j > s, over this base; `None` when the
    /// value is not defined at z = 0.
    fn expand(&self, ctx: &mut Ctx, e: &Element, point: &[BigInt], s: usize, sigma: u64) -> Res<Option<Vec<Self::E>>>;
}

/// Monomials in the kept constants with their integer coefficients, by z-degree.
type ByDegree = Vec<Vec<(Vec<u64>, BigInt)>>;

/// An integer polynomial in c at c_s = a_s + z, c_j = a_j for j > s, with c₀, …, c_{s−1} kept: by z-degree, its
/// monomials in the kept constants.
fn substitute(ctx: &mut Ctx, p: &ZPoly, point: &[BigInt], s: usize) -> Res<ByDegree> {
    let mut out: ByDegree = Vec::new();
    for t in p.terms() {
        let mut coefficient = t.coefficient.clone();
        for (j, &e) in t.powers.iter().enumerate().skip(s + 1) {
            let power = ipow(ctx, &point[j], e)?;
            coefficient = imul(ctx, &coefficient, &power)?;
        }
        let mut kept = t.powers.clone();
        for e in kept.iter_mut().skip(s) {
            *e = 0;
        }
        let e = t.powers[s];
        let mut binomial = BigInt::ONE;
        for m in 0..=e {
            let power = ipow(ctx, &point[s], e - m)?;
            let c = imul(ctx, &binomial, &power)?;
            let c = imul(ctx, &c, &coefficient)?;
            if out.len() <= m as usize {
                out.resize(m as usize + 1, Vec::new());
            }
            if !c.is_zero() {
                out[m as usize].push((kept.clone(), c));
            }
            let t = imul(ctx, &binomial, &BigInt::from(e - m))?;
            binomial = iquot(ctx, &t, &BigInt::from(m + 1))?;
        }
    }
    Ok(out)
}

/// The series quotient n/d over a field, the first σ coefficients (d₀ ≠ 0).
fn divide_series<F: Field>(ctx: &mut Ctx, f: &F, n: &[F::E], d: &[F::E], sigma: u64) -> Res<Vec<F::E>> {
    let d0 = f.inverse(ctx, &d[0])?;
    let mut out: Vec<F::E> = Vec::with_capacity(sigma as usize);
    for m in 0..sigma as usize {
        let mut acc = n.get(m).cloned().unwrap_or_else(|| f.zero());
        for i in 1..=m.min(d.len().saturating_sub(1)) {
            let t = f.mul(ctx, &d[i], &out[m - i])?;
            acc = f.sub(ctx, &acc, &t)?;
        }
        out.push(f.mul(ctx, &acc, &d0)?);
    }
    Ok(out)
}

impl StageBase for RationalField {
    fn expand(&self, ctx: &mut Ctx, e: &Element, point: &[BigInt], s: usize, sigma: u64) -> Res<Option<Vec<Rational>>> {
        let collapse = |ctx: &mut Ctx, p: &ZPoly| -> Res<Vec<Rational>> {
            let mut out = Vec::new();
            for terms in substitute(ctx, p, point, s)? {
                let mut acc = BigInt::ZERO;
                for (powers, c) in terms {
                    // The earlier constants are evaluated at the point too (evaluate and interpolate, decision 27).
                    let mut v = c;
                    for (j, &n) in powers.iter().enumerate().take(s) {
                        let power = ipow(ctx, &point[j], n)?;
                        v = imul(ctx, &v, &power)?;
                    }
                    acc = iadd(ctx, &acc, &v)?;
                }
                out.push(Rational::integer(acc));
            }
            Ok(out)
        };
        let n = collapse(ctx, &e.num)?;
        let d = collapse(ctx, &e.den)?;
        if d.first().is_none_or(Rational::is_zero) {
            return Ok(None);
        }
        Ok(Some(divide_series(ctx, self, &n, &d, sigma)?))
    }
}

/// A stage's series context: F_s[x, z] (x first), the point, the stage index s and the precision σ.
pub struct Series<'a, B: StageBase> {
    /// F_s[x, z].
    pub ring: MvRing<AlgebraicField<'a, B>>,
    /// The point's values a.
    pub point: Vec<BigInt>,
    /// The constant being lifted.
    pub stage: usize,
    /// σ.
    pub sigma: u64,
}

impl<'a, B: StageBase> Series<'a, B>
where
    AlgebraicField<'a, B>: Field<E = Alg<B::E>> + Clone,
{
    /// The context over F_s.
    pub fn new(field: AlgebraicField<'a, B>, point: Vec<BigInt>, stage: usize, sigma: u64) -> Series<'a, B> {
        Series {
            ring: MvRing::new(field, 2),
            point,
            stage,
            sigma,
        }
    }

    fn field(&self) -> &AlgebraicField<'a, B> {
        &self.ring.field
    }

    /// The series of a value of Q(c) at this stage; `None` when it is not defined at z = 0.
    pub fn of_constant(&self, ctx: &mut Ctx, e: &Element) -> Res<Option<Mv<Alg<B::E>>>> {
        let base = self.field().tower.base().clone();
        let Some(coefficients) = base.expand(ctx, e, &self.point, self.stage, self.sigma)? else {
            return Ok(None);
        };
        let mut terms = Vec::new();
        for (m, c) in coefficients.into_iter().enumerate() {
            if c == base.zero() {
                continue;
            }
            let v = self.field().base(ctx, c)?;
            terms.push(Term {
                powers: vec![0, m as u64],
                coefficient: v,
            });
        }
        Ok(Some(self.ring.make(ctx, terms)?))
    }

    /// a·b truncated.
    pub fn mul(&self, ctx: &mut Ctx, a: &Mv<Alg<B::E>>, b: &Mv<Alg<B::E>>) -> Res<Mv<Alg<B::E>>> {
        mul_trunc(ctx, &self.ring, a, b, self.sigma)
    }

    /// θ(z): the root of χ at c_s = a_s + z with θ(0) the generator (Newton, precision doubling).
    pub fn theta(&self, ctx: &mut Ctx, chi: &[Mv<Alg<B::E>>]) -> Res<Mv<Alg<B::E>>> {
        let generator = self.field().generator(ctx)?;
        let mut theta = self.ring.constant(ctx, generator)?;
        let mut prec = 1u64;
        while prec < self.sigma {
            ctx.tick(1)?;
            prec = (2 * prec).min(self.sigma);
            let (mut g, mut dg) = (self.ring.zero(), self.ring.zero());
            for ci in chi.iter().rev() {
                let t = mul_trunc(ctx, &self.ring, &dg, &theta, prec)?;
                dg = self.ring.add(ctx, &t, &g)?;
                let t = mul_trunc(ctx, &self.ring, &g, &theta, prec)?;
                g = self.ring.add(ctx, &t, ci)?;
                g = truncate(ctx, &self.ring, &g, prec)?;
            }
            let inv = inverse(ctx, &self.ring, &dg, prec)?;
            let step = mul_trunc(ctx, &self.ring, &g, &inv, prec)?;
            theta = self.ring.sub(ctx, &theta, &step)?;
            theta = truncate(ctx, &self.ring, &theta, prec)?;
        }
        Ok(theta)
    }

    /// θ(z)^j for j < d.
    pub fn powers(&self, ctx: &mut Ctx, theta: &Mv<Alg<B::E>>, d: usize) -> Res<Vec<Mv<Alg<B::E>>>> {
        let one = self.field().one();
        let mut out = vec![self.ring.constant(ctx, one)?];
        for j in 1..d {
            let next = self.mul(ctx, &out[j - 1], theta)?;
            out.push(next);
        }
        Ok(out)
    }

    /// The series of Σ_j b_j·θ^j for θ-coordinates b_j ∈ Q(c); `None` when one is not defined at z = 0.
    pub fn of_coordinates(
        &self,
        ctx: &mut Ctx,
        bs: &[Element],
        powers: &[Mv<Alg<B::E>>],
    ) -> Res<Option<Mv<Alg<B::E>>>> {
        let mut out = self.ring.zero();
        for (b, p) in bs.iter().zip(powers) {
            if b.num.terms().is_empty() {
                continue;
            }
            let Some(s) = self.of_constant(ctx, b)? else {
                return Ok(None);
            };
            let t = self.mul(ctx, &s, p)?;
            out = self.ring.add(ctx, &out, &t)?;
        }
        Ok(Some(out))
    }

    /// The coefficient of x^e as (z-degree, value) pairs.
    pub fn x_coefficient(s: &Mv<Alg<B::E>>, e: u64) -> Vec<(u64, Alg<B::E>)> {
        s.terms()
            .iter()
            .filter(|t| t.powers[0] == e)
            .map(|t| (t.powers[1], t.coefficient.clone()))
            .collect()
    }

    /// A z-series over F_s in θ(z)'s powers over B_s[[z]]: s = Σ_j b_j·θ(z)^j, solved degree by degree (θ(z)^j has
    /// constant term θ_s^j, F_s's basis). Returns each b_j's coefficients, z-degree 0..σ.
    pub fn to_coordinates(
        &self,
        ctx: &mut Ctx,
        s: &[(u64, Alg<B::E>)],
        powers: &[Mv<Alg<B::E>>],
    ) -> Res<Vec<Vec<B::E>>> {
        let d = powers.len();
        let field = self.field();
        let base = field.tower.base().clone();
        let n = self.sigma as usize;
        let mut pc: Vec<Vec<Option<Vec<B::E>>>> = Vec::with_capacity(d);
        for p in powers {
            let mut row = vec![None; n];
            for (m, v) in Self::x_coefficient(p, 0) {
                if (m as usize) < n {
                    row[m as usize] = Some(field.coordinates(ctx, &v)?);
                }
            }
            pc.push(row);
        }
        let mut sv: Vec<Option<Alg<B::E>>> = vec![None; n];
        for (m, v) in s {
            if (*m as usize) < n {
                sv[*m as usize] = Some(v.clone());
            }
        }
        let mut b: Vec<Vec<B::E>> = vec![Vec::with_capacity(n); d];
        for m in 0..n {
            let zero = field.zero();
            let mut r = field.coordinates(ctx, sv[m].as_ref().unwrap_or(&zero))?;
            for (j, bj) in b.iter().enumerate() {
                for (l, q) in bj.iter().enumerate().take(m) {
                    if *q == base.zero() {
                        continue;
                    }
                    let Some(cv) = &pc[j][m - l] else {
                        continue;
                    };
                    for (ri, ci) in r.iter_mut().zip(cv) {
                        let t = base.mul(ctx, q, ci)?;
                        *ri = base.sub(ctx, ri, &t)?;
                    }
                }
            }
            for (j, rj) in r.into_iter().enumerate() {
                b[j].push(rj);
            }
        }
        Ok(b)
    }
}
