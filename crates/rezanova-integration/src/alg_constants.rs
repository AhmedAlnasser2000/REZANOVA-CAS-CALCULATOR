// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L14 (PORT4 G8): the exact constant field of a function field over Q(x) (port of `core/algebraic-constant-field.ts`).
//!
//! For a field K of height h of a tower over Q(x), TypeScript certifies the constant fields of every height from Q(x)
//! itself up to h, each with its parent's. A level of degree one is isomorphic to its parent, whose evidence moves
//! over (TypeScript's `transportLinearConstants`). Every other level is certified from scratch: the primitive
//! presentation (G4), both integral models and their Round 2 closures, the constant space L(0) = K° (Hess 2002;
//! Trager 1984, ch. 3), the constants' derivatives (zero), a primitive element c = Σ sⁱ⁻¹·bᵢ for the first seed s = 1,
//! 2, … whose powers 1, c, …, c^(k−1) are independent over Q(x) (the rank solve), the inverse of their pivot rows, c's
//! minimal polynomial from c^k's coordinates (TypeScript's descent of that system to Q, then its solve), the number
//! field Q\[γ\]/(μ), the parent's constants in it, and the conditions of the construction.
//!
//! Rust-only: a seed is first screened at a rational point x₀ (owner decision, 2026-12-11, after Gemini's review).
//! Evaluation at x₀ is a ring map from the functions whose θ-coordinates are regular there into Q\[T\]/(m(x₀, T)), and
//! it is injective on the field K° (a ring map out of a field); K° and Q(x) are linearly disjoint over Q, so the powers
//! of c are independent over Q(x) exactly when their images are over Q. A failed seed costs only rational arithmetic;
//! TypeScript does not record failed seeds, so the record is unchanged. Rouillier's bound (1998, Lemma 2.1) limits the
//! seeds: some s ≤ (k − 1)·k(k − 1)/2 + 1 is primitive, so passing it is an internal error.

use alloc::boxed::Box;
use alloc::format;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_basis::{IntegralBasis, Scope, integral_basis, verify_integral_basis};
use crate::alg_conditions::{Condition, ConditionSource, conditions, construction_sources, verify_conditions};
use crate::alg_derivative::{Derivative, differentiate, verify_derivative};
use crate::alg_matrix::Matrix;
use crate::alg_model::{IntegralModel, integral_model, qx_parts, qx_ring, verify_integral_model};
use crate::alg_order::{check_inverse, checked_inverse};
use crate::alg_space::{ConstantSpace, constant_space, verify_constant_space};
use crate::algebraic::{Alg, AlgebraicField, AlgebraicTower, RationalFunctions};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::linear::{LinearSolution, LinearSystem, Outcome, solve_linear_system, verify_linear_solution};
use crate::nf_present::{Presentation, generator_coordinates, present, presentation_embedding};
use crate::poly::{Poly, divide, exact_divide};
use crate::rational::Rational;
use crate::tower::Element;

/// One row of the descent (TypeScript's `CoefficientRowEvidence`): the row's values (numerator, monic denominator; the
/// right-hand side last), the product of their denominators, the quotients, the cleared values and their support
/// (exponents, highest first).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DescentRow {
    /// The values.
    pub values: Vec<(Poly<Rational>, Poly<Rational>)>,
    /// The product of the denominators.
    pub denominator: Poly<Rational>,
    /// denominator / each value's denominator.
    pub quotients: Vec<Poly<Rational>>,
    /// Each numerator times its quotient.
    pub cleared: Vec<Poly<Rational>>,
    /// The union of the cleared values' exponents, highest first.
    pub support: Vec<usize>,
}

/// A linear system over Q(x) whose constant solutions are wanted, descended to Q (TypeScript's
/// `RationalCoefficientSystem` over Q(x)).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Descent {
    /// One record per row.
    pub rows: Vec<DescentRow>,
    /// The system over Q: per row, one equation per exponent of its support.
    pub system: LinearSystem<Rational>,
}

/// c's minimal relation: the descent of c^k's coordinates and its solve.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relation {
    /// The descent.
    pub descent: Descent,
    /// Its solve (consistent, unique).
    pub elimination: LinearSolution<Rational>,
}

/// The constant field of the field of height `height` (TypeScript's `AlgebraicConstantField`).
#[derive(Clone, Debug)]
pub struct ConstantField {
    /// The height certified.
    pub height: usize,
    /// The parent's (height − 1), none for Q(x).
    pub parent: Option<Box<ConstantField>>,
    /// Whether this level is of degree one and its evidence moved from the parent.
    pub transported: bool,
    /// The primitive presentation.
    pub presentation: Presentation<RationalFunctions>,
    /// The generators' coordinates in the presentation's powers.
    pub generator_coordinates: Vec<Vec<Element>>,
    /// The finite chart's integral model.
    pub finite: IntegralModel,
    /// The infinity chart's integral model.
    pub infinity: IntegralModel,
    /// The finite closure.
    pub finite_closure: IntegralBasis,
    /// The infinity closure.
    pub infinity_closure: IntegralBasis,
    /// The constant space.
    pub space: ConstantSpace,
    /// The constants' basis in the owner.
    pub basis: Vec<Alg<Element>>,
    /// Their derivatives (zero).
    pub derivatives: Vec<Derivative<Element>>,
    /// The primitive element's combination: 1, s, s², ….
    pub combination: Vec<BigInt>,
    /// The primitive element c.
    pub primitive: Alg<Element>,
    /// 1, c, …, c^(k−1).
    pub powers: Vec<Alg<Element>>,
    /// The powers' coordinates solved over Q(x) (their rank k and pivots).
    pub rank: LinearSolution<Element>,
    /// The pivot rows of the powers' coordinates.
    pub selected: Matrix<Element>,
    /// Their inverse.
    pub coordinates: Matrix<Element>,
    /// c's minimal relation.
    pub relation: Relation,
    /// Q\[γ\]/(μ).
    pub number_field: AlgebraicTower<RationalField>,
    /// The parent's constants in the number field.
    pub parent_coordinates: Vec<Alg<Rational>>,
    /// The construction's conditions.
    pub conditions: Vec<Condition<Element>>,
    /// Seeds rejected at the rational point (Rust's count; TypeScript solves each over Q(x)).
    pub screened: u64,
}

// ---- The descent over Q(x), TypeScript's rows. ----

fn support(cleared: &[Poly<Rational>]) -> Vec<usize> {
    let mut exponents: Vec<usize> = cleared
        .iter()
        .flat_map(|p| {
            p.coefficients()
                .iter()
                .enumerate()
                .filter(|(_, c)| !c.is_zero())
                .map(|(i, _)| i)
        })
        .collect();
    exponents.sort_unstable_by(|a, b| b.cmp(a));
    exponents.dedup();
    exponents
}

fn rational_rows(ctx: &mut Ctx, columns: usize, rows: &[DescentRow]) -> Res<LinearSystem<Rational>> {
    let count: usize = rows.iter().map(|r| r.support.len()).sum();
    ctx.allocate((count * (columns + 2)) as u64)?;
    let (mut matrix, mut rhs) = (Vec::with_capacity(count), Vec::with_capacity(count));
    let at = |p: &Poly<Rational>, e: usize| p.coefficient(e).cloned().unwrap_or_else(Rational::zero);
    for row in rows {
        for &e in &row.support {
            matrix.push((0..columns).map(|j| at(&row.cleared[j], e)).collect());
            rhs.push(at(&row.cleared[columns], e));
        }
    }
    Ok(LinearSystem { columns, matrix, rhs })
}

/// TypeScript's `descendCoefficientSystemWithin` over Q(x): each row cleared by the product of its denominators.
pub fn descend(ctx: &mut Ctx, qx: &RationalFunctions, input: &LinearSystem<Element>) -> Res<Descent> {
    let r = qx_ring()?;
    let mut rows = Vec::with_capacity(input.matrix.len());
    for (row, b) in input.matrix.iter().zip(&input.rhs) {
        demand(
            row.len() == input.columns,
            Code::InvalidInput,
            "recursive matrix column coverage",
        )?;
        ctx.allocate(input.columns as u64 + 1)?;
        let values = row
            .iter()
            .chain(core::iter::once(b))
            .map(|v| qx_parts(ctx, qx, v))
            .collect::<Res<Vec<_>>>()?;
        let mut denominator = r.one();
        for (_, d) in &values {
            denominator = r.mul(ctx, &denominator, d)?;
        }
        let quotients = values
            .iter()
            .map(|(_, d)| exact_divide(ctx, &r, &denominator, d))
            .collect::<Res<Vec<_>>>()?;
        let cleared = values
            .iter()
            .zip(&quotients)
            .map(|((n, _), q)| r.mul(ctx, n, q))
            .collect::<Res<Vec<_>>>()?;
        rows.push(DescentRow {
            support: support(&cleared),
            values,
            denominator,
            quotients,
            cleared,
        });
    }
    let system = rational_rows(ctx, input.columns, &rows)?;
    Ok(Descent { rows, system })
}

/// Checks a descent (TypeScript's `verifyCoefficientSystemWithin`) by recomputing it.
pub fn verify_descent(
    ctx: &mut Ctx,
    qx: &RationalFunctions,
    input: &LinearSystem<Element>,
    proof: &Descent,
) -> Res<()> {
    let expected = descend(ctx, qx, input)?;
    demand(
        expected.rows == proof.rows,
        Code::VerificationFailed,
        "coefficient clearing identity",
    )?;
    demand(
        expected.system == proof.system,
        Code::VerificationFailed,
        "rational descent coefficient",
    )
}

// ---- The screen at a rational point (Rust-only). ----

struct Screen {
    modulus: Poly<Rational>,
    images: Vec<Poly<Rational>>,
}

fn evaluate(ctx: &mut Ctx, p: &Poly<Rational>, x: &Rational) -> Res<Rational> {
    let r = qx_ring()?;
    r.evaluate(ctx, p, x)
}

/// The first x₀ in 0, 1, −1, 2, −2, … where the presentation's relation and the constants' coordinates are regular,
/// and the constants' images in Q[T]/(m(x₀, T)).
fn screen(ctx: &mut Ctx, aux: &AlgebraicTower<RationalFunctions>, basis: &[Alg<Element>]) -> Res<Screen> {
    let qx = aux.base();
    let k = aux.top();
    let mut parts = Vec::new();
    let modulus = crate::alg_model::level_one_modulus(aux)?;
    for c in &modulus {
        parts.push(qx_parts(ctx, qx, c)?);
    }
    let mut coordinates = Vec::with_capacity(basis.len());
    for b in basis {
        let cs = k.coordinates(ctx, b)?;
        coordinates.push(cs.iter().map(|c| qx_parts(ctx, qx, c)).collect::<Res<Vec<_>>>()?);
    }
    let r = qx_ring()?;
    for step in 0u64.. {
        ctx.tick(1)?;
        let magnitude = BigInt::from(step.div_ceil(2));
        let x0 = Rational::integer(if step % 2 == 0 { magnitude.clone() } else { -magnitude });
        let regular = |ctx: &mut Ctx, (_, d): &(Poly<Rational>, Poly<Rational>)| -> Res<bool> {
            Ok(!evaluate(ctx, d, &x0)?.is_zero())
        };
        let mut good = true;
        for p in parts.iter().chain(coordinates.iter().flatten()) {
            if !regular(ctx, p)? {
                good = false;
                break;
            }
        }
        if !good {
            continue;
        }
        let at = |ctx: &mut Ctx, (n, d): &(Poly<Rational>, Poly<Rational>)| -> Res<Rational> {
            let a = evaluate(ctx, n, &x0)?;
            let b = evaluate(ctx, d, &x0)?;
            a.div(ctx, &b)
        };
        let m0 = parts.iter().map(|p| at(ctx, p)).collect::<Res<Vec<_>>>()?;
        let modulus = r.make(ctx, m0)?;
        let mut images = Vec::with_capacity(coordinates.len());
        for cs in &coordinates {
            let values = cs.iter().map(|p| at(ctx, p)).collect::<Res<Vec<_>>>()?;
            images.push(r.make(ctx, values)?);
        }
        return Ok(Screen { modulus, images });
    }
    fail(Code::VerificationFailed, "regular rational point")
}

impl Screen {
    /// Whether the seed's powers 1, c̄, …, c̄^(k−1) are independent over Q.
    fn passes(&self, ctx: &mut Ctx, seed: u64) -> Res<bool> {
        let r = qx_ring()?;
        let k = self.images.len();
        let mut c = r.zero();
        let mut coefficient = Rational::one();
        let s = Rational::integer(BigInt::from(seed));
        for b in &self.images {
            let t = r.scale(ctx, b, &coefficient)?;
            c = r.add(ctx, &c, &t)?;
            coefficient = coefficient.mul(ctx, &s)?;
        }
        let n = usize::try_from(self.modulus.degree()).unwrap_or(0);
        let mut matrix = Vec::with_capacity(k);
        let mut power = r.one();
        for _ in 0..k {
            matrix.push(
                (0..n)
                    .map(|i| power.coefficient(i).cloned().unwrap_or_else(Rational::zero))
                    .collect(),
            );
            let p = r.mul(ctx, &power, &c)?;
            power = divide(ctx, &r, &p, &self.modulus)?.remainder;
        }
        let system = LinearSystem {
            columns: n,
            matrix,
            rhs: alloc::vec![Rational::zero(); k],
        };
        Ok(solve_linear_system(ctx, &RationalField, &system)?.pivots.len() == k)
    }
}

// ---- The certification. ----

fn homogeneous_rank(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalFunctions>,
    powers: &[Alg<Element>],
) -> Res<LinearSystem<Element>> {
    let matrix = powers.iter().map(|p| k.coordinates(ctx, p)).collect::<Res<Vec<_>>>()?;
    let columns = k.dimension()?;
    Ok(LinearSystem {
        columns,
        matrix,
        rhs: alloc::vec![k.tower.base().zero(); powers.len()],
    })
}

fn selected_matrix(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalFunctions>,
    powers: &[Alg<Element>],
    rank: &LinearSolution<Element>,
) -> Res<Matrix<Element>> {
    demand(
        matches!(rank.outcome, Outcome::Consistent { .. }) && rank.pivots.len() == powers.len(),
        Code::VerificationFailed,
        "constant primitive full rank",
    )?;
    let columns = powers.iter().map(|p| k.coordinates(ctx, p)).collect::<Res<Vec<_>>>()?;
    ctx.allocate((powers.len() * powers.len()) as u64)?;
    Ok(rank
        .pivots
        .iter()
        .map(|&i| columns.iter().map(|c| c[i].clone()).collect())
        .collect())
}

fn relation_request(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalFunctions>,
    powers: &[Alg<Element>],
    target: &Alg<Element>,
) -> Res<LinearSystem<Element>> {
    let n = k.dimension()?;
    let columns = powers.iter().map(|p| k.coordinates(ctx, p)).collect::<Res<Vec<_>>>()?;
    let matrix = (0..n).map(|i| columns.iter().map(|c| c[i].clone()).collect()).collect();
    Ok(LinearSystem {
        columns: powers.len(),
        matrix,
        rhs: k.coordinates(ctx, target)?,
    })
}

fn minimal_relation(ctx: &mut Ctx, elimination: &LinearSolution<Rational>) -> Res<Poly<Alg<Rational>>> {
    let Outcome::Consistent { particular, nullspace } = &elimination.outcome else {
        return fail(Code::VerificationFailed, "constant minimal relation");
    };
    demand(
        nullspace.is_empty(),
        Code::VerificationFailed,
        "constant minimal relation",
    )?;
    let mut coefficients = particular
        .iter()
        .map(|q| q.neg(ctx).map(Alg::Base))
        .collect::<Res<Vec<_>>>()?;
    coefficients.push(Alg::Base(Rational::one()));
    let t = AlgebraicTower::new(RationalField);
    t.ring(0, "gamma")?.make(ctx, coefficients)
}

fn number_field(ctx: &mut Ctx, relation: Poly<Alg<Rational>>) -> Res<AlgebraicTower<RationalField>> {
    let mut t = AlgebraicTower::new(RationalField);
    t.extend(ctx, "gamma", relation)?;
    Ok(t)
}

/// Σ qᵢ·powersᵢ in the owner: the number field's value moved by γ → c.
fn constant_image(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalFunctions>,
    powers: &[Alg<Element>],
    value: &Alg<Rational>,
    number_field: &AlgebraicTower<RationalField>,
) -> Res<Alg<Element>> {
    let coefficients = number_field.top().coordinates(ctx, value)?;
    let mut out = k.zero();
    for (q, p) in coefficients.iter().zip(powers) {
        let c = k.rational(ctx, q)?;
        let t = k.mul(ctx, &c, p)?;
        out = k.add(ctx, &out, &t)?;
    }
    Ok(out)
}

/// A constant of the owner in the number field (TypeScript's `constantCoordinatesWithin`).
pub fn constant_coordinates(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<RationalFunctions>,
    proof: &ConstantField,
    value: &Alg<Element>,
) -> Res<Alg<Rational>> {
    let k = tower.field(proof.height)?;
    let qx = tower.base();
    demand(
        matches!(proof.rank.outcome, Outcome::Consistent { .. }),
        Code::VerificationFailed,
        "constant coordinate rank",
    )?;
    let vector = k.coordinates(ctx, value)?;
    let selected: Vec<&Element> = proof.rank.pivots.iter().map(|&i| &vector[i]).collect();
    let mut coefficients = Vec::with_capacity(proof.coordinates.len());
    for row in &proof.coordinates {
        let mut sum = qx.zero();
        for (a, b) in row.iter().zip(&selected) {
            let t = qx.mul(ctx, a, b)?;
            sum = qx.add(ctx, &sum, &t)?;
        }
        let (n, d) = qx_parts(ctx, qx, &sum)?;
        demand(
            n.degree() <= 0 && d.degree() == 0,
            Code::DomainMismatch,
            "nonconstant rational projection",
        )?;
        coefficients.push(n.coefficient(0).cloned().unwrap_or_else(Rational::zero));
    }
    let nf = proof.number_field.top();
    let result = nf.native(ctx, &coefficients)?;
    let image = constant_image(ctx, &k, &proof.powers, &result, &proof.number_field)?;
    demand(image == *value, Code::InvalidInput, "value outside certified constants")?;
    Ok(result)
}

fn condition_sources(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<RationalFunctions>,
    h: usize,
    basis: &[Alg<Element>],
    primitive: &Alg<Element>,
    powers: &[Alg<Element>],
) -> Res<Vec<ConditionSource<Element>>> {
    let mut out = construction_sources(ctx, tower, h)?;
    ctx.allocate((basis.len() + powers.len() + 1) as u64)?;
    let source = |value: &Alg<Element>, path: alloc::string::String| ConditionSource {
        level: h,
        value: value.clone(),
        path,
        nonzero: false,
    };
    out.extend(
        basis
            .iter()
            .enumerate()
            .map(|(i, v)| source(v, format!("constants.basis.{i}"))),
    );
    out.push(source(primitive, "constants.primitive".into()));
    out.extend(
        powers
            .iter()
            .enumerate()
            .map(|(i, v)| source(v, format!("constants.power.{i}"))),
    );
    Ok(out)
}

fn embed_below(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<RationalFunctions>,
    h: usize,
    v: &Alg<Element>,
) -> Res<Alg<Element>> {
    tower.field(h)?.embed(ctx, v.clone())
}

/// A level of degree one: the parent's evidence moved over (TypeScript's `transportLinearConstants`).
fn transport_linear(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<RationalFunctions>,
    h: usize,
    parent: Box<ConstantField>,
) -> Res<ConstantField> {
    let k = tower.field(h)?;
    let p = &parent.presentation;
    let mut combination = p.combination.clone();
    combination.push(BigInt::from(0u64));
    let primitive = embed_below(ctx, tower, h, &p.primitive)?;
    let powers = p
        .powers
        .iter()
        .map(|v| embed_below(ctx, tower, h, v))
        .collect::<Res<Vec<_>>>()?;
    let presentation = Presentation {
        combination,
        primitive,
        powers,
        matrix: p.matrix.clone(),
        inverse: p.inverse.clone(),
        field: p.field.clone(),
        seeds: 0,
    };
    let generator_coordinates = generator_coordinates(ctx, &k, &presentation)?;
    check_presentation(ctx, &k, &presentation, &generator_coordinates)?;
    let basis = parent
        .basis
        .iter()
        .map(|v| embed_below(ctx, tower, h, v))
        .collect::<Res<Vec<_>>>()?;
    let powers = parent
        .powers
        .iter()
        .map(|v| embed_below(ctx, tower, h, v))
        .collect::<Res<Vec<_>>>()?;
    let primitive = embed_below(ctx, tower, h, &parent.primitive)?;
    let derivatives = basis
        .iter()
        .map(|v| differentiate(ctx, tower, h, v))
        .collect::<Res<Vec<_>>>()?;
    let mut proof = ConstantField {
        height: h,
        transported: true,
        presentation,
        generator_coordinates,
        finite: parent.finite.clone(),
        infinity: parent.infinity.clone(),
        finite_closure: parent.finite_closure.clone(),
        infinity_closure: parent.infinity_closure.clone(),
        space: parent.space.clone(),
        basis,
        derivatives,
        combination: parent.combination.clone(),
        primitive,
        powers,
        rank: parent.rank.clone(),
        selected: parent.selected.clone(),
        coordinates: parent.coordinates.clone(),
        relation: parent.relation.clone(),
        number_field: parent.number_field.clone(),
        parent_coordinates: Vec::new(),
        conditions: Vec::new(),
        screened: 0,
        parent: None,
    };
    let mut parent_coordinates = Vec::with_capacity(proof.basis.len());
    for v in &proof.basis {
        parent_coordinates.push(constant_coordinates(ctx, tower, &proof, v)?);
    }
    let sources = condition_sources(ctx, tower, h, &proof.basis, &proof.primitive, &proof.powers)?;
    proof.conditions = conditions(ctx, tower, h, &sources)?;
    proof.parent_coordinates = parent_coordinates;
    proof.parent = Some(parent);
    Ok(proof)
}

/// The transported presentation's checks: θ from the combination, its powers, and the generators from their
/// coordinates.
fn check_presentation(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalFunctions>,
    p: &Presentation<RationalFunctions>,
    generator_coordinates: &[Vec<Element>],
) -> Res<()> {
    let generators = k.generators(ctx)?;
    let mut theta = k.zero();
    for (g, c) in generators.iter().zip(&p.combination) {
        let c = k.of_integer(ctx, c)?;
        let t = k.mul(ctx, &c, g)?;
        theta = k.add(ctx, &theta, &t)?;
    }
    demand(
        theta == p.primitive,
        Code::VerificationFailed,
        "presentation primitive combination",
    )?;
    let mut power = k.one();
    for v in &p.powers {
        demand(power == *v, Code::VerificationFailed, "presentation primitive powers")?;
        power = k.mul(ctx, &power, &p.primitive)?;
    }
    for (g, cs) in generators.iter().zip(generator_coordinates) {
        let mut value = k.zero();
        for (c, v) in cs.iter().zip(&p.powers) {
            let c = k.base(ctx, c.clone())?;
            let t = k.mul(ctx, &c, v)?;
            value = k.add(ctx, &value, &t)?;
        }
        demand(
            value == *g,
            Code::VerificationFailed,
            "presentation generator coordinates",
        )?;
    }
    Ok(())
}

fn seed_bound(k: usize) -> u64 {
    let k = k as u64;
    k.saturating_sub(1)
        .saturating_mul(k.saturating_mul(k.saturating_sub(1)) / 2)
        .saturating_add(1)
}

/// A level certified from scratch (TypeScript's `certifyAlgebraicConstantFieldFrames` past the transport).
fn certify_level(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<RationalFunctions>,
    h: usize,
    parent: Option<Box<ConstantField>>,
    scope: Scope,
) -> Res<ConstantField> {
    let k = tower.field(h)?;
    let presentation = present(ctx, tower, h)?;
    let generator_coordinates = generator_coordinates(ctx, &k, &presentation)?;
    let aux = &presentation.field;
    let finite = integral_model(ctx, aux, false)?;
    let infinity = integral_model(ctx, aux, true)?;
    let finite_closure = integral_basis(ctx, &finite, scope)?;
    let infinity_closure = integral_basis(ctx, &infinity, scope)?;
    let space = constant_space(
        ctx,
        aux,
        &finite,
        &finite_closure.maximal,
        &infinity,
        &infinity_closure.maximal,
    )?;
    let embedding = presentation_embedding(ctx, &k, &presentation)?;
    let basis = space
        .basis
        .iter()
        .map(|v| embedding.map(ctx, &aux.top(), &k, v))
        .collect::<Res<Vec<_>>>()?;
    let derivatives = basis
        .iter()
        .map(|v| differentiate(ctx, tower, h, v))
        .collect::<Res<Vec<_>>>()?;
    for d in &derivatives {
        demand(
            k.is_zero(&d.value),
            Code::VerificationFailed,
            "constant independent derivative",
        )?;
    }
    let n = basis.len();
    demand(n > 0, Code::VerificationFailed, "nonempty constant field")?;
    let screen = if n > 1 {
        Some(screen(ctx, aux, &space.basis)?)
    } else {
        None
    };
    let mut screened = 0u64;
    for seed in 1..=seed_bound(n) {
        ctx.tick(1)?;
        if let Some(s) = &screen
            && !s.passes(ctx, seed)?
        {
            screened += 1;
            continue;
        }
        ctx.allocate((n * 2 + 12) as u64)?;
        let (mut combination, mut coefficient, mut primitive) = (Vec::with_capacity(n), BigInt::from(1u64), k.zero());
        for b in &basis {
            combination.push(coefficient.clone());
            let c = k.of_integer(ctx, &coefficient)?;
            let t = k.mul(ctx, &c, b)?;
            primitive = k.add(ctx, &primitive, &t)?;
            coefficient = &coefficient * &BigInt::from(seed);
        }
        let (mut powers, mut power) = (Vec::with_capacity(n), k.one());
        for _ in 0..n {
            powers.push(power.clone());
            power = k.mul(ctx, &power, &primitive)?;
        }
        let system = homogeneous_rank(ctx, &k, &powers)?;
        let rank = solve_linear_system(ctx, tower.base(), &system)?;
        if rank.pivots.len() != n {
            return fail(Code::VerificationFailed, "constant primitive screen");
        }
        let selected = selected_matrix(ctx, &k, &powers, &rank)?;
        let (coordinates, _) = checked_inverse(ctx, tower.base(), &selected, "constant power coordinates")?;
        let request = relation_request(ctx, &k, &powers, &power)?;
        let descent = descend(ctx, tower.base(), &request)?;
        let elimination = solve_linear_system(ctx, &RationalField, &descent.system)?;
        let relation = minimal_relation(ctx, &elimination)?;
        let number_field = number_field(ctx, relation)?;
        let mut proof = ConstantField {
            height: h,
            parent: None,
            transported: false,
            presentation,
            generator_coordinates,
            finite,
            infinity,
            finite_closure,
            infinity_closure,
            space,
            basis,
            derivatives,
            combination,
            primitive,
            powers,
            rank,
            selected,
            coordinates,
            relation: Relation { descent, elimination },
            number_field,
            parent_coordinates: Vec::new(),
            conditions: Vec::new(),
            screened,
        };
        if let Some(parent) = &parent {
            let mut out = Vec::with_capacity(parent.basis.len());
            for v in &parent.basis {
                let e = embed_below(ctx, tower, h, v)?;
                out.push(constant_coordinates(ctx, tower, &proof, &e)?);
            }
            proof.parent_coordinates = out;
        }
        let sources = condition_sources(ctx, tower, h, &proof.basis, &proof.primitive, &proof.powers)?;
        proof.conditions = conditions(ctx, tower, h, &sources)?;
        proof.parent = parent;
        return Ok(proof);
    }
    fail(Code::VerificationFailed, "primitive seed bound")
}

/// The constant field of the field of height h of a tower over Q(x), with every height's below it (TypeScript's
/// `certifyAlgebraicConstantFieldWithin`).
pub fn certify_constant_field(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<RationalFunctions>,
    h: usize,
    scope: Scope,
) -> Res<ConstantField> {
    let mut current: Option<Box<ConstantField>> = None;
    for level in 0..=h {
        let linear = level > 0 && tower.level(level)?.modulus.degree() == 1;
        let proof = match current.take() {
            Some(parent) if linear => transport_linear(ctx, tower, level, parent)?,
            parent => certify_level(ctx, tower, level, parent, scope)?,
        };
        current = Some(Box::new(proof));
    }
    match current {
        Some(p) => Ok(*p),
        None => fail(Code::VerificationFailed, "constant base coverage"),
    }
}

fn verify_level(ctx: &mut Ctx, tower: &AlgebraicTower<RationalFunctions>, proof: &ConstantField) -> Res<()> {
    let h = proof.height;
    let k = tower.field(h)?;
    demand(
        (h > 0) == proof.parent.is_some(),
        Code::VerificationFailed,
        if h > 0 {
            "constant prefix coverage"
        } else {
            "constant base coverage"
        },
    )?;
    if proof.transported {
        demand(
            h > 0 && tower.level(h)?.modulus.degree() == 1,
            Code::VerificationFailed,
            "constant transport of a linear level",
        )?;
    }
    check_presentation(ctx, &k, &proof.presentation, &proof.generator_coordinates)?;
    let aux = &proof.presentation.field;
    if !proof.transported {
        verify_integral_model(ctx, aux, false, &proof.finite)?;
        verify_integral_model(ctx, aux, true, &proof.infinity)?;
        verify_integral_basis(ctx, &proof.finite, &proof.finite_closure)?;
        verify_integral_basis(ctx, &proof.infinity, &proof.infinity_closure)?;
        let (fm, im) = (&proof.finite_closure.maximal, &proof.infinity_closure.maximal);
        verify_constant_space(ctx, aux, &proof.finite, fm, &proof.infinity, im, &proof.space)?;
    }
    let n = proof.space.basis.len();
    demand(
        proof.basis.len() == n
            && proof.derivatives.len() == n
            && proof.combination.len() == n
            && proof.powers.len() == n,
        Code::VerificationFailed,
        "constant field coverage",
    )?;
    let embedding = presentation_embedding(ctx, &k, &proof.presentation)?;
    let mut primitive = k.zero();
    for i in 0..n {
        let native = embedding.map(ctx, &aux.top(), &k, &proof.space.basis[i])?;
        demand(
            native == proof.basis[i],
            Code::VerificationFailed,
            "native constant basis",
        )?;
        verify_derivative(ctx, tower, h, &proof.basis[i], &proof.derivatives[i])?;
        demand(
            k.is_zero(&proof.derivatives[i].value),
            Code::VerificationFailed,
            "constant independent derivative",
        )?;
        let c = k.of_integer(ctx, &proof.combination[i])?;
        let t = k.mul(ctx, &c, &proof.basis[i])?;
        primitive = k.add(ctx, &primitive, &t)?;
    }
    demand(
        primitive == proof.primitive,
        Code::VerificationFailed,
        "constant primitive combination",
    )?;
    let mut power = k.one();
    for p in &proof.powers {
        demand(power == *p, Code::VerificationFailed, "constant primitive powers")?;
        power = k.mul(ctx, &power, &primitive)?;
    }
    let system = homogeneous_rank(ctx, &k, &proof.powers)?;
    verify_linear_solution(ctx, tower.base(), &system, &proof.rank)?;
    let selected = selected_matrix(ctx, &k, &proof.powers, &proof.rank)?;
    demand(
        selected == proof.selected,
        Code::VerificationFailed,
        "constant power coordinates",
    )?;
    check_inverse(ctx, tower.base(), &selected, &proof.coordinates)?;
    let request = relation_request(ctx, &k, &proof.powers, &power)?;
    verify_descent(ctx, tower.base(), &request, &proof.relation.descent)?;
    verify_linear_solution(
        ctx,
        &RationalField,
        &proof.relation.descent.system,
        &proof.relation.elimination,
    )?;
    let relation = minimal_relation(ctx, &proof.relation.elimination)?;
    proof.number_field.verify(ctx)?;
    demand(
        proof.number_field.height() == 1 && proof.number_field.level(1)?.modulus == relation,
        Code::VerificationFailed,
        "constant field defining relation",
    )?;
    let images = proof
        .basis
        .iter()
        .map(|v| constant_coordinates(ctx, tower, proof, v))
        .collect::<Res<Vec<_>>>()?;
    let nf = proof.number_field.top();
    for (i, a) in images.iter().enumerate() {
        for (j, b) in images.iter().enumerate() {
            let product = nf.mul(ctx, a, b)?;
            let left = constant_image(ctx, &k, &proof.powers, &product, &proof.number_field)?;
            let right = k.mul(ctx, &proof.basis[i], &proof.basis[j])?;
            demand(
                left == right,
                Code::VerificationFailed,
                "constant multiplication closure",
            )?;
        }
    }
    match &proof.parent {
        Some(parent) => {
            demand(
                proof.parent_coordinates.len() == parent.basis.len(),
                Code::VerificationFailed,
                "constant prefix inclusion coverage",
            )?;
            for (c, v) in proof.parent_coordinates.iter().zip(&parent.basis) {
                let left = constant_image(ctx, &k, &proof.powers, c, &proof.number_field)?;
                let right = embed_below(ctx, tower, h, v)?;
                demand(left == right, Code::VerificationFailed, "constant prefix inclusion")?;
            }
        }
        None => demand(
            proof.parent_coordinates.is_empty(),
            Code::VerificationFailed,
            "constant base inclusion",
        )?,
    }
    let sources = condition_sources(ctx, tower, h, &proof.basis, &primitive, &proof.powers)?;
    verify_conditions(ctx, tower, h, &sources, &proof.conditions)
}

/// Checks a constant field and every height below it (TypeScript's `verifyAlgebraicConstantFieldWithin`).
pub fn verify_constant_field(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<RationalFunctions>,
    h: usize,
    proof: &ConstantField,
) -> Res<()> {
    let mut chain = Vec::new();
    let mut current = Some(proof);
    while let Some(p) = current {
        chain.push(p);
        current = p.parent.as_deref();
    }
    demand(
        chain.len() == h + 1 && chain.iter().rev().enumerate().all(|(i, p)| p.height == i),
        Code::VerificationFailed,
        "constant prefix coverage",
    )?;
    for p in chain.into_iter().rev() {
        verify_level(ctx, tower, p)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
