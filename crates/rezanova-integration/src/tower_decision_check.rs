// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L5 (PORT3 G5b): the transcendental decision's evidence and its independent verifier (ports of
//! `verifyTranscendentalDecision`, `verifyTranscendentalResidues`, `verifyTranscendentalPolynomialFamily`,
//! `verifyTranscendentalLaurentFamily`, `verifyTranscendentalPrimitive` and the compact elementary and non-elementary
//! evidence of `transcendental-elementary-evidence.ts` and `transcendental-negative-evidence.ts`).
//!
//! The evidence (owner decisions, 2026-12-08): every derivative is kept with its element and checked by dual numbers; a
//! log term's derivative by PORT2's certificate (inverse, logarithmic derivative, trace) with its argument's coefficient
//! derivatives; a nonconstant residue by the Brown chain of the residue resultant, with the residual's normality and
//! the monic resultant's coefficient derivatives up to the witness. TypeScript's Lazard–Rioboo–Trager selection record
//! is not kept (as PORT2): an answer is checked by differentiation, constant residues by their descent to Q.
//!
//! The verifier walks the decision's levels from the top in a loop. At each level it checks Hermite's identity, the
//! residues, the remainder's identity, the polynomial or Laurent reduction step by step (their subsidiary families by
//! [`crate::tower_rde_check`], exact or compact), the obstruction's place, an elementary level's assembly and its
//! antiderivative's derivative, and the conditions, rebuilt from the pieces. It never runs a producer.

use alloc::vec::Vec;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::exp_certificate::{ChainStep, residue_chain};
use crate::field::Ring;
use crate::first_hermite::check_first_hermite_with;
use crate::first_primitive::{FirstPrimitive, LogTermCertificate, certify_log_term, check_log_term_with, residue_ring};
use crate::first_residue::{elimination_ring, residue_inputs};
use crate::poly::{Bezout, Poly, extended_gcd};
use crate::quotient::verify_bezout;
use crate::rational::Rational;
use crate::rational_function::Fraction;
use crate::tower::Element;
use crate::tower_admission::CertifiedTower;
use crate::tower_conditions::{TowerConditions, transcendental_conditions};
use crate::tower_decision::{
    DecisionKind, LevelDecision, ObstructionKind, Stage, TranscendentalDecision, level_conditions, require_exp_log,
    stage,
};
use crate::tower_derivative::{Derivative, differentiate, verify_derivative};
use crate::tower_field::{from_level, level_field, level_ring, polynomial, to_level, value};
use crate::tower_level::{
    LaurentReduction, Level, PolynomialReduction, correction, embed_parent, embed_rational_level, laurent_support,
    monomial, parent_value,
};
use crate::tower_poles::verify_constant;
use crate::tower_rde_check::{verify_limited, verify_parametric};

const FAIL: Code = Code::VerificationFailed;

/// A nonconstant residue's certificate at a level (`FirstLevelResidue`'s chain part).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResidueChain {
    /// D(D), D the residual's denominator as an element of the level.
    pub denominator: Derivative,
    /// gcd(D, D′) = 1: the residual is normal.
    pub normal: Bezout<Element>,
    /// The Brown chain of D and A − z·D′ over K[z].
    pub chain: Vec<ChainStep<Element>>,
    /// The resultant's leading coefficient.
    pub scalar: Element,
    /// The derivatives of the monic resultant's coefficients up to the witness.
    pub coefficients: Vec<Derivative>,
}

/// A log term's derivative: its argument's coefficient derivatives and PORT2's certificate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogDerivative {
    /// The derivatives of the argument's coefficients (elements of the level).
    pub coefficients: Vec<Derivative>,
    /// The inverse, logarithmic derivative and trace.
    pub certificate: LogTermCertificate<Element>,
}

/// An antiderivative's derivative (`TranscendentalPrimitiveDerivative`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrimitiveDerivative {
    /// D(field part).
    pub field: Derivative,
    /// Each log term's.
    pub terms: Vec<LogDerivative>,
    /// The total, as an element of the level.
    pub derivative: Element,
}

/// The evidence a level keeps for its verifier.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LevelEvidence {
    /// D(Hermite's field part).
    pub hermite: Option<Derivative>,
    /// A nonconstant residue's chain.
    pub chain: Option<ResidueChain>,
    /// The residue logarithms' derivative.
    pub logarithms: Option<PrimitiveDerivative>,
    /// The antiderivative's derivative, when the level is elementary.
    pub primitive: Option<PrimitiveDerivative>,
}

/// The height of a level's field.
fn height(field: &Level<'_>) -> usize {
    field.base().h + 1
}

/// D(f) of a level element, with its evidence (a producer).
pub(crate) fn level_derivative(ctx: &mut Ctx, field: &Level<'_>, f: &Fraction<Element>) -> Res<Derivative> {
    let v = from_level(ctx, field, f)?;
    differentiate(ctx, field.base().tower, height(field), &v)
}

/// D(f) of a level element, checked by dual numbers, in the level's view.
fn checked_derivative(
    ctx: &mut Ctx,
    field: &Level<'_>,
    f: &Fraction<Element>,
    d: &Derivative,
) -> Res<Fraction<Element>> {
    let v = from_level(ctx, field, f)?;
    verify_derivative(ctx, field.base().tower, height(field), &v, d)?;
    to_level(ctx, field, &d.derivative)
}

/// An antiderivative's derivative with its evidence (a producer).
pub fn certify_primitive(ctx: &mut Ctx, field: &Level<'_>, p: &FirstPrimitive<Element>) -> Res<PrimitiveDerivative> {
    let (tower, h) = (field.base().tower, height(field));
    let fd = level_derivative(ctx, field, &p.field_part)?;
    let mut total = fd.derivative.clone();
    let mut terms = Vec::with_capacity(p.terms.len());
    for term in &p.terms {
        let mut coefficients = Vec::with_capacity(term.argument.coefficients().len());
        for c in term.argument.coefficients() {
            coefficients.push(level_derivative(ctx, field, c)?);
        }
        let certificate = certify_log_term(ctx, field, term)?;
        let trace = from_level(ctx, field, &certificate.trace)?;
        total = tower.add(ctx, h, &total, &trace)?;
        terms.push(LogDerivative {
            coefficients,
            certificate,
        });
    }
    Ok(PrimitiveDerivative {
        field: fd,
        terms,
        derivative: total,
    })
}

/// Checks an antiderivative's derivative evidence and returns the derivative (`verifyTranscendentalPrimitive`).
pub fn verify_primitive(
    ctx: &mut Ctx,
    field: &Level<'_>,
    p: &FirstPrimitive<Element>,
    e: &PrimitiveDerivative,
) -> Res<Element> {
    let (tower, h) = (field.base().tower, height(field));
    checked_derivative(ctx, field, &p.field_part, &e.field)?;
    demand(p.terms.len() == e.terms.len(), FAIL, "root-log derivative coverage")?;
    let fz = residue_ring(field)?;
    let mut total = e.field.derivative.clone();
    for (term, d) in p.terms.iter().zip(&e.terms) {
        ctx.tick(1)?;
        let cs = term.argument.coefficients();
        demand(
            cs.len() == d.coefficients.len(),
            FAIL,
            "coefficient derivative coverage",
        )?;
        let mut ds = Vec::with_capacity(cs.len());
        for (c, dc) in cs.iter().zip(&d.coefficients) {
            ds.push(checked_derivative(ctx, field, c, dc)?);
        }
        let ds = fz.make(ctx, ds)?;
        check_log_term_with(ctx, field, term, &d.certificate, &ds)?;
        let trace = from_level(ctx, field, &d.certificate.trace)?;
        total = tower.add(ctx, h, &total, &trace)?;
    }
    demand(total == e.derivative, FAIL, "transcendental primitive derivative sum")?;
    Ok(total)
}

/// A nonconstant residue's certificate (a producer).
pub fn certify_residue_chain(
    ctx: &mut Ctx,
    field: &Level<'_>,
    residual: &Fraction<Element>,
    monic: &Poly<Element>,
    witness: usize,
) -> Res<ResidueChain> {
    let (tower, h) = (field.base().tower, height(field));
    let r = level_ring(tower, h)?;
    let d = residual.denominator();
    let dv = value(ctx, &r, h, d)?;
    let denominator = differentiate(ctx, tower, h, &dv)?;
    let dn = polynomial(ctx, &r, h, &denominator.derivative)?;
    let normal = extended_gcd(ctx, &r, d, &dn)?;
    demand(normal.gcd == r.one(), FAIL, "residual normality")?;
    let pair = residue_inputs(ctx, field, residual, &dn)?;
    let (chain, resultant) = residue_chain(ctx, field, &pair)?;
    let scalar = elimination_ring(field)?.base.leading(&resultant)?;
    let mut coefficients = Vec::with_capacity(witness + 1);
    for c in monic.coefficients().iter().take(witness + 1) {
        coefficients.push(differentiate(ctx, tower, h - 1, c)?);
    }
    Ok(ResidueChain {
        denominator,
        normal,
        chain,
        scalar,
        coefficients,
    })
}

/// Checks a nonconstant residue at `witness` (`verifyFirstLevelResidues`, the chain and the witness).
pub fn verify_residue_chain(
    ctx: &mut Ctx,
    field: &Level<'_>,
    residual: &Fraction<Element>,
    monic: &Poly<Element>,
    witness: usize,
    c: &ResidueChain,
) -> Res<()> {
    let (tower, h) = (field.base().tower, height(field));
    let r = level_ring(tower, h)?;
    let (a, d) = (residual.numerator(), residual.denominator());
    demand(!a.is_zero() && a.degree() < d.degree(), FAIL, "proper nonzero residual")?;
    let dv = value(ctx, &r, h, d)?;
    verify_derivative(ctx, tower, h, &dv, &c.denominator)?;
    let dn = polynomial(ctx, &r, h, &c.denominator.derivative)?;
    verify_bezout(ctx, &r, d, &dn, &c.normal)?;
    demand(c.normal.gcd == r.one(), FAIL, "residual normality")?;
    let pair = residue_inputs(ctx, field, residual, &dn)?;
    let elimination = elimination_ring(field)?;
    let resultant = crate::exp_certificate::check::chain_resultant(ctx, &elimination, &pair.0, &pair.1, &c.chain)?;
    let kz = &elimination.base;
    demand(resultant.degree() == d.degree(), FAIL, "residue resultant degree")?;
    let one = tower.one(h - 1);
    let monic_ok = !tower.is_zero(&c.scalar) && kz.leading(monic)? == one;
    demand(
        monic_ok && kz.scale(ctx, monic, &c.scalar)? == resultant,
        FAIL,
        "normalized residue resultant",
    )?;
    demand(
        witness < monic.coefficients().len() && c.coefficients.len() == witness + 1,
        FAIL,
        "nonconstant residue witness",
    )?;
    for (i, (coefficient, dc)) in monic.coefficients().iter().zip(&c.coefficients).enumerate() {
        verify_derivative(ctx, tower, h - 1, coefficient, dc)?;
        demand(
            tower.is_zero(&dc.derivative) == (i < witness),
            FAIL,
            "nonconstant residue witness",
        )?;
    }
    Ok(())
}

/// Checks a polynomial reduction step by step (`verifyTranscendentalPolynomialFamily`).
fn verify_polynomial_reduction(
    ctx: &mut Ctx,
    certified: &CertifiedTower,
    h: usize,
    input: &Element,
    e: &PolynomialReduction,
) -> Res<()> {
    let tower = certified.tower();
    let r = level_ring(tower, h)?;
    let rate = tower.levels[h - 2].rule.clone();
    let (mut current, mut part, mut failed) = (input.clone(), tower.zero(h), false);
    for (i, step) in e.steps.iter().enumerate() {
        ctx.tick(1)?;
        let p = polynomial(ctx, &r, h, &current)?;
        let m = p.degree();
        demand(
            !failed && m > 0 && step.degree == m as u64 && p.coefficient(m as usize) == Some(&step.leading),
            FAIL,
            "polynomial ordered degree coverage",
        )?;
        verify_limited(
            ctx,
            tower,
            h - 1,
            &step.leading,
            core::slice::from_ref(&rate),
            &step.limited,
        )?;
        if step.limited.family.is_none() {
            demand(
                e.failure == Some(i)
                    && i + 1 == e.steps.len()
                    && step.correction.is_none()
                    && step.derivative.is_none()
                    && e.remainder.is_none(),
                FAIL,
                "polynomial checked obstruction prefix",
            )?;
            failed = true;
            continue;
        }
        let (Some(c), Some(d)) = (&step.correction, &step.derivative) else {
            return fail(FAIL, "complete successful polynomial correction");
        };
        demand(
            *c == correction(ctx, tower, h, step.degree, &step.limited)?,
            FAIL,
            "polynomial coefficient/primitive mapping",
        )?;
        verify_derivative(ctx, tower, h, c, d)?;
        let next = tower.sub(ctx, h, &current, &d.derivative)?;
        demand(
            polynomial(ctx, &r, h, &next)?.degree() < m,
            FAIL,
            "polynomial descent reconstruction",
        )?;
        part = tower.add(ctx, h, &part, c)?;
        current = next;
    }
    if !failed {
        demand(
            e.failure.is_none() && polynomial(ctx, &r, h, &current)?.degree() <= 0,
            FAIL,
            "complete polynomial coverage",
        )?;
        demand(
            e.remainder.as_ref() == Some(&parent_value(ctx, tower, h, &current)?),
            FAIL,
            "polynomial parent remainder",
        )?;
    }
    demand(e.field_part == part, FAIL, "polynomial field part")
}

/// Checks a Laurent reduction step by step (`verifyTranscendentalLaurentFamily`).
fn verify_laurent_reduction(
    ctx: &mut Ctx,
    certified: &CertifiedTower,
    h: usize,
    input: &Element,
    e: &LaurentReduction,
) -> Res<()> {
    let tower = certified.tower();
    let (powers, coefficients, remainder) = laurent_support(ctx, tower, h, input)?;
    demand(
        e.powers == powers && e.remainder == remainder,
        FAIL,
        "complete Laurent support/parent component",
    )?;
    let rate = tower.levels[h - 2].rule.clone();
    let (mut part, mut failed) = (tower.zero(h), false);
    for (i, step) in e.steps.iter().enumerate() {
        ctx.tick(1)?;
        demand(
            !failed && i < powers.len() && step.power == powers[i] && step.coefficient == coefficients[i],
            FAIL,
            "ordered Laurent component coverage",
        )?;
        let k = tower.rational(
            ctx,
            h - 1,
            &Rational::integer(rezanova_bigint::BigInt::from(step.power)),
        )?;
        let a = tower.mul(ctx, h - 1, &k, &rate)?;
        verify_parametric(ctx, tower, h - 1, (&a, &step.coefficient, &[]), &step.rde)?;
        let Some(family) = &step.rde.family else {
            demand(
                e.failure == Some(i)
                    && i + 1 == e.steps.len()
                    && step.correction.is_none()
                    && step.derivative.is_none(),
                FAIL,
                "Laurent checked obstruction prefix",
            )?;
            failed = true;
            continue;
        };
        let (Some(c), Some(d)) = (&step.correction, &step.derivative) else {
            return fail(FAIL, "complete unique Laurent solution");
        };
        demand(family.directions.is_empty(), FAIL, "complete unique Laurent solution")?;
        demand(
            *c == monomial(ctx, tower, h, step.power, &family.particular.value)?,
            FAIL,
            "Laurent solution mapping",
        )?;
        verify_derivative(ctx, tower, h, c, d)?;
        demand(
            d.derivative == monomial(ctx, tower, h, step.power, &step.coefficient)?,
            FAIL,
            "independent Laurent derivative target",
        )?;
        part = tower.add(ctx, h, &part, c)?;
    }
    if !failed {
        demand(
            e.failure.is_none() && e.steps.len() == powers.len(),
            FAIL,
            "complete Laurent coverage",
        )?;
    }
    demand(e.field_part == part, FAIL, "Laurent field part")
}

/// What a recursive level hands down: the input below, or nothing when it stops.
fn verify_recursive_level(ctx: &mut Ctx, certified: &CertifiedTower, d: &LevelDecision) -> Res<Option<Element>> {
    let (tower, h) = (certified.tower(), d.height);
    let field = level_field(tower, h)?;
    let Some(hermite) = &d.hermite else {
        return fail(FAIL, "recursive decision stage/coverage");
    };
    let Some(hd) = &d.evidence.hermite else {
        return fail(FAIL, "Hermite field part derivative");
    };
    let f = to_level(ctx, &field, &d.input)?;
    let dg = checked_derivative(ctx, &field, &hermite.field_part, hd)?;
    check_first_hermite_with(ctx, &field, &f, hermite, &dg)?;
    demand(
        d.residue.is_none() == field.is_zero(&hermite.residual),
        FAIL,
        "normal residue coverage",
    )?;
    if let Some(residue) = &d.residue {
        if let Some(index) = residue.residue.nonconstant {
            let Some(chain) = &d.evidence.chain else {
                return fail(FAIL, "nonconstant residue certificate");
            };
            verify_residue_chain(ctx, &field, &hermite.residual, &residue.residue.monic, index, chain)?;
            let o = d.obstruction.as_ref();
            demand(
                o.is_some_and(|o| o.kind == ObstructionKind::NormalResidue && o.index == Some(index) && o.level == h)
                    && d.remainder.is_none()
                    && d.polynomial.is_none()
                    && d.laurent.is_none()
                    && d.kind == DecisionKind::NonElementary,
                FAIL,
                "nonconstant residue terminal coverage",
            )?;
            return Ok(None);
        }
        let cs = residue.residue.monic.coefficients();
        demand(
            cs.len() == residue.descent.len(),
            FAIL,
            "complete rational residue descent coverage",
        )?;
        for (c, p) in cs.iter().zip(&residue.descent) {
            verify_constant(ctx, tower, h - 1, c, p)?;
            demand(
                tower.rational(ctx, h - 1, &p.constant)? == *c,
                FAIL,
                "inverse constant residue conversion",
            )?;
        }
    }
    demand(d.evidence.chain.is_none(), FAIL, "extraneous residue certificate")?;
    let Some(remainder) = &d.remainder else {
        return fail(FAIL, "missing verified residue subtraction");
    };
    let terms = d.residue.as_ref().map_or(&[][..], |r| &r.residue.terms[..]);
    demand(
        field.is_zero(&remainder.logarithms.field_part) && remainder.logarithms.terms == terms,
        FAIL,
        "residue logarithm assembly",
    )?;
    let Some(ld) = &d.evidence.logarithms else {
        return fail(FAIL, "residue logarithm derivative");
    };
    let dl = verify_primitive(ctx, &field, &remainder.logarithms, ld)?;
    let dl = to_level(ctx, &field, &dl)?;
    let sum = field.add(ctx, &hermite.laurent, &hermite.residual)?;
    let value = field.sub(ctx, &sum, &dl)?;
    demand(
        from_level(ctx, &field, &value)? == remainder.value,
        FAIL,
        "complete residue subtraction",
    )?;
    let (below, failure, kind) = match (d.stage, &d.polynomial, &d.laurent) {
        (Stage::Logarithmic, Some(p), None) => {
            verify_polynomial_reduction(ctx, certified, h, &remainder.value, p)?;
            (p.remainder.clone(), p.failure, ObstructionKind::LogarithmicCoefficient)
        }
        (Stage::Exponential, None, Some(l)) => {
            verify_laurent_reduction(ctx, certified, h, &remainder.value, l)?;
            (
                Some(l.remainder.clone()),
                l.failure,
                ObstructionKind::ExponentialComponent,
            )
        }
        _ => return fail(FAIL, "reduction coverage"),
    };
    if let Some(index) = failure {
        demand(
            d.obstruction
                .as_ref()
                .is_some_and(|o| o.kind == kind && o.index == Some(index) && o.level == h)
                && d.kind == DecisionKind::NonElementary,
            FAIL,
            "checked Liouville obstruction location",
        )?;
        return Ok(None);
    }
    match below {
        Some(b) => Ok(Some(b)),
        None => fail(FAIL, "parent remainder coverage"),
    }
}

/// Checks an elementary level's assembly and antiderivative, or its parent-decision obstruction.
fn verify_up(ctx: &mut Ctx, certified: &CertifiedTower, d: &LevelDecision, below: &LevelDecision) -> Res<()> {
    let (tower, h) = (certified.tower(), d.height);
    let field = level_field(tower, h)?;
    match (&below.kind, &below.primitive) {
        (DecisionKind::Elementary, Some(p)) => {
            let lower = level_field(tower, h - 1)?;
            let embedding = embed_parent(ctx, &field, &lower, p)?;
            demand(
                d.embedding.as_ref() == Some(&embedding),
                FAIL,
                "parent primitive mapping/coverage",
            )?;
            let hermite = d
                .hermite
                .as_ref()
                .map(|x| x.field_part.clone())
                .unwrap_or_else(|| field.zero());
            let reduction = match (&d.polynomial, &d.laurent) {
                (Some(p), _) => p.field_part.clone(),
                (None, Some(l)) => l.field_part.clone(),
                (None, None) => tower.zero(h),
            };
            let reduction = to_level(ctx, &field, &reduction)?;
            let part = field.add(ctx, &reduction, &embedding.field_part)?;
            let part = field.add(ctx, &hermite, &part)?;
            let mut terms = d
                .remainder
                .as_ref()
                .map(|r| r.logarithms.terms.clone())
                .unwrap_or_default();
            terms.extend(embedding.terms.iter().cloned());
            let expected = FirstPrimitive {
                field_part: part,
                terms,
            };
            demand(
                d.kind == DecisionKind::Elementary
                    && d.obstruction.is_none()
                    && d.primitive.as_ref() == Some(&expected),
                FAIL,
                "elementary field-part assembly",
            )?;
            let Some(pd) = &d.evidence.primitive else {
                return fail(FAIL, "transcendental primitive derivative");
            };
            let total = verify_primitive(ctx, &field, &expected, pd)?;
            demand(total == d.input, FAIL, "transcendental antiderivative derivative")
        }
        _ => demand(
            d.kind == DecisionKind::NonElementary
                && d.primitive.is_none()
                && d.obstruction
                    .as_ref()
                    .is_some_and(|o| o.kind == ObstructionKind::ParentDecision && o.index.is_none() && o.level == h),
            FAIL,
            "parent decision obstruction",
        ),
    }
}

/// Checks the rational level: PORT1's antiderivative carried into level 1, and its derivative.
fn verify_rational_level(ctx: &mut Ctx, certified: &CertifiedTower, d: &LevelDecision) -> Res<()> {
    let field = level_field(certified.tower(), 1)?;
    let (Some(candidate), Some(primitive), Some(pd)) = (&d.rational, &d.primitive, &d.evidence.primitive) else {
        return fail(FAIL, "rational base decision coverage");
    };
    demand(
        d.kind == DecisionKind::Elementary && d.hermite.is_none() && d.residue.is_none() && d.obstruction.is_none(),
        FAIL,
        "rational base decision coverage",
    )?;
    let o = crate::primitive::FormalDomain::new("x")?;
    let expected = embed_rational_level(ctx, &o, &field, candidate)?;
    demand(*primitive == expected, FAIL, "rational primitive exact coverage")?;
    let total = verify_primitive(ctx, &field, primitive, pd)?;
    demand(total == d.input, FAIL, "rational antiderivative derivative")
}

/// Checks a decision for `input` over a certified tower of logarithms and exponentials, level by level, without
/// producers (`verifyTranscendentalDecision`; exact or compact families).
pub fn verify_transcendental_decision(
    ctx: &mut Ctx,
    certified: &CertifiedTower,
    input: &Element,
    e: &TranscendentalDecision,
) -> Res<()> {
    require_exp_log(certified)?;
    let top = certified.height();
    demand(
        !e.levels.is_empty() && e.levels.len() <= top,
        FAIL,
        "transcendental decision level coverage",
    )?;
    let mut expected = input.clone();
    for (i, d) in e.levels.iter().enumerate() {
        ctx.tick(1)?;
        let h = top - i;
        demand(
            d.height == h && d.stage == stage(certified, h) && d.input == expected,
            FAIL,
            "complete transcendental expected owner/input/rule",
        )?;
        let below = e.levels.get(i + 1);
        if h == 1 {
            verify_rational_level(ctx, certified, d)?;
        } else {
            match verify_recursive_level(ctx, certified, d)? {
                None => demand(
                    below.is_none() && d.evidence.primitive.is_none(),
                    FAIL,
                    "decision stops here",
                )?,
                Some(next) => {
                    let Some(below) = below else {
                        return fail(FAIL, "missing parent decision");
                    };
                    verify_up(ctx, certified, d, below)?;
                    expected = next;
                }
            }
        }
        let field = level_field(certified.tower(), h)?;
        let conditions = level_conditions(ctx, certified, &field, d, below.map(|b| &b.conditions))?;
        same_conditions(ctx, certified.tower(), h, &conditions, &d.conditions)?;
    }
    Ok(())
}

fn same_conditions(
    ctx: &mut Ctx,
    tower: &crate::tower::Tower,
    h: usize,
    expected: &TowerConditions,
    actual: &TowerConditions,
) -> Res<()> {
    let _ = (tower, h);
    crate::restrictions::verify(ctx, expected, actual, |a, b| {
        demand(a == b, FAIL, "transcendental condition provenance/value")
    })
}

/// A compact elementary proof (`CompactTranscendentalElementary`, `recursive-exp-log-primitive-derivative-v2`): the
/// antiderivative, its conditions and its derivative, independent of the search that found it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompactElementary {
    /// The integrand.
    pub input: Element,
    /// The antiderivative, in the top level's view.
    pub primitive: FirstPrimitive<Element>,
    /// Its conditions.
    pub conditions: TowerConditions,
    /// Its derivative's evidence.
    pub derivative: PrimitiveDerivative,
}

/// The compact elementary proof of an elementary decision (`checkCompactTranscendentalCandidate`).
pub fn compact_elementary(
    ctx: &mut Ctx,
    certified: &CertifiedTower,
    e: &TranscendentalDecision,
) -> Res<CompactElementary> {
    let top = e.top()?;
    let Some(primitive) = &top.primitive else {
        return fail(Code::InvalidInput, "a non-elementary decision");
    };
    let field = level_field(certified.tower(), certified.height())?;
    let conditions = transcendental_conditions(ctx, certified, &top.input, Some((&field, primitive)))?;
    let derivative = certify_primitive(ctx, &field, primitive)?;
    Ok(CompactElementary {
        input: top.input.clone(),
        primitive: primitive.clone(),
        conditions,
        derivative,
    })
}

/// Checks a compact elementary proof (`verifyCompactTranscendentalElementary`).
pub fn verify_compact_elementary(
    ctx: &mut Ctx,
    certified: &CertifiedTower,
    input: &Element,
    e: &CompactElementary,
) -> Res<()> {
    let tower = certified.tower();
    tower.check(ctx, certified.height(), input)?;
    demand(e.input == *input, FAIL, "compact recursive exact original input")?;
    let field = level_field(tower, certified.height())?;
    let expected = transcendental_conditions(ctx, certified, input, Some((&field, &e.primitive)))?;
    same_conditions(ctx, tower, certified.height(), &expected, &e.conditions)?;
    let total = verify_primitive(ctx, &field, &e.primitive, &e.derivative)?;
    demand(total == *input, FAIL, "compact antiderivative derivative")
}

/// The compact non-elementary proof of a non-elementary decision (`compactTranscendentalNegative`): the same levels,
/// each subsidiary family's systems solved again by the rank-block solver from its retained homogeneous family.
pub fn compact_negative(
    ctx: &mut Ctx,
    certified: &CertifiedTower,
    e: &TranscendentalDecision,
) -> Res<TranscendentalDecision> {
    demand(
        e.levels.iter().all(|d| d.kind == DecisionKind::NonElementary),
        Code::InvalidInput,
        "an elementary decision",
    )?;
    let tower = certified.tower();
    let mut levels = e.levels.clone();
    for d in &mut levels {
        let h = d.height;
        if let Some(p) = &mut d.polynomial {
            let rate = tower.levels[h - 2].rule.clone();
            for step in &mut p.steps {
                let l = crate::tower_rde_solve::compact_limited_from(
                    ctx,
                    tower,
                    h - 1,
                    (&step.leading, core::slice::from_ref(&rate)),
                    step.limited.rde.homogeneous.clone(),
                )?;
                step.limited = alloc::rc::Rc::new(l);
            }
        }
        if let Some(l) = &mut d.laurent {
            let rate = tower.levels[h - 2].rule.clone();
            for step in &mut l.steps {
                let k = tower.rational(
                    ctx,
                    h - 1,
                    &Rational::integer(rezanova_bigint::BigInt::from(step.power)),
                )?;
                let a = tower.mul(ctx, h - 1, &k, &rate)?;
                let p = crate::tower_rde_solve::compact_parametric_from(
                    ctx,
                    tower,
                    h - 1,
                    (&a, &step.coefficient, &[]),
                    step.rde.homogeneous.clone(),
                )?;
                step.rde = alloc::rc::Rc::new(p);
            }
        }
    }
    Ok(TranscendentalDecision { levels })
}

#[cfg(test)]
mod tests;
