// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tests of the closed-form substrate: the TypeScript suite's cases (`generators/substrate.test.ts`), with its
//! independent references (Python mpmath) and seeded identities. Its log-linear and Lambert-integer cases are in
//! `core/leaf_cases.rs`; TypeScript's expression wire has no Rust counterpart.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;
use rezanova_contract::json::parse;

use crate::core::algebra::integer::{iroot, perfect_power};
use crate::core::algebra::rational::{Rational, rational};
use crate::core::execution::Ctx;
use crate::core::representation::enclosure::{Bounds, Enclosed, enclose, exp_bounds, lambert_bounds, log_bounds};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::mathjson::{ReadFailure, read_expression, write_expression};
use crate::core::representation::real_order::{real_compare, real_sign};
use crate::core::representation::solution_set::{PointValue, compare_values};
use crate::core::test_support::{Seeded, TEST_BUDGET, mj, store};

fn ctx() -> Ctx {
    Ctx::new(TEST_BUDGET, TEST_BUDGET)
}

/// The enclosure at 100 bits lies within one last-digit unit of a reference decimal (Python mpmath).
fn near(s: &mut ExpressionStore, id: ExprId, reference: &str) {
    let negative = reference.starts_with('-');
    let (int, frac) = reference.trim_start_matches('-').split_once('.').unwrap();
    let scale = BigInt::from(10).pow(frac.len() as u64);
    let mut v: BigInt = format!("{int}{frac}").parse().unwrap();
    if negative {
        v = -v;
    }
    let Enclosed::Bounds(b) = enclose(s, id, 100).unwrap() else {
        panic!("{reference}: no bounds");
    };
    // lo ≤ r + ε and r − ε ≤ hi, with r = v/scale and ε = 1/scale.
    let one = BigInt::from(1);
    assert!(
        &b.lo.num * &scale <= (&v + &one) * &b.lo.den && (&v - &one) * &b.hi.den <= &b.hi.num * &scale,
        "{reference}"
    );
}

/// Integer roots and perfect powers are exact and bounded by bit length.
#[test]
fn integer_roots_and_perfect_powers() {
    let mut c = ctx();
    let mut rand = Seeded::new(7);
    for _ in 0..40 {
        let n = &rand.big(200) * &rand.big(200);
        let k = rand.int(1, 9) as u64;
        let m = n.abs();
        let r = iroot(&mut c, &m, k).unwrap();
        assert!(r.pow(k) <= m && (&r + &BigInt::from(1)).pow(k) > m, "{m}^(1/{k})");
    }
    assert_eq!(
        perfect_power(&mut c, &BigInt::from(2).pow(60)).unwrap(),
        (BigInt::from(2), 60)
    );
    assert_eq!(
        perfect_power(&mut c, &BigInt::from(6).pow(4)).unwrap(),
        (BigInt::from(6), 4)
    );
    assert_eq!(perfect_power(&mut c, &BigInt::from(12)).unwrap(), (BigInt::from(12), 1));
}

/// Number-only logs and exps fold exactly; domains are kept (x/x is not cancelled, nor 0·log x).
#[test]
fn number_only_logs_and_exps_fold_exactly() {
    let mut s = store();
    let x = s.symbol("x").unwrap();
    let log = |s: &mut ExpressionStore, q: i64, d: i64| {
        let f = s.fraction(q, d).unwrap();
        s.log(f).unwrap()
    };
    let l8 = log(&mut s, 8, 1);
    assert_eq!(mj(&mut s, l8), r#"["Multiply",3,["Ln",2]]"#);
    let l = log(&mut s, 1, 4);
    assert_eq!(mj(&mut s, l), r#"["Multiply",-2,["Ln",2]]"#);
    // q < 1: −log(1/q).
    let l = log(&mut s, 36, 49);
    assert_eq!(mj(&mut s, l), r#"["Multiply",-2,["Ln",["Rational",7,6]]]"#);
    let l2 = log(&mut s, 2, 1);
    let three = s.integer(3).unwrap();
    assert_eq!(s.div(l8, l2).unwrap(), three);
    let two = s.integer(2).unwrap();
    let root2 = s.sqrt(two).unwrap();
    let l = s.log(root2).unwrap();
    assert_eq!(mj(&mut s, l), r#"["Multiply",["Rational",1,2],["Ln",2]]"#);
    let l3 = log(&mut s, 3, 1);
    assert_eq!(s.exp(l3).unwrap(), three);
    let minus_two = s.integer(-2).unwrap();
    let m = s.mul(&[minus_two, l3]).unwrap();
    let ninth = s.fraction(1, 9).unwrap();
    assert_eq!(s.exp(m).unwrap(), ninth);
    let l5 = log(&mut s, 5, 1);
    let e5 = s.exp(l5).unwrap();
    assert_eq!(s.log(e5).unwrap(), l5);
    let shifted = s.add(&[x, l2]).unwrap();
    let ex = s.exp(x).unwrap();
    let doubled = s.mul(&[two, ex]).unwrap();
    assert_eq!(s.exp(shifted).unwrap(), doubled);
    let minus_x = s.neg(x).unwrap();
    let e_minus = s.exp(minus_x).unwrap();
    let one = s.integer(1).unwrap();
    assert_eq!(s.mul(&[ex, e_minus]).unwrap(), one);
    let two_x = s.mul(&[two, x]).unwrap();
    let e2x = s.exp(two_x).unwrap();
    assert_eq!(s.mul(&[ex, ex]).unwrap(), e2x);
    let minus_one = s.integer(-1).unwrap();
    let m2x = s.mul(&[minus_two, x]).unwrap();
    let left = s.pow(m2x, minus_one).unwrap();
    let minus_half = s.fraction(-1, 2).unwrap();
    let inv = s.pow(x, minus_one).unwrap();
    let right = s.mul(&[minus_half, inv]).unwrap();
    assert_eq!(left, right);
    let q = s.div(x, x).unwrap();
    assert!(matches!(s.node(q), Node::Mul(_)));
    let nought = s.integer(0).unwrap();
    let lx = s.log(x).unwrap();
    let z = s.mul(&[nought, lx]).unwrap();
    assert!(matches!(s.node(z), Node::Mul(_)));
}

/// W(s·eˢ) = s folds on the matching branch.
#[test]
fn lambert_folds_on_the_matching_branch() {
    let mut s = store();
    let e = |s: &mut ExpressionStore, q: i64| {
        let n = s.integer(q).unwrap();
        s.exp(n).unwrap()
    };
    let w = |s: &mut ExpressionStore, k: ExprId, branch: i8| {
        s.apply(if branch == 0 { Func::Lambertw } else { Func::Lambertwm1 }, k)
            .unwrap()
    };
    let (one, minus_one, minus_two, nought) = (
        s.integer(1).unwrap(),
        s.integer(-1).unwrap(),
        s.integer(-2).unwrap(),
        s.integer(0).unwrap(),
    );
    let e1 = e(&mut s, 1);
    assert_eq!(w(&mut s, e1, 0), one);
    let em1 = e(&mut s, -1);
    let k1 = s.mul(&[minus_one, em1]).unwrap();
    assert_eq!(w(&mut s, k1, 0), minus_one);
    assert_eq!(w(&mut s, k1, -1), minus_one);
    let em2 = e(&mut s, -2);
    let k2 = s.mul(&[minus_two, em2]).unwrap();
    assert_eq!(w(&mut s, k2, -1), minus_two);
    // W₀(−2e⁻²) ≠ −2.
    let principal = w(&mut s, k2, 0);
    assert!(matches!(s.node(principal), Node::Apply { .. }));
    assert_eq!(w(&mut s, nought, 0), nought);
}

/// LambertW round-trips through MathJSON; a branch other than 0 and −1 is unsupported.
#[test]
fn lambert_round_trips_through_mathjson() {
    let mut s = store();
    for json in [
        r#"["LambertW",1]"#,
        r#"["LambertW",["Multiply",["Rational",-1,4],["Exp",-1]],-1]"#,
    ] {
        let id = read_expression(&mut s, &parse(json).unwrap()).unwrap().unwrap();
        assert_eq!(write_expression(&mut s, id).unwrap().to_text(), json);
    }
    let r = read_expression(&mut s, &parse(r#"["LambertW",1,2]"#).unwrap()).unwrap();
    assert!(matches!(r, Err(ReadFailure::Unsupported { head, .. }) if head == "LambertW"));
}

/// Certified enclosures match independent references.
#[test]
fn enclosures_match_independent_references() {
    let mut s = store();
    let e = s.constant("e").unwrap();
    near(&mut s, e, "2.718281828459045235360287");
    let pi = s.constant("pi").unwrap();
    near(&mut s, pi, "3.141592653589793238462643");
    let two = s.integer(2).unwrap();
    let l2 = s.log(two).unwrap();
    near(&mut s, l2, "0.6931471805599453094172321");
    let ee = s.exp(e).unwrap();
    let eee = s.exp(ee).unwrap();
    near(&mut s, eee, "3814279.10476022059220922");
    let one = s.integer(1).unwrap();
    let w1 = s.apply(Func::Lambertw, one).unwrap();
    near(&mut s, w1, "0.5671432904097838729999687");
    let (minus_half, minus_one) = (s.fraction(-1, 2).unwrap(), s.integer(-1).unwrap());
    let em1 = s.exp(minus_one).unwrap();
    let k = s.mul(&[minus_half, em1]).unwrap();
    let wm1 = s.apply(Func::Lambertwm1, k).unwrap();
    near(&mut s, wm1, "-2.678346990016660653412885");
    let w0 = s.apply(Func::Lambertw, k).unwrap();
    near(&mut s, w0, "-0.2319609529865344347443165");
    let four = s.integer(4).unwrap();
    let cube = s.root(four, &BigInt::from(3)).unwrap();
    let ec = s.exp(cube).unwrap();
    near(&mut s, ec, "4.891020886624697146343337");
}

fn contains(b: &Bounds, q: &Rational) -> bool {
    &b.lo.num * &q.den <= &q.num * &b.lo.den && &q.num * &b.hi.den <= &b.hi.num * &q.den
}

/// Enclosures are sound on seeded identities: log(exp q) ∋ q, exp(log q) ∋ q, W(q·e^q) ∋ q.
#[test]
fn enclosures_are_sound_on_seeded_identities() {
    let mut c = ctx();
    let mut rand = Seeded::new(11);
    for _ in 0..25 {
        let (n, d) = (rand.int(-4000, 4000), rand.int(1, 997));
        let q = rational(&mut c, BigInt::from(n), BigInt::from(d)).unwrap();
        let e = exp_bounds(&mut c, &q, 80).unwrap();
        let (l, h) = (
            log_bounds(&mut c, &e.lo, 80).unwrap(),
            log_bounds(&mut c, &e.hi, 80).unwrap(),
        );
        assert!(contains(&Bounds { lo: l.lo, hi: h.hi }, &q), "log(exp {n}/{d})");
        if q.num.is_positive() {
            let lg = log_bounds(&mut c, &q, 80).unwrap();
            let (a, b) = (
                exp_bounds(&mut c, &lg.lo, 80).unwrap(),
                exp_bounds(&mut c, &lg.hi, 80).unwrap(),
            );
            assert!(contains(&Bounds { lo: a.lo, hi: b.hi }, &q), "exp(log {n}/{d})");
        }
        if q.num >= -&q.den && q.num < &BigInt::from(3) * &q.den {
            let f = exp_bounds(&mut c, &q, 120).unwrap();
            let k1 = rational(&mut c, &q.num * &f.lo.num, &q.den * &f.lo.den).unwrap();
            let k2 = rational(&mut c, &q.num * &f.hi.num, &q.den * &f.hi.den).unwrap();
            let (lo, hi) = if &k1.num * &k2.den <= &k2.num * &k1.den {
                (k1, k2)
            } else {
                (k2, k1)
            };
            let (a, b) = (
                lambert_bounds(&mut c, &lo, 0, 60).unwrap(),
                lambert_bounds(&mut c, &hi, 0, 60).unwrap(),
            );
            assert!(contains(&Bounds { lo: a.lo, hi: b.hi }, &q), "W({n}/{d}·e^q)");
        }
    }
}

/// Closed forms are ordered and signed exactly.
#[test]
fn closed_forms_are_ordered_and_signed_exactly() {
    let mut s = store();
    let (e, pi) = (s.constant("e").unwrap(), s.constant("pi").unwrap());
    let epi = s.exp(pi).unwrap();
    let pie = s.pow(pi, e).unwrap();
    let d = s.sub(epi, pie).unwrap();
    assert_eq!(real_sign(&mut s, d).unwrap(), 1);
    let (one, two, three, four) = (
        s.integer(1).unwrap(),
        s.integer(2).unwrap(),
        s.integer(3).unwrap(),
        s.integer(4).unwrap(),
    );
    let l3 = s.log(three).unwrap();
    assert_eq!(real_compare(&mut s, l3, one).unwrap(), 1);
    let (l4, l2) = (s.log(four).unwrap(), s.log(two).unwrap());
    let twice = s.mul(&[two, l2]).unwrap();
    let z = s.sub(l4, twice).unwrap();
    assert_eq!(real_sign(&mut s, z).unwrap(), 0);
    let pts: Vec<PointValue> = [one, l2, e].into_iter().map(PointValue::Expression).collect();
    assert_eq!(compare_values(&mut s, &pts[1], &pts[0]).unwrap(), Ordering::Less);
    assert_eq!(compare_values(&mut s, &pts[2], &pts[0]).unwrap(), Ordering::Greater);
}
