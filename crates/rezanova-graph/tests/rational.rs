// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The exact rationals (K1 specification G2): field laws, order, whole parts and powers, on fixed cases and on
//! generated values with fixed seeds.

mod support;

use std::cmp::Ordering;

use rezanova_bigint::BigInt;
use rezanova_graph::base::Rational;
use support::{LARGE, Rng, SMALL, assert_reduced, q};

#[test]
fn fractions_are_kept_in_lowest_terms_with_a_positive_denominator() {
    assert_eq!(q(2, 4), q(1, 2));
    assert_eq!(q(1, -2), q(-1, 2));
    assert_eq!(q(-3, -6), q(1, 2));
    assert_eq!(q(0, -7), Rational::zero());
    assert_eq!(q(0, 5).denominator(), &BigInt::ONE);
    assert_eq!(q(6, -4).numerator(), &BigInt::from(-3));
    assert_eq!(q(6, -4).denominator(), &BigInt::from(2));
    assert!(Rational::new(BigInt::ONE, BigInt::ZERO).is_none());
    assert_eq!(Rational::from(7), q(7, 1));
    assert_eq!(Rational::default(), Rational::zero());
}

#[test]
fn sums_and_products_of_small_fractions() {
    assert_eq!(&q(1, 2) + &q(1, 3), q(5, 6));
    // The second gcd matters here: 1/6 + 1/3 = 3/6 = 1/2.
    assert_eq!(&q(1, 6) + &q(1, 3), q(1, 2));
    assert_eq!(&q(5, 12) + &q(1, 4), q(2, 3));
    assert_eq!(&q(1, 2) - &q(1, 2), Rational::zero());
    assert_eq!(&q(1, 2) - &q(1, 3), q(1, 6));
    assert_eq!(&q(3, 4) * &q(2, 3), q(1, 2));
    assert_eq!(&q(-3, 4) * &q(4, 3), q(-1, 1));
    assert_eq!(q(3, 4).checked_div(&q(-3, 8)), Some(q(-2, 1)));
    assert_eq!(q(3, 4).checked_div(&Rational::zero()), None);
    assert_eq!(q(-2, 3).recip(), Some(q(-3, 2)));
    assert_eq!(Rational::zero().recip(), None);
    assert_eq!(-q(1, 2), q(-1, 2));
    assert_eq!(q(-1, 2).abs(), q(1, 2));
    assert_eq!(q(1, 2) + q(1, 2), Rational::one());
    assert_eq!(q(1, 2) * &q(2, 1), Rational::one());
    assert_eq!(&q(1, 2) - q(1, 2), Rational::zero());
}

#[test]
fn signs_and_whole_numbers() {
    assert_eq!((q(-1, 2).signum(), q(0, 1).signum(), q(1, 2).signum()), (-1, 0, 1));
    assert!(q(-1, 2).is_negative() && !q(-1, 2).is_positive() && !q(-1, 2).is_zero());
    assert!(q(1, 2).is_positive() && !q(1, 2).is_negative());
    assert!(q(0, 3).is_zero() && !q(0, 3).is_positive() && !q(0, 3).is_negative());
    assert!(q(4, 2).is_integer() && !q(1, 2).is_integer());
}

#[test]
fn order_on_fixed_cases() {
    assert!(q(1, 3) < q(1, 2));
    assert!(q(-1, 2) < q(-1, 3));
    assert!(q(-1, 2) < Rational::zero() && Rational::zero() < q(1, 1_000_000));
    assert!(q(-5, 1) < q(1, 7));
    assert_eq!(q(2, 6).cmp(&q(1, 3)), Ordering::Equal);
    assert_eq!(q(7, 5).partial_cmp(&q(3, 5)), Some(Ordering::Greater));
    assert_eq!(q(-7, 5).cmp(&q(-3, 5)), Ordering::Less);
}

#[test]
fn whole_parts_on_fixed_cases() {
    let cases = [
        // value, floor, ceil, trunc, round (ties to even)
        (q(5, 2), 2, 3, 2, 2),
        (q(7, 2), 3, 4, 3, 4),
        (q(-5, 2), -3, -2, -2, -2),
        (q(-7, 2), -4, -3, -3, -4),
        (q(1, 2), 0, 1, 0, 0),
        (q(-1, 2), -1, 0, 0, 0),
        (q(3, 2), 1, 2, 1, 2),
        (q(7, 3), 2, 3, 2, 2),
        (q(8, 3), 2, 3, 2, 3),
        (q(-7, 3), -3, -2, -2, -2),
        (q(-8, 3), -3, -2, -2, -3),
        (q(4, 1), 4, 4, 4, 4),
        (q(-4, 1), -4, -4, -4, -4),
        (q(0, 1), 0, 0, 0, 0),
    ];
    for (x, floor, ceil, trunc, round) in cases {
        assert_eq!(x.floor(), BigInt::from(floor), "floor {x:?}");
        assert_eq!(x.ceil(), BigInt::from(ceil), "ceil {x:?}");
        assert_eq!(x.trunc(), BigInt::from(trunc), "trunc {x:?}");
        assert_eq!(x.round_ties_even(), BigInt::from(round), "round {x:?}");
    }
}

#[test]
fn powers_on_fixed_cases() {
    assert_eq!(q(2, 3).pow(3), Some(q(8, 27)));
    assert_eq!(q(2, 3).pow(-3), Some(q(27, 8)));
    assert_eq!(q(-2, 3).pow(-3), Some(q(-27, 8)));
    assert_eq!(q(-2, 3).pow(2), Some(q(4, 9)));
    assert_eq!(q(5, 7).pow(0), Some(Rational::one()));
    assert_eq!(Rational::zero().pow(0), Some(Rational::one()));
    assert_eq!(Rational::zero().pow(5), Some(Rational::zero()));
    assert_eq!(Rational::zero().pow(-1), None);
    assert_eq!(
        q(2, 1).pow(i64::from(i32::MAX) - i64::from(i32::MAX) + 10),
        Some(q(1024, 1))
    );
}

fn field_laws(cases: usize, seed: u64) {
    let mut rng = Rng::new(seed);
    let (zero, one) = (Rational::zero(), Rational::one());
    for _ in 0..cases {
        let (a, b, c) = (rng.rational(), rng.rational(), rng.rational());
        for r in [&a, &b, &c] {
            assert_reduced(r);
        }
        let (sum, product) = (&a + &b, &a * &b);
        assert_reduced(&sum);
        assert_reduced(&product);
        // The definitions, through `new`: the gcd shortcuts of the sum and the product agree with them.
        let naive_sum = Rational::new(
            a.numerator() * b.denominator() + b.numerator() * a.denominator(),
            a.denominator() * b.denominator(),
        )
        .unwrap();
        let naive_product = Rational::new(a.numerator() * b.numerator(), a.denominator() * b.denominator()).unwrap();
        assert_eq!(sum, naive_sum, "{a:?} + {b:?}");
        assert_eq!(product, naive_product, "{a:?} * {b:?}");

        assert_eq!(sum, &b + &a);
        assert_eq!(&sum + &c, &a + &(&b + &c));
        assert_eq!(&a + &zero, a);
        assert_eq!(&a + &(-&a), zero);
        assert_eq!(&a - &b, &a + &(-&b));
        assert_eq!(&(&a - &b) + &b, a);
        assert_eq!(product, &b * &a);
        assert_eq!(&product * &c, &a * &(&b * &c));
        assert_eq!(&a * &one, a);
        assert_eq!(&a * &zero, zero);
        assert_eq!(&a * &(&b + &c), &product + &(&a * &c));
        assert_reduced(&(&a - &b));
        match a.recip() {
            Some(inverse) => {
                assert_reduced(&inverse);
                assert_eq!(&a * &inverse, one);
                assert_eq!(b.checked_div(&a).map(|quotient| &quotient * &a), Some(b.clone()));
            }
            None => {
                assert!(a.is_zero());
                assert_eq!(b.checked_div(&a), None);
            }
        }
        assert_eq!(-(-a.clone()), a);
        assert_eq!(a.abs(), if a.is_negative() { -&a } else { a.clone() });
    }
}

fn order(cases: usize, seed: u64) {
    let mut rng = Rng::new(seed);
    for _ in 0..cases {
        let (a, b, c) = (rng.rational(), rng.rational(), rng.rational());
        // The order is the sign of the difference.
        let expected = (&a - &b).signum().cmp(&0);
        assert_eq!(a.cmp(&b), expected, "{a:?} against {b:?}");
        assert_eq!(b.cmp(&a), expected.reverse());
        assert_eq!(a.cmp(&a), Ordering::Equal);
        if a <= b && b <= c {
            assert!(a <= c);
        }
        // Adding the same value keeps the order; multiplying by a negative one reverses it.
        assert_eq!((&a + &c).cmp(&(&b + &c)), expected);
        match c.signum() {
            1 => assert_eq!((&a * &c).cmp(&(&b * &c)), expected),
            -1 => assert_eq!((&a * &c).cmp(&(&b * &c)), expected.reverse()),
            _ => {}
        }
    }
}

fn whole_parts(cases: usize, seed: u64) {
    let mut rng = Rng::new(seed);
    let half = q(1, 2);
    for _ in 0..cases {
        let x = rng.rational();
        let (floor, ceil) = (Rational::from_integer(x.floor()), Rational::from_integer(x.ceil()));
        assert!(floor <= x && x < &floor + &Rational::one(), "floor of {x:?}");
        assert!(&ceil - &Rational::one() < x && x <= ceil, "ceil of {x:?}");
        assert_eq!(x.is_integer(), floor == ceil);
        let trunc = Rational::from_integer(x.trunc());
        assert_eq!(trunc, if x.is_negative() { ceil.clone() } else { floor.clone() });
        assert!(trunc.abs() <= x.abs());
        let round = x.round_ties_even();
        let distance = (&x - &Rational::from_integer(round.clone())).abs();
        assert!(distance <= half, "round of {x:?}");
        if distance == half {
            assert!(round.is_even(), "a tie goes to the even whole number: {x:?}");
        }
        assert_eq!((-&x).floor(), -x.ceil());
        assert_eq!((-&x).round_ties_even(), -x.round_ties_even());
    }
}

fn powers(cases: usize, seed: u64) {
    let mut rng = Rng::new(seed);
    for _ in 0..cases {
        let (top, bottom) = (rng.below(40), 1 + rng.below(40));
        let x = Rational::new(rng.big(top), rng.big(bottom)).unwrap();
        let (n, m) = (rng.range(-6, 6), rng.range(-6, 6));
        match (x.pow(n), x.pow(m), x.pow(n + m)) {
            (Some(a), Some(b), Some(c)) => {
                assert_reduced(&a);
                assert_eq!(&a * &b, c, "{x:?}^{n} * {x:?}^{m}");
            }
            _ => assert!(x.is_zero() && (n < 0 || m < 0 || n + m < 0)),
        }
        // A power is the repeated product.
        let k = rng.range(0, 7);
        let mut product = Rational::one();
        for _ in 0..k {
            product = &product * &x;
        }
        assert_eq!(x.pow(k), Some(product));
    }
}

#[test]
fn field_laws_on_generated_values() {
    field_laws(SMALL, 0x4731);
}

#[test]
fn order_on_generated_values() {
    order(SMALL, 0x4732);
}

#[test]
fn whole_parts_on_generated_values() {
    whole_parts(SMALL, 0x4733);
}

#[test]
fn powers_on_generated_values() {
    powers(SMALL, 0x4734);
}

#[test]
#[ignore = "the large generated set: run optimized (npm run test:rust-core)"]
fn large_generated_set() {
    field_laws(LARGE, 0x5731);
    order(LARGE, 0x5732);
    whole_parts(LARGE, 0x5733);
    powers(LARGE, 0x5734);
}
