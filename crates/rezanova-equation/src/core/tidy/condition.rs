// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A shorter form of a condition on the letters (EQUATION-TIDY2 part 1). The condition's expression is read as a number
//! times irreducible factors (functions and roots count as letters of their own), and
//! - the number goes, with its sign; a condition between numbers is decided;
//! - a factor that the other conditions show to be not zero goes from "= 0" and "≠ 0", and one whose sign they show goes
//!   from "> 0" and "≥ 0", turning them around when it is negative;
//! - what is left is written multiplied out or as a product, whichever is shorter; on a tie multiplied out.
//!
//! It replaces TIDY1's step 2 (`parameters/tidy.rs`) for the answer that is shown.

use std::collections::BTreeMap;

use crate::core::algebra::factor_multivariate::factor_capped;
use crate::core::cad::recursive::{from_mpoly, to_expression as written};
use crate::core::execution::Res;
use crate::core::parameters::mpoly::{MPoly, fraction_of, is_zero, negate, to_expression};
use crate::core::parameters::prover::all_hold;
use crate::core::parameters::signs::expression_of;
use crate::core::parameters::surd::Under;
use crate::core::parameters::verify::Values;
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::relation::{Condition, ConditionKind};
use crate::core::tidy::length::length;
use crate::core::tidy::value::{opened, shorter_value};

/// What became of a condition.
#[derive(Clone, Copy, Debug)]
pub enum Tidied {
    /// It holds wherever the others do.
    Always,
    /// It cannot hold beside the others.
    Never,
    /// This form of it.
    Is(Condition),
}

/// `c` in a shorter form beside the other conditions of its case (`case`).
pub fn shorter_condition(store: &mut ExpressionStore, c: &Condition, case: &Under) -> Res<Tidied> {
    if c.kind == ConditionKind::InDomain {
        return Ok(Tidied::Is(*c));
    }
    let whole = expression_of(store, c)?;
    let whole = opened(store, &[whole])?;
    let alone = stands_alone(store, whole)?;
    let mut e = shorter_value(store, whole, case)?;
    if alone && !stands_alone(store, e)? {
        e = whole;
    }
    if store.free_symbols(&[e])?.is_empty() {
        let now = of_kind(store, c.kind, e)?;
        return Ok(match all_hold(store, &[now], &Values::new(), case.domain)? {
            Some(true) => Tidied::Always,
            Some(false) => Tidied::Never,
            None => Tidied::Is(*c),
        });
    }
    let plain = if e == whole { *c } else { of_kind(store, c.kind, e)? };
    let size = length(store, e)?;
    let Some(read) = Factors::of(store, e)? else {
        return Ok(Tidied::Is(plain));
    };
    let ordered = matches!(c.kind, ConditionKind::Positive | ConditionKind::Nonnegative);
    let mut negative = read.negative;
    let mut above = Vec::new();
    let mut below = Vec::new();
    for (f, power) in read.factors {
        // Asked about as what its names stand for.
        let real = store.substitute(f, &read.back)?;
        let square = ordered && power % 2 == 0;
        let known = if ordered && !square {
            sign(store, real, case)?
        } else if case.is(store, ConditionKind::Nonzero, real)? {
            Some(1)
        } else {
            None
        };
        match known {
            Some(s) => negative ^= s < 0 && power % 2 != 0,
            // Under "= 0" and "≠ 0" a power is its base; under an order it is its base or its square.
            None if power > 0 => above.push((f, if ordered { 2 - power % 2 } else { 1 })),
            None => below.push((f, if ordered { 2 + power % 2 } else { 1 })),
        }
    }
    if above.is_empty() && below.is_empty() {
        return Ok(match c.kind {
            ConditionKind::Equal => Tidied::Never,
            ConditionKind::Nonzero | ConditionKind::NotEqual => Tidied::Always,
            _ if negative => Tidied::Never,
            _ => Tidied::Always,
        });
    }
    // The shortest; on a tie the first, which is multiplied out. "= 0" and "≠ 0" may also be turned around, and then the
    // same polynomial takes the same form in every case.
    let mut best: Option<(u64, ExprId)> = None;
    let turns = if ordered { vec![negative] } else { vec![false, true] };
    for place in 0..2 {
        for turned in &turns {
            let Some(&new) = forms(store, &above, &below, *turned)?.get(place) else {
                continue;
            };
            let new = store.substitute(new, &read.back)?;
            let n = length(store, new)?;
            if best.is_none_or(|(m, _)| n < m) {
                best = Some((n, new));
            }
        }
    }
    let Some((n, new)) = best else {
        return Ok(Tidied::Is(plain));
    };
    // A form that is neither multiplied out nor a product may be shorter still: I − g(cv + b²).
    let keep = size < n || size == n && multiplied_out(store, e)? || alone && !stands_alone(store, new)?;
    Ok(Tidied::Is(if keep { plain } else { of_kind(store, c.kind, new)? }))
}

/// Whether no sum stands inside a product or a power.
fn multiplied_out(store: &mut ExpressionStore, e: ExprId) -> Res<bool> {
    let terms = match store.node(e).clone() {
        Node::Add(terms) => terms,
        _ => vec![e],
    };
    for t in terms {
        let factors = match store.node(t).clone() {
            Node::Mul(factors) => factors,
            _ => vec![t],
        };
        for f in factors {
            let base = match store.node(f).clone() {
                Node::Pow { base, .. } => base,
                _ => f,
            };
            if matches!(store.node(base), Node::Add(_)) {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// Whether a letter stands alone in the sum `e`, so that the condition is solved for it: c in c − 2√b/a.
fn stands_alone(store: &mut ExpressionStore, e: ExprId) -> Res<bool> {
    let terms = match store.node(e).clone() {
        Node::Add(terms) => terms,
        _ => vec![e],
    };
    for (i, t) in terms.iter().enumerate() {
        let (c, rest) = store.split_coefficient(*t)?;
        let unit = c.den.is_one() && c.num.abs().is_one();
        let Node::Symbol(name) = store.node(rest).clone() else {
            continue;
        };
        let others: Vec<ExprId> = terms
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, t)| *t)
            .collect();
        if unit && !store.free_symbols(&others)?.contains(&name) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// e compared with zero.
fn of_kind(store: &mut ExpressionStore, kind: ConditionKind, e: ExprId) -> Res<Condition> {
    Ok(match kind {
        ConditionKind::Equal | ConditionKind::NotEqual => Condition::binary(kind, e, store.integer(0)?),
        _ => Condition::unary(kind, e),
    })
}

/// The sign of `f`, where the case shows it.
fn sign(store: &mut ExpressionStore, f: ExprId, case: &Under) -> Res<Option<i8>> {
    Ok(if case.is(store, ConditionKind::Positive, f)? {
        Some(1)
    } else if case.negative(store, f)? {
        Some(-1)
    } else {
        None
    })
}

type Powers = [(ExprId, i64)];

/// The product multiplied out and as it is, in this order; with `negative`, of the opposite sign.
fn forms(store: &mut ExpressionStore, above: &Powers, below: &Powers, negative: bool) -> Res<Vec<ExprId>> {
    let product = |s: &mut ExpressionStore, list: &Powers| -> Res<ExprId> {
        let mut factors = Vec::with_capacity(list.len());
        for (f, p) in list {
            let p = s.integer(*p)?;
            factors.push(s.pow(*f, p)?);
        }
        s.mul(&factors)
    };
    let (top, bottom) = (product(store, above)?, product(store, below)?);
    let mut out = Vec::new();
    let vars = store.free_symbols(&[top])?;
    if let Some(f) = fraction_of(store, top, &vars)? {
        let p = if negative {
            negate(&mut store.ctx, &f.num)?
        } else {
            f.num
        };
        let open = to_expression(store, &p)?;
        out.push(store.div(open, bottom)?);
    }
    if !negative {
        out.push(store.div(top, bottom)?);
        return Ok(out);
    }
    // −(a − b)·c = (b − a)·c: the sign goes into the factor where it costs least.
    let mut least: Option<(u64, ExprId)> = None;
    for (i, (f, p)) in above.iter().enumerate().filter(|(_, (_, p))| p % 2 != 0) {
        let vars = store.free_symbols(&[*f])?;
        let Some(r) = fraction_of(store, *f, &vars)? else {
            continue;
        };
        let turned = negate(&mut store.ctx, &r.num)?;
        let turned = to_expression(store, &turned)?;
        let mut list = above.to_vec();
        list[i] = (turned, *p);
        let top = product(store, &list)?;
        let whole = store.div(top, bottom)?;
        let n = length(store, whole)?;
        if least.is_none_or(|(m, _)| n < m) {
            least = Some((n, whole));
        }
    }
    out.extend(least.map(|(_, e)| e));
    Ok(out)
}

/// An expression as ± a positive number · ∏ factorᵢ^powerᵢ, a power below zero standing below the fraction line.
struct Factors {
    negative: bool,
    factors: Vec<(ExprId, i64)>,
    /// What the names in the factors stand for.
    back: BTreeMap<String, ExprId>,
}

impl Factors {
    /// `None` where the expression is not factored within the cap, or is zero.
    fn of(store: &mut ExpressionStore, e: ExprId) -> Res<Option<Factors>> {
        let (open, back) = named(store, e)?;
        let mut vars = store.free_symbols(&[open])?;
        // The names come first, so that the sign of a factor is that of its first letter: a − √b, not √b − a.
        vars.sort_by(|a, b| b.cmp(a));
        let Some(f) = fraction_of(store, open, &vars)? else {
            return Ok(None);
        };
        if is_zero(&f.num) {
            return Ok(None);
        }
        let mut out = Factors {
            negative: false,
            factors: Vec::new(),
            back,
        };
        for (p, side) in [(&f.num, 1), (&f.den, -1)] {
            if !out.take(store, p, side, &vars)? {
                return Ok(None);
            }
        }
        Ok(Some(out))
    }

    fn take(&mut self, store: &mut ExpressionStore, p: &MPoly, side: i64, vars: &[String]) -> Res<bool> {
        let n = vars.len();
        let levels: Vec<usize> = (1..=n).collect();
        let r = from_mpoly(&mut store.ctx, p, &levels, n)?;
        let Some(found) = factor_capped(&mut store.ctx, &r, n)? else {
            return Ok(false);
        };
        self.negative ^= found.unit.is_negative();
        for (g, m) in found.factors {
            self.factors.push((written(store, &g, n, vars)?, side * m as i64));
        }
        Ok(true)
    }
}

/// `e` with every function, root and constant in it named by a letter no one can type, and what the names stand for.
fn named(store: &mut ExpressionStore, e: ExprId) -> Res<(ExprId, BTreeMap<String, ExprId>)> {
    let mut by: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    let mut back = BTreeMap::new();
    let mut open = vec![e];
    let mut seen = std::collections::BTreeSet::new();
    while let Some(n) = open.pop() {
        store.ctx.tick(1)?;
        if !seen.insert(n) {
            continue;
        }
        match store.node(n).clone() {
            Node::Number(_) | Node::Symbol(_) => {}
            Node::Add(args) | Node::Mul(args) => open.extend(args),
            Node::Pow { base, exponent } if store.number_value(exponent).is_some_and(|q| q.den.is_one()) => {
                open.push(base);
            }
            _ => {
                let name = format!("ᛏ{}", back.len());
                by.insert(n, store.symbol(&name)?);
                back.insert(name, n);
            }
        }
    }
    Ok((store.replace(e, &by)?, back))
}
