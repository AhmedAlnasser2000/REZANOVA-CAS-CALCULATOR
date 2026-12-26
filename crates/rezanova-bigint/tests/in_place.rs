// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Calculating in place (BIGINT9 part B): compound assignment, owned operands, shifted sums, `Sum` and `Product`, against
//! the operators on borrowed numbers.

mod common;

use common::Mix;
use rezanova_bigint::BigInt;

/// Numbers around the lengths of one word and of a few digits, with both signs, and random longer ones.
fn numbers() -> Vec<BigInt> {
    let mut all = Vec::new();
    for k in [0, 1, 31, 32, 63, 64, 65, 96, 128, 200] {
        for d in [-1, 0, 1] {
            let v = &BigInt::ONE.shl(k) + &BigInt::from(d);
            all.push(-&v);
            all.push(v);
        }
    }
    let r = &mut Mix::new(3);
    for bytes in [9, 12, 16, 17, 24, 40, 64, 65, 130, 400] {
        for _ in 0..3 {
            let b: Vec<u8> = (0..bytes).map(|_| r.next() as u8).collect();
            all.push(BigInt::from_le_bytes(r.coin(), &b));
        }
    }
    all
}

#[test]
fn every_form_of_an_operator_gives_the_same() {
    let all = numbers();
    for a in &all {
        for b in &all {
            macro_rules! same {
                ($op:tt $assign:tt) => {{
                    let want = a $op b;
                    assert_eq!(a.clone() $op b, want);
                    assert_eq!(a $op b.clone(), want);
                    assert_eq!(a.clone() $op b.clone(), want);
                    let mut x = a.clone();
                    x $assign b;
                    assert_eq!(x, want);
                    let mut x = a.clone();
                    x $assign b.clone();
                    assert_eq!(x, want);
                }};
            }
            same!(+ +=);
            same!(- -=);
            same!(* *=);
            if !b.is_zero() {
                same!(/ /=);
                same!(% %=);
            }
        }
        assert_eq!(-a.clone(), -a);
        assert_eq!(-(-a.clone()), *a);
    }
}

/// A number with room to spare gives and takes the same values as one without.
#[test]
fn a_long_sum_in_place_equals_the_sum_of_new_numbers() {
    let r = &mut Mix::new(8);
    let all = numbers();
    let (mut acc, mut want) = (BigInt::ZERO, BigInt::ZERO);
    for _ in 0..20_000 {
        let x = &all[r.below(all.len() as u64) as usize];
        let k = r.below(200);
        match r.below(4) {
            0 => {
                acc += x;
                want = &want + x;
            }
            1 => {
                acc -= x;
                want = &want - x;
            }
            2 => {
                acc.add_shl(x, k);
                want = &want + &x.shl(k);
            }
            _ => {
                acc.sub_shl(x, k);
                want = &want - &x.shl(k);
            }
        }
        assert_eq!(acc, want);
    }
}

#[test]
fn shifted_sums() {
    let all = numbers();
    for a in &all {
        for b in &all {
            for k in [0, 1, 7, 31, 32, 33, 63, 64, 65, 128, 300] {
                let term = b.shl(k);
                let mut x = a.clone();
                x.add_shl(b, k);
                assert_eq!(x, a + &term, "{a} + {b} << {k}");
                let mut x = a.clone();
                x.sub_shl(b, k);
                assert_eq!(x, a - &term, "{a} - {b} << {k}");
            }
        }
        // Down to zero, and a zero moved however far.
        let mut x = a.shl(77);
        x.sub_shl(a, 77);
        assert_eq!(x, BigInt::ZERO);
        let mut x = a.clone();
        x.add_shl(&BigInt::ZERO, u64::MAX);
        assert_eq!(x, *a);
    }
}

#[test]
fn sums_and_products_of_many() {
    let all = numbers();
    assert_eq!(all.iter().sum::<BigInt>(), all.iter().fold(BigInt::ZERO, |s, x| &s + x));
    assert_eq!(all.iter().cloned().sum::<BigInt>(), all.iter().sum());
    assert_eq!(Vec::<BigInt>::new().iter().sum::<BigInt>(), BigInt::ZERO);
    let factors: Vec<BigInt> = all.iter().filter(|x| !x.is_zero()).cloned().collect();
    for n in (0..20).chain([factors.len()]) {
        let want = factors[..n].iter().fold(BigInt::ONE, |p, x| &p * x);
        assert_eq!(factors[..n].iter().product::<BigInt>(), want, "{n} factors");
        assert_eq!(factors[..n].iter().cloned().product::<BigInt>(), want, "{n} factors");
    }
    assert_eq!(all.iter().product::<BigInt>(), BigInt::ZERO, "one factor is 0");
}
