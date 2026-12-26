// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The order of the letters from their polynomials, never their names (W3a, owner's decision 17). The order of a
//! decomposition never changes whether an answer is right, but it shapes the cases the solver writes and the work the
//! checker's proof needs: x³ + ax² + bx + c is proven in 3 million units, and the same problem with its letters
//! reversed, taken alphabetically, stops at the proof's cap (in the order b, c, x the leading coefficient −4b adds a
//! split at b = 0; disc_b(D′) = 16(x² − 3c)³ keeps the other order rational).
//!
//! Every order of the letters is ranked by the projection it starts from, over every level: the least sum of total
//! degrees first (Dolzmann, Seidl and Sturm's sotd, ISSAC 2004, as our quantifier checker ranks its orders), then the
//! fewest polynomials, then the least sum of each polynomial's degree in its level's own variable (x³ − ax² + bx − 1
//! ties on the first two, and its answer's b − a²/3 is linear in b but quadratic in a). A tie is broken by the
//! problem itself with each letter replaced by its place, never by a name: renaming the letters permutes which order
//! gives which positional problem, but not the set of them, so the same positional problem is chosen. Two orders tie
//! there only when they give the same problem, and then either gives the same answer. An equal count of exponents
//! does not make two letters interchangeable (a²b + c²), which is why the whole problem is compared.

use crate::core::cad::atoms::cad_problem;
use crate::core::cad::decompose::{first_projection, sotd};
use crate::core::cad::projection::project;
use crate::core::cad::recursive::{RPoly, degree};
use crate::core::cad::verify::permutations;
use crate::core::execution::Res;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::RelationProblem;

/// An order's rank: sotd, the number of polynomials, the degrees in each level's own variable, the positional problem.
type Rank = (u64, usize, isize, String);

/// Letters are ordered by trying every permutation up to this many (24 orders); with more, they keep the given order.
pub const MOST_LETTERS: usize = 4;

/// The letters of `problem` (its parameters) in the order a decomposition takes them, ahead of `tail`, the unknowns
/// in their own order. The given order when there are fewer than two letters, more than [`MOST_LETTERS`], or no
/// order gives a polynomial problem.
pub fn letter_order(store: &mut ExpressionStore, problem: &RelationProblem, tail: &[String]) -> Res<Vec<String>> {
    letter_order_with(store, problem, tail, &mut |_, _, _| Ok(Some(Vec::new())))
}

/// Every order of the letters worth trying, best first, one for each positional problem (two orders that give the
/// same problem give the same answer). Just the given order where [`letter_order`] keeps it.
pub fn letter_orders(store: &mut ExpressionStore, problem: &RelationProblem, tail: &[String]) -> Res<Vec<Vec<String>>> {
    let ranked = ranked(store, problem, tail, &mut |_, _, _| Ok(Some(Vec::new())))?;
    let mut out: Vec<Vec<String>> = Vec::new();
    let mut last: Option<Rank> = None;
    for (key, order) in ranked {
        if last.as_ref() != Some(&key) {
            out.push(order);
        }
        last = Some(key);
    }
    if out.is_empty() {
        out.push(problem.parameters.clone());
    }
    Ok(out)
}

/// Polynomials a decomposition takes beside the problem's own, for the variables `names` (n of them in the problem):
/// `None` when an order cannot be used.
pub type BesideFor<'f> = dyn FnMut(&mut ExpressionStore, &[String], usize) -> Res<Option<Vec<RPoly>>> + 'f;

/// [`letter_order`] for a decomposition that also takes the polynomials `beside` gives for each order (the checker's:
/// the answer's own polynomials), ranked by the projection of all of them.
pub fn letter_order_with(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    tail: &[String],
    beside: &mut BesideFor,
) -> Res<Vec<String>> {
    let ranked = ranked(store, problem, tail, beside)?;
    Ok(ranked
        .into_iter()
        .next()
        .map_or_else(|| problem.parameters.clone(), |(_, order)| order))
}

/// The usable orders of the letters with their ranks, best first; none when the letters keep the given order.
fn ranked(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    tail: &[String],
    beside: &mut BesideFor,
) -> Res<Vec<(Rank, Vec<String>)>> {
    let letters = &problem.parameters;
    if letters.len() < 2 || letters.len() > MOST_LETTERS {
        return Ok(Vec::new());
    }
    let mut all: Vec<(Rank, Vec<String>)> = Vec::new();
    for perm in permutations(letters.len(), usize::MAX) {
        store.ctx.tick(1)?;
        let order: Vec<String> = perm.iter().map(|&i| letters[i].clone()).collect();
        let mut names = order.clone();
        names.extend(tail.iter().cloned());
        let Some(q) = cad_problem(store, problem, &names)? else {
            continue;
        };
        let Some(extra) = beside(store, &names, q.n)? else {
            continue;
        };
        let projection = if extra.is_empty() {
            first_projection(store, &q, false)?
        } else {
            let mut inputs: Vec<(RPoly, usize)> = q.atoms.iter().map(|a| (a.poly.clone(), q.n)).collect();
            inputs.extend(extra.iter().map(|p| (p.clone(), q.n)));
            project(&mut store.ctx, &inputs, q.n, None)?
        };
        let polys = projection.basis.iter().map(Vec::len).sum::<usize>();
        // The positional problem: its atoms, formula and polynomials hold levels, not names. The polynomials beside
        // are compared as a set, since the order they were read in may follow names.
        let mut set: Vec<String> = extra.iter().map(|p| format!("{p:?}")).collect();
        set.sort_unstable();
        let form = format!("{:?}|{:?}|{set:?}", q.atoms, q.formula);
        // The degrees in each level's own variable: a polynomial linear in it has rational sections, one of higher
        // degree algebraic ones (b − a²/3 with b last, against a = ±√(3b) with a last).
        let own: isize = projection.basis.iter().flatten().map(degree).sum();
        all.push(((sotd(&projection), polys, own, form), order));
    }
    // Stable, so that equal ranks keep the order of the permutations; equal ranks are equal problems.
    all.sort_by(|x, y| x.0.cmp(&y.0));
    Ok(all)
}

/// `problem` with its letters in `order` (the same letters): what a decomposition in that order reads.
pub fn with_letters(problem: &RelationProblem, order: Vec<String>) -> RelationProblem {
    debug_assert_eq!(order.len(), problem.parameters.len());
    RelationProblem {
        parameters: order,
        ..problem.clone()
    }
}
