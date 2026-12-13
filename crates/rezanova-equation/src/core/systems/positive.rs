// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2e step 4c (`docs/architecture/equation/w2-spec.md` §8.10; decisions 87–96): a positive-dimensional system as a
//! union of pieces. It runs only where today's triangular route refuses, so every answer that route gives is
//! unchanged.
//!
//! 1. **The walk.** Each system is split (`decompose::split`) into a closed piece V(J) and one new system I + ⟨hᵢ⟩
//!    for each factor hᵢ. Finite systems become leaves for steps 1–3, unit ideals vanish, and positive-dimensional
//!    ones are split again. Each new system strictly contains its parent (no power of hᵢ lies in I, since U is
//!    independent), so the walk ends.
//! 2. **Drops** (decision 92). A leaf is dropped when every generator of a closed piece's J is in its radical, proven by
//!    one certified basis of the leaf's inputs with 1 − y·g, which must be {1}. Its points then lie on that piece. A
//!    piece is dropped likewise against another piece. Exclusions apply to every part alike, so a drop never loses a
//!    point.
//! 3. **The answer.** The closed pieces come from the gated route (`gated.rs`), and the finite leaves' points from
//!    steps 1–3 with the exclusions as extra unknowns.

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_negate};
use crate::core::decision::rational_form::owners;
use crate::core::execution::Res;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Condition, Domain};
use crate::core::representation::solution_set::{Point, SolutionSet, compare_values, finite_set};
use crate::core::systems::comprehensive::{Reduction, crowded, reduce_group};
use crate::core::systems::decompose::{split, unpermute};
use crate::core::systems::gated::{Gated, gated_pieces};
use crate::core::systems::groebner::{Order, Poly, Term};
use crate::core::systems::polynomial::{SystemResult, basis_or_buchberger, is_unit};
use crate::core::systems::signature::Step;
use crate::core::systems::zero_dim::{quotient, zero_dimensional_points};

/// Parts a walk may produce before it refuses (each costs bases; the work limit bounds them too).
const PARTS: usize = 64;

/// One part of a positive-dimensional system.
#[derive(Clone, Debug)]
pub enum Part {
    /// A finite system (inputs in target indices), for steps 1–3.
    Finite(Vec<Poly>),
    /// A closed piece V(J): J's certified lex basis in the split's `order`, the first `d` dependent.
    Piece {
        /// The split's variable order (target indices).
        order: Vec<usize>,
        /// The number of dependent targets.
        d: usize,
        /// J's certified lex basis, in `order`'s indices.
        lex: Vec<Poly>,
        /// The targets with several equations, each replaced by one (§8.13).
        reductions: Vec<Reduction>,
    },
}

impl Part {
    /// The generators of the part's ideal, in target indices.
    fn generators(&self) -> Vec<Poly> {
        match self {
            Part::Finite(inputs) => inputs.clone(),
            Part::Piece { order, lex, .. } => lex.iter().map(|g| unpermute(g, order)).collect(),
        }
    }

    /// True for a finite part, or a piece shown as all of V(J): no comprehensive step left a hole where h = 0.
    pub fn closed(&self) -> bool {
        match self {
            Part::Finite(_) => true,
            Part::Piece { reductions, .. } => reductions.iter().all(|r| r.h.is_none()),
        }
    }
}

/// The systems a piece's comprehensive steps leave (decision 96): J plus each non-constant h, in target indices.
pub fn degenerate(order: &[usize], lex: &[Poly], reductions: &[Reduction]) -> Vec<Vec<Poly>> {
    let base: Vec<Poly> = lex.iter().map(|g| unpermute(g, order)).collect();
    reductions
        .iter()
        .filter_map(|r| r.h.as_ref())
        .map(|h| {
            let mut system = base.clone();
            system.push(unpermute(h, order));
            system
        })
        .collect()
}

/// One node of the walk, in the order the solver visits them (a stack, children pushed in reverse), for the verifier
/// (W2e step 4d, decisions 88, 95).
#[derive(Clone, Debug)]
pub enum Node {
    /// The system's basis is {1}.
    Unit,
    /// The system is finite.
    Finite,
    /// A split: the order (the first `d` dependent), the factors hᵢ (in `order`'s indices, in U only), the recipe of
    /// the elimination basis of I + ⟨1 − t·∏hᵢ⟩ (empty without factors), and the recipe of J's lex basis (from the
    /// elimination basis's t-free part, or from I itself without factors).
    Split {
        /// The split's variable order.
        order: Vec<usize>,
        /// The number of dependent targets.
        d: usize,
        /// The factors hᵢ.
        factors: Vec<Poly>,
        /// The elimination basis's recipe.
        elimination: Vec<Step>,
        /// J's lex basis's recipe.
        lex: Vec<Step>,
        /// The comprehensive steps (§8.13): each crowded target and its block basis's recipe.
        groups: Vec<(usize, Vec<Step>)>,
    },
}

/// The decomposition's claim: the walk's nodes, and which parts (in walk order) were dropped as contained.
#[derive(Clone, Debug, Default)]
pub struct SplitClaim {
    /// The nodes, in visiting order.
    pub nodes: Vec<Node>,
    /// The dropped parts' indices among the parts the walk produced (unit systems produce none).
    pub dropped: Vec<usize>,
}

/// The walk (step 1 above). `None` when a split cannot be made (a basis does not certify) or there are too many parts.
pub fn parts(store: &mut ExpressionStore, inputs: &[Poly], n: usize) -> Res<Option<(Vec<Part>, Vec<Node>)>> {
    let mut out = Vec::new();
    let mut nodes = Vec::new();
    let mut stack = vec![inputs.to_vec()];
    while let Some(system) = stack.pop() {
        let g = basis_or_buchberger(&mut store.ctx, &system, n)?;
        if is_unit(&g) {
            nodes.push(Node::Unit);
            continue;
        }
        if quotient(&mut store.ctx, Order::Grevlex, &g, n)?.is_some() {
            nodes.push(Node::Finite);
            out.push(Part::Finite(system));
        } else {
            let Some(s) = split(&mut store.ctx, &g, &system, n)? else {
                return Ok(None);
            };
            let d = n - s.free.mask.count_ones() as usize;
            let lex = s.piece.lex.0;
            let mut reductions = Vec::new();
            let mut groups = Vec::new();
            for v in crowded(&lex, d, n) {
                let Some((r, recipe)) = reduce_group(&mut store.ctx, &lex, v, n)? else {
                    return Ok(None);
                };
                reductions.push(r);
                groups.push((v, recipe));
            }
            for f in s.factors.iter().rev() {
                let mut next = system.clone();
                next.push(unpermute(f, &s.free.order));
                stack.push(next);
            }
            stack.extend(degenerate(&s.free.order, &lex, &reductions).into_iter().rev());
            nodes.push(Node::Split {
                order: s.free.order.clone(),
                d,
                factors: s.factors.clone(),
                elimination: s.piece.elimination,
                lex: s.piece.lex.1,
                groups,
            });
            out.push(Part::Piece {
                order: s.free.order.clone(),
                d,
                lex,
                reductions,
            });
        }
        if out.len() + stack.len() > PARTS {
            return Ok(None);
        }
    }
    Ok(Some((out, nodes)))
}

/// `p` with one more variable, last and absent.
fn widen(p: &[Term]) -> Poly {
    p.iter()
        .map(|t| {
            let mut e = t.e.clone();
            e.push(0);
            Term { e, c: t.c.clone() }
        })
        .collect()
}

/// True when g lies in the radical of ⟨inputs⟩: the basis of inputs and 1 − y·g (y a new last variable) is {1}.
pub fn in_radical(store: &mut ExpressionStore, inputs: &[Poly], g: &[Term], n: usize) -> Res<bool> {
    let mut system: Vec<Poly> = inputs.iter().map(|p| widen(p)).collect();
    let mut last = vec![Term {
        e: vec![0; n + 1],
        c: Rational::integer(BigInt::ONE),
    }];
    for t in g {
        let mut e = t.e.clone();
        e.push(1);
        last.push(Term {
            e,
            c: r_negate(&mut store.ctx, &t.c)?,
        });
    }
    system.push(last);
    let b = basis_or_buchberger(&mut store.ctx, &system, n + 1)?;
    Ok(is_unit(&b))
}

/// True when V(inner) ⊆ V(outer): every generator of `outer` lies in the radical of `inner`.
pub fn contained(store: &mut ExpressionStore, inner: &Part, outer: &Part, n: usize) -> Res<bool> {
    let inputs = inner.generators();
    for g in outer.generators() {
        if !in_radical(store, &inputs, &g, n)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Drops (step 2 above): a finite part inside a piece, and a piece inside another piece (of two equal ones, the later
/// goes).
pub fn drop_contained(store: &mut ExpressionStore, parts: Vec<Part>, n: usize) -> Res<(Vec<Part>, Vec<usize>)> {
    let mut keep = vec![true; parts.len()];
    for i in 0..parts.len() {
        for j in 0..parts.len() {
            if i == j || !keep[j] || !matches!(parts[j], Part::Piece { .. }) || !parts[j].closed() {
                continue;
            }
            // Of two pieces with equal sets, keep the earlier one.
            if matches!(parts[i], Part::Piece { .. }) && j > i && contained(store, &parts[j], &parts[i], n)? {
                continue;
            }
            if contained(store, &parts[i], &parts[j], n)? {
                keep[i] = false;
                break;
            }
        }
    }
    let dropped = (0..parts.len()).filter(|i| !keep[*i]).collect();
    let kept = parts
        .into_iter()
        .zip(keep)
        .filter(|(_, k)| *k)
        .map(|(p, _)| p)
        .collect();
    Ok((kept, dropped))
}

/// The exclusions as extra unknowns: inputs widened to n + k, and u_k·g_k − 1 for each ≠ polynomial g_k.
fn with_exclusions(store: &mut ExpressionStore, inputs: &[Poly], nes: &[Poly], n: usize) -> Res<(Vec<Poly>, usize)> {
    let width = n + nes.len();
    let pad = |p: &[Term]| -> Poly {
        p.iter()
            .map(|t| {
                let mut e = t.e.clone();
                e.resize(width, 0);
                Term { e, c: t.c.clone() }
            })
            .collect()
    };
    let mut out: Vec<Poly> = inputs.iter().map(|p| pad(p)).collect();
    for (k, g) in nes.iter().enumerate() {
        let mut p: Poly = pad(g)
            .into_iter()
            .map(|mut t| {
                t.e[n + k] += 1;
                t
            })
            .collect();
        p.push(Term {
            e: vec![0; width],
            c: r_negate(&mut store.ctx, &Rational::integer(BigInt::ONE))?,
        });
        out.push(p);
    }
    Ok((out, width))
}

/// The points of a finite part, with the exclusions (`nes`, ≠ polynomials in target indices). `None` when an
/// exclusion leaves a system that is not finite (it never should).
pub fn finite_points(
    store: &mut ExpressionStore,
    inputs: &[Poly],
    nes: &[Poly],
    domain: Domain,
    n: usize,
) -> Res<Option<Vec<Point>>> {
    let (system, width) = with_exclusions(store, inputs, nes, n)?;
    let g = basis_or_buchberger(&mut store.ctx, &system, width)?;
    if is_unit(&g) {
        return Ok(Some(Vec::new()));
    }
    let Some(q) = quotient(&mut store.ctx, Order::Grevlex, &g, width)? else {
        return Ok(None);
    };
    Ok(Some(zero_dimensional_points(store, &q, &system, domain, n)?.points))
}

/// Step 4c: the union of a positive-dimensional system's pieces. `inputs` are the equations and `nes` the ≠
/// polynomials (target indices), and `exclusions` the same ≠ atoms as conditions over the target names.
pub fn decompose_system(
    store: &mut ExpressionStore,
    targets: &[String],
    domain: Domain,
    inputs: &[Poly],
    nes: &[Poly],
    exclusions: &[Condition],
) -> Res<(SystemResult, Option<SplitClaim>)> {
    let n = targets.len();
    let Some((all, nodes)) = parts(store, inputs, n)? else {
        return Ok((
            refuse("a positive-dimensional system whose split did not certify"),
            None,
        ));
    };
    let (kept, dropped) = drop_contained(store, all, n)?;
    let r = assemble(store, targets, domain, &kept, nes, exclusions)?;
    Ok((r, Some(SplitClaim { nodes, dropped })))
}

fn refuse(detail: &str) -> SystemResult {
    SystemResult::Refused(format!("{}: {detail} (follow-up ledger)", owners::SYSTEMS))
}

/// The answer from the kept parts: each piece by the gated route, each finite part's points (step 3 above).
pub fn assemble(
    store: &mut ExpressionStore,
    targets: &[String],
    domain: Domain,
    kept: &[Part],
    nes: &[Poly],
    exclusions: &[Condition],
) -> Res<SystemResult> {
    let n = targets.len();
    let mut sets = Vec::new();
    let mut points: Vec<Point> = Vec::new();
    for part in kept {
        match part {
            Part::Piece {
                order,
                d,
                lex,
                reductions,
            } => match gated_pieces(store, targets, domain, lex, order, *d, exclusions, reductions)? {
                Gated::Pieces(p) => sets.extend(p),
                Gated::Refused(r) => return Ok(SystemResult::Refused(r)),
            },
            Part::Finite(system) => {
                let Some(found) = finite_points(store, system, nes, domain, n)? else {
                    return Ok(refuse("an exclusion made a finite part infinite"));
                };
                'next: for p in found {
                    for q in &points {
                        let mut same = true;
                        for (a, b) in p.iter().zip(q) {
                            if compare_values(store, a, b)? != std::cmp::Ordering::Equal {
                                same = false;
                                break;
                            }
                        }
                        if same {
                            continue 'next;
                        }
                    }
                    points.push(p);
                }
            }
        }
    }
    if !points.is_empty() {
        sets.push(finite_set(targets, points)?);
    }
    let set = match sets.len() {
        0 => finite_set(targets, Vec::new())?,
        1 => sets.remove(0),
        _ => SolutionSet::Union(sets),
    };
    Ok(SystemResult::Cases(vec![crate::core::parameters::cells::ParamCase {
        conditions: Vec::new(),
        set,
    }]))
}

#[cfg(test)]
#[path = "positive_tests.rs"]
mod tests;
