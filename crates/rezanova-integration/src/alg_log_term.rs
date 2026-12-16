// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L34 (PORT4 G13): the logarithmic part of a differential with simple poles (TypeScript's
//! `core/algebraic-logarithmic-construction.ts`, `core/algebraic-geometric-logarithms.ts` and
//! `core/algebraic-principal-multiple-dispatch.ts`, by their results; owner decisions of 2026-12-12 and 2026-12-13).
//!
//! From G11's residue relations (a Q-basis c₁, …, c_r of the residues in C′, their common denominator m, and per cᵢ
//! the degree-zero divisor Dᵢ = Σ m·coordinate·P on the curve over C′):
//!
//! - Torsion (decision 4): every Dᵢ is screened on shared Katz primes (G12), screen by screen, stopping at the first
//!   refuted divisor; then each candidate is tested over C′ in order, by G12's hyperelliptic routes when the curve
//!   over C′ has such a model, else by the general route (decision 1). The first divisor that is not torsion ends the
//!   construction: no elementary integral (Risch; Trager).
//! - The log terms (decision 2): per Dᵢ of order Nᵢ, G12's factored witness Π gₖ^eₖ (divisor Nᵢ·Dᵢ, kept as evidence)
//!   expanded into one function and scaled to Fᵢ, whose first nonzero coordinate over C′(x) (basis 1, θ, …) has
//!   numerator and denominator of equal leading coefficients: unique on K′×/C′×, whichever route ran. (The review's
//!   leading coefficient at a place needs a place of degree one, which the curve need not have.) The weight is
//!   wᵢ = cᵢ/(m·Nᵢ), so Σ wᵢ·dFᵢ/Fᵢ has h·dx's residue at every place.
//! - Σ wᵢ·Fᵢ′/Fᵢ lies in K′; its descent to K (G11's constant quotient) is the native derivative. Each Fᵢ′/Fᵢ is
//!   taken as Σ eₖ·gₖ′/gₖ over the witness's factors (F = s⁻¹·Π gₖ^eₖ), and each term holds F that way, with s⁻¹
//!   as its constant unit: inverting the expanded F over a large C′ costs far more (7.6 s against 0.02 s for one
//!   argument over a degree-six field), while the answer shows F expanded.

extern crate alloc;

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_curve::{AlgebraicCurve, CurveConstant, CurveSetting};
use crate::alg_divisor::Divisor;
use crate::alg_hermite::derivative;
use crate::alg_hyper_torsion::{HyperTorsion, Model, hyper_torsion_at, hyperelliptic_model, verify_hyper_torsion};
use crate::alg_primitive::Extension;
use crate::alg_quotient::convert_value;
use crate::alg_residue_split::{ResidueRelations, ResidueSplitting};
use crate::alg_torsion::{Torsion, decide_torsion_at, verify_torsion};
use crate::alg_torsion_order::{SharedScreening, TorsionOrder, shared_torsion_orders_by, verify_torsion_order};
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, IntegralDomain, Ring, ring_power};
use crate::nf_relative::relative_field;
use crate::tower::Element;

/// One divisor's torsion decision, by the route that took it.
#[derive(Clone, Debug)]
pub enum ComponentTorsion {
    /// G12's general route.
    General(Torsion),
    /// G12's hyperelliptic routes.
    Hyper(HyperTorsion),
}

impl ComponentTorsion {
    /// The order, when the divisor is torsion.
    pub fn order(&self) -> Option<BigInt> {
        match self {
            ComponentTorsion::General(t) => t.order(),
            ComponentTorsion::Hyper(t) => t.order(),
        }
    }

    /// The factored witness of order·D, when the divisor is torsion.
    pub fn witness(&self) -> Option<Vec<(Alg<Element>, BigInt)>> {
        match self {
            ComponentTorsion::General(Torsion::Tested(_, test)) if test.principal() => test.witness.clone(),
            ComponentTorsion::General(Torsion::Zero) => Some(Vec::new()),
            ComponentTorsion::General(_) => None,
            ComponentTorsion::Hyper(t) => t.witness().map(<[_]>::to_vec),
        }
    }
}

/// One log term: Dᵢ torsion of order Nᵢ, wᵢ·log Fᵢ.
#[derive(Clone, Debug)]
pub struct LogComponent {
    /// The torsion decision (its factored witness the evidence).
    pub torsion: ComponentTorsion,
    /// Nᵢ.
    pub order: BigInt,
    /// wᵢ = cᵢ/(m·Nᵢ) in C′.
    pub weight: CurveConstant,
    /// Fᵢ in K′ (expanded, scaled).
    pub argument: Alg<Element>,
    /// The scale s with Π gₖ^eₖ = s·Fᵢ.
    pub scale: CurveConstant,
    /// The witness's factors (gₖ, eₖ).
    pub factors: Vec<(Alg<Element>, i64)>,
}

/// How the construction ended.
#[derive(Clone, Debug)]
pub enum LogOutcome {
    /// A shared screen refuted divisor `index` (no test over C′ ran).
    Refuted(usize, Box<TorsionOrder>),
    /// Divisor `index` (after the components) is not torsion over C′.
    NonTorsion(usize, Box<ComponentTorsion>),
    /// Every divisor is torsion: Σ wᵢ·Fᵢ′/Fᵢ in K′ and its descent to K.
    Complete {
        /// In K′.
        active: Alg<Element>,
        /// In K.
        native: Alg<Element>,
    },
}

/// The logarithmic part (module docs).
#[derive(Clone, Debug)]
pub struct Logarithms {
    /// Whether the hyperelliptic routes ran (the curve over C′ has such a model).
    pub hyperelliptic: bool,
    /// The torsion components, in order.
    pub components: Vec<LogComponent>,
    /// The end.
    pub outcome: LogOutcome,
}

impl Logarithms {
    /// Whether every divisor is torsion.
    pub fn complete(&self) -> bool {
        matches!(self.outcome, LogOutcome::Complete { .. })
    }
}

/// C → C′ and the curve over C′ as a constant extension, when C′ ≠ C.
pub fn split_extension(ctx: &mut Ctx, s: &CurveSetting<'_>, split: &ResidueSplitting) -> Res<Option<Extension>> {
    let Some(change) = &split.change else {
        return Ok(None);
    };
    let target = split.splitting.target.top();
    let embedding = split.splitting.embedding.clone();
    let relative = relative_field(ctx, &s.c, &target, &embedding)?;
    Ok(Some(Extension {
        embedding,
        relative,
        change: change.clone(),
    }))
}

/// Π gₖ^eₖ in K.
pub fn expand(ctx: &mut Ctx, s: &CurveSetting<'_>, factors: &[(Alg<Element>, BigInt)]) -> Res<Alg<Element>> {
    let f = &s.owner;
    let mut out = f.one();
    for (g, e) in factors {
        let base = if e.is_negative() { f.inverse(ctx, g)? } else { g.clone() };
        let Some(k) = e.abs().to_u64() else {
            return fail(Code::InvalidInput, "witness exponent size");
        };
        let p = ring_power(ctx, f, &base, k)?;
        out = f.mul(ctx, &out, &p)?;
    }
    Ok(out)
}

/// (F, s) with value = s·F and F's first nonzero coordinate of equal leading coefficients (module docs).
pub fn normalize(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    value: &Alg<Element>,
) -> Res<(Alg<Element>, CurveConstant)> {
    demand(!s.owner.is_zero(value), Code::InvalidInput, "nonzero log argument")?;
    let coordinates = s.coordinates(ctx, &curve.coordinates, value)?;
    let Some(v) = coordinates.iter().find(|v| !v.numerator().is_zero()) else {
        return fail(Code::VerificationFailed, "nonzero log argument coordinates");
    };
    let (Some(n), Some(d)) = (v.numerator().leading(), v.denominator().leading()) else {
        return fail(Code::VerificationFailed, "log argument leading coefficients");
    };
    let scale = s.c.exact_divide(ctx, n, d)?;
    let inverse = s.c.inverse(ctx, &scale)?;
    let k = s.constant_native(ctx, &inverse)?;
    Ok((s.owner.mul(ctx, value, &k)?, scale))
}

fn weight_of(
    ctx: &mut Ctx,
    t: &CurveSetting<'_>,
    split: &ResidueSplitting,
    relations: &ResidueRelations,
    i: usize,
    order: &BigInt,
) -> Res<CurveConstant> {
    let basis = &split.values[relations.basis_indices[i]];
    let m = crate::integer::imul(ctx, &relations.denominator, order)?;
    let m = t.c.of_integer(ctx, &m)?;
    t.c.exact_divide(ctx, basis, &m)
}

/// The weight of torsion divisor `i` of order N.
pub(crate) type Weight<'w> = &'w mut dyn FnMut(&mut Ctx, usize, &BigInt) -> Res<CurveConstant>;

fn component(
    ctx: &mut Ctx,
    t: &CurveSetting<'_>,
    active: &AlgebraicCurve,
    i: usize,
    torsion: ComponentTorsion,
    weight: Weight<'_>,
) -> Res<Result<LogComponent, ComponentTorsion>> {
    let (Some(order), Some(witness)) = (torsion.order(), torsion.witness()) else {
        return Ok(Err(torsion));
    };
    let product = expand(ctx, t, &witness)?;
    let (argument, scale) = normalize(ctx, t, active, &product)?;
    let weight = weight(ctx, i, &order)?;
    let mut factors = Vec::with_capacity(witness.len());
    for (g, e) in witness {
        let Some(e) = e.to_i64() else {
            return fail(Code::InvalidInput, "witness exponent size");
        };
        factors.push((g, e));
    }
    Ok(Ok(LogComponent {
        torsion,
        order,
        weight,
        argument,
        scale,
        factors,
    }))
}

/// F′/F as Σ eₖ·gₖ′/gₖ over the witness's factors.
pub(crate) fn log_derivative(
    ctx: &mut Ctx,
    t: &CurveSetting<'_>,
    factors: &[(Alg<Element>, i64)],
) -> Res<Alg<Element>> {
    let mut q = t.owner.zero();
    for (g, e) in factors {
        let d = derivative(ctx, t, g)?;
        let part = t.owner.exact_divide(ctx, &d, g)?;
        let k = t.owner.of_integer(ctx, &BigInt::from(*e))?;
        let part = t.owner.mul(ctx, &part, &k)?;
        q = t.owner.add(ctx, &q, &part)?;
    }
    Ok(q)
}

/// Σ wᵢ·Fᵢ′/Fᵢ in K′, each Fᵢ′/Fᵢ as Σ eₖ·gₖ′/gₖ.
fn active_sum(ctx: &mut Ctx, t: &CurveSetting<'_>, components: &[LogComponent]) -> Res<Alg<Element>> {
    let mut sum = t.owner.zero();
    for c in components {
        let q = log_derivative(ctx, t, &c.factors)?;
        let w = t.constant_native(ctx, &c.weight)?;
        let v = t.owner.mul(ctx, &w, &q)?;
        sum = t.owner.add(ctx, &sum, &v)?;
    }
    Ok(sum)
}

/// The descent of a K′ value that lies in K (TypeScript's constant-value conversion; constant in β).
pub fn descend(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    extension: Option<&Extension>,
    value: &Alg<Element>,
) -> Res<Alg<Element>> {
    let Some(ext) = extension else {
        return Ok(value.clone());
    };
    let p = ext.with(ctx, s, curve, &mut |ctx, parts, q| {
        Ok(convert_value(ctx, parts, q, value)?.polynomial)
    })?;
    demand(
        p.coefficients().iter().skip(1).all(|c| s.owner.is_zero(c)),
        Code::VerificationFailed,
        "logarithmic exact native descent",
    )?;
    Ok(p.coefficient(0).cloned().unwrap_or_else(|| s.owner.zero()))
}

fn decide(
    ctx: &mut Ctx,
    t: &CurveSetting<'_>,
    active: &AlgebraicCurve,
    model: Option<&Model<'_>>,
    divisor: &Divisor,
    order: TorsionOrder,
) -> Res<ComponentTorsion> {
    Ok(match model {
        Some(m) => ComponentTorsion::Hyper(hyper_torsion_at(ctx, t, active, m, divisor, order)?),
        None => ComponentTorsion::General(decide_torsion_at(ctx, t, active, divisor, order)?),
    })
}

/// Torsion components of divisors, in order, and how the test ended.
#[derive(Clone, Debug)]
pub struct Tested {
    /// Whether the hyperelliptic routes ran.
    pub hyperelliptic: bool,
    /// The torsion components.
    pub components: Vec<LogComponent>,
    /// A refutation or the first non-torsion divisor (none: every divisor torsion).
    pub end: Option<LogOutcome>,
}

/// G13's torsion loop on the active curve: the shared screen (with `degree_one`, on primes of residue degree one), then
/// each divisor in order by G12's routes, stopping at the first that is not torsion; each torsion divisor's component
/// weighted by `weight`.
pub(crate) fn test_divisors(
    ctx: &mut Ctx,
    t: &CurveSetting<'_>,
    active: &AlgebraicCurve,
    divisors: &[Divisor],
    degree_one: bool,
    weight: Weight<'_>,
) -> Res<Tested> {
    let model = hyperelliptic_model(ctx, t, active)?;
    let hyperelliptic = model.is_some();
    if divisors.is_empty() {
        return Ok(Tested {
            hyperelliptic,
            components: Vec::new(),
            end: None,
        });
    }
    let orders = match shared_torsion_orders_by(ctx, t, active, divisors, degree_one)? {
        SharedScreening::Refuted(i, order) => {
            return Ok(Tested {
                hyperelliptic,
                components: Vec::new(),
                end: Some(LogOutcome::Refuted(i, order)),
            });
        }
        SharedScreening::Candidates(orders) => orders,
    };
    let mut components = Vec::with_capacity(orders.len());
    for (i, (d, order)) in divisors.iter().zip(orders).enumerate() {
        let torsion = decide(ctx, t, active, model.as_ref(), d, order)?;
        match component(ctx, t, active, i, torsion, weight)? {
            Ok(c) => components.push(c),
            Err(torsion) => {
                let end = Some(LogOutcome::NonTorsion(i, Box::new(torsion)));
                return Ok(Tested {
                    hyperelliptic,
                    components,
                    end,
                });
            }
        }
    }
    Ok(Tested {
        hyperelliptic,
        components,
        end: None,
    })
}

/// Checks a [`Tested`]: the route, each component by G12's verifiers rebuilt with `weight` (its witness, scale and
/// weight), and the end's evidence. Returns whether every divisor is torsion.
#[allow(clippy::too_many_arguments)]
pub(crate) fn verify_tested(
    ctx: &mut Ctx,
    t: &CurveSetting<'_>,
    active: &AlgebraicCurve,
    divisors: &[Divisor],
    hyperelliptic: bool,
    components: &[LogComponent],
    end: Option<&LogOutcome>,
    weight: Weight<'_>,
) -> Res<bool> {
    let model = hyperelliptic_model(ctx, t, active)?;
    demand(
        model.is_some() == hyperelliptic,
        Code::VerificationFailed,
        "log torsion route",
    )?;
    let n = divisors.len();
    for (i, c) in components.iter().enumerate() {
        let d = divisors.get(i).ok_or_else(|| crate::execution::Error {
            code: Code::VerificationFailed,
            reason: "log component divisor".into(),
        })?;
        verify_component(ctx, t, active, model.as_ref(), d, &c.torsion)?;
        let rebuilt = component(ctx, t, active, i, c.torsion.clone(), weight)?;
        let Ok(e) = rebuilt else {
            return fail(Code::VerificationFailed, "log component torsion");
        };
        demand(
            e.order == c.order
                && e.weight == c.weight
                && e.argument == c.argument
                && e.scale == c.scale
                && e.factors == c.factors,
            Code::VerificationFailed,
            "log component witness, scale and weight",
        )?;
    }
    match end {
        Some(LogOutcome::Refuted(i, order)) => {
            demand(
                components.is_empty() && *i < n && order.refuted(),
                Code::VerificationFailed,
                "shared screen refutation",
            )?;
            verify_torsion_order(ctx, t, active, &divisors[*i], order)?;
            Ok(false)
        }
        Some(LogOutcome::NonTorsion(i, torsion)) => {
            demand(
                *i == components.len() && *i < n && torsion.order().is_none(),
                Code::VerificationFailed,
                "first non-torsion residue divisor",
            )?;
            verify_component(ctx, t, active, model.as_ref(), &divisors[*i], torsion)?;
            Ok(false)
        }
        Some(LogOutcome::Complete { .. }) => fail(Code::VerificationFailed, "a test's end"),
        None => {
            demand(
                components.len() == n,
                Code::VerificationFailed,
                "complete log components",
            )?;
            Ok(true)
        }
    }
}

/// The logarithmic part of the split residues' relations (module docs). `s` and `curve` are the source curve's.
pub fn logarithms(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    split: &ResidueSplitting,
    relations: &ResidueRelations,
) -> Res<Logarithms> {
    let extension = split_extension(ctx, s, split)?;
    let built = split.with_active(s, curve, s.rules.scope, &mut |t, active| {
        let mut weight = |ctx: &mut Ctx, i: usize, order: &BigInt| weight_of(ctx, t, split, relations, i, order);
        let tested = test_divisors(ctx, t, active, &relations.divisors, false, &mut weight)?;
        let sum = match tested.end {
            None => active_sum(ctx, t, &tested.components)?,
            Some(_) => t.owner.zero(),
        };
        Ok((tested.hyperelliptic, tested.components, tested.end, sum))
    })?;
    let (hyperelliptic, components, end, active) = built;
    let outcome = match end {
        Some(end) => end,
        None => {
            let native = descend(ctx, s, curve, extension.as_ref(), &active)?;
            LogOutcome::Complete { active, native }
        }
    };
    Ok(Logarithms {
        hyperelliptic,
        components,
        outcome,
    })
}

fn verify_component(
    ctx: &mut Ctx,
    t: &CurveSetting<'_>,
    active: &AlgebraicCurve,
    model: Option<&Model<'_>>,
    divisor: &Divisor,
    torsion: &ComponentTorsion,
) -> Res<()> {
    match (model, torsion) {
        (Some(m), ComponentTorsion::Hyper(h)) => verify_hyper_torsion(ctx, t, active, m, divisor, h),
        (None, ComponentTorsion::General(g)) => verify_torsion(ctx, t, active, divisor, g),
        _ => fail(Code::VerificationFailed, "log component torsion route"),
    }
}

/// Checks [`Logarithms`]: the route; each torsion decision by G12's verifiers; each argument rebuilt from its witness
/// and scaled; each weight; the obstruction's evidence; the active sum and its descent.
pub fn verify_logarithms(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    split: &ResidueSplitting,
    relations: &ResidueRelations,
    proof: &Logarithms,
) -> Res<()> {
    let extension = split_extension(ctx, s, split)?;
    let active_value = split.with_active(s, curve, s.rules.scope, &mut |t, active| {
        let mut weight = |ctx: &mut Ctx, i: usize, order: &BigInt| weight_of(ctx, t, split, relations, i, order);
        let end = match &proof.outcome {
            LogOutcome::Complete { .. } => None,
            e => Some(e),
        };
        let complete = verify_tested(
            ctx,
            t,
            active,
            &relations.divisors,
            proof.hyperelliptic,
            &proof.components,
            end,
            &mut weight,
        )?;
        match (&proof.outcome, complete) {
            (LogOutcome::Complete { active: sum, .. }, true) => {
                let expected = active_sum(ctx, t, &proof.components)?;
                demand(expected == *sum, Code::VerificationFailed, "log active derivative")?;
                Ok(Some(expected))
            }
            (LogOutcome::Complete { .. }, false) => fail(Code::VerificationFailed, "complete log components"),
            _ => Ok(None),
        }
    })?;
    if let (Some(value), LogOutcome::Complete { native, .. }) = (active_value, &proof.outcome) {
        let expected = descend(ctx, s, curve, extension.as_ref(), &value)?;
        demand(expected == *native, Code::VerificationFailed, "log native derivative")?;
    }
    Ok(())
}

/// The log terms wᵢ·log Fᵢ with Fᵢ = sᵢ⁻¹·Π gₖ^eₖ: trace-log inputs over C′ ≠ C (sᵢ⁻¹ the unit), native inputs over C
/// (Π gₖ^eₖ, the same up to the constant sᵢ).
pub fn log_inputs(
    ctx: &mut Ctx,
    extension: Option<Extension>,
    proof: &Logarithms,
) -> Res<(
    Vec<crate::alg_primitive::TraceLogInput>,
    Vec<crate::alg_primitive::NativeInput>,
)> {
    let Some(ext) = extension else {
        let terms = proof
            .components
            .iter()
            .map(|c| (c.weight.clone(), c.factors.clone()))
            .collect();
        return Ok((Vec::new(), terms));
    };
    let ext = Rc::new(ext);
    let k = ext.change.constants.top();
    let mut terms = Vec::with_capacity(proof.components.len());
    for c in &proof.components {
        terms.push(crate::alg_primitive::TraceLogInput {
            extension: ext.clone(),
            weight: c.weight.clone(),
            unit: k.inverse(ctx, &c.scale)?,
            factors: c.factors.clone(),
        });
    }
    Ok((terms, Vec::new()))
}

#[cfg(test)]
mod tests;
