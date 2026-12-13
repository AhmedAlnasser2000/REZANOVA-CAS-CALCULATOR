// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Box contraction for systems (port of `core/numeric/contract.ts`, W0C-1 PORT4).
//!
//! HC4 revise: for one equation f = 0 over a box, a forward pass computes every node's certified range
//! (`range_nodes`), then a backward pass intersects each node with what f = 0 forces on it, down to the variables:
//! a sum's term is the target minus the other terms, a product's factor the target over the other factors (when
//! they exclude 0), x = t^(1/n) for integer powers (both signs for even n), u = log t under exp, u = exp t under log.
//! Other kernels (sin, cos, atan, …) pass the whole line back, which is sound. Every step keeps every point where f
//! can vanish, so the contracted box holds every zero of f in the box; an empty intersection proves there is none.
//!
//! The mean-value form f(m) + Σ ∂ᵢf(X)·(Xᵢ − mᵢ) encloses f on a bounded box more tightly than the natural range
//! when the box is small; exclusion tests intersect both.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_add, r_compare, r_multiply, r_subtract, rational};
use crate::core::composition::range::{
    XRange, add, apply, excludes_zero, inverse, mul, negate, range_nodes, range_over_box, root, round_down, whole,
};
use crate::core::execution::{Ctx, Res};
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};

/// A box: a range per variable.
pub type BoxMap = BTreeMap<String, XRange>;

fn int(ctx: &mut Ctx, n: i64) -> Res<Rational> {
    rational(ctx, BigInt::from(n), BigInt::ONE)
}

/// The intersection of two ranges, or `None` when empty (`intersect`).
pub fn intersect(ctx: &mut Ctx, a: &XRange, b: &XRange) -> Res<Option<XRange>> {
    let (lo, lo_open) = match (&a.lo, &b.lo) {
        (None, _) => (b.lo.clone(), b.lo_open),
        (_, None) => (a.lo.clone(), a.lo_open),
        (Some(al), Some(bl)) => {
            if r_compare(ctx, al, bl)? == Ordering::Greater {
                (a.lo.clone(), a.lo_open)
            } else if r_compare(ctx, al, bl)? == Ordering::Less {
                (b.lo.clone(), b.lo_open)
            } else {
                (a.lo.clone(), a.lo_open || b.lo_open)
            }
        }
    };
    let (hi, hi_open) = match (&a.hi, &b.hi) {
        (None, _) => (b.hi.clone(), b.hi_open),
        (_, None) => (a.hi.clone(), a.hi_open),
        (Some(ah), Some(bh)) => {
            if r_compare(ctx, ah, bh)? == Ordering::Less {
                (a.hi.clone(), a.hi_open)
            } else if r_compare(ctx, ah, bh)? == Ordering::Greater {
                (b.hi.clone(), b.hi_open)
            } else {
                (a.hi.clone(), a.hi_open || b.hi_open)
            }
        }
    };
    if let (Some(l), Some(h)) = (&lo, &hi) {
        let c = r_compare(ctx, l, h)?;
        if c == Ordering::Greater || (c == Ordering::Equal && (lo_open || hi_open)) {
            return Ok(None);
        }
    }
    Ok(Some(XRange {
        lo_open: lo.is_none() || lo_open,
        hi_open: hi.is_none() || hi_open,
        lo,
        hi,
    }))
}

/// An empty intersection on the way down: f has no zero in the box.
struct Empty;

enum Step {
    Empty,
    Err(crate::core::execution::EqError),
}

impl From<crate::core::execution::EqError> for Step {
    fn from(e: crate::core::execution::EqError) -> Step {
        Step::Err(e)
    }
}

impl From<Empty> for Step {
    fn from(_: Empty) -> Step {
        Step::Empty
    }
}

/// HC4 revise of `bx` by f = 0; `None` when f has no zero in the box (`contract`).
pub fn contract(store: &mut ExpressionStore, f: ExprId, bx: &BoxMap, bits: u64) -> Res<Option<BoxMap>> {
    let forward = range_nodes(store, &[f], bx, bits)?;
    let mut target: BTreeMap<ExprId, XRange> = BTreeMap::new();
    let mut out = bx.clone();
    match revise(store, f, bx, bits, &forward, &mut target, &mut out) {
        Ok(()) => Ok(Some(out)),
        Err(Step::Empty) => Ok(None),
        Err(Step::Err(e)) => Err(e),
    }
}

fn narrow(
    ctx: &mut Ctx,
    forward: &BTreeMap<ExprId, XRange>,
    target: &mut BTreeMap<ExprId, XRange>,
    n: ExprId,
    r: &XRange,
) -> Result<(), Step> {
    let cur = target.get(&n).unwrap_or(&forward[&n]).clone();
    let Some(next) = intersect(ctx, &cur, r)? else {
        return Err(Empty.into());
    };
    target.insert(n, next);
    Ok(())
}

fn live(store: &mut ExpressionStore, c: ExprId, bx: &BoxMap) -> Res<bool> {
    Ok(store.free_symbols(&[c])?.iter().any(|v| bx.contains_key(v)))
}

fn revise(
    store: &mut ExpressionStore,
    f: ExprId,
    bx: &BoxMap,
    bits: u64,
    forward: &BTreeMap<ExprId, XRange>,
    target: &mut BTreeMap<ExprId, XRange>,
    out: &mut BoxMap,
) -> Result<(), Step> {
    let zero = {
        let lo = int(&mut store.ctx, 0)?;
        let hi = int(&mut store.ctx, 0)?;
        XRange {
            lo: Some(lo),
            hi: Some(hi),
            lo_open: false,
            hi_open: false,
        }
    };
    narrow(&mut store.ctx, forward, target, f, &zero)?;
    let mut order = store.postorder(&[f])?;
    order.reverse();
    for n in order {
        store.ctx.tick(1)?;
        let Some(t) = target.get(&n).cloned() else {
            continue;
        };
        if store.free_symbols(&[n])?.iter().all(|s| !bx.contains_key(s)) {
            continue;
        }
        let current = |target: &BTreeMap<ExprId, XRange>, c: ExprId| target.get(&c).unwrap_or(&forward[&c]).clone();
        match store.node(n).clone() {
            Node::Symbol(name) => {
                let Some(next) = intersect(&mut store.ctx, &out[&name], &t)? else {
                    return Err(Empty.into());
                };
                out.insert(name, next);
            }
            Node::Add(args) => {
                for (i, &a) in args.iter().enumerate() {
                    if !live(store, a, bx)? {
                        continue;
                    }
                    let mut others: Option<XRange> = None;
                    for (j, &o) in args.iter().enumerate() {
                        if j == i {
                            continue;
                        }
                        let r = current(target, o);
                        others = Some(match others {
                            None => r,
                            Some(p) => add(&mut store.ctx, &p, &r, bits)?,
                        });
                    }
                    let others = others.expect("a sum has two terms or more");
                    let neg = negate(&mut store.ctx, &others)?;
                    let r = add(&mut store.ctx, &t, &neg, bits)?;
                    narrow(&mut store.ctx, forward, target, a, &r)?;
                }
            }
            Node::Mul(args) => {
                for (i, &a) in args.iter().enumerate() {
                    if !live(store, a, bx)? {
                        continue;
                    }
                    let mut others: Option<XRange> = None;
                    for (j, &o) in args.iter().enumerate() {
                        if j == i {
                            continue;
                        }
                        let r = current(target, o);
                        others = Some(match others {
                            None => r,
                            Some(p) => mul(&mut store.ctx, &p, &r, bits)?,
                        });
                    }
                    let others = others.expect("a product has two factors or more");
                    if excludes_zero(&others) {
                        let inv = inverse(&mut store.ctx, &others, bits)?;
                        let r = mul(&mut store.ctx, &t, &inv, bits)?;
                        narrow(&mut store.ctx, forward, target, a, &r)?;
                    }
                }
            }
            Node::Pow { base, exponent } => {
                let Some(e) = store.number_value(exponent).cloned() else {
                    continue;
                };
                if !e.den.is_one() || e.num.is_zero() || !store.free_symbols(&[exponent])?.is_empty() {
                    continue;
                }
                let mut s = t.clone();
                let mut k = e.num.clone();
                if k.is_negative() {
                    if !excludes_zero(&s) {
                        continue;
                    }
                    s = inverse(&mut store.ctx, &s, bits)?;
                    k = -k;
                }
                let Some(k) = k.to_u64().filter(|&k| k <= 9_007_199_254_740_991) else {
                    continue;
                };
                if k % 2 == 1 {
                    let r = root(&mut store.ctx, &s, k, bits)?;
                    narrow(&mut store.ctx, forward, target, base, &r)?;
                    continue;
                }
                let lo = int(&mut store.ctx, 0)?;
                let half = XRange {
                    lo: Some(lo),
                    hi: None,
                    lo_open: false,
                    hi_open: true,
                };
                let Some(nonneg) = intersect(&mut store.ctx, &s, &half)? else {
                    return Err(Empty.into());
                };
                let r = root(&mut store.ctx, &nonneg, k, bits)?;
                let b = current(target, base);
                let above = XRange {
                    hi: None,
                    hi_open: true,
                    ..b.clone()
                };
                let below = XRange {
                    lo: None,
                    lo_open: true,
                    ..b.clone()
                };
                if excludes_zero(&above) {
                    narrow(&mut store.ctx, forward, target, base, &r)?;
                } else if excludes_zero(&below) {
                    let nr = negate(&mut store.ctx, &r)?;
                    narrow(&mut store.ctx, forward, target, base, &nr)?;
                } else {
                    let both = match &r.hi {
                        None => whole(),
                        Some(h) => {
                            let z = int(&mut store.ctx, 0)?;
                            let d = r_subtract(&mut store.ctx, &z, h)?;
                            XRange {
                                lo: Some(round_down(&mut store.ctx, &d, bits)?),
                                hi: Some(h.clone()),
                                lo_open: false,
                                hi_open: false,
                            }
                        }
                    };
                    narrow(&mut store.ctx, forward, target, base, &both)?;
                }
            }
            Node::Apply { func: Func::Exp, arg } => {
                let lo = int(&mut store.ctx, 0)?;
                let positive = XRange {
                    lo: Some(lo),
                    hi: None,
                    lo_open: true,
                    hi_open: true,
                };
                let Some(p) = intersect(&mut store.ctx, &t, &positive)? else {
                    return Err(Empty.into());
                };
                let r = apply(&mut store.ctx, Func::Log, &p, bits)?;
                narrow(&mut store.ctx, forward, target, arg, &r)?;
            }
            Node::Apply { func: Func::Log, arg } => {
                let r = apply(&mut store.ctx, Func::Exp, &t, bits)?;
                narrow(&mut store.ctx, forward, target, arg, &r)?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// Whether `a` is narrower than `b` by a useful margin: a tenth of b's width, or a newly finite end (`shrank`).
fn shrank(ctx: &mut Ctx, a: &XRange, b: &XRange) -> Res<bool> {
    if a.lo.is_some() != b.lo.is_some() || a.hi.is_some() != b.hi.is_some() {
        return Ok(true);
    }
    let (Some(al), Some(ah), Some(bl), Some(bh)) = (&a.lo, &a.hi, &b.lo, &b.hi) else {
        // Half-bounded: the finite end moved.
        if let (Some(al), Some(bl)) = (&a.lo, &b.lo)
            && r_compare(ctx, al, bl)? != Ordering::Equal
        {
            return Ok(true);
        }
        if let (Some(ah), Some(bh)) = (&a.hi, &b.hi) {
            return Ok(r_compare(ctx, ah, bh)? != Ordering::Equal);
        }
        return Ok(false);
    };
    let wa = r_subtract(ctx, ah, al)?;
    let wb = r_subtract(ctx, bh, bl)?;
    let ten = int(ctx, 10)?;
    let a10 = r_multiply(ctx, &wa, &ten)?;
    let nine = int(ctx, 9)?;
    let b9 = r_multiply(ctx, &wb, &nine)?;
    Ok(r_compare(ctx, &a10, &b9)? == Ordering::Less)
}

/// HC4 over every equation, repeated while some variable shrinks usefully; `None` when the box has no zero
/// (`contractSystem`). `order` is the box's insertion order in TypeScript (the variables').
pub fn contract_system(
    store: &mut ExpressionStore,
    fs: &[ExprId],
    bx: &BoxMap,
    order: &[String],
    bits: u64,
) -> Res<Option<BoxMap>> {
    let mut cur = bx.clone();
    let mut changed = true;
    while changed {
        store.ctx.tick(1)?;
        changed = false;
        for &f in fs {
            let Some(next) = contract(store, f, &cur, bits)? else {
                return Ok(None);
            };
            for v in order {
                if shrank(&mut store.ctx, &next[v], &cur[v])? {
                    changed = true;
                }
            }
            cur = next;
        }
    }
    Ok(Some(cur))
}

/// The midpoint of a bounded box, in the variables' order (`midpoint`).
pub fn midpoint(ctx: &mut Ctx, bx: &BoxMap, order: &[String]) -> Res<BTreeMap<String, Rational>> {
    let half = rational(ctx, BigInt::ONE, BigInt::from(2))?;
    let mut out = BTreeMap::new();
    for v in order {
        let r = &bx[v];
        let s = r_add(ctx, r.lo.as_ref().expect("bounded"), r.hi.as_ref().expect("bounded"))?;
        out.insert(v.clone(), r_multiply(ctx, &s, &half)?);
    }
    Ok(out)
}

/// The mean-value enclosure of f on a bounded box, intersected with the natural range (`meanValueRange`).
pub fn mean_value_range(
    store: &mut ExpressionStore,
    f: ExprId,
    gradient: &[ExprId],
    vars: &[String],
    bx: &BoxMap,
    bits: u64,
) -> Res<XRange> {
    let natural = range_over_box(store, f, bx, bits)?;
    if vars
        .iter()
        .any(|v| bx.get(v).is_none_or(|r| r.lo.is_none() || r.hi.is_none()))
    {
        return Ok(natural);
    }
    let m = midpoint(&mut store.ctx, bx, vars)?;
    let mut at = BTreeMap::new();
    for v in vars {
        let c = store.number(m[v].clone())?;
        at.insert(v.clone(), c);
    }
    let s = store.substitute(f, &at)?;
    let Enclosed::Bounds(fm) = enclose(store, s, bits)? else {
        return Ok(natural);
    };
    let mut r = XRange {
        lo: Some(fm.lo),
        hi: Some(fm.hi),
        lo_open: false,
        hi_open: false,
    };
    for (i, v) in vars.iter().enumerate() {
        let g = range_over_box(store, gradient[i], bx, bits)?;
        let x = &bx[v];
        let c = &m[v];
        let ctx = &mut store.ctx;
        let lo = r_subtract(ctx, x.lo.as_ref().expect("bounded"), c)?;
        let hi = r_subtract(ctx, x.hi.as_ref().expect("bounded"), c)?;
        let dx = XRange {
            lo: Some(lo),
            hi: Some(hi),
            lo_open: false,
            hi_open: false,
        };
        let p = mul(ctx, &g, &dx, bits)?;
        r = add(ctx, &r, &p, bits)?;
    }
    Ok(intersect(&mut store.ctx, &natural, &r)?.unwrap_or(natural))
}
