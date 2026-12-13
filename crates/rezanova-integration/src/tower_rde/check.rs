// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The verifiers of the tower RDE's non-recursive pieces (PORT3 G5a; ports of `verifyRecursiveWeakNormalization`,
//! `verifyRecursiveDenominatorBound`, `verifyRecursivePolynomialEquation` and `verifyRecursiveRdePair`). They never
//! factor, differentiate or solve: factorizations, derivatives, divisions, valuations and resonances are checked by
//! their evidence, and the gauge, the primes, the bounds and the transformed equation are recomputed from it.

use alloc::vec::Vec;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::poly::{Poly, verify_division};
use crate::quotient::verify_bezout;
use crate::tower::{Element, Kind, Tower};
use crate::tower_derivative::{Derivative, verify_derivative};
use crate::tower_factor::verify_tower_factorization;
use crate::tower_field::{fraction, level_ring, polynomial, value};
use crate::tower_poles::{verify_fraction_valuation, verify_normal_pole_resonance};
use crate::tower_relations::verify_resonance;

use super::{
    DenominatorBound, PoleKind, PolynomialEquation, RdePair, WeakNormalization, checked_level, factors_of, gauge,
    generator, native_combination, pole_bound, prime_power, special_alpha,
};

const FAIL: Code = Code::VerificationFailed;

/// Checks a weak normalization (`verifyRecursiveWeakNormalization`).
pub fn verify_normalization(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    a: &Element,
    forcing: &[Element],
    e: &WeakNormalization,
) -> Res<()> {
    checked_level(tower, h)?;
    let r = level_ring(tower, h)?;
    let hyper = tower.levels[h - 2].kind == Kind::Exponential;
    let t = generator(ctx, &r)?;
    let (_, d) = fraction(ctx, &r, h, a)?;
    verify_tower_factorization(ctx, tower, h - 1, d.coefficients(), &e.factorization)?;
    let primes: Vec<Poly<Element>> = factors_of(ctx, &r, &e.factorization)?
        .into_iter()
        .filter(|p| !(hyper && *p == t))
        .collect();
    demand(
        primes.len() == e.poles.len() && forcing.len() == e.forcing.len(),
        FAIL,
        "normalization complete pole/forcing coverage",
    )?;
    for (p, pole) in primes.iter().zip(&e.poles) {
        demand(pole.factor == *p, FAIL, "normalization prime correspondence")?;
        verify_fraction_valuation(ctx, &r, h, a, p, &pole.valuation)?;
        match (&pole.resonance, pole.valuation.order == Some(-1)) {
            (Some(res), true) => verify_normal_pole_resonance(ctx, tower, h, a, p, res)?,
            (None, false) => {}
            _ => return fail(FAIL, "normalization simple-pole resonance coverage"),
        }
    }
    demand(gauge(ctx, &r, h, &e.poles)? == e.gauge, FAIL, "normalization gauge")?;
    verify_derivative(ctx, tower, h, &e.gauge, &e.derivative)?;
    let log = tower.div(ctx, h, &e.derivative.derivative, &e.gauge)?;
    demand(
        tower.sub(ctx, h, a, &log)? == e.coefficient,
        FAIL,
        "normalized coefficient",
    )?;
    for (f, g) in forcing.iter().zip(&e.forcing) {
        demand(tower.mul(ctx, h, &e.gauge, f)? == *g, FAIL, "normalized forcing")?;
    }
    Ok(())
}

/// Checks a universal denominator (`verifyRecursiveDenominatorBound`).
pub fn verify_denominator_bound(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    a: &Element,
    forcing: &[Element],
    e: &DenominatorBound,
) -> Res<()> {
    checked_level(tower, h)?;
    let r = level_ring(tower, h)?;
    let hyper = tower.levels[h - 2].kind == Kind::Exponential;
    let t = generator(ctx, &r)?;
    demand(
        e.factorizations.len() == forcing.len() + 1,
        FAIL,
        "complete denominator factorization coverage",
    )?;
    let mut primes: Vec<Poly<Element>> = Vec::new();
    for (v, f) in core::iter::once(a).chain(forcing).zip(&e.factorizations) {
        let (_, d) = fraction(ctx, &r, h, v)?;
        verify_tower_factorization(ctx, tower, h - 1, d.coefficients(), f)?;
        for p in factors_of(ctx, &r, f)? {
            if !primes.contains(&p) {
                primes.push(p);
            }
        }
    }
    if hyper && !primes.contains(&t) {
        primes.push(t.clone());
    }
    demand(
        primes.len() == e.poles.len(),
        FAIL,
        "complete denominator prime coverage",
    )?;
    let mut denominator = r.one();
    for (p, pole) in primes.iter().zip(&e.poles) {
        ctx.tick(1)?;
        let special = hyper && *p == t;
        let kind = if special { PoleKind::Special } else { PoleKind::Normal };
        demand(
            pole.factor == *p && pole.kind == kind && pole.forcing.len() == forcing.len(),
            FAIL,
            "denominator factor classification",
        )?;
        verify_fraction_valuation(ctx, &r, h, a, p, &pole.coefficient)?;
        for (f, v) in forcing.iter().zip(&pole.forcing) {
            verify_fraction_valuation(ctx, &r, h, f, p, v)?;
        }
        if special {
            demand(
                pole.normal.is_none() && pole.residue.is_none(),
                FAIL,
                "special generator coverage",
            )?;
            match (&pole.special, pole.coefficient.order == Some(0)) {
                (Some(res), true) => {
                    let alpha = special_alpha(ctx, tower, h, &pole.coefficient)?;
                    verify_resonance(ctx, tower, h, &alpha, res)?;
                }
                (None, false) => {}
                _ => return fail(FAIL, "special pole resonance coverage"),
            }
        } else {
            let Some((derivative, normal)) = &pole.normal else {
                return fail(FAIL, "normal pole evidence");
            };
            demand(pole.special.is_none(), FAIL, "normal pole evidence")?;
            let pv = value(ctx, &r, h, p)?;
            verify_derivative(ctx, tower, h, &pv, derivative)?;
            let dp = polynomial(ctx, &r, h, &derivative.derivative)?;
            verify_bezout(ctx, &r, p, &dp, normal)?;
            demand(normal.gcd == r.one(), FAIL, "complete normal factor classification")?;
            match (&pole.residue, pole.coefficient.order == Some(-1)) {
                (Some(res), true) => verify_normal_pole_resonance(ctx, tower, h, a, p, res)?,
                (None, false) => {}
                _ => return fail(FAIL, "normal pole resonance coverage"),
            }
        }
        demand(pole.bound == pole_bound(ctx, pole)?, FAIL, "universal pole bound")?;
        if pole.bound > 0 {
            let power = prime_power(ctx, &r, p, pole.bound)?;
            denominator = r.mul(ctx, &denominator, &power)?;
        }
    }
    demand(denominator == e.denominator, FAIL, "complete universal denominator")
}

/// Checks the polynomial equation for P = U·y (`verifyRecursivePolynomialEquation`).
pub fn verify_polynomial_equation(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    a: &Element,
    forcing: &[Element],
    u: &Poly<Element>,
    e: &PolynomialEquation,
) -> Res<()> {
    checked_level(tower, h)?;
    let r = level_ring(tower, h)?;
    let mut fractions = Vec::with_capacity(forcing.len() + 1);
    for v in core::iter::once(a).chain(forcing) {
        fractions.push(fraction(ctx, &r, h, v)?);
    }
    let mut common = r.one();
    for (_, d) in &fractions {
        common = r.mul(ctx, &common, d)?;
    }
    demand(
        e.quotients.len() == fractions.len() && e.c.len() == forcing.len() && common == e.common,
        FAIL,
        "complete polynomial equation clearing",
    )?;
    let mut ns = Vec::with_capacity(fractions.len());
    for ((n, d), q) in fractions.iter().zip(&e.quotients) {
        verify_division(ctx, &r, &e.common, d, q)?;
        demand(q.remainder.is_zero(), FAIL, "exact equation clearing quotient")?;
        ns.push(r.mul(ctx, n, &q.quotient)?);
    }
    let uv = value(ctx, &r, h, u)?;
    verify_derivative(ctx, tower, h, &uv, &e.derivative)?;
    let du = polynomial(ctx, &r, h, &e.derivative.derivative)?;
    let left = r.mul(ctx, &ns[0], u)?;
    let right = r.mul(ctx, &e.common, &du)?;
    demand(
        e.a == r.mul(ctx, &e.common, u)? && e.b == r.sub(ctx, &left, &right)?,
        FAIL,
        "invertible polynomial solution transformation",
    )?;
    let u2 = r.mul(ctx, u, u)?;
    for (n, c) in ns[1..].iter().zip(&e.c) {
        demand(r.mul(ctx, n, &u2)? == *c, FAIL, "polynomial forcing transformation")?;
    }
    Ok(())
}

/// Checks a family member by dual numbers and its equation y′ + a·y = initial + Σ c_j·f_j (`verifyRecursiveRdePair`).
pub fn verify_rde_pair(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    a: &Element,
    initial: &Element,
    forcing: &[Element],
    pair: &RdePair,
) -> Res<()> {
    demand(
        pair.coefficients.len() == forcing.len(),
        FAIL,
        "paired recursive RDE parameter coverage",
    )?;
    let evidence = Derivative {
        input: pair.value.clone(),
        derivative: pair.derivative.clone(),
    };
    verify_derivative(ctx, tower, h, &pair.value, &evidence)?;
    let ay = tower.mul(ctx, h, a, &pair.value)?;
    let left = tower.add(ctx, h, &pair.derivative, &ay)?;
    let combination = native_combination(ctx, tower, h, forcing, &pair.coefficients)?;
    let right = tower.add(ctx, h, initial, &combination)?;
    demand(left == right, FAIL, "independent paired recursive RDE identity")
}
