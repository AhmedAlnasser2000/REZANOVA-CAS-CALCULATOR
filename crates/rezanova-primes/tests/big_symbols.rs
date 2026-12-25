// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The Jacobi and Kronecker symbols on `BigInt` (PRIMES2, `big/symbols.rs`), against PARI's frozen `kronecker.tsv`,
//! the symbols' defining rules, and multiplicativity on numbers far above a machine word.

use rezanova_bigint::BigInt;
use rezanova_primes::{Stream, jacobi, kronecker};

const KRONECKER: &str = include_str!("data/big/kronecker.tsv");

fn int(text: &str) -> BigInt {
    BigInt::from_str_decimal(text).unwrap()
}

#[test]
fn kronecker_matches_pari() {
    let mut rows = 0;
    for line in KRONECKER.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        let (a, n) = (int(cols[0]), int(cols[1]));
        let expected: i8 = cols[2].parse().unwrap();
        assert_eq!(kronecker(&a, &n), expected, "({a}/{n})");
        if n.is_positive() && n.is_odd() {
            assert_eq!(jacobi(&a, &n), Some(expected), "({a}/{n})");
        }
        rows += 1;
    }
    assert_eq!(rows, 2000);
}

/// A spread of values: small ones, and both sides of 2^63, 2^64 and 2^128.
fn samples() -> Vec<BigInt> {
    let mut values: Vec<BigInt> = (-40..=40).map(|v: i64| BigInt::from(v)).collect();
    for k in [63, 64, 128, 200] {
        let power = BigInt::ONE.shl(k);
        for j in -5..=5 {
            let v = &power + BigInt::from(j);
            values.push(-&v);
            values.push(v);
        }
    }
    values
}

/// a mod 8 in 0..8, for a of either sign.
fn mod8(a: &BigInt) -> u64 {
    let eight = BigInt::from(8);
    ((a % &eight + &eight) % &eight).to_u64().unwrap()
}

#[test]
fn kronecker_edges() {
    let minus_one = BigInt::from(-1);
    for a in samples() {
        let unit = i8::from(a.abs().is_one());
        assert_eq!(kronecker(&a, &BigInt::ZERO), unit, "({a}/0)");
        let sign = if a.is_negative() { -1 } else { 1 };
        assert_eq!(kronecker(&a, &minus_one), sign, "({a}/-1)");
        let two = match mod8(&a) {
            1 | 7 => 1,
            3 | 5 => -1,
            _ => 0,
        };
        assert_eq!(kronecker(&a, &BigInt::from(2)), two, "({a}/2)");
        assert_eq!(kronecker(&a, &BigInt::from(-2)), two * sign, "({a}/-2)");
        assert_eq!(kronecker(&a, &BigInt::from(8)), two, "({a}/8)");
        assert_eq!(kronecker(&a, &BigInt::ONE), 1, "({a}/1)");
    }
}

#[test]
fn jacobi_rejects() {
    for n in samples() {
        for a in [0, 1, -1, 2, 7] {
            let got = jacobi(&BigInt::from(a), &n);
            assert_eq!(got.is_some(), n.is_positive() && n.is_odd(), "({a}/{n})");
        }
    }
}

/// An odd positive number of 1 to 64 bits.
fn odd_word(stream: &mut Stream) -> BigInt {
    let shift = stream.below(64);
    BigInt::from((stream.next_u64() >> shift) | 1)
}

/// A signed number of up to `words` 64-bit words.
fn signed(stream: &mut Stream, words: u64) -> BigInt {
    let mut v = BigInt::ZERO;
    for _ in 0..stream.below(words + 1) {
        v = v.shl(64) + BigInt::from(stream.next_u64());
    }
    if stream.below(2) == 1 { -v } else { v }
}

#[test]
fn jacobi_is_multiplicative_in_n() {
    // (a/n) for a product n is the product over its word-sized factors, which take the word path.
    let mut stream = Stream::new(&[0x4a61_636f], 0, 0);
    let mut seen = [0; 3];
    for _ in 0..600 {
        let factors: Vec<BigInt> = (0..2 + stream.below(14)).map(|_| odd_word(&mut stream)).collect();
        let n = factors.iter().fold(BigInt::ONE, |n, f| n * f);
        let a = signed(&mut stream, 18);
        let expected: i8 = factors.iter().map(|f| jacobi(&a, f).unwrap()).product();
        assert_eq!(jacobi(&a, &n), Some(expected), "({a}/{n})");
        seen[(expected + 1) as usize] += 1;
        // A factor shared with n gives 0.
        if !factors[0].is_one() {
            assert_eq!(jacobi(&(&a * &factors[0]), &n), Some(0), "({a}·{}/{n})", factors[0]);
        }
    }
    assert!(seen.iter().all(|&count| count > 50), "{seen:?}");
}
