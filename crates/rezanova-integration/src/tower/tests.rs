// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::admission::Qx;
use crate::differential::Monomial;
use crate::execution::Limits;
use crate::field::{RationalField, Ring};
use crate::poly::PolyRing;
use crate::rational_function::FractionField;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn q(n: i64) -> Rational {
    Rational::integer(BigInt::from(n))
}

/// Q(x)(t1)(t2) with t1 = log x (t1′ = 1/x) and t2 = e^x (t2′ = t2).
fn log_exp(c: &mut Ctx) -> Tower {
    let empty = Tower { levels: Vec::new() };
    let x = empty.generator(c, 1).unwrap();
    let one = empty.one(1);
    let inv_x = empty.inverse(c, 1, &x).unwrap();
    let one2 = empty.one(2);
    let x2 = empty.embed(c, 1, 2, &x).unwrap();
    let levels = vec![
        Level {
            kind: Kind::Logarithmic,
            argument: x,
            rule: inv_x,
            logarithm: true,
        },
        Level {
            kind: Kind::Exponential,
            argument: x2,
            rule: one2,
            logarithm: false,
        },
    ];
    let _ = one;
    Tower::new(c, levels).unwrap()
}

#[test]
fn canonical_forms_views_and_text() {
    let mut c = ctx();
    let t = log_exp(&mut c);
    // (2x)/(4x^2 + 4x) is 1/(2x + 2), whose view is (1/2)/(1 + x).
    let r = ZRing::new(1);
    let n = r
        .make(
            &mut c,
            vec![Term {
                powers: vec![1],
                coefficient: BigInt::from(2),
            }],
        )
        .unwrap();
    let d = r
        .make(
            &mut c,
            vec![
                Term {
                    powers: vec![2],
                    coefficient: BigInt::from(4),
                },
                Term {
                    powers: vec![1],
                    coefficient: BigInt::from(4),
                },
            ],
        )
        .unwrap();
    let e = t.make(&mut c, 1, n, d).unwrap();
    assert_eq!(t.text(&mut c, &e).unwrap(), "<0:1>//<1:2|0:2>");
    let (vn, vd) = t.view(&mut c, 1, &e).unwrap();
    let half = Element {
        num: ZRing::new(0).one(),
        den: ZRing::new(0).constant(BigInt::from(2)),
    };
    assert_eq!((vn, vd.len()), (vec![half], 2));
    // Views and texts round-trip at every height.
    for (h, text) in [
        (1, "<1:3|0:-1>//<2:2|0:2>"),
        (2, "<1.1:1|0.2:2>//<1.0:1|0.1:-1>"),
        (3, "<1.0.1:4>//<0.2.0:6|0.0.1:2>"),
    ] {
        let e = t.parse(&mut c, h, text).unwrap();
        let back = t.text(&mut c, &e).unwrap();
        assert_eq!(t.parse(&mut c, h, &back).unwrap(), e, "{text}");
        let (vn, vd) = t.view(&mut c, h, &e).unwrap();
        assert_eq!(t.from_view(&mut c, h, &vn, &vd).unwrap(), e, "{text} view");
    }
    assert_eq!(t.text(&mut c, &t.zero(2)).unwrap(), "<>//<0.0:1>");
    assert!(t.parse(&mut c, 1, "<1:1>").is_err() && t.parse(&mut c, 2, "<1:1>//<0.0:1>").is_err());
}

#[test]
fn height_two_agrees_with_port2() {
    let mut c = ctx();
    let t = log_exp(&mut c);
    let k: Qx = FractionField::new(PolyRing::new(RationalField, "x").unwrap());
    let f = Monomial::exponential(k.clone(), "t", k.zero()).unwrap();
    let qx = |c: &mut Ctx, n: &[i64], d: &[i64]| {
        let p = |c: &mut Ctx, v: &[i64]| k.ring.make(c, v.iter().map(|x| q(*x)).collect()).unwrap();
        let (n, d) = (p(c, n), p(c, d));
        k.make(c, &n, &d).unwrap()
    };
    // An element of Q(x) as a tower element of height 1, through its rational coefficients.
    let lift = |c: &mut Ctx, e: &crate::admission::QxElement| -> Element {
        let side = |p: &crate::poly::Poly<Rational>| -> Vec<Element> {
            p.coefficients()
                .iter()
                .map(|r| Element {
                    num: ZRing::new(0).constant(r.numerator().clone()),
                    den: ZRing::new(0).constant(r.denominator().clone()),
                })
                .collect()
        };
        let (n, d) = (side(e.numerator()), side(e.denominator()));
        t.from_view(c, 1, &n, &d).unwrap()
    };
    let port2_view = |c: &mut Ctx,
                      e: &crate::rational_function::Fraction<crate::admission::QxElement>|
     -> (Vec<Element>, Vec<Element>) {
        (
            e.numerator().coefficients().iter().map(|x| lift(c, x)).collect(),
            e.denominator().coefficients().iter().map(|x| lift(c, x)).collect(),
        )
    };
    let samples = [
        (
            vec![qx(&mut c, &[1, 2], &[3]), qx(&mut c, &[0, 1], &[1, 1])],
            vec![qx(&mut c, &[1], &[1]), qx(&mut c, &[2], &[0, 1])],
        ),
        (
            vec![qx(&mut c, &[-1, 0, 1], &[1])],
            vec![qx(&mut c, &[1], &[1]), qx(&mut c, &[0], &[1]), qx(&mut c, &[1], &[2])],
        ),
        (
            vec![qx(&mut c, &[5], &[1, 0, 1]), qx(&mut c, &[1], &[1])],
            vec![qx(&mut c, &[1, 1], &[1])],
        ),
    ];
    let mut elements = Vec::new();
    for (n, d) in &samples {
        let (pn, pd) = (
            f.ring().make(&mut c, n.clone()).unwrap(),
            f.ring().make(&mut c, d.clone()).unwrap(),
        );
        let e = f.make(&mut c, &pn, &pd).unwrap();
        let (vn, vd) = port2_view(&mut c, &e);
        let te = t.from_view(&mut c, 2, &vn, &vd).unwrap();
        assert_eq!(t.view(&mut c, 2, &te).unwrap(), (vn, vd));
        elements.push((e, te));
    }
    for (a, ta) in &elements {
        for (b, tb) in &elements {
            let (m, tm) = (f.mul(&mut c, a, b).unwrap(), t.mul(&mut c, 2, ta, tb).unwrap());
            assert_eq!(t.view(&mut c, 2, &tm).unwrap(), port2_view(&mut c, &m));
            let (s, ts) = (f.add(&mut c, a, b).unwrap(), t.add(&mut c, 2, ta, tb).unwrap());
            assert_eq!(t.view(&mut c, 2, &ts).unwrap(), port2_view(&mut c, &s));
        }
    }
}

#[test]
fn derivatives_follow_the_rules() {
    let mut c = ctx();
    let t = log_exp(&mut c);
    let t1 = t.generator(&mut c, 2).unwrap();
    let t2 = t.generator(&mut c, 3).unwrap();
    let t1u = t.embed(&mut c, 2, 3, &t1).unwrap();
    let x = t.generator(&mut c, 1).unwrap();
    let inv_x = t.inverse(&mut c, 1, &x).unwrap();
    // D(t1) = 1/x and D(t2) = t2.
    assert_eq!(
        t.derive(&mut c, 2, &t1).unwrap(),
        t.embed(&mut c, 1, 2, &inv_x).unwrap()
    );
    assert_eq!(t.derive(&mut c, 3, &t2).unwrap(), t2);
    // D(t1·t2) = t2/x + t1·t2, and D(1/t1) = −1/(x·t1²).
    let p = t.mul(&mut c, 3, &t1u, &t2).unwrap();
    let inv_x3 = t.embed(&mut c, 1, 3, &inv_x).unwrap();
    let a = t.mul(&mut c, 3, &t2, &inv_x3).unwrap();
    let expected = t.add(&mut c, 3, &a, &p).unwrap();
    assert_eq!(t.derive(&mut c, 3, &p).unwrap(), expected);
    let inv = t.inverse(&mut c, 2, &t1).unwrap();
    let x2 = t.embed(&mut c, 1, 2, &x).unwrap();
    let sq = t.mul(&mut c, 2, &t1, &t1).unwrap();
    let den = t.mul(&mut c, 2, &x2, &sq).unwrap();
    let minus = t.inverse(&mut c, 2, &den).unwrap();
    assert_eq!(t.derive(&mut c, 2, &inv).unwrap(), t.neg(&mut c, 2, &minus).unwrap());
}

#[test]
fn a_forty_level_logarithm_chain() {
    let mut c = ctx();
    // t1 = log x, t_{i+1} = log t_i: t_{i+1}′ = t_i′/t_i.
    let mut tower = Tower { levels: Vec::new() };
    let x = tower.generator(&mut c, 1).unwrap();
    let mut argument = x.clone();
    let mut derivative = tower.one(1);
    for h in 1..=40 {
        let rule = tower.div(&mut c, h, &derivative, &argument).unwrap();
        tower.levels.push(Level {
            kind: Kind::Logarithmic,
            argument: argument.clone(),
            rule: rule.clone(),
            logarithm: true,
        });
        let generator = tower.generator(&mut c, h + 1).unwrap();
        derivative = tower.embed(&mut c, h, h + 1, &rule).unwrap();
        argument = generator;
    }
    let tower = Tower::new(&mut c, tower.levels).unwrap();
    let top = tower.height();
    let t = tower.generator(&mut c, top).unwrap();
    let d = tower.derive(&mut c, top, &t).unwrap();
    // D(t_40) = 1/(x·t_1·…·t_39).
    let mut product = tower.embed(&mut c, 1, top, &x).unwrap();
    for h in 2..top {
        let g = tower.generator(&mut c, h).unwrap();
        let g = tower.embed(&mut c, h, top, &g).unwrap();
        product = tower.mul(&mut c, top, &product, &g).unwrap();
    }
    assert_eq!(d, tower.inverse(&mut c, top, &product).unwrap());
    let text = tower.text(&mut c, &d).unwrap();
    assert_eq!(tower.parse(&mut c, top, &text).unwrap(), d);
    let (vn, vd) = tower.view(&mut c, top, &d).unwrap();
    assert_eq!(tower.from_view(&mut c, top, &vn, &vd).unwrap(), d);
}
