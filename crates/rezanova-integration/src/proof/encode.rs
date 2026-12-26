// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The evidence of PORT3's layers as proof trees (PORT3 G5c; [`super::tree`]).
//!
//! Each evidence type is a list laid out as the parity vectors print it (`tools/integration-port/evidence-text.ts`),
//! then, when the type has any, one [`Node::Own`] holding Rust's own certificates (factorizations, systems over Q and
//! their eliminations or rank blocks, the Q(x) layer's certificates, integer roots'), which TypeScript prints as `*`.
//! [`super::decode`] reads the same trees back.

use alloc::format;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::admission::QxElement;
use crate::coefficients::Descended;
use crate::compact::{CompactOutcome, CompactSolution};
use crate::execution::{Ctx, Res};
use crate::integer_roots::IntegerRoots;
use crate::knapsack::Step;
use crate::limited::Limited as QLimited;
use crate::linear::{LinearSolution, LinearSystem, Outcome, RowOperation};
use crate::log_relations::{LogRelations, RadicalRelation};
use crate::multivariate::{Mv, Term};
use crate::mv_factor::{Evidence, Factored, RationalFactorEvidence};
use crate::param_rde::{ParametricRde, RdeDenominator};
use crate::poly::{Bezout, Division, Poly};
use crate::rational::Rational;
use crate::rde::{Resonance as QResonance, Triple};
use crate::square_free::SquareFree;
use crate::tower::{Element, Tower};
use crate::tower_derivative::Derivative;
use crate::tower_factor::TowerFactorization;
use crate::tower_poles::{ConstantExtraction, FractionValuation, PoleResonance, TowerRoots, Valuation};
use crate::univariate::{Certificate, Certified};
use crate::zmv::ZPoly;

use super::tree::Node;

/// A tree node.
pub type N = Rc<Node>;

/// A list.
pub fn list(xs: Vec<N>) -> N {
    Rc::new(Node::List(xs))
}
/// Nothing.
pub fn null() -> N {
    Rc::new(Node::Null)
}
/// An integer.
pub fn int(n: BigInt) -> N {
    Rc::new(Node::Int(n))
}
/// A machine integer.
pub fn num(n: u64) -> N {
    int(BigInt::from(n))
}
/// A signed machine integer.
pub fn signed(n: i64) -> N {
    int(BigInt::from(n))
}
/// A flag, as 1 or 0.
pub fn flag(b: bool) -> N {
    num(u64::from(b))
}
/// Text.
pub fn text(s: &str) -> N {
    Rc::new(Node::Text(String::from(s)))
}
/// A rational.
pub fn rational(q: &Rational) -> N {
    Rc::new(Node::Rational(q.clone()))
}
/// Rust's own certificates.
pub fn own(xs: Vec<N>) -> N {
    Rc::new(Node::Own(list(xs)))
}
/// An optional piece: nothing, or its tree.
pub fn opt<T>(x: Option<&T>, f: impl FnOnce(&T) -> Res<N>) -> Res<N> {
    x.map_or_else(|| Ok(null()), f)
}
/// A rational's text: `n` or `n/d`.
pub fn rtext(v: &Rational) -> String {
    if v.is_integer() {
        v.numerator().to_string_decimal()
    } else {
        format!(
            "{}/{}",
            v.numerator().to_string_decimal(),
            v.denominator().to_string_decimal()
        )
    }
}

/// Rationals as the parity text prints them: comma-joined, `-` when none.
pub fn qs(vs: &[Rational]) -> N {
    let s = vs.iter().map(rtext).collect::<Vec<_>>().join(",");
    text(if s.is_empty() { "-" } else { &s })
}

/// A tower element; its height is its polynomials' arity.
pub fn el(e: &Element) -> N {
    let arity = e.den.terms().first().map_or(0, |t| t.powers.len());
    Rc::new(Node::Element(arity, e.clone()))
}
/// Elements.
pub fn els(es: &[Element]) -> N {
    list(es.iter().map(el).collect())
}
/// A polynomial over a level: its coefficients.
pub fn poly(p: &Poly<Element>) -> N {
    els(p.coefficients())
}
/// Polynomials.
pub fn polys(ps: &[Poly<Element>]) -> N {
    list(ps.iter().map(poly).collect())
}
/// A division.
pub fn div(d: &Division<Element>) -> N {
    list(alloc::vec![poly(&d.quotient), poly(&d.remainder)])
}
/// Divisions.
pub fn divs(ds: &[Division<Element>]) -> N {
    list(ds.iter().map(div).collect())
}
/// A Bezout identity.
pub fn bez(b: &Bezout<Element>) -> N {
    list(alloc::vec![poly(&b.gcd), poly(&b.s), poly(&b.t)])
}
/// A derivative.
pub fn der(d: &Derivative) -> N {
    list(alloc::vec![el(&d.input), el(&d.derivative)])
}
/// Derivatives.
pub fn ders(ds: &[Derivative]) -> N {
    list(ds.iter().map(der).collect())
}

/// A polynomial over Q: its coefficients.
pub fn qpoly(p: &Poly<Rational>) -> N {
    list(p.coefficients().iter().map(rational).collect())
}
/// A Bezout identity over Q.
pub fn qbez(b: &Bezout<Rational>) -> N {
    list(alloc::vec![qpoly(&b.gcd), qpoly(&b.s), qpoly(&b.t)])
}
/// A multivariate polynomial over Q, with its arity.
pub fn mv(arity: usize, p: &Mv<Rational>) -> N {
    Rc::new(Node::Poly(arity, p.terms().to_vec()))
}
/// A multivariate polynomial over Z, as one over Q.
pub fn zpoly(arity: usize, p: &ZPoly) -> N {
    let terms = p
        .terms()
        .iter()
        .map(|t| Term {
            powers: t.powers.clone(),
            coefficient: Rational::integer(t.coefficient.clone()),
        })
        .collect();
    Rc::new(Node::Poly(arity, terms))
}
/// An element of Q(x), as one of height 1.
pub fn qx(ctx: &mut Ctx, q: &QxElement) -> Res<N> {
    Ok(el(&crate::tower_relations::from_qx(
        ctx,
        &Tower { levels: Vec::new() },
        q,
    )?))
}
/// Integers.
pub fn ints(ns: &[BigInt]) -> N {
    list(ns.iter().cloned().map(int).collect())
}
/// Machine integers.
pub fn nums(ns: &[usize]) -> N {
    list(ns.iter().map(|&n| num(n as u64)).collect())
}
/// A matrix over Q.
pub fn qmatrix(m: &[Vec<Rational>]) -> N {
    list(m.iter().map(|r| list(r.iter().map(rational).collect())).collect())
}

/// A radical relation, as the parity text prints it.
pub fn relation(b: &RadicalRelation) -> N {
    let join = |vs: &[Rational]| vs.iter().map(rtext).collect::<Vec<_>>().join(",");
    let powers = b.powers.iter().map(ToString::to_string).collect::<Vec<_>>().join(",");
    text(&format!(
        "{}|{}|{}|{powers}",
        join(&b.coefficients),
        join(&b.valuations),
        b.index
    ))
}

// ---------------------------------------------------------------------------------------------------------------
// Rust's own certificates.

/// A linear system over Q.
pub fn system(s: &LinearSystem<Rational>) -> N {
    list(alloc::vec![
        num(s.columns as u64),
        qmatrix(&s.matrix),
        list(s.rhs.iter().map(rational).collect())
    ])
}
/// An elimination over Q.
pub fn linear(s: &LinearSolution<Rational>) -> N {
    let ops = s
        .operations
        .iter()
        .map(|op| match op {
            RowOperation::Swap { target, source } => {
                list(alloc::vec![text("swap"), num(*target as u64), num(*source as u64)])
            }
            RowOperation::Scale { target, factor } => {
                list(alloc::vec![text("scale"), num(*target as u64), rational(factor)])
            }
            RowOperation::Add { target, source, factor } => list(alloc::vec![
                text("add"),
                num(*target as u64),
                num(*source as u64),
                rational(factor)
            ]),
        })
        .collect();
    let outcome = match &s.outcome {
        Outcome::Consistent { particular, nullspace } => list(alloc::vec![
            text("consistent"),
            list(particular.iter().map(rational).collect()),
            qmatrix(nullspace)
        ]),
        Outcome::Inconsistent { witness } => list(alloc::vec![
            text("inconsistent"),
            list(witness.iter().map(rational).collect())
        ]),
    };
    list(alloc::vec![list(ops), qmatrix(&s.reduced), nums(&s.pivots), outcome])
}
/// A rank-block solution.
pub fn compact(s: &CompactSolution) -> N {
    let outcome = match &s.outcome {
        CompactOutcome::Consistent(p) => list(alloc::vec![text("consistent"), list(p.iter().map(rational).collect())]),
        CompactOutcome::Inconsistent(w) => list(alloc::vec![
            text("inconsistent"),
            list(w.iter().map(rational).collect())
        ]),
    };
    list(alloc::vec![
        nums(&s.rows),
        nums(&s.pivots),
        qmatrix(&s.inverse),
        qmatrix(&s.nullspace),
        outcome
    ])
}
/// A descent to Q.
pub fn descended(d: &Descended) -> N {
    let rows = d
        .rows
        .iter()
        .map(|r| {
            let arity = r.denominator.terms().first().map_or(0, |t| t.powers.len());
            list(alloc::vec![
                zpoly(arity, &r.denominator),
                list(r.quotients.iter().map(|q| zpoly(arity, q)).collect()),
                list(r.cleared.iter().map(|q| zpoly(arity, q)).collect()),
                list(
                    r.support
                        .iter()
                        .map(|p| list(p.iter().map(|&x| num(x)).collect()))
                        .collect()
                ),
            ])
        })
        .collect();
    list(alloc::vec![list(rows), system(&d.system)])
}
/// A square-free decomposition over Q.
pub fn square_free(s: &SquareFree<Rational>) -> N {
    let factors = s
        .factors
        .iter()
        .map(|f| list(alloc::vec![qpoly(&f.factor), num(f.multiplicity)]))
        .collect();
    list(alloc::vec![rational(&s.scalar), list(factors)])
}
/// Positive integer roots with their certificate.
pub fn integer_roots(r: &IntegerRoots) -> N {
    let lifting = r.lifting.as_ref().map_or_else(null, |l| {
        list(alloc::vec![
            num(l.prime),
            list(l.residues.iter().map(|&x| num(x)).collect()),
            int(l.modulus.clone()),
            ints(&l.lifts),
        ])
    });
    list(alloc::vec![square_free(&r.decomposition), ints(&r.roots), lifting])
}
fn step(s: &Step) -> N {
    list(alloc::vec![
        num(s.coefficient as u64),
        num(s.low),
        num(s.high),
        list(s.transform.iter().map(|row| ints(row)).collect()),
        num(s.kept as u64),
    ])
}
fn certificate(c: &Certificate) -> N {
    let lattice = c
        .lattice
        .as_ref()
        .map_or_else(null, |chain| list(chain.steps.iter().map(step).collect()));
    list(alloc::vec![
        num(c.prime),
        list(
            c.modular
                .iter()
                .map(|p| list(p.coefficients().iter().map(|&x| num(x)).collect()))
                .collect()
        ),
        int(c.modulus.clone()),
        list(c.lifted.iter().map(|l| ints(l)).collect()),
        list(c.subsets.iter().map(|s| nums(s)).collect()),
        lattice,
    ])
}
/// A rank witness: its rows, columns and the minor's inverse.
pub fn rank_witness(w: &crate::lecerf::RankWitness) -> N {
    list(alloc::vec![nums(&w.rows), nums(&w.columns), qmatrix(&w.inverse)])
}
fn residues(p: &Poly<u64>) -> N {
    list(p.coefficients().iter().map(|&x| num(x)).collect())
}
fn pratt(w: &crate::irreducible::Pratt) -> N {
    list(alloc::vec![
        int(w.base.clone()),
        list(
            w.factors
                .iter()
                .map(|(q, e, sub)| list(alloc::vec![
                    int(q.clone()),
                    num(*e),
                    sub.as_ref().map_or_else(null, pratt)
                ]))
                .collect()
        )
    ])
}
fn shortcut(s: &crate::irreducible::Shortcut) -> N {
    use crate::irreducible::Shortcut;
    let patterns = |ps: &[crate::irreducible::Pattern]| {
        list(
            ps.iter()
                .map(|p| {
                    list(alloc::vec![
                        num(p.prime),
                        list(p.factors.iter().map(residues).collect())
                    ])
                })
                .collect(),
        )
    };
    match s {
        Shortcut::Patterns(ps) => list(alloc::vec![text("patterns"), patterns(ps)]),
        Shortcut::Witness {
            patterns: ps,
            bound,
            point,
            prime,
            pratt: w,
        } => list(alloc::vec![
            text("witness"),
            patterns(ps),
            rational(bound),
            int(point.clone()),
            int(prime.clone()),
            w.as_ref().map_or_else(null, pratt)
        ]),
    }
}
/// A certified univariate factorization over Z (with a shortcut in place of the evidence when it has one).
pub fn certified(c: &Certified) -> N {
    let evidence = match (&c.certificate, &c.shortcut) {
        (_, Some(s)) => shortcut(s),
        (Some(z), None) => certificate(z),
        (None, None) => null(),
    };
    list(alloc::vec![list(c.factors.iter().map(|f| ints(f)).collect()), evidence])
}
/// The arity of a multivariate polynomial (0 when zero).
fn arity_of(p: &Mv<Rational>) -> usize {
    p.terms().first().map_or(0, |t| t.powers.len())
}
fn mvs(ps: &[Mv<Rational>]) -> N {
    list(ps.iter().map(|p| mv(arity_of(p), p)).collect())
}
/// Irreducible factors with their evidence. Line and multivariate evidence with a rank witness (9A G2a) end with it
/// (six and five items after the tag); without one (proofs written before) they keep their old five and four.
pub fn factored(f: &Factored) -> N {
    let evidence = match &f.evidence {
        Evidence::Linear => list(alloc::vec![text("linear")]),
        Evidence::Univariate(c) => list(alloc::vec![text("univariate"), certified(c)]),
        Evidence::Bivariate {
            point,
            image,
            lifted,
            witness,
        } => list(alloc::vec![
            text("bivariate"),
            ints(point),
            certified(image),
            mvs(lifted),
            rank_witness(witness)
        ]),
        Evidence::Line {
            slopes,
            shifts,
            direction,
            image,
            lifted,
            witness,
        } => {
            let mut items = alloc::vec![
                text("line"),
                ints(slopes),
                ints(shifts),
                ints(direction),
                certified(image),
                mvs(lifted)
            ];
            items.extend(witness.as_ref().map(rank_witness));
            list(items)
        }
        Evidence::Multivariate {
            slopes,
            shifts,
            image,
            lifted,
            witness,
        } => {
            let mut items = alloc::vec![
                text("multivariate"),
                ints(slopes),
                ints(shifts),
                certified(image),
                mvs(lifted)
            ];
            items.extend(witness.as_ref().map(rank_witness));
            list(items)
        }
    };
    list(alloc::vec![mvs(&f.factors), evidence])
}
/// A factorization over a tower field.
pub fn tower_factorization(f: &TowerFactorization) -> N {
    let factors = f
        .factors
        .iter()
        .map(|(cs, m)| list(alloc::vec![els(cs), num(*m)]))
        .collect();
    let components = f
        .components
        .iter()
        .map(|c| {
            list(alloc::vec![
                mv(arity_of(&c.working), &c.working),
                num(c.multiplicity),
                factored(&c.factored)
            ])
        })
        .collect();
    list(alloc::vec![el(&f.unit), list(factors), list(components)])
}
/// An ordered factorization over Q with its evidence.
pub fn rational_factorization(e: &RationalFactorEvidence) -> N {
    let f = &e.factorization;
    let factors = f
        .factors
        .iter()
        .map(|(g, m)| list(alloc::vec![qpoly(g), num(*m)]))
        .collect();
    let parts = e
        .parts
        .iter()
        .map(|p| {
            list(alloc::vec![
                ints(&p.integral),
                num(p.multiplicity),
                certified(&p.certified)
            ])
        })
        .collect();
    list(alloc::vec![rational(&f.unit), list(factors), list(parts)])
}
/// The relations over Q(x) with their evidence.
pub fn log_relations(r: &LogRelations) -> N {
    list(alloc::vec![
        list(r.factorizations.iter().map(rational_factorization).collect()),
        list(r.factors.iter().map(qpoly).collect()),
        qpoly(&r.denominator),
        list(r.columns.iter().map(qpoly).collect()),
        linear(&r.linear),
        list(r.basis.iter().map(relation).collect()),
        r.projection.as_ref().map_or_else(null, linear),
        qmatrix(&r.independence),
    ])
}
fn q_resonance(r: &QResonance) -> N {
    list(alloc::vec![
        qbez(&r.leading_unit),
        qpoly(&r.resultant),
        integer_roots(&r.integers),
        list(r.splits.iter().map(qbez).collect()),
    ])
}
/// The universal denominator over Q(x) with its evidence.
pub fn rde_denominator(d: &RdeDenominator) -> N {
    list(alloc::vec![
        square_free(&d.decomposition),
        list(alloc::vec![qpoly(&d.cofactors.0), qpoly(&d.cofactors.1)]),
        list(d.splits.iter().map(|b| list(b.iter().map(qbez).collect())).collect()),
        list(
            d.resonance
                .iter()
                .map(|r| r.as_ref().map_or_else(null, q_resonance))
                .collect()
        ),
        qpoly(&d.denominator),
    ])
}
/// A triple A·y′ + B·y = C over Q.
pub fn triple(t: &Triple) -> N {
    list(alloc::vec![qpoly(&t.a), qpoly(&t.b), qpoly(&t.c)])
}
/// The parametric RDE over Q(x) with its evidence.
pub fn parametric_rde(ctx: &mut Ctx, p: &ParametricRde) -> Res<N> {
    let family = match &p.family {
        None => null(),
        Some((first, rest)) => {
            let mut pairs = Vec::with_capacity(rest.len() + 1);
            for x in core::iter::once(first).chain(rest) {
                pairs.push(list(alloc::vec![qs(&x.coefficients), qx(ctx, &x.value)?]));
            }
            list(pairs)
        }
    };
    Ok(list(alloc::vec![
        qpoly(&p.clearing),
        qpoly(&p.denominator),
        rde_denominator(&p.bound_evidence),
        triple(&p.equation),
        int(p.bound.clone()),
        linear(&p.linear),
        family,
    ]))
}
/// Limited integration over Q(x) with its evidence.
pub fn q_limited(ctx: &mut Ctx, l: &QLimited) -> Res<N> {
    let mut reductions = Vec::with_capacity(l.reductions.len());
    for (part, residual, normal) in &l.reductions {
        reductions.push(list(alloc::vec![qx(ctx, part)?, qx(ctx, residual)?, qbez(normal)]));
    }
    let family = match &l.family {
        None => null(),
        Some((first, rest)) => {
            let mut pairs = Vec::with_capacity(rest.len() + 1);
            for x in core::iter::once(first).chain(rest) {
                pairs.push(list(alloc::vec![qs(&x.coefficients), qx(ctx, &x.primitive)?]));
            }
            list(pairs)
        }
    };
    Ok(list(alloc::vec![
        list(reductions),
        qpoly(&l.denominator),
        linear(&l.linear),
        family
    ]))
}

// ---------------------------------------------------------------------------------------------------------------
// The bottom layer (PORT3 G5a).

/// A polynomial's valuation.
pub fn valuation(v: &Valuation) -> N {
    list(alloc::vec![
        v.order.map_or_else(null, num),
        poly(&v.unit),
        divs(&v.divisions)
    ])
}
/// A fraction's valuation.
pub fn fraction_valuation(f: &FractionValuation) -> N {
    list(alloc::vec![
        f.order.map_or_else(null, signed),
        valuation(&f.numerator),
        valuation(&f.denominator)
    ])
}
fn roots(r: &TowerRoots) -> N {
    match &r.roots {
        None => text("all"),
        Some(rs) => ints(rs),
    }
}
fn roots_own(r: &TowerRoots) -> N {
    let signed = r.signed.as_ref().map_or_else(null, |s| {
        list(alloc::vec![
            integer_roots(&s.positive),
            integer_roots(&s.negative),
            flag(s.zero)
        ])
    });
    list(alloc::vec![
        descended(&r.comparison),
        list(r.gcds.iter().map(qbez).collect()),
        qpoly(&r.polynomial),
        signed
    ])
}
/// A normal pole's resonance.
pub fn pole(r: &PoleResonance) -> N {
    list(alloc::vec![
        fraction_valuation(&r.valuation),
        der(&r.derivative),
        bez(&r.normal),
        bez(&r.inverse),
        div(&r.residue),
        div(&r.derivative_remainder),
        els(&r.indicial),
        roots(&r.roots),
        r.positive.clone().map_or_else(null, int),
        own(alloc::vec![roots_own(&r.roots)]),
    ])
}
/// A constant's extraction.
pub fn constant(e: &ConstantExtraction) -> N {
    list(alloc::vec![divs(&e.divisions), rational(&e.constant)])
}
