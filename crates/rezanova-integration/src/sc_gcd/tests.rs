// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::algebraic::AlgebraicTower;
use crate::execution::Limits;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

#[test]
fn transposed_vandermonde_systems_solve_in_quadratic_time() {
    let zp = Zp::new(1_000_003).unwrap();
    let mut seeds = Seeds::new(7);
    for n in 1..8 {
        let nodes: Vec<u64> = (0..n).map(|_| seeds.nonzero(zp)).collect();
        assert!(distinct(&nodes));
        let cs: Vec<u64> = (0..n).map(|_| seeds.next() % zp.prime()).collect();
        let rhs: Vec<u64> = (0..n as u64)
            .map(|m| {
                cs.iter()
                    .zip(&nodes)
                    .fold(0, |acc, (&c, &k)| zp.add(acc, zp.mul(c, zp.pow(k, m))))
            })
            .collect();
        assert_eq!(transposed_vandermonde(zp, &nodes, &rhs), Some(cs));
    }
}

#[test]
fn rational_reconstruction_with_threshold_two_needs_one_point_more() {
    // (3t² + 1)/(t + 5) modulo 101: four unknowns' worth of degrees, so five points.
    let zp = Zp::new(101).unwrap();
    let f = |t: u64| zp.mul(zp.add(zp.mul(3, zp.mul(t, t)), 1), zp.inv(zp.add(t, 5)).unwrap());
    let xs: Vec<u64> = (1..=6).collect();
    let ys: Vec<u64> = xs.iter().map(|&t| f(t)).collect();
    let expected = (vec![1, 0, 3], vec![5, 1]);
    assert_ne!(rational_function(zp, &xs[..4], &ys[..4]), Some(expected.clone()));
    assert_eq!(rational_function(zp, &xs[..5], &ys[..5]), Some(expected.clone()));
    assert_eq!(rational_function(zp, &xs, &ys), Some(expected));
    // Zero, and a constant.
    assert_eq!(rational_function(zp, &xs[..2], &[0, 0]), Some((Vec::new(), vec![1])));
    assert_eq!(rational_function(zp, &xs[..3], &[7, 7, 7]), Some((vec![7], vec![1])));
}

/// Javadi's Example 3.23/3.29 (thesis, pp. 84–89) at p = 101: g = (y² + 1)x² − (y³ + y)x + (y³ − 2y + 7). LINZIP's
/// count (three images) leaves the system underdetermined for every choice of points; single scaling by L = y² + 1,
/// solved jointly with the partner y³ − 2y + 7, needs n_L + n_P − 1 = 4 images, and the extra fifth checks the form.
#[test]
fn single_scaling_solves_javadis_example_where_the_2005_count_fails() {
    let zp = Zp::new(101).unwrap();
    let form: Form = vec![
        vec![vec![3], vec![1], vec![0]],
        vec![vec![3], vec![1]],
        vec![vec![2], vec![0]],
    ];
    let alpha = 3u64;
    let nodes: Vec<Vec<u64>> = form
        .iter()
        .map(|ms| ms.iter().map(|m| monomial_value(zp, m, &[alpha])).collect())
        .collect();
    let at = |y: u64| -> Vec<u64> {
        let l = zp.add(zp.mul(y, y), 1);
        let inv = zp.inv(l).unwrap();
        let y3 = zp.pow(y, 3);
        let c0 = zp.add(zp.sub(y3, zp.mul(2, y)), 7);
        let c1 = zp.neg(zp.add(y3, y));
        vec![zp.mul(c0, inv), zp.mul(c1, inv), 1]
    };
    let images: Vec<Vec<u64>> = (1..=5).map(|m| at(zp.pow(alpha, m))).collect();
    let c = &mut ctx();
    assert!(matches!(
        joint(c, zp, 2, &nodes, &images[..3], &[0, 1]).unwrap(),
        Solution::Under
    ));
    let Solution::Unique(l) = joint(c, zp, 2, &nodes, &images, &[0, 1]).unwrap() else {
        panic!("determined by five images");
    };
    assert_eq!(l, [1, 1]);
    let out = finish_sparse(c, zp, 2, &nodes, &images, l).unwrap().unwrap();
    assert_eq!(out, [vec![1, 99, 7], vec![100, 100], vec![1, 1]]);
    // A wrong form (y³ dropped from the constant coefficient) is caught by the images.
    let mut wrong = nodes.clone();
    wrong[0].remove(0);
    assert_eq!(
        finish_sparse(c, zp, 2, &wrong, &images, vec![1, 1]).unwrap(),
        Err(Fail::Form)
    );
}

/// Q(c)(α) with α² = c + 1, f₁ = (x + α)(x + c + 17α), f₂ = (x + α)(x + c) (the review's fixture F9): the GCD is x + α.
fn fixture_nine(c: &mut Ctx) -> (AlgebraicTower<SymbolicConstants>, [P; 2]) {
    let f = SymbolicConstants::new(1).unwrap();
    let k1 = f.symbol(c, 0).unwrap();
    let shifted = f.add(c, &k1, &f.one()).unwrap();
    let minus = f.neg(c, &shifted).unwrap();
    let mut t = AlgebraicTower::new(f.clone());
    let relation = t
        .ring(0, "a")
        .unwrap()
        .make(c, vec![Alg::Base(minus), Alg::Base(f.zero()), Alg::Base(f.one())])
        .unwrap();
    t.extend(c, "a", relation).unwrap();
    let k = t.field(1).unwrap();
    let alpha = k.generator(c).unwrap();
    let constant = k.base(c, k1).unwrap();
    let seventeen = k.of_integer(c, &BigInt::from(17)).unwrap();
    let r = t.ring(1, "x").unwrap();
    let linear = |c: &mut Ctx, v: Alg<Element>| r.make(c, vec![v, k.one()]).unwrap();
    let common = linear(c, alpha.clone());
    let multiple = k.mul(c, &seventeen, &alpha).unwrap();
    let shift = k.add(c, &constant, &multiple).unwrap();
    let first = linear(c, shift);
    let second = linear(c, constant);
    let f1 = r.mul(c, &common, &first).unwrap();
    let f2 = r.mul(c, &common, &second).unwrap();
    (t, [f1, f2])
}

fn image_at(c: &mut Ctx, problem: &Problem, p: u64, c0: u64) -> Outcome {
    let red = Reduced::new(c, problem, Zp::new(p).unwrap()).unwrap();
    let (ring, [a, b]) = red.at(c, &[c0]).unwrap().unwrap();
    image(c, &ring, &a, &b, Target::Gcd).unwrap()
}

/// F9's traps: the prime 17 is unlucky (the cofactors coincide modulo 17, degree 2); c₀ = −1 makes α² = 0, a ring that
/// is not reduced, met as a nilpotent leading coefficient (a bad point); (p, c₀) = (5, 0) splits α² − 1 modulo 5, a
/// routine zero divisor in the ring, and the image is still the GCD's. The whole GCD comes out as x + α.
#[test]
fn the_reviews_fixture_nine_traps_and_its_gcd() {
    let c = &mut ctx();
    let (t, [f1, f2]) = fixture_nine(c);
    let r = t.ring(1, "x").unwrap();
    let problem = Problem::new(c, &r, &f1, &f2).unwrap();
    assert!(matches!(image_at(c, &problem, 17, 3), Outcome::Image(2, _)));
    let big = 2_147_483_647;
    assert_eq!(image_at(c, &problem, big, big - 1), Outcome::Bad);
    let red = Reduced::new(c, &problem, Zp::new(5).unwrap()).unwrap();
    let (ring, _) = red.at(c, &[0]).unwrap().unwrap();
    assert_eq!(
        ring.split(&ring.inv(&[4, 1]).unwrap_err())
            .unwrap()
            .map(|s| s.first.dimension()),
        Some(1)
    );
    assert_eq!(
        image_at(c, &problem, 5, 0),
        Outcome::Image(1, vec![vec![0, 1], vec![1, 0]])
    );
    let found = sparse_gcd(c, &r, &f1, &f2).unwrap().unwrap();
    let k = t.field(1).unwrap();
    let alpha = k.generator(c).unwrap();
    let expected = r.make(c, vec![alpha, k.one()]).unwrap();
    assert_eq!(found.gcd, expected);
}
