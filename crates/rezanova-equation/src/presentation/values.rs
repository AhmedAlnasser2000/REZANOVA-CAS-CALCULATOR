// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Display values for Equation answers (port of `presentation/values.ts`, EQUATION-PRESENTATION1 part A).
//!
//! - Proven rewrites: a constant subexpression is replaced by a nicer form (k-th root extraction with a rationalized
//!   denominator, odd inverse functions of negative arguments) only when the core proves the two equal; anything
//!   undecided, refused or stopped keeps the original.
//! - Certified decimals: correctly rounded to the requested number of places from exact data or enclosures refined
//!   until both ends round alike; a stop gives no decimal, never a wrong digit.
//! - Order: real values ascending, then non-real values by real part, then |imaginary part|, positive first.
//!
//! Typed resource stops are absorbed here (they mean "fall back"); every other error propagates. Ordering absorbs
//! every algebra error, as TypeScript's `catch` does, except the Rust-only "not ported yet".

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{ipow, iroot};
use crate::core::algebra::rational::{Rational, r_add, r_compare, r_subtract, rational};
use crate::core::algebraic::root_of::{RootOf, real_decimal};
use crate::core::decision::algebraic_coefficients::disk_of;
use crate::core::execution::{Code, EqError, Res};
use crate::core::js_sort::js_sort_by;
use crate::core::periodic::rectangular::{ZeroTest, complex_is_zero};
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::evaluate::{
    Evaluation, EvaluationDomain, ExactValue, conjugate, evaluate_exact, imaginary_part, real_part,
};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::real_order::real_sign;
use crate::core::representation::solution_set::{PointValue, compare_certified_points, compare_values};

fn stopped(e: &EqError) -> bool {
    matches!(e.code, Code::Resource(_))
}

/// `attempt`: a typed resource stop gives the fallback; every other error propagates.
fn attempt<T>(r: Res<T>, fallback: T) -> Res<T> {
    match r {
        Err(e) if stopped(&e) => Ok(fallback),
        other => other,
    }
}

fn big(n: i64) -> BigInt {
    BigInt::from(n)
}

// ---- proven rewrites ----

/// n = s^k·m with m free of k-th powers, by trial division to n^(1/(k+1)) and a final perfect-power test.
pub fn extract_power(store: &mut ExpressionStore, n: &BigInt, k: u64) -> Res<(BigInt, BigInt)> {
    let (mut s, mut m, mut r) = (big(1), big(1), n.clone());
    let mut d = big(2);
    while ipow(&mut store.ctx, &d, k + 1)? <= r {
        store.ctx.tick(1)?;
        let mut e = 0u64;
        while (&r % &d).is_zero() {
            r = &r / &d;
            e += 1;
        }
        if e > 0 {
            s = s * ipow(&mut store.ctx, &d, e / k)?;
            m = m * ipow(&mut store.ctx, &d, e % k)?;
        }
        d = if d == big(2) { d + big(1) } else { d + big(2) };
    }
    // Every remaining prime exceeds r^(1/(k+1)), so r has at most k of them: a k-th power part means r = t^k.
    let t = iroot(&mut store.ctx, &r, k)?;
    if r > big(1) && ipow(&mut store.ctx, &t, k)? == r {
        s = s * t;
    } else {
        m = m * r;
    }
    Ok((s, m))
}

/// q^(±1/k) for a positive rational q as (s/b)·m^(1/k), or `None` when nothing changes.
fn root_rewrite(store: &mut ExpressionStore, q: &Rational, p: &BigInt, k: u64) -> Res<Option<ExprId>> {
    // q^(1/k) = (a·b^(k−1))^(1/k) / b;  q^(−1/k) = (b·a^(k−1))^(1/k) / a.
    let (a, b) = if p.is_positive() {
        (q.num.clone(), q.den.clone())
    } else {
        (q.den.clone(), q.num.clone())
    };
    let bk = ipow(&mut store.ctx, &b, k - 1)?;
    let (s, m) = extract_power(store, &(a * bk), k)?;
    if s.is_one() && b.is_one() {
        return Ok(None);
    }
    let radical = if m.is_one() {
        store.integer(1)?
    } else {
        let base = store.integer(m)?;
        let e = store.fraction(1, k as i64)?;
        store.pow(base, e)?
    };
    let c = rational(&mut store.ctx, s, b)?;
    let c = store.number(c)?;
    Ok(Some(store.mul(&[c, radical])?))
}

fn odd(f: Func) -> bool {
    matches!(f, Func::Asin | Func::Atan | Func::Sin | Func::Tan)
}

/// Whether a = b is proven by the core (structurally, exactly, or by a certified zero test).
pub fn proven_equal(store: &mut ExpressionStore, a: ExprId, b: ExprId, domain: EvaluationDomain) -> Res<bool> {
    let run = |store: &mut ExpressionStore| -> Res<bool> {
        let d = store.sub(a, b)?;
        if let Node::Number(v) = store.node(d) {
            return Ok(v.num.is_zero());
        }
        match evaluate_exact(store, d, domain)? {
            Evaluation::Exact(ExactValue::Rational(q)) => return Ok(q.num.is_zero()),
            Evaluation::Exact(_) => return Ok(false),
            Evaluation::NotExact(..) => {}
            Evaluation::Undefined(_) => return Ok(false),
        }
        if domain == EvaluationDomain::Real {
            return Ok(real_sign(store, d)? == 0);
        }
        Ok(complex_is_zero(store, d)? == ZeroTest::Zero)
    };
    let r = run(store);
    attempt(r, false)
}

/// The display form of `id`: constant subexpressions rewritten where proven equal. `binders` maps binder symbols to
/// their algebraic values, so constants may mention them.
pub fn display_form(
    store: &mut ExpressionStore,
    id: ExprId,
    binders: &BTreeMap<String, ExprId>,
    domain: EvaluationDomain,
) -> Res<ExprId> {
    let mut out: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    for n in store.postorder(&[id])? {
        let m = |out: &BTreeMap<ExprId, ExprId>, c: ExprId| out.get(&c).copied().unwrap_or(c);
        let mut rebuilt = match store.node(n).clone() {
            Node::Add(args) => {
                let a: Vec<ExprId> = args.iter().map(|c| m(&out, *c)).collect();
                store.add(&a)?
            }
            Node::Mul(args) => {
                let a: Vec<ExprId> = args.iter().map(|c| m(&out, *c)).collect();
                store.mul(&a)?
            }
            Node::Pow { base, exponent } => store.pow(m(&out, base), m(&out, exponent))?,
            Node::Apply { func, arg } => store.apply(func, m(&out, arg))?,
            _ => n,
        };
        let mut candidate = None;
        match store.node(rebuilt).clone() {
            Node::Pow { base, exponent } => {
                if let (Node::Number(bv), Node::Number(ev)) = (store.node(base).clone(), store.node(exponent).clone())
                    && bv.num.is_positive()
                    && (ev.num.is_one() || ev.num == big(-1))
                    && ev.den > big(1)
                    && ev.den <= big(64)
                {
                    let k = ev.den.to_i64().unwrap_or(0) as u64;
                    let r = root_rewrite(store, &bv, &ev.num, k);
                    candidate = attempt(r, None)?;
                }
            }
            Node::Apply { func, arg } if odd(func) => {
                let lead = match store.node(arg).clone() {
                    Node::Number(v) => Some(v),
                    Node::Mul(args) => match store.node(args[0]) {
                        Node::Number(v) => Some(v.clone()),
                        _ => None,
                    },
                    _ => None,
                };
                if lead.is_some_and(|l| l.num.is_negative()) {
                    let na = store.neg(arg)?;
                    let inner = store.apply(func, na)?;
                    candidate = Some(store.neg(inner)?);
                }
            }
            _ => {}
        }
        if let Some(c) = candidate
            && c != rebuilt
            && store.free_symbols(&[rebuilt])?.iter().all(|s| binders.contains_key(s))
        {
            let vc = if binders.is_empty() {
                c
            } else {
                store.substitute(c, binders)?
            };
            let vr = if binders.is_empty() {
                rebuilt
            } else {
                store.substitute(rebuilt, binders)?
            };
            if proven_equal(store, vc, vr, domain)? {
                rebuilt = c;
            }
        }
        out.insert(n, rebuilt);
    }
    Ok(out.get(&id).copied().unwrap_or(id))
}

// ---- certified decimals ----

/// A certified decimal. A non-real value carries the sign and magnitude of its imaginary part and whether its real
/// part is exactly zero, as facts from the exact value (layout never inspects the digit strings).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decimal {
    /// The real part's digits.
    pub re: String,
    /// The imaginary part: negative, and its magnitude's digits.
    pub im: Option<(bool, String)>,
    /// Whether the real part is exactly zero (non-real values only).
    pub re_zero: Option<bool>,
}

/// x rounded to `digits` places as text, ties away from zero (irrational values never tie).
pub fn rational_decimal(q: &Rational, digits: usize) -> String {
    let scale = BigInt::from(10i64).pow(digits as u64);
    let negative = q.num.is_negative();
    let n = q.num.abs();
    let v = (big(2) * n * scale + &q.den) / (big(2) * &q.den);
    let abs = format!("{:0>width$}", v.to_string(), width = digits + 1);
    let text = if digits == 0 {
        abs
    } else {
        format!("{}.{}", &abs[..abs.len() - digits], &abs[abs.len() - digits..])
    };
    if negative && !v.is_zero() {
        format!("-{text}")
    } else {
        text
    }
}

/// One certified box around a non-real algebraic number: its real and imaginary ranges.
#[derive(Clone, Debug)]
struct BoxPair {
    re: (Rational, Rational),
    im: (Rational, Rational),
}

/// The boxes from a value's own isolating disk refined to 2^-bits, bits = 32, 64, … up to 4·digits + 256 (a lazy
/// generator in TypeScript: each box is built when asked for).
struct Boxes {
    v: ExactValue,
    bits: u64,
    last: u64,
}

impl Boxes {
    fn new(v: &ExactValue, digits: usize) -> Boxes {
        Boxes {
            v: v.clone(),
            bits: 32,
            last: 4 * digits as u64 + 256,
        }
    }

    fn next(&mut self, store: &mut ExpressionStore) -> Res<Option<BoxPair>> {
        if self.bits > self.last {
            return Ok(None);
        }
        let ctx = &mut store.ctx;
        ctx.tick(1)?;
        let width = rational(ctx, BigInt::ONE, BigInt::from(2i64).pow(self.bits))?;
        let d = disk_of(ctx, &self.v, &width)?;
        let re = (r_subtract(ctx, &d.re, &d.r)?, r_add(ctx, &d.re, &d.r)?);
        let im = (r_subtract(ctx, &d.im, &d.r)?, r_add(ctx, &d.im, &d.r)?);
        self.bits *= 2;
        Ok(Some(BoxPair { re, im }))
    }
}

fn sign_of(store: &mut ExpressionStore, (lo, hi): &(Rational, Rational)) -> Res<i8> {
    let ctx = &mut store.ctx;
    let zero = rational(ctx, BigInt::ZERO, BigInt::ONE)?;
    Ok(if r_compare(ctx, lo, &zero)? == Ordering::Greater {
        1
    } else if r_compare(ctx, hi, &zero)? == Ordering::Less {
        -1
    } else {
        0
    })
}

fn negate_q(store: &mut ExpressionStore, q: &Rational) -> Res<Rational> {
    rational(&mut store.ctx, -q.num.clone(), q.den.clone())
}

/// The decimal of a non-real value from its disk, or `None` when the disk cannot decide (a rounding tie, Re = 0).
fn disk_decimal(store: &mut ExpressionStore, v: &ExactValue, digits: usize) -> Res<Option<Decimal>> {
    let mut boxes = Boxes::new(v, digits);
    while let Some(b) = boxes.next(store)? {
        let re_sign = sign_of(store, &b.re)?;
        let im_sign = sign_of(store, &b.im)?;
        if re_sign == 0 || im_sign == 0 {
            continue;
        }
        let negative = im_sign < 0;
        let (lo, hi) = &b.re;
        let (ilo, ihi) = if negative {
            let a = negate_q(store, &b.im.1)?;
            let c = negate_q(store, &b.im.0)?;
            (a, c)
        } else {
            b.im.clone()
        };
        let re = rational_decimal(lo, digits);
        let magnitude = rational_decimal(&ilo, digits);
        if re == rational_decimal(hi, digits) && magnitude == rational_decimal(&ihi, digits) {
            return Ok(Some(Decimal {
                re,
                im: Some((negative, magnitude)),
                re_zero: Some(false),
            }));
        }
    }
    Ok(None)
}

fn zero_value(store: &mut ExpressionStore) -> Res<ExactValue> {
    Ok(ExactValue::Rational(rational(
        &mut store.ctx,
        BigInt::ZERO,
        BigInt::ONE,
    )?))
}

fn compare_exact(store: &mut ExpressionStore, a: &ExactValue, b: &ExactValue) -> Res<Ordering> {
    compare_values(store, &PointValue::from(a.clone()), &PointValue::from(b.clone()))
}

fn exact_decimal(store: &mut ExpressionStore, v: &ExactValue, digits: usize) -> Res<Decimal> {
    let root = match v {
        ExactValue::Rational(q) => {
            return Ok(Decimal {
                re: rational_decimal(q, digits),
                im: None,
                re_zero: None,
            });
        }
        ExactValue::Algebraic(root) => root,
    };
    let canonical = store.roots.canonical(&mut store.ctx, root)?.root;
    if let RootOf::Real(r) = &canonical {
        return Ok(Decimal {
            re: real_decimal(&mut store.ctx, r, digits)?,
            im: None,
            re_zero: None,
        });
    }
    if let Some(fast) = disk_decimal(store, v, digits)? {
        return Ok(fast);
    }
    // Undecided from the disk: real and imaginary parts as exact real values; decimals, sign and zero-ness from them.
    let re = real_part(&mut store.ctx, v)?;
    let im = imaginary_part(&mut store.ctx, v)?;
    let zero = zero_value(store)?;
    let negative = compare_exact(store, &im, &zero)? == Ordering::Less;
    let re_digits = exact_decimal(store, &re, digits)?.re;
    let magnitude = if negative { negated(store, &im)? } else { im };
    let magnitude = exact_decimal(store, &magnitude, digits)?.re;
    let re_zero = compare_exact(store, &re, &zero)? == Ordering::Equal;
    Ok(Decimal {
        re: re_digits,
        im: Some((negative, magnitude)),
        re_zero: Some(re_zero),
    })
}

/// The certified decimal of a value, or `None` (not a number, not real-enclosable, or stopped).
pub fn decimal_of(
    store: &mut ExpressionStore,
    v: &PointValue,
    digits: usize,
    domain: EvaluationDomain,
) -> Res<Option<Decimal>> {
    let run = |store: &mut ExpressionStore| -> Res<Option<Decimal>> {
        let id = match v {
            PointValue::Rational(q) => {
                return Ok(Some(Decimal {
                    re: rational_decimal(q, digits),
                    im: None,
                    re_zero: None,
                }));
            }
            PointValue::Algebraic { root, .. } => {
                return Ok(Some(exact_decimal(
                    store,
                    &ExactValue::Algebraic((**root).clone()),
                    digits,
                )?));
            }
            PointValue::Root(_) => return Ok(None),
            PointValue::Expression(id) => *id,
        };
        if !store.free_symbols(&[id])?.is_empty() {
            return Ok(None);
        }
        match evaluate_exact(store, id, domain)? {
            Evaluation::Exact(e) => return Ok(Some(exact_decimal(store, &e, digits)?)),
            Evaluation::Undefined(_) => return Ok(None),
            Evaluation::NotExact(..) => {}
        }
        if matches!(
            evaluate_exact(store, id, EvaluationDomain::Real)?,
            Evaluation::Undefined(_)
        ) {
            return Ok(None);
        }
        if domain == EvaluationDomain::Complex
            && !matches!(
                evaluate_exact(store, id, EvaluationDomain::Real)?,
                Evaluation::NotExact(..)
            )
        {
            return Ok(None);
        }
        let mut bits = 64u64;
        loop {
            store.ctx.tick(1)?;
            match enclose(store, id, bits)? {
                Enclosed::Undefined(_) => return Ok(None),
                Enclosed::Bounds(b) => {
                    let lo = rational_decimal(&b.lo, digits);
                    if lo == rational_decimal(&b.hi, digits) {
                        return Ok(Some(Decimal {
                            re: lo,
                            im: None,
                            re_zero: None,
                        }));
                    }
                }
                _ => {}
            }
            bits *= 2;
        }
    };
    let r = run(store);
    attempt(r, None)
}

// ---- order ----

#[derive(Clone, Debug)]
enum Key {
    Real(PointValue),
    NonReal(ExactValue),
}

fn key_of(store: &mut ExpressionStore, v: &PointValue, domain: EvaluationDomain) -> Res<Option<Key>> {
    let run = |store: &mut ExpressionStore| -> Res<Option<Key>> {
        // A parametric indexed root without bounds is already in index order; it keeps its canonical place.
        let exact = match v {
            PointValue::Root(r) => return Ok(r.lo.as_ref().map(|_| Key::Real(v.clone()))),
            PointValue::Rational(_) => return Ok(Some(Key::Real(v.clone()))),
            PointValue::Algebraic { root, .. } => Some(ExactValue::Algebraic((**root).clone())),
            PointValue::Expression(id) => {
                if !store.free_symbols(&[*id])?.is_empty() {
                    None
                } else {
                    match evaluate_exact(store, *id, domain)? {
                        Evaluation::Exact(e) => Some(e),
                        _ => None,
                    }
                }
            }
        };
        let Some(exact) = exact else {
            return Ok(match v {
                PointValue::Expression(id)
                    if domain == EvaluationDomain::Real && store.free_symbols(&[*id])?.is_empty() =>
                {
                    Some(Key::Real(v.clone()))
                }
                _ => None,
            });
        };
        Ok(match &exact {
            ExactValue::Rational(_) | ExactValue::Algebraic(RootOf::Real(_)) => Some(Key::Real(v.clone())),
            ExactValue::Algebraic(_) => Some(Key::NonReal(exact)),
        })
    };
    let r = run(store);
    attempt(r, None)
}

fn negated(store: &mut ExpressionStore, v: &ExactValue) -> Res<ExactValue> {
    match v {
        ExactValue::Rational(q) => Ok(ExactValue::Rational(negate_q(store, q)?)),
        ExactValue::Algebraic(root) => {
            let a = store.algebraic(root)?;
            let n = store.neg(a)?;
            Ok(match evaluate_exact(store, n, EvaluationDomain::Complex)? {
                Evaluation::Exact(e) => e,
                _ => v.clone(),
            })
        }
    }
}

fn separated(
    store: &mut ExpressionStore,
    (alo, ahi): &(Rational, Rational),
    (blo, bhi): &(Rational, Rational),
) -> Res<Ordering> {
    let ctx = &mut store.ctx;
    Ok(if r_compare(ctx, ahi, blo)? == Ordering::Less {
        Ordering::Less
    } else if r_compare(ctx, bhi, alo)? == Ordering::Less {
        Ordering::Greater
    } else {
        Ordering::Equal
    })
}

fn exact_compare(store: &mut ExpressionStore, a: &ExactValue, b: &ExactValue) -> Res<Ordering> {
    let zero = zero_value(store)?;
    let xr = real_part(&mut store.ctx, a)?;
    let xi = imaginary_part(&mut store.ctx, a)?;
    let yr = real_part(&mut store.ctx, b)?;
    let yi = imaginary_part(&mut store.ctx, b)?;
    let c = compare_exact(store, &xr, &yr)?;
    if c != Ordering::Equal {
        return Ok(c);
    }
    let magnitude = |store: &mut ExpressionStore, v: &ExactValue| -> Res<ExactValue> {
        if compare_exact(store, v, &zero)? == Ordering::Less {
            negated(store, v)
        } else {
            Ok(v.clone())
        }
    };
    let mx = magnitude(store, &xi)?;
    let my = magnitude(store, &yi)?;
    let c = compare_exact(store, &mx, &my)?;
    if c != Ordering::Equal {
        return Ok(c);
    }
    let nx = compare_exact(store, &xi, &zero)? == Ordering::Less;
    let ny = compare_exact(store, &yi, &zero)? == Ordering::Less;
    Ok((nx as i8).cmp(&(ny as i8)))
}

/// Non-real values by real part, then |imaginary part|, positive imaginary part first. Equal values and conjugate
/// pairs are recognised exactly by root identity; otherwise disks decide, and only an undecided pair takes the exact
/// parts.
fn compare_non_real(store: &mut ExpressionStore, a: &ExactValue, b: &ExactValue) -> Res<Ordering> {
    let digits = 16;
    if compare_exact(store, a, b)? == Ordering::Equal {
        return Ok(Ordering::Equal);
    }
    let conj = conjugate(&mut store.ctx, a)?;
    if compare_exact(store, &conj, b)? == Ordering::Equal {
        let mut boxes = Boxes::new(a, digits);
        let mut im_sign = 0;
        while let Some(x) = boxes.next(store)? {
            let s = sign_of(store, &x.im)?;
            if s != 0 {
                im_sign = s;
                break;
            }
        }
        return Ok(if im_sign > 0 { Ordering::Less } else { Ordering::Greater });
    }
    let mut left = Boxes::new(a, digits);
    let mut right = Boxes::new(b, digits);
    loop {
        let x = left.next(store)?;
        let y = right.next(store)?;
        let (Some(x), Some(y)) = (x, y) else {
            break;
        };
        let re = separated(store, &x.re, &y.re)?;
        if re != Ordering::Equal {
            return Ok(re);
        }
    }
    exact_compare(store, a, b)
}

fn compare_keys(store: &mut ExpressionStore, a: &Key, b: &Key) -> Res<Ordering> {
    match (a, b) {
        (Key::Real(_), Key::NonReal(_)) => Ok(Ordering::Less),
        (Key::NonReal(_), Key::Real(_)) => Ok(Ordering::Greater),
        (Key::Real(x), Key::Real(y)) => compare_values(store, x, y),
        // Real part, then |imaginary part|, then the positive imaginary part first (conjugates sit together).
        (Key::NonReal(x), Key::NonReal(y)) => compare_non_real(store, x, y),
    }
}

struct Keyed {
    point: Vec<PointValue>,
    index: usize,
    keys: Vec<Option<Key>>,
}

/// Points in display order (lexicographic over coordinates), as indices into `points`. Values the core cannot place
/// keep their canonical order after the ordered ones; an undecided comparison keeps both in canonical order.
pub fn order_points(
    store: &mut ExpressionStore,
    points: &[Vec<PointValue>],
    domain: EvaluationDomain,
) -> Res<Vec<usize>> {
    let mut keyed = Vec::with_capacity(points.len());
    for (index, p) in points.iter().enumerate() {
        let mut keys = Vec::with_capacity(p.len());
        for v in p {
            keys.push(key_of(store, v, domain)?);
        }
        keyed.push(Keyed {
            point: p.clone(),
            index,
            keys,
        });
    }
    let (mut placed, rest): (Vec<Keyed>, Vec<Keyed>) =
        keyed.into_iter().partition(|k| k.keys.iter().all(Option::is_some));
    js_sort_by(&mut placed, |a, b| {
        let decided = (|| -> Res<Option<Ordering>> {
            // Certified system solutions can share a coordinate, which refinement never orders: their boxes do.
            if let Some(c) = compare_certified_points(store, &a.point, &b.point)? {
                return Ok(Some(c));
            }
            for (x, y) in a.keys.iter().zip(&b.keys) {
                let (Some(x), Some(y)) = (x, y) else { continue };
                let c = compare_keys(store, x, y)?;
                if c != Ordering::Equal {
                    return Ok(Some(c));
                }
            }
            Ok(None)
        })();
        match decided {
            Ok(Some(c)) => Ok(c),
            // Ordering is display only: a stop or an undecidable comparison keeps the canonical order.
            Ok(None) => Ok(a.index.cmp(&b.index)),
            Err(_) => Ok(a.index.cmp(&b.index)),
        }
    })?;
    Ok(placed.into_iter().chain(rest).map(|k| k.index).collect())
}
