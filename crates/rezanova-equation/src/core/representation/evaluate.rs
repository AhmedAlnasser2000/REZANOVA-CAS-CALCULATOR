// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact evaluation of number-only subgraphs (port of `representation/evaluate.ts`). A value is returned only when
//! it is exactly a rational or an algebraic number; there is never a floating-point answer. Otherwise the result says
//! why: `free-symbol`, `transcendental` (provably not algebraic, or involves π), `incomplete-implementation` (an
//! exact algebraic value exists but is not computed yet), or `undefined` (no value in the problem's domain).

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::ZZ;
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::rational::{Rational, r_abs, r_add, r_compare, r_inverse, r_multiply, r_negate, rational};
use crate::core::algebraic::arithmetic as algebraic;
use crate::core::algebraic::cyclotomic::cyclotomic;
use crate::core::algebraic::real_roots::compare_rational;
use crate::core::algebraic::root_of::{
    ComplexRoot, RealRoot, RootOf, compare_real, real_roots_z, refine_complex, refine_real, roots_of_irreducible,
};
use crate::core::execution::{Code, Ctx, EqError, Res};
use crate::core::representation::arc_unit::{Arc, ArcArgument, arc_unit_root};
use crate::core::representation::enclosure::{Bounds, minus_inverse_e, pi_multiple_bounds};
use crate::core::representation::expression::{Constant, ExprId, ExpressionStore, Func, Node, children_of, safe_count};
use crate::core::representation::unit_circle::unit_circle_parts;

/// ℝ or ℂ, for evaluation.
pub use crate::core::representation::relation::Domain as EvaluationDomain;

/// An exact value: a rational or an algebraic number.
#[derive(Clone, Debug)]
pub enum ExactValue {
    /// A rational.
    Rational(Rational),
    /// An algebraic number (irrational).
    Algebraic(RootOf),
}

/// Why a value is not exact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotExactReason {
    /// The expression is not a number.
    FreeSymbol,
    /// Provably not algebraic, or involves π.
    Transcendental,
    /// An exact value exists but is not computed yet.
    IncompleteImplementation,
}

/// The result of exact evaluation.
#[derive(Clone, Debug)]
pub enum Evaluation {
    /// The exact value.
    Exact(ExactValue),
    /// No exact value, and why.
    NotExact(NotExactReason, String),
    /// No value in the domain.
    Undefined(String),
}

/// Inside evaluation: a stop (a non-exact evaluation) or an algebra error.
#[derive(Debug)]
pub(crate) enum Stop {
    Eval(Box<Evaluation>),
    Algebra(EqError),
}

impl From<EqError> for Stop {
    fn from(e: EqError) -> Self {
        Stop::Algebra(e)
    }
}

/// A result inside evaluation.
pub(crate) type E<T> = Result<T, Stop>;

fn not_exact<T>(reason: NotExactReason, detail: impl Into<String>) -> E<T> {
    Err(Stop::Eval(Box::new(Evaluation::NotExact(reason, detail.into()))))
}

fn undefined_value<T>(detail: impl Into<String>) -> E<T> {
    Err(Stop::Eval(Box::new(Evaluation::Undefined(detail.into()))))
}

/// A stop escaping exact evaluation becomes an error (TypeScript lets it propagate as a thrown object).
pub(crate) fn escaped<T>(r: E<T>) -> Res<T> {
    r.map_err(|s| match s {
        Stop::Algebra(e) => e,
        Stop::Eval(_) => EqError {
            code: Code::InvalidInput,
            reason: "an evaluation stopped outside exact evaluation",
        },
    })
}

fn q(value: Rational) -> ExactValue {
    ExactValue::Rational(value)
}

fn int(ctx: &mut Ctx, n: i64) -> Res<Rational> {
    rational(ctx, BigInt::from(n), BigInt::ONE)
}

/// The value as a root (a rational becomes the root of its linear polynomial).
pub fn as_root(ctx: &mut Ctx, v: &ExactValue) -> Res<RootOf> {
    match v {
        ExactValue::Algebraic(r) => Ok(r.clone()),
        ExactValue::Rational(r) => {
            let p = poly::make::<ZZ>(ctx, vec![-&r.num, r.den.clone()])?;
            Ok(RootOf::Real(real_roots_z(ctx, &p)?.remove(0).0))
        }
    }
}

/// The value as a real root.
pub fn as_real_root(ctx: &mut Ctx, v: &ExactValue) -> Res<RealRoot> {
    match as_root(ctx, v)? {
        RootOf::Real(r) => Ok(r),
        RootOf::Complex(_) => Err(EqError {
            code: Code::InvalidInput,
            reason: "a real value expected",
        }),
    }
}

/// Rational algebraic numbers are reported as rationals.
pub fn normalize_value(v: RootOf) -> ExactValue {
    match v {
        RootOf::Real(r) if r.poly.len() == 2 => q(r.lo),
        other => ExactValue::Algebraic(other),
    }
}

fn is_zero(v: &ExactValue) -> bool {
    matches!(v, ExactValue::Rational(r) if r.num.is_zero())
}

fn is_one(v: &ExactValue) -> bool {
    matches!(v, ExactValue::Rational(r) if r.num.is_one() && r.den.is_one())
}

/// Sign of a real value; None for non-real values.
pub(crate) fn real_sign(ctx: &mut Ctx, v: &ExactValue) -> Res<Option<i8>> {
    match v {
        ExactValue::Rational(r) => Ok(Some(r.num.signum() as i8)),
        ExactValue::Algebraic(RootOf::Complex(_)) => Ok(None),
        ExactValue::Algebraic(RootOf::Real(r)) => {
            let z = int(ctx, 0)?;
            let zr = as_real_root(ctx, &q(z))?;
            Ok(Some(ord(compare_real(ctx, r, &zr)?)))
        }
    }
}

fn ord(o: Ordering) -> i8 {
    match o {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

fn compare_to_rational(ctx: &mut Ctx, v: &ExactValue, r: &Rational) -> Res<Option<i8>> {
    match v {
        ExactValue::Rational(a) => Ok(Some(ord(r_compare(ctx, a, r)?))),
        ExactValue::Algebraic(RootOf::Complex(_)) => Ok(None),
        ExactValue::Algebraic(RootOf::Real(a)) => {
            let rr = as_real_root(ctx, &q(r.clone()))?;
            Ok(Some(ord(compare_real(ctx, a, &rr)?)))
        }
    }
}

/// a + b.
pub fn add_values(ctx: &mut Ctx, a: &ExactValue, b: &ExactValue) -> Res<ExactValue> {
    if let (ExactValue::Rational(x), ExactValue::Rational(y)) = (a, b) {
        return Ok(q(r_add(ctx, x, y)?));
    }
    let ra = as_root(ctx, a)?;
    let rb = as_root(ctx, b)?;
    Ok(normalize_value(algebraic::add(ctx, &ra, &rb)?))
}

/// a·b.
pub fn multiply_values(ctx: &mut Ctx, a: &ExactValue, b: &ExactValue) -> Res<ExactValue> {
    if let (ExactValue::Rational(x), ExactValue::Rational(y)) = (a, b) {
        return Ok(q(r_multiply(ctx, x, y)?));
    }
    if is_zero(a) || is_zero(b) {
        return Ok(q(int(ctx, 0)?));
    }
    // A rational factor scales the minimal polynomial (no resultant; 1·α is α).
    if let (ExactValue::Rational(x), ExactValue::Algebraic(r)) = (a, b) {
        return Ok(if is_one(a) {
            b.clone()
        } else {
            normalize_value(algebraic::scale(ctx, r, x)?)
        });
    }
    if let (ExactValue::Algebraic(r), ExactValue::Rational(y)) = (a, b) {
        return Ok(if is_one(b) {
            a.clone()
        } else {
            normalize_value(algebraic::scale(ctx, r, y)?)
        });
    }
    let ra = as_root(ctx, a)?;
    let rb = as_root(ctx, b)?;
    Ok(normalize_value(algebraic::multiply(ctx, &ra, &rb)?))
}

fn inverse_value(ctx: &mut Ctx, a: &ExactValue) -> E<ExactValue> {
    if is_zero(a) {
        return undefined_value("division by zero");
    }
    Ok(match a {
        ExactValue::Rational(r) => q(r_inverse(ctx, r)?),
        ExactValue::Algebraic(r) => normalize_value(algebraic::inverse(ctx, r)?),
    })
}

fn integer_power(ctx: &mut Ctx, a: &ExactValue, n: &BigInt) -> E<ExactValue> {
    if n.is_zero() {
        return if is_zero(a) {
            undefined_value("0^0")
        } else {
            Ok(q(int(ctx, 1)?))
        };
    }
    let mut base = if n.is_negative() {
        inverse_value(ctx, a)?
    } else {
        a.clone()
    };
    let mut e = n.abs();
    let mut result = q(int(ctx, 1)?);
    // An algebraic base: one resultant of degree deg α instead of repeated products.
    if let ExactValue::Algebraic(r) = &base
        && e >= BigInt::from(2)
    {
        return Ok(normalize_value(algebraic::power(ctx, r, &e)?));
    }
    while e.is_positive() {
        ctx.tick(1)?;
        if e.is_odd() {
            result = multiply_values(ctx, &result, &base)?;
        }
        e = e.shr_floor(1);
        if e.is_positive() {
            base = multiply_values(ctx, &base, &base)?;
        }
    }
    Ok(result)
}

/// The positive real k-th root of a positive real value b: the root of m(xᵏ) of b's rank among the positive roots.
fn positive_root(ctx: &mut Ctx, b: &ExactValue, k: u64) -> Res<ExactValue> {
    let root = as_real_root(ctx, b)?;
    let m = &root.poly;
    let k = k as usize;
    ctx.allocate(((m.len() - 1) * k + 1) as u64)?;
    let mut spread = vec![BigInt::ZERO; (m.len() - 1) * k + 1];
    for (i, c) in m.iter().enumerate() {
        spread[i * k] = c.clone();
    }
    let z = int(ctx, 0)?;
    let zero = as_real_root(ctx, &q(z))?;
    let positive = |ctx: &mut Ctx, list: Vec<(RealRoot, u64)>| -> Res<Vec<RealRoot>> {
        let mut out = Vec::new();
        for (r, _) in list {
            if compare_real(ctx, &r, &zero)? == Ordering::Greater {
                out.push(r);
            }
        }
        Ok(out)
    };
    let of_m_list = real_roots_z(ctx, &root.poly)?;
    let of_m = positive(ctx, of_m_list)?;
    let sp = poly::make::<ZZ>(ctx, spread)?;
    let of_spread_list = real_roots_z(ctx, &sp)?;
    let of_spread = positive(ctx, of_spread_list)?;
    let mut rank = None;
    for (i, r) in of_m.iter().enumerate() {
        if compare_real(ctx, r, &root)? == Ordering::Equal {
            rank = Some(i);
            break;
        }
    }
    let rank = match rank {
        Some(r) if of_spread.len() == of_m.len() => r,
        _ => {
            return Err(EqError {
                code: Code::VerificationFailed,
                reason: "positive root correspondence",
            });
        }
    };
    Ok(normalize_value(RootOf::Real(of_spread[rank].clone())))
}

/// The imaginary unit i, as an algebraic number.
pub fn imaginary_unit(ctx: &mut Ctx) -> Res<ExactValue> {
    let p = poly::make::<ZZ>(ctx, vec![BigInt::ONE, BigInt::ZERO, BigInt::ONE])?;
    let roots = roots_of_irreducible(ctx, &p)?;
    for r in roots {
        if let RootOf::Complex(c) = &r
            && c.im.num.is_positive()
        {
            return Ok(ExactValue::Algebraic(r));
        }
    }
    Err(EqError {
        code: Code::VerificationFailed,
        reason: "imaginary unit",
    })
}

/// b^(p/k) for k ≥ 2 (reduced), following the pow semantics of the expression graph.
fn rational_power(ctx: &mut Ctx, b: &ExactValue, p: &BigInt, k: &BigInt, domain: EvaluationDomain) -> E<ExactValue> {
    let s = real_sign(ctx, b)?;
    if s == Some(0) {
        return if p.is_positive() {
            Ok(b.clone())
        } else {
            undefined_value("nonpositive power of zero")
        };
    }
    let kn = safe_count(ctx, k)?;
    if s == Some(1) {
        let r = positive_root(ctx, b, kn)?;
        return integer_power(ctx, &r, p);
    }
    if s == Some(-1) && domain == EvaluationDomain::Real {
        if k.is_even() {
            return undefined_value("even root of a negative number");
        }
        let nb = negate_value(ctx, b)?;
        let r = positive_root(ctx, &nb, kn)?;
        let nr = negate_value(ctx, &r)?;
        return integer_power(ctx, &nr, p);
    }
    if s == Some(-1) && *k == BigInt::from(2) {
        // The principal square root of b < 0 is i·√|b|.
        let i = imaginary_unit(ctx)?;
        let nb = negate_value(ctx, b)?;
        let r = positive_root(ctx, &nb, 2)?;
        let ir = multiply_values(ctx, &i, &r)?;
        return integer_power(ctx, &ir, p);
    }
    not_exact(
        NotExactReason::IncompleteImplementation,
        "principal root of a negative or non-real number",
    )
}

fn negate_value(ctx: &mut Ctx, a: &ExactValue) -> Res<ExactValue> {
    Ok(match a {
        ExactValue::Rational(r) => q(r_negate(ctx, r)?),
        ExactValue::Algebraic(r) => normalize_value(algebraic::negate(ctx, r)?),
    })
}

fn absolute_value(ctx: &mut Ctx, a: &ExactValue) -> Res<ExactValue> {
    if let ExactValue::Rational(r) = a {
        return Ok(q(r_abs(ctx, r)?));
    }
    if let Some(s) = real_sign(ctx, a)? {
        return if s < 0 { negate_value(ctx, a) } else { Ok(a.clone()) };
    }
    // |z| = √(z·z̄); the conjugate disk isolates the conjugate root of the same real polynomial.
    let ExactValue::Algebraic(RootOf::Complex(z)) = a else {
        unreachable!("a non-real value")
    };
    let conj = ComplexRoot {
        im: r_negate(ctx, &z.im)?,
        ..z.clone()
    };
    let product = normalize_value(algebraic::multiply(
        ctx,
        &RootOf::Complex(z.clone()),
        &RootOf::Complex(conj),
    )?);
    positive_root(ctx, &product, 2)
}

/// Whether a negative real algebraic value lies below −1/e (never equal, by Lindemann–Weierstrass).
fn below_minus_inverse_e(ctx: &mut Ctx, v: &ExactValue) -> Res<bool> {
    let mut bits = 32;
    loop {
        ctx.tick(1)?;
        let t = minus_inverse_e(ctx, bits)?;
        let (lo, hi) = match v {
            ExactValue::Rational(r) => (r.clone(), r.clone()),
            ExactValue::Algebraic(RootOf::Real(r)) => {
                let width = rational(ctx, BigInt::ONE, BigInt::ONE.shl(bits))?;
                let a = refine_real(ctx, r, &width)?;
                let b = refine_real(ctx, r, &width)?;
                (a.lo, b.hi)
            }
            ExactValue::Algebraic(RootOf::Complex(_)) => unreachable!("a real value"),
        };
        if compare_rational(ctx, &hi, &t.lo)? == Ordering::Less {
            return Ok(true);
        }
        if compare_rational(ctx, &t.hi, &lo)? == Ordering::Less {
            return Ok(false);
        }
        bits *= 2;
    }
}

fn apply_function(ctx: &mut Ctx, f: Func, v: &ExactValue, domain: EvaluationDomain) -> E<ExactValue> {
    let one = int(ctx, 1)?;
    let minus_one = int(ctx, -1)?;
    let name = f.name();
    match f {
        Func::Abs => Ok(absolute_value(ctx, v)?),
        Func::Exp => {
            if is_zero(v) {
                Ok(q(one))
            } else {
                not_exact(NotExactReason::Transcendental, "exp of a nonzero algebraic number")
            }
        }
        Func::Sin | Func::Tan => {
            if is_zero(v) {
                Ok(q(int(ctx, 0)?))
            } else {
                not_exact(
                    NotExactReason::Transcendental,
                    format!("{name} of a nonzero algebraic number"),
                )
            }
        }
        Func::Cos => {
            if is_zero(v) {
                Ok(q(one))
            } else {
                not_exact(NotExactReason::Transcendental, "cos of a nonzero algebraic number")
            }
        }
        Func::Log => {
            if is_zero(v) {
                return undefined_value("log of zero");
            }
            if domain == EvaluationDomain::Real && real_sign(ctx, v)? != Some(1) {
                return undefined_value("log of a non-positive or non-real number");
            }
            if is_one(v) {
                Ok(q(int(ctx, 0)?))
            } else {
                not_exact(
                    NotExactReason::Transcendental,
                    "log of an algebraic number other than 1",
                )
            }
        }
        Func::Asin | Func::Acos => {
            if domain == EvaluationDomain::Real {
                let lo = compare_to_rational(ctx, v, &minus_one)?;
                let hi = compare_to_rational(ctx, v, &one)?;
                match (lo, hi) {
                    (Some(lo), Some(hi)) if lo >= 0 && hi <= 0 => {}
                    _ => return undefined_value(format!("{name} outside [−1, 1]")),
                }
            }
            if f == Func::Asin && is_zero(v) {
                return Ok(q(int(ctx, 0)?));
            }
            if f == Func::Acos && is_one(v) {
                return Ok(q(int(ctx, 0)?));
            }
            not_exact(NotExactReason::Transcendental, format!("{name} of an algebraic number"))
        }
        Func::Atan => {
            if domain == EvaluationDomain::Real && real_sign(ctx, v)?.is_none() {
                return undefined_value("atan of a non-real number");
            }
            if let ExactValue::Algebraic(RootOf::Complex(c)) = v
                && c.poly == [BigInt::ONE, BigInt::ZERO, BigInt::ONE]
            {
                return undefined_value("atan pole at ±i");
            }
            if is_zero(v) {
                Ok(q(int(ctx, 0)?))
            } else {
                not_exact(NotExactReason::Transcendental, "atan of a nonzero algebraic number")
            }
        }
        Func::Lambertw | Func::Lambertwm1 => {
            // W(0) = 0 on the principal branch; W₋₁ is defined on [−1/e, 0) over ℝ. A nonzero algebraic argument
            // gives a transcendental value (Lindemann–Weierstrass).
            if is_zero(v) {
                return if f == Func::Lambertw {
                    Ok(q(int(ctx, 0)?))
                } else {
                    undefined_value("W₋₁(0)")
                };
            }
            if domain == EvaluationDomain::Real {
                let Some(s) = real_sign(ctx, v)? else {
                    return undefined_value("Lambert W of a non-real number");
                };
                if f == Func::Lambertwm1 && s > 0 {
                    return undefined_value("W₋₁ of a positive number");
                }
                if s < 0 && below_minus_inverse_e(ctx, v)? {
                    return undefined_value("Lambert W below −1/e");
                }
            }
            not_exact(
                NotExactReason::Transcendental,
                format!("{name} of a nonzero algebraic number"),
            )
        }
    }
}

fn power(ctx: &mut Ctx, b: &ExactValue, e: &ExactValue, domain: EvaluationDomain) -> E<ExactValue> {
    if let ExactValue::Rational(r) = e {
        return if r.den.is_one() {
            integer_power(ctx, b, &r.num)
        } else {
            rational_power(ctx, b, &r.num, &r.den, domain)
        };
    }
    if is_one(b) {
        return Ok(b.clone());
    }
    if is_zero(b) {
        return match real_sign(ctx, e)? {
            Some(1) => Ok(b.clone()),
            Some(-1) => undefined_value("negative power of zero"),
            _ => not_exact(NotExactReason::IncompleteImplementation, "zero to a non-real power"),
        };
    }
    not_exact(
        NotExactReason::Transcendental,
        "algebraic number to an irrational algebraic power (Gelfond–Schneider)",
    )
}

// ---- angles: e^{iθ} exactly, for θ = Σ nⱼ·arcⱼ(cⱼ) + q·π with real algebraic cⱼ ----

/// The complex conjugate (the conjugate root of the same polynomial).
pub fn conjugate(ctx: &mut Ctx, v: &ExactValue) -> Res<ExactValue> {
    Ok(match v {
        ExactValue::Algebraic(RootOf::Complex(c)) => normalize_value(RootOf::Complex(ComplexRoot {
            im: r_negate(ctx, &c.im)?,
            ..c.clone()
        })),
        other => other.clone(),
    })
}

/// Re v of an algebraic number (exact).
pub fn real_part(ctx: &mut Ctx, v: &ExactValue) -> Res<ExactValue> {
    let ExactValue::Algebraic(RootOf::Complex(c)) = v else {
        return Ok(v.clone());
    };
    // On the unit circle (unit points of angles): cos θ from the self-reciprocal minimal polynomial, degree d/2.
    if let Some((re, _)) = unit_circle_parts(ctx, c)? {
        return Ok(normalize_value(re));
    }
    let cv = conjugate(ctx, v)?;
    let sum = add_values(ctx, v, &cv)?;
    let half = rational(ctx, BigInt::ONE, BigInt::from(2))?;
    multiply_values(ctx, &sum, &q(half))
}

/// Im v of an algebraic number (exact).
pub fn imaginary_part(ctx: &mut Ctx, v: &ExactValue) -> Res<ExactValue> {
    let ExactValue::Algebraic(RootOf::Complex(c)) = v else {
        return Ok(q(int(ctx, 0)?));
    };
    if let Some((_, im)) = unit_circle_parts(ctx, c)? {
        return Ok(normalize_value(im));
    }
    let cv = conjugate(ctx, v)?;
    let ncv = negate_value(ctx, &cv)?;
    let difference = add_values(ctx, v, &ncv)?;
    let i = imaginary_unit(ctx)?;
    let mh = rational(ctx, BigInt::from(-1), BigInt::from(2))?;
    let factor = multiply_values(ctx, &i, &q(mh))?;
    multiply_values(ctx, &difference, &factor)
}

/// Whether the certified disk of r can meet the box [re] × [im].
pub fn disk_meets_box(ctx: &mut Ctx, r: &ComplexRoot, re: &Bounds, im: &Bounds) -> Res<bool> {
    let gap = |ctx: &mut Ctx, c: &Rational, b: &Bounds| -> Res<Rational> {
        if r_compare(ctx, c, &b.lo)? == Ordering::Less {
            let nc = r_negate(ctx, c)?;
            r_add(ctx, &b.lo, &nc)
        } else if r_compare(ctx, &b.hi, c)? == Ordering::Less {
            let nh = r_negate(ctx, &b.hi)?;
            r_add(ctx, c, &nh)
        } else {
            int(ctx, 0)
        }
    };
    let dx = gap(ctx, &r.re, re)?;
    let dy = gap(ctx, &r.im, im)?;
    let dx2 = r_multiply(ctx, &dx, &dx)?;
    let dy2 = r_multiply(ctx, &dy, &dy)?;
    let d = r_add(ctx, &dx2, &dy2)?;
    let rr = r_multiply(ctx, &r.radius, &r.radius)?;
    Ok(r_compare(ctx, &d, &rr)? != Ordering::Greater)
}

/// e^{2πi·t} for a rational t: a root of Φ_b (t = a/b reduced), chosen by the enclosure of (cos 2πt, sin 2πt).
pub fn root_of_unity(ctx: &mut Ctx, t: &Rational) -> Res<ExactValue> {
    let b = &t.den;
    let a = ((&t.num % b) + b) % b;
    if a.is_zero() {
        return Ok(q(int(ctx, 1)?));
    }
    if &(&BigInt::from(2) * &a) == b {
        return Ok(q(int(ctx, -1)?));
    }
    if *b == BigInt::from(4) {
        let i = imaginary_unit(ctx)?;
        return if a.is_one() { Ok(i) } else { negate_value(ctx, &i) };
    }
    let turn = rational(ctx, &BigInt::from(2) * &a, b.clone())?;
    let phi = cyclotomic(ctx, b)?;
    let mut candidates: Vec<ComplexRoot> = roots_of_irreducible(ctx, &phi)?
        .into_iter()
        .filter_map(|r| match r {
            RootOf::Complex(c) => Some(c),
            RootOf::Real(_) => None,
        })
        .collect();
    let mut bits = 32;
    loop {
        ctx.tick(1)?;
        let re = pi_multiple_bounds(ctx, false, &turn, bits)?;
        let im = pi_multiple_bounds(ctx, true, &turn, bits)?;
        let mut hits = Vec::new();
        for r in &candidates {
            if disk_meets_box(ctx, r, &re, &im)? {
                hits.push(r.clone());
            }
        }
        if hits.len() == 1 {
            return Ok(normalize_value(RootOf::Complex(hits.remove(0))));
        }
        let width = rational(ctx, BigInt::ONE, BigInt::ONE.shl(bits))?;
        candidates = Vec::new();
        for r in &hits {
            candidates.push(refine_complex(ctx, r, &width)?);
        }
        bits *= 2;
    }
}

fn arc_of(f: Func) -> Option<Arc> {
    match f {
        Func::Asin => Some(Arc::Asin),
        Func::Acos => Some(Arc::Acos),
        Func::Atan => Some(Arc::Atan),
        _ => None,
    }
}

/// e^{i·arc(u)} for real algebraic u in the arc's domain; None outside it.
fn arc_unit(ctx: &mut Ctx, arc: Arc, u: &ExactValue) -> Res<Option<ExactValue>> {
    if let ExactValue::Algebraic(RootOf::Complex(_)) = u {
        return Ok(None);
    }
    if arc != Arc::Atan {
        let one = int(ctx, 1)?;
        let minus_one = int(ctx, -1)?;
        if compare_to_rational(ctx, u, &one)? == Some(1) || compare_to_rational(ctx, u, &minus_one)? == Some(-1) {
            return Ok(None);
        }
    }
    let argument = match u {
        ExactValue::Rational(r) => ArcArgument::Rational(r.clone()),
        ExactValue::Algebraic(RootOf::Real(r)) => ArcArgument::Real(r.clone()),
        ExactValue::Algebraic(RootOf::Complex(_)) => unreachable!("handled above"),
    };
    Ok(Some(normalize_value(arc_unit_root(ctx, arc, &argument)?)))
}

/// An exact value of an expression, when known (a closure over values, or exact evaluation itself).
pub type Exact<'a> = dyn FnMut(&mut ExpressionStore, ExprId) -> Res<Option<ExactValue>> + 'a;

/// W = e^{iθ} exactly when θ is a sum of integer multiples of asin/acos/atan of real algebraic numbers and a
/// rational multiple of π; None otherwise.
pub(crate) fn unit_value(store: &mut ExpressionStore, theta: ExprId, exact: &mut Exact) -> E<Option<ExactValue>> {
    // Angle structure only: sums, integer multiples, π, arcs (arc arguments are not angles).
    let mut order = Vec::new();
    let mut stack = vec![theta];
    let mut seen = BTreeSet::new();
    while let Some(n) = stack.pop() {
        if !seen.insert(n) {
            continue;
        }
        order.push(n);
        match store.node(n) {
            Node::Add(args) => stack.extend(args.iter().copied()),
            Node::Mul(args) if args.len() == 2 => stack.push(args[1]),
            _ => {}
        }
    }
    let mut w: BTreeMap<ExprId, Option<ExactValue>> = BTreeMap::new();
    for &n in order.iter().rev() {
        store.ctx.tick(1)?;
        let node = store.node(n).clone();
        let v = match &node {
            Node::Constant(Constant::Pi) => Some(q(int(&mut store.ctx, -1)?)),
            Node::Add(args) => {
                let parts: Vec<Option<ExactValue>> = args.iter().map(|a| w.get(a).cloned().flatten()).collect();
                if parts.iter().all(|p| p.is_some()) {
                    let mut acc = parts[0].clone().expect("present");
                    for p in &parts[1..] {
                        acc = multiply_values(&mut store.ctx, &acc, p.as_ref().expect("present"))?;
                    }
                    Some(acc)
                } else {
                    None
                }
            }
            Node::Mul(args) if args.len() == 2 => {
                let c = store.number_value(args[0]).cloned();
                let rest_is_pi = matches!(store.node(args[1]), Node::Constant(Constant::Pi));
                match c {
                    Some(c) if rest_is_pi => {
                        let t = rational(&mut store.ctx, c.num.clone(), &BigInt::from(2) * &c.den)?;
                        Some(root_of_unity(&mut store.ctx, &t)?)
                    }
                    Some(c) if c.den.is_one() => match w.get(&args[1]).cloned().flatten() {
                        Some(base) => Some(integer_power(&mut store.ctx, &base, &c.num)?),
                        None => None,
                    },
                    _ => None,
                }
            }
            Node::Apply { func, arg } if arc_of(*func).is_some() => match exact(store, *arg)? {
                None => None,
                Some(u) => arc_unit(&mut store.ctx, arc_of(*func).expect("an arc"), &u)?,
            },
            _ => None,
        };
        w.insert(n, v);
    }
    Ok(w.remove(&theta).flatten())
}

/// sin, cos or tan of an angle with an exact unit point; None when the unit point is not exact.
fn trig_by_angle(store: &mut ExpressionStore, f: Func, arg: ExprId, exact: &mut Exact) -> E<Option<ExactValue>> {
    if !matches!(f, Func::Sin | Func::Cos | Func::Tan) {
        return Ok(None);
    }
    let Some(w) = unit_value(store, arg, exact)? else {
        return Ok(None);
    };
    let ctx = &mut store.ctx;
    Ok(Some(match f {
        Func::Sin => imaginary_part(ctx, &w)?,
        Func::Cos => real_part(ctx, &w)?,
        _ => {
            let c = real_part(ctx, &w)?;
            if is_zero(&c) {
                return undefined_value("tan at a pole");
            }
            let s = imaginary_part(ctx, &w)?;
            let ic = inverse_value(ctx, &c)?;
            multiply_values(ctx, &s, &ic)?
        }
    }))
}

// ---- exponentials of complex linear forms ----

/// A Gaussian rational re + i·im.
#[derive(Clone, Debug)]
struct Gauss {
    re: Rational,
    im: Rational,
}

fn times(ctx: &mut Ctx, a: &Gauss, b: &Gauss) -> Res<Gauss> {
    let rr = r_multiply(ctx, &a.re, &b.re)?;
    let ii = r_multiply(ctx, &a.im, &b.im)?;
    let nii = r_negate(ctx, &ii)?;
    let ri = r_multiply(ctx, &a.re, &b.im)?;
    let ir = r_multiply(ctx, &a.im, &b.re)?;
    Ok(Gauss {
        re: r_add(ctx, &rr, &nii)?,
        im: r_add(ctx, &ri, &ir)?,
    })
}

fn plus(ctx: &mut Ctx, a: &Gauss, b: &Gauss) -> Res<Gauss> {
    Ok(Gauss {
        re: r_add(ctx, &a.re, &b.re)?,
        im: r_add(ctx, &a.im, &b.im)?,
    })
}

/// e^{s·θ} exactly, when s·θ (products distributed over sums) is Σ cⱼ·atomⱼ with Gaussian-rational cⱼ and atoms π,
/// log v (v exact and nonzero) and arcs of real algebraic numbers; None otherwise. `scale_i` multiplies by i.
pub(crate) fn exp_value(
    store: &mut ExpressionStore,
    theta: ExprId,
    exact: &mut Exact,
    scale_i: bool,
) -> E<Option<ExactValue>> {
    let z = int(&mut store.ctx, 0)?;
    let one = int(&mut store.ctx, 1)?;
    let mut constant = Gauss {
        re: z.clone(),
        im: z.clone(),
    };
    let mut pi = Gauss {
        re: z.clone(),
        im: z.clone(),
    };
    let mut logs: crate::core::insertion::InsertionMap<String, (ExactValue, Gauss)> =
        crate::core::insertion::InsertionMap::new();
    let mut arcs: Vec<(Arc, ExactValue, Gauss)> = Vec::new();
    let start = if scale_i {
        Gauss {
            re: z.clone(),
            im: one.clone(),
        }
    } else {
        Gauss {
            re: one.clone(),
            im: z.clone(),
        }
    };
    let mut work: Vec<(ExprId, Gauss)> = vec![(theta, start)];
    while let Some((id, c)) = work.pop() {
        store.ctx.tick(1)?;
        let node = store.node(id).clone();
        match &node {
            Node::Number(v) => {
                let t = times(
                    &mut store.ctx,
                    &c,
                    &Gauss {
                        re: v.clone(),
                        im: z.clone(),
                    },
                )?;
                constant = plus(&mut store.ctx, &constant, &t)?;
                continue;
            }
            Node::Constant(Constant::Pi) => {
                pi = plus(&mut store.ctx, &pi, &c)?;
                continue;
            }
            Node::Constant(Constant::I) => {
                let t = times(
                    &mut store.ctx,
                    &c,
                    &Gauss {
                        re: z.clone(),
                        im: one.clone(),
                    },
                )?;
                constant = plus(&mut store.ctx, &constant, &t)?;
                continue;
            }
            Node::Add(args) => {
                for a in args {
                    work.push((*a, c.clone()));
                }
                continue;
            }
            Node::Mul(args) => {
                let mut factor = Gauss {
                    re: one.clone(),
                    im: z.clone(),
                };
                let mut rest = Vec::new();
                for a in args {
                    if let Some(v) = store.number_value(*a).cloned() {
                        factor = times(&mut store.ctx, &factor, &Gauss { re: v, im: z.clone() })?;
                    } else if matches!(store.node(*a), Node::Constant(Constant::I)) {
                        factor = times(
                            &mut store.ctx,
                            &factor,
                            &Gauss {
                                re: z.clone(),
                                im: one.clone(),
                            },
                        )?;
                    } else {
                        rest.push(*a);
                    }
                }
                if rest.len() > 1 {
                    return Ok(None);
                }
                let scaled = times(&mut store.ctx, &c, &factor)?;
                if rest.is_empty() {
                    constant = plus(&mut store.ctx, &constant, &scaled)?;
                } else {
                    work.push((rest[0], scaled));
                }
                continue;
            }
            _ => {}
        }
        let Node::Apply { func, arg } = node else {
            return Ok(None);
        };
        let Some(u) = exact(store, arg)? else { return Ok(None) };
        if func == Func::Log {
            if is_zero(&u) {
                return Ok(None);
            }
            let key = match &u {
                ExactValue::Rational(r) => format!("q:{}/{}", r.num, r.den),
                ExactValue::Algebraic(root) => format!("a:{}", store.roots.canonical(&mut store.ctx, root)?.key),
            };
            let combined = match logs.get(&key) {
                Some((_, prior)) => {
                    let prior = prior.clone();
                    plus(&mut store.ctx, &prior, &c)?
                }
                None => c,
            };
            logs.insert(key, (u, combined));
            continue;
        }
        if let Some(arc) = arc_of(func)
            && real_sign(&mut store.ctx, &u)?.is_some()
        {
            arcs.push((arc, u, c));
            continue;
        }
        return Ok(None);
    }
    if !constant.re.num.is_zero() || !constant.im.num.is_zero() || !pi.re.num.is_zero() {
        return Ok(None);
    }
    let ctx = &mut store.ctx;
    let t = rational(ctx, pi.im.num.clone(), &BigInt::from(2) * &pi.im.den)?;
    let mut value = root_of_unity(ctx, &t)?;
    for (_, (v, c)) in logs.iter() {
        if !c.im.num.is_zero() {
            return Ok(None);
        }
        if c.re.den.is_one() {
            let p = integer_power(ctx, v, &c.re.num)?;
            value = multiply_values(ctx, &value, &p)?;
            continue;
        }
        if real_sign(ctx, v)? != Some(1) {
            return Ok(None);
        }
        let k = safe_count(ctx, &c.re.den)?;
        let r = positive_root(ctx, v, k)?;
        let p = integer_power(ctx, &r, &c.re.num)?;
        value = multiply_values(ctx, &value, &p)?;
    }
    for (arc, u, c) in &arcs {
        if !c.re.num.is_zero() || !c.im.den.is_one() {
            return Ok(None);
        }
        let Some(w) = arc_unit(ctx, *arc, u)? else {
            return Ok(None);
        };
        let p = integer_power(ctx, &w, &c.im.num)?;
        value = multiply_values(ctx, &value, &p)?;
    }
    Ok(Some(value))
}

/// exp, sin, cos or tan of a complex linear form with an exact exponential; None otherwise.
fn by_exponential(store: &mut ExpressionStore, f: Func, arg: ExprId, exact: &mut Exact) -> E<Option<ExactValue>> {
    if f == Func::Exp {
        return exp_value(store, arg, exact, false);
    }
    if !matches!(f, Func::Sin | Func::Cos | Func::Tan) {
        return Ok(None);
    }
    let Some(w) = exp_value(store, arg, exact, true)? else {
        return Ok(None);
    };
    let ctx = &mut store.ctx;
    let inv = inverse_value(ctx, &w)?;
    let i = imaginary_unit(ctx)?;
    let ninv = negate_value(ctx, &inv)?;
    let diff = add_values(ctx, &w, &ninv)?;
    let two = int(ctx, 2)?;
    let two_i = multiply_values(ctx, &q(two), &i)?;
    let inv_two_i = inverse_value(ctx, &two_i)?;
    let sin = multiply_values(ctx, &diff, &inv_two_i)?;
    let sum = add_values(ctx, &w, &inv)?;
    let half = rational(ctx, BigInt::ONE, BigInt::from(2))?;
    let cos = multiply_values(ctx, &sum, &q(half))?;
    Ok(Some(match f {
        Func::Sin => sin,
        Func::Cos => cos,
        _ => {
            if is_zero(&cos) {
                return undefined_value("tan at a pole");
            }
            let ic = inverse_value(ctx, &cos)?;
            multiply_values(ctx, &sin, &ic)?
        }
    }))
}

/// Evaluates an expression exactly.
pub fn evaluate_exact(store: &mut ExpressionStore, id: ExprId, domain: EvaluationDomain) -> Res<Evaluation> {
    let mut values: BTreeMap<ExprId, ExactValue> = BTreeMap::new();
    // Undefined anywhere makes the whole undefined, so independent subtrees are still evaluated after another reason
    // appears; nodes above it are skipped.
    let mut deferred: Option<Evaluation> = None;
    let mut unknown: BTreeSet<ExprId> = BTreeSet::new();
    for n in store.postorder(&[id])? {
        let node = store.node(n).clone();
        let result: E<Option<ExactValue>> = (|| {
            if children_of(&node).iter().any(|c| unknown.contains(c)) {
                // sin/cos/tan of π-multiples and arcs of algebraic numbers are algebraic although their argument is
                // not; a product with an exact zero factor is 0.
                let zero_factor =
                    matches!(&node, Node::Mul(args) if args.iter().any(|c| values.get(c).is_some_and(is_zero)));
                if zero_factor {
                    return Ok(Some(q(int(&mut store.ctx, 0)?)));
                }
                if let Node::Apply { func, arg } = &node {
                    let mut lookup = |_: &mut ExpressionStore, c: ExprId| Ok(values.get(&c).cloned());
                    if let Some(v) = trig_by_angle(store, *func, *arg, &mut lookup)? {
                        return Ok(Some(v));
                    }
                    return by_exponential(store, *func, *arg, &mut lookup);
                }
                return Ok(None);
            }
            let get = |c: &ExprId| values[c].clone();
            let ctx = &mut store.ctx;
            Ok(Some(match &node {
                Node::Number(v) => q(v.clone()),
                Node::Symbol(name) => return not_exact(NotExactReason::FreeSymbol, name.clone()),
                Node::Constant(Constant::Pi) => return not_exact(NotExactReason::Transcendental, "π"),
                Node::Constant(Constant::I) => {
                    if domain == EvaluationDomain::Real {
                        return undefined_value("i is not real");
                    }
                    imaginary_unit(ctx)?
                }
                Node::Algebraic { root, .. } => {
                    if domain == EvaluationDomain::Real && matches!(root, RootOf::Complex(_)) {
                        return undefined_value("non-real algebraic number");
                    }
                    normalize_value(root.clone())
                }
                Node::Isolated { .. } => return not_exact(NotExactReason::Transcendental, "an isolated real zero"),
                Node::IsolatedPoint { .. } => {
                    return not_exact(NotExactReason::Transcendental, "a coordinate of an isolated point");
                }
                Node::Add(args) => {
                    let mut acc = get(&args[0]);
                    for a in &args[1..] {
                        acc = add_values(ctx, &acc, &get(a))?;
                    }
                    acc
                }
                Node::Mul(args) => {
                    let mut acc = get(&args[0]);
                    for a in &args[1..] {
                        acc = multiply_values(ctx, &acc, &get(a))?;
                    }
                    acc
                }
                Node::Pow { base, exponent } => power(ctx, &get(base), &get(exponent), domain)?,
                Node::Apply { func, arg } => apply_function(ctx, *func, &get(arg), domain)?,
            }))
        })();
        match result {
            Ok(Some(v)) => {
                values.insert(n, v);
            }
            Ok(None) => {
                unknown.insert(n);
            }
            Err(Stop::Algebra(e)) => return Err(e),
            Err(Stop::Eval(e)) if matches!(*e, Evaluation::Undefined(_)) => return Ok(*e),
            Err(Stop::Eval(e)) => {
                if deferred.is_none() {
                    deferred = Some(*e);
                }
                unknown.insert(n);
            }
        }
    }
    if unknown.contains(&id) {
        return Ok(deferred.expect("a reason was recorded"));
    }
    Ok(Evaluation::Exact(values.remove(&id).expect("a value")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_radicals_and_refuses_transcendentals() {
        let mut s = ExpressionStore::new(Ctx::unbounded());
        let two = s.integer(2).unwrap();
        let r = s.sqrt(two).unwrap();
        let sq = s.mul(&[r, r]).unwrap();
        // √2·√2 is kept as a power by the builders; exact evaluation gives 2.
        match evaluate_exact(&mut s, sq, EvaluationDomain::Real).unwrap() {
            Evaluation::Exact(ExactValue::Rational(v)) => assert_eq!(v.num, BigInt::from(2)),
            other => panic!("{other:?}"),
        }
        let pi = s.pi().unwrap();
        assert!(matches!(
            evaluate_exact(&mut s, pi, EvaluationDomain::Real).unwrap(),
            Evaluation::NotExact(NotExactReason::Transcendental, _)
        ));
        let m1 = s.integer(-1).unwrap();
        let sm = s.sqrt(m1).unwrap();
        assert!(matches!(
            evaluate_exact(&mut s, sm, EvaluationDomain::Real).unwrap(),
            Evaluation::Undefined(_)
        ));
        assert!(matches!(
            evaluate_exact(&mut s, sm, EvaluationDomain::Complex).unwrap(),
            Evaluation::Exact(ExactValue::Algebraic(RootOf::Complex(_)))
        ));
        // cos(π/3) = 1/2 through the angle's unit point.
        let third = s.fraction(1, 3).unwrap();
        let angle = s.mul(&[third, pi]).unwrap();
        let c = s.cos(angle).unwrap();
        match evaluate_exact(&mut s, c, EvaluationDomain::Real).unwrap() {
            Evaluation::Exact(ExactValue::Rational(v)) => assert_eq!((v.num, v.den), (BigInt::ONE, BigInt::from(2))),
            other => panic!("{other:?}"),
        }
    }
}
