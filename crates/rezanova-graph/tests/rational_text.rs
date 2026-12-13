// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Decimal text and the exact rationals (K1 specification G2): text is read exactly, refused with a typed reason when
//! it is not a decimal number, and written back to the same value.

mod support;

use rezanova_bigint::BigInt;
use rezanova_graph::base::rational::MAX_DECIMAL_EXPONENT;
use rezanova_graph::base::{DecimalError, Rational};
use support::{LARGE, Rng, SMALL, assert_reduced, q};

fn read(text: &str) -> Rational {
    Rational::from_decimal(text).unwrap_or_else(|e| panic!("{text:?} was refused: {e}"))
}

#[test]
fn decimal_text_is_read_exactly() {
    assert_eq!(read("0.1"), q(1, 10));
    assert_eq!(read("-12.50"), q(-25, 2));
    assert_eq!(read("+7"), q(7, 1));
    assert_eq!(read("1e3"), q(1000, 1));
    assert_eq!(read("1E3"), q(1000, 1));
    assert_eq!(read("1.5e-3"), q(3, 2000));
    assert_eq!(read("1.5e+3"), q(1500, 1));
    assert_eq!(read("00012.3400"), q(1234, 100));
    assert_eq!(read("0.000125"), q(1, 8000));
    assert_eq!(
        read("123456789012345678901234567890"),
        Rational::from_integer("123456789012345678901234567890".parse().unwrap())
    );
    assert_eq!(
        read("0.30000000000000004"),
        Rational::new(BigInt::from(30000000000000004i64), BigInt::from(10).pow(17)).unwrap()
    );
    for zero in [
        "0",
        "-0",
        "+0",
        "0.000",
        "-0.0",
        "0e5",
        "0e-5",
        "0.0e999999999999999999999999",
        "-0e-999999999999999999999999",
    ] {
        assert_eq!(read(zero), Rational::zero(), "{zero}");
    }
}

#[test]
fn text_that_is_not_a_decimal_number_is_refused_with_its_place() {
    use DecimalError::{InvalidCharacter, MissingDigits};
    let cases = [
        ("", MissingDigits(0)),
        ("-", MissingDigits(1)),
        ("+", MissingDigits(1)),
        (".", MissingDigits(0)),
        (".5", MissingDigits(0)),
        ("-.5", MissingDigits(1)),
        ("5.", MissingDigits(2)),
        ("5.e3", MissingDigits(2)),
        ("1e", MissingDigits(2)),
        ("1e+", MissingDigits(3)),
        ("1e-", MissingDigits(3)),
        ("1.5e", MissingDigits(4)),
        ("e5", MissingDigits(0)),
        ("1 ", InvalidCharacter(1)),
        (" 1", MissingDigits(0)),
        ("1,5", InvalidCharacter(1)),
        ("1_000", InvalidCharacter(1)),
        ("0x10", InvalidCharacter(1)),
        ("1e5.2", InvalidCharacter(3)),
        ("1.2.3", InvalidCharacter(3)),
        ("1e5e5", InvalidCharacter(3)),
        ("--1", MissingDigits(1)),
        ("1-", InvalidCharacter(1)),
        ("inf", MissingDigits(0)),
        ("NaN", MissingDigits(0)),
        ("1/2", InvalidCharacter(1)),
        ("１", MissingDigits(0)),
        ("1１", InvalidCharacter(1)),
        ("1.5f", InvalidCharacter(3)),
    ];
    for (text, error) in cases {
        assert_eq!(Rational::from_decimal(text), Err(error), "{text:?}");
    }
    assert_eq!(
        format!("{}", DecimalError::MissingDigits(2)),
        "digits expected at byte 2"
    );
    assert_eq!(
        format!("{}", DecimalError::InvalidCharacter(1)),
        "not part of a decimal number, at byte 1"
    );
    assert!(format!("{}", DecimalError::ExponentTooLarge).contains(&MAX_DECIMAL_EXPONENT.to_string()));
}

#[test]
fn the_exponent_limit_is_on_the_value_and_comes_from_the_exported_constant() {
    // These values have a hundred thousand digits, so a failed comparison says which one, not what the values were.
    let max = MAX_DECIMAL_EXPONENT;
    let refused = |text: String| {
        assert!(
            Rational::from_decimal(&text) == Err(DecimalError::ExponentTooLarge),
            "{text} was not refused"
        )
    };
    let top = read(&format!("1e{max}"));
    let bottom = read(&format!("1e-{max}"));
    assert!(
        top == Rational::from_integer(BigInt::from(10).pow(u64::from(max))),
        "1e{max}"
    );
    refused(format!("1e{}", max + 1));
    refused(format!("-1e{}", max + 1));
    // The same value written another way is treated the same: the limit is on the value's leading digit.
    assert!(read(&format!("0.1e{}", max + 1)) == top, "0.1e{}", max + 1);
    refused(format!("10e{max}"));
    assert!(bottom.recip().as_ref() == Some(&top), "1e-{max}");
    assert!(
        bottom.numerator().is_one() && bottom.is_positive(),
        "1e-{max} is in lowest terms"
    );
    refused(format!("1e-{}", max + 1));
    assert!(read(&format!("10e-{}", max + 1)) == bottom, "10e-{}", max + 1);
    // An exponent far too long to hold in a word is refused, not wrapped around.
    refused("1e99999999999999999999999999999999".to_string());
    refused("1e-99999999999999999999999999999999".to_string());
    refused("1e18446744073709551617".to_string());
    refused("1e18446744073709551616".to_string());
    refused("1e9223372036854775808".to_string());
}

#[test]
fn values_are_written_as_exact_decimal_text_or_not_at_all() {
    let cases = [
        (q(1, 8), "0.125"),
        (q(-1, 1000), "-0.001"),
        (q(300, 1), "300"),
        (q(-25, 2), "-12.5"),
        (q(0, 1), "0"),
        (q(1, 5), "0.2"),
        (q(1, 2), "0.5"),
        (q(123, 100), "1.23"),
        (q(1, 1024), "0.0009765625"),
        (q(7, 1), "7"),
    ];
    for (value, text) in cases {
        assert_eq!(value.to_decimal().as_deref(), Some(text));
    }
    for endless in [q(1, 3), q(1, 6), q(1, 7), q(-2, 15), q(5, 14)] {
        assert_eq!(endless.to_decimal(), None, "{endless:?}");
    }
    // The double next to 0.1 is not 0.1; its exact value has 55 decimal places.
    assert_eq!(
        Rational::from_f64(0.1).unwrap().to_decimal().as_deref(),
        Some("0.1000000000000000055511151231257827021181583404541015625")
    );
    // The smallest subnormal, 2^-1074, has 1074 decimal places.
    let tiny = Rational::from_f64(f64::from_bits(1)).unwrap().to_decimal().unwrap();
    assert_eq!(tiny.len(), 2 + 1074);
    assert!(tiny.starts_with(&format!(
        "0.{}494065645841246544176568792868221372365059802614",
        "0".repeat(323)
    )));
    assert!(tiny.ends_with("625"));
}

fn round_trips(cases: usize, seed: u64) {
    let mut rng = Rng::new(seed);
    for _ in 0..cases {
        // Any digits with a point and an exponent: the value is digits / 10^places · 10^exponent by definition.
        let int_len = 1 + rng.below(25) as usize;
        let frac_len = rng.below(25) as usize;
        let digit = |rng: &mut Rng| char::from(b'0' + rng.below(10) as u8);
        let int_part: String = (0..int_len).map(|_| digit(&mut rng)).collect();
        let frac_part: String = (0..frac_len).map(|_| digit(&mut rng)).collect();
        let exponent = rng.range(-40, 40);
        let negative = rng.flip();
        let mut text = String::new();
        if negative {
            text.push('-');
        }
        text.push_str(&int_part);
        if frac_len > 0 {
            text.push('.');
            text.push_str(&frac_part);
        }
        if exponent != 0 || rng.flip() {
            text.push(if rng.flip() { 'e' } else { 'E' });
            text.push_str(&exponent.to_string());
        }
        let value = read(&text);
        assert_reduced(&value);

        let digits: BigInt = format!("{int_part}{frac_part}").parse().unwrap();
        let digits = if negative { -digits } else { digits };
        let power = exponent - frac_len as i64;
        let scale = Rational::from_integer(BigInt::from(10).pow(power.unsigned_abs()));
        let expected = if power >= 0 {
            &Rational::from_integer(digits) * &scale
        } else {
            Rational::from_integer(digits).checked_div(&scale).unwrap()
        };
        assert_eq!(value, expected, "{text}");

        // Written back and read again, the value is the same; and the written form is canonical.
        let written = value.to_decimal().expect("a decimal number has an ending expansion");
        assert_eq!(read(&written), value, "{text} written as {written}");
        assert!(!written.contains('e') && !written.starts_with('+'));
        if written.contains('.') {
            assert!(!written.ends_with('0'), "no trailing zeros: {written}");
        }
    }
    // Every finite double has an exact decimal text.
    for _ in 0..cases / 10 {
        let x = rng.double();
        let value = Rational::from_f64(x).unwrap();
        let written = value.to_decimal().expect("a double has an ending expansion");
        assert_eq!(read(&written), value, "{x:e}");
    }
}

#[test]
fn decimal_text_round_trips_on_generated_values() {
    round_trips(SMALL, 0x4741);
}

#[test]
#[ignore = "the large generated set: run optimized (npm run test:rust-core)"]
fn large_generated_set() {
    round_trips(LARGE / 5, 0x5741);
}
