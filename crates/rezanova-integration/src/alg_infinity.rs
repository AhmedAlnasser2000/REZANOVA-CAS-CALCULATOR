// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L26 (PORT4 G11): poles at infinity, the reduction of f·dx to simple poles and exactness (replacing
//! `core/algebraic-infinity-reduction.ts`, `core/algebraic-differential-reduction.ts` and
//! `core/algebraic-exact-differential.ts` by the owner's decisions of 2026-12-12; results compared with TypeScript's).
//!
//! - The normal basis: G10's L(0) reduces the finite order against the infinity order (Hess); its rows η are an
//!   integral basis at finite places with x^(−δᵢ)ηᵢ an integral basis at infinity, δᵢ Hess's weights (one zero, the
//!   constant; the rest positive). Its connection E·η′ = M·η (E as the finite basis's).
//! - Schultz §4.3, layer by layer (review B's elimination, proved and decided at planning): h = Σ aᵢηᵢ / b with
//!   E | b square-free; the weight of row i is deg aᵢ + δᵢ + 1 − deg b and N the largest. With θ = x·d/dx and
//!   θ(x^(−δᵢ)ηᵢ) = Σⱼ Bᵢⱼ x^(−δⱼ)ηⱼ, B₀ = B(∞) has eigenvalues −j/e in (−1, 0], so kI + B₀ is invertible for every
//!   k ≥ 1. For k = N, …, 1: q = the layer's leading coefficients, c·(kI + B₀) = q; a coordinate with cᵢ ≠ 0 and
//!   δᵢ > k has no polynomial correction (no reduction to simple poles exists: by Liouville, not elementary); else
//!   pᵢ += cᵢx^(k−δᵢ) and a −= b·p′ + (b/E)·p·M. Schultz's printed system has Mᵢⱼ where Mⱼᵢ is meant (checked).
//! - The result: f = F′ + h with h of at most simple poles everywhere (deg aᵢ + δᵢ < deg b, Schultz Lemma 4.4), F
//!   with no constant term in the constant's coordinate (TypeScript's L(bound) projection may differ by a constant).
//! - Exactness (decision 3): f·dx = dF for some F in K iff the reduction succeeds with h = 0.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use crate::alg_conditions::Condition;
use crate::alg_curve::{AlgebraicCurve, CurveConstant, CurveScalar, CurveSetting};
use crate::alg_differential::{integration_conditions, verify_integration_conditions};
use crate::alg_geometry::CurveGeometry;
use crate::alg_hermite::{self, Connection, Hermite, clear, connection_of, derivative, reduce_hermite, value};
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{IntegralDomain, Ring};
use crate::linear::{LinearSystem, Outcome, solve_linear_system};
use crate::poly::{Poly, exact_divide, gcd};
use crate::tower::Element;
use rezanova_bigint::BigInt;

type P = Poly<CurveConstant>;

/// The curve's normal basis with its weights and connection.
#[derive(Clone, Debug, PartialEq)]
pub struct NormalBasis {
    /// ηᵢ.
    pub basis: Vec<Alg<Element>>,
    /// δᵢ ≥ 0, exactly one zero.
    pub weights: Vec<i64>,
    /// (Rᵀ)⁻¹ for the rows' θ-coordinates R: η-coordinates from θ-coordinates.
    pub inverse: Vec<Vec<CurveScalar>>,
    /// E·η′ = M·η.
    pub connection: Connection,
    /// B₀.
    pub leading: Vec<Vec<CurveConstant>>,
}

/// A value's η-coordinates.
pub fn normal_coordinates(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    inverse: &[Vec<CurveScalar>],
    v: &Alg<Element>,
) -> Res<Vec<CurveScalar>> {
    let f = &s.scalar;
    let theta = s.coordinates(ctx, &curve.coordinates, v)?;
    let mut out = Vec::with_capacity(inverse.len());
    for row in inverse {
        let mut acc = f.zero();
        for (a, b) in row.iter().zip(&theta) {
            if f.is_zero(a) || f.is_zero(b) {
                continue;
            }
            let t = f.mul(ctx, a, b)?;
            acc = f.add(ctx, &acc, &t)?;
        }
        out.push(acc);
    }
    Ok(out)
}

fn degree(p: &P) -> i64 {
    p.degree() as i64
}

/// B₀ = lim θ-matrix at infinity: entry x^(1+δⱼ−δᵢ)·Mᵢⱼ/E − δᵢ·[i = j], every entry regular (checked).
fn leading_matrix(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    connection: &Connection,
    weights: &[i64],
) -> Res<Vec<Vec<CurveConstant>>> {
    let c = &s.c;
    let e = &connection.denominator;
    let lc_e = s.scalar.ring.leading(e)?;
    let n = weights.len();
    let mut out = vec![vec![c.zero(); n]; n];
    for i in 0..n {
        for j in 0..n {
            let m = &connection.matrix[i][j];
            if !m.is_zero() {
                let exponent = degree(m) + 1 + weights[j] - weights[i] - degree(e);
                demand(
                    exponent <= 0,
                    Code::VerificationFailed,
                    "infinity basis derivative regular at infinity",
                )?;
                if exponent == 0 {
                    let lc = s.scalar.ring.leading(m)?;
                    out[i][j] = c.exact_divide(ctx, &lc, &lc_e)?;
                }
            }
            if i == j && weights[i] != 0 {
                let d = c.of_integer(ctx, &BigInt::from(weights[i]))?;
                out[i][j] = c.sub(ctx, &out[i][j], &d)?;
            }
        }
    }
    Ok(out)
}

/// The normal basis from the curve's geometry (L(0)'s Hess reduction), checked: one weight zero on a constant row,
/// the others positive, the connection's denominator the finite basis's, B₀ regular.
pub fn normal_basis(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    geometry: &CurveGeometry,
    finite: &Connection,
) -> Res<NormalBasis> {
    let space = &geometry.global_functions;
    let weights = space.hess.weights.clone();
    let n = weights.len();
    demand(
        n == curve.coordinates.degree
            && weights.iter().filter(|w| **w == 0).count() == 1
            && weights.iter().all(|w| *w >= 0),
        Code::VerificationFailed,
        "normal basis weights",
    )?;
    ctx.allocate((n * n) as u64)?;
    let mut basis = Vec::with_capacity(n);
    for row in &space.hess.reduced {
        basis.push(s.native(ctx, &curve.coordinates, row)?);
    }
    let constant = weights.iter().position(|w| *w == 0).unwrap_or(0);
    let d = derivative(ctx, s, &basis[constant])?;
    demand(
        s.owner.is_zero(&d),
        Code::VerificationFailed,
        "normal basis constant row",
    )?;
    let inverse = space.inverse.clone();
    let mut coordinates = |ctx: &mut Ctx, v: &Alg<Element>| normal_coordinates(ctx, s, curve, &inverse, v);
    let connection = connection_of(ctx, s, basis.clone(), &mut coordinates)?;
    demand(
        connection.denominator == finite.denominator,
        Code::VerificationFailed,
        "normal basis connection denominator",
    )?;
    let leading = leading_matrix(ctx, s, &connection, &weights)?;
    Ok(NormalBasis {
        basis,
        weights,
        inverse,
        connection,
        leading,
    })
}

// ---- One layer. ----

/// One layer k: the leading coefficients q, the solution c of c·(kI + B₀) = q.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    /// k ≥ 1.
    pub k: i64,
    /// c.
    pub c: Vec<CurveConstant>,
}

/// The outcome at infinity (TypeScript's `kind`).
#[derive(Clone, Debug, PartialEq)]
pub enum InfinityOutcome {
    /// Simple poles at infinity: F and h.
    Reduced {
        /// F = Σ pᵢηᵢ.
        primitive: Alg<Element>,
        /// h's numerators over b.
        numerators: Vec<P>,
        /// h.
        remainder: Alg<Element>,
    },
    /// No reduction to simple poles (TypeScript's `no-simple-pole-reduction`): at the last layer the coordinate
    /// `coordinate` has cᵢ ≠ 0 with δᵢ > k.
    Obstructed {
        /// The coordinate.
        coordinate: usize,
    },
}

/// The reduction at infinity of a differential with finite simple poles.
#[derive(Clone, Debug, PartialEq)]
pub struct InfinityReduction {
    /// The input.
    pub input: Alg<Element>,
    /// Its η-numerators over b.
    pub numerators: Vec<P>,
    /// b (E | b, square-free).
    pub denominator: P,
    /// The layers, from N down.
    pub layers: Vec<Layer>,
    /// pᵢ.
    pub coefficients: Vec<P>,
    /// The outcome.
    pub outcome: InfinityOutcome,
    /// The step's conditions.
    pub conditions: Vec<Condition<Element>>,
}

fn top_weight(a: &[P], weights: &[i64], d: i64) -> Option<i64> {
    a.iter()
        .zip(weights)
        .filter(|(p, _)| !p.is_zero())
        .map(|(p, w)| degree(p) + w + 1 - d)
        .max()
}

fn layer_rhs(ctx: &mut Ctx, s: &CurveSetting<'_>, a: &[P], weights: &[i64], d: i64, k: i64) -> Vec<CurveConstant> {
    let _ = ctx;
    a.iter()
        .zip(weights)
        .map(|(p, w)| {
            let e = d - 1 + k - w;
            if e < 0 {
                s.c.zero()
            } else {
                p.coefficient(e as usize).cloned().unwrap_or_else(|| s.c.zero())
            }
        })
        .collect()
}

fn layer_solve(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    leading: &[Vec<CurveConstant>],
    k: i64,
    q: &[CurveConstant],
) -> Res<Vec<CurveConstant>> {
    let c = &s.c;
    let n = q.len();
    let kk = c.of_integer(ctx, &BigInt::from(k))?;
    // c·A = q ⇔ Aᵀ·cᵀ = qᵀ.
    let mut matrix = vec![vec![c.zero(); n]; n];
    for i in 0..n {
        for j in 0..n {
            let mut v = leading[j][i].clone();
            if i == j {
                v = c.add(ctx, &v, &kk)?;
            }
            matrix[i][j] = v;
        }
    }
    let system = LinearSystem {
        columns: n,
        matrix,
        rhs: q.to_vec(),
    };
    let solution = solve_linear_system(ctx, c, &system)?;
    match solution.outcome {
        Outcome::Consistent { particular, nullspace } if nullspace.is_empty() => Ok(particular),
        _ => fail(Code::VerificationFailed, "infinity layer matrix invertible"),
    }
}

/// a −= b·p′ + (b/E)·p·M for one layer's correction p.
fn subtract_layer(ctx: &mut Ctx, s: &CurveSetting<'_>, normal: &NormalBasis, a: &mut [P], b: &P, p: &[P]) -> Res<()> {
    let r = &s.scalar.ring;
    let t = exact_divide(ctx, r, b, &normal.connection.denominator)?;
    for j in 0..a.len() {
        let dp = r.derivative(ctx, &p[j])?;
        let k = r.mul(ctx, b, &dp)?;
        let mut acc = r.sub(ctx, &a[j], &k)?;
        for (i, pi) in p.iter().enumerate() {
            if pi.is_zero() {
                continue;
            }
            let m = r.mul(ctx, pi, &normal.connection.matrix[i][j])?;
            let m = r.mul(ctx, &t, &m)?;
            acc = r.sub(ctx, &acc, &m)?;
        }
        a[j] = acc;
    }
    Ok(())
}

fn correction(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    weights: &[i64],
    k: i64,
    c: &[CurveConstant],
) -> Res<Option<Vec<P>>> {
    let r = &s.scalar.ring;
    let mut out = Vec::with_capacity(c.len());
    for (ci, w) in c.iter().zip(weights) {
        if s.c.is_zero(ci) {
            out.push(r.zero());
        } else if *w > k {
            return Ok(None);
        } else {
            out.push(r.monomial(ctx, ci.clone(), (k - w) as usize)?);
        }
    }
    Ok(Some(out))
}

/// The reduction at infinity (Schultz §4.3 layer by layer) of an input with finite simple poles.
pub fn reduce_infinity(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    normal: &NormalBasis,
    input: &Alg<Element>,
) -> Res<InfinityReduction> {
    let r = &s.scalar.ring;
    let coordinates = normal_coordinates(ctx, s, curve, &normal.inverse, input)?;
    let (numerators, b) = clear(ctx, s, &coordinates, &normal.connection.denominator)?;
    let db = r.derivative(ctx, &b)?;
    demand(
        gcd(ctx, r, &b, &db)?.degree() == 0,
        Code::InvalidInput,
        "finite poles must first be reduced",
    )?;
    let d = degree(&b);
    let n = numerators.len();
    let mut a = numerators.clone();
    let mut p = vec![r.zero(); n];
    let mut layers = Vec::new();
    let mut obstruction = None;
    if let Some(top) = top_weight(&a, &normal.weights, d) {
        let mut k = top;
        while k >= 1 {
            ctx.tick(1)?;
            let q = layer_rhs(ctx, s, &a, &normal.weights, d, k);
            let c = layer_solve(ctx, s, &normal.leading, k, &q)?;
            let Some(step) = correction(ctx, s, &normal.weights, k, &c)? else {
                let coordinate = c
                    .iter()
                    .zip(&normal.weights)
                    .position(|(ci, w)| !s.c.is_zero(ci) && *w > k)
                    .unwrap_or(0);
                layers.push(Layer { k, c });
                obstruction = Some(coordinate);
                break;
            };
            subtract_layer(ctx, s, normal, &mut a, &b, &step)?;
            for (pi, si) in p.iter_mut().zip(&step) {
                *pi = r.add(ctx, pi, si)?;
            }
            demand(
                top_weight(&a, &normal.weights, d).is_none_or(|w| w < k),
                Code::VerificationFailed,
                "infinity layer progress",
            )?;
            layers.push(Layer { k, c });
            k -= 1;
        }
    }
    let primitive = alg_hermite::combine(ctx, s, &p, &normal.basis)?;
    let (outcome, returned) = match obstruction {
        Some(coordinate) => (InfinityOutcome::Obstructed { coordinate }, Vec::new()),
        None => {
            let remainder = value(ctx, s, &normal.basis, &a, &b)?;
            (
                InfinityOutcome::Reduced {
                    primitive: primitive.clone(),
                    numerators: a,
                    remainder,
                },
                vec![primitive],
            )
        }
    };
    let conditions = integration_conditions(ctx, s, input, &returned)?;
    let proof = InfinityReduction {
        input: input.clone(),
        numerators,
        denominator: b,
        layers,
        coefficients: p,
        outcome,
        conditions,
    };
    verify_infinity(ctx, s, curve, normal, input, &proof)?;
    Ok(proof)
}

/// Checks a reduction at infinity by replaying its layers: each layer's system, the obstruction's coordinate, every
/// update; then f = F′ + h exactly and h's simple poles at infinity (deg aᵢ + δᵢ < deg b).
pub fn verify_infinity(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    normal: &NormalBasis,
    input: &Alg<Element>,
    proof: &InfinityReduction,
) -> Res<()> {
    let r = &s.scalar.ring;
    demand(
        proof.input == *input,
        Code::VerificationFailed,
        "infinity exact expected input",
    )?;
    let coordinates = normal_coordinates(ctx, s, curve, &normal.inverse, input)?;
    let (numerators, b) = clear(ctx, s, &coordinates, &normal.connection.denominator)?;
    demand(
        numerators == proof.numerators && b == proof.denominator,
        Code::VerificationFailed,
        "infinity exact clearing",
    )?;
    let d = degree(&b);
    let mut a = numerators;
    let mut p = vec![r.zero(); a.len()];
    let mut expected_k = top_weight(&a, &normal.weights, d);
    for (index, layer) in proof.layers.iter().enumerate() {
        demand(
            expected_k == Some(layer.k) && layer.k >= 1,
            Code::VerificationFailed,
            "infinity layer order",
        )?;
        let q = layer_rhs(ctx, s, &a, &normal.weights, d, layer.k);
        let c = layer_solve(ctx, s, &normal.leading, layer.k, &q)?;
        demand(c == layer.c, Code::VerificationFailed, "infinity layer solution")?;
        match correction(ctx, s, &normal.weights, layer.k, &c)? {
            None => {
                let InfinityOutcome::Obstructed { coordinate } = proof.outcome else {
                    return fail(Code::VerificationFailed, "infinity complete obstruction witness");
                };
                demand(
                    index + 1 == proof.layers.len()
                        && !s.c.is_zero(&c[coordinate])
                        && normal.weights[coordinate] > layer.k,
                    Code::VerificationFailed,
                    "infinity complete obstruction witness",
                )?;
                return verify_integration_conditions(ctx, s, input, &[], &proof.conditions);
            }
            Some(step) => {
                subtract_layer(ctx, s, normal, &mut a, &b, &step)?;
                for (pi, si) in p.iter_mut().zip(&step) {
                    *pi = r.add(ctx, pi, si)?;
                }
            }
        }
        expected_k = Some(layer.k - 1);
    }
    let InfinityOutcome::Reduced {
        primitive,
        numerators,
        remainder,
    } = &proof.outcome
    else {
        return fail(Code::VerificationFailed, "infinity complete obstruction witness");
    };
    demand(
        expected_k.is_none_or(|k| k <= 0),
        Code::VerificationFailed,
        "infinity complete layers",
    )?;
    demand(
        top_weight(&a, &normal.weights, d).is_none_or(|w| w <= 0),
        Code::VerificationFailed,
        "complete simple-pole remainder at infinity",
    )?;
    let f = alg_hermite::combine(ctx, s, &p, &normal.basis)?;
    let h = value(ctx, s, &normal.basis, &a, &b)?;
    demand(
        p == proof.coefficients && f == *primitive && a == *numerators && h == *remainder,
        Code::VerificationFailed,
        "infinity complete final mapping",
    )?;
    let df = derivative(ctx, s, &f)?;
    let sum = s.owner.add(ctx, &df, &h)?;
    demand(
        sum == *input,
        Code::VerificationFailed,
        "infinity independent reconstruction",
    )?;
    verify_integration_conditions(ctx, s, input, core::slice::from_ref(primitive), &proof.conditions)
}

// ---- The differential's reduction (TypeScript's `reduceAlgebraicDifferentialWithin`, without its residues). ----

/// What a curve's reductions need, computed once per curve.
#[derive(Clone, Debug)]
pub struct Reducer {
    /// The finite basis's connection.
    pub connection: Connection,
    /// The normal basis.
    pub normal: NormalBasis,
}

/// The connection and the normal basis of a curve.
pub fn reducer(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, geometry: &CurveGeometry) -> Res<Reducer> {
    let connection = alg_hermite::connection(ctx, s, curve)?;
    let normal = normal_basis(ctx, s, curve, geometry, &connection)?;
    Ok(Reducer { connection, normal })
}

/// Hermite, then infinity: f = g′ + h with h of simple poles everywhere, or no such reduction.
#[derive(Clone, Debug, PartialEq)]
pub struct DifferentialReduction {
    /// f.
    pub input: Alg<Element>,
    /// The finite reduction.
    pub hermite: Hermite,
    /// The reduction at infinity of its remainder.
    pub infinity: InfinityReduction,
    /// g = Hermite's field part + F, when reduced.
    pub field_part: Option<Alg<Element>>,
    /// h, when reduced.
    pub remainder: Option<Alg<Element>>,
    /// The step's conditions.
    pub conditions: Vec<Condition<Element>>,
}

impl DifferentialReduction {
    /// TypeScript's kind: `simple-poles` or `infinity-unsolved`.
    pub fn reduced(&self) -> bool {
        self.field_part.is_some()
    }
}

/// TypeScript's `reduceAlgebraicDifferentialWithin` (residues added by the residue module).
pub fn reduce_differential(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    reducer: &Reducer,
    input: &Alg<Element>,
) -> Res<DifferentialReduction> {
    let hermite = reduce_hermite(ctx, s, curve, &reducer.connection, input)?;
    let infinity = reduce_infinity(ctx, s, curve, &reducer.normal, &hermite.remainder)?;
    let (field_part, remainder, returned) = match &infinity.outcome {
        InfinityOutcome::Reduced {
            primitive, remainder, ..
        } => {
            let g = s.owner.add(ctx, &hermite.field_part, primitive)?;
            (Some(g.clone()), Some(remainder.clone()), g)
        }
        InfinityOutcome::Obstructed { .. } => (None, None, hermite.field_part.clone()),
    };
    let conditions = integration_conditions(ctx, s, input, core::slice::from_ref(&returned))?;
    Ok(DifferentialReduction {
        input: input.clone(),
        hermite,
        infinity,
        field_part,
        remainder,
        conditions,
    })
}

/// Checks a differential reduction: both stages, g and h, f = g′ + h.
pub fn verify_differential_reduction(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    reducer: &Reducer,
    input: &Alg<Element>,
    proof: &DifferentialReduction,
) -> Res<()> {
    demand(
        proof.input == *input,
        Code::VerificationFailed,
        "algebraic reduction complete expected input",
    )?;
    alg_hermite::verify_hermite(ctx, s, curve, &reducer.connection, input, &proof.hermite)?;
    verify_infinity(
        ctx,
        s,
        curve,
        &reducer.normal,
        &proof.hermite.remainder,
        &proof.infinity,
    )?;
    let returned = match (&proof.infinity.outcome, &proof.field_part, &proof.remainder) {
        (
            InfinityOutcome::Reduced {
                primitive, remainder, ..
            },
            Some(g),
            Some(h),
        ) => {
            let expected = s.owner.add(ctx, &proof.hermite.field_part, primitive)?;
            demand(
                expected == *g && remainder == h,
                Code::VerificationFailed,
                "algebraic reduction exact correction/remainder",
            )?;
            let dg = derivative(ctx, s, g)?;
            let sum = s.owner.add(ctx, &dg, h)?;
            demand(
                sum == *input,
                Code::VerificationFailed,
                "algebraic reduction independent derivative reconstruction",
            )?;
            g.clone()
        }
        (InfinityOutcome::Obstructed { .. }, None, None) => proof.hermite.field_part.clone(),
        _ => return fail(Code::VerificationFailed, "algebraic reduction unsolved-stage coverage"),
    };
    verify_integration_conditions(ctx, s, input, core::slice::from_ref(&returned), &proof.conditions)
}

/// The outside review's pole-bound check: f = g′ + h with h of simple poles forces g's pole divisor to be exactly
/// Σ (−c − 1)·P over the places where f·dx has coefficient c < −1 (a pole of order m ≥ 2 of f·dx is one of dg, so g
/// has one of order m − 1; where f·dx has at most a simple pole so has dg, and g none).
pub fn check_pole_bound(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    geometry: &CurveGeometry,
    proof: &DifferentialReduction,
) -> Res<()> {
    let Some(g) = &proof.field_part else {
        return Ok(());
    };
    let differential = crate::alg_differential::certify_differential(ctx, s, curve, geometry, &proof.input)?;
    let bound = crate::alg_differential::primitive_bound_entries(&differential, false)?;
    let bound = crate::alg_divisor::construct_divisor(ctx, s, &bound)?;
    let poles = if s.owner.is_zero(g) || s.owner.is_zero(&derivative(ctx, s, g)?) {
        crate::alg_divisor::construct_divisor(ctx, s, &[])?
    } else {
        let div = crate::alg_divisor::principal_divisor(ctx, s, curve, g)?;
        let entries: Vec<crate::alg_divisor::DivisorEntry> = div
            .divisor
            .entries
            .iter()
            .filter(|e| e.coefficient < 0)
            .map(|e| crate::alg_divisor::DivisorEntry {
                place: e.place.clone(),
                coefficient: -e.coefficient,
            })
            .collect();
        crate::alg_divisor::construct_divisor(ctx, s, &entries)?
    };
    demand(
        crate::alg_divisor::equal_divisors(ctx, s, &poles, &bound)?,
        Code::VerificationFailed,
        "primitive pole divisor equals the differential's bound",
    )
}

// ---- Exactness (decision 3). ----

/// Whether f·dx = dF for some F in K (TypeScript's `AlgebraicExactDifferential`, decided by the reduction).
#[derive(Clone, Debug, PartialEq)]
pub struct ExactDifferential {
    /// The reduction that decides it.
    pub reduction: DifferentialReduction,
    /// F (normalized: no constant term in the constant's coordinate), or none (`no-field-primitive`).
    pub primitive: Option<Alg<Element>>,
    /// The step's conditions (input, F).
    pub conditions: Vec<Condition<Element>>,
}

/// TypeScript's `solveAlgebraicExactDifferentialWithin`: exact iff the reduction succeeds with remainder zero (a
/// nonzero h with simple poles is never dG: a pole of G gives dG a pole of order ≥ 2, and G without poles is a
/// constant).
pub fn exact_differential(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    reducer: &Reducer,
    input: &Alg<Element>,
) -> Res<ExactDifferential> {
    let reduction = reduce_differential(ctx, s, curve, reducer, input)?;
    let primitive = match (&reduction.field_part, &reduction.remainder) {
        (Some(g), Some(h)) if s.owner.is_zero(h) => Some(g.clone()),
        _ => None,
    };
    let returned: Vec<Alg<Element>> = primitive.iter().cloned().collect();
    let conditions = integration_conditions(ctx, s, input, &returned)?;
    if let Some(g) = &primitive {
        let dg = derivative(ctx, s, g)?;
        demand(
            dg == *input,
            Code::VerificationFailed,
            "exact differential independent explicit target",
        )?;
    }
    Ok(ExactDifferential {
        reduction,
        primitive,
        conditions,
    })
}

#[cfg(test)]
mod tests;
