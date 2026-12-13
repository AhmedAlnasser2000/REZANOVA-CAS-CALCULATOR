// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::tower::Level as TowerLevel;
use crate::tower_field::{level_field, to_level};

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn k(c: &mut Ctx, t: &Tower, h: usize, n: i64, d: i64) -> Element {
    let q = Rational::new(c, &BigInt::from(n), &BigInt::from(d)).unwrap();
    t.rational(c, h, &q).unwrap()
}

/// Q(x)(t1)…: each level `log` of the previous generator (log x first), or `exp` of x.
fn tower(c: &mut Ctx, kinds: &[Kind]) -> Tower {
    let mut t = Tower { levels: Vec::new() };
    for (i, kind) in kinds.iter().enumerate() {
        let base = i + 1;
        let (argument, rule) = match kind {
            Kind::Logarithmic => {
                let g = t.generator(c, base).unwrap();
                let dg = t.derive(c, base, &g).unwrap();
                let rule = t.div(c, base, &dg, &g).unwrap();
                (g, rule)
            }
            Kind::Exponential => {
                let x = t.generator(c, 1).unwrap();
                (t.embed(c, 1, base, &x).unwrap(), t.one(base))
            }
        };
        t.levels.push(TowerLevel {
            kind: *kind,
            argument,
            rule,
            logarithm: *kind == Kind::Logarithmic,
        });
    }
    Tower::new(c, t.levels).unwrap()
}

#[test]
fn residues_and_log_terms_at_a_level() {
    let mut c = ctx();
    let t = tower(&mut c, &[Kind::Logarithmic]);
    let field = level_field(&t, 2).unwrap();
    let g = t.generator(&mut c, 2).unwrap();
    let x = t.generator(&mut c, 1).unwrap();
    let x2 = t.embed(&mut c, 1, 2, &x).unwrap();
    // 1/(x·t) = D(log t): the residue 1, descended to Q.
    let xt = t.mul(&mut c, 2, &x2, &g).unwrap();
    let r = t.inverse(&mut c, 2, &xt).unwrap();
    let residual = to_level(&mut c, &field, &r).unwrap();
    let e = tower_residues(&mut c, &field, &residual).unwrap();
    assert_eq!(e.residue.nonconstant, None);
    let constants: Vec<Rational> = e.descent.iter().map(|d| d.constant.clone()).collect();
    assert_eq!(constants, vec![Rational::integer(BigInt::from(-1)), Rational::one()]);
    assert_eq!(e.residue.terms.len(), 1);
    let p = FirstPrimitive {
        field_part: field.zero(),
        terms: e.residue.terms.clone(),
    };
    assert_eq!(primitive_derivative(&mut c, &field, &p).unwrap(), residual);
    // 1/t: the residue x is not constant.
    let inv = t.inverse(&mut c, 2, &g).unwrap();
    let residual = to_level(&mut c, &field, &inv).unwrap();
    assert_eq!(
        tower_residues(&mut c, &field, &residual).unwrap().residue.nonconstant,
        Some(0)
    );
}

#[test]
fn polynomial_reductions_at_a_logarithmic_level() {
    let mut c = ctx();
    let t = tower(&mut c, &[Kind::Logarithmic]);
    let g = t.generator(&mut c, 2).unwrap();
    let x = t.generator(&mut c, 1).unwrap();
    let x2 = t.embed(&mut c, 1, 2, &x).unwrap();
    // ∫ t/x = t^2/2, nothing left below.
    let f = t.div(&mut c, 2, &g, &x2).unwrap();
    let e = reduce_polynomial(&mut c, &t, 2, &f).unwrap();
    let g2 = t.mul(&mut c, 2, &g, &g).unwrap();
    let half = k(&mut c, &t, 2, 1, 2);
    let expected = t.mul(&mut c, 2, &half, &g2).unwrap();
    assert_eq!(e.field_part, expected);
    assert_eq!(e.remainder, Some(t.zero(1)));
    // ∫ t = x·t − ∫ 1: the correction x·t, and −1 left below.
    let e = reduce_polynomial(&mut c, &t, 2, &g).unwrap();
    let expected = t.mul(&mut c, 2, &x2, &g).unwrap();
    assert_eq!(e.field_part, expected);
    let minus = k(&mut c, &t, 1, -1, 1);
    assert_eq!(e.remainder, Some(minus));
    // t/(x(x+1)): log(x+1) is not in the field, a logarithmic-coefficient obstruction.
    let x1 = t.add(&mut c, 2, &x2, &t.one(2)).unwrap();
    let d = t.mul(&mut c, 2, &x2, &x1).unwrap();
    let f = t.div(&mut c, 2, &g, &d).unwrap();
    let e = reduce_polynomial(&mut c, &t, 2, &f).unwrap();
    assert_eq!((e.failure, e.remainder), (Some(0), None));
}

#[test]
fn laurent_reductions_at_an_exponential_level() {
    let mut c = ctx();
    let t = tower(&mut c, &[Kind::Exponential]);
    let theta = t.generator(&mut c, 2).unwrap();
    let x = t.generator(&mut c, 1).unwrap();
    let x2 = t.embed(&mut c, 1, 2, &x).unwrap();
    // x·θ + 1/θ + 3: (x − 1)·θ − 1/θ, and 3 left below.
    let a = t.mul(&mut c, 2, &x2, &theta).unwrap();
    let b = t.inverse(&mut c, 2, &theta).unwrap();
    let three = k(&mut c, &t, 2, 3, 1);
    let f = t.add(&mut c, 2, &a, &b).unwrap();
    let f = t.add(&mut c, 2, &f, &three).unwrap();
    let e = reduce_laurent(&mut c, &t, 2, &f).unwrap();
    assert_eq!(e.powers, vec![-1, 1]);
    let expected = k(&mut c, &t, 1, 3, 1);
    assert_eq!(e.remainder, expected);
    let df = t.derive(&mut c, 2, &e.field_part).unwrap();
    let expected = t.add(&mut c, 2, &a, &b).unwrap();
    assert_eq!(df, expected);
    // θ/x: y′ + y = 1/x has no rational solution (the exponential integral).
    let f = t.div(&mut c, 2, &theta, &x2).unwrap();
    assert_eq!(reduce_laurent(&mut c, &t, 2, &f).unwrap().failure, Some(0));
}

#[test]
fn the_bridge_commutes_with_derivation() {
    let mut c = ctx();
    let t = tower(&mut c, &[Kind::Logarithmic, Kind::Logarithmic]);
    let (below, field) = (level_field(&t, 2).unwrap(), level_field(&t, 3).unwrap());
    let g = t.generator(&mut c, 2).unwrap();
    let x = t.generator(&mut c, 1).unwrap();
    let x2 = t.embed(&mut c, 1, 2, &x).unwrap();
    // A primitive of level 2: t^2 plus log(t) from the residue of 1/(x·t).
    let xt = t.mul(&mut c, 2, &x2, &g).unwrap();
    let r = t.inverse(&mut c, 2, &xt).unwrap();
    let residual = to_level(&mut c, &below, &r).unwrap();
    let terms = tower_residues(&mut c, &below, &residual).unwrap().residue.terms;
    let g2 = t.mul(&mut c, 2, &g, &g).unwrap();
    let source = FirstPrimitive {
        field_part: to_level(&mut c, &below, &g2).unwrap(),
        terms,
    };
    let lifted = embed_parent(&mut c, &field, &below, &source).unwrap();
    let up = primitive_derivative(&mut c, &field, &lifted).unwrap();
    let down = primitive_derivative(&mut c, &below, &source).unwrap();
    let down = from_level(&mut c, &below, &down).unwrap();
    let down = t.embed(&mut c, 2, 3, &down).unwrap();
    assert_eq!(from_level(&mut c, &field, &up).unwrap(), down);
}
