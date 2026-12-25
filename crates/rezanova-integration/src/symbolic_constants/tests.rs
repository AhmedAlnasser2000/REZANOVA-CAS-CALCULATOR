// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use alloc::vec;

use super::*;
use crate::alg_conditions::{ConditionKind, conditions, construction_sources};
use crate::alg_derivative::{differentiate, verify_derivative};
use crate::alg_factor::check_level;
use crate::algebraic::{AlgebraicTower, Irreducibility};
use crate::coefficients::{TowerSystem, descend_flat_evidence, verify_flat_descent};
use crate::execution::Limits;
use crate::field::RationalField;
use crate::linear::{Outcome, solve_linear_system};
use crate::multivariate::Term;
use crate::nf_present::{present, square_free};
use crate::nf_prime::Primes;
use crate::proof::alg_wire as w;
use crate::proof::tree::{self, TREE_BOUNDS};
use crate::zmv::ZRing;

/// The proof kind the round trips are encoded under (any kind will do).
const KIND: u64 = 0x9A01;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn replay() -> Ctx {
    let mut c = ctx();
    c.forbid_producers();
    c
}

/// A seeded generator (xorshift64*), so every run sees the same elements.
struct Seeded(u64);

impl Seeded {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// Terms (coefficient, exponents listed by symbol, c₁ first) as a polynomial of Z[c].
fn zpoly(c: &mut Ctx, k: usize, terms: &[(i64, Vec<u64>)]) -> ZPoly {
    let terms = terms
        .iter()
        .map(|(a, e)| Term {
            powers: e.iter().rev().copied().collect(),
            coefficient: BigInt::from(*a),
        })
        .collect();
    ZRing::new(k).make(c, terms).unwrap()
}

/// The element num/den, terms as in [`zpoly`].
fn value(c: &mut Ctx, f: &SymbolicConstants, num: &[(i64, Vec<u64>)], den: &[(i64, Vec<u64>)]) -> Element {
    let k = f.symbols();
    let (n, d) = (zpoly(c, k, num), zpoly(c, k, den));
    f.tower().make(c, k, n, d).unwrap()
}

/// A random polynomial of Z[c]: one to three terms, exponents up to two, coefficients in ±1…±3.
fn random_terms(f: &SymbolicConstants, rng: &mut Seeded) -> Vec<(i64, Vec<u64>)> {
    let count = 1 + rng.below(3);
    (0..count)
        .map(|_| {
            let a = 1 + rng.below(3) as i64;
            let a = if rng.below(2) == 0 { a } else { -a };
            (a, (0..f.symbols()).map(|_| rng.below(3)).collect())
        })
        .collect()
}

/// A random element of Q(c) (its denominator nonzero).
fn random(c: &mut Ctx, f: &SymbolicConstants, rng: &mut Seeded) -> Element {
    loop {
        let (n, d) = (random_terms(f, rng), random_terms(f, rng));
        if !zpoly(c, f.symbols(), &d).is_zero() {
            return value(c, f, &n, &d);
        }
    }
}

fn int(c: &mut Ctx, f: &SymbolicConstants, n: i64) -> Element {
    f.of_integer(c, &BigInt::from(n)).unwrap()
}

/// The polynomial Σ cs[i]·zⁱ over Q(c).
fn zpol(c: &mut Ctx, f: &SymbolicConstants, cs: Vec<Element>) -> Poly<Element> {
    PolyRing::new(f.clone(), "z").unwrap().make(c, cs).unwrap()
}

/// A tower over Q(c) with one level from `relation` (lowest coefficient first), admitted by the base's evidence.
fn tower(c: &mut Ctx, f: &SymbolicConstants, relation: &[Element]) -> AlgebraicTower<SymbolicConstants> {
    let mut t = AlgebraicTower::new(f.clone());
    let cs = relation.iter().cloned().map(Alg::Base).collect();
    let relation = t.ring(0, "y").unwrap().make(c, cs).unwrap();
    t.extend(c, "y", relation).unwrap();
    t
}

#[test]
fn field_laws_hold_on_seeded_random_elements() {
    let c = &mut ctx();
    let f = SymbolicConstants::new(2).unwrap();
    let mut rng = Seeded(0x9A61_0001);
    for _ in 0..25 {
        let (a, b, d) = (
            random(c, &f, &mut rng),
            random(c, &f, &mut rng),
            random(c, &f, &mut rng),
        );
        let ab = f.add(c, &a, &b).unwrap();
        let bd = f.add(c, &b, &d).unwrap();
        assert_eq!(f.add(c, &ab, &d).unwrap(), f.add(c, &a, &bd).unwrap());
        assert_eq!(ab, f.add(c, &b, &a).unwrap());
        let ab = f.mul(c, &a, &b).unwrap();
        let bd = f.mul(c, &b, &d).unwrap();
        assert_eq!(f.mul(c, &ab, &d).unwrap(), f.mul(c, &a, &bd).unwrap());
        assert_eq!(ab, f.mul(c, &b, &a).unwrap());
        // a·(b + d) = a·b + a·d.
        let sum = f.add(c, &b, &d).unwrap();
        let ad = f.mul(c, &a, &d).unwrap();
        assert_eq!(f.mul(c, &a, &sum).unwrap(), f.add(c, &ab, &ad).unwrap());
        // Inverses and exact division.
        let minus = f.neg(c, &a).unwrap();
        assert!(f.is_zero(&f.add(c, &a, &minus).unwrap()));
        let minus_b = f.neg(c, &b).unwrap();
        assert_eq!(f.sub(c, &a, &b).unwrap(), f.add(c, &a, &minus_b).unwrap());
        if !f.is_zero(&b) {
            let inverse = f.inverse(c, &b).unwrap();
            assert_eq!(f.mul(c, &b, &inverse).unwrap(), f.one());
            assert_eq!(f.exact_divide(c, &ab, &b).unwrap(), a);
        }
        for v in [&a, &b, &d, &ab, &sum, &minus] {
            f.check(c, v).unwrap();
        }
    }
    assert_eq!(f.inverse(c, &f.zero()).unwrap_err().code, Code::DivisionByZero);
}

#[test]
fn equality_is_canonical() {
    let c = &mut ctx();
    let f = SymbolicConstants::new(2).unwrap();
    let (c1, c2) = (f.symbol(c, 0).unwrap(), f.symbol(c, 1).unwrap());
    // (c₁² − c₂²)/(c₁ − c₂) = c₁ + c₂.
    let (s1, s2) = (f.mul(c, &c1, &c1).unwrap(), f.mul(c, &c2, &c2).unwrap());
    let top = f.sub(c, &s1, &s2).unwrap();
    let bottom = f.sub(c, &c1, &c2).unwrap();
    assert_eq!(f.exact_divide(c, &top, &bottom).unwrap(), f.add(c, &c1, &c2).unwrap());
    // 2c₁/(4c₁) = 1/2.
    let (two, four) = (int(c, &f, 2), int(c, &f, 4));
    let (a, b) = (f.mul(c, &two, &c1).unwrap(), f.mul(c, &four, &c1).unwrap());
    let half = Rational::new(c, &BigInt::ONE, &BigInt::from(2)).unwrap();
    let half = f.rational(c, &half).unwrap();
    assert_eq!(f.exact_divide(c, &a, &b).unwrap(), half);
    // 1/(−c₁) keeps its sign in the numerator: the denominator's leading coefficient is positive.
    let minus = f.neg(c, &c1).unwrap();
    let inverse = f.inverse(c, &minus).unwrap();
    assert_eq!(inverse, value(c, &f, &[(-1, vec![0, 0])], &[(1, vec![1, 0])]));
    assert!(!inverse.den.leading().is_negative());
    // The symbols' coordinates: c₁ innermost, so Q(c₁) embeds into Q(c₁, c₂) by a zero exponent in front.
    assert_eq!(c1.num.terms()[0].powers, vec![0, 1]);
    let one = SymbolicConstants::new(1).unwrap();
    let small = one.symbol(c, 0).unwrap();
    assert_eq!(f.tower().embed(c, 1, 2, &small).unwrap(), c1);
    // An unreduced fraction and an element of another arity are refused.
    let unreduced = Element {
        num: zpoly(c, 2, &[(2, vec![1, 0])]),
        den: zpoly(c, 2, &[(2, vec![1, 0])]),
    };
    assert!(f.check(c, &unreduced).is_err());
    assert!(f.check(c, &small).is_err());
    assert_eq!(f.add(c, &c1, &small).unwrap_err().code, Code::DomainMismatch);
    assert_eq!(f.inverse(c, &small).unwrap_err().code, Code::DomainMismatch);
    assert!(f.symbol(c, 2).is_err());
    assert!(SymbolicConstants::new(0).is_err());
}

#[test]
fn a_square_root_of_a_constant_is_irreducible_and_a_square_is_not() {
    let c = &mut ctx();
    let f = SymbolicConstants::new(1).unwrap();
    let ring = PolyRing::new(f.clone(), "y").unwrap();
    let k = f.symbol(c, 0).unwrap();
    let (zero, one) = (f.zero(), f.one());
    let minus_k = f.neg(c, &k).unwrap();
    let root = zpol(c, &f, vec![minus_k.clone(), zero.clone(), one.clone()]);
    let evidence = f
        .prove_irreducible(c, &ring, &root)
        .unwrap()
        .expect("y² − c is irreducible");
    // y² − c² = (y − c)(y + c).
    let square = f.mul(c, &k, &k).unwrap();
    let minus_square = f.neg(c, &square).unwrap();
    let split = zpol(c, &f, vec![minus_square, zero.clone(), one.clone()]);
    assert!(f.prove_irreducible(c, &ring, &split).unwrap().is_none());
    let factored = f.base_factor(c, &ring, &split).unwrap();
    let (unit, mut factors) = f.base_factors(c, &ring, &factored).unwrap();
    factors.sort_by(|a, b| a.0.coefficients().cmp(b.0.coefficients()));
    let mut expected = vec![
        (zpol(c, &f, vec![minus_k.clone(), one.clone()]), 1),
        (zpol(c, &f, vec![k.clone(), one.clone()]), 1),
    ];
    expected.sort_by(|a, b| a.0.coefficients().cmp(b.0.coefficients()));
    assert_eq!((unit, factors), (one.clone(), expected));
    // Both certificates check without producers; neither proves what it does not.
    let r = &mut replay();
    f.verify_irreducible(r, &ring, &root, &evidence).unwrap();
    f.verify_base(r, &ring, &split, &factored).unwrap();
    let two_k = f.add(c, &k, &k).unwrap();
    let minus_two_k = f.neg(c, &two_k).unwrap();
    let other = zpol(c, &f, vec![minus_two_k, zero.clone(), one.clone()]);
    assert!(f.verify_irreducible(r, &ring, &other, &evidence).is_err());
    assert!(f.verify_irreducible(r, &ring, &split, &factored).is_err());
    let mut bad = evidence.clone();
    bad.unit = int(c, &f, 2);
    assert!(f.verify_irreducible(r, &ring, &root, &bad).is_err());
    let mut bad = evidence.clone();
    bad.factors[0].1 = 2;
    assert!(f.verify_irreducible(r, &ring, &root, &bad).is_err());
    // The tower admits the irreducible relation only.
    let mut t = AlgebraicTower::new(f.clone());
    let cs = split.coefficients().iter().cloned().map(Alg::Base).collect();
    let relation = t.ring(0, "y").unwrap().make(c, cs).unwrap();
    assert_eq!(t.extend(c, "y", relation).unwrap_err().code, Code::InvalidInput);
    let t = tower(c, &f, root.coefficients());
    t.verify(r).unwrap();
}

#[test]
fn arithmetic_in_q_c_adjoined_a_root_of_c() {
    let c = &mut ctx();
    let f = SymbolicConstants::new(1).unwrap();
    let k = f.symbol(c, 0).unwrap();
    let minus_k = f.neg(c, &k).unwrap();
    let t = tower(c, &f, &[minus_k, f.zero(), f.one()]);
    let q = t.top();
    let y = q.generator(c).unwrap();
    let kk = q.base(c, k.clone()).unwrap();
    assert_eq!(q.mul(c, &y, &y).unwrap(), kk);
    // 1/(1 + √c) = (1 − √c)/(1 − c).
    let one_plus = q.add(c, &q.one(), &y).unwrap();
    let inverse = q.inverse(c, &one_plus).unwrap();
    assert_eq!(q.mul(c, &inverse, &one_plus).unwrap(), q.one());
    let one_minus = q.sub(c, &q.one(), &y).unwrap();
    let scale = f.sub(c, &f.one(), &k).unwrap();
    let scale = f.inverse(c, &scale).unwrap();
    let scale = q.base(c, scale).unwrap();
    assert_eq!(inverse, q.mul(c, &one_minus, &scale).unwrap());
    // Coordinates over Q(c) and back.
    let coordinates = q.coordinates(c, &inverse).unwrap();
    assert_eq!(coordinates.len(), 2);
    assert_eq!(q.native(c, &coordinates).unwrap(), inverse);
    // Distributivity on (c + √c)·(1/(1 + √c) + √c).
    let a = q.add(c, &kk, &y).unwrap();
    let sum = q.add(c, &inverse, &y).unwrap();
    let left = q.mul(c, &a, &sum).unwrap();
    let (x1, x2) = (q.mul(c, &a, &inverse).unwrap(), q.mul(c, &a, &y).unwrap());
    assert_eq!(left, q.add(c, &x1, &x2).unwrap());
    // The constants differentiate to zero, √c included (its relation's coefficients are constants).
    let d = differentiate(c, &t, 1, &left).unwrap();
    assert!(q.is_zero(&d.value));
    verify_derivative(&mut replay(), &t, 1, &left, &d).unwrap();
    // Over two constants: 1/(y + c₂) = (y − c₂)/(c₁c₂ − c₂²) with y² = c₁c₂.
    let f = SymbolicConstants::new(2).unwrap();
    let (c1, c2) = (f.symbol(c, 0).unwrap(), f.symbol(c, 1).unwrap());
    let product = f.mul(c, &c1, &c2).unwrap();
    let minus = f.neg(c, &product).unwrap();
    let t = tower(c, &f, &[minus, f.zero(), f.one()]);
    let q = t.top();
    let y = q.generator(c).unwrap();
    let b2 = q.base(c, c2.clone()).unwrap();
    let shifted = q.add(c, &y, &b2).unwrap();
    let inverse = q.inverse(c, &shifted).unwrap();
    let square = f.mul(c, &c2, &c2).unwrap();
    let norm = f.sub(c, &product, &square).unwrap();
    let norm = q.base(c, norm).unwrap();
    let numerator = q.sub(c, &y, &b2).unwrap();
    assert_eq!(inverse, q.exact_divide(c, &numerator, &norm).unwrap());
}

#[test]
fn conditions_and_presentations_over_constants() {
    let c = &mut ctx();
    let f = SymbolicConstants::new(2).unwrap();
    let (c1, c2) = (f.symbol(c, 0).unwrap(), f.symbol(c, 1).unwrap());
    // The denominator of (c₁ + 1)/(2c₁c₂) is c₁c₂; that of (c₁ + c₂)/3 is 1.
    let v = value(c, &f, &[(1, vec![1, 0]), (1, vec![0, 0])], &[(2, vec![1, 1])]);
    let product = f.mul(c, &c1, &c2).unwrap();
    assert_eq!(f.denominator(c, &v).unwrap(), Some(product));
    let w = value(c, &f, &[(1, vec![1, 0]), (1, vec![0, 1])], &[(3, vec![0, 0])]);
    assert_eq!(f.denominator(c, &w).unwrap(), Some(f.one()));
    // 1/(c₁ − c₂) has the denominator c₂ − c₁: c₂ is the outer variable, so its sign leads.
    let gap = f.sub(c, &c1, &c2).unwrap();
    let flipped = f.sub(c, &c2, &c1).unwrap();
    let inverse = f.inverse(c, &gap).unwrap();
    assert_eq!(f.denominator(c, &inverse).unwrap(), Some(flipped));
    // y² − 1/(c₁ + c₂): its constant coefficient's denominator is the first condition.
    let sum = f.add(c, &c1, &c2).unwrap();
    let coefficient = f.inverse(c, &sum).unwrap();
    let coefficient = f.neg(c, &coefficient).unwrap();
    let t = tower(c, &f, &[coefficient, f.zero(), f.one()]);
    let sources = construction_sources(c, &t, 1).unwrap();
    let found = conditions(c, &t, 1, &sources).unwrap();
    assert_eq!(
        (found[0].kind, found[0].path.as_str(), &found[0].value),
        (
            ConditionKind::Denominator,
            "construction.1.coefficient.0",
            &t.top().base(c, sum).unwrap()
        )
    );
    // Presentations: one generator, so θ = y and χ its relation, admitted by construction. With two constants in the
    // relation its base evidence is the line route's, which replays without producers since its rank witness (9A
    // G2a), as the bivariate route's with one constant does.
    let p = present(c, &t, 1).unwrap();
    assert_eq!(p.seeds, 1);
    assert_eq!(p.field.level(1).unwrap().modulus, t.level(1).unwrap().modulus);
    p.field.verify_with(&mut replay(), &mut check_level).unwrap();
    let minus = f.neg(c, &c1).unwrap();
    let one_constant = tower(c, &f, &[minus, f.zero(), f.one()]);
    let p = present(c, &one_constant, 1).unwrap();
    p.field.verify_with(&mut replay(), &mut check_level).unwrap();
}

#[test]
fn factorizations_over_two_constants() {
    let c = &mut ctx();
    let f = SymbolicConstants::new(2).unwrap();
    let (c1, c2) = (f.symbol(c, 0).unwrap(), f.symbol(c, 1).unwrap());
    let one = f.one();
    let r = PolyRing::new(f.clone(), "z").unwrap();
    let (m1, m2) = (f.neg(c, &c1).unwrap(), f.neg(c, &c2).unwrap());
    let a = zpol(c, &f, vec![m1, one.clone()]);
    let b = zpol(c, &f, vec![m2, one.clone()]);
    // 3/(c₁ + c₂)·(z − c₁)(z − c₂)².
    let sum = f.add(c, &c1, &c2).unwrap();
    let three = int(c, &f, 3);
    let unit = f.exact_divide(c, &three, &sum).unwrap();
    let p = r.mul(c, &a, &b).unwrap();
    let p = r.mul(c, &p, &b).unwrap();
    let p = r.scale(c, &p, &unit).unwrap();
    let found = factor_flat_polynomial(c, 2, p.coefficients()).unwrap().unwrap();
    assert_eq!(found.unit, unit);
    let mut factors = found.factors.clone();
    factors.sort_by_key(|(_, m)| *m);
    assert_eq!(
        factors,
        vec![(a.coefficients().to_vec(), 1), (b.coefficients().to_vec(), 2)]
    );
    // z² − c₁/c₂ is irreducible; z² − c₁²c₂² = (z − c₁c₂)(z + c₁c₂).
    let ratio = f.exact_divide(c, &c1, &c2).unwrap();
    let minus_ratio = f.neg(c, &ratio).unwrap();
    let irreducible = zpol(c, &f, vec![minus_ratio, f.zero(), one.clone()]);
    let single = factor_flat_polynomial(c, 2, irreducible.coefficients())
        .unwrap()
        .unwrap();
    assert_eq!(single.factors, vec![(irreducible.coefficients().to_vec(), 1)]);
    let product = f.mul(c, &c1, &c2).unwrap();
    let square = f.mul(c, &product, &product).unwrap();
    let minus_square = f.neg(c, &square).unwrap();
    let split = zpol(c, &f, vec![minus_square, f.zero(), one.clone()]);
    let two = factor_flat_polynomial(c, 2, split.coefficients()).unwrap().unwrap();
    assert_eq!(two.factors.len(), 2);
    // The certificates check with every producer refused (the line route's with its rank witness since 9A G2a), and
    // tampering is refused.
    verify_flat_factorization(&mut replay(), 2, p.coefficients(), &found).unwrap();
    verify_flat_factorization(&mut replay(), 2, irreducible.coefficients(), &single).unwrap();
    verify_flat_factorization(&mut replay(), 2, split.coefficients(), &two).unwrap();
    let mut bad = found.clone();
    bad.factors.swap(0, 1);
    assert!(verify_flat_factorization(c, 2, p.coefficients(), &bad).is_err());
    let mut bad = found.clone();
    bad.unit = one.clone();
    assert!(verify_flat_factorization(c, 2, p.coefficients(), &bad).is_err());
    assert!(verify_flat_factorization(c, 2, split.coefficients(), &single).is_err());
    // z² − c₁/(c₁ + 1) is irreducible, with a certificate replayed without producers.
    let shifted = f.add(c, &c1, &one).unwrap();
    let ratio = f.exact_divide(c, &c1, &shifted).unwrap();
    let minus_ratio = f.neg(c, &ratio).unwrap();
    let lone = zpol(c, &f, vec![minus_ratio, f.zero(), one.clone()]);
    let lone_found = factor_flat_polynomial(c, 2, lone.coefficients()).unwrap().unwrap();
    assert_eq!(lone_found.factors, vec![(lone.coefficients().to_vec(), 1)]);
    let rp = &mut replay();
    verify_flat_factorization(rp, 2, lone.coefficients(), &lone_found).unwrap();
    // A coefficient of another arity is refused before any work.
    let small = SymbolicConstants::new(1).unwrap().symbol(c, 0).unwrap();
    let mixed = [small, one];
    assert_eq!(
        factor_flat_polynomial(c, 2, &mixed).unwrap_err().code,
        Code::DomainMismatch
    );
    assert!(verify_flat_factorization(rp, 2, &mixed, &lone_found).is_err());
}

#[test]
fn rational_coordinates_by_descent() {
    let c = &mut ctx();
    let f = SymbolicConstants::new(2).unwrap();
    let (c1, c2) = (f.symbol(c, 0).unwrap(), f.symbol(c, 1).unwrap());
    let q = |n: i64| Rational::integer(BigInt::from(n));
    // q₁·c₁/(c₁ + c₂) + q₂·c₂/(c₁ + c₂) = 1: (1, 1).
    let sum = f.add(c, &c1, &c2).unwrap();
    let (a, b) = (
        f.exact_divide(c, &c1, &sum).unwrap(),
        f.exact_divide(c, &c2, &sum).unwrap(),
    );
    let system = TowerSystem {
        columns: 2,
        matrix: vec![vec![a, b]],
        rhs: vec![f.one()],
    };
    let descended = descend_flat_evidence(c, 2, &system).unwrap();
    let solution = solve_linear_system(c, &RationalField, &descended.system).unwrap();
    assert_eq!(
        solution.outcome,
        Outcome::Consistent {
            particular: vec![q(1), q(1)],
            nullspace: vec![]
        }
    );
    // q₁ + q₂·c₁c₂ = 2 + 3c₁c₂: (2, 3); q·c₁ = 1 has no rational solution.
    let product = f.mul(c, &c1, &c2).unwrap();
    let rhs = value(c, &f, &[(2, vec![0, 0]), (3, vec![1, 1])], &[(1, vec![0, 0])]);
    let second = TowerSystem {
        columns: 2,
        matrix: vec![vec![f.one(), product]],
        rhs: vec![rhs],
    };
    let d2 = descend_flat_evidence(c, 2, &second).unwrap();
    let s2 = solve_linear_system(c, &RationalField, &d2.system).unwrap();
    assert_eq!(
        s2.outcome,
        Outcome::Consistent {
            particular: vec![q(2), q(3)],
            nullspace: vec![]
        }
    );
    let none = TowerSystem {
        columns: 1,
        matrix: vec![vec![c1.clone()]],
        rhs: vec![f.one()],
    };
    let d3 = descend_flat_evidence(c, 2, &none).unwrap();
    assert!(matches!(
        solve_linear_system(c, &RationalField, &d3.system).unwrap().outcome,
        Outcome::Inconsistent { .. }
    ));
    // The descents check without producers; tampered ones and entries of another arity are refused.
    let r = &mut replay();
    verify_flat_descent(r, 2, &system, &descended).unwrap();
    verify_flat_descent(r, 2, &second, &d2).unwrap();
    let mut bad = descended.clone();
    bad.rows[0].cleared[0] = bad.rows[0].cleared[1].clone();
    assert!(verify_flat_descent(r, 2, &system, &bad).is_err());
    let mut bad = descended.clone();
    bad.system.rhs[0] = q(5);
    assert!(verify_flat_descent(r, 2, &system, &bad).is_err());
    let small = SymbolicConstants::new(1).unwrap().symbol(c, 0).unwrap();
    let mixed = TowerSystem {
        columns: 1,
        matrix: vec![vec![small]],
        rhs: vec![f.one()],
    };
    assert_eq!(
        descend_flat_evidence(c, 2, &mixed).unwrap_err().code,
        Code::DomainMismatch
    );
}

#[test]
fn residues_at_several_primes_are_homomorphic_images() {
    let c = &mut ctx();
    let f = SymbolicConstants::new(3).unwrap();
    let mut rng = Seeded(0x9A61_0002);
    let elements: Vec<Element> = (0..6).map(|_| random(c, &f, &mut rng)).collect();
    let symbols: Vec<Element> = (0..3).map(|i| f.symbol(c, i).unwrap()).collect();
    let mut primes = Primes::new();
    let mut seen = Vec::new();
    for _ in 0..3 {
        let zp = Zp::new(primes.next_prime(c).unwrap()).unwrap();
        let fp = crate::finite::PrimeField::proven(zp.prime());
        for point in 0..3 {
            let values = f.point(&zp, point);
            seen.push(values.clone());
            for (s, v) in symbols.iter().zip(&values) {
                assert_eq!(f.residue(c, s, &fp, point).unwrap(), Some(*v));
            }
            for a in &elements {
                for b in &elements {
                    let (Some(ra), Some(rb)) = (
                        f.residue(c, a, &fp, point).unwrap(),
                        f.residue(c, b, &fp, point).unwrap(),
                    ) else {
                        continue;
                    };
                    let (sum, product) = (f.add(c, a, b).unwrap(), f.mul(c, a, b).unwrap());
                    assert_eq!(f.residue(c, &sum, &fp, point).unwrap(), Some(zp.add(ra, rb)));
                    assert_eq!(f.residue(c, &product, &fp, point).unwrap(), Some(zp.mul(ra, rb)));
                }
            }
            // 1/p has no residue modulo p.
            let p = f.of_integer(c, &BigInt::from(zp.prime())).unwrap();
            let inverse = f.inverse(c, &p).unwrap();
            assert_eq!(f.residue(c, &inverse, &fp, point).unwrap(), None);
        }
    }
    // Every prime and point gives its own values.
    let count = seen.len();
    seen.sort();
    seen.dedup();
    assert_eq!(seen.len(), count);
    // Square-freeness: y² − c₁ by an image; (y − c₁)² refused by the exact GCD.
    let c1 = &symbols[0];
    let minus = f.neg(c, c1).unwrap();
    assert!(square_free(c, &f, &[minus.clone(), f.zero(), f.one()]).unwrap());
    let square = f.mul(c, c1, c1).unwrap();
    let twice = f.add(c, &minus, &minus).unwrap();
    assert!(!square_free(c, &f, &[square, twice, f.one()]).unwrap());
}

/// A tower's levels encoded, decoded and read back onto a tower over `f` without producers.
fn read_back(t: &AlgebraicTower<SymbolicConstants>, f: &SymbolicConstants) -> Res<AlgebraicTower<SymbolicConstants>> {
    let r = &mut replay();
    let bytes = tree::encode(r, KIND, &w::tower(t)?)?;
    let decoded = tree::decode(r, KIND, &bytes, TREE_BOUNDS)?;
    let mut back = AlgebraicTower::new(f.clone());
    w::read_levels(r, &mut back, &decoded)?;
    assert_eq!(tree::encode(r, KIND, &w::tower(&back)?)?, bytes);
    Ok(back)
}

#[test]
fn towers_over_constants_round_trip_through_the_wire() {
    let c = &mut ctx();
    let f = SymbolicConstants::new(1).unwrap();
    let k = f.symbol(c, 0).unwrap();
    // Q(c)(y) with y² = c/(c + 1).
    let shifted = f.add(c, &k, &f.one()).unwrap();
    let ratio = f.exact_divide(c, &k, &shifted).unwrap();
    let minus = f.neg(c, &ratio).unwrap();
    let t = tower(c, &f, &[minus, f.zero(), f.one()]);
    let back = read_back(&t, &f).unwrap();
    assert_eq!(back.levels(), t.levels());
    // A value of the extension, and the base's own nodes.
    let r = &mut replay();
    let q = t.top();
    let y = q.generator(c).unwrap();
    let base = q.base(c, k.clone()).unwrap();
    let v = q.add(c, &y, &base).unwrap();
    let node = w::alg::<SymbolicConstants>(&v);
    assert_eq!(w::read_alg(r, &back, 1, &node).unwrap(), v);
    assert_eq!(
        SymbolicConstants::read_base(&SymbolicConstants::base_node(&k)).unwrap(),
        k
    );
    let Irreducibility::Base(evidence) = &t.level(1).unwrap().irreducible else {
        panic!("a level admitted by the base's evidence");
    };
    let evidence_node = SymbolicConstants::evidence_node(evidence);
    assert_eq!(SymbolicConstants::read_evidence(r, &evidence_node).unwrap(), *evidence);
    // Over two constants: y² = 2, its values of arity two; y² = c₁ (bivariate evidence, its lifts in two variables
    // inside a field of three); y² = c₁c₂ (line evidence). Before 9A G2a only the first decoded.
    let f2 = SymbolicConstants::new(2).unwrap();
    let minus_two = int(c, &f2, -2);
    let t2 = tower(c, &f2, &[minus_two, f2.zero(), f2.one()]);
    assert_eq!(read_back(&t2, &f2).unwrap().levels(), t2.levels());
    let (d1, d2) = (f2.symbol(c, 0).unwrap(), f2.symbol(c, 1).unwrap());
    let minus_d1 = f2.neg(c, &d1).unwrap();
    let both = f2.mul(c, &d1, &d2).unwrap();
    let minus_both = f2.neg(c, &both).unwrap();
    for relation in [minus_d1, minus_both] {
        let level = tower(c, &f2, &[relation, f2.zero(), f2.one()]);
        assert_eq!(read_back(&level, &f2).unwrap().levels(), level.levels());
    }
    // Tampered: read with another number of constants; the evidence spliced onto another relation; a truncated or
    // relabeled encoding; a value that is not an element.
    assert!(read_back(&t, &f2).is_err());
    assert!(read_back(&t2, &f).is_err());
    assert!(f.read_value(r, &e::el(&f2.one())).is_err());
    assert!(f.read_value(r, &e::text("c")).is_err());
    let two = int(c, &f, 2);
    let doubled = f.mul(c, &ratio, &two).unwrap();
    let doubled = f.neg(c, &doubled).unwrap();
    let other = tower(c, &f, &[doubled, f.zero(), f.one()]);
    let level = e::list(vec![
        e::text("y"),
        w::kpoly::<SymbolicConstants>(&other.level(1).unwrap().relation),
        w::level_evidence::<SymbolicConstants>(&t.level(1).unwrap().irreducible).unwrap(),
    ]);
    let spliced = tree::encode(c, KIND, &e::list(vec![level])).unwrap();
    let spliced = tree::decode(r, KIND, &spliced, TREE_BOUNDS).unwrap();
    assert!(w::read_levels(r, &mut AlgebraicTower::new(f.clone()), &spliced).is_err());
    let bytes = tree::encode(c, KIND, &w::tower(&t).unwrap()).unwrap();
    assert!(tree::decode(r, KIND, &bytes[..bytes.len() - 1], TREE_BOUNDS).is_err());
    assert!(tree::decode(r, KIND + 1, &bytes, TREE_BOUNDS).is_err());
}

// ---- 9A G2a: the three faults of the flat factorization over several constants, and its square-free step. ----

/// The kind of each component's evidence.
fn kinds(f: &TowerFactorization) -> Vec<&'static str> {
    use crate::mv_factor::Evidence;
    let kind = |e: &Evidence| match e {
        Evidence::Linear => "linear",
        Evidence::Univariate(_) => "univariate",
        Evidence::Bivariate { .. } => "bivariate",
        Evidence::Line { .. } => "line",
        Evidence::Multivariate { .. } => "multivariate",
    };
    f.components.iter().map(|x| kind(&x.factored.evidence)).collect()
}

/// A factorization encoded, written to bytes and decoded at k, without producers.
fn wired(f: &TowerFactorization, k: usize) -> Res<TowerFactorization> {
    let r = &mut replay();
    let bytes = tree::encode(r, KIND, &e::tower_factorization(f))?;
    let back = tree::decode(r, KIND, &bytes, TREE_BOUNDS)?;
    d::tower_factorization(r, &back, k)
}

/// Factors over Q(c₁, …, c_k), checks with every producer refused, and checks the decoded certificate again.
fn factored_and_wired(c: &mut Ctx, k: usize, p: &[Element]) -> TowerFactorization {
    let found = factor_flat_polynomial(c, k, p).unwrap().unwrap();
    verify_flat_factorization(&mut replay(), k, p, &found).unwrap();
    let back = wired(&found, k).unwrap();
    assert_eq!(back, found);
    verify_flat_factorization(&mut replay(), k, p, &back).unwrap();
    found
}

/// The product of polynomials over Q(c), lowest coefficient first.
fn times(c: &mut Ctx, f: &SymbolicConstants, ps: &[Vec<Element>]) -> Vec<Element> {
    let r = PolyRing::new(f.clone(), "z").unwrap();
    let mut out = r.one();
    for p in ps {
        let q = r.make(c, p.clone()).unwrap();
        out = r.mul(c, &out, &q).unwrap();
    }
    out.coefficients().to_vec()
}

/// Fault 1: y² + c₁ − c₂ depends on the constants only through c₁ − c₂, which the first line direction (−1, −1)
/// kills. Before 9A G2a the factorization stopped there ("zero leading coefficient"); now the degenerate lines are
/// skipped, and every certificate replays without producers and decodes.
#[test]
fn a_degenerate_line_no_longer_stops_the_factorization() {
    let c = &mut ctx();
    let f = SymbolicConstants::new(2).unwrap();
    let (c1, c2) = (f.symbol(c, 0).unwrap(), f.symbol(c, 1).unwrap());
    let (zero, one) = (f.zero(), f.one());
    let gap = f.sub(c, &c1, &c2).unwrap();
    let sum = f.add(c, &c1, &c2).unwrap();
    let quadratic = vec![gap.clone(), zero.clone(), one.clone()];
    let found = factored_and_wired(c, 2, &quadratic);
    assert_eq!((found.factors.len(), kinds(&found)), (1, vec!["line"]));
    // (y² + c₁ − c₂)(y² + 2(c₁ − c₂) + 1): both factors in c₁ − c₂ only.
    let two = int(c, &f, 2);
    let gap2 = f.mul(c, &two, &gap).unwrap();
    let gap2 = f.add(c, &gap2, &one).unwrap();
    let other = vec![gap2, zero.clone(), one.clone()];
    let p = times(c, &f, &[quadratic.clone(), other]);
    assert_eq!(factored_and_wired(c, 2, &p).factors.len(), 2);
    // y³ + (c₁ − c₂)y + 1, and the control (y² + c₁ − c₂)(y + c₁ + c₂), which never stopped.
    let cubic = vec![one.clone(), gap, zero.clone(), one.clone()];
    assert_eq!(factored_and_wired(c, 2, &cubic).factors.len(), 1);
    let p = times(c, &f, &[quadratic, vec![sum, one.clone()]]);
    assert_eq!(factored_and_wired(c, 2, &p).factors.len(), 2);
    // Three constants: c₁ + c₂ − 2c₃ vanishes on (−1, −1, −1).
    let f3 = SymbolicConstants::new(3).unwrap();
    let (e1, e2, e3) = (
        f3.symbol(c, 0).unwrap(),
        f3.symbol(c, 1).unwrap(),
        f3.symbol(c, 2).unwrap(),
    );
    let two = int(c, &f3, 2);
    let e3 = f3.mul(c, &two, &e3).unwrap();
    let l = f3.add(c, &e1, &e2).unwrap();
    let l = f3.sub(c, &l, &e3).unwrap();
    let found = factored_and_wired(c, 3, &[l, f3.zero(), f3.one()]);
    assert_eq!((found.factors.len(), kinds(&found)), (1, vec!["line"]));
}

/// Faults 2 and 3: certificates whose component has two or more constants (line evidence) replay with every producer
/// refused, and certificates whose component leaves a constant out (lifts kept in the compressed ring) decode. A
/// lift at the field's full arity, a forged rank witness and another factorization's evidence are refused.
#[test]
fn certificates_over_several_constants_replay_and_decode() {
    let c = &mut ctx();
    let f = SymbolicConstants::new(2).unwrap();
    let (c1, c2) = (f.symbol(c, 0).unwrap(), f.symbol(c, 1).unwrap());
    let (zero, one) = (f.zero(), f.one());
    let monic_quadratic = |c: &mut Ctx, v: &Element| vec![f.neg(c, v).unwrap(), f.zero(), f.one()];
    let ratio = f.exact_divide(c, &c1, &c2).unwrap();
    let product = f.mul(c, &c1, &c2).unwrap();
    let square = f.mul(c, &product, &product).unwrap();
    let two = int(c, &f, 2);
    let cases = [
        (monic_quadratic(c, &c1), vec!["bivariate"], 1),
        (monic_quadratic(c, &ratio), vec!["line"], 1),
        (monic_quadratic(c, &square), vec!["line"], 2),
        (monic_quadratic(c, &two), vec!["univariate"], 1),
        (vec![f.neg(c, &c2).unwrap(), one.clone()], vec!["linear"], 1),
    ];
    for (p, kind, count) in &cases {
        let found = factored_and_wired(c, 2, p);
        assert_eq!((kinds(&found), found.factors.len()), (kind.clone(), *count));
    }
    // Three constants: (y − c₁)(y² − c₂c₃), whose factor y − c₁ leaves out c₂ and c₃; y² − c₁c₃, which leaves out c₂.
    let f3 = SymbolicConstants::new(3).unwrap();
    let (e1, e2, e3) = (
        f3.symbol(c, 0).unwrap(),
        f3.symbol(c, 1).unwrap(),
        f3.symbol(c, 2).unwrap(),
    );
    let e23 = f3.mul(c, &e2, &e3).unwrap();
    let e13 = f3.mul(c, &e1, &e3).unwrap();
    let linear = vec![f3.neg(c, &e1).unwrap(), f3.one()];
    let quadratic = vec![f3.neg(c, &e23).unwrap(), f3.zero(), f3.one()];
    let p3 = times(c, &f3, &[linear, quadratic]);
    let found3 = factored_and_wired(c, 3, &p3);
    assert_eq!((kinds(&found3), found3.factors.len()), (vec!["line"], 2));
    let minus_e13 = f3.neg(c, &e13).unwrap();
    let dropped = factored_and_wired(c, 3, &[minus_e13, f3.zero(), f3.one()]);
    assert_eq!(kinds(&dropped), vec!["line"]);
    // Tampering. A line lift written at the field's full arity is refused when read.
    let (p, _, _) = &cases[2];
    let split = factor_flat_polynomial(c, 2, p).unwrap().unwrap();
    let mut wide = split.clone();
    if let crate::mv_factor::Evidence::Line { lifted, .. } = &mut wide.components[0].factored.evidence {
        let full = crate::multivariate::MvRing::new(RationalField, 3);
        let terms = lifted[0].terms().iter().map(|t| Term {
            powers: vec![t.powers[0], t.powers[1], 0],
            coefficient: t.coefficient.clone(),
        });
        lifted[0] = full.make(c, terms.collect()).unwrap();
    }
    assert!(wired(&wide, 2).is_err());
    assert!(verify_flat_factorization(&mut replay(), 2, p, &wide).is_err());
    // A forged witness, and the evidence of another polynomial, are refused without producers.
    let mut forged = split.clone();
    if let crate::mv_factor::Evidence::Line { witness: Some(w), .. } = &mut forged.components[0].factored.evidence {
        // A witness of one more rank than the claimed count allows.
        w.rows.push(0);
        w.columns.push(0);
        w.inverse.push(vec![Rational::one()]);
    }
    assert_ne!(forged, split);
    assert!(verify_flat_factorization(&mut replay(), 2, p, &forged).is_err());
    let (q, _, _) = &cases[1];
    let lone = factor_flat_polynomial(c, 2, q).unwrap().unwrap();
    let mut swapped = split.clone();
    swapped.components[0].factored.evidence = lone.components[0].factored.evidence.clone();
    assert!(verify_flat_factorization(&mut replay(), 2, p, &swapped).is_err());
    let _ = zero;
}

/// Fault 3 for Lecerf's (z)^{2d} evidence, which no small input reaches by itself (a good line is found first): over
/// Q(c₁, c₂, c₃), (y² + c₃ + 2c₂)(y + c₃ − c₂ + 3) leaves c₁ out, so its multivariate lifts live in three variables. The
/// component's evidence is replaced by that certificate, which replays without producers and decodes; its form
/// without a witness still decodes and needs a producer.
#[test]
fn multivariate_certificates_with_a_dropped_constant_decode() {
    use crate::multivariate::MvRing;
    use crate::mv_factor::Evidence;
    use crate::sparse::partial_degrees;
    let c = &mut ctx();
    let f = SymbolicConstants::new(3).unwrap();
    let (e2, e3) = (f.symbol(c, 1).unwrap(), f.symbol(c, 2).unwrap());
    let two = int(c, &f, 2);
    let three = int(c, &f, 3);
    let a0 = f.mul(c, &two, &e2).unwrap();
    let a0 = f.add(c, &a0, &e3).unwrap();
    let b0 = f.sub(c, &e3, &e2).unwrap();
    let b0 = f.add(c, &b0, &three).unwrap();
    let p = times(c, &f, &[vec![a0, f.zero(), f.one()], vec![b0, f.one()]]);
    let mut found = factor_flat_polynomial(c, 3, &p).unwrap().unwrap();
    let working = found.components[0].working.clone();
    let degrees = partial_degrees(c, 4, &working).unwrap();
    let used: Vec<usize> = (0..4).filter(|&i| i == 0 || degrees[i] > 0).collect();
    assert_eq!(used.len(), 3);
    let small = MvRing::new(RationalField, 3);
    let terms = working.terms().iter().map(|t| Term {
        powers: used.iter().map(|&i| t.powers[i]).collect(),
        coefficient: t.coefficient.clone(),
    });
    let q = small.make(c, terms.collect()).unwrap();
    let mut stash = None;
    let mut univariate = |ctx: &mut Ctx, cs: &[BigInt]| -> Res<Vec<Poly<Rational>>> {
        let certified = crate::univariate::factor_certified(ctx, cs)?;
        let y = PolyRing::new(RationalField, "y")?;
        let mut out = Vec::new();
        for g in &certified.factors {
            let g = y.make(ctx, g.iter().cloned().map(Rational::integer).collect())?;
            out.push(crate::poly::monic(ctx, &y, &g)?);
        }
        stash = Some(certified);
        Ok(out)
    };
    let m = crate::lecerf::multivariate(c, &small, &q, &mut univariate).unwrap();
    found.components[0].factored.evidence = Evidence::Multivariate {
        slopes: m.slopes,
        shifts: m.shifts,
        image: stash.unwrap(),
        lifted: m.lifted,
        witness: Some(m.witness),
    };
    verify_flat_factorization(&mut replay(), 3, &p, &found).unwrap();
    assert_eq!(wired(&found, 3).unwrap(), found);
    let mut old = found.clone();
    if let Evidence::Multivariate { witness, .. } = &mut old.components[0].factored.evidence {
        *witness = None;
    }
    let back = wired(&old, 3).unwrap();
    assert_eq!(back, old);
    verify_flat_factorization(c, 3, &p, &back).unwrap();
    assert!(verify_flat_factorization(&mut replay(), 3, &p, &back).is_err());
}

/// A tower over Q(c) with levels given lowest coefficient first over the field below, admitted by the base's
/// evidence at height 0 and by Trager's above.
fn levels(
    c: &mut Ctx,
    f: &SymbolicConstants,
    relations: &[(&str, Vec<Alg<Element>>)],
) -> AlgebraicTower<SymbolicConstants> {
    let mut t = AlgebraicTower::new(f.clone());
    for (v, cs) in relations {
        let h = t.height();
        let relation = t.ring(h, v).unwrap().make(c, cs.clone()).unwrap();
        crate::alg_factor::extend(c, &mut t, v, relation).unwrap();
    }
    t
}

/// x^n − v over the top field of `t`, for a constant v.
fn root_polynomial(c: &mut Ctx, t: &AlgebraicTower<SymbolicConstants>, n: usize, v: &Element) -> Poly<Alg<Element>> {
    let h = t.height();
    let k = t.field(h).unwrap();
    let mut cs = vec![k.zero(); n + 1];
    let minus = t.base().neg(c, v).unwrap();
    cs[0] = k.base(c, minus).unwrap();
    cs[n] = k.one();
    t.ring(h, "x").unwrap().make(c, cs).unwrap()
}

/// Factors at the top of `t`, checks with every producer refused, prints both times and returns the factors'
/// degrees with the factorization.
fn trager_case(
    name: &str,
    t: &AlgebraicTower<SymbolicConstants>,
    p: &Poly<Alg<Element>>,
) -> (Vec<isize>, crate::alg_factor::Factorization<SymbolicConstants>) {
    extern crate std;
    let h = t.height();
    let started = std::time::Instant::now();
    let found = crate::alg_factor::factor(&mut ctx(), t, h, p).unwrap().unwrap();
    let produced = started.elapsed().as_secs_f64() * 1000.0;
    let started = std::time::Instant::now();
    crate::alg_factor::verify_factorization(&mut replay(), t, h, p, &found).unwrap();
    let replayed = started.elapsed().as_secs_f64() * 1000.0;
    std::println!("{produced:9.1} ms factor, {replayed:9.1} ms replay  {name}");
    let mut degrees: Vec<isize> = found.factors.iter().map(|(q, _)| q.degree()).collect();
    degrees.sort_unstable();
    (degrees, found)
}

/// The square-free step (9A G2a): Trager's norms reach the flat factorization already proved square-free, so its
/// non-modular square-free GCD is skipped; before, these exhausted 2⁴⁰ units of work (x⁴ − c² over Q(c)(√c)(i) in
/// 1.3 s, x⁶ − c in 0.7 s, release). Each factorization replays without producers.
#[test]
fn norms_of_degree_sixteen_and_more_factor() {
    let c = &mut ctx();
    let f = SymbolicConstants::new(1).unwrap();
    let k = f.symbol(c, 0).unwrap();
    let minus = f.neg(c, &k).unwrap();
    let (zero, one) = (Alg::Base(f.zero()), Alg::Base(f.one()));
    let k2 = f.mul(c, &k, &k).unwrap();
    // x⁴ − c² over Q(c)(√c): (x − y)(x + y)(x² + c), a norm of degree 8 (the control: it never failed).
    let root = levels(
        c,
        &f,
        &[("y", vec![Alg::Base(minus.clone()), zero.clone(), one.clone()])],
    );
    let p = root_polynomial(c, &root, 4, &k2);
    assert_eq!(trager_case("x^4 - c^2 over Q(c)(sqrt c)", &root, &p).0, [1, 1, 2]);
    // Over Q(c)(√c)(i): four linear factors; the norm at height 0 has degree 16.
    let mut gaussian = root.clone();
    let k1 = gaussian.field(1).unwrap();
    let relation = gaussian
        .ring(1, "i")
        .unwrap()
        .make(c, vec![k1.one(), k1.zero(), k1.one()])
        .unwrap();
    crate::alg_factor::extend(c, &mut gaussian, "i", relation).unwrap();
    let p = root_polynomial(c, &gaussian, 4, &k2);
    assert_eq!(
        trager_case("x^4 - c^2 over Q(c)(sqrt c)(i)", &gaussian, &p).0,
        [1, 1, 1, 1]
    );
    // x⁶ − c over Q(c)(c^{1/6}): (x − α)(x + α)(x² + αx + α²)(x² − αx + α²), a norm of degree 36.
    let mut cs = vec![zero.clone(); 7];
    cs[0] = Alg::Base(minus);
    cs[6] = one.clone();
    let sixth = levels(c, &f, &[("a", cs)]);
    let p = root_polynomial(c, &sixth, 6, &k);
    let (degrees, found) = trager_case("x^6 - c over Q(c)(c^(1/6))", &sixth, &p);
    assert_eq!(degrees, [1, 1, 2, 2]);
    // The degree-36 norm factored without the caller's proof: one image proves it square-free, and the factorization
    // is the one Trager's skip gave.
    let component = &found.components[0];
    let norm: Vec<Element> = component
        .norm
        .value
        .coefficients()
        .iter()
        .map(|a| match a {
            Alg::Base(v) => v.clone(),
            Alg::Ext(_) => panic!("a norm over Q(c)"),
        })
        .collect();
    assert_eq!(norm.len(), 37);
    let direct = factor_flat_polynomial(c, 1, &norm).unwrap();
    assert_eq!(direct.as_ref(), component.parent.base.as_ref());
}

/// x² − c₁c₂ over Q(c₁, c₂)(√c₁)(√c₂): (x − αβ)(x + αβ), a norm of degree 8 over two constants (before 9A G2a it
/// exhausted 2⁴⁰ units of work in 2.7 s, release). The level √c₂ is admitted by Trager over Q(c₁, c₂)(√c₁) with line
/// evidence at its base, so the tower replays without producers. With the flat square-free step fixed it took 2.9 s to
/// factor and 9.3 s to replay (optimized), all in Trager's GCDs by the Euclidean algorithm and their Bézout witnesses;
/// with G2a's sparse modular GCD and its coprimality witnesses, about 45 ms and 25 ms.
#[test]
fn a_norm_over_two_constants_factors() {
    let c = &mut ctx();
    let g = SymbolicConstants::new(2).unwrap();
    let (c1, c2) = (g.symbol(c, 0).unwrap(), g.symbol(c, 1).unwrap());
    let (m1, m2) = (g.neg(c, &c1).unwrap(), g.neg(c, &c2).unwrap());
    let (zero, one) = (Alg::Base(g.zero()), Alg::Base(g.one()));
    let mut both = levels(c, &g, &[("a", vec![Alg::Base(m1), zero.clone(), one.clone()])]);
    let k1 = both.field(1).unwrap();
    let b0 = k1.base(c, m2).unwrap();
    let relation = both
        .ring(1, "b")
        .unwrap()
        .make(c, vec![b0, k1.zero(), k1.one()])
        .unwrap();
    crate::alg_factor::extend(c, &mut both, "b", relation).unwrap();
    both.verify_with(&mut replay(), &mut check_level).unwrap();
    assert_eq!(read_back(&both, &g).unwrap().levels(), both.levels());
    let product = g.mul(c, &c1, &c2).unwrap();
    let p = root_polynomial(c, &both, 2, &product);
    assert_eq!(
        trager_case("x^2 - c1 c2 over Q(c1, c2)(sqrt c1)(sqrt c2)", &both, &p).0,
        [1, 1]
    );
}
