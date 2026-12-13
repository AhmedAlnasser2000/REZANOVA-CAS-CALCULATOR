// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2d (`docs/architecture/equation/w2-spec.md` §7.2.1, decision 38): the real roots of a square-free polynomial over
//! a number field K = ℚ(θ), θ a real algebraic number with its isolating interval, isolated directly: Descartes' rule
//! of signs on Möbius transforms with bisection (Vincent, Collins and Akritas), the transforms' coefficients being
//! elements of K.
//!
//! **Exact zero tests.** K's defining polynomial is θ's minimal polynomial, irreducible over ℚ, so an element c of K
//! (a polynomial in θ reduced modulo it) has c(θ) = 0 exactly when c reduces to zero. A nonzero element's sign is then
//! found by interval evaluation at θ, refined until the enclosure excludes 0 (`cad/sign.rs`), which terminates.
//!
//! **Correctness.** p is square-free, so its real roots are simple and distinct. For rationals l < r, the number of
//! sign variations of the coefficients of (1 + u)^d·p((l + r·u)/(1 + u)) bounds the number of roots of p in (l, r) and
//! has its parity (Descartes's rule for the positive roots of the transform); it is 0 or 1 for every small enough
//! interval (Vincent's theorem), so bisection ends. A midpoint that is a root is found by an exact zero test and kept
//! as the interval [m, m]; the halves on either side are open and exclude it. The initial interval (−B, B) holds every
//! real root, B a Cauchy bound.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::QQ;
use crate::core::algebra::integer::{iexact, igcd, imul};
use crate::core::algebra::number_field::{K, KPoly, NumberField};
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::rational::{Rational, r_add, r_compare, r_divide, r_from_integer, r_multiply, r_subtract};
use crate::core::algebraic::root_of::{RealRoot, RootOf};
use crate::core::cad::recursive::{
    RPoly, degree, degrees, derivative, is_zero, lc, multiply, permute, subresultant_prs, substitute, terms, zero,
};
use crate::core::cad::sign::{Value, sign_at_point};
use crate::core::execution::{Code, Ctx, Res, demand, measured};
use crate::core::representation::evaluate::ExactValue;

/// c ∈ K as an integer polynomial in θ (level 1), scaled by its denominators' least common multiple (a positive
/// factor: the sign is kept). Every operation is metered.
fn integral(ctx: &mut Ctx, c: &K) -> Res<RPoly> {
    let mut l = BigInt::ONE;
    for q in c {
        let g = igcd(ctx, &l, &q.den)?;
        let part = iexact(ctx, &l, &g)?;
        l = imul(ctx, &part, &q.den)?;
    }
    let mut out = Vec::with_capacity(c.len());
    for q in c {
        let scaled = imul(ctx, &q.num, &l)?;
        out.push(RPoly::Int(iexact(ctx, &scaled, &q.den)?));
    }
    while out.last().is_some_and(|v| matches!(v, RPoly::Int(x) if x.is_zero())) {
        out.pop();
    }
    Ok(RPoly::List(out))
}

/// The sign of c(θ), exactly (0 only for c = 0 in K).
pub fn sign_in(ctx: &mut Ctx, c: &K, theta: &RealRoot) -> Res<i32> {
    if c.iter().all(|q| q.num.is_zero()) {
        return Ok(0);
    }
    if c.len() == 1 {
        return Ok(c[0].num.signum());
    }
    let p = integral(ctx, c)?;
    sign_at_point(ctx, &p, 1, &[Value::Algebraic(theta.clone())])
}

/// p(x) ∈ K at a rational x (Horner).
fn value_at(ctx: &mut Ctx, k: &NumberField, p: &[K], x: &Rational) -> Res<K> {
    let xk = k.rational(ctx, x)?;
    let mut acc: K = Vec::new();
    for c in p.iter().rev() {
        ctx.tick(1)?;
        acc = k.mul(ctx, &acc, &xk)?;
        acc = k.add(ctx, &acc, c)?;
    }
    Ok(acc)
}

/// The sign of p(x)(θ) at a rational x.
pub fn sign_of_value(ctx: &mut Ctx, k: &NumberField, theta: &RealRoot, p: &[K], x: &Rational) -> Res<i32> {
    let v = value_at(ctx, k, p, x)?;
    sign_in(ctx, &v, theta)
}

/// The coefficients of (1 + u)^d·p((l + r·u)/(1 + u)), d = deg p.
fn mobius(ctx: &mut Ctx, k: &NumberField, p: &[K], l: &Rational, r: &Rational) -> Res<KPoly> {
    let d = p.len() - 1;
    // q(x) = p(l + (r − l)·x).
    let lk = k.rational(ctx, l)?;
    let shifted = k.shift(ctx, p, &lk)?;
    let width = r_subtract(ctx, r, l)?;
    let mut power = r_from_integer(ctx, &BigInt::ONE)?;
    let mut q: KPoly = Vec::with_capacity(d + 1);
    for i in 0..=d {
        let c = shifted.get(i).cloned().unwrap_or_default();
        let s = k.rational(ctx, &power)?;
        q.push(k.mul(ctx, &c, &s)?);
        power = r_multiply(ctx, &power, &width)?;
    }
    // x^d·q(1/x), then shifted by one.
    q.reverse();
    let one = r_from_integer(ctx, &BigInt::ONE)?;
    let one = k.rational(ctx, &one)?;
    let reversed = k.trim(&q);
    k.shift(ctx, &reversed, &one)
}

/// Sign variations of the coefficients at θ, zeros skipped.
fn variations(ctx: &mut Ctx, t: &[K], theta: &RealRoot) -> Res<usize> {
    let mut count = 0;
    let mut last = 0;
    for c in t {
        let s = sign_in(ctx, c, theta)?;
        if s != 0 {
            if last != 0 && s != last {
                count += 1;
            }
            last = s;
        }
    }
    Ok(count)
}

/// An enclosure bound: |c(θ)| ≤ the result, from θ's interval (|θ| ≤ max(|lo|, |hi|)).
fn magnitude(ctx: &mut Ctx, c: &K, theta: &RealRoot) -> Res<Rational> {
    let lo = abs(ctx, &theta.lo)?;
    let hi = abs(ctx, &theta.hi)?;
    let t = if r_compare(ctx, &lo, &hi)? == Ordering::Less {
        hi
    } else {
        lo
    };
    let mut acc = r_from_integer(ctx, &BigInt::ZERO)?;
    for q in c.iter().rev() {
        ctx.tick(1)?;
        acc = r_multiply(ctx, &acc, &t)?;
        let a = abs(ctx, q)?;
        acc = r_add(ctx, &acc, &a)?;
    }
    Ok(acc)
}

fn abs(ctx: &mut Ctx, q: &Rational) -> Res<Rational> {
    crate::core::algebra::rational::r_abs(ctx, q)
}

/// A lower bound for |c(θ)| > 0 (c ≠ 0): the distance of an enclosure that excludes 0 from 0.
fn lower_magnitude(ctx: &mut Ctx, c: &K, theta: &RealRoot) -> Res<Rational> {
    // sign_in refines θ through the context's cache; the enclosure is then read at width 2^−w until it excludes 0.
    let s = sign_in(ctx, c, theta)?;
    debug_assert!(s != 0);
    let mut w = 8u64;
    loop {
        ctx.tick(1)?;
        let width = crate::core::algebra::rational::r_dyadic(ctx, &BigInt::ONE, w)?;
        let t = crate::core::algebraic::root_of::refine_real(ctx, theta, &width)?;
        let (lo, hi) = enclose(ctx, c, &t.lo, &t.hi)?;
        let zero = r_from_integer(ctx, &BigInt::ZERO)?;
        if r_compare(ctx, &lo, &zero)? == Ordering::Greater {
            return Ok(lo);
        }
        if r_compare(ctx, &hi, &zero)? == Ordering::Less {
            return crate::core::algebra::rational::r_negate(ctx, &hi);
        }
        w *= 2;
    }
}

/// [lo, hi] ⊇ {c(t) : t ∈ [tl, th]} by interval Horner.
fn enclose(ctx: &mut Ctx, c: &K, tl: &Rational, th: &Rational) -> Res<(Rational, Rational)> {
    let mut lo = r_from_integer(ctx, &BigInt::ZERO)?;
    let mut hi = lo.clone();
    for q in c.iter().rev() {
        ctx.tick(1)?;
        let p = [
            r_multiply(ctx, &lo, tl)?,
            r_multiply(ctx, &lo, th)?,
            r_multiply(ctx, &hi, tl)?,
            r_multiply(ctx, &hi, th)?,
        ];
        let mut min = p[0].clone();
        let mut max = p[0].clone();
        for v in &p[1..] {
            if r_compare(ctx, v, &min)? == Ordering::Less {
                min = v.clone();
            }
            if r_compare(ctx, v, &max)? == Ordering::Greater {
                max = v.clone();
            }
        }
        lo = r_add(ctx, &min, q)?;
        hi = r_add(ctx, &max, q)?;
    }
    Ok((lo, hi))
}

/// The distinct real roots of a square-free p ∈ K[x] of degree ≥ 1, ascending, as rational intervals: (l, r) open
/// with exactly one root inside and p(l), p(r) ≠ 0, or [q, q] for a rational root q.
pub fn isolate_over_field(ctx: &mut Ctx, k: &NumberField, theta: &RealRoot, p: &[K]) -> Res<Vec<(Rational, Rational)>> {
    let d = p.len() - 1;
    // Cauchy: every root has |x| < 1 + max |pᵢ/p_d|.
    let lead = lower_magnitude(ctx, &p[d], theta)?;
    let mut top = r_from_integer(ctx, &BigInt::ZERO)?;
    for c in &p[..d] {
        let m = magnitude(ctx, c, theta)?;
        if r_compare(ctx, &m, &top)? == Ordering::Greater {
            top = m;
        }
    }
    let ratio = r_divide(ctx, &top, &lead)?;
    let mut b = BigInt::ONE.shl(1);
    loop {
        let bq = r_from_integer(ctx, &b)?;
        let one = r_from_integer(ctx, &BigInt::ONE)?;
        let need = r_add(ctx, &ratio, &one)?;
        if r_compare(ctx, &bq, &need)? == Ordering::Greater {
            break;
        }
        b = b.shl(1);
    }
    let bq = r_from_integer(ctx, &b)?;
    let nb = crate::core::algebra::rational::r_negate(ctx, &bq)?;
    let two = r_from_integer(ctx, &BigInt::from(2u64))?;
    let mut out: Vec<(Rational, Rational)> = Vec::new();
    let mut stack = vec![(nb, bq)];
    while let Some((l, r)) = stack.pop() {
        ctx.tick(1)?;
        let t = mobius(ctx, k, p, &l, &r)?;
        match variations(ctx, &t, theta)? {
            0 => {}
            1 => out.push((l, r)),
            _ => {
                let sum = r_add(ctx, &l, &r)?;
                let m = r_divide(ctx, &sum, &two)?;
                if value_at(ctx, k, p, &m)?.iter().all(|q| q.num.is_zero()) {
                    out.push((m.clone(), m.clone()));
                }
                stack.push((m.clone(), r));
                stack.push((l, m));
            }
        }
    }
    // The intervals are pairwise disjoint but for shared ends: ordered by start, then by end (a point [m, m] before
    // the open interval that starts at m).
    let mut sorted: Vec<(Rational, Rational)> = Vec::with_capacity(out.len());
    for iv in out {
        let mut at = sorted.len();
        for (i, s) in sorted.iter().enumerate() {
            let order = match r_compare(ctx, &iv.0, &s.0)? {
                Ordering::Equal => r_compare(ctx, &iv.1, &s.1)?,
                o => o,
            };
            if order == Ordering::Less {
                at = i;
                break;
            }
        }
        sorted.insert(at, iv);
    }
    Ok(sorted)
}

/// Whether the open interval (l, r) holds a root of p (it holds at most one): Descartes's count on the transform.
fn holds_root(ctx: &mut Ctx, k: &NumberField, theta: &RealRoot, p: &[K], l: &Rational, r: &Rational) -> Res<bool> {
    let t = mobius(ctx, k, p, l, r)?;
    Ok(variations(ctx, &t, theta)? == 1)
}

/// One bisection of an interval (l, r) holding exactly one root of p (simple, p square-free), keeping the root: the
/// half that holds it, or [m, m] when the midpoint m is the root.
fn narrow(ctx: &mut Ctx, k: &NumberField, theta: &RealRoot, p: &[K], target: &mut (Rational, Rational)) -> Res<()> {
    let two = r_from_integer(ctx, &BigInt::from(2u64))?;
    let sum = r_add(ctx, &target.0, &target.1)?;
    let m = r_divide(ctx, &sum, &two)?;
    let sm = sign_of_value(ctx, k, theta, p, &m)?;
    if sm == 0 {
        *target = (m.clone(), m);
        return Ok(());
    }
    // The root is simple, so p changes sign across it: it lies in (l, m) when p(l) and p(m) differ in sign, or when
    // p(m) and p(r) agree. An end may itself be a root (a midpoint found exactly); with both ends roots, Descartes's
    // count on (l, m) decides.
    let sl = sign_of_value(ctx, k, theta, p, &target.0)?;
    let left_half = if sl != 0 {
        sl * sm < 0
    } else {
        let sr = sign_of_value(ctx, k, theta, p, &target.1)?;
        if sr != 0 {
            sr * sm > 0
        } else {
            holds_root(ctx, k, theta, p, &target.0, &m)?
        }
    };
    if left_half {
        target.1 = m;
    } else {
        target.0 = m;
    }
    Ok(())
}

/// An isolated root: its interval ((l, r) open with exactly one root inside, or [q, q]) and the square-free
/// polynomial over K it is a root of.
pub type Isolated<'a> = ((Rational, Rational), &'a [K]);

/// A rational strictly between two distinct roots, the left one below the right one, their intervals disjoint but for
/// a shared end: an end strictly between them, or one found by narrowing the interval that is not a single point.
pub fn between<'a>(
    ctx: &mut Ctx,
    k: &NumberField,
    theta: &RealRoot,
    left: &mut Isolated<'a>,
    right: &mut Isolated<'a>,
) -> Res<Rational> {
    loop {
        ctx.tick(1)?;
        let (l, r) = (&left.0, &right.0);
        match r_compare(ctx, &l.1, &r.0)? {
            Ordering::Less => {
                return crate::core::generators::samples::simplest_between(ctx, &l.1, Some(&r.0));
            }
            // A shared end of two open intervals is no root of either, and lies strictly between the two roots.
            Ordering::Equal if l.0 != l.1 && r.0 != r.1 => return Ok(l.1.clone()),
            _ => {}
        }
        let target = if left.0.0 != left.0.1 { &mut *left } else { &mut *right };
        narrow(ctx, k, theta, target.1, &mut target.0)?;
    }
}

/// Whether c(θ) = 0 for a level-1 integer polynomial c (exactly: c reduces to 0 modulo θ's minimal polynomial).
fn vanishes(ctx: &mut Ctx, field: &NumberField, c: &RPoly) -> Res<bool> {
    let mut q = Vec::with_capacity(c.list().len());
    for v in c.list() {
        let RPoly::Int(x) = v else {
            unreachable!("a level-1 polynomial")
        };
        q.push(r_from_integer(ctx, x)?);
    }
    let c = poly::make::<QQ>(ctx, q)?;
    Ok(field.reduce(ctx, &c)?.is_empty())
}

/// A level-2 polynomial in (z, x) without its leading terms in x whose coefficients vanish at z = θ: the same
/// polynomial in x over K, now with a leading coefficient that does not vanish (zero when every coefficient does).
fn truncate_at(ctx: &mut Ctx, field: &NumberField, a: &RPoly) -> Res<RPoly> {
    let mut list = a.list().to_vec();
    while let Some(top) = list.last() {
        if !vanishes(ctx, field, top)? {
            break;
        }
        list.pop();
    }
    Ok(if list.is_empty() { zero(2) } else { RPoly::List(list) })
}

/// The gcd over K of a(θ, x) and b(θ, x), for level-2 integer polynomials in (z, x) of degree ≥ 1 in x whose leading
/// coefficients in x do not vanish at θ, by specializing their subresultant PRS over ℤ[z] (no inverses in K): the
/// subresultants commute with z ↦ θ while the degrees are kept, and over a field the gcd's degree is the least j whose
/// principal subresultant coefficient is not 0, the gcd then being S_j. When the PRS is normal (from b on, each
/// degree one less than the last), S_j is its element of degree j and psc_j that element's leading coefficient, so
/// the gcd is the PRS element of least degree whose leading coefficient does not vanish at θ. `None` for a PRS that
/// is not normal.
fn gcd_at(ctx: &mut Ctx, field: &NumberField, a: &RPoly, b: &RPoly) -> Res<Option<KPoly>> {
    let (a, b) = if degree(a) >= degree(b) { (a, b) } else { (b, a) };
    let prs = subresultant_prs(ctx, a, b, 2)?;
    if prs[1..].windows(2).any(|w| degree(&w[1]) != degree(&w[0]) - 1) {
        return Ok(None);
    }
    for r in prs[1..].iter().rev() {
        if !vanishes(ctx, field, &lc(r))? {
            return over_field(ctx, field, r, 2, 1).map(Some);
        }
    }
    Ok(None)
}

/// p's square-free part over K, by Euclid in K[x]: for the small gcds of [`sector_samples_over`] only.
fn square_free_part(ctx: &mut Ctx, field: &NumberField, p: &[K]) -> Res<KPoly> {
    if p.len() <= 2 {
        return Ok(p.to_vec());
    }
    let d = field.derivative(ctx, p)?;
    let g = field.gcd(ctx, p, &d)?;
    field.exact_quotient(ctx, p, &g)
}

/// W2d (spec §7.2.1): the sector samples of a stack over `alpha` (at least k − 1 real coordinates) for the level-k
/// polynomials `basis`, with the fibres' roots isolated over K = ℚ(θ), θ the one algebraic coordinate the
/// polynomials depend on once the rational ones are substituted: one rational below every root, one strictly between
/// each two consecutive roots and one above every root, ascending (one sample when there is no root).
///
/// Each fibre f is made square-free, then divided by the square-free part of its gcd with the earlier fibres'
/// product, both gcds by [`gcd_at`]: the parts are square-free and pairwise coprime, their roots the fibres' distinct
/// roots, each once. Each part is isolated, and overlapping intervals of different parts are narrowed until disjoint
/// (their roots differ, so this ends). `None` when the route does not apply: no algebraic coordinate or more than
/// one, a fibre that vanishes identically (nullified over the cell, where the Lazard evaluation is needed), or a PRS
/// that is not normal.
pub fn sector_samples_over(
    ctx: &mut Ctx,
    k: usize,
    alpha: &[ExactValue],
    basis: &[&RPoly],
) -> Res<Option<Vec<Rational>>> {
    let mut fibres = Vec::with_capacity(basis.len());
    let mut algebraic: Option<usize> = None;
    for f in basis {
        let mut a = (*f).clone();
        let degs = degrees(&a, k);
        for j in 1..k {
            if degs[j - 1] > 0
                && let ExactValue::Rational(q) = &alpha[j - 1]
            {
                a = substitute(ctx, &a, k, j, q)?;
            }
        }
        for (i, d) in degrees(&a, k)[..k - 1].iter().enumerate() {
            if *d > 0 {
                match algebraic {
                    Some(j) if j != i + 1 => return Ok(None),
                    _ => algebraic = Some(i + 1),
                }
            }
        }
        fibres.push(a);
    }
    let Some(j) = algebraic else { return Ok(None) };
    let ExactValue::Algebraic(RootOf::Real(theta)) = &alpha[j - 1] else {
        return Ok(None);
    };
    if theta.poly.len() < 3 {
        return Ok(None);
    }
    let field = NumberField::from_integer(ctx, &theta.poly)?;
    // The fibres as polynomials in (z, x) = (x_j, x_k), truncated at θ.
    let order: Vec<usize> = (1..=k)
        .map(|i| {
            if i == j {
                1
            } else if i == k {
                2
            } else {
                0
            }
        })
        .collect();
    let mut parts: Vec<KPoly> = Vec::new();
    let mut before: Option<RPoly> = None;
    for a in &fibres {
        let b = permute(ctx, a, k, &order, 2)?;
        let t = truncate_at(ctx, &field, &b)?;
        if is_zero(&t) {
            return Ok(None);
        }
        if degree(&t) < 1 {
            continue;
        }
        let Some(q) = measured!("field_square_free", ctx, coprime_part(ctx, &field, &t, before.as_ref()))? else {
            return Ok(None);
        };
        before = Some(match &before {
            None => t,
            Some(p) => multiply(ctx, p, &t, 2)?,
        });
        if q.len() >= 2 {
            parts.push(q);
        }
    }
    let zero = r_from_integer(ctx, &BigInt::ZERO)?;
    let mut roots: Vec<Isolated> = Vec::new();
    for q in &parts {
        for iv in measured!("field_isolate", ctx, isolate_over_field(ctx, &field, theta, q))? {
            roots.push((iv, q));
        }
    }
    if roots.is_empty() {
        return Ok(Some(vec![zero]));
    }
    measured!("field_merge", ctx, merge(ctx, &field, theta, &mut roots))?;
    let mut out = Vec::with_capacity(roots.len() + 1);
    out.push(below(ctx, &roots[0].0.0)?);
    for i in 1..roots.len() {
        let (left, right) = roots.split_at_mut(i);
        out.push(measured!(
            "field_between",
            ctx,
            between(ctx, &field, theta, &mut left[i - 1], &mut right[0])
        )?);
    }
    out.push(above(ctx, &roots[roots.len() - 1].0.1)?);
    Ok(Some(out))
}

/// The square-free part of t(θ, x) over K without the roots of `before`(θ, x) (`before` truncated at θ like t), or
/// `None` for a PRS that is not normal.
fn coprime_part(ctx: &mut Ctx, field: &NumberField, t: &RPoly, before: Option<&RPoly>) -> Res<Option<KPoly>> {
    let mut q = over_field(ctx, field, t, 2, 1)?;
    if degree(t) >= 2 {
        let dt = derivative(ctx, t, 2)?;
        let Some(g) = gcd_at(ctx, field, t, &dt)? else {
            return Ok(None);
        };
        if g.len() >= 2 {
            q = field.exact_quotient(ctx, &q, &g)?;
        }
    }
    if let Some(p) = before {
        let Some(g) = gcd_at(ctx, field, p, t)? else {
            return Ok(None);
        };
        if g.len() >= 2 {
            // g's distinct roots are roots of q, each once there.
            let s = square_free_part(ctx, field, &g)?;
            q = field.exact_quotient(ctx, &q, &s)?;
        }
    }
    Ok(Some(q))
}

/// Sorts the isolated roots of pairwise coprime parts, narrowing overlapping intervals until every two neighbours are
/// disjoint but for a shared end.
fn merge(ctx: &mut Ctx, field: &NumberField, theta: &RealRoot, roots: &mut [Isolated]) -> Res<()> {
    loop {
        ctx.tick(1)?;
        sort(ctx, roots)?;
        let mut clean = true;
        for i in 1..roots.len() {
            if r_compare(ctx, &roots[i - 1].0.1, &roots[i].0.0)? == Ordering::Greater {
                clean = false;
                let (left, right) = roots.split_at_mut(i);
                for side in [&mut left[i - 1], &mut right[0]] {
                    if side.0.0 != side.0.1 {
                        narrow(ctx, field, theta, side.1, &mut side.0)?;
                    }
                }
            }
        }
        if clean {
            return Ok(());
        }
    }
}

/// Insertion sort by interval start, then end (a point [m, m] before the open interval that starts at m).
fn sort(ctx: &mut Ctx, roots: &mut [Isolated]) -> Res<()> {
    for i in 1..roots.len() {
        let mut j = i;
        while j > 0 {
            let (a, b) = (&roots[j - 1].0, &roots[j].0);
            let order = match r_compare(ctx, &b.0, &a.0)? {
                Ordering::Equal => r_compare(ctx, &b.1, &a.1)?,
                o => o,
            };
            if order != Ordering::Less {
                break;
            }
            roots.swap(j - 1, j);
            j -= 1;
        }
    }
    Ok(())
}

/// A rational below x (≤ the first root's interval start): 0 when x > 0, else ⌈x⌉ − 1, as `sector_sample` picks.
fn below(ctx: &mut Ctx, x: &Rational) -> Res<Rational> {
    if x.num.is_positive() {
        return r_from_integer(ctx, &BigInt::ZERO);
    }
    let ceil = -&floor_div(&-&x.num, &x.den);
    r_from_integer(ctx, &(&ceil - &BigInt::ONE))
}

/// A rational above x (≥ the last root's interval end): 0 when x < 0, else ⌊x⌋ + 1.
fn above(ctx: &mut Ctx, x: &Rational) -> Res<Rational> {
    if x.num.is_negative() {
        return r_from_integer(ctx, &BigInt::ZERO);
    }
    r_from_integer(ctx, &(&floor_div(&x.num, &x.den) + &BigInt::ONE))
}

/// ⌊n/d⌋ for d > 0.
fn floor_div(num: &BigInt, den: &BigInt) -> BigInt {
    if !num.is_negative() {
        num / den
    } else {
        -(&(&(&(-num) + den) - &BigInt::ONE) / den)
    }
}

/// A level-k polynomial in x_j and x_k only as a polynomial in x_k over K = ℚ(x_j) (coefficients reduced modulo
/// K's defining polynomial), without trailing zeros: empty when it vanishes identically at x_j = θ.
fn over_field(ctx: &mut Ctx, field: &NumberField, a: &RPoly, k: usize, j: usize) -> Res<KPoly> {
    let mut table: Vec<Vec<BigInt>> = Vec::new();
    for (e, c) in terms(a, k) {
        ctx.tick(1)?;
        demand(
            e.iter().enumerate().all(|(i, d)| *d == 0 || i + 1 == j || i + 1 == k),
            Code::VerificationFailed,
            "a fibre depends on one algebraic coordinate",
        )?;
        let (ek, ej) = (e[k - 1], e[j - 1]);
        if table.len() <= ek {
            table.resize(ek + 1, Vec::new());
        }
        if table[ek].len() <= ej {
            table[ek].resize(ej + 1, BigInt::ZERO);
        }
        table[ek][ej] = &table[ek][ej] + &c;
    }
    let mut out: KPoly = Vec::with_capacity(table.len());
    for row in table {
        let mut q = Vec::with_capacity(row.len());
        for c in &row {
            q.push(r_from_integer(ctx, c)?);
        }
        let c = poly::make::<QQ>(ctx, q)?;
        out.push(field.reduce(ctx, &c)?);
    }
    Ok(field.trim(&out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::algebra::rational::rational;
    use crate::core::algebraic::root_of::real_roots_z;

    fn q(ctx: &mut Ctx, n: i64, d: i64) -> Rational {
        rational(ctx, BigInt::from(n), BigInt::from(d)).unwrap()
    }

    /// K = ℚ(√2) and θ = √2.
    fn sqrt2(ctx: &mut Ctx) -> (NumberField, RealRoot) {
        let m = [BigInt::from(-2), BigInt::ZERO, BigInt::ONE];
        let k = NumberField::from_integer(ctx, &m).unwrap();
        let roots = real_roots_z(ctx, &m).unwrap();
        (k, roots[1].0.clone())
    }

    /// Whether x lies in the interval (closed).
    fn holds(ctx: &mut Ctx, iv: &(Rational, Rational), x: f64) -> bool {
        let _ = ctx;
        let lo = iv.0.num.to_f64() / iv.0.den.to_f64();
        let hi = iv.1.num.to_f64() / iv.1.den.to_f64();
        lo <= x && x <= hi
    }

    #[test]
    fn isolates_the_roots_of_x2_minus_sqrt2() {
        let mut ctx = Ctx::unbounded();
        let (k, theta) = sqrt2(&mut ctx);
        let t = k.generator(&mut ctx).unwrap();
        let minus_t: K = t
            .iter()
            .map(|c| crate::core::algebra::rational::r_negate(&mut ctx, c).unwrap())
            .collect();
        let unit = q(&mut ctx, 1, 1);
        let one = k.rational(&mut ctx, &unit).unwrap();
        let p = vec![minus_t, Vec::new(), one];
        let roots = isolate_over_field(&mut ctx, &k, &theta, &p).unwrap();
        assert_eq!(roots.len(), 2);
        let r = 2f64.sqrt().sqrt();
        assert!(holds(&mut ctx, &roots[0], -r) && !holds(&mut ctx, &roots[0], r));
        assert!(holds(&mut ctx, &roots[1], r) && !holds(&mut ctx, &roots[1], -r));
    }

    #[test]
    fn finds_a_rational_root_and_one_in_the_field() {
        let mut ctx = Ctx::unbounded();
        let (k, theta) = sqrt2(&mut ctx);
        // (x − θ)(x + 1) = x² + (1 − θ)x − θ.
        let t = k.generator(&mut ctx).unwrap();
        let unit = q(&mut ctx, 1, 1);
        let one = k.rational(&mut ctx, &unit).unwrap();
        let minus_t: K = t
            .iter()
            .map(|c| crate::core::algebra::rational::r_negate(&mut ctx, c).unwrap())
            .collect();
        let b = k.add(&mut ctx, &one, &minus_t).unwrap();
        let p = vec![minus_t, b, one];
        let mut roots = isolate_over_field(&mut ctx, &k, &theta, &p).unwrap();
        assert_eq!(roots.len(), 2);
        assert!(holds(&mut ctx, &roots[0], -1.0));
        assert!(holds(&mut ctx, &roots[1], 2f64.sqrt()));
        // A rational strictly between them, and p changes sign across it.
        let (a, c) = (roots.remove(0), roots.remove(0));
        let (mut a, mut c): (Isolated, Isolated) = ((a, &p), (c, &p));
        let s = between(&mut ctx, &k, &theta, &mut a, &mut c).unwrap();
        let x = s.num.to_f64() / s.den.to_f64();
        assert!(-1.0 < x && x < 2f64.sqrt());
        assert!(sign_of_value(&mut ctx, &k, &theta, &p, &s).unwrap() < 0);
    }

    fn as_f64(q: &Rational) -> f64 {
        q.num.to_f64() / q.den.to_f64()
    }

    /// Fibres over x = √2 of 2y² + 2xy + 1 (a double root at −√2/2) and y² − 2 (roots ±√2, one shared with y − x):
    /// one sample in each sector of the distinct roots −√2, −√2/2, √2.
    #[test]
    fn sector_samples_separate_the_distinct_roots() {
        use crate::core::cad::recursive::from_terms;
        let mut ctx = Ctx::unbounded();
        let (_, theta) = sqrt2(&mut ctx);
        let alpha = [ExactValue::Algebraic(RootOf::Real(theta))];
        let int = |v: i64| BigInt::from(v);
        let a = from_terms(
            &mut ctx,
            &[(vec![0, 2], int(2)), (vec![1, 1], int(2)), (vec![0, 0], int(1))],
            2,
        )
        .unwrap();
        let b = from_terms(&mut ctx, &[(vec![0, 2], int(1)), (vec![0, 0], int(-2))], 2).unwrap();
        let c = from_terms(&mut ctx, &[(vec![0, 1], int(1)), (vec![1, 0], int(-1))], 2).unwrap();
        let samples = sector_samples_over(&mut ctx, 2, &alpha, &[&a, &b, &c])
            .unwrap()
            .unwrap();
        let x: Vec<f64> = samples.iter().map(as_f64).collect();
        let r = 2f64.sqrt();
        assert_eq!(x.len(), 4, "{x:?}");
        assert!(
            x[0] < -r && -r < x[1] && x[1] < -r / 2.0 && -r / 2.0 < x[2] && x[2] < r && r < x[3],
            "{x:?}"
        );
    }

    /// The route steps aside where the norm path is needed: a fibre that vanishes identically (x² − 2 at x = √2),
    /// and rational coordinates only.
    #[test]
    fn sector_samples_step_aside() {
        use crate::core::cad::recursive::from_terms;
        let mut ctx = Ctx::unbounded();
        let (_, theta) = sqrt2(&mut ctx);
        let int = |v: i64| BigInt::from(v);
        let nullified = from_terms(&mut ctx, &[(vec![2, 1], int(1)), (vec![0, 1], int(-2))], 2).unwrap();
        let alpha = [ExactValue::Algebraic(RootOf::Real(theta))];
        assert!(
            sector_samples_over(&mut ctx, 2, &alpha, &[&nullified])
                .unwrap()
                .is_none()
        );
        let line = from_terms(&mut ctx, &[(vec![0, 1], int(1)), (vec![1, 0], int(-1))], 2).unwrap();
        let rational_alpha = [ExactValue::Rational(q(&mut ctx, 1, 2))];
        assert!(
            sector_samples_over(&mut ctx, 2, &rational_alpha, &[&line])
                .unwrap()
                .is_none()
        );
    }
}
