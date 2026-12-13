// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Doubles and the exact rationals (K1 specification G2). A double is read exactly; a rational is written with one
//! rounding in a stated direction, checked by decoding the result's bits and comparing exactly: down ≤ value ≤ up,
//! and up is the next double after down unless the value is itself a double.

mod support;

use rezanova_bigint::BigInt;
use rezanova_graph::base::{Rational, Round};
use support::{LARGE, Rng, SMALL, assert_reduced, next_down, next_up, q};

const DIRECTIONS: [Round; 4] = [Round::Down, Round::Up, Round::TowardZero, Round::Nearest];

fn exact(x: f64) -> Rational {
    Rational::from_f64(x).unwrap_or_else(|| panic!("{x:e} is not finite"))
}

fn two_to(n: u64) -> BigInt {
    BigInt::ONE.shl(n)
}

#[test]
fn a_double_is_read_exactly() {
    assert_eq!(exact(0.5), q(1, 2));
    assert_eq!(exact(-0.75), q(-3, 4));
    assert_eq!(exact(3.0), q(3, 1));
    assert_eq!(exact(0.0), Rational::zero());
    assert_eq!(exact(-0.0), Rational::zero());
    // 0.1 is the double 3602879701896397 / 2^55.
    assert_eq!(
        exact(0.1),
        Rational::new(BigInt::from(3602879701896397i64), two_to(55)).unwrap()
    );
    assert_eq!(
        exact(f64::MAX),
        Rational::from_integer((two_to(53) - BigInt::ONE) * two_to(971))
    );
    assert_eq!(
        exact(f64::MIN_POSITIVE),
        Rational::new(BigInt::ONE, two_to(1022)).unwrap()
    );
    assert_eq!(
        exact(f64::from_bits(1)),
        Rational::new(BigInt::ONE, two_to(1074)).unwrap()
    );
    assert_eq!(
        exact(-f64::from_bits(3)),
        Rational::new(BigInt::from(-3), two_to(1074)).unwrap()
    );
    assert_eq!(exact(f64::EPSILON), Rational::new(BigInt::ONE, two_to(52)).unwrap());
    for not_a_number in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(Rational::from_f64(not_a_number), None);
    }
}

#[test]
fn rounding_on_fixed_cases() {
    // One third lies between two doubles; each direction picks its side.
    let third = q(1, 3);
    let (down, up) = (third.to_f64(Round::Down), third.to_f64(Round::Up));
    assert_eq!(down.to_bits(), 0x3FD5_5555_5555_5555);
    assert_eq!(up.to_bits(), 0x3FD5_5555_5555_5556);
    assert_eq!(third.to_f64(Round::Nearest).to_bits(), down.to_bits());
    assert_eq!(third.to_f64(Round::TowardZero).to_bits(), down.to_bits());
    let minus_third = q(-1, 3);
    assert_eq!(minus_third.to_f64(Round::Down).to_bits(), (-up).to_bits());
    assert_eq!(minus_third.to_f64(Round::Up).to_bits(), (-down).to_bits());
    assert_eq!(minus_third.to_f64(Round::TowardZero).to_bits(), (-down).to_bits());
    // One tenth: the nearest double is above it.
    let tenth = q(1, 10);
    assert_eq!(tenth.to_f64(Round::Up).to_bits(), 0.1f64.to_bits());
    assert_eq!(tenth.to_f64(Round::Nearest).to_bits(), 0.1f64.to_bits());
    assert_eq!(tenth.to_f64(Round::Down).to_bits(), next_down(0.1).to_bits());
    // Zero is +0.0 in every direction.
    for dir in DIRECTIONS {
        assert_eq!(Rational::zero().to_f64(dir).to_bits(), 0.0f64.to_bits());
    }
}

#[test]
fn ties_go_to_the_even_double() {
    // 1 + 2^-53 is halfway between 1 and the next double; 1 has the even significand.
    let half_ulp = Rational::new(BigInt::ONE, two_to(53)).unwrap();
    let tie = &Rational::one() + &half_ulp;
    assert_eq!(tie.to_f64(Round::Nearest).to_bits(), 1.0f64.to_bits());
    assert_eq!(tie.to_f64(Round::Down).to_bits(), 1.0f64.to_bits());
    assert_eq!(tie.to_f64(Round::Up).to_bits(), next_up(1.0).to_bits());
    // The next tie up goes to the double above it, which is the even one there.
    let odd = exact(next_up(1.0));
    let tie = &odd + &half_ulp;
    assert_eq!(tie.to_f64(Round::Nearest).to_bits(), next_up(next_up(1.0)).to_bits());
    // A hair to either side of a tie is no tie.
    let hair = Rational::new(BigInt::ONE, two_to(2000)).unwrap();
    let tie = &Rational::one() + &half_ulp;
    assert_eq!((&tie + &hair).to_f64(Round::Nearest).to_bits(), next_up(1.0).to_bits());
    assert_eq!((&tie - &hair).to_f64(Round::Nearest).to_bits(), 1.0f64.to_bits());
}

#[test]
fn the_edges_of_the_range() {
    let max = exact(f64::MAX);
    let hair = Rational::new(BigInt::ONE, two_to(3000)).unwrap();
    // Just above the largest double.
    let above = &max + &hair;
    assert_eq!(above.to_f64(Round::Down).to_bits(), f64::MAX.to_bits());
    assert_eq!(above.to_f64(Round::TowardZero).to_bits(), f64::MAX.to_bits());
    assert_eq!(above.to_f64(Round::Up), f64::INFINITY);
    assert_eq!(above.to_f64(Round::Nearest).to_bits(), f64::MAX.to_bits());
    assert_eq!((-&above).to_f64(Round::Up).to_bits(), (-f64::MAX).to_bits());
    assert_eq!((-&above).to_f64(Round::Down), f64::NEG_INFINITY);
    // To nearest, the infinity starts at 2^1024 − 2^970, the tie between the largest double and 2^1024.
    let tie = Rational::from_integer(two_to(1024) - two_to(970));
    assert_eq!(tie.to_f64(Round::Nearest), f64::INFINITY);
    assert_eq!((&tie - &hair).to_f64(Round::Nearest).to_bits(), f64::MAX.to_bits());
    assert_eq!((-&tie).to_f64(Round::Nearest), f64::NEG_INFINITY);
    // Far beyond: still the largest double or the infinity.
    let huge = Rational::from_integer(two_to(5000));
    assert_eq!(huge.to_f64(Round::Down).to_bits(), f64::MAX.to_bits());
    assert_eq!(huge.to_f64(Round::Up), f64::INFINITY);

    // Nearer zero than the smallest subnormal.
    let smallest = f64::from_bits(1);
    let below = Rational::new(BigInt::ONE, two_to(1080)).unwrap();
    assert_eq!(below.to_f64(Round::Down).to_bits(), 0.0f64.to_bits());
    assert_eq!(below.to_f64(Round::TowardZero).to_bits(), 0.0f64.to_bits());
    assert_eq!(below.to_f64(Round::Nearest).to_bits(), 0.0f64.to_bits());
    assert_eq!(below.to_f64(Round::Up).to_bits(), smallest.to_bits());
    // A negative value that rounds to zero is -0.0.
    assert_eq!((-&below).to_f64(Round::Up).to_bits(), (-0.0f64).to_bits());
    assert_eq!((-&below).to_f64(Round::Down).to_bits(), (-smallest).to_bits());
    // Half of the smallest subnormal is a tie with zero, which is even; a hair above it is not a tie.
    let half = Rational::new(BigInt::ONE, two_to(1075)).unwrap();
    assert_eq!(half.to_f64(Round::Nearest).to_bits(), 0.0f64.to_bits());
    assert_eq!((&half + &hair).to_f64(Round::Nearest).to_bits(), smallest.to_bits());
    // Between two subnormals, and between the largest subnormal and the smallest normal.
    let between = &exact(f64::from_bits(5)) + &half;
    assert_eq!(between.to_f64(Round::Down).to_bits(), 5);
    assert_eq!(between.to_f64(Round::Up).to_bits(), 6);
    assert_eq!(between.to_f64(Round::Nearest).to_bits(), 6);
    let seam = &exact(f64::from_bits(0x000F_FFFF_FFFF_FFFF)) + &half;
    assert_eq!(seam.to_f64(Round::Down).to_bits(), 0x000F_FFFF_FFFF_FFFF);
    assert_eq!(seam.to_f64(Round::Up).to_bits(), f64::MIN_POSITIVE.to_bits());
}

/// Checks the four roundings of `value` by decoding the results' bits.
fn check_roundings(value: &Rational) {
    let (down, up) = (value.to_f64(Round::Down), value.to_f64(Round::Up));
    assert!(!down.is_nan() && !up.is_nan());
    let max = exact(f64::MAX);
    // down ≤ value, and down is the largest such double.
    if down == f64::NEG_INFINITY {
        assert!(*value < -&max, "{value:?} went down to -inf");
    } else {
        assert!(exact(down) <= *value, "down {down:e} is above {value:?}");
        assert!(down != f64::INFINITY);
    }
    // value ≤ up, and up is the smallest such double.
    if up == f64::INFINITY {
        assert!(*value > max, "{value:?} went up to +inf");
    } else {
        assert!(*value <= exact(up), "up {up:e} is below {value:?}");
        assert!(up != f64::NEG_INFINITY);
    }
    let is_double = down.is_finite() && exact(down) == *value;
    if is_double {
        assert_eq!(down, up, "an exact value has one double: {value:?}");
        assert!(up.is_finite() && exact(up) == *value);
    } else if down == f64::NEG_INFINITY {
        assert_eq!(up.to_bits(), (-f64::MAX).to_bits());
    } else if up == f64::INFINITY {
        assert_eq!(down.to_bits(), f64::MAX.to_bits());
    } else {
        // Neighbours: nothing representable lies strictly between them.
        assert_eq!(
            next_up(down).to_bits() & !(1 << 63),
            up.to_bits() & !(1 << 63),
            "{value:?}: {down:e} and {up:e}"
        );
        assert!(down < up);
        assert_eq!(next_up(down), down.next_up(), "the library's next_up agrees");
    }
    // A zero result keeps the value's sign.
    for result in [down, up] {
        if result == 0.0 && !value.is_zero() {
            assert_eq!(result.is_sign_negative(), value.is_negative(), "{value:?}");
        }
    }

    let toward_zero = value.to_f64(Round::TowardZero);
    assert_eq!(
        toward_zero.to_bits(),
        if value.is_negative() { up } else { down }.to_bits(),
        "toward zero: {value:?}"
    );

    let nearest = value.to_f64(Round::Nearest);
    assert!(
        nearest.to_bits() == down.to_bits() || nearest.to_bits() == up.to_bits(),
        "nearest is one of the two"
    );
    if !is_double {
        // The overflow threshold stands in for the double that would follow the largest one.
        let beyond = Rational::from_integer(two_to(1024));
        let low = if down == f64::NEG_INFINITY {
            -&beyond
        } else {
            exact(down)
        };
        let high = if up == f64::INFINITY { beyond } else { exact(up) };
        let (to_low, to_high) = (value - &low, &high - value);
        match to_low.cmp(&to_high) {
            std::cmp::Ordering::Less => assert_eq!(nearest.to_bits(), down.to_bits(), "{value:?} is nearer {down:e}"),
            std::cmp::Ordering::Greater => assert_eq!(nearest.to_bits(), up.to_bits(), "{value:?} is nearer {up:e}"),
            std::cmp::Ordering::Equal => {
                // A tie: the double whose last bit is zero. An infinity counts as even (its neighbour is odd).
                let even = if down.is_finite() && down.to_bits() & 1 == 0 {
                    down
                } else {
                    up
                };
                assert_eq!(nearest.to_bits(), even.to_bits(), "tie at {value:?}");
            }
        }
    }
}

fn conversions(cases: usize, seed: u64) {
    let mut rng = Rng::new(seed);
    for _ in 0..cases {
        // A double goes to a rational and back unchanged, in every direction.
        let x = rng.double();
        let value = exact(x);
        assert_reduced(&value);
        for dir in DIRECTIONS {
            let back = value.to_f64(dir);
            if x == 0.0 {
                assert_eq!(back.to_bits(), 0.0f64.to_bits());
            } else {
                assert_eq!(back.to_bits(), x.to_bits(), "{x:e} in {dir:?}");
            }
        }
        // The exact value is the significand times a power of two: check it against the neighbours' order and
        // against the big integers' own reading of whole doubles.
        if x != 0.0 {
            assert!(
                exact(next_down(x)) < value && value < exact_or_beyond(next_up(x)),
                "{x:e}"
            );
            assert_eq!(value.signum(), if x < 0.0 { -1 } else { 1 });
        }
        if let Some(whole) = BigInt::from_f64(x) {
            assert_eq!(value, Rational::from_integer(whole));
        }
        check_roundings(&rng.rational());
    }
}

/// The exact value of `x`, with 2^1024 standing in for the infinity.
fn exact_or_beyond(x: f64) -> Rational {
    Rational::from_f64(x).unwrap_or_else(|| Rational::from_integer(two_to(1024)))
}

/// The platform's own correctly rounded operations agree with the rationals rounded to nearest: division of two
/// doubles, and reading decimal text.
fn against_the_platform(cases: usize, seed: u64) {
    let mut rng = Rng::new(seed);
    for _ in 0..cases {
        let (a, b) = (rng.double(), rng.double());
        if b != 0.0 {
            let quotient = exact(a).checked_div(&exact(b)).unwrap().to_f64(Round::Nearest);
            let platform = a / b;
            if platform == 0.0 {
                assert_eq!(quotient, 0.0, "{a:e} / {b:e}");
            } else {
                assert_eq!(quotient.to_bits(), platform.to_bits(), "{a:e} / {b:e}");
            }
        }
        let sum = (&exact(a) + &exact(b)).to_f64(Round::Nearest);
        if a + b != 0.0 {
            assert_eq!(sum.to_bits(), (a + b).to_bits(), "{a:e} + {b:e}");
        }
        let product = (&exact(a) * &exact(b)).to_f64(Round::Nearest);
        if a * b != 0.0 {
            assert_eq!(product.to_bits(), (a * b).to_bits(), "{a:e} * {b:e}");
        }

        let digits = 1 + rng.below(30) as usize;
        let mut text: String = (0..digits).map(|_| char::from(b'0' + rng.below(10) as u8)).collect();
        if rng.flip() {
            text.insert(rng.below(digits as u64) as usize + 1, '.');
            if text.ends_with('.') {
                text.push('0');
            }
        }
        text.push_str(&format!("e{}", rng.range(-340, 310)));
        let ours = Rational::from_decimal(&text).unwrap().to_f64(Round::Nearest);
        let platform: f64 = text.parse().unwrap();
        assert_eq!(ours.to_bits(), platform.to_bits(), "{text}");
    }
}

#[test]
fn conversions_on_generated_values() {
    conversions(SMALL, 0x4751);
}

#[test]
fn the_platforms_correctly_rounded_operations_agree() {
    against_the_platform(SMALL, 0x4752);
}

#[test]
#[ignore = "the large generated set: run optimized (npm run test:rust-core)"]
fn large_generated_set() {
    conversions(LARGE, 0x5751);
    against_the_platform(LARGE, 0x5752);
}
