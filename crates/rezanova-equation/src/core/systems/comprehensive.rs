// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2e step 4c (`docs/architecture/equation/w2-spec.md` §8.13; decisions 94, 96): a dependent target with several
//! equations, by one step of Kapur–Sun–Wang's comprehensive Gröbner system (ISSAC 2010, Theorem 4.3; J. Symbolic
//! Comput. 52, 2013, Corollary 4.5).
//!
//! - **The step.** In a piece's lex basis, target xᵥ's elements and every later element (those whose main variable is
//!   after xᵥ) generate J ∩ ℚ[xᵥ, later].
//!   - G is their certified reduced basis in the block order xᵥ ≫ (later), with the later variables as parameters.
//!   - G_r, its parameter-only part, generates J ∩ ℚ[later], which vanishes wherever the later targets solve their
//!     groups.
//!   - G_m is the element of least degree in xᵥ: in one unknown, a minimal Dickson basis is one element. h is its
//!     leading coefficient.
//!   - Where h ≠ 0, G_m alone is a Gröbner basis of the specialized group. So xᵥ solves G_m = 0 there, with h ≠ 0 kept.
//! - **The degenerate part** (decision 96): the piece plus h is a new system, solved by the whole decomposition. G is
//!   reduced modulo G_r, so h ∉ ⟨G_r⟩ = J ∩ ℚ[later], hence h ∉ J (Kapur–Sun–Wang 2013, Proposition 4.7). The ideal
//!   grows strictly, and the walk ends.
//! - **A constant h** leaves no degenerate part, and the piece stays closed.

use crate::core::execution::Res;
use crate::core::systems::cover::{certified_basis_in, certify_recipe};
use crate::core::systems::gated::main_variable;
use crate::core::systems::groebner::{Poly, Term};
use crate::core::systems::monomial::TermOrder;
use crate::core::systems::signature::Step;

/// One target's group replaced by one equation (in the piece's n indices).
#[derive(Clone, Debug)]
pub struct Reduction {
    /// The target (its index in the piece's order).
    pub v: usize,
    /// G_m: the one equation for xᵥ where h ≠ 0.
    pub g: Poly,
    /// h, when it is not constant (in the later variables only).
    pub h: Option<Poly>,
}

/// The inputs of target v's step, in the n − v variables xᵥ, …: its elements and every later one.
fn step_inputs(lex: &[Poly], v: usize, n: usize) -> Vec<Poly> {
    lex.iter()
        .filter(|g| main_variable(g, n) >= v)
        .map(|g| {
            g.iter()
                .map(|t| Term {
                    e: t.e[v..].to_vec(),
                    c: t.c.clone(),
                })
                .collect()
        })
        .collect()
}

/// G_m and h from the block basis `g` (in the n − v variables), back in n indices.
fn read(g: &[Poly], v: usize) -> Option<Reduction> {
    let widen = |p: &[Term]| -> Poly {
        p.iter()
            .map(|t| {
                let mut e = vec![0u64; v];
                e.extend(t.e.iter().copied());
                Term { e, c: t.c.clone() }
            })
            .collect()
    };
    let degree = |p: &Poly| p.iter().map(|t| t.e[0]).max().unwrap_or(0);
    let m = g.iter().filter(|p| degree(p) > 0).min_by_key(|p| degree(p))?;
    let k = degree(m);
    let h: Poly = m
        .iter()
        .filter(|t| t.e[0] == k)
        .map(|t| {
            let mut e = t.e.clone();
            e[0] = 0;
            Term { e, c: t.c.clone() }
        })
        .collect();
    let constant = h.iter().all(|t| t.e.iter().all(|x| *x == 0));
    Some(Reduction {
        v,
        g: widen(m),
        h: (!constant).then(|| widen(&h)),
    })
}

/// The solver's step for target v of a piece with lex basis `lex` (n indices): the reduction and the block basis's
/// recipe. `None` when the basis does not certify or the target has no equation.
pub fn reduce_group(
    ctx: &mut crate::core::execution::Ctx,
    lex: &[Poly],
    v: usize,
    n: usize,
) -> Res<Option<(Reduction, Vec<Step>)>> {
    let inputs = step_inputs(lex, v, n);
    let Some((g, recipe)) = certified_basis_in(ctx, &inputs, n - v, TermOrder::Block(1))? else {
        return Ok(None);
    };
    Ok(read(&g, v).map(|r| (r, recipe)))
}

/// The verifier's step: the same reduction, from the block basis certified by `recipe` on inputs it builds itself.
pub fn replay_group(
    ctx: &mut crate::core::execution::Ctx,
    lex: &[Poly],
    v: usize,
    n: usize,
    recipe: &[Step],
) -> Res<Option<Reduction>> {
    let inputs = step_inputs(lex, v, n);
    let Ok(g) = certify_recipe(ctx, &inputs, n - v, TermOrder::Block(1), recipe)? else {
        return Ok(None);
    };
    Ok(read(&g, v))
}

/// The targets of a piece (the first `d` in its order) whose group has several elements.
pub fn crowded(lex: &[Poly], d: usize, n: usize) -> Vec<usize> {
    (0..d)
        .filter(|&v| lex.iter().filter(|g| main_variable(g, n) == v).count() > 1)
        .collect()
}
