// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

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
    #[cfg_attr(feature = "profile", track_caller)]
    fn assert(ctx: &mut Ctx, a: &Self::E) -> Res<()>;
    /// An integer as an element.
    #[cfg_attr(feature = "profile", track_caller)]
    fn from_int(ctx: &mut Ctx, n: &BigInt) -> Res<Self::E>;
    /// Zero test.
    #[cfg_attr(feature = "profile", track_caller)]
    fn is_zero(ctx: &mut Ctx, a: &Self::E) -> Res<bool>;
    /// Equality.
    #[cfg_attr(feature = "profile", track_caller)]
    fn equal(ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<bool>;
    /// `a + b`.
    #[cfg_attr(feature = "profile", track_caller)]
    fn add(ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<Self::E>;
    /// `a − b`.
    #[cfg_attr(feature = "profile", track_caller)]
    fn sub(ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<Self::E>;
    /// `−a`.
    #[cfg_attr(feature = "profile", track_caller)]
    fn neg(ctx: &mut Ctx, a: &Self::E) -> Res<Self::E>;
    /// `a · b`.
    #[cfg_attr(feature = "profile", track_caller)]
    fn mul(ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<Self::E>;
    /// Exact quotient (`NonexactDivision` when it does not divide).
    #[cfg_attr(feature = "profile", track_caller)]
    fn exact_div(ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<Self::E>;
    /// Multiplicative inverse (fields only).
    #[cfg_attr(feature = "profile", track_caller)]
    fn inverse(ctx: &mut Ctx, a: &Self::E) -> Res<Self::E>;
    /// Raw product of coefficient vectors (may carry trailing zeros).
    #[cfg_attr(feature = "profile", track_caller)]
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
    #[cfg_attr(feature = "profile", track_caller)]
    fn assert(ctx: &mut Ctx, _: &BigInt) -> Res<()> {
        ctx.tick(1)
    }
    #[cfg_attr(feature = "profile", track_caller)]
    fn from_int(ctx: &mut Ctx, n: &BigInt) -> Res<BigInt> {
        ctx.tick(1)?;
        Ok(n.clone())
    }
    #[cfg_attr(feature = "profile", track_caller)]
    fn is_zero(ctx: &mut Ctx, a: &BigInt) -> Res<bool> {
        ctx.tick(1)?;
        Ok(a.is_zero())
    }
    #[cfg_attr(feature = "profile", track_caller)]
    fn equal(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<bool> {
        ctx.tick(1)?;
        Ok(a == b)
    }
    #[cfg_attr(feature = "profile", track_caller)]
    fn add(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
        iadd(ctx, a, b)
    }
    #[cfg_attr(feature = "profile", track_caller)]
    fn sub(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
        isub(ctx, a, b)
    }
    #[cfg_attr(feature = "profile", track_caller)]
    fn neg(ctx: &mut Ctx, a: &BigInt) -> Res<BigInt> {
        ctx.tick(1)?;
        Ok(-a)
    }
    #[cfg_attr(feature = "profile", track_caller)]
    fn mul(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
        imul(ctx, a, b)
    }
    #[cfg_attr(feature = "profile", track_caller)]
    fn exact_div(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
        iexact(ctx, a, b)
    }
    fn inverse(_: &mut Ctx, _: &BigInt) -> Res<BigInt> {
        Err(EqError {
            code: Code::DomainMismatch,
            reason: "the integers are not a field",
        })
    }
    #[cfg_attr(feature = "profile", track_caller)]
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
    #[cfg_attr(feature = "profile", track_caller)]
    fn assert(ctx: &mut Ctx, _: &Rational) -> Res<()> {
        ctx.tick(1)
    }
    #[cfg_attr(feature = "profile", track_caller)]
    fn from_int(ctx: &mut Ctx, n: &BigInt) -> Res<Rational> {
        r_from_integer(ctx, n)
    }
    #[cfg_attr(feature = "profile", track_caller)]
    fn is_zero(ctx: &mut Ctx, a: &Rational) -> Res<bool> {
        r_is_zero(ctx, a)
    }
    #[cfg_attr(feature = "profile", track_caller)]
    fn equal(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<bool> {
        r_equal(ctx, a, b)
    }
    #[cfg_attr(feature = "profile", track_caller)]
    fn add(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
        r_add(ctx, a, b)
    }
    #[cfg_attr(feature = "profile", track_caller)]
    fn sub(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
        r_subtract(ctx, a, b)
    }
    #[cfg_attr(feature = "profile", track_caller)]
    fn neg(ctx: &mut Ctx, a: &Rational) -> Res<Rational> {
        r_negate(ctx, a)
    }
    #[cfg_attr(feature = "profile", track_caller)]
    fn mul(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
        r_multiply(ctx, a, b)
    }
    #[cfg_attr(feature = "profile", track_caller)]
    fn exact_div(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
        r_divide(ctx, a, b)
    }
    #[cfg_attr(feature = "profile", track_caller)]
    fn inverse(ctx: &mut Ctx, a: &Rational) -> Res<Rational> {
        r_inverse(ctx, a)
    }
    #[cfg_attr(feature = "profile", track_caller)]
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
