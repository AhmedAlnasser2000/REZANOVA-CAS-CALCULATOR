// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tests of the periodic substrate: the TypeScript suite's cases (`periodic/substrate.test.ts`): certified trig
//! enclosures against mpmath (40 digits), exact trig values and folds, exact angles, and the periodic sets' canonical
//! form. TypeScript's outcome wire has no Rust counterpart (Rust replays through the document).

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, rational};
use crate::core::algebraic::cyclotomic::{cyclotomic, euler_phi};
use crate::core::representation::angles::{angle_linear_is_zero, pi_multiple};
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, ExactValue, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func};
use crate::core::representation::solution_set::{Endpoint, Interval, PointValue, SolutionSet, normalize_set};
use crate::core::test_support::{describe_set, mj, store};

fn q(s: &mut ExpressionStore, n: i64, d: i64) -> ExprId {
    let r = rational(&mut s.ctx, BigInt::from(n), BigInt::from(d)).unwrap();
    s.number(r).unwrap()
}

fn qp(s: &mut ExpressionStore, n: i64, d: i64) -> ExprId {
    let (a, pi) = (q(s, n, d), s.pi().unwrap());
    s.mul(&[a, pi]).unwrap()
}

/// Certified trig enclosures at 140 bits hold mpmath's 40 digits within one unit of the 39th, and are narrower than
/// 10⁻⁴⁰.
#[test]
fn certified_trig_enclosures() {
    let cases: [(&str, Func, i64, i64, &str); 9] = [
        ("sin 1", Func::Sin, 1, 1, "0.8414709848078965066525023216302989996226"),
        ("cos 1", Func::Cos, 1, 1, "0.5403023058681397174009366074429766037323"),
        (
            "sin 10⁶",
            Func::Sin,
            1_000_000,
            1,
            "-0.3499935021712929521176524867807714690614",
        ),
        (
            "cos(−7/3)",
            Func::Cos,
            -7,
            3,
            "-0.6907581397498762927279716947563487870100",
        ),
        (
            "tan(1/2)",
            Func::Tan,
            1,
            2,
            "0.5463024898437905132551794657802853832976",
        ),
        ("atan 2", Func::Atan, 2, 1, "1.1071487177940905030170654601785370400700"),
        (
            "asin(1/3)",
            Func::Asin,
            1,
            3,
            "0.3398369094541219370963925133917640663882",
        ),
        (
            "acos(−2/3)",
            Func::Acos,
            -2,
            3,
            "2.3005239830218629826861183514530721374950",
        ),
        (
            "asin(99/100)",
            Func::Asin,
            99,
            100,
            "1.4292568534704694004855323346647244271050",
        ),
    ];
    for (name, f, n, d, reference) in cases {
        let mut s = store();
        let arg = q(&mut s, n, d);
        let id = s.apply(f, arg).unwrap();
        let Enclosed::Bounds(b) = enclose(&mut s, id, 140).unwrap() else {
            panic!("{name}: no bounds");
        };
        let negative = reference.starts_with('-');
        let (whole, frac) = reference.trim_start_matches('-').split_once('.').unwrap();
        let mut v: BigInt = format!("{whole}{frac}").parse().unwrap();
        if negative {
            v = -v;
        }
        let scale = BigInt::from(10).pow(frac.len() as u64);
        // ulp = 10⁻³⁹ = 10·(1/scale) at 40 digits.
        let ulp = BigInt::from(10).pow(frac.len() as u64 - 39);
        assert!(
            &b.lo.num * &scale <= (&v + &ulp) * &b.lo.den && (&v - &ulp) * &b.hi.den <= &b.hi.num * &scale,
            "{name}"
        );
        let width = &(&b.hi.num * &b.lo.den) - &(&b.lo.num * &b.hi.den);
        assert!(
            &width * &BigInt::from(10).pow(40) <= &b.lo.den * &b.hi.den,
            "{name}: too wide"
        );
    }
}

/// sin(π/7) is enclosed (no trig argument is refused).
#[test]
fn encloses_sin_of_pi_over_seven() {
    let mut s = store();
    let a = qp(&mut s, 1, 7);
    let id = s.sin(a).unwrap();
    let Enclosed::Bounds(b) = enclose(&mut s, id, 128).unwrap() else {
        panic!("no bounds");
    };
    let scaled = (&b.lo.num * &BigInt::from(10).pow(12)).div_rem_trunc(&b.lo.den).0;
    assert_eq!(scaled, BigInt::from(433_883_739_117i64));
}

fn exact_text(s: &mut ExpressionStore, id: ExprId) -> String {
    match evaluate_exact(s, id, EvaluationDomain::Real).unwrap() {
        Evaluation::Exact(ExactValue::Rational(r)) => format!("{}/{}", r.num, r.den),
        Evaluation::Exact(ExactValue::Algebraic(root)) => format!("deg {}", root.poly().len() - 1),
        Evaluation::Undefined(_) => "undefined".into(),
        Evaluation::NotExact(..) => "not-exact".into(),
    }
}

/// sin/cos/tan at π-multiples and arcs of algebraic numbers are evaluated exactly.
#[test]
fn evaluates_trig_at_pi_multiples_and_arcs_exactly() {
    let mut s = store();
    let a = qp(&mut s, 1, 7);
    let id = s.sin(a).unwrap();
    assert_eq!(exact_text(&mut s, id), "deg 6");
    let third = q(&mut s, 1, 3);
    let asin = s.apply(Func::Asin, third).unwrap();
    let id = s.sin(asin).unwrap();
    assert_eq!(exact_text(&mut s, id), "1/3");
    let (two, half) = (q(&mut s, 2, 1), q(&mut s, 1, 2));
    let atan = s.apply(Func::Atan, half).unwrap();
    let twice = s.mul(&[two, atan]).unwrap();
    let id = s.cos(twice).unwrap();
    assert_eq!(exact_text(&mut s, id), "3/5");
    let pi = s.pi().unwrap();
    let d = s.sub(pi, asin).unwrap();
    let id = s.sin(d).unwrap();
    assert_eq!(exact_text(&mut s, id), "1/3");
    let a = qp(&mut s, 1, 2);
    let id = s.tan(a).unwrap();
    assert_eq!(exact_text(&mut s, id), "undefined");
    let one = q(&mut s, 1, 1);
    let id = s.sin(one).unwrap();
    assert_eq!(exact_text(&mut s, id), "not-exact");
    // cos(asin(1/3) + acos(1/4)) = (2√2 − √15)/12, degree 4.
    let quarter = q(&mut s, 1, 4);
    let acos = s.apply(Func::Acos, quarter).unwrap();
    let sum = s.add(&[asin, acos]).unwrap();
    let id = s.cos(sum).unwrap();
    assert_eq!(exact_text(&mut s, id), "deg 4");
}

/// Special angles, whole periods and special inverse values fold.
#[test]
fn folds_special_angles_periods_and_inverse_values() {
    let mut s = store();
    let x = s.symbol("x").unwrap();
    let a = qp(&mut s, 5, 6);
    let id = s.sin(a).unwrap();
    assert_eq!(mj(&mut s, id), r#"["Rational",1,2]"#);
    let a = qp(&mut s, 2, 3);
    let id = s.cos(a).unwrap();
    assert_eq!(mj(&mut s, id), r#"["Rational",-1,2]"#);
    let a = qp(&mut s, -1, 3);
    let id = s.tan(a).unwrap();
    assert_eq!(mj(&mut s, id), r#"["Multiply",-1,["Power",3,["Rational",1,2]]]"#);
    let a = qp(&mut s, 7, 2);
    let shifted = s.add(&[x, a]).unwrap();
    let id = s.sin(shifted).unwrap();
    assert_eq!(
        mj(&mut s, id),
        r#"["Sin",["Add",["Multiply",["Rational",-1,2],"Pi"],"x"]]"#
    );
    let a = qp(&mut s, 3, 1);
    let shifted = s.add(&[x, a]).unwrap();
    let (t1, t2) = (s.tan(shifted).unwrap(), s.tan(x).unwrap());
    assert_eq!(t1, t2);
    let a = qp(&mut s, 2, 1);
    let shifted = s.add(&[x, a]).unwrap();
    let (c1, c2) = (s.cos(shifted).unwrap(), s.cos(x).unwrap());
    assert_eq!(c1, c2);
    let minus_half = q(&mut s, -1, 2);
    let id = s.apply(Func::Asin, minus_half).unwrap();
    assert_eq!(mj(&mut s, id), r#"["Multiply",["Rational",-1,6],"Pi"]"#);
    let id = s.apply(Func::Acos, minus_half).unwrap();
    assert_eq!(mj(&mut s, id), r#"["Multiply",["Rational",2,3],"Pi"]"#);
    let a = qp(&mut s, 1, 2);
    let id = s.tan(a).unwrap();
    assert_eq!(mj(&mut s, id), r#"["Tan",["Multiply",["Rational",1,2],"Pi"]]"#);
}

/// Rational multiples of π are recognized through cyclotomic polynomials.
#[test]
fn recognizes_rational_multiples_of_pi() {
    let mut s = store();
    let m = |s: &mut ExpressionStore, id: ExprId| match pi_multiple(s, id).unwrap() {
        Some(r) => format!("{}/{}", r.num, r.den),
        None => "none".into(),
    };
    let (half, three, two) = (q(&mut s, 1, 2), q(&mut s, 3, 1), q(&mut s, 2, 1));
    let root3 = s.sqrt(three).unwrap();
    let a = s.mul(&[half, root3]).unwrap();
    let id = s.apply(Func::Asin, a).unwrap();
    assert_eq!(m(&mut s, id), "1/3");
    let sum = s.add(&[two, root3]).unwrap();
    let atan = s.apply(Func::Atan, sum).unwrap();
    let id = s.mul(&[two, atan]).unwrap();
    assert_eq!(m(&mut s, id), "5/6");
    let difference = s.sub(two, root3).unwrap();
    let id = s.apply(Func::Atan, difference).unwrap();
    assert_eq!(m(&mut s, id), "1/12");
    let (minus_half, pi) = (q(&mut s, -1, 2), s.pi().unwrap());
    let root2 = s.sqrt(two).unwrap();
    let a = s.mul(&[minus_half, root2]).unwrap();
    let acos = s.apply(Func::Acos, a).unwrap();
    let id = s.sub(pi, acos).unwrap();
    assert_eq!(m(&mut s, id), "1/4");
    let third = q(&mut s, 1, 3);
    let id = s.apply(Func::Asin, third).unwrap();
    assert_eq!(m(&mut s, id), "none");
    assert_eq!(
        cyclotomic(&mut s.ctx, &BigInt::from(12)).unwrap(),
        [1, 0, -1, 0, 1].map(BigInt::from).to_vec()
    );
    assert_eq!(euler_phi(&mut s.ctx, &BigInt::from(12)).unwrap(), BigInt::from(4));
}

/// Zeros of angle-linear forms are decided exactly.
#[test]
fn decides_zeros_of_angle_linear_forms() {
    let mut s = store();
    let at = |s: &mut ExpressionStore, n: i64, d: i64| {
        let a = q(s, n, d);
        s.apply(Func::Atan, a).unwrap()
    };
    let (a, b, c) = (at(&mut s, 1, 2), at(&mut s, 1, 3), qp(&mut s, 1, 4));
    let sum = s.add(&[a, b]).unwrap();
    let id = s.sub(sum, c).unwrap();
    assert_eq!(angle_linear_is_zero(&mut s, id).unwrap(), Some(true));
    let (a, b, c) = (at(&mut s, 2, 1), at(&mut s, 3, 1), qp(&mut s, 3, 4));
    let sum = s.add(&[a, b]).unwrap();
    let id = s.sub(sum, c).unwrap();
    assert_eq!(angle_linear_is_zero(&mut s, id).unwrap(), Some(true));
    let quarter = qp(&mut s, 1, 4);
    let id = s.add(&[a, b, quarter]).unwrap();
    assert_eq!(angle_linear_is_zero(&mut s, id).unwrap(), Some(false));
    let third = q(&mut s, 1, 3);
    let (asin, acos) = (s.apply(Func::Asin, third).unwrap(), s.apply(Func::Acos, third).unwrap());
    let sum = s.add(&[asin, acos]).unwrap();
    let half = qp(&mut s, 1, 2);
    let id = s.sub(sum, half).unwrap();
    assert_eq!(angle_linear_is_zero(&mut s, id).unwrap(), Some(true));
    let id = s.sub(asin, third).unwrap();
    assert_eq!(angle_linear_is_zero(&mut s, id).unwrap(), Some(false));
}

fn ev(id: ExprId) -> Endpoint {
    Endpoint::Value(PointValue::Expression(id))
}

fn full() -> Interval {
    Interval {
        lo: Endpoint::Infinity(-1),
        hi: Endpoint::Infinity(1),
        lo_closed: false,
        hi_closed: false,
    }
}

fn pt(id: ExprId) -> Interval {
    Interval {
        lo: ev(id),
        hi: ev(id),
        lo_closed: true,
        hi_closed: true,
    }
}

fn iv(a: ExprId, b: ExprId, lc: bool, hc: bool) -> Interval {
    Interval {
        lo: ev(a),
        hi: ev(b),
        lo_closed: lc,
        hi_closed: hc,
    }
}

fn ps(period: ExprId, components: Vec<Interval>, range: Interval) -> SolutionSet {
    SolutionSet::PeriodicSet(Box::new(crate::core::representation::solution_set::PeriodicSet {
        variables: vec!["x".into()],
        period: PointValue::Expression(period),
        components,
        range,
    }))
}

fn show(s: &mut ExpressionStore, set: &SolutionSet) -> String {
    let n = normalize_set(s, set, EvaluationDomain::Real).unwrap();
    describe_set(s, &n)
}

/// Periods are reduced, principal residues picked, components merged across the window edge and orbits split.
#[test]
fn canonical_periodic_sets_reduce_merge_and_split() {
    let mut s = store();
    let pi = s.pi().unwrap();
    let tau = qp(&mut s, 2, 1);
    let points = [(-1, 2), (1, 6), (1, 2), (5, 6)]
        .map(|(n, d)| pt(qp(&mut s, n, d)))
        .to_vec();
    assert_eq!(
        show(&mut s, &ps(tau, points, full())),
        r#"{["Multiply",["Rational",1,2],"Pi"]} + ["Multiply",2,"Pi"]ℤ ∪ {["Multiply",["Rational",1,6],"Pi"]} + ["Multiply",["Rational",2,3],"Pi"]ℤ"#
    );
    let nought = s.integer(0).unwrap();
    assert_eq!(
        show(&mut s, &ps(tau, vec![pt(nought), pt(pi)], full())),
        r#"{0} + "Pi"ℤ"#
    );
    let a = qp(&mut s, 7, 6);
    assert_eq!(
        show(&mut s, &ps(tau, vec![pt(a)], full())),
        r#"{["Multiply",["Rational",-5,6],"Pi"]} + ["Multiply",2,"Pi"]ℤ"#
    );
    let (m1, mh, h) = (qp(&mut s, -1, 1), qp(&mut s, -1, 2), qp(&mut s, 1, 2));
    assert_eq!(
        show(
            &mut s,
            &ps(tau, vec![iv(m1, mh, true, true), iv(h, pi, true, true)], full())
        ),
        r#"[["Multiply",["Rational",1,2],"Pi"], ["Multiply",["Rational",3,2],"Pi"]] + ["Multiply",2,"Pi"]ℤ"#
    );
    assert_eq!(
        show(&mut s, &ps(pi, vec![iv(mh, h, false, false)], full())),
        r#"(["Multiply",["Rational",-1,2],"Pi"], ["Multiply",["Rational",1,2],"Pi"]) + "Pi"ℤ"#
    );
    assert_eq!(
        show(&mut s, &ps(pi, vec![iv(nought, pi, true, false)], full())),
        "(-inf, +inf)"
    );
}

/// Contained points are absorbed, commensurable families merged, and half-lines validated.
#[test]
fn canonical_periodic_sets_absorb_merge_and_validate_half_lines() {
    let mut s = store();
    let pi = s.pi().unwrap();
    let nought = s.integer(0).unwrap();
    let (zero, one) = (
        PointValue::Rational(Rational::integer(BigInt::from(0))),
        PointValue::Rational(Rational::integer(BigInt::from(1))),
    );
    let three_pi = qp(&mut s, 3, 1);
    let union = SolutionSet::Union(vec![
        SolutionSet::Finite {
            variables: vec!["x".into()],
            points: vec![vec![zero], vec![PointValue::Expression(three_pi)], vec![one.clone()]],
        },
        ps(pi, vec![pt(nought)], full()),
    ]);
    assert_eq!(show(&mut s, &union), r#"{1} ∪ {0} + "Pi"ℤ"#);
    let (h, tau) = (qp(&mut s, 1, 2), qp(&mut s, 2, 1));
    let (a, b) = (qp(&mut s, 1, 6), qp(&mut s, 5, 6));
    let union = SolutionSet::Union(vec![ps(pi, vec![pt(h)], full()), ps(tau, vec![pt(a), pt(b)], full())]);
    assert_eq!(
        show(&mut s, &union),
        r#"{["Multiply",["Rational",1,2],"Pi"]} + ["Multiply",2,"Pi"]ℤ ∪ {["Multiply",["Rational",1,6],"Pi"]} + ["Multiply",["Rational",2,3],"Pi"]ℤ"#
    );
    let half_line = |lo: Endpoint| Interval {
        lo,
        hi: Endpoint::Infinity(1),
        lo_closed: true,
        hi_closed: false,
    };
    let half = ps(pi, vec![pt(nought)], half_line(ev(pi)));
    assert_eq!(show(&mut s, &half), r#"{0} + "Pi"ℤ on ["Pi", +inf)"#);
    let wrong = ps(pi, vec![pt(nought)], half_line(Endpoint::Value(one)));
    let e = normalize_set(&mut s, &wrong, EvaluationDomain::Real).unwrap_err();
    assert!(e.reason.contains("half-line"), "{}", e.reason);
}
