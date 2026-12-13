// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Directed rounding and the early-stopping extended GCD (W0A-9 BIGINT4) through the public API: `shr_round`
//! against the division modes, `to_f64_scaled` and `to_f64_round` by exact checks on the decoded doubles, and
//! `ext_gcd_until` against Euclid's sequence in every tier, with its cofactor bounds and rational reconstruction.
//! Run for 64-bit and 32-bit (`limb32`) digits.

mod common;

use common::{Mix, operand, random_int, random_nonzero, with_bits};
use rezanova_bigint::tiers::{self, threshold};
use rezanova_bigint::{BigInt, EuclidStop, Round};

const DIRS: [Round; 4] = [Round::Down, Round::Up, Round::TowardZero, Round::Nearest];

fn pow2(k: u64) -> BigInt {
    BigInt::ONE.shl(k)
}

// ---------- shr_round ----------

fn shr_reference(a: &BigInt, k: u64, dir: Round) -> (BigInt, bool) {
    let d = pow2(k);
    let (q, r) = a.div_rem_floor(&d);
    let inexact = !r.is_zero();
    let q = match dir {
        Round::Down => q,
        Round::Up => {
            if inexact {
                &q + &BigInt::ONE
            } else {
                q
            }
        }
        Round::TowardZero => a.div_rem_trunc(&d).0,
        Round::Nearest => {
            let twice = &r + &r;
            if twice > d || (twice == d && q.is_odd()) {
                &q + &BigInt::ONE
            } else {
                q
            }
        }
    };
    (q, inexact)
}

fn check_shr(a: &BigInt, k: u64) {
    for dir in DIRS {
        assert_eq!(
            a.shr_round(k, dir),
            shr_reference(a, k, dir),
            "shr_round({a}, {k}, {dir:?})"
        );
    }
    assert_eq!(
        a.shr_round(k, Round::Down).0,
        a.shr_floor(k),
        "Down is shr_floor: {a} {k}"
    );
}

#[test]
fn shr_round_matches_the_division_modes() {
    let mut edges = vec![
        BigInt::ZERO,
        BigInt::ONE,
        BigInt::from(2),
        BigInt::from(3),
        pow2(63),
        pow2(64),
    ];
    edges.push(&pow2(64) - &BigInt::ONE);
    edges.push(&pow2(128) + &BigInt::ONE);
    for e in edges.clone() {
        edges.push(-e);
    }
    for a in &edges {
        for k in [0, 1, 2, 31, 32, 33, 63, 64, 65, 127, 128, 129, 200] {
            check_shr(a, k);
        }
    }
    // Exact halves: odd and even quotients, both signs.
    for q in -6i64..=6 {
        for k in [1u64, 5, 64, 70] {
            let a = &(&BigInt::from(q) * &pow2(k)) + &pow2(k - 1);
            check_shr(&a, k);
        }
    }
    let mut g = Mix::new(0xb164_0001);
    for i in 0..20_000 {
        let a = random_int(&mut g, if i % 10 == 0 { 2000 } else { 300 });
        let k = g.below(if i % 7 == 0 { 2200 } else { 320 });
        check_shr(&a, k);
    }
}

// ---------- to_f64_scaled ----------

/// An exact dyadic value `n·2^e`.
#[derive(Clone)]
struct Dyadic(BigInt, i64);

fn cmp_dyadic(a: &Dyadic, b: &Dyadic) -> core::cmp::Ordering {
    let e = a.1.min(b.1);
    let x = a.0.shl((a.1 - e) as u64);
    let y = b.0.shl((b.1 - e) as u64);
    x.cmp(&y)
}

/// A finite non-negative double as `mantissa·2^exponent`; +∞ is taken as 2^1024 (the step after the largest finite).
fn decode(x: f64) -> Dyadic {
    assert!(!x.is_nan() && x >= 0.0, "decode {x}");
    if x.is_infinite() {
        return Dyadic(BigInt::ONE, 1024);
    }
    let bits = x.to_bits();
    let exp = ((bits >> 52) & 0x7FF) as i64;
    let frac = bits & ((1 << 52) - 1);
    if exp == 0 {
        Dyadic(BigInt::from(frac), -1074)
    } else {
        Dyadic(BigInt::from(frac | (1 << 52)), exp - 1075)
    }
}

/// The next double above a non-negative finite one (+∞ after the largest finite).
fn next_up(x: f64) -> f64 {
    f64::from_bits(x.to_bits() + 1)
}

fn next_down(x: f64) -> f64 {
    if x == 0.0 { 0.0 } else { f64::from_bits(x.to_bits() - 1) }
}

/// The refusal rule of the specification (§2.2), worked out independently of the crate.
fn refused(m: &BigInt, exp2: i64, sticky: bool, dir: Round) -> bool {
    if !sticky {
        return false;
    }
    let l = i128::from(m.bit_len());
    if l == 0 {
        return true;
    }
    let top = l - 1 + i128::from(exp2);
    if top >= 1024 {
        return false;
    }
    let p = if top >= -1022 { 53 } else { top + 1075 };
    l < p || (l == p && dir == Round::Nearest)
}

/// Checks a non-negative magnitude `m` (> 0 or with `sticky`) in all four directions.
fn check_scaled_positive(m: &BigInt, exp2: i64, sticky: bool) {
    let what = format!("to_f64_scaled({m}, {exp2}, {sticky})");
    let lo = Dyadic(m.clone(), exp2);
    let hi = Dyadic(m + &BigInt::ONE, exp2);
    let results = DIRS.map(|d| m.to_f64_scaled(exp2, sticky, d));
    for (dir, res) in DIRS.iter().zip(results) {
        assert_eq!(res.is_none(), refused(m, exp2, sticky, *dir), "refusal {dir:?}: {what}");
    }
    let [down, up, toward, nearest] = results;
    if let Some(down) = down {
        assert!(down.is_finite() && down >= 0.0, "Down is finite: {what}");
        assert!(cmp_dyadic(&decode(down), &lo).is_le(), "Down ≤ value: {what}");
        // Above the largest finite double there is no next double: Down stops there for any larger value.
        let above = decode(next_up(down));
        if next_up(down).is_infinite() {
        } else if sticky {
            assert!(cmp_dyadic(&above, &hi).is_ge(), "next(Down) ≥ upper end: {what}");
        } else {
            assert!(cmp_dyadic(&above, &lo).is_gt(), "next(Down) > value: {what}");
        }
        assert_eq!(
            toward.map(f64::to_bits),
            Some(down.to_bits()),
            "TowardZero is Down when positive: {what}"
        );
    }
    if let Some(up) = up {
        let up_d = decode(up);
        if sticky {
            assert!(
                up.is_infinite() || cmp_dyadic(&up_d, &hi).is_ge(),
                "Up ≥ upper end: {what}"
            );
            if up > 0.0 {
                assert!(
                    cmp_dyadic(&decode(next_down(up)), &lo).is_le(),
                    "prev(Up) ≤ lower end: {what}"
                );
            }
        } else {
            assert!(up.is_infinite() || cmp_dyadic(&up_d, &lo).is_ge(), "Up ≥ value: {what}");
            if up > 0.0 {
                assert!(
                    cmp_dyadic(&decode(next_down(up)), &lo).is_lt(),
                    "prev(Up) < value: {what}"
                );
            }
        }
        if let Some(down) = down {
            let exact = down.to_bits() == up.to_bits();
            assert!(
                exact || next_up(down).to_bits() == up.to_bits(),
                "Up follows Down: {what}"
            );
            assert!(!(exact && sticky), "never exact with sticky: {what}");
            if let Some(n) = nearest {
                // The midpoint between Down and Up (+∞ counted as 2^1024).
                let (d, u) = (decode(down), decode(up));
                let e = d.1.min(u.1) - 1;
                let mid = Dyadic(&d.0.shl((d.1 - e) as u64 - 1) + &u.0.shl((u.1 - e) as u64 - 1), e);
                let want = if exact {
                    down
                } else if sticky {
                    if cmp_dyadic(&hi, &mid).is_le() { down } else { up }
                } else {
                    match cmp_dyadic(&lo, &mid) {
                        core::cmp::Ordering::Less => down,
                        core::cmp::Ordering::Greater => up,
                        core::cmp::Ordering::Equal => {
                            if up.is_infinite() || up.to_bits() & 1 == 0 {
                                up
                            } else {
                                down
                            }
                        }
                    }
                };
                assert_eq!(n.to_bits(), want.to_bits(), "Nearest: {what}");
            }
        }
    }
}

fn check_scaled(m: &BigInt, exp2: i64, sticky: bool) {
    let a = m.abs();
    check_scaled_positive(&a, exp2, sticky);
    if !m.is_zero() {
        // Negative values mirror positive ones.
        let n = -a.clone();
        for (neg_dir, pos_dir) in [
            (Round::Down, Round::Up),
            (Round::Up, Round::Down),
            (Round::TowardZero, Round::TowardZero),
            (Round::Nearest, Round::Nearest),
        ] {
            let got = n.to_f64_scaled(exp2, sticky, neg_dir).map(f64::to_bits);
            let want = a.to_f64_scaled(exp2, sticky, pos_dir).map(|x| (-x).to_bits());
            assert_eq!(got, want, "mirror {neg_dir:?}: -{a} {exp2} {sticky}");
        }
    }
}

#[test]
fn to_f64_scaled_edges() {
    let one = BigInt::ONE;
    let mut values = vec![
        one.clone(),
        BigInt::from(3),
        &pow2(53) - &one,
        pow2(53),
        &pow2(53) + &one,
    ];
    values.push(&pow2(54) + &BigInt::from(2));
    values.push(&pow2(54) + &one);
    values.push(&pow2(55) + &BigInt::from(4));
    values.push(&pow2(53) - &BigInt::from(2)); // 53 bits, all ones but the last
    values.push(&pow2(64) - &one);
    values.push(&pow2(200) - &one);
    for v in &values {
        for e in [
            -1200, -1130, -1100, -1080, -1076, -1075, -1074, -1073, -1060, -1023, -1022, -1021, -100, -53, -1, 0, 1,
            100, 970, 971, 972, 1000, 1023, 1024,
        ] {
            for sticky in [false, true] {
                check_scaled(v, e, sticky);
            }
        }
    }
    // The largest finite double, Nearest's overflow point and the step past it.
    let max = &(&pow2(53) - &one) * &pow2(971);
    for v in [
        &max - &one,
        max.clone(),
        &max + &one,
        &pow2(1024) - &pow2(970),
        pow2(1024),
    ] {
        for sticky in [false, true] {
            check_scaled(&v, 0, sticky);
        }
    }
    let ones53 = &pow2(53) - &one;
    assert_eq!(ones53.to_f64_scaled(971, true, Round::Down), Some(f64::MAX));
    assert_eq!(ones53.to_f64_scaled(971, true, Round::Up), Some(f64::INFINITY));
    assert_eq!(ones53.to_f64_scaled(971, true, Round::Nearest), None);
    // The smallest normal and subnormal doubles, and the tie at 2^−1075.
    assert_eq!(one.to_f64_scaled(-1022, false, Round::Nearest), Some(f64::MIN_POSITIVE));
    assert_eq!(one.to_f64_scaled(-1074, false, Round::Down), Some(f64::from_bits(1)));
    assert_eq!(one.to_f64_scaled(-1075, false, Round::Nearest), Some(0.0));
    assert_eq!(one.to_f64_scaled(-1075, false, Round::Up), Some(f64::from_bits(1)));
    assert_eq!(
        BigInt::from(-1)
            .to_f64_scaled(-1075, false, Round::Nearest)
            .map(f64::to_bits),
        Some((-0.0f64).to_bits())
    );
    assert_eq!(
        BigInt::from(3).to_f64_scaled(-1076, false, Round::Nearest),
        Some(f64::from_bits(1))
    );
    // Zero: +0.0 without sticky, refused with it.
    for dir in DIRS {
        assert_eq!(BigInt::ZERO.to_f64_scaled(5, false, dir).map(f64::to_bits), Some(0u64));
        assert_eq!(BigInt::ZERO.to_f64_scaled(5, true, dir), None);
    }
    // The extremes of the exponent.
    for dir in DIRS {
        assert!(one.to_f64_scaled(i64::MAX, true, dir).is_some());
        assert!(one.to_f64_scaled(i64::MIN, true, dir).is_some());
    }
    assert_eq!(one.to_f64_scaled(i64::MAX, false, Round::TowardZero), Some(f64::MAX));
    assert_eq!(one.to_f64_scaled(i64::MIN, true, Round::Up), Some(f64::from_bits(1)));
    assert_eq!(
        BigInt::from(-1)
            .to_f64_scaled(i64::MIN, true, Round::Up)
            .map(f64::to_bits),
        Some((-0.0f64).to_bits())
    );
}

#[test]
fn to_f64_scaled_random() {
    let mut g = Mix::new(0xb164_0002);
    for i in 0..30_000 {
        let bits = g.below(if i % 9 == 0 { 400 } else { 120 });
        let m = with_bits(&mut g, bits);
        let exp2 = g.below(2400) as i64 - 1250;
        check_scaled(&m, exp2, g.coin());
    }
}

#[test]
fn to_f64_round_and_to_f64() {
    let mut g = Mix::new(0xb164_0003);
    for i in 0..20_000 {
        let a = random_int(&mut g, if i % 10 == 0 { 1500 } else { 200 });
        assert_eq!(
            a.to_f64_round(Round::Nearest).to_bits(),
            a.to_f64().to_bits(),
            "nearest is to_f64: {a}"
        );
        for dir in DIRS {
            assert_eq!(
                a.to_f64_round(dir).to_bits(),
                a.to_f64_scaled(0, false, dir).unwrap().to_bits()
            );
        }
        check_scaled(&a, 0, false);
    }
}

#[test]
fn fractions_with_the_documented_quotient_never_refuse() {
    let mut g = Mix::new(0xb164_0004);
    for _ in 0..5_000 {
        let n = random_nonzero(&mut g, 300);
        let d = random_nonzero(&mut g, 300).abs();
        let s = (55 + d.bit_len() as i64 - n.bit_len() as i64).max(0) as u64;
        let (q, r) = n.abs().shl(s).div_rem_trunc(&d);
        let q = if n.is_negative() { -q } else { q };
        for dir in DIRS {
            assert!(
                q.to_f64_scaled(-(s as i64), !r.is_zero(), dir).is_some(),
                "{n}/{d} {dir:?}"
            );
        }
        check_scaled(&q, -(s as i64), !r.is_zero());
    }
}

// ---------- ext_gcd_until ----------

fn check_until(a: &BigInt, b: &BigInt, bound: &BigInt, what: &str) {
    let want = tiers::ext_gcd_until_with(tiers::GcdTier::Euclid, a, b, bound);
    for tier in tiers::GCD_ALL {
        assert_eq!(tiers::ext_gcd_until_with(tier, a, b, bound), want, "{tier:?}: {what}");
    }
    assert_eq!(a.ext_gcd_until(b, bound), want, "dispatcher: {what}");
    let Some(EuclidStop { r_prev, r, s, t }) = want else {
        assert!(!bound.is_positive(), "None only for bound ≤ 0: {what}");
        return;
    };
    assert_eq!(&(&s * a) + &(&t * b), r, "identity: {what}");
    assert!(r < *bound, "r below the bound: {what}");
    assert!(r >= BigInt::ZERO && r_prev >= BigInt::ZERO, "non-negative: {what}");
    if r_prev != a.abs() {
        assert!(r_prev >= *bound, "r_prev at least the bound: {what}");
    }
    assert!(&r_prev * &t.abs() <= a.abs(), "r_prev·|t| ≤ |a|: {what}");
    assert!(&r_prev * &s.abs() <= b.abs(), "r_prev·|s| ≤ |b|: {what}");
}

fn fibonacci(n: usize) -> (BigInt, BigInt) {
    let (mut a, mut b) = (BigInt::ZERO, BigInt::ONE);
    for _ in 0..n {
        let c = &a + &b;
        a = b;
        b = c;
    }
    (b, a)
}

#[test]
fn ext_gcd_until_small_and_signed() {
    let vals = [-7i64, -1, 0, 1, 2, 3, 12, 13, 1_000_003, i64::MAX];
    for &a in &vals {
        for &b in &vals {
            for bound in [-1i64, 0, 1, 2, 5, 100, 2_000_000, i64::MAX] {
                let (a, b, bound) = (BigInt::from(a), BigInt::from(b), BigInt::from(bound));
                check_until(&a, &b, &bound, &format!("{a} {b} {bound}"));
            }
        }
    }
    // A zero input: its cofactor is Euclid's own (§2.3).
    let s = BigInt::from(-12)
        .ext_gcd_until(&BigInt::ZERO, &BigInt::from(5))
        .unwrap();
    assert_eq!(
        (s.r_prev, s.r, s.s, s.t),
        (BigInt::from(12), BigInt::ZERO, BigInt::ZERO, BigInt::ONE)
    );
    let s = BigInt::ZERO
        .ext_gcd_until(&BigInt::from(-12), &BigInt::from(5))
        .unwrap();
    assert_eq!(
        (s.r_prev, s.r, s.s, s.t),
        (BigInt::from(12), BigInt::ZERO, BigInt::ONE, BigInt::ZERO)
    );
    assert_eq!(BigInt::from(9).ext_gcd_until(&BigInt::from(4), &BigInt::ZERO), None);
}

#[test]
fn ext_gcd_until_tiers_agree() {
    let mut g = Mix::new(0xb164_0005);
    for i in 0..3_000 {
        let a = random_int(&mut g, if i % 10 == 0 { 3000 } else { 500 });
        let b = random_int(&mut g, if i % 10 == 0 { 3000 } else { 500 });
        let top = a.bit_len().max(b.bit_len()) + 2;
        let bits = g.below(top) + 1;
        let bound = with_bits(&mut g, bits);
        check_until(&a, &b, &bound, &format!("random #{i}"));
    }
    // Fibonacci pairs (the longest sequences) and sizes around the half-GCD crossover.
    for n in [10, 90, 500, 2000] {
        let (a, b) = fibonacci(n);
        for k in [1u64, 2, 10, 64, 300] {
            if k < a.bit_len() {
                check_until(&a, &b, &pow2(k), &format!("fib {n} 2^{k}"));
            }
        }
    }
    let x = threshold("GCDEXT_HGCD").min(420);
    for digits in [x - 1, x, x + 1] {
        for style in 0..3 {
            let a = operand(&mut g, digits, style);
            let b = operand(&mut g, digits - 1, style + 1);
            let half = isqrt(&a);
            check_until(&a, &b, &half, &format!("{digits} digits, style {style}"));
        }
    }
}

fn isqrt(a: &BigInt) -> BigInt {
    a.abs().isqrt().unwrap()
}

#[test]
fn rational_reconstruction_recovers_fractions() {
    let mut g = Mix::new(0xb164_0006);
    let mut done = 0;
    while done < 2_000 {
        let bits = 8 + g.below(600);
        let m = with_bits(&mut g, bits);
        let m = if m.is_even() { &m + &BigInt::ONE } else { m };
        let limit = isqrt(&m.shr_floor(1)); // N = D = ⌊√(m/2)⌋, so 2·N·D ≤ m.
        if limit < BigInt::from(2) {
            continue;
        }
        let n = random_int(&mut g, limit.bit_len()).div_rem_trunc(&limit).1;
        let d = &random_int(&mut g, limit.bit_len()).abs().div_rem_trunc(&limit).1 + &BigInt::ONE;
        if !n.gcd(&d).is_one() && !n.is_zero() {
            continue;
        }
        let Some(inv) = d.mod_inverse(&m) else { continue };
        let u = (&n * &inv).checked_rem_euclid(&m).unwrap();
        let stop = m.ext_gcd_until(&u, &(&limit + &BigInt::ONE)).unwrap();
        let (nn, dd) = if stop.t.is_negative() {
            (-stop.r, -stop.t)
        } else {
            (stop.r, stop.t)
        };
        assert!(!dd.is_zero() && dd <= limit, "denominator bound: {n}/{d} mod {m}");
        assert_eq!(&nn * &d, &n * &dd, "same fraction: {n}/{d} mod {m}");
        done += 1;
    }
}
