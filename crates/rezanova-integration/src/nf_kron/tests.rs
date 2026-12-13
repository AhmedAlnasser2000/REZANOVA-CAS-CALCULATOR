// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::algebraic::AlgebraicTower;
use crate::execution::Limits;
use crate::integer::ipow;
use crate::poly::PolyRing;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 50,
        allocation: 1 << 50,
    })
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.0 >> 16
    }
    /// A signed integer of up to `bits` bits, sometimes at a byte boundary (±(2^8k − 1), ±2^8k).
    fn integer(&mut self, c: &mut Ctx, bits: u64) -> BigInt {
        let kind = self.next() % 6;
        let k = 8 * (1 + self.next() % (bits / 8).max(1));
        let mut x = match kind {
            0 => {
                let power = ipow(c, &BigInt::from(2), k).unwrap();
                isub(c, &power, &BigInt::ONE).unwrap()
            }
            1 => ipow(c, &BigInt::from(2), k).unwrap(),
            2 => BigInt::ZERO,
            _ => {
                let mut x = BigInt::ZERO;
                for _ in 0..bits.div_ceil(32) {
                    x = imul(c, &x, &BigInt::from(1u64 << 32)).unwrap();
                    x = iadd(c, &x, &BigInt::from(self.next() & 0xffff_ffff)).unwrap();
                }
                x
            }
        };
        if self.next() & 1 == 1 {
            x = -&x;
        }
        x
    }
    fn rational(&mut self, c: &mut Ctx, bits: u64) -> Rational {
        let n = self.integer(c, bits);
        let d = BigInt::from(1 + self.next() % 1000);
        Rational::new(c, &n, &d).unwrap()
    }
}

fn base(q: Rational) -> Alg<Rational> {
    Alg::Base(q)
}

/// Q(α) for a monic m with rational coefficients (so M = c·m is not monic).
fn field(c: &mut Ctx, m: &[Rational]) -> AlgebraicTower<RationalField> {
    let mut t = AlgebraicTower::new(RationalField);
    if m.len() > 1 {
        let relation = t
            .ring(0, "t")
            .unwrap()
            .make(c, m.iter().cloned().map(base).collect())
            .unwrap();
        t.extend(c, "t", relation).unwrap();
    }
    t
}

fn random_poly(
    c: &mut Ctx,
    rng: &mut Rng,
    k: &AlgebraicField<'_, RationalField>,
    len: usize,
    bits: u64,
) -> Poly<Alg<Rational>> {
    let below = k.tower.ring(0, "t").unwrap();
    let d = k.degree().unwrap();
    let mut cs = Vec::new();
    for _ in 0..len {
        let qs: Vec<_> = (0..d).map(|_| base(rng.rational(c, bits))).collect();
        cs.push(if k.h == 0 {
            qs.into_iter().next().unwrap()
        } else {
            let p = below.make(c, qs).unwrap();
            k.make(c, p).unwrap()
        });
    }
    k.tower.ring(k.h, "x").unwrap().make(c, cs).unwrap()
}

fn agrees(c: &mut Ctx, rng: &mut Rng, t: &AlgebraicTower<RationalField>, cases: usize, len: usize, bits: u64) {
    let k = t.top();
    let r: PolyRing<_> = t.ring(k.h, "x").unwrap();
    for _ in 0..cases {
        let la = 1 + rng.next() as usize % len;
        let lb = 1 + rng.next() as usize % len;
        let a = random_poly(c, rng, &k, la, bits);
        let b = random_poly(c, rng, &k, lb, bits);
        let schoolbook = r.mul(c, &a, &b).unwrap();
        assert_eq!(multiply(c, &k, &a, &b).unwrap(), schoolbook);
        assert!(is_product(c, &k, &a, &b, &schoolbook).unwrap());
        if !schoolbook.is_zero() {
            let one = r.one();
            let off = r.add(c, &schoolbook, &one).unwrap();
            assert!(!is_product(c, &k, &a, &b, &off).unwrap());
        }
    }
}

#[test]
fn kronecker_products_equal_schoolbook_over_q() {
    let c = &mut ctx();
    let mut rng = Rng(7);
    let t = field(c, &[]);
    agrees(c, &mut rng, &t, 40, 9, 96);
}

#[test]
fn kronecker_products_equal_schoolbook_over_a_monic_integral_field() {
    let c = &mut ctx();
    let mut rng = Rng(11);
    let q = |n: i64| Rational::integer(BigInt::from(n));
    let t = field(c, &[q(-2), q(0), q(1)]);
    agrees(c, &mut rng, &t, 40, 7, 80);
}

#[test]
fn kronecker_products_equal_schoolbook_over_a_field_with_rational_relation() {
    let c = &mut ctx();
    let mut rng = Rng(13);
    // t⁵ − (3/2)t + 5/7: irreducible (Eisenstein at 5 after scaling), M = 14t⁵ − 21t + 10 is not monic.
    let m = [
        Rational::new(c, &BigInt::from(5), &BigInt::from(7)).unwrap(),
        Rational::new(c, &BigInt::from(-3), &BigInt::from(2)).unwrap(),
        Rational::zero(),
        Rational::zero(),
        Rational::zero(),
        Rational::one(),
    ];
    let t = field(c, &m);
    agrees(c, &mut rng, &t, 30, 6, 72);
}

#[test]
fn zero_and_degree_mismatch() {
    let c = &mut ctx();
    let t = field(c, &[]);
    let k = t.top();
    let r = t.ring(0, "x").unwrap();
    let x = r.x(c).unwrap();
    assert_eq!(multiply(c, &k, &r.zero(), &x).unwrap(), r.zero());
    assert!(is_product(c, &k, &r.zero(), &x, &r.zero()).unwrap());
    assert!(!is_product(c, &k, &x, &x, &x).unwrap());
}
