// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Balls and rounded numbers (gate N2; `docs/architecture/numerics/n2-spec.md`). Every small ball is checked against
//! whole numbers here, so nothing trusts the code it tests. Large ones are in the golden files, with answers from Python.

use core::cmp::Ordering;
use rezanova_bigint::BigInt;
use rezanova_numerics::cost::Cost;
use rezanova_numerics::{
    Ball, Budget, Counting, Dyadic, EXP_LIMIT, MAX_BITS, MAX_PRECISION, Radius, Refusal, Rounded, Strided, Unmetered,
};

/// Numbers are compared as whole multiples of 2^−90.
const SCALE: i64 = 90;

fn number(m: i64, e: i64) -> Dyadic {
    Dyadic::new(BigInt::from(m), e, &mut Unmetered).unwrap()
}

fn radius(m: i64, e: i64) -> Radius {
    Radius::not_below(&number(m, e)).unwrap()
}

fn ball(m: i64, r: i64) -> Ball {
    Ball::new(number(m, 0), radius(r, 0))
}

fn scaled(m: i64, e: i64) -> i128 {
    let shift = e + SCALE;
    if m == 0 {
        return 0;
    }
    assert!(shift >= 0, "not a multiple of 2^-90");
    i128::from(m) << shift
}

fn value(x: &Dyadic) -> i128 {
    scaled(x.mantissa().to_i64().expect("a small number"), x.exponent())
}

/// Both ends of a ball, times 2^90.
fn ends(x: &Ball) -> (i128, i128) {
    let (mid, rad) = (
        value(x.mid()),
        scaled(i64::from(x.rad().mantissa()), x.rad().exponent()),
    );
    (mid - rad, mid + rad)
}

/// Every ball with a whole middle from −6 to 6 and a radius from 0 to 7.
fn small() -> impl Iterator<Item = (i64, i64)> + Clone {
    (-6..=6).flat_map(|m| (0..=7).map(move |r| (m, r)))
}

#[test]
fn every_small_result_contains_all_exact_ones() {
    for precision in [2, 3, 30] {
        for ((a, r), (b, s)) in small().flat_map(|x| small().map(move |y| (x, y))) {
            let (x, y) = (ball(a, r), ball(b, s));
            let (sum, difference) = (
                ends(&x.add(&y, precision, &mut Unmetered).unwrap()),
                ends(&x.sub(&y, precision, &mut Unmetered).unwrap()),
            );
            let product = ends(&x.mul(&y, precision, &mut Unmetered).unwrap());
            let quotient = x.div(&y, precision, &mut Unmetered);
            assert_eq!(quotient.is_err(), b.abs() <= s, "{b} ± {s} as a divisor");
            // The extremes of all four operations lie at the ends of the balls.
            for (u, v) in [(a - r, b - s), (a - r, b + s), (a + r, b - s), (a + r, b + s)] {
                let case = format!("({a} ± {r}), ({b} ± {s}) at {precision} bits");
                let one = 1i128 << SCALE;
                for (what, (low, high), exact) in [("+", sum, u + v), ("−", difference, u - v), ("·", product, u * v)]
                {
                    let exact = i128::from(exact) * one;
                    assert!(low <= exact && exact <= high, "{case}: {u} {what} {v}");
                }
                if let Ok(quotient) = &quotient {
                    let (low, high) = ends(quotient);
                    let (n, d) = (i128::from(u * v.signum()) * one, i128::from(v.abs()));
                    assert!(low * d <= n && n <= high * d, "{case}: {u} / {v}");
                }
            }
        }
    }
}

#[test]
fn sign_and_comparison_answer_exactly_when_the_balls_decide() {
    for (a, r) in small() {
        let x = ball(a, r);
        let sign = if a - r > 0 {
            Some(1)
        } else if a + r < 0 {
            Some(-1)
        } else if r == 0 {
            Some(0)
        } else {
            None
        };
        assert_eq!(x.sign(), sign, "{a} ± {r}");
        for n in -14..=14 {
            assert_eq!(
                x.contains(&number(n, 0), &mut Unmetered),
                Ok((a - n).abs() <= r),
                "{n} in {a} ± {r}"
            );
        }
        let (below, above) = (
            x.size_below(&mut Unmetered).unwrap(),
            x.size_above(&mut Unmetered).unwrap(),
        );
        assert_eq!(
            value(&below.to_dyadic()),
            scaled((a.abs() - r).max(0), 0),
            "least size of {a} ± {r}"
        );
        assert_eq!(
            value(&above.to_dyadic()),
            scaled(a.abs() + r, 0),
            "largest size of {a} ± {r}"
        );
        for (b, s) in small() {
            let order = if a + r < b - s {
                Some(Ordering::Less)
            } else if a - r > b + s {
                Some(Ordering::Greater)
            } else if r == 0 && s == 0 {
                Some(Ordering::Equal)
            } else {
                None
            };
            assert_eq!(
                x.compare(&ball(b, s), &mut Unmetered),
                Ok(order),
                "{a} ± {r} against {b} ± {s}"
            );
        }
    }
}

#[test]
fn rounding_takes_the_nearest_number_and_the_even_one_in_a_tie() {
    for precision in 2..=6u64 {
        for n in -600i64..=600 {
            let x = Rounded::new(&number(n, 0), precision, &mut Unmetered).unwrap();
            let bits = 64 - n.unsigned_abs().leading_zeros();
            let unit = 1i64 << u64::from(bits).saturating_sub(precision);
            // Twice the distance to the multiple below decides.
            let (low, rest) = (n.div_euclid(unit), n.rem_euclid(unit));
            let up = 2 * rest > unit || 2 * rest == unit && low % 2 != 0;
            let want = (low + i64::from(up)) * unit;
            assert_eq!(value(x.value()), scaled(want, 0), "{n} to {precision} bits");
        }
    }
    for n in -100i64..=100 {
        for e in -6i64..=0 {
            let x = Rounded::new(&number(n, e), 30, &mut Unmetered).unwrap();
            let unit = 1i64 << -e;
            let (low, rest) = (n.div_euclid(unit), n.rem_euclid(unit));
            let up = 2 * rest > unit || 2 * rest == unit && low % 2 != 0;
            assert_eq!(
                x.nearest_integer(&mut Unmetered),
                Ok(BigInt::from(low + i64::from(up))),
                "{n}·2^{e}"
            );
        }
    }
}

#[test]
fn a_ball_from_two_ends_contains_both() {
    for precision in [2, 5, 30] {
        for low in -20..=20 {
            for high in -20..=20 {
                let made = Ball::from_ends(&number(low, 0), &number(high, 0), precision, &mut Unmetered).unwrap();
                assert_eq!(made.is_some(), low <= high);
                if let Some(made) = made {
                    let (from, to) = ends(&made);
                    assert!(from <= scaled(low, 0) && scaled(high, 0) <= to, "{low} to {high}");
                }
            }
        }
    }
}

#[test]
fn numbers_far_apart_cost_no_more_than_close_ones() {
    let (big, tiny) = (ball(3, 0), Ball::exact(number(-5, -1_000_000_000_000)));
    let mut meter = Counting::default();
    let sum = big.add(&tiny, 64, &mut meter).unwrap();
    assert_eq!(sum.mid(), &number(3, 0));
    assert!(!sum.is_exact(), "the lost part is in the radius");
    assert_eq!((meter.work, meter.words), (16 + 3 * 2 + 16, 3 * 2));
    // Exactly between two neighbours, the tiny part decides.
    let half = Ball::exact(number(9, 0));
    assert_eq!(half.add(&tiny, 3, &mut Unmetered).unwrap().mid(), &number(8, 0));
    assert_eq!(half.sub(&tiny, 3, &mut Unmetered).unwrap().mid(), &number(10, 0));
}

/// What an operation's price twin says, and what the operation charges.
type Priced<'a> = (
    &'a str,
    Result<Cost, Refusal>,
    Box<dyn Fn(&mut Budget) -> Result<(), Refusal> + 'a>,
);

#[test]
fn every_operation_charges_its_published_cost_once_and_first() {
    let (x, y) = (ball(5, 1), ball(3, 1));
    let (u, v) = (
        Rounded::new(&number(5, -2), 9, &mut Unmetered).unwrap(),
        Rounded::new(&number(3, 7), 9, &mut Unmetered).unwrap(),
    );
    let (n, d) = (BigInt::from(22), BigInt::from(7));
    let (low, high) = (number(1, 0), number(9, -1));
    let operations: Vec<Priced> = vec![
        ("add", x.add_cost(&y, 40), Box::new(|m| x.add(&y, 40, m).map(drop))),
        ("sub", x.add_cost(&y, 40), Box::new(|m| x.sub(&y, 40, m).map(drop))),
        ("mul", x.mul_cost(&y, 40), Box::new(|m| x.mul(&y, 40, m).map(drop))),
        ("div", x.div_cost(&y, 40), Box::new(|m| x.div(&y, 40, m).map(drop))),
        ("round", x.round_cost(2), Box::new(|m| x.round(2, m).map(drop))),
        ("neg", Ok(x.neg_cost()), Box::new(|m| x.neg(m).map(drop))),
        ("mul_pow2", x.mul_pow2_cost(9), Box::new(|m| x.mul_pow2(9, m).map(drop))),
        (
            "from_ratio",
            Ball::from_ratio_cost(&n, &d, 40),
            Box::new(|m| Ball::from_ratio(&n, &d, 40, m).map(drop)),
        ),
        (
            "from_ends",
            Ball::from_ends_cost(&low, &high, 40),
            Box::new(|m| Ball::from_ends(&low, &high, 40, m).map(drop)),
        ),
        (
            "contains",
            x.contains_cost(&low),
            Box::new(|m| x.contains(&low, m).map(drop)),
        ),
        ("compare", x.compare_cost(&y), Box::new(|m| x.compare(&y, m).map(drop))),
        ("size_below", x.size_cost(), Box::new(|m| x.size_below(m).map(drop))),
        ("size_above", x.size_cost(), Box::new(|m| x.size_above(m).map(drop))),
        (
            "rounded",
            Rounded::new_cost(&high, 2),
            Box::new(|m| Rounded::new(&high, 2, m).map(drop)),
        ),
        (
            "rounded ratio",
            Rounded::from_ratio_cost(&n, &d, 40),
            Box::new(|m| Rounded::from_ratio(&n, &d, 40, m).map(drop)),
        ),
        (
            "rounded add",
            u.add_cost(&v, 40),
            Box::new(|m| u.add(&v, 40, m).map(drop)),
        ),
        (
            "rounded sub",
            u.add_cost(&v, 40),
            Box::new(|m| u.sub(&v, 40, m).map(drop)),
        ),
        (
            "rounded mul",
            u.mul_cost(&v, 40),
            Box::new(|m| u.mul(&v, 40, m).map(drop)),
        ),
        (
            "rounded div",
            u.div_cost(&v, 40),
            Box::new(|m| u.div(&v, 40, m).map(drop)),
        ),
        (
            "rounded mul_pow2",
            u.mul_pow2_cost(-9),
            Box::new(|m| u.mul_pow2(-9, m).map(drop)),
        ),
        (
            "rounded compare",
            Ok(u.compare_cost(&v)),
            Box::new(|m| u.compare(&v, m).map(drop)),
        ),
        (
            "nearest_integer",
            u.nearest_integer_cost(),
            Box::new(|m| u.nearest_integer(m).map(drop)),
        ),
    ];
    each_charges_its_cost(operations);
}

/// The same for long sums and logarithms: with no product, one product and several.
#[test]
fn every_long_sum_charges_its_published_cost_once_and_first() {
    let balls = [ball(5, 1), ball(-3, 0), ball(7, 2)];
    let numbers = [5, -3, 7].map(|n| Rounded::new(&number(n, -2), 9, &mut Unmetered).unwrap());
    let (b, r) = (
        Strided {
            items: &balls[..],
            start: 0,
            step: 1,
        },
        Strided {
            items: &numbers[..],
            start: 2,
            step: -1,
        },
    );
    let mut operations: Vec<Priced> = vec![
        (
            "log2_low",
            balls[0].log2_cost(9),
            Box::new(|m| balls[0].log2_low(9, m).map(drop)),
        ),
        (
            "log2_high",
            balls[0].log2_cost(9),
            Box::new(|m| balls[0].log2_high(9, m).map(drop)),
        ),
    ];
    for pairs in [0, 1, 3] {
        for start in [&balls[2], &Ball::ZERO] {
            operations.push((
                "sum of balls",
                Ball::sum_of_products_cost(start, b, b, pairs, 40),
                Box::new(move |m| Ball::sum_of_products(start, b, b, pairs, 40, m).map(drop)),
            ));
        }
        for start in [&numbers[2], &Rounded::ZERO] {
            operations.push((
                "rounded sum",
                Rounded::sum_of_products_cost(start, r, r, pairs, 40),
                Box::new(move |m| Rounded::sum_of_products(start, r, r, pairs, 40, m).map(drop)),
            ));
            operations.push((
                "partial sums",
                Rounded::partial_sums_of_products_cost(start, r, r, pairs, 40),
                Box::new(move |m| Rounded::partial_sums_of_products(start, r, r, pairs, 40, m).map(drop)),
            ));
        }
    }
    each_charges_its_cost(operations);
}

#[test]
fn a_long_sum_refuses_a_product_that_is_too_long() {
    let long = |bits: u64| {
        let mant = &BigInt::ONE.shl(bits - 1) + &BigInt::ONE;
        Ball::exact(Dyadic::new(mant, 0, &mut Unmetered).unwrap())
    };
    for (extra, refused) in [(0, false), (1, true)] {
        let factors = [long(MAX_BITS / 2), long(MAX_BITS / 2 + extra), ball(1, 0)];
        let list = |start| Strided {
            items: &factors[..],
            start,
            step: 1,
        };
        let cost = Ball::sum_of_products_cost(&Ball::ZERO, list(0), list(1), 2, 53);
        assert_eq!(cost.err(), refused.then_some(Refusal::Range), "{extra} bits too many");
    }
}

fn each_charges_its_cost(operations: Vec<Priced>) {
    for (name, cost, run) in operations {
        let cost = cost.unwrap();
        let budget = |work, words| Budget {
            work_left: work,
            words_left: words,
        };
        let mut enough = budget(cost.work, cost.words);
        assert_eq!(run(&mut enough), Ok(()), "{name} with exactly its cost");
        assert_eq!((enough.work_left, enough.words_left), (0, 0), "{name} charges its cost");
        let mut short = budget(cost.work - 1, cost.words);
        assert_eq!(run(&mut short), Err(Refusal::Work), "{name} with one unit too little");
        assert_eq!(
            (short.work_left, short.words_left),
            (cost.work - 1, cost.words),
            "{name} took nothing"
        );
        if cost.words > 0 {
            assert_eq!(
                run(&mut budget(cost.work, cost.words - 1)),
                Err(Refusal::Memory),
                "{name} with a word too little"
            );
        }
    }
}

#[test]
fn a_refusal_by_range_or_divisor_charges_nothing() {
    let mut meter = Counting::default();
    let (one, five) = (ball(1, 0), Rounded::new(&number(5, 0), 9, &mut Unmetered).unwrap());
    let edge = EXP_LIMIT - (1 << 30);
    let far = |e| Ball::exact(number(1, e));
    for precision in [0, 1, MAX_PRECISION + 1, u64::MAX] {
        assert_eq!(one.add(&one, precision, &mut meter), Err(Refusal::Range));
        assert_eq!(five.div(&five, precision, &mut meter), Err(Refusal::Range));
        assert_eq!(one.div(&Ball::ZERO, precision, &mut meter), Err(Refusal::Range));
    }
    assert_eq!(far(edge - 1).add(&one, 53, &mut meter), Err(Refusal::Range));
    assert!(far(edge - 2).add(&one, 53, &mut Unmetered).is_ok());
    assert_eq!(far(edge - 1).mul(&far(1), 53, &mut meter), Err(Refusal::Range));
    assert!(far(edge - 1).mul(&one, 53, &mut Unmetered).is_ok());
    assert_eq!(far(-(edge - 1)).mul(&far(-1), 53, &mut meter), Err(Refusal::Range));
    assert_eq!(one.div(&ball(2, 2), 53, &mut meter), Err(Refusal::ZeroDivisor));
    assert_eq!(five.div(&Rounded::ZERO, 53, &mut meter), Err(Refusal::ZeroDivisor));
    assert_eq!(one.mul_pow2(EXP_LIMIT, &mut meter), Err(Refusal::Range));
    assert_eq!(ball(0, 1).mul_pow2(i64::MAX, &mut meter), Err(Refusal::Range));
    let long = five.mul_pow2(MAX_BITS as i64, &mut Unmetered).unwrap();
    assert_eq!(long.nearest_integer(&mut meter), Err(Refusal::Range));
    assert_eq!((meter.work, meter.words), (0, 0));
}

#[test]
fn a_radius_is_the_smallest_one_that_is_not_below() {
    assert_eq!(Radius::not_below(&Dyadic::ZERO), Ok(Radius::ZERO));
    for n in [
        1i64,
        3,
        (1 << 30) - 1,
        1 << 30,
        (1 << 30) + 1,
        (1 << 31) - 1,
        (1 << 31) + 1,
        (1 << 40) - 1,
        -(1 << 33) - 1,
    ] {
        let r = Radius::not_below(&number(n, 0)).unwrap();
        assert!((1 << 29..1 << 30).contains(&r.mantissa()));
        // In units of 2^-40.
        let (size, unit) = (i128::from(n.abs()) << 40, 1i128 << (r.exponent() + 40));
        let r = i128::from(r.mantissa()) * unit;
        assert!(r >= size && r - unit < size, "{n}");
    }
}

/// A radius is also an exact number, and that number drops its zeros. Its exponent must stay in range too.
#[test]
fn a_radius_stays_in_range_as_an_exact_number() {
    let limit = 1i64 << 62;
    let mut free = Budget {
        work_left: u64::MAX,
        words_left: u64::MAX,
    };
    for mant in [1i64, 3, 1 << 29, (1 << 30) - 1] {
        let x = Dyadic::new(BigInt::from(mant), 0, &mut free).unwrap();
        let ball = Ball::new(Dyadic::ZERO, Radius::not_below(&x).unwrap());
        let start = ball.rad().exponent();
        for exp in (limit - 64..limit + 2).chain(-limit - 2..-limit + 64) {
            if let Ok(moved) = ball.mul_pow2(exp - start, &mut free) {
                let number = moved.rad().to_dyadic();
                assert!(
                    number.exponent() < limit && number.exponent() > -limit,
                    "{mant} at {exp}"
                );
            }
        }
    }
}
