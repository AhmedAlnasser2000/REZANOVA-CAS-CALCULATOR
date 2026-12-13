// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use alloc::vec;

use super::*;
use crate::execution::Limits;
use crate::tower::{Kind, Level};

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

/// Q(x)(t) with t = log x.
fn tower(c: &mut Ctx) -> Tower {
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

/// The product of polynomials over the field of height h.
fn times(c: &mut Ctx, t: &Tower, h: usize, a: &[Element], b: &[Element]) -> Vec<Element> {
    let mut out = vec![t.zero(h); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            let p = t.mul(c, h, x, y).unwrap();
            out[i + j] = t.add(c, h, &out[i + j], &p).unwrap();
        }
    }
    out
}

#[test]
fn factors_over_a_tower_field_reconstruct_the_input() {
    let mut c = ctx();
    let t = tower(&mut c);
    let g = t.generator(&mut c, 2).unwrap();
    let (one, zero) = (t.one(2), t.zero(2));
    let minus = t.neg(&mut c, 2, &g).unwrap();
    // (z − t)(z + t)·(z − t) with a leading 3: three factors with multiplicities 2 and 1, unit 3.
    let three = t
        .rational(&mut c, 2, &Rational::integer(rezanova_bigint::BigInt::from(3)))
        .unwrap();
    let a = vec![minus.clone(), one.clone()];
    let b = vec![g.clone(), one.clone()];
    let p = times(&mut c, &t, 2, &a, &b);
    let p = times(&mut c, &t, 2, &p, &a);
    let p = times(&mut c, &t, 2, &p, core::slice::from_ref(&three));
    let f = factor_tower_polynomial(&mut c, &t, 2, &p).unwrap().unwrap();
    assert_eq!(f.unit, three);
    let mut found: Vec<(Vec<Element>, u64)> = f.factors.clone();
    found.sort_by_key(|(_, m)| *m);
    assert_eq!(found, vec![(b.clone(), 1), (a.clone(), 2)]);
    // Zero and constants.
    assert!(
        factor_tower_polynomial(&mut c, &t, 2, core::slice::from_ref(&zero))
            .unwrap()
            .is_none()
    );
    let constant = factor_tower_polynomial(&mut c, &t, 2, core::slice::from_ref(&three))
        .unwrap()
        .unwrap();
    assert_eq!((constant.unit, constant.factors.len()), (three, 0));
}

#[test]
fn factorizations_check_without_producers_and_refuse_tampering() {
    let mut c = ctx();
    let t = tower(&mut c);
    let g = t.generator(&mut c, 2).unwrap();
    let one = t.one(2);
    let minus = t.neg(&mut c, 2, &g).unwrap();
    let three = t
        .rational(&mut c, 2, &Rational::integer(rezanova_bigint::BigInt::from(3)))
        .unwrap();
    let a = vec![minus, one.clone()];
    let b = vec![g.clone(), one.clone()];
    let p = times(&mut c, &t, 2, &a, &b);
    let p = times(&mut c, &t, 2, &p, &a);
    let p = times(&mut c, &t, 2, &p, core::slice::from_ref(&three));
    let f = factor_tower_polynomial(&mut c, &t, 2, &p).unwrap().unwrap();
    let constant = factor_tower_polynomial(&mut c, &t, 2, core::slice::from_ref(&three))
        .unwrap()
        .unwrap();
    c.forbid_producers();
    verify_tower_factorization(&mut c, &t, 2, &p, &f).unwrap();
    verify_tower_factorization(&mut c, &t, 2, core::slice::from_ref(&three), &constant).unwrap();
    // A wrong multiplicity, a swapped factor, a dropped component, a wrong unit.
    let mut bad = f.clone();
    bad.factors[0].1 += 1;
    assert!(verify_tower_factorization(&mut c, &t, 2, &p, &bad).is_err());
    let mut bad = f.clone();
    bad.factors[0].0 = vec![one.clone(), one.clone()];
    assert!(verify_tower_factorization(&mut c, &t, 2, &p, &bad).is_err());
    let mut bad = f.clone();
    bad.components.pop();
    assert!(verify_tower_factorization(&mut c, &t, 2, &p, &bad).is_err());
    let mut bad = f.clone();
    bad.unit = one.clone();
    assert!(verify_tower_factorization(&mut c, &t, 2, &p, &bad).is_err());
    // A reducible "factor": the product of the two, claimed irreducible with one leaf.
    let mut bad = f.clone();
    let product = times(&mut c, &t, 2, &a, &b);
    bad.factors = vec![(product, 1)];
    assert!(verify_tower_factorization(&mut c, &t, 2, &p, &bad).is_err());
}
