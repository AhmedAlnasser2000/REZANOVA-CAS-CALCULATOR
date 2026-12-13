// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W0C-1 PORT1: the base layers' new ports on known values (exact identities only). The corpus vectors
//! (`tests/vectors.rs`) check them against their record, byte for byte.

use rezanova_bigint::BigInt;
use rezanova_equation::core::algebra::integer::{iextgcd, iroot, perfect_power};
use rezanova_equation::core::algebra::linear::{LinearSolution, determinant, solve_linear};
use rezanova_equation::core::algebra::modular::rational_reconstruct;
use rezanova_equation::core::algebra::polynomial_gcd::extended_gcd_q;
use rezanova_equation::core::algebra::rational::{Rational, rational};
use rezanova_equation::core::algebra::subresultant::{resultant_q, resultant_z};
use rezanova_equation::core::algebraic::arithmetic::{add, inverse, multiply, negate, power, scale};
use rezanova_equation::core::algebraic::cyclotomic::{cyclotomic, euler_phi};
use rezanova_equation::core::algebraic::real_roots::{evaluate_at, roots_in_interval_bound};
use rezanova_equation::core::algebraic::root_of::{
    RootOf, all_roots, complex_decimal, real_decimal, real_roots_z, sign_at_real, to_rational_polynomial,
};
use rezanova_equation::core::execution::Ctx;

fn z(v: &[i64]) -> Vec<BigInt> {
    v.iter().map(|&c| BigInt::from(c)).collect()
}

fn q(ctx: &mut Ctx, n: i64, d: i64) -> Rational {
    rational(ctx, BigInt::from(n), BigInt::from(d)).expect("rational")
}

#[test]
fn integers_and_reconstruction() {
    let mut ctx = Ctx::unbounded();
    let (g, s, t) = iextgcd(&mut ctx, &BigInt::from(240), &BigInt::from(46)).expect("gcd");
    assert_eq!(g, BigInt::from(2));
    assert_eq!(&(&s * &BigInt::from(240)) + &(&t * &BigInt::from(46)), g);
    assert_eq!(
        iroot(&mut ctx, &BigInt::from(1_000_001), 3).expect("root"),
        BigInt::from(100)
    );
    assert_eq!(
        perfect_power(&mut ctx, &BigInt::from(3_486_784_401_i64)).expect("power"),
        (BigInt::from(3), 20)
    );
    // 2/3 mod 101 is 68 (3·68 = 204 = 2 + 2·101).
    let r = rational_reconstruct(&mut ctx, &BigInt::from(68), &BigInt::from(101)).expect("ok");
    assert_eq!(r.map(|v| v.text()), Some("2/3".into()));
}

#[test]
fn linear_algebra() {
    let mut ctx = Ctx::unbounded();
    let a = vec![
        vec![q(&mut ctx, 1, 1), q(&mut ctx, 2, 1)],
        vec![q(&mut ctx, 3, 1), q(&mut ctx, 4, 1)],
    ];
    let b = vec![q(&mut ctx, 5, 1), q(&mut ctx, 6, 1)];
    let LinearSolution::Consistent { particular, rank, .. } = solve_linear(&mut ctx, &a, &b, None).expect("solve")
    else {
        panic!("consistent");
    };
    assert_eq!(rank, 2);
    assert_eq!(
        particular.iter().map(Rational::text).collect::<Vec<_>>(),
        ["-4/1", "9/2"]
    );
    assert_eq!(determinant(&mut ctx, &a).expect("det").text(), "-2/1");
    let singular = vec![
        vec![q(&mut ctx, 1, 1), q(&mut ctx, 1, 1)],
        vec![q(&mut ctx, 2, 1), q(&mut ctx, 2, 1)],
    ];
    let rhs = vec![q(&mut ctx, 1, 1), q(&mut ctx, 3, 1)];
    assert!(matches!(
        solve_linear(&mut ctx, &singular, &rhs, None).expect("solve"),
        LinearSolution::Inconsistent { .. }
    ));
}

#[test]
fn resultants_and_extended_gcd() {
    let mut ctx = Ctx::unbounded();
    // res(x² − 2, x² − 3) = 1; res(x² − 1, x − 1) = 0.
    assert_eq!(
        resultant_z(&mut ctx, &z(&[-2, 0, 1]), &z(&[-3, 0, 1])).expect("res"),
        BigInt::ONE
    );
    assert!(
        resultant_z(&mut ctx, &z(&[-1, 0, 1]), &z(&[-1, 1]))
            .expect("res")
            .is_zero()
    );
    let a = to_rational_polynomial(&mut ctx, &z(&[-1, 0, 2])).expect("a");
    let b = to_rational_polynomial(&mut ctx, &z(&[0, 3])).expect("b");
    // res(2x² − 1, 3x) = 3²·(−1)·... = −9.
    assert_eq!(resultant_q(&mut ctx, &a, &b).expect("res").text(), "-9/1");
    let e = extended_gcd_q(&mut ctx, &a, &b).expect("egcd");
    assert_eq!(e.gcd.iter().map(Rational::text).collect::<Vec<_>>(), ["1/1"]);
}

#[test]
fn roots_signs_and_decimals() {
    let mut ctx = Ctx::unbounded();
    let roots = real_roots_z(&mut ctx, &z(&[-2, 0, 1])).expect("roots");
    assert_eq!(roots.len(), 2);
    assert_eq!(
        real_decimal(&mut ctx, &roots[1].0, 12).expect("decimal"),
        "1.414213562373"
    );
    assert_eq!(real_decimal(&mut ctx, &roots[0].0, 3).expect("decimal"), "-1.414");
    let g = to_rational_polynomial(&mut ctx, &z(&[-3, 2])).expect("g");
    assert_eq!(sign_at_real(&mut ctx, &g, &roots[1].0).expect("sign"), -1);
    let x = q(&mut ctx, 3, 2);
    assert_eq!(evaluate_at(&mut ctx, &z(&[-2, 0, 1]), &x).expect("value").text(), "1/4");
    let (lo, hi) = (q(&mut ctx, 0, 1), q(&mut ctx, 2, 1));
    assert_eq!(
        roots_in_interval_bound(&mut ctx, &z(&[-2, 0, 1]), &lo, &hi).expect("bound"),
        1
    );
    // x² + 1: ±i, as certified disks; x³ − 2: one real and two non-real roots.
    let qi = to_rational_polynomial(&mut ctx, &z(&[1, 0, 1])).expect("q");
    let all = all_roots(&mut ctx, &qi).expect("roots");
    assert_eq!(all.len(), 2);
    let RootOf::Complex(i) = &all[1].0 else {
        panic!("complex")
    };
    assert_eq!(
        complex_decimal(&mut ctx, i, 6).expect("decimal"),
        ("0.000000".into(), "1.000000".into())
    );
    let cube = to_rational_polynomial(&mut ctx, &z(&[-2, 0, 0, 1])).expect("q");
    let roots = all_roots(&mut ctx, &cube).expect("roots");
    assert_eq!(roots.len(), 3);
    let RootOf::Complex(w) = &roots[1].0 else {
        panic!("complex")
    };
    assert_eq!(
        complex_decimal(&mut ctx, w, 6).expect("decimal"),
        ("-0.629961".into(), "-1.091124".into())
    );
}

#[test]
fn root_arithmetic() {
    let mut ctx = Ctx::unbounded();
    let sqrt2 = RootOf::Real(real_roots_z(&mut ctx, &z(&[-2, 0, 1])).expect("roots").remove(1).0);
    let sqrt3 = RootOf::Real(real_roots_z(&mut ctx, &z(&[-3, 0, 1])).expect("roots").remove(1).0);
    // √2 + √3 has minimal polynomial x⁴ − 10x² + 1.
    let s = add(&mut ctx, &sqrt2, &sqrt3).expect("sum");
    assert_eq!(s.poly(), z(&[1, 0, -10, 0, 1]).as_slice());
    let p = multiply(&mut ctx, &sqrt2, &sqrt3).expect("product");
    assert_eq!(p.poly(), z(&[-6, 0, 1]).as_slice());
    let sq = power(&mut ctx, &sqrt2, &BigInt::from(2)).expect("square");
    assert_eq!(sq.poly(), z(&[-2, 1]).as_slice());
    let inv = inverse(&mut ctx, &sqrt2).expect("inverse");
    assert_eq!(inv.poly(), z(&[-1, 0, 2]).as_slice());
    let neg = negate(&mut ctx, &sqrt3).expect("negate");
    let RootOf::Real(n) = &neg else { panic!("real") };
    assert_eq!(real_decimal(&mut ctx, n, 4).expect("decimal"), "-1.7321");
    let half = q(&mut ctx, 1, 2);
    let scaled = scale(&mut ctx, &sqrt2, &half).expect("scale");
    assert_eq!(scaled.poly(), z(&[-1, 0, 2]).as_slice());
}

#[test]
fn cyclotomic_polynomials() {
    let mut ctx = Ctx::unbounded();
    assert_eq!(
        cyclotomic(&mut ctx, &BigInt::from(12)).expect("phi"),
        z(&[1, 0, -1, 0, 1])
    );
    assert_eq!(cyclotomic(&mut ctx, &BigInt::from(1)).expect("phi"), z(&[-1, 1]));
    assert_eq!(euler_phi(&mut ctx, &BigInt::from(36)).expect("phi"), BigInt::from(12));
}
