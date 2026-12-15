// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G15d: route C ([`crate::alg_route_c`]) as a proof tree.
//!
//! **The layout** (lists): the Katz prime (G15c's layout); the level \[r, φ̃ᵣ, ψ̃ᵣ\] (integers, low degree first); r₀;
//! the points \[component, vectors (elements of C′), pivots, coefficients (per vector, per generator: \[numerator,
//! denominator\] over C′)\]; the add-flips \[left, right, \[\[W₁₂, pairs, Q\], W′₁₂, f·V, W₃\]\]; the end \[F₀, λ\]. A
//! subspace is \[level, pivots, block\]; an element of GR is its list of coordinates (integers in \[0, p^r)), one of F_q
//! its coordinates over F_p.

use alloc::vec::Vec;

use crate::alg_places::E;
use crate::alg_route_c::{Coefficient, LiftProof, Point, Step};
use crate::alg_subspace::{AddFlip, EndTest, Product, Systematic};
use crate::algebraic::AlgebraicTower;
use crate::execution::{Ctx, Res};
use crate::field::RationalField;
use crate::fq::Fq;
use crate::gr::{GrE, Lift};

use super::alg_wire as w;
use super::decode::{each, integer, items, natural, size};
use super::encode::{self as e, N, list, num};
use super::non_torsion::{element, prime, read_element, read_prime};

type C = AlgebraicTower<RationalField>;

fn gr(v: &GrE) -> N {
    e::ints(&v.0)
}

fn read_gr(n: &N) -> Res<GrE> {
    Ok(GrE(each(n, "an element of GR", |v| integer(v, "a coordinate"))?))
}

fn systematic(s: &Systematic) -> N {
    list(alloc::vec![
        num(s.level as u64),
        list(s.pivots.iter().map(|p| num(*p as u64)).collect()),
        w::matrix(&s.block, gr),
    ])
}

fn read_systematic(n: &N) -> Res<Systematic> {
    const WHAT: &str = "a subspace";
    let x = items(n, 3, WHAT)?;
    Ok(Systematic {
        level: size(&x[0], WHAT)?,
        pivots: each(&x[1], WHAT, |v| size(v, WHAT))?,
        block: w::read_matrix(&x[2], read_gr)?,
    })
}

fn addflip(a: &AddFlip) -> N {
    list(alloc::vec![
        list(alloc::vec![
            systematic(&a.product.space),
            list(
                a.product
                    .pairs
                    .iter()
                    .map(|(i, j)| list(alloc::vec![num(*i as u64), num(*j as u64)]))
                    .collect()
            ),
            w::matrix(&a.product.inverse, element),
        ]),
        systematic(&a.quotient),
        systematic(&a.image),
        systematic(&a.result),
    ])
}

fn read_addflip(f: &Fq, n: &N) -> Res<AddFlip> {
    const WHAT: &str = "an add-flip";
    let x = items(n, 4, WHAT)?;
    let p = items(&x[0], 3, WHAT)?;
    Ok(AddFlip {
        product: Product {
            space: read_systematic(&p[0])?,
            pairs: each(&p[1], WHAT, |v| {
                let y = items(v, 2, WHAT)?;
                Ok((size(&y[0], WHAT)?, size(&y[1], WHAT)?))
            })?,
            inverse: w::read_matrix(&p[2], |v| read_element(f, v))?,
        },
        quotient: read_systematic(&x[1])?,
        image: read_systematic(&x[2])?,
        result: read_systematic(&x[3])?,
    })
}

fn point(p: &Point) -> N {
    list(alloc::vec![
        num(p.component as u64),
        w::matrix(&p.vectors, w::alg::<RationalField>),
        list(p.pivots.iter().map(|v| num(*v as u64)).collect()),
        w::matrix(&p.coefficients, |c: &Coefficient| {
            list(alloc::vec![
                w::kpoly::<RationalField>(&c.numerator),
                w::kpoly::<RationalField>(&c.denominator)
            ])
        }),
    ])
}

fn read_point(ctx: &mut Ctx, c: &C, n: &N) -> Res<Point> {
    const WHAT: &str = "a point";
    let x = items(n, 4, WHAT)?;
    let vectors: Vec<Vec<E>> = w::read_matrix(&x[1], |v| w::read_alg(ctx, c, 1, v))?;
    let coefficients = w::read_matrix(&x[3], |v| {
        let y = items(v, 2, WHAT)?;
        Ok(Coefficient {
            numerator: w::read_kpoly(ctx, c, 1, &y[0])?,
            denominator: w::read_kpoly(ctx, c, 1, &y[1])?,
        })
    })?;
    Ok(Point {
        component: size(&x[0], WHAT)?,
        vectors,
        pivots: each(&x[2], WHAT, |v| size(v, WHAT))?,
        coefficients,
    })
}

/// Route C's tree.
pub fn lift(l: &LiftProof) -> N {
    list(alloc::vec![
        prime(&l.prime),
        list(alloc::vec![
            num(l.lift.level as u64),
            e::ints(&l.lift.phi),
            e::ints(&l.lift.psi)
        ]),
        num(l.r0 as u64),
        list(l.points.iter().map(point).collect()),
        list(
            l.steps
                .iter()
                .map(|s| list(alloc::vec![num(s.left as u64), num(s.right as u64), addflip(&s.data)]))
                .collect()
        ),
        list(alloc::vec![
            list(l.end.f0.iter().map(gr).collect()),
            list(l.end.lambda.iter().map(element).collect()),
        ]),
    ])
}

/// Reads route C (C′ the residues' splitting field).
pub fn read_lift(ctx: &mut Ctx, c: &C, n: &N) -> Res<LiftProof> {
    const WHAT: &str = "route C";
    let x = items(n, 6, WHAT)?;
    let (prime, field) = read_prime(ctx, &x[0])?;
    let l = items(&x[1], 3, WHAT)?;
    let level = natural(&l[0], WHAT)?;
    let lift = Lift {
        level: u32::try_from(level).map_err(|_| crate::execution::Error {
            code: super::decode::BAD,
            reason: "a level".into(),
        })?,
        phi: each(&l[1], WHAT, |v| integer(v, WHAT))?,
        psi: each(&l[2], WHAT, |v| integer(v, WHAT))?,
    };
    let points = each(&x[3], WHAT, |v| read_point(ctx, c, v))?;
    let steps = each(&x[4], WHAT, |v| {
        let y = items(v, 3, WHAT)?;
        Ok(Step {
            left: size(&y[0], WHAT)?,
            right: size(&y[1], WHAT)?,
            data: read_addflip(&field, &y[2])?,
        })
    })?;
    let end = items(&x[5], 2, WHAT)?;
    Ok(LiftProof {
        prime,
        lift,
        r0: size(&x[2], WHAT)?,
        points,
        steps,
        end: EndTest {
            f0: each(&end[0], WHAT, read_gr)?,
            lambda: each(&end[1], WHAT, |v| read_element(&field, v))?,
        },
    })
}
