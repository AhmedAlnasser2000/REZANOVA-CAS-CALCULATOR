// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A small binary floating-point format for the tests of the rounding code (K1 specification G3): `P` significand
//! bits, exponents from `EMIN` to `EMAX` (−14 to 15 unless said), subnormals, signed zeros and infinities. It is small
//! enough to try every input; with a narrow exponent range, every pair of intervals too (G4).
//!
//! Nothing here uses the code under test. A value is a whole number of units of the last subnormal place, and the
//! format's values are listed in order by [`Small::value`]. Rounding is done from the definition: the exact result is
//! given as a comparison against any such number of half units, and a search over the list finds the values around
//! it. The format's own operations (rounded to nearest, ties to even, with the signs of zero of IEEE 754) are built
//! on that search, and so are the expected bounds the tests compare against.

use core::cmp::Ordering;

use rezanova_bigint::BigInt;
use rezanova_graph::base::Rational;
use rezanova_graph::kernel::round::{Format, Parts};

const INFINITE: u64 = u64::MAX;

/// A value of the format: `units · 2^QMIN` with its sign, or an infinity. `-0` is `neg` with no units.
#[derive(Clone, Copy, Debug)]
pub struct Small<const P: u32, const EMIN: i32 = -14, const EMAX: i32 = 15> {
    pub neg: bool,
    pub units: u64,
}

impl<const P: u32, const EMIN: i32, const EMAX: i32> Small<P, EMIN, EMAX> {
    /// 1 is `2^ONE` units.
    pub const ONE: u32 = (P as i32 - 1 - EMIN) as u32;
    /// How many finite values are not negative.
    pub const COUNT: u64 = (1 << P) + ((EMAX - EMIN) as u64) * (1 << (P - 1));

    /// The `i`-th value of the format from zero upwards, in units. `value(COUNT)` is the power of two after the
    /// largest finite value, which stands for the infinity.
    pub fn value(i: u64) -> u64 {
        if i < 1 << P {
            return i;
        }
        let j = i - (1 << P);
        ((1 << (P - 1)) + j % (1 << (P - 1))) << (j / (1 << (P - 1)) + 1)
    }

    /// Whether the significand of `value(i)` is even.
    fn even(i: u64) -> bool {
        i.is_multiple_of(2)
    }

    pub fn finite(neg: bool, units: u64) -> Self {
        assert!(units != INFINITE);
        Small { neg, units }
    }

    pub fn infinite(neg: bool) -> Self {
        Small { neg, units: INFINITE }
    }

    pub fn is_finite(self) -> bool {
        self.units != INFINITE
    }

    pub fn is_zero(self) -> bool {
        self.units == 0
    }

    /// The same value and the same sign of zero.
    pub fn same(self, other: Self) -> bool {
        self.neg == other.neg && self.units == other.units
    }

    /// The finite value as a signed number of units.
    pub fn signed(self) -> i128 {
        assert!(self.is_finite(), "{self:?} is not finite");
        if self.neg {
            -i128::from(self.units)
        } else {
            i128::from(self.units)
        }
    }

    /// The finite value exactly.
    pub fn exact(self) -> Rational {
        let units = BigInt::from(self.units);
        Rational::new(
            if self.neg { -units } else { units },
            BigInt::ONE.shl(u64::from(Self::ONE)),
        )
        .unwrap()
    }

    fn flipped(self) -> Self {
        Small {
            neg: !self.neg,
            units: self.units,
        }
    }

    fn key(self) -> i128 {
        match (self.is_finite(), self.neg) {
            (true, _) => self.signed(),
            (false, false) => i128::MAX,
            (false, true) => i128::MIN,
        }
    }

    /// Every finite value of the format, both zeros included.
    pub fn all() -> impl Iterator<Item = Self> {
        (0..Self::COUNT).flat_map(|i| {
            [
                Small::finite(false, Self::value(i)),
                Small::finite(true, Self::value(i)),
            ]
        })
    }

    /// The place of a magnitude in the list: the largest `i ≤ COUNT` with `value(i)` not above it, and whether
    /// `value(i)` equals it. `against(h)` compares `h` half units with the magnitude.
    fn place(against: &impl Fn(u128) -> Ordering) -> (u64, bool) {
        let (mut low, mut high) = (0, Self::COUNT);
        while low < high {
            let middle = (low + high).div_ceil(2);
            if against(2 * u128::from(Self::value(middle))) == Ordering::Greater {
                high = middle - 1;
            } else {
                low = middle;
            }
        }
        (low, against(2 * u128::from(Self::value(low))) == Ordering::Equal)
    }

    /// `value(i)` with a sign, or the infinity for `i ≥ COUNT`.
    pub fn at_or_infinity(neg: bool, i: u64) -> Self {
        Self::at(neg, i)
    }

    fn at(neg: bool, i: u64) -> Self {
        if i >= Self::COUNT {
            Small::infinite(neg)
        } else {
            Small::finite(neg, Self::value(i))
        }
    }

    /// The value nearest to the magnitude given by `against`, with the sign `neg`; a tie goes to the even
    /// significand, and a magnitude that rounds past the largest finite value gives the infinity.
    pub fn nearest(neg: bool, against: impl Fn(u128) -> Ordering) -> Self {
        let (i, exact) = Self::place(&against);
        if exact || i >= Self::COUNT {
            return Self::at(neg, i);
        }
        let halfway = u128::from(Self::value(i)) + u128::from(Self::value(i + 1));
        let up = match against(halfway) {
            Ordering::Less => true,
            Ordering::Greater => false,
            Ordering::Equal => !Self::even(i),
        };
        Self::at(neg, if up { i + 1 } else { i })
    }

    /// The expected bounds of a result with the sign `neg` and the magnitude given by `against`: the largest value
    /// not above it and the smallest not below it. A zero bound is `+0`.
    pub fn bounds(neg: bool, against: impl Fn(u128) -> Ordering) -> (Self, Self) {
        let (i, exact) = Self::place(&against);
        let below = Self::at(false, i.min(Self::COUNT - 1));
        let above = Self::at(false, if exact { i } else { i + 1 });
        if neg {
            (above.plain_negative(), below.plain_negative())
        } else {
            (below, above)
        }
    }

    fn plain_negative(self) -> Self {
        Small {
            neg: self.units != 0,
            units: self.units,
        }
    }

    /// The expected bounds of an exact rational result.
    pub fn bounds_of(exact: &Rational) -> (Self, Self) {
        let magnitude = exact.abs();
        let top = magnitude.numerator().shl(u64::from(Self::ONE) + 1);
        Self::bounds(exact.is_negative(), |h| {
            (&BigInt::from(h) * magnitude.denominator()).cmp(&top)
        })
    }

    /// The expected bounds of a whole number of units.
    pub fn bounds_of_units(units: i128) -> (Self, Self) {
        Self::bounds(units < 0, |h| h.cmp(&(2 * units.unsigned_abs())))
    }

    fn whole(self) -> (u64, u64) {
        assert!(self.is_finite(), "{self:?} is not finite");
        let whole = (self.units >> Self::ONE) << Self::ONE;
        (whole, self.units - whole)
    }
}

impl<const P: u32, const EMIN: i32, const EMAX: i32> PartialEq for Small<P, EMIN, EMAX> {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
    }
}

impl<const P: u32, const EMIN: i32, const EMAX: i32> PartialOrd for Small<P, EMIN, EMAX> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.key().cmp(&other.key()))
    }
}

impl<const P: u32, const EMIN: i32, const EMAX: i32> Format for Small<P, EMIN, EMAX> {
    const P: u32 = P;
    const EMIN: i32 = EMIN;
    const EMAX: i32 = EMAX;

    fn parts(self) -> Option<Parts> {
        if !self.is_finite() {
            return None;
        }
        let above = (64 - self.units.leading_zeros()).saturating_sub(P);
        Some(Parts {
            neg: self.neg,
            m: self.units >> above,
            q: Self::QMIN + above as i32,
        })
    }

    fn from_parts(parts: Parts) -> Self {
        let Parts { neg, m, q } = parts;
        assert!(
            m >> P == 0 && (Self::QMIN..=Self::QMAX).contains(&q),
            "{parts:?} is outside the format"
        );
        assert!(
            m == 0 || q == Self::QMIN || m >> (P - 1) == 1,
            "{parts:?} is not canonical"
        );
        Small::finite(neg && m != 0, m << (q - Self::QMIN))
    }

    fn infinity(neg: bool) -> Self {
        Small::infinite(neg)
    }

    fn add_nearest(self, other: Self) -> Self {
        let sum = self.signed() + other.signed();
        if sum == 0 {
            // IEEE 754: an exact zero sum is +0 unless both operands are -0.
            return Small::finite(self.neg && other.neg, 0);
        }
        Self::nearest(sum < 0, |h| h.cmp(&(2 * sum.unsigned_abs())))
    }

    fn sub_nearest(self, other: Self) -> Self {
        assert!(other.is_finite(), "{other:?} is not finite");
        self.add_nearest(other.flipped())
    }

    fn mul_nearest(self, other: Self) -> Self {
        let product = self.signed().unsigned_abs() * other.signed().unsigned_abs();
        Self::nearest(self.neg != other.neg, |h| (h << Self::ONE).cmp(&(2 * product)))
    }

    fn div_nearest(self, other: Self) -> Self {
        let (a, b) = (self.signed().unsigned_abs(), other.signed().unsigned_abs());
        assert!(b != 0, "division by zero");
        Self::nearest(self.neg != other.neg, |h| (h * b).cmp(&((2 * a) << Self::ONE)))
    }

    fn sqrt_nearest(self) -> Self {
        assert!(!self.neg || self.units == 0, "the square root of {self:?}");
        let a = u128::from(self.units);
        Self::nearest(self.neg, |h| (h * h).cmp(&((4 * a) << Self::ONE)))
    }

    fn floor_exact(self) -> Self {
        match (self.whole(), self.neg) {
            ((_, 0), _) => self,
            ((whole, _), false) => Small::finite(false, whole),
            ((whole, _), true) => Small::finite(true, whole + (1 << Self::ONE)),
        }
    }

    fn ceil_exact(self) -> Self {
        match (self.whole(), self.neg) {
            ((_, 0), _) => self,
            ((whole, _), false) => Small::finite(false, whole + (1 << Self::ONE)),
            ((whole, _), true) => Small::finite(true, whole),
        }
    }

    fn trunc_exact(self) -> Self {
        Small::finite(self.neg, self.whole().0)
    }

    fn round_ties_even_exact(self) -> Self {
        let (whole, fraction) = self.whole();
        let half = 1 << (Self::ONE - 1);
        let up = fraction > half || (fraction == half && (whole >> Self::ONE) % 2 == 1);
        Small::finite(self.neg, if up { whole + (1 << Self::ONE) } else { whole })
    }
}
