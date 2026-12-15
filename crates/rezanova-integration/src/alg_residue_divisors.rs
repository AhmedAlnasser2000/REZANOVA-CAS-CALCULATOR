// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L41 (PORT4 G15b): the residue divisors of r·dx certified on the curve over C′, the input of G15c's non-torsion
//! proof (owner decisions 11–18 of 2026-12-13/14). Checked with every producer refused:
//!
//! - **The poles:** D monic and squarefree (its Bézout identity with D′) with D·r ∈ O_fin, and x·r ∈ O_∞, so r·dx has
//!   at most simple poles, over the roots of D and at infinity. D = D_u·D_r with D_u coprime to disc(O_fin) (Bézout),
//!   so the places over D_u are unramified (Cohen, GTM 138, Thm 4.8.8).
//! - **C exact:** a normal basis (G15a's certificate) with exactly one weight zero: L(0) = C (Hess 2002, Thm 5.1 with
//!   D = 0), so K′ = K ⊗ C′ is a field (Trager 1984, ch. 3, Thm 1) and the orders moved to C′ are its maximal ones.
//! - **C′:** its tower (admitted) and ι(γ) with μ(ι(γ)) = 0, so C → C′, γ ↦ ι(γ), is a field embedding.
//! - **The components** ([`crate::alg_places`]): over D_u the residue classes by idempotents; D_r factored over C′
//!   (Trager's evidence) and each prime by Kummer–Dedekind; at infinity the classes when u ∤ disc(O_∞), else the prime
//!   u. Every place over a pole lies in exactly one component, with its residue in C′.
//! - **The relations:** the components' residues in a Q-basis of their span (the first independent ones, an invertible
//!   minor of their coordinates with its inverse), every residue's coordinates checked in C′, a common denominator M,
//!   and per basis element the divisor Σ M·m·(component), of degree zero (checked).
//! - **Over a rupture field** (PORT4 G16): C′ may be any field L ⊇ C, the classes then given by irreducible
//!   polynomials over L ([`crate::alg_places`]); every component's value is its residues' normalized trace to L, so
//!   the divisors are the trace divisors T_ψ of [`crate::alg_rupture`] (over the splitting field the trace is the
//!   residue itself, and this is the certificate above).

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_curve::{AlgebraicCurve, CurveConstant, CurveOrder, CurveSetting};
use crate::alg_factor::{Factorization, factor, verify_factorization};
use crate::alg_obstruction::{NormalCertificate, check_normal, normal_certificate};
use crate::alg_places::{
    Classes, E, IdealBasis, Moved, Nf, P, Prime, Ring1, V, certify_classes, certify_polynomial_classes, certify_prime,
    check_classes, check_prime,
};
use crate::algebraic::{Alg, AlgebraicTower};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{IntegralDomain, RationalField, Ring};
use crate::lecerf::{RankWitness, rank_witness, verify_rank};
use crate::nf_prime;
use crate::poly::{Bezout, Poly, PolyRing, divide, exact_divide, extended_gcd, gcd, monic};
use crate::quotient::verify_bezout;
use crate::rational::Rational;
use crate::tower::Element;

const FAIL: Code = Code::VerificationFailed;

/// The certificate (module docs).
#[derive(Clone, Debug)]
pub struct ResidueDivisors {
    /// r.
    pub remainder: Alg<Element>,
    /// D, monic over C.
    pub denominator: Poly<CurveConstant>,
    /// gcd(D, D′) = 1.
    pub separable: Bezout<CurveConstant>,
    /// D_u, the part of D coprime to disc(O_fin).
    pub unramified: Poly<CurveConstant>,
    /// gcd(D_u, disc(O_fin)) = 1.
    pub coprime: Bezout<CurveConstant>,
    /// The normal basis (C exact).
    pub normal: NormalCertificate,
    /// C′.
    pub splitting: AlgebraicTower<RationalField>,
    /// ι(γ) ∈ C′.
    pub image: E,
    /// D_r = D/D_u over C′ (none when D_r = 1).
    pub ramified: Option<Factorization<RationalField>>,
    /// The classes over D_u (none when D_u = 1).
    pub finite_classes: Option<Classes>,
    /// One prime per factor of D_r, in order.
    pub finite_primes: Vec<Prime>,
    /// The classes at infinity (u ∤ disc(O_∞)).
    pub infinity_classes: Option<Classes>,
    /// The prime u (u | disc(O_∞)).
    pub infinity_prime: Option<Prime>,
    /// The components forming the Q-basis.
    pub basis: Vec<usize>,
    /// The minor's rows and inverse.
    pub witness: RankWitness,
    /// Every component's coordinates in the basis.
    pub coordinates: Vec<Vec<Rational>>,
    /// M.
    pub scale: BigInt,
}

/// A certified component.
#[derive(Clone, Debug, PartialEq)]
pub struct Component {
    /// At infinity.
    pub infinity: bool,
    /// Its residue.
    pub value: E,
    /// Its ideal.
    pub ideal: IdealBasis,
    /// Its degree over C′.
    pub degree: usize,
}

/// What a checked certificate gives G15c.
#[derive(Clone, Debug)]
pub struct Checked {
    /// The components, in order.
    pub components: Vec<Component>,
    /// Per basis element, the divisor's coefficient on each component.
    pub divisors: Vec<Vec<BigInt>>,
}

// ---- C → C′ and the moved tables. ----

/// C → C′, γ ↦ ι(γ) (G15c reduces it further at a prime of C′).
pub(crate) struct Map<'a> {
    pub(crate) c: Nf<'a>,
    pub(crate) target: Nf<'a>,
    /// ι(γ)ⁱ for i below \[C : Q\].
    pub(crate) powers: Vec<E>,
}

impl Map<'_> {
    pub(crate) fn value(&self, ctx: &mut Ctx, v: &CurveConstant) -> Res<E> {
        let qs = nf_prime::coordinates(&self.c, v)?;
        let mut out = self.target.zero();
        for (q, p) in qs.iter().zip(&self.powers) {
            if q.is_zero() {
                continue;
            }
            let qv = self.target.rational(ctx, q)?;
            let t = self.target.mul(ctx, &qv, p)?;
            out = self.target.add(ctx, &out, &t)?;
        }
        Ok(out)
    }

    pub(crate) fn poly(&self, ctx: &mut Ctx, r: &Ring1<'_>, p: &Poly<CurveConstant>) -> Res<P> {
        let mut out = Vec::with_capacity(p.coefficients().len());
        for c in p.coefficients() {
            out.push(self.value(ctx, c)?);
        }
        r.make(ctx, out)
    }
}

pub(crate) fn map<'a>(ctx: &mut Ctx, c: Nf<'a>, target: Nf<'a>, image: &E) -> Res<Map<'a>> {
    target.check(image)?;
    let mu = &c.tower.level(1)?.modulus;
    let d = mu.degree() as usize;
    let mut powers = Vec::with_capacity(d + 1);
    let mut power = target.one();
    for _ in 0..=d {
        powers.push(power.clone());
        power = target.mul(ctx, &power, image)?;
    }
    let mut value = target.zero();
    for (q, p) in mu.coefficients().iter().zip(&powers) {
        let Alg::Base(q) = q else {
            return fail(FAIL, "C's relation over Q");
        };
        let qv = target.rational(ctx, q)?;
        let t = target.mul(ctx, &qv, p)?;
        value = target.add(ctx, &value, &t)?;
    }
    demand(target.is_zero(&value), FAIL, "C → C′: μ(ι(γ)) = 0")?;
    powers.truncate(d);
    Ok(Map { c, target, powers })
}

pub(crate) fn moved(ctx: &mut Ctx, m: &Map<'_>, r: &Ring1<'_>, s: &CurveSetting<'_>, order: &CurveOrder) -> Res<Moved> {
    let mut multiplication = Vec::with_capacity(order.multiplication.len());
    for t in &order.multiplication {
        let mut out = Vec::with_capacity(t.len());
        for row in t {
            let mut line = Vec::with_capacity(row.len());
            for p in row {
                line.push(m.poly(ctx, r, p)?);
            }
            out.push(line);
        }
        multiplication.push(out);
    }
    let f = s.chart_of(order.infinity);
    let mut one = Vec::with_capacity(order.lattice.inverse.len());
    for row in &order.lattice.inverse {
        demand(*row[0].denominator() == f.ring.one(), FAIL, "the order holds 1")?;
        one.push(m.poly(ctx, r, row[0].numerator())?);
    }
    Ok(Moved { multiplication, one })
}

/// D·r's O_fin coordinates (polynomial) and −x·r's O_∞ coordinates at u = 0.
fn remainder_parts(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    r: &Alg<Element>,
    d: &Poly<CurveConstant>,
) -> Res<(Vec<Poly<CurveConstant>>, Vec<CurveConstant>)> {
    let dk = s.scalar_native(ctx, &s.scalar.from_poly(d.clone()))?;
    let dr = s.owner.mul(ctx, &dk, r)?;
    let a = s.order_coordinates(ctx, &curve.coordinates, &curve.finite, &dr)?;
    let mut numerator = Vec::with_capacity(a.len());
    for v in a {
        demand(
            *v.denominator() == s.scalar.ring.one(),
            FAIL,
            "simple finite poles: D·r ∈ O_fin",
        )?;
        numerator.push(v.numerator().clone());
    }
    let xp = s.scalar.ring.x(ctx)?;
    let x = s.scalar_native(ctx, &s.scalar.from_poly(xp))?;
    let xr = s.owner.mul(ctx, &x, r)?;
    let b = s.order_coordinates(ctx, &curve.coordinates, &curve.infinity, &xr)?;
    let mut at_infinity = Vec::with_capacity(b.len());
    for v in b {
        let den0 = v.denominator().coefficient(0).cloned().unwrap_or_else(|| s.c.zero());
        demand(!s.c.is_zero(&den0), FAIL, "simple poles at infinity: x·r ∈ O_∞")?;
        let num0 = v.numerator().coefficient(0).cloned().unwrap_or_else(|| s.c.zero());
        let value = s.c.exact_divide(ctx, &num0, &den0)?;
        at_infinity.push(s.c.neg(ctx, &value)?);
    }
    Ok((numerator, at_infinity))
}

fn constants(ctx: &mut Ctx, r: &Ring1<'_>, m: &Map<'_>, v: &[CurveConstant]) -> Res<V> {
    v.iter()
        .map(|c| {
            let e = m.value(ctx, c)?;
            r.constant(ctx, e)
        })
        .collect()
}

fn polys(ctx: &mut Ctx, r: &Ring1<'_>, m: &Map<'_>, v: &[Poly<CurveConstant>]) -> Res<V> {
    v.iter().map(|p| m.poly(ctx, r, p)).collect()
}

// ---- The check. ----

fn same_base(field: &AlgebraicTower<RationalField>, splitting: &AlgebraicTower<RationalField>) -> Res<bool> {
    Ok(field.level(1)? == splitting.level(1)?)
}

fn components_of(c: &ResidueDivisors) -> Vec<(bool, E)> {
    let mut out = Vec::new();
    let mut push = |infinity: bool, values: &mut dyn Iterator<Item = E>| {
        for v in values {
            out.push((infinity, v));
        }
    };
    if let Some(k) = &c.finite_classes {
        push(false, &mut k.values.iter().cloned());
    }
    for p in &c.finite_primes {
        push(false, &mut p.places.iter().map(|x| x.value.clone()));
    }
    if let Some(k) = &c.infinity_classes {
        push(true, &mut k.values.iter().cloned());
    }
    if let Some(p) = &c.infinity_prime {
        push(true, &mut p.places.iter().map(|x| x.value.clone()));
    }
    out
}

fn ideals_of(c: &ResidueDivisors) -> Vec<IdealBasis> {
    let mut out = Vec::new();
    if let Some(k) = &c.finite_classes {
        out.extend(k.ideals.iter().cloned());
    }
    for p in &c.finite_primes {
        out.extend(p.places.iter().map(|x| x.ideal.clone()));
    }
    if let Some(k) = &c.infinity_classes {
        out.extend(k.ideals.iter().cloned());
    }
    if let Some(p) = &c.infinity_prime {
        out.extend(p.places.iter().map(|x| x.ideal.clone()));
    }
    out
}

/// The Q-coordinates of a value of C′.
fn rational(c: Nf<'_>, v: &E) -> Res<Vec<Rational>> {
    nf_prime::coordinates(&c, v)
}

/// Checks a certificate against r on the curve over C (with C inside K); returns the components and the divisors.
pub fn check_residue_divisors(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    c: &ResidueDivisors,
) -> Res<Checked> {
    let cr = &s.scalar.ring;
    s.owner.check(&c.remainder)?;
    let d = &c.denominator;
    demand(d.degree() >= 0 && cr.leading(d)? == s.c.one(), FAIL, "D monic")?;
    let dd = cr.derivative(ctx, d)?;
    verify_bezout(ctx, cr, d, &dd, &c.separable)?;
    demand(c.separable.gcd == cr.one(), FAIL, "D squarefree")?;
    let (numerator, at_infinity) = remainder_parts(ctx, s, curve, &c.remainder, d)?;
    let du = &c.unramified;
    demand(du.degree() >= 0 && cr.leading(du)? == s.c.one(), FAIL, "D_u monic")?;
    let dr = divide(ctx, cr, d, du)?;
    demand(dr.remainder.is_zero(), FAIL, "D_u divides D")?;
    verify_bezout(ctx, cr, du, &curve.finite.discriminant, &c.coprime)?;
    demand(c.coprime.gcd == cr.one(), FAIL, "D_u coprime to the discriminant")?;
    check_normal(ctx, s, curve, &c.normal)?;
    demand(
        c.normal.weights.iter().filter(|w| **w == 0).count() == 1,
        FAIL,
        "C exact: one weight zero",
    )?;
    demand(c.splitting.height() == 1, FAIL, "C′ of height one")?;
    let target = c.splitting.top();
    let m = map(ctx, s.c, target, &c.image)?;
    let r = PolyRing::new(target, "x")?;
    let ru = PolyRing::new(target, "u")?;
    let tf = moved(ctx, &m, &r, s, &curve.finite)?;
    let ti = moved(ctx, &m, &ru, s, &curve.infinity)?;
    let a = polys(ctx, &r, &m, &numerator)?;
    let g = constants(ctx, &ru, &m, &at_infinity)?;
    let dprime = m.poly(ctx, &r, &dd)?;
    let mut degrees = Vec::new();
    // D_u's classes.
    match &c.finite_classes {
        Some(classes) => {
            demand(du.degree() >= 1, FAIL, "classes over a nonconstant D_u")?;
            let modulus = m.poly(ctx, &r, du)?;
            degrees.extend(check_classes(
                ctx,
                &c.splitting,
                &r,
                &tf,
                &modulus,
                &a,
                &dprime,
                classes,
                false,
            )?);
        }
        None => demand(du.degree() == 0, FAIL, "D_u's classes")?,
    }
    // D_r's primes.
    let drm = m.poly(ctx, &r, &dr.quotient)?;
    match &c.ramified {
        Some(f) => {
            let ring = c.splitting.ring(1, "x")?;
            let input = ring.make(ctx, drm.coefficients().to_vec())?;
            verify_factorization(ctx, &c.splitting, 1, &input, f)?;
            demand(
                f.factors.iter().all(|(_, e)| *e == 1) && f.factors.len() == c.finite_primes.len(),
                FAIL,
                "one prime per factor of D_r",
            )?;
            for ((q, _), p) in f.factors.iter().zip(&c.finite_primes) {
                demand(
                    p.prime.coefficients() == q.coefficients() && same_base(&p.field, &c.splitting)?,
                    FAIL,
                    "the prime and its residue field",
                )?;
                degrees.extend(check_prime(ctx, &r, &tf, &a, &dprime, p, false)?);
            }
        }
        None => demand(
            dr.quotient.degree() == 0 && c.finite_primes.is_empty(),
            FAIL,
            "D_r's primes",
        )?,
    }
    // Infinity.
    let unramified = curve
        .infinity
        .discriminant
        .coefficient(0)
        .is_some_and(|v| !s.c.is_zero(v));
    let u = ru.x(ctx)?;
    match (&c.infinity_classes, &c.infinity_prime) {
        (Some(classes), None) => {
            demand(unramified, FAIL, "classes at an unramified infinity")?;
            degrees.extend(check_classes(
                ctx,
                &c.splitting,
                &ru,
                &ti,
                &u,
                &g,
                &ru.one(),
                classes,
                true,
            )?);
        }
        (None, Some(p)) => {
            demand(
                same_base(&p.field, &c.splitting)?,
                FAIL,
                "the residue field at infinity",
            )?;
            degrees.extend(check_prime(ctx, &ru, &ti, &g, &ru.one(), p, true)?);
        }
        _ => return fail(FAIL, "one route at infinity"),
    }
    // The relations.
    let comps = components_of(c);
    let n = comps.len();
    demand(
        c.coordinates.len() == n && degrees.len() == n,
        FAIL,
        "relation coverage",
    )?;
    let l = c.basis.len();
    demand(
        c.basis.windows(2).all(|w| w[0] < w[1]) && c.basis.iter().all(|&i| i < n),
        FAIL,
        "basis components",
    )?;
    let vectors: Vec<Vec<Rational>> = comps.iter().map(|(_, v)| rational(target, v)).collect::<Res<_>>()?;
    let dim = vectors.first().map_or(0, Vec::len);
    let basis_matrix: Vec<Vec<Rational>> = (0..dim)
        .map(|i| c.basis.iter().map(|&j| vectors[j][i].clone()).collect())
        .collect();
    demand(
        c.witness.columns == (0..l).collect::<Vec<_>>(),
        FAIL,
        "the minor's columns",
    )?;
    verify_rank(ctx, &basis_matrix, l, &c.witness)?;
    let q = RationalField;
    demand(c.scale.is_positive(), FAIL, "a positive common denominator")?;
    let mut divisors = vec![Vec::with_capacity(n); l];
    for (comp, coords) in c.coordinates.iter().enumerate() {
        demand(coords.len() == l, FAIL, "coordinate length")?;
        for (i, row) in basis_matrix.iter().enumerate() {
            let mut acc = Rational::zero();
            for (m_j, b) in coords.iter().zip(row) {
                let t = q.mul(ctx, m_j, b)?;
                acc = q.add(ctx, &acc, &t)?;
            }
            demand(acc == vectors[comp][i], FAIL, "a residue in the basis")?;
        }
        for (j, m_j) in coords.iter().enumerate() {
            let scaled = q.mul(ctx, m_j, &Rational::integer(c.scale.clone()))?;
            demand(scaled.denominator().is_one(), FAIL, "M a common denominator")?;
            divisors[j].push(scaled.numerator().clone());
        }
    }
    for coefficients in &divisors {
        let mut total = BigInt::ZERO;
        for (a, deg) in coefficients.iter().zip(&degrees) {
            let t = crate::integer::imul(ctx, a, &BigInt::from(*deg as u64))?;
            total = crate::integer::iadd(ctx, &total, &t)?;
        }
        demand(total.is_zero(), FAIL, "a residue divisor of degree zero")?;
    }
    let ideals = ideals_of(c);
    let components = comps
        .into_iter()
        .zip(ideals)
        .zip(degrees)
        .map(|(((infinity, value), ideal), degree)| Component {
            infinity,
            value,
            ideal,
            degree,
        })
        .collect();
    Ok(Checked { components, divisors })
}

// ---- The producer. ----

/// The class candidates: residue values in C′ (G15b), or monic irreducible polynomials over a rupture field (G16).
pub enum Candidates<'v> {
    /// Values.
    Values(&'v [E]),
    /// Polynomials.
    Polynomials(&'v [P]),
}

/// The certificate for r with residue values among `values` (in C′ = `splitting`, C embedded by `embedding`), D the
/// residues' squarefree denominator (producer).
#[allow(clippy::too_many_arguments)]
pub fn certify_residue_divisors(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    normal: &crate::alg_infinity::NormalBasis,
    remainder: &Alg<Element>,
    denominator: &Poly<CurveConstant>,
    splitting: &AlgebraicTower<RationalField>,
    image: &E,
    values: &[E],
) -> Res<ResidueDivisors> {
    certify_divisors(
        ctx,
        s,
        curve,
        normal,
        remainder,
        denominator,
        splitting,
        image,
        Candidates::Values(values),
    )
}

/// The certificate over any field ⊇ C (`splitting`), classes by `candidates` (producer). Over a rupture field the
/// components' values are the residues' normalized traces, so the divisors are the trace divisors (PORT4 G16).
#[allow(clippy::too_many_arguments)]
pub fn certify_divisors(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    normal: &crate::alg_infinity::NormalBasis,
    remainder: &Alg<Element>,
    denominator: &Poly<CurveConstant>,
    splitting: &AlgebraicTower<RationalField>,
    image: &E,
    candidates: Candidates<'_>,
) -> Res<ResidueDivisors> {
    let cr = &s.scalar.ring;
    let d = monic(ctx, cr, denominator)?;
    let dd = cr.derivative(ctx, &d)?;
    let separable = extended_gcd(ctx, cr, &d, &dd)?;
    let disc = &curve.finite.discriminant;
    let common = gcd(ctx, cr, &d, disc)?;
    let du = exact_divide(ctx, cr, &d, &common)?;
    let du = monic(ctx, cr, &du)?;
    let coprime = extended_gcd(ctx, cr, &du, disc)?;
    let target = splitting.top();
    let m = map(ctx, s.c, target, image)?;
    let r = PolyRing::new(target, "x")?;
    let ru = PolyRing::new(target, "u")?;
    let tf = moved(ctx, &m, &r, s, &curve.finite)?;
    let ti = moved(ctx, &m, &ru, s, &curve.infinity)?;
    let (numerator, at_infinity) = remainder_parts(ctx, s, curve, remainder, &d)?;
    let a = polys(ctx, &r, &m, &numerator)?;
    let g = constants(ctx, &ru, &m, &at_infinity)?;
    let dprime = m.poly(ctx, &r, &dd)?;
    let classes = |ctx: &mut Ctx, r: &Ring1<'_>, t: &Moved, modulus: &P, a: &V, d: &P| -> Res<Classes> {
        match &candidates {
            Candidates::Values(values) => {
                let mut c: Vec<E> = values.to_vec();
                c.push(target.zero());
                certify_classes(ctx, r, t, modulus, a, d, &c)
            }
            Candidates::Polynomials(polys) => {
                let mut c: Vec<P> = polys.to_vec();
                c.push(PolyRing::new(target, "t")?.x(ctx)?);
                certify_polynomial_classes(ctx, splitting, r, t, modulus, a, d, &c)
            }
        }
    };
    let finite_classes = if du.degree() >= 1 {
        let modulus = m.poly(ctx, &r, &du)?;
        Some(classes(ctx, &r, &tf, &modulus, &a, &dprime)?)
    } else {
        None
    };
    let dr = exact_divide(ctx, cr, &d, &du)?;
    let (ramified, finite_primes) = if dr.degree() >= 1 {
        let drm = m.poly(ctx, &r, &dr)?;
        let ring = splitting.ring(1, "x")?;
        let input = ring.make(ctx, drm.coefficients().to_vec())?;
        let Some(f) = factor(ctx, splitting, 1, &input)? else {
            return fail(FAIL, "a nonzero D_r");
        };
        let mut primes = Vec::with_capacity(f.factors.len());
        for (q, _) in &f.factors {
            let p = r.make(ctx, q.coefficients().to_vec())?;
            primes.push(certify_prime(ctx, &r, &tf, splitting, &a, &dprime, &p, false)?);
        }
        (Some(f), primes)
    } else {
        (None, Vec::new())
    };
    let unramified = curve
        .infinity
        .discriminant
        .coefficient(0)
        .is_some_and(|v| !s.c.is_zero(v));
    let u = ru.x(ctx)?;
    let (infinity_classes, infinity_prime) = if unramified {
        (Some(classes(ctx, &ru, &ti, &u, &g, &ru.one())?), None)
    } else {
        (
            None,
            Some(certify_prime(ctx, &ru, &ti, splitting, &g, &ru.one(), &u, true)?),
        )
    };
    let mut c = ResidueDivisors {
        remainder: remainder.clone(),
        denominator: d,
        separable,
        unramified: du,
        coprime,
        normal: normal_certificate(ctx, s, curve, normal)?,
        splitting: splitting.clone(),
        image: image.clone(),
        ramified,
        finite_classes,
        finite_primes,
        infinity_classes,
        infinity_prime,
        basis: Vec::new(),
        witness: RankWitness {
            rows: Vec::new(),
            columns: Vec::new(),
            inverse: Vec::new(),
        },
        coordinates: Vec::new(),
        scale: BigInt::from(1u64),
    };
    relations(ctx, target, &mut c)?;
    Ok(c)
}

/// The Q-basis (the first independent residues), the minor and every residue's coordinates (producer).
fn relations(ctx: &mut Ctx, target: Nf<'_>, c: &mut ResidueDivisors) -> Res<()> {
    let comps = components_of(c);
    let vectors: Vec<Vec<Rational>> = comps.iter().map(|(_, v)| rational(target, v)).collect::<Res<_>>()?;
    let dim = vectors.first().map_or(0, Vec::len);
    let all: Vec<Vec<Rational>> = (0..dim)
        .map(|i| vectors.iter().map(|v| v[i].clone()).collect())
        .collect();
    let w = rank_witness(ctx, &all)?;
    c.basis = w.columns.clone();
    let l = c.basis.len();
    c.witness = RankWitness {
        rows: w.rows.clone(),
        columns: (0..l).collect(),
        inverse: w.inverse.clone(),
    };
    let q = RationalField;
    let mut denominators = BigInt::from(1u64);
    let mut coordinates = Vec::with_capacity(vectors.len());
    for v in &vectors {
        let mut coords = Vec::with_capacity(l);
        for row in &w.inverse {
            let mut acc = Rational::zero();
            for (x, &ri) in row.iter().zip(&w.rows) {
                let t = q.mul(ctx, x, &v[ri])?;
                acc = q.add(ctx, &acc, &t)?;
            }
            let g = crate::integer::igcd(ctx, &denominators, acc.denominator())?;
            let lcm = crate::integer::iquot(ctx, &denominators, &g)?;
            denominators = crate::integer::imul(ctx, &lcm, acc.denominator())?;
            coords.push(acc);
        }
        coordinates.push(coords);
    }
    c.coordinates = coordinates;
    c.scale = denominators;
    Ok(())
}

#[cfg(test)]
mod tests;
