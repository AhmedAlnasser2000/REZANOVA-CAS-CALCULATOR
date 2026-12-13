// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W0A-6 SIGNREFINE1: quadratic interval refinement against the bisection it replaced
//! (`docs/architecture/equation/w0a6-signrefine1-spec.md` §5). Both must return isolating intervals of the same
//! root at the requested width; QIR must get there in far fewer steps; exact signs must not change.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;
use rezanova_equation::core::algebra::rational::{Rational, rational};
use rezanova_equation::core::algebraic::root_of::{RealRoot, real_roots_z, refine_real, sign_scaled};
use rezanova_equation::core::cad::recursive::{self as r, RPoly};
use rezanova_equation::core::cad::sign::{Value, sign_at_point};
use rezanova_equation::core::execution::{Ctx, Refinement};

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

fn pow2_inv(k: u64) -> Rational {
    rational(&mut Ctx::unbounded(), BigInt::ONE, BigInt::ONE.shl(k)).expect("width")
}

fn ctx_with(refinement: Refinement) -> Ctx {
    let mut c = Ctx::unbounded();
    c.set_refinement(refinement);
    c
}

fn cmp(a: &Rational, b: &Rational) -> Ordering {
    (&a.num * &b.den).cmp(&(&b.num * &a.den))
}

fn width_of(r: &RealRoot) -> Rational {
    rational(
        &mut Ctx::unbounded(),
        &(&r.hi.num * &r.lo.den) - &(&r.lo.num * &r.hi.den),
        &r.lo.den * &r.hi.den,
    )
    .expect("width")
}

/// The interval is no wider than `width` and the polynomial changes sign across it.
fn assert_isolates(r: &RealRoot, width: &Rational) {
    assert_ne!(
        cmp(&width_of(r), width),
        Ordering::Greater,
        "interval wider than requested"
    );
    let mut ctx = Ctx::unbounded();
    let s_lo = sign_scaled(&mut ctx, &r.poly, &r.lo.num, &r.lo.den).expect("sign");
    let s_hi = sign_scaled(&mut ctx, &r.poly, &r.hi.num, &r.hi.den).expect("sign");
    assert!(s_lo * s_hi < 0, "no sign change across the refined interval");
}

/// Both refinements of the same root: each isolates it at the width, and they overlap (one root per interval).
fn assert_same_root(r: &RealRoot, width: &Rational) -> (u64, u64) {
    let mut a = ctx_with(Refinement::Quadratic);
    let mut b = ctx_with(Refinement::Bisection);
    let x = refine_real(&mut a, r, width).expect("quadratic");
    let y = refine_real(&mut b, r, width).expect("bisection");
    assert_isolates(&x, width);
    assert_isolates(&y, width);
    assert_ne!(
        cmp(&x.lo, &y.hi),
        Ordering::Greater,
        "the two refinements do not overlap"
    );
    assert_ne!(
        cmp(&y.lo, &x.hi),
        Ordering::Greater,
        "the two refinements do not overlap"
    );
    (a.refinement_steps(), b.refinement_steps())
}

/// A deterministic xorshift stream.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn small(&mut self, m: i64) -> i64 {
        (self.next() % (2 * m as u64 + 1)) as i64 - m
    }
}

fn algebraic_roots(p: &[BigInt]) -> Vec<RealRoot> {
    real_roots(&mut Ctx::unbounded(), p)
        .expect("roots")
        .into_iter()
        .filter(|r| !r.is_rational())
        .collect()
}

#[test]
fn quadratic_and_bisection_isolate_the_same_roots() {
    let mut rng = Rng(0x5eed_51c4_2026_1204);
    let mut roots = 0;
    for _ in 0..60 {
        let degree = 2 + (rng.next() % 11) as usize;
        let mut c: Vec<i64> = (0..degree).map(|_| rng.small(20)).collect();
        c.push(1 + (rng.next() % 9) as i64);
        for root in algebraic_roots(&z(&c)) {
            for k in [8, 64, 512] {
                assert_same_root(&root, &pow2_inv(k));
            }
            roots += 1;
        }
    }
    assert!(roots > 60, "too few algebraic roots exercised ({roots})");
}

#[test]
fn quadratic_reaches_4096_bits_in_two_dozen_steps() {
    for p in [z(&[-2, 0, 1]), z(&[-1, -1, 0, 0, 0, 1]), z(&[-3, 0, 0, 0, 0, 0, 0, 1])] {
        for root in algebraic_roots(&p) {
            let (quadratic, bisection) = assert_same_root(&root, &pow2_inv(4096));
            assert!(quadratic <= 24, "QIR took {quadratic} steps to 2^-4096");
            assert!(bisection >= 4000, "bisection took only {bisection} steps");
        }
    }
}

#[test]
fn close_roots_fall_back_to_bisection_and_still_converge() {
    // Mignotte's x⁵ − 2(100x − 1)² (irreducible by Eisenstein at 2) has two roots within about 10⁻⁵ of 1/100.
    let roots = algebraic_roots(&z(&[-2, 400, -20000, 0, 0, 1]));
    assert!(roots.len() >= 2);
    for root in &roots {
        assert_same_root(root, &pow2_inv(512));
    }
}

#[test]
fn roots_near_an_end_of_the_interval_clamp_the_guess() {
    // √2 in [1414213/10⁶, 2] (the guess lands on the first cell) and in [1, 1414214/10⁶] (on the last).
    for (lo, hi) in [(q(1414213, 1_000_000), q(2, 1)), (q(1, 1), q(1414214, 1_000_000))] {
        let root = RealRoot {
            id: 1_000_001,
            poly: z(&[-2, 0, 1]),
            lo,
            hi,
        };
        assert_same_root(&root, &pow2_inv(256));
    }
}

#[test]
fn narrow_and_cached_intervals_are_reused() {
    let root = algebraic_roots(&z(&[-2, 0, 1]))[0].clone();
    let mut ctx = Ctx::unbounded();
    // Already narrower than asked: returned as is, no step taken.
    let wide = refine_real(&mut ctx, &root, &q(4, 1)).expect("refine");
    assert_eq!((wide.lo.clone(), wide.hi.clone()), (root.lo.clone(), root.hi.clone()));
    assert_eq!(ctx.refinement_steps(), 0);
    // The cache keeps the narrowest interval; a wider request reuses it without a step.
    let fine = refine_real(&mut ctx, &root, &pow2_inv(1024)).expect("refine");
    let steps = ctx.refinement_steps();
    let again = refine_real(&mut ctx, &root, &pow2_inv(32)).expect("refine");
    assert_eq!((again.lo, again.hi), (fine.lo.clone(), fine.hi.clone()));
    assert_eq!(ctx.refinement_steps(), steps);
    // The grid exponent carries over: doubling the precision from the cache takes a step or two, not a restart.
    let finer = refine_real(&mut ctx, &root, &pow2_inv(2048)).expect("refine");
    assert_isolates(&finer, &pow2_inv(2048));
    assert!(
        ctx.refinement_steps() - steps <= 3,
        "resuming from the cache took {} steps",
        ctx.refinement_steps() - steps
    );
}

/// A level-n polynomial from terms `[coefficient, e₁, …, eₙ]`.
fn rp(n: usize, ts: &[&[i64]]) -> RPoly {
    let list: Vec<(Vec<usize>, BigInt)> = ts
        .iter()
        .map(|t| (t[1..].iter().map(|&e| e as usize).collect(), BigInt::from(t[0])))
        .collect();
    r::from_terms(&mut Ctx::unbounded(), &list, n).expect("terms")
}

fn signs_agree(f: &RPoly, n: usize, point: &[Value]) -> i32 {
    let a = sign_at_point(&mut ctx_with(Refinement::Quadratic), f, n, point).expect("quadratic sign");
    let b = sign_at_point(&mut ctx_with(Refinement::Bisection), f, n, point).expect("bisection sign");
    assert_eq!(a, b, "the refinements disagree on a sign");
    a
}

#[test]
fn exact_signs_do_not_change() {
    let sqrt2 = Value::Algebraic(algebraic_roots(&z(&[-2, 0, 1]))[1].clone());
    let cbrt3 = Value::Algebraic(algebraic_roots(&z(&[-3, 0, 0, 1]))[0].clone());
    // The ported test's points: x² + y² − 4 at (√2, √2), (√2, 1), (√2, 3/2).
    let f = rp(2, &[&[1, 2, 0], &[1, 0, 2], &[-4, 0, 0]]);
    assert_eq!(signs_agree(&f, 2, &[sqrt2.clone(), sqrt2.clone()]), 0);
    assert_eq!(signs_agree(&f, 2, &[sqrt2.clone(), Value::Rational(q(1, 1))]), -1);
    assert_eq!(signs_agree(&f, 2, &[sqrt2.clone(), Value::Rational(q(3, 2))]), 1);
    // Zero cases built as the spike's: h = q(y)·(x + 2) vanishes where y is q's root.
    let h = rp(2, &[&[1, 1, 3], &[2, 0, 3], &[-3, 1, 0], &[-6, 0, 0]]); // (y³ − 3)(x + 2)
    assert_eq!(signs_agree(&h, 2, &[sqrt2.clone(), cbrt3.clone()]), 0);
    // A sweep of small polynomials at points with two algebraic coordinates.
    let mut rng = Rng(0x0d15_ea5e_2026_1205);
    for _ in 0..40 {
        let terms: Vec<Vec<i64>> = (0..5)
            .map(|_| vec![rng.small(5), (rng.next() % 3) as i64, (rng.next() % 4) as i64])
            .collect();
        let refs: Vec<&[i64]> = terms.iter().map(Vec::as_slice).collect();
        let g = rp(2, &refs);
        signs_agree(&g, 2, &[sqrt2.clone(), cbrt3.clone()]);
        signs_agree(&g, 2, &[cbrt3.clone(), sqrt2.clone()]);
    }
}
