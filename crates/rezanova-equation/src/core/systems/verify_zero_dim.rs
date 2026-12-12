//! Exact point evidence for a finite polynomial system inside one number field (port of
//! `core/systems/verify-zero-dim.ts`, W0C-1 PORT4; NEW-EQUATION-RESPONSIVE1).
//!
//! Substituting a point whose coordinates are separate algebraic numbers into an equation multiplies numbers of
//! different fields. Instead, with the certified basis's multiplication matrices and its Hermite count N of distinct
//! solutions:
//!
//! 1. A separating t = Σ cᵥ·xᵥ gives a square-free f of degree N and coordinates xᵥ = rᵥ(t) in ℚ[t]/(f) (the rational
//!    univariate representation, with g₁ inverted modulo f).
//! 2. Exact checks in ℚ[t]/(f), by polynomial remainders: Σ cᵥ·rᵥ ≡ t (so distinct roots of f give distinct points),
//!    and every equation of the extended system is ≡ 0. So the N points (rᵥ(τ)) for f(τ) = 0 are N distinct
//!    solutions: all of them.
//! 3. Each claimed point equals the point of one root τ: per coordinate, its defining polynomial m vanishes at rᵥ(τ)
//!    exactly, and certified disks single out the same root of m for both. Distinct claimed points meet distinct roots.
//!
//! `false` (nothing proven, nothing refuted) when the claimed coordinates are not exact algebraic numbers or g₁ is not
//! invertible; the caller then substitutes the points as before. A failed exact check is a refutation.

use std::collections::BTreeSet;

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::QQ;
use crate::core::algebra::factor::factor_q;
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::polynomial_division::{divide_with_remainder, integer_to_rational};
use crate::core::algebra::polynomial_gcd::extended_gcd_q;
use crate::core::algebra::rational::{Rational, r_negate, rational};
use crate::core::decision::algebraic_coefficients::{Disk, disk_of};
use crate::core::execution::{Code, Ctx, EqError, Res, measured};
use crate::core::representation::evaluate::{EvaluationDomain, ExactValue};
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::solution_set::{Point, PointValue};
use crate::core::systems::groebner::Poly;
use crate::core::systems::zero_dim::{Matrix, disk_poly, meets, roots_of, univariate};

fn fail<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::VerificationFailed,
        reason,
    })
}

fn exact(v: &PointValue) -> Option<ExactValue> {
    match v {
        PointValue::Rational(q) => Some(ExactValue::Rational(q.clone())),
        PointValue::Algebraic { root, .. } => Some(ExactValue::Algebraic((**root).clone())),
        _ => None,
    }
}

/// Whether the points are all the solutions of the extended system, proven in one number field
/// (`verifyPointsInNumberField`).
pub fn verify_points_in_number_field(
    store: &mut ExpressionStore,
    domain: EvaluationDomain,
    vars: &[Matrix],
    rank: usize,
    extended: &[Poly],
    points: &[Point],
    n: usize,
) -> Res<bool> {
    if rank == 0 || points.iter().any(|p| p[..n].iter().any(|v| exact(v).is_none())) {
        return Ok(false);
    }
    // W2e Gate 0 sections (feature `profile` only).
    let rur = measured!("v_rur", store.ctx, {
        (|| -> Res<Option<_>> {
            let ctx = &mut store.ctx;
            let u = univariate(ctx, vars, rank)?;
            let f = u.f.clone();
            let g1 = u.g(ctx, None)?;
            let inverse = extended_gcd_q(ctx, &g1, &f)?;
            ctx.tick(1)?;
            if poly::degree(&inverse.gcd) != 0 {
                return Ok(None);
            }
            let mut r = Vec::with_capacity(vars.len());
            for m in vars {
                let gm = u.g(ctx, Some(m))?;
                let p = poly::mul::<QQ>(ctx, &gm, &inverse.s)?;
                r.push(modulo(ctx, &p, &f)?);
            }
            Ok(Some((u, f, r)))
        })()
    })?;
    let Some((u, f, r)) = rur else {
        return Ok(false);
    };
    #[cfg(feature = "profile")]
    {
        use crate::core::profile::{bits, systems_note};
        systems_note("eliminant_degree", f.len().saturating_sub(1) as u64);
        systems_note("eliminant_bits", bits(&f));
        systems_note("rur_bits", bits(r.iter().flatten()));
    }
    let reproduced = measured!("v_separating", store.ctx, {
        (|| -> Res<bool> {
            let ctx = &mut store.ctx;
            let mut t = poly::zero::<QQ>(ctx)?;
            for (v, rv) in r.iter().enumerate() {
                let s = poly::scale::<QQ>(ctx, rv, &u.cs[v])?;
                t = poly::add::<QQ>(ctx, &t, &s)?;
            }
            let left = modulo(ctx, &t, &f)?;
            let z = rational(ctx, BigInt::ZERO, BigInt::ONE)?;
            let o = rational(ctx, BigInt::ONE, BigInt::ONE)?;
            let x = poly::make::<QQ>(ctx, vec![z, o])?;
            let right = modulo(ctx, &x, &f)?;
            poly::equal::<QQ>(ctx, &left, &right)
        })()
    })?;
    if !reproduced {
        return fail("the separating element is not reproduced");
    }
    let satisfied = measured!("v_substitute", store.ctx, {
        (|| -> Res<bool> {
            for eq in extended {
                let at = evaluate_at(&mut store.ctx, eq, &r, &f)?;
                store.ctx.tick(1)?;
                if !at.is_empty() {
                    return Ok(false);
                }
            }
            Ok(true)
        })()
    })?;
    if !satisfied {
        return fail("a solution of the representation does not satisfy the system");
    }
    let taus = measured!("v_roots", store.ctx, {
        (|| -> Res<Vec<_>> {
            let mut taus = Vec::new();
            for tau in roots_of(store, &f, domain)? {
                let factor = factor_of(&mut store.ctx, &tau)?;
                taus.push((tau, factor));
            }
            Ok(taus)
        })()
    })?;
    if taus.len() != points.len() {
        return fail("the number of points differs from the number of solutions");
    }
    let matched = measured!("v_match", store.ctx, {
        (|| -> Res<bool> {
            let mut used = BTreeSet::new();
            for p in points {
                let mut k = None;
                for (i, (tau, factor)) in taus.iter().enumerate() {
                    if used.contains(&i) {
                        continue;
                    }
                    let mut all = true;
                    for (j, v) in p[..n].iter().enumerate() {
                        let value = exact(v).expect("an exact coordinate");
                        let same = measured!(
                            "v_same_root",
                            store.ctx,
                            same_root(store, &value, &r[j], tau, factor, &f)
                        )?;
                        #[cfg(feature = "profile")]
                        crate::core::profile::count("v_same_root differs", 0, !same);
                        if !same {
                            all = false;
                            break;
                        }
                    }
                    if all {
                        k = Some(i);
                        break;
                    }
                }
                let Some(k) = k else {
                    return Ok(false);
                };
                used.insert(k);
            }
            Ok(true)
        })()
    })?;
    if !matched {
        return fail("a claimed point does not satisfy the system");
    }
    Ok(true)
}

/// p mod f.
fn modulo(ctx: &mut Ctx, p: &[Rational], f: &[Rational]) -> Res<Vec<Rational>> {
    Ok(divide_with_remainder::<QQ>(ctx, p, f)?.1)
}

/// e(r₁(t), …, r_w(t)) mod f for a polynomial e of the extended system (`evaluateAt`).
fn evaluate_at(ctx: &mut Ctx, e: &Poly, r: &[Vec<Rational>], f: &[Rational]) -> Res<Vec<Rational>> {
    let mut powers: Vec<Vec<Vec<Rational>>> = Vec::with_capacity(r.len());
    for rv in r {
        powers.push(vec![poly::one::<QQ>(ctx)?, rv.clone()]);
    }
    let mut sum = poly::zero::<QQ>(ctx)?;
    for term in e {
        ctx.tick(1)?;
        let mut product = poly::constant::<QQ>(ctx, term.c.clone())?;
        for (v, k) in term.e.iter().enumerate() {
            if *k == 0 {
                continue;
            }
            let k = *k as usize;
            while powers[v].len() <= k {
                let last = powers[v].last().expect("a power").clone();
                let next = poly::mul::<QQ>(ctx, &last, &r[v])?;
                powers[v].push(modulo(ctx, &next, f)?);
            }
            let m = poly::mul::<QQ>(ctx, &product, &powers[v][k])?;
            product = modulo(ctx, &m, f)?;
        }
        sum = poly::add::<QQ>(ctx, &sum, &product)?;
    }
    modulo(ctx, &sum, f)
}

/// The irreducible factor over ℚ that `tau` (a root of f) is a root of (`factorOf`).
fn factor_of(ctx: &mut Ctx, tau: &ExactValue) -> Res<Vec<Rational>> {
    match tau {
        ExactValue::Rational(q) => {
            let a = r_negate(ctx, q)?;
            let b = rational(ctx, BigInt::ONE, BigInt::ONE)?;
            poly::make::<QQ>(ctx, vec![a, b])
        }
        ExactValue::Algebraic(root) => integer_to_rational(ctx, root.poly()),
    }
}

/// Whether the claimed coordinate `value` equals rᵥ(τ), exactly (`sameRoot`).
fn same_root(
    store: &mut ExpressionStore,
    value: &ExactValue,
    rv: &[Rational],
    tau: &ExactValue,
    factor: &[Rational],
    f: &[Rational],
) -> Res<bool> {
    let m = factor_of(&mut store.ctx, value)?;
    // m(rᵥ(t)) mod f, by Horner; it vanishes at τ exactly when τ's factor divides it.
    let ctx = &mut store.ctx;
    let mut at = poly::zero::<QQ>(ctx)?;
    for c in m.iter().rev() {
        let p = poly::mul::<QQ>(ctx, &at, rv)?;
        let k = poly::constant::<QQ>(ctx, c.clone())?;
        let s = poly::add::<QQ>(ctx, &p, &k)?;
        at = modulo(ctx, &s, f)?;
    }
    let rem = divide_with_remainder::<QQ>(ctx, &at, factor)?.1;
    ctx.tick(1)?;
    if !rem.is_empty() {
        return Ok(false);
    }
    // Both are roots of m: the certified disks of all of m's roots single out one root for each.
    let mut roots = Vec::new();
    for (q, _) in factor_q(&mut store.ctx, &m)?.factors {
        for x in store.roots.roots(&mut store.ctx, &q)? {
            roots.push(ExactValue::Algebraic(x));
        }
    }
    if roots.len() == 1 {
        return Ok(true);
    }
    let ctx = &mut store.ctx;
    let a = pick(ctx, &roots, &mut |ctx, w| disk_of(ctx, value, w))?;
    let b = pick(ctx, &roots, &mut |ctx, w| {
        let z = disk_of(ctx, tau, w)?;
        disk_poly(ctx, rv, &z)
    })?;
    Ok(a == b)
}

type DiskAt<'a> = dyn FnMut(&mut Ctx, &Rational) -> Res<Disk> + 'a;

fn pick(ctx: &mut Ctx, roots: &[ExactValue], disk: &mut DiskAt) -> Res<usize> {
    let mut bits: u64 = 16;
    loop {
        ctx.tick(1)?;
        let w = rational(ctx, BigInt::ONE, BigInt::ONE.shl(bits))?;
        bits *= 2;
        let z = disk(ctx, &w)?;
        let mut hits = Vec::new();
        for (i, x) in roots.iter().enumerate() {
            let dx = disk_of(ctx, x, &w)?;
            if meets(ctx, &dx, &z)? {
                hits.push(i);
            }
        }
        if hits.len() == 1 {
            return Ok(hits[0]);
        }
        if hits.is_empty() {
            return fail("a coordinate meets no root of its polynomial");
        }
    }
}
