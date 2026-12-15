// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G15c: kind 12's non-torsion reason ([`crate::alg_non_torsion`]) as a proof tree.
//!
//! **The layout** (lists): g; G15b's residue divisors; j; the route, tagged "primes" (two prime proofs) or "bound"
//! (one). A prime proof: p, φ over F_p (coefficients low first, each an element), Rabin's evidence (the Frobenius
//! chain, the exclusions with their indices and Bézout identities), ψ, the Bézout identity of φ and ψ; then the
//! chain over F_q = F_p\[β\]/(φ): r, the ideals (finite rows, rows at infinity, the source tagged "component",
//! "product", "start" or "step"), the indices of D⁺, D⁻, E₁·D⁻, f₀, the index of E_N, and the end tagged "principal"
//! (h) or "empty" (the minor's rows and inverse). An element of F_q is its list of coordinates over F_p. Route C
//! ("lift", G15d) is laid out in [`super::route_c`].

use alloc::boxed::Box;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_fq_class::{ClassChain, ClassIdeal, End, Function, Source};
use crate::alg_katz::{FMat, FP, KatzPrime};
use crate::alg_non_torsion::{NonTorsion, PrimeProof, Route};
use crate::alg_places::Mat;
use crate::algebraic::{AlgebraicTower, RationalFunctions};
use crate::execution::{Ctx, Res, demand, fail};
use crate::field::RationalField;
use crate::fq::{Fq, FqE};
use crate::fq_poly::{Exclusion, Irreducibility};
use crate::poly::{Bezout, PolyRing};

use super::alg_wire as w;
use super::decode::{BAD, each, items, natural, size, tagged};
use super::encode::{self as e, N, list, num};
use super::residues::{read_residue_divisors, residue_divisors};

type K = AlgebraicTower<RationalFunctions>;
type C = AlgebraicTower<RationalField>;

pub(super) fn element(v: &FqE) -> N {
    match v {
        FqE::W(x) => list(alloc::vec![num(*x)]),
        FqE::V(cs) => list(cs.iter().map(|c| num(*c)).collect()),
    }
}

pub(super) fn read_element(f: &Fq, n: &N) -> Res<FqE> {
    let cs = each(n, "an element of F_q", |v| natural(v, "a coordinate"))?;
    demand(cs.len() == f.dim(), BAD, "an element of F_q")?;
    let v = if f.dim() == 1 {
        FqE::W(cs[0])
    } else {
        FqE::V(cs.into_boxed_slice())
    };
    f.check(&v)?;
    Ok(v)
}

pub(super) fn poly(p: &FP) -> N {
    list(p.coefficients().iter().map(element).collect())
}

pub(super) fn read_poly(ctx: &mut Ctx, r: &PolyRing<Fq>, n: &N) -> Res<FP> {
    let cs = each(n, "a polynomial over F_q", |v| read_element(&r.base, v))?;
    let p = r.make(ctx, cs)?;
    Ok(p)
}

pub(super) fn polys(ps: &[FP]) -> N {
    list(ps.iter().map(poly).collect())
}

pub(super) fn read_polys(ctx: &mut Ctx, r: &PolyRing<Fq>, n: &N) -> Res<Vec<FP>> {
    each(n, "polynomials over F_q", |v| read_poly(ctx, r, v))
}

fn mat(m: &FMat) -> N {
    list(m.iter().map(|row| polys(row)).collect())
}

fn read_mat(ctx: &mut Ctx, r: &PolyRing<Fq>, n: &N) -> Res<FMat> {
    each(n, "a matrix over F_q", |v| read_polys(ctx, r, v))
}

pub(super) fn bezout(b: &Bezout<FqE>) -> N {
    list(alloc::vec![poly(&b.s), poly(&b.t), poly(&b.gcd)])
}

pub(super) fn read_bezout(ctx: &mut Ctx, r: &PolyRing<Fq>, n: &N) -> Res<Bezout<FqE>> {
    let x = items(n, 3, "a Bézout identity over F_q")?;
    Ok(Bezout {
        s: read_poly(ctx, r, &x[0])?,
        t: read_poly(ctx, r, &x[1])?,
        gcd: read_poly(ctx, r, &x[2])?,
    })
}

pub(super) fn prime(k: &KatzPrime) -> N {
    list(alloc::vec![
        num(k.prime),
        poly(&k.modulus),
        list(alloc::vec![
            polys(&k.evidence.frobenius),
            list(
                k.evidence
                    .exclusions
                    .iter()
                    .map(|x| list(alloc::vec![num(x.index as u64), bezout(&x.bezout)]))
                    .collect()
            ),
        ]),
        poly(&k.cofactor),
        bezout(&k.coprime),
    ])
}

pub(super) fn read_prime(ctx: &mut Ctx, n: &N) -> Res<(KatzPrime, Fq)> {
    const WHAT: &str = "a prime of C′";
    let x = items(n, 5, WHAT)?;
    let p = natural(&x[0], WHAT)?;
    let fp = Fq::prime(ctx, &BigInt::from(p))?;
    let r = PolyRing::new(fp.clone(), "beta")?;
    let modulus = read_poly(ctx, &r, &x[1])?;
    let ev = items(&x[2], 2, WHAT)?;
    let frobenius = read_polys(ctx, &r, &ev[0])?;
    let exclusions = each(&ev[1], WHAT, |v| {
        let y = items(v, 2, WHAT)?;
        Ok(Exclusion {
            index: size(&y[0], WHAT)?,
            bezout: read_bezout(ctx, &r, &y[1])?,
        })
    })?;
    let evidence = Irreducibility { frobenius, exclusions };
    let cofactor = read_poly(ctx, &r, &x[3])?;
    let coprime = read_bezout(ctx, &r, &x[4])?;
    let field = Fq::extension(ctx, &fp, "beta", &modulus, evidence.clone())?;
    Ok((
        KatzPrime {
            prime: p,
            modulus,
            evidence,
            cofactor,
            coprime,
        },
        field,
    ))
}

fn function(g: &Function) -> N {
    list(alloc::vec![polys(&g.numerators), poly(&g.denominator)])
}

fn read_function(ctx: &mut Ctx, r: &PolyRing<Fq>, n: &N) -> Res<Function> {
    let x = items(n, 2, "a function")?;
    Ok(Function {
        numerators: read_polys(ctx, r, &x[0])?,
        denominator: read_poly(ctx, r, &x[1])?,
    })
}

fn chain(c: &ClassChain) -> N {
    let ideals = c
        .ideals
        .iter()
        .map(|i| {
            let source = match &i.source {
                Source::Component {
                    index,
                    lifts,
                    coefficients,
                } => list(alloc::vec![
                    e::text("component"),
                    num(*index as u64),
                    target_mat(lifts),
                    target_mat(coefficients)
                ]),
                Source::Product(a, b) => list(alloc::vec![e::text("product"), num(*a as u64), num(*b as u64)]),
                Source::Start => list(alloc::vec![e::text("start")]),
                Source::Step {
                    left,
                    right,
                    function: g,
                } => list(alloc::vec![
                    e::text("step"),
                    num(*left as u64),
                    num(*right as u64),
                    function(g)
                ]),
            };
            list(alloc::vec![mat(&i.finite), mat(&i.infinity), source])
        })
        .collect();
    let end = match &c.end {
        End::Principal(h) => list(alloc::vec![e::text("principal"), list(h.iter().map(element).collect())]),
        End::Empty { rows, inverse } => list(alloc::vec![
            e::text("empty"),
            list(rows.iter().map(|r| num(*r as u64)).collect()),
            list(
                inverse
                    .iter()
                    .map(|row| list(row.iter().map(element).collect()))
                    .collect()
            ),
        ]),
    };
    list(alloc::vec![
        num(c.anchor),
        list(ideals),
        num(c.positive as u64),
        num(c.negative as u64),
        num(c.joined as u64),
        function(&c.opening),
        num(c.last as u64),
        end,
    ])
}

fn target_mat(m: &Mat) -> N {
    w::matrix(m, w::kpoly::<RationalField>)
}

fn read_target_mat(ctx: &mut Ctx, c: &C, n: &N) -> Res<Mat> {
    w::read_matrix(n, |v| w::read_kpoly(ctx, c, 1, v))
}

fn read_chain(ctx: &mut Ctx, f: &Fq, target: &C, n: &N) -> Res<ClassChain> {
    const WHAT: &str = "a class chain";
    let x = items(n, 8, WHAT)?;
    let rx = PolyRing::new(f.clone(), "x")?;
    let ru = PolyRing::new(f.clone(), "u")?;
    let ideals = each(&x[1], WHAT, |v| {
        let y = items(v, 3, WHAT)?;
        let (tag, s) = tagged(&y[2], WHAT)?;
        let source = match (tag, s.len()) {
            ("component", 3) => Source::Component {
                index: size(&s[0], WHAT)?,
                lifts: read_target_mat(ctx, target, &s[1])?,
                coefficients: read_target_mat(ctx, target, &s[2])?,
            },
            ("product", 2) => Source::Product(size(&s[0], WHAT)?, size(&s[1], WHAT)?),
            ("start", 0) => Source::Start,
            ("step", 3) => Source::Step {
                left: size(&s[0], WHAT)?,
                right: size(&s[1], WHAT)?,
                function: read_function(ctx, &rx, &s[2])?,
            },
            _ => return fail(BAD, WHAT),
        };
        Ok(ClassIdeal {
            finite: read_mat(ctx, &rx, &y[0])?,
            infinity: read_mat(ctx, &ru, &y[1])?,
            source,
        })
    })?;
    let (tag, s) = tagged(&x[7], WHAT)?;
    let end = match (tag, s.len()) {
        ("principal", 1) => End::Principal(each(&s[0], WHAT, |v| read_element(f, v))?),
        ("empty", 2) => End::Empty {
            rows: each(&s[0], WHAT, |v| size(v, WHAT))?,
            inverse: each(&s[1], WHAT, |row| each(row, WHAT, |v| read_element(f, v)))?,
        },
        _ => return fail(BAD, WHAT),
    };
    Ok(ClassChain {
        anchor: natural(&x[0], WHAT)?,
        ideals,
        positive: size(&x[2], WHAT)?,
        negative: size(&x[3], WHAT)?,
        joined: size(&x[4], WHAT)?,
        opening: read_function(ctx, &rx, &x[5])?,
        last: size(&x[6], WHAT)?,
        end,
    })
}

fn prime_proof(p: &PrimeProof) -> N {
    list(alloc::vec![prime(&p.prime), chain(&p.chain)])
}

fn read_prime_proof(ctx: &mut Ctx, target: &C, n: &N) -> Res<PrimeProof> {
    let x = items(n, 2, "a prime's proof")?;
    let (prime, field) = read_prime(ctx, &x[0])?;
    Ok(PrimeProof {
        prime,
        chain: read_chain(ctx, &field, target, &x[1])?,
    })
}

/// The reason's tree.
pub fn non_torsion(nt: &NonTorsion) -> Res<N> {
    let route = match &nt.route {
        Route::Primes(a, b) => list(alloc::vec![e::text("primes"), prime_proof(a), prime_proof(b)]),
        Route::Bound(a) => list(alloc::vec![e::text("bound"), prime_proof(a)]),
        Route::Lift(l) => list(alloc::vec![e::text("lift"), super::route_c::lift(l)]),
        Route::Coleman(d) => list(alloc::vec![e::text("coleman"), super::route_d::coleman(d)]),
    };
    Ok(list(alloc::vec![
        w::alg::<RationalFunctions>(&nt.field_part),
        residue_divisors(&nt.divisors)?,
        num(nt.index as u64),
        route,
    ]))
}

/// Reads the reason (K the problem's tower, C its constants).
pub fn read_non_torsion(ctx: &mut Ctx, t: &K, c: &C, n: &N) -> Res<NonTorsion> {
    const WHAT: &str = "a non-torsion reason";
    let x = items(n, 4, WHAT)?;
    let field_part = w::read_alg(ctx, t, t.height(), &x[0])?;
    let divisors = read_residue_divisors(ctx, t, c, &x[1])?;
    let index = size(&x[2], WHAT)?;
    let (tag, r) = tagged(&x[3], WHAT)?;
    let route = match (tag, r.len()) {
        ("primes", 2) => Route::Primes(
            Box::new(read_prime_proof(ctx, &divisors.splitting, &r[0])?),
            Box::new(read_prime_proof(ctx, &divisors.splitting, &r[1])?),
        ),
        ("bound", 1) => Route::Bound(Box::new(read_prime_proof(ctx, &divisors.splitting, &r[0])?)),
        ("lift", 1) => Route::Lift(Box::new(super::route_c::read_lift(ctx, &divisors.splitting, &r[0])?)),
        ("coleman", 1) => Route::Coleman(Box::new(super::route_d::read_coleman(ctx, &divisors.splitting, &r[0])?)),
        _ => return fail(BAD, WHAT),
    };
    Ok(NonTorsion {
        field_part,
        divisors,
        index,
        route,
    })
}
