// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use alloc::vec;

use super::*;
use crate::alg_factor::check_level;
use crate::execution::Limits;
use crate::field::RationalField;
use crate::rational::Rational;
use rezanova_bigint::BigInt;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn q(n: i64) -> Alg<Rational> {
    Alg::Base(Rational::integer(BigInt::from(n)))
}

/// Q(√3)(√5): the second level's relation over the first.
fn tower(c: &mut Ctx) -> AlgebraicTower<RationalField> {
    let mut t = AlgebraicTower::new(RationalField);
    let r = t.ring(0, "a").unwrap().make(c, vec![q(-3), q(0), q(1)]).unwrap();
    t.extend(c, "a", r).unwrap();
    let k = t.field(1).unwrap();
    let five = k.of_integer(c, &BigInt::from(-5)).unwrap();
    let r = t.ring(1, "b").unwrap().make(c, vec![five, k.zero(), k.one()]).unwrap();
    crate::alg_factor::extend(c, &mut t, "b", r).unwrap();
    t
}

#[test]
fn every_level_carries_a_witness_that_checks() {
    let c = &mut ctx();
    let t = tower(c);
    let levels = t.levels().to_vec();
    assert_eq!(levels[1].separable.roots.len(), 1);
    AlgebraicTower::with_levels(c, RationalField, levels, &mut check_level).unwrap();
}

#[test]
fn forged_witnesses_are_refused() {
    let c = &mut ctx();
    let t = tower(c);
    // At p = 3 the first relation's image T² is not square-free.
    let mut levels = t.levels().to_vec();
    levels[0].separable = SeparableWitness {
        prime: 3,
        point: 0,
        roots: Vec::new(),
    };
    assert!(AlgebraicTower::with_levels(c, RationalField, levels, &mut check_level).is_err());
    // A root that is not a root of the first relation modulo the prime.
    let mut levels = t.levels().to_vec();
    let w = &mut levels[1].separable;
    w.roots[0] = (w.roots[0] + 1) % w.prime;
    assert!(AlgebraicTower::with_levels(c, RationalField, levels, &mut check_level).is_err());
}
