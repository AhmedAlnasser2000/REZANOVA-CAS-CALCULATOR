//! L10 (PORT4 G4): splitting fields of polynomials over a number field (port of `core/number-field-splitting.ts`).
//!
//! TypeScript's route, which fixes the answer: map the input into the current absolute field; factor it there
//! (G2b's Trager factorization, TypeScript's order); if a factor of degree above one remains, adjoin the first such
//! factor (a level checked by Trager's evidence), present the extension absolutely ([`crate::nf_present`]) and move
//! the source's embedding into the new field; else the roots are the linear factors' roots in order. The literature's
//! routes that never factor (Galois groups, modular splitting ideals, directed evaluation) give other presentations of
//! the same field: route replacements, recorded for a later owner decision.

use alloc::vec::Vec;

use crate::alg_embed::Embedding;
use crate::alg_factor::{Factorization, extend, factor};
use crate::algebraic::{Alg, AlgebraicTower};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::nf_present::{Presentation, present, presented_value};
use crate::poly::{Poly, PolyRing};
use crate::rational::Rational;

/// A number-field tower over Q.
pub type NumberTower = AlgebraicTower<RationalField>;

/// One step (TypeScript's `NumberFieldSplitStep`).
#[derive(Clone, Debug)]
pub struct SplitStep {
    /// The input over the step's field.
    pub input: Poly<Alg<Rational>>,
    /// Its factorization there.
    pub factorization: Factorization<RationalField>,
    /// The first factor of degree above one (TypeScript's −1 is `None`).
    pub selected: Option<usize>,
    /// The step's field extended by the selected factor.
    pub extension: Option<NumberTower>,
    /// The extension's absolute presentation.
    pub presentation: Option<Presentation<RationalField>>,
}

/// A splitting field (TypeScript's `NumberFieldSplitting`).
#[derive(Clone, Debug)]
pub struct Splitting {
    /// The steps.
    pub steps: Vec<SplitStep>,
    /// The splitting field (height one).
    pub target: NumberTower,
    /// The source into the target.
    pub embedding: Embedding<Rational>,
    /// The input's roots in the target, in factor order.
    pub roots: Vec<Alg<Rational>>,
}

/// The splitting field of a nonzero polynomial in `variable` over the absolute number field `source` (height one;
/// TypeScript's `splitNumberFieldPolynomialWithin`).
pub fn split(ctx: &mut Ctx, source: &NumberTower, variable: &str, input: &Poly<Alg<Rational>>) -> Res<Splitting> {
    ctx.producer("split")?;
    demand(
        source.height() == 1,
        Code::DomainMismatch,
        "splitting absolute number-field source",
    )?;
    let s = source.top();
    for c in input.coefficients() {
        s.check(c)?;
    }
    demand(!input.is_zero(), Code::InvalidInput, "nonzero splitting polynomial")?;
    let (mut steps, mut field, mut embedding) = (Vec::new(), source.clone(), Embedding::identity(1));
    loop {
        let f = field.top();
        let mut coefficients = Vec::with_capacity(input.coefficients().len());
        for c in input.coefficients() {
            coefficients.push(embedding.map(ctx, &s, &f, c)?);
        }
        let value = PolyRing::new(f, variable)?.make(ctx, coefficients)?;
        let Some(factorization) = factor(ctx, &field, 1, &value)? else {
            return fail(Code::InvalidInput, "nonzero splitting polynomial");
        };
        ctx.allocate(6)?;
        let selected = factorization.factors.iter().position(|(p, _)| p.degree() > 1);
        let Some(i) = selected else {
            let mut roots = Vec::with_capacity(factorization.factors.len());
            for (p, _) in &factorization.factors {
                demand(
                    p.degree() == 1,
                    Code::VerificationFailed,
                    "splitting terminal root coverage",
                )?;
                roots.push(f.neg(ctx, p.coefficient(0).unwrap_or(&f.zero()))?);
            }
            steps.push(SplitStep {
                input: value,
                factorization,
                selected: None,
                extension: None,
                presentation: None,
            });
            return Ok(Splitting {
                steps,
                target: field,
                embedding,
                roots,
            });
        };
        let mut extension = field.clone();
        extend(ctx, &mut extension, variable, factorization.factors[i].0.clone())?;
        let presentation = present(ctx, &extension, 2)?;
        let e = extension.top();
        let generator = s.generator(ctx)?;
        let image = embedding.map(ctx, &s, &f, &generator)?;
        let lifted = e.embed(ctx, image)?;
        let image = presented_value(ctx, &e, &presentation, &lifted)?;
        let parent = Embedding::rationals(ctx, 1)?;
        let next = Embedding::extension(ctx, &s, &presentation.field.top(), parent, image)?;
        let target = presentation.field.clone();
        steps.push(SplitStep {
            input: value,
            factorization,
            selected,
            extension: Some(extension),
            presentation: Some(presentation),
        });
        field = target;
        embedding = next;
    }
}

#[cfg(test)]
mod tests;
