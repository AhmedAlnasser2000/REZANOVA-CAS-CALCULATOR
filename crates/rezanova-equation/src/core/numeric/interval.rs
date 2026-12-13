// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Closed rational intervals for the systems solver (port of `core/numeric/interval.ts`, W0C-1 PORT4). Every
//! operation rounds outward to a multiple of 2^−bits, so the result always contains the exact one; boxes are vectors
//! of intervals. Floating point appears only in [`approximate_inverse`], whose result is converted exactly to dyadic
//! rationals: it is a preconditioner, and the proofs that use it (the Krawczyk inclusion) hold for any matrix.
//!
//! Every store and context call is made in TypeScript's order, so work counts match.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{
    Rational, r_add, r_compare, r_divide, r_multiply, r_negate, r_subtract, rational,
};
use crate::core::composition::range::{XRange, round_down, round_up};
use crate::core::execution::{Code, Ctx, EqError, Res};
use crate::core::float::number_of;

/// A closed rational interval.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Iv {
    /// Lower end.
    pub lo: Rational,
    /// Upper end.
    pub hi: Rational,
}

/// The one-point interval.
pub fn point(q: &Rational) -> Iv {
    Iv {
        lo: q.clone(),
        hi: q.clone(),
    }
}

fn int(ctx: &mut Ctx, n: i64) -> Res<Rational> {
    rational(ctx, BigInt::from(n), BigInt::ONE)
}

/// `a + b`, rounded outward.
pub fn iv_add(ctx: &mut Ctx, a: &Iv, b: &Iv, bits: u64) -> Res<Iv> {
    let l = r_add(ctx, &a.lo, &b.lo)?;
    let lo = round_down(ctx, &l, bits)?;
    let h = r_add(ctx, &a.hi, &b.hi)?;
    Ok(Iv {
        lo,
        hi: round_up(ctx, &h, bits)?,
    })
}

/// `a − b`, rounded outward.
pub fn iv_sub(ctx: &mut Ctx, a: &Iv, b: &Iv, bits: u64) -> Res<Iv> {
    let l = r_subtract(ctx, &a.lo, &b.hi)?;
    let lo = round_down(ctx, &l, bits)?;
    let h = r_subtract(ctx, &a.hi, &b.lo)?;
    Ok(Iv {
        lo,
        hi: round_up(ctx, &h, bits)?,
    })
}

/// `a·b`, rounded outward.
pub fn iv_mul(ctx: &mut Ctx, a: &Iv, b: &Iv, bits: u64) -> Res<Iv> {
    let p = [
        r_multiply(ctx, &a.lo, &b.lo)?,
        r_multiply(ctx, &a.lo, &b.hi)?,
        r_multiply(ctx, &a.hi, &b.lo)?,
        r_multiply(ctx, &a.hi, &b.hi)?,
    ];
    // TypeScript's reduce: the running pick against each later product.
    let mut min = 0;
    for i in 1..4 {
        if r_compare(ctx, &p[i], &p[min])? == Ordering::Less {
            min = i;
        }
    }
    let mut max = 0;
    for i in 1..4 {
        if r_compare(ctx, &p[i], &p[max])? == Ordering::Greater {
            max = i;
        }
    }
    let lo = round_down(ctx, &p[min], bits)?;
    Ok(Iv {
        lo,
        hi: round_up(ctx, &p[max], bits)?,
    })
}

/// The midpoint.
pub fn iv_mid(ctx: &mut Ctx, a: &Iv) -> Res<Rational> {
    let s = r_add(ctx, &a.lo, &a.hi)?;
    let two = int(ctx, 2)?;
    r_divide(ctx, &s, &two)
}

/// The width.
pub fn iv_width(ctx: &mut Ctx, a: &Iv) -> Res<Rational> {
    r_subtract(ctx, &a.hi, &a.lo)
}

/// Whether `a` lies strictly inside `b`.
pub fn strictly_inside(ctx: &mut Ctx, a: &Iv, b: &Iv) -> Res<bool> {
    Ok(r_compare(ctx, &b.lo, &a.lo)? == Ordering::Less && r_compare(ctx, &a.hi, &b.hi)? == Ordering::Less)
}

/// The intersection, or `None` when empty.
pub fn iv_intersect(ctx: &mut Ctx, a: &Iv, b: &Iv) -> Res<Option<Iv>> {
    let l = if r_compare(ctx, &a.lo, &b.lo)? != Ordering::Less {
        &a.lo
    } else {
        &b.lo
    };
    let h = if r_compare(ctx, &a.hi, &b.hi)? != Ordering::Greater {
        &a.hi
    } else {
        &b.hi
    };
    Ok((r_compare(ctx, l, h)? != Ordering::Greater).then(|| Iv {
        lo: l.clone(),
        hi: h.clone(),
    }))
}

/// The hull.
pub fn iv_hull(ctx: &mut Ctx, a: &Iv, b: &Iv) -> Res<Iv> {
    let lo = if r_compare(ctx, &a.lo, &b.lo)? != Ordering::Greater {
        &a.lo
    } else {
        &b.lo
    };
    let hi = if r_compare(ctx, &a.hi, &b.hi)? != Ordering::Less {
        &a.hi
    } else {
        &b.hi
    };
    Ok(Iv {
        lo: lo.clone(),
        hi: hi.clone(),
    })
}

/// Whether the interval holds 0.
pub fn iv_contains_zero(a: &Iv) -> bool {
    !a.lo.num.is_positive() && !a.hi.num.is_negative()
}

/// A bounded range as a closed interval (`None` when unbounded).
pub fn from_range(r: &XRange) -> Option<Iv> {
    match (&r.lo, &r.hi) {
        (Some(lo), Some(hi)) => Some(Iv {
            lo: lo.clone(),
            hi: hi.clone(),
        }),
        _ => None,
    }
}

/// The interval as a closed range.
pub fn to_range(a: &Iv) -> XRange {
    XRange {
        lo: Some(a.lo.clone()),
        hi: Some(a.hi.clone()),
        lo_open: false,
        hi_open: false,
    }
}

/// The exact rational value of a finite double (`fromDouble`): n/2^e with the least e, as TypeScript builds it.
pub fn from_double(ctx: &mut Ctx, v: f64) -> Res<Rational> {
    if !v.is_finite() {
        return Err(EqError {
            code: Code::InvalidInput,
            reason: "not a finite double",
        });
    }
    if v == 0.0 {
        return int(ctx, 0);
    }
    let m = BigInt::from_f64(v.abs().trunc()).filter(|_| v.abs().fract() == 0.0);
    if let Some(n) = m {
        let n = if v < 0.0 { -n } else { n };
        return rational(ctx, n, BigInt::ONE);
    }
    // |v|·2^e is an integer for the least e > 0: the odd mantissa over its power of two.
    let bits = v.abs().to_bits();
    let exp_field = ((bits >> 52) & 0x7FF) as i64;
    let frac = bits & ((1 << 52) - 1);
    let (mant, ex) = if exp_field == 0 {
        (frac, -1074)
    } else {
        (frac | (1 << 52), exp_field - 1075)
    };
    let tz = mant.trailing_zeros() as i64;
    let (mant, ex) = (mant >> tz, ex + tz);
    let n = BigInt::from(mant);
    let n = if v < 0.0 { -n } else { n };
    rational(ctx, n, BigInt::ONE.shl((-ex) as u64))
}

/// A double near a rational (`toDouble`; an approximation only: it guides, never proves).
pub fn to_double(q: &Rational) -> f64 {
    let size = if q.num.abs() > q.den {
        q.num.abs()
    } else {
        q.den.clone()
    };
    let shift = size.bit_len().saturating_sub(1000);
    number_of(&q.num.shr_floor(shift)) / number_of(&q.den.shr_floor(shift))
}

/// An approximate inverse by Gauss–Jordan elimination with partial pivoting, or `None` when (nearly) singular.
pub fn approximate_inverse(m: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let n = m.len();
    let mut a: Vec<Vec<f64>> = m
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let mut r = row.clone();
            r.extend((0..n).map(|j| if i == j { 1.0 } else { 0.0 }));
            r
        })
        .collect();
    for c in 0..n {
        let mut p = c;
        for r in c + 1..n {
            if a[r][c].abs() > a[p][c].abs() {
                p = r;
            }
        }
        // NaN fails too, as in TypeScript's `!(|a| > 0)`.
        if a[p][c].abs().partial_cmp(&0.0) != Some(Ordering::Greater) || !a[p][c].is_finite() {
            return None;
        }
        a.swap(c, p);
        let pivot = a[c][c];
        for v in a[c].iter_mut() {
            *v /= pivot;
        }
        for r in 0..n {
            if r == c || a[r][c] == 0.0 {
                continue;
            }
            let k = a[r][c];
            for j in 0..2 * n {
                let v = k * a[c][j];
                a[r][j] -= v;
            }
        }
    }
    let inv: Vec<Vec<f64>> = a.into_iter().map(|row| row[n..].to_vec()).collect();
    inv.iter().all(|row| row.iter().all(|v| v.is_finite())).then_some(inv)
}

/// A rational matrix times an interval vector.
pub fn mat_vec(ctx: &mut Ctx, m: &[Vec<Rational>], v: &[Iv], bits: u64) -> Res<Vec<Iv>> {
    let mut out = Vec::with_capacity(m.len());
    for row in m {
        let zero = int(ctx, 0)?;
        let mut acc = point(&zero);
        for (j, c) in row.iter().enumerate() {
            let p = iv_mul(ctx, &point(c), &v[j], bits)?;
            acc = iv_add(ctx, &acc, &p, bits)?;
        }
        out.push(acc);
    }
    Ok(out)
}

/// I − Y·J for a rational Y and an interval J.
#[allow(clippy::needless_range_loop)] // Y's rows meet J's columns by index, as in TypeScript.
pub fn identity_minus(ctx: &mut Ctx, y: &[Vec<Rational>], j: &[Vec<Iv>], bits: u64) -> Res<Vec<Vec<Iv>>> {
    let n = y.len();
    let zero_q = int(ctx, 0)?;
    let zero = point(&zero_q);
    let mut out = Vec::with_capacity(n);
    for (r, row) in y.iter().enumerate() {
        let mut cells = Vec::with_capacity(n);
        for c in 0..n {
            let mut product = zero.clone();
            for (k, yk) in row.iter().enumerate() {
                let p = iv_mul(ctx, &point(yk), &j[k][c], bits)?;
                product = iv_add(ctx, &product, &p, bits)?;
            }
            let d = int(ctx, i64::from(r == c))?;
            cells.push(iv_sub(ctx, &point(&d), &product, bits)?);
        }
        out.push(cells);
    }
    Ok(out)
}

/// An interval matrix times an interval vector.
pub fn iv_mat_vec(ctx: &mut Ctx, m: &[Vec<Iv>], v: &[Iv], bits: u64) -> Res<Vec<Iv>> {
    let mut out = Vec::with_capacity(m.len());
    for row in m {
        let zero = int(ctx, 0)?;
        let mut acc = point(&zero);
        for (j, c) in row.iter().enumerate() {
            let p = iv_mul(ctx, c, &v[j], bits)?;
            acc = iv_add(ctx, &acc, &p, bits)?;
        }
        out.push(acc);
    }
    Ok(out)
}

/// `−a`.
pub fn iv_negate(ctx: &mut Ctx, a: &Iv) -> Res<Iv> {
    let lo = r_negate(ctx, &a.hi)?;
    Ok(Iv {
        lo,
        hi: r_negate(ctx, &a.lo)?,
    })
}
