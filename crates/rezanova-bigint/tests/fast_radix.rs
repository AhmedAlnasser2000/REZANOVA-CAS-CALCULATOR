// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Decimal conversion (W0A-3 BIGINT2 part 2b) through the public API: the word-at-a-time and divide-and-conquer tiers
//! forced at the top give the same text and the same values, at each crossover and one digit (or chunk) either side
//! and at several times it; values next to the powers of ten the splits use; texts with leading zeros and long zero
//! runs; and `Display` / `FromStr` round trips. Large sizes run optimized (`test:rust-core` runs this file with
//! `--release`). Run for 64-bit and 32-bit (`limb32`) digits.

mod common;

use common::{Mix, operand};
use rezanova_bigint::BigInt;
use rezanova_bigint::tiers::{self, ConvTier, threshold};

/// Decimal digits per chunk in this build.
fn chunk() -> usize {
    if threshold("DIGIT_BITS") == 64 { 19 } else { 9 }
}

fn check_value(v: &BigInt, what: &str) {
    let want = tiers::to_decimal_with(ConvTier::Chunked, v);
    assert_eq!(tiers::to_decimal_with(ConvTier::DivideConquer, v), want, "out: {what}");
    let text = v.to_string();
    let unsigned = text.strip_prefix('-').unwrap_or(&text);
    assert_eq!(unsigned, want, "Display: {what}");
    assert_eq!(text.parse::<BigInt>().as_ref(), Ok(v), "round trip: {what}");
}

fn check_text(s: &str, what: &str) {
    let want = tiers::from_decimal_with(ConvTier::Chunked, s).expect("digits");
    assert_eq!(
        tiers::from_decimal_with(ConvTier::DivideConquer, s).as_ref(),
        Ok(&want),
        "in: {what}"
    );
    assert_eq!(s.parse::<BigInt>().as_ref(), Ok(&want), "FromStr: {what}");
    assert_eq!(
        format!("-{s}").parse::<BigInt>(),
        Ok(-&want),
        "FromStr negative: {what}"
    );
}

fn digits_text(g: &mut Mix, len: usize) -> String {
    (0..len).map(|_| char::from(b'0' + g.below(10) as u8)).collect()
}

fn sweep(max: usize, seed: u64) {
    let mut g = Mix::new(seed);
    let out = threshold("CONV_DC_OUT").max(3);
    for n in [out - 1, out, out + 1, 4 * out, 16 * out]
        .into_iter()
        .filter(|&n| n <= max)
    {
        for style in 0..5 {
            let v = operand(&mut g, n, style);
            check_value(&v, &format!("{n} digits, style {style}"));
            check_value(&-&v, &format!("{n} digits, style {style}, negative"));
        }
    }
    let inn = threshold("CONV_DC_IN").max(3);
    for m in [inn - 1, inn, inn + 1, 4 * inn, 16 * inn]
        .into_iter()
        .filter(|&m| m <= max)
    {
        let len = m * chunk();
        let s = digits_text(&mut g, len);
        check_text(&s, &format!("{m} chunks"));
        check_text(&format!("0000{}", &s[4..]), &format!("{m} chunks, leading zeros"));
        let sparse: String = s
            .chars()
            .enumerate()
            .map(|(i, c)| if i % 50 < 40 { '0' } else { c })
            .collect();
        check_text(&format!("7{}", &sparse[1..]), &format!("{m} chunks, zero runs"));
        check_text(
            &format!("1{}", "0".repeat(len - 1)),
            &format!("{m} chunks, a power of ten"),
        );
    }
}

#[test]
fn both_tiers_agree_at_the_crossovers() {
    sweep(if cfg!(debug_assertions) { 2000 } else { 40_000 }, 501);
}

#[test]
fn powers_of_ten_and_their_neighbours() {
    let c = chunk() as u64;
    let ten = BigInt::from(10);
    for k in [
        1,
        c - 1,
        c,
        c + 1,
        2 * c,
        4 * c - 1,
        8 * c + 1,
        32 * c,
        33 * c,
        256 * c,
        257 * c - 1,
    ] {
        let p = ten.pow(k);
        let k = k as usize;
        assert_eq!(p.to_string(), format!("1{}", "0".repeat(k)), "10^{k}");
        assert_eq!((&p - &BigInt::ONE).to_string(), "9".repeat(k), "10^{k} − 1");
        assert_eq!(
            (&p + &BigInt::ONE).to_string(),
            format!("1{}1", "0".repeat(k - 1)),
            "10^{k} + 1"
        );
        check_value(&(&p * &p), &format!("10^{}", 2 * k));
    }
}

/// Hundreds of thousands of decimal digits: run optimized.
#[test]
#[cfg_attr(debug_assertions, ignore = "slow unoptimized; test:rust-core runs it with --release")]
fn long_texts_round_trip() {
    let mut g = Mix::new(502);
    for len in [100_000usize, 262_144 + 3] {
        let s = format!("{}{}", 1 + g.below(9), digits_text(&mut g, len - 1));
        let v: BigInt = s.parse().expect("digits");
        assert_eq!(v.to_string(), s, "{len} digits");
        check_text(&s, &format!("{len} digits"));
    }
}
