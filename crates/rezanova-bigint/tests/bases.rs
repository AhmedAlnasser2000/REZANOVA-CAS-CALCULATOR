// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Text in every base from 2 to 36 (BIGINT9 part B).

mod common;

use common::{Mix, around_the_edges};
use rezanova_bigint::{BigInt, ParseBigIntError};

/// One digit after the other, by division alone.
fn plain(a: &BigInt, radix: u32) -> String {
    if a.is_zero() {
        return "0".into();
    }
    let r = BigInt::from(radix);
    let (mut x, mut digits) = (a.abs(), Vec::new());
    while !x.is_zero() {
        let (q, d) = x.div_rem_trunc(&r);
        digits.push(char::from_digit(u32::try_from(d).unwrap(), radix).unwrap());
        x = q;
    }
    if a.is_negative() {
        digits.push('-');
    }
    digits.iter().rev().collect()
}

#[test]
fn every_base_both_ways() {
    for a in &around_the_edges() {
        for radix in 2..=36 {
            let text = a.to_string_radix(radix);
            assert_eq!(text, plain(a, radix), "base {radix}");
            assert_eq!(BigInt::from_str_radix(&text, radix), Ok(a.clone()), "base {radix}");
            assert_eq!(BigInt::from_str_radix(&text.to_uppercase(), radix), Ok(a.clone()));
            let padded = if a.is_negative() {
                format!("-000{}", &text[1..])
            } else {
                format!("+000{text}")
            };
            assert_eq!(
                BigInt::from_str_radix(&padded, radix),
                Ok(a.clone()),
                "{padded} in base {radix}"
            );
        }
        assert_eq!(a.to_string_radix(10), a.to_string());
    }
}

/// Long numbers, where the split into halves is used, with runs of zeros inside.
#[test]
fn long_numbers_in_every_base() {
    let r = &mut Mix::new(77);
    for radix in 2..=36 {
        for bytes in [100, 401, 1_500] {
            let b: Vec<u8> = (0..bytes)
                .map(|i| if i / 90 % 3 == 1 { 0 } else { r.next() as u8 })
                .collect();
            let a = BigInt::from_le_bytes(r.coin(), &b);
            let text = a.to_string_radix(radix);
            assert_eq!(
                BigInt::from_str_radix(&text, radix),
                Ok(a.clone()),
                "{bytes} bytes in base {radix}"
            );
            if bytes == 401 {
                assert_eq!(text, plain(&a, radix), "base {radix}");
            }
        }
        let power = BigInt::from(radix).pow(700);
        assert_eq!(power.to_string_radix(radix), format!("1{}", "0".repeat(700)));
        let top = char::from_digit(radix - 1, radix).unwrap().to_string();
        assert_eq!((power - BigInt::ONE).to_string_radix(radix), top.repeat(700));
    }
}

#[test]
fn what_is_not_a_number() {
    use ParseBigIntError::{Empty, InvalidDigit};
    for (text, radix, error) in [
        ("", 16, Empty),
        ("-", 2, Empty),
        ("+", 36, Empty),
        ("12", 2, InvalidDigit(1)),
        ("-fg", 16, InvalidDigit(2)),
        ("0x1f", 16, InvalidDigit(1)),
        ("1 0", 8, InvalidDigit(1)),
        ("9z", 35, InvalidDigit(1)),
        ("7é", 9, InvalidDigit(1)),
        ("--1", 3, InvalidDigit(1)),
    ] {
        assert_eq!(
            BigInt::from_str_radix(text, radix),
            Err(error),
            "{text} in base {radix}"
        );
    }
}

#[test]
#[should_panic(expected = "a base from 2 to 36")]
fn base_1_panics() {
    let _ = BigInt::ONE.to_string_radix(1);
}

#[test]
#[should_panic(expected = "a base from 2 to 36")]
fn base_37_panics() {
    let _ = BigInt::from_str_radix("1", 37);
}

/// With every flag as Rust writes its own numbers; a negative number has a minus sign in front of its size.
#[test]
fn formats_like_rusts_own_numbers() {
    for v in [0_i128, 1, 10, 255, 4_096, 1 << 70, (1 << 100) + 12_345] {
        let a = BigInt::from(v);
        macro_rules! same {
            ($($f:literal)*) => { $(
                assert_eq!(format!($f, a), format!($f, v), "{} of {v}", $f);
            )* };
        }
        same!("{:x}" "{:X}" "{:o}" "{:b}" "{:#x}" "{:#X}" "{:#o}" "{:#b}" "{:08x}" "{:#010x}" "{:+x}" "{:>40x}" "{:<40X}" "{:^40o}" "{:*^140b}");
    }
    assert_eq!(
        format!(
            "{:x} {:#X} {:#b} {:o}",
            BigInt::from(-255),
            BigInt::from(-255),
            BigInt::from(-5),
            BigInt::from(-8)
        ),
        "-ff -0xFF -0b101 -10"
    );
    assert_eq!(format!("{:#08x}", BigInt::from(-255)), "-0x000ff");
}
