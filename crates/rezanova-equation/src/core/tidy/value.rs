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
//! - powers and products of sums multiplied out: (2a + 1)² − 4(a² + a + 1) = −3;
//! - a common number of a sum multiplied into the number in front of it: (2√u + 2a)/2 = √u + a;
//! - a minus in front of a sum goes into it: −(b − a) = a − b, and −1/(b − a) = 1/(a − b);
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
    let e = shorter_parts(store, e, case)?;
    // Letters common to the two sides of a quotient.
    if divides(store, e)?
        && case.defined(store, e)? == Some(true)
        && let Some(reduced) = kernel_normal_form(store, e, None)?
        && shorter(store, reduced, e)?
    {
        return shorter_parts(store, reduced, case);
    }
    Ok(e)
}

/// Every part of `e` in a shorter form, from the inside out.
fn shorter_parts(store: &mut ExpressionStore, e: ExprId, case: &Under) -> Res<ExprId> {
    let mut by: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    for n in store.postorder(&[e])? {
        store.ctx.tick(1)?;
        let plain = rebuilt(store, n, &by)?;
        if let Node::Pow { base, exponent } = store.node(n).clone()
            && let Some(next) = power_of_root(store, n, by[&base], exponent, case)?
        {
            by.insert(n, next);
            continue;
        }
        // The root of a number times a sum: the store writes ∛(a/34) as ∛a·∛(1/34), and this keeps it whole.
        if let Node::Pow { base, exponent } = store.node(n).clone()
            && !matches!(store.node(plain), Node::Pow { .. })
            && matches!(store.node(by[&base]), Node::Mul(_))
        {
            let next = root(store, n, by[&base], exponent, case.domain)?;
            by.insert(n, next);
            continue;
        }
        let next = match store.node(plain).clone() {
            Node::Pow { base, exponent } => root(store, plain, base, exponent, case.domain)?,
            Node::Mul(args) => product(store, plain, &args, case)?,
            Node::Add(terms) => {
                let next = opened(store, &terms)?;
                let next = if shorter(store, next, plain)? { next } else { plain };
                multiplied_out(store, next)?
            }
            _ => plain,
        };
        by.insert(n, next);
    }
    Ok(by[&e])
}

/// The sum `e` with its powers and products of sums multiplied out, where it is a polynomial and gets shorter.
fn multiplied_out(store: &mut ExpressionStore, e: ExprId) -> Res<ExprId> {
    let mut sums = 0;
    for n in store.postorder(&[e])? {
        match store.node(n).clone() {
            Node::Add(_) => sums += 1,
            Node::Symbol(_) | Node::Number(_) | Node::Mul(_) => {}
            Node::Pow { exponent, .. }
                if store
                    .number_value(exponent)
                    .is_some_and(|q| q.den.is_one() && !q.num.is_negative()) => {}
            _ => return Ok(e),
        }
    }
    if sums < 2 {
        return Ok(e);
    }
    Ok(match kernel_normal_form(store, e, None)? {
        Some(flat) if shorter(store, flat, e)? => flat,
        _ => e,
    })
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

/// A whole power of roots taken where the roots are defined: (√u)² is u and (2√u)² is 4u. `base` is the tidied base
/// of `original`, a number, a root or a product of them; `None` when no root's power becomes whole.
fn power_of_root(
    store: &mut ExpressionStore,
    original: ExprId,
    base: ExprId,
    exponent: ExprId,
    case: &Under,
) -> Res<Option<ExprId>> {
    let Some(m) = store.number_value(exponent).cloned() else {
        return Ok(None);
    };
    if !m.den.is_one() {
        return Ok(None);
    }
    let factors = match store.node(base).clone() {
        Node::Mul(args) => args,
        _ => vec![base],
    };
    let mut out = Vec::with_capacity(factors.len());
    let mut whole = false;
    for f in factors {
        let (u, q) = match store.node(f).clone() {
            Node::Pow {
                base: u,
                exponent: inner,
            } => match store.number_value(inner).cloned() {
                Some(q) if !q.den.is_one() => (u, q),
                _ => (f, Rational::integer(BigInt::ONE)),
            },
            Node::Number(_) => (f, Rational::integer(BigInt::ONE)),
            _ => return Ok(None),
        };
        let k = r_multiply(&mut store.ctx, &q, &m)?;
        whole = whole || !q.den.is_one() && k.den.is_one();
        let k = store.number(k)?;
        out.push(store.pow(u, k)?);
    }
    if !whole || case.defined(store, original)? != Some(true) {
        return Ok(None);
    }
    Ok(Some(store.mul(&out)?))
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
        // −24(y² − 4) = 4·(24 − 6y²): a minus stays under the root.
        Node::Mul(args) => match store.number_value(args[0]).cloned() {
            Some(mut n) => {
                let mut rest = store.mul(&args[1..])?;
                if n.num.is_negative() {
                    n.num = -&n.num;
                    let minus = store.integer(-1)?;
                    rest = opened_by(store, minus, rest)?;
                }
                (n, Some(rest))
            }
            None => return Ok(plain),
        },
        _ => return Ok(plain),
    };
    // number = sᵏ·t.
    let k = q.den.to_i64().unwrap_or(2) as u64;
    let (sn, tn) = power_out(store, &number.num, k)?;
    let (sd, td) = power_out(store, &number.den, k)?;
    // (25 + z²)/34 stays one fraction under its root.
    let as_it_is = !number.den.is_one() || matches!(store.node(plain), Node::Pow { base: b, .. } if *b == base);
    if sn.is_one() && sd.is_one() && as_it_is {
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
    opened_by(store, c, a)
}

/// c·a with c multiplied into the terms of a where a is a sum.
fn opened_by(store: &mut ExpressionStore, c: ExprId, a: ExprId) -> Res<ExprId> {
    let Node::Add(terms) = store.node(a).clone() else {
        return store.mul(&[c, a]);
    };
    let mut sum = Vec::with_capacity(terms.len());
    for t in terms {
        sum.push(store.mul(&[c, t])?);
    }
    store.add(&sum)
}

/// The factor −f with the minus inside a sum: for a sum, and for an odd whole power of one, such as 1/(f − u).
fn minus_of(store: &mut ExpressionStore, f: ExprId) -> Res<Option<ExprId>> {
    let minus = store.integer(-1)?;
    let (sum, exponent) = match store.node(f).clone() {
        Node::Add(_) => return opened_by(store, minus, f).map(Some),
        Node::Pow { base, exponent } => (base, exponent),
        _ => return Ok(None),
    };
    let odd = store
        .number_value(exponent)
        .is_some_and(|q| q.den.is_one() && !q.num.is_even());
    if !odd || !matches!(store.node(sum), Node::Add(_)) {
        return Ok(None);
    }
    let turned = opened_by(store, minus, sum)?;
    store.pow(turned, exponent).map(Some)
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

/// The shortest form of a product: with the common numbers of its sums multiplied into its own number or not, and a
/// minus in front moved into one of its sums or not: (2√u + 2a)/2 = √u + a, −(b − a) = a − b. 0·u is 0 where u exists.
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
    let negative = number.num.is_negative();
    let mut factors = Vec::with_capacity(args.len());
    for a in &args[1..] {
        let inner = match store.node(*a).clone() {
            Node::Add(terms) => common_number(store, &terms)?,
            _ => None,
        };
        let mut factor = *a;
        if let Some((c, rest)) = inner {
            let next = r_multiply(&mut store.ctx, &number, &c)?;
            // 2πk + π/6 does not become (12πk + π)/6.
            if next.den <= number.den {
                (number, factor) = (next, rest);
            }
        }
        factors.push(factor);
    }
    factors.push(store.number(number)?);
    let roots = args.iter().any(|a| match store.node(*a) {
        Node::Pow { exponent, .. } => store.number_value(*exponent).is_none_or(|q| !q.den.is_one()),
        _ => false,
    });
    let mut best = plain;
    for list in [args, &factors] {
        let whole = store.mul(list)?;
        if shorter(store, whole, best)? {
            best = whole;
        }
        for i in 0..list.len() {
            if !negative {
                continue;
            }
            // Beside a root the minus stays in front of a quotient: ±√c/(a − b) is read as a pair.
            let pair = roots && !matches!(store.node(list[i]), Node::Add(_));
            let Some(other) = minus_of(store, list[i])?.filter(|_| !pair) else {
                continue;
            };
            let mut turned = list.to_vec();
            turned[i] = other;
            let whole = store.mul(&turned)?;
            let whole = store.neg(whole)?;
            if shorter(store, whole, best)? {
                best = whole;
            }
        }
    }
    Ok(best)
}
