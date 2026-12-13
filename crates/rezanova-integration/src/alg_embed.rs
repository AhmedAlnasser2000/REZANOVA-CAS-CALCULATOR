// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L6 (PORT4 G4): embeddings between fields of towers (port of `core/algebraic-embedding.ts`).
//!
//! An embedding is TypeScript's chain: `identity` (a field into itself), `rational` (the base into a tower's base),
//! `lift` (the parent embedding followed by the inclusion of a target's field below into it) and `extension` (a field
//! K(α) into a target, given the parent embedding of K and the image of α, checked against α's defining relation; the
//! images of α's powers are kept as the basis). The source and target are fields of towers (any towers over the same
//! base), named by height when mapping, so one embedding maps between different towers (a presentation's field into
//! the field it presents). A value maps level by level: a lift embeds the parent's image, an extension sums the
//! parent's images of the representative's coefficients against the basis.

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::algebraic::{Alg, AlgebraicBase, AlgebraicField};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;

/// The kind of a link in the chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmbeddingKind {
    /// A field into itself.
    Identity,
    /// The base into the base of a tower (TypeScript's Q into a number field's base).
    Rational,
    /// The parent, then the inclusion of the target's field below into the target.
    Lift,
    /// K(α) into the target: the parent maps K, the basis holds the images of α⁰, …, αⁿ⁻¹.
    Extension,
}

/// An embedding of a field of one tower into a field of another (or the same) tower over the same base.
#[derive(Clone, Debug, PartialEq)]
pub struct Embedding<E> {
    /// The link's kind.
    pub kind: EmbeddingKind,
    /// The source's height.
    pub source: usize,
    /// The target's height.
    pub target: usize,
    /// The parent link (none for identity and rational).
    pub parent: Option<Box<Embedding<E>>>,
    /// The images of α's powers (extension only).
    pub basis: Vec<Alg<E>>,
}

impl<E: Clone + PartialEq + core::fmt::Debug> Embedding<E> {
    /// The identity of the field of height h (TypeScript's `AlgebraicEmbedding.identity`).
    pub fn identity(h: usize) -> Embedding<E> {
        Embedding {
            kind: EmbeddingKind::Identity,
            source: h,
            target: h,
            parent: None,
            basis: Vec::new(),
        }
    }

    /// The base into the field of height h (TypeScript's `AlgebraicEmbedding.rationals`): `rational` into height 0,
    /// then one lift per level.
    pub fn rationals(ctx: &mut Ctx, h: usize) -> Res<Embedding<E>> {
        let mut out = Embedding {
            kind: EmbeddingKind::Rational,
            source: 0,
            target: 0,
            parent: None,
            basis: Vec::new(),
        };
        for t in 1..=h {
            ctx.tick(1)?;
            out = Embedding {
                kind: EmbeddingKind::Lift,
                source: 0,
                target: t,
                parent: Some(Box::new(out)),
                basis: Vec::new(),
            };
        }
        Ok(out)
    }

    /// The field of height s into the field of height t ≥ s of the same tower (TypeScript's
    /// `AlgebraicEmbedding.ancestor`): the identity when s = t, else the identity of s lifted level by level.
    pub fn ancestor(ctx: &mut Ctx, s: usize, t: usize) -> Res<Embedding<E>> {
        demand(s <= t, Code::DomainMismatch, "embedding requires actual ancestor")?;
        let mut out = Embedding::identity(s);
        for h in s + 1..=t {
            ctx.tick(1)?;
            out = Embedding {
                kind: EmbeddingKind::Lift,
                source: s,
                target: h,
                parent: Some(Box::new(out)),
                basis: Vec::new(),
            };
        }
        Ok(out)
    }

    /// K(α) = `source` (height ≥ 1) into `target`, given the parent embedding of K's field below and α's image,
    /// checked against α's defining relation (TypeScript's `AlgebraicEmbedding.extension`).
    pub fn extension<B: AlgebraicBase<E = E>>(
        ctx: &mut Ctx,
        source: &AlgebraicField<'_, B>,
        target: &AlgebraicField<'_, B>,
        parent: Embedding<E>,
        image: Alg<E>,
    ) -> Res<Embedding<E>> {
        demand(
            source.h >= 1 && parent.source == source.h - 1 && parent.target == target.h,
            Code::DomainMismatch,
            "embedding parent",
        )?;
        target.check(&image)?;
        let below = AlgebraicField {
            tower: source.tower,
            h: source.h - 1,
        };
        let m = source.modulus()?;
        let n = source.degree()?;
        ctx.allocate((n + 5) as u64)?;
        let (mut basis, mut power, mut sum) = (Vec::with_capacity(n), target.one(), target.zero());
        let zero = below.zero();
        for i in 0..=n {
            if i < n {
                basis.push(power.clone());
            }
            let c = parent.map(ctx, &below, target, m.coefficient(i).unwrap_or(&zero))?;
            let term = target.mul(ctx, &c, &power)?;
            sum = target.add(ctx, &sum, &term)?;
            power = target.mul(ctx, &power, &image)?;
        }
        demand(
            target.is_zero(&sum),
            Code::VerificationFailed,
            "embedding defining relation",
        )?;
        Ok(Embedding {
            kind: EmbeddingKind::Extension,
            source: source.h,
            target: target.h,
            parent: Some(Box::new(parent)),
            basis,
        })
    }

    /// The image of `v` from `source` (the field of height `self.source`) in `target` (height `self.target`).
    pub fn map<B: AlgebraicBase<E = E>>(
        &self,
        ctx: &mut Ctx,
        source: &AlgebraicField<'_, B>,
        target: &AlgebraicField<'_, B>,
        v: &Alg<E>,
    ) -> Res<Alg<E>> {
        ctx.tick(1)?;
        demand(
            source.h == self.source && target.h == self.target,
            Code::DomainMismatch,
            "embedding owner",
        )?;
        source.check(v)?;
        match (self.kind, &self.parent) {
            (EmbeddingKind::Identity, None) => Ok(v.clone()),
            (EmbeddingKind::Rational, None) => match v {
                Alg::Base(b) if source.h == 0 && target.h == 0 => Ok(Alg::Base(b.clone())),
                _ => fail(Code::DomainMismatch, "rational embedding source"),
            },
            (EmbeddingKind::Lift, Some(parent)) => {
                demand(target.h >= 1, Code::DomainMismatch, "embedding field")?;
                let below = AlgebraicField {
                    tower: target.tower,
                    h: target.h - 1,
                };
                let inner = parent.map(ctx, source, &below, v)?;
                target.embed(ctx, inner)
            }
            (EmbeddingKind::Extension, Some(parent)) => {
                demand(source.h >= 1, Code::DomainMismatch, "embedding field")?;
                let below = AlgebraicField {
                    tower: source.tower,
                    h: source.h - 1,
                };
                let p = source.representative(v)?;
                ctx.allocate((p.coefficients().len() + 6) as u64)?;
                let mut out = target.zero();
                for (c, b) in p.coefficients().iter().zip(&self.basis) {
                    let image = parent.map(ctx, &below, target, c)?;
                    let term = target.mul(ctx, &image, b)?;
                    out = target.add(ctx, &out, &term)?;
                }
                Ok(out)
            }
            _ => fail(Code::DomainMismatch, "embedding owner"),
        }
    }
}
