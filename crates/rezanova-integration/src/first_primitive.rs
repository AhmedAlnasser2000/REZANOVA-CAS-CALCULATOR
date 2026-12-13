// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT2 G2b/G3a, shared with logarithms in PORT3 G2b; the log terms generalized over the base in PORT3 G4a): a
//! first-level answer's parts shared by the decision and the verifier: the field part with its log terms and each log
//! term's derivative certificate (port of the per-term evidence of `core/first-level-rational-primitive.ts`), over
//! Q(x) or a tower level ([`crate::differential::RationalBase`]), and, over Q(x), the conditions (port of
//! `core/first-level-rational-conditions.ts`).
//!
//! The derivative of Σ_{q(c)=0} w(c)·log S(c) is the trace, in K(t)[z]/(q), of h = w·D(S)·S⁻¹, where D(S) is
//! S's total derivative coefficient by coefficient in z.
//!
//! The conditions are TypeScript's, in its paths and order: the construction's (an exponential's argument
//! denominators, a logarithm's argument numerator and denominator), the denominators of the input and of the answer
//! (outer denominators without the power of t for an exponential, which never vanishes, and every coefficient's), and
//! each log norm.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::admission::ExponentialAdmission;
use crate::admission::{FirstElement, FirstField, QxElement};
use crate::decision::Candidate;
use crate::differential::{Differential, Monomial, RationalBase};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::execution_input::ExponentialInput;
use crate::field::Ring;
use crate::first_hermite::special_power;
use crate::first_residue::{LogTerm, log_term};
use crate::log_admission::LogarithmicAdmission;
use crate::poly::{Poly, PolyRing};
use crate::primitive::FormalDomain;
use crate::quotient::{Quotient, UnitAnalysis};
use crate::rational::Rational;
use crate::rational_function::Fraction;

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
pub struct FirstCondition {
    /// Its category.
    pub category: Category,
    /// Where it comes from (TypeScript's path).
    pub path: String,
    /// The value, in Q(x)(t).
    pub value: FirstElement,
}

/// A field part and log terms, over a base whose elements are `E` (Q(x) by default).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstPrimitive<E = QxElement> {
    /// The part in K(t).
    pub field_part: Fraction<E>,
    /// The log terms.
    pub terms: Vec<LogTerm<E>>,
}

/// A polynomial over Q as a polynomial over K(t).
pub fn lift<F: RationalBase>(
    ctx: &mut Ctx,
    field: &Monomial<F>,
    fz: &PolyRing<Monomial<F>>,
    p: &Poly<Rational>,
) -> Res<Poly<Fraction<F::E>>> {
    ctx.allocate(p.coefficients().len() as u64)?;
    let mut out = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        let e = field.base().of_rational(ctx, c)?;
        out.push(field.embed(ctx, e)?);
    }
    fz.make(ctx, out)
}

/// The derivative certificate of one log term Σ_{q(c)=0} w(c)·log S(c) (`differentiateFirstLevelPrimitive`'s per-term
/// evidence): S⁻¹ mod q, h = w·D(S)·S⁻¹ mod q, and the trace of h in Q(x)(t)[z]/(q), which is the term's derivative.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogTermCertificate<E = QxElement> {
    /// S⁻¹ modulo q, reduced.
    pub inverse: Poly<Fraction<E>>,
    /// h = w·D(S)·S⁻¹ modulo q, reduced.
    pub log_derivative: Poly<Fraction<E>>,
    /// The trace of h.
    pub trace: Fraction<E>,
}

/// K(t)[z], the log terms' ring (the residue variable's name does not affect any value).
pub fn residue_ring<F: RationalBase>(field: &Monomial<F>) -> Res<PolyRing<Monomial<F>>> {
    PolyRing::new(field.clone(), "z")
}

/// D(S), coefficient by coefficient in z.
pub fn argument_derivative<F: RationalBase>(
    ctx: &mut Ctx,
    field: &Monomial<F>,
    fz: &PolyRing<Monomial<F>>,
    s: &Poly<Fraction<F::E>>,
) -> Res<Poly<Fraction<F::E>>> {
    ctx.allocate(s.coefficients().len() as u64 + 3)?;
    let mut derivatives = Vec::with_capacity(s.coefficients().len());
    for c in s.coefficients() {
        derivatives.push(field.derive(ctx, c)?);
    }
    fz.make(ctx, derivatives)
}

/// Computes a log term's derivative certificate (the inverse comes from a unit analysis: a producer step).
pub fn certify_log_term<F: RationalBase>(
    ctx: &mut Ctx,
    field: &Monomial<F>,
    term: &LogTerm<F::E>,
) -> Res<LogTermCertificate<F::E>> {
    let fz = residue_ring(field)?;
    let modulus = lift(ctx, field, &fz, &term.modulus)?;
    let algebra = Quotient::new(ctx, fz.clone(), modulus)?;
    let UnitAnalysis::Unit { inverse, .. } = algebra.analyze_unit(ctx, &term.argument)? else {
        return fail(Code::VerificationFailed, "logarithm inverse");
    };
    let ds = argument_derivative(ctx, field, &fz, &term.argument)?;
    let ds = algebra.make(ctx, &ds)?;
    let weight = lift(ctx, field, &fz, &term.weight)?;
    let weight = algebra.make(ctx, &weight)?;
    let wd = algebra.mul(ctx, &weight, &ds)?;
    let log_derivative = algebra.mul(ctx, &wd, &inverse)?;
    let trace = algebra.trace(ctx, &log_derivative)?;
    Ok(LogTermCertificate {
        inverse,
        log_derivative,
        trace,
    })
}

/// Checks a log term and its certificate with the argument's derivative `ds` given, coefficient by coefficient in z
/// (PORT3 G5b: the caller checks `ds`, so that replay never differentiates): the monic square-free modulus, the weight
/// z mod q, the reduced argument, the norm (a nonzero resultant), S·S⁻¹ = 1 and h·S = w·D(S) modulo q, and h's trace
/// by Newton's sums.
pub fn check_log_term_with<F: RationalBase>(
    ctx: &mut Ctx,
    field: &Monomial<F>,
    t: &LogTerm<F::E>,
    c: &LogTermCertificate<F::E>,
    ds: &Poly<Fraction<F::E>>,
) -> Res<()> {
    let fail = Code::VerificationFailed;
    let qz = PolyRing::new(crate::field::RationalField, "z")?;
    let residue = qz.x(ctx)?;
    let fz = residue_ring(field)?;
    let n = t.modulus.degree();
    let monic = n > 0 && qz.leading(&t.modulus)? == Rational::one();
    demand(monic, fail, "log modulus must be monic and nonconstant")?;
    Quotient::new(ctx, qz.clone(), t.modulus.clone())?;
    let weight = crate::poly::divide(ctx, &qz, &residue, &t.modulus)?.remainder;
    demand(t.weight == weight, fail, "log weight must be the residue")?;
    demand(t.argument.degree() < n, fail, "unreduced log argument")?;
    let lifted = lift(ctx, field, &fz, &t.modulus)?;
    let norm = crate::subresultant::resultant(ctx, &fz, &lifted, &t.argument)?;
    demand(!field.is_zero(&t.norm) && norm == t.norm, fail, "log norm")?;
    let algebra = Quotient {
        ring: fz.clone(),
        modulus: lifted,
    };
    let certified = c.inverse.degree() < n && c.log_derivative.degree() < n;
    demand(certified, fail, "unreduced derivative certificate")?;
    demand(
        algebra.mul(ctx, &t.argument, &c.inverse)? == fz.one(),
        fail,
        "log argument inverse identity",
    )?;
    let w = lift(ctx, field, &fz, &t.weight)?;
    let ds = algebra.make(ctx, ds)?;
    let left = algebra.mul(ctx, &c.log_derivative, &t.argument)?;
    let right = algebra.mul(ctx, &w, &ds)?;
    demand(left == right, fail, "weighted logarithmic derivative identity")?;
    demand(
        algebra.trace_by_newton_sums(ctx, &c.log_derivative)? == c.trace,
        fail,
        "trace Newton identity",
    )
}

/// The derivative of a log term: its certificate's trace.
pub fn log_derivative<F: RationalBase>(
    ctx: &mut Ctx,
    field: &Monomial<F>,
    term: &LogTerm<F::E>,
) -> Res<Fraction<F::E>> {
    Ok(certify_log_term(ctx, field, term)?.trace)
}

/// PORT1's rational antiderivative embedded in Q(x)(t) (`embedRationalPrimitive`).
pub fn embed_rational(ctx: &mut Ctx, o: &FormalDomain, field: &FirstField, source: &Candidate) -> Res<FirstPrimitive> {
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
    Ok(FirstPrimitive { field_part, terms })
}

/// Collects the conditions (`firstLevelConditions`).
struct Conditions<'a> {
    field: &'a FirstField,
    out: Vec<FirstCondition>,
}

impl Conditions<'_> {
    fn add(&mut self, ctx: &mut Ctx, category: Category, path: String, value: FirstElement) -> Res<()> {
        ctx.allocate(3 + path.len() as u64)?;
        demand(
            !self.field.is_zero(&value),
            Code::VerificationFailed,
            "zero retained condition",
        )?;
        self.out.push(FirstCondition { category, path, value });
        Ok(())
    }

    /// The denominator of a coefficient in Q(x).
    fn base_denominator(&mut self, ctx: &mut Ctx, a: &QxElement, path: String, category: Category) -> Res<()> {
        let d = self.field.base().from_poly(a.denominator().clone());
        let value = self.field.embed(ctx, d)?;
        self.add(ctx, category, path, value)
    }

    /// The outer denominator without its power of t, then every coefficient's denominator.
    fn native(&mut self, ctx: &mut Ctx, a: &FirstElement, path: &str) -> Res<()> {
        let (r, k) = (self.field.ring(), self.field.base());
        let den = a.denominator().coefficients();
        let power = if self.field.is_exponential() {
            special_power(a.denominator(), |c| k.is_zero(c))
        } else {
            0
        };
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

/// The admission a field's construction conditions come from.
#[derive(Clone, Copy, Debug)]
pub enum Construction<'a> {
    /// t = e^a.
    Exponential(&'a ExponentialAdmission),
    /// t = log a.
    Logarithmic(&'a LogarithmicAdmission),
}

/// The conditions of an exponential input, and of its answer when there is one (`firstLevelConditions`).
pub fn conditions(ctx: &mut Ctx, e: &ExponentialInput, primitive: Option<&FirstPrimitive>) -> Res<Vec<FirstCondition>> {
    first_conditions(
        ctx,
        &e.field,
        Construction::Exponential(&e.admission),
        &e.input,
        primitive,
    )
}

/// The conditions of an input in Q(x)(t), and of its answer when there is one (`firstLevelConditions`).
pub fn first_conditions(
    ctx: &mut Ctx,
    field: &FirstField,
    construction: Construction<'_>,
    input: &FirstElement,
    primitive: Option<&FirstPrimitive>,
) -> Res<Vec<FirstCondition>> {
    let mut c = Conditions { field, out: Vec::new() };
    let category = Category::Construction;
    match construction {
        Construction::Exponential(admission) => {
            c.base_denominator(ctx, &admission.argument, String::from("construction.common"), category)?;
            for (i, a) in admission.arguments.iter().enumerate() {
                c.base_denominator(ctx, a, format!("construction.argument.{i}"), category)?;
            }
        }
        Construction::Logarithmic(admission) => {
            let a = &admission.argument;
            for (label, p) in [("numerator", a.numerator()), ("denominator", a.denominator())] {
                let value = field.embed(ctx, field.base().from_poly(p.clone()))?;
                c.add(ctx, category, format!("construction.argument.{label}"), value)?;
            }
        }
    }
    c.native(ctx, input, "input")?;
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
