// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The admission verifiers (PORT3 G5a; ports of `verifyRecursiveAdmissionEvidenceWithin` and
//! `verifyStructuredAdmissionEvidenceWithin`): the argument's derivative by dual numbers, the criterion (limited
//! integration, membership, or the structure theorem's system) by its evidence, and the conditions rebuilt.

use alloc::vec::Vec;

use crate::coefficients::verify_descent;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::RationalField;
use crate::linear::{Outcome, verify_linear_solution};
use crate::tower_derivative::verify_derivative;
use crate::tower_rde::native_combination;
use crate::tower_rde_check::verify_limited;
use crate::tower_relations::verify_membership;

use super::{
    CertifiedTower, Construction, RecursiveAdmission, StructuredAdmission, admission_conditions, eta, level_value,
    structured_system, validate,
};

const FAIL: Code = Code::VerificationFailed;

/// η from the stated derivative, checked by dual numbers.
fn checked_eta(
    ctx: &mut Ctx,
    parent: &CertifiedTower,
    c: &Construction,
    d: Option<&crate::tower_derivative::Derivative>,
) -> Res<crate::tower::Element> {
    let (tower, h) = (parent.tower(), parent.height());
    if let Some(d) = d {
        verify_derivative(ctx, tower, h, c.argument(), d)?;
    }
    eta(ctx, tower, h, c, d)
}

/// Checks a recursive admission's evidence over `parent` (`verifyRecursiveAdmissionEvidenceWithin`).
pub fn verify_recursive_admission(
    ctx: &mut Ctx,
    parent: &CertifiedTower,
    c: &Construction,
    e: &RecursiveAdmission,
) -> Res<()> {
    validate(ctx, parent, c)?;
    demand(e.construction == *c, FAIL, "admission complete expected construction")?;
    let eta = checked_eta(ctx, parent, c, e.derivative.as_ref())?;
    demand(e.rate == eta, FAIL, "admission exact native derivation")?;
    let (tower, h) = (parent.tower(), parent.height());
    let admitted = match (&e.primitive, &e.hyperexponential, c.is_hyper()) {
        (None, Some(m), true) => {
            verify_membership(ctx, tower, h, &eta, m)?;
            !m.radical
        }
        (Some(l), None, false) => {
            verify_limited(ctx, tower, h, &eta, &[], l)?;
            l.family.is_none()
        }
        _ => return fail(FAIL, "admission criterion coverage"),
    };
    demand(
        e.admitted == admitted,
        FAIL,
        "complete constant-preserving admission outcome",
    )?;
    let expected = admission_conditions(ctx, parent, c, &eta)?;
    crate::restrictions::verify(ctx, &expected, &e.conditions, |a, b| {
        demand(a == b, FAIL, "recursive retained restriction")
    })
}

/// Checks a structured admission's evidence over `parent` (`verifyStructuredAdmissionEvidenceWithin`).
pub fn verify_structured_admission(
    ctx: &mut Ctx,
    parent: &CertifiedTower,
    c: &Construction,
    e: &StructuredAdmission,
) -> Res<()> {
    demand(
        matches!(c, Construction::Logarithm(_) | Construction::Exponential(_)),
        Code::InvalidInput,
        "tagged construction descriptor",
    )?;
    validate(ctx, parent, c)?;
    demand(e.construction == *c, FAIL, "complete tagged construction binding")?;
    let eta = checked_eta(ctx, parent, c, Some(&e.derivative))?;
    demand(e.rate == eta, FAIL, "tagged exact native derivation")?;
    let (tower, h) = (parent.tower(), parent.height());
    let system = structured_system(ctx, parent, c, &eta)?;
    verify_descent(ctx, tower, h, &system, &e.comparison)?;
    verify_linear_solution(ctx, &RationalField, &e.comparison.system, &e.linear)?;
    let particular = match &e.linear.outcome {
        Outcome::Consistent { particular, .. } => Some(particular),
        Outcome::Inconsistent { .. } => None,
    };
    demand(
        e.particular.as_ref() == particular && e.admitted == particular.is_none(),
        FAIL,
        "complete structure-admission outcome",
    )?;
    match (particular, &e.additive, &e.membership) {
        (None, None, None) => {}
        (Some(p), Some(v), None) if matches!(c, Construction::Logarithm(_)) => {
            let values = (0..tower.levels.len())
                .map(|i| level_value(ctx, parent, i))
                .collect::<Res<Vec<_>>>()?;
            let expected = native_combination(ctx, tower, h, &values, p)?;
            demand(v.input == expected, FAIL, "additive structure witness coverage")?;
            verify_derivative(ctx, tower, h, &expected, v)?;
            demand(v.derivative == eta, FAIL, "independent additive dependence identity")?;
        }
        (Some(_), None, Some(m)) if matches!(c, Construction::Exponential(_)) => {
            verify_membership(ctx, tower, h, &eta, m)?;
            demand(
                m.radical && m.witness.is_some(),
                FAIL,
                "structure relation and complete valuations disagree",
            )?;
        }
        _ => return fail(FAIL, "structure admission witness coverage"),
    }
    let sources_conditions = admission_conditions(ctx, parent, c, &eta)?;
    crate::restrictions::verify(ctx, &sources_conditions, &e.conditions, |a, b| {
        demand(a == b, FAIL, "recursive retained restriction")
    })
}
