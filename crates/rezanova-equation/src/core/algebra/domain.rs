//! Exact coefficient domains (port of `algebra/domain.ts`): the integers and the rationals, each with the checks and
//! charges TypeScript's `ZZ` and `QQ` make. Products of coefficient vectors dispatch as `multiplyArrays` does
//! (`polynomial.rs`).

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{iadd, iexact, imul, isub};
use crate::core::algebra::polynomial::{KRONECKER_THRESHOLD, kronecker, rational_kronecker, schoolbook};
use crate::core::algebra::rational::{
    Rational, r_add, r_divide, r_equal, r_from_integer, r_inverse, r_is_zero, r_multiply, r_negate, r_subtract,
};
use crate::core::execution::{Code, Ctx, EqError, Res};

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
