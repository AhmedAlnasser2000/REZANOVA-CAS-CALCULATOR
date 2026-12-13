// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L27 (PORT4 G11): the residues of a differential with at most simple poles (replacing the local expansions of
//! `core/algebraic-residue-data.ts` and `core/algebraic-differential-residues.ts` by evaluation, owner decision
//! 2026-12-12; the values, their minimal polynomials and the residue polynomial are TypeScript's results).
//!
//! - h = A/b with A = Σ aᵢwᵢ integral and b square-free (checked), and x·h integral at infinity (checked: simple poles
//!   at infinity, Schultz Lemma 4.4). At a place P over a prime p | b with ramification e: Res_P(h·dx) = e·(A/b′)(P)
//!   (h·dx = (A/b′)·d log b); at a place at infinity: Res_P = −e·(x·h)(P) (h·dx = −x·h·d log u). Both are G10's
//!   evaluations of functions regular at P, in P's residue field.
//! - Each nonzero residue's minimal polynomial over C (G4); the residue polynomial is their LCM, square-free; the
//!   residue theorem Σ_P Tr_{κ(P)/C} Res_P = 0 (TypeScript's check).
//! - Trager's resultant, as an independent check (decision 2, corrected by both outside reviews): over each p | b the
//!   characteristic polynomial of multiplication by A/b′ on O/pO as a C-linear map (Hessenberg) has as nonzero roots
//!   exactly the values Res_P/e_P for P | p; its square-free part must equal the LCM of the minimal polynomials of
//!   those values. It uses the order's multiplication tables only, not the places.

extern crate alloc;

use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;

use crate::alg_curve::{AlgebraicCurve, CurveConstant, CurveSetting};
use crate::alg_differential::PoleCoverage;
use crate::alg_factor::factor;
use crate::alg_hermite::{clear, poly_native};
use crate::alg_ideal::Orders;
use crate::alg_lattice;
use crate::alg_place::{self, Place, PlaceDecomposition, evaluate_integral};
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, IntegralDomain, Ring};
use crate::nf_relative::constant_minimal_polynomial;
use crate::poly::{Poly, PolyRing, divide, exact_divide, gcd, monic};
use crate::rational::Rational;
use crate::tower::Element;
use rezanova_bigint::BigInt;

type P = Poly<CurveConstant>;

/// The residue at one place: its value in κ(P) and, when nonzero, its minimal polynomial over C (monic, low first).
#[derive(Clone, Debug)]
pub struct Residue {
    /// The place.
    pub place: Rc<Place>,
    /// Res_P(h·dx) in κ(P).
    pub value: Alg<Rational>,
    /// Its minimal polynomial over C, when nonzero.
    pub minimal: Option<P>,
}

/// The residues of h·dx (TypeScript's `AlgebraicDifferentialResidues`, kept to its results).
#[derive(Clone, Debug)]
pub struct DifferentialResidues {
    /// h.
    pub input: Alg<Element>,
    /// A's coordinates (polynomials).
    pub numerators: Vec<P>,
    /// b (square-free).
    pub denominator: P,
    /// The places over each factor of b.
    pub finite: Vec<PlaceDecomposition>,
    /// One entry per place over b, then per place at infinity.
    pub entries: Vec<Residue>,
    /// The LCM of the minimal polynomials (monic, square-free).
    pub polynomial: P,
}

fn orders_of(curve: &AlgebraicCurve) -> Orders<'_> {
    Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    }
}

fn ramification(ctx: &mut Ctx, place: &Place) -> Res<Alg<Rational>> {
    let k = place.residue.field(3)?;
    let Ok(e) = i64::try_from(place.ramification) else {
        return fail(Code::InvalidInput, "ramification size");
    };
    k.of_integer(ctx, &BigInt::from(e))
}

/// x·h regular at every place at infinity: its infinity-order coordinates have no pole at u = 0.
fn simple_at_infinity(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, xh: &Alg<Element>) -> Res<bool> {
    let coordinates = s.order_coordinates(ctx, &curve.coordinates, &curve.infinity, xh)?;
    Ok(coordinates
        .iter()
        .all(|v| v.denominator().coefficient(0).is_some_and(|c| !s.c.is_zero(c))))
}

fn minimal(ctx: &mut Ctx, place: &Place, value: &Alg<Rational>) -> Res<P> {
    Ok(constant_minimal_polynomial(ctx, &place.residue, 1, 3, value)?.polynomial)
}

fn x_native(ctx: &mut Ctx, s: &CurveSetting<'_>) -> Res<Alg<Element>> {
    let x = s.scalar.ring.x(ctx)?;
    poly_native(ctx, s, &x)
}

/// h prepared for evaluation: A's coordinates over b (square-free), A/b′ and x·h (checked: simple poles).
#[derive(Clone, Debug)]
pub struct Evaluator {
    /// A's coordinates.
    pub numerators: Vec<P>,
    /// b.
    pub denominator: P,
    /// A/b′, when b is not constant.
    pub finite: Option<Alg<Element>>,
    /// x·h.
    pub infinity: Alg<Element>,
}

/// Prepares h, demanding at most simple poles everywhere.
pub fn evaluator(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, input: &Alg<Element>) -> Res<Evaluator> {
    let r = &s.scalar.ring;
    let coordinates = s.order_coordinates(ctx, &curve.coordinates, &curve.finite, input)?;
    let one = r.one();
    let (numerators, denominator) = clear(ctx, s, &coordinates, &one)?;
    let db = r.derivative(ctx, &denominator)?;
    demand(
        gcd(ctx, r, &denominator, &db)?.degree() == 0,
        Code::InvalidInput,
        "residue extraction requires simple poles",
    )?;
    let x = x_native(ctx, s)?;
    let infinity = s.owner.mul(ctx, &x, input)?;
    demand(
        simple_at_infinity(ctx, s, curve, &infinity)?,
        Code::InvalidInput,
        "residue extraction requires simple poles",
    )?;
    // A/b′ = h·b/b′.
    let finite = if denominator.degree() > 0 {
        let b = poly_native(ctx, s, &denominator)?;
        let dbn = poly_native(ctx, s, &db)?;
        let t = s.owner.mul(ctx, input, &b)?;
        Some(s.owner.exact_divide(ctx, &t, &dbn)?)
    } else {
        None
    };
    Ok(Evaluator {
        numerators,
        denominator,
        finite,
        infinity,
    })
}

/// Res_P(h·dx): −e·(x·h)(P) at infinity, e·(A/b′)(P) over a prime dividing b, zero elsewhere.
pub fn residue_at(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    ev: &Evaluator,
    place: &Place,
) -> Res<Alg<Rational>> {
    let k = place.residue.field(3)?;
    let r = &s.scalar.ring;
    let value = if place.infinity {
        let v = evaluate_integral(ctx, s, curve, place, &ev.infinity)?;
        k.neg(ctx, &v)?
    } else {
        let over_b = ev.denominator.degree() > 0 && divide(ctx, r, &ev.denominator, &place.prime)?.remainder.is_zero();
        match (&ev.finite, over_b) {
            (Some(f), true) => evaluate_integral(ctx, s, curve, place, f)?,
            _ => return Ok(k.zero()),
        }
    };
    let e = ramification(ctx, place)?;
    k.mul(ctx, &e, &value)
}

fn assemble(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    input: &Alg<Element>,
    ev: Evaluator,
    finite: Vec<PlaceDecomposition>,
    places: &[Rc<Place>],
) -> Res<DifferentialResidues> {
    let mut entries = Vec::with_capacity(places.len());
    for place in places {
        let value = residue_at(ctx, s, curve, &ev, place)?;
        entries.push(entry(ctx, place, value)?);
    }
    let polynomial = residue_polynomial(ctx, s, &entries)?;
    let proof = DifferentialResidues {
        input: input.clone(),
        numerators: ev.numerators,
        denominator: ev.denominator,
        finite,
        entries,
        polynomial,
    };
    check_residue_theorem(ctx, s, &proof)?;
    check_resultant(ctx, s, curve, &proof)?;
    Ok(proof)
}

/// The residues of a differential with at most simple poles, by evaluation: at the places over b's factors, then at
/// the places at infinity (`infinity`, the decomposition over u).
pub fn differential_residues(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    infinity: &PlaceDecomposition,
    input: &Alg<Element>,
) -> Res<DifferentialResidues> {
    let ev = evaluator(ctx, s, curve, input)?;
    let mut finite = Vec::new();
    if ev.denominator.degree() > 0 {
        let Some(factors) = factor(ctx, s.constants_tower(), 1, &ev.denominator)? else {
            return fail(Code::VerificationFailed, "residue nonzero denominator");
        };
        for (p, _) in &factors.factors {
            finite.push(alg_place::decompose_places(ctx, s, orders_of(curve), p, false)?);
        }
    }
    let places: Vec<Rc<Place>> = finite
        .iter()
        .flat_map(|d| d.places.iter().cloned())
        .chain(infinity.places.iter().cloned())
        .collect();
    assemble(ctx, s, curve, input, ev, finite, &places)
}

/// The residues at a pole coverage's places (TypeScript's `constructAlgebraicCoveredResiduesWithin`): every place
/// of order −1 must have a nonzero residue and every other place a zero one.
pub fn covered_residues(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    coverage: &PoleCoverage,
) -> Res<DifferentialResidues> {
    demand(
        coverage.entries.iter().all(|e| e.order.is_none_or(|o| o >= -1)),
        Code::InvalidInput,
        "residue extraction requires simple poles",
    )?;
    let ev = evaluator(ctx, s, curve, &coverage.input)?;
    let places: Vec<Rc<Place>> = coverage.entries.iter().map(|e| e.place.clone()).collect();
    let proof = assemble(ctx, s, curve, &coverage.input, ev, coverage.finite.clone(), &places)?;
    for (e, r) in coverage.entries.iter().zip(&proof.entries) {
        demand(
            (e.order == Some(-1)) == r.minimal.is_some(),
            Code::VerificationFailed,
            "covered residue nonzero exactly at simple poles",
        )?;
    }
    Ok(proof)
}

fn entry(ctx: &mut Ctx, place: &Rc<Place>, value: Alg<Rational>) -> Res<Residue> {
    let k = place.residue.field(3)?;
    let minimal = if k.is_zero(&value) {
        None
    } else {
        Some(minimal(ctx, place, &value)?)
    };
    Ok(Residue {
        place: place.clone(),
        value,
        minimal,
    })
}

/// The LCM of the nonzero residues' minimal polynomials, monic and square-free (checked).
fn residue_polynomial(ctx: &mut Ctx, s: &CurveSetting<'_>, entries: &[Residue]) -> Res<P> {
    let r = PolyRing::new(s.c, "residue")?;
    let list: Vec<P> = entries.iter().filter_map(|e| e.minimal.clone()).collect();
    let lcm = alg_lattice::denominators(ctx, &s.rules, &r, &list)?.common;
    let d = r.derivative(ctx, &lcm)?;
    demand(
        gcd(ctx, &r, &lcm, &d)?.degree() == 0,
        Code::VerificationFailed,
        "complete square-free residue value polynomial",
    )?;
    Ok(lcm)
}

/// Σ_P Tr_{κ(P)/C} Res_P = 0, the trace as (deg P / deg m)·(the sum of m's roots) (TypeScript's check).
pub fn check_residue_theorem(ctx: &mut Ctx, s: &CurveSetting<'_>, proof: &DifferentialResidues) -> Res<()> {
    let c = &s.c;
    let mut sum = c.zero();
    for e in &proof.entries {
        let Some(m) = &e.minimal else { continue };
        let d = m.degree() as u64;
        demand(
            d > 0 && e.place.degree % d == 0,
            Code::VerificationFailed,
            "residue minimal-polynomial extension degree",
        )?;
        let next = m.coefficient(d as usize - 1).cloned().unwrap_or_else(|| c.zero());
        let k = c.of_integer(ctx, &BigInt::from(e.place.degree / d))?;
        let t = c.mul(ctx, &next, &k)?;
        sum = c.sub(ctx, &sum, &t)?;
    }
    demand(
        c.is_zero(&sum),
        Code::VerificationFailed,
        "complete global residue trace identity",
    )
}

/// The outside reviews' check: a residue of h·dx equals that of f·dx (dF has none), so at a finite place over a prime
/// not dividing f's own denominator (f is regular there) the residue must vanish, though h's denominator may carry the
/// factors of E that the reduction at infinity brings in.
pub fn check_regular_input(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    input: &Alg<Element>,
    proof: &DifferentialResidues,
) -> Res<()> {
    let r = &s.scalar.ring;
    let coordinates = s.order_coordinates(ctx, &curve.coordinates, &curve.finite, input)?;
    let one = r.one();
    let (_, delta) = clear(ctx, s, &coordinates, &one)?;
    for e in &proof.entries {
        if e.place.infinity || e.minimal.is_none() {
            continue;
        }
        demand(
            divide(ctx, r, &delta, &e.place.prime)?.remainder.is_zero(),
            Code::VerificationFailed,
            "residue at a place where the integrand is regular",
        )?;
    }
    Ok(())
}

// ---- Trager's resultant as a characteristic polynomial. ----

/// The characteristic polynomial det(Z·I − M) (monic, low first) by Hessenberg reduction over a field.
pub fn characteristic<F: Field>(ctx: &mut Ctx, f: &F, matrix: &[Vec<F::E>]) -> Res<Vec<F::E>> {
    let n = matrix.len();
    let mut h: Vec<Vec<F::E>> = matrix.to_vec();
    ctx.allocate((n * n) as u64)?;
    for m in 1..n.saturating_sub(1) {
        let Some(i) = (m..n).find(|&i| !f.is_zero(&h[i][m - 1])) else {
            continue;
        };
        if i != m {
            h.swap(i, m);
            for row in h.iter_mut() {
                row.swap(i, m);
            }
        }
        let pivot = h[m][m - 1].clone();
        for j in (m + 1)..n {
            if f.is_zero(&h[j][m - 1]) {
                continue;
            }
            let u = f.exact_divide(ctx, &h[j][m - 1], &pivot)?;
            for k in 0..n {
                let t = f.mul(ctx, &u, &h[m][k])?;
                h[j][k] = f.sub(ctx, &h[j][k], &t)?;
            }
            for row in h.iter_mut() {
                let t = f.mul(ctx, &u, &row[j])?;
                row[m] = f.add(ctx, &row[m], &t)?;
            }
        }
    }
    // p₀ = 1; p_{m+1} = (Z − h_mm)·p_m − Σ_{i=1}^{m} (Π_{k=m−i+1}^{m} h_{k,k−1})·h_{m−i,m}·p_{m−i}.
    let mut p: Vec<Vec<F::E>> = vec![vec![f.one()]];
    for m in 0..n {
        let prev = &p[m];
        let mut next = vec![f.zero(); m + 2];
        for (k, v) in prev.iter().enumerate() {
            next[k + 1] = f.add(ctx, &next[k + 1], v)?;
            let t = f.mul(ctx, &h[m][m], v)?;
            next[k] = f.sub(ctx, &next[k], &t)?;
        }
        let mut t = f.one();
        for i in 1..=m {
            t = f.mul(ctx, &t, &h[m - i + 1][m - i])?;
            let coefficient = f.mul(ctx, &t, &h[m - i][m])?;
            if f.is_zero(&coefficient) {
                continue;
            }
            for (k, v) in p[m - i].iter().enumerate() {
                let w = f.mul(ctx, &coefficient, v)?;
                next[k] = f.sub(ctx, &next[k], &w)?;
            }
        }
        p.push(next);
    }
    Ok(p.pop().unwrap_or_default())
}

/// m(e·Z)/e^d: the minimal polynomial of ρ/e from that of ρ.
fn scaled(ctx: &mut Ctx, s: &CurveSetting<'_>, m: &P, e: u64) -> Res<P> {
    let c = &s.c;
    let r = PolyRing::new(*c, "residue")?;
    let d = m.degree() as usize;
    let ek = c.of_integer(ctx, &BigInt::from(e))?;
    let mut out = Vec::with_capacity(d + 1);
    for (k, v) in m.coefficients().iter().enumerate() {
        let mut t = v.clone();
        for _ in k..d {
            t = c.exact_divide(ctx, &t, &ek)?;
        }
        out.push(t);
    }
    r.make(ctx, out)
}

/// Over each prime p | b: the nonzero roots of det(Z − A/b′ on O/pO) are exactly {Res_P/e_P : P | p}.
fn check_resultant(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    proof: &DifferentialResidues,
) -> Res<()> {
    if proof.denominator.degree() <= 0 {
        return Ok(());
    }
    let c = &s.c;
    let r = &s.scalar.ring;
    let rz = PolyRing::new(*c, "residue")?;
    let db = r.derivative(ctx, &proof.denominator)?;
    let n = proof.numerators.len();
    for d in &proof.finite {
        let p = &d.prime;
        let deg = p.degree() as usize;
        // A/b′'s order coordinates modulo p: aᵢ·(b′)⁻¹.
        let inverse = crate::poly::extended_gcd(ctx, r, &db, p)?;
        demand(
            inverse.gcd.degree() == 0,
            Code::VerificationFailed,
            "residue b′ unit modulo p",
        )?;
        let mut coordinates = Vec::with_capacity(n);
        for a in &proof.numerators {
            let t = r.mul(ctx, a, &inverse.s)?;
            coordinates.push(divide(ctx, r, &t, p)?.remainder);
        }
        // Multiplication by v on O/pO: v·e_b = Σ_a c_a Σ_i T_a[i][b] e_i, then times x^j.
        // products[b][i] = Σ_a c_a·T_a[i][b].
        let mut products = vec![vec![r.zero(); n]; n];
        for (ca, table) in coordinates.iter().zip(&curve.finite.multiplication) {
            if ca.is_zero() {
                continue;
            }
            for (i, row) in table.iter().enumerate() {
                for (b, t) in row.iter().enumerate() {
                    let m = r.mul(ctx, ca, t)?;
                    products[b][i] = r.add(ctx, &products[b][i], &m)?;
                }
            }
        }
        let mut columns: Vec<Vec<CurveConstant>> = Vec::with_capacity(n * deg);
        for column_products in &products {
            for j in 0..deg {
                let xj = r.monomial(ctx, c.one(), j)?;
                let mut column = Vec::with_capacity(n * deg);
                for product in column_products {
                    let acc = r.mul(ctx, product, &xj)?;
                    let acc = divide(ctx, r, &acc, p)?.remainder;
                    for l in 0..deg {
                        column.push(acc.coefficient(l).cloned().unwrap_or_else(|| c.zero()));
                    }
                }
                columns.push(column);
            }
        }
        let size = n * deg;
        let matrix: Vec<Vec<CurveConstant>> = (0..size)
            .map(|row| columns.iter().map(|col| col[row].clone()).collect())
            .collect();
        let chi = characteristic(ctx, c, &matrix)?;
        let mut chi = chi;
        while chi.len() > 1 && c.is_zero(&chi[0]) {
            chi.remove(0);
        }
        let chi = rz.make(ctx, chi)?;
        let dchi = rz.derivative(ctx, &chi)?;
        let g = gcd(ctx, &rz, &chi, &dchi)?;
        let radical = exact_divide(ctx, &rz, &chi, &g)?;
        let radical = monic(ctx, &rz, &radical)?;
        let mut list = Vec::new();
        for place in &d.places {
            let Some(e) = proof.entries.iter().find(|e| Rc::ptr_eq(&e.place, place)) else {
                return fail(Code::VerificationFailed, "residue complete finite coverage");
            };
            if let Some(m) = &e.minimal {
                list.push(scaled(ctx, s, m, place.ramification)?);
            }
        }
        let expected = alg_lattice::denominators(ctx, &s.rules, &rz, &list)?.common;
        demand(radical == expected, Code::VerificationFailed, "residue resultant check")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
