// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Decimal text, float conversion and the cost model.

mod common;

use common::{Mix, big, random_int};
use rezanova_bigint::{BigInt, ParseBigIntError, cost};

#[test]
fn decimal_round_trip() {
    let mut g = Mix::new(31);
    for i in 0..6_000 {
        let a = random_int(&mut g, if i % 10 == 0 { 4000 } else { 300 });
        let s = a.to_string();
        assert_eq!(s.parse::<BigInt>().unwrap(), a);
        assert_eq!(BigInt::from_str_decimal(&s).unwrap(), a);
        assert!(!s.starts_with("-0"));
    }
    // Chunk boundaries: powers of ten around 9 and 19 digits.
    for k in 0..60 {
        let p = BigInt::from(10).pow(k);
        for v in [&p - &BigInt::ONE, p.clone(), &p + &BigInt::ONE] {
            assert_eq!(v.to_string().parse::<BigInt>().unwrap(), v);
        }
        assert_eq!(p.to_string(), format!("1{}", "0".repeat(k as usize)));
    }
}

#[test]
fn decimal_edge_inputs() {
    assert_eq!(big("000123"), BigInt::from(123));
    assert_eq!(big("-0"), BigInt::ZERO);
    assert_eq!(big("+42"), BigInt::from(42));
    assert_eq!(big("-9223372036854775808"), BigInt::from(i64::MIN));
    assert_eq!(big("9223372036854775808"), BigInt::from(1u64 << 63));
    assert_eq!("".parse::<BigInt>(), Err(ParseBigIntError::Empty));
    assert_eq!("-".parse::<BigInt>(), Err(ParseBigIntError::Empty));
    assert_eq!("12a3".parse::<BigInt>(), Err(ParseBigIntError::InvalidDigit(2)));
    assert_eq!(" 1".parse::<BigInt>(), Err(ParseBigIntError::InvalidDigit(0)));
    assert_eq!("1_000".parse::<BigInt>(), Err(ParseBigIntError::InvalidDigit(1)));
    assert_eq!("0x10".parse::<BigInt>(), Err(ParseBigIntError::InvalidDigit(1)));
    assert_eq!("--1".parse::<BigInt>(), Err(ParseBigIntError::InvalidDigit(1)));
    assert_eq!(format!("{:>6}", BigInt::from(-12)), "   -12");
}

#[test]
fn to_f64_rounds_to_nearest_even() {
    let two = |k: u64| BigInt::ONE.shl(k);
    assert_eq!(BigInt::ZERO.to_f64().to_bits(), 0.0f64.to_bits());
    assert_eq!(two(53).to_f64(), 9007199254740992.0);
    // 2^53 + 1 is a tie between 2^53 and 2^53 + 2: even mantissa wins (2^53).
    assert_eq!((&two(53) + &BigInt::ONE).to_f64(), 9007199254740992.0);
    // 2^53 + 3 ties between 2^53 + 2 and 2^53 + 4: rounds to 2^53 + 4.
    assert_eq!((&two(53) + &BigInt::from(3)).to_f64(), 9007199254740996.0);
    // 2^54 + 2 ties to 2^54; 2^54 + 6 ties to 2^54 + 8.
    assert_eq!((&two(54) + &BigInt::from(2)).to_f64(), 18014398509481984.0);
    assert_eq!((&two(54) + &BigInt::from(6)).to_f64(), 18014398509481992.0);
    // Just above a tie rounds up.
    assert_eq!(
        (&(&two(80) + &two(27)) + &BigInt::ONE).to_f64(),
        2f64.powi(80) + 2f64.powi(28)
    );
    // Largest finite value, the midpoint to 2^1024 (ties to the even 2^1024 → ∞), and beyond.
    let max = &two(1024) - &two(971);
    assert_eq!(max.to_f64(), f64::MAX);
    assert_eq!((&max + &(&two(970) - &BigInt::ONE)).to_f64(), f64::MAX);
    assert_eq!((&max + &two(970)).to_f64(), f64::INFINITY);
    assert_eq!((-&two(5000)).to_f64(), f64::NEG_INFINITY);
    assert_eq!(BigInt::from(-3).to_f64(), -3.0);
}

#[test]
fn f64_round_trip() {
    let mut g = Mix::new(32);
    for _ in 0..20_000 {
        let x = f64::from_bits(g.next());
        match BigInt::from_f64(x) {
            Some(v) => {
                assert!(x.is_finite() && x == x.trunc());
                assert_eq!(v.to_f64(), x);
            }
            None => assert!(!x.is_finite() || x != x.trunc()),
        }
        let a = random_int(&mut g, 53);
        assert_eq!(BigInt::from_f64(a.to_f64()), Some(a), "exactly representable");
    }
    assert_eq!(BigInt::from_f64(-0.0), Some(BigInt::ZERO));
    assert_eq!(BigInt::from_f64(0.5), None);
    assert_eq!(BigInt::from_f64(f64::NAN), None);
    assert_eq!(BigInt::from_f64(f64::INFINITY), None);
    assert_eq!(BigInt::from_f64(f64::MIN_POSITIVE), None);
    assert_eq!(
        BigInt::from_f64(f64::MAX),
        Some(&BigInt::ONE.shl(1024) - &BigInt::ONE.shl(971))
    );
}

#[test]
fn cost_depends_only_on_bit_lengths() {
    let a = big("123456789012345678901234567890");
    let b = big("-98765432109876543210");
    assert_eq!(cost::words(&a), 2);
    assert_eq!(cost::words(&BigInt::ZERO), 1);
    assert_eq!(cost::mul(&a, &b), cost::Cost { work: 4, words: 4 });
    assert_eq!(cost::add(&a, &b), cost::Cost { work: 2, words: 3 });
    // Same bit lengths, different values: same cost.
    let a2 = &BigInt::ONE.shl(a.bit_len() - 1) + &BigInt::ONE;
    assert_eq!(cost::div_rem(&a, &b), cost::div_rem(&a2, &b));
    assert_eq!(cost::pow(&BigInt::from(3), u64::MAX).work, u64::MAX, "saturates");
    assert_eq!(cost::MODEL_VERSION, 1);
}

/// The figures of BIGINT9 part B. Like all figures they may never change without a new `MODEL_VERSION`.
#[test]
fn cost_of_the_standard_functions() {
    let cost = |work, words| cost::Cost { work, words };
    let (a, b) = (BigInt::ONE.shl(200), BigInt::from(-7)); // 4 words and 1
    assert_eq!(cost::lcm(&a, &b), cost(cost::gcd(&a, &b).work + 16 + 4, 5));
    assert_eq!(cost::bitwise(&a, &b), cost(4, 5));
    assert_eq!(cost::add_shl(&b, &a, 130), cost(7, 8));
    assert_eq!(cost::add_shl(&a, &b, 5), cost(4, 5));
    // 201 bits: 201 binary digits, at most 41 in base 36.
    assert_eq!(cost::to_radix(&a, 2), cost(26, 30));
    assert_eq!(cost::to_radix(&a, 16), cost(7, 11));
    assert_eq!(cost::to_radix(&a, 36), cost(16, 10));
    assert_eq!(cost::from_radix(100, 16), cost(7, 7));
    assert_eq!(cost::from_radix(100, 36), cost(100, 10));
    assert_eq!(cost::from_radix(u64::MAX, 3).work, u64::MAX, "saturates");
    assert_eq!(cost::from_radix(1 << 62, 16).work, 1 << 58, "saturates");
    // A base that the functions refuse gets a figure all the same.
    assert_eq!(cost::to_radix(&a, 0).words, cost::to_radix(&a, 2).words);
    assert_eq!(cost::from_radix(5, u32::MAX).words, 1);
    assert_eq!((cost::random(0), cost::random(65)), (cost(1, 1), cost(2, 2)));
}

/// The figures of BIGINT11 part A. Like all figures they may never change without a new `MODEL_VERSION`.
#[test]
fn cost_of_residues() {
    let cost = |work, words| cost::Cost { work, words };
    let m = &BigInt::ONE.shl(200) + &BigInt::ONE; // 4 words
    assert_eq!(cost::residue_mul(&m), cost(32, 4));
    assert_eq!(cost::residue_leave(&m), cost(32, 4));
    assert_eq!(cost::residue_add(&m), cost(4, 4));
    assert_eq!(cost::residue_enter(&BigInt::from(7), &m), cost(32, 4));
    let above = BigInt::ONE.shl(300); // 5 words
    assert_eq!(
        cost::residue_enter(&above, &m),
        cost(32 + cost::div_rem(&above, &m).work, 4)
    );
    assert_eq!(cost::residue_mul_small(&m, -(1 << 31)), cost(4, 4));
    assert_eq!(
        (
            cost::residue_mul_small(&m, 1 << 32),
            cost::residue_mul_small(&m, i64::MIN)
        ),
        (cost(16, 4), cost(16, 4))
    );
    assert_eq!(cost::residue_pow2(&BigInt::from(1000), &m), cost(10 * 36, 4));
    assert_eq!(
        cost::residue_invert(&m),
        cost(cost::ext_gcd(&m, &m).work + 64, cost::ext_gcd(&m, &m).words)
    );
    // The same with both digit sizes: only bit lengths count. And the existing model stays.
    assert_eq!(cost::residue_mul(&BigInt::from(3)), cost(2, 1));
    assert_eq!(cost::MODEL_VERSION, 1);
}
