// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT3 G5a): the derivative of a tower element with its evidence, and its independent check (port of
//! `core/differential-derivative.ts`).
//!
//! The producer differentiates by the tower's derivation ([`Tower::derive`]: partial derivatives in the flat
//! variables). The check never differentiates: it evaluates the element in dual numbers, level by level, as TypeScript
//! does. An element of height k is a fraction of polynomials in t (the outermost generator) over the field of height
//! k − 1 ([`Tower::view`]); with each coefficient c replaced by (c, c′) and t by (t, t′), Horner's rule in the dual
//! numbers gives (n, n′) and (d, d′), and the element's dual is (n/d, n′/d − n·d′/d²). The duals are computed bottom up
//! over the distinct coefficients of every level, so nothing recurses with the tower's height.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use crate::execution::{Code, Ctx, Res, demand};
use crate::tower::{Element, Kind, Tower};

/// The derivative of an element (`DerivativeEvidence`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Derivative {
    /// The element.
    pub input: Element,
    /// Its derivative.
    pub derivative: Element,
}

/// An element and its derivative, both of one height.
type Dual = (Element, Element);

/// The distinct elements of one height, each with its view one level down once computed.
type Views = BTreeMap<Element, Option<(Vec<Element>, Vec<Element>)>>;

/// The derivative of an element of height h, with its evidence (`differentiate`). A producer.
pub fn differentiate(ctx: &mut Ctx, tower: &Tower, h: usize, a: &Element) -> Res<Derivative> {
    let derivative = tower.derive(ctx, h, a)?;
    ctx.allocate(2)?;
    Ok(Derivative {
        input: a.clone(),
        derivative,
    })
}

/// (t, t′) for the outermost generator of height k ≥ 1 (x with x′ = 1 at height 1).
fn generator(ctx: &mut Ctx, tower: &Tower, k: usize) -> Res<Dual> {
    let t = tower.generator(ctx, k)?;
    if k == 1 {
        return Ok((t, tower.one(1)));
    }
    let level = &tower.levels[k - 2];
    let rule = tower.embed(ctx, k - 1, k, &level.rule)?;
    let derivative = match level.kind {
        Kind::Logarithmic => rule,
        Kind::Exponential => tower.mul(ctx, k, &rule, &t)?,
    };
    Ok((t, derivative))
}

fn add(ctx: &mut Ctx, tower: &Tower, k: usize, u: &Dual, v: &Dual) -> Res<Dual> {
    ctx.allocate(2)?;
    Ok((tower.add(ctx, k, &u.0, &v.0)?, tower.add(ctx, k, &u.1, &v.1)?))
}

fn mul(ctx: &mut Ctx, tower: &Tower, k: usize, u: &Dual, v: &Dual) -> Res<Dual> {
    ctx.allocate(2)?;
    let value = tower.mul(ctx, k, &u.0, &v.0)?;
    let left = tower.mul(ctx, k, &u.0, &v.1)?;
    let right = tower.mul(ctx, k, &u.1, &v.0)?;
    Ok((value, tower.add(ctx, k, &left, &right)?))
}

/// Σ c_i t^i in dual numbers, the duals of the c_i (height k − 1) known.
fn horner(
    ctx: &mut Ctx,
    tower: &Tower,
    k: usize,
    t: &Dual,
    coefficients: &[Element],
    duals: &BTreeMap<Element, Dual>,
) -> Res<Dual> {
    let mut out = (tower.zero(k), tower.zero(k));
    for c in coefficients.iter().rev() {
        ctx.allocate(2)?;
        let Some((v, d)) = duals.get(c) else {
            return crate::execution::fail(Code::VerificationFailed, "dual coefficient coverage");
        };
        let lifted = (tower.embed(ctx, k - 1, k, v)?, tower.embed(ctx, k - 1, k, d)?);
        let shifted = mul(ctx, tower, k, &out, t)?;
        out = add(ctx, tower, k, &shifted, &lifted)?;
    }
    Ok(out)
}

/// The dual (a, a′) of an element of height h, evaluated without differentiating.
pub fn dual(ctx: &mut Ctx, tower: &Tower, h: usize, a: &Element) -> Res<Dual> {
    // Top down: the distinct elements of every height and their views one level down.
    let mut levels: Vec<Views> = Vec::with_capacity(h + 1);
    levels.resize_with(h + 1, BTreeMap::new);
    levels[h].insert(a.clone(), None);
    for k in (1..=h).rev() {
        let keys: Vec<Element> = levels[k].keys().cloned().collect();
        for e in keys {
            ctx.tick(1)?;
            let (n, d) = tower.view(ctx, k, &e)?;
            for c in n.iter().chain(&d) {
                levels[k - 1].entry(c.clone()).or_insert(None);
            }
            levels[k].insert(e, Some((n, d)));
        }
    }
    // Bottom up: constants have zero derivative.
    let mut duals: BTreeMap<Element, Dual> = BTreeMap::new();
    for c in levels[0].keys() {
        ctx.allocate(2)?;
        duals.insert(c.clone(), (c.clone(), tower.zero(0)));
    }
    for (k, level) in levels.iter().enumerate().skip(1) {
        let t = generator(ctx, tower, k)?;
        let mut next = BTreeMap::new();
        for (e, view) in level {
            let Some((n, d)) = view else {
                return crate::execution::fail(Code::VerificationFailed, "dual view coverage");
            };
            let (n0, n1) = horner(ctx, tower, k, &t, n, &duals)?;
            let (d0, d1) = horner(ctx, tower, k, &t, d, &duals)?;
            let inverse = tower.inverse(ctx, k, &d0)?;
            let value = tower.mul(ctx, k, &n0, &inverse)?;
            let square = tower.mul(ctx, k, &inverse, &inverse)?;
            let scaled = tower.mul(ctx, k, &d1, &square)?;
            let correction = tower.mul(ctx, k, &n0, &scaled)?;
            let direct = tower.mul(ctx, k, &n1, &inverse)?;
            ctx.allocate(2)?;
            next.insert(e.clone(), (value, tower.sub(ctx, k, &direct, &correction)?));
        }
        duals = next;
    }
    match duals.remove(a) {
        Some(d) => Ok(d),
        None => crate::execution::fail(Code::VerificationFailed, "dual coverage"),
    }
}

/// Checks a derivative by dual numbers, never differentiating (`verifyDerivative`).
pub fn verify_derivative(ctx: &mut Ctx, tower: &Tower, h: usize, a: &Element, evidence: &Derivative) -> Res<()> {
    tower.check(ctx, h, &evidence.input)?;
    tower.check(ctx, h, &evidence.derivative)?;
    demand(
        evidence.input == *a,
        Code::VerificationFailed,
        "derivative evidence input",
    )?;
    let (value, derivative) = dual(ctx, tower, h, a)?;
    demand(
        value == *a && derivative == evidence.derivative,
        Code::VerificationFailed,
        "dual-number derivative identity",
    )
}

#[cfg(test)]
mod tests;
