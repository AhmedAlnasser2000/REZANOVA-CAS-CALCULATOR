// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The rounding code on every input of a small format (K1 specification G3). The code is written once for any binary
//! format, so what holds here for every input is the same code the kernel runs on doubles. The expected bounds come
//! from the definition, by a search over the format's values (`support::small`), and share nothing with the code.
//!
//! The formats have 4, 5 and 6 significand bits and exponents from −14 to 15. The ordinary run tries every pair of
//! values of the first two; every pair of the third (3.9 million), and the powers of the last two, run with
//! `--include-ignored` (optimized).

mod support;

use core::cmp::Ordering;

use rezanova_graph::base::Rational;
use rezanova_graph::kernel::round::{self, Bounds};
use support::small::Small;

/// How often each kind of result was met, so a test can say that it reached them all.
#[derive(Default, Debug)]
struct Seen {
    exact: u64,
    inexact: u64,
    next_to_zero: u64,
    subnormal: u64,
    overflow: u64,
}

impl Seen {
    fn note<const P: u32>(&mut self, (lo, hi): (Small<P>, Small<P>)) {
        if lo.same(hi) {
            self.exact += 1;
            return;
        }
        self.inexact += 1;
        if !lo.is_finite() || !hi.is_finite() {
            self.overflow += 1;
        } else if lo.is_zero() || hi.is_zero() {
            self.next_to_zero += 1;
        } else if lo.units < 1 << (P - 1) {
            self.subnormal += 1;
        }
    }

    fn all_kinds(&self) -> bool {
        self.exact > 0 && self.inexact > 0 && self.next_to_zero > 0 && self.subnormal > 0 && self.overflow > 0
    }
}

fn agree<const P: u32>(what: &str, a: Small<P>, b: Small<P>, got: Bounds<Small<P>>, want: (Small<P>, Small<P>)) {
    assert!(
        got.lo.same(want.0) && got.hi.same(want.1),
        "{what} of {a:?} and {b:?} (P = {P}): got {got:?}, expected {want:?}"
    );
}

fn of_units<const P: u32>(units: i128) -> Small<P> {
    Small::finite(units < 0, units.unsigned_abs() as u64)
}

fn every_pair<const P: u32>() {
    let values: Vec<Small<P>> = Small::all().collect();
    let one = Small::<P>::ONE;
    let (mut sums, mut products, mut quotients, mut remainders) =
        (Seen::default(), Seen::default(), Seen::default(), Seen::default());
    for &a in &values {
        for &b in &values {
            let (x, y) = (a.signed(), b.signed());
            let negative = (x < 0) != (y < 0);

            let want = Small::bounds_of_units(x + y);
            agree("the sum", a, b, round::add(a, b), want);
            sums.note(want);
            agree("the difference", a, b, round::sub(a, b), Small::bounds_of_units(x - y));

            // |a·b| is |x|·|y| / 2^one units.
            let product = x.unsigned_abs() * y.unsigned_abs();
            let want = Small::bounds(negative, |h| (h << one).cmp(&(2 * product)));
            agree("the product", a, b, round::mul(a, b), want);
            products.note(want);

            if y == 0 {
                assert!(round::div(a, b).is_none() && round::rem(a, b).is_none() && round::modulo(a, b).is_none());
                continue;
            }
            // |a/b| is |x|·2^one / |y| units.
            let want = Small::bounds(negative, |h| {
                (h * y.unsigned_abs()).cmp(&((2 * x.unsigned_abs()) << one))
            });
            agree("the quotient", a, b, round::div(a, b).unwrap(), want);
            quotients.note(want);

            // Both remainders are whole numbers of units; the truncated one is always a value of the format.
            let truncated = x % y;
            let got = round::rem(a, b).unwrap();
            assert!(
                got.same(of_units(truncated)),
                "the remainder of {a:?} by {b:?} (P = {P}): got {got:?}"
            );
            let floored = if truncated != 0 && (truncated < 0) != (y < 0) {
                truncated + y
            } else {
                truncated
            };
            let want = Small::bounds_of_units(floored);
            agree("the floored remainder", a, b, round::modulo(a, b).unwrap(), want);
            remainders.note(want);
        }
    }
    assert!(
        sums.exact > 0 && sums.inexact > 0 && sums.overflow > 0,
        "sums: {sums:?}"
    );
    assert!(products.all_kinds(), "products: {products:?}");
    assert!(quotients.all_kinds(), "quotients: {quotients:?}");
    assert!(
        remainders.exact > 0 && remainders.inexact > 0,
        "floored remainders: {remainders:?}"
    );
}

fn every_value<const P: u32>() {
    let one = Small::<P>::ONE;
    let unit = 1i128 << one;
    let count = Small::<P>::COUNT;
    let mut roots = Seen::default();
    for i in 0..count {
        for neg in [false, true] {
            let a = Small::<P>::finite(neg, Small::<P>::value(i));
            let x = a.signed();

            if neg && i > 0 {
                assert!(round::sqrt(a).is_none(), "the root of {a:?}");
            } else {
                // √a is √(units·2^one) units.
                let want = Small::bounds(false, |h| (h * h).cmp(&((4 * u128::from(a.units)) << one)));
                agree("the root", a, a, round::sqrt(a).unwrap(), want);
                roots.note(want);
            }

            let floor = x.div_euclid(unit) * unit;
            let ceil = -(-x).div_euclid(unit) * unit;
            let nearest = match (2 * (x - floor)).cmp(&unit) {
                Ordering::Less => floor,
                Ordering::Greater => ceil,
                Ordering::Equal => {
                    if (floor / unit) % 2 == 0 {
                        floor
                    } else {
                        ceil
                    }
                }
            };
            for (what, got, want) in [
                ("floor", round::floor(a), floor),
                ("ceil", round::ceil(a), ceil),
                ("trunc", round::trunc(a), (x / unit) * unit),
                ("round", round::round(a), nearest),
            ] {
                assert!(got.same(of_units(want)), "{what} of {a:?} (P = {P}): got {got:?}");
            }

            // The neighbours, from the list of the format's values.
            let outward = Small::<P>::at_or_infinity(neg, i + 1);
            let inward = if i == 0 {
                Small::finite(!neg, Small::<P>::value(1))
            } else {
                of_units_signed(neg, Small::<P>::value(i - 1))
            };
            let (above, below) = if neg { (inward, outward) } else { (outward, inward) };
            assert!(
                round::succ(a).same(above),
                "the value after {a:?} (P = {P}): got {:?}",
                round::succ(a)
            );
            assert!(
                round::pred(a).same(below),
                "the value before {a:?} (P = {P}): got {:?}",
                round::pred(a)
            );
            assert!(
                round::negate(a).same(of_units_signed(!neg, a.units)),
                "the opposite of {a:?}"
            );
        }
    }
    // A root is never subnormal: the root of the smallest positive value is far above the smallest normal one.
    assert!(roots.exact > 0 && roots.inexact > 0, "roots: {roots:?}");

    let largest = Small::<P>::finite(false, Small::<P>::value(count - 1));
    let (up, down) = (Small::<P>::infinite(false), Small::<P>::infinite(true));
    assert!(round::succ(up).same(up) && round::pred(up).same(largest));
    assert!(round::pred(down).same(down) && round::succ(down).same(Small::finite(true, largest.units)));
    assert!(round::negate(up).same(down) && round::negate(down).same(up));
}

/// A finite value with its sign; a zero is `+0`.
fn of_units_signed<const P: u32>(neg: bool, units: u64) -> Small<P> {
    Small::finite(neg && units != 0, units)
}

/// Whole powers of every value: every exponent up to `near` in size, and up to `far` for the values between a half
/// and two, whose powers stay in range the longest.
fn every_power<const P: u32>(near: i64, far: i64) {
    let one = 1u64 << Small::<P>::ONE;
    let mut seen = Seen::default();
    for a in Small::<P>::all() {
        let reach = if a.units > one / 2 && a.units < 2 * one {
            far
        } else {
            near
        };
        let exact = a.exact();
        for n in -reach..=reach {
            let got = round::pown(a, n);
            let Some(power) = exact.pow(n) else {
                assert!(
                    a.is_zero() && n < 0 && got.is_none(),
                    "{a:?} to the power {n}: got {got:?}"
                );
                continue;
            };
            let want = Small::bounds_of(&power);
            agree(&format!("the power {n}"), a, a, got.unwrap(), want);
            seen.note(want);
            // The first precision is a speed setting: the result is the same from one bit.
            if n % 7 == 0 || n.abs() < 6 {
                agree(
                    &format!("the power {n} from one bit"),
                    a,
                    a,
                    round::pown_from(a, n, 1).unwrap(),
                    want,
                );
            }
        }
    }
    assert!(seen.all_kinds(), "powers: {seen:?}");
}

/// Powers too large to form exactly, where the answer is known: a value above 1 to a huge power is beyond the
/// largest finite value, a value below 1 is nearer zero than the smallest subnormal, and the reverse for negative
/// powers. The sign follows the base and whether the power is odd.
fn huge_powers<const P: u32>() {
    let one = 1u64 << Small::<P>::ONE;
    let largest = Small::<P>::finite(false, Small::<P>::value(Small::<P>::COUNT - 1));
    let smallest = Small::<P>::finite(false, 1);
    let (zero, infinity) = (Small::<P>::finite(false, 0), Small::<P>::infinite(false));
    let beyond = (largest, infinity);
    let vanishing = (zero, smallest);
    let opposite = |v: Small<P>| {
        if v.is_finite() {
            of_units_signed::<P>(true, v.units)
        } else {
            Small::infinite(true)
        }
    };
    let mirror = |(lo, hi): (Small<P>, Small<P>)| (opposite(hi), opposite(lo));
    // The values next to 1 and next to 2, and one far from 1.
    let above_one = [one + (one >> (P - 1)), 2 * one - (one >> (P - 1)), 3 * one];
    let below_one = [one - (one >> P), one / 2 + (one >> P), one / 8 * 3];
    for n in [i64::MAX, i64::MAX - 1, 1 << 40, (1 << 40) + 1, 1_000_003] {
        for (units, grows) in above_one
            .iter()
            .map(|&u| (u, true))
            .chain(below_one.iter().map(|&u| (u, false)))
        {
            for neg in [false, true] {
                let a = Small::<P>::finite(neg, units);
                for power in [n, -n] {
                    let magnitude = if grows == (power > 0) { beyond } else { vanishing };
                    let want = if neg && power % 2 != 0 {
                        mirror(magnitude)
                    } else {
                        magnitude
                    };
                    agree(
                        &format!("the power {power}"),
                        a,
                        a,
                        round::pown(a, power).unwrap(),
                        want,
                    );
                }
            }
        }
    }
    // i64::MIN has no positive counterpart.
    let a = Small::<P>::finite(true, above_one[0]);
    agree("the power i64::MIN", a, a, round::pown(a, i64::MIN).unwrap(), vanishing);
    // Powers of two are exact wherever they are in range, for any exponent.
    let two = Small::<P>::finite(true, 2 * one);
    for n in -40..=40i64 {
        let want = Small::bounds_of(&Rational::from(-2).pow(n).unwrap());
        agree(&format!("the power {n}"), two, two, round::pown(two, n).unwrap(), want);
    }
    agree(
        "the power 0",
        zero,
        zero,
        round::pown(zero, 0).unwrap(),
        (Small::finite(false, one), Small::finite(false, one)),
    );
    assert!(round::pown(Small::<P>::finite(true, 0), -3).is_none());
}

#[test]
fn every_pair_of_values_with_4_bits() {
    every_pair::<4>();
}

#[test]
fn every_pair_of_values_with_5_bits() {
    every_pair::<5>();
}

#[test]
#[ignore = "large: run optimized by npm run test:rust-core"]
fn every_pair_of_values_with_6_bits() {
    every_pair::<6>();
}

#[test]
fn every_value_by_itself() {
    every_value::<4>();
    every_value::<5>();
    every_value::<6>();
}

#[test]
fn whole_powers_of_every_value_with_4_bits() {
    every_power::<4>(12, 60);
    huge_powers::<4>();
}

#[test]
#[ignore = "large: run optimized by npm run test:rust-core"]
fn whole_powers_of_every_value_with_5_and_6_bits() {
    every_power::<5>(40, 420);
    every_power::<6>(40, 420);
    huge_powers::<5>();
    huge_powers::<6>();
}
