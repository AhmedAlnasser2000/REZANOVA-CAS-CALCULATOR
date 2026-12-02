//! Exact coefficient domains and dense univariate polynomials (port of `algebra/domain.ts` and
//! `algebra/polynomial.ts`). A polynomial is its ascending coefficient vector with no trailing zeros (zero is
//! empty). Products of ℤ[x] and ℚ[x] polynomials with at least four coefficients each go through Kronecker
//! substitution, exactly as in TypeScript; shorter ones use the schoolbook method. (TypeScript's Karatsuba branch
//! needs at least 24 coefficients on both sides and so is never reached for ℤ or ℚ.)

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, EqError, Res, demand};
use crate::integer::{iadd, iexact, igcd, imul, isub};
use crate::rational::{
    Rational, r_add, r_divide, r_equal, r_from_integer, r_inverse, r_is_zero, r_multiply, r_negate, r_subtract,
    rational,
};

/// Below this many coefficients on either side, products are schoolbook (TypeScript's crossover).
const KRONECKER_THRESHOLD: usize = 4;

/// An exact coefficient domain of characteristic zero.
pub trait Domain {
    /// Element type.
    type E: Clone + PartialEq + std::fmt::Debug;
    /// Whether the domain is a field.
    const IS_FIELD: bool;
    /// Zero.
    fn zero() -> Self::E;
    /// Charges the membership check TypeScript performs.
    fn assert(ctx: &mut Ctx, a: &Self::E) -> Res<()>;
    /// An integer as an element.
    fn from_int(ctx: &mut Ctx, n: &BigInt) -> Res<Self::E>;
    /// Zero test.
    fn is_zero(ctx: &mut Ctx, a: &Self::E) -> Res<bool>;
    /// Equality.
    fn equal(ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<bool>;
    /// `a + b`.
    fn add(ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<Self::E>;
    /// `a − b`.
    fn sub(ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<Self::E>;
    /// `−a`.
    fn neg(ctx: &mut Ctx, a: &Self::E) -> Res<Self::E>;
    /// `a · b`.
    fn mul(ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<Self::E>;
    /// Exact quotient (`NonexactDivision` when it does not divide).
    fn exact_div(ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<Self::E>;
    /// Multiplicative inverse (fields only).
    fn inverse(ctx: &mut Ctx, a: &Self::E) -> Res<Self::E>;
    /// Raw product of coefficient vectors (may carry trailing zeros).
    fn multiply_arrays(ctx: &mut Ctx, a: &[Self::E], b: &[Self::E]) -> Res<Vec<Self::E>>;
}

/// The integers.
pub struct ZZ;
/// The rationals.
pub struct QQ;

impl Domain for ZZ {
    type E = BigInt;
    const IS_FIELD: bool = false;
    fn zero() -> BigInt {
        BigInt::ZERO
    }
    fn assert(ctx: &mut Ctx, _: &BigInt) -> Res<()> {
        ctx.tick(1)
    }
    fn from_int(ctx: &mut Ctx, n: &BigInt) -> Res<BigInt> {
        ctx.tick(1)?;
        Ok(n.clone())
    }
    fn is_zero(ctx: &mut Ctx, a: &BigInt) -> Res<bool> {
        ctx.tick(1)?;
        Ok(a.is_zero())
    }
    fn equal(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<bool> {
        ctx.tick(1)?;
        Ok(a == b)
    }
    fn add(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
        iadd(ctx, a, b)
    }
    fn sub(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
        isub(ctx, a, b)
    }
    fn neg(ctx: &mut Ctx, a: &BigInt) -> Res<BigInt> {
        ctx.tick(1)?;
        Ok(-a)
    }
    fn mul(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
        imul(ctx, a, b)
    }
    fn exact_div(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
        iexact(ctx, a, b)
    }
    fn inverse(_: &mut Ctx, _: &BigInt) -> Res<BigInt> {
        Err(EqError {
            code: Code::DomainMismatch,
            reason: "the integers are not a field",
        })
    }
    fn multiply_arrays(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt]) -> Res<Vec<BigInt>> {
        if a.is_empty() || b.is_empty() {
            return Ok(Vec::new());
        }
        if a.len().min(b.len()) >= KRONECKER_THRESHOLD {
            return kronecker(ctx, a, b);
        }
        schoolbook::<ZZ>(ctx, a, b)
    }
}

impl Domain for QQ {
    type E = Rational;
    const IS_FIELD: bool = true;
    fn zero() -> Rational {
        Rational::integer(BigInt::ZERO)
    }
    fn assert(ctx: &mut Ctx, _: &Rational) -> Res<()> {
        ctx.tick(1)
    }
    fn from_int(ctx: &mut Ctx, n: &BigInt) -> Res<Rational> {
        r_from_integer(ctx, n)
    }
    fn is_zero(ctx: &mut Ctx, a: &Rational) -> Res<bool> {
        r_is_zero(ctx, a)
    }
    fn equal(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<bool> {
        r_equal(ctx, a, b)
    }
    fn add(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
        r_add(ctx, a, b)
    }
    fn sub(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
        r_subtract(ctx, a, b)
    }
    fn neg(ctx: &mut Ctx, a: &Rational) -> Res<Rational> {
        r_negate(ctx, a)
    }
    fn mul(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
        r_multiply(ctx, a, b)
    }
    fn exact_div(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
        r_divide(ctx, a, b)
    }
    fn inverse(ctx: &mut Ctx, a: &Rational) -> Res<Rational> {
        r_inverse(ctx, a)
    }
    fn multiply_arrays(ctx: &mut Ctx, a: &[Rational], b: &[Rational]) -> Res<Vec<Rational>> {
        if a.is_empty() || b.is_empty() {
            return Ok(Vec::new());
        }
        if a.len().min(b.len()) >= KRONECKER_THRESHOLD {
            return rational_kronecker(ctx, a, b);
        }
        schoolbook::<QQ>(ctx, a, b)
    }
}

fn schoolbook<D: Domain>(ctx: &mut Ctx, a: &[D::E], b: &[D::E]) -> Res<Vec<D::E>> {
    let n = a.len() + b.len() - 1;
    ctx.allocate(n as u64)?;
    let zero = D::from_int(ctx, &BigInt::ZERO)?;
    let mut out = vec![zero; n];
    for i in 0..a.len() {
        if D::is_zero(ctx, &a[i])? {
            continue;
        }
        for j in 0..b.len() {
            let p = D::mul(ctx, &a[i], &b[j])?;
            out[i + j] = D::add(ctx, &out[i + j], &p)?;
        }
    }
    Ok(out)
}

/// Integer products by Kronecker substitution: pack each polynomial into one integer at `2^K` per slot, multiply
/// once, and unpack signed digits (every product coefficient is below `2^(K−2)` in absolute value, so each
/// slot's digit in `(−2^(K−1), 2^(K−1))` is unique; the final remainder must be zero).
fn kronecker(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt]) -> Res<Vec<BigInt>> {
    let n = a.len() + b.len() - 1;
    let top = |v: &[BigInt]| v.iter().map(|c| c.abs()).max().unwrap_or(BigInt::ZERO);
    let (ma, mb) = (top(a), top(b));
    if ma.is_zero() || mb.is_zero() {
        return Ok(vec![BigInt::ZERO; n]);
    }
    let prod = imul(ctx, &ma, &mb)?;
    let bound = imul(ctx, &prod, &BigInt::from(a.len().min(b.len()) as u64))?;
    let k = bound.bit_len() + 2;
    let pack = |ctx: &mut Ctx, v: &[BigInt]| -> Res<BigInt> {
        let mut acc = BigInt::ZERO;
        for c in v.iter().rev() {
            ctx.tick(1)?;
            acc = &acc.shl(k) + c;
        }
        Ok(acc)
    };
    let pa = pack(ctx, a)?;
    let pb = pack(ctx, b)?;
    let mut p = imul(ctx, &pa, &pb)?;
    ctx.allocate(n as u64)?;
    let half = BigInt::ONE.shl(k - 1);
    let full = BigInt::ONE.shl(k);
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        ctx.tick(1)?;
        // The low K bits of P (two's complement), as a signed digit.
        let high = p.shr_floor(k);
        let mut r = &p - &high.shl(k);
        if r >= half {
            r = &r - &full;
        }
        p = (&p - &r).shr_floor(k);
        out.push(r);
    }
    demand(p.is_zero(), Code::VerificationFailed, "Kronecker unpacking")?;
    Ok(out)
}

/// ℚ[x] products: `a = A/la`, `b = B/lb` with integer `A`, `B`, so `a·b = (A·B)/(la·lb)`.
fn rational_kronecker(ctx: &mut Ctx, a: &[Rational], b: &[Rational]) -> Res<Vec<Rational>> {
    fn scale(ctx: &mut Ctx, v: &[Rational]) -> Res<(BigInt, Vec<BigInt>)> {
        let mut l = BigInt::ONE;
        for c in v {
            if !c.den.is_one() {
                let g = igcd(ctx, &l, &c.den)?;
                let q = iexact(ctx, &l, &g)?;
                l = imul(ctx, &q, &c.den)?;
            }
        }
        let mut ints = Vec::with_capacity(v.len());
        for c in v {
            ints.push(if c.den == l {
                c.num.clone()
            } else {
                let m = iexact(ctx, &l, &c.den)?;
                imul(ctx, &c.num, &m)?
            });
        }
        Ok((l, ints))
    }
    let (la, ia) = scale(ctx, a)?;
    let (lb, ib) = scale(ctx, b)?;
    let den = imul(ctx, &la, &lb)?;
    let mut out = Vec::new();
    for c in kronecker(ctx, &ia, &ib)? {
        out.push(if den.is_one() {
            r_from_integer(ctx, &c)?
        } else {
            rational(ctx, c, den.clone())?
        });
    }
    Ok(out)
}

/// A polynomial from coefficients: charged, checked, trailing zeros removed.
pub fn make<D: Domain>(ctx: &mut Ctx, mut coefficients: Vec<D::E>) -> Res<Vec<D::E>> {
    ctx.allocate(coefficients.len() as u64 + 1)?;
    for c in &coefficients {
        D::assert(ctx, c)?;
    }
    while let Some(last) = coefficients.last() {
        if D::is_zero(ctx, last)? {
            coefficients.pop();
        } else {
            break;
        }
    }
    Ok(coefficients)
}

/// Degree (−1 for zero).
pub fn degree<E>(a: &[E]) -> isize {
    a.len() as isize - 1
}

/// The leading coefficient of a nonzero polynomial.
pub fn leading<E: Clone>(a: &[E]) -> Res<E> {
    demand(
        !a.is_empty(),
        Code::InvalidInput,
        "zero polynomial has no leading coefficient",
    )?;
    Ok(a[a.len() - 1].clone())
}

/// Equality.
pub fn equal<D: Domain>(ctx: &mut Ctx, a: &[D::E], b: &[D::E]) -> Res<bool> {
    ctx.tick(2)?;
    if a.len() != b.len() {
        return Ok(false);
    }
    for (x, y) in a.iter().zip(b) {
        if !D::equal(ctx, x, y)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `a + b`.
pub fn add<D: Domain>(ctx: &mut Ctx, a: &[D::E], b: &[D::E]) -> Res<Vec<D::E>> {
    ctx.tick(2)?;
    let n = a.len().max(b.len());
    ctx.allocate(n as u64)?;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        out.push(if i >= a.len() {
            b[i].clone()
        } else if i >= b.len() {
            a[i].clone()
        } else {
            D::add(ctx, &a[i], &b[i])?
        });
    }
    make::<D>(ctx, out)
}

/// `a − b`.
pub fn sub<D: Domain>(ctx: &mut Ctx, a: &[D::E], b: &[D::E]) -> Res<Vec<D::E>> {
    ctx.tick(2)?;
    let n = a.len().max(b.len());
    ctx.allocate(n as u64)?;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        out.push(if i >= a.len() {
            D::neg(ctx, &b[i])?
        } else if i >= b.len() {
            a[i].clone()
        } else {
            D::sub(ctx, &a[i], &b[i])?
        });
    }
    make::<D>(ctx, out)
}

/// `−a`.
pub fn neg<D: Domain>(ctx: &mut Ctx, a: &[D::E]) -> Res<Vec<D::E>> {
    ctx.tick(1)?;
    let mut out = Vec::with_capacity(a.len());
    for c in a {
        out.push(D::neg(ctx, c)?);
    }
    make::<D>(ctx, out)
}

/// `a · c` for a scalar `c`.
pub fn scale<D: Domain>(ctx: &mut Ctx, a: &[D::E], c: &D::E) -> Res<Vec<D::E>> {
    ctx.tick(1)?;
    D::assert(ctx, c)?;
    let mut out = Vec::with_capacity(a.len());
    for v in a {
        out.push(D::mul(ctx, v, c)?);
    }
    make::<D>(ctx, out)
}

/// Exact division of every coefficient by a scalar.
pub fn divide_scalar<D: Domain>(ctx: &mut Ctx, a: &[D::E], c: &D::E) -> Res<Vec<D::E>> {
    ctx.tick(1)?;
    D::assert(ctx, c)?;
    let mut out = Vec::with_capacity(a.len());
    for v in a {
        out.push(D::exact_div(ctx, v, c)?);
    }
    make::<D>(ctx, out)
}

/// `a · b`.
pub fn mul<D: Domain>(ctx: &mut Ctx, a: &[D::E], b: &[D::E]) -> Res<Vec<D::E>> {
    ctx.tick(2)?;
    let raw = D::multiply_arrays(ctx, a, b)?;
    make::<D>(ctx, raw)
}

/// `a^e`.
pub fn power<D: Domain>(ctx: &mut Ctx, a: &[D::E], e: u64) -> Res<Vec<D::E>> {
    let one = D::from_int(ctx, &BigInt::ONE)?;
    let mut result = make::<D>(ctx, vec![one])?;
    let mut base = a.to_vec();
    let mut e = e;
    while e > 0 {
        ctx.tick(1)?;
        if e % 2 == 1 {
            result = mul::<D>(ctx, &result, &base)?;
        }
        e /= 2;
        if e > 0 {
            base = mul::<D>(ctx, &base, &base)?;
        }
    }
    Ok(result)
}

/// `c·x^k`.
pub fn monomial<D: Domain>(ctx: &mut Ctx, c: D::E, k: usize) -> Res<Vec<D::E>> {
    ctx.allocate(k as u64 + 1)?;
    let zero = D::from_int(ctx, &BigInt::ZERO)?;
    let mut out = vec![zero; k + 1];
    out[k] = c;
    make::<D>(ctx, out)
}

/// The derivative.
pub fn derivative<D: Domain>(ctx: &mut Ctx, a: &[D::E]) -> Res<Vec<D::E>> {
    ctx.tick(1)?;
    let mut out = Vec::with_capacity(a.len().saturating_sub(1));
    for (i, c) in a.iter().enumerate().skip(1) {
        let k = D::from_int(ctx, &BigInt::from(i as u64))?;
        out.push(D::mul(ctx, c, &k)?);
    }
    make::<D>(ctx, out)
}
