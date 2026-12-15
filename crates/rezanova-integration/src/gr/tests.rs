// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L46 tests: the ring laws on small Galois rings, inverses, digits, and the lift check (the first outside review's
//! counterexample μ̃ = T² − 2 at p = 7).

use super::*;
use crate::execution::Limits;
use crate::poly::PolyRing;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn b(v: i64) -> BigInt {
    BigInt::from(v)
}

/// F_p[β]/(φ) for φ given by words, low first (proven irreducible by the test's own search).
fn field(c: &mut Ctx, p: u64, phi: &[u64]) -> (Fq, Fq) {
    let prime = Fq::prime(c, &BigInt::from(p)).unwrap();
    let ring = PolyRing::new(prime.clone(), "beta").unwrap();
    let m = ring.make(c, phi.iter().map(|v| FqE::W(*v)).collect()).unwrap();
    let f = Fq::extension_proven(c, &prime, "beta", &m).unwrap();
    (prime, f)
}

#[test]
fn lift_must_divide_the_relation() {
    let c = &mut ctx();
    // μ̃ = T² − 2 over Z, p = 7, φ = t − 3 = t + 4 (3² ≡ 2 mod 7).
    let (prime, f) = field(c, 7, &[4, 1]);
    let relation = [b(-2), b(0), b(1)];
    let good = Lift {
        level: 2,
        phi: vec![b(49 - 10), b(1)],
        psi: vec![b(10), b(1)],
    };
    let gr = check_lift(c, &prime, &f, &relation, &good).unwrap();
    let t = gr.generator(c).unwrap();
    let t2 = gr.mul(c, &t, &t).unwrap();
    assert_eq!(t2, gr.of_integer(c, &b(2)).unwrap(), "10² ≡ 2 (mod 49)");
    let naive = Lift {
        level: 2,
        phi: vec![b(49 - 3), b(1)],
        psi: vec![b(3), b(1)],
    };
    assert!(
        check_lift(c, &prime, &f, &relation, &naive).is_err(),
        "t − 3 does not divide T² − 2 mod 49"
    );
}

#[test]
fn ring_laws_and_inverses_in_degree_two() {
    let c = &mut ctx();
    // F_9 = F_3[β]/(β² + 1); GR(27, 2) with φ̃ = t² + 1.
    let (prime, f) = field(c, 3, &[1, 0, 1]);
    let gr = Gr::new(c, &prime, &f, 3, &[b(1), b(0), b(1)]).unwrap();
    let t = gr.generator(c).unwrap();
    let t2 = gr.mul(c, &t, &t).unwrap();
    assert_eq!(t2, gr.of_integer(c, &b(-1)).unwrap(), "t² = −1");
    let elements: Vec<GrE> = [[1, 2], [5, 7], [26, 3], [9, 1], [4, 0]]
        .iter()
        .map(|v| GrE(vec![b(v[0]), b(v[1])]))
        .collect();
    for x in &elements {
        for y in &elements {
            let xy = gr.mul(c, x, y).unwrap();
            let yx = gr.mul(c, y, x).unwrap();
            assert_eq!(xy, yx);
            let s = gr.add(c, x, y).unwrap();
            let back = gr.sub(c, &s, y).unwrap();
            assert_eq!(back, *x);
        }
        if gr.is_unit(x) {
            let inv = gr.inverse(c, x).unwrap();
            assert_eq!(gr.mul(c, x, &inv).unwrap(), gr.one());
        }
    }
    let nonunit = GrE(vec![b(3), b(6)]);
    assert!(!gr.is_unit(&nonunit) && gr.inverse(c, &nonunit).is_err());
}

#[test]
fn digits_read_the_next_level() {
    let c = &mut ctx();
    let (prime, f) = field(c, 5, &[0, 1]);
    let gr = Gr::new(c, &prime, &f, 3, &[b(0), b(1)]).unwrap();
    let a = gr.of_integer(c, &b(75)).unwrap();
    assert_eq!(gr.digit(c, &a, 2).unwrap(), Some(FqE::W(3)), "75 = 3·25");
    assert_eq!(gr.digit(c, &a, 1).unwrap(), Some(FqE::W(0)), "75/5 = 15 ≡ 0");
    let u = gr.of_integer(c, &b(7)).unwrap();
    assert_eq!(gr.digit(c, &u, 1).unwrap(), None);
    assert_eq!(
        gr.rational(c, &b(1), &b(2)).unwrap(),
        gr.of_integer(c, &b(63)).unwrap(),
        "1/2 ≡ 63 (mod 125)"
    );
    assert!(gr.rational(c, &b(1), &b(10)).is_err());
}

#[test]
fn frobenius_is_the_lifted_p_power_map() {
    let c = &mut ctx();
    // F_9 = F_3[β]/(β² + 1), GR(3⁴, 2): σ(t) = −t exactly (t³ = −t and (−t)² + 1 = 0).
    let (prime, f) = field(c, 3, &[1, 0, 1]);
    let gr = Gr::new(c, &prime, &f, 4, &[b(1), b(0), b(1)]).unwrap();
    let frob = gr.frobenius(c).unwrap();
    let t = gr.generator(c).unwrap();
    let image = frob.apply(c, &gr, &t, 1).unwrap();
    assert_eq!(image, gr.neg(c, &t).unwrap(), "σ(t) = −t");
    // F_343 = F_7[β]/(β³ − 2) (2 is not a cube mod 7), GR(7⁵, 3): σ(t) = ζt with ζ³ = 1, ζ ≠ 1.
    let (prime, f) = field(c, 7, &[5, 0, 0, 1]);
    let modulus = 7i64.pow(5);
    let gr = Gr::new(c, &prime, &f, 5, &[b(modulus - 2), b(0), b(0), b(1)]).unwrap();
    let frob = gr.frobenius(c).unwrap();
    let t = gr.generator(c).unwrap();
    let s = frob.apply(c, &gr, &t, 1).unwrap();
    let s3 = gr.power(c, &s, 3).unwrap();
    assert_eq!(s3, gr.of_integer(c, &b(2)).unwrap(), "σ(t)³ = 2");
    assert_ne!(s, t, "σ ≠ 1");
    let t7 = gr.power(c, &t, 7).unwrap();
    let d = gr.sub(c, &s, &t7).unwrap();
    assert!(!gr.is_unit(&d), "σ(t) ≡ t⁷ (mod 7)");
    // A ring map: σ(ab) = σ(a)σ(b), σ(a + b) = σ(a) + σ(b), and σ³ = 1.
    let a = gr.from_poly(c, &[b(3), b(11), b(-5)]).unwrap();
    let bb = gr.from_poly(c, &[b(-8), b(2), b(40)]).unwrap();
    let ab = gr.mul(c, &a, &bb).unwrap();
    let sa = frob.apply(c, &gr, &a, 1).unwrap();
    let sb = frob.apply(c, &gr, &bb, 1).unwrap();
    assert_eq!(frob.apply(c, &gr, &ab, 1).unwrap(), gr.mul(c, &sa, &sb).unwrap());
    let sum = gr.add(c, &a, &bb).unwrap();
    assert_eq!(frob.apply(c, &gr, &sum, 1).unwrap(), gr.add(c, &sa, &sb).unwrap());
    let s2 = frob.apply(c, &gr, &a, 2).unwrap();
    assert_eq!(frob.apply(c, &gr, &s2, 1).unwrap(), a, "σ³ = 1");
    assert_eq!(frob.apply(c, &gr, &a, 3).unwrap(), a);
}
