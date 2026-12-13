//! Exact point evidence for a finite polynomial system inside one number field (port of
//! `core/systems/verify-zero-dim.ts`, W0C-1 PORT4; NEW-EQUATION-RESPONSIVE1; W2e step 1, spec §8.6).
//!
//! Substituting a point whose coordinates are separate algebraic numbers into an equation multiplies numbers of
//! different fields. Instead, with the certified basis's multiplication matrices and its Hermite count N of distinct
//! solutions:
//!
//! 1. A separating t = Σ cᵥ·xᵥ gives a square-free f of degree N and coordinates xᵥ = gᵥ(t)/g₁(t) at its roots (the
//!    rational univariate representation, kept in this rational form: g₁ is never inverted modulo f, whose inverse
//!    has quadratically larger coefficients; Dahan–Schost 2004). gcd(g₁, f) = 1 is checked.
//! 2. Exact checks by polynomial remainders modulo f, multiplied through by powers of g₁ (Parisse 2021, Theorem 2):
//!    Σ cᵥ·gᵥ ≡ t·g₁ (so distinct roots of f give distinct points), and g₁^δ·e(g/g₁) ≡ 0 for every equation e of the
//!    extended system of total degree δ. So the N points (gᵥ(τ)/g₁(τ)) for f(τ) = 0 are N distinct solutions: all of
//!    them.
//! 3. Each claimed point equals the point of one root τ. Every coordinate of a solution is a root of its eliminant,
//!    the square-free part χᵥ of the characteristic polynomial of Mᵥ (Stickelberger; Cox 2020, Theorem 1.2). Per
//!    coordinate, certified disks single out one root of χᵥ for gᵥ(τ)/g₁(τ), and one for the claimed value, whose
//!    defining polynomial must be that root's irreducible factor of χᵥ: then both are that root. A claimed point is
//!    τ's point when every coordinate singles out the same root; distinct claimed points meet distinct roots.
//!
//! `false` (nothing proven, nothing refuted) when the claimed coordinates are not exact algebraic numbers or g₁ is not
//! invertible modulo f; the caller then substitutes the points as before. A failed exact check is a refutation.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::QQ;
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::polynomial_division::integer_to_rational;
use crate::core::algebra::polynomial_gcd::gcd_q;
use crate::core::algebra::rational::{Rational, r_negate, rational};
use crate::core::decision::algebraic_coefficients::{Disk, disk_of};
use crate::core::execution::{Code, Ctx, EqError, Res, measured};
use crate::core::representation::evaluate::{EvaluationDomain, ExactValue};
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::solution_set::{Point, PointValue, SolutionSet};
use crate::core::representation::transform::{CountCertificate, RurClaim};
use crate::core::systems::cover::{homogenized_bound, rebuild};
use crate::core::systems::groebner::Poly;
use crate::core::systems::modular_rur::NormalColumns;
use crate::core::systems::monomial::Packing;
use crate::core::systems::rur_check::{Substitution, eliminant_substitutes, eliminant_vanishes, modulo, prove_rur};
use crate::core::systems::zero_dim::{AtRoot, Disks, Matrix, charpoly, meets, roots_of, square_free_part, univariate};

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

/// One coordinate's eliminant: the roots of χᵥ, each with its monic irreducible factor.
struct Eliminant {
    roots: Vec<ExactValue>,
    factors: Vec<Vec<Rational>>,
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
            let common = gcd_q(ctx, &g1, &f)?;
            ctx.tick(1)?;
            if poly::degree(&common) != 0 {
                return Ok(None);
            }
            let mut g = Vec::with_capacity(vars.len());
            for m in vars {
                g.push(u.g(ctx, Some(m))?);
            }
            Ok(Some((u.cs, f, g1, g)))
        })()
    })?;
    let Some((cs, f, g1, g)) = rur else {
        return Ok(false);
    };
    #[cfg(feature = "profile")]
    {
        use crate::core::profile::{bits, systems_note};
        systems_note("eliminant_degree", f.len().saturating_sub(1) as u64);
        systems_note("eliminant_bits", bits(&f));
        systems_note("rur_bits", bits(g1.iter().chain(g.iter().flatten())));
    }
    let reproduced = measured!("v_separating", store.ctx, {
        (|| -> Res<bool> {
            let ctx = &mut store.ctx;
            let mut t = poly::zero::<QQ>(ctx)?;
            for (v, gv) in g.iter().enumerate() {
                let s = poly::scale::<QQ>(ctx, gv, &cs[v])?;
                t = poly::add::<QQ>(ctx, &t, &s)?;
            }
            let left = modulo(ctx, &t, &f)?;
            let z = rational(ctx, BigInt::ZERO, BigInt::ONE)?;
            let o = rational(ctx, BigInt::ONE, BigInt::ONE)?;
            let x = poly::make::<QQ>(ctx, vec![z, o])?;
            let xg1 = poly::mul::<QQ>(ctx, &x, &g1)?;
            let right = modulo(ctx, &xg1, &f)?;
            poly::equal::<QQ>(ctx, &left, &right)
        })()
    })?;
    if !reproduced {
        return fail("the separating element is not reproduced");
    }
    let satisfied = measured!("v_substitute", store.ctx, {
        (|| -> Res<bool> {
            let mut s = Substitution::new(&mut store.ctx, &g, &g1, &f)?;
            for eq in extended {
                if !s.vanishes(&mut store.ctx, eq)? {
                    return Ok(false);
                }
            }
            Ok(true)
        })()
    })?;
    if !satisfied {
        return fail("a solution of the representation does not satisfy the system");
    }
    let taus = measured!("v_roots", store.ctx, roots_of(store, &f, domain))?;
    if taus.len() != points.len() {
        return fail("the number of points differs from the number of solutions");
    }
    let eliminants = measured!("v_eliminant", store.ctx, {
        (|| -> Res<Vec<Eliminant>> {
            let mut out = Vec::with_capacity(n);
            for m in &vars[..n] {
                let chi = charpoly(&mut store.ctx, m)?;
                let sf = square_free_part(&mut store.ctx, &chi)?;
                out.push(eliminant(store, &sf)?);
            }
            Ok(out)
        })()
    })?;
    match_claimed(store, &taus, &eliminants, &g1, &g, points)
}

/// W2e step 2 (decision 79): the same evidence from the solver's claimed representation, proven against this
/// verifier's quotient of dimension `d` instead of recomputed. Its eliminants are proven by membership.
#[allow(clippy::too_many_arguments)]
pub fn verify_points_with_claim(
    store: &mut ExpressionStore,
    domain: EvaluationDomain,
    claim: &RurClaim,
    d: usize,
    nc: Option<&NormalColumns>,
    extended: &[Poly],
    points: &[Point],
    n: usize,
) -> Res<bool> {
    if let Some(reason) = measured!("v_claim", store.ctx, prove_rur(&mut store.ctx, claim, d, extended))? {
        return fail(reason);
    }
    let taus = measured!("v_roots", store.ctx, roots_of(store, &claim.f, domain))?;
    if taus.len() != points.len() {
        return fail("the number of points differs from the number of solutions");
    }
    if points.iter().any(|p| p[..n].iter().any(|v| exact(v).is_none())) {
        return Ok(false);
    }
    if claim.eliminants.len() < n {
        return fail("the representation lacks an eliminant");
    }
    let eliminants = measured!("v_eliminant", store.ctx, {
        (|| -> Res<Vec<Eliminant>> {
            let mut out = Vec::with_capacity(n);
            for (v, chi) in claim.eliminants[..n].iter().enumerate() {
                // W2e step 3: with no columns over ℚ, by substitution (the count is certified first).
                let holds = match nc {
                    Some(nc) => eliminant_vanishes(&mut store.ctx, nc, v, chi)?,
                    None => eliminant_substitutes(&mut store.ctx, claim, v, chi)?,
                };
                if !holds {
                    return fail("an eliminant does not vanish at the solutions");
                }
                out.push(eliminant(store, chi)?);
            }
            Ok(out)
        })()
    })?;
    match_claimed(store, &taus, &eliminants, &claim.g1, &claim.g, points)
}

/// W2e step 3 (decision 85): a claim from the route with no basis over ℚ. Its count certificate is checked first,
/// the homogenized bound recomputed or the solver's recipe followed over ℚ with the cover criterion checked here;
/// then the representation, its eliminants by substitution, and the claimed points.
#[allow(clippy::too_many_arguments)]
pub fn verify_counted_claim(
    store: &mut ExpressionStore,
    domain: EvaluationDomain,
    claim: &RurClaim,
    count: &CountCertificate,
    extended: &[Poly],
    width: usize,
    set: &SolutionSet,
    n: usize,
) -> Res<bool> {
    let SolutionSet::Finite { points, .. } = set else {
        return fail("expected a finite set");
    };
    let d = claim.f.len().saturating_sub(1);
    let Some(k) = Packing::new(width) else {
        return fail("the system is too wide for the certificate");
    };
    if d == 0 {
        return fail("the representation has no solutions to count");
    }
    match count {
        CountCertificate::Homogenized => {
            let bound = measured!(
                "v_homogenized",
                store.ctx,
                homogenized_bound(&mut store.ctx, extended, width)
            )?;
            if bound != Some(d) {
                return fail("the homogenized bound does not hold");
            }
        }
        CountCertificate::Recipe(steps) => {
            match measured!("v_rebuild", store.ctx, rebuild(&mut store.ctx, k, extended, steps))? {
                Ok(c) if c.count == Some(d) => {}
                Ok(_) => return fail("the certified count differs from the representation's degree"),
                Err(reason) => return fail(reason),
            }
        }
    }
    verify_points_with_claim(store, domain, claim, d, None, extended, points, n)
}

/// An eliminant's roots over ℂ, each with its monic irreducible factor.
fn eliminant(store: &mut ExpressionStore, sf: &[Rational]) -> Res<Eliminant> {
    let roots = roots_of(store, sf, EvaluationDomain::Complex)?;
    let mut factors = Vec::with_capacity(roots.len());
    for r in &roots {
        let ctx = &mut store.ctx;
        let raw = factor_of(ctx, r)?;
        factors.push(monic(ctx, &raw)?);
    }
    Ok(Eliminant { roots, factors })
}

/// Each claimed point is the point of exactly one root τ, distinct points of distinct roots.
fn match_claimed(
    store: &mut ExpressionStore,
    taus: &[ExactValue],
    eliminants: &[Eliminant],
    g1: &[Rational],
    g: &[Vec<Rational>],
    points: &[Point],
) -> Res<bool> {
    let matched = measured!("v_match", store.ctx, {
        (|| -> Res<bool> {
            // Each root τ's point, as the roots of the eliminants its coordinates single out. Every root's disk is
            // refined once per width (W2e step 2).
            let mut disks: Vec<Disks> = eliminants.iter().map(|e| Disks::new(&e.roots)).collect();
            let mut by_key: BTreeMap<Vec<usize>, usize> = BTreeMap::new();
            for (i, tau) in taus.iter().enumerate() {
                let mut at = AtRoot::new(tau, g1);
                let mut key = Vec::with_capacity(eliminants.len());
                for (v, roots) in disks.iter_mut().enumerate() {
                    let ctx = &mut store.ctx;
                    key.push(pick(ctx, roots, &mut |ctx, bits, w| at.value(ctx, bits, w, &g[v]))?);
                }
                by_key.insert(key, i);
            }
            if by_key.len() != taus.len() {
                return fail("two solutions single out the same roots");
            }
            // Each claimed point, likewise; its coordinates must be those roots exactly.
            let mut used = vec![false; taus.len()];
            for p in points {
                let mut key = Vec::with_capacity(eliminants.len());
                for (v, (e, roots)) in eliminants.iter().zip(disks.iter_mut()).enumerate() {
                    let value = exact(&p[v]).expect("an exact coordinate");
                    let ctx = &mut store.ctx;
                    let raw = factor_of(ctx, &value)?;
                    let m = monic(ctx, &raw)?;
                    let Some(k) = measured!("v_same_root", store.ctx, {
                        (|| -> Res<Option<usize>> {
                            let ctx = &mut store.ctx;
                            let k = pick(ctx, roots, &mut |ctx, _, w| Ok(Some(disk_of(ctx, &value, w)?)))?;
                            Ok(poly::equal::<QQ>(ctx, &e.factors[k], &m)?.then_some(k))
                        })()
                    })?
                    else {
                        return Ok(false);
                    };
                    key.push(k);
                }
                let Some(&i) = by_key.get(&key) else {
                    return Ok(false);
                };
                if used[i] {
                    return Ok(false);
                }
                used[i] = true;
            }
            Ok(true)
        })()
    })?;
    if !matched {
        return fail("a claimed point does not satisfy the system");
    }
    Ok(true)
}

/// The monic associate of a nonzero polynomial.
fn monic(ctx: &mut Ctx, p: &[Rational]) -> Res<Vec<Rational>> {
    let lc = poly::leading(p)?;
    poly::divide_scalar::<QQ>(ctx, p, &lc)
}

/// The irreducible polynomial over ℚ that an exact value is a root of (`factorOf`).
fn factor_of(ctx: &mut Ctx, value: &ExactValue) -> Res<Vec<Rational>> {
    match value {
        ExactValue::Rational(q) => {
            let a = r_negate(ctx, q)?;
            let b = rational(ctx, BigInt::ONE, BigInt::ONE)?;
            poly::make::<QQ>(ctx, vec![a, b])
        }
        ExactValue::Algebraic(root) => integer_to_rational(ctx, root.poly()),
    }
}

type DiskAt<'a> = dyn FnMut(&mut Ctx, u64, &Rational) -> Res<Option<Disk>> + 'a;

/// The one root whose certified disk meets the target's, refining both until exactly one does.
fn pick(ctx: &mut Ctx, roots: &mut Disks, disk: &mut DiskAt) -> Res<usize> {
    let mut bits: u64 = 16;
    loop {
        ctx.tick(1)?;
        let w = rational(ctx, BigInt::ONE, BigInt::ONE.shl(bits))?;
        let level = bits;
        bits *= 2;
        let Some(z) = disk(ctx, level, &w)? else {
            continue;
        };
        let mut hits = Vec::new();
        for (i, dx) in roots.at(ctx, level, &w)?.iter().enumerate() {
            if meets(ctx, dx, &z)? {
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
