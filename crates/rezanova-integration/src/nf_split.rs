// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L10 (PORT4 G4): splitting fields of polynomials over a number field (port of `core/number-field-splitting.ts`).
//!
//! TypeScript's route, which fixes the answer: map the input into the current absolute field; factor it there
//! (G2b's Trager factorization, TypeScript's order); if a factor of degree above one remains, adjoin the first such
//! factor (a level checked by Trager's evidence), present the extension absolutely ([`crate::nf_present`]) and move
//! the source's embedding into the new field; else the roots are the linear factors' roots in order. The literature's
//! routes that never factor (Galois groups, modular splitting ideals, directed evaluation) give other presentations of
//! the same field: route replacements, recorded for a later owner decision.
//!
//! Known roots (PORT4 G4b1, owner decision): after the first step, the roots found so far (the linear factors' and the
//! adjoined one's, carried into the new field) are divided out before factoring, so Trager's norms are only the rest's.
//! TypeScript's answer is kept: its factors are unique, and its order is replayed as its route makes it, square-free
//! parts by increasing multiplicity, each part's factors in the order of their norms' leaves at TypeScript's shift
//! (the first s whose norm, the product of the factors' norms, is square-free), the deflated route's evidence being
//! the linear factors and the rest's Trager factorization.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_embed::Embedding;
use crate::alg_factor::{Factorization, TragerBase, extend, factor, over_the_field_below, shift_element, translate};
use crate::algebraic::{Alg, AlgebraicTower};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::mv_factor::rational_leaf_order;
use crate::nf_norm::produce_norm;
use crate::nf_present::{Presentation, characteristic_polynomial, present, presented_value};
use crate::nf_proof::{AlgebraicFactorization, FactorRoute};
use crate::poly::{Poly, PolyRing, exact_divide};
use crate::rational::Rational;
use crate::square_free::image_square_free;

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
    match split_limited(ctx, source, variable, input, None)? {
        Ok(s) => Ok(s),
        Err(_) => fail(Code::VerificationFailed, "unlimited splitting"),
    }
}

/// Where [`split_within`] stopped: the steps taken (the last the factorization over the last field, its `selected`
/// the first factor of degree above one, its extension none), that field and the source's embedding into it.
#[derive(Clone, Debug)]
pub struct Partial {
    /// The steps.
    pub steps: Vec<SplitStep>,
    /// The last field (height one).
    pub field: NumberTower,
    /// The source into it.
    pub embedding: Embedding<Rational>,
}

/// [`split`] with at most `extensions` adjoined roots (PORT4 G16): the splitting field, or where it stopped when one
/// more root would be needed.
pub fn split_within(
    ctx: &mut Ctx,
    source: &NumberTower,
    variable: &str,
    input: &Poly<Alg<Rational>>,
    extensions: usize,
) -> Res<Result<Splitting, Partial>> {
    split_limited(ctx, source, variable, input, Some(extensions))
}

fn split_limited(
    ctx: &mut Ctx,
    source: &NumberTower,
    variable: &str,
    input: &Poly<Alg<Rational>>,
    limit: Option<usize>,
) -> Res<Result<Splitting, Partial>> {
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
    let mut known: Vec<(Alg<Rational>, u64)> = Vec::new();
    loop {
        let f = field.top();
        let mut coefficients = Vec::with_capacity(input.coefficients().len());
        for c in input.coefficients() {
            coefficients.push(embedding.map(ctx, &s, &f, c)?);
        }
        let value = PolyRing::new(f, variable)?.make(ctx, coefficients)?;
        let factorization = if known.is_empty() {
            let Some(factorization) = factor(ctx, &field, 1, &value)? else {
                return fail(Code::InvalidInput, "nonzero splitting polynomial");
            };
            factorization
        } else {
            factor_known(ctx, &field, &value, &known)?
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
            return Ok(Ok(Splitting {
                steps,
                target: field,
                embedding,
                roots,
            }));
        };
        if limit.is_some_and(|l| steps.len() >= l) {
            steps.push(SplitStep {
                input: value,
                factorization,
                selected,
                extension: None,
                presentation: None,
            });
            return Ok(Err(Partial {
                steps,
                field,
                embedding,
            }));
        }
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
        // The roots known in the new field: this step's linear factors' roots and the adjoined root.
        let mut carried = Vec::new();
        for (p, m) in factorization.factors.iter().filter(|(p, _)| p.degree() == 1) {
            let root = f.neg(ctx, p.coefficient(0).unwrap_or(&f.zero()))?;
            let lifted = e.embed(ctx, root)?;
            carried.push((presented_value(ctx, &e, &presentation, &lifted)?, *m));
        }
        let adjoined = e.generator(ctx)?;
        carried.push((
            presented_value(ctx, &e, &presentation, &adjoined)?,
            factorization.factors[i].1,
        ));
        known = carried;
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

/// The input's factorization over a step's field when roots are known there: the roots' linear factors divided out,
/// the rest by Trager's route, and every factor in TypeScript's order (the deflated route).
fn factor_known(
    ctx: &mut Ctx,
    field: &NumberTower,
    input: &Poly<Alg<Rational>>,
    known: &[(Alg<Rational>, u64)],
) -> Res<Factorization<RationalField>> {
    let (k, r) = (field.top(), field.ring(1, "x")?);
    let mut rest = input.clone();
    let mut all = Vec::with_capacity(known.len());
    for (root, m) in known {
        let minus = k.neg(ctx, root)?;
        let linear = r.make(ctx, alloc::vec![minus, k.one()])?;
        for _ in 0..*m {
            rest = exact_divide(ctx, &r, &rest, &linear)?;
        }
        all.push((linear, *m));
    }
    let rest = match rest.degree() >= 1 {
        true => factor(ctx, field, 1, &rest)?,
        false => None,
    };
    if let Some(e) = &rest {
        all.extend(e.factors.iter().cloned());
    }
    let mut multiplicities: Vec<u64> = all.iter().map(|(_, m)| *m).collect();
    multiplicities.sort_unstable();
    multiplicities.dedup();
    let mut factors = Vec::with_capacity(all.len());
    for m in multiplicities {
        let members = all.iter().filter(|(_, n)| *n == m).map(|(p, _)| p.clone()).collect();
        for p in part_order(ctx, field, members)? {
            factors.push((p, m));
        }
    }
    Ok(AlgebraicFactorization {
        route: FactorRoute::Deflated,
        unit: r.leading(input)?,
        factors,
        base: None,
        components: Vec::new(),
        rest: rest.map(alloc::boxed::Box::new),
    })
}

/// The integral form of a norm (its coefficients rational).
fn integral_norm(ctx: &mut Ctx, p: &Poly<Alg<Rational>>) -> Res<Vec<BigInt>> {
    let p = rational(ctx, p)?;
    crate::factor::integral(ctx, &p)
}

/// TypeScript's order of one square-free part's factors: at its shift (the first s, s = 0 skipped when the part lies
/// over Q, whose norm, the product of the factors' norms, is square-free), the order of the norms' leaves.
fn part_order(ctx: &mut Ctx, field: &NumberTower, members: Vec<Poly<Alg<Rational>>>) -> Res<Vec<Poly<Alg<Rational>>>> {
    if members.len() <= 1 {
        return Ok(members);
    }
    let (k, r, below) = (field.top(), field.ring(1, "x")?, field.ring(0, "x")?);
    let mut part = r.one();
    for p in &members {
        part = r.mul(ctx, &part, p)?;
    }
    let mut s = u64::from(k.degree()? >= 2 && over_the_field_below(&part));
    loop {
        ctx.tick(1)?;
        let back = shift_element(ctx, &k, s as i64)?;
        let forward = k.neg(ctx, &back)?;
        let (mut norms, mut product) = (Vec::with_capacity(members.len()), below.one());
        for p in &members {
            let shifted = translate(ctx, &r, p, &forward)?;
            // The norm of x − γ is γ's characteristic polynomial; a longer factor's is Trager's resultant.
            let norm = if shifted.degree() == 1 {
                let gamma = k.neg(ctx, shifted.coefficient(0).unwrap_or(&k.zero()))?;
                let chi = characteristic_polynomial(ctx, field, 1, &gamma)?;
                below.make(ctx, chi.into_iter().map(Alg::Base).collect())?
            } else {
                produce_norm(ctx, field, 1, &shifted, &mut |c, ring, a, b| {
                    RationalField::resultant(c, ring, a, b)
                })?
                .value
            };
            product = below.mul(ctx, &product, &norm)?;
            norms.push(norm);
        }
        if !product_square_free(ctx, &below, &product, &norms)? {
            s += 1;
            continue;
        }
        let input = integral_norm(ctx, &product)?;
        let found = norms.iter().map(|n| integral_norm(ctx, n)).collect::<Res<Vec<_>>>()?;
        let mut out = Vec::with_capacity(members.len());
        for leaf in rational_leaf_order(ctx, &input, &found)? {
            let Some(j) = found.iter().position(|f| *f == leaf) else {
                return fail(Code::VerificationFailed, "norm leaf coverage");
            };
            out.push(members[j].clone());
        }
        return Ok(out);
    }
}

/// Whether a product of monic norms over Q is square-free: one prime image of the product proves it; otherwise it is
/// decided on the factors, each square-free and every two coprime (GCDs of the factors' degree, not the product's).
fn product_square_free(
    ctx: &mut Ctx,
    below: &PolyRing<crate::algebraic::AlgebraicField<'_, RationalField>>,
    product: &Poly<Alg<Rational>>,
    norms: &[Poly<Alg<Rational>>],
) -> Res<bool> {
    let image = rational(ctx, product)?;
    if image_square_free(ctx, &image)? {
        return Ok(true);
    }
    for (i, n) in norms.iter().enumerate() {
        if !norm_square_free(ctx, below, n)? {
            return Ok(false);
        }
        for m in &norms[..i] {
            let (common, _) = RationalField::gcd(ctx, below, n, m)?;
            if common != below.one() {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// A norm's coefficients over Q.
fn rational(ctx: &mut Ctx, n: &Poly<Alg<Rational>>) -> Res<Poly<Rational>> {
    let q = PolyRing::new(RationalField, "x")?;
    let mut cs = Vec::with_capacity(n.coefficients().len());
    for c in n.coefficients() {
        let Alg::Base(v) = c else {
            return fail(Code::VerificationFailed, "a norm over Q");
        };
        cs.push(v.clone());
    }
    q.make(ctx, cs)
}

/// Whether a monic norm over Q is square-free: one prime image proves it, the modular GCD with its derivative decides
/// otherwise.
fn norm_square_free(
    ctx: &mut Ctx,
    below: &PolyRing<crate::algebraic::AlgebraicField<'_, RationalField>>,
    n: &Poly<Alg<Rational>>,
) -> Res<bool> {
    let image = rational(ctx, n)?;
    if image_square_free(ctx, &image)? {
        return Ok(true);
    }
    let derivative = below.derivative(ctx, n)?;
    let (common, _) = RationalField::gcd(ctx, below, n, &derivative)?;
    Ok(common == below.one())
}

#[cfg(test)]
mod tests;
