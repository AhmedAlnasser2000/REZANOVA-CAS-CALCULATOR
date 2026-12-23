// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2e step 4d (`docs/architecture/equation/w2-spec.md` §8.10 item 6; decisions 88, 95): the split certificate of a
//! decomposed answer. The verifier replays the solver's walk on systems it builds itself.
//!
//! 1. **Each split.** For a split of I with factors hᵢ (any polynomials will do, so nothing about them is assumed):
//!    - the verifier forms h = ∏hᵢ and the inputs I ∪ {1 − t·h};
//!    - it certifies the elimination basis from its recipe (`cover::certify_recipe`), whose t-free part generates
//!      exactly I : h^∞;
//!    - it certifies J's lex basis from that part and the lex recipe;
//!    - it builds each rest's inputs, I ∪ {hᵢ}, itself.
//!
//!    Then V(I) = V(J) ∪ ⋃ V(I + ⟨hᵢ⟩): a point of V(I) where h ≠ 0 satisfies J, and where h = 0 some hᵢ vanishes.
//!    A system claimed inconsistent must have the basis {1}.
//!    For a piece whose targets have several equations, each comprehensive step's block basis is certified from its
//!    recipe (§8.13), and each degenerate system J ∪ {h} joins the walk: V(J) = (V(J) ∖ V(h)) ∪ V(J + ⟨h⟩).
//! 2. **Each dropped part** must lie in a kept closed piece, proven by radical membership (`positive::contained`).
//! 3. **The answer** must be the one the kept parts give: the gated route on each certified J, and steps 1–3 on each
//!    finite part (`positive::assemble`).
//! 4. **Soundness on its own:** every piece whose values are rational functions of its free targets satisfies every
//!    equation identically, or wherever its constraints hold (EQUATION-CHECK1 part 5: y² = x²(x − 1) at x = 0, y = 0).

use std::collections::BTreeMap;

use crate::core::evidence::Evidence;
use crate::core::execution::{Code, EqError, Res};
use crate::core::parameters::mpoly::{fraction_of, to_expression};
use crate::core::parameters::prover::{Held, can_hold, written};
use crate::core::parameters::specialize::ParamAtom;
use crate::core::parameters::surd::Under;
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Condition, ConditionKind, Domain, Op, RelationProblem};
use crate::core::representation::solution_set::{SolutionSet, normalize_set, set_key};
use crate::core::systems::comprehensive::{crowded, replay_group};
use crate::core::systems::cover::certify_recipe;
use crate::core::systems::decompose::{elimination_inputs, permute, product, unpermute};
use crate::core::systems::groebner::{Order, Poly, Term};
use crate::core::systems::monomial::TermOrder;
use crate::core::systems::polynomial::{SystemResult, basis_or_buchberger, exclusions_of, is_unit, system_polys};
use crate::core::systems::positive::{Node, Part, SplitClaim, assemble, contained, degenerate};

fn fail<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::VerificationFailed,
        reason,
    })
}

/// The checker has no method here: neither proven, tested nor refuted (EQUATION-CHECK1).
fn no_method<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::NotChecked,
        reason,
    })
}

/// Replays the walk (item 1): the parts, in walk order.
fn replay(store: &mut ExpressionStore, inputs: Vec<Poly>, claim: &SplitClaim, n: usize) -> Res<Vec<Part>> {
    let mut stack = vec![inputs];
    let mut parts = Vec::new();
    for node in &claim.nodes {
        let Some(system) = stack.pop() else {
            return fail("the split claim has more nodes than systems");
        };
        match node {
            Node::Unit => {
                if !is_unit(&basis_or_buchberger(&mut store.ctx, &system, n)?) {
                    return fail("a system claimed inconsistent has solutions");
                }
            }
            Node::Finite => parts.push(Part::Finite(system)),
            Node::Split {
                order,
                d,
                factors,
                elimination,
                lex,
                groups,
            } => {
                let mut seen = vec![false; n];
                for &j in order {
                    if j >= n || seen[j] {
                        return fail("a split's order is not a permutation of the targets");
                    }
                    seen[j] = true;
                }
                if order.len() != n || *d == 0 || *d >= n {
                    return fail("a split's order is not a permutation of the targets");
                }
                let permuted: Vec<Poly> = system.iter().map(|p| permute(p, order)).collect();
                let generators = if factors.is_empty() {
                    permuted
                } else {
                    if factors.iter().any(|f| f.iter().any(|t| t.e.len() != n)) {
                        return fail("a factor has the wrong number of variables");
                    }
                    let h = product(&mut store.ctx, factors, n)?;
                    let elim = elimination_inputs(&mut store.ctx, &permuted, &h)?;
                    let basis = match certify_recipe(&mut store.ctx, &elim, n + 1, TermOrder::Block(1), elimination)? {
                        Ok(b) => b,
                        Err(reason) => return fail(reason),
                    };
                    basis
                        .iter()
                        .filter(|g| g.iter().all(|t| t.e[0] == 0))
                        .map(|g| {
                            g.iter()
                                .map(|t| Term {
                                    e: t.e[1..].to_vec(),
                                    c: t.c.clone(),
                                })
                                .collect()
                        })
                        .collect()
                };
                let j = match certify_recipe(&mut store.ctx, &generators, n, TermOrder::Lex, lex)? {
                    Ok(b) => b,
                    Err(reason) => return fail(reason),
                };
                // The comprehensive steps (§8.13): exactly the crowded targets, each block basis certified.
                let targets_crowded = crowded(&j, *d, n);
                if groups.iter().map(|(v, _)| *v).collect::<Vec<_>>() != targets_crowded {
                    return fail("the comprehensive steps are not the crowded targets'");
                }
                let mut reductions = Vec::with_capacity(groups.len());
                for (v, recipe) in groups {
                    let Some(r) = replay_group(&mut store.ctx, &j, *v, n, recipe)? else {
                        return fail("a comprehensive step does not certify");
                    };
                    reductions.push(r);
                }
                for f in factors.iter().rev() {
                    let mut next = system.clone();
                    next.push(unpermute(f, order));
                    stack.push(next);
                }
                stack.extend(degenerate(order, &j, &reductions).into_iter().rev());
                parts.push(Part::Piece {
                    order: order.clone(),
                    d: *d,
                    lex: j,
                    reductions,
                });
            }
        }
    }
    if !stack.is_empty() {
        return fail("the split claim leaves systems unvisited");
    }
    Ok(parts)
}

/// An equation whose difference `e` over a piece is not shown to be zero wherever the piece's constraints hold: a
/// failure where a point says so, and otherwise nothing.
fn not_everywhere<T>(store: &mut ExpressionStore, constraints: &[Condition], e: ExprId, domain: Domain) -> Res<T> {
    let mut with = constraints.to_vec();
    with.push(Condition::unary(ConditionKind::Nonzero, e));
    if let Held::At(values) = can_hold(store, &with, domain)? {
        let text = written(store, &values)?;
        store.ctx.refute(text);
        return fail("a piece does not satisfy an equation");
    }
    no_method("a piece of the answer was not shown to satisfy every row under its own conditions")
}

/// The split certificate (items 1–4) for a decomposed answer `set` (the empty finite set for an empty outcome).
pub fn verify_split(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    atoms: &[ParamAtom],
    set: &SolutionSet,
    claim: &SplitClaim,
) -> Res<Evidence> {
    let targets = &problem.targets;
    let n = targets.len();
    let (plain, _, _) = system_polys(store, n, atoms, Order::Grevlex)?;
    let (nes, exclusions) = exclusions_of(store, targets, atoms)?;
    let parts = replay(store, plain, claim, n)?;
    // Item 2: the drops.
    let mut dropped = claim.dropped.clone();
    dropped.sort_unstable();
    dropped.dedup();
    if dropped.len() != claim.dropped.len() || dropped.last().is_some_and(|&i| i >= parts.len()) {
        return fail("the split claim drops a part that does not exist");
    }
    let mut kept = Vec::with_capacity(parts.len());
    for (i, part) in parts.iter().enumerate() {
        if !dropped.contains(&i) {
            kept.push(part.clone());
            continue;
        }
        let mut inside = false;
        for (j, other) in parts.iter().enumerate() {
            if j != i
                && !dropped.contains(&j)
                && matches!(other, Part::Piece { .. })
                && other.closed()
                && contained(store, part, other, n)?
            {
                inside = true;
                break;
            }
        }
        if !inside {
            return fail("a dropped part lies in no kept piece");
        }
    }
    // Item 3: the answer the kept parts give.
    let SystemResult::Cases(cases) = assemble(store, targets, problem.domain, &kept, &nes, &exclusions)? else {
        return no_method("a part of the answer could not be written for the check");
    };
    let [case] = cases.as_slice() else {
        return no_method("the answer is a list of cases where one answer was expected");
    };
    let a = normalize_set(store, &case.set, problem.domain)?;
    let b = normalize_set(store, set, problem.domain)?;
    if set_key(store, &a)? != set_key(store, &b)? {
        return fail("the decomposed answer differs from its certified parts");
    }
    // Item 4: soundness, where the values are rational.
    let pieces: Vec<&SolutionSet> = match set {
        SolutionSet::Union(sets) => sets.iter().collect(),
        other => vec![other],
    };
    for piece in pieces {
        let SolutionSet::Parametric {
            values,
            free_parameters,
            constraints,
            ..
        } = piece
        else {
            continue;
        };
        let given = Under::new(constraints, problem.domain, free_parameters);
        let env: BTreeMap<String, ExprId> = targets.iter().cloned().zip(values.iter().copied()).collect();
        for a in atoms.iter().filter(|a| a.op == Op::Eq) {
            let e = to_expression(store, &a.poly)?;
            let id = store.substitute(e, &env)?;
            if let Some(f) = fraction_of(store, id, free_parameters)?
                && !f.num.terms.is_empty()
                && !given.zero(store, id)?
            {
                return not_everywhere(store, constraints, id, problem.domain);
            }
        }
    }
    // The split is proven; the cases of each piece's own unknowns come from the solver's route (part 4 proves them).
    Ok(Evidence::proven_if(
        parts.iter().all(|part| matches!(part, Part::Finite(_))),
    ))
}
