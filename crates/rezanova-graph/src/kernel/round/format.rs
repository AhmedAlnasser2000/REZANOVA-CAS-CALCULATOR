// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A binary floating-point format, and the steps on its values that need no
//! rounding: taking a value apart, putting it together, and its neighbours.
//!
//! The rounding code of this module is written once against [`Format`]. The
//! kernel uses it with `f64`; the tests also use it with small formats, on
//! which every input can be checked.

use core::cmp::Ordering;

/// A finite value taken apart: `(-1)^neg · m · 2^q`.
///
/// Canonical form: `m = 0`, or `q = QMIN` (a subnormal), or `m ≥ 2^(P-1)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parts {
    /// The sign: `true` for a negative value.
    pub neg: bool,
    /// The whole-number significand, below `2^P`.
    pub m: u64,
    /// The exponent of the last place.
    pub q: i32,
}

/// A binary format with precision `P ≤ 53`, subnormals, signed infinities and
/// operations rounded to nearest, ties to even. NaN never enters this module.
pub trait Format: Copy + PartialEq + PartialOrd + core::fmt::Debug {
    /// Number of significand bits.
    const P: u32;
    /// Exponent of the smallest normal number, `2^EMIN`.
    const EMIN: i32;
    /// Exponent of the largest binade.
    const EMAX: i32;
    /// Exponent of the last place of the subnormals.
    const QMIN: i32 = Self::EMIN - Self::P as i32 + 1;
    /// Exponent of the last place of the largest binade.
    const QMAX: i32 = Self::EMAX - Self::P as i32 + 1;

    /// The canonical parts of a finite value; `None` for an infinity.
    fn parts(self) -> Option<Parts>;
    /// The value with these canonical parts. A zero is always `+0`.
    fn from_parts(parts: Parts) -> Self;
    /// `-∞` for `neg`, `+∞` otherwise.
    fn infinity(neg: bool) -> Self;
    /// The sum, rounded to nearest, ties to even.
    fn add_nearest(self, other: Self) -> Self;
    /// The difference, rounded to nearest, ties to even.
    fn sub_nearest(self, other: Self) -> Self;
    /// The product, rounded to nearest, ties to even.
    fn mul_nearest(self, other: Self) -> Self;
    /// The quotient, rounded to nearest, ties to even.
    fn div_nearest(self, other: Self) -> Self;
    /// The square root, rounded to nearest, ties to even.
    fn sqrt_nearest(self) -> Self;
    /// `⌊x⌋`, which is always a value of the format.
    fn floor_exact(self) -> Self;
    /// `⌈x⌉`, which is always a value of the format.
    fn ceil_exact(self) -> Self;
    /// `x` without its fraction.
    fn trunc_exact(self) -> Self;
    /// The nearest whole number, a tie going to the even one.
    fn round_ties_even_exact(self) -> Self;
}

const F64_FRACTION: u64 = (1 << 52) - 1;

impl Format for f64 {
    const P: u32 = 53;
    const EMIN: i32 = -1022;
    const EMAX: i32 = 1023;

    fn parts(self) -> Option<Parts> {
        let bits = self.to_bits();
        let field = (bits >> 52) & 0x7FF;
        if field == 0x7FF {
            return None;
        }
        let fraction = bits & F64_FRACTION;
        let neg = bits >> 63 == 1;
        Some(if field == 0 {
            Parts {
                neg,
                m: fraction,
                q: Self::QMIN,
            }
        } else {
            Parts {
                neg,
                m: fraction | (1 << 52),
                q: field as i32 - 1075,
            }
        })
    }

    fn from_parts(parts: Parts) -> Self {
        let sign = u64::from(parts.neg && parts.m != 0) << 63;
        if parts.m >> 52 == 0 {
            f64::from_bits(sign | parts.m)
        } else {
            f64::from_bits(sign | (((parts.q + 1075) as u64) << 52) | (parts.m & F64_FRACTION))
        }
    }

    fn infinity(neg: bool) -> Self {
        if neg { f64::NEG_INFINITY } else { f64::INFINITY }
    }
    fn add_nearest(self, other: Self) -> Self {
        self + other
    }
    fn sub_nearest(self, other: Self) -> Self {
        self - other
    }
    fn mul_nearest(self, other: Self) -> Self {
        self * other
    }
    fn div_nearest(self, other: Self) -> Self {
        self / other
    }
    fn sqrt_nearest(self) -> Self {
        self.sqrt()
    }
    fn floor_exact(self) -> Self {
        self.floor()
    }
    fn ceil_exact(self) -> Self {
        self.ceil()
    }
    fn trunc_exact(self) -> Self {
        self.trunc()
    }
    fn round_ties_even_exact(self) -> Self {
        self.round_ties_even()
    }
}

/// The lower and the upper bound of one exact result.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds<F> {
    /// The largest value not above the exact result.
    pub lo: F,
    /// The smallest value not below the exact result.
    pub hi: F,
}

impl<F: Format> Bounds<F> {
    /// Both bounds equal to one exactly representable value.
    pub fn exact(value: F) -> Self {
        let value = plus_zero(value);
        Bounds { lo: value, hi: value }
    }
}

/// `+0`.
pub fn zero<F: Format>() -> F {
    F::from_parts(Parts {
        neg: false,
        m: 0,
        q: F::QMIN,
    })
}

/// `1`.
pub fn one<F: Format>() -> F {
    F::from_parts(canonical::<F>(false, 1, 0))
}

/// The value itself, with `-0` replaced by `+0`: a zero bound is always `+0`.
pub fn plus_zero<F: Format>(x: F) -> F {
    if x == zero() { zero() } else { x }
}

/// The parts of `(-1)^neg · m · 2^q` in canonical form. The value must be
/// representable: `q ≥ QMIN` and `m < 2^P`.
pub fn canonical<F: Format>(neg: bool, mut m: u64, mut q: i32) -> Parts {
    while m != 0 && m >> (F::P - 1) == 0 && q > F::QMIN {
        m <<= 1;
        q -= 1;
    }
    if m == 0 {
        q = F::QMIN;
    }
    Parts {
        neg: neg && m != 0,
        m,
        q,
    }
}

/// The same value with the opposite sign; a zero stays `+0`.
pub fn negate<F: Format>(x: F) -> F {
    match x.parts() {
        Some(p) => F::from_parts(Parts { neg: !p.neg, ..p }),
        None => F::infinity(x > zero()),
    }
}

/// Compares the magnitudes of two finite values.
pub fn cmp_magnitude(a: Parts, b: Parts) -> Ordering {
    (a.q, a.m).cmp(&(b.q, b.m))
}

fn magnitude_up<F: Format>(p: Parts) -> F {
    if (p.m + 1) >> F::P == 0 {
        F::from_parts(Parts { m: p.m + 1, ..p })
    } else if p.q == F::QMAX {
        F::infinity(p.neg)
    } else {
        F::from_parts(Parts {
            m: 1 << (F::P - 1),
            q: p.q + 1,
            ..p
        })
    }
}

fn magnitude_down<F: Format>(p: Parts) -> F {
    if p.m == 1 << (F::P - 1) && p.q > F::QMIN {
        F::from_parts(Parts {
            m: (1 << F::P) - 1,
            q: p.q - 1,
            ..p
        })
    } else {
        F::from_parts(Parts { m: p.m - 1, ..p })
    }
}

fn largest<F: Format>(neg: bool) -> F {
    F::from_parts(Parts {
        neg,
        m: (1 << F::P) - 1,
        q: F::QMAX,
    })
}

/// The next value above `x`. Above the largest finite value it is `+∞`;
/// above `-∞` it is the most negative finite value; `+∞` stays.
pub fn succ<F: Format>(x: F) -> F {
    match x.parts() {
        None if x > zero() => x,
        None => largest(true),
        Some(p) if p.m == 0 => F::from_parts(Parts {
            neg: false,
            m: 1,
            q: F::QMIN,
        }),
        Some(p) if p.neg => magnitude_down(p),
        Some(p) => magnitude_up(p),
    }
}

/// The next value below `x`, the mirror image of [`succ`].
pub fn pred<F: Format>(x: F) -> F {
    match x.parts() {
        None if x < zero() => x,
        None => largest(false),
        Some(p) if p.m == 0 => F::from_parts(Parts {
            neg: true,
            m: 1,
            q: F::QMIN,
        }),
        Some(p) if p.neg => magnitude_up(p),
        Some(p) => magnitude_down(p),
    }
}

/// The two bounds of an exact result, given the value `nearest` that
/// round-to-nearest returned for it and on which side of `nearest` the exact
/// result lies.
///
/// `nearest` is a value nearest to the exact result, so no other value lies
/// between them: an exact result above `nearest` lies below `succ(nearest)`,
/// and one below it lies above `pred(nearest)`. This also holds for a
/// subnormal `nearest`, for zero, and for an infinite `nearest` (overflow),
/// where the neighbour is the largest finite value.
pub fn around<F: Format>(nearest: F, exact_against_nearest: Ordering) -> Bounds<F> {
    match exact_against_nearest {
        Ordering::Equal => Bounds::exact(nearest),
        Ordering::Greater => Bounds {
            lo: plus_zero(nearest),
            hi: plus_zero(succ(nearest)),
        },
        Ordering::Less => Bounds {
            lo: plus_zero(pred(nearest)),
            hi: plus_zero(nearest),
        },
    }
}
