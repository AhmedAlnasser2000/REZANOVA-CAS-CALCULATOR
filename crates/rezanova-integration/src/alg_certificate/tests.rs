// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L39 tests: proofs of G13's decisions checked with every producer refused, and forged answers refused.

use super::*;

use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_decision::decide;
use crate::alg_geometry::curve_geometry;
use crate::alg_hermite::poly_native;
use crate::alg_infinity::reducer;
use crate::alg_order::tests::ctx;
use crate::field::IntegralDomain;
use rezanova_bigint::BigInt;

fn px(c: &mut Ctx, s: &CurveSetting<'_>, cs: &[i64]) -> Alg<Element> {
    let mut out = Vec::new();
    for &v in cs {
        out.push(s.c.of_integer(c, &BigInt::from(v)).unwrap());
    }
    let p = s.chart.ring.make(c, out).unwrap();
    poly_native(c, s, &p).unwrap()
}

/// P(x)/(Q(x)·y).
fn over_y(c: &mut Ctx, s: &CurveSetting<'_>, p: &[i64], q: &[i64]) -> Alg<Element> {
    let (p, q) = (px(c, s, p), px(c, s, q));
    let y = s.owner.generator(c).unwrap();
    let d = s.owner.mul(c, &q, &y).unwrap();
    s.owner.exact_divide(c, &p, &d).unwrap()
}

pub(crate) type Input = dyn Fn(&mut Ctx, &CurveSetting<'_>) -> Alg<Element>;

/// The proof's kind (11 or 12), checked in replay mode; a forged copy (another integrand) is refused.
pub(crate) fn proved(relation: &[&[i64]], input: &Input) -> u8 {
    let c = &mut ctx();
    let t = tower(c, relation);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let geometry = curve_geometry(c, &s, &curve).unwrap();
    let r = reducer(c, &s, &curve, &geometry).unwrap();
    let h = input(c, &s);
    let decision = decide(c, &s, &curve, &geometry, &r, &h).unwrap();
    let proof = prove(c, &s, &curve, &geometry, &r, &h, &decision.decision).unwrap();
    let mut other = problem(&proof);
    let one = s.owner.one();
    other.input = s.owner.add(c, &h, &one).unwrap();
    let replay = &mut ctx();
    replay.forbid_producers();
    check_proof(replay, &problem(&proof), &proof).unwrap();
    assert!(check_proof(replay, &other, &proof).is_err());
    // The bytes: replayed with every producer refused, re-encoded to themselves; another problem refused.
    let bytes = crate::proof::algebraic::export_algebraic(c, &problem(&proof), &proof).unwrap();
    let bounds = crate::proof::DEFAULT_BOUNDS;
    let back = crate::proof::algebraic::replay_algebraic(&mut ctx(), &problem(&proof), &bytes, bounds).unwrap();
    assert_eq!(crate::proof::algebraic::encode_algebraic(c, &back).unwrap(), bytes);
    assert!(crate::proof::algebraic::replay_algebraic(&mut ctx(), &other, &bytes, bounds).is_err());
    match proof.answer {
        ProofAnswer::Elementary(_) => 11,
        ProofAnswer::NotElementary(..) => 12,
    }
}

const ELLIPTIC: &[&[i64]] = &[&[-1, 0, 0, -1], &[], &[1]];

#[test]
fn every_g15a_reason_replays_without_producers() {
    let two_orders = |c: &mut Ctx, s: &CurveSetting<'_>| {
        let q = px(c, s, &[4, 2, 1]);
        let three = px(c, s, &[-3]);
        let first = s.owner.exact_divide(c, &three, &q).unwrap();
        let second = over_y(c, s, &[8, -2, 8, 3], &[0, 8, 4, 2]);
        s.owner.add(c, &first, &second).unwrap()
    };
    assert_eq!(proved(ELLIPTIC, &two_orders), 11);
    assert_eq!(proved(ELLIPTIC, &|c, s| over_y(c, s, &[1], &[1])), 12);
    assert_eq!(proved(ELLIPTIC, &|c, s| over_y(c, s, &[0, 1], &[1])), 12);
    // Genus zero: 1/y on y² = x² + 1.
    assert_eq!(proved(&[&[-1, 0, -1], &[], &[1]], &|c, s| over_y(c, s, &[1], &[1])), 11);
}

#[test]
#[ignore = "measurement: G13's named integrals, each proof's replay time and size (cargo test --release)"]
fn timing_replay() {
    extern crate std;
    use crate::alg_decision::tests as g13;
    let cases: [(&str, &[&[i64]], &g13::Input); 14] = [
        ("review 5(a): orders 3 and 2", g13::ELLIPTIC, &g13::two_orders),
        ("review 5(b): companion, order 5", g13::GENUS_TWO, &g13::one_over_xy),
        (
            "review 5(b): holomorphic remainder",
            g13::GENUS_TWO,
            &g13::one_plus_x_over_xy,
        ),
        ("review 5(c): Klein, order 7", g13::KLEIN, &g13::klein),
        ("review 5(c): Fermat, order 4", g13::FERMAT, &g13::fermat),
        ("review 5(d): degree-six residues", g13::ELLIPTIC, &g13::degree_six),
        ("divisors: order 2", g13::LEGENDRE, &g13::order_two),
        ("divisors: order 3", g13::ELLIPTIC, &g13::order_three),
        ("divisors: non-torsion third kind", g13::MORDELL, &g13::third_kind),
        ("divisors: Schultz's dependent residues", g13::ELLIPTIC, &g13::dependent),
        ("order29: Schultz's integral", g13::SCHULTZ, &g13::order_twenty_nine),
        ("order29: R + 1", g13::SCHULTZ, &g13::r_plus_one),
        ("infinity obstruction", g13::ELLIPTIC, &g13::x_over_y),
        ("genus zero", g13::CONIC, &g13::one_over_y),
    ];
    for (name, relation, f) in cases {
        let c = &mut ctx();
        let t = tower(c, relation);
        let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
        let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
        let curve = certify_curve(c, &s).unwrap();
        let geometry = curve_geometry(c, &s, &curve).unwrap();
        let r = reducer(c, &s, &curve, &geometry).unwrap();
        let h = f(c, &s);
        let decision = decide(c, &s, &curve, &geometry, &r, &h).unwrap();
        let started = std::time::Instant::now();
        let Ok(proof) = prove(c, &s, &curve, &geometry, &r, &h, &decision.decision) else {
            std::println!("        -               -  {name}: {:?} (G15c)", decision.kind());
            continue;
        };
        let made = started.elapsed().as_secs_f64() * 1000.0;
        let question = problem(&proof);
        let bytes = crate::proof::algebraic::export_algebraic(c, &question, &proof).unwrap();
        let started = std::time::Instant::now();
        crate::proof::algebraic::replay_algebraic(&mut ctx(), &question, &bytes, crate::proof::DEFAULT_BOUNDS).unwrap();
        let ms = started.elapsed().as_secs_f64() * 1000.0;
        std::println!(
            "{ms:9.1} ms replay {made:9.1} ms proof {:7} bytes  {name}: {:?}",
            bytes.len(),
            decision.kind()
        );
    }
}
