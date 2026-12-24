// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! An equation over ℂ in one unknown, unfolded and compared with an answer (EQUATION-TIDY2 part 3,
//! `docs/architecture/equation/tidy2-spec.md` §5). The table is its own:
//! - eᵘ = c for c ≠ 0 is u = L + 2πik, for any one L with e^L = c;
//! - sin u = c is u = v + 2πk or π − v + 2πk, and cos u = c is u = ±v + 2πk, for any one such v;
//! - tan u = c for c ≠ ±i is u = L/(2i) + πk with e^L = (1 + ic)/(1 − ic);
//! - ln u = c for −π < Im c ≤ π is u = eᶜ, and no u for another c.
//!
//! What is left is P(x) = 0 for a polynomial P that holds k. No branch of a root is chosen there: the answer must give
//! P as the product of all x − root.

use std::collections::BTreeMap;

use crate::core::execution::Res;
use crate::core::periodic::rectangular::{ZeroTest, complex_bounds, complex_is_zero, principal_log, rect};
use crate::core::representation::enclosure::Bounds;
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::kernel_identity::{kernel_identity_holds, kernel_normal_form};
use crate::core::representation::real_order::real_sign;
use crate::core::representation::relation::{Condition, ConditionKind, Domain};
use crate::core::unfold::conditions::{Whole, required};
use crate::core::unfold::families::{Family, K, Link, Met, at_k, order, to_float};
use crate::core::unfold::shape::{Poly, atoms, holds, ratio, times};

/// The most branches one problem may have.
const BRANCHES: usize = 64;
/// k is tried from −WINDOW to WINDOW.
const WINDOW: i64 = 6;
/// Bits for the digits that suggest a match.
const BITS: u64 = 128;
/// The most products that are tried for one polynomial.
const PRODUCTS: usize = 200;

/// e = 0, still to be unfolded.
#[derive(Clone)]
struct Goal {
    e: ExprId,
    /// What must not be zero for the problem to have a value.
    apart: Vec<ExprId>,
    /// Whether e holds the whole number [`K`].
    whole: bool,
}

/// P(x) = 0, where nothing in `apart` is zero.
pub struct Branch {
    /// The coefficients of P, from the constant one; they may hold [`K`].
    pub poly: Poly,
    /// What must not be zero, in x and [`K`].
    pub apart: Vec<ExprId>,
    /// Which k; `None` where there is no k.
    pub whole: Option<Whole>,
}

/// Every solution of e = 0 in `x` over ℂ, where `needs` are the conditions under which the problem has a value. `None`
/// where a step is not in the table.
pub fn unfold(store: &mut ExpressionStore, e: ExprId, needs: &[Condition], x: &str) -> Res<Option<Vec<Branch>>> {
    if store.free_symbols(&[e])?.iter().any(|n| n != x) || needs.iter().any(|c| c.kind != ConditionKind::Nonzero) {
        return Ok(None);
    }
    if ratio(store, e, x)?.is_some() {
        // A polynomial has a proof of its own, and its roots may be long.
        return Ok(None);
    }
    let apart = needs.iter().map(|c| c.expr).collect();
    let mut open = vec![Goal { e, apart, whole: false }];
    let mut out = Vec::new();
    while let Some(goal) = open.pop() {
        store.ctx.tick(1)?;
        if open.len() + out.len() > BRANCHES {
            return Ok(None);
        }
        if !holds(store, goal.e, x)? {
            // A number that is zero would give every x, which is not compared here.
            if goal.whole || complex_is_zero(store, goal.e)? != ZeroTest::Nonzero {
                return Ok(None);
            }
            continue;
        }
        if let Node::Mul(factors) = store.node(goal.e).clone() {
            // A product is zero when a factor is. Its divisors are in `apart`.
            for f in factors {
                let e = match store.node(f).clone() {
                    Node::Number(q) if q.num.is_zero() => return Ok(None),
                    Node::Number(_) => continue,
                    Node::Pow { base, exponent } => match store.number_value(exponent) {
                        Some(q) if q.num.is_negative() => continue,
                        Some(_) => base,
                        None => return Ok(None),
                    },
                    _ => f,
                };
                open.push(Goal { e, ..goal.clone() });
            }
            continue;
        }
        if let Some(r) = ratio(store, goal.e, x)? {
            out.push(Branch {
                poly: r.num,
                apart: goal.apart,
                whole: goal.whole.then(Whole::default),
            });
            continue;
        }
        let list: Vec<ExprId> = atoms(store, goal.e, x)?.into_iter().collect();
        let [atom] = list.as_slice() else {
            return Ok(None);
        };
        let Some(values) = values_of(store, goal.e, *atom)? else {
            return Ok(None);
        };
        for v in values {
            let Some(more) = invert(store, *atom, v, &goal)? else {
                return Ok(None);
            };
            open.extend(more);
        }
    }
    Ok(Some(out))
}

/// The values of `atom` for which e = 0: the roots of a polynomial of degree 1 or 2 with numbers as coefficients.
fn values_of(store: &mut ExpressionStore, e: ExprId, atom: ExprId) -> Res<Option<Vec<ExprId>>> {
    let name = "ᚷ";
    let g = store.symbol(name)?;
    let e = store.replace(e, &BTreeMap::from([(atom, g)]))?;
    let Some(r) = ratio(store, e, name)? else {
        return Ok(None);
    };
    let Some(top) = r.num.last().copied() else {
        return Ok(None);
    };
    if !store.free_symbols(&r.num)?.is_empty() || complex_is_zero(store, top)? != ZeroTest::Nonzero {
        return Ok(None);
    }
    Ok(match r.num.as_slice() {
        [_] => Some(Vec::new()),
        [b, a] => {
            let v = store.div(*b, *a)?;
            Some(vec![store.neg(v)?])
        }
        [c, b, a] => {
            let (four, two) = (store.integer(-4)?, store.integer(2)?);
            let (square, product) = (store.mul2(*b, *b)?, store.mul(&[four, *a, *c])?);
            let d = store.add2(square, product)?;
            let root = store.sqrt(d)?;
            let below = store.mul2(two, *a)?;
            let (one, other) = (store.sub(root, *b)?, store.add2(root, *b)?);
            let other = store.neg(other)?;
            Some(vec![store.div(one, below)?, store.div(other, below)?])
        }
        _ => None,
    })
}

/// One L with e^L = q, for a number q ≠ 0. That it is one is shown here, wherever it comes from.
fn log_of(store: &mut ExpressionStore, q: ExprId) -> Res<Option<ExprId>> {
    let Some(l) = principal_log(store, q)? else {
        return Ok(None);
    };
    let back = store.exp(l)?;
    let d = store.sub(back, q)?;
    Ok((complex_is_zero(store, d)? == ZeroTest::Zero).then_some(l))
}

/// g(u) = v for the atom g(u) and a number v: what u is.
fn invert(store: &mut ExpressionStore, atom: ExprId, v: ExprId, goal: &Goal) -> Res<Option<Vec<Goal>>> {
    let Node::Apply { func, arg: u } = store.node(atom).clone() else {
        return Ok(None);
    };
    let (one, i, pi) = (store.integer(1)?, store.imaginary_unit()?, store.pi()?);
    let minus = store.integer(-1)?;
    let mut apart = goal.apart.clone();
    if func == Func::Log {
        // Im v is a real number: its place against −π and π is decided exactly.
        let Some(parts) = rect(store, v)? else {
            return Ok(None);
        };
        let (above, below) = (store.add2(parts.im, pi)?, store.sub(pi, parts.im)?);
        if real_sign(store, above)? <= 0 || real_sign(store, below)? < 0 {
            return Ok(Some(Vec::new()));
        }
        // u = eᵛ is not zero.
        apart.retain(|e| *e != u);
        let value = store.exp(v)?;
        let e = store.sub(u, value)?;
        return Ok(Some(vec![Goal { e, apart, ..*goal }]));
    }
    if goal.whole {
        // Two whole numbers at once are not handled.
        return Ok(None);
    }
    let k = store.symbol(K)?;
    let two = store.integer(2)?;
    let turn = store.mul(&[two, pi, k])?;
    let square = store.mul2(v, v)?;
    let rest = store.sub(one, square)?;
    let iv = store.mul2(i, v)?;
    let list = match func {
        Func::Exp => match complex_is_zero(store, v)? {
            ZeroTest::Zero => Vec::new(),
            ZeroTest::Nonzero => {
                let Some(l) = log_of(store, v)? else { return Ok(None) };
                let turn = store.mul2(i, turn)?;
                vec![store.add2(l, turn)?]
            }
            _ => return Ok(None),
        },
        Func::Sin | Func::Cos => {
            // e^(iw) for one w with sin w = v is iv + √(1 − v²), and for cos w = v it is v + i√(1 − v²).
            let root = store.sqrt(rest)?;
            let q = if func == Func::Sin {
                store.add2(iv, root)?
            } else {
                let part = store.mul2(i, root)?;
                store.add2(v, part)?
            };
            let Some(l) = log_of(store, q)? else { return Ok(None) };
            let w = store.mul(&[minus, i, l])?;
            let back = store.neg(w)?;
            let other = if func == Func::Sin { store.add2(pi, back)? } else { back };
            vec![store.add2(w, turn)?, store.add2(other, turn)?]
        }
        Func::Tan => {
            let ends = store.add2(one, square)?;
            match complex_is_zero(store, ends)? {
                ZeroTest::Zero => Vec::new(),
                ZeroTest::Nonzero => {
                    let (p, q) = (store.add2(one, iv)?, store.sub(one, iv)?);
                    let q = store.div(p, q)?;
                    let Some(l) = log_of(store, q)? else { return Ok(None) };
                    let half = store.fraction(-1, 2)?;
                    let w = store.mul(&[half, i, l])?;
                    let turn = store.mul2(pi, k)?;
                    // cos u ≠ 0 there: e^(2iu) = −1 has no v.
                    let cos = store.cos(u)?;
                    apart.retain(|e| *e != cos);
                    vec![store.add2(w, turn)?]
                }
                _ => return Ok(None),
            }
        }
        _ => return Ok(None),
    };
    let mut out = Vec::with_capacity(list.len());
    for value in list {
        out.push(Goal {
            e: store.sub(u, value)?,
            apart: apart.clone(),
            whole: true,
        });
    }
    Ok(Some(out))
}

/// Where an expression in [`K`] is zero.
enum Zeros {
    Always,
    /// At these k only.
    At(Vec<i64>),
    Unknown,
}

/// The k at which `e` is zero, for e = (ak + b)/(a divisor that is not zero) with numbers a and b.
fn zeros_of(store: &mut ExpressionStore, e: ExprId) -> Res<Zeros> {
    let Some(r) = ratio(store, e, K)? else {
        return Ok(Zeros::Unknown);
    };
    if !store.free_symbols(&r.num)?.is_empty() {
        return Ok(Zeros::Unknown);
    }
    let mut num = r.num;
    loop {
        let Some(top) = num.last() else {
            return Ok(Zeros::Always);
        };
        match complex_is_zero(store, *top)? {
            ZeroTest::Zero => num.pop(),
            ZeroTest::Nonzero => break,
            _ => return Ok(Zeros::Unknown),
        };
    }
    let [b, a] = num.as_slice() else {
        return Ok(if num.len() == 1 {
            Zeros::At(Vec::new())
        } else {
            Zeros::Unknown
        });
    };
    let at = store.div(*b, *a)?;
    let at = store.neg(at)?;
    let Some((re, im)) = complex_bounds(store, at, BITS)? else {
        return Ok(Zeros::Unknown);
    };
    if im.lo.num.is_positive() || im.hi.num.is_negative() {
        return Ok(Zeros::At(Vec::new()));
    }
    // The whole numbers within the bounds: at most one, since the bounds are narrow.
    let (lo, hi) = (to_float(&re.lo), to_float(&re.hi));
    let near = lo.round();
    if near.abs() > 1e9 || hi - lo > 1e-6 {
        return Ok(Zeros::Unknown);
    }
    let n = store.integer(near as i64)?;
    let d = store.sub(at, n)?;
    Ok(match complex_is_zero(store, d)? {
        ZeroTest::Zero => Zeros::At(vec![near as i64]),
        ZeroTest::Nonzero => Zeros::At(Vec::new()),
        _ => Zeros::Unknown,
    })
}

/// Whether e = 0 is shown for every k at which e has a value.
fn zero_everywhere(store: &mut ExpressionStore, e: ExprId) -> Res<bool> {
    if store.free_symbols(&[e])?.is_empty() {
        return Ok(complex_is_zero(store, e)? == ZeroTest::Zero);
    }
    let zero = store.integer(0)?;
    if kernel_identity_holds(store, e, zero)? == Some(true) {
        return Ok(true);
    }
    // Once its roots are squared away, what is left is a polynomial in k with numbers such as ln(5 + 2√6).
    let Some(plain) = kernel_normal_form(store, e, None)? else {
        return Ok(false);
    };
    Ok(matches!(zeros_of(store, plain)?, Zeros::Always))
}

/// P(v).
fn value_at(store: &mut ExpressionStore, p: &Poly, v: ExprId) -> Res<ExprId> {
    let mut total = store.integer(0)?;
    for c in p.iter().rev() {
        let raised = store.mul2(total, v)?;
        total = store.add2(raised, *c)?;
    }
    Ok(total)
}

type Number = (f64, f64);

fn digits(store: &mut ExpressionStore, e: ExprId) -> Res<Option<Number>> {
    let middle = |b: &Bounds| f64::midpoint(to_float(&b.lo), to_float(&b.hi));
    let found = complex_bounds(store, e, BITS)?.map(|(re, im)| (middle(&re), middle(&im)));
    Ok(found.filter(|(re, im)| re.is_finite() && im.is_finite()))
}

/// Whether P(v) is zero as far as the digits show.
fn near_zero(p: &[Number], v: Number) -> bool {
    let (mut total, mut size) = ((0.0, 0.0), 0.0);
    for (re, im) in p.iter().rev() {
        total = (total.0 * v.0 - total.1 * v.1 + re, total.0 * v.1 + total.1 * v.0 + im);
        size = size * v.0.hypot(v.1) + re.hypot(*im);
    }
    total.0.hypot(total.1) <= 1e-9 * size
}

/// Whether the branches and the answer have the same values.
pub fn same(store: &mut ExpressionStore, branches: Vec<Branch>, answer: &[Family], x: &str) -> Res<bool> {
    let mut given = Vec::with_capacity(answer.len());
    for f in answer {
        let Some(value) = f.value() else {
            return Ok(false);
        };
        let whole = f.whole.clone();
        // Every k that the answer allows must give a value.
        let Some(list) = required(store, value, Domain::Complex)? else {
            return Ok(false);
        };
        for c in list {
            match zeros_of(store, c.expr)? {
                Zeros::At(ks) if !ks.iter().any(|k| whole.as_ref().is_none_or(|w| w.has(*k))) => {}
                _ => return Ok(false),
            }
        }
        let mut digits_at = Vec::new();
        for k in order(WINDOW).take(if whole.is_some() { usize::MAX } else { 1 }) {
            if whole.as_ref().is_none_or(|w| w.has(k)) {
                let one = at_k(store, value, k)?;
                if let Some(d) = digits(store, one)? {
                    digits_at.push((k, d));
                }
            }
        }
        given.push(Given {
            value,
            whole,
            digits: digits_at,
            met: Met::default(),
        });
    }
    let mut open = branches;
    while let Some(b) = open.pop() {
        store.ctx.tick(1)?;
        let Some(b) = settled(store, b, &mut open, x)? else {
            return Ok(false);
        };
        if b.poly.len() > 1 && !b.whole.as_ref().is_some_and(Whole::is_empty) && !covered(store, &b, &mut given)? {
            return Ok(false);
        }
    }
    Ok(given.iter().all(|g| match &g.whole {
        Some(whole) => g.met.all_of(whole),
        None => g.met.points.contains(&0),
    }))
}

/// A family of the answer.
struct Given {
    value: ExprId,
    whole: Option<Whole>,
    digits: Vec<(i64, Number)>,
    /// The k at which it is shown to solve the problem.
    met: Met,
}

/// The branch with a first coefficient that is never zero, and without the k at which something in `apart` is zero. The
/// k at which the first coefficient is zero go to `open` as branches of their own. `None` where this is not decided.
fn settled(store: &mut ExpressionStore, mut b: Branch, open: &mut Vec<Branch>, x: &str) -> Res<Option<Branch>> {
    let nothing = |b: Branch| Branch { poly: Vec::new(), ..b };
    loop {
        let Some(top) = b.poly.last().copied() else {
            // Every x.
            return Ok(None);
        };
        match zeros_of(store, top)? {
            Zeros::Unknown => return Ok(None),
            Zeros::Always => {
                b.poly.pop();
            }
            Zeros::At(ks) => {
                let Some(whole) = &mut b.whole else { break };
                for k in ks.into_iter().filter(|k| whole.has(*k)).collect::<Vec<_>>() {
                    let mut poly = Vec::with_capacity(b.poly.len());
                    for c in &b.poly {
                        poly.push(at_k(store, *c, k)?);
                    }
                    let mut apart = Vec::with_capacity(b.apart.len());
                    for d in &b.apart {
                        apart.push(at_k(store, *d, k)?);
                    }
                    open.push(Branch {
                        poly,
                        apart,
                        whole: None,
                    });
                    whole.not.push(k);
                }
                break;
            }
        }
    }
    if b.poly.len() == 1 {
        return Ok(Some(nothing(b)));
    }
    for d in b.apart.clone() {
        let Some(r) = ratio(store, d, x)? else {
            return Ok(None);
        };
        // The k at which a root of P is one of d. One root is looked at itself; for more, d has at most one root.
        let at = match (b.poly.as_slice(), r.num.as_slice()) {
            (_, [c]) => *c,
            ([p, q], num) => {
                let root = store.div(*p, *q)?;
                let root = store.neg(root)?;
                value_at(store, &num.to_vec(), root)?
            }
            (_, [p, q]) => {
                let root = store.div(*p, *q)?;
                let root = store.neg(root)?;
                value_at(store, &b.poly, root)?
            }
            _ => return Ok(None),
        };
        let one = b.poly.len() == 2;
        match (zeros_of(store, at)?, &mut b.whole) {
            (Zeros::At(ks), _) if ks.is_empty() => {}
            (Zeros::Always, _) if one => return Ok(Some(nothing(b))),
            (Zeros::At(ks), Some(whole)) if one => whole.not.extend(ks),
            _ => return Ok(None),
        }
    }
    Ok(Some(b))
}

/// A root of P that the answer has: its value, the family, and which of its k.
struct Found {
    value: ExprId,
    family: usize,
    link: Option<Link>,
}

/// Whether every root of P is in the answer, for every k of the branch. What is found is kept in the families.
fn covered(store: &mut ExpressionStore, b: &Branch, given: &mut [Given]) -> Res<bool> {
    let mut samples = Vec::new();
    let ks = order(WINDOW).filter(|k| b.whole.as_ref().is_none_or(|w| w.has(*k)));
    for k in ks.take(if b.whole.is_some() { 2 } else { 1 }) {
        let mut p = Vec::with_capacity(b.poly.len());
        for c in &b.poly {
            let c = at_k(store, *c, k)?;
            let Some(d) = digits(store, c)? else {
                return Ok(false);
            };
            p.push(d);
        }
        samples.push((k, p));
    }
    let name = store.symbol(K)?;
    let mut found: Vec<Found> = Vec::new();
    for (family, g) in given.iter_mut().enumerate() {
        let at = |p: &[Number]| -> Vec<i64> {
            let list = g.digits.iter().filter(|(_, v)| near_zero(p, *v));
            list.map(|(n, _)| *n).collect()
        };
        match (samples.as_slice(), &g.whole, &b.whole) {
            ([(_, p)], _, None) => {
                for n in at(p) {
                    let value = at_k(store, g.value, n)?;
                    let e = value_at(store, &b.poly, value)?;
                    if zero_everywhere(store, e)? {
                        g.met.points.push(n);
                        found.push(Found {
                            value,
                            family,
                            link: None,
                        });
                    }
                }
            }
            ([(k, p), (l, q)], Some(_), Some(whole)) => {
                let (first, second) = (at(p), at(q));
                for (n, o) in first.iter().flat_map(|n| second.iter().map(move |o| (n, o))) {
                    if (o - n) % (l - k) != 0 || o == n {
                        continue;
                    }
                    let m = (o - n) / (l - k);
                    let link = Link { m, s: n - m * k };
                    let (by, s) = (store.integer(link.m)?, store.integer(link.s)?);
                    let turned = store.mul2(by, name)?;
                    let turned = store.add2(turned, s)?;
                    let value = store.substitute(g.value, &BTreeMap::from([(K.to_string(), turned)]))?;
                    let e = value_at(store, &b.poly, value)?;
                    if zero_everywhere(store, e)? {
                        g.met.links.push((link, whole.clone(), false));
                        found.push(Found {
                            value,
                            family,
                            link: Some(link),
                        });
                    }
                }
            }
            // One value of the answer among infinitely many: at which k is not looked for.
            _ => {}
        }
    }
    // Only roots that the answer has at every k of the branch.
    found.retain(|f| match (f.link, &b.whole, &given[f.family].whole) {
        (None, ..) => true,
        (Some(link), Some(whole), Some(ks)) => {
            let mut met = Met::default();
            met.links.push((link, ks.clone(), true));
            met.all_of(whole)
        }
        _ => false,
    });
    all_roots(store, &b.poly, &found)
}

/// Whether P is its first coefficient times the product of x − r, for some choice of deg P of the roots found.
fn all_roots(store: &mut ExpressionStore, p: &Poly, found: &[Found]) -> Res<bool> {
    let n = p.len() - 1;
    if n == 1 || found.is_empty() {
        return Ok(!found.is_empty());
    }
    let one = store.integer(1)?;
    // Each choice as positions that do not fall: a double root is taken twice.
    let mut choice = vec![0usize; n];
    for _ in 0..PRODUCTS {
        let mut product = vec![p[n]];
        for at in &choice {
            let minus = store.neg(found[*at].value)?;
            let Some(next) = times(store, &product, &vec![minus, one])? else {
                return Ok(false);
            };
            product = next;
        }
        let mut same = product.len() == p.len();
        for (a, b) in product.iter().zip(p).rev() {
            if !same {
                break;
            }
            let d = store.sub(*a, *b)?;
            same = zero_everywhere(store, d)?;
        }
        if same {
            return Ok(true);
        }
        let Some(last) = choice.iter().rposition(|c| c + 1 < found.len()) else {
            break;
        };
        let next = choice[last] + 1;
        choice[last..].fill(next);
    }
    Ok(false)
}
