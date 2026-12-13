// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact limits of a real expression in x at ±∞, or its value at a finite point (by substitution), as a closed form
//! or ±∞; None when not decided here (∞ − ∞, 0·∞, oscillation) (port of `composition/limits.ts`). Vanishing parts
//! take their sign from a sample inside the piece where they are continuous and nonzero (domain conditions guarantee
//! it).

use std::collections::BTreeMap;

use crate::core::execution::Res;
use crate::core::representation::angles::expand_constant;
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::real_order::real_sign;

/// A limit: ±∞ (the sign; TypeScript can carry 0 here from a vanishing sample sign) or a closed form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lim {
    /// ±∞.
    Inf(i8),
    /// A closed form.
    V(ExprId),
}

/// Where the limit is taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// ±∞.
    Inf(i8),
    /// A finite point.
    At(ExprId),
}

fn sign_at(store: &mut ExpressionStore, id: ExprId, x: &str, sample: ExprId) -> Res<i8> {
    let s = store.substitute(id, &BTreeMap::from([(x.to_string(), sample)]))?;
    real_sign(store, s)
}

fn is_even(r: &crate::core::algebra::rational::Rational) -> bool {
    r.num.is_even()
}

/// φ(x) at a finite end (by substitution) or its limit at ±∞, exactly; `sample` fixes signs of vanishing parts.
pub fn limit(store: &mut ExpressionStore, phi: ExprId, x: &str, end: End, sample: ExprId) -> Res<Option<Lim>> {
    let mut at: BTreeMap<ExprId, Option<Lim>> = BTreeMap::new();
    let zero = store.integer(0)?;
    for n in store.postorder(&[phi])? {
        store.ctx.tick(1)?;
        if !store.free_symbols(&[n])?.iter().any(|s| s == x) {
            at.insert(n, Some(Lim::V(n)));
            continue;
        }
        let out: Option<Lim> = match store.node(n).clone() {
            Node::Symbol(_) => Some(match end {
                End::Inf(s) => Lim::Inf(s),
                End::At(v) => Lim::V(v),
            }),
            Node::Add(args) => {
                let parts: Vec<Option<Lim>> = args.iter().map(|c| at[c]).collect();
                if parts.iter().any(|p| p.is_none()) {
                    None
                } else {
                    let parts: Vec<Lim> = parts.into_iter().flatten().collect();
                    let infs: Vec<i8> = parts
                        .iter()
                        .filter_map(|p| match p {
                            Lim::Inf(s) => Some(*s),
                            _ => None,
                        })
                        .collect();
                    if !infs.is_empty() {
                        infs.iter().all(|&s| s == infs[0]).then_some(Lim::Inf(infs[0]))
                    } else {
                        let vs: Vec<ExprId> = parts
                            .iter()
                            .map(|p| match p {
                                Lim::V(v) => *v,
                                Lim::Inf(_) => unreachable!(),
                            })
                            .collect();
                        let s = store.add(&vs)?;
                        Some(Lim::V(expand_constant(store, s)?))
                    }
                }
            }
            Node::Mul(args) => {
                let parts: Vec<Option<Lim>> = args.iter().map(|c| at[c]).collect();
                if parts.iter().any(|p| p.is_none()) {
                    None
                } else {
                    let list: Vec<Lim> = parts.into_iter().flatten().collect();
                    if list.iter().any(|p| matches!(p, Lim::Inf(_))) {
                        let mut s: i8 = 1;
                        for p in &list {
                            match p {
                                Lim::Inf(i) => s *= *i,
                                Lim::V(v) => {
                                    let sv = real_sign(store, *v)?;
                                    if sv == 0 {
                                        s = 0;
                                        break;
                                    }
                                    s *= sv;
                                }
                            }
                        }
                        (s != 0).then_some(Lim::Inf(s))
                    } else {
                        let vs: Vec<ExprId> = list
                            .iter()
                            .map(|p| match p {
                                Lim::V(v) => *v,
                                Lim::Inf(_) => unreachable!(),
                            })
                            .collect();
                        let m = store.mul(&vs)?;
                        Some(Lim::V(expand_constant(store, m)?))
                    }
                }
            }
            Node::Pow { base, exponent } => {
                let b = at[&base];
                let r = store.number_value(exponent).cloned();
                match (b, r) {
                    (Some(Lim::Inf(bi)), Some(r)) => {
                        if r.num.is_negative() {
                            Some(Lim::V(zero))
                        } else if bi > 0 {
                            Some(Lim::Inf(1))
                        } else if r.den.is_one() {
                            Some(Lim::Inf(if is_even(&r) { 1 } else { -1 }))
                        } else {
                            None
                        }
                    }
                    (Some(Lim::V(bv)), Some(r)) => {
                        let s = real_sign(store, bv)?;
                        if s != 0 {
                            Some(Lim::V(store.pow(bv, exponent)?))
                        } else if r.num.is_positive() {
                            Some(Lim::V(zero))
                        } else {
                            Some(Lim::Inf(if is_even(&r) {
                                1
                            } else {
                                sign_at(store, base, x, sample)?
                            }))
                        }
                    }
                    _ => None,
                }
            }
            Node::Apply { func, arg } => match at[&arg] {
                None => None,
                Some(a) => match func {
                    Func::Exp => match a {
                        Lim::Inf(s) => Some(if s > 0 { a } else { Lim::V(zero) }),
                        Lim::V(v) => Some(Lim::V(store.exp(v)?)),
                    },
                    Func::Log => match a {
                        Lim::Inf(s) => (s > 0).then_some(a),
                        Lim::V(v) => {
                            if real_sign(store, v)? > 0 {
                                Some(Lim::V(store.log(v)?))
                            } else if real_sign(store, v)? == 0 {
                                Some(Lim::Inf(-1))
                            } else {
                                None
                            }
                        }
                    },
                    Func::Atan => match a {
                        Lim::Inf(s) => {
                            let f = store.fraction(s as i64, 2)?;
                            let pi = store.constant("pi")?;
                            Some(Lim::V(store.mul(&[f, pi])?))
                        }
                        Lim::V(v) => Some(Lim::V(store.apply(Func::Atan, v)?)),
                    },
                    _ => None,
                },
            },
            _ => None,
        };
        at.insert(n, out);
    }
    Ok(at[&phi])
}
