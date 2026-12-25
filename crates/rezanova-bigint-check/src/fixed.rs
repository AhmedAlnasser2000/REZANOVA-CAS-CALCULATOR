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
/// "a set bit was lost", the bit length, the zero bits below (the size for zero), the value read as signed, `−a`, whether
/// `a` fits one word, that word (0 if not) there and back, `a` in 25 words, and whether it fits 2.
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
        word(x.to_u64().is_some()),
        Arg::Int(Fixed::<D>::from_u64(x.to_u64().unwrap_or(0)).to_bigint()),
        Arg::Int(x.resize::<50>().ok_or(Status::NoResult)?.to_bigint()),
        word(x.resize::<4>().is_some_and(|y| y.to_bigint() == *a)),
    ])
}

/// `a·b`, then `acc + a·b·2^shift` and `acc − a·b·2^shift` modulo the accumulator's size, the last read as signed, and
/// `acc + a·2^shift` and `acc − a·2^shift`.
fn sums<const A: usize, const B: usize, const P: usize, const W: usize>(
    shift: u32,
    acc: &BigInt,
    a: &BigInt,
    b: &BigInt,
) -> Result<Vec<Arg>, Status> {
    let (x, y, mut plus) = (read::<A>(a)?, read::<B>(b)?, read::<W>(acc)?);
    let (mut minus, mut more, mut less) = (plus, plus, plus);
    let mut product = Fixed::<P>::ZERO;
    product.set_mul(&x, &y);
    plus.add_mul(&x, &y, shift);
    minus.sub_mul(&x, &y, shift);
    more.add_shl(&x, shift);
    less.sub_shl(&x, shift);
    Ok(vec![
        Arg::Int(product.to_bigint()),
        Arg::Int(plus.to_bigint()),
        Arg::Int(minus.to_bigint()),
        Arg::Int(minus.to_bigint_signed()),
        Arg::Int(more.to_bigint()),
        Arg::Int(less.to_bigint()),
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
    sizes!(1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25)
}

/// The size of `a`, whatever its sign, in `words` words; no result when it is too long.
pub fn run_abs(words: u64, a: &BigInt) -> Result<Vec<Arg>, Status> {
    macro_rules! sizes {
        ($($w:literal)*) => {
            match words {
                $( $w => Fixed::<{ 2 * $w }>::from_abs(a).map(|x| x.to_bigint()), )*
                _ => return Err(Status::BadInput),
            }
        };
    }
    let size = sizes!(1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25);
    Ok(vec![Arg::Int(size.ok_or(Status::NoResult)?)])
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

/// How many products one timed sum has.
const TERMS: usize = 256;

/// One term `a·b·2^shift`.
type Term<T> = (T, T, u32);

/// A timing case (BIGINT8): a sum of [`TERMS`] products of numbers of one size, each with its own shift below 192 bits,
/// with `BigInt` or with `Fixed` (an accumulator of twice the size and 5 words more).
pub struct Sums {
    big: Vec<Term<BigInt>>,
    fixed: Box<dyn Fn() -> BigInt>,
}

fn fixed_sum<const D: usize, const W: usize>(terms: &[Term<BigInt>]) -> Box<dyn Fn() -> BigInt> {
    let read = |v: &BigInt| Fixed::<D>::from_bigint(v).expect("an operand of this size");
    let terms: Vec<Term<Fixed<D>>> = terms.iter().map(|(a, b, shift)| (read(a), read(b), *shift)).collect();
    Box::new(move || {
        let mut sum = Fixed::<W>::ZERO;
        for (a, b, shift) in &terms {
            sum.add_mul(a, b, *shift);
        }
        sum.to_bigint()
    })
}

impl Sums {
    /// The case for operands of `words` words, from 1 to 8.
    pub fn new(words: u32) -> Option<Sums> {
        let digits = (words * 64 / rezanova_bigint::DIGIT_BITS) as usize;
        let big: Vec<Term<BigInt>> = (0..TERMS as u64)
            .map(|i| {
                let seed = 0x9e37_79b9_7f4a_7c15u64.wrapping_mul(2 * i + 1);
                (
                    crate::operand(digits, seed),
                    crate::operand(digits, !seed),
                    (seed >> 32) as u32 % 192,
                )
            })
            .collect();
        macro_rules! sizes {
            ($($w:literal)*) => {
                match words {
                    $( $w => fixed_sum::<{ 2 * $w }, { 2 * (2 * $w + 5) }>(&big), )*
                    _ => return None,
                }
            };
        }
        let fixed = sizes!(1 2 3 4 5 6 7 8);
        Some(Sums { big, fixed })
    }

    /// The sum with `BigInt`.
    pub fn with_bigint(&self) -> BigInt {
        let mut sum = BigInt::ZERO;
        for (a, b, shift) in &self.big {
            sum = &sum + &(a * b).shl(u64::from(*shift));
        }
        sum
    }

    /// The same sum with `Fixed`.
    pub fn with_fixed(&self) -> BigInt {
        (self.fixed)()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_ways_of_a_timed_sum_agree() {
        for words in 1..=8 {
            let case = Sums::new(words).expect("a known size");
            assert_eq!(case.with_fixed(), case.with_bigint(), "{words} words");
        }
        assert!(Sums::new(0).is_none() && Sums::new(9).is_none());
    }
}
