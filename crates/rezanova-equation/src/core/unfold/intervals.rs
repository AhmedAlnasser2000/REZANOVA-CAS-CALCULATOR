// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! An inequality over ℝ in one unknown and without letters, unfolded from the outside in (EQUATION-TIDY2 part 3,
//! `docs/architecture/equation/tidy2-spec.md` §5). The problem says that an expression lies in an interval J. The
//! expression is a chain of layers: a number added, a number multiplied, a power, a root or a function. For each layer
//! the values whose image lies in J are known exactly, as intervals again, and with every whole number k where the layer
//! repeats. A layer that has no value somewhere has no such values there, so nothing else needs to be asked.
//!
//! Pieces that share an end which belongs to both are one interval: sin u > 1/2 holds on (π/6, 5π/6).

use crate::core::execution::Res;
use crate::core::parameters::prover::above_zero;
use crate::core::parameters::same_cases::same_value;
use crate::core::representation::angles::expand_deep;
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::real_order::real_sign;
use crate::core::representation::relation::{Condition, ConditionKind, Domain, Op};
use crate::core::unfold::conditions::{Whole, required};
use crate::core::unfold::families::{Family, K, at_k};
use crate::core::unfold::real::angle;
use crate::core::unfold::shape::{Ratio, atoms, holds, is_zero, ratio};

/// The most intervals and families of them.
const PARTS: usize = 64;

/// One layer of an expression around the next one, w.
#[derive(Clone, Copy, Debug)]
enum Layer {
    /// w + b.
    Shift(ExprId),
    /// a·w with a number a ≠ 0.
    Scale(ExprId),
    /// w to a power, by the exponent.
    Power(ExprId),
    /// f(w).
    Function(Func),
}

/// Every x for which `lhs` compares with `rhs` as `op` says. `None` where a layer is not in the table, or a bound on k
/// is not decided.
pub fn unfold(store: &mut ExpressionStore, lhs: ExprId, op: Op, rhs: ExprId, x: &str) -> Res<Option<Vec<Family>>> {
    let e = store.sub(lhs, rhs)?;
    if required(store, e, Domain::Real)?.is_none() || store.free_symbols(&[e])?.iter().any(|n| n != x) {
        return Ok(None);
    }
    let zero = store.integer(0)?;
    let below = |closed| Family {
        lo: None,
        hi: Some(zero),
        closed: (false, closed),
        whole: None,
    };
    let above = |closed| Family {
        lo: Some(zero),
        hi: None,
        closed: (closed, false),
        whole: None,
    };
    let mut sets = match op {
        Op::Lt => vec![below(false)],
        Op::Le => vec![below(true)],
        Op::Gt => vec![above(false)],
        Op::Ge => vec![above(true)],
        Op::Ne => vec![below(false), above(false)],
        Op::Eq => vec![Family::values(zero, None)],
    };
    let mut u = e;
    loop {
        store.ctx.tick(1)?;
        if let Node::Symbol(name) = store.node(u)
            && name == x
        {
            return Ok(Some(sets));
        }
        let Some((layers, inner)) = peel(store, u, x)? else {
            return Ok(None);
        };
        for layer in layers {
            let mut next = Vec::new();
            for j in sets {
                let Some(more) = before(store, layer, j)? else {
                    return Ok(None);
                };
                next.extend(more);
            }
            sets = one_by_one(store, next)?;
            if sets.len() > PARTS {
                return Ok(None);
            }
        }
        u = inner;
    }
}

/// The families with finitely many k as single intervals.
fn one_by_one(store: &mut ExpressionStore, sets: Vec<Family>) -> Res<Vec<Family>> {
    let mut out = Vec::with_capacity(sets.len());
    for f in sets {
        let Some(list) = f.whole.as_ref().and_then(Whole::list) else {
            out.push(f);
            continue;
        };
        for k in list {
            let mut one = f.map(store, &mut |s, e| at_k(s, e, k))?;
            one.whole = None;
            out.push(one);
        }
    }
    Ok(out)
}

/// The outermost layers of `u` and what they stand around.
fn peel(store: &mut ExpressionStore, u: ExprId, x: &str) -> Res<Option<(Vec<Layer>, ExprId)>> {
    match store.node(u).clone() {
        Node::Apply { func, arg } => return Ok(Some((vec![Layer::Function(func)], arg))),
        Node::Pow { base, exponent } if store.number_value(exponent).is_some() => {
            return Ok(Some((vec![Layer::Power(exponent)], base)));
        }
        Node::Add(parts) | Node::Mul(parts) => {
            let (mut with, mut without) = (Vec::new(), Vec::new());
            for p in parts {
                let side = if holds(store, p, x)? { &mut with } else { &mut without };
                side.push(p);
            }
            if let [one] = with.as_slice()
                && !without.is_empty()
            {
                let layer = if matches!(store.node(u), Node::Add(_)) {
                    Layer::Shift(store.add(&without)?)
                } else {
                    Layer::Scale(store.mul(&without)?)
                };
                return Ok(Some((vec![layer], *one)));
            }
        }
        _ => return Ok(None),
    }
    // A square or a quotient in one inner expression t.
    let list: Vec<ExprId> = atoms(store, u, x)?.into_iter().collect();
    let [t] = list.as_slice() else {
        return Ok(None);
    };
    let name = "ᚷ";
    let g = store.symbol(name)?;
    let e = store.replace(u, &[(*t, g)].into())?;
    let Some(r) = ratio(store, e, name)? else {
        return Ok(None);
    };
    if !undefined_alike(store, e, &r, name)? {
        return Ok(None);
    }
    let layers = match (r.num.as_slice(), r.den.as_slice()) {
        // (at² + bt + c)/d = (a/d)·(t + b/(2a))² + (c − b²/(4a))/d
        ([c, b, a], [d]) => {
            let two = store.integer(2)?;
            let twice = store.mul2(two, *a)?;
            let inner = store.div(*b, twice)?;
            let half = store.mul2(inner, *b)?;
            let half = store.div(half, two)?;
            let rest = store.sub(*c, half)?;
            vec![
                Layer::Shift(store.div(rest, *d)?),
                Layer::Scale(store.div(*a, *d)?),
                Layer::Power(two),
                Layer::Shift(inner),
            ]
        }
        // (at + b)/(ct + d) = a/c + ((bc − ad)/c)·(ct + d)⁻¹
        (num @ ([_] | [_, _]), [d, c]) => {
            let b = num[0];
            let a = match num.get(1) {
                Some(a) => *a,
                None => store.integer(0)?,
            };
            let (p, q) = (store.mul2(b, *c)?, store.mul2(a, *d)?);
            let top = store.sub(p, q)?;
            vec![
                Layer::Shift(store.div(a, *c)?),
                Layer::Scale(store.div(top, *c)?),
                Layer::Power(store.integer(-1)?),
                Layer::Shift(*d),
                Layer::Scale(*c),
            ]
        }
        ([b, a], [d]) => vec![Layer::Shift(store.div(*b, *d)?), Layer::Scale(store.div(*a, *d)?)],
        _ => return Ok(None),
    };
    Ok(Some((layers, *t)))
}

/// Whether the quotient `r` has no value wherever `e` has none: 1/(1 + 1/t) + 2/(t + 1) is (t + 2)/(t + 1), but not at
/// t = 0.
fn undefined_alike(store: &mut ExpressionStore, e: ExprId, r: &Ratio, t: &str) -> Res<bool> {
    let Some(list) = required(store, e, Domain::Real)? else {
        return Ok(false);
    };
    for c in list {
        // A divisor in t: it is zero only where its numerator is.
        let Some(divisor) = ratio(store, c.expr, t)? else {
            return Ok(false);
        };
        let same = match (divisor.num.as_slice(), r.den.as_slice()) {
            ([_], _) => true,
            ([p, q], [d, c]) => {
                let (left, right) = (store.mul2(*p, *c)?, store.mul2(*q, *d)?);
                let difference = store.sub(left, right)?;
                is_zero(store, difference)?
            }
            _ => false,
        };
        if !same {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The w for which the layer around w lies in `j`.
fn before(store: &mut ExpressionStore, layer: Layer, j: Family) -> Res<Option<Vec<Family>>> {
    match layer {
        Layer::Shift(b) => Ok(Some(vec![j.map(store, &mut |s, e| s.sub(e, b))?])),
        Layer::Scale(a) => {
            let sign = real_sign(store, a)?;
            if sign == 0 {
                return Ok(None);
            }
            let scaled = j.map(store, &mut |s, e| s.div(e, a))?;
            Ok(Some(vec![if sign > 0 { scaled } else { turned(scaled) }]))
        }
        Layer::Power(exponent) => before_power(store, exponent, j),
        Layer::Function(f) => before_function(store, f, j),
    }
}

/// The ends exchanged, for a falling map.
fn turned(j: Family) -> Family {
    Family {
        lo: j.hi,
        hi: j.lo,
        closed: (j.closed.1, j.closed.0),
        whole: j.whole,
    }
}

fn negated(store: &mut ExpressionStore, j: &Family) -> Res<Family> {
    Ok(turned(j.map(store, &mut |s, e| s.neg(e))?))
}

/// The family where e < 0, where e = 0 and where e > 0, for e in k or without it.
fn by_sign(store: &mut ExpressionStore, j: &Family, e: ExprId) -> Res<Option<[Option<Family>; 3]>> {
    // Multiplied out, a difference of two ends no longer holds the k that cancel.
    let e = expand_deep(store, e)?;
    if store.free_symbols(&[e])?.is_empty() {
        let mut out = [None, None, None];
        out[(real_sign(store, e)? + 1) as usize] = Some(j.clone());
        return Ok(Some(out));
    }
    // One sign for every k, as in e^(k²).
    if above_zero(store, e)? {
        return Ok(Some([None, None, Some(j.clone())]));
    }
    let minus = store.neg(e)?;
    if above_zero(store, minus)? {
        return Ok(Some([Some(j.clone()), None, None]));
    }
    let Some(whole) = &j.whole else {
        return Ok(None);
    };
    let (minus, zero) = (store.neg(e)?, store.integer(0)?);
    let mut out = [None, None, None];
    for (part, c) in out.iter_mut().zip([
        Condition::unary(ConditionKind::Positive, minus),
        Condition::binary(ConditionKind::Equal, e, zero),
        Condition::unary(ConditionKind::Positive, e),
    ]) {
        let mut some = whole.clone();
        if !some.cut(store, &c, K)? {
            return Ok(None);
        }
        if !some.is_empty() {
            *part = Some(Family {
                whole: Some(some),
                ..j.clone()
            });
        }
    }
    Ok(Some(out))
}

/// The part of `j`, which is not empty, above c, with c itself where `with` says so. The end is written as c wherever c is the end.
fn above(store: &mut ExpressionStore, j: Family, c: ExprId, with: bool) -> Res<Option<Vec<Family>>> {
    let mut out = Vec::new();
    let mut starts = Vec::new();
    match j.lo {
        None => starts.push(Family {
            lo: Some(c),
            closed: (with, j.closed.1),
            ..j
        }),
        Some(lo) => {
            let d = store.sub(lo, c)?;
            let Some([below, at, over]) = by_sign(store, &j, d)? else {
                return Ok(None);
            };
            // Nothing is cut off there.
            out.extend(over);
            for (part, closed) in [(below, with), (at, with && j.closed.0)] {
                if let Some(part) = part {
                    starts.push(Family {
                        lo: Some(c),
                        closed: (closed, part.closed.1),
                        ..part
                    });
                }
            }
        }
    }
    // Only where something is left.
    for f in starts {
        let (Some(lo), Some(hi)) = (f.lo, f.hi) else {
            out.push(f);
            continue;
        };
        let d = store.sub(hi, lo)?;
        let Some([_, point, wide]) = by_sign(store, &f, d)? else {
            return Ok(None);
        };
        out.extend(wide);
        if f.closed == (true, true) {
            out.extend(point.map(|p| Family { hi: p.lo, ..p }));
        }
    }
    Ok(Some(out))
}

/// The part of `j` below c.
fn below(store: &mut ExpressionStore, j: Family, c: ExprId, with: bool) -> Res<Option<Vec<Family>>> {
    let (j, minus) = (negated(store, &j)?, store.neg(c)?);
    let Some(list) = above(store, j, minus, with)? else {
        return Ok(None);
    };
    let mut out = Vec::with_capacity(list.len());
    for f in list {
        let at_c = f.lo == Some(minus);
        let mut f = negated(store, &f)?;
        if at_c {
            let point = f.lo == f.hi;
            f.hi = Some(c);
            if point {
                f.lo = Some(c);
            }
        }
        out.push(f);
    }
    Ok(Some(out))
}

/// The parts of `j` from a to b.
fn within(store: &mut ExpressionStore, j: Family, (a, b): (ExprId, ExprId), with: bool) -> Res<Option<Vec<Family>>> {
    let Some(list) = above(store, j, a, with)? else {
        return Ok(None);
    };
    let mut out = Vec::new();
    for f in list {
        let Some(more) = below(store, f, b, with)? else {
            return Ok(None);
        };
        out.extend(more);
    }
    Ok(Some(one_by_one(store, out)?))
}

fn before_power(store: &mut ExpressionStore, exponent: ExprId, j: Family) -> Res<Option<Vec<Family>>> {
    let Some(q) = store.number_value(exponent).cloned() else {
        return Ok(None);
    };
    let zero = store.integer(0)?;
    let one = store.integer(1)?;
    if q.num.is_zero() {
        return Ok(None);
    }
    if q.num.is_negative() {
        // w^(−s) in J is wˢ in 1/J, above and below 0.
        let positive = store.neg(exponent)?;
        let (Some(over), Some(under)) = (above(store, j.clone(), zero, false)?, below(store, j, zero, false)?) else {
            return Ok(None);
        };
        let mut out = Vec::new();
        for f in over.into_iter().chain(under) {
            let end = |s: &mut ExpressionStore, e: Option<ExprId>| -> Res<(Option<ExprId>, bool)> {
                Ok(match e {
                    // 1/±∞ = 0, which is not taken.
                    None => (Some(zero), true),
                    Some(e) if e == zero => (None, true),
                    Some(e) => (Some(s.div(one, e)?), false),
                })
            };
            let ((lo, open_lo), (hi, open_hi)) = (end(store, f.hi)?, end(store, f.lo)?);
            let g = Family {
                lo,
                hi,
                closed: (f.closed.1 && !open_lo, f.closed.0 && !open_hi),
                whole: f.whole,
            };
            let Some(more) = before_power(store, positive, g)? else {
                return Ok(None);
            };
            out.extend(more);
        }
        return Ok(Some(out));
    }
    if q.num.is_one() && q.den.is_one() {
        return Ok(Some(vec![j]));
    }
    let back = store.div(one, exponent)?;
    let mut raise = |s: &mut ExpressionStore, e: ExprId| if e == zero { Ok(zero) } else { s.pow(e, back) };
    if !q.num.is_even() && !q.den.is_even() {
        return Ok(Some(vec![j.map(store, &mut raise)?]));
    }
    // √w and w² take no value below 0.
    let Some(list) = above(store, j, zero, true)? else {
        return Ok(None);
    };
    let mut out = Vec::new();
    for f in list {
        let f = f.map(store, &mut raise)?;
        if q.den.is_even() {
            out.push(f);
        } else {
            out.extend(both_sides(store, f)?);
        }
    }
    Ok(Some(out))
}

/// The w with ∣w∣ in `j`, which lies above 0.
fn both_sides(store: &mut ExpressionStore, j: Family) -> Res<Vec<Family>> {
    let other = negated(store, &j)?;
    let zero = store.integer(0)?;
    if j.lo == Some(zero) && j.closed.0 {
        return Ok(vec![Family {
            lo: other.lo,
            closed: (j.closed.1, j.closed.1),
            ..j
        }]);
    }
    Ok(vec![j, other])
}

fn before_function(store: &mut ExpressionStore, f: Func, j: Family) -> Res<Option<Vec<Family>>> {
    let zero = store.integer(0)?;
    let one = store.integer(1)?;
    let minus_one = store.integer(-1)?;
    let two = store.integer(2)?;
    let pi = store.pi()?;
    let half = store.div(pi, two)?;
    let minus_half = store.neg(half)?;
    Ok(match f {
        Func::Exp => {
            let Some(list) = above(store, j, zero, false)? else {
                return Ok(None);
            };
            let mut out = Vec::new();
            for f in list {
                // ln 0 stands for −∞.
                let from = f.lo.filter(|e| *e != zero);
                let g = Family { lo: from, ..f };
                out.push(g.map(store, &mut |s, e| s.log(e))?);
            }
            Some(out)
        }
        Func::Log => {
            let endless = j.lo.is_none();
            let mut g = j.map(store, &mut |s, e| s.exp(e))?;
            if endless {
                g.lo = Some(zero);
                g.closed.0 = false;
            }
            Some(vec![g])
        }
        Func::Abs => {
            let Some(list) = above(store, j, zero, true)? else {
                return Ok(None);
            };
            let mut out = Vec::new();
            for f in list {
                out.extend(both_sides(store, f)?);
            }
            Some(out)
        }
        Func::Asin | Func::Acos => {
            let range = if f == Func::Asin {
                (minus_half, half)
            } else {
                (zero, pi)
            };
            let Some(list) = within(store, j, range, true)? else {
                return Ok(None);
            };
            let mut out = Vec::new();
            for g in list {
                let back = if f == Func::Asin { Func::Sin } else { Func::Cos };
                let g = g.map(store, &mut |s, e| s.apply(back, e))?;
                out.push(if f == Func::Asin { g } else { turned(g) });
            }
            Some(out)
        }
        Func::Atan => {
            let Some(list) = within(store, j, (minus_half, half), false)? else {
                return Ok(None);
            };
            let mut out = Vec::new();
            for g in list {
                // tan(±π/2) stands for ±∞.
                let g = Family {
                    lo: g.lo.filter(|e| *e != minus_half),
                    hi: g.hi.filter(|e| *e != half),
                    ..g
                };
                out.push(g.map(store, &mut |s, e| s.apply(Func::Tan, e))?);
            }
            Some(out)
        }
        Func::Sin | Func::Cos => {
            let Some(list) = within(store, j, (minus_one, one), true)? else {
                return Ok(None);
            };
            let mut out = Vec::new();
            for g in list {
                // Two whole numbers at once are not handled.
                let (None, Some(lo), Some(hi)) = (&g.whole, g.lo, g.hi) else {
                    return Ok(None);
                };
                let (from_bottom, to_top) = (lo == minus_one && g.closed.0, hi == one && g.closed.1);
                if from_bottom && to_top {
                    return Ok(Some(vec![Family::all()]));
                }
                let turn = store.mul2(two, pi)?;
                let inverse = if f == Func::Sin { Func::Asin } else { Func::Acos };
                let (a, b) = (angle(store, inverse, lo)?, angle(store, inverse, hi)?);
                // The rising piece from p to q, and the falling one from r to s: π − arcsin, or −arccos and arccos.
                let (p, q, r, s) = if f == Func::Sin {
                    (a, b, store.sub(pi, b)?, store.sub(pi, a)?)
                } else {
                    (store.neg(a)?, store.neg(b)?, b, a)
                };
                let (lo_in, hi_in) = g.closed;
                if to_top {
                    out.push(repeated(store, (p, s), (lo_in, lo_in), turn)?);
                } else if from_bottom {
                    let end = store.add2(q, turn)?;
                    out.push(repeated(store, (r, end), (hi_in, hi_in), turn)?);
                } else {
                    out.push(repeated(store, (p, q), (lo_in, hi_in), turn)?);
                    out.push(repeated(store, (r, s), (hi_in, lo_in), turn)?);
                }
            }
            Some(out)
        }
        Func::Tan => {
            if j.whole.is_some() {
                return Ok(None);
            }
            let lo = j.lo.map(|e| angle(store, Func::Atan, e)).transpose()?;
            let hi = j.hi.map(|e| angle(store, Func::Atan, e)).transpose()?;
            let ends = (lo.unwrap_or(minus_half), hi.unwrap_or(half));
            Some(vec![repeated(store, ends, j.closed, pi)?])
        }
        Func::Lambertw | Func::Lambertwm1 => None,
    })
}

/// The interval between the two ends, and all its copies `turn` apart.
fn repeated(
    store: &mut ExpressionStore,
    (lo, hi): (ExprId, ExprId),
    closed: (bool, bool),
    turn: ExprId,
) -> Res<Family> {
    let k = store.symbol(K)?;
    let by = store.mul2(k, turn)?;
    // One value is written once, so that it is seen as one.
    let point = closed == (true, true) && same_value(store, Domain::Real, &[], lo, hi)?;
    let hi = if point { lo } else { hi };
    let one = Family {
        lo: Some(lo),
        hi: Some(hi),
        closed,
        whole: Some(Whole::default()),
    };
    one.map(store, &mut |s, e| s.add2(e, by))
}
