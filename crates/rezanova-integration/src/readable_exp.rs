// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L5 (PORT2 G4): the readable form of an exponential antiderivative, beside its exact answer (which never changes).
//!
//! A log term in t = e^g whose argument has number coefficients, Σ_{q(a)=0} a·log S(a, t) with S ∈ Q[a][t], is
//! exactly PORT1's root-log term with t in place of x, so PORT1's readable algebra applies unchanged ([`log_groups`]):
//! rational roots give ln|…|, roots in one real Q(√d) give ln and arctan forms (Rioboo), equal coefficients merge,
//! arguments are scaled to integers. Only the |·| rule differs: an argument needs to be positive for t > 0 alone,
//! since e^g > 0. The embedded rational logs (degree 0 in t) are PORT1's terms in x.
//!
//! Owner decisions (2026-12-04): number coefficients now (a log argument with x next to e^g stays an exact root sum,
//! a named follow-up); plain exponentials, never hyperbolic forms; PORT1's choices carried over (up to one square root,
//! equal coefficients merged, always-true conditions off the main line).
//!
//! The conditions are the exponential normalization's restrictions and the answer's conditions, each read as a
//! polynomial in t over Q(x), normalized and merged. One is always true when it is a nonzero constant, a polynomial
//! in x with no real root, or a polynomial in t with number coefficients and no root for t > 0.
//!
//! [`check_readable_exponential`] proves the record by exact differentiation: each group, in its own field, has the
//! derivative of the canonical factors it replaces, and D(field part) + the groups' derivatives (the t-groups' scaled
//! by D(t) = g′·t) + the exact terms' traces is the integrand.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::admission::{FirstElement, FirstField, Qx, QxElement, scalar_value};
use crate::differential::Differential;
use crate::execution::{Code, Ctx, Res, demand};
use crate::execution_input::ExponentialInput;
use crate::field::{IntegralDomain, RationalField, Ring};
use crate::first_primitive::{Category, FirstCondition, FirstPrimitive, log_derivative};
use crate::first_residue::LogTerm;
use crate::multivariate::Mv;
use crate::normalize::{ExpNormalization, QFraction, RestrictionKind};
use crate::poly::{Poly, PolyRing};
use crate::primitive::{FormalDomain, QPolyPoly, RootLogTerm};
use crate::rational::Rational;
use crate::readable::{Group, Origin, Positivity, check_groups, log_groups};
use crate::sturm::{positive_on_half_line, real_root_count};

/// p ≠ 0 for a polynomial p in t over Q(x) (normalized: no power of t, polynomial coefficients, numeric leading
/// coefficient 1), or a restriction not readable in t (`None`), with its origins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpReadableCondition {
    /// p, or `None` when the restriction's exponents are not integer multiples of g.
    pub polynomial: Option<Poly<QxElement>>,
    /// Every origin.
    pub origins: Vec<Origin>,
    /// Never fails for real x.
    pub always_true: bool,
}

/// The readable form of an exponential antiderivative.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpReadable {
    /// g, so that t reads as e^g.
    pub argument: QxElement,
    /// The field part, unchanged.
    pub field_part: FirstElement,
    /// The logs in x (the embedded rational part's), by field.
    pub x_groups: Vec<Group>,
    /// The logs in t with number coefficients, by field; their pieces are polynomials in t.
    pub t_groups: Vec<Group>,
    /// The terms kept as exact root sums (x next to e^g), with their index.
    pub exact: Vec<(usize, LogTerm)>,
    /// The conditions, with duplicates merged.
    pub conditions: Vec<ExpReadableCondition>,
}

/// The answer's log terms by kind: in x, in t with number coefficients, and exact.
struct Partition {
    x: Vec<(usize, RootLogTerm)>,
    t: Vec<(usize, RootLogTerm)>,
    exact: Vec<(usize, LogTerm)>,
}

/// The formal domain of t, for the logs in t.
fn t_domain(field: &FirstField) -> Res<FormalDomain> {
    FormalDomain::new(&field.ring().variable)
}

/// Splits the answer's log terms by kind, as root-log terms where they are PORT1's.
fn partition(ctx: &mut Ctx, o: &FormalDomain, ot: &FormalDomain, primitive: &FirstPrimitive) -> Res<Partition> {
    let mut out = Partition {
        x: Vec::new(),
        t: Vec::new(),
        exact: Vec::new(),
    };
    for (i, term) in primitive.terms.iter().enumerate() {
        ctx.tick(1)?;
        let s = term.argument.coefficients();
        let polynomial = s.iter().all(|c| c.denominator().degree() == 0);
        let dt = s.iter().map(|c| c.numerator().degree()).max().unwrap_or(-1);
        let constant = |c: &QxElement| c.denominator().degree() == 0 && c.numerator().degree() <= 0;
        if polynomial
            && dt == 0
            && s.iter()
                .all(|c| c.numerator().coefficients()[0].denominator().degree() == 0)
        {
            // In x: Σ_j c_j(x)·a^j, read as a polynomial in x over Q[a].
            let rows: Vec<&Poly<Rational>> = s.iter().map(|c| c.numerator().coefficients()[0].numerator()).collect();
            let argument = transpose(ctx, o, &rows)?;
            out.x.push((i, o.term(ctx, &term.modulus, &term.weight, &argument)?));
        } else if polynomial && dt > 0 && s.iter().all(|c| c.numerator().coefficients().iter().all(constant)) {
            // In t with number coefficients: Σ_j c_j(t)·a^j, read as a polynomial in t over Q[a].
            let mut rows = Vec::with_capacity(s.len());
            for c in s {
                let values = c
                    .numerator()
                    .coefficients()
                    .iter()
                    .map(|v| scalar_value(v).unwrap_or_else(Rational::zero));
                rows.push(ot.x.make(ctx, values.collect())?);
            }
            let rows: Vec<&Poly<Rational>> = rows.iter().collect();
            let argument = transpose(ctx, ot, &rows)?;
            out.t.push((i, ot.term(ctx, &term.modulus, &term.weight, &argument)?));
        } else {
            out.exact.push((i, term.clone()));
        }
    }
    Ok(out)
}

/// Σ_j rows[j]·a^j, rows polynomials in the domain's variable, as a polynomial in that variable over Q[a].
fn transpose(ctx: &mut Ctx, o: &FormalDomain, rows: &[&Poly<Rational>]) -> Res<QPolyPoly> {
    let length = rows.iter().map(|r| r.coefficients().len()).max().unwrap_or(0);
    ctx.allocate((length * rows.len() + length) as u64)?;
    let mut out = Vec::with_capacity(length);
    for i in 0..length {
        let column = rows
            .iter()
            .map(|r| r.coefficient(i).cloned().unwrap_or_else(Rational::zero));
        out.push(o.z.make(ctx, column.collect())?);
    }
    o.arguments.make(ctx, out)
}

fn refs(terms: &[(usize, RootLogTerm)]) -> Vec<(usize, &RootLogTerm)> {
    terms.iter().map(|(i, t)| (*i, t)).collect()
}

/// The readable form of an exponential antiderivative for `e`, with its conditions.
pub fn readable_exponential(
    ctx: &mut Ctx,
    o: &FormalDomain,
    normalization: &ExpNormalization,
    e: &ExponentialInput,
    primitive: &FirstPrimitive,
    conditions: &[FirstCondition],
) -> Res<ExpReadable> {
    let ot = t_domain(&e.field)?;
    let parts = partition(ctx, o, &ot, primitive)?;
    let x_groups = log_groups(ctx, o, &refs(&parts.x), Positivity::WholeLine)?;
    let t_groups = log_groups(ctx, &ot, &refs(&parts.t), Positivity::PositiveHalfLine)?;
    Ok(ExpReadable {
        argument: e.admission.argument.clone(),
        field_part: primitive.field_part.clone(),
        x_groups,
        t_groups,
        exact: parts.exact,
        conditions: readable_conditions(ctx, o, normalization, e, conditions)?,
    })
}

/// A restriction's numerator over the exponential basis as a polynomial in t: e^{Σ pᵢbᵢ} is tⁿ when Σ pᵢbᵢ = n·g,
/// shifted by the lowest power (t never vanishes); `None` when an exponent is not an integer multiple of g.
fn restriction_poly(
    ctx: &mut Ctx,
    k: &Qx,
    basis: &[QxElement],
    g: &QxElement,
    mv: &Mv<QxElement>,
) -> Res<Option<Vec<(i64, QxElement)>>> {
    let mut out = Vec::with_capacity(mv.terms().len());
    for term in mv.terms() {
        ctx.tick(1)?;
        let mut exponent = k.zero();
        for (p, b) in term.powers.iter().zip(basis) {
            let n = k.of_integer(ctx, &BigInt::from(*p))?;
            let m = k.mul(ctx, &n, b)?;
            exponent = k.add(ctx, &exponent, &m)?;
        }
        let ratio = k.exact_divide(ctx, &exponent, g)?;
        let n = match scalar_value(&ratio) {
            Some(r) if r.is_integer() => r.numerator().to_i64(),
            _ => None,
        };
        let Some(n) = n else {
            return Ok(None);
        };
        out.push((n, term.coefficient.clone()));
    }
    Ok(Some(out))
}

/// A polynomial in t over Q(x) from (power, coefficient) pairs, shifted so its lowest power is 0.
fn from_powers(ctx: &mut Ctx, field: &FirstField, pairs: &[(i64, QxElement)]) -> Res<Poly<QxElement>> {
    let (r, k) = (field.ring(), field.base());
    let low = pairs.iter().map(|p| p.0).min().unwrap_or(0);
    let high = pairs.iter().map(|p| p.0).max().unwrap_or(0);
    let length = (high - low + 1) as usize;
    ctx.allocate(length as u64)?;
    let mut cs = alloc::vec![k.zero(); length];
    for (n, c) in pairs {
        let at = (n - low) as usize;
        cs[at] = k.add(ctx, &cs[at], c)?;
    }
    r.make(ctx, cs)
}

/// p normalized: powers of t removed, x-denominators cleared, numeric leading coefficient 1.
fn normalized(ctx: &mut Ctx, field: &FirstField, p: &Poly<QxElement>) -> Res<Poly<QxElement>> {
    let (r, k) = (field.ring(), field.base());
    let low = p.coefficients().iter().take_while(|c| k.is_zero(c)).count();
    let p = r.make(ctx, p.coefficients()[low..].to_vec())?;
    if p.is_zero() {
        return Ok(p);
    }
    let mut lcm = k.ring.one();
    for c in p.coefficients() {
        let g = crate::poly::gcd(ctx, &k.ring, &lcm, c.denominator())?;
        let m = crate::poly::exact_divide(ctx, &k.ring, &lcm, &g)?;
        lcm = k.ring.mul(ctx, &m, c.denominator())?;
    }
    let p = r.scale(ctx, &p, &k.from_poly(lcm))?;
    let lead = r.leading(&p)?;
    let number = k.ring.leading(lead.numerator())?;
    let reciprocal = number.inverse(ctx)?;
    let inverse = k.from_coefficient(ctx, reciprocal)?;
    r.scale(ctx, &p, &inverse)
}

/// Whether p ≠ 0 holds for every real x: a nonzero constant, a polynomial in x with no real root, or a polynomial in
/// t with number coefficients and no root for t > 0.
fn always_true(ctx: &mut Ctx, o: &FormalDomain, p: &Poly<QxElement>) -> Res<bool> {
    if p.is_zero() {
        return Ok(false);
    }
    if p.degree() == 0 {
        let c = &p.coefficients()[0];
        return Ok(c.denominator().degree() == 0 && real_root_count(ctx, &o.x, c.numerator())? == 0);
    }
    let Some(values) = p
        .coefficients()
        .iter()
        .map(scalar_value)
        .collect::<Option<Vec<Rational>>>()
    else {
        return Ok(false);
    };
    let rt = PolyRing::new(RationalField, "t")?;
    let q = rt.make(ctx, values)?;
    let negated = rt.neg(ctx, &q)?;
    Ok(positive_on_half_line(ctx, &rt, &q)? || positive_on_half_line(ctx, &rt, &negated)?)
}

/// The readable conditions: the normalization's restrictions, then the answer's (or the input's) conditions, with
/// TypeScript's origin categories; normalized, merged and flagged.
pub fn readable_conditions(
    ctx: &mut Ctx,
    o: &FormalDomain,
    normalization: &ExpNormalization,
    e: &ExponentialInput,
    conditions: &[FirstCondition],
) -> Res<Vec<ExpReadableCondition>> {
    let (field, k) = (&e.field, e.field.base());
    let origin = |category: &str, path: String| Origin {
        category: category.into(),
        path,
    };
    let mut list: Vec<(Option<Poly<QxElement>>, Origin)> = Vec::new();
    for r in &normalization.restrictions {
        let category = if r.kind == RestrictionKind::ArgumentDenominator {
            "argument-denominator"
        } else {
            "source"
        };
        let path = if r.provenance.is_empty() {
            format!("source.node.{}.{}", r.node, r.kind.name())
        } else {
            r.provenance.clone()
        };
        let pairs = restriction_poly(
            ctx,
            k,
            &normalization.basis.basis,
            &e.admission.argument,
            &r.value.numerator,
        )?;
        let polynomial = match pairs {
            Some(pairs) => Some(from_powers(ctx, field, &pairs)?),
            None => None,
        };
        list.push((polynomial, origin(category, path)));
    }
    for c in conditions {
        let category: String = match c.category {
            Category::Construction => "argument-denominator".into(),
            Category::OuterDenominator if c.path.starts_with("input") => "input-denominator".into(),
            Category::OuterDenominator => "primitive-denominator".into(),
            other => other.name().into(),
        };
        list.push((Some(c.value.numerator().clone()), origin(&category, c.path.clone())));
    }
    let mut out: Vec<ExpReadableCondition> = Vec::new();
    for (p, from) in list {
        ctx.tick(1)?;
        let p = match p {
            Some(p) => Some(normalized(ctx, field, &p)?),
            None => None,
        };
        match out.iter_mut().find(|c| p.is_some() && c.polynomial == p) {
            Some(c) => c.origins.push(from),
            None => {
                let always_true = match &p {
                    Some(q) => always_true(ctx, o, q)?,
                    None => false,
                };
                out.push(ExpReadableCondition {
                    polynomial: p,
                    origins: Vec::from([from]),
                    always_true,
                });
            }
        }
    }
    Ok(out)
}

/// A function of t alone, read in Q(x)(t).
fn lift_t(ctx: &mut Ctx, field: &FirstField, q: &QFraction) -> Res<FirstElement> {
    let (r, k) = (field.ring(), field.base());
    let read = |ctx: &mut Ctx, p: &Poly<Rational>| -> Res<Poly<QxElement>> {
        let mut cs = Vec::with_capacity(p.coefficients().len());
        for c in p.coefficients() {
            cs.push(k.from_coefficient(ctx, c.clone())?);
        }
        r.make(ctx, cs)
    };
    let (n, d) = (read(ctx, q.numerator())?, read(ctx, q.denominator())?);
    field.make(ctx, &n, &d)
}

/// Proves a readable form by exact differentiation against the integrand, and re-proves its conditions.
pub fn check_readable_exponential(
    ctx: &mut Ctx,
    o: &FormalDomain,
    normalization: &ExpNormalization,
    e: &ExponentialInput,
    primitive: &FirstPrimitive,
    conditions: &[FirstCondition],
    readable: &ExpReadable,
) -> Res<()> {
    let failed = Code::VerificationFailed;
    let field = &e.field;
    let same = readable.argument == e.admission.argument && readable.field_part == primitive.field_part;
    demand(same, failed, "readable generator or field part")?;
    let ot = t_domain(field)?;
    let parts = partition(ctx, o, &ot, primitive)?;
    demand(readable.exact == parts.exact, failed, "readable exact terms")?;
    let dx = check_groups(ctx, o, &refs(&parts.x), &readable.x_groups, Positivity::WholeLine)?;
    let dt = check_groups(
        ctx,
        &ot,
        &refs(&parts.t),
        &readable.t_groups,
        Positivity::PositiveHalfLine,
    )?;
    let mut total = field.derive(ctx, &primitive.field_part)?;
    let dx = field.embed(ctx, dx)?;
    total = field.add(ctx, &total, &dx)?;
    // D(f(t)) = f′(t)·D(t) = f′(t)·g′·t.
    let dt = lift_t(ctx, field, &dt)?;
    let t = field.generator(ctx)?;
    let rate = field.embed(ctx, field.rate()?.clone())?;
    let dtg = field.mul(ctx, &dt, &t)?;
    let dtg = field.mul(ctx, &dtg, &rate)?;
    total = field.add(ctx, &total, &dtg)?;
    for (_, term) in &readable.exact {
        let d = log_derivative(ctx, field, term)?;
        total = field.add(ctx, &total, &d)?;
    }
    demand(
        total == e.input,
        failed,
        "readable derivative differs from the integrand",
    )?;
    let expected = readable_conditions(ctx, o, normalization, e, conditions)?;
    demand(readable.conditions == expected, failed, "readable conditions")
}

#[cfg(test)]
mod tests;
