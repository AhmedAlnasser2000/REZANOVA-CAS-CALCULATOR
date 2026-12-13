// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Reading the answers' evidence back from proof trees (PORT3 G5c): the inverse of [`super::encode_answers`]. A level's
//! fractions are read flat at the level's height and viewed over the level below, as they were written.

use alloc::string::String;
use alloc::vec::Vec;

use crate::admission::{AdmittedField, ExponentialAdmission, FirstElement, FirstField, Obstruction, Qx, QxElement};
use crate::decision::{Candidate, Conditions as RationalConditions};
use crate::differential::Monomial;
use crate::execution::{Ctx, Res, demand, fail};
use crate::exp_certificate::{ChainStep, RdeCertificate};
use crate::field::{IntegralDomain, RationalField};
use crate::first_hermite::FirstHermite;
use crate::first_primitive::{Category, FirstCondition, FirstPrimitive, LogTermCertificate};
use crate::first_residue::{FirstResidue, LogTerm};
use crate::hyper_decision::{HyperConditions, HyperDecision, hyper_variable};
use crate::log_admission::{LogarithmicAdmission, LogarithmicField, ResidueSide};
use crate::log_decision::{LogCandidate, LogKind, LogRemainder, ResidueChain as LogChain};
use crate::log_polynomial::{PolynomialReduction as LogReduction, PolynomialStep as LogStep};
use crate::poly::{Poly, PolyRing};
use crate::primitive::RootLogTerm;
use crate::rational::Rational;
use crate::rational_function::Fraction;
use crate::tower::{Element, Tower};
use crate::tower_admission::{CertifiedTower, Construction, FirstLevel, LevelProof};
use crate::tower_decision::{
    DecisionKind, LevelDecision, Obstruction as TowerObstruction, ObstructionKind, Remainder, Stage,
    TranscendentalDecision,
};
use crate::tower_decision_check::{CompactElementary, LevelEvidence, LogDerivative, PrimitiveDerivative, ResidueChain};
use crate::tower_field::{TowerField, level_field, to_level};
use crate::tower_level::{LaurentReduction, LaurentStep, Level, PolynomialReduction, PolynomialStep, TowerResidue};

use super::decode::{
    BAD, N, bez, constant, der, ders, each, el, integer, integers, items, natural, optional, owned, poly, q_limited,
    qbezs, qpoly, qpolys, qs, qx, rationals, seq, size, square_free, tagged, text, triple, whole,
};
use super::decode_rde::Dec;

/// A level's fraction, read flat at the level's height.
fn lel(ctx: &mut Ctx, field: &Level<'_>, n: &N, h: usize, what: &str) -> Res<Fraction<Element>> {
    let e = el(n, h, what)?;
    to_level(ctx, field, &e)
}
/// A polynomial over a level's field.
fn lels(ctx: &mut Ctx, field: &Level<'_>, n: &N, h: usize, what: &str) -> Res<Poly<Fraction<Element>>> {
    let cs = each(n, what, |x| lel(ctx, field, x, h, what))?;
    PolyRing::new(field.clone(), "z")?.make(ctx, cs)
}
/// A polynomial over Q from the parity text's comma-joined rationals.
fn qs_poly(ctx: &mut Ctx, n: &N, what: &str) -> Res<Poly<Rational>> {
    let cs = qs(ctx, n, what)?;
    PolyRing::new(RationalField, "x")?.make(ctx, cs)
}

fn term(ctx: &mut Ctx, field: &Level<'_>, n: &N, h: usize) -> Res<LogTerm<Element>> {
    const WHAT: &str = "log term";
    let x = items(n, 4, WHAT)?;
    Ok(LogTerm {
        modulus: qs_poly(ctx, &x[0], WHAT)?,
        weight: qs_poly(ctx, &x[1], WHAT)?,
        argument: lels(ctx, field, &x[2], h, WHAT)?,
        norm: lel(ctx, field, &x[3], h, WHAT)?,
    })
}
fn terms(ctx: &mut Ctx, field: &Level<'_>, n: &N, h: usize) -> Res<Vec<LogTerm<Element>>> {
    each(n, "log terms", |t| term(ctx, field, t, h))
}

/// An antiderivative at the level `h`.
pub fn primitive(ctx: &mut Ctx, field: &Level<'_>, n: &N, h: usize) -> Res<FirstPrimitive<Element>> {
    let x = items(n, 2, "antiderivative")?;
    Ok(FirstPrimitive {
        field_part: lel(ctx, field, &x[0], h, "antiderivative field part")?,
        terms: terms(ctx, field, &x[1], h)?,
    })
}

/// An antiderivative's derivative evidence at the level `h`.
pub fn primitive_derivative(ctx: &mut Ctx, field: &Level<'_>, n: &N, h: usize) -> Res<PrimitiveDerivative> {
    const WHAT: &str = "antiderivative derivative";
    let x = items(n, 3, WHAT)?;
    let terms = each(&x[1], WHAT, |t| {
        let y = items(t, 4, WHAT)?;
        let own = owned(&y[3], 1, WHAT)?;
        Ok(LogDerivative {
            coefficients: ders(&y[0], h)?,
            certificate: LogTermCertificate {
                inverse: lels(ctx, field, &own[0], h, WHAT)?,
                log_derivative: lels(ctx, field, &y[1], h, WHAT)?,
                trace: lel(ctx, field, &y[2], h, WHAT)?,
            },
        })
    })?;
    Ok(PrimitiveDerivative {
        field: der(&x[0], h)?,
        terms,
        derivative: el(&x[2], h, WHAT)?,
    })
}

/// A polynomial in t whose coefficients are polynomials over the field of height `h`.
fn nested(ctx: &mut Ctx, n: &N, h: usize) -> Res<Poly<Poly<Element>>> {
    let cs = each(n, "nested polynomial", |p| poly(ctx, p, h, "nested polynomial"))?;
    let empty = Tower { levels: Vec::new() };
    let inner = PolyRing::new(TowerField { tower: &empty, h }, "z")?;
    PolyRing::new(inner, "t")?.make(ctx, cs)
}

fn chain(ctx: &mut Ctx, n: &N, h: usize) -> Res<ResidueChain> {
    const WHAT: &str = "residue chain";
    let x = items(n, 4, WHAT)?;
    let own = owned(&x[3], 2, WHAT)?;
    let steps = each(&x[2], WHAT, |s| {
        let y = items(s, 3, WHAT)?;
        Ok(ChainStep {
            quotient: nested(ctx, &y[0], h - 1)?,
            next: nested(ctx, &y[1], h - 1)?,
            principal: optional(&y[2], |p| poly(ctx, p, h - 1, WHAT))?,
        })
    })?;
    Ok(ResidueChain {
        denominator: der(&own[0], h)?,
        normal: bez(ctx, &own[1], h - 1)?,
        chain: steps,
        scalar: el(&x[1], h - 1, WHAT)?,
        coefficients: ders(&x[0], h - 1)?,
    })
}

/// The obstruction's text `kind@index@level`.
fn obstruction(n: &N) -> Res<TowerObstruction> {
    const WHAT: &str = "transcendental obstruction";
    let parts: Vec<&str> = text(n, WHAT)?.split('@').collect();
    demand(parts.len() == 3, BAD, WHAT)?;
    let kinds = [
        ObstructionKind::NormalResidue,
        ObstructionKind::LogarithmicCoefficient,
        ObstructionKind::ExponentialComponent,
        ObstructionKind::ParentDecision,
    ];
    let Some(kind) = kinds.into_iter().find(|k| k.name() == parts[0]) else {
        return fail(BAD, WHAT);
    };
    let number = |s: &str| -> Res<usize> {
        // Canonical decimal only: the re-encoding check compares the text.
        s.parse::<usize>().or_else(|_| fail(BAD, WHAT))
    };
    Ok(TowerObstruction {
        kind,
        index: if parts[1] == "-" { None } else { Some(number(parts[1])?) },
        level: number(parts[2])?,
    })
}

/// PORT1's rational decision.
pub fn candidate(ctx: &mut Ctx, n: &N) -> Res<Candidate> {
    const WHAT: &str = "rational decision";
    let x = items(n, 4, WHAT)?;
    let outer = PolyRing::new(PolyRing::new(RationalField, "x")?, "z")?;
    let terms = each(&x[2], WHAT, |t| {
        let y = items(t, 4, WHAT)?;
        let argument = qpolys(ctx, &y[2])?;
        Ok(RootLogTerm {
            modulus: qpoly(ctx, &y[0])?,
            weight: qpoly(ctx, &y[1])?,
            argument: outer.make(ctx, argument)?,
            norm: qpoly(ctx, &y[3])?,
        })
    })?;
    let k = items(&x[3], 3, WHAT)?;
    Ok(Candidate {
        input: qx(ctx, &x[0])?,
        rational_part: qx(ctx, &x[1])?,
        terms,
        conditions: RationalConditions {
            input_denominator: qpoly(ctx, &k[0])?,
            rational_denominator: qpoly(ctx, &k[1])?,
            log_norms: qpolys(ctx, &k[2])?,
        },
    })
}

fn polynomial(dec: &mut Dec<'_>, n: &N, h: usize) -> Res<PolynomialReduction> {
    const WHAT: &str = "polynomial reduction";
    let x = items(n, 4, WHAT)?;
    let steps = each(&x[0], WHAT, |s| {
        let y = items(s, 5, WHAT)?;
        Ok(PolynomialStep {
            degree: natural(&y[0], WHAT)?,
            leading: el(&y[1], h - 1, WHAT)?,
            limited: dec.limited(&y[2], h - 1)?,
            correction: optional(&y[3], |c| el(c, h, WHAT))?,
            derivative: optional(&y[4], |d| der(d, h))?,
        })
    })?;
    Ok(PolynomialReduction {
        steps,
        field_part: el(&x[1], h, WHAT)?,
        remainder: optional(&x[2], |r| el(r, h - 1, WHAT))?,
        failure: optional(&x[3], |f| size(f, WHAT))?,
    })
}

fn laurent(dec: &mut Dec<'_>, n: &N, h: usize) -> Res<LaurentReduction> {
    const WHAT: &str = "Laurent reduction";
    let x = items(n, 5, WHAT)?;
    let steps = each(&x[1], WHAT, |s| {
        let y = items(s, 5, WHAT)?;
        Ok(LaurentStep {
            power: whole(&y[0], WHAT)?,
            coefficient: el(&y[1], h - 1, WHAT)?,
            rde: dec.parametric(&y[2], h - 1)?,
            correction: optional(&y[3], |c| el(c, h, WHAT))?,
            derivative: optional(&y[4], |d| der(d, h))?,
        })
    })?;
    Ok(LaurentReduction {
        powers: each(&x[0], WHAT, |p| whole(p, WHAT))?,
        steps,
        field_part: el(&x[2], h, WHAT)?,
        remainder: el(&x[3], h - 1, WHAT)?,
        failure: optional(&x[4], |f| size(f, WHAT))?,
    })
}

/// One level of a decision, at the height `h`.
fn level(dec: &mut Dec<'_>, tower: &Tower, n: &N, h: usize) -> Res<LevelDecision> {
    const WHAT: &str = "decision level";
    let field = level_field(tower, h)?;
    let x = items(n, 13, WHAT)?;
    let own = owned(&x[12], 4, WHAT)?;
    let stage = match text(&x[0], WHAT)? {
        "rational" => Stage::Rational,
        "logarithmic" => Stage::Logarithmic,
        "exponential" => Stage::Exponential,
        _ => return fail(BAD, WHAT),
    };
    let kind = match text(&x[1], WHAT)? {
        "elementary" => DecisionKind::Elementary,
        "non-elementary" => DecisionKind::NonElementary,
        _ => return fail(BAD, WHAT),
    };
    let ctx = &mut *dec.ctx;
    let (hermite, hermite_derivative) = match optional(&x[3], |v| items(v, 4, WHAT))? {
        None => (None, None),
        Some(y) => {
            let power = size(&own[2], WHAT)?;
            (
                Some(FirstHermite {
                    power,
                    field_part: lel(ctx, &field, &y[0], h, WHAT)?,
                    laurent: lel(ctx, &field, &y[2], h, WHAT)?,
                    residual: lel(ctx, &field, &y[3], h, WHAT)?,
                }),
                Some(der(&y[1], h)?),
            )
        }
    };
    let (residue, residue_chain) = match optional(&x[4], |v| items(v, 5, WHAT))? {
        None => (None, None),
        Some(y) => {
            let monic = poly(ctx, &y[0], h - 1, WHAT)?;
            let nonconstant = optional(&y[1], |i| size(i, WHAT))?;
            let descent = each(&y[2], WHAT, |c| constant(ctx, c, h - 1))?;
            let terms = terms(ctx, &field, &y[3], h)?;
            let chain = optional(&y[4], |c| chain(ctx, c, h))?;
            let decomposition = optional(&own[3], |s| square_free(ctx, s))?;
            (
                Some(TowerResidue {
                    residue: FirstResidue {
                        monic,
                        nonconstant,
                        decomposition,
                        terms,
                    },
                    descent,
                }),
                chain,
            )
        }
    };
    let (remainder, logarithms) = match optional(&x[5], |v| items(v, 3, WHAT))? {
        None => (None, None),
        Some(y) => (
            Some(Remainder {
                logarithms: primitive(ctx, &field, &y[0], h)?,
                value: el(&y[2], h, WHAT)?,
            }),
            Some(primitive_derivative(ctx, &field, &y[1], h)?),
        ),
    };
    let embedding = optional(&x[8], |p| primitive(ctx, &field, p, h))?;
    let answer = optional(&x[9], |p| primitive(ctx, &field, p, h))?;
    let derivative = optional(&x[10], |p| primitive_derivative(ctx, &field, p, h))?;
    let obstruction = optional(&x[11], obstruction)?;
    let rational = optional(&own[0], |c| candidate(ctx, c))?;
    let polynomial = optional(&x[6], |p| polynomial(dec, p, h))?;
    let laurent = optional(&x[7], |p| laurent(dec, p, h))?;
    let conditions = dec.tower_conditions(&own[1], h)?;
    Ok(LevelDecision {
        height: h,
        stage,
        kind,
        input: el(&x[2], h, WHAT)?,
        rational,
        hermite,
        residue,
        remainder,
        polynomial,
        laurent,
        embedding,
        primitive: answer,
        obstruction,
        conditions,
        evidence: LevelEvidence {
            hermite: hermite_derivative,
            chain: residue_chain,
            logarithms,
            primitive: derivative,
        },
    })
}

/// A transcendental decision over a tower of height `top`, every level from the top.
pub fn decision(dec: &mut Dec<'_>, tower: &Tower, n: &N, top: usize) -> Res<TranscendentalDecision> {
    let xs = seq(n, "transcendental decision")?;
    demand(!xs.is_empty() && xs.len() <= top, BAD, "transcendental decision levels")?;
    let mut levels = Vec::with_capacity(xs.len());
    for (i, l) in xs.iter().enumerate() {
        levels.push(level(dec, tower, l, top - i)?);
    }
    Ok(TranscendentalDecision { levels })
}

/// A compact elementary proof at the top level `h`.
pub fn compact_elementary(dec: &mut Dec<'_>, tower: &Tower, n: &N, h: usize) -> Res<CompactElementary> {
    const WHAT: &str = "compact elementary proof";
    let field = level_field(tower, h)?;
    let x = items(n, 4, WHAT)?;
    let primitive = primitive(dec.ctx, &field, &x[1], h)?;
    let derivative = primitive_derivative(dec.ctx, &field, &x[3], h)?;
    Ok(CompactElementary {
        input: el(&x[0], h, WHAT)?,
        primitive,
        conditions: dec.tower_conditions(&x[2], h)?,
        derivative,
    })
}

/// PORT2's exponential admission over Q(x).
pub fn exponential_admission(ctx: &mut Ctx, n: &N) -> Res<ExponentialAdmission> {
    const WHAT: &str = "exponential admission";
    let x = items(n, 7, WHAT)?;
    let obstruction = match text(&x[2], WHAT)? {
        s if s == Obstruction::PolynomialPart.name() => Obstruction::PolynomialPart,
        s if s == Obstruction::FinitePole.name() => Obstruction::FinitePole,
        _ => return fail(BAD, WHAT),
    };
    Ok(ExponentialAdmission {
        argument: qx(ctx, &x[0])?,
        derivative: qx(ctx, &x[1])?,
        obstruction,
        denominator: square_free(ctx, &x[3])?,
        conditions: qpolys(ctx, &x[4])?,
        arguments: each(&x[5], WHAT, |a| qx(ctx, a))?,
        exponents: integers(&x[6], WHAT)?,
    })
}

/// PORT3 G2b's logarithmic admission over Q(x).
pub fn logarithmic_admission(ctx: &mut Ctx, n: &N) -> Res<LogarithmicAdmission> {
    const WHAT: &str = "logarithmic admission";
    let x = items(n, 7, WHAT)?;
    let side = match text(&x[4], WHAT)? {
        "numerator" => ResidueSide::Numerator,
        "denominator" => ResidueSide::Denominator,
        _ => return fail(BAD, WHAT),
    };
    let conditions = items(&x[6], 2, WHAT)?;
    Ok(LogarithmicAdmission {
        argument: qx(ctx, &x[0])?,
        derivative: qx(ctx, &x[1])?,
        numerator: square_free(ctx, &x[2])?,
        denominator: square_free(ctx, &x[3])?,
        side,
        residue: integer(&x[5], WHAT)?,
        conditions: [qpoly(ctx, &conditions[0])?, qpoly(ctx, &conditions[1])?],
    })
}

/// A construction whose argument lies in the field of height `h`.
fn construction(n: &N, h: usize) -> Res<Construction> {
    const WHAT: &str = "construction";
    let x = items(n, 2, WHAT)?;
    let a = el(&x[1], h, WHAT)?;
    Ok(match text(&x[0], WHAT)? {
        "logarithm" => Construction::Logarithm(a),
        "exponential" => Construction::Exponential(a),
        "primitive" => Construction::Primitive(a),
        "hyperexponential" => Construction::Hyperexponential(a),
        _ => return fail(BAD, WHAT),
    })
}

/// A certified tower, rebuilt level by level from its evidence ([`CertifiedTower::from_proofs`]): every admission is
/// verified on the tower below, none is run.
pub fn tower(dec: &mut Dec<'_>, n: &N) -> Res<CertifiedTower> {
    const WHAT: &str = "certified tower";
    let xs = seq(n, WHAT)?;
    let mut proofs = Vec::with_capacity(xs.len());
    for (i, l) in xs.iter().enumerate() {
        // The level i + 2 over the parent of height i + 1.
        let parent = i + 1;
        let (tag, r) = tagged(l, WHAT)?;
        proofs.push(match (tag, r.len()) {
            ("first-exponential", 1) => LevelProof::FirstLevel(alloc::boxed::Box::new(FirstLevel::Exponential(
                exponential_admission(dec.ctx, &r[0])?,
            ))),
            ("first-logarithm", 1) => LevelProof::FirstLevel(alloc::boxed::Box::new(FirstLevel::Logarithmic(
                logarithmic_admission(dec.ctx, &r[0])?,
            ))),
            ("recursive", 2) => {
                let c = construction(&r[0], parent)?;
                LevelProof::Recursive(alloc::rc::Rc::new(dec.recursive_admission(&r[1], parent, c)?))
            }
            ("structured", 2) => {
                let c = construction(&r[0], parent)?;
                LevelProof::Structured(alloc::rc::Rc::new(dec.structured_admission(&r[1], parent, c)?))
            }
            _ => return fail(BAD, WHAT),
        });
    }
    CertifiedTower::from_proofs(dec.ctx, proofs)
}

// ---------------------------------------------------------------------------------------------------------------
// G2b's logarithmic and G4a's hyperexponential decisions.

/// An element of Q(x)(t).
pub fn first(ctx: &mut Ctx, field: &FirstField, n: &N) -> Res<FirstElement> {
    const WHAT: &str = "element of Q(x)(t)";
    let x = items(n, 2, WHAT)?;
    let num = each(&x[0], WHAT, |c| qx(ctx, c))?;
    let den = each(&x[1], WHAT, |c| qx(ctx, c))?;
    let (num, den) = (field.ring().make(ctx, num)?, field.ring().make(ctx, den)?);
    field.make(ctx, &num, &den)
}

fn qxs(ctx: &mut Ctx, n: &N) -> Res<Poly<QxElement>> {
    let k = crate::tower_relations::qx()?;
    let cs = each(n, "polynomial over Q(x)", |c| qx(ctx, c))?;
    PolyRing::new(k, "z")?.make(ctx, cs)
}

fn first_term(ctx: &mut Ctx, field: &FirstField, n: &N) -> Res<LogTerm> {
    const WHAT: &str = "log term over Q(x)(t)";
    let x = items(n, 4, WHAT)?;
    let argument = each(&x[2], WHAT, |c| first(ctx, field, c))?;
    Ok(LogTerm {
        modulus: qpoly(ctx, &x[0])?,
        weight: qpoly(ctx, &x[1])?,
        argument: PolyRing::new(field.clone(), "z")?.make(ctx, argument)?,
        norm: first(ctx, field, &x[3])?,
    })
}

fn first_primitive(ctx: &mut Ctx, field: &FirstField, n: &N) -> Res<FirstPrimitive> {
    let x = items(n, 2, "antiderivative over Q(x)(t)")?;
    Ok(FirstPrimitive {
        field_part: first(ctx, field, &x[0])?,
        terms: each(&x[1], "log terms", |t| first_term(ctx, field, t))?,
    })
}

fn first_conditions(ctx: &mut Ctx, field: &FirstField, n: &N) -> Res<Vec<FirstCondition>> {
    const WHAT: &str = "conditions over Q(x)(t)";
    let categories = [
        Category::Construction,
        Category::OuterDenominator,
        Category::CoefficientDenominator,
        Category::LogNorm,
    ];
    each(n, WHAT, |c| {
        let x = items(c, 3, WHAT)?;
        let name = text(&x[0], WHAT)?;
        let Some(category) = categories.into_iter().find(|k| k.name() == name) else {
            return fail(BAD, WHAT);
        };
        Ok(FirstCondition {
            category,
            path: String::from(text(&x[1], WHAT)?),
            value: first(ctx, field, &x[2])?,
        })
    })
}

fn log_chain(ctx: &mut Ctx, n: &N) -> Res<LogChain> {
    const WHAT: &str = "residue chain over Q(x)";
    let x = items(n, 3, WHAT)?;
    let normal = items(&x[0], 2, WHAT)?;
    let k = crate::tower_relations::qx()?;
    let nest = |ctx: &mut Ctx, p: &N| -> Res<Poly<Poly<QxElement>>> {
        let cs = each(p, WHAT, |c| qxs(ctx, c))?;
        PolyRing::new(PolyRing::new(k.clone(), "z")?, "t")?.make(ctx, cs)
    };
    let chain = each(&x[1], WHAT, |s| {
        let y = items(s, 3, WHAT)?;
        Ok(ChainStep {
            quotient: nest(ctx, &y[0])?,
            next: nest(ctx, &y[1])?,
            principal: optional(&y[2], |p| qxs(ctx, p))?,
        })
    })?;
    Ok(LogChain {
        normal: (qxs(ctx, &normal[0])?, qxs(ctx, &normal[1])?),
        chain,
        scalar: qx(ctx, &x[2])?,
    })
}

/// The logarithmic field Q(x)(t) of an admission, t′ = a′/a (one exact division; [`crate::log_admission`] checks it).
pub fn logarithmic_field(ctx: &mut Ctx, variable: &str, admission: LogarithmicAdmission) -> Res<LogarithmicField> {
    let k = crate::tower_relations::qx()?;
    let rule = k.exact_divide(ctx, &admission.derivative, &admission.argument)?;
    Ok(LogarithmicField {
        field: Monomial::logarithmic(k, variable, rule)?,
        admission,
    })
}

/// G2b's logarithmic decision over `log`.
pub fn log_candidate(ctx: &mut Ctx, log: &LogarithmicField, n: &N) -> Res<LogCandidate> {
    const WHAT: &str = "logarithmic decision";
    let field = &log.field;
    let x = items(n, 9, WHAT)?;
    let h = items(&x[0], 4, WHAT)?;
    let hermite = FirstHermite {
        power: size(&h[0], WHAT)?,
        field_part: first(ctx, field, &h[1])?,
        laurent: first(ctx, field, &h[2])?,
        residual: first(ctx, field, &h[3])?,
    };
    let residue = optional(&x[1], |r| {
        let y = items(r, 4, WHAT)?;
        Ok(FirstResidue {
            monic: qxs(ctx, &y[0])?,
            nonconstant: optional(&y[1], |i| size(i, WHAT))?,
            decomposition: optional(&y[2], |s| square_free(ctx, s))?,
            terms: each(&y[3], WHAT, |t| first_term(ctx, field, t))?,
        })
    })?;
    let kinds = [
        LogKind::Elementary,
        LogKind::NonconstantResidue,
        LogKind::PolynomialCoefficient,
    ];
    let name = text(&x[2], WHAT)?;
    let Some(kind) = kinds.into_iter().find(|k| k.name() == name) else {
        return fail(BAD, WHAT);
    };
    let remainder = optional(&x[3], |r| {
        let y = items(r, 4, WHAT)?;
        let z = items(&y[3], 5, WHAT)?;
        let steps = each(&z[1], WHAT, |s| {
            let w = items(s, 6, WHAT)?;
            Ok(LogStep {
                degree: size(&w[0], WHAT)?,
                input: first(ctx, field, &w[1])?,
                leading: qx(ctx, &w[2])?,
                limited: q_limited(ctx, &w[3])?,
                correction: optional(&w[4], |c| first(ctx, field, c))?,
                next: optional(&w[5], |c| first(ctx, field, c))?,
            })
        })?;
        Ok(LogRemainder {
            logarithms: first_primitive(ctx, field, &y[0])?,
            derivative: first(ctx, field, &y[1])?,
            polynomial: first(ctx, field, &y[2])?,
            reduction: LogReduction {
                input: first(ctx, field, &z[0])?,
                steps,
                field_part: first(ctx, field, &z[2])?,
                remainder: optional(&z[3], |v| qx(ctx, v))?,
                failure: optional(&z[4], |f| size(f, WHAT))?,
            },
        })
    })?;
    Ok(LogCandidate {
        hermite,
        residue,
        kind,
        remainder,
        rational: optional(&x[4], |c| candidate(ctx, c))?,
        embedding: optional(&x[5], |p| first_primitive(ctx, field, p))?,
        primitive: optional(&x[6], |p| first_primitive(ctx, field, p))?,
        conditions: first_conditions(ctx, field, &x[7])?,
        chain: optional(&x[8], |c| log_chain(ctx, c))?,
    })
}

/// PORT2's certificate that a Risch equation has no solution in Q(x).
pub fn rde_certificate(ctx: &mut Ctx, n: &N) -> Res<RdeCertificate> {
    const WHAT: &str = "RDE certificate";
    let x = items(n, 6, WHAT)?;
    let sq = items(&x[2], 2, WHAT)?;
    Ok(RdeCertificate {
        cleared: triple(ctx, &x[0])?,
        decomposition: square_free(ctx, &x[1])?,
        square_free: (qpoly(ctx, &sq[0])?, qpoly(ctx, &sq[1])?),
        splits: each(&x[3], WHAT, |b| qbezs(ctx, b))?,
        polynomial: triple(ctx, &x[4])?,
        witness: rationals(&x[5], WHAT)?,
    })
}

/// G4a's hyperexponential decision over Q(x) `k`; its field is rebuilt from the admission (t′ = r′·t).
pub fn hyper(ctx: &mut Ctx, k: &Qx, n: &N) -> Res<HyperDecision> {
    const WHAT: &str = "hyperexponential decision";
    let x = items(n, 7, WHAT)?;
    let admission = exponential_admission(ctx, &x[0])?;
    let field = Monomial::exponential(k.clone(), hyper_variable(k), admission.derivative.clone())?;
    let aliases = each(&x[1], WHAT, |a| first(ctx, &field, a))?;
    let alias = first(ctx, &field, &x[2])?;
    let integrand = first(ctx, &field, &x[3])?;
    let primitive = optional(&x[4], |p| {
        let y = items(p, 2, WHAT)?;
        Ok((qx(ctx, &y[0])?, first(ctx, &field, &y[1])?))
    })?;
    let c = items(&x[5], 3, WHAT)?;
    Ok(HyperDecision {
        field: AdmittedField {
            field,
            admission,
            aliases,
        },
        alias,
        integrand,
        primitive,
        conditions: HyperConditions {
            coefficient_denominator: qpoly(ctx, &c[0])?,
            exponent_denominator: qpoly(ctx, &c[1])?,
            primitive_coefficient_denominator: optional(&c[2], |p| qpoly(ctx, p))?,
        },
        certificate: optional(&x[6], |r| rde_certificate(ctx, r))?,
    })
}
