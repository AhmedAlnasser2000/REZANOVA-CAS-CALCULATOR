// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3 tests: Abbott's examples, Pratt's certificates, and forged certificates refused.

use super::*;
use crate::execution::Limits;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn ints(cs: &[i64]) -> Vec<BigInt> {
    cs.iter().map(|&c| BigInt::from(c)).collect()
}

#[test]
fn degree_patterns_and_witnesses() {
    let c = &mut ctx();
    // x⁴ + x³ + 3x + 4 (Abbott §2.1): degrees {1, 3} modulo 2 and {2, 2} modulo 5 exclude every degree.
    let f = ints(&[4, 3, 0, 1, 1]);
    let s = find_shortcut(c, &f).unwrap().unwrap();
    assert!(matches!(s, Shortcut::Patterns(_)), "{s:?}");
    verify_shortcut(c, &f, &s).unwrap();
    // x⁴ + 1 splits into quadratics modulo every prime: only a large-prime witness can certify it.
    let f = ints(&[1, 0, 0, 0, 1]);
    let s = find_shortcut(c, &f).unwrap().unwrap();
    assert!(matches!(s, Shortcut::Witness { .. }), "{s:?}");
    verify_shortcut(c, &f, &s).unwrap();
    // x¹² + 12x⁴ + 92 (Abbott, Example 2.3).
    let mut f = vec![BigInt::ZERO; 13];
    f[0] = BigInt::from(92);
    f[4] = BigInt::from(12);
    f[12] = BigInt::from(1);
    let s = find_shortcut(c, &f).unwrap().unwrap();
    verify_shortcut(c, &f, &s).unwrap();
    // A reducible polynomial has none, and a certificate borrowed from another polynomial is refused.
    let g = ints(&[-1, 0, 0, 0, 1]);
    assert!(find_shortcut(c, &g).unwrap().is_none());
    let borrowed = find_shortcut(c, &ints(&[1, 0, 0, 0, 1])).unwrap().unwrap();
    assert!(verify_shortcut(c, &g, &borrowed).is_err());
}

#[test]
fn pratt_certificates() {
    let c = &mut ctx();
    // 2⁶¹ − 1 is prime; 2⁶¹ + 1 is not.
    let p = isub(c, &BigInt::from(1u64 << 61), &BigInt::from(1u64)).unwrap();
    let w = pratt(c, &p, 0).unwrap().unwrap();
    verify_prime(c, &p, Some(&w)).unwrap();
    let q = iadd(c, &BigInt::from(1u64 << 61), &BigInt::from(1u64)).unwrap();
    assert!(pratt(c, &q, 0).unwrap().is_none());
    assert!(verify_prime(c, &q, Some(&w)).is_err());
    // Checked with every producer refused: the certificate is all a checker needs.
    let replay = &mut ctx();
    replay.forbid_producers();
    verify_prime(replay, &p, Some(&w)).unwrap();
}
