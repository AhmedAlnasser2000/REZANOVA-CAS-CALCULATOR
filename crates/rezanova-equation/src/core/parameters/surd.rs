// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Values with square roots of the letters, as they stand under a case's conditions (EQUATION-CHECK1 part 3,
//! `docs/architecture/equation/check1-spec.md` §6). A claimed solution such as (−b + √(b² − 4ac))/(2a) is read as a
//! rational function of the letters and of one new name g for each root, with g² the root's radicand. It is zero when
//! every coefficient of the products of the g's is zero, as a polynomial or because the case's conditions make it so.
//!
//! All of it is for values that exist: a proof asks [`Under::defined`] first.

use std::cell::RefCell;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::execution::Res;
use crate::core::insertion::InsertionMap;
use crate::core::parameters::mpoly::{MPoly, add, coefficients_in, fraction_of, is_zero, multiply, to_expression};
use crate::core::parameters::prover::{Implied, implies, needs};
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::relation::{Condition, ConditionKind, Domain};

/// The most roots one value may have.
const ROOTS: usize = 3;

/// A case's conditions, and what they imply.
pub struct Under<'a> {
    conditions: &'a [Condition],
    /// ℝ or ℂ.
    pub domain: Domain,
    /// The letters of the problem.
    pub letters: &'a [String],
    known: RefCell<BTreeMap<(u8, u32), bool>>,
}

impl<'a> Under<'a> {
    /// The questions asked under `conditions`.
    pub fn new(conditions: &'a [Condition], domain: Domain, letters: &'a [String]) -> Under<'a> {
        Under {
            conditions,
            domain,
            letters,
            known: RefCell::new(BTreeMap::new()),
        }
    }

    /// Whether `e` compares with zero as `kind` says, defined, wherever the conditions hold.
    pub fn is(&self, store: &mut ExpressionStore, kind: ConditionKind, e: ExprId) -> Res<bool> {
        if let Some(q) = store.number_value(e) {
            return Ok(match kind {
                ConditionKind::Positive => q.num.is_positive(),
                ConditionKind::Nonnegative => !q.num.is_negative(),
                ConditionKind::Nonzero | ConditionKind::NotEqual => !q.num.is_zero(),
                ConditionKind::Equal => q.num.is_zero(),
                ConditionKind::InDomain => true,
            });
        }
        let key = (kind as u8, e.0);
        if let Some(&known) = self.known.borrow().get(&key) {
            return Ok(known);
        }
        let c = match kind {
            ConditionKind::Equal | ConditionKind::NotEqual => Condition::binary(kind, e, store.integer(0)?),
            _ => Condition::unary(kind, e),
        };
        let yes = matches!(implies(store, self.conditions, &c, self.domain)?, Implied::Yes);
        self.known.borrow_mut().insert(key, yes);
        Ok(yes)
    }

    /// Whether `e` < 0 wherever the conditions hold.
    pub fn negative(&self, store: &mut ExpressionStore, e: ExprId) -> Res<bool> {
        let minus = store.neg(e)?;
        self.is(store, ConditionKind::Positive, minus)
    }

    /// Whether `e` is defined wherever the conditions hold (`Some(true)`), nowhere there (`Some(false)`), or neither
    /// is shown.
    pub fn defined(&self, store: &mut ExpressionStore, e: ExprId) -> Res<Option<bool>> {
        let Some(list) = needs(store, e, self.domain)? else {
            return Ok(None);
        };
        let mut all = true;
        for c in list {
            if self.is(store, c.kind, c.expr)? {
                continue;
            }
            all = false;
            let never = match c.kind {
                ConditionKind::Nonzero => self.is(store, ConditionKind::Equal, c.expr)?,
                ConditionKind::Nonnegative => self.negative(store, c.expr)?,
                _ => {
                    let minus = store.neg(c.expr)?;
                    self.is(store, ConditionKind::Nonnegative, minus)?
                }
            };
            if never {
                return Ok(Some(false));
            }
        }
        Ok(all.then_some(true))
    }

    /// Whether the value `e` is zero wherever the conditions hold. `false` proves nothing.
    pub fn zero(&self, store: &mut ExpressionStore, e: ExprId) -> Res<bool> {
        let Some(v) = Value::of(store, e, self.letters, None)? else {
            return Ok(false);
        };
        v.vanishes(store, self)
    }

    /// Whether the value `e` is not zero wherever the conditions hold. `false` proves nothing.
    pub fn nonzero(&self, store: &mut ExpressionStore, e: ExprId) -> Res<bool> {
        let Some(v) = Value::of(store, e, self.letters, None)? else {
            return Ok(false);
        };
        v.never_vanishes(store, self)
    }

    /// Whether the value `e` > 0 wherever the conditions hold. `false` proves nothing.
    pub fn positive(&self, store: &mut ExpressionStore, e: ExprId) -> Res<bool> {
        let Some(v) = Value::of(store, e, self.letters, None)? else {
            return Ok(false);
        };
        v.is_positive(store, self)
    }
}

/// A value where it is defined: a positive multiple of a sum over sets m of roots of `parts[m]` times those roots. The
/// parts are polynomials in the letters, and in one further name where the value has one.
pub struct Value {
    parts: Vec<MPoly>,
    /// The radicands, by the bit of m.
    radicands: Vec<ExprId>,
    /// The index of the further name in the parts, if there is one.
    named: Option<usize>,
}

/// The further name: a letter no one can type.
const NAMED: &str = "ᛚ";

impl Value {
    /// `e` read as a value; `named` is a subexpression that stands for itself. `None` for a root inside a root, a
    /// power that is not a half, a function, or more than [`ROOTS`] roots.
    pub fn of(store: &mut ExpressionStore, e: ExprId, letters: &[String], named: Option<ExprId>) -> Res<Option<Value>> {
        let mut by: BTreeMap<ExprId, ExprId> = BTreeMap::new();
        let mut radicands: Vec<ExprId> = Vec::new();
        for n in store.postorder(&[e])? {
            if Some(n) == named {
                by.insert(n, store.symbol(NAMED)?);
                continue;
            }
            let Node::Pow { base, exponent } = store.node(n).clone() else {
                continue;
            };
            let Some(q) = store.number_value(exponent).cloned() else {
                return Ok(None);
            };
            if q.den.is_one() {
                continue;
            }
            if q.den != BigInt::from(2u64) || radicands.iter().any(|r| *r != base) && radicands.len() == ROOTS {
                return Ok(None);
            }
            let i = match radicands.iter().position(|r| *r == base) {
                Some(i) => i,
                None => {
                    radicands.push(base);
                    radicands.len() - 1
                }
            };
            let g = store.symbol(&root_name(i))?;
            let k = store.integer(q.num)?;
            by.insert(n, store.pow(g, k)?);
        }
        let opened = store.replace(e, &by)?;
        let mut vars = letters.to_vec();
        if named.is_some() {
            vars.push(NAMED.to_string());
        }
        let first = vars.len();
        vars.extend((0..radicands.len()).map(root_name));
        let Some(f) = fraction_of(store, opened, &vars)? else {
            return Ok(None);
        };
        // n/d as n·d, a positive multiple of it.
        let mut parts = vec![multiply(&mut store.ctx, &f.num, &f.den)?];
        for (i, r) in radicands.iter().enumerate() {
            let Some(r) = fraction_of(store, *r, &vars)? else {
                return Ok(None);
            };
            // g^(2j) = (n/d)^j, over the common positive denominator d^most, `most` even.
            let half = |p: &MPoly| coefficients_in(p, first + i).len().saturating_sub(1) / 2;
            let most = parts.iter().map(half).max().unwrap_or(0).next_multiple_of(2);
            let mut next = Vec::with_capacity(parts.len() * 2);
            for odd in 0..2 {
                for p in &parts {
                    let mut sum = MPoly {
                        vars: vars.clone(),
                        terms: InsertionMap::new(),
                    };
                    let coefficients = coefficients_in(p, first + i);
                    for (j, c) in coefficients.iter().skip(odd).step_by(2).enumerate() {
                        let mut t = c.clone();
                        for k in 0..most {
                            t = multiply(&mut store.ctx, &t, if k < j { &r.num } else { &r.den })?;
                        }
                        sum = add(&mut store.ctx, &sum, &t)?;
                    }
                    next.push(sum);
                }
            }
            parts = next;
        }
        Ok(Some(Value {
            parts,
            radicands,
            named: named.map(|_| letters.len()),
        }))
    }

    /// Whether it is zero wherever the conditions hold: every part is, or a root beside it.
    pub fn vanishes(&self, store: &mut ExpressionStore, case: &Under) -> Res<bool> {
        for (m, p) in self.parts.iter().enumerate() {
            let list = match self.named {
                Some(i) => coefficients_in(p, i),
                None => vec![p.clone()],
            };
            for c in list {
                if is_zero(&c) {
                    continue;
                }
                let e = to_expression(store, &c)?;
                if case.is(store, ConditionKind::Equal, e)? {
                    continue;
                }
                let mut root = false;
                for (i, r) in self.radicands.iter().enumerate() {
                    root = root || m >> i & 1 == 1 && case.is(store, ConditionKind::Equal, *r)?;
                }
                if !root {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// The parts that are not the zero polynomial, as expressions, with their sets of roots; `None` with a further
    /// name.
    fn used(&self, store: &mut ExpressionStore) -> Res<Option<Vec<(usize, ExprId)>>> {
        if self.named.is_some() {
            return Ok(None);
        }
        let mut out = Vec::new();
        for (m, p) in self.parts.iter().enumerate() {
            if !is_zero(p) {
                out.push((m, to_expression(store, p)?));
            }
        }
        Ok(Some(out))
    }

    /// Whether every root of the set m is not zero.
    fn roots_nonzero(&self, store: &mut ExpressionStore, m: usize, case: &Under) -> Res<bool> {
        for (i, r) in self.radicands.iter().enumerate() {
            if m >> i & 1 == 1 && !case.is(store, ConditionKind::Nonzero, *r)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn never_vanishes(&self, store: &mut ExpressionStore, case: &Under) -> Res<bool> {
        match self.used(store)?.as_deref() {
            Some([(m, c)]) => Ok(case.is(store, ConditionKind::Nonzero, *c)? && self.roots_nonzero(store, *m, case)?),
            // a + b·g with a² − b²·g² ≠ 0.
            Some([(0, a), (m, b)]) => {
                let two = store.integer(2)?;
                let a2 = store.pow(*a, two)?;
                let mut t = vec![store.integer(-1)?, store.pow(*b, two)?];
                t.extend(
                    (0..self.radicands.len())
                        .filter(|i| m >> i & 1 == 1)
                        .map(|i| self.radicands[i]),
                );
                let b2 = store.mul(&t)?;
                let norm = store.add(&[a2, b2])?;
                case.is(store, ConditionKind::Nonzero, norm)
            }
            _ => Ok(false),
        }
    }

    /// One part only: the real roots beside it are not negative.
    fn is_positive(&self, store: &mut ExpressionStore, case: &Under) -> Res<bool> {
        match self.used(store)?.as_deref() {
            Some([(m, c)]) => Ok(case.is(store, ConditionKind::Positive, *c)? && self.roots_nonzero(store, *m, case)?),
            _ => Ok(false),
        }
    }
}

/// The name of root number i: a letter no one can type.
fn root_name(i: usize) -> String {
    format!("ᚱ{i}")
}
