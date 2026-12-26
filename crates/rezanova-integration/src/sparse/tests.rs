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

fn q(n: i64, d: i64) -> Rational {
    let c = &mut ctx();
    Rational::new(c, &BigInt::from(n), &BigInt::from(d)).unwrap()
}

/// A polynomial from `(coefficient, exponents)` pairs.
fn mv(c: &mut Ctx, r: &MvRing<RationalField>, terms: &[(Rational, &[u64])]) -> Mv<Rational> {
    let terms = terms.iter().map(|(k, p)| Term {
        powers: (*p).into(),
        coefficient: k.clone(),
    });
    r.make(c, terms.collect()).unwrap()
}

fn z(n: i64) -> Rational {
    q(n, 1)
}

#[test]
fn division_by_leading_terms() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 2));
    // a = (2xy + 3)(x − y) + y^2 + 5: dividing by b = x − y leaves terms that x does not divide.
    let b = mv(c, &r, &[(z(1), &[1, 0]), (z(-1), &[0, 1])]);
    let f = mv(c, &r, &[(z(2), &[1, 1]), (z(3), &[0, 0])]);
    let extra = mv(c, &r, &[(z(1), &[0, 2]), (z(5), &[0, 0])]);
    let fb = r.mul(c, &f, &b).unwrap();
    let a = r.add(c, &fb, &extra).unwrap();
    let d = sparse_divide(c, &r, &a, &b).unwrap();
    assert!(d.remainder.terms().iter().all(|t| t.powers[0] == 0));
    let qb = r.mul(c, &d.quotient, &b).unwrap();
    assert_eq!(r.add(c, &qb, &d.remainder).unwrap(), a);
    let exact = sparse_divide(c, &r, &fb, &b).unwrap();
    assert_eq!((exact.quotient, exact.remainder), (f, r.zero()));
    assert_eq!(
        sparse_divide(c, &r, &a, &r.zero()).unwrap_err().code,
        Code::DivisionByZero
    );
    assert_eq!(partial_degrees(c, 2, &a).unwrap(), [2, 2]);
    assert_eq!(partial_degrees(c, 2, &r.zero()).unwrap(), [0, 0]);
}

#[test]
fn shifts_and_specializations() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 3));
    // x·y^2 − z/2 shifted by (y, z) → (y + 2, z − 1): x·y^2 + 4xy + 4x − z/2 + 1/2.
    let p = mv(c, &r, &[(z(1), &[1, 2, 0]), (q(-1, 2), &[0, 0, 1])]);
    let point = [BigInt::from(2), BigInt::from(-1)];
    let shifted = shift(c, &r, &p, &point).unwrap();
    let expected = mv(
        c,
        &r,
        &[
            (z(1), &[1, 2, 0]),
            (z(4), &[1, 1, 0]),
            (z(4), &[1, 0, 0]),
            (q(-1, 2), &[0, 0, 1]),
            (q(1, 2), &[0, 0, 0]),
        ],
    );
    assert_eq!(shifted, expected);
    let back = [BigInt::from(-2), BigInt::from(1)];
    assert_eq!(shift(c, &r, &shifted, &back).unwrap(), p);
    assert_eq!(
        shift(c, &r, &p, &point[..1]).unwrap_err().code,
        Code::VerificationFailed
    );
    // At the origin of (y, z): 4x + 1/2 has a noninteger constant.
    assert_eq!(specialize(c, &r, &shifted).unwrap_err().code, Code::VerificationFailed);
    let integral = r.scale(c, &shifted, &z(2)).unwrap();
    assert_eq!(
        specialize(c, &r, &integral).unwrap(),
        [BigInt::from(1), BigInt::from(8)]
    );
    // Zero coefficients are kept up to the outer degree.
    let gap = mv(c, &r, &[(z(3), &[2, 1, 0]), (z(-2), &[0, 0, 0])]);
    let cs = specialize(c, &r, &gap).unwrap();
    assert_eq!(cs, [BigInt::from(-2), BigInt::ZERO, BigInt::ZERO]);
    assert!(specialize(c, &r, &r.zero()).unwrap().is_empty());
}

#[test]
fn primitive_integer_parts() {
    let c = &mut ctx();
    let ints = |v: &[i64]| v.iter().map(|&n| BigInt::from(n)).collect::<Vec<_>>();
    assert_eq!(primitive_integer(c, &ints(&[0, -6, 4, 0])).unwrap(), ints(&[0, -3, 2]));
    assert_eq!(primitive_integer(c, &ints(&[3, -6])).unwrap(), ints(&[-1, 2]));
    assert_eq!(primitive_integer(c, &ints(&[0, 0])).unwrap(), ints(&[]));
    assert_eq!(primitive_integer(c, &ints(&[])).unwrap(), ints(&[]));
}

/// TypeScript's order: shells of the maximum norm, lexicographic inside each, the boundary only.
#[test]
fn specialization_points_in_typescript_order() {
    let c = &mut ctx();
    let take = |c: &mut Ctx, arity: usize, count: usize| {
        let mut points = SpecializationPoints::new(arity);
        (0..count)
            .map(|_| {
                let p = points.next(c).unwrap().unwrap();
                p.iter().map(|v| v.to_i64().unwrap()).collect::<Vec<i64>>()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(take(c, 1, 5), [[0], [-1], [1], [-2], [2]]);
    let two = take(c, 2, 10);
    assert_eq!(
        two,
        [
            [0, 0],
            [-1, -1],
            [-1, 0],
            [-1, 1],
            [0, -1],
            [0, 1],
            [1, -1],
            [1, 0],
            [1, 1],
            [-2, -2]
        ]
    );
    // Shell s of arity 3 has (2s + 1)^3 − (2s − 1)^3 points, all distinct.
    let three = take(c, 3, 1 + 26 + 98);
    let mut sorted = three.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), three.len());
    assert!(three[27..].iter().all(|p| p.iter().map(|v| v.abs()).max() == Some(2)));
    let mut none = SpecializationPoints::new(0);
    assert_eq!(none.next(c).unwrap(), Some(Vec::new()));
    assert_eq!(none.next(c).unwrap(), None);
}

#[test]
fn square_free_decomposition_in_the_outer_variable() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 2));
    let a = mv(c, &r, &[(z(1), &[1, 0]), (z(1), &[0, 1])]);
    let b = mv(c, &r, &[(z(1), &[1, 0]), (z(-1), &[0, 1]), (z(1), &[0, 0])]);
    let e = mv(c, &r, &[(z(1), &[1, 1]), (z(1), &[0, 0])]);
    let b2 = r.mul(c, &b, &b).unwrap();
    let e3 = ring_power(c, &r, &e, 3).unwrap();
    let mut input = r.mul(c, &a, &b2).unwrap();
    input = r.mul(c, &input, &e3).unwrap();
    input = r.scale(c, &input, &q(-3, 2)).unwrap();
    let d = sparse_square_free(c, &r, &input).unwrap();
    assert_eq!(d.scalar, q(-3, 2));
    assert_eq!(d.components, [(a, 1), (b, 2), (e.clone(), 3)]);
    // Content in the inner variables is not decomposed: y·(x + y) fails to reconstruct, as in TypeScript.
    let y = mv(c, &r, &[(z(1), &[0, 1])]);
    let content = r.mul(c, &y, &d.components[0].0).unwrap();
    assert_eq!(
        sparse_square_free(c, &r, &content).unwrap_err().code,
        Code::VerificationFailed
    );
    assert_eq!(
        sparse_square_free(c, &r, &r.zero()).unwrap_err().code,
        Code::InvalidInput
    );
    let e2 = r.mul(c, &e, &e).unwrap();
    let three_y = mv(c, &r, &[(z(3), &[0, 1])]);
    let expected = r.mul(c, &e2, &three_y).unwrap();
    assert_eq!(sparse_derivative(c, &r, &e3).unwrap(), expected);
}

#[test]
fn integral_normalization_and_primitive_parts() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 2));
    let p = mv(c, &r, &[(q(1, 2), &[1, 1]), (q(-3, 4), &[0, 0])]);
    let (scale, working) = integral(c, &r, &p).unwrap();
    assert_eq!(scale, z(4));
    assert_eq!(working, mv(c, &r, &[(z(2), &[1, 1]), (z(-3), &[0, 0])]));
    let n = mv(c, &r, &[(q(-1, 2), &[1, 0]), (q(1, 3), &[0, 0])]);
    let (scale, working) = integral(c, &r, &n).unwrap();
    assert_eq!(scale, z(-6));
    assert_eq!(working, mv(c, &r, &[(z(3), &[1, 0]), (z(-2), &[0, 0])]));
    assert_eq!(integral(c, &r, &r.zero()).unwrap_err().code, Code::VerificationFailed);
    // (y^2 + 1)(x − y/2): content y^2 + 1, primitive x − y/2, working 2x − y.
    let k = mv(c, &r, &[(z(1), &[0, 2]), (z(1), &[0, 0])]);
    let f = mv(c, &r, &[(z(1), &[1, 0]), (q(-1, 2), &[0, 1])]);
    let kf = r.mul(c, &k, &f).unwrap();
    let s = sparse_primitive(c, &r, &kf).unwrap();
    let lower = r.lower().unwrap();
    assert_eq!(s.content, mv(c, &lower, &[(z(1), &[2]), (z(1), &[0])]));
    assert_eq!((s.primitive, s.scale.clone()), (f, z(2)));
    assert_eq!(s.working, mv(c, &r, &[(z(2), &[1, 0]), (z(-1), &[0, 1])]));
}

/// 9A G2a: one image proves square-freeness in x; the certificate is checked with every producer refused, and a
/// composite or oversized prime, a point of the wrong length, a point that drops the degree or makes the image
/// repeated, a prime dividing a denominator, and any certificate for a polynomial with a repeated factor are refused.
#[test]
fn one_image_proves_square_freeness() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 3));
    let replay = &mut ctx();
    replay.forbid_producers();
    // (x² − yz)(x + y + 1), square-free; its leading coefficient in x is 1.
    let a = mv(c, &r, &[(z(1), &[2, 0, 0]), (z(-1), &[0, 1, 1])]);
    let b = mv(c, &r, &[(z(1), &[1, 0, 0]), (z(1), &[0, 1, 0]), (z(1), &[0, 0, 0])]);
    let p = r.mul(c, &a, &b).unwrap();
    let w = square_free_image(c, &r, &p).unwrap().unwrap();
    assert_eq!((w.point.len(), w.prime), (2, 2_147_483_647));
    verify_square_free_image(replay, &r, &p, &w).unwrap();
    let refused = |c: &mut Ctx, p: &Mv<Rational>, point: &[i64], prime: u64| {
        let w = SquareFreeImage {
            point: point.iter().map(|&v| BigInt::from(v)).collect(),
            prime,
        };
        match verify_square_free_image(c, &r, p, &w) {
            Ok(()) => false,
            Err(e) => e.code == Code::VerificationFailed || panic!("{e:?}"),
        }
    };
    assert!(!refused(replay, &p, &[2, 3], 101));
    assert!(refused(replay, &p, &[2, 3], 91));
    assert!(refused(replay, &p, &[2, 3], (1 << 32) + 15));
    assert!(refused(replay, &p, &[2], 101));
    // At y = z = 0 the image x²·(x + 1) is not square-free; at y = −1 the factors x² + z and x share x = 0 when z = 0.
    assert!(refused(replay, &p, &[0, 0], 101));
    assert!(refused(replay, &p, &[-1, 0], 101));
    // y·x² + x + 1 drops its degree at y = 0 (and at y ≡ 0 mod p).
    let d = mv(c, &r, &[(z(1), &[2, 1, 0]), (z(1), &[1, 0, 0]), (z(1), &[0, 0, 0])]);
    assert!(!refused(replay, &d, &[1, 0], 101));
    assert!(refused(replay, &d, &[0, 5], 101));
    assert!(refused(replay, &d, &[101, 5], 101));
    // x²/101 + y: 101 divides a denominator.
    let e = mv(c, &r, &[(q(1, 101), &[2, 0, 0]), (z(1), &[0, 1, 0])]);
    assert!(refused(replay, &e, &[1, 0], 101));
    assert!(!refused(replay, &e, &[1, 0], 103));
    // (x − y)²(x + z): no image is square-free, and no certificate passes.
    let s = mv(c, &r, &[(z(1), &[1, 0, 0]), (z(-1), &[0, 1, 0])]);
    let t = mv(c, &r, &[(z(1), &[1, 0, 0]), (z(1), &[0, 0, 1])]);
    let s2 = r.mul(c, &s, &s).unwrap();
    let repeated = r.mul(c, &s2, &t).unwrap();
    assert_eq!(square_free_image(c, &r, &repeated).unwrap(), None);
    for (point, prime) in [([3, 7], 101), ([1, 2], 2_147_483_647), ([5, -4], 13)] {
        assert!(refused(replay, &repeated, &point, prime));
    }
    // The search is a producer.
    assert!(square_free_image(replay, &r, &p).is_err());
}

/// 9A G2a: the decomposition settled by an image, or by the caller's proof, is Musser and Yun's; an input with a
/// repeated factor falls back to their GCDs.
#[test]
fn square_free_steps_give_musser_and_yuns_decomposition() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 2));
    let a = mv(c, &r, &[(z(2), &[2, 0]), (z(-1), &[0, 1]), (z(3), &[0, 0])]);
    let b = mv(c, &r, &[(z(1), &[1, 1]), (z(1), &[0, 0])]);
    let ab = r.mul(c, &a, &b).unwrap();
    let exact = sparse_square_free(c, &r, &ab).unwrap();
    assert_eq!(exact.components.len(), 1);
    for step in [SquareFreeStep::Exact, SquareFreeStep::Image, SquareFreeStep::Proved] {
        assert_eq!(square_free_with(c, &r, &ab, step).unwrap(), exact);
    }
    let abb = r.mul(c, &ab, &b).unwrap();
    let exact = sparse_square_free(c, &r, &abb).unwrap();
    assert_eq!(exact.components.len(), 2);
    assert_eq!(square_free_with(c, &r, &abb, SquareFreeStep::Image).unwrap(), exact);
}
