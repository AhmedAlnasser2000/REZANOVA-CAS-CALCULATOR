// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! 9A G2c (spec §13 item 7, decisions 23, 24 and 31): G2b's and G2c's certificates as proof trees.
//!
//! - G2b's factorization over a number field, with all five routes: linear, degree patterns, the lattice certificate,
//!   Trager's norms, and a tower's field through its presentation.
//! - A presented level, a primitive presentation's one level: its source is the reader's own tower, so it is not
//!   repeated.
//! - efactor's certificate, with its good points and places.
//! - The engine's entry over the symbolic constants: Yun's decomposition and each part's certificate.
//!
//! Readers rebuild fields with their admissions checked as levels are added (as [`super::alg_wire::read_levels`]
//! does); everything else is checked by the verifiers, which never trust the producer.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use crate::alg_factor::check_level;
use crate::algebraic::{AlgebraicTower, Irreducibility, Presented};
use crate::ef_factor::{EfFactorization, Efactor, FactorPatterns, PointEvidence, Proof};
use crate::ef_patterns::PlaceEvidence;
use crate::ef_route::{ConstantsFactorization, PartEvidence};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::RationalField;
use crate::finite::PrimeField;
use crate::poly::{Poly, PolyRing};
use crate::rel_factor::{Bridge, NumberFieldFactorization, Route};
use crate::rel_knapsack::{Lattice, Step};
use crate::rel_lift::Level;
use crate::rel_place::{LocalFactorization, Patterns, Place};
use crate::sc_coprime::SquareFreeDecomposition;
use crate::square_free::SquareFreeFactor;
use crate::symbolic_constants::SymbolicConstants;

use super::alg_wire::{
    Wire, alg, coprime_witness, factorization, kpoly, matrix, read_alg, read_coprime_witness, read_factorization,
    read_kpoly, read_levels, read_matrix, tower,
};
use super::decode::{self as d, BAD, each, items, natural, optional, size, tagged, text};
use super::encode::{self as e, N, list, null, num};

// ---------------------------------------------------------------------------------------------------------------
// Presented levels.

/// A tower of one presented level: variable, relation, combination, inverse (the source levels are the reader's).
pub fn presented_level<B: Wire>(field: &AlgebraicTower<B>) -> Res<N> {
    let [level] = field.levels() else {
        return fail(Code::Unsupported, "a presentation of one level");
    };
    let Irreducibility::Presented(p) = &level.irreducible else {
        return fail(Code::Unsupported, "a presented level");
    };
    Ok(list(alloc::vec![
        e::text(&level.variable),
        kpoly::<B>(&level.relation),
        e::ints(&p.combination),
        matrix(&p.inverse, |v| B::base_node(v)),
    ]))
}

/// Reads a presented level over the field of height h of `source`, its evidence checked as the level is added.
pub fn read_presented<B: Wire>(ctx: &mut Ctx, source: &AlgebraicTower<B>, h: usize, n: &N) -> Res<AlgebraicTower<B>> {
    const WHAT: &str = "a presented level";
    let x = items(n, 4, WHAT)?;
    demand(h >= 1 && h <= source.height(), BAD, WHAT)?;
    let variable = String::from(text(&x[0], WHAT)?);
    let relation = read_kpoly(ctx, source, 0, &x[1])?;
    let combination = d::integers(&x[2], WHAT)?;
    let inverse = read_matrix(&x[3], |v| source.base().read_value(ctx, v))?;
    let presented = Presented {
        source: source.levels()[..h].to_vec(),
        combination,
        inverse,
    };
    let mut field = AlgebraicTower::new(source.base().clone());
    field.extend_presented(ctx, &variable, relation, presented, &mut check_level)?;
    Ok(field)
}

// ---------------------------------------------------------------------------------------------------------------
// G2b.

fn integers_matrix(m: &[Vec<rezanova_bigint::BigInt>]) -> N {
    matrix(m, |v| e::int(v.clone()))
}

fn read_integers_matrix(n: &N, what: &str) -> Res<Vec<Vec<rezanova_bigint::BigInt>>> {
    read_matrix(n, |v| d::integer(v, what))
}

fn place(p: &Place) -> N {
    list(alloc::vec![num(p.prime), num(p.root)])
}

fn read_place(n: &N) -> Res<Place> {
    let x = items(n, 2, "a place")?;
    Ok(Place {
        prime: natural(&x[0], "a place")?,
        root: natural(&x[1], "a place")?,
    })
}

fn modular(p: &Poly<u64>) -> N {
    list(p.coefficients().iter().map(|&c| num(c)).collect())
}

fn lattice(l: &Lattice) -> N {
    let levels = l
        .levels
        .iter()
        .map(|v| {
            list(alloc::vec![
                num(v.precision),
                e::int(v.root.clone()),
                integers_matrix(&v.lifted),
                integers_matrix(&v.basis),
                integers_matrix(&v.backward),
                integers_matrix(&v.scaled_inverse),
            ])
        })
        .collect();
    let steps = l
        .steps
        .iter()
        .map(|s| {
            list(alloc::vec![
                num(s.level as u64),
                num(s.coefficient as u64),
                num(s.coordinate as u64),
                num(s.low),
                num(s.high),
                integers_matrix(&s.reduced),
                integers_matrix(&s.backward),
                num(s.kept as u64),
            ])
        })
        .collect();
    list(alloc::vec![
        list(alloc::vec![
            place(&l.local.place),
            list(l.local.factors.iter().map(modular).collect())
        ]),
        list(levels),
        list(steps),
        list(l.subsets.iter().map(|s| e::nums(s)).collect()),
    ])
}

fn read_lattice(ctx: &mut Ctx, n: &N) -> Res<Lattice> {
    const WHAT: &str = "a lattice certificate";
    let x = items(n, 4, WHAT)?;
    let local = items(&x[0], 2, WHAT)?;
    let place = read_place(&local[0])?;
    demand(place.prime >= 2, BAD, WHAT)?;
    let ring = PolyRing::new(PrimeField::proven(place.prime), "x")?;
    let factors = each(&local[1], WHAT, |p| {
        let cs = d::naturals(p, WHAT)?;
        demand(cs.iter().all(|&c| c < place.prime), BAD, WHAT)?;
        ring.make(ctx, cs)
    })?;
    let levels = each(&x[1], WHAT, |v| {
        let y = items(v, 6, WHAT)?;
        Ok(Level {
            precision: natural(&y[0], WHAT)?,
            root: d::integer(&y[1], WHAT)?,
            lifted: read_integers_matrix(&y[2], WHAT)?,
            basis: read_integers_matrix(&y[3], WHAT)?,
            backward: read_integers_matrix(&y[4], WHAT)?,
            scaled_inverse: read_integers_matrix(&y[5], WHAT)?,
        })
    })?;
    let steps = each(&x[2], WHAT, |s| {
        let y = items(s, 8, WHAT)?;
        Ok(Step {
            level: size(&y[0], WHAT)?,
            coefficient: size(&y[1], WHAT)?,
            coordinate: size(&y[2], WHAT)?,
            low: natural(&y[3], WHAT)?,
            high: natural(&y[4], WHAT)?,
            reduced: read_integers_matrix(&y[5], WHAT)?,
            backward: read_integers_matrix(&y[6], WHAT)?,
            kept: size(&y[7], WHAT)?,
        })
    })?;
    let subsets = each(&x[3], WHAT, |s| d::sizes(s, WHAT))?;
    Ok(Lattice {
        local: LocalFactorization { place, factors },
        levels,
        steps,
        subsets,
    })
}

/// G2b's factorization over a number field: λ, the unit, the factors and the route.
pub fn number_field_factorization(f: &NumberFieldFactorization) -> Res<N> {
    let route = match &f.route {
        Route::Linear => e::text("linear"),
        Route::Patterns(p) => list(alloc::vec![
            e::text("patterns"),
            list(p.places.iter().map(place).collect())
        ]),
        Route::Lattice(l) => list(alloc::vec![e::text("lattice"), lattice(l)]),
        Route::Trager(t) => list(alloc::vec![e::text("trager"), factorization::<RationalField>(t)]),
        Route::Presented(b) => list(alloc::vec![
            e::text("presented"),
            presented_level::<RationalField>(&b.field)?,
            kpoly::<RationalField>(&b.input),
            number_field_factorization(&b.inner)?,
        ]),
    };
    Ok(list(alloc::vec![
        e::rational(&f.lambda),
        alg::<RationalField>(&f.unit),
        list(f.factors.iter().map(kpoly::<RationalField>).collect()),
        route,
    ]))
}

/// Reads G2b's factorization of a polynomial over the field of height h of `t`.
pub fn read_number_field_factorization(
    ctx: &mut Ctx,
    t: &AlgebraicTower<RationalField>,
    h: usize,
    n: &N,
) -> Res<NumberFieldFactorization> {
    const WHAT: &str = "a factorization over a number field";
    let x = items(n, 4, WHAT)?;
    let route = if text(&x[3], WHAT).ok() == Some("linear") {
        Route::Linear
    } else {
        let (tag, r) = tagged(&x[3], WHAT)?;
        match (tag, r.len()) {
            ("patterns", 1) => Route::Patterns(Patterns {
                places: each(&r[0], WHAT, read_place)?,
            }),
            ("lattice", 1) => Route::Lattice(Box::new(read_lattice(ctx, &r[0])?)),
            ("trager", 1) => Route::Trager(Box::new(read_factorization::<RationalField>(ctx, t, h, &r[0])?)),
            ("presented", 3) => {
                let field = read_presented::<RationalField>(ctx, t, h, &r[0])?;
                let input = read_kpoly(ctx, &field, 1, &r[1])?;
                let inner = read_number_field_factorization(ctx, &field, 1, &r[2])?;
                Route::Presented(Box::new(Bridge {
                    field,
                    input,
                    inner: Box::new(inner),
                }))
            }
            _ => return fail(BAD, WHAT),
        }
    };
    Ok(NumberFieldFactorization {
        lambda: d::rational(&x[0], WHAT)?,
        unit: read_alg(ctx, t, h, &x[1])?,
        factors: each(&x[2], WHAT, |p| read_kpoly(ctx, t, h, p))?,
        route,
    })
}

// ---------------------------------------------------------------------------------------------------------------
// G2c.

fn point(p: &PointEvidence) -> Res<N> {
    Ok(list(alloc::vec![
        e::ints(&p.point),
        tower::<RationalField>(&p.field)?,
        number_field_factorization(&p.factorization)?,
    ]))
}

fn read_point(ctx: &mut Ctx, n: &N) -> Res<PointEvidence> {
    const WHAT: &str = "a good point";
    let x = items(n, 3, WHAT)?;
    let mut field = AlgebraicTower::new(RationalField);
    read_levels(ctx, &mut field, &x[1])?;
    demand(field.height() == 1, BAD, WHAT)?;
    let factorization = read_number_field_factorization(ctx, &field, 1, &x[2])?;
    Ok(PointEvidence {
        point: d::integers(&x[0], WHAT)?,
        field,
        factorization,
    })
}

fn place_evidence(p: &PlaceEvidence) -> N {
    list(alloc::vec![e::ints(&p.point), num(p.prime), num(p.root)])
}

fn read_place_evidence(n: &N) -> Res<PlaceEvidence> {
    const WHAT: &str = "a place of K";
    let x = items(n, 3, WHAT)?;
    Ok(PlaceEvidence {
        point: d::integers(&x[0], WHAT)?,
        prime: natural(&x[1], WHAT)?,
        root: natural(&x[2], WHAT)?,
    })
}

/// efactor's factorization with its certificate: the unit, the factors over K, the presented field, f′ over it, and the
/// irreducibility proof.
pub fn efactor_factorization(f: &EfFactorization) -> Res<N> {
    let z = &f.certificate;
    let proof = match &z.proof {
        Proof::Count(p) => list(alloc::vec![e::text("count"), point(p)?]),
        Proof::Patterns(each) => {
            let mut out = Vec::with_capacity(each.len());
            for p in each {
                let points = p.points.iter().map(point).collect::<Res<Vec<N>>>()?;
                out.push(list(alloc::vec![
                    list(points),
                    list(p.places.iter().map(place_evidence).collect())
                ]));
            }
            list(alloc::vec![e::text("patterns"), list(out)])
        }
    };
    Ok(list(alloc::vec![
        alg::<SymbolicConstants>(&f.unit),
        list(f.factors.iter().map(kpoly::<SymbolicConstants>).collect()),
        presented_level::<SymbolicConstants>(&z.field)?,
        kpoly::<SymbolicConstants>(&z.input),
        proof,
    ]))
}

/// Reads efactor's factorization of a polynomial over the field of height h of `t`.
pub fn read_efactor_factorization(
    ctx: &mut Ctx,
    t: &AlgebraicTower<SymbolicConstants>,
    h: usize,
    n: &N,
) -> Res<EfFactorization> {
    const WHAT: &str = "an efactor factorization";
    let x = items(n, 5, WHAT)?;
    let field = read_presented::<SymbolicConstants>(ctx, t, h, &x[2])?;
    let input = read_kpoly(ctx, &field, 1, &x[3])?;
    let (tag, r) = tagged(&x[4], WHAT)?;
    let proof = match (tag, r.len()) {
        ("count", 1) => Proof::Count(read_point(ctx, &r[0])?),
        ("patterns", 1) => Proof::Patterns(each(&r[0], WHAT, |p| {
            let y = items(p, 2, WHAT)?;
            Ok(FactorPatterns {
                points: each(&y[0], WHAT, |q| read_point(ctx, q))?,
                places: each(&y[1], WHAT, read_place_evidence)?,
            })
        })?),
        _ => return fail(BAD, WHAT),
    };
    Ok(EfFactorization {
        unit: read_alg(ctx, t, h, &x[0])?,
        factors: each(&x[1], WHAT, |p| read_kpoly(ctx, t, h, p))?,
        certificate: Efactor { field, input, proof },
    })
}

/// The entry's factorization over the constants: the unit, the factors with multiplicities, Yun's decomposition, and
/// each part's certificate.
pub fn constants_factorization(f: &ConstantsFactorization) -> Res<N> {
    let s = &f.square_free;
    let square_free = list(alloc::vec![
        alg::<SymbolicConstants>(&s.scalar),
        list(
            s.factors
                .iter()
                .map(|p| list(alloc::vec![kpoly::<SymbolicConstants>(&p.factor), num(p.multiplicity)]))
                .collect()
        ),
        s.witness.as_ref().map_or_else(null, coprime_witness),
    ]);
    let mut parts = Vec::with_capacity(f.parts.len());
    for p in &f.parts {
        parts.push(match p {
            PartEvidence::Linear => e::text("linear"),
            PartEvidence::Efactor(z) => list(alloc::vec![e::text("efactor"), efactor_factorization(z)?]),
            PartEvidence::Norms(t) => list(alloc::vec![e::text("norms"), factorization::<SymbolicConstants>(t)]),
        });
    }
    Ok(list(alloc::vec![
        alg::<SymbolicConstants>(&f.unit),
        list(
            f.factors
                .iter()
                .map(|(g, m)| list(alloc::vec![kpoly::<SymbolicConstants>(g), num(*m)]))
                .collect()
        ),
        square_free,
        list(parts),
    ]))
}

/// Reads the entry's factorization of a polynomial over the field of height h of `t`.
pub fn read_constants_factorization(
    ctx: &mut Ctx,
    t: &AlgebraicTower<SymbolicConstants>,
    h: usize,
    n: &N,
) -> Res<ConstantsFactorization> {
    const WHAT: &str = "a factorization over the constants";
    let x = items(n, 4, WHAT)?;
    let s = items(&x[2], 3, WHAT)?;
    let square_free = SquareFreeDecomposition {
        scalar: read_alg(ctx, t, h, &s[0])?,
        factors: each(&s[1], WHAT, |p| {
            let y = items(p, 2, WHAT)?;
            Ok(SquareFreeFactor {
                factor: read_kpoly(ctx, t, h, &y[0])?,
                multiplicity: natural(&y[1], WHAT)?,
            })
        })?,
        witness: optional(&s[2], read_coprime_witness)?,
    };
    let parts = each(&x[3], WHAT, |p| {
        if text(p, WHAT).ok() == Some("linear") {
            return Ok(PartEvidence::Linear);
        }
        let (tag, r) = tagged(p, WHAT)?;
        Ok(match (tag, r.len()) {
            ("efactor", 1) => PartEvidence::Efactor(read_efactor_factorization(ctx, t, h, &r[0])?),
            ("norms", 1) => PartEvidence::Norms(read_factorization::<SymbolicConstants>(ctx, t, h, &r[0])?),
            _ => return fail(BAD, WHAT),
        })
    })?;
    Ok(ConstantsFactorization {
        unit: read_alg(ctx, t, h, &x[0])?,
        factors: each(&x[1], WHAT, |g| {
            let y = items(g, 2, WHAT)?;
            Ok((read_kpoly(ctx, t, h, &y[0])?, natural(&y[1], WHAT)?))
        })?,
        square_free,
        parts,
    })
}
