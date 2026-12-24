// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A shorter form of a value (EQUATION-TIDY2 part 1, `docs/architecture/equation/tidy2-spec.md` §5). Each step is an
//! identity:
//! - whole square numbers come out of a root, always: √(4r² − 4b²) = 2√(r² − b²), √12 = 2√3; a fraction only where that
//!   is shorter;
//! - over ℂ, √(−n) = i·√n for a number n > 0, always, and never for a letter.
//!
//! The others are kept only where they make the value shorter:
//! - a number multiplied into a sum: 4 − 4(1 − a) = 4a;
//! - a common number of a sum cancelled against the number in front of it: (2√u + 2a)/2 = √u + a;
//! - 0/m = 0, and common letters of a quotient, only where the case shows that the value exists.
//!
//! Letters are never taken out of a root: √(a²u) is |a|√u.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{igcd, imul, iquot};
use crate::core::algebra::rational::{Rational, r_divide, r_multiply, rational};
use crate::core::execution::Res;
use crate::core::parameters::surd::Under;
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::kernel_identity::kernel_normal_form;
use crate::core::representation::relation::Domain;
use crate::core::tidy::length::length;

/// The largest number whose powers are looked for under a root.
const FACTORS: u64 = 1_000;
/// The highest root whose number is taken apart.
const ROOTS: u64 = 8;

/// The value `e` in a shorter form, or `e` itself.
pub fn shorter_value(store: &mut ExpressionStore, e: ExprId, case: &Under) -> Res<ExprId> {
    let mut by: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    for n in store.postorder(&[e])? {
        store.ctx.tick(1)?;
        let plain = rebuilt(store, n, &by)?;
        let next = match store.node(plain).clone() {
            Node::Pow { base, exponent } => root(store, plain, base, exponent, case.domain)?,
            Node::Mul(args) => {
                let next = product(store, plain, &args, case)?;
                if shorter(store, next, plain)? { next } else { plain }
            }
            Node::Add(terms) => {
                let next = opened(store, &terms)?;
                if shorter(store, next, plain)? { next } else { plain }
            }
            _ => plain,
        };
        by.insert(n, next);
    }
    let e = by[&e];
    // Letters common to the two sides of a quotient.
    if divides(store, e)?
        && case.defined(store, e)? == Some(true)
        && let Some(reduced) = kernel_normal_form(store, e, None)?
        && shorter(store, reduced, e)?
    {
        return Ok(reduced);
    }
    Ok(e)
}

fn shorter(store: &mut ExpressionStore, a: ExprId, b: ExprId) -> Res<bool> {
    Ok(a != b && length(store, a)? < length(store, b)?)
}

/// `n` with its parts replaced.
fn rebuilt(store: &mut ExpressionStore, n: ExprId, by: &BTreeMap<ExprId, ExprId>) -> Res<ExprId> {
    let part = |c: &ExprId| by.get(c).copied().unwrap_or(*c);
    match store.node(n).clone() {
        Node::Add(args) => {
            let a: Vec<ExprId> = args.iter().map(part).collect();
            store.add(&a)
        }
        Node::Mul(args) => {
            let a: Vec<ExprId> = args.iter().map(part).collect();
            store.mul(&a)
        }
        Node::Pow { base, exponent } => store.pow(part(&base), part(&exponent)),
        Node::Apply { func, arg } => store.apply(func, part(&arg)),
        _ => Ok(n),
    }
}

/// Whether a letter stands below a fraction line.
fn divides(store: &mut ExpressionStore, e: ExprId) -> Res<bool> {
    for n in store.postorder(&[e])? {
        if let Node::Pow { base, exponent } = store.node(n).clone()
            && store
                .number_value(exponent)
                .is_some_and(|q| q.den.is_one() && q.num.is_negative())
            && !store.free_symbols(&[base])?.is_empty()
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The common number c > 0 of the terms of a sum, and the sum of the terms over c; `None` where c = 1.
pub fn common_number(store: &mut ExpressionStore, terms: &[ExprId]) -> Res<Option<(Rational, ExprId)>> {
    let (mut num, mut den) = (BigInt::ZERO, BigInt::ONE);
    let mut parts = Vec::with_capacity(terms.len());
    for t in terms {
        let (c, rest) = match store.number_value(*t).cloned() {
            Some(c) => (c, store.integer(1)?),
            None => store.split_coefficient(*t)?,
        };
        let ctx = &mut store.ctx;
        num = igcd(ctx, &num, &c.num)?;
        let g = igcd(ctx, &den, &c.den)?;
        let k = iquot(ctx, &c.den, &g)?;
        den = imul(ctx, &den, &k)?;
        parts.push((c, rest));
    }
    if num.is_zero() || num == den {
        return Ok(None);
    }
    let c = rational(&mut store.ctx, num, den)?;
    let mut sum = Vec::with_capacity(parts.len());
    for (k, rest) in parts {
        let k = r_divide(&mut store.ctx, &k, &c)?;
        let k = store.number(k)?;
        sum.push(store.mul(&[k, rest])?);
    }
    Ok(Some((c, store.add(&sum)?)))
}

/// base^exponent with numbers taken out of a root.
fn root(store: &mut ExpressionStore, plain: ExprId, base: ExprId, exponent: ExprId, domain: Domain) -> Res<ExprId> {
    let Some(q) = store.number_value(exponent).cloned() else {
        return Ok(plain);
    };
    if q.den.is_one() || q.den > BigInt::from(ROOTS) {
        return Ok(plain);
    }
    let (number, rest) = match store.node(base).clone() {
        Node::Add(terms) => match common_number(store, &terms)? {
            Some((c, a)) => (c, Some(a)),
            None => return Ok(plain),
        },
        Node::Number(n) if n.num.is_negative() => {
            if domain != Domain::Complex || q.den != BigInt::from(2u64) {
                return Ok(plain);
            }
            let m = store.neg(base)?;
            let inner = store.pow(m, exponent)?;
            let inner = root(store, inner, m, exponent, domain)?;
            let (i, p) = (store.imaginary_unit()?, store.integer(q.num)?);
            let turned = store.pow(i, p)?;
            return store.mul(&[turned, inner]);
        }
        Node::Number(n) if n.num.is_positive() => (n, None),
        _ => return Ok(plain),
    };
    // number = sᵏ·t.
    let k = q.den.to_i64().unwrap_or(2) as u64;
    let (sn, tn) = power_out(store, &number.num, k)?;
    let (sd, td) = power_out(store, &number.den, k)?;
    if sn.is_one() && sd.is_one() {
        return Ok(plain);
    }
    let (s, t) = (rational(&mut store.ctx, sn, sd)?, rational(&mut store.ctx, tn, td)?);
    let (s, p) = (store.number(s)?, store.integer(q.num)?);
    let outside = store.pow(s, p)?;
    let inside = match rest {
        Some(a) => scaled(store, &t, a)?,
        None => store.number(t)?,
    };
    let inside = store.pow(inside, exponent)?;
    let out = store.mul(&[outside, inside])?;
    Ok(if number.den.is_one() || shorter(store, out, plain)? {
        out
    } else {
        plain
    })
}

/// c·a with the number multiplied into the terms of the sum a, so that it stays under its root.
fn scaled(store: &mut ExpressionStore, c: &Rational, a: ExprId) -> Res<ExprId> {
    if c.num.is_one() && c.den.is_one() {
        return Ok(a);
    }
    let c = store.number(c.clone())?;
    let Node::Add(terms) = store.node(a).clone() else {
        return store.mul(&[c, a]);
    };
    let mut sum = Vec::with_capacity(terms.len());
    for t in terms {
        sum.push(store.mul(&[c, t])?);
    }
    store.add(&sum)
}

/// n = sᵏ·t for n > 0, with s from the numbers up to [`FACTORS`].
fn power_out(store: &mut ExpressionStore, n: &BigInt, k: u64) -> Res<(BigInt, BigInt)> {
    let (mut s, mut t) = (BigInt::ONE, n.clone());
    for d in 2..=FACTORS {
        store.ctx.tick(1)?;
        let mut power = BigInt::ONE;
        for _ in 0..k {
            power = &power * &BigInt::from(d);
        }
        if power > t {
            break;
        }
        while (&t % &power).is_zero() {
            t = &t / &power;
            s = &s * &BigInt::from(d);
        }
    }
    Ok((s, t))
}

/// A sum with the numbers in front of its inner sums multiplied into them.
pub fn opened(store: &mut ExpressionStore, terms: &[ExprId]) -> Res<ExprId> {
    let mut out = Vec::with_capacity(terms.len());
    for t in terms {
        let (c, rest) = store.split_coefficient(*t)?;
        out.push(match store.node(rest) {
            Node::Add(_) => scaled(store, &c, rest)?,
            _ => *t,
        });
    }
    store.add(&out)
}

/// A product with the common numbers of its sums multiplied into its own number, and 0·u where u exists.
fn product(store: &mut ExpressionStore, plain: ExprId, args: &[ExprId], case: &Under) -> Res<ExprId> {
    let Some(mut number) = store.number_value(args[0]).cloned() else {
        return Ok(plain);
    };
    if number.num.is_zero() {
        return if case.defined(store, plain)? == Some(true) {
            store.integer(0)
        } else {
            Ok(plain)
        };
    }
    let mut factors = Vec::with_capacity(args.len());
    for a in &args[1..] {
        let inner = match store.node(*a).clone() {
            Node::Add(terms) => common_number(store, &terms)?,
            _ => None,
        };
        match inner {
            Some((c, rest)) => {
                let next = r_multiply(&mut store.ctx, &number, &c)?;
                // −(2k + 1/6) does not become −(12k + 1)/6.
                if next.den > number.den {
                    factors.push(*a);
                } else {
                    number = next;
                    factors.push(rest);
                }
            }
            None => factors.push(*a),
        }
    }
    factors.push(store.number(number)?);
    store.mul(&factors)
}
