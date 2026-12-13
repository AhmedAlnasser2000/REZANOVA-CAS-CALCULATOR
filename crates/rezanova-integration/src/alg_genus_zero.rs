// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L30 (PORT4 G11): curves of genus zero (ports of `core/genus-zero-parameter.ts`,
//! `core/genus-zero-constant-extension.ts`, `core/genus-zero-integration.ts`, `core/rational-curve-exact-differential.ts`
//! and `core/algebraic-rational-primitive.ts`, with the owner's decisions of 2026-12-12).
//!
//! - The parameter (decision 4 and its refinement, van Hoeij 1997, Sendra–Winkler 1997): a known place of degree one
//!   (TypeScript's first: at infinity; then the canonical divisor's finite places) gives L(P) = ⟨1, t⟩; else a known
//!   place of odd degree 2m + 1 (one exists at infinity when n is odd) gives D = P + m·K of degree one, ℓ(D) = 2, and
//!   t = u/v for a basis u, v (1 ∉ L(D) when D is not effective: both outside reviews); else a nonzero f in L(−K)
//!   gives E = div(f) − K, effective of degree two: a place of degree one in it, or C extended by the residue field of
//!   its single place of degree two (never more than quadratic; TypeScript extends by an infinity place's field).
//! - Checked: deg(t)_∞ = 1; x and the basis 1, θ, …, θⁿ⁻¹ recovered as rational functions of t (a homogeneous solve
//!   whose degree is the value's pole degree) and mapped back exactly; t ↦ t; dt transported.
//! - Integration (owner decision 11, the hybrid): an exact input by the reduction alone; otherwise TypeScript's route,
//!   f·dx moved to C′(t)·dt, constant rational Hermite (PORT1), the rational part mapped back (a relative trace when
//!   C′ ≠ C), and the residual's log part grouped by residue value (Rothstein–Trager over C′, one root extension per
//!   factor of the residue resultant); the candidate is elementary only by differentiation.
//! - Exactness on a rational presentation (G9's parametrization): exact iff the Hermite residual is zero.
//! - PORT1's root-log primitives embedded on a curve: each modulus factored over C, one root extension per factor.

extern crate alloc;

use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;

use crate::alg_curve::{AlgebraicCurve, CurveConstant, CurveField, CurveScalar, CurveSetting, curve_field};
use crate::alg_differential::integration_conditions;
use crate::alg_divisor::{Divisor, DivisorEntry, construct_divisor, principal_divisor, scale_divisor};
use crate::alg_embed::Embedding;
use crate::alg_factor::{extend, factor};
use crate::alg_geometry::CanonicalGeometry;
use crate::alg_hermite::derivative;
use crate::alg_ideal::Orders;
use crate::alg_models::{
    Parametrization, backward as rational_backward, forward as rational_forward, try_parametrization,
};
use crate::alg_place::{self, Place};
use crate::alg_primitive::{
    Elementary, Extension, Primitive, TraceLogInput, check_elementary, extension, primitive, root_extension,
};
use crate::alg_quotient::convert_value;
use crate::alg_rr::riemann_roch;
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{IntegralDomain, Ring};
use crate::hermite::hermite_reduce;
use crate::linear::{LinearSystem, Outcome, solve_linear_system};
use crate::nf_present::{present, presented_value};
use crate::poly::{Poly, exact_divide};
use crate::rational::Rational;
use crate::tower::Element;
use rezanova_bigint::BigInt;

type P = Poly<CurveConstant>;

fn orders_of(curve: &AlgebraicCurve) -> Orders<'_> {
    Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    }
}

/// C(t), the parameter's field.
pub fn parameter_field<'a>(s: &CurveSetting<'a>) -> Res<CurveField<'a>> {
    curve_field(&s.c, "parameter")
}

fn x_native(ctx: &mut Ctx, s: &CurveSetting<'_>) -> Res<Alg<Element>> {
    let x = s.scalar.ring.x(ctx)?;
    s.scalar_native(ctx, &s.scalar.from_poly(x))
}

/// How the parameter's divisor was found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParameterKind {
    /// D = P, a known place of degree one (TypeScript's case when P is at infinity).
    DegreeOne,
    /// D = P + m·K, P of degree 2m + 1.
    OddDegree,
    /// D = Q, Q of degree one in div(f) − K, f ∈ L(−K).
    Anticanonical,
}

/// A parameter t with K = C(t) (TypeScript's `GenusZeroParameter`, kept to its results).
#[derive(Clone, Debug)]
pub struct Parameter {
    /// How D was found.
    pub kind: ParameterKind,
    /// D (degree one).
    pub divisor: Divisor,
    /// t.
    pub parameter: Alg<Element>,
    /// x in C(t).
    pub x_image: CurveScalar,
    /// 1, θ, …, θⁿ⁻¹ in C(t).
    pub basis_images: Vec<CurveScalar>,
}

/// A value of C(t) in K: t ↦ the parameter.
pub fn backward(ctx: &mut Ctx, s: &CurveSetting<'_>, t: &Alg<Element>, value: &CurveScalar) -> Res<Alg<Element>> {
    let o = &s.owner;
    let polynomial = |ctx: &mut Ctx, q: &P| -> Res<Alg<Element>> {
        let mut out = o.zero();
        for c in q.coefficients().iter().rev() {
            let m = o.mul(ctx, &out, t)?;
            let k = s.scalar.from_coefficient(ctx, c.clone())?;
            let k = s.scalar_native(ctx, &k)?;
            out = o.add(ctx, &m, &k)?;
        }
        Ok(out)
    };
    let n = polynomial(ctx, value.numerator())?;
    let d = polynomial(ctx, value.denominator())?;
    demand(
        !o.is_zero(&d),
        Code::VerificationFailed,
        "genus-zero inverse denominator",
    )?;
    o.exact_divide(ctx, &n, &d)
}

fn evaluate(ctx: &mut Ctx, f: &CurveField<'_>, p: &P, at: &CurveScalar) -> Res<CurveScalar> {
    let mut out = f.zero();
    for c in p.coefficients().iter().rev() {
        let m = f.mul(ctx, &out, at)?;
        let k = f.from_coefficient(ctx, c.clone())?;
        out = f.add(ctx, &m, &k)?;
    }
    Ok(out)
}

/// A value of K in C(t) through the images of x and the basis.
pub fn forward(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    p: &Parameter,
    value: &Alg<Element>,
) -> Res<CurveScalar> {
    let f = parameter_field(s)?;
    let coefficients = s.coordinates(ctx, &curve.coordinates, value)?;
    demand(
        coefficients.len() == p.basis_images.len(),
        Code::VerificationFailed,
        "genus-zero native coordinate coverage",
    )?;
    let mut out = f.zero();
    for (a, image) in coefficients.iter().zip(&p.basis_images) {
        let n = evaluate(ctx, &f, a.numerator(), &p.x_image)?;
        let d = evaluate(ctx, &f, a.denominator(), &p.x_image)?;
        demand(
            !f.is_zero(&d),
            Code::VerificationFailed,
            "genus-zero coefficient denominator",
        )?;
        let q = f.exact_divide(ctx, &n, &d)?;
        let m = f.mul(ctx, image, &q)?;
        out = f.add(ctx, &out, &m)?;
    }
    Ok(out)
}

/// value = A(t)/B(t) with deg A, deg B ≤ the pole degree of value (TypeScript's `recover`).
fn recover(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    t: &Alg<Element>,
    value: &Alg<Element>,
) -> Res<CurveScalar> {
    let field = parameter_field(s)?;
    let o = &s.owner;
    let c = &s.c;
    let divisor = principal_divisor(ctx, s, curve, value)?;
    let mut degree = 0u64;
    for e in &divisor.divisor.entries {
        if e.coefficient < 0 {
            degree += e.coefficient.unsigned_abs() * e.place.degree;
        }
    }
    let d = degree as usize;
    let mut powers = Vec::with_capacity(d + 1);
    let mut power = o.one();
    for i in 0..=d {
        powers.push(power.clone());
        if i < d {
            power = o.mul(ctx, &power, t)?;
        }
    }
    let mut columns = Vec::with_capacity(2 * (d + 1));
    for p in &powers {
        columns.push(s.coordinates(ctx, &curve.coordinates, p)?);
    }
    for p in &powers {
        let v = o.mul(ctx, value, p)?;
        let v = o.neg(ctx, &v)?;
        columns.push(s.coordinates(ctx, &curve.coordinates, &v)?);
    }
    let r = &s.scalar.ring;
    let mut matrix: Vec<Vec<CurveConstant>> = Vec::new();
    for coordinate in 0..curve.coordinates.basis.len() {
        let list: Vec<P> = columns
            .iter()
            .map(|col| col[coordinate].denominator().clone())
            .collect();
        let common = crate::alg_lattice::denominators(ctx, &s.rules, r, &list)?.common;
        let mut polys = Vec::with_capacity(columns.len());
        for col in &columns {
            let k = exact_divide(ctx, r, &common, col[coordinate].denominator())?;
            polys.push(r.mul(ctx, col[coordinate].numerator(), &k)?);
        }
        let top = polys.iter().map(|p| p.degree()).max().unwrap_or(-1);
        for i in 0..=top.max(-1) {
            matrix.push(
                polys
                    .iter()
                    .map(|p| p.coefficient(i as usize).cloned().unwrap_or_else(|| c.zero()))
                    .collect(),
            );
        }
    }
    let width = 2 * (d + 1);
    let rows = matrix.len();
    let system = LinearSystem {
        columns: width,
        matrix,
        rhs: vec![c.zero(); rows],
    };
    let Outcome::Consistent { nullspace, .. } = solve_linear_system(ctx, c, &system)?.outcome else {
        return fail(Code::VerificationFailed, "genus-zero homogeneous recovery");
    };
    for v in nullspace {
        let den = field.ring.make(ctx, v[d + 1..].to_vec())?;
        if den.is_zero() {
            continue;
        }
        let num = field.ring.make(ctx, v[..=d].to_vec())?;
        return field.make(ctx, &num, &den);
    }
    fail(
        Code::VerificationFailed,
        "complete genus-zero recovery has no nonzero denominator",
    )
}

/// L(D) for D of degree one: t (the first nonconstant basis element when D is effective, else u/v), its pole divisor
/// of degree one checked, x and the basis recovered and checked.
pub fn parameter_at(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    divisor: Divisor,
    kind: ParameterKind,
) -> Res<Parameter> {
    demand(
        divisor.degree == 1,
        Code::VerificationFailed,
        "genus-zero degree-one divisor",
    )?;
    let space = riemann_roch(ctx, s, curve, &divisor)?;
    demand(
        space.dimension == 2,
        Code::VerificationFailed,
        "genus-zero degree-one space dimension",
    )?;
    let effective = divisor.entries.iter().all(|e| e.coefficient >= 0);
    let t = if effective {
        let mut found = None;
        for b in &space.basis {
            if !s.owner.is_zero(&derivative(ctx, s, b)?) {
                found = Some(b.clone());
                break;
            }
        }
        let Some(t) = found else {
            return fail(Code::VerificationFailed, "degree-one space missing parameter");
        };
        t
    } else {
        s.owner.exact_divide(ctx, &space.basis[0], &space.basis[1])?
    };
    let principal = principal_divisor(ctx, s, curve, &t)?;
    let poles: u64 = principal
        .divisor
        .entries
        .iter()
        .filter(|e| e.coefficient < 0)
        .map(|e| e.coefficient.unsigned_abs() * e.place.degree)
        .sum();
    demand(
        poles == 1,
        Code::VerificationFailed,
        "parameter complete degree-one pole",
    )?;
    let x = x_native(ctx, s)?;
    let x_image = recover(ctx, s, curve, &t, &x)?;
    let mut basis_images = Vec::with_capacity(curve.coordinates.basis.len());
    for b in &curve.coordinates.basis {
        basis_images.push(recover(ctx, s, curve, &t, b)?);
    }
    let p = Parameter {
        kind,
        divisor,
        parameter: t,
        x_image,
        basis_images,
    };
    verify_parameter(ctx, s, curve, &p)?;
    Ok(p)
}

/// x and the basis map back exactly, t ↦ t, and dt is transported (TypeScript's checks; the second is the outside
/// review's substitution of the parametrization into the curve).
pub fn verify_parameter(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, p: &Parameter) -> Res<()> {
    let f = parameter_field(s)?;
    let x = x_native(ctx, s)?;
    demand(
        backward(ctx, s, &p.parameter, &p.x_image)? == x,
        Code::VerificationFailed,
        "base coordinate inverse correspondence",
    )?;
    for (image, b) in p.basis_images.iter().zip(&curve.coordinates.basis) {
        demand(
            backward(ctx, s, &p.parameter, image)? == *b,
            Code::VerificationFailed,
            "complete native basis inverse correspondence",
        )?;
    }
    let variable = f.from_poly(f.ring.x(ctx)?);
    demand(
        forward(ctx, s, curve, p, &p.parameter)? == variable,
        Code::VerificationFailed,
        "parameter forward correspondence",
    )?;
    let dx = f.derivative(ctx, &p.x_image)?;
    let dt = derivative(ctx, s, &p.parameter)?;
    let back = backward(ctx, s, &p.parameter, &dx)?;
    demand(
        !f.is_zero(&dx) && s.owner.mul(ctx, &dt, &back)? == s.owner.one(),
        Code::VerificationFailed,
        "selected derivation transport",
    )
}

/// A genus-zero curve's parameter: over C, or over C′ (at most quadratic) with the curve moved there.
#[derive(Clone, Debug)]
pub enum View {
    /// K = C(t).
    Native(Parameter),
    /// K ⊗ C′ = C′(t).
    Extended {
        /// C′/C and the moved curve.
        extension: Rc<Extension>,
        /// The parameter on the moved curve.
        parameter: Parameter,
    },
}

fn known_places(geometry: &CanonicalGeometry) -> Vec<Rc<Place>> {
    geometry
        .infinity
        .places
        .iter()
        .cloned()
        .chain(geometry.finite.iter().flat_map(|d| d.places.iter().cloned()))
        .collect()
}

fn single(ctx: &mut Ctx, s: &CurveSetting<'_>, place: &Rc<Place>) -> Res<Divisor> {
    construct_divisor(
        ctx,
        s,
        &[DivisorEntry {
            place: place.clone(),
            coefficient: 1,
        }],
    )
}

/// The parameter (decision 4 with its refinement); none when the genus is not zero.
pub fn genus_zero_view(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    geometry: &CanonicalGeometry,
) -> Res<Option<View>> {
    if geometry.genus != 0 {
        return Ok(None);
    }
    let known = known_places(geometry);
    if let Some(p) = known.iter().find(|p| p.degree == 1) {
        let d = single(ctx, s, p)?;
        return Ok(Some(View::Native(parameter_at(
            ctx,
            s,
            curve,
            d,
            ParameterKind::DegreeOne,
        )?)));
    }
    if let Some(p) = known.iter().filter(|p| p.degree % 2 == 1).min_by_key(|p| p.degree) {
        let m = i64::try_from((p.degree - 1) / 2).unwrap_or(0);
        let k = scale_divisor(ctx, s, &geometry.canonical, m)?;
        let mut entries = vec![DivisorEntry {
            place: p.clone(),
            coefficient: 1,
        }];
        entries.extend(k.entries.iter().cloned());
        let d = construct_divisor(ctx, s, &entries)?;
        return Ok(Some(View::Native(parameter_at(
            ctx,
            s,
            curve,
            d,
            ParameterKind::OddDegree,
        )?)));
    }
    // L(−K): E = div(f) − K is effective of degree two.
    let minus_k = scale_divisor(ctx, s, &geometry.canonical, -1)?;
    let space = riemann_roch(ctx, s, curve, &minus_k)?;
    demand(
        space.dimension == 3,
        Code::VerificationFailed,
        "genus-zero anticanonical space dimension",
    )?;
    let f = space.basis[0].clone();
    let principal = principal_divisor(ctx, s, curve, &f)?;
    let mut entries = principal.divisor.entries.clone();
    entries.extend(minus_k.entries.iter().cloned());
    let e = construct_divisor(ctx, s, &entries)?;
    demand(
        e.degree == 2 && e.entries.iter().all(|x| x.coefficient >= 0),
        Code::VerificationFailed,
        "anticanonical divisor effective of degree two",
    )?;
    if let Some(q) = e.entries.iter().find(|x| x.place.degree == 1) {
        let d = single(ctx, s, &q.place)?;
        return Ok(Some(View::Native(parameter_at(
            ctx,
            s,
            curve,
            d,
            ParameterKind::Anticanonical,
        )?)));
    }
    let Some(q) = e.entries.iter().find(|x| x.place.degree == 2) else {
        return fail(Code::VerificationFailed, "anticanonical divisor place of degree two");
    };
    let q = q.place.clone();
    // C′ = κ(Q), presented over Q; C → C′ by the image of C's generator.
    let presentation = present(ctx, &q.residue, 3)?;
    let kappa = q.residue.field(3)?;
    let lift = Embedding::ancestor(ctx, 1, 3)?;
    let generator = s.c.generator(ctx)?;
    let low = q.residue.field(1)?;
    let lifted = lift.map(ctx, &low, &kappa, &generator)?;
    let image = presented_value(ctx, &kappa, &presentation, &lifted)?;
    let parent = Embedding::rationals(ctx, 1)?;
    let embedding = Embedding::extension(ctx, &s.c, &presentation.field.top(), parent, image)?;
    let ext = extension(ctx, s, curve, &presentation.field, embedding)?;
    let parameter = {
        let t = ext.change.setting(s.rules.scope)?;
        let active = ext.change.curve();
        let prime = if q.infinity {
            t.chart.ring.x(ctx)?
        } else {
            let target = ext.change.constants.top();
            let mut cs = Vec::with_capacity(q.prime.coefficients().len());
            for c in q.prime.coefficients() {
                cs.push(ext.embedding.map(ctx, &s.c, &target, c)?);
            }
            t.scalar.ring.make(ctx, cs)?
        };
        let primes = if q.infinity {
            vec![prime]
        } else {
            let Some(fs) = factor(ctx, t.constants_tower(), 1, &prime)? else {
                return fail(Code::VerificationFailed, "genus-zero moved prime");
            };
            fs.factors.into_iter().map(|(p, _)| p).collect()
        };
        let mut found = None;
        'search: for p in &primes {
            let d = alg_place::decompose_places(ctx, &t, orders_of(&active), p, q.infinity)?;
            for place in &d.places {
                if place.degree == 1 {
                    found = Some(place.clone());
                    break 'search;
                }
            }
        }
        let Some(place) = found else {
            return fail(
                Code::VerificationFailed,
                "genus-zero residue extension missing degree-one parameter",
            );
        };
        let d = single(ctx, &t, &place)?;
        parameter_at(ctx, &t, &active, d, ParameterKind::Anticanonical)?
    };
    Ok(Some(View::Extended {
        extension: Rc::new(ext),
        parameter,
    }))
}

// ---- Integration (TypeScript's `genus-zero-integration`). ----

/// A value of the active curve (over C′) moved into the source curve's base change to L along C′ → L.
fn move_active(
    ctx: &mut Ctx,
    active: &CurveSetting<'_>,
    active_curve: &AlgebraicCurve,
    target: &CurveSetting<'_>,
    target_ext: &Extension,
    embed: &Embedding<Rational>,
    value: &Alg<Element>,
) -> Res<Alg<Element>> {
    let coefficients = active.coordinates(ctx, &active_curve.coordinates, value)?;
    let l = target_ext.change.constants.top();
    let mut moved = Vec::with_capacity(coefficients.len());
    for v in &coefficients {
        let map = |ctx: &mut Ctx, p: &P| -> Res<P> {
            let mut cs = Vec::with_capacity(p.coefficients().len());
            for c in p.coefficients() {
                cs.push(embed.map(ctx, &active.c, &l, c)?);
            }
            target.scalar.ring.make(ctx, cs)
        };
        let n = map(ctx, v.numerator())?;
        let d = map(ctx, v.denominator())?;
        moved.push(target.scalar.make(ctx, &n, &d)?);
    }
    target.native(ctx, &target_ext.change.coordinates, &moved)
}

/// The residual's log part grouped by residue value (owner decision 11: Rothstein–Trager over C′, in place of
/// TypeScript's one root extension per factor of the denominator): R(z) = res_t(D, A − z·D′) factored over C′; for each
/// irreducible factor q, L = C′(α) with q(α) = 0 and the argument U = gcd(D, A − α·D′) over L, which vanishes exactly at
/// the poles of residue α; the term Tr(α·deg q·log U)/\[L:C\] sums α·log U over the roots of q and averages over C′/C.
/// The fields are the residues' own (TypeScript's can be larger: on y² = x, ∫2x/(x² − 2) has rational residues).
#[allow(clippy::too_many_arguments)]
fn grouped_logs(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    active: &CurveSetting<'_>,
    active_curve: &AlgebraicCurve,
    p: &Parameter,
    residual: &CurveScalar,
    initial: Option<&Extension>,
) -> Res<Vec<TraceLogInput>> {
    let field = parameter_field(active)?;
    if field.is_zero(residual) {
        return Ok(Vec::new());
    }
    let ring = &field.ring;
    let c_active = active.c;
    let (a, d) = (residual.numerator(), residual.denominator());
    let dd = ring.derivative(ctx, d)?;
    // R(z) = res_t(D, A − z·D′) over C′[z].
    let rz = crate::poly::PolyRing::new(c_active, "residue")?;
    let rt = crate::poly::PolyRing::new(rz.clone(), "parameter")?;
    let mut dz = Vec::with_capacity(d.coefficients().len());
    for c in d.coefficients() {
        dz.push(rz.constant(ctx, c.clone())?);
    }
    let dz = rt.make(ctx, dz)?;
    let top = a.coefficients().len().max(dd.coefficients().len());
    let mut az = Vec::with_capacity(top);
    for i in 0..top {
        let ai = a.coefficient(i).cloned().unwrap_or_else(|| c_active.zero());
        let di = dd.coefficient(i).cloned().unwrap_or_else(|| c_active.zero());
        let minus = c_active.neg(ctx, &di)?;
        az.push(rz.make(ctx, vec![ai, minus])?);
    }
    let az = rt.make(ctx, az)?;
    let r = crate::subresultant::resultant(ctx, &rt, &dz, &az)?;
    demand(!r.is_zero(), Code::VerificationFailed, "nonzero residue resultant")?;
    let Some(factors) = factor(ctx, active.constants_tower(), 1, &r)? else {
        return fail(Code::VerificationFailed, "nonzero residue resultant");
    };
    let mut inputs = Vec::with_capacity(factors.factors.len());
    for (q, _) in &factors.factors {
        let degree = q.degree() as u64;
        // L = C′(α), presented over Q (C′ itself for a linear factor), with C′ → L and C → L.
        let (l_tower, alpha, embed) = if degree == 1 {
            let lc = q.coefficient(1).cloned().unwrap_or_else(|| c_active.one());
            let c0 = q.coefficient(0).cloned().unwrap_or_else(|| c_active.zero());
            let root = c_active.exact_divide(ctx, &c0, &lc)?;
            (
                active.constants_tower().clone(),
                c_active.neg(ctx, &root)?,
                Embedding::identity(1),
            )
        } else {
            let mut tower = active.constants_tower().clone();
            extend(ctx, &mut tower, "residueRoot", q.clone())?;
            let presentation = present(ctx, &tower, 2)?;
            let e = tower.top();
            let generator = e.generator(ctx)?;
            let alpha = presented_value(ctx, &e, &presentation, &generator)?;
            let active_generator = c_active.generator(ctx)?;
            let lifted = e.embed(ctx, active_generator)?;
            let image = presented_value(ctx, &e, &presentation, &lifted)?;
            let parent = Embedding::rationals(ctx, 1)?;
            let embed = Embedding::extension(ctx, &c_active, &presentation.field.top(), parent, image)?;
            (presentation.field, alpha, embed)
        };
        let l = l_tower.top();
        let source_generator = s.c.generator(ctx)?;
        let through = match initial {
            None => source_generator,
            Some(ext) => ext.embedding.map(ctx, &s.c, &c_active, &source_generator)?,
        };
        let source_image = embed.map(ctx, &c_active, &l, &through)?;
        let parent = Embedding::rationals(ctx, 1)?;
        let from_source = Embedding::extension(ctx, &s.c, &l, parent, source_image)?;
        // U = gcd(D, A − α·D′) over L.
        let rl = crate::poly::PolyRing::new(l, "parameter")?;
        let lift = |ctx: &mut Ctx, poly: &P| -> Res<P> {
            let mut cs = Vec::with_capacity(poly.coefficients().len());
            for c in poly.coefficients() {
                cs.push(embed.map(ctx, &c_active, &l, c)?);
            }
            rl.make(ctx, cs)
        };
        let dl = lift(ctx, d)?;
        let al = lift(ctx, a)?;
        let ddl = lift(ctx, &dd)?;
        let scaled = rl.scale(ctx, &ddl, &alpha)?;
        let other = rl.sub(ctx, &al, &scaled)?;
        let u = crate::poly::gcd(ctx, &rl, &dl, &other)?;
        demand(u.degree() >= 1, Code::VerificationFailed, "residue with its poles")?;
        let ext_l = extension(ctx, s, curve, &l_tower, from_source)?;
        let target = ext_l.change.setting(s.rules.scope)?;
        let t_l = move_active(ctx, active, active_curve, &target, &ext_l, &embed, &p.parameter)?;
        let mut argument = target.owner.zero();
        for c in u.coefficients().iter().rev() {
            argument = target.owner.mul(ctx, &argument, &t_l)?;
            let k = ext_l.constant(ctx, s, c)?;
            argument = target.owner.add(ctx, &argument, &k)?;
        }
        let k = l.of_integer(ctx, &BigInt::from(degree))?;
        let weight = l.mul(ctx, &alpha, &k)?;
        let unit = l.one();
        drop(target);
        inputs.push(TraceLogInput {
            extension: Rc::new(ext_l),
            weight,
            unit,
            factors: vec![(argument, 1)],
        });
    }
    Ok(inputs)
}

/// TypeScript's `integrateActive`: f on the active curve (`active`, its parameter `p`), the primitive on the source.
#[allow(clippy::too_many_arguments)]
fn integrate_active(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    active: &CurveSetting<'_>,
    active_curve: &AlgebraicCurve,
    p: &Parameter,
    input: &Alg<Element>,
    initial: Option<&Extension>,
) -> Res<Primitive> {
    let field = parameter_field(active)?;
    let image = forward(ctx, active, active_curve, p, input)?;
    let dx = field.derivative(ctx, &p.x_image)?;
    let transformed = field.mul(ctx, &image, &dx)?;
    let reduced = hermite_reduce(ctx, &field, &transformed)?;
    let native_part = backward(ctx, active, &p.parameter, &reduced.rational_part)?;
    let field_part = match initial {
        None => native_part,
        Some(ext) => {
            let d = ext.degree();
            let trace = ext.with(ctx, s, curve, &mut |ctx, parts, q| {
                let conversion = convert_value(ctx, parts, q, &native_part)?;
                let value = q.algebra.make(ctx, &conversion.polynomial)?;
                q.algebra.trace(ctx, &value)
            })?;
            let dd = s.owner.of_integer(ctx, &BigInt::from(d as u64))?;
            s.owner.exact_divide(ctx, &trace, &dd)?
        }
    };
    let inputs = grouped_logs(ctx, s, curve, active, active_curve, p, &reduced.residual, initial)?;
    primitive(ctx, s, curve, &field_part, &inputs)
}

/// TypeScript's `tryProduceGenusZeroCandidateWithin`, the hybrid of owner decision 11: none off genus zero; an exact
/// input by the reduction alone (no parameter); otherwise the parameter route with grouped logs; the elementary
/// primitive checked by differentiation.
pub fn genus_zero_candidate(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    geometry: &CanonicalGeometry,
    reducer: &crate::alg_infinity::Reducer,
    input: &Alg<Element>,
) -> Res<Option<Elementary<Primitive>>> {
    if geometry.genus != 0 {
        return Ok(None);
    }
    let exact = crate::alg_infinity::exact_differential(ctx, s, curve, reducer, input)?;
    if let Some(g) = &exact.primitive {
        let p = primitive(ctx, s, curve, g, &[])?;
        return check_elementary(ctx, s, curve, input, p).map(Some);
    }
    let Some(view) = genus_zero_view(ctx, s, curve, geometry)? else {
        return Ok(None);
    };
    let primitive = match &view {
        View::Native(p) => integrate_active(ctx, s, curve, s, curve, p, input, None)?,
        View::Extended { extension, parameter } => {
            let t = extension.change.setting(s.rules.scope)?;
            let active = extension.change.curve();
            let moved = extension.with(ctx, s, curve, &mut |ctx, parts, _| {
                crate::alg_quotient::map_value(ctx, parts, input)
            })?;
            integrate_active(ctx, s, curve, &t, &active, parameter, &moved, Some(extension))?
        }
    };
    check_elementary(ctx, s, curve, input, primitive).map(Some)
}

// ---- Exactness on a rational presentation (TypeScript's `rational-curve-exact-differential`). ----

/// f·dx = dF on a rational presentation: F, or none (`no-field-primitive`); none at all off such presentations.
#[derive(Clone, Debug)]
pub struct RationalCurveExact {
    /// G9's parametrization.
    pub parametrization: Parametrization,
    /// f·x′(t) in C(t).
    pub transformed: CurveScalar,
    /// F when exact.
    pub primitive: Option<Alg<Element>>,
    /// The step's conditions.
    pub conditions: Vec<crate::alg_conditions::Condition<Element>>,
}

/// TypeScript's `trySolveRationalCurveExactDifferentialWithin`.
pub fn rational_curve_exact(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    input: &Alg<Element>,
) -> Res<Option<RationalCurveExact>> {
    let Some(p) = try_parametrization(ctx, s, &curve.coordinates)? else {
        return Ok(None);
    };
    let field = parameter_field(s)?;
    let image = rational_forward(ctx, s, &curve.coordinates, &p, input)?;
    let dx = field.derivative(ctx, &p.x_image)?;
    let transformed = field.mul(ctx, &image, &dx)?;
    let reduced = hermite_reduce(ctx, &field, &transformed)?;
    let primitive = if field.is_zero(&reduced.residual) {
        let g = rational_backward(ctx, s, &p, &reduced.rational_part)?;
        demand(
            derivative(ctx, s, &g)? == *input,
            Code::VerificationFailed,
            "rational curve independent final derivative",
        )?;
        Some(g)
    } else {
        None
    };
    let returned: Vec<Alg<Element>> = primitive.iter().cloned().collect();
    let conditions = integration_conditions(ctx, s, input, &returned)?;
    Ok(Some(RationalCurveExact {
        parametrization: p,
        transformed,
        primitive,
        conditions,
    }))
}

// ---- PORT1's root-log primitives on a curve (TypeScript's `algebraic-rational-primitive`). ----

/// A rational root-log primitive moved onto the curve (TypeScript's `AlgebraicRationalPrimitiveEmbedding`, kept to its
/// results): the primitive, the integrand it differentiates to, and the source's denominators and norms as conditions.
#[derive(Clone, Debug)]
pub struct RationalEmbedding {
    /// The primitive on the curve.
    pub primitive: Primitive,
    /// The source's derivative in K.
    pub target: Alg<Element>,
    /// The source's rational denominator and log norms, nonzero.
    pub conditions: Vec<crate::alg_conditions::Condition<Element>>,
}

fn rational_value(ctx: &mut Ctx, s: &CurveSetting<'_>, value: &crate::normalize::QFraction) -> Res<Alg<Element>> {
    let map = |ctx: &mut Ctx, p: &Poly<Rational>| -> Res<P> {
        let mut cs = Vec::with_capacity(p.coefficients().len());
        for q in p.coefficients() {
            cs.push(s.c.rational(ctx, q)?);
        }
        s.scalar.ring.make(ctx, cs)
    };
    let n = map(ctx, value.numerator())?;
    let d = map(ctx, value.denominator())?;
    let v = s.scalar.make(ctx, &n, &d)?;
    s.scalar_native(ctx, &v)
}

fn rational_at(
    ctx: &mut Ctx,
    field: &crate::algebraic::AlgebraicField<'_, crate::field::RationalField>,
    p: &Poly<Rational>,
    at: &Alg<Rational>,
) -> Res<Alg<Rational>> {
    let mut out = field.zero();
    for q in p.coefficients().iter().rev() {
        let m = field.mul(ctx, &out, at)?;
        let k = field.rational(ctx, q)?;
        out = field.add(ctx, &m, &k)?;
    }
    Ok(out)
}

/// TypeScript's `embedRationalAlgebraicPrimitiveWithin`: each modulus factored over C, one root extension per monic
/// factor, the weight w(α)·deg and the argument S(α, x) in K′.
pub fn embed_rational_primitive(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    domain: &crate::primitive::FormalDomain,
    rational_part: &crate::normalize::QFraction,
    terms: &[crate::primitive::RootLogTerm],
) -> Res<RationalEmbedding> {
    let ra = crate::verify::residue_ring(domain)?;
    let mut source = domain.fractions.derivative(ctx, rational_part)?;
    for t in terms {
        let c = crate::verify::certify_term(ctx, domain, &ra, &t.modulus, &t.weight, &t.argument)?;
        source = domain.fractions.add(ctx, &source, &c.trace)?;
    }
    let target = rational_value(ctx, s, &source)?;
    let field_part = rational_value(ctx, s, rational_part)?;
    let mut inputs = Vec::new();
    for t in terms {
        let mut cs = Vec::with_capacity(t.modulus.coefficients().len());
        for q in t.modulus.coefficients() {
            cs.push(s.c.rational(ctx, q)?);
        }
        let modulus = s.scalar.ring.make(ctx, cs)?;
        let Some(factors) = factor(ctx, s.constants_tower(), 1, &modulus)? else {
            return fail(Code::VerificationFailed, "nonzero rational residue modulus");
        };
        for (f, multiplicity) in &factors.factors {
            demand(
                *multiplicity == 1,
                Code::VerificationFailed,
                "rational residue distinct root coverage",
            )?;
            let (ext, alpha) = root_extension(ctx, s, curve, f, "rationalRoot")?;
            let l = ext.change.constants.top();
            let w = rational_at(ctx, &l, &t.weight, &alpha)?;
            let d = l.of_integer(ctx, &BigInt::from(ext.degree() as u64))?;
            let weight = l.mul(ctx, &w, &d)?;
            let argument = {
                let target_setting = ext.change.setting(s.rules.scope)?;
                let mut cs = Vec::with_capacity(t.argument.coefficients().len());
                for k in t.argument.coefficients() {
                    cs.push(rational_at(ctx, &l, k, &alpha)?);
                }
                let poly = target_setting.scalar.ring.make(ctx, cs)?;
                let v = target_setting.scalar.from_poly(poly);
                target_setting.scalar_native(ctx, &v)?
            };
            let unit = l.one();
            inputs.push(TraceLogInput {
                extension: Rc::new(ext),
                weight,
                unit,
                factors: vec![(argument, 1)],
            });
        }
    }
    let primitive = primitive(ctx, s, curve, &field_part, &inputs)?;
    let d = crate::alg_primitive::primitive_derivative(ctx, s, curve, &primitive)?;
    demand(
        d == target,
        Code::VerificationFailed,
        "rational primitive checked field/target embedding",
    )?;
    let one = domain.x.one();
    let mut sources = Vec::with_capacity(terms.len() + 1);
    let den = domain.fractions.make(ctx, rational_part.denominator(), &one)?;
    sources.push(crate::alg_conditions::ConditionSource {
        level: s.owner.h,
        value: rational_value(ctx, s, &den)?,
        path: alloc::string::String::from("embedding.rational.denominator"),
        nonzero: true,
    });
    for (i, t) in terms.iter().enumerate() {
        let norm = domain.fractions.make(ctx, &t.norm, &one)?;
        sources.push(crate::alg_conditions::ConditionSource {
            level: s.owner.h,
            value: rational_value(ctx, s, &norm)?,
            path: alloc::format!("embedding.rational.log.{i}.norm"),
            nonzero: true,
        });
    }
    let conditions = crate::alg_conditions::conditions(ctx, s.owner.tower, s.owner.h, &sources)?;
    Ok(RationalEmbedding {
        primitive,
        target,
        conditions,
    })
}

#[cfg(test)]
mod tests;
