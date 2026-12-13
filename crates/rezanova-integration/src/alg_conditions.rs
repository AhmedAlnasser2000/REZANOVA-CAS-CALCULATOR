// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L11 (PORT4 G8): the conditions an algebraic construction carries, and powers of its functions (ports of
//! `core/algebraic-conditions.ts` and `core/algebraic-function-power.ts`).
//!
//! A source is a value of one field of a tower over Q or Q(x) with a provenance path. Its conditions are, depth first
//! with coefficient 0 first, every Q(x) leaf's denominator (kind `denominator`, at the leaf's path `….coefficient.i…`;
//! Q's leaves carry none),
//! preceded by the value itself as a `nonzero` condition when the source asks for one; each condition's value is moved
//! into the owner by the ancestor embedding. A tower's construction sources are its levels from the top down: each
//! relation coefficient (`construction.h.coefficient.i`) and the leading coefficient (`construction.h.leading`,
//! nonzero), h the level's height as TypeScript counts it (Q has height 0, Q(x) height 1). The order and the paths
//! are TypeScript's.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_embed::Embedding;
use crate::alg_model::{qx_parts, qx_poly};
use crate::algebraic::{Alg, AlgebraicBase, AlgebraicTower, RationalFunctions};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::RationalField;
use crate::field::{Field, Ring};
use crate::rational::Rational;
use crate::tower::Element;

/// A condition's kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConditionKind {
    /// A Q(x) denominator that must not vanish.
    Denominator,
    /// A value that must not vanish.
    Nonzero,
}

/// A base the conditions run over: its height as TypeScript counts it, and its values' denominators.
pub trait ConditionBase: AlgebraicBase {
    /// TypeScript's height of the base (Q 0, Q(x) 1).
    const HEIGHT: usize;
    /// The denominator of a base value as a base value, or `None` where the base has no fractions (Q).
    fn denominator(&self, ctx: &mut Ctx, e: &Self::E) -> Res<Option<Self::E>>;
}

impl ConditionBase for RationalField {
    const HEIGHT: usize = 0;
    fn denominator(&self, _: &mut Ctx, _: &Rational) -> Res<Option<Rational>> {
        Ok(None)
    }
}

impl ConditionBase for RationalFunctions {
    const HEIGHT: usize = 1;
    fn denominator(&self, ctx: &mut Ctx, e: &Element) -> Res<Option<Element>> {
        let d = qx_parts(ctx, self, e)?.1;
        qx_poly(ctx, self, &d).map(Some)
    }
}

/// One condition (TypeScript's `AlgebraicCondition`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Condition<E> {
    /// The kind.
    pub kind: ConditionKind,
    /// The provenance path.
    pub path: String,
    /// The value, in the owner.
    pub value: Alg<E>,
}

/// A source of conditions: a value of the field of height `level` (TypeScript's `AlgebraicConditionSource`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConditionSource<E> {
    /// The value's field.
    pub level: usize,
    /// The value.
    pub value: Alg<E>,
    /// The provenance path.
    pub path: String,
    /// Whether the value itself must not vanish.
    pub nonzero: bool,
}

/// The tower's construction sources, top level first (TypeScript's `algebraicConstructionSources`).
pub fn construction_sources<B: ConditionBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
) -> Res<Vec<ConditionSource<B::E>>> {
    let mut out = Vec::new();
    for l in (1..=h).rev() {
        let level = tower.level(l)?;
        let height = l + B::HEIGHT;
        ctx.allocate(level.relation.coefficients().len() as u64 + 1)?;
        for (i, c) in level.relation.coefficients().iter().enumerate() {
            out.push(ConditionSource {
                level: l - 1,
                value: c.clone(),
                path: format!("construction.{height}.coefficient.{i}"),
                nonzero: false,
            });
        }
        out.push(ConditionSource {
            level: l - 1,
            value: level.normalization.clone(),
            path: format!("construction.{height}.leading"),
            nonzero: true,
        });
    }
    Ok(out)
}

/// The conditions of `sources` in the owner of height h (TypeScript's `algebraicConditions`).
pub fn conditions<B: ConditionBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    sources: &[ConditionSource<B::E>],
) -> Res<Vec<Condition<B::E>>> {
    let owner = tower.field(h)?;
    let base = tower.base();
    let mut out = Vec::new();
    let mut add = |ctx: &mut Ctx, kind: ConditionKind, level: usize, value: &Alg<B::E>, path: &str| -> Res<()> {
        ctx.allocate(path.len() as u64 + 4)?;
        let embedding = Embedding::ancestor(ctx, level, h)?;
        let value = embedding.map(ctx, &tower.field(level)?, &owner, value)?;
        out.push(Condition {
            kind,
            path: path.into(),
            value,
        });
        Ok(())
    };
    for s in sources {
        let field = tower.field(s.level)?;
        if s.nonzero {
            field.check(&s.value)?;
            if field.is_zero(&s.value) {
                return fail(Code::DivisionByZero, "zero algebraic evaluation argument");
            }
            add(ctx, ConditionKind::Nonzero, s.level, &s.value, &s.path)?;
        }
        let mut pending = alloc::vec![(s.level, s.value.clone(), s.path.clone())];
        while let Some((level, value, path)) = pending.pop() {
            ctx.tick(1)?;
            let f = tower.field(level)?;
            f.check(&value)?;
            if level > 0 {
                let p = f.representative(&value)?;
                for (i, c) in p.coefficients().iter().enumerate().rev() {
                    ctx.allocate(path.len() as u64 + 24)?;
                    pending.push((level - 1, c.clone(), format!("{path}.coefficient.{i}")));
                }
                continue;
            }
            let Alg::Base(e) = &value else {
                return fail(Code::DomainMismatch, "algebraic element owner");
            };
            if let Some(d) = base.denominator(ctx, e)? {
                add(ctx, ConditionKind::Denominator, 0, &Alg::Base(d), &path)?;
            }
        }
    }
    Ok(out)
}

/// Checks conditions by recomputing them (TypeScript's `verifyAlgebraicConditions`).
pub fn verify_conditions<B: ConditionBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    sources: &[ConditionSource<B::E>],
    actual: &[Condition<B::E>],
) -> Res<()> {
    let expected = conditions(ctx, tower, h, sources)?;
    demand(
        actual.len() == expected.len(),
        Code::VerificationFailed,
        "algebraic condition coverage",
    )?;
    demand(
        actual == expected.as_slice(),
        Code::VerificationFailed,
        "algebraic condition provenance",
    )
}

/// value^exponent by binary exponentiation (TypeScript's `algebraicFunctionPower`).
pub fn function_power<F: Field>(ctx: &mut Ctx, f: &F, value: &F::E, exponent: &BigInt) -> Res<F::E> {
    demand(
        !exponent.is_negative(),
        Code::InvalidInput,
        "negative algebraic function power",
    )?;
    let mut out = f.one();
    let mut base = value.clone();
    let mut n = exponent.clone();
    let two = BigInt::from(2u64);
    while !n.is_zero() {
        ctx.tick(1)?;
        if n.is_odd() {
            out = f.mul(ctx, &out, &base)?;
        }
        n = crate::integer::iquot(ctx, &n, &two)?;
        if !n.is_zero() {
            base = f.mul(ctx, &base, &base)?;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
