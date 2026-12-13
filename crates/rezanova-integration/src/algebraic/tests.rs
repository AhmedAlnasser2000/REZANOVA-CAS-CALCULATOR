// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn q(n: i64) -> Alg<Rational> {
    Alg::Base(Rational::integer(BigInt::from(n)))
}

/// Q(√2) from a² − 2.
fn sqrt2(ctx: &mut Ctx) -> AlgebraicTower<RationalField> {
    let mut t = AlgebraicTower::new(RationalField);
    let relation = t.ring(0, "a").unwrap().make(ctx, vec![q(-2), q(0), q(1)]).unwrap();
    t.extend(ctx, "a", relation).unwrap();
    t
}

#[test]
fn a_quadratic_field_inverts_and_reduces() {
    let c = &mut ctx();
    let t = sqrt2(c);
    let k = t.top();
    let a = k.generator(c).unwrap();
    let square = k.mul(c, &a, &a).unwrap();
    assert_eq!(square, k.of_integer(c, &BigInt::from(2)).unwrap());
    let one_plus = k.add(c, &k.one(), &a).unwrap();
    let inverse = k.inverse(c, &one_plus).unwrap();
    assert_eq!(inverse, k.sub(c, &a, &k.one()).unwrap());
    assert_eq!(k.mul(c, &inverse, &one_plus).unwrap(), k.one());
    t.verify(c).unwrap();
}

#[test]
fn reducible_and_constant_relations_are_refused() {
    let c = &mut ctx();
    let mut t = AlgebraicTower::new(RationalField);
    let scratch = AlgebraicTower::new(RationalField);
    let r = PolyRing::new(scratch.top(), "a").unwrap();
    let reducible = r.make(c, vec![q(-4), q(0), q(1)]).unwrap();
    let e = t.extend(c, "a", reducible).unwrap_err();
    assert_eq!(
        (e.code, e.reason.as_str()),
        (Code::InvalidInput, "irreducible algebraic relation required")
    );
    let constant = r.make(c, vec![q(3)]).unwrap();
    let e = t.extend(c, "a", constant).unwrap_err();
    assert_eq!(
        (e.code, e.reason.as_str()),
        (Code::InvalidInput, "nonconstant algebraic defining relation required")
    );
    assert_eq!(t.height(), 0);
}

#[test]
fn a_linear_relation_is_a_degree_one_level_at_any_height() {
    let c = &mut ctx();
    let mut t = sqrt2(c);
    let (a, relation) = {
        let r = t.ring(1, "b").unwrap();
        let k = t.top();
        let a = k.generator(c).unwrap();
        let minus_a = k.neg(c, &a).unwrap();
        let three = k.of_integer(c, &BigInt::from(3)).unwrap();
        (a.clone(), r.make(c, vec![minus_a, three]).unwrap())
    };
    t.extend(c, "b", relation).unwrap();
    let top = t.top();
    let b = top.generator(c).unwrap();
    let three = top.of_integer(c, &BigInt::from(3)).unwrap();
    let three_b = top.mul(c, &three, &b).unwrap();
    let a2 = top.embed(c, a).unwrap();
    assert_eq!(three_b, a2);
    t.verify(c).unwrap();
}

#[test]
fn an_algebraic_parent_waits_for_trager() {
    let c = &mut ctx();
    let mut t = sqrt2(c);
    let relation = {
        let r = t.ring(1, "b").unwrap();
        let k = t.top();
        let minus_three = k.of_integer(c, &BigInt::from(-3)).unwrap();
        r.make(c, vec![minus_three, k.zero(), k.one()]).unwrap()
    };
    assert_eq!(t.extend(c, "b", relation).unwrap_err().code, Code::Unsupported);
}

#[test]
fn elements_of_the_wrong_height_are_refused() {
    let c = &mut ctx();
    let t = sqrt2(c);
    let k = t.top();
    assert_eq!(k.add(c, &q(1), &k.one()).unwrap_err().code, Code::DomainMismatch);
    assert!(k.check(&q(1)).is_err());
    assert!(t.field(2).is_err());
}

#[test]
fn an_extension_of_q_x() {
    let c = &mut ctx();
    let base = RationalFunctions::new(c).unwrap();
    let x = base.tower().generator(c, 1).unwrap();
    let mut t = AlgebraicTower::new(base.clone());
    // a² − x is irreducible over Q(x); a² − x² is not.
    let minus_x = base.neg(c, &x).unwrap();
    let relation = t
        .ring(0, "a")
        .unwrap()
        .make(
            c,
            vec![Alg::Base(minus_x), Alg::Base(base.zero()), Alg::Base(base.one())],
        )
        .unwrap();
    let mut reducible_tower = t.clone();
    t.extend(c, "a", relation).unwrap();
    let k = t.top();
    let a = k.generator(c).unwrap();
    assert_eq!(
        k.mul(c, &a, &a).unwrap(),
        Alg::Ext(t.ring(0, "z").unwrap().constant(c, Alg::Base(x.clone())).unwrap())
    );
    t.verify(c).unwrap();
    let x2 = base.mul(c, &x, &x).unwrap();
    let minus_x2 = base.neg(c, &x2).unwrap();
    let square = reducible_tower
        .ring(0, "a")
        .unwrap()
        .make(
            c,
            vec![Alg::Base(minus_x2), Alg::Base(base.zero()), Alg::Base(base.one())],
        )
        .unwrap();
    let e = reducible_tower.extend(c, "a", square).unwrap_err();
    assert_eq!(e.reason, "irreducible algebraic relation required");
}
