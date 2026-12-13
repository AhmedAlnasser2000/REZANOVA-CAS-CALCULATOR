// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::field::RationalField;
use crate::rational::Rational;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn qx() -> PolyRing<RationalField> {
    PolyRing::new(RationalField, "x").unwrap()
}

fn p(c: &mut Ctx, r: &PolyRing<RationalField>, v: &[i64]) -> Poly<Rational> {
    let cs = v.iter().map(|&n| Rational::integer(BigInt::from(n))).collect();
    r.make(c, cs).unwrap()
}

/// A deterministic generator with the TypeScript tests' linear congruential step.
struct Lcg(u32);
impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0
    }
    fn poly(&mut self, c: &mut Ctx, r: &PolyRing<RationalField>, max_degree: u32) -> Poly<Rational> {
        let d = self.next() % (max_degree + 1);
        let v: Vec<i64> = (0..=d).map(|_| i64::from(self.next() % 11) - 5).collect();
        p(c, r, &v)
    }
}

#[test]
fn make_trims_and_degrees() {
    let (c, r) = (&mut ctx(), qx());
    assert_eq!(p(c, &r, &[0, 0]).degree(), -1);
    assert_eq!(p(c, &r, &[1, 2, 0]).degree(), 1);
    assert!(r.leading(&r.zero()).is_err());
    assert!(PolyRing::new(RationalField, "1x").is_err());
}

#[test]
fn ring_operations() {
    let (c, r) = (&mut ctx(), qx());
    let a = p(c, &r, &[1, 1]);
    let sq = r.power(c, &a, 2).unwrap();
    assert_eq!(sq, p(c, &r, &[1, 2, 1]));
    assert_eq!(r.derivative(c, &sq).unwrap(), p(c, &r, &[2, 2]));
    let three = Rational::integer(BigInt::from(3));
    assert_eq!(r.evaluate(c, &sq, &three).unwrap(), Rational::integer(BigInt::from(16)));
    let neg = r.neg(c, &a).unwrap();
    assert!(r.add(c, &a, &neg).unwrap().is_zero());
}

#[test]
fn division_identity_on_seeded_families() {
    let (c, r) = (&mut ctx(), qx());
    let mut g = Lcg(271_828);
    for _ in 0..200 {
        let a = g.poly(c, &r, 7);
        let b = g.poly(c, &r, 4);
        if b.is_zero() {
            continue;
        }
        let d = divide(c, &r, &a, &b).unwrap();
        assert!(d.remainder.degree() < b.degree());
        let qb = r.mul(c, &d.quotient, &b).unwrap();
        assert_eq!(r.add(c, &qb, &d.remainder).unwrap(), a);
    }
}

#[test]
fn extended_gcd_is_monic_and_minimal() {
    let (c, r) = (&mut ctx(), qx());
    let mut g = Lcg(314_159);
    for _ in 0..150 {
        let common = g.poly(c, &r, 2);
        let x = g.poly(c, &r, 4);
        let y = g.poly(c, &r, 4);
        let a = r.mul(c, &x, &common).unwrap();
        let b = r.mul(c, &y, &common).unwrap();
        let e = extended_gcd(c, &r, &a, &b).unwrap();
        let sa = r.mul(c, &e.s, &a).unwrap();
        let tb = r.mul(c, &e.t, &b).unwrap();
        assert_eq!(r.add(c, &sa, &tb).unwrap(), e.gcd);
        assert_eq!(e.gcd, gcd(c, &r, &a, &b).unwrap());
        if e.gcd.is_zero() {
            assert!(a.is_zero() && b.is_zero());
            continue;
        }
        assert_eq!(r.leading(&e.gcd).unwrap(), Rational::one());
        assert!(divide(c, &r, &a, &e.gcd).unwrap().remainder.is_zero());
        assert!(divide(c, &r, &b, &e.gcd).unwrap().remainder.is_zero());
        // Minimality: deg s < deg(b/g) and deg t < deg(a/g) when both quotients are non-constant.
        if a.degree() > e.gcd.degree() && b.degree() > e.gcd.degree() {
            assert!(e.s.degree() < b.degree() - e.gcd.degree());
            assert!(e.t.degree() < a.degree() - e.gcd.degree());
        }
    }
}

#[test]
fn pseudo_and_monic_division() {
    let (c, r) = (&mut ctx(), qx());
    let a = p(c, &r, &[1, 0, 3, 2]);
    let b = p(c, &r, &[1, 2]);
    let pd = pseudo_divide(c, &r, &a, &b).unwrap();
    assert_eq!(pd.exponent, 3);
    assert_eq!(pd.multiplier, Rational::integer(BigInt::from(8)));
    let lhs = r.scale(c, &a, &pd.multiplier).unwrap();
    let qb = r.mul(c, &pd.quotient, &b).unwrap();
    assert_eq!(r.add(c, &qb, &pd.remainder).unwrap(), lhs);
    let m = p(c, &r, &[-1, 0, 1]);
    let md = monic_divide(c, &r, &a, &m).unwrap();
    let qm = r.mul(c, &md.quotient, &m).unwrap();
    assert_eq!(r.add(c, &qm, &md.remainder).unwrap(), a);
    assert_eq!(monic_divide(c, &r, &a, &b).unwrap_err().code, Code::InvalidInput);
}

#[test]
fn polynomial_domain_exact_division() {
    let c = &mut ctx();
    let inner = qx();
    let outer = PolyRing::new(inner.clone(), "t").unwrap();
    let x1 = p(c, &inner, &[1, 1]);
    let a = outer.make(c, vec![x1.clone(), inner.one()]).unwrap();
    let sq = outer.mul(c, &a, &a).unwrap();
    assert_eq!(outer.exact_divide(c, &sq, &a).unwrap(), a);
    let t = outer.x(c).unwrap();
    let t1 = outer.add(c, &t, &outer.one()).unwrap();
    assert_eq!(
        outer.exact_divide(c, &sq, &t1).unwrap_err().code,
        Code::NonexactDivision
    );
}
