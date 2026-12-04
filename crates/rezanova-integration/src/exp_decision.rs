//! L4 (PORT2 G2b): the exponential decision's candidate (port of `produceExponentialRationalCandidateWithin` in
//! `core/exponential-rational-decision.ts`, with the log terms' derivative of `first-level-rational-primitive.ts`, the
//! rational embedding of `first-level-rational-bridge.ts` and the conditions of `first-level-rational-conditions.ts`).
//!
//! For f ∈ Q(x)(t), t = e^g, in TypeScript's order:
//! 1. Hermite reduction in t (G2a): f = D(field part) + Laurent part + residual.
//! 2. The residues (G2a): a nonconstant residue proves f non-elementary (`nonconstant-residue`).
//! 3. Otherwise the residues' logarithms L are differentiated (the trace of w·D(S)/S in Q(x)(t)[z]/(q)), and
//!    Laurent part + residual − D(L) is a Laurent polynomial in t, integrated term by term (`exp_sum`). A Risch
//!    equation without a rational solution proves f non-elementary (`laurent`).
//! 4. Otherwise f is elementary: the field part is Hermite's, plus the rational part's, plus Σ y_k·t^k; the log terms
//!    are the residues' and then the rational part's, embedded in Q(x)(t).
//!
//! Every outcome carries TypeScript's conditions: the denominators of the construction's arguments, of the input and
//! of the answer (outer denominators without the power of t, which never vanishes, and every coefficient's), and each
//! log norm. The candidate is not yet checked: that is G3's.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::admission::{ExpElement, ExpField, QxElement};
use crate::decision::Candidate;
use crate::differential::Differential;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::execution_input::ExponentialInput;
use crate::exp_hermite::{ExpHermite, exp_hermite, special_power};
use crate::exp_residue::{ExpLogTerm, ExpResidue, exp_residues, log_term};
use crate::exp_sum::{ExpSum, Laurent, extract_laurent, integrate_sum};
use crate::field::Ring;
use crate::poly::{Poly, PolyRing};
use crate::primitive::FormalDomain;
use crate::quotient::{Quotient, UnitAnalysis};
use crate::rational::Rational;

/// The decision's outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpKind {
    /// An elementary antiderivative.
    Elementary,
    /// Non-elementary: a residue is not constant.
    NonconstantResidue,
    /// Non-elementary: a Laurent coefficient's Risch equation has no rational solution.
    Laurent,
}

impl ExpKind {
    /// The TypeScript kind and obstruction.
    pub fn name(self) -> &'static str {
        match self {
            ExpKind::Elementary => "elementary",
            ExpKind::NonconstantResidue => "non-elementary:nonconstant-residue",
            ExpKind::Laurent => "non-elementary:laurent",
        }
    }
}

/// A condition's category (`FirstLevelCondition['category']`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    /// A construction argument's denominator.
    Construction,
    /// A denominator in t, without its power of t.
    OuterDenominator,
    /// A coefficient's denominator in x.
    CoefficientDenominator,
    /// A log term's norm.
    LogNorm,
}

impl Category {
    /// The TypeScript name.
    pub fn name(self) -> &'static str {
        match self {
            Category::Construction => "construction",
            Category::OuterDenominator => "outer-denominator",
            Category::CoefficientDenominator => "coefficient-denominator",
            Category::LogNorm => "log-norm",
        }
    }
}

/// A value that must not vanish where the answer holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpCondition {
    /// Its category.
    pub category: Category,
    /// Where it comes from (TypeScript's path).
    pub path: String,
    /// The value, in Q(x)(t).
    pub value: ExpElement,
}

/// A field part and log terms.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpPrimitive {
    /// The part in Q(x)(t).
    pub field_part: ExpElement,
    /// The log terms.
    pub terms: Vec<ExpLogTerm>,
}

/// What remains after the residues' logarithms, and its term-by-term integration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpRemainder {
    /// The derivative of the residues' logarithms.
    pub derivative: ExpElement,
    /// Laurent part + residual − that derivative.
    pub value: ExpElement,
    /// The value as a Laurent polynomial.
    pub laurent: Laurent,
    /// Its integration.
    pub sum: ExpSum,
}

/// The exponential decision's candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpCandidate {
    /// Hermite reduction in t.
    pub hermite: ExpHermite<QxElement>,
    /// The residues, when the residual is nonzero.
    pub residue: Option<ExpResidue>,
    /// The outcome.
    pub kind: ExpKind,
    /// The Laurent remainder, unless a residue is nonconstant.
    pub remainder: Option<ExpRemainder>,
    /// The rational part's antiderivative embedded in Q(x)(t), when elementary.
    pub embedding: Option<ExpPrimitive>,
    /// The antiderivative, when elementary.
    pub primitive: Option<ExpPrimitive>,
    /// The conditions.
    pub conditions: Vec<ExpCondition>,
}

/// A polynomial over Q as a polynomial over Q(x)(t).
fn lift(ctx: &mut Ctx, field: &ExpField, fz: &PolyRing<ExpField>, p: &Poly<Rational>) -> Res<Poly<ExpElement>> {
    ctx.allocate(p.coefficients().len() as u64)?;
    let mut out = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        let e = field.base().from_coefficient(ctx, c.clone())?;
        out.push(field.embed(ctx, e)?);
    }
    fz.make(ctx, out)
}

/// The derivative of Σ_{q(c)=0} w(c)·log S(c): the trace of w·D(S)/S in Q(x)(t)[z]/(q).
pub fn log_derivative(ctx: &mut Ctx, field: &ExpField, term: &ExpLogTerm) -> Res<ExpElement> {
    let fz = PolyRing::new(field.clone(), "z")?;
    let modulus = lift(ctx, field, &fz, &term.modulus)?;
    let algebra = Quotient::new(ctx, fz.clone(), modulus)?;
    let UnitAnalysis::Unit { inverse, .. } = algebra.analyze_unit(ctx, &term.argument)? else {
        return fail(Code::VerificationFailed, "logarithm inverse");
    };
    ctx.allocate(term.argument.coefficients().len() as u64 + 3)?;
    let mut derivatives = Vec::with_capacity(term.argument.coefficients().len());
    for c in term.argument.coefficients() {
        derivatives.push(field.derive(ctx, c)?);
    }
    let dg = fz.make(ctx, derivatives)?;
    let dg = algebra.make(ctx, &dg)?;
    let weight = lift(ctx, field, &fz, &term.weight)?;
    let weight = algebra.make(ctx, &weight)?;
    let wd = algebra.mul(ctx, &weight, &dg)?;
    let value = algebra.mul(ctx, &wd, &inverse)?;
    algebra.trace(ctx, &value)
}

/// PORT1's rational antiderivative embedded in Q(x)(t) (`embedRationalPrimitive`).
fn embed_rational(ctx: &mut Ctx, o: &FormalDomain, field: &ExpField, source: &Candidate) -> Res<ExpPrimitive> {
    let k = field.base();
    let field_part = field.embed(ctx, source.rational_part.clone())?;
    let fz = PolyRing::new(field.clone(), &o.z.variable)?;
    ctx.allocate(source.terms.len() as u64)?;
    let mut terms = Vec::with_capacity(source.terms.len());
    for term in &source.terms {
        let transposed = o.transpose(ctx, &term.argument)?;
        ctx.allocate(transposed.coefficients().len() as u64)?;
        let mut coefficients = Vec::with_capacity(transposed.coefficients().len());
        for c in transposed.coefficients() {
            coefficients.push(field.embed(ctx, k.from_poly(c.clone()))?);
        }
        let argument = fz.make(ctx, coefficients)?;
        terms.push(log_term(ctx, field, &o.z, &term.modulus, &term.weight, &argument)?);
    }
    Ok(ExpPrimitive { field_part, terms })
}

/// Σ y_k·t^k over the solved components (`reconstructExponentialSum`).
fn reconstruct(ctx: &mut Ctx, field: &ExpField, laurent: &Laurent, sum: &ExpSum) -> Res<ExpElement> {
    demand(
        sum.solved.len() == laurent.terms.len(),
        Code::VerificationFailed,
        "Laurent solved coverage",
    )?;
    ctx.allocate(laurent.terms.len() as u64)?;
    let t = field.generator(ctx)?;
    let mut out = field.zero();
    for (component, rde) in sum.components.iter().zip(&sum.solved) {
        ctx.tick(1)?;
        let group = &sum.groups[component.group];
        let (Some(y), [index]) = (&rde.particular, group.indices.as_slice()) else {
            return fail(Code::VerificationFailed, "Laurent coefficient correspondence");
        };
        let y = field.embed(ctx, y.clone())?;
        let power = field.power(ctx, &t, &laurent.terms[*index].power)?;
        let term = field.mul(ctx, &y, &power)?;
        out = field.add(ctx, &out, &term)?;
    }
    Ok(out)
}

/// Collects the conditions (`firstLevelConditions`).
struct Conditions<'a> {
    field: &'a ExpField,
    out: Vec<ExpCondition>,
}

impl Conditions<'_> {
    fn add(&mut self, ctx: &mut Ctx, category: Category, path: String, value: ExpElement) -> Res<()> {
        ctx.allocate(3 + path.len() as u64)?;
        demand(
            !self.field.is_zero(&value),
            Code::VerificationFailed,
            "zero retained condition",
        )?;
        self.out.push(ExpCondition { category, path, value });
        Ok(())
    }

    /// The denominator of a coefficient in Q(x).
    fn base_denominator(&mut self, ctx: &mut Ctx, a: &QxElement, path: String, category: Category) -> Res<()> {
        let d = self.field.base().from_poly(a.denominator().clone());
        let value = self.field.embed(ctx, d)?;
        self.add(ctx, category, path, value)
    }

    /// The outer denominator without its power of t, then every coefficient's denominator.
    fn native(&mut self, ctx: &mut Ctx, a: &ExpElement, path: &str) -> Res<()> {
        let (r, k) = (self.field.ring(), self.field.base());
        let den = a.denominator().coefficients();
        let power = special_power(a.denominator(), |c| k.is_zero(c));
        ctx.tick(power as u64)?;
        ctx.allocate((den.len() - power) as u64)?;
        if den.len() - power > 1 {
            let outer = r.make(ctx, den[power..].to_vec())?;
            let value = self.field.make(ctx, &outer, &r.one())?;
            self.add(ctx, Category::OuterDenominator, String::from(path), value)?;
        }
        for (label, p) in [("numerator", a.numerator()), ("denominator", a.denominator())] {
            for (i, c) in p.coefficients().iter().enumerate() {
                ctx.tick(1)?;
                let path = format!("{path}.{label}.{i}");
                self.base_denominator(ctx, c, path, Category::CoefficientDenominator)?;
            }
        }
        Ok(())
    }
}

/// The conditions of the input, and of the answer when there is one.
fn conditions(ctx: &mut Ctx, e: &ExponentialInput, primitive: Option<&ExpPrimitive>) -> Res<Vec<ExpCondition>> {
    let mut c = Conditions {
        field: &e.field,
        out: Vec::new(),
    };
    let construction = Category::Construction;
    c.base_denominator(
        ctx,
        &e.admission.argument,
        String::from("construction.common"),
        construction,
    )?;
    for (i, a) in e.admission.arguments.iter().enumerate() {
        c.base_denominator(ctx, a, format!("construction.argument.{i}"), construction)?;
    }
    c.native(ctx, &e.input, "input")?;
    if let Some(p) = primitive {
        c.native(ctx, &p.field_part, "primitive.field")?;
        for (i, term) in p.terms.iter().enumerate() {
            ctx.tick(1)?;
            for (j, a) in term.argument.coefficients().iter().enumerate() {
                c.native(ctx, a, &format!("primitive.log.{i}.argument.{j}"))?;
            }
            let path = format!("primitive.log.{i}.norm");
            c.add(ctx, Category::LogNorm, path.clone(), term.norm.clone())?;
            c.native(ctx, &term.norm, &path)?;
        }
    }
    Ok(c.out)
}

/// The candidate antiderivative of an integrand in Q(x)(t), or its non-elementarity obstruction.
pub fn exp_candidate(ctx: &mut Ctx, o: &FormalDomain, e: &ExponentialInput) -> Res<ExpCandidate> {
    let field = &e.field;
    let hermite = exp_hermite(ctx, field, &e.input)?;
    let residue = if field.is_zero(&hermite.residual) {
        None
    } else {
        Some(exp_residues(ctx, field, &hermite.residual)?)
    };
    ctx.allocate(12)?;
    let mut candidate = ExpCandidate {
        hermite,
        kind: ExpKind::NonconstantResidue,
        remainder: None,
        embedding: None,
        primitive: None,
        conditions: Vec::new(),
        residue,
    };
    if candidate.residue.as_ref().is_some_and(|r| r.nonconstant.is_some()) {
        candidate.conditions = conditions(ctx, e, None)?;
        return Ok(candidate);
    }
    let terms = candidate.residue.as_ref().map_or_else(Vec::new, |r| r.terms.clone());
    let mut derivative = field.zero();
    for term in &terms {
        let d = log_derivative(ctx, field, term)?;
        derivative = field.add(ctx, &derivative, &d)?;
    }
    let h = &candidate.hermite;
    let rest = field.add(ctx, &h.laurent, &h.residual)?;
    let value = field.sub(ctx, &rest, &derivative)?;
    let laurent = extract_laurent(ctx, field.base(), &e.admission.argument, &value)?;
    let sum = integrate_sum(ctx, o, &laurent)?;
    if let Some(rational) = &sum.rational {
        let embedding = embed_rational(ctx, o, field, rational)?;
        let exponential = reconstruct(ctx, field, &laurent, &sum)?;
        ctx.allocate((terms.len() + embedding.terms.len()) as u64)?;
        let rest = field.add(ctx, &embedding.field_part, &exponential)?;
        let field_part = field.add(ctx, &candidate.hermite.field_part, &rest)?;
        let mut all = terms;
        all.extend(embedding.terms.iter().cloned());
        let primitive = ExpPrimitive { field_part, terms: all };
        candidate.conditions = conditions(ctx, e, Some(&primitive))?;
        candidate.kind = ExpKind::Elementary;
        candidate.embedding = Some(embedding);
        candidate.primitive = Some(primitive);
    } else {
        candidate.conditions = conditions(ctx, e, None)?;
        candidate.kind = ExpKind::Laurent;
    }
    candidate.remainder = Some(ExpRemainder {
        derivative,
        value,
        laurent,
        sum,
    });
    Ok(candidate)
}
