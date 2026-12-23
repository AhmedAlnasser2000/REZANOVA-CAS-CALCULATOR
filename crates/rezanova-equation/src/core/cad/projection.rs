// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Lazard's projection (port of `core/cad/projection.ts`, W0C-1 PORT4). From the level-n polynomials of a problem
//! down to level 1, each level's polynomials are split into contents (sent below) and primitive parts, whose
//! square-free, pairwise coprime basis B is projected to the leading and trailing coefficients and discriminants of
//! each element and the resultants of each pair, every one placed at its own true level. McCallum, Parusiński and
//! Paunescu (J. Symbolic Comput. 92, 2019) proved this projection correct for every input, with no well-orientedness
//! condition: over a cell on which the projection is Lazard-valuation-invariant, each basis element is
//! Lazard-delineable, so lifting never has to report failure.
//!
//! An equational constraint at the top level (an equation f = 0 that is a conjunct of the whole formula, f primitive
//! in xₙ) reduces the first projection to P_L(E) ∪ {res(e, g) : e ∈ E, g ∈ B \ E}, E the basis elements dividing f
//! (Nair, Davenport and Sankaran, 2019): over a cell where no element of E is nullified, every g is sign-invariant
//! on the sections of E, and off them the formula is false. Lifting checks the nullification condition and the
//! projection is recomputed without the constraint when it fails. The constraint is given by its factors: f·h = 0 is a
//! constraint too, whatever h is, which keeps h's roots among the sections (EQUATION-CHECK1 part 4).

use std::collections::BTreeSet;

use crate::core::algebra::factor_multivariate::factor_capped;
use crate::core::cad::recursive::{
    RPoly, canonical, content, coprime_basis, degree, discriminant, gcd, is_zero, key, lc, primitive, resultant, tc,
    true_level, variable,
};
use crate::core::execution::{Code, Ctx, Res, demand};

/// A projection: the basis per level.
#[derive(Clone, Debug)]
pub struct Projection {
    /// The number of levels.
    pub n: usize,
    /// `basis[k − 1]`: the level-k basis (primitive, square-free, pairwise coprime, positive degree in xₖ).
    pub basis: Vec<Vec<RPoly>>,
    /// Indices into `basis[n − 1]` of the equational constraint's factors, when one is used.
    pub equational: Option<Vec<usize>>,
}

/// An insertion-ordered set of polynomials by key (TypeScript's `Map<string, RPoly>`).
#[derive(Default)]
struct Level {
    keys: BTreeSet<String>,
    polys: Vec<RPoly>,
}

impl Level {
    fn insert(&mut self, q: RPoly) {
        if self.keys.insert(key(&q)) {
            self.polys.push(q);
        }
    }
}

/// The polynomials (any levels ≤ n) sorted into their true levels, deduplicated up to sign and integer content
/// (`sortIntoLevels`).
fn sort_into_levels(ctx: &mut Ctx, polys: &[(RPoly, usize)], n: usize) -> Res<Vec<Vec<RPoly>>> {
    let mut levels: Vec<Level> = (0..n).map(|_| Level::default()).collect();
    for (poly, level) in polys {
        let (t, p) = true_level(poly, *level);
        if t == 0 {
            continue;
        }
        let q = canonical(ctx, &p, t)?;
        levels[t - 1].insert(q);
    }
    Ok(levels.into_iter().map(|l| l.polys).collect())
}

impl Projection {
    /// Whether the projection already holds every irreducible factor of these polynomials (of level n), so that taking
    /// them too would change nothing. With an equational constraint, those of the last level must be its factors.
    pub fn holds(&self, ctx: &mut Ctx, polys: &[RPoly]) -> Res<bool> {
        let mut pending = sort_into_levels(
            ctx,
            &polys.iter().map(|p| (p.clone(), self.n)).collect::<Vec<_>>(),
            self.n,
        )?;
        for k in (1..=self.n).rev() {
            let mut known = BTreeSet::new();
            for (i, b) in self.basis[k - 1].iter().enumerate() {
                if k < self.n || self.equational.as_ref().is_none_or(|e| e.contains(&i)) {
                    known.insert(key(&canonical(ctx, b, k)?));
                }
            }
            for f in std::mem::take(&mut pending[k - 1]) {
                ctx.tick(1)?;
                if k > 1 {
                    let c = content(ctx, &f, k)?;
                    for (m, l) in sort_into_levels(ctx, &[(c, k - 1)], k - 1)?.into_iter().enumerate() {
                        pending[m].extend(l);
                    }
                }
                let pp = primitive(ctx, &f, k)?;
                if degree(&pp) <= 0 {
                    continue;
                }
                let Some(found) = factor_capped(ctx, &pp, k)? else {
                    return Ok(false);
                };
                for (g, _) in found.factors {
                    if degree(&g) > 0 && !known.contains(&key(&canonical(ctx, &g, k)?)) {
                        return Ok(false);
                    }
                }
            }
        }
        Ok(true)
    }
}

/// Lazard's projection of the inputs (polynomials of level ≤ n), optionally with an equational constraint of level
/// n (`project`).
/// W2d profile section (feature `profile` only): the work of `project`.
pub fn project(ctx: &mut Ctx, inputs: &[(RPoly, usize)], n: usize, constraint: Option<&[RPoly]>) -> Res<Projection> {
    #[cfg(feature = "profile")]
    crate::core::profile::open();
    let start = ctx.usage().0;
    let r = project_profiled(ctx, inputs, n, constraint);
    #[cfg(feature = "profile")]
    crate::core::profile::close("cad_project", ctx.usage().0 - start);
    let _ = start;
    r
}

fn project_profiled(
    ctx: &mut Ctx,
    inputs: &[(RPoly, usize)],
    n: usize,
    constraint: Option<&[RPoly]>,
) -> Res<Projection> {
    let mut pending = sort_into_levels(ctx, inputs, n)?;
    let mut basis: Vec<Vec<RPoly>> = vec![Vec::new(); n];
    let mut equational = None;
    for k in (1..=n).rev() {
        ctx.tick(1)?;
        let mut below: Vec<(RPoly, usize)> = Vec::new();
        let mut prims: Vec<RPoly> = Vec::new();
        for f in pending[k - 1].clone() {
            if k > 1 {
                below.push((content(ctx, &f, k)?, k - 1));
            }
            let mut pp = primitive(ctx, &f, k)?;
            // A power of xₖ splits off (x³ + cyx² − ayx is x·(x² + cyx − ay)): its roots then get closed forms.
            if degree(&pp) > 0 && is_zero(&pp.list()[0]) {
                let shift = pp.list().iter().take_while(|c| is_zero(c)).count();
                prims.push(variable(k, k));
                pp = RPoly::List(pp.list()[shift..].to_vec());
            }
            if degree(&pp) > 0 {
                #[cfg(feature = "profile")]
                crate::core::profile::shape_int("cad", k - 1, &crate::core::cad::recursive::terms(&pp, k));
                // W2c: the irreducible factors, so that those of degree ≤ 2 in xₖ get closed forms and the
                // resultants are taken of smaller polynomials; past the cap, the primitive part as before.
                match factor_capped(ctx, &pp, k)? {
                    Some(f) if f.factors.len() > 1 => prims.extend(f.factors.into_iter().map(|(g, _)| g)),
                    _ => prims.push(pp),
                }
            }
        }
        let b = coprime_basis(ctx, &prims, k)?;
        basis[k - 1] = b.clone();
        if k == 1 {
            break;
        }
        let e = match (k == n, constraint) {
            (true, Some(c)) => {
                let mut e = Vec::new();
                for (i, bi) in b.iter().enumerate() {
                    for f in c {
                        if degree(&gcd(ctx, bi, f, k)?) > 0 {
                            e.push(i);
                            break;
                        }
                    }
                }
                demand(
                    !e.is_empty(),
                    Code::VerificationFailed,
                    "an equational constraint without basis factors",
                )?;
                equational = Some(e.clone());
                Some(e)
            }
            _ => None,
        };
        let projected = |i: usize| e.as_ref().is_none_or(|e| e.contains(&i));
        for (i, f) in b.iter().enumerate() {
            if !projected(i) {
                continue;
            }
            below.push((lc(f), k - 1));
            below.push((tc(f), k - 1));
            if degree(f) >= 2 {
                below.push((discriminant(ctx, f, k)?, k - 1));
            }
        }
        for i in 0..b.len() {
            for j in 0..i {
                if !projected(i) && !projected(j) {
                    continue;
                }
                ctx.tick(1)?;
                let r = resultant(ctx, &b[j], &b[i], k)?;
                demand(
                    !is_zero(&r),
                    Code::VerificationFailed,
                    "coprime basis elements with a zero resultant",
                )?;
                below.push((r, k - 1));
            }
        }
        let lower = sort_into_levels(ctx, &below, k - 1)?;
        for m in 1..k {
            let mut seen: BTreeSet<String> = pending[m - 1].iter().map(key).collect();
            for p in &lower[m - 1] {
                if seen.insert(key(p)) {
                    pending[m - 1].push(p.clone());
                }
            }
        }
    }
    Ok(Projection { n, basis, equational })
}
