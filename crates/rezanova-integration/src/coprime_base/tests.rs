// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use alloc::vec;
use alloc::vec::Vec;

use super::*;
use crate::execution::Limits;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn replay() -> Ctx {
    let mut c = ctx();
    c.forbid_producers();
    c
}

fn n(v: i64) -> BigInt {
    BigInt::from(v)
}

fn ns(v: &[i64]) -> Vec<BigInt> {
    v.iter().map(|&x| n(x)).collect()
}

/// Every input's exponents over the base, checked by multiplying back with producers refused.
fn checked(base: &[BigInt], inputs: &[BigInt]) -> Vec<Vec<u64>> {
    let c = &mut ctx();
    let r = &mut replay();
    verify_base(r, base).unwrap();
    inputs
        .iter()
        .map(|x| {
            let e = exponents(c, base, x).unwrap().expect("covered");
            let signed: Vec<BigInt> = e.iter().map(|&v| BigInt::from(v)).collect();
            verify_exponents(r, base, x, &BigInt::ONE, &signed).unwrap();
            e
        })
        .collect()
}

#[test]
fn small_bases_are_the_natural_ones() {
    let c = &mut ctx();
    // Bach–Driscoll–Shallit's example: 6 behaves like a prime for 30 and 42.
    assert_eq!(refine(c, &ns(&[30, 42])).unwrap(), ns(&[5, 6, 7]));
    assert_eq!(refine(c, &ns(&[6, 2])).unwrap(), ns(&[2, 3]));
    assert_eq!(refine(c, &ns(&[4, 6])).unwrap(), ns(&[2, 3]));
    // Perfect powers reduce to their roots: 8 → 2, 4 → 2.
    assert_eq!(refine(c, &ns(&[8])).unwrap(), ns(&[2]));
    assert_eq!(refine(c, &ns(&[4, 3])).unwrap(), ns(&[2, 3]));
    assert_eq!(refine(c, &ns(&[36])).unwrap(), ns(&[6]));
    assert_eq!(refine(c, &ns(&[1, 1])).unwrap(), Vec::<BigInt>::new());
    assert_eq!(
        checked(&ns(&[2, 3]), &ns(&[12, 9, 1])),
        vec![vec![2, 1], vec![0, 2], vec![0, 0]]
    );
    // 12/9 = 4/3: 2·log 2 − log 3.
    let r = &mut replay();
    verify_exponents(r, &ns(&[2, 3]), &n(4), &n(3), &ns(&[2, -1])).unwrap();
}

#[test]
fn the_base_does_not_depend_on_the_order() {
    let c = &mut ctx();
    let inputs = ns(&[360, 84, 1001, 49, 6, 1024, 75]);
    let base = refine(c, &inputs).unwrap();
    checked(&base, &inputs);
    let mut reversed = inputs.clone();
    reversed.reverse();
    assert_eq!(refine(c, &reversed).unwrap(), base);
    let rotated: Vec<BigInt> = inputs[3..].iter().chain(&inputs[..3]).cloned().collect();
    assert_eq!(refine(c, &rotated).unwrap(), base);
}

/// q, q + 2, q + 4 for an odd 60-digit q: pairwise coprime (their differences divide 4, all odd).
fn sixty_digit_triple() -> [BigInt; 3] {
    let q = BigInt::from_str_decimal("100000000000000000000000000000000000000000000000000000000391").unwrap();
    [q.clone(), &q + &n(2), &q + &n(4)]
}

#[test]
fn large_integers_sharing_factors_need_no_factoring() {
    let c = &mut ctx();
    let [a, b, d] = sixty_digit_triple();
    let inputs = vec![&(&a * &a) * &b, &b * &(&(&d * &d) * &d), &a * &d, &(&a * &b) * &d];
    let base = refine(c, &inputs).unwrap();
    let mut expected = vec![a.clone(), b.clone(), d.clone()];
    expected.sort();
    assert_eq!(base, expected);
    let e = checked(&base, &inputs);
    let at = |x: &BigInt| base.iter().position(|y| y == x).unwrap();
    assert_eq!((e[0][at(&a)], e[0][at(&b)], e[0][at(&d)]), (2, 1, 0));
    assert_eq!((e[1][at(&a)], e[1][at(&b)], e[1][at(&d)]), (0, 1, 3));
    // Products of several 60-digit numbers, shuffled: the same base whatever the order.
    let mut many = Vec::new();
    for i in 0..6i64 {
        let x = &a + &n(1000 * i + 6);
        let y = &b + &n(1000 * i + 10);
        many.push(&x * &y);
        many.push(&y * &d);
        many.push(&(&x * &x) * &a);
    }
    let base = refine(c, &many).unwrap();
    checked(&base, &many);
    many.reverse();
    assert_eq!(refine(c, &many).unwrap(), base);
}

#[test]
fn tampered_bases_and_exponents_are_rejected() {
    let r = &mut replay();
    assert!(verify_base(r, &ns(&[2, 6])).is_err(), "not coprime");
    assert!(verify_base(r, &ns(&[3, 2])).is_err(), "order");
    assert!(verify_base(r, &ns(&[1, 2])).is_err(), "above 1");
    assert!(verify_base(r, &ns(&[4, 3])).is_err(), "a perfect power");
    assert!(verify_exponents(r, &ns(&[2, 3]), &n(12), &n(1), &ns(&[1, 1])).is_err());
    assert!(verify_exponents(r, &ns(&[2, 3]), &n(4), &n(3), &ns(&[2, 1])).is_err());
    assert!(
        verify_exponents(r, &ns(&[2, 3]), &n(4), &n(3), &ns(&[2])).is_err(),
        "shape"
    );
}

#[test]
fn refinement_is_a_producer() {
    assert!(refine(&mut replay(), &ns(&[6, 4])).is_err());
}
