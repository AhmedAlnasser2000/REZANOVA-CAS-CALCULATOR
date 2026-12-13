// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The rounding code on doubles (K1 specification G3), against the exact rationals of G2: both bounds of every
//! operation are the exact result rounded once, down and up. The operands are generated from fixed seeds and placed
//! where the code and the format change behaviour: subnormals, both ends of the range, exact results, ties, results
//! at the overflow and underflow thresholds, and both zeros.

mod support;

use rezanova_graph::base::{Rational, Round};
use rezanova_graph::kernel::round::{self, Bounds};
use support::{LARGE, Rng, SMALL, next_down, next_up};

const TINY: f64 = f64::from_bits(1);

fn exact(x: f64) -> Rational {
    Rational::from_f64(x).unwrap_or_else(|| panic!("{x:e} is not finite"))
}

/// A zero bound is always `+0`.
fn plus_zero(x: f64) -> f64 {
    if x == 0.0 { 0.0 } else { x }
}

/// The exact result rounded once in each direction.
fn want(value: &Rational) -> (f64, f64) {
    (plus_zero(value.to_f64(Round::Down)), plus_zero(value.to_f64(Round::Up)))
}

fn same(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits()
}

fn agree(what: &str, a: f64, b: f64, got: Bounds<f64>, want: (f64, f64)) {
    assert!(
        same(got.lo, want.0) && same(got.hi, want.1),
        "{what} of {a:e} ({:#018x}) and {b:e} ({:#018x}): got [{:e}, {:e}], expected [{:e}, {:e}]",
        a.to_bits(),
        b.to_bits(),
        got.lo,
        got.hi,
        want.0,
        want.1
    );
}

/// `x` moved by `steps` doubles.
fn nudge(mut x: f64, steps: i64) -> f64 {
    for _ in 0..steps.abs() {
        let next = if steps > 0 { next_up(x) } else { next_down(x) };
        if !next.is_finite() {
            break;
        }
        x = next;
    }
    x
}

/// `2^k` for any `k` in the range of the doubles, subnormals included.
fn two_to(k: i64) -> f64 {
    assert!((-1074..=1023).contains(&k));
    if k >= -1022 {
        f64::from_bits(((k + 1023) as u64) << 52)
    } else {
        f64::from_bits(1 << (k + 1074))
    }
}

/// `x · 2^k`, in steps that stay in range (the last one may round: the operand only has to land near its target).
fn scaled(mut x: f64, mut k: i64) -> f64 {
    while k != 0 {
        let step = k.clamp(-1000, 1000);
        x *= two_to(step);
        k -= step;
    }
    x
}

/// A double between 1 and 2: any bits, the two ends, or a short significand.
fn significand(rng: &mut Rng) -> f64 {
    let fraction = match rng.below(4) {
        0 => 0,
        1 => (1 << 52) - 1,
        2 => rng.below(16) << 48,
        _ => rng.u64() & ((1 << 52) - 1),
    };
    f64::from_bits((1023 << 52) | fraction)
}

/// The exponents at which results change kind: the top of the range, the smallest normal number, the subnormals, and
/// half the smallest subnormal (a tie between it and zero).
const THRESHOLDS: [i64; 10] = [1024, 1023, 1022, -1021, -1022, -1023, -1073, -1074, -1075, -1076];

/// A pair of operands from several families.
fn pair(rng: &mut Rng) -> (f64, f64) {
    let sign = |rng: &mut Rng, x: f64| if rng.flip() { -x } else { x };
    match rng.below(8) {
        0 | 1 => (rng.double(), rng.double()),
        2 => {
            // Close to each other: cancellation in a sum, a quotient next to 1.
            let a = rng.double();
            let b = nudge(a, rng.range(-3, 3));
            (a, sign(rng, b))
        }
        3 => {
            // The same significand a few places apart: ties in a sum.
            let a = scaled(significand(rng), rng.range(-1000, 900));
            let b = nudge(scaled(a, rng.range(-56, 56)), rng.range(-2, 2));
            (a, sign(rng, b))
        }
        4 => {
            // A product at a threshold: b is next to t·2^k / a, with a on the side that keeps b in range.
            let k = THRESHOLDS[rng.below(10) as usize];
            let a = scaled(significand(rng), k.signum() * rng.range(2, 400));
            let b = nudge(scaled(significand(rng) / a, k), rng.range(-2, 2));
            (sign(rng, a), sign(rng, b))
        }
        5 => {
            // A quotient at a threshold: a is next to t·2^k · b, with b on the side that keeps a in range.
            let k = THRESHOLDS[rng.below(10) as usize];
            let b = scaled(significand(rng), -k.signum() * rng.range(2, 400));
            let a = nudge(scaled(significand(rng) * b, k), rng.range(-2, 2));
            (sign(rng, a), sign(rng, b))
        }
        6 => {
            // A sum at the top of the range: half the last place of the largest double is 2^970.
            let a = nudge(f64::MAX, -rng.range(0, 3));
            let b = nudge(scaled(significand(rng), 970 + rng.range(-2, 53)), rng.range(-2, 2));
            if rng.flip() { (a, b) } else { (-b, -a) }
        }
        _ => {
            // Exact results: whole numbers, and a multiple of the other operand.
            let b = rng.range(-1000, 1000) as f64;
            let a = if rng.flip() {
                b * rng.range(-1000, 1000) as f64
            } else {
                rng.range(-100_000, 100_000) as f64
            };
            let k = rng.range(-40, 40);
            (scaled(a, k), scaled(b, if rng.flip() { k } else { 0 }))
        }
    }
}

/// How often each kind of result was met by the sums, the products and the quotients (in that order), so a test can
/// say that its generated operands reached them all.
#[derive(Default, Debug)]
struct Seen {
    exact: [u64; 3],
    inexact: [u64; 3],
    next_to_zero: [u64; 3],
    subnormal: [u64; 3],
    overflow: [u64; 3],
}

impl Seen {
    fn note(&mut self, operation: usize, (lo, hi): (f64, f64)) {
        let kind = if same(lo, hi) {
            &mut self.exact
        } else if lo.is_infinite() || hi.is_infinite() {
            &mut self.overflow
        } else if lo == 0.0 || hi == 0.0 {
            &mut self.next_to_zero
        } else if lo.abs() < f64::MIN_POSITIVE {
            &mut self.subnormal
        } else {
            &mut self.inexact
        };
        kind[operation] += 1;
    }

    /// Every kind for the products and the quotients; a sum is exact wherever it is subnormal, so it has three.
    fn all_kinds(&self) -> bool {
        let reached = |kind: &[u64; 3]| kind[1] > 0 && kind[2] > 0;
        [
            &self.exact,
            &self.inexact,
            &self.next_to_zero,
            &self.subnormal,
            &self.overflow,
        ]
        .into_iter()
        .all(reached)
            && self.exact[0] > 0
            && self.inexact[0] > 0
            && self.overflow[0] > 0
    }
}

fn check_pair(a: f64, b: f64, seen: &mut Seen) {
    let (x, y) = (exact(a), exact(b));
    let sum = want(&(&x + &y));
    agree("the sum", a, b, round::add(a, b), sum);
    seen.note(0, sum);
    agree("the difference", a, b, round::sub(a, b), want(&(&x - &y)));
    let product = want(&(&x * &y));
    agree("the product", a, b, round::mul(a, b), product);
    seen.note(1, product);
    let Some(quotient) = x.checked_div(&y) else {
        assert!(round::div(a, b).is_none() && round::rem(a, b).is_none() && round::modulo(a, b).is_none());
        return;
    };
    agree("the quotient", a, b, round::div(a, b).unwrap(), want(&quotient));
    seen.note(2, want(&quotient));

    // x − y·trunc(x/y) is always a double; x − y·⌊x/y⌋ is not.
    let whole = if quotient.is_negative() {
        quotient.ceil()
    } else {
        quotient.floor()
    };
    let truncated = &x - &(&y * &Rational::from_integer(whole));
    let got = round::rem(a, b).unwrap();
    assert!(
        exact(got) == truncated && (got != 0.0 || same(got, 0.0)),
        "the remainder of {a:e} by {b:e}: got {got:e}"
    );
    let floored = &x - &(&y * &Rational::from_integer(quotient.floor()));
    agree(
        "the floored remainder",
        a,
        b,
        round::modulo(a, b).unwrap(),
        want(&floored),
    );
}

fn check_root(a: f64) {
    let Some(Bounds { lo, hi }) = round::sqrt(a) else {
        assert!(a < 0.0, "the root of {a:e} is defined");
        return;
    };
    assert!(a >= 0.0, "the root of {a:e} is not defined");
    let x = exact(a);
    let (below, above) = (exact(lo), exact(hi));
    let (below, above) = (&below * &below, &above * &above);
    let fits = if same(lo, hi) {
        below == x
    } else {
        same(hi, next_up(lo)) && below < x && x < above
    };
    assert!(
        fits && lo >= 0.0 && !same(lo, -0.0),
        "the root of {a:e}: got [{lo:e}, {hi:e}]"
    );
}

fn check_whole(a: f64) {
    let x = exact(a);
    let floor = Rational::from_integer(x.floor());
    let ceil = Rational::from_integer(x.ceil());
    let twice = &(&x - &floor) + &(&x - &floor);
    let nearest = match twice.cmp(&Rational::from(1)) {
        core::cmp::Ordering::Less => floor.clone(),
        core::cmp::Ordering::Greater => ceil.clone(),
        core::cmp::Ordering::Equal => {
            if floor.numerator().is_even() {
                floor.clone()
            } else {
                ceil.clone()
            }
        }
    };
    let trunc = if x.is_negative() { ceil.clone() } else { floor.clone() };
    for (what, got, want) in [
        ("floor", round::floor(a), floor),
        ("ceil", round::ceil(a), ceil),
        ("trunc", round::trunc(a), trunc),
        ("round", round::round(a), nearest),
    ] {
        assert!(exact(got) == want && !same(got, -0.0), "{what} of {a:e}: got {got:e}");
    }
    // The neighbours, from the bit pattern.
    let after = if a == f64::MAX {
        f64::INFINITY
    } else {
        plus_zero(next_up(a))
    };
    let before = if a == f64::MIN {
        f64::NEG_INFINITY
    } else {
        plus_zero(next_down(a))
    };
    assert!(
        same(round::succ(a), after),
        "the double after {a:e}: got {:e}",
        round::succ(a)
    );
    assert!(
        same(round::pred(a), before),
        "the double before {a:e}: got {:e}",
        round::pred(a)
    );
    assert!(same(round::negate(a), plus_zero(-a)));
}

fn check_power(x: f64, n: i64) {
    let got = round::pown(x, n);
    let Some(power) = exact(x).pow(n) else {
        assert!(
            x == 0.0 && n < 0 && got.is_none(),
            "{x:e} to the power {n}: got {got:?}"
        );
        return;
    };
    let want = want(&power);
    agree(&format!("the power {n}"), x, x, got.unwrap(), want);
    agree(
        &format!("the power {n} from one bit"),
        x,
        x,
        round::pown_from(x, n, 1).unwrap(),
        want,
    );
}

fn pairs(seed: u64, count: usize) {
    let mut rng = Rng::new(seed);
    let mut seen = Seen::default();
    for _ in 0..count {
        let (a, b) = pair(&mut rng);
        assert!(
            a.is_finite() && b.is_finite(),
            "the generator left the range: {a:e}, {b:e}"
        );
        check_pair(a, b, &mut seen);
        check_root(a);
        check_root(b.abs());
        check_whole(a);
    }
    assert!(
        seen.all_kinds(),
        "the generated operands missed a kind of result: {seen:?}"
    );
    std::println!("{count} pairs, by kind (sums, products, quotients): {seen:?}");
}

fn powers(seed: u64, count: usize) {
    let mut rng = Rng::new(seed);
    for i in 0..count {
        // Any double to a small power.
        check_power(rng.double(), rng.range(-6, 6));
        // A short significand to a larger power: exact results, and results one bit too long.
        let short = scaled(rng.range(-5000, 5000) as f64, rng.range(-30, 30));
        check_power(short, rng.range(-70, 70));
        // Next to 1, where a large power stays in range.
        if i % 50 == 0 {
            check_power(nudge(1.0, rng.range(-40, 40)), rng.range(-3000, 3000));
            check_power(-scaled(significand(&mut rng), rng.range(-1, 0)), rng.range(-700, 700));
        }
    }
}

/// The code forms `m^n` exactly while `n · (bitlen(m) − 1) < 53` and encloses it beyond: every power on both sides
/// of that point, for small odd `m` far past it and for every length of `m` right at it.
#[test]
fn powers_on_both_sides_of_the_exact_branch() {
    let mut rng = Rng::new(0x6733_0005);
    for m in (3..64i64).step_by(2) {
        for n in -150..=150 {
            let x = scaled(m as f64, rng.range(-20, 20));
            check_power(if rng.flip() { -x } else { x }, n);
        }
    }
    for width in 2..=53u32 {
        let (least, most) = ((1u64 << (width - 1)) | 1, (1u64 << width) - 1);
        let any = least | (rng.u64() & most);
        let at = i64::from(53 / (width - 1));
        for m in [least, most, any] {
            for n in (at - 2).max(1)..=at + 2 {
                let x = scaled(m as f64, rng.range(-30, 30));
                check_power(x, n);
                check_power(-x, -n);
            }
        }
    }
}

#[test]
fn the_platform_rounds_as_ieee_754_says() {
    // Subnormals are on (no flush to zero), and a tie goes to the even neighbour.
    assert!(same(TINY + TINY, f64::from_bits(2)));
    assert!(same(TINY * 0.5, 0.0));
    assert!(same(f64::from_bits(3) * 0.5, f64::from_bits(2)));
    assert!(same(f64::MIN_POSITIVE - TINY, f64::from_bits((1 << 52) - 1)));
    assert!(same(f64::MAX + two_to(969), f64::MAX));
    assert!(same(f64::MAX + two_to(970), f64::INFINITY));
    // The correctly rounded root, and the exact whole-number operations.
    assert!(same(2f64.sqrt(), f64::from_bits(0x3FF6_A09E_667F_3BCD)));
    assert!(same((-2.5f64).floor(), -3.0) && same((-2.5f64).ceil(), -2.0) && same((-2.5f64).trunc(), -2.0));
    assert!(same(2.5f64.round_ties_even(), 2.0) && same(3.5f64.round_ties_even(), 4.0));
}

#[test]
fn named_cases() {
    let b = |lo: f64, hi: f64| (lo, hi);
    // 0.1 + 0.2 lies between the double 0.3 and the next one.
    agree("the sum", 0.1, 0.2, round::add(0.1, 0.2), b(0.3, 0.30000000000000004));
    agree(
        "the quotient",
        1.0,
        3.0,
        round::div(1.0, 3.0).unwrap(),
        b(
            f64::from_bits(0x3FD5_5555_5555_5555),
            f64::from_bits(0x3FD5_5555_5555_5556),
        ),
    );
    agree(
        "the root",
        2.0,
        2.0,
        round::sqrt(2.0).unwrap(),
        b(
            f64::from_bits(0x3FF6_A09E_667F_3BCC),
            f64::from_bits(0x3FF6_A09E_667F_3BCD),
        ),
    );
    // Overflow: the result lies between the largest double and the infinity.
    agree(
        "the sum",
        f64::MAX,
        f64::MAX,
        round::add(f64::MAX, f64::MAX),
        b(f64::MAX, f64::INFINITY),
    );
    agree(
        "the sum",
        f64::MIN,
        f64::MIN,
        round::add(f64::MIN, f64::MIN),
        b(f64::NEG_INFINITY, f64::MIN),
    );
    agree(
        "the sum",
        f64::MAX,
        TINY,
        round::add(f64::MAX, TINY),
        b(f64::MAX, f64::INFINITY),
    );
    agree(
        "the product",
        f64::MAX,
        2.0,
        round::mul(f64::MAX, 2.0),
        b(f64::MAX, f64::INFINITY),
    );
    agree(
        "the product",
        f64::MAX,
        -2.0,
        round::mul(f64::MAX, -2.0),
        b(f64::NEG_INFINITY, f64::MIN),
    );
    agree(
        "the quotient",
        1.0,
        TINY,
        round::div(1.0, TINY).unwrap(),
        b(f64::MAX, f64::INFINITY),
    );
    // Underflow: between zero and the smallest subnormal, and a zero bound is +0.
    agree("the product", TINY, 0.5, round::mul(TINY, 0.5), b(0.0, TINY));
    agree("the product", -TINY, 0.25, round::mul(-TINY, 0.25), b(-TINY, 0.0));
    agree(
        "the quotient",
        TINY,
        -3.0,
        round::div(TINY, -3.0).unwrap(),
        b(-TINY, 0.0),
    );
    agree(
        "the quotient",
        TINY,
        f64::MAX,
        round::div(TINY, f64::MAX).unwrap(),
        b(0.0, TINY),
    );
    // Zeros: -0 is read as zero, and every zero result is +0.
    for (a, z) in [(5.0, 0.0), (5.0, -0.0), (-5.0, -0.0), (0.0, -0.0), (-0.0, -0.0)] {
        agree("the product", a, z, round::mul(a, z), b(0.0, 0.0));
        agree("the quotient", z, a, round::div(z, 5.0).unwrap(), b(0.0, 0.0));
        agree("the sum", z, z, round::add(z, -z), b(0.0, 0.0));
        agree("the sum", z, z, round::add(z, z), b(0.0, 0.0));
        agree("the root", z, z, round::sqrt(z).unwrap(), b(0.0, 0.0));
        assert!(round::div(a, z).is_none() && round::modulo(a, z).is_none() && round::rem(a, z).is_none());
        assert!(same(round::rem(z, 5.0).unwrap(), 0.0));
        assert!(same(round::floor(z), 0.0) && same(round::ceil(z), 0.0) && same(round::trunc(z), 0.0));
        assert!(same(round::succ(z), TINY) && same(round::pred(z), -TINY) && same(round::negate(z), 0.0));
    }
    agree("the sum", 1.0, -1.0, round::add(1.0, -1.0), b(0.0, 0.0));
    assert!(same(round::ceil(-0.5), 0.0) && same(round::trunc(-0.5), 0.0) && same(round::round(-0.5), 0.0));
    assert!(same(round::round(0.5), 0.0) && same(round::round(1.5), 2.0) && same(round::round(-2.5), -2.0));
    assert!(same(round::succ(-TINY), 0.0) && same(round::pred(TINY), 0.0));
    assert!(same(round::succ(f64::MAX), f64::INFINITY) && same(round::succ(f64::INFINITY), f64::INFINITY));
    assert!(same(round::succ(f64::NEG_INFINITY), f64::MIN) && same(round::pred(f64::INFINITY), f64::MAX));
    assert!(same(round::pred(f64::MIN), f64::NEG_INFINITY) && same(round::pred(f64::NEG_INFINITY), f64::NEG_INFINITY));
    assert!(same(round::succ(1.0), 1.0 + f64::EPSILON) && same(round::pred(1.0), 1.0 - f64::EPSILON / 2.0));
    assert!(
        same(round::negate(f64::INFINITY), f64::NEG_INFINITY) && same(round::negate(f64::NEG_INFINITY), f64::INFINITY)
    );
    assert!(round::sqrt(-TINY).is_none() && round::sqrt(-1.0).is_none());
}

#[test]
fn named_remainders() {
    let b = |lo: f64, hi: f64| (lo, hi);
    assert!(same(round::rem(-7.5, 2.0).unwrap(), -1.5) && same(round::rem(7.5, -2.0).unwrap(), 1.5));
    assert!(same(round::rem(6.0, 3.0).unwrap(), 0.0) && same(round::rem(-6.0, 3.0).unwrap(), 0.0));
    agree(
        "the floored remainder",
        -1.0,
        3.0,
        round::modulo(-1.0, 3.0).unwrap(),
        b(2.0, 2.0),
    );
    agree(
        "the floored remainder",
        5.5,
        -2.0,
        round::modulo(5.5, -2.0).unwrap(),
        b(-0.5, -0.5),
    );
    agree(
        "the floored remainder",
        -6.0,
        3.0,
        round::modulo(-6.0, 3.0).unwrap(),
        b(0.0, 0.0),
    );
    agree(
        "the floored remainder",
        6.0,
        -3.0,
        round::modulo(6.0, -3.0).unwrap(),
        b(0.0, 0.0),
    );
    // 1e300 is a whole number, and its remainder by 3 is exact however far apart the operands are.
    let far = round::modulo(1e300, 3.0).unwrap();
    assert!(same(far.lo, far.hi) && (0.0..3.0).contains(&far.lo) && same(far.lo, round::trunc(far.lo)));
    agree(
        "the floored remainder",
        1e300,
        3.0,
        far,
        want(
            &(&exact(1e300)
                - &(&exact(3.0) * &Rational::from_integer(exact(1e300).checked_div(&exact(3.0)).unwrap().floor()))),
        ),
    );
    // A tiny negative number modulo 1 is just below 1, which is not a double: the one case with two bounds.
    agree(
        "the floored remainder",
        -1e-300,
        1.0,
        round::modulo(-1e-300, 1.0).unwrap(),
        b(1.0 - f64::EPSILON / 2.0, 1.0),
    );
    agree(
        "the floored remainder",
        TINY,
        -f64::MAX,
        round::modulo(TINY, -f64::MAX).unwrap(),
        b(f64::MIN, next_up(f64::MIN)),
    );
    assert!(same(round::rem(f64::MAX, TINY).unwrap(), 0.0) && same(round::rem(TINY, f64::MAX).unwrap(), TINY));
}

#[test]
fn named_powers() {
    let b = |lo: f64, hi: f64| (lo, hi);
    let p = |x: f64, n: i64| round::pown(x, n).unwrap();
    // 0⁰ = 1 (owner's decision); zero to a negative power is not defined.
    agree("the power 0", 0.0, 0.0, p(0.0, 0), b(1.0, 1.0));
    agree("the power 0", -0.0, 0.0, p(-0.0, 0), b(1.0, 1.0));
    agree("the power 0", -7.25, 0.0, p(-7.25, 0), b(1.0, 1.0));
    agree("the power 5", -0.0, 0.0, p(-0.0, 5), b(0.0, 0.0));
    assert!(round::pown(0.0, -1).is_none() && round::pown(-0.0, -2).is_none() && round::pown(0.0, i64::MIN).is_none());
    agree("the power 1", -TINY, 0.0, p(-TINY, 1), b(-TINY, -TINY));
    // Powers of two are exact up to the ends of the range, and bracketed beyond them.
    agree("the power", 2.0, 0.0, p(2.0, 1023), b(two_to(1023), two_to(1023)));
    agree("the power", 2.0, 0.0, p(2.0, 1024), b(f64::MAX, f64::INFINITY));
    agree("the power", -2.0, 0.0, p(-2.0, 1025), b(f64::NEG_INFINITY, f64::MIN));
    agree("the power", 2.0, 0.0, p(2.0, -1074), b(TINY, TINY));
    agree("the power", 2.0, 0.0, p(2.0, -1075), b(0.0, TINY));
    agree("the power", -2.0, 0.0, p(-2.0, -1075), b(-TINY, 0.0));
    agree("the power", 0.5, 0.0, p(0.5, i64::MAX), b(0.0, TINY));
    agree("the power", -0.5, 0.0, p(-0.5, i64::MIN), b(f64::MAX, f64::INFINITY));
    // 10^22 is a double. 10^23 is not: the double written 1e23 is just below it, and the next one is above it.
    agree("the power", 10.0, 0.0, p(10.0, 22), b(1e22, 1e22));
    agree("the power", 10.0, 0.0, p(10.0, 23), b(1e23, 1.0000000000000001e23));
    agree(
        "the power",
        3.0,
        0.0,
        p(3.0, 33),
        b(5559060566555523.0, 5559060566555523.0),
    );
    agree(
        "the power",
        3.0,
        0.0,
        p(3.0, 34),
        want(&Rational::from(3).pow(34).unwrap()),
    );
    agree("the power", 10.0, 0.0, p(10.0, -1), b(0.09999999999999999, 0.1));
    // Too large to form exactly: a little above 1 to a huge power overflows, a little below 1 vanishes.
    let (above, below) = (1.0 + two_to(-48), 1.0 - two_to(-48));
    for n in [i64::MAX, 1 << 62, (1 << 61) + 1] {
        agree("the power", above, 0.0, p(above, n), b(f64::MAX, f64::INFINITY));
        agree("the power", above, 0.0, p(above, -n), b(0.0, TINY));
        agree("the power", below, 0.0, p(below, n), b(0.0, TINY));
        agree("the power", below, 0.0, p(below, -n), b(f64::MAX, f64::INFINITY));
        let odd = n % 2 != 0;
        agree(
            "the power",
            -above,
            0.0,
            p(-above, n),
            if odd {
                b(f64::NEG_INFINITY, f64::MIN)
            } else {
                b(f64::MAX, f64::INFINITY)
            },
        );
        agree(
            "the power",
            -below,
            0.0,
            p(-below, n),
            if odd { b(-TINY, 0.0) } else { b(0.0, TINY) },
        );
    }
    // Huge powers that stay in range. The exact rationals cannot form them (2^62 multiplications of 53 bits); the
    // expected bounds were computed apart from this code, with 120-digit decimal arithmetic (exp(n·ln x)), each
    // result at least 10^-4 of the gap away from both bounds.
    for (x, n, lo) in [
        (0x3FEF_FFFF_FFFF_FFFFu64, 1i64 << 62, 0x11C4_4109_EDB2_088Fu64),
        (0x3FF0_0000_0000_0001, (1 << 61) + 1, 0x6E19_4765_04BA_839B),
        (0x3FF0_0000_0000_0001, 1 << 20, 0x3FF0_0000_0010_0000),
        (0x3FEF_FFFF_FFFF_FFFF, -(1 << 61) - 1, 0x5704_1C7A_8814_BF0B),
        (0x3FF0_0000_0006_DF38, 1_000_000_000_007, 0x48F3_4955_0EF1_6246),
        (0x3FEF_FFFF_CA50_1ACB, -1_000_000_001, 0x48F3_4950_FC45_9994),
    ] {
        let x = f64::from_bits(x);
        let want = b(f64::from_bits(lo), f64::from_bits(lo + 1));
        agree(&format!("the power {n}"), x, 0.0, p(x, n), want);
        agree(
            &format!("the power {n} from one bit"),
            x,
            0.0,
            round::pown_from(x, n, 1).unwrap(),
            want,
        );
        agree(
            &format!("the power {n}, negated"),
            -x,
            0.0,
            p(-x, n),
            if n % 2 == 0 { want } else { (-want.1, -want.0) },
        );
    }
}

#[test]
fn generated_operands_against_the_exact_rationals() {
    pairs(0x6733_0001, SMALL);
}

#[test]
#[ignore = "large: run optimized by npm run test:rust-core"]
fn generated_operands_against_the_exact_rationals_large() {
    pairs(0x6733_0002, 10 * LARGE);
}

#[test]
fn generated_powers_against_the_exact_rationals() {
    powers(0x6733_0003, SMALL / 5);
}

#[test]
#[ignore = "large: run optimized by npm run test:rust-core"]
fn generated_powers_against_the_exact_rationals_large() {
    powers(0x6733_0004, LARGE / 2);
}
