// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Whether a closed form is exactly zero (EQUATION-CHECK1, `docs/architecture/equation/check1-spec.md` §6 Part 7), for
//! the checker: ln((e⁴ + 1) − 1) − 4, 1 − W(1)·e^W(1), 7 − 10^(ln 7/ln 10). One-sided: "true" is exact, "false" means
//! only that no rule shows it. The steps are the exact ones of the sign of a real value (`real_order.rs`), which refines
//! without end when it recognizes nothing, and rules of its own:
//! - e^(n·W(u) + v) = (u/W(u))ⁿ·eᵛ for an integer n, on both branches, from W(u)·e^W(u) = u where an enclosure shows
//!   u ≠ 0;
//! - bᵛ = e^(v·ln b) for a positive number b;
//! - logarithms of numbers over one base of coprime numbers;
//! - |u| = ±u for a u whose sign an enclosure shows;
//! - ln(eᵘ) = u; ln W(u) = ln u − W(u) for u > 0; ln(u·v) = ln u + ln v and ln(uᵠ) = q·ln u for positive u, v;
//! - sin, cos and tan of ±arcsin u, ±arccos u or ±arctan u with a multiple of π/2 added, by the right triangle:
//!   sin(arcsin u) = u, cos(arcsin u) = √(1 − u²), and so on.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{igcd, iquot};
use crate::core::algebra::rational::Rational;
use crate::core::execution::Res;
use crate::core::generators::lattice::replace_subexpressions;
use crate::core::representation::angles::{angle_linear_is_zero, expand_deep};
use crate::core::representation::defined_folds::fold_defined;
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::expression::{Constant, ExprId, ExpressionStore, Func, Node};
use crate::core::representation::kernel_identity::kernel_identity_holds;
use crate::core::representation::log_zero::{algebraic_log_is_zero, log_combination_is_zero};

/// The precision at which a sign is read from an enclosure.
const SIGN_BITS: u64 = 64;
/// How often the rules are applied over each other.
const ROUNDS: usize = 4;

/// The sign of a number-only value from one enclosure; `None` when it does not show it.
fn sign_shown(store: &mut ExpressionStore, id: ExprId) -> Res<Option<i8>> {
    if !store.free_symbols(&[id])?.is_empty() {
        return Ok(None);
    }
    Ok(match enclose(store, id, SIGN_BITS)? {
        Enclosed::Bounds(b) if b.lo.num.is_positive() => Some(1),
        Enclosed::Bounds(b) if b.hi.num.is_negative() => Some(-1),
        _ => None,
    })
}

/// Whether the real, defined, number-only value `id` is shown to be exactly 0.
pub fn closed_form_is_zero(store: &mut ExpressionStore, id: ExprId) -> Res<bool> {
    // An enclosure without 0 settles it; the exact rules for angles are costly for π/180.
    if sign_shown(store, id)?.is_some() {
        return Ok(false);
    }
    let mut current = expand_deep(store, id)?;
    let mut positive = |s: &mut ExpressionStore, a: ExprId| -> Res<bool> { Ok(sign_shown(s, a)? == Some(1)) };
    for _ in 0..ROUNDS {
        store.ctx.tick(1)?;
        if store.number_value(current).is_some_and(|v| v.num.is_zero())
            || angle_linear_is_zero(store, current)? == Some(true)
            || algebraic_log_is_zero(store, current)? == Some(true)
            || log_combination_is_zero(store, current, &mut positive)? == Some(true)
        {
            return Ok(true);
        }
        let inverted = unfold_inverses(store, current)?;
        let next = fold_defined(store, inverted, &mut positive)?;
        if next == current {
            break;
        }
        current = next;
    }
    let current = common_logarithms(store, current)?;
    let zero = store.integer(0)?;
    Ok(kernel_identity_holds(store, current, zero)? == Some(true))
}

/// Every ln of a number by the logarithms of pairwise coprime numbers, which the products between them need:
/// ln 96 = 4·ln 2 + ln 6 is seen as 5·ln 2 + ln 3 beside ln 6 = ln 2 + ln 3.
fn common_logarithms(store: &mut ExpressionStore, id: ExprId) -> Res<ExprId> {
    let mut logs: Vec<(ExprId, Rational)> = Vec::new();
    for n in store.postorder(&[id])? {
        if let Node::Apply { func: Func::Log, arg } = store.node(n)
            && let Some(q) = store.number_value(*arg)
            && q.num.is_positive()
        {
            logs.push((n, q.clone()));
        }
    }
    if logs.len() < 2 {
        return Ok(id);
    }
    // A coprime base: a common factor of two members replaces them by the three parts.
    let mut base: Vec<BigInt> = Vec::new();
    let mut pending: Vec<BigInt> = logs.iter().flat_map(|(_, q)| [q.num.clone(), q.den.clone()]).collect();
    while let Some(a) = pending.pop() {
        store.ctx.tick(1)?;
        if a.is_one() || base.contains(&a) {
            continue;
        }
        let mut met = None;
        for (i, b) in base.iter().enumerate() {
            let g = igcd(&mut store.ctx, &a, b)?;
            if !g.is_one() {
                met = Some((i, g));
                break;
            }
        }
        match met {
            None => base.push(a),
            Some((i, g)) => {
                let b = base.swap_remove(i);
                pending.push(iquot(&mut store.ctx, &a, &g)?);
                pending.push(iquot(&mut store.ctx, &b, &g)?);
                pending.push(g);
            }
        }
    }
    let mut by: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    for (n, q) in logs {
        let mut terms = Vec::new();
        for b in &base {
            let mut e = 0i64;
            for (mut part, one) in [(q.num.clone(), 1), (q.den.clone(), -1)] {
                while (&part % b).is_zero() {
                    store.ctx.tick(1)?;
                    part = iquot(&mut store.ctx, &part, b)?;
                    e += one;
                }
            }
            if e != 0 {
                let (e, b) = (store.integer(e)?, store.integer(b.clone())?);
                let l = store.log(b)?;
                terms.push(store.mul(&[e, l])?);
            }
        }
        let sum = store.add(&terms)?;
        if sum != n {
            by.insert(n, sum);
        }
    }
    let e = replace_subexpressions(store, id, &by)?;
    expand_deep(store, e)
}

/// The module's own rules, at every level.
fn unfold_inverses(store: &mut ExpressionStore, id: ExprId) -> Res<ExprId> {
    let mut done: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    for n in store.postorder(&[id])? {
        store.ctx.tick(1)?;
        let out = match store.node(n).clone() {
            Node::Add(args) => {
                let xs: Vec<ExprId> = args.iter().map(|c| done[c]).collect();
                store.add(&xs)?
            }
            Node::Mul(args) => {
                let xs: Vec<ExprId> = args.iter().map(|c| done[c]).collect();
                store.mul(&xs)?
            }
            Node::Pow { base, exponent } => {
                let (b, e) = (done[&base], done[&exponent]);
                let positive = store.number_value(b).is_some_and(|v| v.num.is_positive());
                if positive && store.number_value(e).is_none() {
                    let l = store.log(b)?;
                    let v = store.mul(&[e, l])?;
                    let v = expand_deep(store, v)?;
                    exp_of(store, v)?
                } else {
                    store.pow(b, e)?
                }
            }
            Node::Apply { func: Func::Exp, arg } => exp_of(store, done[&arg])?,
            Node::Apply { func: Func::Abs, arg } => {
                let a = done[&arg];
                match sign_shown(store, a)? {
                    Some(1) => a,
                    Some(_) => store.neg(a)?,
                    None => store.apply(Func::Abs, a)?,
                }
            }
            Node::Apply { func: Func::Log, arg } => log_of(store, done[&arg])?,
            Node::Apply {
                func: func @ (Func::Sin | Func::Cos | Func::Tan),
                arg,
            } => trig_of(store, func, done[&arg])?,
            Node::Apply { func, arg } => store.apply(func, done[&arg])?,
            _ => n,
        };
        done.insert(n, out);
    }
    Ok(done[&id])
}

/// ln v by the factors of v, where each is positive.
fn log_of(store: &mut ExpressionStore, v: ExprId) -> Res<ExprId> {
    let factors = match store.node(v) {
        Node::Mul(args) => args.clone(),
        _ => vec![v],
    };
    let mut terms = Vec::with_capacity(factors.len());
    for f in &factors {
        match store.node(*f).clone() {
            Node::Apply { func: Func::Exp, arg } => terms.push(arg),
            Node::Pow { base, exponent }
                if store.number_value(exponent).is_some() && sign_shown(store, base)? == Some(1) =>
            {
                let l = store.log(base)?;
                terms.push(store.mul(&[exponent, l])?);
            }
            // From W(u)·e^W(u) = u.
            Node::Apply {
                func: Func::Lambertw,
                arg: u,
            } if sign_shown(store, u)? == Some(1) => {
                terms.push(store.log(u)?);
                terms.push(store.neg(*f)?);
            }
            _ if factors.len() == 1 => return store.log(v),
            _ if sign_shown(store, *f)? == Some(1) => terms.push(store.log(*f)?),
            _ => return store.log(v),
        }
    }
    store.add(&terms)
}

/// sin, cos or tan of n·π/2 ± (an inverse function of u).
fn trig_of(store: &mut ExpressionStore, func: Func, v: ExprId) -> Res<ExprId> {
    let terms = match store.node(v) {
        Node::Add(args) => args.clone(),
        _ => vec![v],
    };
    let (mut quarters, mut arc) = (0i64, None);
    for t in &terms {
        let (c, rest) = match store.node(*t) {
            Node::Mul(args) if args.len() == 2 => (store.number_value(args[0]).cloned(), args[1]),
            _ => (None, *t),
        };
        match store.node(rest) {
            Node::Constant(Constant::Pi) => {
                let twice = match &c {
                    None => Some(2),
                    Some(c) if c.den.is_one() => c.num.to_i64().and_then(|n| n.checked_mul(2)),
                    Some(c) if c.den == BigInt::from(2) => c.num.to_i64(),
                    _ => None,
                };
                let Some(n) = twice else { return store.apply(func, v) };
                quarters = (quarters + n.rem_euclid(4)) % 4;
            }
            Node::Apply {
                func: of @ (Func::Asin | Func::Acos | Func::Atan),
                arg: u,
            } if arc.is_none() && c.as_ref().is_none_or(|c| c.den.is_one() && c.num == BigInt::from(-1)) => {
                arc = Some((*of, *u, c.is_some()));
            }
            _ => return store.apply(func, v),
        }
    }
    let Some((of, u, negative)) = arc else {
        return store.apply(func, v);
    };
    // The sine and cosine of the inverse function.
    let one = store.integer(1)?;
    let two = store.integer(2)?;
    let square = store.pow(u, two)?;
    let (mut sine, cosine) = match of {
        Func::Atan => {
            let h = store.add(&[one, square])?;
            let h = store.sqrt(h)?;
            (store.div(u, h)?, store.div(one, h)?)
        }
        _ => {
            let h = store.sub(one, square)?;
            let h = store.sqrt(h)?;
            if of == Func::Asin { (u, h) } else { (h, u) }
        }
    };
    if negative {
        sine = store.neg(sine)?;
    }
    // Turned by quarters: (cos, sin) → (−sin, cos).
    let (mut c, mut s) = (cosine, sine);
    for _ in 0..quarters {
        (c, s) = (store.neg(s)?, c);
    }
    match func {
        Func::Sin => Ok(s),
        Func::Cos => Ok(c),
        _ => store.div(s, c),
    }
}

/// e^v with every integer multiple of a Lambert W taken out.
fn exp_of(store: &mut ExpressionStore, v: ExprId) -> Res<ExprId> {
    let terms = match store.node(v) {
        Node::Add(args) => args.clone(),
        _ => vec![v],
    };
    let (mut kept, mut factors) = (Vec::new(), Vec::new());
    for t in terms {
        let (n, w) = match store.node(t) {
            Node::Mul(args) if args.len() == 2 => (store.number_value(args[0]).cloned(), args[1]),
            _ => (None, t),
        };
        let whole = n.as_ref().is_none_or(|n| n.den.is_one());
        match store.node(w).clone() {
            Node::Apply {
                func: Func::Lambertw | Func::Lambertwm1,
                arg: u,
            } if whole && sign_shown(store, u)?.is_some() => {
                let q = store.div(u, w)?;
                factors.push(match n {
                    None => q,
                    Some(n) => {
                        let n = store.number(n)?;
                        store.pow(q, n)?
                    }
                });
            }
            _ => kept.push(t),
        }
    }
    if factors.is_empty() {
        return store.exp(v);
    }
    let rest = if kept.is_empty() {
        store.integer(0)?
    } else {
        store.add(&kept)?
    };
    factors.push(store.exp(rest)?);
    store.mul(&factors)
}

#[cfg(test)]
mod tests {
    use super::closed_form_is_zero;
    use crate::core::test_support::{read, store};

    #[test]
    fn exact_zeros_are_shown() {
        let mut failed = Vec::new();
        for json in [
            r#"["Subtract",4,["Ln",["Subtract",["Add",["Exp",4],1],1]]]"#,
            r#"["Subtract",1,["Multiply",["LambertW",1],["Exp",["LambertW",1]]]]"#,
            r#"["Subtract",["Exp",["Negate",["LambertW",1]]],["LambertW",1]]"#,
            r#"["Subtract",7,["Power",10,["Divide",["Ln",7],["Ln",10]]]]"#,
            // ln A + ln B = 2 with A·B = e².
            r#"["Subtract",["Add",["Ln",["Divide",["Subtract",["Sqrt",["Add",1,["Multiply",4,["Exp",2]]]],1],2]],["Ln",["Divide",["Add",["Sqrt",["Add",1,["Multiply",4,["Exp",2]]]],1],2]]],2]"#,
            r#"["Subtract",["Ln",["Add",1,["Abs",["Subtract",1,["Exp",2]]]]],2]"#,
            // W(e²) + ln(e^(2 − W(e²))) = 2, and ln(6e³) = 3 + ln 6.
            r#"["Subtract",["Add",["Ln",["Exp",["Subtract",2,["LambertW",["Exp",2]]]]],["Exp",["Subtract",2,["LambertW",["Exp",2]]]]],2]"#,
            r#"["Subtract",["Ln",["Multiply",6,["Exp",3]]],["Add",3,["Ln",6]]]"#,
            r#"["Subtract",["Add",["Divide",["Ln",["Multiply",4,["Exp",["Multiply",["Subtract",4,["Divide",["Ln",6],["Multiply",2,["Ln",2]]]],["Ln",2]]]]],["Multiply",2,["Ln",2]]],["Divide",["Ln",["Multiply",6,["Exp",["Multiply",["Subtract",4,["Divide",["Ln",6],["Multiply",2,["Ln",2]]]],["Ln",2]]]]],["Multiply",2,["Ln",2]]]],5]"#,
            r#"["Subtract",["Divide",["Multiply",2,["Ln",["Sqrt",10]]],["Ln",10]],1]"#,
            // sin(cos(−arccos(π/6))) = 1/2, sin(π − arcsin(ln 2)) = ln 2, cos(arcsin u)² = 1 − u².
            r#"["Subtract",["Sin",["Cos",["Negate",["Arccos",["Divide","Pi",6]]]]],["Rational",1,2]]"#,
            r#"["Subtract",["Exp",["Sin",["Subtract","Pi",["Arcsin",["Ln",2]]]]],2]"#,
            r#"["Subtract",["Power",["Cos",["Arcsin",["Ln",2]]],2],["Subtract",1,["Power",["Ln",2],2]]]"#,
            r#"["Subtract",["Tan",["Subtract",["Divide","Pi",2],["Arctan",["Ln",2]]]],["Divide",1,["Ln",2]]]"#,
        ] {
            let mut s = store();
            let e = read(&mut s, json);
            if !closed_form_is_zero(&mut s, e).unwrap() {
                failed.push(json);
            }
        }
        assert!(failed.is_empty(), "{failed:#?}");
    }

    /// Values that are not zero, however near: "not shown", never "zero".
    #[test]
    fn values_near_zero_are_not() {
        for json in [
            r#"["Subtract",4,["Ln",["Add",["Exp",4],["Rational",1,1000000000000]]]]"#,
            r#"["Subtract",1,["Multiply",["LambertW",1],["Exp",["LambertW",2]]]]"#,
            r#"["Subtract",["Exp",["Multiply","Pi",["Sqrt",163]]],262537412640768744]"#,
            r#"["Subtract",7,["Power",10,["Divide",["Ln",7],["Ln",11]]]]"#,
            r#"["Subtract",["Exp",["Multiply",["Rational",1,2],["LambertW",3]]],1]"#,
            r#"["Subtract",["Sin",["Add","Pi",["Arcsin",["Ln",2]]]],["Ln",2]]"#,
            r#"["Subtract",["Cos",["Subtract","Pi",["Arccos",["Ln",2]]]],["Ln",2]]"#,
            r#"["Subtract",["Sin",["Arccos",["Ln",2]]],["Ln",2]]"#,
            r#"["Subtract",["Tan",["Add",["Divide","Pi",2],["Arctan",["Ln",2]]]],["Divide",1,["Ln",2]]]"#,
            r#"["Subtract",["Divide",["Ln",96],["Ln",2]],["Add",4,["Divide",["Ln",7],["Ln",2]]]]"#,
        ] {
            let mut s = store();
            let e = read(&mut s, json);
            assert!(!closed_form_is_zero(&mut s, e).unwrap(), "{json}");
        }
    }
}
