// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2d (`docs/architecture/equation/w2-spec.md` §7.2.4, decision 42): homogeneity for bound variables.
//!
//! **When it applies.** Every atom is homogeneous, of some degree dᵢ, in a set S of variables of the innermost
//! quantifier block (S the largest such subset, the first found in a fixed order). The block's quantifier is Q.
//!
//! **The split** is on S's outermost variable v. For a fixed v ≠ 0, ũ ↦ |v|·ũ on the other variables of S is a
//! bijection of ℝ through the block's quantifiers, and each atom's polynomial is scaled by |v|^dᵢ > 0, so no
//! relation's truth changes: Q over v > 0 is the formula at v = 1, and Q over v < 0 the formula at v = −1. At v = 0
//! the atoms are homogeneous in S ∖ {v}, and the split recurses. The cases are joined by ∧ under ∀ and by ∨ under ∃,
//! inside the block's quantifiers, since ∀ distributes over ∧ and ∃ over ∨ (which is why S lies in the innermost
//! block). When every dᵢ is even, the formula at v = −1 is the one at v = 1 with the other variables of S negated,
//! another bijection, and that case is dropped.
//!
//! The result has one variable fewer (v) and the same free variables, so its free cells carry the same truths. The
//! verifier's second decomposition does not use it, and so re-checks it.
//!
//! **Off by default** (decision 52, `CadSettings::homogeneity`). The CAD already exploits homogeneity: projecting a
//! homogeneous polynomial gives homogeneous ones, which factor. On case 8 (IMO 2006 P3), the only bound-homogeneous
//! case measured, the split's v = 0 cases added cross-resultants that took the projection from 1.5·10⁸ to 4.6·10⁹
//! units, and the run stopped instead of solving in 10 s.

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::cad::decompose::{CadAtom, CadFormula, CadProblem, Quantifier};
use crate::core::cad::recursive::{RPoly, permute, substitute, terms};
use crate::core::execution::{Ctx, Res};

/// a's degree in the variables `s` (levels) when every term has the same total degree in them; 0 for a = 0.
fn degree_in(a: &RPoly, n: usize, s: &[usize]) -> Option<usize> {
    let mut d: Option<usize> = None;
    for (e, _) in terms(a, n) {
        let t: usize = s.iter().map(|v| e[v - 1]).sum();
        match d {
            None => d = Some(t),
            Some(x) if x != t => return None,
            _ => {}
        }
    }
    Some(d.unwrap_or(0))
}

/// The subsets of `block` from the largest down, each in increasing order, larger ones first and, at one size, in
/// lexicographic order.
fn subsets(block: &[usize]) -> Vec<Vec<usize>> {
    let b = block.len();
    let mut out: Vec<Vec<usize>> = (1..(1usize << b))
        .map(|mask| (0..b).filter(|i| mask & (1 << i) != 0).map(|i| block[i]).collect())
        .collect();
    out.sort_by(|x: &Vec<usize>, y: &Vec<usize>| y.len().cmp(&x.len()).then_with(|| x.cmp(y)));
    out
}

fn remap(f: &CadFormula, map: &[usize]) -> CadFormula {
    match f {
        CadFormula::Atom(i) => CadFormula::Atom(map[*i]),
        CadFormula::And(args) => CadFormula::And(args.iter().map(|g| remap(g, map)).collect()),
        CadFormula::Or(args) => CadFormula::Or(args.iter().map(|g| remap(g, map)).collect()),
    }
}

/// The problem split on its homogeneity in bound variables (module docs), or `None` when it does not apply: no
/// quantifier, no atom homogeneous in any subset of the innermost block, or no variable left after the split.
pub fn split(ctx: &mut Ctx, problem: &CadProblem) -> Res<Option<CadProblem>> {
    let Some(q) = problem.quantifiers.as_deref() else {
        return Ok(None);
    };
    let n = problem.n;
    if q.is_empty() || n < 2 {
        return Ok(None);
    }
    let free = n - q.len();
    let last = q[q.len() - 1];
    let mut start = q.len();
    while start > 0 && q[start - 1] == last {
        start -= 1;
    }
    let block: Vec<usize> = (free + start + 1..=n).collect();
    let Some(s) = subsets(&block)
        .into_iter()
        .find(|s| problem.atoms.iter().all(|a| degree_in(&a.poly, n, s).is_some()))
    else {
        return Ok(None);
    };
    let even = problem
        .atoms
        .iter()
        .all(|a| degree_in(&a.poly, n, &s).is_some_and(|d| d % 2 == 0));
    // The cases: v = 1 (and v = −1 unless every degree is even), then v = 0 with the split on the next variable.
    let mut cases: Vec<Vec<(usize, i64)>> = Vec::new();
    let mut zeros: Vec<(usize, i64)> = Vec::new();
    for &w in &s {
        for value in if even { &[1][..] } else { &[1, -1][..] } {
            let mut c = zeros.clone();
            c.push((w, *value));
            cases.push(c);
        }
        zeros.push((w, 0));
    }
    cases.push(zeros);
    let v = s[0];
    let order: Vec<usize> = (1..=n)
        .map(|i| match i.cmp(&v) {
            std::cmp::Ordering::Less => i,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => i - 1,
        })
        .collect();
    let mut atoms: Vec<CadAtom> = Vec::new();
    let mut parts = Vec::with_capacity(cases.len());
    for case in &cases {
        let mut map = Vec::with_capacity(problem.atoms.len());
        for a in &problem.atoms {
            ctx.tick(1)?;
            let mut p = a.poly.clone();
            for (level, value) in case {
                let x = rational(ctx, BigInt::from(*value), BigInt::ONE)?;
                p = substitute(ctx, &p, n, *level, &x)?;
            }
            let p = permute(ctx, &p, n, &order, n - 1)?;
            let at = match atoms.iter().position(|b| b.op == a.op && b.poly == p) {
                Some(i) => i,
                None => {
                    atoms.push(CadAtom { poly: p, op: a.op });
                    atoms.len() - 1
                }
            };
            map.push(at);
        }
        parts.push(remap(&problem.formula, &map));
    }
    #[cfg(feature = "profile")]
    crate::core::profile::count("homogeneity_split", 0, even);
    let mut quantifiers = q.to_vec();
    quantifiers.remove(v - free - 1);
    Ok(Some(CadProblem {
        n: n - 1,
        atoms,
        formula: if last == Quantifier::Forall {
            CadFormula::And(parts)
        } else {
            CadFormula::Or(parts)
        },
        constraints: None,
        quantifiers: Some(quantifiers),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subsets_come_largest_first() {
        assert_eq!(
            subsets(&[2, 3, 4]),
            vec![
                vec![2, 3, 4],
                vec![2, 3],
                vec![2, 4],
                vec![3, 4],
                vec![2],
                vec![3],
                vec![4]
            ]
        );
    }
}
