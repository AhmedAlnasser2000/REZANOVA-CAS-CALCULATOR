// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The letters that an equation between letters gives.

use crate::core::execution::Res;
use crate::core::parameters::signs::expression_of;
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::relation::{Condition, ConditionKind};

/// The letters an equation gives outright, each with its value: a letter with a number in front that does not occur in
/// the rest. q = 0 gives q, E = ghm gives E, and nothing is divided by a letter.
pub fn given_letters(store: &mut ExpressionStore, c: &Condition) -> Res<Vec<(String, ExprId)>> {
    let mut out = Vec::new();
    if c.kind != ConditionKind::Equal {
        return Ok(out);
    }
    let e = expression_of(store, c)?;
    // −(1 + a) = 0 is 1 + a = 0.
    let (_, e) = store.split_coefficient(e)?;
    let terms = match store.node(e).clone() {
        Node::Add(terms) => terms,
        _ => vec![e],
    };
    for (i, t) in terms.iter().enumerate() {
        if store.number_value(*t).is_some() {
            continue;
        }
        let (k, rest) = store.split_coefficient(*t)?;
        let Node::Symbol(letter) = store.node(rest).clone() else {
            continue;
        };
        let mut others = terms.clone();
        others.remove(i);
        if k.num.is_zero() || store.free_symbols(&others)?.contains(&letter) {
            continue;
        }
        let rest = store.add(&others)?;
        let k = store.number(k)?;
        let value = store.div(rest, k)?;
        out.push((letter, store.neg(value)?));
    }
    Ok(out)
}
