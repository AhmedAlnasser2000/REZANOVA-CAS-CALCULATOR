// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (9A G2b, decisions 18, 23 and 24): Integration's own relative van Hoeij factoring of a square-free polynomial
//! over a simple number field Q(γ) (Belabas, J. Symbolic Comput. 37, 2004, with the logarithmic derivatives of Belabas,
//! van Hoeij, Klüners and Steel 2009 and the gradual feeding of Hart, van Hoeij and Novocin 2011), with a certificate a
//! checker replays without producers.
//!
//! The route, cheapest first:
//! 1. **Linear** inputs are their own factor.
//! 2. **Degree patterns** ([`crate::rel_place`]): when the degrees achievable at a few degree-one places meet only in
//!    {0, n}, the input is irreducible.
//! 3. **The knapsack** ([`crate::rel_knapsack`]) at the place with the fewest local factors, certified by its lattice
//!    stages (decision 23, one matrix per stage). It needs no precision bound for irreducibility, and it covers what
//!    patterns cannot (X⁴ + 1 over Q(√3); Φ₂₄(X − ∛2)).
//! 4. **Trager's norms** ([`crate::alg_factor`]) when the field's degree exceeds three times the input's (Belabas
//!    p. 663), and as the fallback when the knapsack reaches its precision cap: termination over number fields is not
//!    proved.
//!
//! Every route's factors are monic and their product with the leading coefficient is the input, checked exactly.
//!
//! **Towers** of several algebraic constants are factored through their primitive presentation
//! ([`crate::nf_present`]): the simple field K′ = Q(θ), the input moved there, factored, and the factors moved back by
//! the embedding E: K′ → K. The checker rebuilds K′ from its levels, which re-checks the presentation's evidence (θ's
//! characteristic polynomial and the inverse of its power matrix) and its source levels, demands those be K's own, and
//! checks E(f′) = f and E(g′ᵢ) = gᵢ; E is then a field isomorphism, so irreducibility over K′ is irreducibility over K.

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use crate::alg_embed::Embedding;
use crate::alg_factor::{Factorization, check_level, factor, verify_factorization};
use crate::algebraic::{Alg, AlgebraicField, AlgebraicTower, Irreducibility};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::nf_present::{present as present_tower, presentation_embedding, presented_value};
use crate::poly::{Poly, monic};
use crate::rational::Rational;
use crate::rel_bounds::bounds;
use crate::rel_knapsack::{Lattice, check_lattice, recombine};
use crate::rel_place::{Patterns, check_patterns, find_places, local_factorization, patterns_among};
use crate::rel_ring::{integral_polynomial, present, relation_for};

/// The distinct primes whose degree-one places are sampled for patterns and for the choice of the knapsack's place.
const PLACES: usize = 8;
/// The primes tried for them.
const PRIME_TRIES: usize = 400;

/// A factorization over a tower's field through its primitive presentation.
#[derive(Clone, Debug)]
pub struct Bridge {
    /// K′ = Q(θ): one level, admitted by its presentation's evidence over K's levels.
    pub field: AlgebraicTower<RationalField>,
    /// f′ over K′, with E(f′) = f.
    pub input: Poly<Alg<Rational>>,
    /// f′'s factorization over K′.
    pub inner: Box<NumberFieldFactorization>,
}

/// The evidence of a factorization over Q(γ).
#[derive(Clone, Debug)]
pub enum Route {
    /// A linear input.
    Linear,
    /// Irreducible by degree patterns at the listed places.
    Patterns(Patterns),
    /// The knapsack's lattice certificate of the whole factorization.
    Lattice(Box<Lattice>),
    /// Trager's factorization with its own evidence.
    Trager(Box<Factorization<RationalField>>),
    /// A tower's field, through its primitive presentation.
    Presented(Box<Bridge>),
}

/// A factorization over Q(γ): f = unit·Π factors, each monic and irreducible.
#[derive(Clone, Debug)]
pub struct NumberFieldFactorization {
    /// λ of the integral presentation θ = λ·γ.
    pub lambda: Rational,
    /// f's leading coefficient.
    pub unit: Alg<Rational>,
    /// The monic irreducible factors.
    pub factors: Vec<Poly<Alg<Rational>>>,
    /// The evidence.
    pub route: Route,
}

fn trager(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalField>,
    f: &Poly<Alg<Rational>>,
    lambda: Rational,
    unit: Alg<Rational>,
) -> Res<NumberFieldFactorization> {
    let Some(found) = factor(ctx, k.tower, k.h, f)? else {
        return fail(Code::InvalidInput, "factorization of zero");
    };
    demand(
        found.factors.iter().all(|(_, m)| *m == 1),
        Code::InvalidInput,
        "square-free input",
    )?;
    let factors = found.factors.iter().map(|(g, _)| g.clone()).collect();
    Ok(NumberFieldFactorization {
        lambda,
        unit,
        factors,
        route: Route::Trager(Box::new(found)),
    })
}

/// Factors a square-free polynomial of positive degree over the simple number field k, with its certificate.
pub fn factor_over_number_field(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalField>,
    f: &Poly<Alg<Rational>>,
) -> Res<NumberFieldFactorization> {
    ctx.producer("relative_van_hoeij")?;
    demand(k.h >= 1, Code::DomainMismatch, "number field")?;
    demand(f.degree() >= 1, Code::InvalidInput, "factorization of a constant")?;
    if k.h > 1 {
        return bridge(ctx, k, f);
    }
    let ring = k.tower.ring(k.h, "x")?;
    let unit = ring.leading(f)?;
    let presentation = present(ctx, k)?;
    let lambda = presentation.lambda.clone();
    if f.degree() == 1 {
        return Ok(NumberFieldFactorization {
            lambda,
            unit,
            factors: vec![monic(ctx, &ring, f)?],
            route: Route::Linear,
        });
    }
    let h = presentation.relation;
    let (n, d) = (f.degree() as usize, h.len() - 1);
    if 3 * n < d {
        return trager(ctx, k, f, lambda, unit);
    }
    let big = integral_polynomial(ctx, k, &lambda, f)?;
    let places = find_places(ctx, &h, &big, PLACES, PRIME_TRIES)?;
    demand(!places.is_empty(), Code::InvalidInput, "square-free input")?;
    if let Some(patterns) = patterns_among(&places, n) {
        return Ok(NumberFieldFactorization {
            lambda,
            unit,
            factors: vec![monic(ctx, &ring, f)?],
            route: Route::Patterns(patterns),
        });
    }
    let chosen = places
        .iter()
        .min_by_key(|s| s.degrees.len())
        .map_or(places[0].place, |s| s.place);
    let local = local_factorization(ctx, &big, chosen)?;
    let b = bounds(ctx, &h, &big)?;
    match recombine(ctx, k, &lambda, &h, &big, f, &local, &b)? {
        Some((factors, lattice)) => Ok(NumberFieldFactorization {
            lambda,
            unit,
            factors,
            route: Route::Lattice(Box::new(lattice)),
        }),
        None => trager(ctx, k, f, lambda, unit),
    }
}

/// The factorization over a tower's field through its primitive presentation.
fn bridge(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalField>,
    f: &Poly<Alg<Rational>>,
) -> Res<NumberFieldFactorization> {
    let p = present_tower(ctx, k.tower, k.h)?;
    let simple = p.field.top();
    let ring = p.field.ring(1, "x")?;
    let mut cs = Vec::with_capacity(f.coefficients().len());
    for c in f.coefficients() {
        cs.push(presented_value(ctx, k, &p, c)?);
    }
    let input = ring.make(ctx, cs)?;
    let inner = factor_over_number_field(ctx, &simple, &input)?;
    let e = presentation_embedding(ctx, k, &p)?;
    let back = k.tower.ring(k.h, "x")?;
    let mut factors = Vec::with_capacity(inner.factors.len());
    for g in &inner.factors {
        let mut cs = Vec::with_capacity(g.coefficients().len());
        for c in g.coefficients() {
            cs.push(e.map(ctx, &simple, k, c)?);
        }
        factors.push(back.make(ctx, cs)?);
    }
    let unit = back.leading(f)?;
    let lambda = inner.lambda.clone();
    Ok(NumberFieldFactorization {
        lambda,
        unit,
        factors,
        route: Route::Presented(Box::new(Bridge {
            field: p.field.clone(),
            input,
            inner: Box::new(inner),
        })),
    })
}

/// Checks a bridge: K′ rebuilt (its evidence re-checked) over K's own levels, E(f′) = f, f′'s factorization over K′,
/// and E(g′ᵢ) = gᵢ.
fn check_bridge(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalField>,
    f: &Poly<Alg<Rational>>,
    factors: &[Poly<Alg<Rational>>],
    b: &Bridge,
) -> Res<()> {
    let levels = b.field.levels().to_vec();
    demand(levels.len() == 1, Code::VerificationFailed, "presentation field height")?;
    let rebuilt = AlgebraicTower::with_levels(ctx, RationalField, levels, &mut check_level)?;
    let Irreducibility::Presented(evidence) = &rebuilt.levels()[0].irreducible else {
        return fail(Code::VerificationFailed, "presentation evidence");
    };
    demand(
        evidence.source.as_slice() == &k.tower.levels()[..k.h],
        Code::VerificationFailed,
        "presentation over the field",
    )?;
    let generators = k.generators(ctx)?;
    demand(
        evidence.combination.len() == generators.len(),
        Code::VerificationFailed,
        "presented combination coverage",
    )?;
    let mut theta = k.zero();
    for (c, g) in evidence.combination.iter().zip(&generators) {
        let c = k.of_integer(ctx, c)?;
        let term = k.mul(ctx, &c, g)?;
        theta = k.add(ctx, &theta, &term)?;
    }
    let simple = rebuilt.top();
    let parent = Embedding::rationals(ctx, k.h)?;
    let e = Embedding::extension(ctx, &simple, k, parent, theta)?;
    let back = k.tower.ring(k.h, "x")?;
    let moved = |ctx: &mut Ctx, g: &Poly<Alg<Rational>>| -> Res<Poly<Alg<Rational>>> {
        let mut cs = Vec::with_capacity(g.coefficients().len());
        for c in g.coefficients() {
            cs.push(e.map(ctx, &simple, k, c)?);
        }
        back.make(ctx, cs)
    };
    demand(moved(ctx, &b.input)? == *f, Code::VerificationFailed, "presented input")?;
    verify_over_number_field(ctx, &simple, &b.input, &b.inner)?;
    demand(
        b.inner.factors.len() == factors.len(),
        Code::VerificationFailed,
        "presented factor count",
    )?;
    for (g, inner) in factors.iter().zip(&b.inner.factors) {
        demand(moved(ctx, inner)? == *g, Code::VerificationFailed, "presented factor")?;
    }
    Ok(())
}

/// Checks a factorization over the simple number field k without producers.
pub fn verify_over_number_field(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalField>,
    f: &Poly<Alg<Rational>>,
    result: &NumberFieldFactorization,
) -> Res<()> {
    demand(k.h >= 1, Code::DomainMismatch, "number field")?;
    demand(f.degree() >= 1, Code::VerificationFailed, "factorization input")?;
    let ring = k.tower.ring(k.h, "x")?;
    demand(
        ring.leading(f)? == result.unit,
        Code::VerificationFailed,
        "factorization unit",
    )?;
    let mut product = ring.make(ctx, vec![result.unit.clone()])?;
    for g in &result.factors {
        demand(
            g.degree() >= 1 && ring.leading(g)? == k.one(),
            Code::VerificationFailed,
            "monic factor",
        )?;
        product = ring.mul(ctx, &product, g)?;
    }
    demand(product == *f, Code::VerificationFailed, "factors' product")?;
    if let Route::Presented(b) = &result.route {
        return check_bridge(ctx, k, f, &result.factors, b);
    }
    demand(k.h == 1, Code::VerificationFailed, "simple field route")?;
    match &result.route {
        Route::Presented(_) => fail(Code::VerificationFailed, "presented route"),
        Route::Linear => demand(
            f.degree() == 1 && result.factors.len() == 1,
            Code::VerificationFailed,
            "linear route",
        ),
        Route::Trager(found) => {
            verify_factorization(ctx, k.tower, k.h, f, found)?;
            let same = found.factors.len() == result.factors.len()
                && found.factors.iter().all(|(g, m)| *m == 1 && result.factors.contains(g));
            demand(same, Code::VerificationFailed, "Trager's factors")
        }
        Route::Patterns(patterns) => {
            demand(
                result.factors.len() == 1,
                Code::VerificationFailed,
                "one irreducible factor",
            )?;
            let h = relation_for(ctx, k, &result.lambda)?;
            let big = integral_polynomial(ctx, k, &result.lambda, f)?;
            check_patterns(ctx, &h, &big, patterns)
        }
        Route::Lattice(z) => {
            let h = relation_for(ctx, k, &result.lambda)?;
            let big = integral_polynomial(ctx, k, &result.lambda, f)?;
            let b = bounds(ctx, &h, &big)?;
            check_lattice(ctx, k, &result.lambda, &h, &big, &b, &result.factors, z)
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod families;
