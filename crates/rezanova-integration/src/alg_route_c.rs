// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L49 (PORT4 G15d): route C, a residue divisor shown not torsion from one prime modulo 𝔭^r (owner decisions 26–33
//! of 2026-12-14; both outside reviews checked in `.task_tmp/port4-g15/review-check-g15d*`).
//!
//! **The theorem.** At a Katz prime 𝔭 (G15c: good reduction, e = 1 < p − 1), if O(N·D) is trivial on the special fibre
//! and not on 𝒳ᵣ = 𝒳 ⊗ R/p^r for some r ≥ 2, D is not torsion: a torsion D would make N·D torsion with zero reduction,
//! hence zero (Katz, *Galois properties of torsion points on abelian varieties*, Invent. Math. 62 (1981), appendix,
//! p. 502), so N·D = div F₀ and, F₀ scaled to a unit at the special fibre's generic point, O(N·D) trivial on 𝒳 and
//! on 𝒳ᵣ. Complete: for D not torsion N·D lies in J₁ but not in every J_r (J separated), and r rises until it shows; a
//! bundle trivial on 𝒳ᵣ maps to zero in Pic_{𝒳/R}(R/p^r), into which Pic(𝒳ᵣ) injects (Kleiman, *The Picard scheme*,
//! arXiv math/0504020, Theorem 2.5, p. 18, and Exercise 2.3, p. 17: O_R → f_*O_𝒳 holds universally).
//!
//! **The class.** For each component P of degree d_P, z_P = n·P − d_P·(x)∞ has degree zero, and
//! n·D = Σ c_P·z_P (deg D⁺ = deg D⁻), so D is torsion iff n·D is. With D₀ = r₀·(x)∞ (d₀ = n·r₀ ≥ 2g + 1, r₀ ≥ d_P),
//! E_P = n·P + (r₀ − d_P)·(x)∞ is effective of degree d₀ and \[E_P − D₀\] = z_P, so z_P is the point
//! W_(E_P) = L((r₀ + d_P)·(x)∞ − n·P) ⊂ V(2r₀) (L48). Its certificate is over C′: vectors ṽ of V(r₀ + d_P) with
//! 𝔭-integral coordinates, each in the ideal I(P)ⁿ exactly (coefficients on the products of n rows of G15b's
//! basis; polynomials, or at infinity fractions with a unit at u = 0), whose reductions modulo p^r form a systematic
//! basis. They lie in H⁰ of the closure's bundle over R (the closure of P is a relative Cartier divisor and the
//! bundle's sections over R vanishing generically on n·P vanish on n·P̄), and their reductions span a direct summand
//! of the true rank, so they are W_(E_P) modulo p^r. No closure ideal modulo p^r is formed, no precision at infinity
//! arises, and no saturation of ideals is needed (the producer saturates the C′ space at 𝔭 instead, over any C′).
//!
//! **The chain.** Values: 0 the origin V(r₀), then the points, then add-flips (L48) of earlier values; each value
//! carries its coefficients on the components (−(a + b) per add-flip). The last must be ±N·(c_P) with N ≥ 1; its
//! space is W_F with \[F − D₀\] = ±N·n·D, and L48's end test at level r shows O(N·n·D) trivial on 𝒳₁, not on 𝒳ᵣ.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_curve::{AlgebraicCurve, CurveSetting, curve_field};
use crate::alg_katz::{KatzPrime, reduce_curve};
use crate::alg_lift_curve::{LevelMap, LiftedCurve, level_map, lift_curve};
use crate::alg_obstruction::{NormalCertificate, normal_matrices};
use crate::alg_places::{E, Moved, Nf, P, Ring1, V, mul as order_mul};
use crate::alg_residue_divisors::{Component, Map, moved};
use crate::alg_subspace::{AddFlip, EndTest, Model, Systematic, check_addflip, check_end, dim, embed};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, Ring};
use crate::gr::Lift;
use crate::poly::{Poly, PolyRing, divide};
use crate::rational::Rational;

const FAIL: Code = Code::VerificationFailed;

/// A coefficient: numerator and denominator over C′ (finite: the denominator 1; at infinity: a unit at u = 0).
#[derive(Clone, Debug, PartialEq)]
pub struct Coefficient {
    /// The numerator.
    pub numerator: P,
    /// The denominator.
    pub denominator: P,
}

/// A component's point (module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct Point {
    /// The component's index.
    pub component: usize,
    /// ṽ over C′, vectors of V(r₀ + d_P).
    pub vectors: Vec<Vec<E>>,
    /// The pivots in V(2r₀).
    pub pivots: Vec<usize>,
    /// Per vector, its coefficients on the generators of I(P)ⁿ (products of n rows, in multiset order).
    pub coefficients: Vec<Vec<Coefficient>>,
}

/// An add-flip of two earlier values.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    /// The first value.
    pub left: usize,
    /// The second value.
    pub right: usize,
    /// The add-flip's data.
    pub data: AddFlip,
}

/// Route C's certificate (module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct LiftProof {
    /// The Katz prime.
    pub prime: KatzPrime,
    /// r and the Hensel factors.
    pub lift: Lift,
    /// r₀.
    pub r0: usize,
    /// The points.
    pub points: Vec<Point>,
    /// The add-flips.
    pub steps: Vec<Step>,
    /// The end test on the last value.
    pub end: EndTest,
}

/// The data of route C's divisor: the residue divisors' normal basis, splitting field and image of γ.
pub struct Divisor<'a> {
    /// G15b's normal certificate.
    pub normal: &'a NormalCertificate,
    /// C′.
    pub splitting: &'a crate::algebraic::AlgebraicTower<crate::field::RationalField>,
    /// ι(γ).
    pub image: &'a E,
    /// The components.
    pub components: &'a [Component],
    /// The divisor's counts.
    pub counts: &'a [BigInt],
}

/// The curve over C′: both charts' moved tables and the normal basis's coordinates.
pub struct Side<'a> {
    pub(crate) x: Ring1<'a>,
    pub(crate) u: Ring1<'a>,
    pub(crate) finite: Moved,
    pub(crate) infinity: Moved,
    /// Rows: ηᵢ in O_fin's coordinates (polynomials).
    pub(crate) eta: Vec<V>,
    /// Rows: x^(−δᵢ)·ηᵢ in O_∞'s coordinates, over C′(u).
    pub(crate) local: Vec<Vec<crate::alg_curve::CurveScalar>>,
    pub(crate) weights: Vec<u64>,
}

pub(crate) fn side<'a>(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    normal: &NormalCertificate,
    m: &Map<'a>,
) -> Res<Side<'a>> {
    let x = PolyRing::new(m.target, "x")?;
    let u = PolyRing::new(m.target, "u")?;
    let finite = moved(ctx, m, &x, s, &curve.finite)?;
    let infinity = moved(ctx, m, &u, s, &curve.infinity)?;
    let (fin, inf) = normal_matrices(ctx, s, curve, normal)?;
    let mut eta = Vec::with_capacity(fin.len());
    for row in &fin {
        let mut out = Vec::with_capacity(row.len());
        for v in row {
            demand(v.denominator().degree() == 0, FAIL, "η polynomial in O_fin")?;
            let num = m.poly(ctx, &x, v.numerator())?;
            let d = m.value(ctx, &v.denominator().coefficients()[0])?;
            let d = m.target.inverse(ctx, &d)?;
            let d = x.constant(ctx, d)?;
            out.push(x.mul(ctx, &num, &d)?);
        }
        eta.push(out);
    }
    let cf = curve_field(&m.target, "u")?;
    let mut local = Vec::with_capacity(inf.len());
    for row in &inf {
        let mut out = Vec::with_capacity(row.len());
        for v in row {
            let num = m.poly(ctx, &u, v.numerator())?;
            let den = m.poly(ctx, &u, v.denominator())?;
            out.push(cf.make(ctx, &num, &den)?);
        }
        local.push(out);
    }
    Ok(Side {
        x,
        u,
        finite,
        infinity,
        eta,
        local,
        weights: normal.weights.clone(),
    })
}

/// The products of n rows of `basis`, over multisets in increasing order.
pub(crate) fn generators(ctx: &mut Ctx, r: &Ring1<'_>, t: &Moved, basis: &[V], n: usize) -> Res<Vec<V>> {
    let k = basis.len();
    let mut out = Vec::new();
    let mut index = vec![0usize; n];
    loop {
        let mut v = basis[index[0]].clone();
        for i in &index[1..] {
            v = order_mul(ctx, r, t, &v, &basis[*i])?;
        }
        out.push(v);
        // The next non-decreasing index tuple.
        let mut j = n;
        loop {
            if j == 0 {
                return Ok(out);
            }
            j -= 1;
            if index[j] + 1 < k {
                let next = index[j] + 1;
                for slot in index.iter_mut().skip(j) {
                    *slot = next;
                }
                break;
            }
        }
    }
}

/// v ∈ V(m) (η-major coordinates over C′) as polynomials per ηᵢ.
pub(crate) fn eta_polys(ctx: &mut Ctx, r: &Ring1<'_>, weights: &[u64], v: &[E], m: usize) -> Res<Vec<P>> {
    let mut out = Vec::with_capacity(weights.len());
    let mut at = 0;
    for d in weights {
        let len = if (m as u64) >= *d {
            (m as u64 - d + 1) as usize
        } else {
            0
        };
        demand(at + len <= v.len(), FAIL, "a vector of V(m) over C′")?;
        out.push(r.make(ctx, v[at..at + len].to_vec())?);
        at += len;
    }
    demand(at == v.len(), FAIL, "a vector of V(m) over C′")?;
    Ok(out)
}

/// v's O_fin coordinates.
pub(crate) fn finite_coordinates(ctx: &mut Ctx, side: &Side<'_>, v: &[E], m: usize) -> Res<V> {
    let ps = eta_polys(ctx, &side.x, &side.weights, v, m)?;
    crate::alg_katz::row_times(ctx, &side.x, &ps, &side.eta)
}

/// u^m·v's O_∞ coordinates, over C′(u).
pub(crate) fn local_coordinates<'a>(
    ctx: &mut Ctx,
    side: &Side<'a>,
    v: &[E],
    m: usize,
) -> Res<Vec<crate::alg_curve::CurveScalar>> {
    let cf = curve_field(&side.u.base, "u")?;
    let mut coords = Vec::with_capacity(side.weights.len());
    let mut at = 0;
    for d in &side.weights {
        let len = if (m as u64) >= *d {
            (m as u64 - d + 1) as usize
        } else {
            0
        };
        // xʲ·ηᵢ = u^(m − δᵢ − j)·x^(−δᵢ)ηᵢ after the factor u^m.
        let mut cs = vec![side.u.base.zero(); len.max(1)];
        for j in 0..len {
            cs[len - 1 - j] = v[at + j].clone();
        }
        let p = side.u.make(ctx, cs)?;
        coords.push(cf.from_poly(p));
        at += len;
    }
    crate::alg_katz::row_times(ctx, &cf, &coords, &side.local)
}

/// v ∈ V(m) lies in I(P)ⁿ exactly: its coordinates equal Σ c·g over the products g of n rows of I(P)'s basis, the
/// coefficients polynomial (finite) or local at u = 0 (infinity).
pub(crate) fn check_membership(
    ctx: &mut Ctx,
    side: &Side<'_>,
    comp: &Component,
    n: usize,
    v: &[E],
    m: usize,
    cs: &[Coefficient],
) -> Res<()> {
    let ring = if comp.infinity { &side.u } else { &side.x };
    let table = if comp.infinity { &side.infinity } else { &side.finite };
    let gens = generators(ctx, ring, table, &comp.ideal.basis, n)?;
    let cf = curve_field(&ring.base, if comp.infinity { "u" } else { "x" })?;
    demand(cs.len() == gens.len(), FAIL, "a membership's coefficients")?;
    let target = if comp.infinity {
        local_coordinates(ctx, side, v, m)?
    } else {
        finite_coordinates(ctx, side, v, m)?
            .into_iter()
            .map(|p| cf.from_poly(p))
            .collect()
    };
    let mut sum = vec![cf.zero(); n];
    for (c, g) in cs.iter().zip(&gens) {
        if comp.infinity {
            let d0 = c
                .denominator
                .coefficients()
                .first()
                .cloned()
                .unwrap_or_else(|| ring.base.zero());
            demand(!ring.base.is_zero(&d0), FAIL, "a coefficient local at u = 0")?;
        } else {
            demand(c.denominator == ring.one(), FAIL, "a polynomial coefficient")?;
        }
        let cv = cf.make(ctx, &c.numerator, &c.denominator)?;
        for (o, gi) in sum.iter_mut().zip(g) {
            let t = cf.mul(ctx, &cv, &cf.from_poly(gi.clone()))?;
            *o = cf.add(ctx, o, &t)?;
        }
    }
    demand(target.len() == n, FAIL, "a point's coordinates")?;
    for (a, b) in sum.iter().zip(&target) {
        let d = cf.sub(ctx, a, b)?;
        demand(cf.is_zero(&d), FAIL, "a point's vector in I(P)ⁿ")?;
    }
    Ok(())
}

/// The point's checks over C′ and its systematic form modulo p^r (module docs).
fn check_point(
    ctx: &mut Ctx,
    side: &Side<'_>,
    lm: &LevelMap<'_>,
    lc: &LiftedCurve,
    model: &Model,
    d: &Divisor<'_>,
    point: &Point,
) -> Res<Systematic> {
    demand(point.component < d.components.len(), FAIL, "a point's component")?;
    let comp = &d.components[point.component];
    demand(comp.degree <= model.r0, FAIL, "E_P effective: d_P ≤ r₀")?;
    let n = lc.n;
    let m = model.r0 + comp.degree;
    let rank = model.point_rank();
    demand(
        point.vectors.len() == rank && point.coefficients.len() == rank,
        FAIL,
        "a point's rank",
    )?;
    for (v, cs) in point.vectors.iter().zip(&point.coefficients) {
        demand(v.len() == dim(lc, m), FAIL, "a point's vector")?;
        check_membership(ctx, side, comp, n, v, m, cs)?;
    }
    // The reductions modulo p^r, embedded in V(2r₀), are the systematic basis.
    let g = &lm.gr;
    let mut columns = Vec::with_capacity(rank);
    for v in &point.vectors {
        let reduced = v.iter().map(|e| lm.scalar(ctx, e)).collect::<Res<Vec<_>>>()?;
        columns.push(embed(ctx, lc, &reduced, m, 2 * model.r0)?);
    }
    let level = 2 * model.r0;
    let others: Vec<usize> = (0..dim(lc, level)).filter(|i| !point.pivots.contains(i)).collect();
    let sys = Systematic {
        level,
        pivots: point.pivots.clone(),
        block: others
            .iter()
            .map(|j| columns.iter().map(|c| c[*j].clone()).collect())
            .collect(),
    };
    sys.check(lc, level, rank)?;
    for (t, c) in columns.iter().enumerate() {
        for (k, p) in point.pivots.iter().enumerate() {
            let expected = if k == t { g.one() } else { g.zero() };
            demand(c[*p] == expected, FAIL, "a point's reductions in systematic form")?;
        }
    }
    Ok(sys)
}

/// The data a check of route C needs besides its certificate.
pub struct Setting<'c, 's> {
    /// The curve setting.
    pub s: &'c CurveSetting<'s>,
    /// The curve.
    pub curve: &'c AlgebraicCurve,
    /// The proof's curve.
    pub proof: &'c crate::alg_certificate::CurveProof,
}

/// Checks route C for the divisor (module docs).
pub fn verify_lift(ctx: &mut Ctx, st: &Setting<'_, '_>, d: &Divisor<'_>, lp: &LiftProof) -> Res<()> {
    let red = reduce_curve(ctx, st.s, st.curve, st.proof, d.normal, d.splitting, d.image, &lp.prime)?;
    let lm = level_map(ctx, &red.reducer, d.image, &lp.lift)?;
    let lc = lift_curve(ctx, st.s, st.curve, d.normal, &lm)?;
    let model = Model::new(&lc, lp.r0)?;
    let side = side(ctx, st.s, st.curve, d.normal, &lm.map)?;
    demand(d.counts.len() == d.components.len(), FAIL, "the divisor's counts")?;
    let mut degree = BigInt::ZERO;
    for (c, comp) in d.counts.iter().zip(d.components) {
        degree = degree + c * &BigInt::from(comp.degree as u64);
    }
    demand(degree.is_zero(), FAIL, "a divisor of degree zero")?;
    let k = d.components.len();
    let origin = origin(ctx, &lc, &model)?;
    let mut values = vec![origin];
    let mut coefficients = vec![vec![BigInt::ZERO; k]];
    for point in &lp.points {
        values.push(check_point(ctx, &side, &lm, &lc, &model, d, point)?);
        let mut e = vec![BigInt::ZERO; k];
        e[point.component] = BigInt::from(1u64);
        coefficients.push(e);
    }
    for step in &lp.steps {
        demand(
            step.left < values.len() && step.right < values.len(),
            FAIL,
            "an add-flip of earlier values",
        )?;
        check_addflip(ctx, &lc, &model, &values[step.left], &values[step.right], &step.data)?;
        let c: Vec<BigInt> = coefficients[step.left]
            .iter()
            .zip(&coefficients[step.right])
            .map(|(a, b)| -(a + b))
            .collect();
        values.push(step.data.result.clone());
        coefficients.push(c);
    }
    demand(values.len() > 1, FAIL, "a chain with a point")?;
    let last = coefficients.last().cloned().unwrap_or_default();
    multiple_of(&last, d.counts)?;
    check_end(ctx, &lc, &model, values.last().unwrap_or(&values[0]), &lp.end)
}

/// N with `last` = ±N·`counts`, N ≥ 1.
fn multiple_of(last: &[BigInt], counts: &[BigInt]) -> Res<BigInt> {
    let Some(i) = counts.iter().position(|c| !c.is_zero()) else {
        return fail(FAIL, "a nonzero divisor");
    };
    let (q, r) = last[i].div_rem_trunc(&counts[i]);
    demand(
        r.is_zero() && !q.is_zero(),
        FAIL,
        "the chain ends at a nonzero multiple of the divisor",
    )?;
    for (a, c) in last.iter().zip(counts) {
        demand(*a == &q * c, FAIL, "the chain ends at a multiple of the divisor")?;
    }
    Ok(q.abs())
}

fn origin(ctx: &mut Ctx, lc: &LiftedCurve, model: &Model) -> Res<Systematic> {
    let g = crate::alg_subspace::ring(lc);
    let r0 = model.r0;
    let n = dim(lc, r0);
    let mut vs = Vec::with_capacity(n);
    for i in 0..n {
        let mut v = vec![g.zero(); n];
        v[i] = g.one();
        vs.push(embed(ctx, lc, &v, r0, 2 * r0)?);
    }
    crate::alg_subspace::span(ctx, lc, &vs, 2 * r0)
}

// ---- The producer. ----

/// The Hensel factors of μ̃ ≡ φ·ψ (mod p) at level r (linear lifting with s·φ + t·ψ = 1).
pub fn hensel(ctx: &mut Ctx, prime: &crate::fq::Fq, relation: &[BigInt], k: &KatzPrime, level: u32) -> Res<Lift> {
    let pr = PolyRing::new(prime.clone(), "beta")?;
    let p = BigInt::from(k.prime);
    let ints = |poly: &Poly<crate::fq::FqE>| -> Vec<BigInt> {
        poly.coefficients()
            .iter()
            .map(|c| match c {
                crate::fq::FqE::W(w) => BigInt::from(*w),
                crate::fq::FqE::V(_) => BigInt::ZERO,
            })
            .collect()
    };
    let mut phi = ints(&k.modulus);
    let mut psi = ints(&k.cofactor);
    let mut pk = p.clone();
    for _ in 1..level {
        // e = (μ̃ − φψ)/p^k modulo p.
        let mut prod = vec![BigInt::ZERO; relation.len()];
        for (i, a) in phi.iter().enumerate() {
            for (j, b) in psi.iter().enumerate() {
                prod[i + j] = &prod[i + j] + &(a * b);
            }
        }
        let mut e = Vec::with_capacity(relation.len());
        for (m, q) in relation.iter().zip(&prod) {
            let d = m - q;
            let (quot, rem) = d.div_rem_trunc(&pk);
            demand(rem.is_zero(), FAIL, "a Hensel step")?;
            e.push(prime.of_integer(ctx, &quot)?);
        }
        let e = pr.make(ctx, e)?;
        let te = pr.mul(ctx, &k.coprime.t, &e)?;
        let qr = divide(ctx, &pr, &te, &k.modulus)?;
        let se = pr.mul(ctx, &k.coprime.s, &e)?;
        let qh = pr.mul(ctx, &qr.quotient, &k.cofactor)?;
        let h_step = pr.add(ctx, &se, &qh)?;
        let add = |a: &mut Vec<BigInt>, b: &[BigInt]| {
            if a.len() < b.len() {
                a.resize(b.len(), BigInt::ZERO);
            }
            for (x, y) in a.iter_mut().zip(b) {
                *x = &*x + &(&pk * y);
            }
        };
        add(&mut phi, &ints(&qr.remainder));
        add(&mut psi, &ints(&h_step));
        pk = &pk * &p;
    }
    let modulus = pk;
    let reduce = |v: Vec<BigInt>| -> Vec<BigInt> {
        let mut out: Vec<BigInt> = v.iter().map(|c| c.div_rem_euclid(&modulus).1).collect();
        while out.len() > 1 && out.last().is_some_and(BigInt::is_zero) {
            out.pop();
        }
        out
    };
    Ok(Lift {
        level,
        phi: reduce(phi),
        psi: reduce(psi),
    })
}

#[path = "alg_route_c/produce.rs"]
mod produce;
pub use produce::certify_lift;
pub(crate) use produce::{membership_coefficients, membership_space, saturate};

#[cfg(test)]
mod tests;
