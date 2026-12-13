// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Certified isolated real zeros (port of `core/numeric/isolated.ts`, W0C-1 PORT3): the unique zero of f in one
//! variable x on a rational interval [lo, hi], proven by
//! - definedness: every domain-sensitive kernel argument stays strictly inside its domain on [lo, hi] (log and even
//!   roots: > 0; negative and fractional powers, |u|: ≠ 0; asin/acos: in (−1, 1); tan: cos u ≠ 0; W₀: > −1/e; W₋₁:
//!   in (−1/e, 0)), so f is defined and differentiable there;
//! - a sign change: f(lo) and f(hi) have exact, opposite signs;
//! - strict monotonicity: the certified range of f′ excludes 0 with the sign of the change.
//!
//! Ranges are coarse on wide intervals, so [lo, hi] is subdivided (at midpoints) until every part is proven; an exact
//! failure at a midpoint refutes at once. Subdivision runs under the budget only.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_add, r_compare, r_divide, rational};
use crate::core::composition::derivative::derivative;
use crate::core::composition::range::{XRange, excludes_zero, range_of};
use crate::core::execution::{Code, Ctx, EqError, Res};
use crate::core::representation::enclosure::{Bounds, Enclosed, enclose, minus_inverse_e};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::real_order::real_sign;
use crate::core::representation::relation::Op;

const BITS: u64 = 64;

fn fail<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::VerificationFailed,
        reason,
    })
}

fn int(ctx: &mut Ctx, n: i64) -> Res<Rational> {
    rational(ctx, BigInt::from(n), BigInt::ONE)
}

fn closed(lo: &Rational, hi: &Rational) -> XRange {
    XRange {
        lo: Some(lo.clone()),
        hi: Some(hi.clone()),
        lo_open: false,
        hi_open: false,
    }
}

/// What a kernel argument must satisfy on the interval (`Need['test']`) and at an exact point (`Need['at']`).
#[derive(Clone, Debug)]
enum NeedKind {
    /// > 0 (log, even roots).
    Positive,
    /// ≠ 0 (|u|, odd roots and negative powers, tan's cosine).
    Nonzero,
    /// In (−1, 1) (asin, acos).
    Inside(Rational, Rational),
    /// > −1/e (W₀); the enclosure of −1/e is kept.
    Lambert(Bounds),
    /// In (−1/e, 0) (W₋₁).
    LambertMinusOne(Bounds),
}

/// A kernel condition of f in x: the argument and the open set it must stay in.
#[derive(Clone, Debug)]
pub struct Need {
    /// The kernel's argument.
    pub arg: ExprId,
    kind: NeedKind,
}

fn positive(r: &XRange) -> Option<bool> {
    if r.lo
        .as_ref()
        .is_some_and(|lo| lo.num.is_positive() || (lo.num.is_zero() && r.lo_open))
    {
        return Some(true);
    }
    if r.hi.as_ref().is_some_and(|hi| !hi.num.is_positive()) {
        return Some(false);
    }
    None
}

impl Need {
    /// On an interval: true (holds throughout), false (fails throughout) or `None` (undecided).
    pub fn test(&self, ctx: &mut Ctx, r: &XRange) -> Res<Option<bool>> {
        Ok(match &self.kind {
            NeedKind::Positive => positive(r),
            NeedKind::Nonzero => excludes_zero(r).then_some(true),
            NeedKind::Inside(lo, hi) => {
                if let (Some(rl), Some(rh)) = (&r.lo, &r.hi)
                    && r_compare(ctx, rl, lo)? == Ordering::Greater
                    && r_compare(ctx, rh, hi)? == Ordering::Less
                {
                    Some(true)
                } else {
                    let below = match &r.hi {
                        Some(rh) => r_compare(ctx, rh, lo)? != Ordering::Greater,
                        None => false,
                    };
                    let above = !below
                        && match &r.lo {
                            Some(rl) => r_compare(ctx, rl, hi)? != Ordering::Less,
                            None => false,
                        };
                    (below || above).then_some(false)
                }
            }
            NeedKind::Lambert(e) => match &r.lo {
                Some(lo) if r_compare(ctx, lo, &e.hi)? == Ordering::Greater => Some(true),
                _ => None,
            },
            NeedKind::LambertMinusOne(e) => match (&r.lo, &r.hi) {
                (Some(lo), Some(hi)) if r_compare(ctx, lo, &e.hi)? == Ordering::Greater && hi.num.is_negative() => {
                    Some(true)
                }
                _ => None,
            },
        })
    }

    /// At an exact point, given the argument's value `v` there and its sign `s`.
    pub fn at(&self, store: &mut ExpressionStore, s: i8, v: ExprId) -> Res<bool> {
        Ok(match &self.kind {
            NeedKind::Positive => s > 0,
            NeedKind::Nonzero => s != 0,
            NeedKind::Inside(..) => {
                let one = store.integer(1)?;
                let below = store.sub(v, one)?;
                if real_sign(store, below)? >= 0 {
                    return Ok(false);
                }
                let one = store.integer(1)?;
                let above = store.add(&[v, one])?;
                real_sign(store, above)? > 0
            }
            NeedKind::Lambert(_) => above_minus_inverse_e(store, v)?,
            NeedKind::LambertMinusOne(_) => s < 0 && above_minus_inverse_e(store, v)?,
        })
    }
}

fn above_minus_inverse_e(store: &mut ExpressionStore, v: ExprId) -> Res<bool> {
    let minus_one = store.integer(-1)?;
    let e = store.exp(minus_one)?;
    let s = store.add(&[v, e])?;
    Ok(real_sign(store, s)? > 0)
}

/// The domain conditions of f's kernels in any of the variables `xs` (`domainNeeds`).
pub fn domain_needs(store: &mut ExpressionStore, f: ExprId, xs: &[&str]) -> Res<Vec<Need>> {
    let mut out = Vec::new();
    let e = minus_inverse_e(&mut store.ctx, BITS)?;
    for n in store.postorder(&[f])? {
        if !store.free_symbols(&[n])?.iter().any(|s| xs.contains(&s.as_str())) {
            continue;
        }
        match store.node(n).clone() {
            Node::Pow { base, exponent } => {
                let Some(q) = store.number_value(exponent).cloned() else {
                    continue;
                };
                if q.den.is_one() && !q.num.is_negative() {
                    continue;
                }
                let even = q.den.is_even();
                out.push(Need {
                    arg: base,
                    kind: if even { NeedKind::Positive } else { NeedKind::Nonzero },
                });
            }
            Node::Apply { func, arg: u } => match func {
                Func::Log => out.push(Need {
                    arg: u,
                    kind: NeedKind::Positive,
                }),
                Func::Abs => out.push(Need {
                    arg: u,
                    kind: NeedKind::Nonzero,
                }),
                Func::Asin | Func::Acos => {
                    let one = int(&mut store.ctx, 1)?;
                    let minus = int(&mut store.ctx, -1)?;
                    out.push(Need {
                        arg: u,
                        kind: NeedKind::Inside(minus, one),
                    });
                }
                Func::Tan => {
                    let c = store.cos(u)?;
                    out.push(Need {
                        arg: c,
                        kind: NeedKind::Nonzero,
                    });
                }
                Func::Lambertw => out.push(Need {
                    arg: u,
                    kind: NeedKind::Lambert(e.clone()),
                }),
                Func::Lambertwm1 => out.push(Need {
                    arg: u,
                    kind: NeedKind::LambertMinusOne(e.clone()),
                }),
                _ => {}
            },
            _ => {}
        }
    }
    Ok(out)
}

/// The value of `f` at a rational point (x replaced).
pub fn at(store: &mut ExpressionStore, f: ExprId, x: &str, p: &Rational) -> Res<ExprId> {
    let v = store.number(p.clone())?;
    let mut m = BTreeMap::new();
    m.insert(x.to_string(), v);
    store.substitute(f, &m)
}

/// Whether every condition holds at the exact point `p` (`holdsAt`, stopping at the first that fails).
fn holds_at(store: &mut ExpressionStore, conditions: &[Need], x: &str, p: &Rational) -> Res<bool> {
    for c in conditions {
        let v = at(store, c.arg, x, p)?;
        let s = real_sign(store, v)?;
        if !c.at(store, s, v)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Checks the certificate of an isolated zero of `f` in `x` on [lo, hi]; the sign of f at lo. A failed check is a
/// typed `verification-failed` refutation (`certifyIsolated`).
pub fn certify_isolated(store: &mut ExpressionStore, f: ExprId, x: &str, lo: &Rational, hi: &Rational) -> Res<i8> {
    if r_compare(&mut store.ctx, lo, hi)? != Ordering::Less {
        return fail("an isolating interval needs lo < hi");
    }
    if store.free_symbols(&[f])?.iter().any(|s| s != x) {
        return fail("an isolated zero has one variable");
    }
    let conditions = domain_needs(store, f, &[x])?;
    let Some(df) = derivative(store, f, x)? else {
        return fail("the expression has no derivative here");
    };
    if !holds_at(store, &conditions, x, lo)? || !holds_at(store, &conditions, x, hi)? {
        return fail("the expression is not defined at an end of the interval");
    }
    let v = at(store, f, x, lo)?;
    let s_lo = real_sign(store, v)?;
    let v = at(store, f, x, hi)?;
    let s_hi = real_sign(store, v)?;
    if s_lo == 0 || s_hi == 0 || s_lo == s_hi {
        return fail("no sign change on the interval");
    }
    let dir = s_hi;
    let mut pieces = vec![(lo.clone(), hi.clone())];
    while let Some((p_lo, p_hi)) = pieces.pop() {
        store.ctx.tick(1)?;
        let b = closed(&p_lo, &p_hi);
        let mut open = false;
        for c in &conditions {
            let r = range_of(store, c.arg, x, &b, BITS)?;
            match c.test(&mut store.ctx, &r)? {
                Some(false) => return fail("the expression is not defined on the interval"),
                None => open = true,
                Some(true) => {}
            }
        }
        if !open {
            let d = range_of(store, df, x, &b, BITS)?;
            if excludes_zero(&d) {
                let up = d.lo.as_ref().is_some_and(|l| !l.num.is_negative());
                if (if up { 1 } else { -1 }) != dir {
                    return fail("the expression is monotone the wrong way");
                }
                continue;
            }
        }
        let s = r_add(&mut store.ctx, &p_lo, &p_hi)?;
        let two = int(&mut store.ctx, 2)?;
        let m = r_divide(&mut store.ctx, &s, &two)?;
        if !holds_at(store, &conditions, x, &m)? {
            return fail("the expression is not defined on the interval");
        }
        let v = at(store, df, x, &m)?;
        if real_sign(store, v)? != dir {
            return fail("the expression is not strictly monotone on the interval");
        }
        pieces.push((p_lo, m.clone()));
        pieces.push((m, p_hi));
    }
    Ok(s_lo)
}

/// An end of the interval while the zero is located: still the exact point, or a rational inside.
enum End {
    Exact(ExprId),
    Q(Rational),
}

/// The zero of `f` between the exact points `a` < `b` (number-only expressions), where f is defined and strictly
/// monotone on [a, b] with sign `sa` at a and −sa at b: an isolated zero on rational ends inside (a, b), or the
/// rational itself when an inner point is the zero (`isolateZero`).
pub fn isolate_zero(store: &mut ExpressionStore, f: ExprId, x: &str, a: ExprId, b: ExprId, sa: i8) -> Res<ExprId> {
    let mut left = End::Exact(a);
    let mut right = End::Exact(b);
    let bounds = |store: &mut ExpressionStore, v: &End, bits: u64| -> Res<Bounds> {
        match v {
            End::Q(q) => Ok(Bounds {
                lo: q.clone(),
                hi: q.clone(),
            }),
            End::Exact(id) => match enclose(store, *id, bits)? {
                Enclosed::Bounds(e) => Ok(e),
                _ => fail("an end of the interval cannot be enclosed"),
            },
        }
    };
    while matches!(left, End::Exact(_)) || matches!(right, End::Exact(_)) {
        store.ctx.tick(1)?;
        let mut bits = BITS;
        let p = loop {
            store.ctx.tick(1)?;
            let l = bounds(store, &left, bits)?.hi;
            let r = bounds(store, &right, bits)?.lo;
            if r_compare(&mut store.ctx, &l, &r)? == Ordering::Less {
                let s = r_add(&mut store.ctx, &l, &r)?;
                let two = int(&mut store.ctx, 2)?;
                break r_divide(&mut store.ctx, &s, &two)?;
            }
            bits *= 2;
        };
        let v = at(store, f, x, &p)?;
        let s = real_sign(store, v)?;
        if s == 0 {
            return store.number(p);
        }
        if s == sa {
            left = End::Q(p);
        } else {
            right = End::Q(p);
        }
    }
    let (End::Q(lo), End::Q(hi)) = (left, right) else {
        return fail("an end of the interval cannot be enclosed");
    };
    store.isolated(f, x, lo, hi, sa)
}

/// A range row: an order relation d < 0 or d ≤ 0 with d = a·x + b (a a nonzero number, b constant) bounds x on one
/// side: x < −b/a when a > 0, x > −b/a when a < 0 (`rangeBound`): the side and the bound.
pub fn range_bound(
    store: &mut ExpressionStore,
    lhs: ExprId,
    rhs: ExprId,
    op: Op,
    x: &str,
) -> Res<Option<(i8, ExprId)>> {
    if op != Op::Lt && op != Op::Le {
        return Ok(None);
    }
    let d = store.sub(lhs, rhs)?;
    let dd = derivative(store, d, x)?;
    let a = dd.and_then(|dd| store.number_value(dd).cloned());
    let Some(a) = a.filter(|a| !a.num.is_zero()) else {
        return Ok(None);
    };
    let an = store.number(a.clone())?;
    let xs = store.symbol(x)?;
    let ax = store.mul(&[an, xs])?;
    let b = store.sub(d, ax)?;
    if !store.free_symbols(&[b])?.is_empty() {
        return Ok(None);
    }
    let side = if a.num.is_positive() { 1 } else { -1 };
    let nb = store.neg(b)?;
    let an = store.number(a)?;
    Ok(Some((side, store.div(nb, an)?)))
}
