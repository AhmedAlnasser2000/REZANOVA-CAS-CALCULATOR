// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L52 tests: the lift's identities on y² = x³ + 17 (p = 5, N = 6) and on y² = x³ + t over GR(5⁴, 2) with t² = 2,
//! where σ(t) = −t makes the lift genuinely semilinear; the finite-sum ring laws.

use super::*;
use crate::execution::Limits;
use crate::fq::{Fq, FqE};

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 42,
        allocation: 1 << 42,
    })
}

fn gr(c: &mut Ctx, p: u64, level: u32, phi_low: &[u64], phi_lift: &[i64]) -> Gr {
    let prime = Fq::prime(c, &BigInt::from(p)).unwrap();
    let ring = PolyRing::new(prime.clone(), "beta").unwrap();
    let m = ring.make(c, phi_low.iter().map(|v| FqE::W(*v)).collect()).unwrap();
    let field = Fq::extension_proven(c, &prime, "beta", &m).unwrap();
    let modulus = BigInt::from(p).pow(level as u64);
    let lift: Vec<BigInt> = phi_lift
        .iter()
        .map(|v| BigInt::from(*v).div_rem_euclid(&modulus).1)
        .collect();
    Gr::new(c, &prime, &field, level, &lift).unwrap()
}

fn gp(c: &mut Ctx, x: &PolyRing<Gr>, cs: &[i64]) -> GP {
    let v: Vec<GrE> = cs
        .iter()
        .map(|k| x.base.of_integer(c, &BigInt::from(*k)).unwrap())
        .collect();
    x.make(c, v).unwrap()
}

/// y² = x³ + a(t): Q = Y² − (x³ + a), r = 4(x³ + a), s = 2y, g = 1, m = 1.
fn elliptic(c: &mut Ctx, g: &Gr, a: GrE) -> (Algebra, NewtonData) {
    let x = PolyRing::new(g.clone(), "x").unwrap();
    let cubic = {
        let mut v = vec![a, g.zero(), g.zero(), g.one()];
        v[0] = v[0].clone();
        x.make(c, v).unwrap()
    };
    let four_e = g.of_integer(c, &BigInt::from(4u64)).unwrap();
    let four = x.constant(c, four_e).unwrap();
    let r = x.mul(c, &four, &cubic).unwrap();
    let q0 = x.neg(c, &cubic).unwrap();
    let s = Dagger::new(c, x.clone(), r).unwrap();
    let a = Algebra {
        s,
        q: vec![q0, x.zero()],
    };
    let nd = NewtonData {
        s: vec![x.zero(), gp(c, &x, &[2])],
        g: x.one(),
        m: 1,
    };
    (a, nd)
}

#[test]
fn the_lift_of_y2_x3_17_at_5() {
    let c = &mut ctx();
    let g = gr(c, 5, 6, &[0, 1], &[0, 1]);
    let seventeen = g.of_integer(c, &BigInt::from(17u64)).unwrap();
    let (a, nd) = elliptic(c, &g, seventeen);
    let frob = g.frobenius(c).unwrap();
    let l = lift(c, &a, &frob, &nd, 5, 6).unwrap();
    // F(1/r) has poles of order 5..=5·6 at most (CK Prop. 4.12 (1)) and starts at 1/r⁵.
    assert!(l.alpha.c.len() <= 31);
    assert!(l.alpha.c[..5].iter().all(Poly::is_zero));
    assert!(!l.alpha.c[5].is_zero());
}

#[test]
fn a_semilinear_lift_over_gr_25() {
    let c = &mut ctx();
    // F_25 = F_5[β]/(β² − 2): φ = β² + 3; GR(5⁴, 2) with φ̃ = t² − 2.
    let g = gr(c, 5, 4, &[3, 0, 1], &[-2, 0, 1]);
    let t = g.generator(c).unwrap();
    let (a, nd) = elliptic(c, &g, t.clone());
    let frob = g.frobenius(c).unwrap();
    let sigma_t = frob.apply(c, &g, &t, 1).unwrap();
    assert_eq!(sigma_t, g.neg(c, &t).unwrap(), "σ(t) = −t");
    let l = lift(c, &a, &frob, &nd, 5, 4).unwrap();
    assert!(!l.beta[1].c.is_empty());
}

#[test]
fn finite_sums_are_a_ring() {
    let c = &mut ctx();
    let g = gr(c, 7, 3, &[0, 1], &[0, 1]);
    let x = PolyRing::new(g.clone(), "x").unwrap();
    let r = gp(c, &x, &[2, 0, 1]);
    let d = Dagger::new(c, x.clone(), r.clone()).unwrap();
    // r·(1/r) = 1 and (x² + 3)/r = 1 + 1/r.
    let one_over_r = d.pole(1);
    let back = d.times_poly(c, &one_over_r, &r).unwrap();
    assert_eq!(back, d.poly(x.one()));
    let p = gp(c, &x, &[3, 0, 1]);
    let s = d.times_poly(c, &one_over_r, &p).unwrap();
    assert_eq!(s.c[0], x.one());
    assert_eq!(s.c[1], x.one());
    let a = d.pole(3);
    let b = d.pole(2);
    let ab = d.mul(c, &a, &b).unwrap();
    assert_eq!(ab, d.pole(5));
}
