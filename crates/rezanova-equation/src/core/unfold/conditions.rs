// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! What must hold for a problem to have a value, read from the problem as it stands and before any step; and the whole
//! numbers k at which a condition holds.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::execution::Res;
use crate::core::parameters::signs::expression_of;
use crate::core::representation::expression::{Constant, ExprId, ExpressionStore, Func, Node};
use crate::core::representation::real_order::real_sign;
use crate::core::representation::relation::{Condition, ConditionKind, Domain};
use crate::core::representation::solution_set::floor_exact;
use crate::core::unfold::shape::ratio;

/// Every condition under which `e` has a value: divisors, bases of negative powers, logarithms, even roots, tan,
/// arcsin and arccos. `None` where a part is not known here.
pub fn required(store: &mut ExpressionStore, e: ExprId, domain: Domain) -> Res<Option<Vec<Condition>>> {
    let real = domain == Domain::Real;
    let mut out: Vec<Condition> = Vec::new();
    for n in store.postorder(&[e])? {
        store.ctx.tick(1)?;
        match store.node(n).clone() {
            // Over ℝ the table does not read i.
            Node::Constant(Constant::I) if real => return Ok(None),
            Node::Number(_) | Node::Symbol(_) | Node::Constant(_) | Node::Add(_) | Node::Mul(_) => {}
            Node::Algebraic { .. } | Node::Isolated { .. } => {}
            Node::Pow { base, exponent } => {
                let Some(q) = store.number_value(exponent).cloned() else {
                    return Ok(None);
                };
                let even = real && q.den.is_even();
                match (q.num.is_negative(), even) {
                    (true, true) => out.push(Condition::unary(ConditionKind::Positive, base)),
                    (true, false) => out.push(Condition::unary(ConditionKind::Nonzero, base)),
                    (false, true) => out.push(Condition::unary(ConditionKind::Nonnegative, base)),
                    (false, false) => {}
                }
            }
            Node::Apply { func, arg } => match func {
                Func::Exp | Func::Sin | Func::Cos => {}
                Func::Abs | Func::Atan if real => {}
                Func::Log if real => out.push(Condition::unary(ConditionKind::Positive, arg)),
                Func::Log => out.push(Condition::unary(ConditionKind::Nonzero, arg)),
                Func::Tan => {
                    let c = store.cos(arg)?;
                    out.push(Condition::unary(ConditionKind::Nonzero, c));
                }
                Func::Asin | Func::Acos if real => {
                    let one = store.integer(1)?;
                    let (above, below) = (store.sub(one, arg)?, store.add2(one, arg)?);
                    out.push(Condition::unary(ConditionKind::Nonnegative, above));
                    out.push(Condition::unary(ConditionKind::Nonnegative, below));
                }
                _ => return Ok(None),
            },
            Node::IsolatedPoint { .. } => return Ok(None),
        }
    }
    out.dedup();
    Ok(Some(out))
}

/// `c` with `by` put in.
pub fn substituted(store: &mut ExpressionStore, c: &Condition, by: &BTreeMap<String, ExprId>) -> Res<Condition> {
    let e = store.substitute(c.expr, by)?;
    Ok(match c.other {
        Some(o) => {
            let o = store.substitute(o, by)?;
            Condition::binary(c.kind, e, o)
        }
        None => Condition::unary(c.kind, e),
    })
}

/// The whole numbers from `lo` to `hi` without `not`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Whole {
    /// The least, if there is one.
    pub lo: Option<i64>,
    /// The largest, if there is one.
    pub hi: Option<i64>,
    /// Those left out.
    pub not: Vec<i64>,
}

/// Numbers beyond this are not handled.
const FAR: i64 = 1 << 40;

fn small(n: &BigInt) -> Option<i64> {
    n.to_i64().filter(|n| n.abs() < FAR)
}

impl Whole {
    /// Whether k is one of them.
    pub fn has(&self, k: i64) -> bool {
        self.lo.is_none_or(|lo| k >= lo) && self.hi.is_none_or(|hi| k <= hi) && !self.not.contains(&k)
    }

    /// The largest number, by its size, at which anything changes.
    pub fn reach(&self) -> i64 {
        let ends = self.lo.iter().chain(&self.hi).chain(&self.not);
        ends.map(|n| n.abs()).max().unwrap_or(0)
    }

    /// Whether there is none.
    pub fn is_empty(&self) -> bool {
        matches!(self.list(), Some(list) if list.is_empty())
    }

    /// All of them, where they are finitely many and few.
    pub fn list(&self) -> Option<Vec<i64>> {
        let (lo, hi) = (self.lo?, self.hi?);
        (hi - lo < 200).then(|| (lo..=hi).filter(|k| self.has(*k)).collect())
    }

    /// Keeps the k where `c` holds. `false` where that is not decided here: `c` must compare (ak + b)/(ck + d) with
    /// zero, with real coefficients that hold no letter, and an order needs a = 0 or c = 0. Where ck + d = 0 there is no
    /// value, and `c` does not hold.
    pub fn cut(&mut self, store: &mut ExpressionStore, c: &Condition, k: &str) -> Res<bool> {
        let e = expression_of(store, c)?;
        let Some(r) = ratio(store, e, k)? else {
            return Ok(false);
        };
        let mut all = r.num.clone();
        all.extend(&r.den);
        if r.num.is_empty() || r.num.len() > 2 || r.den.len() > 2 || !store.free_symbols(&all)?.is_empty() {
            return Ok(false);
        }
        match (r.num.as_slice(), r.den.as_slice()) {
            ([b, a], [one]) => {
                // The sign of the quotient is that of (ak + b)·one.
                let (a, b) = (store.mul2(*a, *one)?, store.mul2(*b, *one)?);
                self.linear(store, c.kind, a, b)
            }
            (num, [d, slope]) => {
                // "Not shown to be zero" is not enough for a numerator without k.
                if num.len() == 1 && real_sign(store, num[0])? == 0 {
                    return Ok(false);
                }
                match c.kind {
                    ConditionKind::Nonzero | ConditionKind::NotEqual | ConditionKind::Equal => {
                        if let [b, a] = num {
                            if !self.linear(store, c.kind, *a, *b)? {
                                return Ok(false);
                            }
                        } else if c.kind == ConditionKind::Equal {
                            // A number that is not zero over ck + d.
                            (self.lo, self.hi) = (Some(0), Some(-1));
                        }
                        self.linear(store, ConditionKind::Nonzero, *slope, *d)
                    }
                    ConditionKind::Positive | ConditionKind::Nonnegative if num.len() == 1 => {
                        let (a, b) = (store.mul2(num[0], *slope)?, store.mul2(num[0], *d)?);
                        self.linear(store, ConditionKind::Positive, a, b)
                    }
                    _ => Ok(false),
                }
            }
            _ => Ok(false),
        }
    }

    /// Keeps the k where a·k + b compares with zero as `kind` says, for real numbers a ≠ 0 and b.
    fn linear(&mut self, store: &mut ExpressionStore, kind: ConditionKind, a: ExprId, b: ExprId) -> Res<bool> {
        let sign = real_sign(store, a)?;
        if sign == 0 {
            return Ok(false);
        }
        let rising = sign > 0;
        let t = store.div(b, a)?;
        let t = store.neg(t)?;
        let (floor, whole) = floor_exact(store, t)?;
        let Some(floor) = small(&floor) else {
            return Ok(false);
        };
        match kind {
            ConditionKind::Equal => {
                if whole {
                    self.above(floor);
                    self.below(floor);
                } else {
                    (self.lo, self.hi) = (Some(0), Some(-1));
                }
            }
            ConditionKind::NotEqual | ConditionKind::Nonzero => {
                if whole && !self.not.contains(&floor) {
                    self.not.push(floor);
                }
            }
            ConditionKind::Positive if rising => self.above(floor + 1),
            ConditionKind::Nonnegative if rising => self.above(if whole { floor } else { floor + 1 }),
            ConditionKind::Positive => self.below(if whole { floor - 1 } else { floor }),
            ConditionKind::Nonnegative => self.below(floor),
            ConditionKind::InDomain => return Ok(false),
        }
        Ok(true)
    }

    fn above(&mut self, lo: i64) {
        self.lo = Some(self.lo.map_or(lo, |a| a.max(lo)));
    }

    fn below(&mut self, hi: i64) {
        self.hi = Some(self.hi.map_or(hi, |a| a.min(hi)));
    }
}
