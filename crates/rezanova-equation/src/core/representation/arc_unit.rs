// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W = e^{iθ} for θ = asin u, acos u or atan u with u real algebraic (port of `representation/arc-unit.ts`), from an
//! annihilating polynomial built directly: acos: y = (W² + 1)/(2W); asin: y = (W² − 1)/(2iW); atan:
//! y = (W² − 1)/(i(W² + 1)), giving Gaussian polynomials whose norm is rational. One factorization over ℚ, then the
//! root whose region meets a rational box of W, refined until exactly one root remains.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::ZZ;
use crate::core::algebra::factor::factor_z;
use crate::core::algebra::integer::{imul, isqrt};
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::rational::{Rational, r_add, r_divide, r_multiply, r_subtract, rational};
use crate::core::algebraic::real_roots::compare_rational;
use crate::core::algebraic::root_of::{RealRoot, RootOf, refine_complex, refine_real, roots_of_irreducible};
use crate::core::execution::{Code, Ctx, Res, demand};

/// The arc functions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arc {
    /// arcsin.
    Asin,
    /// arccos.
    Acos,
    /// arctan.
    Atan,
}

/// An arc argument: a rational or a real algebraic number.
#[derive(Clone, Debug)]
pub enum ArcArgument {
    /// A rational.
    Rational(Rational),
    /// A real algebraic number.
    Real(RealRoot),
}

#[derive(Clone, Debug)]
struct G {
    re: Vec<BigInt>,
    im: Vec<BigInt>,
}

fn g_add(a: &G, b: &G) -> G {
    let n = a.re.len().max(b.re.len());
    let at = |v: &[BigInt], i: usize| v.get(i).cloned().unwrap_or(BigInt::ZERO);
    G {
        re: (0..n).map(|i| at(&a.re, i) + at(&b.re, i)).collect(),
        im: (0..n).map(|i| at(&a.im, i) + at(&b.im, i)).collect(),
    }
}

fn g_mul(ctx: &mut Ctx, a: &G, b: &G) -> Res<G> {
    let n = a.re.len() + b.re.len() - 1;
    let mut re = vec![BigInt::ZERO; n];
    let mut im = vec![BigInt::ZERO; n];
    for i in 0..a.re.len() {
        for j in 0..b.re.len() {
            ctx.tick(1)?;
            let rr = imul(ctx, &a.re[i], &b.re[j])?;
            let ii = imul(ctx, &a.im[i], &b.im[j])?;
            re[i + j] = &re[i + j] + &(&rr - &ii);
            let ri = imul(ctx, &a.re[i], &b.im[j])?;
            let ir = imul(ctx, &a.im[i], &b.re[j])?;
            im[i + j] = &im[i + j] + &(&ri + &ir);
        }
    }
    Ok(G { re, im })
}

fn real(c: Vec<BigInt>) -> G {
    let im = vec![BigInt::ZERO; c.len()];
    G { re: c, im }
}

fn g_pow(ctx: &mut Ctx, a: &G, k: usize) -> Res<G> {
    let mut r = real(vec![BigInt::ONE]);
    for _ in 0..k {
        r = g_mul(ctx, &r, a)?;
    }
    Ok(r)
}

fn ints(v: &[i64]) -> Vec<BigInt> {
    v.iter().map(|x| BigInt::from(*x)).collect()
}

fn annihilator(ctx: &mut Ctx, arc: Arc, p: &[BigInt]) -> Res<Vec<BigInt>> {
    let d = p.len() - 1;
    let minus = real(ints(&[-1, 0, 1]));
    let plus = real(ints(&[1, 0, 1]));
    let (num, den) = match arc {
        Arc::Acos => (plus, real(ints(&[0, 2]))),
        Arc::Asin => (
            minus,
            G {
                re: ints(&[0, 0]),
                im: ints(&[0, 2]),
            },
        ),
        Arc::Atan => (
            minus,
            G {
                re: ints(&[0, 0, 0]),
                im: ints(&[1, 0, 1]),
            },
        ),
    };
    let mut g = real(vec![BigInt::ZERO]);
    for (k, c) in p.iter().enumerate() {
        let nk = g_pow(ctx, &num, k)?;
        let dk = g_pow(ctx, &den, d - k)?;
        let prod = g_mul(ctx, &nk, &dk)?;
        let term = g_mul(ctx, &real(vec![c.clone()]), &prod)?;
        g = g_add(&g, &term);
    }
    let norm = if arc == Arc::Acos {
        g
    } else {
        let conj = G {
            re: g.re.clone(),
            im: g.im.iter().map(|v| -v).collect(),
        };
        g_mul(ctx, &g, &conj)?
    };
    let mut out = norm.re;
    while out.len() > 1 && out.last().is_some_and(|v| v.is_zero()) {
        out.pop();
    }
    Ok(out)
}

struct BoxRI {
    re: (Rational, Rational),
    im: (Rational, Rational),
}

fn sqrt_bounds(ctx: &mut Ctx, lo: &Rational, hi: &Rational, bits: u64) -> Res<(Rational, Rational)> {
    let s = BigInt::ONE.shl(bits);
    let s2 = &s * &s;
    let down = if !lo.num.is_positive() {
        BigInt::ZERO
    } else {
        isqrt(ctx, &(&(&lo.num * &s2) / &lo.den))?
    };
    let up_arg = &(&(&hi.num * &s2) + &hi.den) - &BigInt::ONE;
    let up = &isqrt(ctx, &(&up_arg / &hi.den))? + &BigInt::ONE;
    Ok((rational(ctx, down, s.clone())?, rational(ctx, up, s)?))
}

fn lt(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<bool> {
    Ok(compare_rational(ctx, a, b)? == Ordering::Less)
}

fn the_box(ctx: &mut Ctx, arc: Arc, lo: &Rational, hi: &Rational, bits: u64) -> Res<BoxRI> {
    let one = rational(ctx, BigInt::ONE, BigInt::ONE)?;
    let zero = rational(ctx, BigInt::ZERO, BigInt::ONE)?;
    let lo2 = r_multiply(ctx, lo, lo)?;
    let hi2 = r_multiply(ctx, hi, hi)?;
    let sq_lo = if !lo.num.is_negative() {
        lo2.clone()
    } else if !hi.num.is_positive() {
        hi2.clone()
    } else {
        zero.clone()
    };
    let sq_hi = if compare_rational(ctx, &lo2, &hi2)? == Ordering::Greater {
        lo2
    } else {
        hi2
    };
    if arc != Arc::Atan {
        let rest_lo = r_subtract(ctx, &one, &sq_hi)?;
        let rest_hi = r_subtract(ctx, &one, &sq_lo)?;
        let rest_lo = if rest_lo.num.is_negative() { zero } else { rest_lo };
        let s = sqrt_bounds(ctx, &rest_lo, &rest_hi, bits)?;
        return Ok(if arc == Arc::Acos {
            BoxRI {
                re: (lo.clone(), hi.clone()),
                im: s,
            }
        } else {
            BoxRI {
                re: s,
                im: (lo.clone(), hi.clone()),
            }
        });
    }
    let a = r_add(ctx, &one, &sq_lo)?;
    let b = r_add(ctx, &one, &sq_hi)?;
    let (sl, sh) = sqrt_bounds(ctx, &a, &b, bits)?;
    let im_lo = if !lo.num.is_negative() {
        r_divide(ctx, lo, &sh)?
    } else {
        r_divide(ctx, lo, &sl)?
    };
    let im_hi = if !hi.num.is_positive() {
        r_divide(ctx, hi, &sh)?
    } else {
        r_divide(ctx, hi, &sl)?
    };
    Ok(BoxRI {
        re: (r_divide(ctx, &one, &sh)?, r_divide(ctx, &one, &sl)?),
        im: (im_lo, im_hi),
    })
}

fn meets(ctx: &mut Ctx, r: &RootOf, b: &BoxRI) -> Res<bool> {
    match r {
        RootOf::Real(r) => Ok(!lt(ctx, &b.re.1, &r.lo)?
            && !lt(ctx, &r.hi, &b.re.0)?
            && !b.im.0.num.is_positive()
            && !b.im.1.num.is_negative()),
        RootOf::Complex(r) => {
            let zero = rational(ctx, BigInt::ZERO, BigInt::ONE)?;
            let gap = |ctx: &mut Ctx, c: &Rational, (l, h): &(Rational, Rational)| -> Res<Rational> {
                if lt(ctx, c, l)? {
                    r_subtract(ctx, l, c)
                } else if lt(ctx, h, c)? {
                    r_subtract(ctx, c, h)
                } else {
                    Ok(zero.clone())
                }
            };
            let dx = gap(ctx, &r.re, &b.re)?;
            let dy = gap(ctx, &r.im, &b.im)?;
            let dx2 = r_multiply(ctx, &dx, &dx)?;
            let dy2 = r_multiply(ctx, &dy, &dy)?;
            let d = r_add(ctx, &dx2, &dy2)?;
            let rr = r_multiply(ctx, &r.radius, &r.radius)?;
            Ok(compare_rational(ctx, &d, &rr)? != Ordering::Greater)
        }
    }
}

/// e^{i·arc(u)} as a root, for u rational or real algebraic inside the arc's domain (checked by the caller).
pub fn arc_unit_root(ctx: &mut Ctx, arc: Arc, u: &ArcArgument) -> Res<RootOf> {
    let p = match u {
        ArcArgument::Rational(v) => vec![-&v.num, v.den.clone()],
        ArcArgument::Real(r) => r.poly.clone(),
    };
    let ann = annihilator(ctx, arc, &p)?;
    let made = poly::make::<ZZ>(ctx, ann)?;
    let mut candidates = Vec::new();
    for (factor, _) in factor_z(ctx, &made)?.factors {
        candidates.extend(roots_of_irreducible(ctx, &factor)?);
    }
    let mut current = u.clone();
    let mut bits = 32;
    loop {
        ctx.tick(1)?;
        let width = rational(ctx, BigInt::ONE, BigInt::ONE.shl(bits))?;
        if let ArcArgument::Real(r) = &current {
            current = ArcArgument::Real(refine_real(ctx, r, &width)?);
        }
        let (lo, hi) = match &current {
            ArcArgument::Rational(v) => (v.clone(), v.clone()),
            ArcArgument::Real(r) => (r.lo.clone(), r.hi.clone()),
        };
        let b = the_box(ctx, arc, &lo, &hi, bits + 4)?;
        let mut kept = Vec::new();
        for c in candidates {
            if meets(ctx, &c, &b)? {
                kept.push(c);
            }
        }
        candidates = kept;
        demand(
            !candidates.is_empty(),
            Code::VerificationFailed,
            "the unit point is among the annihilator roots",
        )?;
        if candidates.len() == 1 {
            return Ok(candidates.remove(0));
        }
        let mut refined = Vec::new();
        for c in &candidates {
            refined.push(match c {
                RootOf::Real(r) => RootOf::Real(refine_real(ctx, r, &width)?),
                RootOf::Complex(r) => RootOf::Complex(refine_complex(ctx, r, &width)?),
            });
        }
        candidates = refined;
        bits *= 2;
    }
}
