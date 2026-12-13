// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 44,
        allocation: 1 << 44,
    })
}

/// X² − n over the tower's top field, in `variable`.
fn square_minus(c: &mut Ctx, t: &AlgebraicTower<RationalField>, variable: &str, n: i64) -> P<Rational> {
    let k = t.top();
    let minus = k.of_integer(c, &BigInt::from(-n)).unwrap();
    t.ring(t.height(), variable)
        .unwrap()
        .make(c, vec![minus, k.zero(), k.one()])
        .unwrap()
}

fn checked(c: &mut Ctx, t: &AlgebraicTower<RationalField>, p: &P<Rational>) -> Factorization<RationalField> {
    let f = factor(c, t, t.height(), p).unwrap().unwrap();
    verify_factorization(c, t, t.height(), p, &f).unwrap();
    f
}

fn sqrt2(c: &mut Ctx) -> AlgebraicTower<RationalField> {
    let mut t = AlgebraicTower::new(RationalField);
    let relation = square_minus(c, &t, "a", 2);
    extend(c, &mut t, "a", relation).unwrap();
    t
}

#[test]
fn factoring_over_q_sqrt2() {
    let c = &mut ctx();
    let t = sqrt2(c);
    let x2 = square_minus(c, &t, "x", 2);
    let f = checked(c, &t, &x2);
    assert_eq!((f.route, f.factors.len()), (FactorRoute::Algebraic, 2));
    // x⁴ + 1 = (x² + √2·x + 1)(x² − √2·x + 1).
    let k = t.top();
    let r = t.ring(1, "x").unwrap();
    let x4 = r.make(c, vec![k.one(), k.zero(), k.zero(), k.zero(), k.one()]).unwrap();
    let f = checked(c, &t, &x4);
    assert_eq!(f.factors.len(), 2);
    assert!(f.factors.iter().all(|(p, m)| p.degree() == 2 && *m == 1));
    // x² − 3 stays irreducible; (x² − 3)²·(x − 1) has two components.
    let x3 = square_minus(c, &t, "x", 3);
    assert_eq!(checked(c, &t, &x3).factors.len(), 1);
    let square = r.mul(c, &x3, &x3).unwrap();
    let minus_one = k.neg(c, &k.one()).unwrap();
    let linear = r.make(c, vec![minus_one, k.one()]).unwrap();
    let mixed = r.mul(c, &square, &linear).unwrap();
    let f = checked(c, &t, &mixed);
    assert_eq!(f.factors.iter().map(|(_, m)| *m).collect::<Vec<_>>(), vec![1, 2]);
}

#[test]
fn levels_over_algebraic_fields() {
    let c = &mut ctx();
    let mut t = sqrt2(c);
    let relation = square_minus(c, &t, "b", 3);
    extend(c, &mut t, "b", relation).unwrap();
    let relation = square_minus(c, &t, "e", 5);
    extend(c, &mut t, "e", relation).unwrap();
    assert_eq!(t.height(), 3);
    t.verify_with(c, &mut check_level).unwrap();
    assert_eq!(t.verify(c).unwrap_err().code, Code::Unsupported);
    // x² − 6 splits over Q(√2, √3); x² − 8 is reducible over Q(√2), so it is refused as a level.
    let mut two = sqrt2(c);
    let six = square_minus(c, &t, "x", 6);
    let f = checked(c, &t, &six);
    assert_eq!(f.factors.len(), 2);
    let eight = square_minus(c, &two, "b", 8);
    let e = extend(c, &mut two, "b", eight).unwrap_err();
    assert_eq!(
        (e.code, e.reason.as_str()),
        (Code::InvalidInput, "irreducible algebraic relation required")
    );
}

#[test]
fn factoring_over_an_extension_of_q_x() {
    let c = &mut ctx();
    let base = RationalFunctions::new(c).unwrap();
    let x = base.tower().generator(c, 1).unwrap();
    let minus_x = base.neg(c, &x).unwrap();
    let mut t = AlgebraicTower::new(base.clone());
    let relation = t
        .ring(0, "a")
        .unwrap()
        .make(
            c,
            vec![
                Alg::Base(minus_x.clone()),
                Alg::Base(base.zero()),
                Alg::Base(base.one()),
            ],
        )
        .unwrap();
    extend(c, &mut t, "a", relation).unwrap();
    let k = t.top();
    let minus = k.embed(c, Alg::Base(minus_x)).unwrap();
    let p = t.ring(1, "y").unwrap().make(c, vec![minus, k.zero(), k.one()]).unwrap();
    let f = factor(c, &t, 1, &p).unwrap().unwrap();
    verify_factorization(c, &t, 1, &p, &f).unwrap();
    assert_eq!(f.factors.len(), 2);
}

#[test]
fn tampered_factorizations_are_refused() {
    let c = &mut ctx();
    let t = sqrt2(c);
    let x2 = square_minus(c, &t, "x", 2);
    let mut f = factor(c, &t, 1, &x2).unwrap().unwrap();
    f.factors.swap(0, 1);
    assert!(verify_factorization(c, &t, 1, &x2, &f).is_err());
}
