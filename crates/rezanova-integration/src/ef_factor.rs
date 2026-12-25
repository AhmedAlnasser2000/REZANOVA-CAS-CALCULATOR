// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (9A G2c, decisions 19, 25 and 26): efactor over a field with algebraic levels over the symbolic constants
//! (Javadi–Monagan, ISSAC 2009, Algorithm 3), with a certificate the checker replays without producers.
//!
//! The producer presents K over Q(c) ([`crate::ef_point`]), samples good points, lifts the best point's seeds and
//! recombines ([`crate::ef_lift`]). The certificate:
//! - **The product:** f = unit·Π gᵢ over K, exactly.
//! - **The presentation:** K′ = Q(c)[T]/χ rebuilt from its levels, which re-checks its evidence (θ's characteristic
//!   polynomial and the inverse A⁻¹ of its power matrix) and demands its source levels be K's own; then E: K′ → K, θ ↦
//!   Σ combination·generators, maps f′ to f. E is a field isomorphism (E⁻¹ applies A⁻¹ to tensor coordinates), so
//!   irreducibility over K′ is irreducibility over K.
//! - **Irreducibility, by the good-point theorem** (P2 of spec §13, checked): at a point c₀ where χ's coefficients and
//!   the coordinates are defined, χ(c₀, T) is irreducible over Q (L's level, rebuilt) and the image keeps its degree,
//!   every factorization over K′ maps to one over L with the same degrees. So:
//!   - **count:** one point whose image has exactly as many G2b-certified irreducible factors as there are gᵢ proves
//!     each gᵢ irreducible;
//!   - **patterns** (certificate (b), [`crate::ef_patterns`]): for each gᵢ, good points and degree-one places of K′
//!     at which no degree in 1..deg gᵢ − 1 is reachable in every image's factor degrees (one point with an
//!     irreducible image is the special case).
//!
//! When efactor cannot conclude (no good point, the precision cap, too many seeds to recombine), the caller uses
//! Trager's norms.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_embed::Embedding;
use crate::alg_factor::check_level;
use crate::algebraic::{Alg, AlgebraicField, AlgebraicTower, Irreducibility};
use crate::ef_lift::lift;
use crate::ef_patterns::{PlaceEvidence, excludes_every_proper_degree, find_places, place_degrees};
use crate::ef_point::{Prepared, image_at, point_field, prepare, refusal, sample};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::nf_present::power_coordinates;
use crate::poly::{Poly, monic};
use crate::rel_factor::{NumberFieldFactorization, verify_over_number_field};
use crate::symbolic_constants::SymbolicConstants;
use crate::tower::Element;

type P = Poly<Alg<Element>>;

/// A good point's evidence: c₀, L and G2b's certified factorization of the image (recomputed by the checker).
#[derive(Clone, Debug)]
pub struct PointEvidence {
    /// c₀.
    pub point: Vec<BigInt>,
    /// L = Q[T]/χ(c₀, T), its relation certified irreducible over Q by its level.
    pub field: AlgebraicTower<RationalField>,
    /// G2b's factorization of the image over L.
    pub factorization: NumberFieldFactorization,
}

/// One factor's degree patterns: good points (G2b's factorization of its image over L) and degree-one places of K′.
#[derive(Clone, Debug)]
pub struct FactorPatterns {
    /// The good points.
    pub points: Vec<PointEvidence>,
    /// The places.
    pub places: Vec<PlaceEvidence>,
}

/// How the factors are proved irreducible.
#[derive(Clone, Debug)]
pub enum Proof {
    /// One point whose image has as many irreducible factors as there are factors.
    Count(PointEvidence),
    /// For each factor, points and places that leave no proper degree reachable.
    Patterns(Vec<FactorPatterns>),
}

/// Places sought for a pattern proof, and the attempts allowed.
const PLACES: usize = 6;
/// Attempts for [`PLACES`].
const PLACE_TRIES: usize = 24;

#[cfg(test)]
extern crate std;

#[cfg(test)]
std::thread_local! {
    /// Patterns switched off, to measure their gain (tests only, per test thread).
    pub(crate) static NO_PATTERNS: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// efactor's certificate.
#[derive(Clone, Debug)]
pub struct Efactor {
    /// K′ = Q(c)[T]/χ, one level admitted by its presentation's evidence over K's levels.
    pub field: AlgebraicTower<SymbolicConstants>,
    /// f′ over K′, with E(f′) = f.
    pub input: P,
    /// The irreducibility proof.
    pub proof: Proof,
}

/// A factorization over K by efactor: f = unit·Π factors, each monic and irreducible.
#[derive(Clone, Debug)]
pub struct EfFactorization {
    /// f's leading coefficient.
    pub unit: Alg<Element>,
    /// The monic irreducible factors over K.
    pub factors: Vec<P>,
    /// The certificate.
    pub certificate: Efactor,
}

/// A point where the image of g (over K, through its θ-coordinates) is irreducible over L (the per-factor proof);
/// `None` when none is found among the tries.
fn irreducible_point(
    ctx: &mut Ctx,
    field: &AlgebraicField<'_, SymbolicConstants>,
    prepared: &Prepared,
    g: &P,
    k: usize,
) -> Res<Option<PointEvidence>> {
    let mut coordinates = Vec::with_capacity(g.coefficients().len());
    for a in g.coefficients() {
        coordinates.push(power_coordinates(ctx, field, &prepared.presentation, a)?);
    }
    for i in 0..crate::ef_point::POINT_TRIES {
        let c0 = crate::ef_point::candidate(i, k);
        let Some(field) = point_field(ctx, &prepared.chi, &c0)? else {
            continue;
        };
        let l = field.top();
        let Some(image) = image_at(ctx, &l, &coordinates, &c0)? else {
            continue;
        };
        if image.degree() != g.degree() {
            continue;
        }
        let factorization = match crate::rel_factor::factor_over_number_field(ctx, &l, &image) {
            Ok(f) => f,
            Err(e) if refusal(&e.code) => continue,
            Err(e) => return Err(e),
        };
        if factorization.factors.len() == 1 {
            return Ok(Some(PointEvidence {
                point: c0,
                field: field.clone(),
                factorization,
            }));
        }
    }
    Ok(None)
}

/// efactor's factorization of a square-free f of positive degree over the field of height h ≥ 1 of a tower over the
/// symbolic constants; `None` when efactor cannot conclude (the caller then uses Trager's norms).
pub fn efactor(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<SymbolicConstants>,
    h: usize,
    f: &P,
) -> Res<Option<EfFactorization>> {
    ctx.producer("efactor")?;
    demand(h >= 1 && f.degree() >= 1, Code::InvalidInput, "efactor input")?;
    let k_constants = tower.base().symbols();
    let k = tower.field(h)?;
    let ring = tower.ring(h, "x")?;
    let unit = ring.leading(f)?;
    let prepared = prepare(ctx, tower, h, f)?;
    #[cfg(test)]
    let patterns_on = !NO_PATTERNS.with(core::cell::Cell::get);
    #[cfg(not(test))]
    let patterns_on = true;
    let n = prepared.input.degree() as usize;
    let lead = prepared.coordinates.last().cloned().unwrap_or_default();
    let places = if patterns_on && n >= 2 {
        find_places(
            ctx,
            &prepared.chi,
            &lead,
            &prepared.coordinates,
            k_constants,
            PLACES,
            PLACE_TRIES,
        )?
    } else {
        Vec::new()
    };
    let mut seen: Vec<Vec<usize>> = places.iter().map(|(_, d)| d.clone()).collect();
    let certificate = |proof: Proof| Efactor {
        field: prepared.presentation.field.clone(),
        input: prepared.input.clone(),
        proof,
    };
    if n >= 2 && !places.is_empty() && excludes_every_proper_degree(&seen, n) {
        let g = monic(ctx, &ring, f)?;
        let patterns = FactorPatterns {
            points: Vec::new(),
            places: places.into_iter().map(|(p, _)| p).collect(),
        };
        return Ok(Some(EfFactorization {
            unit,
            factors: alloc::vec![g],
            certificate: certificate(Proof::Patterns(alloc::vec![patterns])),
        }));
    }
    let points = sample(ctx, &prepared, k_constants)?;
    if patterns_on && points.len() > 1 && points[0].factorization.factors.len() > 1 {
        for p in &points {
            seen.push(p.factorization.factors.iter().map(|g| g.degree() as usize).collect());
        }
        if excludes_every_proper_degree(&seen, n) {
            let g = monic(ctx, &ring, f)?;
            let patterns = FactorPatterns {
                points: points.into_iter().map(evidence).collect(),
                places: places.into_iter().map(|(p, _)| p).collect(),
            };
            return Ok(Some(EfFactorization {
                unit,
                factors: alloc::vec![g],
                certificate: certificate(Proof::Patterns(alloc::vec![patterns])),
            }));
        }
    }
    let Some(best) = points.into_iter().next() else {
        return Ok(None);
    };
    let (factors, proof) = if best.factorization.factors.len() == 1 {
        let g = monic(ctx, &ring, f)?;
        (alloc::vec![g], Proof::Count(evidence(best)))
    } else {
        let Some(found) = lift(ctx, &prepared, &best, &k, f)? else {
            return Ok(None);
        };
        if found.len() == best.factorization.factors.len() {
            (found, Proof::Count(evidence(best)))
        } else {
            let mut each = Vec::with_capacity(found.len());
            for g in &found {
                let mut coordinates = Vec::with_capacity(g.coefficients().len());
                for a in g.coefficients() {
                    coordinates.push(power_coordinates(ctx, &k, &prepared.presentation, a)?);
                }
                let d = g.degree() as usize;
                let at_places = if patterns_on && d >= 2 {
                    find_places(
                        ctx,
                        &prepared.chi,
                        &lead,
                        &coordinates,
                        k_constants,
                        PLACES,
                        PLACE_TRIES,
                    )?
                } else {
                    Vec::new()
                };
                let degrees: Vec<Vec<usize>> = at_places.iter().map(|(_, x)| x.clone()).collect();
                if d < 2 || (!at_places.is_empty() && excludes_every_proper_degree(&degrees, d)) {
                    each.push(FactorPatterns {
                        points: Vec::new(),
                        places: at_places.into_iter().map(|(p, _)| p).collect(),
                    });
                    continue;
                }
                let Some(e) = irreducible_point(ctx, &k, &prepared, g, k_constants)? else {
                    return Ok(None);
                };
                each.push(FactorPatterns {
                    points: alloc::vec![e],
                    places: Vec::new(),
                });
            }
            (found, Proof::Patterns(each))
        }
    };
    Ok(Some(EfFactorization {
        unit,
        factors,
        certificate: certificate(proof),
    }))
}

fn evidence(p: crate::ef_point::Point) -> PointEvidence {
    PointEvidence {
        point: p.point,
        field: p.field,
        factorization: p.factorization,
    }
}

/// Checks one point's evidence for a polynomial over K′ given by θ-coordinates: L rebuilt (its relation's
/// irreducibility over Q re-checked) equal to χ(c₀, T), the image defined with its degree, G2b's factorization of it
/// replayed; returns its factors' degrees.
fn check_point(
    ctx: &mut Ctx,
    chi: &[Element],
    coordinates: &[Vec<Element>],
    degree: isize,
    e: &PointEvidence,
) -> Res<Vec<usize>> {
    let levels = e.field.levels().to_vec();
    demand(levels.len() == 1, Code::VerificationFailed, "point field height")?;
    let rebuilt = AlgebraicTower::with_levels(ctx, RationalField, levels, &mut check_level)?;
    let l = rebuilt.top();
    let mut relation = Vec::with_capacity(chi.len());
    for c in chi {
        let Some(v) = crate::ef_point::value_at(ctx, c, &e.point)? else {
            return fail(Code::VerificationFailed, "point outside the presentation");
        };
        relation.push(Alg::Base(v));
    }
    let expected = rebuilt.ring(0, "g")?.make(ctx, relation)?;
    demand(
        rebuilt.levels()[0].modulus == expected,
        Code::VerificationFailed,
        "point field relation",
    )?;
    let Some(image) = image_at(ctx, &l, coordinates, &e.point)? else {
        return fail(Code::VerificationFailed, "point outside the coordinates");
    };
    demand(image.degree() == degree, Code::VerificationFailed, "image degree")?;
    verify_over_number_field(ctx, &l, &image, &e.factorization)?;
    Ok(e.factorization.factors.iter().map(|g| g.degree() as usize).collect())
}

/// Checks an efactor factorization of f over the field k (height ≥ 1, over the symbolic constants) without producers.
pub fn verify_efactor(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, SymbolicConstants>,
    f: &P,
    result: &EfFactorization,
) -> Res<()> {
    let ring = k.tower.ring(k.h, "x")?;
    demand(
        f.degree() >= 1 && ring.leading(f)? == result.unit,
        Code::VerificationFailed,
        "efactor unit",
    )?;
    let mut product = ring.make(ctx, alloc::vec![result.unit.clone()])?;
    for g in &result.factors {
        demand(
            g.degree() >= 1 && ring.leading(g)? == k.one(),
            Code::VerificationFailed,
            "monic factor",
        )?;
        product = ring.mul(ctx, &product, g)?;
    }
    demand(product == *f, Code::VerificationFailed, "factors' product")?;
    let z = &result.certificate;
    let levels = z.field.levels().to_vec();
    demand(levels.len() == 1, Code::VerificationFailed, "presentation height")?;
    let rebuilt = AlgebraicTower::with_levels(ctx, k.tower.base().clone(), levels, &mut check_level)?;
    let Irreducibility::Presented(presented) = &rebuilt.levels()[0].irreducible else {
        return fail(Code::VerificationFailed, "presentation evidence");
    };
    demand(
        presented.source.as_slice() == &k.tower.levels()[..k.h],
        Code::VerificationFailed,
        "presentation over the field",
    )?;
    let generators = k.generators(ctx)?;
    demand(
        presented.combination.len() == generators.len(),
        Code::VerificationFailed,
        "presented combination coverage",
    )?;
    let mut theta = k.zero();
    for (c, g) in presented.combination.iter().zip(&generators) {
        let c = k.of_integer(ctx, c)?;
        let t = k.mul(ctx, &c, g)?;
        theta = k.add(ctx, &theta, &t)?;
    }
    let kp = rebuilt.top();
    let parent = Embedding::rationals(ctx, k.h)?;
    let e = Embedding::extension(ctx, &kp, k, parent, theta)?;
    let moved = |ctx: &mut Ctx, g: &P| -> Res<P> {
        let mut cs = Vec::with_capacity(g.coefficients().len());
        for c in g.coefficients() {
            cs.push(e.map(ctx, &kp, k, c)?);
        }
        ring.make(ctx, cs)
    };
    demand(moved(ctx, &z.input)? == *f, Code::VerificationFailed, "presented input")?;
    let mut chi = Vec::new();
    for a in rebuilt.levels()[0].modulus.coefficients() {
        match a {
            Alg::Base(c) => chi.push(c.clone()),
            Alg::Ext(_) => return fail(Code::VerificationFailed, "presentation over the constants"),
        }
    }
    match &z.proof {
        Proof::Count(evidence) => {
            let cs = z
                .input
                .coefficients()
                .iter()
                .map(|a| kp.coordinates(ctx, a))
                .collect::<Res<Vec<_>>>()?;
            let n = check_point(ctx, &chi, &cs, z.input.degree(), evidence)?.len();
            demand(
                n == result.factors.len(),
                Code::VerificationFailed,
                "factor count at the point",
            )
        }
        Proof::Patterns(each) => {
            demand(
                each.len() == result.factors.len(),
                Code::VerificationFailed,
                "patterns per factor",
            )?;
            let lead = match z.input.coefficients().last() {
                Some(a) => kp.coordinates(ctx, a)?,
                None => return fail(Code::VerificationFailed, "presented input"),
            };
            for (g, patterns) in result.factors.iter().zip(each) {
                // E⁻¹(g)'s θ-coordinates: A⁻¹ (checked with the presentation) applied to tensor coordinates.
                let mut cs = Vec::with_capacity(g.coefficients().len());
                for a in g.coefficients() {
                    let vector = k.coordinates(ctx, a)?;
                    let mut row_out = Vec::with_capacity(presented.inverse.len());
                    for row in &presented.inverse {
                        let mut sum = k.tower.base().zero();
                        for (x, y) in row.iter().zip(&vector) {
                            let t = k.tower.base().mul(ctx, x, y)?;
                            sum = k.tower.base().add(ctx, &sum, &t)?;
                        }
                        row_out.push(sum);
                    }
                    cs.push(row_out);
                }
                let mut seen = Vec::with_capacity(patterns.points.len() + patterns.places.len());
                for evidence in &patterns.points {
                    seen.push(check_point(ctx, &chi, &cs, g.degree(), evidence)?);
                }
                for place in &patterns.places {
                    match place_degrees(ctx, &chi, &lead, &cs, place)? {
                        Some(degrees) => seen.push(degrees),
                        None => return fail(Code::VerificationFailed, "pattern place conditions"),
                    }
                }
                let d = g.degree() as usize;
                demand(
                    d == 1 || (!seen.is_empty() && excludes_every_proper_degree(&seen, d)),
                    Code::VerificationFailed,
                    "degree patterns",
                )?;
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests;
