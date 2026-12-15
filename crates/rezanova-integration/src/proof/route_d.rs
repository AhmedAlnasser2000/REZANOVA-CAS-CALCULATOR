// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G15e: route D ([`crate::alg_route_d`]) as a proof tree.
//!
//! **The layout** (lists): the Katz prime (G15c's layout); the level \[W, φ̃, ψ̃\]; M; the move \[the fibre \[a,
//! factors\], the components \[component, m, F (elements of C′), coefficients (\[numerator, denominator\] over C′),
//! factors\]\]; c; B (rows of integers); the functions (per form, per pole order, per ηⱼ: integers, low first); the
//! form's index. A factor is \[h̄ (over F_p), its evidence (G15c's layout), h̃ (integers)\].

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_moving::{Fibre, Lifted, MovedComponent, Moving};
use crate::alg_places::E;
use crate::alg_route_c::Coefficient;
use crate::alg_route_d::RouteD;
use crate::algebraic::AlgebraicTower;
use crate::execution::{Ctx, Res};
use crate::field::RationalField;
use crate::fq::{Fq, FqE};
use crate::fq_factor::FqFactor;
use crate::fq_poly::{Exclusion, Irreducibility};
use crate::gr::Lift;
use crate::poly::PolyRing;

use super::alg_wire as w;
use super::decode::{each, integer, items, natural, size};
use super::encode::{self as e, N, list, num};
use super::non_torsion::{bezout, poly, polys, prime, read_bezout, read_poly, read_polys, read_prime};

type C = AlgebraicTower<RationalField>;

fn factor(l: &Lifted) -> N {
    let ev = &l.factor.irreducibility;
    list(alloc::vec![
        poly(&l.factor.polynomial),
        list(alloc::vec![
            polys(&ev.frobenius),
            list(
                ev.exclusions
                    .iter()
                    .map(|x| list(alloc::vec![num(x.index as u64), bezout(&x.bezout)]))
                    .collect()
            ),
        ]),
        e::ints(&l.lift),
    ])
}

fn read_factor(ctx: &mut Ctx, r: &PolyRing<Fq>, n: &N) -> Res<Lifted> {
    const WHAT: &str = "a lifted factor";
    let x = items(n, 3, WHAT)?;
    let polynomial = read_poly(ctx, r, &x[0])?;
    let ev = items(&x[1], 2, WHAT)?;
    let frobenius = read_polys(ctx, r, &ev[0])?;
    let exclusions = each(&ev[1], WHAT, |v| {
        let y = items(v, 2, WHAT)?;
        Ok(Exclusion {
            index: size(&y[0], WHAT)?,
            bezout: read_bezout(ctx, r, &y[1])?,
        })
    })?;
    Ok(Lifted {
        factor: FqFactor {
            polynomial,
            multiplicity: 1,
            irreducibility: Irreducibility { frobenius, exclusions },
        },
        lift: each(&x[2], WHAT, |v| integer(v, WHAT))?,
    })
}

fn component(m: &MovedComponent) -> N {
    list(alloc::vec![
        num(m.component as u64),
        num(m.m as u64),
        list(m.vector.iter().map(w::alg::<RationalField>).collect()),
        list(
            m.coefficients
                .iter()
                .map(|c| list(alloc::vec![
                    w::kpoly::<RationalField>(&c.numerator),
                    w::kpoly::<RationalField>(&c.denominator)
                ]))
                .collect()
        ),
        list(m.factors.iter().map(factor).collect()),
    ])
}

fn read_component(ctx: &mut Ctx, c: &C, r: &PolyRing<Fq>, n: &N) -> Res<MovedComponent> {
    const WHAT: &str = "a moved component";
    let x = items(n, 5, WHAT)?;
    let vector: Vec<E> = each(&x[2], WHAT, |v| w::read_alg(ctx, c, 1, v))?;
    let coefficients = each(&x[3], WHAT, |v| {
        let y = items(v, 2, WHAT)?;
        Ok(Coefficient {
            numerator: w::read_kpoly(ctx, c, 1, &y[0])?,
            denominator: w::read_kpoly(ctx, c, 1, &y[1])?,
        })
    })?;
    Ok(MovedComponent {
        component: size(&x[0], WHAT)?,
        m: size(&x[1], WHAT)?,
        vector,
        coefficients,
        factors: each(&x[4], WHAT, |v| read_factor(ctx, r, v))?,
    })
}

fn ints3(v: &[Vec<Vec<BigInt>>]) -> N {
    list(
        v.iter()
            .map(|level| list(level.iter().map(|cs| e::ints(cs)).collect()))
            .collect(),
    )
}

/// Route D's tree.
pub fn coleman(d: &RouteD) -> N {
    list(alloc::vec![
        prime(&d.prime),
        list(alloc::vec![
            num(d.lift.level as u64),
            e::ints(&d.lift.phi),
            e::ints(&d.lift.psi)
        ]),
        num(d.level as u64),
        list(alloc::vec![
            list(alloc::vec![
                e::int(d.moving.fibre.a.clone()),
                list(d.moving.fibre.factors.iter().map(factor).collect())
            ]),
            list(d.moving.components.iter().map(component).collect()),
        ]),
        num(d.scale as u64),
        list(d.a.iter().map(|row| e::ints(row)).collect()),
        list(d.f.iter().map(|fi| ints3(fi)).collect()),
        num(d.form as u64),
    ])
}

fn small(n: &N, what: &'static str) -> Res<u32> {
    let v = natural(n, what)?;
    u32::try_from(v).map_err(|_| crate::execution::Error {
        code: super::decode::BAD,
        reason: what.into(),
    })
}

/// Reads route D (C′ the residues' splitting field).
pub fn read_coleman(ctx: &mut Ctx, c: &C, n: &N) -> Res<RouteD> {
    const WHAT: &str = "route D";
    let x = items(n, 8, WHAT)?;
    let (prime, _) = read_prime(ctx, &x[0])?;
    let fp = Fq::prime(ctx, &BigInt::from(prime.prime))?;
    let r = PolyRing::new(fp, "beta")?;
    let l = items(&x[1], 3, WHAT)?;
    let lift = Lift {
        level: small(&l[0], WHAT)?,
        phi: each(&l[1], WHAT, |v| integer(v, WHAT))?,
        psi: each(&l[2], WHAT, |v| integer(v, WHAT))?,
    };
    let mv = items(&x[3], 2, WHAT)?;
    let fib = items(&mv[0], 2, WHAT)?;
    let moving = Moving {
        fibre: Fibre {
            a: integer(&fib[0], WHAT)?,
            factors: each(&fib[1], WHAT, |v| read_factor(ctx, &r, v))?,
        },
        components: each(&mv[1], WHAT, |v| read_component(ctx, c, &r, v))?,
    };
    let a = each(&x[5], WHAT, |row| each(row, WHAT, |v| integer(v, WHAT)))?;
    let f = each(&x[6], WHAT, |fi| {
        each(fi, WHAT, |level| {
            each(level, WHAT, |cs| each(cs, WHAT, |v| integer(v, WHAT)))
        })
    })?;
    let _ = FqE::W(0);
    Ok(RouteD {
        prime,
        lift,
        level: small(&x[2], WHAT)?,
        moving,
        scale: small(&x[4], WHAT)?,
        a,
        f,
        form: size(&x[7], WHAT)?,
    })
}
