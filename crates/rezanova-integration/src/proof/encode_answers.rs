// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The answers' evidence as proof trees (PORT3 G5c): the transcendental decision (laid out as the parity vectors print
//! it, with Rust's own pieces last), the compact elementary proof, the certified tower, and G2b's logarithmic and G4a's
//! hyperexponential decisions (Rust's own trees: their answers are compared with TypeScript's elsewhere).

use alloc::format;
use alloc::string::ToString;
use alloc::vec::Vec;

use crate::admission::{ExponentialAdmission, FirstElement, QxElement};
use crate::decision::Candidate;
use crate::execution::{Ctx, Res};
use crate::exp_certificate::{ChainStep, RdeCertificate};
use crate::first_primitive::{FirstCondition, FirstPrimitive};
use crate::first_residue::LogTerm;
use crate::hyper_decision::HyperDecision;
use crate::log_admission::{LogarithmicAdmission, ResidueSide};
use crate::log_decision::LogCandidate;
use crate::poly::Poly;
use crate::rational_function::Fraction;
use crate::tower::{Element, Tower};
use crate::tower_admission::{CertifiedTower, Construction, FirstLevel, LevelProof};
use crate::tower_conditions::TowerConditions;
use crate::tower_decision::{DecisionKind, LevelDecision, Stage, TranscendentalDecision};
use crate::tower_decision_check::{CompactElementary, PrimitiveDerivative, ResidueChain};
use crate::tower_field::{from_level, level_field};
use crate::tower_level::{LaurentReduction, Level, PolynomialReduction};

use super::encode::{
    N, bez, constant, der, ders, el, els, int, ints, list, null, num, own, poly, q_limited, qbez, qpoly, qs, qx,
    rational, signed, square_free, text, triple,
};
use super::encode_rde::Enc;

/// A level element (a fraction over the level below), flat.
fn lel(ctx: &mut Ctx, field: &Level<'_>, f: &Fraction<Element>) -> Res<N> {
    Ok(el(&from_level(ctx, field, f)?))
}

fn lels(ctx: &mut Ctx, field: &Level<'_>, p: &Poly<Fraction<Element>>) -> Res<N> {
    let mut out = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        out.push(lel(ctx, field, c)?);
    }
    Ok(list(out))
}

fn term(ctx: &mut Ctx, field: &Level<'_>, t: &LogTerm<Element>) -> Res<N> {
    Ok(list(alloc::vec![
        qs(t.modulus.coefficients()),
        qs(t.weight.coefficients()),
        lels(ctx, field, &t.argument)?,
        lel(ctx, field, &t.norm)?,
    ]))
}

fn terms(ctx: &mut Ctx, field: &Level<'_>, ts: &[LogTerm<Element>]) -> Res<N> {
    let mut out = Vec::with_capacity(ts.len());
    for t in ts {
        out.push(term(ctx, field, t)?);
    }
    Ok(list(out))
}

/// An antiderivative at a level.
pub fn primitive(ctx: &mut Ctx, field: &Level<'_>, p: &FirstPrimitive<Element>) -> Res<N> {
    Ok(list(alloc::vec![
        lel(ctx, field, &p.field_part)?,
        terms(ctx, field, &p.terms)?
    ]))
}

/// An antiderivative's derivative evidence at a level.
pub fn primitive_derivative(ctx: &mut Ctx, field: &Level<'_>, d: &PrimitiveDerivative) -> Res<N> {
    let mut out = Vec::with_capacity(d.terms.len());
    for t in &d.terms {
        out.push(list(alloc::vec![
            ders(&t.coefficients),
            lels(ctx, field, &t.certificate.log_derivative)?,
            lel(ctx, field, &t.certificate.trace)?,
            own(alloc::vec![lels(ctx, field, &t.certificate.inverse)?]),
        ]));
    }
    Ok(list(alloc::vec![der(&d.field), list(out), el(&d.derivative)]))
}

fn nested(p: &Poly<Poly<Element>>) -> N {
    list(p.coefficients().iter().map(poly).collect())
}

fn chain(c: &ResidueChain) -> N {
    let steps = c
        .chain
        .iter()
        .map(|s| {
            list(alloc::vec![
                nested(&s.quotient),
                nested(&s.next),
                s.principal.as_ref().map_or_else(null, poly)
            ])
        })
        .collect();
    list(alloc::vec![
        ders(&c.coefficients),
        el(&c.scalar),
        list(steps),
        own(alloc::vec![der(&c.denominator), bez(&c.normal)]),
    ])
}

fn residue(ctx: &mut Ctx, field: &Level<'_>, d: &LevelDecision) -> Res<N> {
    let Some(r) = &d.residue else {
        return Ok(null());
    };
    let chain = match (&d.evidence.chain, r.residue.nonconstant) {
        (Some(c), Some(_)) => chain(c),
        _ => null(),
    };
    Ok(list(alloc::vec![
        els(r.residue.monic.coefficients()),
        r.residue.nonconstant.map_or_else(null, |i| num(i as u64)),
        list(r.descent.iter().map(constant).collect()),
        terms(ctx, field, &r.residue.terms)?,
        chain,
    ]))
}

fn polynomial(enc: &mut Enc<'_>, p: &PolynomialReduction) -> Res<N> {
    let mut steps = Vec::with_capacity(p.steps.len());
    for s in &p.steps {
        steps.push(list(alloc::vec![
            num(s.degree),
            el(&s.leading),
            enc.limited(&s.limited)?,
            s.correction.as_ref().map_or_else(null, el),
            s.derivative.as_ref().map_or_else(null, der),
        ]));
    }
    Ok(list(alloc::vec![
        list(steps),
        el(&p.field_part),
        p.remainder.as_ref().map_or_else(null, el),
        p.failure.map_or_else(null, |i| num(i as u64)),
    ]))
}

fn laurent(enc: &mut Enc<'_>, p: &LaurentReduction) -> Res<N> {
    let mut steps = Vec::with_capacity(p.steps.len());
    for s in &p.steps {
        steps.push(list(alloc::vec![
            signed(s.power),
            el(&s.coefficient),
            enc.parametric(&s.rde)?,
            s.correction.as_ref().map_or_else(null, el),
            s.derivative.as_ref().map_or_else(null, der),
        ]));
    }
    Ok(list(alloc::vec![
        list(p.powers.iter().map(|&k| signed(k)).collect()),
        list(steps),
        el(&p.field_part),
        el(&p.remainder),
        p.failure.map_or_else(null, |i| num(i as u64)),
    ]))
}

/// Conditions of a transcendental decision: each entry `[category path value]`.
pub fn tower_conditions(enc: &mut Enc<'_>, cs: &TowerConditions) -> Res<N> {
    enc.restrictions(4, cs, |c| {
        list(alloc::vec![text(c.category.name()), text(&c.path), el(&c.value)])
    })
}

/// PORT1's rational decision (Rust's own).
pub fn candidate(ctx: &mut Ctx, c: &Candidate) -> Res<N> {
    let terms = c
        .terms
        .iter()
        .map(|t| {
            list(alloc::vec![
                qpoly(&t.modulus),
                qpoly(&t.weight),
                list(t.argument.coefficients().iter().map(qpoly).collect()),
                qpoly(&t.norm),
            ])
        })
        .collect();
    let k = &c.conditions;
    Ok(list(alloc::vec![
        qx(ctx, &c.input)?,
        qx(ctx, &c.rational_part)?,
        list(terms),
        list(alloc::vec![
            qpoly(&k.input_denominator),
            qpoly(&k.rational_denominator),
            list(k.log_norms.iter().map(qpoly).collect()),
        ]),
    ]))
}

/// One level of a decision.
fn level(enc: &mut Enc<'_>, tower: &Tower, d: &LevelDecision) -> Res<N> {
    let field = level_field(tower, d.height)?;
    let ctx = &mut *enc.ctx;
    let stage = match d.stage {
        Stage::Rational => "rational",
        Stage::Logarithmic => "logarithmic",
        Stage::Exponential => "exponential",
    };
    let kind = match d.kind {
        DecisionKind::Elementary => "elementary",
        DecisionKind::NonElementary => "non-elementary",
    };
    let hermite = match (&d.hermite, &d.evidence.hermite) {
        (Some(h), Some(dv)) => list(alloc::vec![
            lel(ctx, &field, &h.field_part)?,
            der(dv),
            lel(ctx, &field, &h.laurent)?,
            lel(ctx, &field, &h.residual)?,
        ]),
        _ => null(),
    };
    let residue = residue(ctx, &field, d)?;
    let remainder = match (&d.remainder, &d.evidence.logarithms) {
        (Some(r), Some(ld)) => list(alloc::vec![
            primitive(ctx, &field, &r.logarithms)?,
            primitive_derivative(ctx, &field, ld)?,
            el(&r.value),
        ]),
        _ => null(),
    };
    let embedding = match &d.embedding {
        None => null(),
        Some(p) => primitive(ctx, &field, p)?,
    };
    let answer = match &d.primitive {
        None => null(),
        Some(p) => primitive(ctx, &field, p)?,
    };
    let derivative = match &d.evidence.primitive {
        None => null(),
        Some(p) => primitive_derivative(ctx, &field, p)?,
    };
    let obstruction = d.obstruction.as_ref().map_or_else(null, |o| {
        let index = o
            .index
            .map_or_else(|| alloc::string::String::from("-"), |i| i.to_string());
        text(&format!("{}@{index}@{}", o.kind.name(), o.level))
    });
    let rational = match &d.rational {
        None => null(),
        Some(c) => candidate(ctx, c)?,
    };
    let polynomial = match &d.polynomial {
        None => null(),
        Some(p) => polynomial(enc, p)?,
    };
    let laurent = match &d.laurent {
        None => null(),
        Some(p) => laurent(enc, p)?,
    };
    let conditions = tower_conditions(enc, &d.conditions)?;
    Ok(list(alloc::vec![
        text(stage),
        text(kind),
        el(&d.input),
        hermite,
        residue,
        remainder,
        polynomial,
        laurent,
        embedding,
        answer,
        derivative,
        obstruction,
        own(alloc::vec![
            rational,
            conditions,
            d.hermite.as_ref().map_or_else(null, |h| num(h.power as u64)),
            d.residue
                .as_ref()
                .and_then(|r| r.residue.decomposition.as_ref())
                .map_or_else(null, square_free),
        ]),
    ]))
}

/// A transcendental decision, every level from the top.
pub fn decision(enc: &mut Enc<'_>, tower: &Tower, d: &TranscendentalDecision) -> Res<N> {
    let mut levels = Vec::with_capacity(d.levels.len());
    for l in &d.levels {
        levels.push(level(enc, tower, l)?);
    }
    Ok(list(levels))
}

/// A compact elementary proof (Rust's own layout).
pub fn compact_elementary(enc: &mut Enc<'_>, tower: &Tower, height: usize, c: &CompactElementary) -> Res<N> {
    let field = level_field(tower, height)?;
    let primitive = primitive(enc.ctx, &field, &c.primitive)?;
    let derivative = primitive_derivative(enc.ctx, &field, &c.derivative)?;
    Ok(list(alloc::vec![
        el(&c.input),
        primitive,
        tower_conditions(enc, &c.conditions)?,
        derivative
    ]))
}

/// PORT2's exponential admission over Q(x).
pub fn exponential_admission(ctx: &mut Ctx, a: &ExponentialAdmission) -> Res<N> {
    let mut arguments = Vec::with_capacity(a.arguments.len());
    for x in &a.arguments {
        arguments.push(qx(ctx, x)?);
    }
    Ok(list(alloc::vec![
        qx(ctx, &a.argument)?,
        qx(ctx, &a.derivative)?,
        text(a.obstruction.name()),
        square_free(&a.denominator),
        list(a.conditions.iter().map(qpoly).collect()),
        list(arguments),
        ints(&a.exponents),
    ]))
}

/// PORT3 G2b's logarithmic admission over Q(x).
pub fn logarithmic_admission(ctx: &mut Ctx, a: &LogarithmicAdmission) -> Res<N> {
    Ok(list(alloc::vec![
        qx(ctx, &a.argument)?,
        qx(ctx, &a.derivative)?,
        square_free(&a.numerator),
        square_free(&a.denominator),
        text(match a.side {
            ResidueSide::Numerator => "numerator",
            ResidueSide::Denominator => "denominator",
        }),
        int(a.residue.clone()),
        list(a.conditions.iter().map(qpoly).collect()),
    ]))
}

fn construction(c: &Construction) -> N {
    let (kind, a) = match c {
        Construction::Logarithm(a) => ("logarithm", a),
        Construction::Exponential(a) => ("exponential", a),
        Construction::Primitive(a) => ("primitive", a),
        Construction::Hyperexponential(a) => ("hyperexponential", a),
    };
    list(alloc::vec![text(kind), el(a)])
}

/// A certified tower: each level's admission route and evidence, bottom first.
pub fn tower(enc: &mut Enc<'_>, certified: &CertifiedTower) -> Res<N> {
    let mut levels = Vec::with_capacity(certified.proofs().len());
    for proof in certified.proofs() {
        levels.push(match proof {
            LevelProof::FirstLevel(f) => match &**f {
                FirstLevel::Exponential(a) => list(alloc::vec![
                    text("first-exponential"),
                    exponential_admission(enc.ctx, a)?
                ]),
                FirstLevel::Logarithmic(a) => {
                    list(alloc::vec![text("first-logarithm"), logarithmic_admission(enc.ctx, a)?])
                }
            },
            LevelProof::Recursive(e) => list(alloc::vec![
                text("recursive"),
                construction(&e.construction),
                enc.recursive_admission(e)?
            ]),
            LevelProof::Structured(e) => list(alloc::vec![
                text("structured"),
                construction(&e.construction),
                enc.structured_admission(e)?
            ]),
        });
    }
    Ok(list(levels))
}

// ---------------------------------------------------------------------------------------------------------------
// G2b's logarithmic and G4a's hyperexponential decisions.

/// An element of Q(x)(t): its numerator's and denominator's coefficients in Q(x).
pub fn first(ctx: &mut Ctx, e: &FirstElement) -> Res<N> {
    let mut sides = Vec::with_capacity(2);
    for p in [e.numerator(), e.denominator()] {
        let mut cs = Vec::with_capacity(p.coefficients().len());
        for c in p.coefficients() {
            cs.push(qx(ctx, c)?);
        }
        sides.push(list(cs));
    }
    Ok(list(sides))
}

fn qxs(ctx: &mut Ctx, p: &Poly<QxElement>) -> Res<N> {
    let mut cs = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        cs.push(qx(ctx, c)?);
    }
    Ok(list(cs))
}

fn first_term(ctx: &mut Ctx, t: &LogTerm) -> Res<N> {
    let mut argument = Vec::with_capacity(t.argument.coefficients().len());
    for c in t.argument.coefficients() {
        argument.push(first(ctx, c)?);
    }
    Ok(list(alloc::vec![
        qpoly(&t.modulus),
        qpoly(&t.weight),
        list(argument),
        first(ctx, &t.norm)?
    ]))
}

fn first_primitive(ctx: &mut Ctx, p: &FirstPrimitive) -> Res<N> {
    let mut terms = Vec::with_capacity(p.terms.len());
    for t in &p.terms {
        terms.push(first_term(ctx, t)?);
    }
    Ok(list(alloc::vec![first(ctx, &p.field_part)?, list(terms)]))
}

fn first_conditions(ctx: &mut Ctx, cs: &[FirstCondition]) -> Res<N> {
    let mut out = Vec::with_capacity(cs.len());
    for c in cs {
        out.push(list(alloc::vec![
            text(c.category.name()),
            text(&c.path),
            first(ctx, &c.value)?
        ]));
    }
    Ok(list(out))
}

fn log_chain(ctx: &mut Ctx, c: &crate::log_decision::ResidueChain) -> Res<N> {
    let mut steps = Vec::with_capacity(c.chain.len());
    for s in &c.chain {
        let s: &ChainStep = s;
        let nest = |ctx: &mut Ctx, p: &Poly<Poly<QxElement>>| -> Res<N> {
            let mut out = Vec::with_capacity(p.coefficients().len());
            for x in p.coefficients() {
                out.push(qxs(ctx, x)?);
            }
            Ok(list(out))
        };
        let principal = match &s.principal {
            None => null(),
            Some(p) => qxs(ctx, p)?,
        };
        steps.push(list(alloc::vec![
            nest(ctx, &s.quotient)?,
            nest(ctx, &s.next)?,
            principal
        ]));
    }
    Ok(list(alloc::vec![
        list(alloc::vec![qxs(ctx, &c.normal.0)?, qxs(ctx, &c.normal.1)?]),
        list(steps),
        qx(ctx, &c.scalar)?,
    ]))
}

/// G2b's logarithmic decision with its evidence.
pub fn log_candidate(ctx: &mut Ctx, c: &LogCandidate) -> Res<N> {
    let h = &c.hermite;
    let hermite = list(alloc::vec![
        num(h.power as u64),
        first(ctx, &h.field_part)?,
        first(ctx, &h.laurent)?,
        first(ctx, &h.residual)?,
    ]);
    let residue = match &c.residue {
        None => null(),
        Some(r) => {
            let mut ts = Vec::with_capacity(r.terms.len());
            for t in &r.terms {
                ts.push(first_term(ctx, t)?);
            }
            list(alloc::vec![
                qxs(ctx, &r.monic)?,
                r.nonconstant.map_or_else(null, |i| num(i as u64)),
                r.decomposition.as_ref().map_or_else(null, square_free),
                list(ts),
            ])
        }
    };
    let remainder = match &c.remainder {
        None => null(),
        Some(r) => {
            let red = &r.reduction;
            let mut steps = Vec::with_capacity(red.steps.len());
            for s in &red.steps {
                let correction = match &s.correction {
                    None => null(),
                    Some(x) => first(ctx, x)?,
                };
                let next = match &s.next {
                    None => null(),
                    Some(x) => first(ctx, x)?,
                };
                steps.push(list(alloc::vec![
                    num(s.degree as u64),
                    first(ctx, &s.input)?,
                    qx(ctx, &s.leading)?,
                    q_limited(ctx, &s.limited)?,
                    correction,
                    next,
                ]));
            }
            let remainder = match &red.remainder {
                None => null(),
                Some(x) => qx(ctx, x)?,
            };
            list(alloc::vec![
                first_primitive(ctx, &r.logarithms)?,
                first(ctx, &r.derivative)?,
                first(ctx, &r.polynomial)?,
                list(alloc::vec![
                    first(ctx, &red.input)?,
                    list(steps),
                    first(ctx, &red.field_part)?,
                    remainder,
                    red.failure.map_or_else(null, |i| num(i as u64)),
                ]),
            ])
        }
    };
    let rational = match &c.rational {
        None => null(),
        Some(x) => candidate(ctx, x)?,
    };
    let embedding = match &c.embedding {
        None => null(),
        Some(p) => first_primitive(ctx, p)?,
    };
    let answer = match &c.primitive {
        None => null(),
        Some(p) => first_primitive(ctx, p)?,
    };
    let chain = match &c.chain {
        None => null(),
        Some(x) => log_chain(ctx, x)?,
    };
    Ok(list(alloc::vec![
        hermite,
        residue,
        text(c.kind.name()),
        remainder,
        rational,
        embedding,
        answer,
        first_conditions(ctx, &c.conditions)?,
        chain,
    ]))
}

/// PORT2's certificate that a Risch equation has no solution in Q(x).
pub fn rde_certificate(c: &RdeCertificate) -> N {
    list(alloc::vec![
        triple(&c.cleared),
        square_free(&c.decomposition),
        list(alloc::vec![qpoly(&c.square_free.0), qpoly(&c.square_free.1)]),
        list(c.splits.iter().map(|b| list(b.iter().map(qbez).collect())).collect()),
        triple(&c.polynomial),
        list(c.witness.iter().map(rational).collect()),
    ])
}

/// G4a's hyperexponential decision with its evidence.
pub fn hyper(ctx: &mut Ctx, d: &HyperDecision) -> Res<N> {
    let mut aliases = Vec::with_capacity(d.field.aliases.len());
    for a in &d.field.aliases {
        aliases.push(first(ctx, a)?);
    }
    let primitive = match &d.primitive {
        None => null(),
        Some((y, v)) => list(alloc::vec![qx(ctx, y)?, first(ctx, v)?]),
    };
    let k = &d.conditions;
    Ok(list(alloc::vec![
        exponential_admission(ctx, &d.field.admission)?,
        list(aliases),
        first(ctx, &d.alias)?,
        first(ctx, &d.integrand)?,
        primitive,
        list(alloc::vec![
            qpoly(&k.coefficient_denominator),
            qpoly(&k.exponent_denominator),
            k.primitive_coefficient_denominator.as_ref().map_or_else(null, qpoly),
        ]),
        d.certificate.as_ref().map_or_else(null, rde_certificate),
    ]))
}
