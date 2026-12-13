// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::{choose_free, dimension, independent_sets, permute, split, unpermute};
use crate::core::execution::Ctx;
use crate::core::systems::cover::certified_basis;
use crate::core::systems::groebner::{Order, Poly, normalize};
use crate::core::systems::signature::tests::{cyclic4, poly};
use crate::core::test_support::TEST_BUDGET;

fn ctx() -> Ctx {
    Ctx::new(TEST_BUDGET, TEST_BUDGET)
}

fn grevlex(c: &mut Ctx, inputs: &[Poly], n: usize) -> Vec<Poly> {
    certified_basis(c, inputs, n).unwrap().unwrap().0
}

fn lms(b: &[Poly]) -> Vec<Vec<u64>> {
    b.iter().map(|p| p[0].e.clone()).collect()
}

/// The polynomials as a sorted list of their lex-normalized forms, for comparing bases.
fn canon(c: &mut Ctx, b: &[Poly]) -> Vec<String> {
    let mut out: Vec<String> = b
        .iter()
        .map(|p| format!("{:?}", normalize(c, Order::Lex, p).unwrap()))
        .collect();
    out.sort();
    out
}

#[test]
fn dimension_and_independent_sets_as_kredel_weispfenning() {
    let mut c = ctx();
    // Cyclic-4: {c} and {d}, dimension 1.
    let inputs = cyclic4(&mut c);
    let g = grevlex(&mut c, &inputs, 4);
    let sets = independent_sets(&mut c, &lms(&g), 4).unwrap();
    assert_eq!(sets, vec![0b0100, 0b1000]);
    assert_eq!(dimension(&sets), Some(1));
    // Example 1.4, (xy, xz): {x} and {y, z}, of different sizes; the dimension is 2.
    let e14 = vec![poly(&mut c, &[(1, &[1, 1, 0])]), poly(&mut c, &[(1, &[1, 0, 1])])];
    let g = grevlex(&mut c, &e14, 3);
    let sets = independent_sets(&mut c, &lms(&g), 3).unwrap();
    assert_eq!(sets, vec![0b001, 0b110]);
    assert_eq!(dimension(&sets), Some(2));
    // Example 2.7, (x) ∩ (x + 1, y) = (x² + x, xy): only {y, z}; the line x = −1, y = 0 is hidden.
    let e27 = vec![
        poly(&mut c, &[(1, &[2, 0, 0]), (1, &[1, 0, 0])]),
        poly(&mut c, &[(1, &[1, 1, 0])]),
    ];
    let g = grevlex(&mut c, &e27, 3);
    assert_eq!(independent_sets(&mut c, &lms(&g), 3).unwrap(), vec![0b110]);
    // A finite system: only the empty set. The unit ideal: none.
    let point = vec![
        poly(&mut c, &[(1, &[1, 0]), (-1, &[0, 0])]),
        poly(&mut c, &[(1, &[0, 1])]),
    ];
    let g = grevlex(&mut c, &point, 2);
    assert_eq!(dimension(&independent_sets(&mut c, &lms(&g), 2).unwrap()), Some(0));
    assert!(independent_sets(&mut c, &[vec![0, 0]], 2).unwrap().is_empty());
}

#[test]
fn the_degree_rule_frees_x_for_the_twisted_cubic() {
    let mut c = ctx();
    // y − x², z − x³ in targets x, y, z: grevlex shows only {z}, yet {x} is independent and scores best.
    let cubic = vec![
        poly(&mut c, &[(1, &[0, 1, 0]), (-1, &[2, 0, 0])]),
        poly(&mut c, &[(1, &[0, 0, 1]), (-1, &[3, 0, 0])]),
    ];
    let g = grevlex(&mut c, &cubic, 3);
    assert_eq!(independent_sets(&mut c, &lms(&g), 3).unwrap(), vec![0b100]);
    let free = choose_free(&mut c, &g, &cubic, 3).unwrap().unwrap();
    assert_eq!(free.mask, 0b001);
    assert_eq!(free.order, vec![1, 2, 0]);
    // In the order y, z, x: y − x² and z − x³, linear in each dependent.
    let expected = vec![
        poly(&mut c, &[(1, &[1, 0, 0]), (-1, &[0, 0, 2])]),
        poly(&mut c, &[(1, &[0, 1, 0]), (-1, &[0, 0, 3])]),
    ];
    assert_eq!(canon(&mut c, &free.lex.0), canon(&mut c, &expected));
    // Nothing to split: every leading coefficient is constant.
    let s = split(&mut c, &g, &cubic, 3).unwrap().unwrap();
    assert!(s.factors.is_empty());
}

#[test]
fn cyclic_4_splits_into_its_two_curves_and_finite_rests() {
    let mut c = ctx();
    let inputs = cyclic4(&mut c);
    let g = grevlex(&mut c, &inputs, 4);
    let s = split(&mut c, &g, &inputs, 4).unwrap().unwrap();
    // Ties go to the latest target: d is free.
    assert_eq!(s.free.mask, 0b1000);
    assert_eq!(s.free.order, vec![0, 1, 2, 3]);
    // h = d(d⁴ − 1): the factors d, d − 1, d + 1 and d² + 1.
    let factors = vec![
        poly(&mut c, &[(1, &[0, 0, 0, 1])]),
        poly(&mut c, &[(1, &[0, 0, 0, 1]), (-1, &[0, 0, 0, 0])]),
        poly(&mut c, &[(1, &[0, 0, 0, 1]), (1, &[0, 0, 0, 0])]),
        poly(&mut c, &[(1, &[0, 0, 0, 2]), (1, &[0, 0, 0, 0])]),
    ];
    assert_eq!(canon(&mut c, &s.factors), canon(&mut c, &factors));
    // J = ⟨a + c, b + d, c²d² − 1⟩, the two curves.
    let j = vec![
        poly(&mut c, &[(1, &[1, 0, 0, 0]), (1, &[0, 0, 1, 0])]),
        poly(&mut c, &[(1, &[0, 1, 0, 0]), (1, &[0, 0, 0, 1])]),
        poly(&mut c, &[(1, &[0, 0, 2, 2]), (-1, &[0, 0, 0, 0])]),
    ];
    assert_eq!(canon(&mut c, &s.piece.lex.0), canon(&mut c, &j));
    assert!(!s.piece.elimination.is_empty());
}

#[test]
fn example_1_4_splits_into_the_plane_and_the_rest() {
    let mut c = ctx();
    let inputs = vec![poly(&mut c, &[(1, &[1, 1, 0])]), poly(&mut c, &[(1, &[1, 0, 1])])];
    let g = grevlex(&mut c, &inputs, 3);
    let s = split(&mut c, &g, &inputs, 3).unwrap().unwrap();
    assert_eq!(s.free.mask, 0b110);
    let factors = vec![poly(&mut c, &[(1, &[0, 1, 0])]), poly(&mut c, &[(1, &[0, 0, 1])])];
    assert_eq!(canon(&mut c, &s.factors), canon(&mut c, &factors));
    let plane = vec![poly(&mut c, &[(1, &[1, 0, 0])])];
    assert_eq!(canon(&mut c, &s.piece.lex.0), canon(&mut c, &plane));
}

#[test]
fn permutations_round_trip() {
    let mut c = ctx();
    let p = poly(&mut c, &[(3, &[1, 2, 3]), (-1, &[0, 0, 1])]);
    let order = vec![2, 0, 1];
    let q = permute(&p, &order);
    assert_eq!(q[0].e, vec![3, 1, 2]);
    assert_eq!(unpermute(&q, &order), p);
}
