// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact reasoning about real angles θ = a + Σ nⱼ·arcⱼ(cⱼ) + q·π through the unit point W = e^{iθ} of the angle part,
//! which is algebraic (port of `representation/angles.ts`).
//!
//! - Zero test: a ≠ 0 makes θ ≠ 0 (Lindemann–Weierstrass); with a = 0, θ = 0 exactly when W = 1 and an enclosure puts
//!   θ within π of 0.
//! - Rational multiples of π: W is a root of unity exactly when its minimal polynomial is a cyclotomic Φₙ.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::igcd;
use crate::core::algebra::rational::{Rational, r_add, r_multiply, rational};
use crate::core::algebraic::cyclotomic::{cyclotomic, euler_phi};
use crate::core::algebraic::root_of::{RootOf, refine_complex};
use crate::core::execution::{Ctx, Res};
use crate::core::representation::enclosure::{Enclosed, enclose, pi_multiple_bounds};
use crate::core::representation::evaluate::{
    Evaluation, EvaluationDomain, ExactValue, add_values, disk_meets_box, escaped, evaluate_exact, unit_value,
};
use crate::core::representation::expression::{Constant, ExprId, ExpressionStore, Func, Node};

fn int(ctx: &mut Ctx, n: impl Into<BigInt>) -> Res<Rational> {
    rational(ctx, n.into(), BigInt::ONE)
}

/// The exact real value of `id`, or None.
pub(crate) fn exact_or_none(store: &mut ExpressionStore, id: ExprId) -> Res<Option<ExactValue>> {
    Ok(match evaluate_exact(store, id, EvaluationDomain::Real)? {
        Evaluation::Exact(v) => Some(v),
        _ => None,
    })
}

/// e^{iθ} exactly, for an angle with an algebraic unit point (memoized per store).
pub fn unit_point(store: &mut ExpressionStore, theta: ExprId) -> Res<Option<ExactValue>> {
    if let Some(known) = store.memo.unit_points.get(&theta) {
        return Ok(known.clone());
    }
    let w = escaped(unit_value(store, theta, &mut |s, id| exact_or_none(s, id)))?;
    store.memo.unit_points.insert(theta, w.clone());
    Ok(w)
}

fn same_coefficients(a: &[BigInt], b: &[BigInt]) -> bool {
    a.len() == b.len() && (a.iter().zip(b).all(|(x, y)| x == y) || a.iter().zip(b).all(|(x, y)| *x == -y))
}

/// t with W = e^{2πi·t}, t ∈ [0, 1), when W is a root of unity; None otherwise.
pub fn root_of_unity_turns(store: &mut ExpressionStore, w: &ExactValue) -> Res<Option<Rational>> {
    let ctx = &mut store.ctx;
    let root = match w {
        ExactValue::Rational(v) => {
            if !v.den.is_one() || (!v.num.is_one() && v.num != BigInt::from(-1)) {
                return Ok(None);
            }
            let up = v.num.is_one();
            return rational(
                ctx,
                BigInt::from(if up { 0 } else { 1 }),
                BigInt::from(if up { 1 } else { 2 }),
            )
            .map(Some);
        }
        ExactValue::Algebraic(RootOf::Complex(r)) => r,
        ExactValue::Algebraic(RootOf::Real(_)) => return Ok(None),
    };
    let c = &root.poly;
    let d = c.len() - 1;
    let unit = |v: &BigInt| v.is_one() || *v == BigInt::from(-1);
    if !unit(&c[d]) || !unit(&c[0]) || !(0..=d).all(|i| c[i] == c[d - i] || c[i] == -&c[d - i]) {
        return Ok(None);
    }
    let big_d = BigInt::from(d as i64);
    let last = &(&(&BigInt::from(2) * &big_d) * &big_d) + &BigInt::from(2);
    let mut n = BigInt::from(3);
    while n <= last {
        ctx.tick(1)?;
        if euler_phi(ctx, &n)? != big_d || !same_coefficients(c, &cyclotomic(ctx, &n)?) {
            n = &n + &BigInt::ONE;
            continue;
        }
        let mut current = root.clone();
        let mut exponents = Vec::new();
        let mut a = BigInt::ONE;
        while a < n {
            if igcd(ctx, &a, &n)?.is_one() {
                exponents.push(a.clone());
            }
            a = &a + &BigInt::ONE;
        }
        let mut bits = 32u64;
        loop {
            let mut hits = Vec::new();
            for a in &exponents {
                let turn = rational(ctx, &BigInt::from(2) * a, n.clone())?;
                let re = pi_multiple_bounds(ctx, false, &turn, bits)?;
                let im = pi_multiple_bounds(ctx, true, &turn, bits)?;
                if disk_meets_box(ctx, &current, &re, &im)? {
                    hits.push(a.clone());
                }
            }
            if hits.len() == 1 {
                return rational(ctx, hits[0].clone(), n).map(Some);
            }
            let width = rational(ctx, BigInt::ONE, BigInt::ONE.shl(bits))?;
            current = refine_complex(ctx, &current, &width)?;
            bits *= 2;
        }
    }
    Ok(None)
}

fn floor_of(r: &Rational) -> BigInt {
    if !r.num.is_negative() {
        &r.num / &r.den
    } else {
        -(&(&(-&r.num) + &r.den) - &BigInt::ONE) / r.den.clone()
    }
}

/// The integer m with θ ∈ (m·2π − π, m·2π + π], from enclosures (θ is never an odd multiple of π here).
fn turns_near(store: &mut ExpressionStore, theta: ExprId) -> Res<BigInt> {
    let two = store.integer(2)?;
    let pi = store.constant("pi")?;
    let tau = store.mul(&[two, pi])?;
    let ratio = store.div(theta, tau)?;
    let mut bits = 32u64;
    loop {
        store.ctx.tick(1)?;
        if let Enclosed::Bounds(e) = enclose(store, ratio, bits)? {
            let ctx = &mut store.ctx;
            let half = rational(ctx, BigInt::ONE, BigInt::from(2))?;
            let lo = r_add(ctx, &e.lo, &half)?;
            let hi = r_add(ctx, &e.hi, &half)?;
            if floor_of(&lo) == floor_of(&hi) {
                return Ok(floor_of(&lo));
            }
        }
        bits *= 2;
    }
}

/// θ as an exact rational multiple of π when its unit point is a root of unity; None otherwise.
pub fn pi_multiple(store: &mut ExpressionStore, theta: ExprId) -> Res<Option<Rational>> {
    let Some(w) = unit_point(store, theta)? else {
        return Ok(None);
    };
    let Some(t) = root_of_unity_turns(store, &w)? else {
        return Ok(None);
    };
    let two = int(&mut store.ctx, 2)?;
    let t2 = r_multiply(&mut store.ctx, &t, &two)?;
    let t2n = store.number(t2)?;
    let pi = store.constant("pi")?;
    let p = store.mul(&[t2n, pi])?;
    let shifted = store.sub(theta, p)?;
    let m = turns_near(store, shifted)?;
    let ctx = &mut store.ctx;
    let mr = int(ctx, m)?;
    let s = r_add(ctx, &t, &mr)?;
    let two = int(ctx, 2)?;
    r_multiply(ctx, &s, &two).map(Some)
}

/// The canonical closed form of an angle: q·π when it is a rational multiple of π, else the angle itself.
pub fn canonical_angle(store: &mut ExpressionStore, theta: ExprId) -> Res<ExprId> {
    match pi_multiple(store, theta)? {
        None => Ok(theta),
        Some(m) => {
            let mn = store.number(m)?;
            let pi = store.constant("pi")?;
            store.mul(&[mn, pi])
        }
    }
}

fn is_pi(store: &ExpressionStore, id: ExprId) -> bool {
    matches!(store.node(id), Node::Constant(Constant::Pi))
}

/// Structurally an angle with an algebraic unit point: π-multiples, integer multiples, sums, arcs of real algebraic
/// numbers.
fn is_angle_form(store: &mut ExpressionStore, id: ExprId) -> Res<bool> {
    let mut stack = vec![id];
    while let Some(top) = stack.pop() {
        store.ctx.tick(1)?;
        let n = store.node(top).clone();
        match &n {
            Node::Constant(Constant::Pi) => continue,
            Node::Add(args) => {
                stack.extend(args.iter().copied());
                continue;
            }
            Node::Mul(args) if args.len() == 2 => {
                let c = store.number_value(args[0]).cloned();
                if c.is_some() && is_pi(store, args[1]) {
                    continue;
                }
                if c.is_some_and(|c| c.den.is_one()) {
                    stack.push(args[1]);
                    continue;
                }
                return Ok(false);
            }
            Node::Apply {
                func: Func::Asin | Func::Acos | Func::Atan,
                arg,
            } => {
                let u = exact_or_none(store, *arg)?;
                if matches!(
                    u,
                    Some(ExactValue::Rational(_)) | Some(ExactValue::Algebraic(RootOf::Real(_)))
                ) {
                    continue;
                }
            }
            _ => {}
        }
        return Ok(false);
    }
    Ok(true)
}

/// Exact zero test of a + θ with a real algebraic and θ an angle form; None when the value is not of that form.
pub fn angle_linear_is_zero(store: &mut ExpressionStore, id: ExprId) -> Res<Option<bool>> {
    if let Some(known) = store.memo.angle_zero.get(&id) {
        return Ok(*known);
    }
    let z = angle_zero(store, id)?;
    store.memo.angle_zero.insert(id, z);
    Ok(z)
}

/// A number-only expression with products distributed over sums, so cancellations become visible to the canonical
/// builder. Function arguments are left as they are.
pub fn expand_constant(store: &mut ExpressionStore, id: ExprId) -> Res<ExprId> {
    let mut done: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    for n in store.postorder(&[id])? {
        store.ctx.tick(1)?;
        let node = store.node(n).clone();
        let out = match &node {
            Node::Add(args) => {
                let xs: Vec<ExprId> = args.iter().map(|c| done[c]).collect();
                store.add(&xs)?
            }
            Node::Mul(args) => {
                let mut terms = vec![store.integer(1)?];
                let xs: Vec<ExprId> = args.iter().map(|c| done[c]).collect();
                for a in xs {
                    let parts = match store.node(a) {
                        Node::Add(p) => p.clone(),
                        _ => vec![a],
                    };
                    store.ctx.allocate((terms.len() * parts.len()) as u64)?;
                    let mut next = Vec::with_capacity(terms.len() * parts.len());
                    for t in &terms {
                        for p in &parts {
                            next.push(store.mul(&[*t, *p])?);
                        }
                    }
                    terms = next;
                }
                store.add(&terms)?
            }
            _ => n,
        };
        done.insert(n, out);
    }
    Ok(done[&id])
}

/// `expand_constant` through every level, repeated until nothing changes (a fixed point). Each pass ticks.
pub fn expand_deep(store: &mut ExpressionStore, id: ExprId) -> Res<ExprId> {
    let mut current = id;
    loop {
        store.ctx.tick(1)?;
        let next = expand_once(store, current)?;
        if next == current {
            return Ok(current);
        }
        current = next;
    }
}

fn expand_once(store: &mut ExpressionStore, id: ExprId) -> Res<ExprId> {
    let mut done: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    for n in store.postorder(&[id])? {
        store.ctx.tick(1)?;
        let node = store.node(n).clone();
        let rebuilt = match &node {
            Node::Add(args) => {
                let xs: Vec<ExprId> = args.iter().map(|c| done[c]).collect();
                store.add(&xs)?
            }
            Node::Mul(args) => {
                let xs: Vec<ExprId> = args.iter().map(|c| done[c]).collect();
                let m = store.mul(&xs)?;
                expand_constant(store, m)?
            }
            Node::Pow { base, exponent } => store.pow(done[base], done[exponent])?,
            Node::Apply { func, arg } => store.apply(*func, done[arg])?,
            _ => n,
        };
        done.insert(n, rebuilt);
    }
    Ok(done[&id])
}

fn is_rational_zero(v: &ExactValue) -> bool {
    matches!(v, ExactValue::Rational(r) if r.num.is_zero())
}

fn angle_zero(store: &mut ExpressionStore, raw: ExprId) -> Res<Option<bool>> {
    let id = expand_constant(store, raw)?;
    if let Some(v) = store.number_value(id) {
        return Ok(Some(v.num.is_zero()));
    }
    let terms = match store.node(id) {
        Node::Add(args) => args.clone(),
        _ => vec![id],
    };
    let zero = int(&mut store.ctx, 0)?;
    let mut algebraic = ExactValue::Rational(zero);
    let mut angle_terms = Vec::new();
    for t in terms {
        if let Some(v) = exact_or_none(store, t)? {
            algebraic = add_values(&mut store.ctx, &algebraic, &v)?;
            continue;
        }
        if !is_angle_form(store, t)? {
            return Ok(None);
        }
        angle_terms.push(t);
    }
    if angle_terms.is_empty() {
        return Ok(Some(is_rational_zero(&algebraic)));
    }
    if !is_rational_zero(&algebraic) {
        return Ok(Some(false));
    }
    let angle = store.add(&angle_terms)?;
    let Some(w) = unit_point(store, angle)? else {
        return Ok(None);
    };
    if !matches!(&w, ExactValue::Rational(r) if r.num.is_one() && r.den.is_one()) {
        return Ok(Some(false));
    }
    Ok(Some(turns_near(store, angle)?.is_zero()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arcs_become_pi_multiples() {
        let mut s = ExpressionStore::new(Ctx::unbounded());
        // asin(√3/2) = π/3.
        let three = s.integer(3).unwrap();
        let r3 = s.sqrt(three).unwrap();
        let two = s.integer(2).unwrap();
        let x = s.div(r3, two).unwrap();
        let a = s.apply(Func::Asin, x).unwrap();
        let m = pi_multiple(&mut s, a).unwrap().unwrap();
        assert_eq!((m.num.to_string(), m.den.to_string()), ("1".into(), "3".into()));
        // asin(√3/2) − π/3 is zero; asin(√3/2) − π/4 is not.
        let pi = s.pi().unwrap();
        let third = s.fraction(1, 3).unwrap();
        let p3 = s.mul(&[third, pi]).unwrap();
        let d = s.sub(a, p3).unwrap();
        assert_eq!(angle_linear_is_zero(&mut s, d).unwrap(), Some(true));
        let quarter = s.fraction(1, 4).unwrap();
        let p4 = s.mul(&[quarter, pi]).unwrap();
        let d = s.sub(a, p4).unwrap();
        assert_eq!(angle_linear_is_zero(&mut s, d).unwrap(), Some(false));
        // π·(a − b)/π expands.
        let e = expand_deep(&mut s, p3).unwrap();
        assert_eq!(e, p3);
    }
}
