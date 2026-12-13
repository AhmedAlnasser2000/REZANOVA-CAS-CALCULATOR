// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L16 (PORT4 G9): models of a curve over its exact constants (ports of `core/quadratic-curve-presentation.ts`,
//! `core/elliptic-curve-model.ts`, `core/hyperelliptic-curve-model.ts`, `core/ramified-hyperelliptic-model.ts` and
//! `core/rational-curve-parametrization.ts`).
//!
//! For n = 2 and θ² + bθ + c = 0 the completed square y = θ + b/2 gives y² = b²/4 − c: a split model when that is a
//! monic square-free polynomial of even degree, a ramified one (with G5's Cantor domain) when its degree is odd. The
//! Weierstrass model scales h = b² − 4c, a square-free cubic with leading coefficient δ: X = δx, Y = δ(2θ + b),
//! Y² = X³ + h₂X² + δh₁X + δ²h₀. A rational parametrization exists here only in TypeScript's two shapes: n = 1 (the
//! parameter is x), or every coefficient of θ's relation linear in x once cleared (x = −B(t)/A(t), t = θ). Each model is
//! found once and checked by its own transport identities; a shape that does not apply is `None`, never a failure.

use alloc::vec::Vec;

use crate::alg_curve::{Constants, CurveConstant, CurveCoordinates, CurveField, CurveScalar, CurveSetting};
use crate::alg_derivative::{Derivative, differentiate, verify_derivative};
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{IntegralDomain, Ring};
use crate::hyper_domain::CantorDomain;
use crate::poly::{Bezout, Poly, PolyRing, exact_divide, extended_gcd};
use crate::quotient::verify_bezout;
use crate::tower::Element;
use rezanova_bigint::BigInt;

fn x_scalar(ctx: &mut Ctx, s: &CurveSetting<'_>) -> Res<CurveScalar> {
    let x = s.scalar.ring.x(ctx)?;
    Ok(s.scalar.from_poly(x))
}

fn relation_parts(s: &CurveSetting<'_>, curve: &CurveCoordinates) -> Option<(CurveScalar, CurveScalar)> {
    if curve.basis.len() != 2 || curve.relation.len() != 3 {
        return None;
    }
    let f = &s.scalar;
    let b = curve.relation[1].clone();
    let c = curve.relation[0].clone();
    let _ = f;
    Some((b, c))
}

// ---- The completed square (TypeScript's `quadratic-curve-presentation`). ----

/// θ² + bθ + c with y² = b²/4 − c (TypeScript's `quadraticCurveEquationWithin`'s result).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuadraticEquation {
    /// b.
    pub b: CurveScalar,
    /// c.
    pub c: CurveScalar,
    /// b²/4 − c.
    pub square: CurveScalar,
}

/// The completed square, `None` unless n = 2 (TypeScript's `quadraticCurveEquationWithin`).
pub fn quadratic_equation(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &CurveCoordinates,
) -> Res<Option<QuadraticEquation>> {
    let Some((b, c)) = relation_parts(s, curve) else {
        return Ok(None);
    };
    let f = &s.scalar;
    demand(
        curve.relation[2] == f.one(),
        Code::VerificationFailed,
        "quadratic monic native relation",
    )?;
    let b2 = f.mul(ctx, &b, &b)?;
    let four = f.of_integer(ctx, &BigInt::from(4u64))?;
    let quarter = f.exact_divide(ctx, &b2, &four)?;
    let square = f.sub(ctx, &quarter, &c)?;
    ctx.allocate(3)?;
    Ok(Some(QuadraticEquation { b, c, square }))
}

/// x, y = θ + b/2 and θ = y − b/2 in K (TypeScript's `quadraticCurveNativeBasis`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuadraticBasis {
    /// x.
    pub x: Alg<Element>,
    /// y.
    pub y: Alg<Element>,
    /// θ, recovered from y.
    pub inverse_generator: Alg<Element>,
}

/// TypeScript's `quadraticCurveNativeBasis`.
pub fn quadratic_basis(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &CurveCoordinates,
    b: &CurveScalar,
) -> Res<QuadraticBasis> {
    demand(curve.basis.len() == 2, Code::InvalidInput, "quadratic complete basis")?;
    let f = &s.scalar;
    let xs = x_scalar(ctx, s)?;
    let x = s.scalar_native(ctx, &xs)?;
    let two = f.of_integer(ctx, &BigInt::from(2u64))?;
    let half = f.exact_divide(ctx, b, &two)?;
    let half_b = s.scalar_native(ctx, &half)?;
    let y = s.owner.add(ctx, &curve.basis[1], &half_b)?;
    let inverse_generator = s.owner.sub(ctx, &y, &half_b)?;
    ctx.allocate(3)?;
    Ok(QuadraticBasis {
        x,
        y,
        inverse_generator,
    })
}

/// A completed-square model (TypeScript's `QuadraticCurvePresentation`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuadraticModel {
    /// b.
    pub b: CurveScalar,
    /// c.
    pub c: CurveScalar,
    /// The polynomial y² equals.
    pub polynomial: Poly<CurveConstant>,
    /// Its Bézout with its derivative (GCD one).
    pub square_free: Bezout<CurveConstant>,
    /// x, y and θ.
    pub basis: QuadraticBasis,
}

/// TypeScript's `verifyQuadraticCurvePresentationWithin`; the polynomial's degree.
pub fn verify_quadratic(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &CurveCoordinates,
    model: &QuadraticModel,
) -> Res<isize> {
    let equation = quadratic_equation(ctx, s, curve)?;
    let r = &s.scalar.ring;
    let Some(equation) = equation.filter(|e| e.b == model.b && e.c == model.c) else {
        return crate::execution::fail(
            Code::VerificationFailed,
            "original quadratic relation/full native basis",
        );
    };
    demand(
        equation.square.denominator().degree() == 0
            && *equation.square.numerator() == model.polynomial
            && model.polynomial.degree() > 0,
        Code::VerificationFailed,
        "polynomial completed-square equation",
    )?;
    let derivative = r.derivative(ctx, &model.polynomial)?;
    verify_bezout(ctx, r, &model.polynomial, &derivative, &model.square_free)?;
    demand(
        model.square_free.gcd == r.one(),
        Code::VerificationFailed,
        "smooth square-free quadratic model",
    )?;
    let basis = quadratic_basis(ctx, s, curve, &model.b)?;
    let y2 = s.owner.mul(ctx, &model.basis.y, &model.basis.y)?;
    let square = s.scalar_native(ctx, &equation.square)?;
    demand(
        model.basis == basis
            && model.basis.inverse_generator == curve.basis[1]
            && curve.basis[0] == s.owner.one()
            && y2 == square,
        Code::VerificationFailed,
        "quadratic forward/inverse native correspondence",
    )?;
    Ok(model.polynomial.degree())
}

/// A polynomial over C as an element of K (TypeScript's `quadraticNativePolynomial`).
pub fn native_polynomial(ctx: &mut Ctx, s: &CurveSetting<'_>, p: &Poly<CurveConstant>) -> Res<Alg<Element>> {
    let v = s.scalar.from_poly(p.clone());
    s.scalar_native(ctx, &v)
}

fn square_free_model(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &CurveCoordinates,
    equation: QuadraticEquation,
) -> Res<Option<QuadraticModel>> {
    let r = &s.scalar.ring;
    let polynomial = equation.square.numerator().clone();
    let derivative = r.derivative(ctx, &polynomial)?;
    let square_free = extended_gcd(ctx, r, &polynomial, &derivative)?;
    if square_free.gcd != r.one() {
        return Ok(None);
    }
    let basis = quadratic_basis(ctx, s, curve, &equation.b)?;
    Ok(Some(QuadraticModel {
        b: equation.b,
        c: equation.c,
        polynomial,
        square_free,
        basis,
    }))
}

// ---- Split and ramified hyperelliptic models. ----

/// A split even-degree model y² = h, h monic (TypeScript's `SplitHyperellipticModel`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitModel {
    /// The completed square.
    pub model: QuadraticModel,
    /// deg h / 2.
    pub half_degree: usize,
}

/// TypeScript's `trySplitHyperellipticModelWithin`.
pub fn try_split(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &CurveCoordinates) -> Res<Option<SplitModel>> {
    let Some(equation) = quadratic_equation(ctx, s, curve)? else {
        return Ok(None);
    };
    let degree = equation.square.numerator().degree();
    let leading_one = equation.square.numerator().leading() == Some(&s.c.one());
    if equation.square.denominator().degree() != 0 || degree < 2 || degree % 2 != 0 || !leading_one {
        return Ok(None);
    }
    let Some(model) = square_free_model(ctx, s, curve, equation)? else {
        return Ok(None);
    };
    let split = SplitModel {
        model,
        half_degree: (degree / 2) as usize,
    };
    verify_split(ctx, s, curve, &split)?;
    Ok(Some(split))
}

/// TypeScript's split model check.
pub fn verify_split(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &CurveCoordinates, split: &SplitModel) -> Res<()> {
    let degree = verify_quadratic(ctx, s, curve, &split.model)?;
    demand(
        degree >= 2
            && degree % 2 == 0
            && split.model.polynomial.leading() == Some(&s.c.one())
            && split.half_degree as isize == degree / 2,
        Code::VerificationFailed,
        "monic split even-degree hyperelliptic equation",
    )
}

/// A ramified odd-degree model with its Cantor domain (TypeScript's `RamifiedHyperellipticModel`).
#[derive(Clone, Debug)]
pub struct RamifiedModel<'a> {
    /// The completed square.
    pub model: QuadraticModel,
    /// G5's Cantor domain of y² = h over C.
    pub domain: CantorDomain<'a>,
}

/// TypeScript's `tryRamifiedHyperellipticModelWithin`.
pub fn try_ramified<'a>(
    ctx: &mut Ctx,
    s: &CurveSetting<'a>,
    curve: &CurveCoordinates,
) -> Res<Option<RamifiedModel<'a>>> {
    let Some(equation) = quadratic_equation(ctx, s, curve)? else {
        return Ok(None);
    };
    let degree = equation.square.numerator().degree();
    if equation.square.denominator().degree() != 0 || degree < 1 || degree % 2 != 1 {
        return Ok(None);
    }
    let Some(model) = square_free_model(ctx, s, curve, equation)? else {
        return Ok(None);
    };
    let domain = CantorDomain::reconstruct(
        ctx,
        s.scalar.ring.clone(),
        model.polynomial.clone(),
        model.square_free.clone(),
    )?;
    let ramified = RamifiedModel { model, domain };
    verify_ramified(ctx, s, curve, &ramified)?;
    Ok(Some(ramified))
}

/// TypeScript's ramified model check.
pub fn verify_ramified(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &CurveCoordinates,
    m: &RamifiedModel<'_>,
) -> Res<()> {
    let degree = verify_quadratic(ctx, s, curve, &m.model)?;
    m.domain.verify(ctx)?;
    demand(
        degree % 2 == 1 && *m.domain.polynomial() == m.model.polynomial,
        Code::VerificationFailed,
        "complete native ramified-model binding",
    )
}

// ---- Weierstrass (TypeScript's `elliptic-curve-model`). ----

/// Y² = X³ + h₂X² + δh₁X + δ²h₀ with X = δx, Y = δ(2θ + b) (TypeScript's `EllipticCurveModel`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EllipticModel {
    /// b.
    pub b: CurveScalar,
    /// c.
    pub c: CurveScalar,
    /// h = b² − 4c.
    pub square: CurveScalar,
    /// h's Bézout with h′ (GCD one).
    pub square_free: Bezout<CurveConstant>,
    /// δ, h's leading coefficient.
    pub leading: CurveConstant,
    /// The Weierstrass cubic in X.
    pub polynomial: Poly<CurveConstant>,
    /// X.
    pub x: Alg<Element>,
    /// Y.
    pub y: Alg<Element>,
    /// θ, recovered from Y.
    pub inverse_generator: Alg<Element>,
}

/// A constant of C as an element of K (TypeScript's `ellipticNativeConstantInCurveWithin`).
pub fn native_constant(ctx: &mut Ctx, s: &CurveSetting<'_>, value: &CurveConstant) -> Res<Alg<Element>> {
    s.c.check(value)?;
    let v = s.scalar.from_coefficient(ctx, value.clone())?;
    s.scalar_native(ctx, &v)
}

/// p(x) over C (TypeScript's `evaluateEllipticPolynomial`).
pub fn evaluate(ctx: &mut Ctx, k: &Constants<'_>, p: &Poly<CurveConstant>, x: &CurveConstant) -> Res<CurveConstant> {
    k.check(x)?;
    let mut value = k.zero();
    for c in p.coefficients().iter().rev() {
        let t = k.mul(ctx, &value, x)?;
        value = k.add(ctx, &t, c)?;
    }
    Ok(value)
}

fn weierstrass(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    h: &[CurveConstant],
    d: &CurveConstant,
) -> Res<Poly<CurveConstant>> {
    let k = &s.c;
    let zero = k.zero();
    let at = |i: usize| h.get(i).cloned().unwrap_or_else(|| zero.clone());
    let d2 = k.mul(ctx, d, d)?;
    let c0 = k.mul(ctx, &d2, &at(0))?;
    let c1 = k.mul(ctx, d, &at(1))?;
    PolyRing::new(*k, "X")?.make(ctx, alloc::vec![c0, c1, at(2), k.one()])
}

/// TypeScript's `tryEllipticCurveModelWithin`.
pub fn try_elliptic(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &CurveCoordinates) -> Res<Option<EllipticModel>> {
    let Some((b, c)) = relation_parts(s, curve) else {
        return Ok(None);
    };
    let f = &s.scalar;
    let r = &f.ring;
    let b2 = f.mul(ctx, &b, &b)?;
    let four = f.of_integer(ctx, &BigInt::from(4u64))?;
    let c4 = f.mul(ctx, &four, &c)?;
    let square = f.sub(ctx, &b2, &c4)?;
    if square.denominator().degree() != 0 || square.numerator().degree() != 3 {
        return Ok(None);
    }
    let derivative = r.derivative(ctx, square.numerator())?;
    let square_free = extended_gcd(ctx, r, square.numerator(), &derivative)?;
    if square_free.gcd != r.one() {
        return Ok(None);
    }
    let leading = r.leading(square.numerator())?;
    let polynomial = weierstrass(ctx, s, square.numerator().coefficients(), &leading)?;
    let (x, y, inverse_generator) = transport(ctx, s, curve, &b, &leading)?;
    let model = EllipticModel {
        b,
        c,
        square,
        square_free,
        leading,
        polynomial,
        x,
        y,
        inverse_generator,
    };
    verify_elliptic(ctx, s, curve, &model)?;
    Ok(Some(model))
}

/// X, Y and θ recovered (TypeScript's transport).
type Transport = (Alg<Element>, Alg<Element>, Alg<Element>);

fn transport(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &CurveCoordinates,
    b: &CurveScalar,
    d: &CurveConstant,
) -> Res<Transport> {
    let o = &s.owner;
    let scale = native_constant(ctx, s, d)?;
    let xs = x_scalar(ctx, s)?;
    let original_x = s.scalar_native(ctx, &xs)?;
    let x = o.mul(ctx, &scale, &original_x)?;
    let two = o.of_integer(ctx, &BigInt::from(2u64))?;
    let nb = s.scalar_native(ctx, b)?;
    let twice = o.mul(ctx, &two, &curve.basis[1])?;
    let inner = o.add(ctx, &twice, &nb)?;
    let y = o.mul(ctx, &scale, &inner)?;
    let unscaled = o.exact_divide(ctx, &y, &scale)?;
    let minus = o.sub(ctx, &unscaled, &nb)?;
    let inverse = o.exact_divide(ctx, &minus, &two)?;
    Ok((x, y, inverse))
}

/// TypeScript's `verifyModel` for Weierstrass models.
pub fn verify_elliptic(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &CurveCoordinates, m: &EllipticModel) -> Res<()> {
    let f = &s.scalar;
    let r = &f.ring;
    demand(
        curve.basis.len() == 2 && curve.relation.len() == 3,
        Code::VerificationFailed,
        "quadratic elliptic basis/constant owner",
    )?;
    demand(
        m.b == curve.relation[1] && m.c == curve.relation[0] && curve.relation[2] == f.one(),
        Code::VerificationFailed,
        "original elliptic relation",
    )?;
    let b2 = f.mul(ctx, &m.b, &m.b)?;
    let four = f.of_integer(ctx, &BigInt::from(4u64))?;
    let c4 = f.mul(ctx, &four, &m.c)?;
    let square = f.sub(ctx, &b2, &c4)?;
    demand(
        m.square == square && square.denominator().degree() == 0 && square.numerator().degree() == 3,
        Code::VerificationFailed,
        "polynomial cubic discriminant",
    )?;
    let derivative = r.derivative(ctx, square.numerator())?;
    verify_bezout(ctx, r, square.numerator(), &derivative, &m.square_free)?;
    demand(
        m.square_free.gcd == r.one() && m.leading == r.leading(square.numerator())? && !s.c.is_zero(&m.leading),
        Code::VerificationFailed,
        "smooth elliptic leading coefficient",
    )?;
    let expected = weierstrass(ctx, s, square.numerator().coefficients(), &m.leading)?;
    demand(
        expected == m.polynomial,
        Code::VerificationFailed,
        "complete Weierstrass coefficients",
    )?;
    let (x, y, inverse) = transport(ctx, s, curve, &m.b, &m.leading)?;
    demand(x == m.x && y == m.y, Code::VerificationFailed, "native Weierstrass map")?;
    let o = &s.owner;
    let mut value = o.zero();
    for c in expected.coefficients().iter().rev() {
        let t = o.mul(ctx, &value, &x)?;
        let k = native_constant(ctx, s, c)?;
        value = o.add(ctx, &t, &k)?;
    }
    let y2 = o.mul(ctx, &y, &y)?;
    demand(
        y2 == value && inverse == m.inverse_generator && inverse == curve.basis[1] && curve.basis[0] == o.one(),
        Code::VerificationFailed,
        "Weierstrass inverse/full basis correspondence",
    )
}

// ---- Rational parametrizations (TypeScript's `rational-curve-parametrization`). ----

/// TypeScript's two parametrization shapes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParametrizationKind {
    /// n = 1: the parameter is x.
    DegreeOne,
    /// Every cleared coefficient of θ's relation linear in x: the parameter is θ.
    LinearX,
}

/// K = C(t) (TypeScript's `RationalCurveParametrization`).
#[derive(Clone, Debug, PartialEq)]
pub struct Parametrization {
    /// The shape.
    pub kind: ParametrizationKind,
    /// The product of the relation coefficients' denominators.
    pub denominator: Poly<CurveConstant>,
    /// That product over each coefficient's denominator.
    pub quotients: Vec<Poly<CurveConstant>>,
    /// Each coefficient's numerator times its quotient (degree ≤ 1 in x).
    pub cleared: Vec<Poly<CurveConstant>>,
    /// A(t): the cleared coefficients of x.
    pub a: Poly<CurveConstant>,
    /// B(t): the cleared constant coefficients.
    pub b: Poly<CurveConstant>,
    /// x = −B(t)/A(t) in C(t).
    pub x_image: CurveScalar,
    /// t in K.
    pub parameter: Alg<Element>,
    /// t's derivative with its evidence.
    pub parameter_derivative: Derivative<Element>,
    /// The basis's images 1, t, …, tⁿ⁻¹.
    pub basis_images: Vec<CurveScalar>,
}

fn parameter_field<'a>(s: &CurveSetting<'a>) -> Res<CurveField<'a>> {
    crate::alg_curve::curve_field(&s.c, "parameter")
}

/// TypeScript's `tryRationalCurveParametrizationWithin`: `None` only when the presentation has neither shape.
pub fn try_parametrization(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &CurveCoordinates,
) -> Res<Option<Parametrization>> {
    let field = parameter_field(s)?;
    let r = &field.ring;
    let source = &s.scalar.ring;
    let n = curve.basis.len();
    let k = &s.c;
    let (kind, denominator, quotients, cleared, a, b, parameter) = if n == 1 {
        let minus = k.neg(ctx, &k.one())?;
        let xs = x_scalar(ctx, s)?;
        (
            ParametrizationKind::DegreeOne,
            source.one(),
            Vec::new(),
            Vec::new(),
            r.one(),
            r.make(ctx, alloc::vec![k.zero(), minus])?,
            s.scalar_native(ctx, &xs)?,
        )
    } else {
        let mut denominator = source.one();
        for c in &curve.relation {
            denominator = source.mul(ctx, &denominator, c.denominator())?;
        }
        ctx.allocate(curve.relation.len() as u64 * 4)?;
        let mut quotients = Vec::with_capacity(curve.relation.len());
        let mut cleared = Vec::with_capacity(curve.relation.len());
        for c in &curve.relation {
            let q = exact_divide(ctx, source, &denominator, c.denominator())?;
            cleared.push(source.mul(ctx, c.numerator(), &q)?);
            quotients.push(q);
        }
        if cleared.iter().any(|p| p.degree() > 1) {
            return Ok(None);
        }
        let zero = k.zero();
        let at = |p: &Poly<CurveConstant>, i: usize| p.coefficient(i).cloned().unwrap_or_else(|| zero.clone());
        let a = r.make(ctx, cleared.iter().map(|p| at(p, 1)).collect())?;
        let b = r.make(ctx, cleared.iter().map(|p| at(p, 0)).collect())?;
        if a.is_zero() {
            return Ok(None);
        }
        (
            ParametrizationKind::LinearX,
            denominator,
            quotients,
            cleared,
            a,
            b,
            curve.basis[1].clone(),
        )
    };
    let minus_b = r.neg(ctx, &b)?;
    let x_image = field.make(ctx, &minus_b, &a)?;
    let parameter_derivative = differentiate(ctx, s.owner.tower, s.owner.h, &parameter)?;
    let t = field.from_poly(r.x(ctx)?);
    let mut basis_images = Vec::with_capacity(n);
    let mut power = field.one();
    for _ in 0..n {
        basis_images.push(power.clone());
        power = field.mul(ctx, &power, &t)?;
    }
    let p = Parametrization {
        kind,
        denominator,
        quotients,
        cleared,
        a,
        b,
        x_image,
        parameter,
        parameter_derivative,
        basis_images,
    };
    verify_parametrization(ctx, s, curve, &p)?;
    Ok(Some(p))
}

fn evaluate_at(ctx: &mut Ctx, f: &CurveField<'_>, p: &Poly<CurveConstant>, value: &CurveScalar) -> Res<CurveScalar> {
    let mut out = f.zero();
    for c in p.coefficients().iter().rev() {
        let t = f.mul(ctx, &out, value)?;
        let k = f.from_coefficient(ctx, c.clone())?;
        out = f.add(ctx, &t, &k)?;
    }
    Ok(out)
}

/// K → C(t) (TypeScript's `rationalCurveForwardWithin`).
pub fn forward(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &CurveCoordinates,
    p: &Parametrization,
    value: &Alg<Element>,
) -> Res<CurveScalar> {
    let f = parameter_field(s)?;
    let coefficients = s.coordinates(ctx, curve, value)?;
    let t = f.from_poly(f.ring.x(ctx)?);
    let mut result = f.zero();
    for a in coefficients.iter().rev() {
        let n = evaluate_at(ctx, &f, a.numerator(), &p.x_image)?;
        let d = evaluate_at(ctx, &f, a.denominator(), &p.x_image)?;
        let converted = f.exact_divide(ctx, &n, &d)?;
        let scaled = f.mul(ctx, &result, &t)?;
        result = f.add(ctx, &scaled, &converted)?;
    }
    Ok(result)
}

/// C(t) → K (TypeScript's `rationalCurveBackwardWithin`).
pub fn backward(ctx: &mut Ctx, s: &CurveSetting<'_>, p: &Parametrization, value: &CurveScalar) -> Res<Alg<Element>> {
    let o = &s.owner;
    let polynomial = |ctx: &mut Ctx, q: &Poly<CurveConstant>| -> Res<Alg<Element>> {
        let mut out = o.zero();
        for c in q.coefficients().iter().rev() {
            let t = o.mul(ctx, &out, &p.parameter)?;
            let k = native_constant(ctx, s, c)?;
            out = o.add(ctx, &t, &k)?;
        }
        Ok(out)
    };
    let n = polynomial(ctx, value.numerator())?;
    let d = polynomial(ctx, value.denominator())?;
    demand(
        !o.is_zero(&d),
        Code::VerificationFailed,
        "parametrization inverse denominator unit",
    )?;
    o.exact_divide(ctx, &n, &d)
}

/// TypeScript's `verifyRationalCurveParametrizationWithin` (its `check`).
pub fn verify_parametrization(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &CurveCoordinates,
    p: &Parametrization,
) -> Res<()> {
    let f = parameter_field(s)?;
    let r = &f.ring;
    let source = &s.scalar.ring;
    let n = curve.basis.len();
    let k = &s.c;
    let t = f.from_poly(r.x(ctx)?);
    let xs = x_scalar(ctx, s)?;
    let native_x = s.scalar_native(ctx, &xs)?;
    match p.kind {
        ParametrizationKind::DegreeOne => {
            let minus = k.neg(ctx, &k.one())?;
            let expected_b = r.make(ctx, alloc::vec![k.zero(), minus])?;
            demand(
                n == 1
                    && p.quotients.is_empty()
                    && p.cleared.is_empty()
                    && p.denominator == source.one()
                    && p.a == r.one()
                    && p.b == expected_b,
                Code::VerificationFailed,
                "degree-one rational curve presentation",
            )?;
            demand(
                p.parameter == native_x && p.x_image == t,
                Code::VerificationFailed,
                "degree-one parameter mapping",
            )?;
        }
        ParametrizationKind::LinearX => {
            demand(
                n > 1
                    && p.quotients.len() == curve.relation.len()
                    && p.cleared.len() == p.quotients.len()
                    && !p.denominator.is_zero(),
                Code::VerificationFailed,
                "linear-x coefficient coverage",
            )?;
            let zero = k.zero();
            let at = |q: &Poly<CurveConstant>, i: usize| q.coefficient(i).cloned().unwrap_or_else(|| zero.clone());
            for ((value, q), cleared) in curve.relation.iter().zip(&p.quotients).zip(&p.cleared) {
                let lhs = source.mul(ctx, value.denominator(), q)?;
                let rhs = source.mul(ctx, value.numerator(), q)?;
                demand(
                    lhs == p.denominator && rhs == *cleared && cleared.degree() <= 1,
                    Code::VerificationFailed,
                    "linear-x checked clearing/reconstruction",
                )?;
            }
            let a = r.make(ctx, p.cleared.iter().map(|q| at(q, 1)).collect())?;
            let b = r.make(ctx, p.cleared.iter().map(|q| at(q, 0)).collect())?;
            let minus_b = r.neg(ctx, &p.b)?;
            let image = f.make(ctx, &minus_b, &p.a)?;
            demand(
                p.a == a && p.b == b && !p.a.is_zero() && p.x_image == image,
                Code::VerificationFailed,
                "linear-x rational parameter",
            )?;
            demand(
                p.parameter == curve.basis[1],
                Code::VerificationFailed,
                "native parameter preserves supplied presentation",
            )?;
            let mut relation = f.zero();
            for value in curve.relation.iter().rev() {
                let num = evaluate_at(ctx, &f, value.numerator(), &p.x_image)?;
                let den = evaluate_at(ctx, &f, value.denominator(), &p.x_image)?;
                let v = f.exact_divide(ctx, &num, &den)?;
                let scaled = f.mul(ctx, &relation, &t)?;
                relation = f.add(ctx, &scaled, &v)?;
            }
            demand(
                f.is_zero(&relation),
                Code::VerificationFailed,
                "parametrization defining relation",
            )?;
        }
    }
    let x_derivative = f.derivative(ctx, &p.x_image)?;
    demand(
        !f.is_zero(&x_derivative),
        Code::VerificationFailed,
        "nonconstant rational base coordinate",
    )?;
    verify_derivative(ctx, s.owner.tower, s.owner.h, &p.parameter, &p.parameter_derivative)?;
    let back_x = backward(ctx, s, p, &p.x_image)?;
    let forward_t = forward(ctx, s, curve, p, &p.parameter)?;
    let back_dx = backward(ctx, s, p, &x_derivative)?;
    let product = s.owner.mul(ctx, &p.parameter_derivative.value, &back_dx)?;
    demand(
        back_x == native_x && forward_t == t && product == s.owner.one(),
        Code::VerificationFailed,
        "parametrization inverse and selected derivation",
    )?;
    demand(
        p.basis_images.len() == n,
        Code::VerificationFailed,
        "parametrization complete native basis coverage",
    )?;
    let mut power = f.one();
    for (image, b) in p.basis_images.iter().zip(&curve.basis) {
        let fwd = forward(ctx, s, curve, p, b)?;
        let back = backward(ctx, s, p, image)?;
        demand(
            *image == power && *image == fwd && back == *b,
            Code::VerificationFailed,
            "parametrization complete forward/inverse basis",
        )?;
        power = f.mul(ctx, &power, &t)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
