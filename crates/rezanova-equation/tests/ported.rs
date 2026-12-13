// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Unit tests ported from the TypeScript engine's own tests (`execution.test.ts`, `algebra/factor.test.ts`,
//! `algebraic/real-roots.test.ts`, `cad/algebra.test.ts`), plus checks of the pieces the spike relies on.
//! Every expected value comes from the TypeScript tests or is derived by hand in the comment beside it.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;
use rezanova_equation::core::algebra::domain::ZZ;
use rezanova_equation::core::algebra::factor::{factor_q, factor_z};
use rezanova_equation::core::algebra::finite_field::{fp_factor_square_free, fp_mul};
use rezanova_equation::core::algebra::modular::word_prime;
use rezanova_equation::core::algebra::polynomial::{self as poly};
use rezanova_equation::core::algebra::rational::{Rational, rational};
use rezanova_equation::core::algebraic::real_roots::{isolate_real_roots, sturm_real_root_count};
use rezanova_equation::core::algebraic::root_of::{RealRoot, compare_real, real_roots_z, refine_real};
use rezanova_equation::core::cad::recursive::{self as r, RPoly};
use rezanova_equation::core::cad::sign::{Value, sign_at_point};
use rezanova_equation::core::execution::{Code, Ctx, EqError, Stop};
use rezanova_equation::core::systems::groebner::{Order, Term, groebner, normalize};

/// The distinct real roots of an integer polynomial, ascending, without their multiplicities.
fn real_roots(ctx: &mut Ctx, p: &[BigInt]) -> rezanova_equation::core::execution::Res<Vec<RealRoot>> {
    Ok(real_roots_z(ctx, p)?.into_iter().map(|(r, _)| r).collect())
}

fn z(c: &[i64]) -> Vec<BigInt> {
    c.iter().map(|&v| BigInt::from(v)).collect()
}

fn q(n: i64, d: i64) -> Rational {
    rational(&mut Ctx::unbounded(), BigInt::from(n), BigInt::from(d)).expect("rational")
}

fn mul(a: &[BigInt], b: &[BigInt]) -> Vec<BigInt> {
    poly::mul::<ZZ>(&mut Ctx::unbounded(), a, b).expect("product")
}

fn stop_of(e: EqError) -> Option<Stop> {
    match e.code {
        Code::Resource(s) => Some(s),
        _ => None,
    }
}

// ---------- execution ----------

#[test]
fn stops_on_work_and_allocation() {
    let mut ctx = Ctx::new(3, u64::MAX);
    for _ in 0..3 {
        ctx.tick(1).expect("within budget");
    }
    assert_eq!(ctx.tick(1).map_err(stop_of), Err(Some(Stop::Work)));
    let mut a = Ctx::new(u64::MAX, 10);
    a.allocate(10).expect("within budget");
    assert_eq!(a.allocate(1).map_err(stop_of), Err(Some(Stop::Allocation)));
    let mut u = Ctx::unbounded();
    u.allocate(3).expect("unbounded");
    assert_eq!(u.usage(), (1, 3));
}

// ---------- products, primes, finite fields ----------

#[test]
fn kronecker_products_match_the_schoolbook_definition() {
    // Coefficients of mixed sign and size, long enough for the Kronecker path.
    let a: Vec<BigInt> = (0..37)
        .map(|i| BigInt::from((i * 7919 % 2003) as i64 - 1000).pow(3))
        .collect();
    let b: Vec<BigInt> = (0..23)
        .map(|i| BigInt::from((i * 104_729 % 997) as i64 - 498))
        .collect();
    let mut want = vec![BigInt::ZERO; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            want[i + j] = &want[i + j] + &(x * y);
        }
    }
    assert_eq!(mul(&a, &b), want);
}

#[test]
fn word_primes_descend_from_two_to_the_26() {
    let mut ctx = Ctx::unbounded();
    assert_eq!(word_prime(&mut ctx, 0), Ok(Some(67_108_859)));
    assert_eq!(word_prime(&mut ctx, 1), Ok(Some(67_108_837)));
}

#[test]
fn splits_a_product_modulo_p() {
    let (mut ctx, p) = (Ctx::unbounded(), 67_108_859u64);
    let ab = fp_mul(&mut ctx, &[1, 1, 1], &[3, 0, 1, 1], p).expect("mul");
    let f = fp_mul(&mut ctx, &ab, &[p - 5, 1], p).expect("mul");
    let parts = fp_factor_square_free(&mut ctx, &f, p).expect("factor");
    let back = parts
        .iter()
        .fold(vec![1u64], |acc, x| fp_mul(&mut ctx, &acc, x, p).expect("mul"));
    assert_eq!(back, f);
    assert!(parts.iter().all(|x| x.last() == Some(&1)));
}

// ---------- factorization ----------

fn shape(f: &rezanova_equation::core::algebra::factor::Factorization) -> Vec<String> {
    let mut s: Vec<String> = f
        .factors
        .iter()
        .map(|(c, m)| format!("{m}:{}", c.iter().map(BigInt::to_string).collect::<Vec<_>>().join(",")))
        .collect();
    s.sort();
    s
}

#[test]
fn factors_cyclotomic_products() {
    let xn = |n: usize| {
        let mut c = vec![BigInt::ZERO; n + 1];
        c[0] = BigInt::from(-1);
        c[n] = BigInt::ONE;
        c
    };
    let mut ctx = Ctx::unbounded();
    assert_eq!(factor_z(&mut ctx, &xn(12)).expect("factor").factors.len(), 6);
    assert_eq!(factor_z(&mut ctx, &xn(60)).expect("factor").factors.len(), 12);
    let f105 = factor_z(&mut ctx, &xn(105)).expect("factor");
    assert_eq!(f105.factors.len(), 8);
    let phi105 = f105.factors.iter().find(|(c, _)| c.len() == 49).expect("degree 48");
    assert!(phi105.0.contains(&BigInt::from(-2)), "the famous coefficient");
}

#[test]
fn factors_repeated_and_mixed_factors_with_the_unit() {
    let x_minus_1 = z(&[-1, 1]);
    let cube = mul(&mul(&x_minus_1, &x_minus_1), &x_minus_1);
    let x2_plus_1 = z(&[1, 0, 1]);
    let p = mul(&mul(&cube, &mul(&x2_plus_1, &x2_plus_1)), &z(&[-1, -1, 0, 0, 0, 1]));
    let scaled: Vec<BigInt> = p.iter().map(|c| c * &BigInt::from(-6)).collect();
    let f = factor_z(&mut Ctx::unbounded(), &scaled).expect("factor");
    assert_eq!(shape(&f), ["1:-1,-1,0,0,0,1", "2:1,0,1", "3:-1,1"]);
    assert_eq!(f.unit, q(-6, 1));
}

#[test]
fn recognizes_irreducibles() {
    let mut ctx = Ctx::unbounded();
    assert_eq!(
        factor_z(&mut ctx, &z(&[1, 0, 0, 0, 1])).expect("factor").factors.len(),
        1
    );
    // S3 = the minimal polynomial of √2 + √3 + √5.
    let s3 = z(&[576, 0, -960, 0, 352, 0, -40, 0, 1]);
    let f = factor_z(&mut ctx, &s3).expect("factor");
    assert_eq!(f.factors, vec![(s3, 1)]);
}

#[test]
fn factors_over_q_with_rational_content() {
    // (x² − 4)/8 = (1/8)(x − 2)(x + 2).
    let a = vec![q(-1, 2), q(0, 1), q(1, 8)];
    let f = factor_q(&mut Ctx::unbounded(), &a).expect("factor");
    assert_eq!(shape(&f), ["1:-2,1", "1:2,1"]);
    assert_eq!(f.unit, q(1, 8));
}

#[test]
fn stops_factorization_on_a_tiny_budget() {
    let s3 = z(&[576, 0, -960, 0, 352, 0, -40, 0, 1]);
    let e = factor_z(&mut Ctx::new(2_000, u64::MAX), &s3).expect_err("a stop");
    assert_eq!(stop_of(e), Some(Stop::Work));
}

// ---------- real roots and algebraic numbers ----------

#[test]
fn isolates_and_refines_the_real_root_of_x5_minus_x_minus_1() {
    let mut ctx = Ctx::unbounded();
    let roots = real_roots(&mut ctx, &z(&[-1, -1, 0, 0, 0, 1])).expect("roots");
    assert_eq!(roots.len(), 1);
    // The root is 1.16730397826141868425604589985484218072056037152549…, so ⌊root·10³¹⌋ is N below, and a
    // refined enclosure [lo, hi] has ⌊lo·10³¹⌋ ≤ N ≤ ⌊hi·10³¹⌋ (all positive, so truncation is the floor).
    let tiny = rational(&mut ctx, BigInt::ONE, BigInt::from(10).pow(30)).expect("width");
    let r = refine_real(&mut ctx, &roots[0], &tiny).expect("refine");
    let scale = BigInt::from(10).pow(31);
    let n: BigInt = "11673039782614186842560458998548".parse().expect("decimal");
    assert!(&(&r.lo.num * &scale) / &r.lo.den <= n);
    assert!(&(&r.hi.num * &scale) / &r.hi.den >= n);
    let width = &(&r.hi.num * &r.lo.den) - &(&r.lo.num * &r.hi.den);
    assert!(&width * &BigInt::from(10).pow(30) <= &r.lo.den * &r.hi.den);
}

#[test]
fn isolates_all_roots_of_wilkinson_and_chebyshev() {
    let mut ctx = Ctx::unbounded();
    let mut w = z(&[1]);
    for k in 1..=20 {
        w = mul(&w, &z(&[-k, 1]));
    }
    assert_eq!(isolate_real_roots(&mut ctx, &w).expect("isolate").len(), 20);
    let roots = real_roots(&mut ctx, &w).expect("roots");
    let values: Vec<Rational> = roots.iter().map(|r| r.lo.clone()).collect();
    assert_eq!(values, (1..=20).map(|k| q(k, 1)).collect::<Vec<_>>());
    // T₅₀ by T(n) = 2x·T(n−1) − T(n−2).
    let (mut t0, mut t1) = (z(&[1]), z(&[0, 1]));
    for _ in 2..=50 {
        let two_x_t1 = mul(&z(&[0, 2]), &t1);
        let next = poly::sub::<ZZ>(&mut ctx, &two_x_t1, &t0).expect("sub");
        (t0, t1) = (t1, next);
    }
    assert_eq!(isolate_real_roots(&mut ctx, &t1).expect("isolate").len(), 50);
    assert_eq!(sturm_real_root_count(&mut ctx, &t1), Ok(50));
}

#[test]
fn separates_close_roots_and_handles_rational_roots() {
    let mut ctx = Ctx::unbounded();
    // Mignotte-style x⁷ − 2(100x − 1)².
    let sq = mul(&z(&[-1, 100]), &z(&[-1, 100]));
    let twice = poly::scale::<ZZ>(&mut ctx, &sq, &BigInt::from(2)).expect("scale");
    let f = poly::sub::<ZZ>(&mut ctx, &z(&[0, 0, 0, 0, 0, 0, 0, 1]), &twice).expect("sub");
    let roots = real_roots(&mut ctx, &f).expect("roots");
    assert!(roots.len() >= 2);
    assert_eq!(compare_real(&mut ctx, &roots[0], &roots[1]), Ok(Ordering::Less));
    // x(4x² − 1): −1/2, 0, 1/2 exactly; x² + 1 has none.
    let roots = real_roots(&mut ctx, &z(&[0, -1, 0, 4])).expect("roots");
    assert_eq!(
        roots.iter().map(|r| r.lo.clone()).collect::<Vec<_>>(),
        [q(-1, 2), q(0, 1), q(1, 2)]
    );
    assert!(real_roots(&mut ctx, &z(&[1, 0, 1])).expect("roots").is_empty());
    assert_eq!(real_roots(&mut ctx, &z(&[-4, 4, -1])).expect("roots").len(), 1);
}

#[test]
fn orders_algebraic_numbers_exactly() {
    let mut ctx = Ctx::unbounded();
    let sqrt2 = real_roots(&mut ctx, &z(&[-2, 0, 1])).expect("roots")[1].clone();
    let sqrt3 = real_roots(&mut ctx, &z(&[-3, 0, 1])).expect("roots")[1].clone();
    assert_eq!(compare_real(&mut ctx, &sqrt2, &sqrt3), Ok(Ordering::Less));
    assert_eq!(compare_real(&mut ctx, &sqrt3, &sqrt2), Ok(Ordering::Greater));
    let fine = refine_real(&mut ctx, &sqrt2, &q(1, 1000)).expect("refine");
    assert_eq!(compare_real(&mut ctx, &sqrt2, &fine), Ok(Ordering::Equal));
}

// ---------- recursive polynomials and signs ----------

/// A level-n polynomial from terms `[coefficient, e₁, …, eₙ]`.
fn rp(n: usize, ts: &[&[i64]]) -> RPoly {
    let list: Vec<(Vec<usize>, BigInt)> = ts
        .iter()
        .map(|t| (t[1..].iter().map(|&e| e as usize).collect(), BigInt::from(t[0])))
        .collect();
    r::from_terms(&mut Ctx::unbounded(), &list, n).expect("terms")
}

#[test]
fn multiplies_divides_and_takes_gcds_and_resultants() {
    let mut ctx = Ctx::unbounded();
    // a = x² + y² − 1, b = y − x.
    let a = rp(2, &[&[1, 2, 0], &[1, 0, 2], &[-1, 0, 0]]);
    let b = rp(2, &[&[1, 0, 1], &[-1, 1, 0]]);
    let ab = r::multiply(&mut ctx, &a, &b, 2).expect("mul");
    assert_eq!(r::divide(&mut ctx, &ab, &b, 2), Ok(a.clone()));
    let bb = r::multiply(&mut ctx, &b, &b, 2).expect("mul");
    assert_eq!(r::gcd(&mut ctx, &ab, &bb, 2), Ok(b.clone()));
    // res_y(a, b) = 2x² − 1.
    assert_eq!(r::resultant(&mut ctx, &a, &b, 2), Ok(rp(1, &[&[2, 2], &[-1, 0]])));
}

#[test]
fn takes_contents_and_three_variable_resultants() {
    let mut ctx = Ctx::unbounded();
    // (x − 1)·(z² + y) has content x − 1 in z.
    let f = r::multiply(
        &mut ctx,
        &rp(3, &[&[1, 1, 0, 0], &[-1, 0, 0, 0]]),
        &rp(3, &[&[1, 0, 0, 2], &[1, 0, 1, 0]]),
        3,
    )
    .expect("mul");
    assert_eq!(r::content(&mut ctx, &f, 3), Ok(rp(2, &[&[1, 1, 0], &[-1, 0, 0]])));
    // res_z(x² + y² + z² − 1, z − x − y) = 2x² + 2xy + 2y² − 1.
    let sphere = rp(3, &[&[1, 2, 0, 0], &[1, 0, 2, 0], &[1, 0, 0, 2], &[-1, 0, 0, 0]]);
    let plane = rp(3, &[&[1, 0, 0, 1], &[-1, 1, 0, 0], &[-1, 0, 1, 0]]);
    assert_eq!(
        r::resultant(&mut ctx, &sphere, &plane, 3),
        Ok(rp(2, &[&[2, 2, 0], &[2, 1, 1], &[2, 0, 2], &[-1, 0, 0]]))
    );
}

#[test]
fn decides_signs_at_algebraic_points_exactly() {
    let mut ctx = Ctx::unbounded();
    let sqrt2 = Value::Algebraic(real_roots(&mut ctx, &z(&[-2, 0, 1])).expect("roots")[1].clone());
    // x² + y² − 4 at (√2, √2) is 0, at (√2, 1) is −1 < 0, at (√2, 3/2) is 1/4 > 0.
    let f = rp(2, &[&[1, 2, 0], &[1, 0, 2], &[-4, 0, 0]]);
    assert_eq!(sign_at_point(&mut ctx, &f, 2, &[sqrt2.clone(), sqrt2.clone()]), Ok(0));
    assert_eq!(
        sign_at_point(&mut ctx, &f, 2, &[sqrt2.clone(), Value::Rational(q(1, 1))]),
        Ok(-1)
    );
    assert_eq!(
        sign_at_point(&mut ctx, &f, 2, &[sqrt2, Value::Rational(q(3, 2))]),
        Ok(1)
    );
}

// ---------- Gröbner bases ----------

#[test]
fn reduces_a_circle_and_a_line() {
    let mut ctx = Ctx::unbounded();
    let t = |e: [u64; 2], c: Rational| Term { e: e.to_vec(), c };
    // {x² + y² − 1, x − y} in grevlex with x > y: the reduced basis is {y² − 1/2, x − y}.
    let circle = normalize(
        &mut ctx,
        Order::Grevlex,
        &[t([2, 0], q(1, 1)), t([0, 2], q(1, 1)), t([0, 0], q(-1, 1))],
    )
    .expect("normalize");
    let line = normalize(&mut ctx, Order::Grevlex, &[t([1, 0], q(1, 1)), t([0, 1], q(-1, 1))]).expect("normalize");
    let basis = groebner(&mut ctx, Order::Grevlex, &[circle, line]).expect("basis");
    assert_eq!(
        basis,
        vec![
            vec![t([0, 2], q(1, 1)), t([0, 0], q(-1, 2))],
            vec![t([1, 0], q(1, 1)), t([0, 1], q(-1, 1))]
        ]
    );
    // The unit ideal: {x, x − 1} gives {1}.
    let x = vec![t([1, 0], q(1, 1))];
    let x1 = normalize(&mut ctx, Order::Grevlex, &[t([1, 0], q(1, 1)), t([0, 0], q(-1, 1))]).expect("normalize");
    assert_eq!(
        groebner(&mut ctx, Order::Grevlex, &[x, x1]),
        Ok(vec![vec![t([0, 0], q(1, 1))]])
    );
}
