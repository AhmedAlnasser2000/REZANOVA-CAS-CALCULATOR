// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L35 (PORT4 G13): whether ∫h dx is elementary on a curve over its exact constants (TypeScript's
//! `core/algebraic-decision.ts`, `core/algebraic-geometric-decision.ts` and `core/algebraic-lazy-decision.ts`, by
//! their results; owner decision 1 of 2026-12-12: one decision, in the lazy shape).
//!
//! - G11's pole coverage of h·dx (orders of the differential, at every candidate place).
//! - Genus zero: G11's genus-zero route (every integral on a rational curve is elementary).
//! - A pole of order ≥ 2 anywhere: G11's reduction h = g′ + r with r·dx of simple poles; when the principal parts at
//!   infinity cannot be removed, not elementary (TypeScript's infinity obstruction); else the residues of r.
//! - Simple poles only: the residues of h at the coverage's places directly (g = 0, r = h).
//! - The residues over their splitting field C′ and their rational relations (G11), then the log part (L34): a
//!   divisor that is not torsion ⇒ not elementary (Risch; Trager).
//! - ω = r − Σ wᵢ·Fᵢ′/Fᵢ in K. Zero ⇒ elementary: g + Σ wᵢ·log Fᵢ (trace-log terms over C′ ≠ C, native terms over C),
//!   checked by differentiating it back to h. Nonzero ⇒ ω·dx has no pole (its coverage) and L(0) = C, so it is not
//!   exact, and the integral is not elementary (Rosenlicht 1968; Risch 1970: with every divisor torsion, the integral
//!   is elementary iff ω = 0, for any basis and any witnesses).

extern crate alloc;

use alloc::boxed::Box;

use crate::alg_curve::{AlgebraicCurve, CurveSetting};
use crate::alg_diff_residue::{DifferentialResidues, covered_residues, differential_residues};
use crate::alg_differential::{PoleCoverage, pole_coverage, verify_pole_coverage};
use crate::alg_genus_zero::genus_zero_candidate;
use crate::alg_geometry::CurveGeometry;
use crate::alg_ideal::Orders;
use crate::alg_infinity::{DifferentialReduction, Reducer, reduce_differential, verify_differential_reduction};
use crate::alg_log_term::{LogOutcome, Logarithms, log_inputs, logarithms, split_extension, verify_logarithms};
use crate::alg_place::decompose_places;
use crate::alg_primitive::{
    Elementary, NativePrimitive, Primitive, check_elementary, check_native_elementary, native_primitive, primitive,
};
use crate::alg_residue_split::{
    ResidueRelations, ResidueSplitting, residue_relations, split_residues, verify_residue_relations,
};
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::tower::Element;

/// TypeScript's reasons.
pub const INFINITY_OBSTRUCTION: &str = "infinity-principal-part-obstruction";
/// A residue divisor of infinite order.
pub const NON_TORSION: &str = "non-torsion-residue-divisor";
/// A nonzero holomorphic remainder.
pub const HOLOMORPHIC: &str = "nonzero-holomorphic-remainder";

/// The way to the residues: the reduction (poles of order ≥ 2) or none (simple poles only).
#[derive(Clone, Debug)]
pub struct Path {
    /// G11's reduction, when h·dx has a pole of order ≥ 2.
    pub reduction: Option<Box<DifferentialReduction>>,
    /// r (h itself without a reduction).
    pub remainder: Alg<Element>,
    /// g (zero without a reduction).
    pub field_part: Alg<Element>,
    /// r's residues.
    pub residues: DifferentialResidues,
    /// Over C′.
    pub split: ResidueSplitting,
    /// Their relations.
    pub relations: ResidueRelations,
    /// The log part.
    pub logarithms: Logarithms,
}

/// An elementary answer, by its constant field.
#[derive(Clone, Debug)]
pub enum Answer {
    /// Over C′ ≠ C (trace-log terms), or genus zero.
    Trace(Elementary<Primitive>),
    /// Over C (native terms).
    Native(Elementary<NativePrimitive>),
}

/// The decision (module docs).
#[derive(Clone, Debug)]
pub enum Decision {
    /// Genus zero: G11's route.
    GenusZero(Box<Elementary<Primitive>>),
    /// The reduction leaves principal parts at infinity.
    Infinity(Box<DifferentialReduction>),
    /// A residue divisor is not torsion.
    NonTorsion(Box<Path>),
    /// ω ≠ 0: its pole coverage (no pole).
    Holomorphic(Box<Path>, Alg<Element>, Box<PoleCoverage>),
    /// ω = 0.
    Elementary(Box<Path>, Box<Answer>),
}

/// The decision with its pole coverage.
#[derive(Clone, Debug)]
pub struct AlgebraicDecision {
    /// h·dx's pole coverage.
    pub coverage: PoleCoverage,
    /// The decision.
    pub decision: Decision,
}

impl AlgebraicDecision {
    /// TypeScript's kind and reason.
    pub fn kind(&self) -> (&'static str, Option<&'static str>) {
        match &self.decision {
            Decision::GenusZero(_) | Decision::Elementary(..) => ("elementary", None),
            Decision::Infinity(_) => ("non-elementary", Some(INFINITY_OBSTRUCTION)),
            Decision::NonTorsion(_) => ("non-elementary", Some(NON_TORSION)),
            Decision::Holomorphic(..) => ("non-elementary", Some(HOLOMORPHIC)),
        }
    }
}

fn orders(curve: &AlgebraicCurve) -> Orders<'_> {
    Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    }
}

fn reduced_residues(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    remainder: &Alg<Element>,
) -> Res<DifferentialResidues> {
    let u = s.chart.ring.x(ctx)?;
    let infinity = decompose_places(ctx, s, orders(curve), &u, true)?;
    differential_residues(ctx, s, curve, &infinity, remainder)
}

fn repeated_pole(coverage: &PoleCoverage) -> bool {
    coverage.entries.iter().any(|e| e.order.is_some_and(|o| o < -1))
}

/// The residues and their remainder: (reduction, g, r, residues), or the reduction that stops at infinity.
fn residues_of(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    reducer: &Reducer,
    coverage: &PoleCoverage,
    input: &Alg<Element>,
) -> Res<Result<Path0, DifferentialReduction>> {
    if !repeated_pole(coverage) {
        let residues = covered_residues(ctx, s, curve, coverage)?;
        return Ok(Ok(Path0 {
            reduction: None,
            field_part: s.owner.zero(),
            remainder: input.clone(),
            residues,
        }));
    }
    let reduction = reduce_differential(ctx, s, curve, reducer, input)?;
    let (Some(g), Some(r)) = (reduction.field_part.clone(), reduction.remainder.clone()) else {
        return Ok(Err(reduction));
    };
    let residues = reduced_residues(ctx, s, curve, &r)?;
    Ok(Ok(Path0 {
        reduction: Some(Box::new(reduction)),
        field_part: g,
        remainder: r,
        residues,
    }))
}

struct Path0 {
    reduction: Option<Box<DifferentialReduction>>,
    field_part: Alg<Element>,
    remainder: Alg<Element>,
    residues: DifferentialResidues,
}

fn answer(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    input: &Alg<Element>,
    path: &Path,
) -> Res<Answer> {
    let extension = split_extension(ctx, s, &path.split)?;
    let (trace, native) = log_inputs(ctx, extension, &path.logarithms)?;
    let base = primitive(ctx, s, curve, &path.field_part, &trace)?;
    if trace.is_empty() {
        let p = native_primitive(ctx, s, base, &native)?;
        return Ok(Answer::Native(check_native_elementary(ctx, s, curve, input, p)?));
    }
    Ok(Answer::Trace(check_elementary(ctx, s, curve, input, base)?))
}

/// ∫h dx: elementary or not (module docs). `geometry` and `reducer` are the curve's.
pub fn decide(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    geometry: &CurveGeometry,
    reducer: &Reducer,
    input: &Alg<Element>,
) -> Res<AlgebraicDecision> {
    let coverage = pole_coverage(ctx, s, curve, &geometry.canonical, input)?;
    if geometry.canonical.genus == 0 {
        let Some(e) = genus_zero_candidate(ctx, s, curve, &geometry.canonical, reducer, input)? else {
            return fail(
                Code::VerificationFailed,
                "complete genus-zero integration applicability",
            );
        };
        return Ok(AlgebraicDecision {
            coverage,
            decision: Decision::GenusZero(Box::new(e)),
        });
    }
    let p0 = match residues_of(ctx, s, curve, reducer, &coverage, input)? {
        Ok(p) => p,
        Err(reduction) => {
            return Ok(AlgebraicDecision {
                coverage,
                decision: Decision::Infinity(Box::new(reduction)),
            });
        }
    };
    let split = split_residues(ctx, s, curve, s.rules.scope, &p0.residues)?;
    let relations = split.with_active(s, curve, s.rules.scope, &mut |t, _| residue_relations(ctx, t, &split))?;
    let logs = logarithms(ctx, s, curve, &split, &relations)?;
    let native = match &logs.outcome {
        LogOutcome::Complete { native, .. } => Some(native.clone()),
        _ => None,
    };
    let path = Box::new(Path {
        reduction: p0.reduction,
        remainder: p0.remainder,
        field_part: p0.field_part,
        residues: p0.residues,
        split,
        relations,
        logarithms: logs,
    });
    let Some(native) = native else {
        return Ok(AlgebraicDecision {
            coverage,
            decision: Decision::NonTorsion(path),
        });
    };
    let omega = s.owner.sub(ctx, &path.remainder, &native)?;
    let decision = if s.owner.is_zero(&omega) {
        let a = answer(ctx, s, curve, input, &path)?;
        Decision::Elementary(path, Box::new(a))
    } else {
        let holomorphic = pole_coverage(ctx, s, curve, &geometry.canonical, &omega)?;
        demand(
            holomorphic.entries.iter().all(|e| e.order.is_some_and(|o| o >= 0)),
            Code::VerificationFailed,
            "remainder after the logarithms holomorphic",
        )?;
        Decision::Holomorphic(path, omega, Box::new(holomorphic))
    };
    Ok(AlgebraicDecision { coverage, decision })
}

fn verify_path(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    reducer: &Reducer,
    coverage: &PoleCoverage,
    input: &Alg<Element>,
    path: &Path,
) -> Res<()> {
    demand(
        path.reduction.is_some() == repeated_pole(coverage),
        Code::VerificationFailed,
        "decision route by the pole orders",
    )?;
    match &path.reduction {
        Some(r) => {
            verify_differential_reduction(ctx, s, curve, reducer, input, r)?;
            demand(
                r.field_part.as_ref() == Some(&path.field_part) && r.remainder.as_ref() == Some(&path.remainder),
                Code::VerificationFailed,
                "decision reduction parts",
            )?;
        }
        None => demand(
            s.owner.is_zero(&path.field_part) && path.remainder == *input,
            Code::VerificationFailed,
            "decision simple-pole parts",
        )?,
    }
    let residues = match &path.reduction {
        Some(_) => reduced_residues(ctx, s, curve, &path.remainder)?,
        None => covered_residues(ctx, s, curve, coverage)?,
    };
    demand(
        residues.polynomial == path.residues.polynomial
            && residues.entries.len() == path.residues.entries.len()
            && residues
                .entries
                .iter()
                .zip(&path.residues.entries)
                .all(|(a, b)| a.value == b.value && a.minimal == b.minimal),
        Code::VerificationFailed,
        "decision residues",
    )?;
    let split = split_residues(ctx, s, curve, s.rules.scope, &path.residues)?;
    demand(
        split.indices == path.split.indices && split.values == path.split.values,
        Code::VerificationFailed,
        "decision split residues",
    )?;
    verify_residue_relations(ctx, &path.split, &path.relations)?;
    verify_logarithms(ctx, s, curve, &path.split, &path.relations, &path.logarithms)
}

/// Checks an [`AlgebraicDecision`]: the coverage and route; each step by its verifier (the reduction, the residues
/// recomputed, their relations, the log part); an elementary answer by its derivative; a holomorphic remainder
/// recomputed with its coverage.
pub fn verify_decision(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    geometry: &CurveGeometry,
    reducer: &Reducer,
    input: &Alg<Element>,
    proof: &AlgebraicDecision,
) -> Res<()> {
    verify_pole_coverage(ctx, s, curve, &geometry.canonical, input, &proof.coverage)?;
    let genus_zero = geometry.canonical.genus == 0;
    demand(
        genus_zero == matches!(proof.decision, Decision::GenusZero(_)),
        Code::VerificationFailed,
        "decision genus-zero route",
    )?;
    match &proof.decision {
        Decision::GenusZero(e) => {
            demand(e.input == *input, Code::VerificationFailed, "genus-zero input")?;
            check_elementary(ctx, s, curve, input, e.primitive.clone()).map(|_| ())
        }
        Decision::Infinity(r) => {
            demand(
                repeated_pole(&proof.coverage) && !r.reduced(),
                Code::VerificationFailed,
                "decision infinity obstruction",
            )?;
            verify_differential_reduction(ctx, s, curve, reducer, input, r)
        }
        Decision::NonTorsion(path) => {
            verify_path(ctx, s, curve, reducer, &proof.coverage, input, path)?;
            demand(
                !path.logarithms.complete(),
                Code::VerificationFailed,
                "decision non-torsion obstruction",
            )
        }
        Decision::Holomorphic(path, omega, holomorphic) => {
            verify_path(ctx, s, curve, reducer, &proof.coverage, input, path)?;
            let LogOutcome::Complete { native, .. } = &path.logarithms.outcome else {
                return fail(Code::VerificationFailed, "decision complete logarithms");
            };
            let expected = s.owner.sub(ctx, &path.remainder, native)?;
            demand(
                expected == *omega && !s.owner.is_zero(omega),
                Code::VerificationFailed,
                "decision nonzero remainder",
            )?;
            verify_pole_coverage(ctx, s, curve, &geometry.canonical, omega, holomorphic)?;
            demand(
                holomorphic.entries.iter().all(|e| e.order.is_some_and(|o| o >= 0))
                    && geometry.global_functions.dimension == 1,
                Code::VerificationFailed,
                "decision holomorphic remainder and constants",
            )
        }
        Decision::Elementary(path, answer) => {
            verify_path(ctx, s, curve, reducer, &proof.coverage, input, path)?;
            let LogOutcome::Complete { native, .. } = &path.logarithms.outcome else {
                return fail(Code::VerificationFailed, "decision complete logarithms");
            };
            demand(
                path.remainder == *native,
                Code::VerificationFailed,
                "decision zero remainder",
            )?;
            match &**answer {
                Answer::Trace(e) => check_elementary(ctx, s, curve, input, e.primitive.clone()).map(|_| ()),
                Answer::Native(e) => check_native_elementary(ctx, s, curve, input, e.primitive.clone()).map(|_| ()),
            }
        }
    }
}

/// The answer's field part and log terms' count (the parity summary).
pub fn summary(proof: &AlgebraicDecision) -> Option<(Alg<Element>, usize)> {
    match &proof.decision {
        Decision::GenusZero(e) => Some((e.primitive.field_part.clone(), e.primitive.terms.len())),
        Decision::Elementary(_, a) => Some(match &**a {
            Answer::Trace(e) => (e.primitive.field_part.clone(), e.primitive.terms.len()),
            Answer::Native(e) => (
                e.primitive.base.field_part.clone(),
                e.primitive.base.terms.len() + e.primitive.terms.len(),
            ),
        }),
        _ => None,
    }
}

#[cfg(test)]
pub(crate) mod tests;
