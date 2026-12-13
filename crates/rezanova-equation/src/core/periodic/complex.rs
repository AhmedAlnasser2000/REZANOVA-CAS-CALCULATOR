// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Complex decisions of slice 4 (part B; port of `periodic/complex.ts`): equations and ≠ conditions in one complex
//! target with exp, log, principal powers and trig, as exact sets — points, affine families a + ω·k and families in
//! several integer parameters.
//!
//! Canonical affine families: the period is oriented (Re ω > 0, or Re ω = 0 and Im ω > 0); families with
//! commensurable periods are merged over a common period and split into maximal orbits, so the period is minimal
//! (e^{2z} = 1 is πi·k); the anchor a is the member with Re(a/ω) ∈ (−1/2, 1/2]. Conjunctions intersect lattices
//! exactly (parallel periods by a congruence, non-parallel ones in at most one point); ≠ conditions remove
//! sublattices or single members (k ≠ m).

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_subtract, rational};
use crate::core::decision::rational_form::{POLYNOMIAL_DECISION, Refusal};
use crate::core::execution::{Ctx, EqError, Res};
use crate::core::insertion::InsertionMap;
use crate::core::representation::angles::expand_constant;
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::real_order::START_BITS;
use crate::core::representation::relation::{Condition, ConditionKind, Domain, Op, RelationProblem};
use crate::core::representation::solution_set::{
    EquationOutcome, PointValue, SolutionSet, finite_set, normalize_set, resource_outcome, union_set,
};
use crate::core::representation::transform::{ProofLogBuilder, TransformRule};

use super::complex_rules::COMPLEX_PIPELINE;
use super::complex_zeros::{AffineFamily, ComplexZeros, GeneralFamily, complex_zeros, rational_value};
use super::inversion::COMPOSITION;
use super::rectangular::{ZeroTest, complex_is_zero, floor_turns, lattice_index, quotient, rect};
use crate::core::generators::inversion::Fresh;
use crate::core::generators::lattice::CERTIFIED_NUMERICS;

/// The decision of a complex leaf.
#[derive(Clone, Debug)]
pub enum ComplexDecision {
    /// Its set.
    Set(SolutionSet),
    /// No solution.
    Empty,
    /// Not decided here; `unsupported` marks what the slice never decides (orders over ℂ).
    Refused {
        /// The refusal.
        refusal: Refusal,
        /// Outside the slice.
        unsupported: bool,
    },
}

enum Thrown {
    Refused(Refusal, bool),
    Err(EqError),
}

impl From<EqError> for Thrown {
    fn from(e: EqError) -> Thrown {
        Thrown::Err(e)
    }
}

type Z<T> = Result<T, Thrown>;

fn refuse<T>(owner: &str, detail: &str) -> Z<T> {
    Err(Thrown::Refused(Refusal::new(owner, detail), false))
}

fn r_floor(r: &Rational) -> BigInt {
    if !r.num.is_negative() {
        &r.num / &r.den
    } else {
        -((&(-&r.num) + &r.den - BigInt::ONE) / &r.den)
    }
}

fn two_pi(store: &mut ExpressionStore) -> Res<ExprId> {
    let two = store.integer(2)?;
    let pi = store.constant("pi")?;
    store.mul(&[two, pi])
}

/// c·id, with 0 for c = 0 (0·i would stay: i is undefined over ℝ).
fn times(store: &mut ExpressionStore, c: &Rational, id: ExprId) -> Res<ExprId> {
    if c.num.is_zero() {
        return store.integer(0);
    }
    let n = store.number(c.clone())?;
    store.mul(&[n, id])
}

fn times_int(store: &mut ExpressionStore, c: &BigInt, id: ExprId) -> Res<ExprId> {
    let r = rational(&mut store.ctx, c.clone(), BigInt::ONE)?;
    times(store, &r, id)
}

/// Orient the period into the upper half-plane (or along the positive reals).
fn orient(store: &mut ExpressionStore, f: AffineFamily) -> Z<AffineFamily> {
    let Some(r) = rect(store, f.period)? else {
        return refuse(COMPOSITION, "a period without rectangular parts");
    };
    let si = if complex_is_zero(store, r.im)? == ZeroTest::Zero {
        0
    } else {
        sign_of(store, r.im)?
    };
    let sr = sign_of(store, r.re)?;
    if si > 0 || (si == 0 && sr > 0) {
        return Ok(f);
    }
    let np = store.neg(f.period)?;
    let period = expand_constant(store, np)?;
    let nph = store.neg(f.phase)?;
    let phase = expand_constant(store, nph)?;
    Ok(AffineFamily {
        anchor: f.anchor,
        period,
        phase,
    })
}

fn sign_of(store: &mut ExpressionStore, id: ExprId) -> Z<i8> {
    if complex_is_zero(store, id)? == ZeroTest::Zero {
        return Ok(0);
    }
    let mut bits = START_BITS;
    loop {
        store.ctx.tick(1)?;
        match enclose(store, id, bits)? {
            Enclosed::Bounds(e) if e.lo.num.is_positive() => return Ok(1),
            Enclosed::Bounds(e) if e.hi.num.is_negative() => return Ok(-1),
            Enclosed::Bounds(_) | Enclosed::Unknown => {}
            _ => return refuse(COMPOSITION, "a sign that cannot be enclosed"),
        }
        bits = bits.saturating_mul(2);
    }
}

/// The member with Re(a/ω) ∈ (−1/2, 1/2]: a + f·ω with f = ⌊(π − φ)/2π⌋.
fn windowed(store: &mut ExpressionStore, f: AffineFamily) -> Res<AffineFamily> {
    let pi = store.constant("pi")?;
    let d = store.sub(pi, f.phase)?;
    let e = expand_constant(store, d)?;
    let n = floor_turns(store, e)?;
    if n.is_zero() {
        return Ok(AffineFamily {
            anchor: expand_constant(store, f.anchor)?,
            ..f
        });
    }
    let t = times_int(store, &n, f.period)?;
    let a = store.add(&[f.anchor, t])?;
    let anchor = expand_constant(store, a)?;
    let tp = two_pi(store)?;
    let t = times_int(store, &n, tp)?;
    let p = store.add(&[f.phase, t])?;
    let phase = expand_constant(store, p)?;
    Ok(AffineFamily {
        anchor,
        period: f.period,
        phase,
    })
}

fn gcd(a: &BigInt, b: &BigInt) -> BigInt {
    let (mut a, mut b) = (a.abs(), b.abs());
    while !b.is_zero() {
        let r = &a % &b;
        a = b;
        b = r;
    }
    a
}

fn lcm(a: &BigInt, b: &BigInt) -> BigInt {
    &(a / &gcd(a, b)) * b
}

fn frac(ctx: &mut Ctx, q: &Rational) -> Res<Rational> {
    let f = rational(ctx, r_floor(q), BigInt::ONE)?;
    r_subtract(ctx, q, &f)
}

/// Canonical families: oriented, merged over common periods, split into maximal orbits, windowed.
fn canonical_families(store: &mut ExpressionStore, families: &[AffineFamily]) -> Z<Vec<AffineFamily>> {
    let mut oriented = Vec::with_capacity(families.len());
    for &f in families {
        oriented.push(orient(store, f)?);
    }
    let mut groups: Vec<(ExprId, Vec<(AffineFamily, Rational)>)> = Vec::new();
    for f in oriented {
        let mut placed = false;
        for g in &mut groups {
            let q = quotient(store, f.period, g.0)?;
            if let Some(ratio) = rational_value(store, q)?
                && ratio.num.is_positive()
            {
                g.1.push((f, ratio));
                placed = true;
                break;
            }
        }
        if !placed {
            let one = rational(&mut store.ctx, BigInt::ONE, BigInt::ONE)?;
            groups.push((f.period, vec![(f, one)]));
        }
    }
    let mut out = Vec::new();
    for (base, members) in groups {
        // Ω = base·(lcm of numerators)/(gcd of denominators): every period divides it.
        let num = members.iter().fold(BigInt::ONE, |a, (_, r)| lcm(&a, &r.num));
        let den = members.iter().fold(BigInt::ZERO, |a, (_, r)| gcd(&a, &r.den));
        let q = rational(&mut store.ctx, num.clone(), den.clone())?;
        let qn = store.number(q)?;
        let m = store.mul(&[qn, base])?;
        let omega = expand_constant(store, m)?;
        let mut elements: Vec<(ExprId, ExprId)> = Vec::new();
        for (f, ratio) in &members {
            let big_r = rational(&mut store.ctx, &num * &ratio.den, &den * &ratio.num)?; // Ω / ω_f, an integer
            store.ctx.allocate(big_r.num.to_u64().unwrap_or(u64::MAX))?;
            let mut s = BigInt::ZERO;
            while s < big_r.num {
                let t = times_int(store, &s, f.period)?;
                let a = store.add(&[f.anchor, t])?;
                let anchor = expand_constant(store, a)?;
                let inv = rational(&mut store.ctx, BigInt::ONE, big_r.num.clone())?;
                let inv = store.number(inv)?;
                let tp = two_pi(store)?;
                let t = times_int(store, &s, tp)?;
                let p = store.add(&[f.phase, t])?;
                let m = store.mul(&[inv, p])?;
                let phase = expand_constant(store, m)?;
                elements.push((anchor, phase));
                s = &s + &BigInt::ONE;
            }
        }
        // Classes of anchors differing by rational multiples of Ω; offsets in [0, 1).
        let mut classes: Vec<((ExprId, ExprId), Vec<Rational>)> = Vec::new();
        for e in elements {
            store.ctx.tick(1)?;
            let mut placed = false;
            for c in &mut classes {
                let d = store.sub(e.0, c.0.0)?;
                let d = expand_constant(store, d)?;
                let q = quotient(store, d, omega)?;
                let Some(q) = rational_value(store, q)? else {
                    continue;
                };
                let o = frac(&mut store.ctx, &q)?;
                if !c.1.iter().any(|x| x.num == o.num && x.den == o.den) {
                    c.1.push(o);
                }
                placed = true;
                break;
            }
            if !placed {
                let zero = rational(&mut store.ctx, BigInt::ZERO, BigInt::ONE)?;
                classes.push((e, vec![zero]));
            }
        }
        for (rep, offsets) in classes {
            for (s, m) in maximal_orbits(&mut store.ctx, &offsets)? {
                let t = times(store, &s, omega)?;
                let a = store.add(&[rep.0, t])?;
                let anchor = expand_constant(store, a)?;
                let inv = rational(&mut store.ctx, BigInt::ONE, m.clone())?;
                let inv = store.number(inv)?;
                let p = store.mul(&[inv, omega])?;
                let period = expand_constant(store, p)?;
                let tp = two_pi(store)?;
                let t = times(store, &s, tp)?;
                let sum = store.add(&[rep.1, t])?;
                let ph = times_int(store, &m, sum)?;
                let phase = expand_constant(store, ph)?;
                out.push(windowed(store, AffineFamily { anchor, period, phase })?);
            }
        }
    }
    Ok(out)
}

/// Offsets (rationals in [0, 1)) as disjoint maximal orbits s + j/m, largest m first, then smallest s.
fn maximal_orbits(ctx: &mut Ctx, offsets: &[Rational]) -> Res<Vec<(Rational, BigInt)>> {
    let key = |r: &Rational| r.text();
    let mut left: InsertionMap<String, Rational> = InsertionMap::new();
    for o in offsets {
        left.insert(key(o), o.clone());
    }
    let mut out = Vec::new();
    while !left.is_empty() {
        let mut found: Option<(Rational, BigInt)> = None;
        let mut sorted: Vec<Rational> = left.values().cloned().collect();
        crate::core::js_sort::js_sort_by(&mut sorted, |a, b| {
            Ok(if &a.num * &b.den < &b.num * &a.den {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Greater
            })
        })?;
        let mut m = BigInt::from(left.len() as u64);
        while m >= BigInt::ONE && found.is_none() {
            ctx.tick(1)?;
            for s in &sorted {
                // The whole orbit first, as TypeScript builds it, then the membership test.
                let count = m.to_u64().unwrap_or(0);
                let mut orbit = Vec::with_capacity(count as usize);
                for j in 0..count {
                    let r = rational(ctx, &(&s.num * &m) + &(&BigInt::from(j) * &s.den), &s.den * &m)?;
                    orbit.push(frac(ctx, &r)?);
                }
                if orbit.iter().all(|o| left.contains_key(&key(o))) {
                    found = Some((s.clone(), m.clone()));
                    break;
                }
            }
            m = &m - &BigInt::ONE;
        }
        let (s, m) = found.expect("an orbit of size 1 always exists");
        let mut j = BigInt::ZERO;
        while j < m {
            let r = rational(ctx, &(&s.num * &m) + &(&j * &s.den), &s.den * &m)?;
            let o = frac(ctx, &r)?;
            left.remove(&key(&o));
            j = &j + &BigInt::ONE;
        }
        out.push((s, m));
    }
    Ok(out)
}

/// The integer nearest to a real closed form, from enclosures (a candidate, confirmed exactly by the caller).
fn nearest_integer(store: &mut ExpressionStore, id: ExprId) -> Z<BigInt> {
    let mut bits = START_BITS;
    loop {
        store.ctx.tick(1)?;
        match enclose(store, id, bits)? {
            Enclosed::Bounds(e) => {
                let ctx = &mut store.ctx;
                let half = rational(ctx, BigInt::ONE, BigInt::from(2))?;
                let a = r_floor(&r_subtract(ctx, &e.lo, &half)?) + BigInt::ONE;
                let b = r_floor(&r_subtract(ctx, &e.hi, &half)?) + BigInt::ONE;
                if a == b {
                    return Ok(a);
                }
            }
            Enclosed::Unknown => {}
            _ => return refuse(COMPOSITION, "an intersection index that cannot be enclosed"),
        }
        bits = bits.saturating_mul(2);
    }
}

fn mod_inverse(b: &BigInt, a: &BigInt) -> BigInt {
    let m = |x: &BigInt| &(&(x % a) + a) % a;
    let (mut r0, mut r1, mut s0, mut s1) = (m(b), a.clone(), BigInt::ONE, BigInt::ZERO);
    while !r1.is_zero() {
        let q = &r0 / &r1;
        let r2 = &r0 - &(&q * &r1);
        r0 = std::mem::replace(&mut r1, r2);
        let s2 = &s0 - &(&q * &s1);
        s0 = std::mem::replace(&mut s1, s2);
    }
    m(&s0)
}

enum Meet {
    Family(AffineFamily),
    Point(ExprId),
    None,
}

/// F₁ ∩ F₂ exactly: a congruence for parallel periods, at most one point otherwise.
fn intersect(store: &mut ExpressionStore, big_f: AffineFamily, big_g: AffineFamily) -> Z<Meet> {
    let f = orient(store, big_f)?;
    let g = orient(store, big_g)?;
    let q = quotient(store, g.period, f.period)?;
    if let Some(ratio) = rational_value(store, q)?
        && ratio.num.is_positive()
    {
        let (a, b) = (ratio.num.clone(), ratio.den.clone());
        let bi = store.integer(b.clone())?;
        let delta = quotient(store, f.period, bi)?;
        let Some(n) = lattice_index(store, g.anchor, f.anchor, delta)? else {
            return Ok(Meet::None);
        };
        // b·k − a·m = N: k ≡ N·b⁻¹ (mod a).
        let k0 = if a.is_one() {
            BigInt::ZERO
        } else {
            let nm = &(&(&n % &a) + &a) % &a;
            &(&nm * &mod_inverse(&b, &a)) % &a
        };
        let t = times_int(store, &k0, f.period)?;
        let s = store.add(&[f.anchor, t])?;
        let anchor = expand_constant(store, s)?;
        let ai = store.integer(a.clone())?;
        let p = store.mul(&[ai, f.period])?;
        let period = expand_constant(store, p)?;
        let inv = rational(&mut store.ctx, BigInt::ONE, a)?;
        let inv = store.number(inv)?;
        let tp = two_pi(store)?;
        let t = times_int(store, &k0, tp)?;
        let s = store.add(&[f.phase, t])?;
        let m = store.mul(&[inv, s])?;
        let phase = expand_constant(store, m)?;
        return Ok(Meet::Family(AffineFamily { anchor, period, phase }));
    }
    let w1 = rect(store, f.period)?;
    let w2 = rect(store, g.period)?;
    let d = store.sub(g.anchor, f.anchor)?;
    let d = expand_constant(store, d)?;
    let big_d = rect(store, d)?;
    let (Some(w1), Some(w2), Some(big_d)) = (w1, w2, big_d) else {
        return refuse(COMPOSITION, "an intersection without rectangular parts");
    };
    let a = store.mul(&[w2.re, w1.im])?;
    let b = store.mul(&[w1.re, w2.im])?;
    let s = store.sub(a, b)?;
    let det = expand_constant(store, s)?;
    if complex_is_zero(store, det)? == ZeroTest::Zero {
        return refuse(CERTIFIED_NUMERICS, "families with incommensurable parallel periods");
    }
    // k·ω₁ − m·ω₂ = D over ℝ²: one real solution; the nearest integers are confirmed exactly.
    let a = store.mul(&[w2.re, big_d.im])?;
    let b = store.mul(&[w2.im, big_d.re])?;
    let s = store.sub(a, b)?;
    let s = expand_constant(store, s)?;
    let q = quotient(store, s, det)?;
    let k = nearest_integer(store, q)?;
    let a = store.mul(&[w1.re, big_d.im])?;
    let b = store.mul(&[w1.im, big_d.re])?;
    let s = store.sub(a, b)?;
    let s = expand_constant(store, s)?;
    let q = quotient(store, s, det)?;
    let m = nearest_integer(store, q)?;
    let t = times_int(store, &k, f.period)?;
    let s = store.add(&[f.anchor, t])?;
    let point = expand_constant(store, s)?;
    let t = times_int(store, &m, g.period)?;
    let other = store.add(&[g.anchor, t])?;
    let diff = store.sub(point, other)?;
    Ok(if complex_is_zero(store, diff)? == ZeroTest::Zero {
        Meet::Point(point)
    } else {
        Meet::None
    })
}

/// F without G (G ⊂ F a sublattice of index q, or all of F).
fn remove(store: &mut ExpressionStore, big_f: AffineFamily, big_g: AffineFamily) -> Z<Vec<AffineFamily>> {
    let f = orient(store, big_f)?;
    let og = orient(store, big_g)?;
    let q = quotient(store, og.period, f.period)?;
    let q = rational_value(store, q)?.expect("a sublattice has a rational index");
    if q.num.is_one() && q.den.is_one() {
        return Ok(Vec::new());
    }
    let k0 = lattice_index(store, big_g.anchor, f.anchor, f.period)?.expect("a member");
    let big_q = q.num.clone();
    let mut out = Vec::new();
    let mut s = BigInt::ZERO;
    while s < big_q {
        let r = &(&(&(&s - &k0) % &big_q) + &big_q) % &big_q;
        if !r.is_zero() {
            let t = times_int(store, &s, f.period)?;
            let a = store.add(&[f.anchor, t])?;
            let anchor = expand_constant(store, a)?;
            let qi = store.integer(big_q.clone())?;
            let p = store.mul(&[qi, f.period])?;
            let period = expand_constant(store, p)?;
            let inv = rational(&mut store.ctx, BigInt::ONE, big_q.clone())?;
            let inv = store.number(inv)?;
            let tp = two_pi(store)?;
            let t = times_int(store, &s, tp)?;
            let sum = store.add(&[f.phase, t])?;
            let m = store.mul(&[inv, sum])?;
            let phase = expand_constant(store, m)?;
            out.push(AffineFamily { anchor, period, phase });
        }
        s = &s + &BigInt::ONE;
    }
    Ok(out)
}

/// e(p) = 0 exactly (undefined values count as not satisfied).
fn vanishes_at(store: &mut ExpressionStore, e: ExprId, x: &str, p: ExprId) -> Z<bool> {
    let s = store.substitute(e, &BTreeMap::from([(x.to_string(), p)]))?;
    match complex_is_zero(store, s)? {
        ZeroTest::Unknown => refuse(COMPOSITION, "a candidate that cannot be checked exactly"),
        z => Ok(z == ZeroTest::Zero),
    }
}

fn defined_nonzero_at(store: &mut ExpressionStore, e: ExprId, x: &str, p: ExprId) -> Z<bool> {
    let s = store.substitute(e, &BTreeMap::from([(x.to_string(), p)]))?;
    match complex_is_zero(store, s)? {
        ZeroTest::Unknown => refuse(COMPOSITION, "a candidate that cannot be checked exactly"),
        z => Ok(z == ZeroTest::Nonzero),
    }
}

type Found = (Vec<ExprId>, Vec<AffineFamily>, Vec<GeneralFamily>);

fn zeros_or_throw(z: ComplexZeros) -> Z<Option<Found>> {
    match z {
        ComplexZeros::Refused(r) => Err(Thrown::Refused(r, false)),
        ComplexZeros::All => Ok(None),
        ComplexZeros::Zeros {
            points,
            affine,
            general,
        } => Ok(Some((points, affine, general))),
    }
}

fn parameter_names(x: &str, count: usize) -> Vec<String> {
    let base = if x == "k" { "n" } else { "k" };
    if count == 1 {
        vec![base.to_string()]
    } else {
        (0..count).map(|i| format!("{base}{}", i + 1)).collect()
    }
}

/// Decides a complex leaf.
pub fn decide_complex_leaf(store: &mut ExpressionStore, leaf: &RelationProblem) -> Res<ComplexDecision> {
    match leaf_inner(store, leaf) {
        Ok(d) => Ok(d),
        Err(Thrown::Refused(refusal, unsupported)) => Ok(ComplexDecision::Refused { refusal, unsupported }),
        Err(Thrown::Err(e)) => Err(e),
    }
}

fn leaf_inner(store: &mut ExpressionStore, leaf: &RelationProblem) -> Z<ComplexDecision> {
    let x = leaf.targets[0].clone();
    let mut fresh = Fresh::new();
    let (mut eqs, mut nes) = (Vec::new(), Vec::new());
    for r in &leaf.relations {
        match r.op {
            Op::Eq => eqs.push(store.sub(r.lhs, r.rhs)?),
            Op::Ne => nes.push(store.sub(r.lhs, r.rhs)?),
            _ => {
                return Err(Thrown::Refused(
                    Refusal::new(POLYNOMIAL_DECISION, "order relations over ℂ"),
                    true,
                ));
            }
        }
    }
    for c in &leaf.conditions {
        match c.kind {
            ConditionKind::InDomain => {}
            ConditionKind::Nonzero => nes.push(c.expr),
            ConditionKind::NotEqual => nes.push(store.sub(c.expr, c.other.expect("binary"))?),
            ConditionKind::Equal => eqs.push(store.sub(c.expr, c.other.expect("binary"))?),
            _ => {
                return Err(Thrown::Refused(
                    Refusal::new(POLYNOMIAL_DECISION, "order conditions over ℂ"),
                    true,
                ));
            }
        }
    }
    let mut zero_sets: Vec<Found> = Vec::new();
    for &e in &eqs {
        let z = complex_zeros(store, e, &x, &mut fresh)?;
        if let Some(found) = zeros_or_throw(z)? {
            zero_sets.push(found);
        }
    }
    let mut exclusions: Vec<Option<Found>> = Vec::new();
    for &e in &nes {
        let z = complex_zeros(store, e, &x, &mut fresh)?;
        exclusions.push(zeros_or_throw(z)?);
    }
    if exclusions.iter().any(|z| z.is_none()) {
        return Ok(ComplexDecision::Empty);
    }
    let excluded: Vec<Found> = exclusions.into_iter().flatten().collect();
    if zero_sets.is_empty() {
        if excluded.iter().any(|z| !z.1.is_empty() || !z.2.is_empty()) {
            return refuse(
                "EQUATION-RESULT-CONTRACT1",
                "the complement of an infinite family over ℂ",
            );
        }
        let holes: Vec<Vec<PointValue>> = excluded
            .iter()
            .flat_map(|z| z.0.iter().map(|&p| vec![PointValue::Expression(p)]))
            .collect();
        return Ok(ComplexDecision::Set(SolutionSet::Cofinite {
            variables: vec![x],
            except: holes,
        }));
    }
    // Equations: candidate points from every zero set, families intersected across equations.
    let mut affine: Vec<AffineFamily> = zero_sets[0].1.clone();
    let general: Vec<GeneralFamily> = zero_sets[0].2.clone();
    let mut candidates: Vec<ExprId> = zero_sets.iter().flat_map(|z| z.0.iter().copied()).collect();
    for z in &zero_sets[1..] {
        if !general.is_empty() || !z.2.is_empty() {
            return refuse(COMPOSITION, "an intersection with a non-affine family");
        }
        let mut next = Vec::new();
        for &big_f in &affine {
            for &big_g in &z.1 {
                match intersect(store, big_f, big_g)? {
                    Meet::Family(fam) => next.push(fam),
                    Meet::Point(p) => candidates.push(p),
                    Meet::None => {}
                }
            }
        }
        affine = next;
    }
    // ≠ conditions: sublattices removed, single members become holes.
    let mut holes: Vec<ExprId> = Vec::new();
    for z in &excluded {
        if !general.is_empty() && (!z.1.is_empty() || !z.2.is_empty()) {
            return refuse(COMPOSITION, "an exclusion from a non-affine family");
        }
        if !z.2.is_empty() && !affine.is_empty() {
            return refuse(COMPOSITION, "a non-affine exclusion from a family");
        }
        for &big_g in &z.1 {
            let mut next = Vec::new();
            for &big_f in &affine {
                match intersect(store, big_f, big_g)? {
                    Meet::Family(fam) => next.extend(remove(store, big_f, fam)?),
                    meet => {
                        next.push(big_f);
                        if let Meet::Point(p) = meet {
                            holes.push(p);
                        }
                    }
                }
            }
            affine = next;
        }
        holes.extend(z.0.iter().copied());
    }
    let families = canonical_families(store, &affine)?;
    let mut points: Vec<ExprId> = Vec::new();
    'candidates: for p in candidates {
        for &q in &points {
            let d = store.sub(p, q)?;
            if complex_is_zero(store, d)? == ZeroTest::Zero {
                continue 'candidates;
            }
        }
        for fam in &families {
            if lattice_index(store, p, fam.anchor, fam.period)?.is_some() {
                continue 'candidates;
            }
        }
        let mut holds = true;
        for &e in &eqs {
            if !vanishes_at(store, e, &x, p)? {
                holds = false;
                break;
            }
        }
        if holds {
            for &e in &nes {
                if !defined_nonzero_at(store, e, &x, p)? {
                    holds = false;
                    break;
                }
            }
        }
        if holds {
            points.push(p);
        }
    }
    for &h in &holes {
        if !general.is_empty() {
            let mut all = true;
            for &e in &eqs {
                if !vanishes_at(store, e, &x, h)? {
                    all = false;
                    break;
                }
            }
            if all {
                return refuse(COMPOSITION, "an excluded point on a non-affine family");
            }
        }
    }
    let mut sets: Vec<SolutionSet> = Vec::new();
    if !points.is_empty() {
        sets.push(finite_set(
            std::slice::from_ref(&x),
            points.iter().map(|&p| vec![PointValue::Expression(p)]).collect(),
        )?);
    }
    let k = parameter_names(&x, 1).remove(0);
    let k_id = store.symbol(&k)?;
    for fam in &families {
        let mut constraints = Vec::new();
        for &h in &holes {
            if let Some(m) = lattice_index(store, h, fam.anchor, fam.period)? {
                let mi = store.integer(m)?;
                constraints.push(Condition::binary(ConditionKind::NotEqual, k_id, mi));
            }
        }
        let pk = store.mul(&[fam.period, k_id])?;
        let s = store.add(&[fam.anchor, pk])?;
        let value = expand_constant(store, s)?;
        sets.push(SolutionSet::Periodic {
            variables: vec![x.clone()],
            values: vec![value],
            integer_parameters: vec![k.clone()],
            constraints,
        });
    }
    for g in &general {
        let names = parameter_names(&x, g.params.len());
        let mut map = BTreeMap::new();
        for (i, p) in g.params.iter().enumerate() {
            map.insert(p.clone(), store.symbol(&names[i])?);
        }
        let value = store.substitute(g.value, &map)?;
        let mut constraints = Vec::with_capacity(g.constraints.len());
        for c in &g.constraints {
            let expr = store.substitute(c.expr, &map)?;
            let other = match c.other {
                Some(o) => Some(store.substitute(o, &map)?),
                None => None,
            };
            constraints.push(Condition {
                kind: c.kind,
                expr,
                other,
            });
        }
        sets.push(SolutionSet::Periodic {
            variables: vec![x.clone()],
            values: vec![value],
            integer_parameters: names,
            constraints,
        });
    }
    if sets.is_empty() {
        return Ok(ComplexDecision::Empty);
    }
    Ok(ComplexDecision::Set(if sets.len() == 1 {
        sets.remove(0)
    } else {
        union_set(sets)?
    }))
}

/// Kernel normal form, log domain, denominators, zero form, each recorded.
pub fn rewrite_complex(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
) -> Res<(ProofLogBuilder, RelationProblem)> {
    let mut log = ProofLogBuilder::new(problem);
    let mut state = problem.clone();
    for rule in COMPLEX_PIPELINE {
        let Some(step) = rule.apply(store, &state)? else {
            continue;
        };
        let next = step.outputs[0].clone();
        log.append(step)?;
        state = next;
    }
    Ok((log, state))
}

/// Decide a complex problem in one target with exp/log/power/trig kernels (the dispatcher has checked the shape).
pub fn decide_complex_problem(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    decide(store, problem).or_else(resource_outcome)
}

fn decide(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    let (log, leaf) = rewrite_complex(store, problem)?;
    let set = match decide_complex_leaf(store, &leaf)? {
        ComplexDecision::Refused { refusal, unsupported } => {
            return Ok(if unsupported {
                EquationOutcome::Unsupported(refusal.detail)
            } else {
                EquationOutcome::IncompleteImplementation(format!("{}: {}", refusal.owner, refusal.detail))
            });
        }
        ComplexDecision::Empty => {
            return Ok(EquationOutcome::Empty {
                proof: Box::new(log.build()),
            });
        }
        ComplexDecision::Set(set) => set,
    };
    let proof = log.build();
    Ok(EquationOutcome::Solved {
        set: normalize_set(store, &set, Domain::Complex)?,
        proof: Box::new(proof),
    })
}

/// The rules a complex proof replays.
pub fn complex_rules() -> &'static [&'static dyn TransformRule] {
    &COMPLEX_PIPELINE
}
