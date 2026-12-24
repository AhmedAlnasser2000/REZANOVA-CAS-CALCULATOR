// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A difference between an answer and the unfolding, shown at exact values with proven bounds (EQUATION-TIDY2 part 3).
//! Digits never decide here: where the bounds leave a doubt, nothing is said.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::Rational;
use crate::core::execution::Res;
use crate::core::periodic::rectangular::complex_bounds;
use crate::core::representation::enclosure::{Bounds, Enclosed, enclose};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::Domain;
use crate::core::unfold::conditions::{Whole, required};
use crate::core::unfold::families::{Family, K, at_k, order, to_float};
use crate::core::unfold::real::unfold;

/// Bits of the bounds.
const BITS: u64 = 256;
/// k is tried from −WINDOW to WINDOW.
const WINDOW: i64 = 3;

/// The equation e = 0 in x, at exact values of its letters.
pub struct At<'a> {
    /// e.
    pub e: ExprId,
    /// x.
    pub x: &'a str,
    /// The letters.
    pub letters: &'a BTreeMap<String, ExprId>,
    /// ℝ or ℂ.
    pub domain: Domain,
}

impl At<'_> {
    /// Whether x = v is shown to be no solution: e is not zero there, or has no value.
    fn fails(&self, store: &mut ExpressionStore, v: ExprId) -> Res<bool> {
        let e = store.substitute(self.e, self.letters)?;
        let e = store.substitute(e, &BTreeMap::from([(self.x.to_string(), v)]))?;
        let apart = |b: &Bounds| b.lo.num.is_positive() || b.hi.num.is_negative();
        if self.domain != Domain::Real {
            let found = complex_bounds(store, e, BITS)?;
            return Ok(found.is_some_and(|(re, im)| apart(&re) || apart(&im)));
        }
        Ok(match enclose(store, e, BITS)? {
            Enclosed::Bounds(b) => apart(&b),
            Enclosed::Undefined(_) => true,
            _ => false,
        })
    }

    /// The first values of `f` at the letters.
    fn values(&self, store: &mut ExpressionStore, f: &Family) -> Res<Vec<ExprId>> {
        let Some(v) = f.value() else {
            return Ok(Vec::new());
        };
        let v = store.substitute(v, self.letters)?;
        let mut out = Vec::new();
        match &f.whole {
            None => out.push(v),
            Some(whole) => {
                for k in order(WINDOW).filter(|k| whole.has(*k)) {
                    out.push(at_k(store, v, k)?);
                }
            }
        }
        // √(−2π) is no value over ℝ, right or wrong.
        let mut there = Vec::with_capacity(out.len());
        for v in out {
            let known = if self.domain == Domain::Real {
                matches!(enclose(store, v, BITS)?, Enclosed::Bounds(_))
            } else {
                complex_bounds(store, v, BITS)?.is_some()
            };
            if known {
                there.push(v);
            }
        }
        Ok(there)
    }

    /// A value of the answer that does not solve the problem.
    pub fn too_many(&self, store: &mut ExpressionStore, answer: &[Family]) -> Res<Option<ExprId>> {
        for f in answer {
            for v in self.values(store, f)? {
                if self.fails(store, v)? {
                    return Ok(Some(v));
                }
            }
        }
        Ok(None)
    }

    /// A value of the unfolding that the answer does not have.
    pub fn missing(&self, store: &mut ExpressionStore, found: &[Family], answer: &[Family]) -> Res<Option<ExprId>> {
        for f in found {
            'values: for v in self.values(store, f)? {
                if self.fails(store, v)? {
                    continue;
                }
                for g in answer {
                    let g = g.map(store, &mut |s, e| s.substitute(e, self.letters))?;
                    if !absent(store, v, &g)? {
                        continue 'values;
                    }
                }
                return Ok(Some(v));
            }
        }
        Ok(None)
    }
}

/// The sign of a real number where its bounds show one.
fn sign(store: &mut ExpressionStore, e: ExprId) -> Res<Option<i8>> {
    Ok(match enclose(store, e, BITS)? {
        Enclosed::Bounds(b) if b.lo.num.is_positive() => Some(1),
        Enclosed::Bounds(b) if b.hi.num.is_negative() => Some(-1),
        _ => None,
    })
}

/// Whether the real number v is shown to lie outside the family, for every k.
fn absent(store: &mut ExpressionStore, v: ExprId, g: &Family) -> Res<bool> {
    let Some(value) = g.value() else {
        if g.whole.is_some() {
            return Ok(false);
        }
        for (end, side) in [(g.lo, -1), (g.hi, 1)] {
            let Some(end) = end else { continue };
            let d = store.sub(v, end)?;
            if sign(store, d)? == Some(side) {
                return Ok(true);
            }
        }
        return Ok(false);
    };
    let e = store.sub(value, v)?;
    let Some(whole) = &g.whole else {
        return Ok(sign(store, e)?.is_some());
    };
    // g(k) = v is unfolded for k itself: every real k with this value comes out.
    let Some(needs) = required(store, e, Domain::Real)? else {
        return Ok(false);
    };
    let Some(branches) = unfold(store, e, needs, K)? else {
        return Ok(false);
    };
    for b in branches {
        let (Some(k), true) = (b.value, b.whole.is_empty()) else {
            return Ok(false);
        };
        match enclose(store, k, BITS)? {
            Enclosed::Undefined(_) => {}
            Enclosed::Bounds(b) if !may_hold(&b, whole) => {}
            _ => return Ok(false),
        }
    }
    Ok(true)
}

/// Whether one of the whole numbers may lie within the bounds.
fn may_hold(b: &Bounds, whole: &Whole) -> bool {
    let near = to_float(&b.lo).round();
    if !near.is_finite() || near.abs() > 1e15 {
        return true;
    }
    let n = near as i64;
    let below = |a: i64, q: &Rational| &q.den * &BigInt::from(a) < q.num;
    let above = |a: i64, q: &Rational| q.num < &q.den * &BigInt::from(a);
    // Only n can be within narrow bounds.
    if !(below(n - 1, &b.lo) && above(n + 1, &b.hi)) {
        return true;
    }
    whole.has(n) && !below(n, &b.lo) && !above(n, &b.hi)
}
