// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `Fixed` against `BigInt`: every operation, at every size from 1 to 8 words, with accumulators of up to 17 words
//! (BIGINT8, `docs/architecture/bigint/bigint8-spec.md`).

mod common;

use common::Mix;
use rezanova_bigint::BigInt;
use rezanova_bigint::fixed::Fixed;

fn below(r: &mut Mix, n: u32) -> u32 {
    r.below(u64::from(n)) as u32
}

fn two_to(k: u32) -> BigInt {
    BigInt::ONE.shl(u64::from(k))
}

/// `v` modulo 2^bits, from 0 up.
fn wrapped(v: &BigInt, bits: u32) -> BigInt {
    v.checked_rem_euclid(&two_to(bits)).unwrap()
}

/// Values of at most `bits` bits that tend to break carries, and `random` random ones of random lengths.
fn samples(bits: u32, random: usize, r: &mut Mix) -> Vec<BigInt> {
    let top = two_to(bits);
    let mut all = vec![
        BigInt::ZERO,
        BigInt::ONE,
        &top - &BigInt::ONE,
        two_to(bits - 1),
        &two_to(bits - 1) - &BigInt::ONE,
    ];
    // All ones and all zeros in turn, digit by digit and word by word.
    for step in [32, 64] {
        let mut v = BigInt::ZERO;
        let mut at = 0;
        while at < bits {
            v = &v + &(&two_to(step) - &BigInt::ONE).shl(u64::from(at));
            at += 2 * step;
        }
        all.push(&(&top - &BigInt::ONE) - &wrapped(&v, bits));
        all.push(wrapped(&v, bits));
    }
    for _ in 0..random {
        let bytes: Vec<u8> = (0..bits / 8).map(|_| r.next() as u8).collect();
        let v = BigInt::from_le_bytes(false, &bytes);
        all.push(wrapped(&v, 1 + below(r, bits)));
        all.push(v);
    }
    all
}

fn fixed<const D: usize>(v: &BigInt) -> Fixed<D> {
    Fixed::from_bigint(v).unwrap()
}

fn one_size<const D: usize>() {
    let bits = Fixed::<D>::BITS;
    assert_eq!((bits, Fixed::<D>::WORDS), (32 * D as u32, D as u64 / 2));
    let r = &mut Mix::new(D as u64);
    let all = samples(bits, 12, r);
    assert!(Fixed::<D>::from_bigint(&two_to(bits)).is_none(), "one bit too long");
    assert!(Fixed::<D>::from_bigint(&-&BigInt::ONE).is_none(), "negative");
    // The size alone, whatever the sign: up to 2^bits − 1 on either side, and no further.
    for v in [&BigInt::ZERO, &BigInt::from(i64::MIN), &(&two_to(bits) - &BigInt::ONE)] {
        let want = Some(fixed::<D>(&v.abs()));
        assert_eq!(
            (Fixed::from_abs(v), Fixed::from_abs(&-v)),
            (want, want),
            "the size of {v}"
        );
    }
    for longer in [two_to(bits), &two_to(bits) + &BigInt::ONE, two_to(3 * bits)] {
        assert!(Fixed::<D>::from_abs(&longer).is_none() && Fixed::<D>::from_abs(&-longer).is_none());
    }
    assert_eq!(Fixed::<D>::ZERO.to_bigint(), BigInt::ZERO);
    for a in &all {
        let x = fixed::<D>(a);
        assert_eq!(x.to_bigint(), *a);
        assert_eq!((Fixed::from_abs(a), Fixed::from_abs(&-a)), (Some(x), Some(x)));
        assert_eq!(x.to_u64(), a.to_u64());
        assert_eq!(x.is_zero(), a.is_zero());
        assert_eq!(u64::from(x.bit_len()), a.bit_len());
        let zeros = (0..bits).find(|&k| !wrapped(a, k + 1).is_zero());
        assert_eq!(x.trailing_zeros(), zeros, "{a}");
        // Read as signed: the top bit is the sign.
        let signed = if *a >= two_to(bits - 1) {
            a - &two_to(bits)
        } else {
            a.clone()
        };
        assert_eq!(x.is_negative(), signed.is_negative());
        assert_eq!(x.to_bigint_signed(), signed);
        let mut m = x;
        assert_eq!(m.take_sign(), signed.is_negative());
        assert_eq!(m.to_bigint(), signed.abs());
        let mut n = x;
        n.negate();
        assert_eq!(n.to_bigint(), wrapped(&-a, bits));
        for k in (0..=bits).chain([bits + 1, bits + 31, bits + 32, 2 * bits + 7, u32::MAX]) {
            let far = u64::from(k.min(4 * bits));
            let mut left = x;
            let lost = left.shl(k);
            let exact = a.shl(far);
            assert_eq!(left.to_bigint(), wrapped(&exact, bits), "{a} << {k}");
            assert_eq!(lost, exact >= two_to(bits), "{a} << {k}: lost bits");
            let mut right = x;
            let lost = right.shr(k);
            assert_eq!(right.to_bigint(), a.shr_floor(far), "{a} >> {k}");
            assert_eq!(lost, right.to_bigint().shl(far) != *a, "{a} >> {k}: lost bits");
        }
    }
    for a in &all {
        for b in &all {
            let (x, y) = (fixed::<D>(a), fixed::<D>(b));
            assert_eq!(x.cmp(&y), a.cmp(b));
            assert_eq!(x == y, a == b);
            let mut s = x;
            assert_eq!(s.add(&y), a + b >= two_to(bits), "{a} + {b}: carry");
            assert_eq!(s.to_bigint(), wrapped(&(a + b), bits));
            let mut d = x;
            assert_eq!(d.sub(&y), a < b, "{a} - {b}: borrow");
            assert_eq!(d.to_bigint(), wrapped(&(a - b), bits));
        }
    }
    for v in [0, 1, u64::from(u32::MAX), 1 << 32, u64::MAX] {
        assert_eq!(Fixed::<D>::from_u64(v).to_u64(), Some(v));
    }
}

#[test]
fn single_values_and_pairs() {
    macro_rules! words {
        ($($w:literal)*) => { $( one_size::<{ 2 * $w }>(); )* };
    }
    words!(1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25);
}

/// Products of `A` by `B` digits, exact into `P` = A + B digits, and added to accumulators of `W` digits.
fn products<const A: usize, const B: usize, const P: usize, const W: usize>() {
    let r = &mut Mix::new((100 * A + B) as u64);
    let (ax, bx) = (samples(32 * A as u32, 8, r), samples(32 * B as u32, 8, r));
    let bits = Fixed::<W>::BITS;
    // Two accumulators that go on through all the products, wrapping and changing sign.
    let (mut acc, mut exact) = (Fixed::<W>::ZERO, BigInt::ZERO);
    for a in &ax {
        for b in &bx {
            let (x, y) = (fixed::<A>(a), fixed::<B>(b));
            let mut p = Fixed::<P>::from_u64(77);
            p.set_mul(&x, &y);
            assert_eq!(p.to_bigint(), a * b, "{a} * {b}");
            for shift in [
                0,
                below(r, 64),
                below(r, bits),
                bits - 1,
                bits,
                bits + below(r, 100),
                u32::MAX,
            ] {
                let term = (a * b).shl(u64::from(shift.min(4 * bits)));
                acc.add_mul(&x, &y, shift);
                exact = wrapped(&(&exact + &term), bits);
                assert_eq!(acc.to_bigint(), exact, "+ {a} * {b} << {shift}");
                let shift = below(r, bits);
                let term = (b * a).shl(u64::from(shift));
                acc.sub_mul(&x, &y, shift);
                exact = wrapped(&(&exact - &term), bits);
                assert_eq!(acc.to_bigint(), exact, "- {a} * {b} << {shift}");
            }
        }
    }
}

#[test]
fn products_of_equal_sizes() {
    products::<2, 2, 4, 6>();
    products::<4, 4, 8, 10>();
    products::<6, 6, 12, 14>();
    products::<8, 8, 16, 18>();
    products::<10, 10, 20, 22>();
    products::<12, 12, 24, 26>();
    products::<14, 14, 28, 30>();
    products::<16, 16, 32, 34>();
}

#[test]
fn products_of_unequal_sizes_and_tight_accumulators() {
    products::<2, 16, 18, 18>();
    products::<16, 2, 18, 34>();
    products::<8, 6, 14, 16>();
    products::<4, 12, 16, 16>();
    products::<12, 16, 28, 34>();
}

/// A long sum with both signs, as numerics uses it: the guard word keeps it exact.
#[test]
fn a_signed_sum_of_many_products_is_exact() {
    let r = &mut Mix::new(5);
    for _ in 0..20 {
        let (mut acc, mut exact) = (Fixed::<20>::ZERO, BigInt::ZERO);
        for _ in 0..1_000 {
            let (a, b) = (samples(256, 1, r).pop().unwrap(), samples(256, 1, r).pop().unwrap());
            let (x, y) = (fixed::<8>(&a), fixed::<8>(&b));
            let shift = below(r, 60);
            let term = (&a * &b).shl(u64::from(shift));
            if r.coin() {
                acc.add_mul(&x, &y, shift);
                exact = &exact + &term;
            } else {
                acc.sub_mul(&x, &y, shift);
                exact = &exact - &term;
            }
        }
        assert_eq!(acc.to_bigint_signed(), exact);
    }
}

#[test]
fn sizes_change_only_when_the_value_fits() {
    let r = &mut Mix::new(6);
    for a in samples(128, 20, r) {
        let x = fixed::<4>(&a);
        assert_eq!(x.resize::<16>().unwrap().to_bigint(), a);
        assert_eq!(
            x.resize::<2>().map(|y| y.to_bigint()),
            if a < two_to(64) { Some(a.clone()) } else { None }
        );
        assert_eq!(x.resize::<4>(), Some(x));
    }
}

#[test]
fn every_size_has_a_name() {
    use rezanova_bigint::fixed::*;
    let words = [
        Words1::WORDS,
        Words2::WORDS,
        Words3::WORDS,
        Words4::WORDS,
        Words5::WORDS,
        Words6::WORDS,
        Words7::WORDS,
        Words8::WORDS,
        Words9::WORDS,
        Words10::WORDS,
        Words11::WORDS,
        Words12::WORDS,
        Words13::WORDS,
        Words14::WORDS,
        Words15::WORDS,
        Words16::WORDS,
        Words17::WORDS,
        Words18::WORDS,
        Words19::WORDS,
        Words20::WORDS,
        Words21::WORDS,
        Words22::WORDS,
        Words23::WORDS,
        Words24::WORDS,
        Words25::WORDS,
    ];
    assert!(words.iter().copied().eq(1..=25));
}

/// One shifted number of `A` digits added to and taken from an accumulator of `W` digits.
fn single_terms<const A: usize, const W: usize>() {
    let r = &mut Mix::new((100 * A + W) as u64);
    let bits = Fixed::<W>::BITS;
    let (mut acc, mut exact) = (Fixed::<W>::ZERO, BigInt::ZERO);
    for a in samples(32 * A as u32, 40, r) {
        let x = fixed::<A>(&a);
        for shift in (0..=bits)
            .step_by(13)
            .chain([31, 32, 33, bits - 1, bits + 40, u32::MAX])
        {
            let term = a.shl(u64::from(shift.min(4 * bits)));
            acc.add_shl(&x, shift);
            exact = wrapped(&(&exact + &term), bits);
            assert_eq!(acc.to_bigint(), exact, "+ {a} << {shift}");
            let shift = below(r, bits);
            acc.sub_shl(&x, shift);
            exact = wrapped(&(&exact - &a.shl(u64::from(shift))), bits);
            assert_eq!(acc.to_bigint(), exact, "- {a} << {shift}");
        }
    }
}

#[test]
fn shifted_numbers_without_a_product() {
    single_terms::<2, 2>();
    single_terms::<2, 6>();
    single_terms::<8, 18>();
    single_terms::<16, 34>();
    single_terms::<34, 34>();
    single_terms::<18, 50>();
}

#[test]
fn it_prints_as_hexadecimal() {
    assert_eq!(
        format!("{:?}", Fixed::<4>::from_u64(0xabc)),
        "Fixed(0x00000000_00000000_00000000_00000abc)"
    );
}
