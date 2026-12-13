// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L17 (PORT4 G9): a curve's constants extended along an embedding C → C′ (port of `core/algebraic-curve-base-change.ts`).
//!
//! K′ = K ⊗_C C′ is built as TypeScript builds it: the lift Q(x)(γ) by C′'s minimal polynomial m over Q, then θ by the
//! curve's relation with its coefficients moved into C′(x) and written in the lift. TypeScript proves both relations
//! irreducible by factoring them (over Q(x), and over Q(x)(γ) by Trager's norm); Rust admits both by theorem (owner
//! decision, 2026-12-11; Gemini's review confirmed it with its guardrail): m is irreducible over Q, hence over Q(x)
//! (Gauss), and because G8 certified C as K's exact constant field, K is regular over C, so the relation stays
//! irreducible over C′(x) (Trager 1984, ch. 3, Thm 1). The levels carry [`Irreducibility::Regular`], checked here
//! against the source curve, whose certificate must be native (the guardrail: a proper subfield of K° would split
//! K ⊗ C′ into a product of fields).
//!
//! The orders are transported (their lattice bases moved coefficientwise into C′) and re-certified as lattices with
//! tables, not by a new integral basis: a constant extension is unramified, so the moved maximal orders stay maximal
//! (Stichtenoth 2009, Thm 3.6.3; arXiv 1311.4683, Cor. 7).
//!
//! [`Irreducibility::Regular`]: crate::algebraic::Irreducibility::Regular

use alloc::vec::Vec;

use crate::alg_basis::Scope;
use crate::alg_curve::{
    AlgebraicCurve, CurveConstant, CurveCoordinates, CurveField, CurveOrder, CurveScalar, CurveSetting, Source,
    order_from_lattice, to_lift, verify_curve, verify_order_tables,
};
use crate::alg_embed::Embedding;
use crate::alg_factor::check_level;
use crate::alg_lattice;
use crate::alg_matrix::Matrix;
use crate::alg_model::{qx_ring, qx_value};
use crate::algebraic::{Alg, AlgebraicTower, Deferred, RationalFunctions};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::poly::Poly;
use crate::rational::Rational;
use crate::tower::Element;

/// K ⊗_C C′ with its moved orders (TypeScript's `AlgebraicConstantBaseChange`).
#[derive(Clone, Debug)]
pub struct BaseChange {
    /// C′ (height one over Q).
    pub constants: AlgebraicTower<RationalField>,
    /// C → C′, by the image of C's generator.
    pub embedding: Embedding<Rational>,
    /// Q(x)(γ)(θ): the lift and K′.
    pub field: AlgebraicTower<RationalFunctions>,
    /// K′'s coordinates over C′(x): 1, θ, …, θⁿ⁻¹ and θ's moved relation.
    pub coordinates: CurveCoordinates,
    /// The images of K's generators.
    pub original_images: Vec<Alg<Element>>,
    /// The images of K's basis 1, θ, …, θⁿ⁻¹.
    pub basis_images: Vec<Alg<Element>>,
    /// The finite order moved to C′\[x\].
    pub finite: CurveOrder,
    /// The infinity order moved to C′\[u\].
    pub infinity: CurveOrder,
}

impl BaseChange {
    /// The base-changed curve's setting.
    pub fn setting(&self, scope: Scope) -> Res<CurveSetting<'_>> {
        CurveSetting::changed(&self.field, &self.constants, scope)
    }

    /// The base-changed curve (TypeScript's `reconstructConstantBaseChangedCurveWithin`'s view).
    pub fn curve(&self) -> AlgebraicCurve {
        AlgebraicCurve {
            coordinates: self.coordinates.clone(),
            finite: self.finite.clone(),
            infinity: self.infinity.clone(),
        }
    }
}

/// A C(x) value moved into C′(x) along the embedding (TypeScript's `transport`).
fn transport(
    ctx: &mut Ctx,
    source: &CurveSetting<'_>,
    target: &CurveField<'_>,
    embedding: &Embedding<Rational>,
    value: &CurveScalar,
) -> Res<CurveScalar> {
    let c = &source.c;
    let convert = |ctx: &mut Ctx, p: &Poly<CurveConstant>| -> Res<Poly<CurveConstant>> {
        let mut out = Vec::with_capacity(p.coefficients().len());
        for v in p.coefficients() {
            out.push(embedding.map(ctx, c, &target.ring.base, v)?);
        }
        target.ring.make(ctx, out)
    };
    let n = convert(ctx, value.numerator())?;
    let d = convert(ctx, value.denominator())?;
    target.make(ctx, &n, &d)
}

/// C′'s minimal polynomial as constants of Q(x), the lift's relation.
fn lift_relation(
    ctx: &mut Ctx,
    constants: &AlgebraicTower<RationalField>,
    qx: &RationalFunctions,
) -> Res<Vec<Alg<Element>>> {
    let qr = qx_ring()?;
    let mut out = Vec::new();
    for c in constants.level(1)?.modulus.coefficients() {
        let Alg::Base(q) = c else {
            return fail(Code::DomainMismatch, "explicit constant extension/embedding");
        };
        let p = qr.constant(ctx, q.clone())?;
        out.push(Alg::Base(qx_value(ctx, qx, &p, &qr.one())?));
    }
    Ok(out)
}

/// θ's moved relation written in the lift (TypeScript's `relation`).
fn field_relation(
    ctx: &mut Ctx,
    field: &AlgebraicTower<RationalFunctions>,
    constants: &AlgebraicTower<RationalField>,
    moved: &[CurveScalar],
) -> Res<Vec<Alg<Element>>> {
    let lift = field.field(1)?;
    let c = constants.top();
    let mut out = Vec::with_capacity(moved.len());
    for v in moved {
        out.push(to_lift(ctx, &lift, &c, v)?);
    }
    Ok(out)
}

/// The check of a base change's regular levels: level one is C′'s relation as constants, level two θ's moved relation.
#[allow(clippy::type_complexity)]
fn regular_check<'r>(
    constants: &'r AlgebraicTower<RationalField>,
    moved: &'r [CurveScalar],
) -> impl FnMut(
    &mut Ctx,
    &AlgebraicTower<RationalFunctions>,
    usize,
    &Poly<Alg<Element>>,
    Deferred<'_, Element, <RationalFunctions as crate::algebraic::AlgebraicBase>::Evidence>,
) -> Res<()>
+ 'r {
    move |ctx, tower, h, modulus, evidence| match evidence {
        Deferred::Trager(_) => check_level(ctx, tower, h, modulus, evidence),
        Deferred::Regular => {
            let expected = match h {
                1 => lift_relation(ctx, constants, tower.base())?,
                2 => field_relation(ctx, tower, constants, moved)?,
                _ => return fail(Code::VerificationFailed, "regular irreducibility above the base"),
            };
            demand(
                modulus.coefficients() == expected.as_slice(),
                Code::VerificationFailed,
                "base-change full defining correspondence",
            )
        }
    }
}

/// Moves a value of K into K′ (TypeScript's `originalValue`).
fn original_value(
    ctx: &mut Ctx,
    source: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    target: &CurveSetting<'_>,
    coordinates: &CurveCoordinates,
    embedding: &Embedding<Rational>,
    value: &Alg<Element>,
) -> Res<Alg<Element>> {
    let mut moved = Vec::with_capacity(curve.coordinates.degree);
    for v in source.coordinates(ctx, &curve.coordinates, value)? {
        moved.push(transport(ctx, source, &target.scalar, embedding, &v)?);
    }
    target.native(ctx, coordinates, &moved)
}

fn moved_rows(
    ctx: &mut Ctx,
    source: &CurveSetting<'_>,
    target: &CurveField<'_>,
    embedding: &Embedding<Rational>,
    order: &CurveOrder,
) -> Res<Matrix<CurveScalar>> {
    let mut rows = Vec::with_capacity(order.lattice.basis.len());
    for row in &order.lattice.basis {
        let mut moved = Vec::with_capacity(row.len());
        for v in row {
            moved.push(transport(ctx, source, target, embedding, v)?);
        }
        rows.push(moved);
    }
    Ok(rows)
}

/// The images of K's generators and basis in K′.
type Images = (Vec<Alg<Element>>, Vec<Alg<Element>>);

fn images(
    ctx: &mut Ctx,
    source: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    target: &CurveSetting<'_>,
    coordinates: &CurveCoordinates,
    embedding: &Embedding<Rational>,
) -> Res<Images> {
    let mut originals = Vec::new();
    for g in source.owner.generators(ctx)? {
        originals.push(original_value(ctx, source, curve, target, coordinates, embedding, &g)?);
    }
    let mut basis = Vec::with_capacity(curve.coordinates.basis.len());
    for b in &curve.coordinates.basis {
        basis.push(original_value(ctx, source, curve, target, coordinates, embedding, b)?);
    }
    Ok((originals, basis))
}

/// K ⊗_C C′ (TypeScript's `baseChangeAlgebraicCurveWithin`), each step checked once.
pub fn base_change(
    ctx: &mut Ctx,
    source: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    constants: &AlgebraicTower<RationalField>,
    image: &CurveConstant,
) -> Res<BaseChange> {
    ctx.producer("base_change")?;
    demand(
        matches!(source.source, Source::Native(_)) && constants.height() == 1,
        Code::DomainMismatch,
        "explicit constant extension/embedding",
    )?;
    constants.verify_with(ctx, &mut check_level)?;
    let target_c = constants.top();
    let parent = Embedding::rationals(ctx, 1)?;
    let embedding = Embedding::extension(ctx, &source.c, &target_c, parent, image.clone())?;
    // θ's relation moved into C′(x).
    let scalar = crate::alg_curve::curve_field(&target_c, "x")?;
    let mut moved = Vec::with_capacity(curve.coordinates.relation.len());
    for v in &curve.coordinates.relation {
        moved.push(transport(ctx, source, &scalar, &embedding, v)?);
    }
    // Q(x)(γ)(θ), both levels admitted by regularity.
    let mut field = AlgebraicTower::new(source.owner.tower.base().clone());
    {
        let mut check = regular_check(constants, &moved);
        let relation = lift_relation(ctx, constants, field.base())?;
        let relation = field.ring(0, "gamma")?.make(ctx, relation)?;
        field.extend_regular(ctx, "gamma", relation, &mut check)?;
        let relation = field_relation(ctx, &field, constants, &moved)?;
        let relation = field.ring(1, "theta")?.make(ctx, relation)?;
        field.extend_regular(ctx, "theta", relation, &mut check)?;
    }
    let (coordinates, original_images, basis_images, finite, infinity) = {
        let target = CurveSetting::changed(&field, constants, source.rules.scope)?;
        let n = curve.coordinates.degree;
        let generator = target.owner.generator(ctx)?;
        let mut basis = Vec::with_capacity(n);
        let mut power = target.owner.one();
        for _ in 0..n {
            basis.push(power.clone());
            power = target.owner.mul(ctx, &power, &generator)?;
        }
        let coordinates = CurveCoordinates {
            degree: n,
            basis,
            expanded: Vec::new(),
            inverse: Vec::new(),
            relation: moved,
        };
        let (originals, basis_images) = images(ctx, source, curve, &target, &coordinates, &embedding)?;
        let mut orders = Vec::with_capacity(2);
        for (infinity, order) in [(false, &curve.finite), (true, &curve.infinity)] {
            let chart = target.chart_of(infinity);
            let rows = moved_rows(ctx, source, chart, &embedding, order)?;
            let lattice = alg_lattice::lattice(ctx, &target.rules, chart, &rows, n)?;
            orders.push(order_from_lattice(ctx, &target, &coordinates, infinity, lattice)?);
        }
        let infinity = orders.pop().ok_or_else(|| crate::execution::Error {
            code: Code::VerificationFailed,
            reason: "base-change orders".into(),
        })?;
        let finite = orders.pop().ok_or_else(|| crate::execution::Error {
            code: Code::VerificationFailed,
            reason: "base-change orders".into(),
        })?;
        (coordinates, originals, basis_images, finite, infinity)
    };
    Ok(BaseChange {
        constants: constants.clone(),
        embedding,
        field,
        coordinates,
        original_images,
        basis_images,
        finite,
        infinity,
    })
}

/// TypeScript's `verifyAlgebraicConstantBaseChangeWithin`: the source curve, C′ and the embedding, both regular levels
/// against their sources, the images, and both moved orders' lattices and tables.
pub fn verify_base_change(
    ctx: &mut Ctx,
    source: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    constants: &AlgebraicTower<RationalField>,
    image: &CurveConstant,
    proof: &BaseChange,
) -> Res<()> {
    demand(
        matches!(source.source, Source::Native(_))
            && constants.height() == 1
            && proof.constants.levels() == constants.levels(),
        Code::DomainMismatch,
        "base-change complete expected constructions",
    )?;
    verify_curve(ctx, source, curve)?;
    constants.verify_with(ctx, &mut check_level)?;
    let target_c = constants.top();
    let parent = Embedding::rationals(ctx, 1)?;
    let embedding = Embedding::extension(ctx, &source.c, &target_c, parent, image.clone())?;
    demand(
        embedding == proof.embedding,
        Code::VerificationFailed,
        "constant embedding full basis",
    )?;
    let target = CurveSetting::changed(&proof.field, &proof.constants, source.rules.scope)?;
    let mut moved = Vec::with_capacity(curve.coordinates.relation.len());
    for v in &curve.coordinates.relation {
        moved.push(transport(ctx, source, &target.scalar, &embedding, v)?);
    }
    demand(
        moved == proof.coordinates.relation && proof.coordinates.degree == curve.coordinates.degree,
        Code::VerificationFailed,
        "base-change complete relative degree",
    )?;
    let mut check = regular_check(constants, &moved);
    proof.field.verify_with(ctx, &mut check)?;
    let generator = target.owner.generator(ctx)?;
    let mut power = target.owner.one();
    for b in &proof.coordinates.basis {
        demand(
            *b == power,
            Code::VerificationFailed,
            "base-change power basis correspondence",
        )?;
        power = target.owner.mul(ctx, &power, &generator)?;
    }
    let (originals, basis_images) = images(ctx, source, curve, &target, &proof.coordinates, &embedding)?;
    demand(
        originals == proof.original_images && basis_images == proof.basis_images,
        Code::VerificationFailed,
        "original generator base-change image",
    )?;
    for (infinity, order, moved_order) in [
        (false, &curve.finite, &proof.finite),
        (true, &curve.infinity, &proof.infinity),
    ] {
        let chart = target.chart_of(infinity);
        let rows = moved_rows(ctx, source, chart, &embedding, order)?;
        alg_lattice::verify_lattice(
            ctx,
            &target.rules,
            chart,
            &rows,
            proof.coordinates.degree,
            &moved_order.lattice,
        )?;
        verify_order_tables(ctx, &target, &proof.coordinates, infinity, moved_order)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
