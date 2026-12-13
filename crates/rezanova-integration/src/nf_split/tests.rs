// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Unit tests for G4's number-field modules on small cases with known answers (TypeScript's answers on the recorded
//! cases are the vector tests').
use super::*;
use crate::alg_embed::{Embedding, EmbeddingKind};
use crate::alg_factor::extend;
use crate::execution::Limits;
use crate::nf_present::present;
use crate::nf_reduce::{integral_presentation, invariants, number_reductions, reduce_constant, row_unit};
use crate::nf_relative::{constant_minimal_polynomial, relative_coordinates, relative_field, relative_value};
use alloc::vec;
use rezanova_bigint::BigInt;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}
fn r(n: i64, d: i64) -> Rational {
    Rational::new(&mut ctx(), &BigInt::from(n), &BigInt::from(d)).unwrap()
}
fn q(n: i64) -> Alg<Rational> {
    Alg::Base(r(n, 1))
}
/// Q[α]/(relation) over Q.
fn simple(c: &mut Ctx, v: &str, relation: &[i64]) -> NumberTower {
    let mut t = AlgebraicTower::new(RationalField);
    let p = t
        .ring(0, v)
        .unwrap()
        .make(c, relation.iter().map(|n| q(*n)).collect())
        .unwrap();
    t.extend(c, v, p).unwrap();
    t
}
/// A polynomial over the top field with rational coefficients.
fn poly(c: &mut Ctx, t: &NumberTower, v: &str, cs: &[i64]) -> Poly<Alg<Rational>> {
    let k = t.top();
    let values = cs.iter().map(|n| k.base(c, r(*n, 1)).unwrap()).collect();
    t.ring(t.height(), v).unwrap().make(c, values).unwrap()
}

#[test]
fn a_quadratic_splits_in_one_step_with_its_roots_in_factor_order() {
    let c = &mut ctx();
    let t = simple(c, "t", &[0, 1]);
    let input = poly(c, &t, "z", &[-2, 0, 1]);
    let s = split(c, &t, "z", &input).unwrap();
    assert_eq!(s.steps.len(), 2);
    assert_eq!(s.target.top().degree().unwrap(), 2);
    let k = s.target.top();
    for root in &s.roots {
        let square = k.mul(c, root, root).unwrap();
        assert_eq!(square, k.base(c, r(2, 1)).unwrap());
    }
    assert_ne!(s.roots[0], s.roots[1]);
}

#[test]
fn the_splitting_field_of_a_pure_cubic_has_degree_six() {
    let c = &mut ctx();
    let t = simple(c, "t", &[0, 1]);
    let input = poly(c, &t, "z", &[-2, 0, 0, 1]);
    let s = split(c, &t, "z", &input).unwrap();
    assert_eq!(s.target.top().degree().unwrap(), 6);
    assert_eq!(s.roots.len(), 3);
    let k = s.target.top();
    for root in &s.roots {
        let cube = crate::field::ring_power(c, &k, root, 3).unwrap();
        assert_eq!(cube, k.base(c, r(2, 1)).unwrap());
    }
    assert_eq!(s.embedding.kind, EmbeddingKind::Extension);
}

#[test]
fn a_relative_field_and_its_coordinates_round_trip() {
    let c = &mut ctx();
    // Q(√2) into Q(√2 + √3) = Q[θ]/(θ⁴ − 10θ² + 1): √2 = (θ³ − 9θ)/2.
    let s = simple(c, "a", &[-2, 0, 1]);
    let t = simple(c, "b", &[1, 0, -10, 0, 1]);
    let (ks, kt) = (s.top(), t.top());
    let theta = kt.generator(c).unwrap();
    let cube = crate::field::ring_power(c, &kt, &theta, 3).unwrap();
    let nine = kt.base(c, r(9, 1)).unwrap();
    let nine_theta = kt.mul(c, &nine, &theta).unwrap();
    let half = kt.base(c, r(1, 2)).unwrap();
    let difference = kt.sub(c, &cube, &nine_theta).unwrap();
    let image = kt.mul(c, &difference, &half).unwrap();
    let parent = Embedding::rationals(c, 1).unwrap();
    let e = Embedding::extension(c, &ks, &kt, parent, image).unwrap();
    let rel = relative_field(c, &ks, &kt, &e).unwrap();
    assert_eq!(rel.degree, 2);
    let v = kt.add(c, &theta, &kt.one()).unwrap();
    let coordinates = relative_coordinates(c, &rel, &ks, &kt, &v).unwrap();
    assert_eq!(relative_value(c, &rel, &ks, &kt, &e, &coordinates).unwrap(), v);
    // θ = √2 + √3 over Q(√2): θ² − 2√2·θ − 1.
    let a = ks.generator(c).unwrap();
    let minus_two = ks.base(c, r(-2, 1)).unwrap();
    let two_a = ks.mul(c, &minus_two, &a).unwrap();
    assert_eq!(
        rel.relation.coefficients(),
        &[ks.base(c, r(-1, 1)).unwrap(), two_a, ks.one()]
    );
}

#[test]
fn a_minimal_polynomial_over_a_subfield_is_certified_minimal() {
    let c = &mut ctx();
    let mut t = simple(c, "a", &[-2, 0, 1]);
    let k = t.top();
    let three = k.base(c, r(-3, 1)).unwrap();
    let p = t.ring(1, "b").unwrap().make(c, vec![three, k.zero(), k.one()]).unwrap();
    extend(c, &mut t, "b", p).unwrap();
    let k = t.top();
    let gens = k.generators(c).unwrap();
    let theta = k.add(c, &gens[0], &gens[1]).unwrap();
    let m = constant_minimal_polynomial(c, &t, 1, 2, &theta).unwrap();
    assert_eq!(m.polynomial.degree(), 2);
    assert!(m.minimality.is_some());
    // Over Q(√2) itself, √2's polynomial is linear and needs no certificate.
    let low = constant_minimal_polynomial(c, &t, 1, 2, &gens[0]).unwrap();
    assert_eq!(low.polynomial.degree(), 1);
    assert!(low.minimality.is_none());
}

#[test]
fn reductions_follow_the_primes_splitting() {
    let c = &mut ctx();
    let t = simple(c, "i", &[1, 0, 1]);
    assert_eq!(number_reductions(c, &t.top(), &BigInt::from(5u64)).unwrap().len(), 2);
    let inert = number_reductions(c, &t.top(), &BigInt::from(3u64)).unwrap();
    assert_eq!(inert.len(), 1);
    let i = t.top().generator(c).unwrap();
    let image = reduce_constant(c, &inert[0], &t.top(), &i).unwrap();
    let square = inert[0].residue.mul(c, &image, &image).unwrap();
    let minus_one = inert[0].residue.of_integer(c, &BigInt::from(-1)).unwrap();
    assert_eq!(square, minus_one);
    let ramified = number_reductions(c, &t.top(), &BigInt::from(2u64));
    assert_eq!(ramified.unwrap_err().code, Code::Rejected);
    // x² − 1/8: s = 8, and s·x satisfies x² − 8.
    let quarter = {
        let mut t = AlgebraicTower::new(RationalField);
        let p = t
            .ring(0, "h")
            .unwrap()
            .make(c, vec![Alg::Base(r(-1, 8)), q(0), q(1)])
            .unwrap();
        t.extend(c, "h", p).unwrap();
        t
    };
    let integral = integral_presentation(c, &quarter.top()).unwrap();
    assert_eq!(integral.scale, BigInt::from(8u64));
    assert_eq!(
        integral.integral,
        [BigInt::from(-8), BigInt::from(0u64), BigInt::from(1u64)]
    );
}

#[test]
fn a_row_unit_clears_denominators_and_content() {
    let c = &mut ctx();
    let t = AlgebraicTower::new(RationalField);
    let ring = t.ring(0, "x").unwrap();
    let row = [
        ring.make(c, vec![Alg::Base(r(1, 3)), Alg::Base(r(1, 2))]).unwrap(),
        ring.make(c, vec![Alg::Base(r(2, 3))]).unwrap(),
    ];
    assert_eq!(row_unit(c, &t.top(), &row).unwrap(), q(6));
}

#[test]
fn the_trace_and_norm_of_one_plus_root_two() {
    let c = &mut ctx();
    let t = simple(c, "a", &[-2, 0, 1]);
    let k = t.top();
    let g = k.generator(c).unwrap();
    let v = k.add(c, &k.one(), &g).unwrap();
    let i = invariants(c, &t, 1, &v).unwrap();
    assert_eq!((i.trace, i.norm), (q(2), q(-1)));
}

#[test]
fn an_embedding_with_a_wrong_image_is_refused() {
    let c = &mut ctx();
    let s = simple(c, "a", &[-2, 0, 1]);
    let t = simple(c, "b", &[-3, 0, 1]);
    let image = t.top().generator(c).unwrap();
    let parent = Embedding::rationals(c, 1).unwrap();
    let e = Embedding::extension(c, &s.top(), &t.top(), parent, image);
    assert_eq!(e.unwrap_err().code, Code::VerificationFailed);
}

#[test]
fn a_presentation_over_rational_functions_finds_the_primitive_seed() {
    let c = &mut ctx();
    // Q(x)(√x)(√(x + 1)): seed 1 gives √x + √(x + 1).
    let qx = crate::algebraic::RationalFunctions::new(c).unwrap();
    let mut t = AlgebraicTower::new(qx.clone());
    let x = qx.tower().generator(c, 1).unwrap();
    let k0 = t.field(0).unwrap();
    let minus_x = Alg::Base(qx.neg(c, &x).unwrap());
    let p = t
        .ring(0, "a")
        .unwrap()
        .make(c, vec![minus_x, k0.zero(), k0.one()])
        .unwrap();
    t.extend(c, "a", p).unwrap();
    let k1 = t.top();
    let x1 = qx.add(c, &x, &qx.one()).unwrap();
    let negated = qx.neg(c, &x1).unwrap();
    let minus = k1.base(c, negated).unwrap();
    let p = t
        .ring(1, "b")
        .unwrap()
        .make(c, vec![minus, k1.zero(), k1.one()])
        .unwrap();
    extend(c, &mut t, "b", p).unwrap();
    let p = present(c, &t, 2).unwrap();
    assert_eq!(p.seeds, 1);
    assert_eq!(p.field.level(1).unwrap().modulus.degree(), 4);
    p.field.verify_with(c, &mut crate::alg_factor::check_level).unwrap();
}

/// x³ − 2 splits with its roots carried: after the first step every step divides the known roots out (the deflated
/// route), and each step's factors, order and unit are those of Trager's full route over the same field, with
/// evidence that checks; a factorization missing its rest, or with a wrong linear factor, is refused.
#[test]
fn known_roots_are_divided_out_with_typescripts_order() {
    use crate::alg_factor::{factor, verify_factorization};
    use crate::nf_proof::FactorRoute;
    let c = &mut ctx();
    let t = simple(c, "t", &[0, 1]);
    let input = poly(c, &t, "z", &[-2, 0, 0, 1]);
    let s = split(c, &t, "z", &input).unwrap();
    assert_eq!(s.steps.len(), 3);
    let mut field = t.clone();
    for (i, step) in s.steps.iter().enumerate() {
        let route = step.factorization.route;
        assert_eq!(route == FactorRoute::Deflated, i > 0);
        let full = factor(c, &field, 1, &step.input).unwrap().unwrap();
        assert_eq!(full.factors, step.factorization.factors);
        assert_eq!(full.unit, step.factorization.unit);
        verify_factorization(c, &field, 1, &step.input, &step.factorization).unwrap();
        if i == 1 {
            // Over Q(∛2): (z − ∛2) times an irreducible quadratic, its Trager evidence as the rest.
            let mut missing = step.factorization.clone();
            missing.rest = None;
            assert!(verify_factorization(c, &field, 1, &step.input, &missing).is_err());
        }
        if i == 2 {
            // Over the degree-six field: three linear factors; changing one breaks the product.
            let mut wrong = step.factorization.clone();
            let k = field.top();
            let one = k.one();
            let c0 = wrong.factors[0].0.coefficient(0).unwrap().clone();
            let shifted = k.add(c, &c0, &one).unwrap();
            wrong.factors[0].0 = field.ring(1, "x").unwrap().make(c, vec![shifted, one]).unwrap();
            assert!(verify_factorization(c, &field, 1, &step.input, &wrong).is_err());
        }
        if let Some(p) = &step.presentation {
            field = p.field.clone();
        }
    }
}
