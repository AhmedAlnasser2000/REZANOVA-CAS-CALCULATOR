// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Certified enclosures of real number-only expressions (port of `representation/enclosure.ts`): exact rational
//! intervals [lo, hi] that contain the true value, at a working precision of `bits`. Endpoints are rounded outward to
//! dyadic rationals; every series carries a rigorous remainder bound. Widths shrink to zero as `bits` grows, so
//! callers refine by doubling `bits` until a question is decided — under the budget only, never a precision cap.
//!
//! Covered: rationals, real algebraic numbers, π (Machin), exp, log, W₀ and W₋₁, sin and cos, tan, atan, asin and
//! acos, field operations, integer and rational powers, abs. Non-real values are reported, not guessed.
//!
//! Isolated points (certified system solutions) are refined by the Krawczyk test (`numeric/krawczyk`, W0C-1 PORT4).

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{bit_length, imul, ipow, iroot};
use crate::core::algebra::rational::{
    Rational, r_abs, r_add, r_divide, r_dyadic, r_multiply, r_negate, r_subtract, rational,
};
use crate::core::algebraic::real_roots::compare_rational;
use crate::core::algebraic::root_of::{RootOf, refine_real};
use crate::core::execution::{Ctx, Res};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, ISOLATED_VARIABLE, Node};

mod elementary;
pub use elementary::*;

/// A rational interval.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bounds {
    /// Lower end.
    pub lo: Rational,
    /// Upper end.
    pub hi: Rational,
}

/// An enclosure, or why there is none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Enclosed {
    /// The value lies in [lo, hi].
    Bounds(Bounds),
    /// Not decidable at this precision (e.g. a log argument whose enclosure still contains 0).
    Unknown,
    /// The value is undefined.
    Undefined(String),
    /// Not enclosed by this layer.
    Unsupported(String),
}

type Box = Bounds;
type Boxed = Result<Box, Enclosed>;

fn zero(ctx: &mut Ctx) -> Res<Rational> {
    rational(ctx, BigInt::ZERO, BigInt::ONE)
}

fn int(ctx: &mut Ctx, n: i64) -> Res<Rational> {
    rational(ctx, BigInt::from(n), BigInt::ONE)
}

fn pow2(bits: u64) -> BigInt {
    BigInt::ONE.shl(bits)
}

fn floor_div(n: &BigInt, d: &BigInt) -> BigInt {
    if !n.is_negative() {
        n / d
    } else {
        -((&(-n) + d - BigInt::ONE) / d)
    }
}

fn is_power_of_two(d: &BigInt) -> bool {
    d.is_positive() && d.trailing_zeros() == Some(d.bit_len() - 1)
}

fn down(ctx: &mut Ctx, r: &Rational, bits: u64) -> Res<Rational> {
    ctx.tick(1)?;
    // Already a dyadic with at most `bits` fractional bits: exact.
    let d = &r.den;
    if is_power_of_two(d) && *d <= pow2(bits) {
        return Ok(r.clone());
    }
    let scaled = imul(ctx, &r.num, &pow2(bits))?;
    r_dyadic(ctx, &floor_div(&scaled, d), bits)
}

fn up(ctx: &mut Ctx, r: &Rational, bits: u64) -> Res<Rational> {
    let n = r_negate(ctx, r)?;
    let d = down(ctx, &n, bits)?;
    r_negate(ctx, &d)
}

fn lt(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<bool> {
    Ok(compare_rational(ctx, a, b)? == Ordering::Less)
}

fn le(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<bool> {
    Ok(compare_rational(ctx, a, b)? != Ordering::Greater)
}

fn min(ctx: &mut Ctx, xs: &[Rational]) -> Res<Rational> {
    let mut a = xs[0].clone();
    for b in &xs[1..] {
        if lt(ctx, b, &a)? {
            a = b.clone();
        }
    }
    Ok(a)
}

fn max(ctx: &mut Ctx, xs: &[Rational]) -> Res<Rational> {
    let mut a = xs[0].clone();
    for b in &xs[1..] {
        if lt(ctx, &a, b)? {
            a = b.clone();
        }
    }
    Ok(a)
}

fn bit_diff(a: &BigInt, b: &BigInt) -> i64 {
    bit_length(a) as i64 - bit_length(b) as i64
}

fn point(r: &Rational) -> Box {
    Bounds {
        lo: r.clone(),
        hi: r.clone(),
    }
}

// ---- interval operations ----

fn box_mul(ctx: &mut Ctx, a: &Box, b: &Box, bits: u64) -> Res<Box> {
    let p = [
        r_multiply(ctx, &a.lo, &b.lo)?,
        r_multiply(ctx, &a.lo, &b.hi)?,
        r_multiply(ctx, &a.hi, &b.lo)?,
        r_multiply(ctx, &a.hi, &b.hi)?,
    ];
    let lo = min(ctx, &p)?;
    let hi = max(ctx, &p)?;
    Ok(Bounds {
        lo: down(ctx, &lo, bits)?,
        hi: up(ctx, &hi, bits)?,
    })
}

fn contains_zero(ctx: &mut Ctx, a: &Box) -> Res<bool> {
    let z = zero(ctx)?;
    Ok(le(ctx, &a.lo, &z)? && le(ctx, &z, &a.hi)?)
}

enum Inverse {
    Box(Box),
    Unknown,
    Zero,
}

fn box_inverse(ctx: &mut Ctx, a: &Box, bits: u64) -> Res<Inverse> {
    if a.lo.num.is_zero() && a.hi.num.is_zero() {
        return Ok(Inverse::Zero);
    }
    if contains_zero(ctx, a)? {
        return Ok(Inverse::Unknown);
    }
    let one = int(ctx, 1)?;
    let x = r_divide(ctx, &one, &a.hi)?;
    let y = r_divide(ctx, &one, &a.lo)?;
    let pair = [x, y];
    let lo = min(ctx, &pair)?;
    let hi = max(ctx, &pair)?;
    Ok(Inverse::Box(Bounds {
        lo: down(ctx, &lo, bits)?,
        hi: up(ctx, &hi, bits)?,
    }))
}

fn box_integer_power(ctx: &mut Ctx, a: &Box, n: u64, bits: u64) -> Res<Box> {
    let pw = |ctx: &mut Ctx, r: &Rational| -> Res<Rational> {
        let num = ipow(ctx, &r.num, n)?;
        let den = ipow(ctx, &r.den, n)?;
        rational(ctx, num, den)
    };
    let x = pw(ctx, &a.lo)?;
    let y = pw(ctx, &a.hi)?;
    let pair = [x, y];
    if n.is_multiple_of(2) && contains_zero(ctx, a)? {
        let hi = max(ctx, &pair)?;
        return Ok(Bounds {
            lo: zero(ctx)?,
            hi: up(ctx, &hi, bits)?,
        });
    }
    let lo = min(ctx, &pair)?;
    let hi = max(ctx, &pair)?;
    Ok(Bounds {
        lo: down(ctx, &lo, bits)?,
        hi: up(ctx, &hi, bits)?,
    })
}

/// The −1/e enclosure.
pub fn minus_inverse_e(ctx: &mut Ctx, bits: u64) -> Res<Bounds> {
    let one = int(ctx, 1)?;
    let e = exp_bounds(ctx, &one, bits + 4)?;
    let il = r_divide(ctx, &one, &e.lo)?;
    let lo = r_negate(ctx, &il)?;
    let ih = r_divide(ctx, &one, &e.hi)?;
    let hi = r_negate(ctx, &ih)?;
    Ok(Bounds {
        lo: down(ctx, &lo, bits)?,
        hi: up(ctx, &hi, bits)?,
    })
}

/// Encloses a real number-only expression at working precision `bits`. Boxes are pure facts of (node, precision):
/// kept per store, so repeated questions (and a verifier re-deriving on the same store) reuse them.
pub fn enclose(store: &mut ExpressionStore, id: ExprId, bits: u64) -> Res<Enclosed> {
    if let Some(known) = store.enclosures.get(&(bits, id)) {
        return Ok(Enclosed::Bounds(known.clone()));
    }
    for n in store.postorder(&[id])? {
        if store.enclosures.contains_key(&(bits, n)) {
            continue;
        }
        store.ctx.tick(1)?;
        let node = store.node(n).clone();
        let get = |store: &ExpressionStore, c: &ExprId| store.enclosures[&(bits, *c)].clone();
        let b: Boxed = match &node {
            Node::Number(v) => Ok(point(v)),
            Node::Symbol(name) => return Ok(Enclosed::Unsupported(format!("free symbol {name}"))),
            Node::Constant(c) => {
                if c.name() == "pi" {
                    Ok(pi_bounds(&mut store.ctx, bits)?)
                } else {
                    Err(Enclosed::Unsupported("non-real constant i".into()))
                }
            }
            Node::Algebraic { root, .. } => match root {
                RootOf::Real(r) => {
                    let t = if r.poly.len() == 2 {
                        r.clone()
                    } else {
                        let width = rational(&mut store.ctx, BigInt::ONE, pow2(bits))?;
                        refine_real(&mut store.ctx, r, &width)?
                    };
                    Ok(Bounds { lo: t.lo, hi: t.hi })
                }
                RootOf::Complex(_) => Err(Enclosed::Unsupported("non-real algebraic number".into())),
            },
            Node::Isolated { .. } => isolated_box(store, n, bits)?,
            Node::IsolatedPoint { .. } => {
                let (lo, hi) = crate::core::numeric::krawczyk::refine_point(store, n, bits)?;
                Ok(Bounds { lo, hi })
            }
            Node::Add(args) => {
                let parts: Vec<Box> = args.iter().map(|a| get(store, a)).collect();
                let ctx = &mut store.ctx;
                let mut slo = zero(ctx)?;
                let mut shi = zero(ctx)?;
                for p in &parts {
                    slo = r_add(ctx, &slo, &p.lo)?;
                }
                for p in &parts {
                    shi = r_add(ctx, &shi, &p.hi)?;
                }
                Ok(Bounds {
                    lo: down(ctx, &slo, bits)?,
                    hi: up(ctx, &shi, bits)?,
                })
            }
            Node::Mul(args) => {
                let parts: Vec<Box> = args.iter().map(|a| get(store, a)).collect();
                let mut acc = parts[0].clone();
                for p in &parts[1..] {
                    acc = box_mul(&mut store.ctx, &acc, p, bits)?;
                }
                Ok(acc)
            }
            Node::Pow { base, exponent } => {
                let bb = get(store, base);
                let eb = get(store, exponent);
                power_box(store, &bb, *exponent, &eb, bits)?
            }
            Node::Apply { func, arg } => {
                let ab = get(store, arg);
                apply_box(&mut store.ctx, *func, &ab, bits)?
            }
        };
        match b {
            Ok(b) => {
                store.enclosures.insert((bits, n), b);
            }
            Err(e) => return Ok(e),
        }
    }
    Ok(Enclosed::Bounds(store.enclosures[&(bits, id)].clone()))
}

fn wider(a: &Rational, b: &Rational) -> bool {
    &a.num * &b.den > &b.num * &a.den
}

/// An isolated zero refined until its interval is at most 2^-bits wide: secant guesses tested by exact signs at two
/// dyadic points around the guess (f is strictly monotone on the interval), keeping the narrowest interval found.
fn isolated_box(store: &mut ExpressionStore, id: ExprId, bits: u64) -> Res<Boxed> {
    let Node::Isolated {
        expr,
        lo: node_lo,
        hi: node_hi,
        lo_sign,
    } = store.node(id).clone()
    else {
        return Ok(Err(Enclosed::Unsupported("not an isolated zero".into())));
    };
    let (mut lo, mut hi) = match store.isolated.get(&id) {
        Some(b) => (b.lo.clone(), b.hi.clone()),
        None => (node_lo, node_hi),
    };
    let target = rational(&mut store.ctx, BigInt::ONE, pow2(bits))?;
    let two = int(&mut store.ctx, 2)?;
    let at = |store: &mut ExpressionStore, p: &Rational| -> Res<ExprId> {
        let pn = store.number(p.clone())?;
        let mut map = std::collections::BTreeMap::new();
        map.insert(ISOLATED_VARIABLE.to_string(), pn);
        store.substitute(expr, &map)
    };
    let bits_of = |w: &Rational| (bit_diff(&w.den, &w.num) + 24).max(32);
    // The first of `points` whose exact sign is decided (alternating refinement).
    let decide = |store: &mut ExpressionStore, points: &[Rational]| -> Res<Result<(Rational, i8), Enclosed>> {
        let mut fs = Vec::new();
        for p in points {
            fs.push(at(store, p)?);
        }
        let mut b = 32;
        loop {
            store.ctx.tick(1)?;
            for (i, f) in fs.iter().enumerate() {
                match enclose(store, *f, b)? {
                    e @ (Enclosed::Undefined(_) | Enclosed::Unsupported(_)) => return Ok(Err(e)),
                    Enclosed::Bounds(e) if e.lo.num.is_positive() || e.hi.num.is_negative() => {
                        return Ok(Ok((points[i].clone(), if e.lo.num.is_positive() { 1 } else { -1 })));
                    }
                    _ => {}
                }
            }
            b *= 2;
        }
    };
    let mut step: i64 = 8;
    loop {
        let w = r_subtract(&mut store.ctx, &hi, &lo)?;
        if !wider(&w, &target) {
            break;
        }
        store.ctx.tick(1)?;
        let precision = bits_of(&w);
        // No finer than needed: the test points' gap stays above a quarter of the requested width.
        step = step.min(bits as i64 + 2 - (precision - 24)).max(2);
        let grid_bits = (precision + step + 8) as u64;
        // Secant guess from f at both ends (approximate values suffice: the guess is only a proposal).
        let f_lo = at(store, &lo)?;
        let fl = enclose(store, f_lo, precision as u64)?;
        let f_hi = at(store, &hi)?;
        let fh = enclose(store, f_hi, precision as u64)?;
        let mid = |ctx: &mut Ctx, e: &Enclosed| -> Res<Option<Rational>> {
            Ok(match e {
                Enclosed::Bounds(b) => {
                    let s = r_add(ctx, &b.lo, &b.hi)?;
                    Some(r_divide(ctx, &s, &two)?)
                }
                _ => None,
            })
        };
        let vl = mid(&mut store.ctx, &fl)?;
        let vh = mid(&mut store.ctx, &fh)?;
        let ctx = &mut store.ctx;
        let half_w = r_divide(ctx, &w, &two)?;
        let mut guess = r_add(ctx, &lo, &half_w)?;
        if let (Some(vl), Some(vh)) = (&vl, &vh) {
            let diff = r_subtract(ctx, vl, vh)?;
            if !diff.num.is_zero() {
                let t = r_divide(ctx, vl, &diff)?;
                if t.num.is_positive() && t.num < t.den {
                    let wt = r_multiply(ctx, &w, &t)?;
                    guess = r_add(ctx, &lo, &wt)?;
                }
            }
        }
        let scale = rational(ctx, pow2(step as u64), BigInt::ONE)?;
        let eps = r_divide(ctx, &w, &scale)?;
        let ga = r_subtract(ctx, &guess, &eps)?;
        let a = down(ctx, &ga, grid_bits)?;
        let gb = r_add(ctx, &guess, &eps)?;
        let b = down(ctx, &gb, grid_bits)?;
        let z = zero(ctx)?;
        let inside = |ctx: &mut Ctx, x: &Rational, lo: &Rational, hi: &Rational| -> Res<bool> {
            let l = r_subtract(ctx, x, lo)?;
            let h = r_subtract(ctx, hi, x)?;
            Ok(wider(&l, &z) && wider(&h, &z))
        };
        let ba = r_subtract(ctx, &b, &a)?;
        if !inside(ctx, &a, &lo, &hi)? || !inside(ctx, &b, &lo, &hi)? || !wider(&ba, &z) {
            // Degenerate guess: plain trisection.
            let three = int(ctx, 3)?;
            let third = r_divide(ctx, &w, &three)?;
            let p1 = r_add(ctx, &lo, &third)?;
            let p1 = down(ctx, &p1, grid_bits)?;
            let p2 = r_subtract(ctx, &hi, &third)?;
            let p2 = down(ctx, &p2, grid_bits)?;
            match decide(store, &[p1, p2])? {
                Err(e) => return Ok(Err(e)),
                Ok((p, sign)) => {
                    if sign == lo_sign {
                        lo = p
                    } else {
                        hi = p
                    }
                }
            }
            step = 8;
            continue;
        }
        let (first, sign) = match decide(store, &[a.clone(), b.clone()])? {
            Err(e) => return Ok(Err(e)),
            Ok(r) => r,
        };
        if sign == lo_sign {
            lo = first.clone();
        } else {
            hi = first.clone();
        }
        // The other test point (or the middle of what is left, whichever decides first) completes the bracket.
        let other = if first == a { b } else { a };
        if inside(&mut store.ctx, &other, &lo, &hi)? {
            let s = r_add(&mut store.ctx, &lo, &hi)?;
            let m = r_divide(&mut store.ctx, &s, &two)?;
            let m = down(&mut store.ctx, &m, grid_bits)?;
            match decide(store, &[other, m])? {
                Err(e) => return Ok(Err(e)),
                Ok((p, sign)) => {
                    if sign == lo_sign {
                        lo = p
                    } else {
                        hi = p
                    }
                }
            }
        }
        let ctx = &mut store.ctx;
        let span = r_subtract(ctx, &hi, &lo)?;
        let factor = rational(ctx, pow2(step.min(60) as u64), BigInt::ONE)?;
        let grown = r_multiply(ctx, &span, &factor)?;
        let shrunk = !wider(&grown, &w);
        step = if shrunk { (step * 2).min(4096) } else { 8 };
    }
    store.isolated.insert(
        id,
        Bounds {
            lo: lo.clone(),
            hi: hi.clone(),
        },
    );
    Ok(Ok(Bounds { lo, hi }))
}

fn power_box(store: &mut ExpressionStore, base: &Box, exponent_id: ExprId, exponent: &Box, bits: u64) -> Res<Boxed> {
    let e = store.number_value(exponent_id).cloned();
    if let Some(e) = &e
        && e.den.is_one()
    {
        let Some(n) = e.num.to_i64().filter(|n| n.unsigned_abs() <= 9_007_199_254_740_991) else {
            return Ok(Err(Enclosed::Unsupported("exponent beyond enclosure".into())));
        };
        let ctx = &mut store.ctx;
        if n >= 0 {
            if n == 0 && base.lo.num.is_zero() && base.hi.num.is_zero() {
                return Ok(Err(Enclosed::Undefined("0^0".into())));
            }
            if n == 0 {
                return Ok(if contains_zero(ctx, base)? {
                    Err(Enclosed::Unknown)
                } else {
                    Ok(point(&int(ctx, 1)?))
                });
            }
            return Ok(Ok(box_integer_power(ctx, base, n as u64, bits)?));
        }
        return Ok(match box_inverse(ctx, base, bits)? {
            Inverse::Zero => Err(Enclosed::Undefined("negative power of zero".into())),
            Inverse::Unknown => Err(Enclosed::Unknown),
            Inverse::Box(inv) => Ok(box_integer_power(ctx, &inv, n.unsigned_abs(), bits)?),
        });
    }
    if let Some(e) = &e
        && e.den <= BigInt::from(ROOT_CROSSOVER)
    {
        // Rational exponent p/q: real q-th root (odd q allows a negative base), then the integer power p.
        let (Some(q), Some(p)) = (
            e.den.to_i64(),
            e.num.to_i64().filter(|p| p.unsigned_abs() <= 9_007_199_254_740_991),
        ) else {
            return Ok(Err(Enclosed::Unsupported("exponent beyond enclosure".into())));
        };
        let ctx = &mut store.ctx;
        if contains_zero(ctx, base)? && !(base.lo.num.is_zero() && base.hi.num.is_zero()) {
            return Ok(Err(Enclosed::Unknown));
        }
        let negative = base.hi.num.is_negative();
        if negative && q % 2 == 0 {
            return Ok(Err(Enclosed::Undefined("even root of a negative number".into())));
        }
        let abs = if negative { neg_bounds(ctx, base)? } else { base.clone() };
        let lo = root_bounds(ctx, &abs.lo, q as u64, bits)?;
        let hi = root_bounds(ctx, &abs.hi, q as u64, bits)?;
        let root = if negative {
            Bounds {
                lo: r_negate(ctx, &hi.hi)?,
                hi: r_negate(ctx, &lo.lo)?,
            }
        } else {
            Bounds { lo: lo.lo, hi: hi.hi }
        };
        let pid = store.integer(p)?;
        let pr = int(&mut store.ctx, p)?;
        return power_box(store, &root, pid, &point(&pr), bits);
    }
    if let Some(e) = &e
        && base.hi.num.is_negative()
    {
        // Large odd denominator, negative base: −|b|^{p/q}·(−1)^p through exp/log.
        if e.den.is_even() {
            return Ok(Err(Enclosed::Undefined("even root of a negative number".into())));
        }
        let abs = neg_bounds(&mut store.ctx, base)?;
        let mag = match power_box(store, &abs, exponent_id, exponent, bits)? {
            Ok(m) => m,
            Err(x) => return Ok(Err(x)),
        };
        return Ok(Ok(if e.num.is_even() {
            mag
        } else {
            neg_bounds(&mut store.ctx, &mag)?
        }));
    }
    // General exponent: base > 0, b^x = exp(x·log b).
    let ctx = &mut store.ctx;
    let z = zero(ctx)?;
    if !lt(ctx, &z, &base.lo)? {
        return Ok(if contains_zero(ctx, base)? {
            Err(Enclosed::Unknown)
        } else {
            Err(Enclosed::Unsupported(
                "non-positive base with a non-rational exponent".into(),
            ))
        });
    }
    let log_box = Bounds {
        lo: log_bounds(ctx, &base.lo, bits)?.lo,
        hi: log_bounds(ctx, &base.hi, bits)?.hi,
    };
    let product = box_mul(ctx, &log_box, exponent, bits)?;
    Ok(Ok(Bounds {
        lo: exp_bounds(ctx, &product.lo, bits)?.lo,
        hi: exp_bounds(ctx, &product.hi, bits)?.hi,
    }))
}

fn apply_box(ctx: &mut Ctx, f: Func, a: &Box, bits: u64) -> Res<Boxed> {
    let z = zero(ctx)?;
    Ok(match f {
        Func::Exp => Ok(Bounds {
            lo: exp_bounds(ctx, &a.lo, bits)?.lo,
            hi: exp_bounds(ctx, &a.hi, bits)?.hi,
        }),
        Func::Log => {
            if le(ctx, &a.hi, &z)? {
                return Ok(Err(Enclosed::Undefined("log of a non-positive number".into())));
            }
            if le(ctx, &a.lo, &z)? {
                return Ok(Err(Enclosed::Unknown));
            }
            Ok(Bounds {
                lo: log_bounds(ctx, &a.lo, bits)?.lo,
                hi: log_bounds(ctx, &a.hi, bits)?.hi,
            })
        }
        Func::Abs => {
            if contains_zero(ctx, a)? {
                let pair = [r_abs(ctx, &a.lo)?, r_abs(ctx, &a.hi)?];
                Ok(Bounds {
                    lo: z,
                    hi: max(ctx, &pair)?,
                })
            } else {
                let pair = [r_abs(ctx, &a.lo)?, r_abs(ctx, &a.hi)?];
                Ok(Bounds {
                    lo: min(ctx, &pair)?,
                    hi: max(ctx, &pair)?,
                })
            }
        }
        Func::Lambertw | Func::Lambertwm1 => {
            let threshold = minus_inverse_e(ctx, bits)?;
            if lt(ctx, &a.hi, &threshold.lo)? {
                return Ok(Err(Enclosed::Undefined("Lambert W below −1/e".into())));
            }
            if f == Func::Lambertwm1 && le(ctx, &z, &a.lo)? {
                return Ok(Err(Enclosed::Undefined("W₋₁ needs a negative argument".into())));
            }
            if lt(ctx, &a.lo, &threshold.hi)? {
                return Ok(Err(Enclosed::Unknown));
            }
            if f == Func::Lambertw {
                return Ok(Ok(Bounds {
                    lo: lambert_bounds(ctx, &a.lo, 0, bits)?.lo,
                    hi: lambert_bounds(ctx, &a.hi, 0, bits)?.hi,
                }));
            }
            if le(ctx, &z, &a.hi)? {
                return Ok(Err(Enclosed::Unknown));
            }
            Ok(Bounds {
                lo: lambert_bounds(ctx, &a.hi, -1, bits)?.lo,
                hi: lambert_bounds(ctx, &a.lo, -1, bits)?.hi,
            })
        }
        _ => return trig_box(ctx, f, a, bits),
    })
}

#[cfg(test)]
mod tests;
