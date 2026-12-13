// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2e step 4 (`docs/architecture/equation/w2-spec.md` §8.10; decisions 87–96): a positive-dimensional system is
//! split into pieces. This file holds step 4b, the choice of free targets and one split.
//!
//! - **Dimension** (Kredel–Weispfenning, Theorem 2.1, with Carra-Ferro's extension to a reduced basis in any order):
//!   the maximal sets S with no leading monomial of the certified reduced grevlex basis in S's variables alone. These
//!   are the *strongly* independent sets for grevlex, and dim I is the largest size.
//! - **The free targets U** (decision 93): among the sets of size dim I, the one whose dependent targets have the
//!   smallest summed largest degrees in the inputs, ties going to the latest targets. A set can be independent
//!   (I ∩ ℚ[S] = {0}) without being strongly independent for grevlex: the twisted cubic y = x², z = x³ has only {z}
//!   from grevlex, yet {x} is independent and far simpler. So a candidate scoring better than the best grevlex set is
//!   tested by its own lex basis, with S last, which the split needs anyway. At most `TESTS` candidates are tested;
//!   the choice only picks the route, so every answer stays exact.
//! - **The split** (Gianni–Trager–Zacharias, Proposition 3.7 and §8). In the certified lex basis with X∖U first and U
//!   last, h is the product of the distinct irreducible factors hᵢ of the leading coefficients in ℚ[U]. Then
//!   V(I) = V(J) ∪ ⋃ V(I + ⟨hᵢ⟩), with the piece J = I : h^∞ read from the certified basis of I + ⟨1 − t·h⟩ in a
//!   block order with t first (decision 95: that recipe proves J = I : h^∞ exactly). Each rest is a new system.
//!
//! Variables keep their target indices until `permutation` reorders them: dependents first (in target order), then the
//! free targets (in target order).

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::factor_multivariate::factor_capped;
use crate::core::algebra::integer::{iexact, igcd, imul};
use crate::core::algebra::multivariate::{build, is_constant};
use crate::core::algebra::rational::{Rational, r_multiply, rational};
use crate::core::algebra::recursive::{RPoly, key, terms};
use crate::core::execution::{Ctx, Res};
use crate::core::systems::cover::{CertifiedBasis, certified_basis_in};
use crate::core::systems::groebner::{Order, Poly, Term, normalize};
use crate::core::systems::monomial::TermOrder;

/// Candidates tested by their own lex basis before the best grevlex set is taken (decision 93).
pub const TESTS: usize = 4;

/// The variables a monomial involves, as a bit mask (variable j is bit j).
fn support(e: &[u64]) -> u32 {
    e.iter()
        .enumerate()
        .filter(|(_, d)| **d > 0)
        .fold(0, |m, (j, _)| m | (1 << j))
}

/// True when no leading monomial lies in T(S): S is strongly independent for the basis whose leading supports are
/// `supports` (Kredel–Weispfenning, Theorem 2.1).
fn strongly_independent(supports: &[u32], s: u32) -> bool {
    supports.iter().all(|m| m & !s != 0)
}

/// The maximal strongly independent sets of `n` variables for a basis with these leading monomials (DIMREC,
/// Kredel–Weispfenning §3), as bit masks in increasing order. Empty for the unit ideal.
pub fn independent_sets(ctx: &mut Ctx, lms: &[Vec<u64>], n: usize) -> Res<Vec<u32>> {
    let supports: Vec<u32> = lms.iter().map(|e| support(e)).collect();
    if n > 31 || supports.contains(&0) {
        return Ok(Vec::new());
    }
    fn rec(ctx: &mut Ctx, supports: &[u32], n: usize, s: u32, k: usize, out: &mut Vec<u32>) -> Res<()> {
        for j in k..n {
            ctx.tick(supports.len() as u64 + 1)?;
            let t = s | (1 << j);
            if strongly_independent(supports, t) {
                rec(ctx, supports, n, t, j + 1, out)?;
            }
        }
        ctx.tick((n * supports.len()) as u64 + 1)?;
        if (0..n).all(|j| s & (1 << j) != 0 || !strongly_independent(supports, s | (1 << j))) {
            out.push(s);
        }
        Ok(())
    }
    let mut out = Vec::new();
    rec(ctx, &supports, n, 0, 0, &mut out)?;
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

/// The dimension: the largest size of a maximal strongly independent set (Kredel–Weispfenning, Theorem 2.3 with
/// Carra-Ferro), or `None` for the unit ideal.
pub fn dimension(sets: &[u32]) -> Option<usize> {
    sets.iter().map(|s| s.count_ones() as usize).max()
}

/// Decision 93's score of a free set: Σ over the dependent targets of their largest degree in the inputs.
pub fn score(inputs: &[Poly], n: usize, free: u32) -> u64 {
    (0..n)
        .filter(|j| free & (1 << j) == 0)
        .map(|j| inputs.iter().flatten().map(|t| t.e[j]).max().unwrap_or(0))
        .sum()
}

/// Every set of `n` variables of size `dim`, best first under decision 93: lowest score, then the latest targets
/// (the larger mask).
pub fn candidates(inputs: &[Poly], n: usize, dim: usize) -> Vec<u32> {
    let mut all: Vec<u32> = (0..(1u32 << n)).filter(|m| m.count_ones() as usize == dim).collect();
    all.sort_by_key(|m| (score(inputs, n, *m), std::cmp::Reverse(*m)));
    all
}

/// The variable order of a split: the dependent targets, then the free ones, each in target order.
pub fn permutation(free: u32, n: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..n).filter(|j| free & (1 << j) == 0).collect();
    order.extend((0..n).filter(|j| free & (1 << j) != 0));
    order
}

/// A polynomial in target indices, rewritten in the order's indices (new variable i is target `order[i]`).
pub fn permute(p: &[Term], order: &[usize]) -> Poly {
    p.iter()
        .map(|t| Term {
            e: order.iter().map(|&j| t.e[j]).collect(),
            c: t.c.clone(),
        })
        .collect()
}

/// The inverse of `permute`.
pub fn unpermute(p: &[Term], order: &[usize]) -> Poly {
    p.iter()
        .map(|t| {
            let mut e = vec![0; order.len()];
            for (i, &j) in order.iter().enumerate() {
                e[j] = t.e[i];
            }
            Term { e, c: t.c.clone() }
        })
        .collect()
}

/// True when every term of `p` (in the order's indices) involves only the last `free` variables.
fn in_free(p: &[Term], d: usize) -> bool {
    p.iter().all(|t| t.e[..d].iter().all(|x| *x == 0))
}

/// The certified lex basis of the inputs in the order's indices (`None` when no prime certifies).
fn lex_basis(ctx: &mut Ctx, inputs: &[Poly], order: &[usize]) -> Res<Option<CertifiedBasis>> {
    let permuted: Vec<Poly> = inputs.iter().map(|p| permute(p, order)).collect();
    certified_basis_in(ctx, &permuted, order.len(), TermOrder::Lex)
}

/// The free targets chosen (a mask) and the certified lex basis of the inputs in that split's order.
pub struct Free {
    /// The free targets, a bit mask over target indices.
    pub mask: u32,
    /// The dependents, then the free targets.
    pub order: Vec<usize>,
    /// The certified lex basis of the inputs in `order`'s indices, with its recipe.
    pub lex: CertifiedBasis,
}

/// Decision 93: the free targets of a positive-dimensional ideal from its certified reduced grevlex basis, and the
/// lex basis of that split. `None` for a finite or unit ideal, or when no basis certifies.
pub fn choose_free(ctx: &mut Ctx, grevlex: &[Poly], inputs: &[Poly], n: usize) -> Res<Option<Free>> {
    let lms: Vec<Vec<u64>> = grevlex.iter().filter_map(|p| p.first()).map(|t| t.e.clone()).collect();
    let sets = independent_sets(ctx, &lms, n)?;
    let Some(dim) = dimension(&sets) else {
        return Ok(None);
    };
    if dim == 0 {
        return Ok(None);
    }
    let strong: Vec<u32> = sets.into_iter().filter(|s| s.count_ones() as usize == dim).collect();
    let mut tested = 0;
    for mask in candidates(inputs, n, dim) {
        let order = permutation(mask, n);
        let d = n - dim;
        if strong.contains(&mask) {
            let Some(lex) = lex_basis(ctx, inputs, &order)? else {
                return Ok(None);
            };
            return Ok(Some(Free { mask, order, lex }));
        }
        // An input in ℚ[S] already shows S is dependent.
        if tested == TESTS || inputs.iter().any(|p| in_free(&permute(p, &order), d)) {
            continue;
        }
        tested += 1;
        let Some(lex) = lex_basis(ctx, inputs, &order)? else {
            continue;
        };
        if !lex.0.iter().any(|g| in_free(g, d)) {
            return Ok(Some(Free { mask, order, lex }));
        }
    }
    Ok(None)
}

/// The leading coefficients in ℚ[U] of a lex basis whose last `n − d` variables are U, each as a polynomial in the
/// same n indices (the first d exponents zero). `None` if an element lies in ℚ[U] (U is then not independent).
pub fn leading_coefficients(lex: &[Poly], d: usize) -> Option<Vec<Poly>> {
    let mut out = Vec::with_capacity(lex.len());
    for g in lex {
        let x = &g.first()?.e[..d];
        if x.iter().all(|v| *v == 0) {
            return None;
        }
        out.push(
            g.iter()
                .filter(|t| t.e[..d] == *x)
                .map(|t| {
                    let mut e = t.e.clone();
                    e[..d].iter_mut().for_each(|v| *v = 0);
                    Term { e, c: t.c.clone() }
                })
                .collect(),
        );
    }
    Some(out)
}

/// `p` (its first d exponents zero) as an integer polynomial in the m = n − d variables of U, scaled by the common
/// denominator.
fn to_integer(ctx: &mut Ctx, p: &[Term], d: usize) -> Res<RPoly> {
    let m = p.first().map_or(0, |t| t.e.len()) - d;
    let mut den = BigInt::ONE;
    for t in p {
        let g = igcd(ctx, &den, &t.c.den)?;
        let q = iexact(ctx, &t.c.den, &g)?;
        den = imul(ctx, &den, &q)?;
    }
    let mut list = Vec::with_capacity(p.len());
    for t in p {
        let q = iexact(ctx, &den, &t.c.den)?;
        list.push((t.e[d..].iter().map(|v| *v as usize).collect(), imul(ctx, &t.c.num, &q)?));
    }
    build(ctx, list, m)
}

/// An integer polynomial in U's m variables, back in n indices with the first d exponents zero.
fn from_integer(ctx: &mut Ctx, a: &RPoly, d: usize, m: usize) -> Res<Poly> {
    let mut out = Vec::new();
    for (e, c) in terms(a, m) {
        let mut full = vec![0u64; d];
        full.extend(e.iter().map(|v| *v as u64));
        out.push(Term {
            e: full,
            c: rational(ctx, c, BigInt::ONE)?,
        });
    }
    normalize(ctx, Order::Lex, &out)
}

/// The distinct irreducible non-constant factors of the leading coefficients, in n indices. If a factorization
/// exceeds its cap, that coefficient itself stands in: V(I + ⟨∏ hᵢ⟩) = ⋃ V(I + ⟨hᵢ⟩) for any factors, irreducible
/// or not.
pub fn distinct_factors(ctx: &mut Ctx, lcs: &[Poly], d: usize, n: usize) -> Res<Vec<Poly>> {
    let m = n - d;
    let mut seen: BTreeMap<String, RPoly> = BTreeMap::new();
    for c in lcs {
        let a = to_integer(ctx, c, d)?;
        if is_constant(&a, m) {
            continue;
        }
        match factor_capped(ctx, &a, m)? {
            Some(f) => {
                for (h, _) in f.factors {
                    seen.entry(key(&h)).or_insert(h);
                }
            }
            None => {
                seen.entry(key(&a)).or_insert(a);
            }
        }
    }
    let mut out = Vec::with_capacity(seen.len());
    for h in seen.values() {
        out.push(from_integer(ctx, h, d, m)?);
    }
    Ok(out)
}

/// The product of polynomials in n indices.
pub fn product(ctx: &mut Ctx, factors: &[Poly], n: usize) -> Res<Poly> {
    let mut acc: BTreeMap<Vec<u64>, Rational> = BTreeMap::new();
    acc.insert(vec![0; n], Rational::integer(BigInt::ONE));
    for f in factors {
        let mut next: BTreeMap<Vec<u64>, Rational> = BTreeMap::new();
        for (e, c) in &acc {
            for t in f {
                ctx.tick(1)?;
                let k: Vec<u64> = e.iter().zip(&t.e).map(|(a, b)| a + b).collect();
                let v = r_multiply(ctx, c, &t.c)?;
                match next.get_mut(&k) {
                    Some(s) => *s = crate::core::algebra::rational::r_add(ctx, s, &v)?,
                    None => {
                        next.insert(k, v);
                    }
                }
            }
        }
        next.retain(|_, c| !c.is_zero());
        acc = next;
    }
    let terms: Vec<Term> = acc.into_iter().map(|(e, c)| Term { e, c }).collect();
    normalize(ctx, Order::Lex, &terms)
}

/// The elimination inputs of decision 95, in n + 1 variables with t first: each input shifted, and 1 − t·h.
pub fn elimination_inputs(ctx: &mut Ctx, inputs: &[Poly], h: &[Term]) -> Res<Vec<Poly>> {
    let shift = |p: &[Term]| -> Poly {
        p.iter()
            .map(|t| {
                let mut e = vec![0u64];
                e.extend(t.e.iter().copied());
                Term { e, c: t.c.clone() }
            })
            .collect()
    };
    let mut out: Vec<Poly> = inputs.iter().map(|p| shift(p)).collect();
    let n = h.first().map_or(0, |t| t.e.len());
    let mut last = vec![Term {
        e: vec![0; n + 1],
        c: Rational::integer(BigInt::ONE),
    }];
    for t in h {
        let mut e = vec![1u64];
        e.extend(t.e.iter().copied());
        last.push(Term {
            e,
            c: crate::core::algebra::rational::r_negate(ctx, &t.c)?,
        });
    }
    out.push(last);
    Ok(out)
}

/// The piece J = I : h^∞ of decision 95, in the split's indices: the certified elimination basis of I + ⟨1 − t·h⟩
/// (t first, block order), its t-free part, and that part's certified lex basis. Returns J's lex basis with the two
/// recipes, or `None` when a basis does not certify.
pub struct Piece {
    /// J's certified reduced lex basis.
    pub lex: CertifiedBasis,
    /// The recipe of the elimination basis (inputs: `elimination_inputs`).
    pub elimination: Vec<crate::core::systems::signature::Step>,
}

/// See [`Piece`].
pub fn saturate(ctx: &mut Ctx, inputs: &[Poly], h: &[Term], n: usize) -> Res<Option<Piece>> {
    let elim = elimination_inputs(ctx, inputs, h)?;
    let Some((basis, elimination)) = certified_basis_in(ctx, &elim, n + 1, TermOrder::Block(1))? else {
        return Ok(None);
    };
    let free: Vec<Poly> = basis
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
        .collect();
    let Some(lex) = certified_basis_in(ctx, &free, n, TermOrder::Lex)? else {
        return Ok(None);
    };
    Ok(Some(Piece { lex, elimination }))
}

/// One split of a positive-dimensional ideal (step 4b): the free targets, the piece J and the rests' extra
/// equations, all in the split's indices.
pub struct Split {
    /// The free targets and the lex basis of I.
    pub free: Free,
    /// The distinct factors hᵢ (in U only); empty when every leading coefficient is constant.
    pub factors: Vec<Poly>,
    /// J = I : h^∞, or I itself when there are no factors.
    pub piece: Piece,
}

/// Step 4b: split I (its `inputs` and certified reduced grevlex basis, in target indices). `None` for a finite or
/// unit ideal, or when a basis does not certify.
pub fn split(ctx: &mut Ctx, grevlex: &[Poly], inputs: &[Poly], n: usize) -> Res<Option<Split>> {
    let Some(free) = choose_free(ctx, grevlex, inputs, n)? else {
        return Ok(None);
    };
    let d = n - free.mask.count_ones() as usize;
    let Some(lcs) = leading_coefficients(&free.lex.0, d) else {
        return Ok(None);
    };
    let factors = distinct_factors(ctx, &lcs, d, n)?;
    let permuted: Vec<Poly> = inputs.iter().map(|p| permute(p, &free.order)).collect();
    let piece = if factors.is_empty() {
        Piece {
            lex: free.lex.clone(),
            elimination: Vec::new(),
        }
    } else {
        let h = product(ctx, &factors, n)?;
        let Some(piece) = saturate(ctx, &permuted, &h, n)? else {
            return Ok(None);
        };
        piece
    };
    Ok(Some(Split { free, factors, piece }))
}

#[cfg(test)]
#[path = "decompose_tests.rs"]
mod tests;
