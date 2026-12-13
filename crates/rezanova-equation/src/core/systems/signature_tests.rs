// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2e step 3: the signature basis modulo p against the reduced basis over ℚ (Buchberger), reduced modulo p.

use rezanova_bigint::BigInt;

use super::{ModPoly, ModRun, Outcome, input_mod, multiplication_columns, normal_set, reduced_basis, signature_basis};
use crate::core::algebra::modular::word_prime;
use crate::core::algebra::rational::Rational;
use crate::core::execution::Ctx;
use crate::core::systems::groebner::{Order, Poly, Term, groebner, normalize};
use crate::core::systems::monomial::Packing;
use crate::core::test_support::TEST_BUDGET;

fn ctx() -> Ctx {
    Ctx::new(TEST_BUDGET, TEST_BUDGET)
}

/// A polynomial from (coefficient, exponents) pairs.
pub(crate) fn poly(c: &mut Ctx, terms: &[(i64, &[u64])]) -> Poly {
    let t: Vec<Term> = terms
        .iter()
        .map(|(a, e)| Term {
            e: e.to_vec(),
            c: Rational::integer(BigInt::from(*a)),
        })
        .collect();
    normalize(c, Order::Grevlex, &t).unwrap()
}

pub(crate) fn katsura3(c: &mut Ctx) -> Vec<Poly> {
    vec![
        poly(
            c,
            &[
                (1, &[1, 0, 0, 0]),
                (2, &[0, 1, 0, 0]),
                (2, &[0, 0, 1, 0]),
                (2, &[0, 0, 0, 1]),
                (-1, &[0, 0, 0, 0]),
            ],
        ),
        poly(
            c,
            &[
                (1, &[2, 0, 0, 0]),
                (2, &[0, 2, 0, 0]),
                (2, &[0, 0, 2, 0]),
                (2, &[0, 0, 0, 2]),
                (-1, &[1, 0, 0, 0]),
            ],
        ),
        poly(
            c,
            &[
                (2, &[1, 1, 0, 0]),
                (2, &[0, 1, 1, 0]),
                (2, &[0, 0, 1, 1]),
                (-1, &[0, 1, 0, 0]),
            ],
        ),
        poly(
            c,
            &[
                (1, &[0, 2, 0, 0]),
                (2, &[1, 0, 1, 0]),
                (2, &[0, 1, 0, 1]),
                (-1, &[0, 0, 1, 0]),
            ],
        ),
    ]
}

pub(crate) fn cyclic4(c: &mut Ctx) -> Vec<Poly> {
    vec![
        poly(
            c,
            &[
                (1, &[1, 0, 0, 0]),
                (1, &[0, 1, 0, 0]),
                (1, &[0, 0, 1, 0]),
                (1, &[0, 0, 0, 1]),
            ],
        ),
        poly(
            c,
            &[
                (1, &[1, 1, 0, 0]),
                (1, &[0, 1, 1, 0]),
                (1, &[0, 0, 1, 1]),
                (1, &[1, 0, 0, 1]),
            ],
        ),
        poly(
            c,
            &[
                (1, &[1, 1, 1, 0]),
                (1, &[0, 1, 1, 1]),
                (1, &[1, 0, 1, 1]),
                (1, &[1, 1, 0, 1]),
            ],
        ),
        poly(c, &[(1, &[1, 1, 1, 1]), (-1, &[0, 0, 0, 0])]),
    ]
}

fn run(c: &mut Ctx, inputs: &[Poly], n: usize, prime: usize) -> (Packing, ModRun) {
    let k = Packing::new(n).unwrap();
    let p = word_prime(c, prime).unwrap().unwrap();
    let m: Vec<ModPoly> = inputs
        .iter()
        .map(|f| input_mod(c, &k, f, p).unwrap().unwrap())
        .collect();
    (k, signature_basis(c, k, &m, p).unwrap().unwrap())
}

/// The reduced basis over ℚ, modulo p.
fn expected(c: &mut Ctx, k: &Packing, inputs: &[Poly], p: u64) -> Vec<ModPoly> {
    let g = groebner(c, Order::Grevlex, inputs).unwrap();
    g.iter().map(|f| input_mod(c, k, f, p).unwrap().unwrap()).collect()
}

/// Theorem 2.3(c) on the run's own leading data: every J-pair is covered, and every Eᵢ is spanned.
fn assert_covered(r: &ModRun) {
    assert!(r.leads.spans_inputs());
    let n = r.elements.len();
    for j in 0..n {
        for k in j + 1..n {
            let same = r.elements[j].lcu == r.elements[k].lcu;
            if let Some(jp) = r.leads.jpair(j, k, same).unwrap() {
                assert!(
                    r.leads.covered(&jp.sig, jp.lmv).0,
                    "J-pair of {j} and {k} is not covered"
                );
            }
        }
    }
}

fn check(inputs: &[Poly], n: usize) -> ModRun {
    let mut c = ctx();
    for prime in 0..2 {
        let (k, r) = run(&mut c, inputs, n, prime);
        let got = reduced_basis(&mut c, &k, &r).unwrap().unwrap();
        assert_eq!(got, expected(&mut c, &k, inputs, r.p), "prime {prime}");
        assert_covered(&r);
        if prime == 1 {
            return r;
        }
    }
    unreachable!()
}

#[test]
fn katsura_3_modulo_p_is_the_rational_basis_modulo_p() {
    let mut c = ctx();
    let inputs = katsura3(&mut c);
    let r = check(&inputs, 4);
    // Katsura-3 is a regular sequence: no candidate reduces to zero.
    assert!(r.steps.iter().all(|s| s.outcome == Outcome::Element));
    let k = Packing::new(4).unwrap();
    let g = reduced_basis(&mut c, &k, &r).unwrap().unwrap();
    let lms: Vec<_> = g.iter().map(|f| f[0].0).collect();
    let basis = normal_set(&mut c, &k, &lms).unwrap().unwrap();
    assert_eq!(basis.len(), 8);
    let cols = multiplication_columns(&mut c, &k, r.p, &g, &basis).unwrap().unwrap();
    assert_eq!(cols.len(), 4);
    assert!(cols.iter().all(|per| per.len() == 8));
}

#[test]
fn cyclic_4_modulo_p_is_the_rational_basis_modulo_p() {
    let mut c = ctx();
    let inputs = cyclic4(&mut c);
    let r = check(&inputs, 4);
    let k = Packing::new(4).unwrap();
    let g = reduced_basis(&mut c, &k, &r).unwrap().unwrap();
    let lms: Vec<_> = g.iter().map(|f| f[0].0).collect();
    // Positive-dimensional: no finite normal set.
    assert!(normal_set(&mut c, &k, &lms).unwrap().is_none());
}

#[test]
fn redundant_and_overdetermined_inputs_record_syzygies() {
    let mut c = ctx();
    // x² − y, xy − 1, y² − x: the cubes of unity on the parabola.
    let over = vec![
        poly(&mut c, &[(1, &[2, 0]), (-1, &[0, 1])]),
        poly(&mut c, &[(1, &[1, 1]), (-1, &[0, 0])]),
        poly(&mut c, &[(1, &[0, 2]), (-1, &[1, 0])]),
    ];
    check(&over, 2);
    // The third input is the sum of the first two, so it reduces to zero: a syzygy with signature E₃.
    let redundant = vec![
        poly(&mut c, &[(1, &[2, 0]), (-1, &[0, 0])]),
        poly(&mut c, &[(1, &[0, 1]), (-1, &[0, 0])]),
        poly(&mut c, &[(1, &[2, 0]), (1, &[0, 1]), (-2, &[0, 0])]),
    ];
    let r = check(&redundant, 2);
    assert!(r.steps.iter().any(|s| s.outcome == Outcome::Syzygy));
    // Inconsistent: the basis is {1}.
    let none = vec![
        poly(&mut c, &[(1, &[1]), (-1, &[0])]),
        poly(&mut c, &[(1, &[1]), (-2, &[0])]),
    ];
    let r = check(&none, 1);
    let k = Packing::new(1).unwrap();
    let g = reduced_basis(&mut c, &k, &r).unwrap().unwrap();
    assert_eq!(g.len(), 1);
    assert_eq!(g[0][0].0.d, 0);
}

#[test]
fn a_prime_dividing_a_leading_coefficient_is_refused() {
    let mut c = ctx();
    let p = word_prime(&mut c, 0).unwrap().unwrap();
    let k = Packing::new(1).unwrap();
    // p·x² + x: modulo p its leading term vanishes, so the leading monomials would differ from ℚ's.
    let f = vec![
        Term {
            e: vec![2],
            c: Rational::integer(BigInt::from(p)),
        },
        Term {
            e: vec![1],
            c: Rational::integer(BigInt::ONE),
        },
    ];
    assert!(input_mod(&mut c, &k, &f, p).unwrap().is_none());
}
