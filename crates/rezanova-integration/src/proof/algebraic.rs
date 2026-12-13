//! PORT4 G15a: proofs of algebraic answers, in the tree format ([`super::tree`]; owner decisions of 2026-12-13: kinds
//! 11 and 12, the reason inside, today's bounds).
//!
//! **The layout** (lists unless said): the tower's levels bottom first (the variable, the relation over the field below,
//! the admission evidence: `linear`, `base` with the factorization over Q(x), or `trager` with Trager's factorization
//! over the level below); h; C (its relation over Q with its evidence, and c ∈ K); then the answer: the log part
//! (kind 11), or the curve and the reason (kind 12: `holomorphic` with its log part, `infinity` with the obstruction).
//! A value of K is its representative, coefficient by coefficient down to Q(x); a value of C, down to Q.
//!
//! **Replay** forbids every producer, reads the bytes within their bounds, rebuilds the tower level by level (each
//! admission checked without factoring), binds the proof to the separately supplied problem, checks it
//! ([`crate::alg_certificate::check_proof`]), and demands that the proof read re-encodes to the same bytes.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use crate::alg_certificate::{
    AlgebraicProblem, AlgebraicProof, CurveProof, ProofAnswer, ProofOrder, Reason, check_proof,
};
use crate::alg_curve::{CurveConstant, CurveScalar, curve_field};
use crate::alg_factor::check_level;
use crate::alg_maximal::{Block, Maximality, PolyMatrix, Primes};
use crate::alg_obstruction::Obstruction;
use crate::alg_proof::{LogPart, ProofConstants, ProofFactor, ProofTerm};
use crate::algebraic::{Alg, AlgebraicTower, Irreducibility, RationalFunctions};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::RationalField;
use crate::nf_proof::{
    AlgebraicFactorization, FactorRoute, GcdWitness, Norm, PointProof, PolynomialResultant, PolynomialResultantProof,
    Resultant, ResultantProof, Step, TragerComponent,
};
use crate::poly::{Bezout, Poly, PolyRing};
use crate::rational_function::Fraction;
use crate::tower::Element;
use crate::tower_factor::TowerFactorization;

use super::decode::{self as d, BAD, each, items, natural, optional, seq, tagged, text};
use super::encode::{self as e, N, list, null, num, signed};
use super::tree;
use super::wire::Bounds;

/// The kind of an algebraic antiderivative.
pub const KIND_ALGEBRAIC_ELEMENTARY: u64 = 11;
/// The kind of an algebraic non-elementarity proof.
pub const KIND_ALGEBRAIC_NONELEMENTARY: u64 = 12;

type K = AlgebraicTower<RationalFunctions>;
type C = AlgebraicTower<RationalField>;
type Fact = AlgebraicFactorization<Alg<Element>, TowerFactorization>;

// ---------------------------------------------------------------------------------------------------------------
// Values.

fn alg(a: &Alg<Element>) -> N {
    match a {
        Alg::Base(v) => e::el(v),
        Alg::Ext(p) => list(p.coefficients().iter().map(alg).collect()),
    }
}

fn kpoly(p: &Poly<Alg<Element>>) -> N {
    list(p.coefficients().iter().map(alg).collect())
}

fn nf(a: &CurveConstant) -> N {
    match a {
        Alg::Base(q) => e::rational(q),
        Alg::Ext(p) => list(p.coefficients().iter().map(nf).collect()),
    }
}

fn nfpoly(p: &Poly<CurveConstant>) -> N {
    list(p.coefficients().iter().map(nf).collect())
}

fn read_alg(ctx: &mut Ctx, t: &K, h: usize, n: &N) -> Res<Alg<Element>> {
    if h == 0 {
        return Ok(Alg::Base(d::el(n, 1, "a value of Q(x)")?));
    }
    let p = read_kpoly(ctx, t, h - 1, n)?;
    let a = Alg::Ext(p);
    t.field(h)?.check(&a)?;
    Ok(a)
}

fn read_kpoly(ctx: &mut Ctx, t: &K, h: usize, n: &N) -> Res<Poly<Alg<Element>>> {
    let cs = each(n, "a polynomial over K", |x| read_alg(ctx, t, h, x))?;
    PolyRing::new(t.field(h)?, "z")?.make(ctx, cs)
}

fn read_nf(ctx: &mut Ctx, c: &C, h: usize, n: &N) -> Res<CurveConstant> {
    if h == 0 {
        return Ok(Alg::Base(d::rational(n, "a rational")?));
    }
    let cs = each(n, "a value of C", |x| read_nf(ctx, c, h - 1, x))?;
    let a = Alg::Ext(PolyRing::new(c.field(h - 1)?, "z")?.make(ctx, cs)?);
    c.field(h)?.check(&a)?;
    Ok(a)
}

fn read_nfpoly(ctx: &mut Ctx, c: &C, n: &N) -> Res<Poly<CurveConstant>> {
    let cs = each(n, "a polynomial over C", |x| read_nf(ctx, c, 1, x))?;
    PolyRing::new(c.top(), "z")?.make(ctx, cs)
}

fn bezout(b: &Bezout<CurveConstant>) -> N {
    list(alloc::vec![nfpoly(&b.gcd), nfpoly(&b.s), nfpoly(&b.t)])
}

fn read_bezout(ctx: &mut Ctx, c: &C, n: &N) -> Res<Bezout<CurveConstant>> {
    let x = items(n, 3, "a Bézout identity over C")?;
    Ok(Bezout {
        gcd: read_nfpoly(ctx, c, &x[0])?,
        s: read_nfpoly(ctx, c, &x[1])?,
        t: read_nfpoly(ctx, c, &x[2])?,
    })
}

fn scalar(v: &CurveScalar) -> N {
    list(alloc::vec![nfpoly(v.numerator()), nfpoly(v.denominator())])
}

fn read_scalar(ctx: &mut Ctx, c: &C, variable: &str, n: &N) -> Res<CurveScalar> {
    let x = items(n, 2, "a value of C(x)")?;
    let (num, den) = (read_nfpoly(ctx, c, &x[0])?, read_nfpoly(ctx, c, &x[1])?);
    let f = curve_field(&c.top(), variable)?;
    let v: Fraction<CurveConstant> = f.make(ctx, &num, &den)?;
    demand(
        *v.numerator() == num && *v.denominator() == den,
        BAD,
        "a reduced value of C(x)",
    )?;
    Ok(v)
}

fn matrix<T>(m: &[Vec<T>], f: impl Fn(&T) -> N) -> N {
    list(m.iter().map(|row| list(row.iter().map(&f).collect())).collect())
}

fn read_matrix<T>(n: &N, mut f: impl FnMut(&N) -> Res<T>) -> Res<Vec<Vec<T>>> {
    each(n, "a matrix", |row| each(row, "a matrix row", &mut f))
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

fn gcd_witness(w: &GcdWitness<Alg<Element>>) -> N {
    match w {
        GcdWitness::Bezout(b) => list(alloc::vec![e::text("bezout"), kpoly(&b.gcd), kpoly(&b.s), kpoly(&b.t)]),
        GcdWitness::Modular {
            quotient_a,
            quotient_b,
            prime,
            trial,
            images,
        } => list(alloc::vec![
            e::text("modular"),
            kpoly(quotient_a),
            kpoly(quotient_b),
            num(*prime),
            num(*trial),
            list(
                images
                    .iter()
                    .map(|m| list(m.iter().map(|v| list(v.iter().map(|&x| num(x)).collect())).collect()))
                    .collect()
            ),
        ]),
    }
}

fn read_gcd_witness(ctx: &mut Ctx, t: &K, h: usize, n: &N) -> Res<GcdWitness<Alg<Element>>> {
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
        _ => fail(BAD, WHAT),
    }
}

fn resultant(r: &Resultant<Alg<Element>>) -> N {
    let proof = match &r.proof {
        ResultantProof::Boundary => null(),
        ResultantProof::Sequence(steps) => list(
            steps
                .iter()
                .map(|s| {
                    let rest = s
                        .remainder
                        .as_ref()
                        .map_or_else(null, |(c, p)| list(alloc::vec![alg(c), kpoly(p)]));
                    list(alloc::vec![kpoly(&s.quotient), rest])
                })
                .collect(),
        ),
    };
    list(alloc::vec![
        kpoly(&r.input_a),
        kpoly(&r.input_b),
        alg(&r.resultant),
        proof
    ])
}

fn read_resultant(ctx: &mut Ctx, t: &K, h: usize, n: &N) -> Res<Resultant<Alg<Element>>> {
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

fn nested(p: &Poly<Poly<Alg<Element>>>) -> N {
    list(p.coefficients().iter().map(kpoly).collect())
}

fn read_nested(ctx: &mut Ctx, t: &K, h: usize, n: &N) -> Res<Poly<Poly<Alg<Element>>>> {
    let cs = each(n, "a polynomial of polynomials", |x| read_kpoly(ctx, t, h, x))?;
    let inner = PolyRing::new(t.field(h)?, "y")?;
    PolyRing::new(inner, "t")?.make(ctx, cs)
}

fn norm(m: &Norm<Alg<Element>>) -> N {
    let r = &m.resultant;
    let proof = match &r.proof {
        PolynomialResultantProof::Boundary => null(),
        PolynomialResultantProof::Points { bound, points } => list(alloc::vec![
            num(*bound as u64),
            list(
                points
                    .iter()
                    .map(|p| list(alloc::vec![e::int(p.point.clone()), resultant(&p.proof)]))
                    .collect()
            ),
        ]),
    };
    list(alloc::vec![
        kpoly(&m.input),
        kpoly(&m.value),
        nested(&r.input_a),
        nested(&r.input_b),
        kpoly(&r.resultant),
        proof
    ])
}

fn read_norm(ctx: &mut Ctx, t: &K, h: usize, n: &N) -> Res<Norm<Alg<Element>>> {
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

fn factorization(f: &Fact) -> N {
    let factors = f
        .factors
        .iter()
        .map(|(p, m)| list(alloc::vec![kpoly(p), num(*m)]))
        .collect();
    let components = f
        .components
        .iter()
        .map(|c| {
            list(alloc::vec![
                kpoly(&c.polynomial),
                num(c.multiplicity),
                num(c.shift),
                norm(&c.norm),
                gcd_witness(&c.separable),
                factorization(&c.parent),
                list(
                    c.gcds
                        .iter()
                        .map(|(g, w)| list(alloc::vec![kpoly(g), gcd_witness(w)]))
                        .collect()
                ),
            ])
        })
        .collect();
    list(alloc::vec![
        e::text(route(f.route)),
        alg(&f.unit),
        list(factors),
        f.base.as_ref().map_or_else(null, e::tower_factorization),
        list(components),
        f.rest.as_deref().map_or_else(null, factorization),
    ])
}

fn read_factorization(ctx: &mut Ctx, t: &K, h: usize, n: &N) -> Res<Fact> {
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
    let base = optional(&x[3], |b| d::tower_factorization(ctx, b, 1))?;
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
// The towers.

fn level_evidence(i: &Irreducibility<Element, TowerFactorization>) -> Res<N> {
    Ok(match i {
        Irreducibility::Linear => e::text("linear"),
        Irreducibility::Base(f) => list(alloc::vec![e::text("base"), e::tower_factorization(f)]),
        Irreducibility::Trager(f) => list(alloc::vec![e::text("trager"), factorization(f)]),
        _ => return fail(Code::Unsupported, "a problem level admitted by construction"),
    })
}

fn tower(t: &K) -> Res<N> {
    let mut out = Vec::with_capacity(t.height());
    for l in t.levels() {
        out.push(list(alloc::vec![
            e::text(&l.variable),
            kpoly(&l.relation),
            level_evidence(&l.irreducible)?,
        ]));
    }
    Ok(list(out))
}

fn read_tower(ctx: &mut Ctx, n: &N) -> Res<K> {
    const WHAT: &str = "a tower level";
    let mut t = AlgebraicTower::new(RationalFunctions::new(ctx)?);
    for level in seq(n, "the tower")? {
        let x = items(level, 3, WHAT)?;
        let variable = String::from(text(&x[0], WHAT)?);
        let h = t.height();
        let relation = read_kpoly(ctx, &t, h, &x[1])?;
        let irreducible = if text(&x[2], WHAT).ok() == Some("linear") {
            Irreducibility::Linear
        } else {
            let (tag, r) = tagged(&x[2], WHAT)?;
            match (tag, r.len()) {
                ("base", 1) => Irreducibility::Base(d::tower_factorization(ctx, &r[0], 1)?),
                ("trager", 1) => Irreducibility::Trager(Box::new(read_factorization(ctx, &t, h, &r[0])?)),
                _ => return fail(BAD, WHAT),
            }
        };
        t.extend_proven(ctx, &variable, relation, irreducible, &mut check_level)?;
    }
    Ok(t)
}

fn constants(c: &ProofConstants) -> Res<N> {
    let level = c.field.level(1)?;
    let evidence = match &level.irreducible {
        Irreducibility::Linear => e::text("linear"),
        Irreducibility::Base(f) => list(alloc::vec![e::text("base"), e::rational_factorization(f)]),
        _ => return fail(Code::Unsupported, "constants admitted by construction"),
    };
    Ok(list(alloc::vec![
        e::text(&level.variable),
        list(level.relation.coefficients().iter().map(nf).collect()),
        evidence,
        alg(&c.image),
    ]))
}

fn read_constants(ctx: &mut Ctx, t: &K, n: &N) -> Res<ProofConstants> {
    const WHAT: &str = "the constants";
    let x = items(n, 4, WHAT)?;
    let mut field = AlgebraicTower::new(RationalField);
    let variable = String::from(text(&x[0], WHAT)?);
    let cs = each(&x[1], WHAT, |v| read_nf(ctx, &field, 0, v))?;
    let relation = field.ring(0, &variable)?.make(ctx, cs)?;
    let irreducible = if text(&x[2], WHAT).ok() == Some("linear") {
        Irreducibility::Linear
    } else {
        let (tag, r) = tagged(&x[2], WHAT)?;
        demand(tag == "base" && r.len() == 1, BAD, WHAT)?;
        Irreducibility::Base(d::rational_factorization(ctx, &r[0])?)
    };
    field.extend_proven(ctx, &variable, relation, irreducible, &mut check_level)?;
    Ok(ProofConstants {
        image: read_alg(ctx, t, t.height(), &x[3])?,
        field,
    })
}

// ---------------------------------------------------------------------------------------------------------------
// Answers.

fn log_part(p: &LogPart) -> N {
    let terms = p
        .terms
        .iter()
        .map(|t| {
            list(alloc::vec![
                nfpoly(&t.relation),
                bezout(&t.separable),
                nfpoly(&t.weight),
                nfpoly(&t.unit),
                nfpoly(&t.unit_inverse),
                kpoly(&t.argument),
                list(
                    t.factors
                        .iter()
                        .map(|f| list(alloc::vec![kpoly(&f.value), signed(f.exponent), kpoly(&f.inverse)]))
                        .collect()
                ),
            ])
        })
        .collect();
    list(alloc::vec![alg(&p.field_part), list(terms)])
}

fn read_log_part(ctx: &mut Ctx, t: &K, c: &C, n: &N) -> Res<LogPart> {
    const WHAT: &str = "a log part";
    let h = t.height();
    let x = items(n, 2, WHAT)?;
    let terms = each(&x[1], WHAT, |term| {
        let y = items(term, 7, WHAT)?;
        Ok(ProofTerm {
            relation: read_nfpoly(ctx, c, &y[0])?,
            separable: read_bezout(ctx, c, &y[1])?,
            weight: read_nfpoly(ctx, c, &y[2])?,
            unit: read_nfpoly(ctx, c, &y[3])?,
            unit_inverse: read_nfpoly(ctx, c, &y[4])?,
            argument: read_kpoly(ctx, t, h, &y[5])?,
            factors: each(&y[6], WHAT, |f| {
                let z = items(f, 3, WHAT)?;
                Ok(ProofFactor {
                    value: read_kpoly(ctx, t, h, &z[0])?,
                    exponent: d::whole(&z[1], WHAT)?,
                    inverse: read_kpoly(ctx, t, h, &z[2])?,
                })
            })?,
        })
    })?;
    Ok(LogPart {
        field_part: read_alg(ctx, t, h, &x[0])?,
        terms,
    })
}

fn poly_matrix(m: &PolyMatrix) -> N {
    matrix(m, nfpoly)
}

fn read_poly_matrix(ctx: &mut Ctx, c: &C, n: &N) -> Res<PolyMatrix> {
    read_matrix(n, |v| read_nfpoly(ctx, c, v))
}

fn maximality(m: &Maximality) -> N {
    let primes = match &m.primes {
        Primes::Infinity => e::text("infinity"),
        Primes::Finite { unit, parts, coprime } => list(alloc::vec![
            e::text("finite"),
            nf(unit),
            list(
                parts
                    .iter()
                    .map(|(p, k)| list(alloc::vec![nfpoly(p), num(*k)]))
                    .collect()
            ),
            bezout(coprime),
        ]),
    };
    let blocks = m
        .blocks
        .iter()
        .map(|b| {
            list(alloc::vec![
                nfpoly(&b.modulus),
                poly_matrix(&b.radical),
                poly_matrix(&b.cofactor),
                poly_matrix(&b.section),
                poly_matrix(&b.retraction),
                poly_matrix(&b.left_inverse),
            ])
        })
        .collect();
    list(alloc::vec![primes, list(blocks)])
}

fn read_maximality(ctx: &mut Ctx, c: &C, n: &N) -> Res<Maximality> {
    const WHAT: &str = "a maximality certificate";
    let x = items(n, 2, WHAT)?;
    let primes = if text(&x[0], WHAT).ok() == Some("infinity") {
        Primes::Infinity
    } else {
        let (tag, r) = tagged(&x[0], WHAT)?;
        demand(tag == "finite" && r.len() == 3, BAD, WHAT)?;
        Primes::Finite {
            unit: read_nf(ctx, c, 1, &r[0])?,
            parts: each(&r[1], WHAT, |p| {
                let y = items(p, 2, WHAT)?;
                Ok((read_nfpoly(ctx, c, &y[0])?, natural(&y[1], WHAT)?))
            })?,
            coprime: read_bezout(ctx, c, &r[2])?,
        }
    };
    let blocks = each(&x[1], WHAT, |b| {
        let y = items(b, 6, WHAT)?;
        Ok(Block {
            modulus: read_nfpoly(ctx, c, &y[0])?,
            radical: read_poly_matrix(ctx, c, &y[1])?,
            cofactor: read_poly_matrix(ctx, c, &y[2])?,
            section: read_poly_matrix(ctx, c, &y[3])?,
            retraction: read_poly_matrix(ctx, c, &y[4])?,
            left_inverse: read_poly_matrix(ctx, c, &y[5])?,
        })
    })?;
    Ok(Maximality { primes, blocks })
}

fn order(o: &ProofOrder) -> N {
    list(alloc::vec![
        matrix(&o.basis, scalar),
        matrix(&o.inverse, scalar),
        maximality(&o.maximality)
    ])
}

fn read_order(ctx: &mut Ctx, c: &C, variable: &str, n: &N) -> Res<ProofOrder> {
    let x = items(n, 3, "a chart order")?;
    Ok(ProofOrder {
        basis: read_matrix(&x[0], |v| read_scalar(ctx, c, variable, v))?,
        inverse: read_matrix(&x[1], |v| read_scalar(ctx, c, variable, v))?,
        maximality: read_maximality(ctx, c, &x[2])?,
    })
}

fn obstruction(o: &Obstruction) -> N {
    list(alloc::vec![
        alg(&o.field_part),
        alg(&o.remainder),
        nfpoly(&o.denominator),
        bezout(&o.separable),
        list(o.normal.iter().map(alg).collect()),
        list(o.weights.iter().map(|&w| num(w)).collect()),
        poly_matrix(&o.finite_inverse),
        matrix(&o.infinity_inverse, scalar),
        list(o.witness.iter().map(nf).collect()),
    ])
}

fn read_obstruction(ctx: &mut Ctx, t: &K, c: &C, n: &N) -> Res<Obstruction> {
    const WHAT: &str = "an infinity obstruction";
    let h = t.height();
    let x = items(n, 9, WHAT)?;
    Ok(Obstruction {
        field_part: read_alg(ctx, t, h, &x[0])?,
        remainder: read_alg(ctx, t, h, &x[1])?,
        denominator: read_nfpoly(ctx, c, &x[2])?,
        separable: read_bezout(ctx, c, &x[3])?,
        normal: each(&x[4], WHAT, |v| read_alg(ctx, t, h, v))?,
        weights: d::naturals(&x[5], WHAT)?,
        finite_inverse: read_poly_matrix(ctx, c, &x[6])?,
        infinity_inverse: read_matrix(&x[7], |v| read_scalar(ctx, c, "u", v))?,
        witness: each(&x[8], WHAT, |v| read_nf(ctx, c, 1, v))?,
    })
}

fn curve(c: &CurveProof) -> N {
    list(alloc::vec![
        alg(&c.primitive),
        matrix(&c.inverse, e::el),
        order(&c.finite),
        order(&c.infinity)
    ])
}

fn read_curve(ctx: &mut Ctx, t: &K, c: &C, n: &N) -> Res<CurveProof> {
    let x = items(n, 4, "the curve")?;
    Ok(CurveProof {
        primitive: read_alg(ctx, t, t.height(), &x[0])?,
        inverse: read_matrix(&x[1], |v| d::el(v, 1, "a value of Q(x)"))?,
        finite: read_order(ctx, c, "x", &x[2])?,
        infinity: read_order(ctx, c, "u", &x[3])?,
    })
}

fn write(proof: &AlgebraicProof) -> Res<(u64, N)> {
    let (kind, answer) = match &proof.answer {
        ProofAnswer::Elementary(p) => (KIND_ALGEBRAIC_ELEMENTARY, log_part(p)),
        ProofAnswer::NotElementary(c, reason) => {
            let reason = match reason {
                Reason::Holomorphic(p) => list(alloc::vec![e::text("holomorphic"), log_part(p)]),
                Reason::Infinity(o) => list(alloc::vec![e::text("infinity"), obstruction(o)]),
            };
            (KIND_ALGEBRAIC_NONELEMENTARY, list(alloc::vec![curve(c), reason]))
        }
    };
    Ok((
        kind,
        list(alloc::vec![
            tower(&proof.tower)?,
            alg(&proof.input),
            constants(&proof.constants)?,
            answer
        ]),
    ))
}

/// The canonical bytes of an algebraic proof.
pub fn encode_algebraic(ctx: &mut Ctx, proof: &AlgebraicProof) -> Res<Vec<u8>> {
    let (kind, root) = write(proof)?;
    tree::encode(ctx, kind, &root)
}

/// Reads an algebraic proof within `bounds`: the tower and C rebuilt with their admissions checked, then the rest.
pub fn decode_algebraic(ctx: &mut Ctx, bytes: &[u8], bounds: Bounds) -> Res<AlgebraicProof> {
    let kind = tree::kind_of(ctx, bytes, bounds)?;
    demand(
        kind == KIND_ALGEBRAIC_ELEMENTARY || kind == KIND_ALGEBRAIC_NONELEMENTARY,
        Code::InvalidInput,
        "another proof kind",
    )?;
    let root = tree::decode(ctx, kind, bytes, bounds)?;
    let x = items(&root, 4, "an algebraic proof")?;
    let t = read_tower(ctx, &x[0])?;
    let input = read_alg(ctx, &t, t.height(), &x[1])?;
    let constants = read_constants(ctx, &t, &x[2])?;
    let c = &constants.field;
    let answer = if kind == KIND_ALGEBRAIC_ELEMENTARY {
        ProofAnswer::Elementary(read_log_part(ctx, &t, c, &x[3])?)
    } else {
        let y = items(&x[3], 2, "a negative answer")?;
        let curve = read_curve(ctx, &t, c, &y[0])?;
        let (tag, r) = tagged(&y[1], "a reason")?;
        let reason = match (tag, r.len()) {
            ("holomorphic", 1) => Reason::Holomorphic(read_log_part(ctx, &t, c, &r[0])?),
            ("infinity", 1) => Reason::Infinity(Box::new(read_obstruction(ctx, &t, c, &r[0])?)),
            _ => return fail(BAD, "a reason"),
        };
        ProofAnswer::NotElementary(Box::new(curve), reason)
    };
    let proof = AlgebraicProof {
        tower: t,
        input,
        constants,
        answer,
    };
    demand(
        encode_algebraic(ctx, &proof)? == bytes,
        BAD,
        "non-canonical proof evidence",
    )?;
    Ok(proof)
}

/// Exports an algebraic proof: checks it against its problem, then encodes it.
pub fn export_algebraic(ctx: &mut Ctx, problem: &AlgebraicProblem, proof: &AlgebraicProof) -> Res<Vec<u8>> {
    check_proof(ctx, problem, proof)?;
    encode_algebraic(ctx, proof)
}

/// Replays an algebraic proof against its separately supplied problem; no producer runs.
pub fn replay_algebraic(
    ctx: &mut Ctx,
    problem: &AlgebraicProblem,
    bytes: &[u8],
    bounds: Bounds,
) -> Res<AlgebraicProof> {
    ctx.forbid_producers();
    let proof = decode_algebraic(ctx, bytes, bounds)?;
    check_proof(ctx, problem, &proof)?;
    Ok(proof)
}
