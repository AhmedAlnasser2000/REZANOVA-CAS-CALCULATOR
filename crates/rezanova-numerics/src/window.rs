// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The memory of a long sum: exact products, each cut toward zero to a multiple of 2^low, added without rounding
//! (`docs/architecture/numerics/n2-spec.md` §5). Up to 512 bits it is `rezanova-bigint`'s [`Fixed`], which never uses the
//! heap; above, a [`BigInt`]. Both hold the same number.

use rezanova_bigint::BigInt;
use rezanova_bigint::fixed::Fixed;

use crate::dyadic::Dyadic;

/// A sum of cut products, in units of 2^low.
pub(crate) trait Window {
    /// The sum of nothing.
    fn empty() -> Self;
    /// Adds a · b, cut toward zero; says whether something was lost. Neither is 0, the product's top lies above `low`,
    /// and `low` is the same in every call.
    fn add(&mut self, a: &Dyadic, b: &Dyadic, low: i64) -> bool;
    /// The sum.
    fn total(&self) -> BigInt;
}

/// A window of any length.
pub(crate) struct Wide {
    sum: BigInt,
}

impl Window for Wide {
    fn empty() -> Wide {
        Wide { sum: BigInt::ZERO }
    }

    fn add(&mut self, a: &Dyadic, b: &Dyadic, low: i64) -> bool {
        let product = a.mantissa() * b.mantissa();
        let exp = a.exponent() + b.exponent();
        if exp >= low {
            self.sum = &self.sum + &product.shl((exp - low) as u64);
            return false;
        }
        // Both mantissas are odd, so the last bit of the product is set and gets lost.
        let floor = product.shr_floor((low - exp) as u64);
        let part = if product.signum() < 0 {
            &floor + &BigInt::ONE
        } else {
            floor
        };
        self.sum = &self.sum + &part;
        true
    }

    fn total(&self) -> BigInt {
        self.sum.clone()
    }
}

/// A window in place for factors of `W` digits of 32 bits: `T` = 2·`W` for a product, `S` = `T` + 2 for the sum.
pub(crate) struct Narrow<const W: usize, const T: usize, const S: usize> {
    sum: Fixed<S>,
}

/// The size of a number that is not 0 and has at most `W` digits.
fn digits<const W: usize>(x: &BigInt) -> Fixed<W> {
    let bits = x.bit_len();
    if bits <= 64 {
        // No new number, even for a negative one.
        return Fixed::from_u64(x.top_bits().0 >> (64 - bits));
    }
    let found = if x.signum() < 0 {
        Fixed::from_bigint(&-x)
    } else {
        Fixed::from_bigint(x)
    };
    match found {
        Some(size) => size,
        // The caller has checked the length.
        None => Fixed::ZERO,
    }
}

impl<const W: usize, const T: usize, const S: usize> Window for Narrow<W, T, S> {
    fn empty() -> Narrow<W, T, S> {
        Narrow { sum: Fixed::ZERO }
    }

    fn add(&mut self, a: &Dyadic, b: &Dyadic, low: i64) -> bool {
        let mut product = Fixed::<T>::ZERO;
        product.set_mul(&digits::<W>(a.mantissa()), &digits::<W>(b.mantissa()));
        let exp = a.exponent() + b.exponent();
        let (up, lost) = if exp >= low {
            ((exp - low) as u32, false)
        } else {
            product.shr((low - exp) as u32);
            (0, true)
        };
        if (a.signum() < 0) != (b.signum() < 0) {
            self.sum.sub_shl(&product, up);
        } else {
            self.sum.add_shl(&product, up);
        }
        lost
    }

    fn total(&self) -> BigInt {
        self.sum.to_bigint_signed()
    }
}

#[cfg(test)]
mod tests {
    use super::{Narrow, Wide, Window};
    use crate::{Dyadic, Unmetered};
    use rezanova_bigint::BigInt;

    /// An odd number of `bits` bits, or its negative.
    fn odd(bits: u64, state: &mut u64) -> BigInt {
        let mut next = || {
            *state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            *state >> 33
        };
        let mut x = BigInt::ONE;
        for _ in 1..bits {
            x = &x.shl(1) + &BigInt::from(next() & 1);
        }
        let x = if x.is_odd() { x } else { &x + &BigInt::ONE };
        if next() & 1 == 1 { -x } else { x }
    }

    fn agree<const W: usize, const T: usize, const S: usize>(precision: u64) {
        let mut state = precision;
        for (terms, spread) in [(1, 0), (2, 5), (30, 0), (30, 40), (30, 700)] {
            let (mut narrow, mut wide) = (Narrow::<W, T, S>::empty(), Wide::empty());
            // Every top is at most 0.
            let count = 64 - u64::from(terms as u32).leading_zeros() as i64;
            let low = -(precision as i64) - count - 2;
            for i in 0..terms {
                let bits = [precision, 1, precision / 2 + 1, 32 * W as u64][i % 4];
                let (a, b) = (odd(bits, &mut state), odd(32 * W as u64, &mut state));
                let top = -((state >> 40) as i64 % (spread + 1));
                let exp = top - (a.bit_len() + b.bit_len()) as i64;
                let (Ok(a), Ok(b)) = (Dyadic::new(a, exp, &mut Unmetered), Dyadic::new(b, 0, &mut Unmetered)) else {
                    panic!("out of range");
                };
                if top <= low {
                    continue;
                }
                assert_eq!(
                    narrow.add(&a, &b, low),
                    wide.add(&a, &b, low),
                    "{precision} {terms} {spread} {i}"
                );
                assert_eq!(narrow.total(), wide.total(), "{precision} {terms} {spread} {i}");
            }
        }
    }

    #[test]
    fn both_windows_hold_the_same_sum() {
        for precision in [2, 24, 53, 63, 64] {
            agree::<2, 4, 6>(precision);
        }
        for precision in [65, 100, 128] {
            agree::<4, 8, 10>(precision);
        }
        for precision in [129, 200, 256] {
            agree::<8, 16, 18>(precision);
        }
        for precision in [257, 500, 512] {
            agree::<16, 32, 34>(precision);
        }
    }
}
