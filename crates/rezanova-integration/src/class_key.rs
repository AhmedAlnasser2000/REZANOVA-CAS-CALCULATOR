// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L11 (PORT4 G7): unique keys of divisor classes on a reduced curve, class sums in that form, and the exact order
//! of a class by a hashed baby-step giant-step search (Rust only; owner decision, 2026-12-10: the search must give
//! TypeScript's divisor-order proof, its search multiple included).
//!
//! **The key.** Fix a rational place A. Every degree-zero class has exactly one representative D̃ − r·A with D̃ ≥ 0
//! and r ≥ 0 least: r is the least r with ℓ(D + r·A) > 0, ℓ(D + r·A) = 1 there, and D̃ = D + r·A + div f for the
//! function f spanning that space, so 0 ≤ r = deg D̃ ≤ g (Hess, "Computing Riemann–Roch spaces in algebraic
//! function fields and related topics", 2002, §8; Macri, PhD thesis, 2025, Proposition 3.8.2 and Algorithm 4.1).
//! The uniqueness needs A effective of degree one; it fails for a non-effective A of degree one (a genus-two
//! counterexample in the G7 notes). D̃ is held as I(D̃)⁻¹: on the finite chart the ideal's canonical Hermite basis,
//! at infinity the canonical local form at u = 0 of u^r·I(D̃)⁻¹ (integral there), so equal classes have equal bases
//! and the bases are the key.
//!
//! **The arithmetic.** I(D̃)⁻¹ = f⁻¹·I(D + r·A)⁻¹, the Riemann–Roch lattice of D + r·A shifted by f⁻¹, so no ideal is
//! inverted. A sum multiplies the two inverses (I(D̃₁ + D̃₂)⁻¹ = I(D̃₁)⁻¹·I(D̃₂)⁻¹), then reduces: of degree s = r₁ +
//! r₂, the least r ≤ min(s, g) with ℓ(D̃₁ + D̃₂ − (s − r)·A) > 0 is found from the top down (Macri's Algorithm 4.1;
//! at r = s the function is 1), each space by Hess's reduction ([`crate::fq_hess`], checked).
//!
//! **The order.** Baby steps k·P (0 ≤ k < s, s TypeScript's step) until a key repeats, then giant steps j·s·P until
//! one meets a baby step: the first repeat is at k = m, the order, and when no baby step repeats (m ≥ s) the first
//! giant match is j·s − k = m. TypeScript's search instead compares every giant step with every baby step through
//! a full equality test and keeps its first match, which is a function of m and s alone: a giant step j matches the
//! baby step k exactly when m | j·s − k, so for m ≤ s the first match is at j = 1 with k = s mod m, giving
//! m·⌊s/m⌋, and for m > s no k < s matches before j = ⌈m/s⌉, where k = j·s − m gives m. TypeScript then reduces the
//! match by primes to m. So the order found here gives TypeScript's whole proof ([`crate::reduced_class`]).
//!
//! A curve without a rational place has no such key; its orders keep TypeScript's search.

#[cfg(test)]
mod tests;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_matrix::Matrix;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::fq_lattice::{FqFrac, FqFraction, normalize_local};
use crate::integer::{iadd, imul, iquot, isub};
use crate::poly::Poly;
use crate::reduced_class::{JacobianBound, bounded_space, shifted};
use crate::reduced_curve::{CurveIdeal, CurveValue, CurveView, construct_ideal, multiply_ideals, unit_ideal};
use crate::reduced_divisor::{Divisor, DivisorEntry, construct_divisor};
use crate::reduced_place::{Place, decompose_places};
use crate::reduced_rr::riemann_roch;

/// A class's unique representative D̃ − r·A, held as I(D̃)⁻¹ (module docs).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassKey {
    /// I(D̃)⁻¹ on the finite chart.
    pub finite: CurveIdeal,
    /// I(D̃)⁻¹ at infinity, localized at u = 0.
    pub infinity: CurveIdeal,
    /// r = deg D̃.
    pub degree: u64,
    /// The canonical bases' coordinates: the key.
    pub bytes: Vec<u64>,
}

/// The first rational place: at infinity if one exists, else over x − a for a in TypeScript's element order.
pub fn rational_place(ctx: &mut Ctx, curve: &CurveView) -> Res<Option<Place>> {
    let u = curve.infinity.field.ring.x(ctx)?;
    if let Some(p) = decompose_places(ctx, curve, &u, true)?
        .places
        .into_iter()
        .find(|p| p.degree == 1)
    {
        return Ok(Some(p));
    }
    let k = &curve.algebra.constants;
    let ring = &curve.finite.field.ring;
    let mut index = BigInt::ZERO;
    while &index < k.size() {
        let a = k.element(ctx, &index)?;
        let minus = k.neg(ctx, &a)?;
        let prime = ring.make(ctx, alloc::vec![minus, k.one()])?;
        if let Some(p) = decompose_places(ctx, curve, &prime, false)?
            .places
            .into_iter()
            .find(|p| p.degree == 1)
        {
            return Ok(Some(p));
        }
        index = iadd(ctx, &index, &BigInt::from(1u64))?;
    }
    Ok(None)
}

fn push_poly(out: &mut Vec<u64>, p: &Poly<crate::fq::FqE>) {
    out.push(p.coefficients().len() as u64);
    for c in p.coefficients() {
        out.extend_from_slice(c.coords());
    }
}

fn push_rows(out: &mut Vec<u64>, rows: &Matrix<FqFraction>) {
    out.push(rows.len() as u64);
    for row in rows {
        for v in row {
            push_poly(out, v.numerator());
            push_poly(out, v.denominator());
        }
    }
}

/// The rows times u^k (`up`) or u^{−k}.
fn scale_rows(ctx: &mut Ctx, f: &FqFrac, rows: &Matrix<FqFraction>, k: u64, up: bool) -> Res<Matrix<FqFraction>> {
    let power = f.ring.monomial(ctx, f.ring.base.one(), k as usize)?;
    let one = f.ring.one();
    let factor = if up {
        f.make(ctx, &power, &one)?
    } else {
        f.make(ctx, &one, &power)?
    };
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let mut r = Vec::with_capacity(row.len());
        for v in row {
            r.push(f.mul(ctx, v, &factor)?);
        }
        out.push(r);
    }
    Ok(out)
}

/// The class group of a curve seen through one rational place A.
pub struct KeyGroup<'a> {
    curve: &'a CurveView,
    place: Place,
    /// I(A)^t for t = 0, …, 2g, on A's chart.
    powers: Vec<CurveIdeal>,
    zero: ClassKey,
}

impl<'a> KeyGroup<'a> {
    /// The group along A (a rational place of the curve).
    pub fn new(ctx: &mut Ctx, curve: &'a CurveView, place: Place) -> Res<KeyGroup<'a>> {
        demand(place.degree == 1, Code::InvalidInput, "rational class key place")?;
        let a = &curve.algebra;
        let order = curve.order(place.infinity);
        let mut powers = alloc::vec![unit_ideal(ctx, a, order)?];
        for t in 1..=2 * curve.genus as usize {
            let next = multiply_ideals(ctx, a, order, &powers[t - 1], &place.ideal)?;
            powers.push(next);
        }
        let finite = unit_ideal(ctx, a, &curve.finite)?;
        let infinity = unit_ideal(ctx, a, &curve.infinity)?;
        let mut group = KeyGroup {
            curve,
            place,
            powers,
            zero: ClassKey {
                finite: finite.clone(),
                infinity: infinity.clone(),
                degree: 0,
                bytes: Vec::new(),
            },
        };
        let one = a.from_integer(ctx, 1)?;
        group.zero = group.finish(ctx, &finite, &infinity, &one, 0)?;
        Ok(group)
    }

    /// The rational place A.
    pub fn place(&self) -> &Place {
        &self.place
    }

    /// The zero class.
    pub fn zero(&self) -> &ClassKey {
        &self.zero
    }

    /// The key f⁻¹·J of a space's generator f, J = I(G)⁻¹ the space's lattices, r = deg(G + div f).
    fn finish(
        &self,
        ctx: &mut Ctx,
        finite: &CurveIdeal,
        infinity: &CurveIdeal,
        f: &CurveValue,
        degree: u64,
    ) -> Res<ClassKey> {
        let (curve, a) = (self.curve, &self.curve.algebra);
        let inverse = a.inverse(ctx, f)?;
        let rows = shifted(ctx, curve, finite, &inverse)?;
        let finite = construct_ideal(ctx, a, &curve.finite, &rows)?;
        let rows = shifted(ctx, curve, infinity, &inverse)?;
        let raw = construct_ideal(ctx, a, &curve.infinity, &rows)?;
        // u^r·I(D̃)⁻¹ is integral at u = 0 (each infinite place P has D̃(P) ≤ r ≤ r·e_P), so its local form exists.
        let field = &curve.infinity.field;
        let up = scale_rows(ctx, field, &raw.lattice.basis, degree, true)?;
        let local = normalize_local(ctx, field, &up)?;
        let down = scale_rows(ctx, field, &local.basis, degree, false)?;
        let infinity = construct_ideal(ctx, a, &curve.infinity, &down)?;
        let mut bytes = Vec::new();
        push_rows(&mut bytes, &finite.lattice.basis);
        push_rows(&mut bytes, &local.basis);
        ctx.allocate(bytes.len() as u64)?;
        Ok(ClassKey {
            finite,
            infinity,
            degree,
            bytes,
        })
    }

    /// J·I(A)^t on A's chart.
    fn lowered(
        &self,
        ctx: &mut Ctx,
        finite: &CurveIdeal,
        infinity: &CurveIdeal,
        t: u64,
    ) -> Res<(CurveIdeal, CurveIdeal)> {
        let (a, chart) = (&self.curve.algebra, self.place.infinity);
        let order = self.curve.order(chart);
        let power = &self.powers[t as usize];
        if chart {
            Ok((finite.clone(), multiply_ideals(ctx, a, order, infinity, power)?))
        } else {
            Ok((multiply_ideals(ctx, a, order, finite, power)?, infinity.clone()))
        }
    }

    /// The key of D̃ − s·A, D̃ ≥ 0 of degree s given by I(D̃)⁻¹ (Macri's Algorithm 4.1 from the top down).
    fn reduce(&self, ctx: &mut Ctx, finite: &CurveIdeal, infinity: &CurveIdeal, s: u64) -> Res<ClassKey> {
        let g = self.curve.genus;
        let upper = s.min(g);
        let mut best: Option<(u64, CurveIdeal, CurveIdeal, CurveValue)> = None;
        let mut dimension = 1;
        for r in (0..upper).rev() {
            let (jf, ji) = self.lowered(ctx, finite, infinity, s - r)?;
            let space = bounded_space(ctx, self.curve, &jf, &ji)?;
            let Some(first) = space.basis.first() else {
                break;
            };
            dimension = space.basis.len();
            let f = self.curve.algebra.make(ctx, first.clone())?;
            best = Some((r, jf, ji, f));
        }
        demand(
            dimension == 1,
            Code::VerificationFailed,
            "unique maximally reduced class representative",
        )?;
        let (r, jf, ji, f) = match best {
            Some(b) => b,
            None if upper == s => (
                s,
                finite.clone(),
                infinity.clone(),
                self.curve.algebra.from_integer(ctx, 1)?,
            ),
            None => {
                let (jf, ji) = self.lowered(ctx, finite, infinity, s - upper)?;
                let space = bounded_space(ctx, self.curve, &jf, &ji)?;
                let Some(first) = space.basis.first() else {
                    return fail(Code::VerificationFailed, "Riemann-Roch class key existence");
                };
                let f = self.curve.algebra.make(ctx, first.clone())?;
                (upper, jf, ji, f)
            }
        };
        self.finish(ctx, &jf, &ji, &f, r)
    }

    /// The key of a degree-zero divisor's class.
    pub fn of_divisor(&self, ctx: &mut Ctx, divisor: &Divisor) -> Res<ClassKey> {
        demand(divisor.degree.is_zero(), Code::InvalidInput, "degree-zero class key")?;
        let curve = self.curve;
        let place = alloc::rc::Rc::new(self.place.clone());
        let shifted_divisor = |ctx: &mut Ctx, r: u64| -> Res<Divisor> {
            let mut input = divisor.entries.clone();
            input.push(DivisorEntry {
                place: place.clone(),
                coefficient: BigInt::from(r),
            });
            construct_divisor(ctx, curve, &input)
        };
        let g = curve.genus;
        let mut best = None;
        for r in (0..g).rev() {
            let d = shifted_divisor(ctx, r)?;
            let space = riemann_roch(ctx, curve, &d)?;
            let Some(f) = space.basis.first().cloned() else {
                break;
            };
            best = Some((r, space, f));
        }
        if let Some((_, space, _)) = &best {
            demand(
                space.basis.len() == 1,
                Code::VerificationFailed,
                "unique maximally reduced class representative",
            )?;
        }
        let (r, space, f) = match best {
            Some(b) => b,
            None => {
                let d = shifted_divisor(ctx, g)?;
                let space = riemann_roch(ctx, curve, &d)?;
                let Some(f) = space.basis.first().cloned() else {
                    return fail(Code::VerificationFailed, "Riemann-Roch class key existence");
                };
                (g, space, f)
            }
        };
        self.finish(ctx, &space.finite.ideal, &space.infinity.ideal, &f, r)
    }

    /// The key of the sum of two classes.
    pub fn add(&self, ctx: &mut Ctx, left: &ClassKey, right: &ClassKey) -> Res<ClassKey> {
        if left.degree == 0 {
            return Ok(right.clone());
        }
        if right.degree == 0 {
            return Ok(left.clone());
        }
        let a = &self.curve.algebra;
        let finite = multiply_ideals(ctx, a, &self.curve.finite, &left.finite, &right.finite)?;
        let infinity = multiply_ideals(ctx, a, &self.curve.infinity, &left.infinity, &right.infinity)?;
        self.reduce(ctx, &finite, &infinity, left.degree + right.degree)
    }
}

/// The exact order m of a degree-zero class by the hashed search (module docs), or `None` without a rational place.
pub fn key_order(ctx: &mut Ctx, curve: &CurveView, divisor: &Divisor, bound: &JacobianBound) -> Res<Option<BigInt>> {
    let Some(place) = rational_place(ctx, curve)? else {
        return Ok(None);
    };
    let group = KeyGroup::new(ctx, curve, place)?;
    let p = group.of_divisor(ctx, divisor)?;
    let one = BigInt::from(1u64);
    let mut babies: BTreeMap<Vec<u64>, BigInt> = BTreeMap::new();
    let mut current = group.zero().clone();
    let mut k = BigInt::ZERO;
    while k < bound.step {
        if k > BigInt::ZERO && current.bytes == group.zero().bytes {
            return Ok(Some(k));
        }
        ctx.allocate(current.bytes.len() as u64 + 2)?;
        babies.insert(current.bytes.clone(), k.clone());
        current = group.add(ctx, &current, &p)?;
        k = iadd(ctx, &k, &one)?;
    }
    let stride = current;
    let mut giant = group.zero().clone();
    let below = isub(ctx, &bound.step, &one)?;
    let sum = iadd(ctx, &bound.upper, &below)?;
    let count = iquot(ctx, &sum, &bound.step)?;
    let mut j = one.clone();
    while j <= count {
        giant = group.add(ctx, &giant, &stride)?;
        if let Some(index) = babies.get(&giant.bytes) {
            let js = imul(ctx, &j, &bound.step)?;
            let m = isub(ctx, &js, index)?;
            demand(
                m > BigInt::ZERO,
                Code::VerificationFailed,
                "complete BSGS finite group coverage",
            )?;
            return Ok(Some(m));
        }
        j = iadd(ctx, &j, &one)?;
    }
    fail(Code::VerificationFailed, "complete BSGS finite group coverage")
}

/// TypeScript's first match in its search for a class of order m with step s: m·⌊s/m⌋ when m ≤ s, else m.
pub fn first_match(ctx: &mut Ctx, m: &BigInt, step: &BigInt) -> Res<BigInt> {
    if m > step {
        return Ok(m.clone());
    }
    let q = iquot(ctx, step, m)?;
    imul(ctx, m, &q)
}
