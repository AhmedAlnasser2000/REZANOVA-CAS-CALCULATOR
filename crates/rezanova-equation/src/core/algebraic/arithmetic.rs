// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact arithmetic on algebraic numbers (port of `algebraic/arithmetic.ts`): α ∘ β through a resultant
//! candidate polynomial (computed by evaluation and exact interpolation), factored, with the unique candidate
//! inside the image of the operands' regions picked by refinement. Powers, rational scaling, negation and inverses
//! as TypeScript does them.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::{QQ, ZZ};
use crate::core::algebra::factor::factor_q;
use crate::core::algebra::integer::{igcd, imul, ipow};
use crate::core::algebra::polynomial::{self as poly};
use crate::core::algebra::rational::{
    Rational, r_abs, r_add, r_divide, r_equal, r_multiply, r_negate, r_subtract, rational,
};
use crate::core::algebra::subresultant::resultant_z;
use crate::core::algebraic::real_roots::compare_rational;
use crate::core::algebraic::root_of::{
    ComplexRoot, RealRoot, RootOf, refine_complex, refine_real, roots_of_irreducible,
};
use crate::core::algebraic::shift::taylor_shift;
use crate::core::execution::{Code, Ctx, EqError, Res, demand};

/// An operation on two algebraic numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    /// `α + β`.
    Add,
    /// `α − β`.
    Subtract,
    /// `α · β`.
    Multiply,
}

/// A region known to hold a value: a real interval or a complex disk.
#[derive(Clone, Debug)]
enum Region {
    Interval {
        lo: Rational,
        hi: Rational,
    },
    Disk {
        re: Rational,
        im: Rational,
        radius: Rational,
    },
}

fn region_of(r: &RootOf) -> Region {
    match r {
        RootOf::Real(r) => Region::Interval {
            lo: r.lo.clone(),
            hi: r.hi.clone(),
        },
        RootOf::Complex(c) => Region::Disk {
            re: c.re.clone(),
            im: c.im.clone(),
            radius: c.radius.clone(),
        },
    }
}

fn two(ctx: &mut Ctx) -> Res<Rational> {
    rational(ctx, BigInt::from(2), BigInt::ONE)
}

/// A disk holding a region: `(re, im, radius)`.
fn as_disk(ctx: &mut Ctx, g: &Region) -> Res<(Rational, Rational, Rational)> {
    match g {
        Region::Disk { re, im, radius } => Ok((re.clone(), im.clone(), radius.clone())),
        Region::Interval { lo, hi } => {
            let t = two(ctx)?;
            let s = r_add(ctx, lo, hi)?;
            let re = r_divide(ctx, &s, &t)?;
            let im = rational(ctx, BigInt::ZERO, BigInt::ONE)?;
            let w = r_subtract(ctx, hi, lo)?;
            let radius = r_divide(ctx, &w, &t)?;
            Ok((re, im, radius))
        }
    }
}

/// `|re| + |im|`, an upper bound of `|re + im·i|`.
fn abs_bound(ctx: &mut Ctx, re: &Rational, im: &Rational) -> Res<Rational> {
    let a = r_abs(ctx, re)?;
    let b = r_abs(ctx, im)?;
    r_add(ctx, &a, &b)
}

fn le(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<bool> {
    Ok(compare_rational(ctx, a, b)? != Ordering::Greater)
}

fn intersects(ctx: &mut Ctx, a: &Region, b: &Region) -> Res<bool> {
    match (a, b) {
        (Region::Interval { lo: alo, hi: ahi }, Region::Interval { lo: blo, hi: bhi }) => {
            Ok(le(ctx, alo, bhi)? && le(ctx, blo, ahi)?)
        }
        (
            Region::Disk {
                re: are,
                im: aim,
                radius: ar,
            },
            Region::Disk {
                re: bre,
                im: bim,
                radius: br,
            },
        ) => {
            let dr = r_subtract(ctx, are, bre)?;
            let di = r_subtract(ctx, aim, bim)?;
            let s = r_add(ctx, ar, br)?;
            let dr2 = r_multiply(ctx, &dr, &dr)?;
            let di2 = r_multiply(ctx, &di, &di)?;
            let d = r_add(ctx, &dr2, &di2)?;
            let s2 = r_multiply(ctx, &s, &s)?;
            le(ctx, &d, &s2)
        }
        (Region::Interval { lo, hi }, Region::Disk { re, im, radius })
        | (Region::Disk { re, im, radius }, Region::Interval { lo, hi }) => {
            let x = if compare_rational(ctx, re, lo)? == Ordering::Less {
                lo.clone()
            } else if compare_rational(ctx, re, hi)? == Ordering::Greater {
                hi.clone()
            } else {
                re.clone()
            };
            let dx = r_subtract(ctx, &x, re)?;
            let dx2 = r_multiply(ctx, &dx, &dx)?;
            let im2 = r_multiply(ctx, im, im)?;
            let d = r_add(ctx, &dx2, &im2)?;
            let r2 = r_multiply(ctx, radius, radius)?;
            le(ctx, &d, &r2)
        }
    }
}

/// The image region of the operation on two regions (interval or disk arithmetic).
fn image(ctx: &mut Ctx, op: Operation, a: &Region, b: &Region) -> Res<Region> {
    if let (Region::Interval { lo: alo, hi: ahi }, Region::Interval { lo: blo, hi: bhi }) = (a, b) {
        return Ok(match op {
            Operation::Add => Region::Interval {
                lo: r_add(ctx, alo, blo)?,
                hi: r_add(ctx, ahi, bhi)?,
            },
            Operation::Subtract => Region::Interval {
                lo: r_subtract(ctx, alo, bhi)?,
                hi: r_subtract(ctx, ahi, blo)?,
            },
            Operation::Multiply => {
                let mut products = [
                    r_multiply(ctx, alo, blo)?,
                    r_multiply(ctx, alo, bhi)?,
                    r_multiply(ctx, ahi, blo)?,
                    r_multiply(ctx, ahi, bhi)?,
                ];
                // A stable sort of four, as JavaScript's sort.
                for i in 1..products.len() {
                    let mut j = i;
                    while j > 0 && compare_rational(ctx, &products[j - 1], &products[j])? == Ordering::Greater {
                        products.swap(j - 1, j);
                        j -= 1;
                    }
                }
                Region::Interval {
                    lo: products[0].clone(),
                    hi: products[3].clone(),
                }
            }
        });
    }
    let (xre, xim, xr) = as_disk(ctx, a)?;
    let (yre, yim, yr) = as_disk(ctx, b)?;
    if op != Operation::Multiply {
        let (re, im) = if op == Operation::Add {
            (r_add(ctx, &xre, &yre)?, r_add(ctx, &xim, &yim)?)
        } else {
            (r_subtract(ctx, &xre, &yre)?, r_subtract(ctx, &xim, &yim)?)
        };
        return Ok(Region::Disk {
            re,
            im,
            radius: r_add(ctx, &xr, &yr)?,
        });
    }
    // (cx + ex)(cy + ey) = cx·cy + cx·ey + cy·ex + ex·ey with |ex| ≤ rx, |ey| ≤ ry.
    let a1 = r_multiply(ctx, &xre, &yre)?;
    let a2 = r_multiply(ctx, &xim, &yim)?;
    let re = r_subtract(ctx, &a1, &a2)?;
    let b1 = r_multiply(ctx, &xre, &yim)?;
    let b2 = r_multiply(ctx, &xim, &yre)?;
    let im = r_add(ctx, &b1, &b2)?;
    let bx = abs_bound(ctx, &xre, &xim)?;
    let t1 = r_multiply(ctx, &bx, &yr)?;
    let by = abs_bound(ctx, &yre, &yim)?;
    let t2 = r_multiply(ctx, &by, &xr)?;
    let t12 = r_add(ctx, &t1, &t2)?;
    let t3 = r_multiply(ctx, &xr, &yr)?;
    Ok(Region::Disk {
        re,
        im,
        radius: r_add(ctx, &t12, &t3)?,
    })
}

/// A resultant polynomial `R(t)` whose roots include `α ∘ β`, by evaluation at `t = 0..D` and exact interpolation.
fn candidate_polynomial(ctx: &mut Ctx, op: Operation, p: &[BigInt], q: &[BigInt]) -> Res<Vec<Rational>> {
    let (dp, dq) = (p.len() - 1, q.len() - 1);
    let d = dp * dq;
    let mut values = Vec::with_capacity(d + 1);
    for t in 0..=d {
        let tb = BigInt::from(t as u64);
        let mut in_y: Vec<BigInt> = match op {
            Operation::Multiply => {
                // y^dq·Q(t/y) = Σ qᵢ tⁱ y^(dq − i)
                let mut v = vec![BigInt::ZERO; dq + 1];
                for (i, qi) in q.iter().enumerate() {
                    let tp = ipow(ctx, &tb, i as u64)?;
                    v[dq - i] = imul(ctx, qi, &tp)?;
                }
                v
            }
            Operation::Add => {
                // Q(t − y): shift to Q(t + u), then u = −y negates the odd coefficients.
                taylor_shift(ctx, q, &tb)?
                    .into_iter()
                    .enumerate()
                    .map(|(i, c)| if i % 2 == 1 { -c } else { c })
                    .collect()
            }
            Operation::Subtract => taylor_shift(ctx, q, &-&tb)?,
        };
        while in_y.len() > 1 && in_y[in_y.len() - 1].is_zero() {
            in_y.pop();
        }
        let in_y = poly::make::<ZZ>(ctx, in_y)?;
        let r = resultant_z(ctx, p, &in_y)?;
        values.push(rational(ctx, r, BigInt::ONE)?);
    }
    interpolate(ctx, values)
}

/// Newton divided differences at `x = 0..D`, converted to monomial coefficients and checked at every node.
fn interpolate(ctx: &mut Ctx, values: Vec<Rational>) -> Res<Vec<Rational>> {
    let d = values.len() - 1;
    let mut dd = values.clone();
    for level in 1..=d {
        for i in (level..=d).rev() {
            let diff = r_subtract(ctx, &dd[i], &dd[i - 1])?;
            let l = rational(ctx, BigInt::from(level as u64), BigInt::ONE)?;
            dd[i] = r_divide(ctx, &diff, &l)?;
        }
    }
    let mut p = poly::constant::<QQ>(ctx, dd[d].clone())?;
    for i in (0..d).rev() {
        let root = rational(ctx, BigInt::from(-(i as i64)), BigInt::ONE)?;
        let one = rational(ctx, BigInt::ONE, BigInt::ONE)?;
        let linear = poly::make::<QQ>(ctx, vec![root, one])?;
        let prod = poly::mul::<QQ>(ctx, &p, &linear)?;
        let c = poly::constant::<QQ>(ctx, dd[i].clone())?;
        p = poly::add::<QQ>(ctx, &prod, &c)?;
    }
    for (x, v) in values.iter().enumerate() {
        let xr = rational(ctx, BigInt::from(x as u64), BigInt::ONE)?;
        let at = poly::evaluate::<QQ>(ctx, &p, &xr)?;
        demand(r_equal(ctx, &at, v)?, Code::VerificationFailed, "interpolation")?;
    }
    Ok(p)
}

fn refine(ctx: &mut Ctx, r: &RootOf) -> Res<RootOf> {
    match r {
        RootOf::Real(x) => {
            if x.poly.len() == 2 {
                return Ok(r.clone());
            }
            let w = r_subtract(ctx, &x.hi, &x.lo)?;
            let t = two(ctx)?;
            let half = r_divide(ctx, &w, &t)?;
            Ok(RootOf::Real(refine_real(ctx, x, &half)?))
        }
        RootOf::Complex(c) => {
            if c.radius.num.is_zero() {
                return Ok(r.clone());
            }
            Ok(RootOf::Complex(refine_complex(ctx, c, &c.radius)?))
        }
    }
}

fn candidates_of(ctx: &mut Ctx, polynomial: &[Rational]) -> Res<Vec<RootOf>> {
    let mut out = Vec::new();
    for (factor, _) in factor_q(ctx, polynomial)?.factors {
        out.extend(roots_of_irreducible(ctx, &factor)?);
    }
    Ok(out)
}

fn filter_pool(ctx: &mut Ctx, pool: Vec<RootOf>, target: &Region) -> Res<Vec<RootOf>> {
    let mut kept = Vec::new();
    for c in pool {
        if intersects(ctx, &region_of(&c), target)? {
            kept.push(c);
        }
    }
    Ok(kept)
}

/// `α ∘ β` for `∘ ∈ {+, −, ·}`, exact and canonical.
pub fn combine(ctx: &mut Ctx, op: Operation, a: &RootOf, b: &RootOf) -> Res<RootOf> {
    let candidate = candidate_polynomial(ctx, op, a.poly(), b.poly())?;
    let candidates = candidates_of(ctx, &candidate)?;
    demand(
        !candidates.is_empty(),
        Code::VerificationFailed,
        "resultant has no roots",
    )?;
    combine_among(ctx, op, a, b, candidates)
}

/// `α ∘ β` picked among `candidates`, which must hold it: the unique candidate inside the image of the operands'
/// regions, refined until one is left (W2b: the primitive element's tower knows θ's minimal polynomial already).
pub fn combine_among(ctx: &mut Ctx, op: Operation, a: &RootOf, b: &RootOf, candidates: Vec<RootOf>) -> Res<RootOf> {
    let (mut x, mut y, mut pool) = (a.clone(), b.clone(), candidates);
    loop {
        ctx.tick(1)?;
        let target = image(ctx, op, &region_of(&x), &region_of(&y))?;
        pool = filter_pool(ctx, pool, &target)?;
        demand(
            !pool.is_empty(),
            Code::VerificationFailed,
            "no candidate inside the operand image",
        )?;
        if pool.len() == 1 {
            return Ok(pool.remove(0));
        }
        x = refine(ctx, &x)?;
        y = refine(ctx, &y)?;
        let mut next = Vec::with_capacity(pool.len());
        for c in &pool {
            next.push(refine(ctx, c)?);
        }
        pool = next;
    }
}

/// `α + β`.
pub fn add(ctx: &mut Ctx, a: &RootOf, b: &RootOf) -> Res<RootOf> {
    combine(ctx, Operation::Add, a, b)
}

/// `α − β`.
pub fn subtract(ctx: &mut Ctx, a: &RootOf, b: &RootOf) -> Res<RootOf> {
    combine(ctx, Operation::Subtract, a, b)
}

/// `α · β`.
pub fn multiply(ctx: &mut Ctx, a: &RootOf, b: &RootOf) -> Res<RootOf> {
    combine(ctx, Operation::Multiply, a, b)
}

/// `αⁿ` for `n ≥ 2`, through `R(t) = Res_y(P(y), t − yⁿ)` interpolated from `t = 0..deg P`.
pub fn power(ctx: &mut Ctx, a: &RootOf, n: &BigInt) -> Res<RootOf> {
    demand(*n >= BigInt::from(2), Code::InvalidInput, "power exponent")?;
    let ne = n.to_u64().ok_or(EqError {
        code: Code::InvalidInput,
        reason: "power exponent",
    })? as usize;
    let dp = a.poly().len() - 1;
    let mut values = Vec::with_capacity(dp + 1);
    for t in 0..=dp {
        ctx.tick(1)?;
        let mut in_y = vec![BigInt::ZERO; ne + 1];
        in_y[0] = BigInt::from(t as u64);
        in_y[ne] = BigInt::from(-1);
        let in_y = poly::make::<ZZ>(ctx, in_y)?;
        let r = resultant_z(ctx, a.poly(), &in_y)?;
        values.push(rational(ctx, r, BigInt::ONE)?);
    }
    let interpolated = interpolate(ctx, values)?;
    let candidates = candidates_of(ctx, &interpolated)?;
    demand(
        !candidates.is_empty(),
        Code::VerificationFailed,
        "resultant has no roots",
    )?;
    let power_image = |ctx: &mut Ctx, g: Region| -> Res<Region> {
        let mut result: Option<Region> = None;
        let mut base = g;
        let mut e = n.clone();
        while e > BigInt::ZERO {
            ctx.tick(1)?;
            if !e.is_even() {
                result = Some(match result {
                    None => base.clone(),
                    Some(r) => image(ctx, Operation::Multiply, &r, &base)?,
                });
            }
            if e > BigInt::ONE {
                base = image(ctx, Operation::Multiply, &base, &base)?;
            }
            e = e.shr_floor(1);
        }
        Ok(result.expect("n ≥ 2 sets the result"))
    };
    let (mut x, mut pool) = (a.clone(), candidates);
    loop {
        ctx.tick(1)?;
        let target = power_image(ctx, region_of(&x))?;
        pool = filter_pool(ctx, pool, &target)?;
        demand(
            !pool.is_empty(),
            Code::VerificationFailed,
            "no candidate inside the power image",
        )?;
        if pool.len() == 1 {
            return Ok(pool.remove(0));
        }
        x = refine(ctx, &x)?;
        let mut next = Vec::with_capacity(pool.len());
        for c in &pool {
            next.push(refine(ctx, c)?);
        }
        pool = next;
    }
}

/// `q·α` for a rational `q ≠ 0`, without a resultant: `P(b·x/a)` cleared of denominators, made primitive with a
/// positive leading coefficient; the scaled region isolates the result.
pub fn scale(ctx: &mut Ctx, r: &RootOf, q: &Rational) -> Res<RootOf> {
    demand(!q.num.is_zero(), Code::InvalidInput, "scale by zero")?;
    let c = r.poly();
    let d = c.len() - 1;
    let mut scaled = Vec::with_capacity(c.len());
    for (i, ci) in c.iter().enumerate() {
        let dp = ipow(ctx, &q.den, i as u64)?;
        let np = ipow(ctx, &q.num, (d - i) as u64)?;
        let t = imul(ctx, ci, &dp)?;
        scaled.push(imul(ctx, &t, &np)?);
    }
    let mut g = BigInt::ZERO;
    for v in &scaled {
        g = igcd(ctx, &g, &v.abs())?;
    }
    let mut scaled: Vec<BigInt> = scaled.iter().map(|v| v.div_rem_trunc(&g).0).collect();
    if scaled[d].is_negative() {
        scaled = scaled.iter().map(|v| -v).collect();
    }
    let p = poly::make::<ZZ>(ctx, scaled)?;
    Ok(match r {
        RootOf::Real(x) => {
            let lo = r_multiply(ctx, &x.lo, q)?;
            let hi = r_multiply(ctx, &x.hi, q)?;
            let positive = q.num.is_positive();
            RootOf::Real(RealRoot {
                id: ctx.root_id(),
                poly: p,
                lo: if positive { lo.clone() } else { hi.clone() },
                hi: if positive { hi } else { lo },
            })
        }
        RootOf::Complex(x) => {
            let aq = r_abs(ctx, q)?;
            RootOf::Complex(ComplexRoot {
                poly: p,
                re: r_multiply(ctx, &x.re, q)?,
                im: r_multiply(ctx, &x.im, q)?,
                radius: r_multiply(ctx, &x.radius, &aq)?,
            })
        }
    })
}

/// `−α`: minimal polynomial `P(−x)` (sign-normalized), region mirrored.
pub fn negate(ctx: &mut Ctx, a: &RootOf) -> Res<RootOf> {
    let flipped: Vec<BigInt> = a
        .poly()
        .iter()
        .enumerate()
        .map(|(i, c)| if i % 2 == 1 { -c } else { c.clone() })
        .collect();
    let flipped = if flipped[flipped.len() - 1].is_negative() {
        flipped.iter().map(|c| -c).collect()
    } else {
        flipped
    };
    let p = poly::make::<ZZ>(ctx, flipped)?;
    Ok(match a {
        RootOf::Real(x) => RootOf::Real(RealRoot {
            id: ctx.root_id(),
            poly: p,
            lo: r_negate(ctx, &x.hi)?,
            hi: r_negate(ctx, &x.lo)?,
        }),
        RootOf::Complex(x) => RootOf::Complex(ComplexRoot {
            poly: p,
            re: r_negate(ctx, &x.re)?,
            im: r_negate(ctx, &x.im)?,
            radius: x.radius.clone(),
        }),
    })
}

/// `1/α` for `α ≠ 0`: minimal polynomial `xⁿ·P(1/x)`, the root selected through `r·α = 1`.
pub fn inverse(ctx: &mut Ctx, a: &RootOf) -> Res<RootOf> {
    let c = a.poly();
    demand(
        !(c.len() == 2 && c[0].is_zero()),
        Code::DivisionByZero,
        "inverse of zero",
    )?;
    let reversed: Vec<BigInt> = c.iter().rev().cloned().collect();
    let reversed = if reversed[reversed.len() - 1].is_negative() {
        reversed.iter().map(|v| -v).collect()
    } else {
        reversed
    };
    let p = poly::make::<ZZ>(ctx, reversed)?;
    let unit = poly::from_integers::<ZZ>(ctx, &[BigInt::from(-1), BigInt::ONE])?;
    let one = roots_of_irreducible(ctx, &unit)?.remove(0);
    let mut pool = roots_of_irreducible(ctx, &p)?;
    let mut x = a.clone();
    loop {
        ctx.tick(1)?;
        let mut kept = Vec::new();
        for cand in pool {
            let img = image(ctx, Operation::Multiply, &region_of(&cand), &region_of(&x))?;
            if intersects(ctx, &img, &region_of(&one))? {
                kept.push(cand);
            }
        }
        pool = kept;
        demand(!pool.is_empty(), Code::VerificationFailed, "no inverse candidate")?;
        if pool.len() == 1 {
            return Ok(pool.remove(0));
        }
        x = refine(ctx, &x)?;
        let mut next = Vec::with_capacity(pool.len());
        for c in &pool {
            next.push(refine(ctx, c)?);
        }
        pool = next;
    }
}
