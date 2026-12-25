// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::factor::factor_rational;
use crate::multivariate::Term;
use crate::poly::PolyRing;
use rezanova_bigint::BigInt;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn mv(c: &mut Ctx, r: &MvRing<RationalField>, terms: &[(i64, &[u64])]) -> Mv<Rational> {
    let terms = terms.iter().map(|&(k, p)| Term {
        powers: p.into(),
        coefficient: Rational::integer(BigInt::from(k)),
    });
    r.make(c, terms.collect()).unwrap()
}

/// The monic irreducible factors over Q of F(x_0, 0).
fn seeds(c: &mut Ctx, f: &Mv<Rational>) -> Vec<Poly<Rational>> {
    let q = PolyRing::new(RationalField, "y").unwrap();
    let mut cs = Vec::new();
    for t in f.terms().iter().filter(|t| t.powers[1] == 0) {
        let d = t.powers[0] as usize;
        if cs.len() <= d {
            cs.resize(d + 1, Rational::zero());
        }
        cs[d] = t.coefficient.clone();
    }
    let p = q.make(c, cs).unwrap();
    let factorization = factor_rational(c, &q, &p).unwrap().unwrap();
    assert!(factorization.factors.iter().all(|(_, m)| *m == 1));
    factorization.factors.into_iter().map(|(g, _)| g).collect()
}

fn product(c: &mut Ctx, r: &MvRing<RationalField>, fs: &[Mv<Rational>]) -> Mv<Rational> {
    fs.iter().fold(r.one(), |acc, f| r.mul(c, &acc, f).unwrap())
}

/// Factors `f` and checks the counts and that the factors are the expected ones, in any order.
fn check(c: &mut Ctx, r: &MvRing<RationalField>, f: &Mv<Rational>, lifted: usize, expected: &[Mv<Rational>]) {
    let s = seeds(c, f);
    let result = bivariate(c, r, f, &s).unwrap();
    assert_eq!(result.lifted.len(), lifted);
    assert_eq!(result.basis.len(), expected.len());
    assert_eq!(result.rank, lifted - expected.len());
    assert_eq!(product(c, r, &result.factors), *f);
    for e in expected {
        assert!(result.factors.contains(e), "missing factor {e:?}");
    }
    for mu in &result.basis {
        assert!(mu.iter().all(|v| v.is_zero() || *v == Rational::one()));
    }
}

#[test]
fn split_and_irreducible_bivariate_polynomials() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 2));
    // (x − z)(x + z + 1): two lifted factors, two factors.
    let a = mv(c, &r, &[(1, &[1, 0]), (-1, &[0, 1])]);
    let b = mv(c, &r, &[(1, &[1, 0]), (1, &[0, 1]), (1, &[0, 0])]);
    let ab = r.mul(c, &a, &b).unwrap();
    check(c, &r, &ab, 2, &[a.clone(), b]);
    // x^2 − z − 1: x^2 − 1 splits over Q, but F is irreducible.
    let irreducible = mv(c, &r, &[(1, &[2, 0]), (-1, &[0, 1]), (-1, &[0, 0])]);
    check(c, &r, &irreducible, 2, core::slice::from_ref(&irreducible));
    // (x^2 − z − 4)(x − z): three lifted factors recombine into two.
    let g = mv(c, &r, &[(1, &[2, 0]), (-1, &[0, 1]), (-4, &[0, 0])]);
    let ga = r.mul(c, &g, &a).unwrap();
    check(c, &r, &ga, 3, &[g, a]);
}

#[test]
fn nonconstant_leading_coefficients() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 2));
    // (z + 1)x^2 − 1 is irreducible; its leading coefficient is a unit only as a series.
    let f = mv(c, &r, &[(1, &[2, 1]), (1, &[2, 0]), (-1, &[0, 0])]);
    check(c, &r, &f, 2, core::slice::from_ref(&f));
    // ((2z + 1)x − 1)((z + 3)x^2 + zx − 2).
    let a = mv(c, &r, &[(2, &[1, 1]), (1, &[1, 0]), (-1, &[0, 0])]);
    let b = mv(c, &r, &[(1, &[2, 1]), (3, &[2, 0]), (1, &[1, 1]), (-2, &[0, 0])]);
    let ab = r.mul(c, &a, &b).unwrap();
    check(c, &r, &ab, 2, &[a, b]);
}

/// (x − 1)(x − 2)(x − 3)(x − 4) + z has four linear lifted factors and none of their 14 proper subsets recombines.
#[test]
fn many_lifted_factors_one_true_factor() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 2));
    let linear = |c: &mut Ctx, k: i64| mv(c, &r, &[(1, &[1, 0]), (-k, &[0, 0])]);
    let z = mv(c, &r, &[(1, &[0, 1])]);
    let mut p = r.one();
    for k in 1..=4 {
        let l = linear(c, k);
        p = r.mul(c, &p, &l).unwrap();
    }
    let f = r.add(c, &p, &z).unwrap();
    check(c, &r, &f, 4, core::slice::from_ref(&f));
    // (x − 1)(x − 2) + z times (x − 3)(x − 4) + 2z: four lifted factors, two factors.
    let (l1, l2, l3, l4) = (linear(c, 1), linear(c, 2), linear(c, 3), linear(c, 4));
    let u = r.mul(c, &l1, &l2).unwrap();
    let u = r.add(c, &u, &z).unwrap();
    let v = r.mul(c, &l3, &l4).unwrap();
    let z2 = r.scale(c, &z, &Rational::integer(BigInt::from(2))).unwrap();
    let v = r.add(c, &v, &z2).unwrap();
    let uv = r.mul(c, &u, &v).unwrap();
    check(c, &r, &uv, 4, &[u, v]);
}

/// The monic irreducible factors over Q of an integer polynomial (the univariate step of the multivariate path).
fn univariate_seeds(c: &mut Ctx, cs: &[BigInt]) -> Res<Vec<Poly<Rational>>> {
    let q = PolyRing::new(RationalField, "y").unwrap();
    let p = q.make(c, cs.iter().cloned().map(Rational::integer).collect())?;
    Ok(factor_rational(c, &q, &p)?
        .unwrap()
        .factors
        .into_iter()
        .map(|(g, _)| g)
        .collect())
}

#[test]
fn several_inner_variables() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 3));
    // x^2 − yz is irreducible; at y = z = 0 it is not separable, so the change of variables does the work.
    let f = mv(c, &r, &[(1, &[2, 0, 0]), (-1, &[0, 1, 1])]);
    let result = multivariate(c, &r, &f, &mut univariate_seeds).unwrap();
    assert_eq!(result.factors, core::slice::from_ref(&f));
    assert_eq!(result.basis.len(), 1);
    // (x^2 − yz − 1)(x + y − 2z) and (yx − z + 1)(x^2 + z x + y).
    let a = mv(c, &r, &[(1, &[2, 0, 0]), (-1, &[0, 1, 1]), (-1, &[0, 0, 0])]);
    let b = mv(c, &r, &[(1, &[1, 0, 0]), (1, &[0, 1, 0]), (-2, &[0, 0, 1])]);
    let u = mv(c, &r, &[(1, &[1, 1, 0]), (-1, &[0, 0, 1]), (1, &[0, 0, 0])]);
    let v = mv(c, &r, &[(1, &[2, 0, 0]), (1, &[1, 0, 1]), (1, &[0, 1, 0])]);
    for (p, q) in [(a, b), (u, v)] {
        let pq = r.mul(c, &p, &q).unwrap();
        let result = multivariate(c, &r, &pq, &mut univariate_seeds).unwrap();
        assert_eq!(result.factors.len(), 2);
        assert!(result.factors.contains(&p) && result.factors.contains(&q));
        let seeds = {
            let (_, g) = transformed(c, &r, &pq, &result.slopes, &result.shifts).unwrap();
            let image = at_origin(c, &r, &g).unwrap();
            let (_, cs) = integral_poly(c, &image).unwrap();
            univariate_seeds(c, &cs).unwrap()
        };
        // With the rank witness the check runs with every producer refused (9A G2a); without one it solves.
        let (a, b, l) = (&result.slopes, &result.shifts, &result.lifted);
        let w = Some(&result.witness);
        let replay = &mut ctx();
        replay.forbid_producers();
        verify_multivariate(replay, &r, &pq, a, b, &seeds, l, 2, w).unwrap();
        verify_multivariate(c, &r, &pq, a, b, &seeds, l, 2, None).unwrap();
        let solved = verify_multivariate(replay, &r, &pq, a, b, &seeds, l, 2, None).unwrap_err();
        assert!(solved.reason.contains("solve_linear_system"));
        for (count, w) in [(1, w), (3, w), (1, None), (3, None)] {
            let wrong = verify_multivariate(c, &r, &pq, a, b, &seeds, l, count, w);
            assert_eq!(wrong.unwrap_err().code, Code::VerificationFailed);
        }
        // A forged inverse, or another certificate's witness, is refused.
        let mut forged = result.witness.clone();
        if let Some(row) = forged.inverse.first_mut() {
            row[0] = row[0].add(c, &Rational::one()).unwrap();
            let e = verify_multivariate(replay, &r, &pq, a, b, &seeds, l, 2, Some(&forged)).unwrap_err();
            assert_eq!(e.code, Code::VerificationFailed);
        }
        let empty = RankWitness {
            rows: Vec::new(),
            columns: Vec::new(),
            inverse: Vec::new(),
        };
        if result.witness != empty {
            let e = verify_multivariate(replay, &r, &pq, a, b, &seeds, l, 2, Some(&empty)).unwrap_err();
            assert_eq!(e.code, Code::VerificationFailed);
        }
    }
}

#[test]
fn the_bivariate_verifier_checks_lifts_and_the_kernel() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 2));
    let g = mv(c, &r, &[(1, &[2, 0]), (-1, &[0, 1]), (-4, &[0, 0])]);
    let a = mv(c, &r, &[(1, &[1, 0]), (-1, &[0, 1])]);
    let f = r.mul(c, &g, &a).unwrap();
    let s = seeds(c, &f);
    let result = bivariate(c, &r, &f, &s).unwrap();
    for witness in [None, Some(&result.witness)] {
        verify_bivariate(c, &r, &f, &s, &result.lifted, 2, witness).unwrap();
        // Claiming one factor (or three) contradicts the kernel's dimension (or the witness's size).
        for wrong in [1, 3] {
            let e = verify_bivariate(c, &r, &f, &s, &result.lifted, wrong, witness).unwrap_err();
            assert_eq!(e.code, Code::VerificationFailed);
        }
        // A tampered lift breaks the product identity.
        let mut lifted = result.lifted.clone();
        let bump = mv(c, &r, &[(1, &[0, 1])]);
        lifted[0] = r.add(c, &lifted[0], &bump).unwrap();
        assert_eq!(
            verify_bivariate(c, &r, &f, &s, &lifted, 2, witness).unwrap_err().code,
            Code::VerificationFailed
        );
    }
    // The witness is checked with every producer refused; a forged inverse is refused.
    let replay = &mut ctx();
    replay.forbid_producers();
    verify_bivariate(replay, &r, &f, &s, &result.lifted, 2, Some(&result.witness)).unwrap();
    let mut forged = result.witness.clone();
    if let Some(row) = forged.inverse.first_mut() {
        row[0] = Rational::integer(BigInt::from(7));
    }
    assert!(forged == result.witness || verify_bivariate(c, &r, &f, &s, &result.lifted, 2, Some(&forged)).is_err());
}
