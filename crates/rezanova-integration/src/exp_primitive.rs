//! L4 (PORT2 G2b/G3a): an exponential answer's parts shared by the decision and the verifier: the field part with its
//! log terms, each log term's derivative certificate (port of the per-term evidence of
//! `core/first-level-rational-primitive.ts`), and the conditions (port of `core/first-level-rational-conditions.ts`).
//!
//! The derivative of Σ_{q(c)=0} w(c)·log S(c) is the trace, in Q(x)(t)[z]/(q), of h = w·D(S)·S⁻¹, where D(S) is
//! S's total derivative coefficient by coefficient in z.
//!
//! The conditions are TypeScript's, in its paths and order: the denominators of the construction's arguments, of the
//! input and of the answer (outer denominators without the power of t, which never vanishes, and every
//! coefficient's), and each log norm.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::admission::{ExpElement, ExpField, QxElement};
use crate::differential::Differential;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::execution_input::ExponentialInput;
use crate::exp_hermite::special_power;
use crate::exp_residue::ExpLogTerm;
use crate::field::Ring;
use crate::poly::{Poly, PolyRing};
use crate::quotient::{Quotient, UnitAnalysis};
use crate::rational::Rational;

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

/// A polynomial over Q as a polynomial over Q(x)(t).
pub fn lift(ctx: &mut Ctx, field: &ExpField, fz: &PolyRing<ExpField>, p: &Poly<Rational>) -> Res<Poly<ExpElement>> {
    ctx.allocate(p.coefficients().len() as u64)?;
    let mut out = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        let e = field.base().from_coefficient(ctx, c.clone())?;
        out.push(field.embed(ctx, e)?);
    }
    fz.make(ctx, out)
}

/// The derivative certificate of one log term Σ_{q(c)=0} w(c)·log S(c) (`differentiateFirstLevelPrimitive`'s per-term
/// evidence): S⁻¹ mod q, h = w·D(S)·S⁻¹ mod q, and the trace of h in Q(x)(t)[z]/(q), which is the term's derivative.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpTermCertificate {
    /// S⁻¹ modulo q, reduced.
    pub inverse: Poly<ExpElement>,
    /// h = w·D(S)·S⁻¹ modulo q, reduced.
    pub log_derivative: Poly<ExpElement>,
    /// The trace of h.
    pub trace: ExpElement,
}

/// Q(x)(t)[z], the log terms' ring (the residue variable's name does not affect any value).
pub fn residue_ring(field: &ExpField) -> Res<PolyRing<ExpField>> {
    PolyRing::new(field.clone(), "z")
}

/// D(S), coefficient by coefficient in z.
pub fn argument_derivative(
    ctx: &mut Ctx,
    field: &ExpField,
    fz: &PolyRing<ExpField>,
    s: &Poly<ExpElement>,
) -> Res<Poly<ExpElement>> {
    ctx.allocate(s.coefficients().len() as u64 + 3)?;
    let mut derivatives = Vec::with_capacity(s.coefficients().len());
    for c in s.coefficients() {
        derivatives.push(field.derive(ctx, c)?);
    }
    fz.make(ctx, derivatives)
}

/// Computes a log term's derivative certificate (the inverse comes from a unit analysis: a producer step).
pub fn certify_log_term(ctx: &mut Ctx, field: &ExpField, term: &ExpLogTerm) -> Res<ExpTermCertificate> {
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
    Ok(ExpTermCertificate {
        inverse,
        log_derivative,
        trace,
    })
}

/// The derivative of a log term: its certificate's trace.
pub fn log_derivative(ctx: &mut Ctx, field: &ExpField, term: &ExpLogTerm) -> Res<ExpElement> {
    Ok(certify_log_term(ctx, field, term)?.trace)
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

/// The conditions of the input, and of the answer when there is one (`firstLevelConditions`).
pub fn conditions(ctx: &mut Ctx, e: &ExponentialInput, primitive: Option<&ExpPrimitive>) -> Res<Vec<ExpCondition>> {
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
