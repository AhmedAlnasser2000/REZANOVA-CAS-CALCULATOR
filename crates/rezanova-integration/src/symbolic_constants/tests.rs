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
    // relation its base evidence is the line route's, whose check solves a linear system (a producer), so that one is
    // checked with producers allowed; with one constant it replays without them.
    let p = present(c, &t, 1).unwrap();
    assert_eq!(p.seeds, 1);
    assert_eq!(p.field.level(1).unwrap().modulus, t.level(1).unwrap().modulus);
    p.field.verify_with(c, &mut check_level).unwrap();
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
    // The certificates check, and tampering is refused. With two constants in a component its certificate is the
    // line route's, whose check solves a linear system (a producer, PORT3's checker), so these run with producers
    // allowed; a component in one constant is bivariate and replays without them.
    verify_flat_factorization(c, 2, p.coefficients(), &found).unwrap();
    verify_flat_factorization(c, 2, irreducible.coefficients(), &single).unwrap();
    verify_flat_factorization(c, 2, split.coefficients(), &two).unwrap();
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
        for point in 0..3 {
            let values = f.point(&zp, point);
            seen.push(values.clone());
            for (s, v) in symbols.iter().zip(&values) {
                assert_eq!(f.residue(c, s, &zp, point).unwrap(), Some(*v));
            }
            for a in &elements {
                for b in &elements {
                    let (Some(ra), Some(rb)) = (
                        f.residue(c, a, &zp, point).unwrap(),
                        f.residue(c, b, &zp, point).unwrap(),
                    ) else {
                        continue;
                    };
                    let (sum, product) = (f.add(c, a, b).unwrap(), f.mul(c, a, b).unwrap());
                    assert_eq!(f.residue(c, &sum, &zp, point).unwrap(), Some(zp.add(ra, rb)));
                    assert_eq!(f.residue(c, &product, &zp, point).unwrap(), Some(zp.mul(ra, rb)));
                }
            }
            // 1/p has no residue modulo p.
            let p = f.of_integer(c, &BigInt::from(zp.prime())).unwrap();
            let inverse = f.inverse(c, &p).unwrap();
            assert_eq!(f.residue(c, &inverse, &zp, point).unwrap(), None);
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
    // Over two constants: y² = 2, its values of arity two (one constant per relation at most decodes today: PORT3's
    // reader expects a factorization's lifts at the full arity, where the producer keeps them compressed).
    let f2 = SymbolicConstants::new(2).unwrap();
    let minus_two = int(c, &f2, -2);
    let t2 = tower(c, &f2, &[minus_two, f2.zero(), f2.one()]);
    assert_eq!(read_back(&t2, &f2).unwrap().levels(), t2.levels());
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
