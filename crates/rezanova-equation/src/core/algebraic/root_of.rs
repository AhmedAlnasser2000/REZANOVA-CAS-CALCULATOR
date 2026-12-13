// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Real and complex algebraic numbers (port of `algebraic/root-of.ts`): a minimal polynomial (irreducible,
//! primitive, positive leading coefficient) with an isolating interval or a certified disk; real and complex roots
//! through the complete factorization; bisection and refinement; exact comparison, signs and decimals.
//!
//! **Identity.** TypeScript keeps the narrowest refinement reached for each real-root object, per context. A
//! [`RealRoot`] carries an identity for that cache: an operation that makes a new object in TypeScript gives a new
//! identity here, and a copy keeps it, so the cache answers exactly as TypeScript's does.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::QQ;
use crate::core::algebra::factor::factor_q;
use crate::core::algebra::integer::{imul, ipow};
use crate::core::algebra::polynomial::{self as poly};
use crate::core::algebra::polynomial_division::{divides, rational_to_primitive};
use crate::core::algebra::rational::{Rational, r_add, r_compare, r_divide, r_multiply, r_subtract, rational};
use crate::core::algebraic::complex::Fixed;
use crate::core::algebraic::complex_roots::{
    CertifiedDisk, certainly_non_real, certify_approximation, isolate_complex_roots, newton_step,
};
use crate::core::algebraic::real_roots::{compare_rational, evaluate_at, isolate_real_roots, roots_in_interval_bound};
use crate::core::algebraic::refine::{self, value_scaled};
use crate::core::execution::{Code, Ctx, Refined, Refinement, Res, demand, measured};

/// A real algebraic number: its minimal polynomial and an isolating interval; a rational number has a linear
/// polynomial and `lo = hi`.
#[derive(Clone, Debug)]
pub struct RealRoot {
    /// Identity for the refinement cache.
    pub id: u64,
    /// Minimal polynomial, ascending.
    pub poly: Vec<BigInt>,
    /// Interval start.
    pub lo: Rational,
    /// Interval end.
    pub hi: Rational,
}

impl RealRoot {
    /// Whether the number is rational.
    pub fn is_rational(&self) -> bool {
        self.poly.len() == 2
    }
}

/// A non-real algebraic number: its minimal polynomial and a certified disk `|z − (re + im·i)| ≤ radius` holding
/// exactly this root (radius 0: the centre is the root).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComplexRoot {
    /// Minimal polynomial, ascending.
    pub poly: Vec<BigInt>,
    /// The centre's real part.
    pub re: Rational,
    /// The centre's imaginary part.
    pub im: Rational,
    /// The radius.
    pub radius: Rational,
}

/// A real or non-real algebraic number.
#[derive(Clone, Debug)]
pub enum RootOf {
    /// Real.
    Real(RealRoot),
    /// Non-real.
    Complex(ComplexRoot),
}

impl RootOf {
    /// The minimal polynomial.
    pub fn poly(&self) -> &[BigInt] {
        match self {
            RootOf::Real(r) => &r.poly,
            RootOf::Complex(c) => &c.poly,
        }
    }
}

/// A polynomial over ℤ as one over ℚ.
pub fn to_rational_polynomial(ctx: &mut Ctx, p: &[BigInt]) -> Res<Vec<Rational>> {
    let mut out = Vec::with_capacity(p.len());
    for c in p {
        out.push(rational(ctx, c.clone(), BigInt::ONE)?);
    }
    poly::make::<QQ>(ctx, out)
}

fn make_real(ctx: &mut Ctx, poly: Vec<BigInt>, lo: Rational, hi: Rational) -> Res<RealRoot> {
    let p = poly::make::<crate::core::algebra::domain::ZZ>(ctx, poly)?;
    let id = ctx.root_id();
    if p.len() == 2 {
        let v = rational(ctx, -&p[0], p[1].clone())?;
        return Ok(RealRoot {
            id,
            poly: p,
            lo: v.clone(),
            hi: v,
        });
    }
    Ok(RealRoot { id, poly: p, lo, hi })
}

fn insertion_sort_real(ctx: &mut Ctx, out: &mut [(RealRoot, u64)]) -> Res<()> {
    // Stable, as JavaScript's sort, with the exact (fallible) comparison.
    for i in 1..out.len() {
        let mut j = i;
        while j > 0 && compare_real(ctx, &out[j - 1].0, &out[j].0)? == Ordering::Greater {
            out.swap(j - 1, j);
            j -= 1;
        }
    }
    Ok(())
}

/// All distinct real roots of a nonzero polynomial over ℚ, ascending, with multiplicities.
pub fn real_roots(ctx: &mut Ctx, q: &[Rational]) -> Res<Vec<(RealRoot, u64)>> {
    let q = poly::make::<QQ>(ctx, q.to_vec())?;
    demand(!q.is_empty(), Code::InvalidInput, "real roots of the zero polynomial")?;
    let mut out = Vec::new();
    if poly::degree(&q) == 0 {
        return Ok(out);
    }
    for (factor, multiplicity) in measured!("roots_factor", ctx, factor_q(ctx, &q))?.factors {
        for (lo, hi) in measured!("roots_isolate", ctx, isolate_real_roots(ctx, &factor))? {
            out.push((make_real(ctx, factor.clone(), lo, hi)?, multiplicity));
        }
    }
    insertion_sort_real(ctx, &mut out)?;
    Ok(out)
}

/// All distinct real roots of a nonzero polynomial over ℤ, ascending, with multiplicities.
pub fn real_roots_z(ctx: &mut Ctx, p: &[BigInt]) -> Res<Vec<(RealRoot, u64)>> {
    let q = to_rational_polynomial(ctx, p)?;
    real_roots(ctx, &q)
}

fn sign_at(ctx: &mut Ctx, f: &[BigInt], x: &Rational) -> Res<i32> {
    Ok(evaluate_at(ctx, f, x)?.num.signum())
}

/// Sign of `f(p/q)`, `q > 0`, by homogeneous integer Horner.
pub fn sign_scaled(ctx: &mut Ctx, f: &[BigInt], p: &BigInt, q: &BigInt) -> Res<i32> {
    Ok(value_scaled(ctx, f, p, q)?.signum())
}

fn sign_homogeneous(ctx: &mut Ctx, f: &[BigInt], x: &Rational) -> Res<i32> {
    sign_scaled(ctx, f, &x.num, &x.den)
}

/// Halves the isolating interval, keeping the sign change (a new number object).
pub fn bisect_real(ctx: &mut Ctx, r: &RealRoot) -> Res<RealRoot> {
    if r.is_rational() {
        return Ok(r.clone());
    }
    let n = &(&r.lo.num * &r.hi.den) + &(&r.hi.num * &r.lo.den);
    let d = (&r.lo.den * &r.hi.den).shl(1);
    let mid = rational(ctx, n, d)?;
    let s_mid = sign_homogeneous(ctx, &r.poly, &mid)?;
    let s_lo = sign_homogeneous(ctx, &r.poly, &r.lo)?;
    demand(
        s_mid != 0 && s_lo != 0,
        Code::VerificationFailed,
        "irreducible polynomial vanished at a rational point",
    )?;
    let mut out = r.clone();
    out.id = ctx.root_id();
    if s_mid == s_lo {
        out.lo = mid;
    } else {
        out.hi = mid;
    }
    Ok(out)
}

/// Refines until the interval width is at most `width` (> 0), reusing the narrowest refinement already reached for
/// the same number object in this context. The result is a new number object, cached under `r`. Bisection in the
/// recording mode (the method the recorded vectors use); W0A-6's quadratic interval refinement otherwise (`refine.rs`).
pub fn refine_real(ctx: &mut Ctx, r: &RealRoot, width: &Rational) -> Res<RealRoot> {
    demand(
        width.num.is_positive(),
        Code::InvalidInput,
        "refinement width must be positive",
    )?;
    let (start, log_n) = match ctx.refined.get(&r.id) {
        Some(c) => (
            RealRoot {
                id: c.id,
                poly: r.poly.clone(),
                lo: c.lo.clone(),
                hi: c.hi.clone(),
            },
            c.log_n,
        ),
        None => (r.clone(), refine::START_LOG_N),
    };
    if start.is_rational() {
        return Ok(start);
    }
    let w = r_subtract(ctx, &start.hi, &start.lo)?;
    if compare_rational(ctx, &w, width)? != Ordering::Greater {
        return Ok(start);
    }
    let scale = imul(ctx, &start.lo.den, &start.hi.den)?;
    let lo = imul(ctx, &start.lo.num, &start.hi.den)?;
    let hi = imul(ctx, &start.hi.num, &start.lo.den)?;
    let s = refine::Scaled { lo, hi, scale };
    let (s, log_n) = match ctx.refinement() {
        Refinement::Quadratic => refine::quadratic(ctx, &start.poly, s, width, log_n)?,
        Refinement::Bisection => (refine::bisection(ctx, &start.poly, s, width)?, log_n),
    };
    let out = RealRoot {
        id: ctx.root_id(),
        poly: r.poly.clone(),
        lo: rational(ctx, s.lo, s.scale.clone())?,
        hi: rational(ctx, s.hi, s.scale)?,
    };
    ctx.refined.insert(
        r.id,
        Refined {
            id: out.id,
            lo: out.lo.clone(),
            hi: out.hi.clone(),
            log_n,
        },
    );
    Ok(out)
}

fn floor_div(n: &BigInt, d: &BigInt) -> BigInt {
    n.div_rem_floor(d).0
}

/// `round(x·10^digits)` with halves up, as `floor((2·x·10^d + 1)/2)` on the fraction.
fn rounded(ctx: &mut Ctx, x: &Rational, scale: &BigInt) -> Res<BigInt> {
    let ns = imul(ctx, &x.num, scale)?;
    let twice = imul(ctx, &BigInt::from(2), &ns)?;
    Ok(floor_div(&(&twice + &x.den), &x.den.shl(1)))
}

fn format_decimal(v: &BigInt, digits: usize) -> String {
    let negative = v.is_negative();
    let mut abs = v.abs().to_string();
    while abs.len() < digits + 1 {
        abs.insert(0, '0');
    }
    let text = if digits == 0 {
        abs
    } else {
        format!("{}.{}", &abs[..abs.len() - digits], &abs[abs.len() - digits..])
    };
    if negative { format!("-{text}") } else { text }
}

/// The decimal string of a real algebraic number rounded to `digits` places (halves up), exact: bisects until the
/// rounding is determined.
pub fn real_decimal(ctx: &mut Ctx, r: &RealRoot, digits: usize) -> Res<String> {
    let scale = ipow(ctx, &BigInt::from(10), digits as u64)?;
    let mut cur = r.clone();
    loop {
        let a = rounded(ctx, &cur.lo, &scale)?;
        let b = rounded(ctx, &cur.hi, &scale)?;
        if a == b {
            return Ok(format_decimal(&a, digits));
        }
        cur = bisect_real(ctx, &cur)?;
    }
}

/// Exact ordering of two real algebraic numbers.
pub fn compare_real(ctx: &mut Ctx, a: &RealRoot, b: &RealRoot) -> Res<Ordering> {
    let (mut x, mut y) = (a.clone(), b.clone());
    loop {
        ctx.tick(1)?;
        if compare_rational(ctx, &x.hi, &y.lo)? == Ordering::Less {
            return Ok(Ordering::Less);
        }
        if compare_rational(ctx, &y.hi, &x.lo)? == Ordering::Less {
            return Ok(Ordering::Greater);
        }
        if x.is_rational() && y.is_rational() {
            return Ok(Ordering::Equal);
        }
        if poly::equal::<crate::core::algebra::domain::ZZ>(ctx, &x.poly, &y.poly)? {
            let lo = if compare_rational(ctx, &x.lo, &y.lo)? == Ordering::Greater {
                x.lo.clone()
            } else {
                y.lo.clone()
            };
            let hi = if compare_rational(ctx, &x.hi, &y.hi)? == Ordering::Less {
                x.hi.clone()
            } else {
                y.hi.clone()
            };
            if compare_rational(ctx, &lo, &hi)? == Ordering::Less
                && sign_at(ctx, &x.poly, &lo)? * sign_at(ctx, &x.poly, &hi)? < 0
            {
                return Ok(Ordering::Equal);
            }
        }
        x = bisect_real(ctx, &x)?;
        y = bisect_real(ctx, &y)?;
    }
}

/// The sign of `g(α)` for `g` over ℚ, exact: zero exactly when the minimal polynomial divides `g`.
pub fn sign_at_real(ctx: &mut Ctx, g: &[Rational], r: &RealRoot) -> Res<i32> {
    let gq = poly::make::<QQ>(ctx, g.to_vec())?;
    if gq.is_empty() {
        return Ok(0);
    }
    let (content, primitive) = rational_to_primitive(ctx, &gq)?;
    if divides::<crate::core::algebra::domain::ZZ>(ctx, &r.poly, &primitive)? {
        return Ok(0);
    }
    let content_sign = if content.num.is_negative() { -1 } else { 1 };
    if r.is_rational() {
        return Ok(sign_at(ctx, &primitive, &r.lo)? * content_sign);
    }
    let mut cur = r.clone();
    while roots_in_interval_bound(ctx, &primitive, &cur.lo, &cur.hi)? > 0 || sign_at(ctx, &primitive, &cur.lo)? == 0 {
        cur = bisect_real(ctx, &cur)?;
    }
    Ok(sign_at(ctx, &primitive, &cur.lo)? * content_sign)
}

fn disk_to_root(ctx: &mut Ctx, poly: &[BigInt], d: &CertifiedDisk) -> Res<ComplexRoot> {
    let den = BigInt::ONE.shl(d.scale as u64);
    let radius = match d.radius_exponent {
        None => rational(ctx, BigInt::ZERO, BigInt::ONE)?,
        Some(e) if e >= 0 => rational(ctx, BigInt::ONE.shl(e as u64), BigInt::ONE)?,
        Some(e) => rational(ctx, BigInt::ONE, BigInt::ONE.shl((-e) as u64))?,
    };
    Ok(ComplexRoot {
        poly: poly.to_vec(),
        re: rational(ctx, d.center.re.clone(), den.clone())?,
        im: rational(ctx, d.center.im.clone(), den)?,
        radius,
    })
}

fn compare_plain(a: &Rational, b: &Rational) -> Ordering {
    (&a.num * &b.den).cmp(&(&b.num * &a.den))
}

/// All distinct complex roots (the real ones as [`RootOf::Real`]) of a nonzero polynomial over ℚ, with
/// multiplicities: the real roots ascending, then the non-real roots by real part, then imaginary part.
pub fn all_roots(ctx: &mut Ctx, q: &[Rational]) -> Res<Vec<(RootOf, u64)>> {
    let q = poly::make::<QQ>(ctx, q.to_vec())?;
    demand(!q.is_empty(), Code::InvalidInput, "roots of the zero polynomial")?;
    if poly::degree(&q) == 0 {
        return Ok(Vec::new());
    }
    let mut real = Vec::new();
    let mut nonreal: Vec<(ComplexRoot, u64)> = Vec::new();
    for (factor, multiplicity) in factor_q(ctx, &q)?.factors {
        let intervals = isolate_real_roots(ctx, &factor)?;
        let count = intervals.len();
        for (lo, hi) in intervals {
            real.push((make_real(ctx, factor.clone(), lo, hi)?, multiplicity));
        }
        if poly::degree(&factor) as usize == count {
            continue;
        }
        for d in isolate_complex_roots(ctx, &factor, count)? {
            if certainly_non_real(&d) {
                nonreal.push((disk_to_root(ctx, &factor, &d)?, multiplicity));
            }
        }
    }
    insertion_sort_real(ctx, &mut real)?;
    // Stable, by real part then imaginary part.
    nonreal.sort_by(|a, b| compare_plain(&a.0.re, &b.0.re).then_with(|| compare_plain(&a.0.im, &b.0.im)));
    let mut out: Vec<(RootOf, u64)> = real.into_iter().map(|(r, m)| (RootOf::Real(r), m)).collect();
    out.extend(nonreal.into_iter().map(|(c, m)| (RootOf::Complex(c), m)));
    Ok(out)
}

/// The real roots of the normalized polynomial `p`, ascending as isolated.
fn real_part(ctx: &mut Ctx, p: &[BigInt]) -> Res<Vec<RootOf>> {
    let intervals = measured!("iso_real", ctx, isolate_real_roots(ctx, p))?;
    let mut out = Vec::new();
    for (lo, hi) in intervals {
        out.push(RootOf::Real(make_real(ctx, p.to_vec(), lo, hi)?));
    }
    Ok(out)
}

/// Appends the non-real roots of the normalized polynomial `p` to its real roots `out`.
fn complex_part(ctx: &mut Ctx, p: &[BigInt], out: &mut Vec<RootOf>) -> Res<()> {
    let count = out.len();
    if poly::degree(p) as usize > count {
        for d in measured!("iso_complex", ctx, isolate_complex_roots(ctx, p, count))? {
            if certainly_non_real(&d) {
                out.push(RootOf::Complex(disk_to_root(ctx, p, &d)?));
            }
        }
    }
    Ok(())
}

/// All roots of one irreducible primitive integer polynomial (the real ones first, ascending as isolated).
pub fn roots_of_irreducible(ctx: &mut Ctx, factor: &[BigInt]) -> Res<Vec<RootOf>> {
    let p = poly::make::<crate::core::algebra::domain::ZZ>(ctx, factor.to_vec())?;
    let mut out = real_part(ctx, &p)?;
    complex_part(ctx, &p, &mut out)?;
    Ok(out)
}

/// W2e step 5 (decision 97): the real roots of one irreducible primitive integer polynomial alone, the list
/// `roots_of_irreducible` begins with.
pub fn real_roots_of_irreducible(ctx: &mut Ctx, factor: &[BigInt]) -> Res<Vec<RootOf>> {
    let p = poly::make::<crate::core::algebra::domain::ZZ>(ctx, factor.to_vec())?;
    real_part(ctx, &p)
}

/// W2e step 5: completes the real roots of `factor`, as `real_roots_of_irreducible` gave them, with its non-real
/// roots, into the list `roots_of_irreducible` gives.
pub fn complete_roots(ctx: &mut Ctx, factor: &[BigInt], reals: Vec<RootOf>) -> Res<Vec<RootOf>> {
    let p = poly::make::<crate::core::algebra::domain::ZZ>(ctx, factor.to_vec())?;
    let mut out = reals;
    complex_part(ctx, &p, &mut out)?;
    Ok(out)
}

/// Whether disk `inner` lies inside disk `outer`: `|c′ − c| + r′ ≤ r`.
fn inside(ctx: &mut Ctx, inner: &ComplexRoot, outer: &ComplexRoot) -> Res<bool> {
    let slack = r_subtract(ctx, &outer.radius, &inner.radius)?;
    if slack.num.is_negative() {
        return Ok(false);
    }
    let dr = r_subtract(ctx, &inner.re, &outer.re)?;
    let di = r_subtract(ctx, &inner.im, &outer.im)?;
    let dr2 = r_multiply(ctx, &dr, &dr)?;
    let di2 = r_multiply(ctx, &di, &di)?;
    let dist = r_add(ctx, &dr2, &di2)?;
    let s2 = r_multiply(ctx, &slack, &slack)?;
    Ok(compare_rational(ctx, &dist, &s2)? != Ordering::Greater)
}

/// Refines a non-real root until its disk's diameter is at most `width`, keeping the same root.
pub fn refine_complex(ctx: &mut Ctx, r: &ComplexRoot, width: &Rational) -> Res<ComplexRoot> {
    demand(
        width.num.is_positive(),
        Code::InvalidInput,
        "refinement width must be positive",
    )?;
    let f = r.poly.clone();
    let mut precision: u64 = 64;
    let mut current = r.clone();
    loop {
        if current.radius.num.is_zero() {
            return Ok(current);
        }
        let diameter = r_multiply(ctx, &current.radius, &Rational::integer(BigInt::from(2)))?;
        if compare_rational(ctx, &diameter, width)? != Ordering::Greater {
            return Ok(current);
        }
        ctx.tick(1)?;
        precision *= 2;
        let to_fixed = |v: &Rational| v.num.shl(precision).div_rem_trunc(&v.den).0;
        let mut z = Fixed {
            re: to_fixed(&current.re),
            im: to_fixed(&current.im),
        };
        for _ in 0..4 {
            z = newton_step(ctx, &f, &z, precision)?;
        }
        let Some(disk) = certify_approximation(ctx, &f, &z, precision as i64)? else {
            continue;
        };
        let candidate = disk_to_root(ctx, &current.poly, &disk)?;
        if inside(ctx, &candidate, &current)? {
            current = candidate;
        }
    }
}

/// The decimal strings of the real and imaginary parts, rounded to `digits` places (exact).
pub fn complex_decimal(ctx: &mut Ctx, r: &ComplexRoot, digits: usize) -> Res<(String, String)> {
    let scale = ipow(ctx, &BigInt::from(10), digits as u64)?;
    let two_scale = imul(ctx, &BigInt::from(2), &scale)?;
    let mut width = rational(ctx, BigInt::ONE, two_scale)?;
    let mut cur = r.clone();
    loop {
        let mut settled = true;
        for c in [cur.re.clone(), cur.im.clone()] {
            let lo = r_subtract(ctx, &c, &cur.radius)?;
            let hi = r_add(ctx, &c, &cur.radius)?;
            if rounded(ctx, &lo, &scale)? != rounded(ctx, &hi, &scale)? {
                settled = false;
                break;
            }
        }
        if settled {
            let re = rounded(ctx, &cur.re, &scale)?;
            let im = rounded(ctx, &cur.im, &scale)?;
            return Ok((format_decimal(&re, digits), format_decimal(&im, digits)));
        }
        cur = refine_complex(ctx, &cur, &width)?;
        width = r_divide(ctx, &width, &Rational::integer(BigInt::from(2)))?;
    }
}

/// Exact ordering of rationals with the context's charges (re-exported for callers of this layer).
pub fn compare_rationals(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Ordering> {
    r_compare(ctx, a, b)
}
