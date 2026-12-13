// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::differential::RationalBase;
use crate::execution::Limits;
use crate::poly::{divide, extended_gcd};
use crate::tower::{Kind, Level};

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

/// Q(x)(t) with t = log x.
fn log_tower(c: &mut Ctx) -> Tower {
    let empty = Tower { levels: Vec::new() };
    let x = empty.generator(c, 1).unwrap();
    let rule = empty.inverse(c, 1, &x).unwrap();
    Tower::new(
        c,
        vec![Level {
            kind: Kind::Logarithmic,
            argument: x,
            rule,
            logarithm: true,
        }],
    )
    .unwrap()
}

#[test]
fn rationals_as_height_zero() {
    let mut c = ctx();
    let t = log_tower(&mut c);
    let f = TowerField { tower: &t, h: 0 };
    let r = |c: &mut Ctx, n: i64, d: i64| Rational::new(c, &BigInt::from(n), &BigInt::from(d)).unwrap();
    let (h, th) = (r(&mut c, 1, 2), r(&mut c, -1, 3));
    let half = t.rational(&mut c, 0, &h).unwrap();
    let third = t.rational(&mut c, 0, &th).unwrap();
    let sum = f.add(&mut c, &half, &third).unwrap();
    let sixth = r(&mut c, 1, 6);
    assert_eq!(scalar(&mut c, &sum).unwrap(), sixth);
    let quotient = f.exact_divide(&mut c, &half, &third).unwrap();
    let expected = r(&mut c, -3, 2);
    assert_eq!(scalar(&mut c, &quotient).unwrap(), expected);
}

#[test]
fn fractions_values_and_euclid_over_a_level() {
    let mut c = ctx();
    let t = log_tower(&mut c);
    let r = level_ring(&t, 2).unwrap();
    // a = (t^2 − x)/(x·t + 1): its view is ((t^2 − x)/x) / (t + 1/x).
    let g = t.generator(&mut c, 2).unwrap();
    let x = t.generator(&mut c, 1).unwrap();
    let x2 = t.embed(&mut c, 1, 2, &x).unwrap();
    let g2 = t.mul(&mut c, 2, &g, &g).unwrap();
    let top = t.sub(&mut c, 2, &g2, &x2).unwrap();
    let xg = t.mul(&mut c, 2, &x2, &g).unwrap();
    let bottom = t.add(&mut c, 2, &xg, &t.one(2)).unwrap();
    let a = t.div(&mut c, 2, &top, &bottom).unwrap();
    let (n, d) = fraction(&mut c, &r, 2, &a).unwrap();
    assert_eq!(d.degree(), 1);
    assert_eq!(d.leading(), Some(&t.one(1)));
    let back = t.from_view(&mut c, 2, n.coefficients(), d.coefficients()).unwrap();
    assert_eq!(back, a);
    let expected = t.div(&mut c, 2, &bottom, &x2).unwrap();
    assert_eq!(value(&mut c, &r, 2, &d).unwrap(), expected);
    // Division and the extended Euclidean algorithm over Q(x)[t].
    let division = divide(&mut c, &r, &n, &d).unwrap();
    let back = r.mul(&mut c, &division.quotient, &d).unwrap();
    let back = r.add(&mut c, &back, &division.remainder).unwrap();
    assert_eq!(back, n);
    let bezout = extended_gcd(&mut c, &r, &n, &d).unwrap();
    assert_eq!(bezout.gcd, r.one());
    let (sa, tb) = (
        r.mul(&mut c, &bezout.s, &n).unwrap(),
        r.mul(&mut c, &bezout.t, &d).unwrap(),
    );
    assert_eq!(r.add(&mut c, &sa, &tb).unwrap(), r.one());
    // The derivative of a polynomial value is a polynomial; of 1/t it is not.
    let dv = value(&mut c, &r, 2, &d).unwrap();
    let dt = t.derive(&mut c, 2, &dv).unwrap();
    assert!(polynomial(&mut c, &r, 2, &dt).is_ok());
    let inv = t.inverse(&mut c, 2, &g).unwrap();
    let dinv = t.derive(&mut c, 2, &inv).unwrap();
    assert!(polynomial(&mut c, &r, 2, &dinv).is_err());
}

#[test]
fn levels_as_differential_fields() {
    let mut c = ctx();
    let t = log_tower(&mut c);
    let field = level_field(&t, 2).unwrap();
    let g = t.generator(&mut c, 2).unwrap();
    let x = t.generator(&mut c, 1).unwrap();
    let x2 = t.embed(&mut c, 1, 2, &x).unwrap();
    let top = t.add(&mut c, 2, &g, &x2).unwrap();
    let bottom = t.mul(&mut c, 2, &g, &g).unwrap();
    let bottom = t.add(&mut c, 2, &bottom, &t.one(2)).unwrap();
    let a = t.div(&mut c, 2, &top, &bottom).unwrap();
    // The view round-trips, and the one-level derivation is the tower's.
    let f = to_level(&mut c, &field, &a).unwrap();
    assert_eq!(from_level(&mut c, &field, &f).unwrap(), a);
    let df = field.derive(&mut c, &f).unwrap();
    let da = t.derive(&mut c, 2, &a).unwrap();
    assert_eq!(from_level(&mut c, &field, &df).unwrap(), da);
    // Field arithmetic agrees with the flat tower's.
    let ff = field.mul(&mut c, &f, &f).unwrap();
    let aa = t.mul(&mut c, 2, &a, &a).unwrap();
    assert_eq!(from_level(&mut c, &field, &ff).unwrap(), aa);
    // Level 1 is Q(x) over Q, with x′ = 1; constants descend to Q.
    let q = level_field(&t, 1).unwrap();
    let xv = to_level(&mut c, &q, &x).unwrap();
    assert_eq!(q.derive(&mut c, &xv).unwrap(), q.one());
    let half = Rational::new(&mut c, &BigInt::from(1), &BigInt::from(2)).unwrap();
    let h = TowerField { tower: &t, h: 1 }.of_rational(&mut c, &half).unwrap();
    assert_eq!(TowerField { tower: &t, h: 1 }.scalar(&mut c, &h).unwrap(), Some(half));
    assert_eq!(TowerField { tower: &t, h: 1 }.scalar(&mut c, &x).unwrap(), None);
}
