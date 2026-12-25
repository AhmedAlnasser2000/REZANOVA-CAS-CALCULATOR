// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G15a/G15b: values, polynomials and Trager's factorization evidence of algebraic towers as proof trees, for
//! any base the proofs use (Q(x) and Q; Q(c₁, …, c_k) from 9A G1), and the towers themselves with their admissions.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use crate::alg_factor::{Factorization, TragerBase, check_level};
use crate::algebraic::{Alg, AlgebraicTower, Irreducibility, RationalFunctions};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::RationalField;
use crate::mv_factor::RationalFactorEvidence;
use crate::nf_proof::{
    AlgebraicFactorization, CoprimeWitness, FactorRoute, GcdWitness, Norm, PointProof, PolynomialResultant,
    PolynomialResultantProof, Resultant, ResultantProof, Step, TragerComponent,
};
use crate::poly::{Bezout, Poly, PolyRing};
use crate::rational::Rational;
use crate::tower::Element;
use crate::tower_factor::TowerFactorization;

use super::decode::{self as d, BAD, each, items, natural, optional, seq, tagged, text};
use super::encode::{self as e, N, list, null, num};

/// A base field whose values and irreducibility evidence have a tree form.
pub trait Wire: TragerBase {
    /// A base value.
    fn base_node(v: &Self::E) -> N;
    /// Reads a base value.
    fn read_base(n: &N) -> Res<Self::E>;
    /// The base's irreducibility evidence.
    fn evidence_node(v: &Self::Evidence) -> N;
    /// Reads the base's evidence.
    fn read_evidence(ctx: &mut Ctx, n: &N) -> Res<Self::Evidence>;
    /// Reads a value of this instance of the base (9A G1): [`Wire::read_base`], unless the base's values depend on the
    /// instance, as Q(c₁, …, c_k)'s arity k does. The readers below read every base value through it.
    fn read_value(&self, _ctx: &mut Ctx, n: &N) -> Res<Self::E> {
        Self::read_base(n)
    }
    /// Reads evidence for this instance of the base (9A G1): [`Wire::read_evidence`], unless it depends on the
    /// instance.
    fn read_evidence_for(&self, ctx: &mut Ctx, n: &N) -> Res<Self::Evidence> {
        Self::read_evidence(ctx, n)
    }
    /// Whether GCD witnesses of the coprime kind (9A G2a, decision 20) are read over this base: only over the symbolic
    /// constants, whose GCD is the sparse modular one; every other base keeps its own witnesses, so its frozen data
    /// reads as before.
    const COPRIME_GCD: bool = false;
}

impl Wire for RationalFunctions {
    fn base_node(v: &Element) -> N {
        e::el(v)
    }
    fn read_base(n: &N) -> Res<Element> {
        d::el(n, 1, "a value of Q(x)")
    }
    fn evidence_node(v: &TowerFactorization) -> N {
        e::tower_factorization(v)
    }
    fn read_evidence(ctx: &mut Ctx, n: &N) -> Res<TowerFactorization> {
        d::tower_factorization(ctx, n, 1)
    }
}

impl Wire for RationalField {
    fn base_node(v: &Rational) -> N {
        e::rational(v)
    }
    fn read_base(n: &N) -> Res<Rational> {
        d::rational(n, "a rational")
    }
    fn evidence_node(v: &RationalFactorEvidence) -> N {
        e::rational_factorization(v)
    }
    fn read_evidence(ctx: &mut Ctx, n: &N) -> Res<RationalFactorEvidence> {
        d::rational_factorization(ctx, n)
    }
}

/// A Bézout identity over a tower's field.
pub fn bezout<B: Wire>(b: &Bezout<Alg<B::E>>) -> N {
    list(alloc::vec![kpoly::<B>(&b.gcd), kpoly::<B>(&b.s), kpoly::<B>(&b.t)])
}

/// Reads a Bézout identity over the field of height h.
pub fn read_bezout<B: Wire>(ctx: &mut Ctx, t: &AlgebraicTower<B>, h: usize, n: &N) -> Res<Bezout<Alg<B::E>>> {
    let x = items(n, 3, "a Bézout identity")?;
    Ok(Bezout {
        gcd: read_kpoly(ctx, t, h, &x[0])?,
        s: read_kpoly(ctx, t, h, &x[1])?,
        t: read_kpoly(ctx, t, h, &x[2])?,
    })
}

/// A matrix, entry by entry.
pub fn matrix<T>(m: &[Vec<T>], f: impl Fn(&T) -> N) -> N {
    list(m.iter().map(|row| list(row.iter().map(&f).collect())).collect())
}

/// Reads a matrix.
pub fn read_matrix<T>(n: &N, mut f: impl FnMut(&N) -> Res<T>) -> Res<Vec<Vec<T>>> {
    each(n, "a matrix", |row| each(row, "a matrix row", &mut f))
}

// ---------------------------------------------------------------------------------------------------------------
// Values.

/// A value of a tower: its representative, coefficient by coefficient down to the base.
pub fn alg<B: Wire>(a: &Alg<B::E>) -> N {
    match a {
        Alg::Base(v) => B::base_node(v),
        Alg::Ext(p) => list(p.coefficients().iter().map(alg::<B>).collect()),
    }
}

/// A polynomial over a tower's field.
pub fn kpoly<B: Wire>(p: &Poly<Alg<B::E>>) -> N {
    list(p.coefficients().iter().map(alg::<B>).collect())
}

/// A value of height h of a tower.
pub fn read_alg<B: Wire>(ctx: &mut Ctx, t: &AlgebraicTower<B>, h: usize, n: &N) -> Res<Alg<B::E>> {
    if h == 0 {
        return Ok(Alg::Base(t.base().read_value(ctx, n)?));
    }
    let p = read_kpoly(ctx, t, h - 1, n)?;
    let a = Alg::Ext(p);
    t.field(h)?.check(&a)?;
    Ok(a)
}

/// A polynomial over the field of height h.
pub fn read_kpoly<B: Wire>(ctx: &mut Ctx, t: &AlgebraicTower<B>, h: usize, n: &N) -> Res<Poly<Alg<B::E>>> {
    let cs = each(n, "a polynomial over a tower", |x| read_alg(ctx, t, h, x))?;
    PolyRing::new(t.field(h)?, "z")?.make(ctx, cs)
}

// ---------------------------------------------------------------------------------------------------------------
// Trager's evidence over the tower (heights of the coefficients given).

fn route(r: FactorRoute) -> &'static str {
    match r {
        FactorRoute::Linear => "linear",
        FactorRoute::Base => "base",
        FactorRoute::Algebraic => "algebraic",
        FactorRoute::Deflated => "deflated",
    }
}

fn gcd_witness<B: Wire>(w: &GcdWitness<Alg<B::E>>) -> N {
    match w {
        GcdWitness::Bezout(b) => list(alloc::vec![
            e::text("bezout"),
            kpoly::<B>(&b.gcd),
            kpoly::<B>(&b.s),
            kpoly::<B>(&b.t)
        ]),
        GcdWitness::Modular {
            quotient_a,
            quotient_b,
            prime,
            trial,
            images,
        } => list(alloc::vec![
            e::text("modular"),
            kpoly::<B>(quotient_a),
            kpoly::<B>(quotient_b),
            num(*prime),
            num(*trial),
            list(
                images
                    .iter()
                    .map(|m| list(m.iter().map(|v| list(v.iter().map(|&x| num(x)).collect())).collect()))
                    .collect()
            ),
        ]),
        GcdWitness::Coprime {
            quotient_a,
            quotient_b,
            witnesses,
        } => list(alloc::vec![
            e::text("coprime"),
            kpoly::<B>(quotient_a),
            kpoly::<B>(quotient_b),
            list(witnesses.iter().map(coprime_witness).collect()),
        ]),
    }
}

/// A coprimality witness: the prime, then the constants', the roots' and the other variables' values.
pub(crate) fn coprime_witness(w: &CoprimeWitness) -> N {
    let values = |v: &[u64]| list(v.iter().map(|&x| num(x)).collect());
    list(alloc::vec![
        num(w.prime),
        values(&w.constants),
        values(&w.roots),
        values(&w.others)
    ])
}

pub(crate) fn read_coprime_witness(n: &N) -> Res<CoprimeWitness> {
    const WHAT: &str = "a coprimality witness";
    let x = items(n, 4, WHAT)?;
    Ok(CoprimeWitness {
        prime: natural(&x[0], WHAT)?,
        constants: d::naturals(&x[1], WHAT)?,
        roots: d::naturals(&x[2], WHAT)?,
        others: d::naturals(&x[3], WHAT)?,
    })
}

fn read_gcd_witness<B: Wire>(ctx: &mut Ctx, t: &AlgebraicTower<B>, h: usize, n: &N) -> Res<GcdWitness<Alg<B::E>>> {
    const WHAT: &str = "a GCD witness";
    let (tag, r) = tagged(n, WHAT)?;
    match (tag, r.len()) {
        ("bezout", 3) => Ok(GcdWitness::Bezout(Bezout {
            gcd: read_kpoly(ctx, t, h, &r[0])?,
            s: read_kpoly(ctx, t, h, &r[1])?,
            t: read_kpoly(ctx, t, h, &r[2])?,
        })),
        ("modular", 5) => {
            let images = each(&r[4], WHAT, |m| each(m, WHAT, |v| d::naturals(v, WHAT)))?;
            let Ok(images) = <[Vec<Vec<u64>>; 3]>::try_from(images) else {
                return fail(BAD, WHAT);
            };
            Ok(GcdWitness::Modular {
                quotient_a: read_kpoly(ctx, t, h, &r[0])?,
                quotient_b: read_kpoly(ctx, t, h, &r[1])?,
                prime: natural(&r[2], WHAT)?,
                trial: natural(&r[3], WHAT)?,
                images,
            })
        }
        ("coprime", 3) if B::COPRIME_GCD => Ok(GcdWitness::Coprime {
            quotient_a: read_kpoly(ctx, t, h, &r[0])?,
            quotient_b: read_kpoly(ctx, t, h, &r[1])?,
            witnesses: each(&r[2], WHAT, read_coprime_witness)?,
        }),
        _ => fail(BAD, WHAT),
    }
}

fn resultant<B: Wire>(r: &Resultant<Alg<B::E>>) -> N {
    let proof = match &r.proof {
        ResultantProof::Boundary => null(),
        ResultantProof::Sequence(steps) => list(
            steps
                .iter()
                .map(|s| {
                    let rest = s
                        .remainder
                        .as_ref()
                        .map_or_else(null, |(c, p)| list(alloc::vec![alg::<B>(c), kpoly::<B>(p)]));
                    list(alloc::vec![kpoly::<B>(&s.quotient), rest])
                })
                .collect(),
        ),
    };
    list(alloc::vec![
        kpoly::<B>(&r.input_a),
        kpoly::<B>(&r.input_b),
        alg::<B>(&r.resultant),
        proof
    ])
}

fn read_resultant<B: Wire>(ctx: &mut Ctx, t: &AlgebraicTower<B>, h: usize, n: &N) -> Res<Resultant<Alg<B::E>>> {
    const WHAT: &str = "a resultant";
    let x = items(n, 4, WHAT)?;
    let proof = match optional(&x[3], |s| {
        each(s, WHAT, |step| {
            let y = items(step, 2, WHAT)?;
            let remainder = optional(&y[1], |r| {
                let z = items(r, 2, WHAT)?;
                Ok((read_alg(ctx, t, h, &z[0])?, read_kpoly(ctx, t, h, &z[1])?))
            })?;
            Ok(Step {
                quotient: read_kpoly(ctx, t, h, &y[0])?,
                remainder,
            })
        })
    })? {
        None => ResultantProof::Boundary,
        Some(steps) => ResultantProof::Sequence(steps),
    };
    Ok(Resultant {
        input_a: read_kpoly(ctx, t, h, &x[0])?,
        input_b: read_kpoly(ctx, t, h, &x[1])?,
        resultant: read_alg(ctx, t, h, &x[2])?,
        proof,
    })
}

fn nested<B: Wire>(p: &Poly<Poly<Alg<B::E>>>) -> N {
    list(p.coefficients().iter().map(kpoly::<B>).collect())
}

fn read_nested<B: Wire>(ctx: &mut Ctx, t: &AlgebraicTower<B>, h: usize, n: &N) -> Res<Poly<Poly<Alg<B::E>>>> {
    let cs = each(n, "a polynomial of polynomials", |x| read_kpoly(ctx, t, h, x))?;
    let inner = PolyRing::new(t.field(h)?, "y")?;
    PolyRing::new(inner, "t")?.make(ctx, cs)
}

fn norm<B: Wire>(m: &Norm<Alg<B::E>>) -> N {
    let r = &m.resultant;
    let proof = match &r.proof {
        PolynomialResultantProof::Boundary => null(),
        PolynomialResultantProof::Points { bound, points } => list(alloc::vec![
            num(*bound as u64),
            list(
                points
                    .iter()
                    .map(|p| list(alloc::vec![e::int(p.point.clone()), resultant::<B>(&p.proof)]))
                    .collect()
            ),
        ]),
    };
    list(alloc::vec![
        kpoly::<B>(&m.input),
        kpoly::<B>(&m.value),
        nested::<B>(&r.input_a),
        nested::<B>(&r.input_b),
        kpoly::<B>(&r.resultant),
        proof
    ])
}

fn read_norm<B: Wire>(ctx: &mut Ctx, t: &AlgebraicTower<B>, h: usize, n: &N) -> Res<Norm<Alg<B::E>>> {
    const WHAT: &str = "a norm";
    let x = items(n, 6, WHAT)?;
    let proof = match optional(&x[5], |p| {
        let y = items(p, 2, WHAT)?;
        let points = each(&y[1], WHAT, |q| {
            let z = items(q, 2, WHAT)?;
            Ok(PointProof {
                point: d::integer(&z[0], WHAT)?,
                proof: read_resultant(ctx, t, h - 1, &z[1])?,
            })
        })?;
        Ok((d::size(&y[0], WHAT)?, points))
    })? {
        None => PolynomialResultantProof::Boundary,
        Some((bound, points)) => PolynomialResultantProof::Points { bound, points },
    };
    Ok(Norm {
        input: read_kpoly(ctx, t, h, &x[0])?,
        value: read_kpoly(ctx, t, h - 1, &x[1])?,
        resultant: PolynomialResultant {
            input_a: read_nested(ctx, t, h - 1, &x[2])?,
            input_b: read_nested(ctx, t, h - 1, &x[3])?,
            resultant: read_kpoly(ctx, t, h - 1, &x[4])?,
            proof,
        },
    })
}

/// Trager's factorization over a tower's field.
pub fn factorization<B: Wire>(f: &Factorization<B>) -> N {
    let factors = f
        .factors
        .iter()
        .map(|(p, m)| list(alloc::vec![kpoly::<B>(p), num(*m)]))
        .collect();
    let components = f
        .components
        .iter()
        .map(|c| {
            list(alloc::vec![
                kpoly::<B>(&c.polynomial),
                num(c.multiplicity),
                num(c.shift),
                norm::<B>(&c.norm),
                gcd_witness::<B>(&c.separable),
                factorization::<B>(&c.parent),
                list(
                    c.gcds
                        .iter()
                        .map(|(g, w)| list(alloc::vec![kpoly::<B>(g), gcd_witness::<B>(w)]))
                        .collect()
                ),
            ])
        })
        .collect();
    list(alloc::vec![
        e::text(route(f.route)),
        alg::<B>(&f.unit),
        list(factors),
        f.base.as_ref().map_or_else(null, B::evidence_node),
        list(components),
        f.rest.as_deref().map_or_else(null, factorization::<B>),
    ])
}

/// Trager's factorization of a polynomial over the field of height h.
pub fn read_factorization<B: Wire>(ctx: &mut Ctx, t: &AlgebraicTower<B>, h: usize, n: &N) -> Res<Factorization<B>> {
    const WHAT: &str = "Trager's factorization";
    let x = items(n, 6, WHAT)?;
    let route = match text(&x[0], WHAT)? {
        "linear" => FactorRoute::Linear,
        "base" => FactorRoute::Base,
        "algebraic" => FactorRoute::Algebraic,
        "deflated" => FactorRoute::Deflated,
        _ => return fail(BAD, WHAT),
    };
    let factors = each(&x[2], WHAT, |f| {
        let y = items(f, 2, WHAT)?;
        Ok((read_kpoly(ctx, t, h, &y[0])?, natural(&y[1], WHAT)?))
    })?;
    let base = optional(&x[3], |b| t.base().read_evidence_for(ctx, b))?;
    let components = each(&x[4], WHAT, |c| {
        demand(h >= 1, BAD, WHAT)?;
        let y = items(c, 7, WHAT)?;
        Ok(TragerComponent {
            polynomial: read_kpoly(ctx, t, h, &y[0])?,
            multiplicity: natural(&y[1], WHAT)?,
            shift: natural(&y[2], WHAT)?,
            norm: read_norm(ctx, t, h, &y[3])?,
            separable: read_gcd_witness(ctx, t, h - 1, &y[4])?,
            parent: Box::new(read_factorization(ctx, t, h - 1, &y[5])?),
            gcds: each(&y[6], WHAT, |g| {
                let z = items(g, 2, WHAT)?;
                Ok((read_kpoly(ctx, t, h, &z[0])?, read_gcd_witness(ctx, t, h, &z[1])?))
            })?,
        })
    })?;
    let rest = optional(&x[5], |r| read_factorization(ctx, t, h, r))?.map(Box::new);
    Ok(AlgebraicFactorization {
        route,
        unit: read_alg(ctx, t, h, &x[1])?,
        factors,
        base,
        components,
        rest,
    })
}

// ---------------------------------------------------------------------------------------------------------------
// Admissions.

/// A level's admission evidence: `linear`, `base` with the base's evidence, or `trager`.
pub fn level_evidence<B: Wire>(i: &Irreducibility<B::E, B::Evidence>) -> Res<N> {
    Ok(match i {
        Irreducibility::Linear => e::text("linear"),
        Irreducibility::Base(f) => list(alloc::vec![e::text("base"), B::evidence_node(f)]),
        Irreducibility::Trager(f) => list(alloc::vec![e::text("trager"), factorization::<B>(f)]),
        _ => return fail(Code::Unsupported, "a level admitted by construction"),
    })
}

/// Reads a level's admission evidence for the level above height h.
pub fn read_level_evidence<B: Wire>(
    ctx: &mut Ctx,
    t: &AlgebraicTower<B>,
    h: usize,
    n: &N,
) -> Res<Irreducibility<B::E, B::Evidence>> {
    const WHAT: &str = "a level's admission";
    if text(n, WHAT).ok() == Some("linear") {
        return Ok(Irreducibility::Linear);
    }
    let (tag, r) = tagged(n, WHAT)?;
    Ok(match (tag, r.len()) {
        ("base", 1) if h == 0 => Irreducibility::Base(t.base().read_evidence_for(ctx, &r[0])?),
        ("trager", 1) if h >= 1 => Irreducibility::Trager(Box::new(read_factorization(ctx, t, h, &r[0])?)),
        _ => return fail(BAD, WHAT),
    })
}

/// A tower's levels: variable, relation, admission.
pub fn tower<B: Wire>(t: &AlgebraicTower<B>) -> Res<N> {
    let mut out = Vec::with_capacity(t.height());
    for l in t.levels() {
        out.push(list(alloc::vec![
            e::text(&l.variable),
            kpoly::<B>(&l.relation),
            level_evidence::<B>(&l.irreducible)?,
        ]));
    }
    Ok(list(out))
}

/// Reads levels onto `t`, each admission checked as the level is added.
pub fn read_levels<B: Wire>(ctx: &mut Ctx, t: &mut AlgebraicTower<B>, n: &N) -> Res<()> {
    const WHAT: &str = "a tower level";
    for level in seq(n, "the tower")? {
        let x = items(level, 3, WHAT)?;
        let variable = String::from(text(&x[0], WHAT)?);
        let h = t.height();
        let relation = read_kpoly(ctx, t, h, &x[1])?;
        let irreducible = read_level_evidence(ctx, t, h, &x[2])?;
        t.extend_proven(ctx, &variable, relation, irreducible, &mut check_level)?;
    }
    Ok(())
}
