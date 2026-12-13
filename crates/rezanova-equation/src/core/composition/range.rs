// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Certified ranges (port of `core/composition/range.ts`, W0C-1 PORT3): the range of an expression in real variables
//! over intervals, with extended-real ends (±∞) and open/closed flags, by interval arithmetic over the expression graph.
//!
//! Every bound is outward: the true set of values is contained in the returned range. Exact kernel ranges keep
//! strictness (exp > 0, atan ∈ (−π/2, π/2), sin, cos ∈ [−1, 1]). Constant subexpressions use the certified enclosures.
//! A construct without a range here (tan, a variable exponent, another symbol) gives the whole line, which is sound.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_abs, r_add, r_compare, r_divide, r_multiply, r_negate, rational};
use crate::core::execution::{Ctx, Res};
use crate::core::representation::enclosure::{
    Bounds, Enclosed, asin_bounds, atan_bounds, enclose, exp_bounds, lambert_bounds, log_bounds, minus_inverse_e,
    pi_bounds, root_bounds, sin_cos_box,
};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};

/// A range: `None` is −∞ for `lo` and +∞ for `hi`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XRange {
    /// The lower end, or −∞.
    pub lo: Option<Rational>,
    /// The upper end, or +∞.
    pub hi: Option<Rational>,
    /// Whether the lower end is excluded.
    pub lo_open: bool,
    /// Whether the upper end is excluded.
    pub hi_open: bool,
}

/// The whole line (`WHOLE`).
pub fn whole() -> XRange {
    XRange {
        lo: None,
        hi: None,
        lo_open: true,
        hi_open: true,
    }
}

fn closed(lo: Rational, hi: Rational) -> XRange {
    XRange {
        lo: Some(lo),
        hi: Some(hi),
        lo_open: false,
        hi_open: false,
    }
}

fn int(ctx: &mut Ctx, n: i64) -> Res<Rational> {
    rational(ctx, BigInt::from(n), BigInt::ONE)
}

fn floor_div(n: &BigInt, d: &BigInt) -> BigInt {
    if !n.is_negative() {
        n / d
    } else {
        -((&(-n) + d - BigInt::ONE) / d)
    }
}

/// `r` rounded down to a multiple of 2^−bits (`roundDown`).
pub fn round_down(ctx: &mut Ctx, r: &Rational, bits: u64) -> Res<Rational> {
    let scale = BigInt::ONE.shl(bits);
    rational(ctx, floor_div(&(&r.num * &scale), &r.den), scale)
}

/// `r` rounded up to a multiple of 2^−bits (`roundUp`).
pub fn round_up(ctx: &mut Ctx, r: &Rational, bits: u64) -> Res<Rational> {
    let n = r_negate(ctx, r)?;
    let d = round_down(ctx, &n, bits)?;
    r_negate(ctx, &d)
}

/// Whether 0 is certainly outside the range.
pub fn excludes_zero(r: &XRange) -> bool {
    if let Some(lo) = &r.lo
        && (lo.num.is_positive() || (lo.num.is_zero() && r.lo_open))
    {
        return true;
    }
    if let Some(hi) = &r.hi
        && (hi.num.is_negative() || (hi.num.is_zero() && r.hi_open))
    {
        return true;
    }
    false
}

/// Whether 0 may lie in the range (closed ends included).
fn may_contain_zero(r: &XRange) -> bool {
    !excludes_zero(r)
}

/// The range with its upper end dropped (`{ ...r, hi: undefined, hiOpen: true }`).
fn without_hi(r: &XRange) -> XRange {
    XRange {
        hi: None,
        hi_open: true,
        ..r.clone()
    }
}

/// The range with its lower end dropped (`{ ...r, lo: undefined, loOpen: true }`).
fn without_lo(r: &XRange) -> XRange {
    XRange {
        lo: None,
        lo_open: true,
        ..r.clone()
    }
}

/// An extended real.
#[derive(Clone, Debug)]
enum Ext {
    V(Rational),
    Inf(i8),
}

fn sgn(e: &Ext) -> i32 {
    match e {
        Ext::Inf(s) => i32::from(*s),
        Ext::V(v) => v.num.signum(),
    }
}

fn cmp(ctx: &mut Ctx, a: &Ext, b: &Ext) -> Res<i32> {
    if matches!(a, Ext::Inf(_)) || matches!(b, Ext::Inf(_)) {
        let x = if let Ext::Inf(s) = a { i32::from(*s) * 2 } else { 0 };
        let y = if let Ext::Inf(s) = b { i32::from(*s) * 2 } else { 0 };
        if x != y || x != 0 {
            return Ok(x - y);
        }
    }
    let (Ext::V(a), Ext::V(b)) = (a, b) else {
        return Ok(0);
    };
    Ok(match r_compare(ctx, a, b)? {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    })
}

fn ends(r: &XRange) -> (Ext, bool, Ext, bool) {
    (
        r.lo.clone().map_or(Ext::Inf(-1), Ext::V),
        r.lo_open,
        r.hi.clone().map_or(Ext::Inf(1), Ext::V),
        r.hi_open,
    )
}

fn make(ctx: &mut Ctx, lo: &Ext, lo_open: bool, hi: &Ext, hi_open: bool, bits: u64) -> Res<XRange> {
    let l = match lo {
        Ext::Inf(_) => None,
        Ext::V(v) => Some(round_down(ctx, v, bits)?),
    };
    let h = match hi {
        Ext::Inf(_) => None,
        Ext::V(v) => Some(round_up(ctx, v, bits)?),
    };
    Ok(XRange {
        lo_open: l.is_none() || lo_open,
        hi_open: h.is_none() || hi_open,
        lo: l,
        hi: h,
    })
}

/// `a + b`.
pub fn add(ctx: &mut Ctx, a: &XRange, b: &XRange, bits: u64) -> Res<XRange> {
    let lo = match (&a.lo, &b.lo) {
        (Some(x), Some(y)) => {
            let s = r_add(ctx, x, y)?;
            Some(round_down(ctx, &s, bits)?)
        }
        _ => None,
    };
    let hi = match (&a.hi, &b.hi) {
        (Some(x), Some(y)) => {
            let s = r_add(ctx, x, y)?;
            Some(round_up(ctx, &s, bits)?)
        }
        _ => None,
    };
    Ok(XRange {
        lo_open: lo.is_none() || a.lo_open || b.lo_open,
        hi_open: hi.is_none() || a.hi_open || b.hi_open,
        lo,
        hi,
    })
}

fn zero_point(r: &XRange) -> bool {
    r.lo.as_ref().is_some_and(|v| v.num.is_zero())
        && r.hi.as_ref().is_some_and(|v| v.num.is_zero())
        && !r.lo_open
        && !r.hi_open
}

/// `a · b`.
pub fn mul(ctx: &mut Ctx, a: &XRange, b: &XRange, bits: u64) -> Res<XRange> {
    let (al, alo, ah, aho) = ends(a);
    let (bl, blo, bh, bho) = ends(b);
    if zero_point(a) || zero_point(b) {
        let (z0, z1) = (int(ctx, 0)?, int(ctx, 0)?);
        return Ok(closed(z0, z1));
    }
    let mut products: Vec<(Ext, bool)> = Vec::with_capacity(4);
    for (x, xo) in [(&al, alo), (&ah, aho)] {
        for (y, yo) in [(&bl, blo), (&bh, bho)] {
            let (sx, sy) = (sgn(x), sgn(y));
            if (matches!(x, Ext::Inf(_)) && sy == 0) || (matches!(y, Ext::Inf(_)) && sx == 0) {
                return Ok(whole()); // 0·∞: conservative
            }
            let e = match (x, y) {
                (Ext::V(p), Ext::V(q)) => Ext::V(r_multiply(ctx, p, q)?),
                _ => Ext::Inf(if sx * sy < 0 { -1 } else { 1 }),
            };
            // A product that is exactly 0 because of a closed zero end is attained.
            let open = if (sx == 0 && !xo) || (sy == 0 && !yo) {
                false
            } else {
                xo || yo
            };
            products.push((e, open));
        }
    }
    let pick = |ctx: &mut Ctx, lower: bool| -> Res<(Ext, bool)> {
        let mut p = products[0].clone();
        for q in &products[1..] {
            let c = cmp(ctx, &q.0, &p.0)?;
            let better = if lower { c < 0 } else { c > 0 };
            p = if better {
                q.clone()
            } else if c == 0 {
                (p.0, p.1 && q.1)
            } else {
                p
            };
        }
        Ok(p)
    };
    let lo = pick(ctx, true)?;
    let hi = pick(ctx, false)?;
    make(ctx, &lo.0, lo.1, &hi.0, hi.1, bits)
}

/// `−a`.
pub fn negate(ctx: &mut Ctx, a: &XRange) -> Res<XRange> {
    let lo = match &a.hi {
        Some(h) => Some(r_negate(ctx, h)?),
        None => None,
    };
    let hi = match &a.lo {
        Some(l) => Some(r_negate(ctx, l)?),
        None => None,
    };
    Ok(XRange {
        lo,
        hi,
        lo_open: a.hi_open,
        hi_open: a.lo_open,
    })
}

/// `1/a`.
pub fn inverse(ctx: &mut Ctx, a: &XRange, bits: u64) -> Res<XRange> {
    if may_contain_zero(a) {
        return Ok(whole());
    }
    let positive = excludes_zero(&without_hi(a));
    let p = if positive { a.clone() } else { negate(ctx, a)? };
    // p > 0: 1/p ∈ [1/hi, 1/lo] with 1/∞ = 0 (open) and 1/0⁺ = +∞.
    let lo = match &p.hi {
        None => Ext::V(int(ctx, 0)?),
        Some(h) => {
            let one = int(ctx, 1)?;
            Ext::V(r_divide(ctx, &one, h)?)
        }
    };
    let hi = match &p.lo {
        Some(l) if !l.num.is_zero() => {
            let one = int(ctx, 1)?;
            Ext::V(r_divide(ctx, &one, l)?)
        }
        _ => Ext::Inf(1),
    };
    let r = make(
        ctx,
        &lo,
        if p.hi.is_none() { true } else { p.hi_open },
        &hi,
        p.lo_open,
        bits,
    )?;
    if positive { Ok(r) } else { negate(ctx, &r) }
}

/// A monotone map applied end by end (increasing, or decreasing when `decreasing`).
fn monotone(
    ctx: &mut Ctx,
    a: &XRange,
    at: &mut dyn FnMut(&mut Ctx, &Ext, bool) -> Res<Ext>,
    bits: u64,
    decreasing: bool,
) -> Res<XRange> {
    let (l, lo, h, ho) = ends(a);
    if !decreasing {
        let x = at(ctx, &l, true)?;
        let y = at(ctx, &h, false)?;
        return make(ctx, &x, lo, &y, ho, bits);
    }
    let x = at(ctx, &h, true)?;
    let y = at(ctx, &l, false)?;
    make(ctx, &x, ho, &y, lo, bits)
}

/// `aⁿ` for an integer n.
pub fn pow_int(ctx: &mut Ctx, a: &XRange, n: &BigInt, bits: u64) -> Res<XRange> {
    if n.is_zero() {
        let (o0, o1) = (int(ctx, 1)?, int(ctx, 1)?);
        return Ok(closed(o0, o1));
    }
    if n.is_negative() {
        let inv = inverse(ctx, a, bits)?;
        return pow_int(ctx, &inv, &-n, bits);
    }
    let even = n.is_even();
    let exponent = n.to_u64().unwrap_or(u64::MAX);
    let mut pw = |ctx: &mut Ctx, e: &Ext, _: bool| -> Res<Ext> {
        Ok(match e {
            Ext::Inf(s) => Ext::Inf(if even { 1 } else { *s }),
            Ext::V(v) => Ext::V(rational(ctx, v.num.pow(exponent), v.den.pow(exponent))?),
        })
    };
    if !even {
        return monotone(ctx, a, &mut pw, bits, false);
    }
    if excludes_zero(&without_hi(a)) {
        return monotone(ctx, a, &mut pw, bits, false);
    }
    if excludes_zero(&without_lo(a)) {
        return monotone(ctx, a, &mut pw, bits, true);
    }
    // Contains 0 (or touches it): [0, max(|lo|, |hi|)ⁿ].
    let (l, lo, h, ho) = ends(a);
    let big_l = pw(ctx, &l, true)?;
    let big_h = pw(ctx, &h, false)?;
    let c = cmp(ctx, &big_l, &big_h)?;
    let (top, open) = if c > 0 {
        (big_l, lo)
    } else if c < 0 {
        (big_h, ho)
    } else {
        (big_h, lo && ho)
    };
    let z = Ext::V(int(ctx, 0)?);
    make(ctx, &z, false, &top, open, bits)
}

/// The real q-th root of `a`.
pub fn root(ctx: &mut Ctx, a: &XRange, q: u64, bits: u64) -> Res<XRange> {
    let mut r = |ctx: &mut Ctx, e: &Ext, lower: bool| -> Res<Ext> {
        let Ext::V(v) = e else {
            return Ok(e.clone());
        };
        let neg = v.num.is_negative();
        let abs = r_abs(ctx, v)?;
        let b = root_bounds(ctx, &abs, q, bits + 4)?;
        Ok(Ext::V(match (lower, neg) {
            (true, true) => r_negate(ctx, &b.hi)?,
            (true, false) => b.lo,
            (false, true) => r_negate(ctx, &b.lo)?,
            (false, false) => b.hi,
        }))
    };
    // Even roots: the values in the domain are ≥ 0, so a range reaching below 0 is clipped there (closed).
    let base = if q.is_multiple_of(2) && may_contain_zero(&without_hi(a)) {
        XRange {
            lo: Some(int(ctx, 0)?),
            lo_open: false,
            ..a.clone()
        }
    } else {
        a.clone()
    };
    monotone(ctx, &base, &mut r, bits, false)
}

fn trig_bounded(ctx: &mut Ctx, sine: bool, a: &XRange, bits: u64) -> Res<XRange> {
    let unit = closed(int(ctx, -1)?, int(ctx, 1)?);
    let (Some(lo), Some(hi)) = (&a.lo, &a.hi) else {
        return Ok(unit);
    };
    let neg = r_negate(ctx, lo)?;
    let width = r_add(ctx, hi, &neg)?;
    let four = int(ctx, 4)?;
    if r_compare(ctx, &width, &four)? == Ordering::Greater {
        return Ok(unit);
    }
    let b = sin_cos_box(
        ctx,
        sine,
        &Bounds {
            lo: lo.clone(),
            hi: hi.clone(),
        },
        bits,
    )?;
    Ok(closed(b.lo, b.hi))
}

fn half_pi(ctx: &mut Ctx, bits: u64) -> Res<Bounds> {
    let p = pi_bounds(ctx, bits + 4)?;
    let two = int(ctx, 2)?;
    let lo = r_divide(ctx, &p.lo, &two)?;
    let two = int(ctx, 2)?;
    let hi = r_divide(ctx, &p.hi, &two)?;
    Ok(Bounds { lo, hi })
}

/// A function applied to a range.
pub fn apply(ctx: &mut Ctx, func: Func, a: &XRange, bits: u64) -> Res<XRange> {
    match func {
        Func::Exp => {
            let mut at = |ctx: &mut Ctx, e: &Ext, lower: bool| -> Res<Ext> {
                Ok(match e {
                    Ext::Inf(s) if *s < 0 => Ext::V(int(ctx, 0)?),
                    Ext::Inf(_) => e.clone(),
                    Ext::V(v) => {
                        let b = exp_bounds(ctx, v, bits)?;
                        Ext::V(if lower { b.lo } else { b.hi })
                    }
                })
            };
            monotone(ctx, a, &mut at, bits, false)
        }
        Func::Log => {
            // Values in the domain are > 0; a range reaching 0 or below gives −∞ there.
            let mut at = |ctx: &mut Ctx, e: &Ext, lower: bool| -> Res<Ext> {
                Ok(match e {
                    Ext::Inf(_) => e.clone(),
                    Ext::V(v) if !v.num.is_positive() => Ext::Inf(-1),
                    Ext::V(v) => {
                        let b = log_bounds(ctx, v, bits)?;
                        Ext::V(if lower { b.lo } else { b.hi })
                    }
                })
            };
            monotone(ctx, a, &mut at, bits, false)
        }
        Func::Atan => {
            let h = half_pi(ctx, bits)?;
            let mut at = |ctx: &mut Ctx, e: &Ext, lower: bool| -> Res<Ext> {
                Ok(match e {
                    Ext::Inf(s) if *s < 0 => Ext::V(r_negate(ctx, &h.hi)?),
                    Ext::Inf(_) => Ext::V(h.hi.clone()),
                    Ext::V(v) => {
                        let b = atan_bounds(ctx, v, bits)?;
                        Ext::V(if lower { b.lo } else { b.hi })
                    }
                })
            };
            monotone(ctx, a, &mut at, bits, false)
        }
        Func::Sin | Func::Cos => trig_bounded(ctx, func == Func::Sin, a, bits),
        Func::Asin | Func::Acos => {
            let one = int(ctx, 1)?;
            let minus_one = int(ctx, -1)?;
            let clip = |ctx: &mut Ctx, v: &Option<Rational>, d: &Rational| -> Res<Rational> {
                let Some(v) = v else {
                    return Ok(d.clone());
                };
                Ok(if r_compare(ctx, v, &minus_one)? == Ordering::Less {
                    minus_one.clone()
                } else if r_compare(ctx, v, &one)? == Ordering::Greater {
                    one.clone()
                } else {
                    v.clone()
                })
            };
            let lo = clip(ctx, &a.lo, &minus_one)?;
            let hi = clip(ctx, &a.hi, &one)?;
            let s_lo = asin_bounds(ctx, &lo, bits)?.lo;
            let s_hi = asin_bounds(ctx, &hi, bits)?.hi;
            if func == Func::Asin {
                return Ok(closed(s_lo, s_hi));
            }
            let h = half_pi(ctx, bits)?;
            let n = r_negate(ctx, &s_hi)?;
            let x = r_add(ctx, &h.lo, &n)?;
            let lo = round_down(ctx, &x, bits)?;
            let n = r_negate(ctx, &s_lo)?;
            let y = r_add(ctx, &h.hi, &n)?;
            let hi = round_up(ctx, &y, bits)?;
            Ok(closed(lo, hi))
        }
        Func::Abs => {
            if excludes_zero(&without_hi(a)) {
                return Ok(a.clone());
            }
            if excludes_zero(&without_lo(a)) {
                return negate(ctx, a);
            }
            let (l, lo, h, ho) = ends(a);
            let big_l = match &l {
                Ext::Inf(_) => Ext::Inf(1),
                Ext::V(v) => Ext::V(r_abs(ctx, v)?),
            };
            let big_h = match &h {
                Ext::Inf(_) => Ext::Inf(1),
                Ext::V(v) => Ext::V(r_abs(ctx, v)?),
            };
            let c = cmp(ctx, &big_l, &big_h)?;
            let (top, open) = if c > 0 {
                (big_l, lo)
            } else if c < 0 {
                (big_h, ho)
            } else {
                (big_h, lo && ho)
            };
            let z = Ext::V(int(ctx, 0)?);
            make(ctx, &z, false, &top, open, bits)
        }
        Func::Lambertw => {
            let t = minus_inverse_e(ctx, bits)?;
            let lo = match &a.lo {
                Some(l) if r_compare(ctx, l, &t.hi)? == Ordering::Greater => lambert_bounds(ctx, l, 0, bits)?.lo,
                _ => int(ctx, -1)?,
            };
            let hi = match &a.hi {
                None => None,
                Some(h) if r_compare(ctx, h, &t.hi)? != Ordering::Greater => Some(int(ctx, -1)?),
                Some(h) => Some(lambert_bounds(ctx, h, 0, bits)?.hi),
            };
            Ok(XRange {
                lo: Some(lo),
                hi_open: hi.is_none(),
                hi,
                lo_open: false,
            })
        }
        Func::Lambertwm1 => {
            let t = minus_inverse_e(ctx, bits)?;
            let lo = match &a.hi {
                Some(h) if h.num.is_negative() => Some(lambert_bounds(ctx, h, -1, bits)?.lo),
                _ => None,
            };
            let hi = match &a.lo {
                Some(l) if r_compare(ctx, l, &t.hi)? == Ordering::Greater => lambert_bounds(ctx, l, -1, bits)?.hi,
                _ => int(ctx, -1)?,
            };
            Ok(XRange {
                lo_open: lo.is_none(),
                lo,
                hi: Some(hi),
                hi_open: false,
            })
        }
        Func::Tan => Ok(whole()),
    }
}

/// The range of `f` for `x` in `range` (`rangeOf`).
pub fn range_of(store: &mut ExpressionStore, f: ExprId, x: &str, range: &XRange, bits: u64) -> Res<XRange> {
    let mut b = BTreeMap::new();
    b.insert(x.to_string(), range.clone());
    range_over_box(store, f, &b, bits)
}

/// The range of `f` with every variable in its own interval of `b` (a variable outside `b` gives the whole line).
pub fn range_over_box(store: &mut ExpressionStore, f: ExprId, b: &BTreeMap<String, XRange>, bits: u64) -> Res<XRange> {
    let mut done = range_nodes(store, &[f], b, bits)?;
    Ok(done.remove(&f).unwrap_or_else(whole))
}

/// The ranges of every node below `roots` over `b` (the forward pass of contraction reuses them).
pub fn range_nodes(
    store: &mut ExpressionStore,
    roots: &[ExprId],
    b: &BTreeMap<String, XRange>,
    bits: u64,
) -> Res<BTreeMap<ExprId, XRange>> {
    let mut done: BTreeMap<ExprId, XRange> = BTreeMap::new();
    for n in store.postorder(roots)? {
        store.ctx.tick(1)?;
        let node = store.node(n).clone();
        let free = store.free_symbols(&[n])?;
        if free.is_empty() {
            let out = match enclose(store, n, bits)? {
                Enclosed::Bounds(e) => closed(e.lo, e.hi),
                _ => whole(),
            };
            done.insert(n, out);
            continue;
        }
        if free.iter().any(|s| !b.contains_key(s)) {
            done.insert(n, whole());
            continue;
        }
        let get = |done: &BTreeMap<ExprId, XRange>, c: ExprId| done.get(&c).cloned().unwrap_or_else(whole);
        let ctx = &mut store.ctx;
        let out = match node {
            Node::Symbol(name) => b.get(&name).cloned().unwrap_or_else(whole),
            Node::Add(args) => {
                let mut acc = get(&done, args[0]);
                for &a in &args[1..] {
                    acc = add(ctx, &acc, &get(&done, a), bits)?;
                }
                acc
            }
            Node::Mul(args) => {
                let mut acc = get(&done, args[0]);
                for &a in &args[1..] {
                    acc = mul(ctx, &acc, &get(&done, a), bits)?;
                }
                acc
            }
            Node::Pow { base, exponent } => {
                let e = store.number_value(exponent).cloned();
                match e {
                    Some(e) if store.free_symbols(&[exponent])?.is_empty() => {
                        let ctx = &mut store.ctx;
                        let base_range = get(&done, base);
                        if e.den.is_one() {
                            pow_int(ctx, &base_range, &e.num, bits)?
                        } else {
                            match e.den.to_u64() {
                                Some(q) if q < (1u64 << 53) => {
                                    let r = root(ctx, &base_range, q, bits)?;
                                    pow_int(ctx, &r, &e.num, bits)?
                                }
                                _ => whole(),
                            }
                        }
                    }
                    _ => whole(),
                }
            }
            Node::Apply { func, arg } => apply(ctx, func, &get(&done, arg), bits)?,
            _ => whole(),
        };
        done.insert(n, out);
    }
    Ok(done)
}
