// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The relations' verifiers (PORT3 G5a; ports of `verifyLogarithmicDescent`,
//! `verifyRecursiveLogarithmicRelationsWithin`, `verifyRecursiveLogarithmicMembershipWithin` and
//! `verifyHyperexponentialResonance`). They never factor, solve, differentiate or descend again: each level's evidence
//! is checked by identities, and the levels are walked top down in a loop.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::coefficients::verify_descent;
use crate::conditions::verify_conditions;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::linear::{LinearSolution, Outcome, verify_linear_solution};
use crate::log_relations::{RadicalRelation, radical_valuations, verify_log_relations};
use crate::poly::verify_division;
use crate::quotient::verify_bezout;
use crate::rational::Rational;
use crate::tower::{Element, Kind, Tower};
use crate::tower_derivative::verify_derivative;
use crate::tower_factor::verify_tower_factorization;
use crate::tower_field::{fraction, level_ring, polynomial, value};

use super::{
    Descent, Membership, Resonance, Route, TowerRelations, constant_combination, constraints, level_factors,
    level_sources, lift_basis, lower_inputs, projected, qx, rational_values, scaled, to_qx,
};

/// The nullspace of a consistent solution.
fn nullspace<'a>(solution: &'a LinearSolution<Rational>, what: &str) -> Res<&'a [Vec<Rational>]> {
    match &solution.outcome {
        Outcome::Consistent { nullspace, .. } => Ok(nullspace),
        Outcome::Inconsistent { .. } => fail(Code::VerificationFailed, what),
    }
}

/// Checks one descent step of inputs of height h ≥ 2 (`verifyLogarithmicDescent`).
pub fn verify_descent_step(ctx: &mut Ctx, tower: &Tower, h: usize, inputs: &[Element], e: &Descent) -> Res<()> {
    demand(
        h >= 2 && h <= tower.height(),
        Code::DomainMismatch,
        "logarithmic descent level",
    )?;
    let hyper = tower.levels[h - 2].kind == Kind::Exponential;
    let r = level_ring(tower, h)?;
    let generator = r.make(ctx, vec![tower.zero(h - 1), tower.one(h - 1)])?;
    demand(
        e.factorizations.len() == inputs.len(),
        Code::VerificationFailed,
        "logarithmic descent factorization coverage",
    )?;
    let mut fractions = Vec::with_capacity(inputs.len() + e.factors.len());
    let mut distinct = Vec::new();
    for (v, f) in inputs.iter().zip(&e.factorizations) {
        let (n, d) = fraction(ctx, &r, h, v)?;
        verify_tower_factorization(ctx, tower, h - 1, d.coefficients(), f)?;
        for (cs, _) in &f.factors {
            let p = r.make(ctx, cs.clone())?;
            if !(hyper && p == generator) && !distinct.contains(&p) {
                distinct.push(p);
            }
        }
        fractions.push((n, d));
    }
    demand(
        e.factors.len() == distinct.len(),
        Code::VerificationFailed,
        "logarithmic descent normal-prime coverage",
    )?;
    for (f, p) in e.factors.iter().zip(&distinct) {
        let pv = value(ctx, &r, h, p)?;
        demand(
            f.polynomial == *p && f.derivative.input == pv,
            Code::VerificationFailed,
            "logarithmic descent factor correspondence",
        )?;
        verify_derivative(ctx, tower, h, &pv, &f.derivative)?;
        let dp = polynomial(ctx, &r, h, &f.derivative.derivative)?;
        verify_bezout(ctx, &r, p, &dp, &f.normal)?;
        let product = tower.mul(ctx, h, &f.log_derivative, &pv)?;
        demand(
            f.normal.gcd == r.one() && product == f.derivative.derivative,
            Code::VerificationFailed,
            "logarithmic descent normality/derivative",
        )?;
        let q = tower.neg(ctx, h, &f.log_derivative)?;
        fractions.push(fraction(ctx, &r, h, &q)?);
    }
    demand(
        e.quotients.len() == fractions.len() && e.divisions.len() == fractions.len() && !e.denominator.is_zero(),
        Code::VerificationFailed,
        "logarithmic descent clearing coverage",
    )?;
    let mut denominator = r.one();
    for (_, d) in &fractions {
        denominator = r.mul(ctx, &denominator, d)?;
    }
    demand(
        denominator == e.denominator,
        Code::VerificationFailed,
        "logarithmic descent common denominator",
    )?;
    for (((n, d), q), division) in fractions.iter().zip(&e.quotients).zip(&e.divisions) {
        demand(
            r.mul(ctx, d, q)? == e.denominator,
            Code::VerificationFailed,
            "logarithmic descent clearing quotient",
        )?;
        let product = r.mul(ctx, n, q)?;
        verify_division(ctx, &r, &product, &e.denominator, division)?;
    }
    let system = constraints(ctx, tower, h, &e.divisions)?;
    verify_descent(ctx, tower, h - 1, &system, &e.comparison)?;
    verify_linear_solution(ctx, &RationalField, &e.comparison.system, &e.linear)?;
    let vectors = nullspace(&e.linear, "homogeneous logarithmic descent")?;
    demand(
        e.lower.len() == vectors.len(),
        Code::VerificationFailed,
        "logarithmic descent complete basis",
    )?;
    for (lower, v) in e.lower.iter().zip(vectors) {
        demand(
            *lower == constant_combination(ctx, tower, h, &e.divisions, v)?,
            Code::VerificationFailed,
            "logarithmic descent parent mapping",
        )?;
    }
    Ok(())
}

/// Σ cᵢ·vᵢ = Σ e_j·D(f_j)/f_j for one relation of height h.
fn relation_identity(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    inputs: &[Element],
    factors: &[crate::tower_derivative::Derivative],
    b: &RadicalRelation,
) -> Res<()> {
    demand(
        b.coefficients.len() == inputs.len() && b.valuations.len() == factors.len(),
        Code::VerificationFailed,
        "recursive radical relation coverage/index",
    )?;
    let mut sum = tower.zero(h);
    for (v, c) in inputs.iter().zip(&b.coefficients) {
        if !c.is_zero() {
            let term = scaled(ctx, tower, h, c, v)?;
            sum = tower.add(ctx, h, &sum, &term)?;
        }
    }
    for (f, e) in factors.iter().zip(&b.valuations) {
        if !e.is_zero() {
            let q = tower.div(ctx, h, &f.derivative, &f.input)?;
            let term = scaled(ctx, tower, h, e, &q)?;
            sum = tower.sub(ctx, h, &sum, &term)?;
        }
    }
    demand(
        tower.is_zero(&sum),
        Code::VerificationFailed,
        "recursive factored logarithmic derivative target",
    )
}

/// Checks the relations among inputs of height h, every level (`verifyRecursiveLogarithmicRelationsWithin`).
pub fn verify_tower_relations(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    inputs: &[Element],
    e: &TowerRelations,
) -> Res<()> {
    demand(
        h >= 1 && h <= tower.height() && e.levels.len() == h,
        Code::VerificationFailed,
        "recursive logarithmic expected view/request",
    )?;
    let mut forcing = inputs.to_vec();
    for (i, level) in e.levels.iter().enumerate() {
        ctx.tick(1)?;
        let height = h - i;
        demand(
            level.inputs == forcing,
            Code::VerificationFailed,
            "recursive logarithmic input order",
        )?;
        let sources = level_sources(ctx, tower, height, &forcing)?;
        verify_conditions(ctx, tower, height, &sources, &level.conditions)?;
        let (expected_values, expected_basis): (Vec<Element>, Vec<RadicalRelation>) = match &level.route {
            Route::Rational(rational) => {
                demand(height == 1, Code::VerificationFailed, "recursive relation base route")?;
                let k = qx()?;
                let mut converted = Vec::with_capacity(forcing.len());
                for v in &forcing {
                    converted.push(to_qx(ctx, &k, v)?);
                }
                verify_log_relations(ctx, &k, &converted, rational)?;
                // Each factor's derivative is checked by dual numbers below.
                (rational_values(ctx, tower, rational)?, rational.basis.clone())
            }
            Route::Recursive(descent) => {
                demand(
                    height >= 2,
                    Code::VerificationFailed,
                    "recursive relation inductive route",
                )?;
                verify_descent_step(ctx, tower, height, &forcing, descent)?;
                let Some(parent) = e.levels.get(i + 1) else {
                    return fail(Code::VerificationFailed, "strict relation parent descent");
                };
                let hyper = tower.levels[height - 2].kind == Kind::Exponential;
                let factors = level_factors(ctx, tower, height, descent, &parent.factors)?;
                demand(
                    level.factors == factors,
                    Code::VerificationFailed,
                    "recursive factored witness correspondence",
                )?;
                let basis = lift_basis(ctx, hyper, forcing.len(), descent, &parent.basis)?;
                (factors.into_iter().map(|f| f.input).collect(), basis)
            }
        };
        demand(
            level.factors.len() == expected_values.len()
                && level
                    .factors
                    .iter()
                    .zip(&expected_values)
                    .all(|(f, v)| f.input == *v && !tower.is_zero(v)),
            Code::VerificationFailed,
            "recursive relation complete factor coverage",
        )?;
        if let Route::Rational(_) = &level.route {
            for f in &level.factors {
                verify_derivative(ctx, tower, 1, &f.input, f)?;
            }
        } else if let Route::Recursive(descent) = &level.route {
            // The new factors' derivatives (the descent's were checked with it; the level below's are embedded).
            if tower.levels[height - 2].kind == Kind::Exponential {
                let f = &level.factors[descent.factors.len()];
                verify_derivative(ctx, tower, height, &f.input, f)?;
            }
        }
        demand(
            level.basis == expected_basis,
            Code::VerificationFailed,
            "recursive relation coefficient mapping",
        )?;
        for b in &level.basis {
            relation_identity(ctx, tower, height, &forcing, &level.factors, b)?;
        }
        let system = projected(ctx, forcing.len(), &level.basis)?;
        verify_linear_solution(ctx, &RationalField, &system, &level.independence)?;
        demand(
            nullspace(&level.independence, "recursive projected relation independence")?.is_empty(),
            Code::VerificationFailed,
            "recursive projected relation independence",
        )?;
        if let Route::Recursive(descent) = &level.route {
            forcing = lower_inputs(tower, height, descent);
        }
    }
    Ok(())
}

/// The witness of a membership: the one relation with the input's coefficient made 1 (`project`).
fn project(ctx: &mut Ctx, relations: &TowerRelations) -> Res<Option<RadicalRelation>> {
    let basis = relations.basis();
    demand(
        basis.len() <= 1,
        Code::VerificationFailed,
        "recursive logarithmic membership dimension",
    )?;
    let Some(b) = basis.first() else {
        return Ok(None);
    };
    demand(
        b.coefficients.len() == 1 && !b.coefficients[0].is_zero(),
        Code::VerificationFailed,
        "recursive membership projection",
    )?;
    let inverse = b.coefficients[0].inverse(ctx)?;
    let mut valuations = Vec::with_capacity(b.valuations.len());
    for v in &b.valuations {
        valuations.push(inverse.mul(ctx, v)?);
    }
    Ok(Some(radical_valuations(ctx, &[Rational::one()], &valuations)?))
}

/// Checks a membership (`verifyRecursiveLogarithmicMembershipWithin`).
pub fn verify_membership(ctx: &mut Ctx, tower: &Tower, h: usize, input: &Element, e: &Membership) -> Res<()> {
    verify_tower_relations(ctx, tower, h, core::slice::from_ref(input), &e.relations)?;
    let witness = project(ctx, &e.relations)?;
    let radical = witness.is_some();
    let actual = witness.as_ref().is_some_and(|w| w.index == BigInt::ONE);
    demand(
        e.witness == witness && e.radical == radical && e.actual == actual,
        Code::VerificationFailed,
        "recursive logarithmic membership outcome",
    )
}

/// Checks a hyperexponential resonance at the exponential level of height h (`verifyHyperexponentialResonance`).
pub fn verify_resonance(ctx: &mut Ctx, tower: &Tower, h: usize, alpha: &Element, e: &Resonance) -> Res<()> {
    demand(
        h >= 2 && h <= tower.height() && tower.levels[h - 2].kind == Kind::Exponential,
        Code::DomainMismatch,
        "certified hyperexponential resonance",
    )?;
    let eta = tower.levels[h - 2].rule.clone();
    let Some(relations) = &e.relations else {
        let Some(exponent) = &e.exponent else {
            return fail(Code::VerificationFailed, "admission rational-resonance expected input");
        };
        let scaled = scaled(ctx, tower, h - 1, exponent, &eta)?;
        let minus = exponent.neg(ctx)?;
        let witness = radical_valuations(ctx, &[Rational::one(), minus], &[])?;
        return demand(
            e.actual && *alpha == scaled && e.witness.as_ref() == Some(&witness),
            Code::VerificationFailed,
            "complete admission rational resonance",
        );
    };
    verify_tower_relations(ctx, tower, h - 1, &[alpha.clone(), eta], relations)?;
    let basis = relations.basis();
    demand(
        basis.len() <= 1,
        Code::VerificationFailed,
        "hyperexponential resonance dimension",
    )?;
    let (exponent, witness, actual) = match basis.first() {
        None => (None, None, false),
        Some(b) => {
            demand(
                b.coefficients.len() == 2 && !b.coefficients[0].is_zero(),
                Code::VerificationFailed,
                "hyperexponential admission resonance independence",
            )?;
            let inverse = b.coefficients[0].inverse(ctx)?;
            let exponent = b.coefficients[1].mul(ctx, &inverse)?.neg(ctx)?;
            let mut valuations = Vec::with_capacity(b.valuations.len());
            for v in &b.valuations {
                valuations.push(v.mul(ctx, &inverse)?);
            }
            let minus = exponent.neg(ctx)?;
            let witness = radical_valuations(ctx, &[Rational::one(), minus], &valuations)?;
            let actual = witness.index == BigInt::ONE;
            (Some(exponent), Some(witness), actual)
        }
    };
    demand(
        e.exponent == exponent && e.witness == witness && e.actual == actual,
        Code::VerificationFailed,
        "complete hyperexponential resonance exponent",
    )
}
