// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Polynomials with algebraic coefficients f = Σ cᵢ xⁱ (port of `decision/algebraic-coefficients.ts`).
//!
//! Norm: each distinct non-rational coefficient value is a generator with minimal polynomial mₖ; on A = ⊗ ℚ[z]/(mₖ)
//! multiplication by f(x₀) is Σ x₀ⁱ·M(cᵢ) with Kronecker companion matrices, and N(x) = det(Σ xⁱ·M(cᵢ)) is a
//! polynomial over ℚ vanishing at every root of f. Candidate roots of N are then tested on f itself by certified disk
//! evaluation, refined until the disk excludes zero or falls below Liouville's lower bound for nonzero values (then
//! the value is zero).

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::QQ;
use crate::core::algebra::integer::{bit_length, iexact, igcd, imul};
use crate::core::algebra::linear::determinant;
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::rational::{
    Rational, r_abs, r_add, r_divide, r_dyadic, r_multiply, r_negate, r_subtract, rational,
};
use crate::core::algebraic::real_roots::compare_rational;
use crate::core::algebraic::root_of::{RootOf, refine_complex, refine_real};
use crate::core::execution::{Code, Ctx, EqError, Res, demand};
use crate::core::insertion::InsertionMap;
use crate::core::representation::evaluate::{ExactValue, add_values, as_root, multiply_values};
use crate::core::representation::expression::{ExpressionStore, js_compare};

type Matrix = Vec<Vec<Rational>>;

fn int(ctx: &mut Ctx, n: impl Into<BigInt>) -> Res<Rational> {
    rational(ctx, n.into(), BigInt::ONE)
}

fn companion(ctx: &mut Ctx, m: &[BigInt]) -> Res<Matrix> {
    let d = m.len() - 1;
    let lead = int(ctx, m[d].clone())?;
    let mut c: Matrix = Vec::with_capacity(d);
    for _ in 0..d {
        let mut row = Vec::with_capacity(d);
        for _ in 0..d {
            row.push(int(ctx, 0)?);
        }
        c.push(row);
    }
    for j in 0..d.saturating_sub(1) {
        c[j + 1][j] = int(ctx, 1)?;
    }
    for i in 0..d {
        let mi = int(ctx, m[i].clone())?;
        let q = r_divide(ctx, &mi, &lead)?;
        c[i][d - 1] = r_negate(ctx, &q)?;
    }
    Ok(c)
}

/// Newton divided differences at x = 0..D, converted to monomial coefficients and checked.
fn interpolate(ctx: &mut Ctx, values: &[Rational]) -> Res<Vec<Rational>> {
    let big_d = values.len() - 1;
    let mut dd = values.to_vec();
    for level in 1..=big_d {
        for i in (level..=big_d).rev() {
            let diff = r_subtract(ctx, &dd[i], &dd[i - 1])?;
            let l = int(ctx, level as u64)?;
            dd[i] = r_divide(ctx, &diff, &l)?;
        }
    }
    let mut p = poly::constant::<QQ>(ctx, dd[big_d].clone())?;
    for i in (0..big_d).rev() {
        let a = int(ctx, -(i as i64))?;
        let b = int(ctx, 1)?;
        let lin = poly::make::<QQ>(ctx, vec![a, b])?;
        let prod = poly::mul::<QQ>(ctx, &p, &lin)?;
        let c = poly::constant::<QQ>(ctx, dd[i].clone())?;
        p = poly::add::<QQ>(ctx, &prod, &c)?;
    }
    for (x, v) in values.iter().enumerate() {
        let xr = int(ctx, x as u64)?;
        let at = poly::evaluate::<QQ>(ctx, &p, &xr)?;
        demand(
            at.num == v.num && at.den == v.den,
            Code::VerificationFailed,
            "norm interpolation",
        )?;
    }
    Ok(p)
}

/// The norm polynomial N ∈ ℚ[x] of f (leading coefficient nonzero, degree n·dim A).
pub fn norm_polynomial(store: &mut ExpressionStore, coefficients: &[ExactValue]) -> Res<Vec<Rational>> {
    demand(
        !coefficients.is_empty(),
        Code::InvalidInput,
        "norm of the zero polynomial",
    )?;
    let mut generators: InsertionMap<String, Vec<BigInt>> = InsertionMap::new();
    let mut keys: Vec<Option<String>> = Vec::with_capacity(coefficients.len());
    for c in coefficients {
        match c {
            ExactValue::Rational(_) => keys.push(None),
            ExactValue::Algebraic(root) => {
                let canonical = store.roots.canonical(&mut store.ctx, root)?;
                generators.insert(canonical.key.clone(), canonical.poly.clone());
                keys.push(Some(canonical.key));
            }
        }
    }
    let ctx = &mut store.ctx;
    #[cfg(feature = "profile")]
    let start = ctx.usage().0;
    let mut order: Vec<String> = generators.keys().cloned().collect();
    order.sort_by(|a, b| js_compare(a, b));
    let dims: Vec<usize> = order
        .iter()
        .map(|k| generators.get(k).expect("a generator").len() - 1)
        .collect();
    let size: usize = dims.iter().product();
    ctx.allocate((size * size * (order.len() + 1)) as u64)?;
    // Mixed-radix digits of a basis index, one per generator.
    let digits = |index: usize| -> Vec<usize> {
        (0..dims.len())
            .map(|k| (index / dims[k + 1..].iter().product::<usize>()) % dims[k])
            .collect()
    };
    let basis: Vec<Vec<usize>> = (0..size).map(digits).collect();
    let mut generator_matrix: InsertionMap<String, Matrix> = InsertionMap::new();
    for (k, key) in order.iter().enumerate() {
        let c = companion(ctx, generators.get(key).expect("a generator"))?;
        let mut m: Matrix = Vec::with_capacity(size);
        for ti in &basis {
            let mut row = Vec::with_capacity(size);
            for tj in &basis {
                let same = ti.iter().enumerate().all(|(h, v)| h == k || *v == tj[h]);
                row.push(if same { c[ti[k]][tj[k]].clone() } else { int(ctx, 0)? });
            }
            m.push(row);
        }
        generator_matrix.insert(key.clone(), m);
    }
    let n = coefficients.len() - 1;
    let degree = n * size;
    let mut values = Vec::with_capacity(degree + 1);
    for x in 0..=degree {
        ctx.tick(1)?;
        let mut m: Matrix = Vec::with_capacity(size);
        for _ in 0..size {
            let mut row = Vec::with_capacity(size);
            for _ in 0..size {
                row.push(int(ctx, 0)?);
            }
            m.push(row);
        }
        let mut power = int(ctx, 1)?;
        for (i, c) in coefficients.iter().enumerate() {
            if i > 0 {
                let xr = int(ctx, x as u64)?;
                power = r_multiply(ctx, &power, &xr)?;
            }
            match &keys[i] {
                None => {
                    let ExactValue::Rational(value) = c else {
                        unreachable!("a rational coefficient")
                    };
                    let s = r_multiply(ctx, &power, value)?;
                    for (r, row) in m.iter_mut().enumerate() {
                        row[r] = r_add(ctx, &row[r], &s)?;
                    }
                }
                Some(key) => {
                    let g = generator_matrix.get(key).expect("a generator matrix");
                    for r in 0..size {
                        for q in 0..size {
                            if !g[r][q].num.is_zero() {
                                let t = r_multiply(ctx, &power, &g[r][q])?;
                                m[r][q] = r_add(ctx, &m[r][q], &t)?;
                            }
                        }
                    }
                }
            }
        }
        values.push(determinant(ctx, &m)?);
    }
    let norm = interpolate(ctx, &values)?;
    demand(
        poly::degree(&norm) == degree as isize,
        Code::VerificationFailed,
        "norm degree",
    )?;
    #[cfg(feature = "profile")]
    crate::core::profile::norm(n, size, ctx.usage().0 - start);
    Ok(norm)
}

// ---- certified disk evaluation ----

/// A certified disk |z − (re + im·i)| ≤ r.
#[derive(Clone, Debug)]
pub struct Disk {
    /// Centre, real part.
    pub re: Rational,
    /// Centre, imaginary part.
    pub im: Rational,
    /// Radius.
    pub r: Rational,
}

/// A disk holding `v`, of radius at most about `width`.
pub fn disk_of(ctx: &mut Ctx, v: &ExactValue, width: &Rational) -> Res<Disk> {
    let zero = int(ctx, 0)?;
    let two = int(ctx, 2)?;
    match v {
        ExactValue::Rational(r) => Ok(Disk {
            re: r.clone(),
            im: zero.clone(),
            r: zero,
        }),
        ExactValue::Algebraic(RootOf::Real(root)) => {
            let t = if root.poly.len() == 2 {
                root.clone()
            } else {
                refine_real(ctx, root, width)?
            };
            let s = r_add(ctx, &t.lo, &t.hi)?;
            let d = r_subtract(ctx, &t.hi, &t.lo)?;
            Ok(Disk {
                re: r_divide(ctx, &s, &two)?,
                im: zero,
                r: r_divide(ctx, &d, &two)?,
            })
        }
        ExactValue::Algebraic(RootOf::Complex(root)) => {
            let t = if root.radius.num.is_zero() {
                root.clone()
            } else {
                refine_complex(ctx, root, width)?
            };
            Ok(Disk {
                re: t.re,
                im: t.im,
                r: t.radius,
            })
        }
    }
}

/// a + b.
pub fn disk_add(ctx: &mut Ctx, a: &Disk, b: &Disk) -> Res<Disk> {
    Ok(Disk {
        re: r_add(ctx, &a.re, &b.re)?,
        im: r_add(ctx, &a.im, &b.im)?,
        r: r_add(ctx, &a.r, &b.r)?,
    })
}

/// a·b.
pub fn disk_multiply(ctx: &mut Ctx, a: &Disk, b: &Disk) -> Res<Disk> {
    let x = r_multiply(ctx, &a.re, &b.re)?;
    let y = r_multiply(ctx, &a.im, &b.im)?;
    let re = r_subtract(ctx, &x, &y)?;
    let x = r_multiply(ctx, &a.re, &b.im)?;
    let y = r_multiply(ctx, &a.im, &b.re)?;
    let im = r_add(ctx, &x, &y)?;
    let size = |ctx: &mut Ctx, d: &Disk| -> Res<Rational> {
        let p = r_abs(ctx, &d.re)?;
        let q = r_abs(ctx, &d.im)?;
        r_add(ctx, &p, &q)
    };
    let sa = size(ctx, a)?;
    let t1 = r_multiply(ctx, &sa, &b.r)?;
    let sb = size(ctx, b)?;
    let t2 = r_multiply(ctx, &sb, &a.r)?;
    let t12 = r_add(ctx, &t1, &t2)?;
    let t3 = r_multiply(ctx, &a.r, &b.r)?;
    Ok(Disk {
        re,
        im,
        r: r_add(ctx, &t12, &t3)?,
    })
}

/// Whether the disk may contain 0.
pub fn may_contain_zero(ctx: &mut Ctx, d: &Disk) -> Res<bool> {
    let a = r_multiply(ctx, &d.re, &d.re)?;
    let b = r_multiply(ctx, &d.im, &d.im)?;
    let s = r_add(ctx, &a, &b)?;
    let r2 = r_multiply(ctx, &d.r, &d.r)?;
    Ok(compare_rational(ctx, &s, &r2)? != Ordering::Greater)
}

/// A disk in fixed point: centre (re, im)·2^−W and radius r·2^−W.
struct FixedDisk {
    re: BigInt,
    im: BigInt,
    r: BigInt,
}

/// ⌊n/d⌋ for d > 0.
pub(crate) fn floor_div(n: &BigInt, d: &BigInt) -> BigInt {
    if !n.is_negative() {
        n / d
    } else {
        -(&(&(-n) + d) - &BigInt::ONE) / d.clone()
    }
}

/// ⌈n/d⌉ for d > 0.
pub(crate) fn ceil_div(n: &BigInt, d: &BigInt) -> BigInt {
    -floor_div(&-n, d)
}

fn fixed_of(ctx: &mut Ctx, v: &ExactValue, width: &Rational, w: u64) -> Res<FixedDisk> {
    let s = BigInt::ONE.shl(w);
    match v {
        // A rational is exact when q·2^W is an integer; otherwise its truncation is off by less than one unit.
        ExactValue::Rational(q) => {
            let n = imul(ctx, &q.num, &s)?;
            let r = if (&n % &q.den).is_zero() {
                BigInt::ZERO
            } else {
                BigInt::ONE
            };
            Ok(FixedDisk {
                re: floor_div(&n, &q.den),
                im: BigInt::ZERO,
                r,
            })
        }
        ExactValue::Algebraic(RootOf::Real(root)) => {
            let t = if root.poly.len() == 2 {
                root.clone()
            } else {
                refine_real(ctx, root, width)?
            };
            // centre (lo + hi)/2, radius (hi − lo)/2, from one common denominator.
            let d = imul(ctx, &(&BigInt::from(2) * &t.lo.den), &t.hi.den)?;
            let a = imul(ctx, &t.lo.num, &t.hi.den)?;
            let b = imul(ctx, &t.hi.num, &t.lo.den)?;
            let sum = &a + &b;
            let a = imul(ctx, &t.hi.num, &t.lo.den)?;
            let b = imul(ctx, &t.lo.num, &t.hi.den)?;
            let diff = &a - &b;
            let x = imul(ctx, &sum, &s)?;
            let y = imul(ctx, &diff, &s)?;
            Ok(FixedDisk {
                re: floor_div(&x, &d),
                im: BigInt::ZERO,
                r: &ceil_div(&y, &d) + &BigInt::from(2),
            })
        }
        ExactValue::Algebraic(RootOf::Complex(root)) => {
            let t = if root.radius.num.is_zero() {
                root.clone()
            } else {
                refine_complex(ctx, root, width)?
            };
            let at = |ctx: &mut Ctx, q: &Rational| -> Res<BigInt> { Ok(floor_div(&imul(ctx, &q.num, &s)?, &q.den)) };
            let re = at(ctx, &t.re)?;
            let im = at(ctx, &t.im)?;
            let up = ceil_div(&imul(ctx, &t.radius.num, &s)?, &t.radius.den);
            Ok(FixedDisk {
                re,
                im,
                r: &up + &BigInt::from(2),
            })
        }
    }
}

fn disk_value(ctx: &mut Ctx, coefficients: &[ExactValue], point: &ExactValue, width: &Rational) -> Res<Disk> {
    // Working precision: the requested width plus room for the Horner steps.
    let w = bit_length(&width.den) + 8 + bit_length(&BigInt::from(coefficients.len() as u64));
    let unit = BigInt::ONE.shl(w);
    let x = fixed_of(ctx, point, width, w)?;
    let xs = &x.re.abs() + &x.im.abs();
    let mut acc = fixed_of(ctx, &coefficients[coefficients.len() - 1], width, w)?;
    for i in (0..coefficients.len() - 1).rev() {
        ctx.tick(1)?;
        let c = fixed_of(ctx, &coefficients[i], width, w)?;
        // (a·x)·2^−2W truncated to 2^−W: each centre coordinate loses less than one unit.
        let p1 = imul(ctx, &acc.re, &x.re)?;
        let p2 = imul(ctx, &acc.im, &x.im)?;
        let re = floor_div(&(&p1 - &p2), &unit);
        let p1 = imul(ctx, &acc.re, &x.im)?;
        let p2 = imul(ctx, &acc.im, &x.re)?;
        let im = floor_div(&(&p1 + &p2), &unit);
        let size = &acc.re.abs() + &acc.im.abs();
        let t1 = imul(ctx, &size, &x.r)?;
        let t2 = imul(ctx, &xs, &acc.r)?;
        let t3 = imul(ctx, &acc.r, &x.r)?;
        let r = &ceil_div(&(&(&t1 + &t2) + &t3), &unit) + &BigInt::from(2);
        acc = FixedDisk {
            re: &re + &c.re,
            im: &im + &c.im,
            r: &r + &c.r,
        };
    }
    Ok(Disk {
        re: r_dyadic(ctx, &acc.re, w)?,
        im: r_dyadic(ctx, &acc.im, w)?,
        r: r_dyadic(ctx, &acc.r, w)?,
    })
}

/// f(point) exactly, by Horner's scheme in exact arithmetic.
pub fn exact_value_at(ctx: &mut Ctx, coefficients: &[ExactValue], point: &ExactValue) -> Res<ExactValue> {
    let mut acc = coefficients[coefficients.len() - 1].clone();
    for i in (0..coefficients.len() - 1).rev() {
        let m = multiply_values(ctx, &acc, point)?;
        acc = add_values(ctx, &m, &coefficients[i])?;
    }
    Ok(acc)
}

/// The length of |n| in binary, as `toString(2).length` (1 for zero).
fn bits(n: &BigInt) -> u64 {
    bit_length(&n.abs()).max(1)
}

/// ⌈log₂ ‖P‖₂⌉ for an integer polynomial: an upper bound for log₂ of its Mahler measure (Landau).
fn log2_norm(ctx: &mut Ctx, p: &[BigInt]) -> Res<u64> {
    let mut sum = BigInt::ZERO;
    for c in p {
        sum = &sum + &imul(ctx, c, c)?;
    }
    Ok((bits(&sum) + 1) >> 1)
}

/// A rational T > 0 such that f(point) ≠ 0 implies |f(point)| ≥ T, by Liouville's inequality.
fn liouville_threshold(ctx: &mut Ctx, coefficients: &[ExactValue], point: &ExactValue) -> Res<Rational> {
    let mut big_q = BigInt::ONE;
    for c in coefficients {
        if let ExactValue::Rational(v) = c {
            let p = imul(ctx, &big_q, &v.den)?;
            let g = igcd(ctx, &big_q, &v.den)?;
            big_q = iexact(ctx, &p, &g)?;
        }
    }
    let mut big_l = BigInt::ZERO;
    let mut generators: InsertionMap<String, Vec<BigInt>> = InsertionMap::new();
    for c in coefficients {
        match c {
            ExactValue::Rational(v) => {
                let p = imul(ctx, &big_q, &v.num.abs())?;
                big_l = &big_l + &(&p / &v.den);
            }
            ExactValue::Algebraic(root) => {
                big_l = &big_l + &big_q;
                let p = root.poly().to_vec();
                generators.insert(p.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","), p);
            }
        }
    }
    let point_poly = as_root(ctx, point)?.poly().to_vec();
    let n = (coefficients.len() - 1) as u64;
    let degree = |p: &[BigInt]| (p.len() - 1) as u64;
    let mut big_d = degree(&point_poly);
    for g in generators.values() {
        big_d *= degree(g);
    }
    // log₂(1/T) ≤ D·log₂ L + (D/deg x₀)·n·log₂ M(x₀) + Σ (D/deg g)·log₂ M(g) + log₂ Q.
    let mut total =
        big_d * bits(&big_l) + (big_d / degree(&point_poly)) * n * log2_norm(ctx, &point_poly)? + bits(&big_q);
    for g in generators.values() {
        total += (big_d / degree(g)) * log2_norm(ctx, g)?;
    }
    rational(ctx, BigInt::ONE, BigInt::ONE.shl(total))
}

/// f(point) as a certified disk that excludes zero, or None when f(point) = 0 exactly (the disk fell below the
/// Liouville threshold); refining doubles the precision.
fn decide_value(ctx: &mut Ctx, coefficients: &[ExactValue], point: &ExactValue) -> Res<Option<Disk>> {
    #[cfg(feature = "profile")]
    {
        let start = ctx.usage().0;
        let out = decide_value_inner(ctx, coefficients, point);
        if let Ok(d) = &out {
            crate::core::profile::liouville(ctx.usage().0 - start, d.is_none());
        }
        out
    }
    #[cfg(not(feature = "profile"))]
    decide_value_inner(ctx, coefficients, point)
}

fn decide_value_inner(ctx: &mut Ctx, coefficients: &[ExactValue], point: &ExactValue) -> Res<Option<Disk>> {
    let mut threshold: Option<Rational> = None;
    let mut w: u64 = 16;
    loop {
        ctx.tick(1)?;
        let width = rational(ctx, BigInt::ONE, BigInt::ONE.shl(w))?;
        let d = disk_value(ctx, coefficients, point, &width)?;
        if !may_contain_zero(ctx, &d)? {
            return Ok(Some(d));
        }
        if threshold.is_none() {
            threshold = Some(liouville_threshold(ctx, coefficients, point)?);
        }
        let t = threshold.as_ref().expect("a threshold");
        let a = r_abs(ctx, &d.re)?;
        let b = r_abs(ctx, &d.im)?;
        let s = r_add(ctx, &a, &b)?;
        let s = r_add(ctx, &s, &d.r)?;
        if compare_rational(ctx, &s, t)? == Ordering::Less {
            return Ok(None);
        }
        // The radius scales with the width: aim directly below the threshold, at least doubling.
        let growth = bits(&d.r.num) as i64 - bits(&d.r.den) as i64 + w as i64 + 1;
        let aim = growth + bits(&t.den) as i64 + 4;
        w = (w * 2).max(aim.max(0) as u64);
    }
}

/// Whether f(point) = 0, exactly.
pub fn vanishes_at(ctx: &mut Ctx, coefficients: &[ExactValue], point: &ExactValue) -> Res<bool> {
    if coefficients.is_empty() {
        return Ok(true);
    }
    Ok(decide_value(ctx, coefficients, point)?.is_none())
}

/// Sign of f(point) for real coefficients at a real point, exactly.
pub fn sign_at(ctx: &mut Ctx, coefficients: &[ExactValue], point: &ExactValue) -> Res<i8> {
    if coefficients.is_empty() {
        return Ok(0);
    }
    let Some(d) = decide_value(ctx, coefficients, point)? else {
        return Ok(0);
    };
    if !d.im.num.is_zero() {
        return Err(EqError {
            code: Code::VerificationFailed,
            reason: "real polynomial took a non-real value at a real point",
        });
    }
    Ok(if d.re.num.is_negative() { -1 } else { 1 })
}
