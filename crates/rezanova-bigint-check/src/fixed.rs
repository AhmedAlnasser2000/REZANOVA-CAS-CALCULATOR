// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova_bigint::fixed` on the wire (BIGINT8): one call runs every operation on one set of operands.

use core::cmp::Ordering;

use rezanova_bigint::BigInt;
use rezanova_bigint::fixed::Fixed;

use crate::{Arg, Status};

fn word(b: bool) -> Arg {
    Arg::U64(u64::from(b))
}

fn read<const D: usize>(v: &BigInt) -> Result<Fixed<D>, Status> {
    Fixed::from_bigint(v).ok_or(Status::BadInput)
}

/// `a + b` and its carry, `a − b` and its borrow, the comparison (0, 1 or 2), `a·2^shift` and `a / 2^shift` each with
/// "a set bit was lost", the bit length, the zero bits below (the size for zero), the value read as signed, and `−a`.
fn single<const D: usize>(shift: u32, a: &BigInt, b: &BigInt) -> Result<Vec<Arg>, Status> {
    let (x, y) = (read::<D>(a)?, read::<D>(b)?);
    let (mut sum, mut difference, mut left, mut right, mut negative) = (x, x, x, x, x);
    let carry = sum.add(&y);
    let borrow = difference.sub(&y);
    let (lost_above, lost_below) = (left.shl(shift), right.shr(shift));
    negative.negate();
    let order = match x.cmp(&y) {
        Ordering::Less => 0,
        Ordering::Equal => 1,
        Ordering::Greater => 2,
    };
    Ok(vec![
        Arg::Int(sum.to_bigint()),
        word(carry),
        Arg::Int(difference.to_bigint()),
        word(borrow),
        Arg::U64(order),
        Arg::Int(left.to_bigint()),
        word(lost_above),
        Arg::Int(right.to_bigint()),
        word(lost_below),
        Arg::U64(u64::from(x.bit_len())),
        Arg::U64(u64::from(x.trailing_zeros().unwrap_or(Fixed::<D>::BITS))),
        Arg::Int(x.to_bigint_signed()),
        Arg::Int(negative.to_bigint()),
    ])
}

/// `a·b`, then `acc + a·b·2^shift` and `acc − a·b·2^shift` modulo the accumulator's size, and the last read as signed.
fn sums<const A: usize, const B: usize, const P: usize, const W: usize>(
    shift: u32,
    acc: &BigInt,
    a: &BigInt,
    b: &BigInt,
) -> Result<Vec<Arg>, Status> {
    let (x, y, mut plus) = (read::<A>(a)?, read::<B>(b)?, read::<W>(acc)?);
    let mut minus = plus;
    let mut product = Fixed::<P>::ZERO;
    product.set_mul(&x, &y);
    plus.add_mul(&x, &y, shift);
    minus.sub_mul(&x, &y, shift);
    Ok(vec![
        Arg::Int(product.to_bigint()),
        Arg::Int(plus.to_bigint()),
        Arg::Int(minus.to_bigint()),
        Arg::Int(minus.to_bigint_signed()),
    ])
}

fn shift_of(v: u64) -> Result<u32, Status> {
    u32::try_from(v).map_err(|_| Status::BadInput)
}

/// [`single`] for values of `words` words.
pub fn run_single(words: u64, shift: u64, a: &BigInt, b: &BigInt) -> Result<Vec<Arg>, Status> {
    let shift = shift_of(shift)?;
    macro_rules! sizes {
        ($($w:literal)*) => {
            match words {
                $( $w => single::<{ 2 * $w }>(shift, a, b), )*
                _ => Err(Status::BadInput),
            }
        };
    }
    sizes!(1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17)
}

/// [`sums`] for the listed pairs of sizes, in an accumulator one word longer than the product.
pub fn run_sums(words: (u64, u64), shift: u64, acc: &BigInt, a: &BigInt, b: &BigInt) -> Result<Vec<Arg>, Status> {
    let shift = shift_of(shift)?;
    macro_rules! pairs {
        ($($a:literal $b:literal)*) => {
            match words {
                $( ($a, $b) => sums::<{ 2 * $a }, { 2 * $b }, { 2 * ($a + $b) }, { 2 * ($a + $b + 1) }>(shift, acc, a, b), )*
                _ => Err(Status::BadInput),
            }
        };
    }
    pairs!(1 1  2 2  3 3  4 4  5 5  6 6  7 7  8 8  1 8  8 1  3 4  6 8)
}
