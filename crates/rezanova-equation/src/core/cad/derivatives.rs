// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Derivatives where signs cannot tell two answers apart (W3a, owner's decision 24; Brown, *Solution formula
//! construction for truth invariant CADs*, thesis, 1999, ch. 4, MAKEPDF). Two cells of the letters with different
//! answers can have the same sign on every projection polynomial, so that no condition written with those signs
//! separates them (Brown's conflicting pair, Definition 10 and Theorem 1). x³ − 3a²x + 2a³ − 1 = 0 ∧ x > b is one in
//! every order of its letters (`literature/numbered-roots.md`).
//!
//! The two cells then lie, at some level, in one stack (his Lemma 1). A polynomial of that level that is zero in one of
//! them or in a cell between them, and not zero on the whole stack, has a derivative in that level's variable whose
//! sign, added to the projection, removes the pair, and adding it creates no new pair (his Theorems 2 and 3). By
//! Thom's lemma, adding every derivative always ends with no pair left; Brown adds them one at a time and stops as soon
//! as none is left, which is what is done here: the polynomial behind the most pairs first, then the lower degree, its
//! first derivative not yet in the projection. Every polynomial added keeps the decomposition a decomposition, so the
//! choice shapes the conditions, never whether they are right, and the checker proves the answer with the conditions'
//! polynomials beside the problem's.

use crate::core::algebra::recursive::{RPoly, degree, derivative};
use crate::core::cad::conditions::{LetterCell, LetterWalk, conflicts, letter_cells, sign_cases};
use crate::core::cad::decompose::{Beside, CadProblem, Decomposition, decompose_beside_in_full};
use crate::core::cad::region::{Desc, describe_decomposition};
use crate::core::execution::Res;
use crate::core::parameters::cells::ParamCase;
use crate::core::representation::evaluate::ExactValue;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::solution_set::SolutionSet;

/// The derivatives one problem may take, in one order of its letters.
const MOST_DERIVATIVES: usize = 8;

/// Sign cases of `p` (its variables `names`, the first `letters.len()` of them its letters) with derivatives added
/// until no two answers share their signs; `None` when [`MOST_DERIVATIVES`] are not enough, no derivative is left to
/// add, or a cell of the letters has no answer.
pub fn by_derivatives(
    store: &mut ExpressionStore,
    p: &CadProblem,
    names: &[String],
    letters: &[String],
    answer: &mut dyn FnMut(&Desc) -> Res<SolutionSet>,
) -> Res<Option<Vec<ParamCase>>> {
    let settled = |_: &mut ExpressionStore, _: &[ExactValue]| -> Res<bool> { Ok(true) };
    let mut extra: Vec<RPoly> = Vec::new();
    loop {
        let beside = Beside {
            polys: &extra,
            settled: &settled,
        };
        let g = decompose_beside_in_full(store, p, &beside)?;
        let desc = describe_decomposition(store, &g, names, letters.len())?;
        let walk = LetterWalk {
            names,
            p: letters.len(),
        };
        let mut cells = Vec::new();
        if letter_cells(store, &walk, (&g.root, &[]), &desc, answer, &mut cells)?.is_none() {
            return Ok(None);
        }
        let Some(pairs) = conflicts(store, &g, letters, &cells)? else {
            return Ok(None);
        };
        if pairs.is_empty() {
            return sign_cases(store, &g, letters, cells);
        }
        if extra.len() == MOST_DERIVATIVES {
            return Ok(None);
        }
        let Some(next) = next_derivative(store, &g, &cells, &pairs)? else {
            return Ok(None);
        };
        extra.push(next);
    }
}

/// The derivative to add next, of level n: for each conflicting pair, the polynomials of the level where its cells
/// share a stack that are zero in a cell of that stack from one to the other (Brown's l(a, b), sections of Lazard's
/// evaluation left out, since those vanish on the whole stack); the one behind the most pairs, then of lowest degree,
/// gives its first derivative in its own variable whose factors are not all in the projection yet.
fn next_derivative(
    store: &mut ExpressionStore,
    g: &Decomposition,
    cells: &[LetterCell],
    pairs: &[(usize, usize)],
) -> Res<Option<RPoly>> {
    // (polynomial, its level, the pairs it is zero between).
    let mut behind: Vec<(RPoly, usize, usize)> = Vec::new();
    for &(x, y) in pairs {
        store.ctx.tick(1)?;
        let (a, b) = (&cells[x].path, &cells[y].path);
        let shared = a.iter().zip(b).take_while(|(u, v)| u == v).count();
        if shared >= a.len().min(b.len()) {
            continue;
        }
        let mut parent = &g.root;
        for &place in &a[..shared] {
            let Some(next) = parent.children.as_ref().and_then(|c| c.get(place)) else {
                return Ok(None);
            };
            parent = next;
        }
        let Some(stack) = parent.children.as_deref() else {
            return Ok(None);
        };
        let (lo, hi) = (a[shared].min(b[shared]), a[shared].max(b[shared]));
        let mut zero: Vec<&RPoly> = Vec::new();
        for c in stack.get(lo..=hi).unwrap_or(&[]) {
            for s in &c.sections {
                if !s.lazard && !zero.contains(&&s.poly) {
                    zero.push(&s.poly);
                }
            }
        }
        for f in zero {
            match behind.iter_mut().find(|(q, _, _)| q == f) {
                Some(entry) => entry.2 += 1,
                None => behind.push((f.clone(), shared + 1, 1)),
            }
        }
    }
    // Stable: equal counts and degrees keep the order the pairs met them in.
    behind.sort_by(|x, y| y.2.cmp(&x.2).then(degree(&x.0).cmp(&degree(&y.0))));
    for (f, level, _) in behind {
        let mut d = f;
        loop {
            d = derivative(&mut store.ctx, &d, level)?;
            if degree(&d) < 1 {
                break;
            }
            let mut lifted = d.clone();
            for _ in level..g.n {
                lifted = RPoly::List(vec![lifted]);
            }
            if !g.projection.holds(&mut store.ctx, std::slice::from_ref(&lifted))? {
                return Ok(Some(lifted));
            }
        }
    }
    Ok(None)
}
