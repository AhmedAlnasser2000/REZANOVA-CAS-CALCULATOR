// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use alloc::vec;
use rezanova_bigint::BigInt;

use super::*;
use crate::algebraic::AlgebraicTower;
use crate::execution::Limits;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 44,
        allocation: 1 << 44,
    })
}

fn replay() -> Ctx {
    let mut c = ctx();
    c.forbid_producers();
    c
}

type T = AlgebraicTower<SymbolicConstants>;
type V = Alg<Element>;
type Relation<'a> = (&'a str, &'a dyn Fn(&mut Ctx, &T) -> Vec<V>);

fn tower(c: &mut Ctx, k: usize, relations: &[Relation<'_>]) -> T {
    let mut t = AlgebraicTower::new(SymbolicConstants::new(k).unwrap());
    for (name, coefficients) in relations {
        let h = t.height();
        let cs = coefficients(c, &t);
        let relation = t.ring(h, name).unwrap().make(c, cs).unwrap();
        crate::alg_factor::extend(c, &mut t, name, relation).unwrap();
    }
    t
}

fn sym(c: &mut Ctx, t: &T, h: usize, i: usize) -> V {
    let v = t.base().symbol(c, i).unwrap();
    t.field(h).unwrap().base(c, v).unwrap()
}

fn int(c: &mut Ctx, t: &T, h: usize, n: i64) -> V {
    t.field(h).unwrap().of_integer(c, &BigInt::from(n)).unwrap()
}

fn generator_at(c: &mut Ctx, t: &T, h: usize, g: usize) -> V {
    let mut v = t.field(g).unwrap().generator(c).unwrap();
    for j in g + 1..=h {
        v = t.field(j).unwrap().embed(c, v).unwrap();
    }
    v
}

/// efactor's result, checked with producers forbidden, and its factor degrees beside Trager's.
fn run(c: &mut Ctx, t: &T, f: &P) -> (Vec<isize>, EfFactorization) {
    let h = t.height();
    let result = efactor(c, t, h, f).unwrap().expect("efactor concludes");
    verify_efactor(&mut replay(), &t.field(h).unwrap(), f, &result).unwrap();
    let mut ours: Vec<isize> = result.factors.iter().map(Poly::degree).collect();
    ours.sort_unstable();
    let trager = crate::alg_factor::factor(c, t, h, f).unwrap().unwrap();
    let mut theirs: Vec<isize> = trager.factors.iter().map(|(g, _)| g.degree()).collect();
    theirs.sort_unstable();
    assert_eq!(ours, theirs, "Trager's factor degrees");
    for g in &result.factors {
        assert!(trager.factors.iter().any(|(h, _)| h == g), "a factor Trager also finds");
    }
    (ours, result)
}

fn poly(c: &mut Ctx, t: &T, cs: Vec<V>) -> P {
    t.ring(t.height(), "x").unwrap().make(c, cs).unwrap()
}

#[test]
fn x_n_minus_c_over_its_radical_field() {
    let c = &mut ctx();
    for n in [4usize, 5, 6] {
        let t = tower(
            c,
            1,
            &[("a", &|c, t| {
                let mut cs = vec![t.field(0).unwrap().zero(); n + 1];
                let s = t.base().symbol(c, 0).unwrap();
                cs[0] = Alg::Base(t.base().neg(c, &s).unwrap());
                cs[n] = t.field(0).unwrap().one();
                cs
            })],
        );
        let mut cs = vec![t.field(1).unwrap().zero(); n + 1];
        let s = sym(c, &t, 1, 0);
        cs[0] = t.field(1).unwrap().neg(c, &s).unwrap();
        cs[n] = t.field(1).unwrap().one();
        let f = poly(c, &t, cs);
        let (degrees, _) = run(c, &t, &f);
        assert_eq!(degrees.iter().sum::<isize>(), n as isize);
        assert!(degrees.contains(&1), "x − α divides xⁿ − c");
    }
}

#[test]
fn denominators_from_the_order_and_from_the_leading_coefficient() {
    let c = &mut ctx();
    // F6: x² − (c + 1) over α² = c³ + c² splits as (x ∓ α/c).
    let t = tower(
        c,
        1,
        &[("a", &|c, t| {
            let q = t.base();
            let s = q.symbol(c, 0).unwrap();
            let s2 = q.mul(c, &s, &s).unwrap();
            let s3 = q.mul(c, &s2, &s).unwrap();
            let sum = q.add(c, &s3, &s2).unwrap();
            vec![
                Alg::Base(q.neg(c, &sum).unwrap()),
                t.field(0).unwrap().zero(),
                t.field(0).unwrap().one(),
            ]
        })],
    );
    let k = t.field(1).unwrap();
    let s = sym(c, &t, 1, 0);
    let one = int(c, &t, 1, 1);
    let s1 = k.add(c, &s, &one).unwrap();
    let neg_s1 = k.neg(c, &s1).unwrap();
    let f = poly(c, &t, vec![neg_s1, k.zero(), k.one()]);
    assert_eq!(run(c, &t, &f).0, vec![1, 1]);
    // F7: (α + 1)x² − αx − cα over α² = c splits, a denominator c − 1 coming from the leading coefficient.
    let t = tower(
        c,
        1,
        &[("a", &|c, t| {
            let s = t.base().symbol(c, 0).unwrap();
            vec![
                Alg::Base(t.base().neg(c, &s).unwrap()),
                t.field(0).unwrap().zero(),
                t.field(0).unwrap().one(),
            ]
        })],
    );
    let k = t.field(1).unwrap();
    let a = generator_at(c, &t, 1, 1);
    let s = sym(c, &t, 1, 0);
    let one = int(c, &t, 1, 1);
    let lead = k.add(c, &a, &one).unwrap();
    let ca = k.mul(c, &s, &a).unwrap();
    let neg_ca = k.neg(c, &ca).unwrap();
    let neg_a = k.neg(c, &a).unwrap();
    let f = poly(c, &t, vec![neg_ca, neg_a, lead]);
    assert_eq!(run(c, &t, &f).0, vec![1, 1]);
}

#[test]
fn a_tower_that_collapses_at_one_point() {
    let c = &mut ctx();
    // F12: x² − (2 + c) − 2·√2·√c over Q(c)(√2)(√c); the point c₀ = 2 collapses the tower and is refused.
    let t = tower(
        c,
        1,
        &[
            ("a", &|c, t| vec![int(c, t, 0, -2), int(c, t, 0, 0), int(c, t, 0, 1)]),
            ("b", &|c, t| {
                let s = sym(c, t, 1, 0);
                let k = t.field(1).unwrap();
                vec![k.neg(c, &s).unwrap(), k.zero(), k.one()]
            }),
        ],
    );
    let k = t.field(2).unwrap();
    let a = generator_at(c, &t, 2, 1);
    let b = generator_at(c, &t, 2, 2);
    let s = sym(c, &t, 2, 0);
    let two = int(c, &t, 2, 2);
    let ab = k.mul(c, &a, &b).unwrap();
    let ab2 = k.mul(c, &ab, &two).unwrap();
    let constant = k.add(c, &two, &s).unwrap();
    let constant = k.add(c, &constant, &ab2).unwrap();
    let neg_constant = k.neg(c, &constant).unwrap();
    let f = poly(c, &t, vec![neg_constant, k.zero(), k.one()]);
    assert_eq!(run(c, &t, &f).0, vec![1, 1]);
}

#[test]
fn irreducible_cases_with_unlucky_points() {
    let c = &mut ctx();
    // x⁴ − 2(2c + 1)x² + 1 over Q(c)(√(c + 2)): irreducible (V₄), unlucky at c₀ = 1, 3, 4.
    let t = tower(
        c,
        1,
        &[("a", &|c, t| {
            let s = t.base().symbol(c, 0).unwrap();
            let two = t.base().of_integer(c, &BigInt::from(2)).unwrap();
            let sum = t.base().add(c, &s, &two).unwrap();
            vec![
                Alg::Base(t.base().neg(c, &sum).unwrap()),
                t.field(0).unwrap().zero(),
                t.field(0).unwrap().one(),
            ]
        })],
    );
    let k = t.field(1).unwrap();
    let s = sym(c, &t, 1, 0);
    let s2 = k.add(c, &s, &s).unwrap();
    let one = int(c, &t, 1, 1);
    let inner = k.add(c, &s2, &one).unwrap();
    let inner2 = k.add(c, &inner, &inner).unwrap();
    let neg_inner2 = k.neg(c, &inner2).unwrap();
    let f = poly(c, &t, vec![one.clone(), k.zero(), neg_inner2, k.zero(), one.clone()]);
    assert_eq!(run(c, &t, &f).0, vec![4]);
    // x⁴ − 2(c + 3)x² + (c − 1)² over Q(c)(√c): irreducible, unlucky at c₀ = 2, 3, 7.
    let t = tower(
        c,
        1,
        &[("a", &|c, t| {
            let s = t.base().symbol(c, 0).unwrap();
            vec![
                Alg::Base(t.base().neg(c, &s).unwrap()),
                t.field(0).unwrap().zero(),
                t.field(0).unwrap().one(),
            ]
        })],
    );
    let k = t.field(1).unwrap();
    let s = sym(c, &t, 1, 0);
    let three = int(c, &t, 1, 3);
    let one = int(c, &t, 1, 1);
    let s3 = k.add(c, &s, &three).unwrap();
    let s3x2 = k.add(c, &s3, &s3).unwrap();
    let sm1 = k.sub(c, &s, &one).unwrap();
    let sq = k.mul(c, &sm1, &sm1).unwrap();
    let neg_s3x2 = k.neg(c, &s3x2).unwrap();
    let f = poly(c, &t, vec![sq, k.zero(), neg_s3x2, k.zero(), one]);
    assert_eq!(run(c, &t, &f).0, vec![4]);
}

#[test]
fn two_constants() {
    let c = &mut ctx();
    // x² − c₁c₂ over Q(c₁, c₂)(√c₁)(√c₂) splits.
    let t = tower(
        c,
        2,
        &[
            ("a", &|c, t| {
                let s = t.base().symbol(c, 0).unwrap();
                vec![
                    Alg::Base(t.base().neg(c, &s).unwrap()),
                    t.field(0).unwrap().zero(),
                    t.field(0).unwrap().one(),
                ]
            }),
            ("b", &|c, t| {
                let s = sym(c, t, 1, 1);
                let k = t.field(1).unwrap();
                vec![k.neg(c, &s).unwrap(), k.zero(), k.one()]
            }),
        ],
    );
    let k = t.field(2).unwrap();
    let s1 = sym(c, &t, 2, 0);
    let s2 = sym(c, &t, 2, 1);
    let p = k.mul(c, &s1, &s2).unwrap();
    let neg_p = k.neg(c, &p).unwrap();
    let f = poly(c, &t, vec![neg_p, k.zero(), k.one()]);
    assert_eq!(run(c, &t, &f).0, vec![1, 1]);
}

#[test]
fn groups_from_a_fine_first_point_are_joined() {
    let c = &mut ctx();
    // x² − (v² + uv + 1) over Q(u, v)(√2) is irreducible, with u, v the constants at exponent indices 0 and 1 (symbols
    // 1 and 0). From the point (5, 0) stage 0 finds x ∓ 1 (v = 0 makes the constant 1); the first grid value u = 2
    // splits it again, as (v + 1)², but u = 3 does not: the groups must be joined (notes 3, Q2), not kept from u = 2.
    let t = tower(
        c,
        2,
        &[("a", &|c, t| vec![int(c, t, 0, -2), int(c, t, 0, 0), int(c, t, 0, 1)])],
    );
    let k = t.field(1).unwrap();
    let u = sym(c, &t, 1, 1);
    let v = sym(c, &t, 1, 0);
    let vv = k.mul(c, &v, &v).unwrap();
    let uv = k.mul(c, &u, &v).unwrap();
    let r = k.add(c, &vv, &uv).unwrap();
    let one = k.one();
    let r = k.add(c, &r, &one).unwrap();
    let neg_r = k.neg(c, &r).unwrap();
    let f = poly(c, &t, vec![neg_r, k.zero(), k.one()]);
    let prepared = crate::ef_point::prepare(c, &t, 1, &f).unwrap();
    let point = crate::ef_point::at_point(c, &prepared, &[BigInt::from(5), BigInt::from(0)])
        .unwrap()
        .expect("a good point");
    assert_eq!(point.factorization.factors.len(), 2);
    let factors = crate::ef_lift::lift(c, &prepared, &point, &t.field(t.height()).unwrap(), &f)
        .unwrap()
        .expect("the lift concludes");
    assert_eq!(factors.len(), 1);
    assert_eq!(factors[0].degree(), 2);
    assert_eq!(run(c, &t, &f).0, vec![2]);
}

#[test]
fn a_grid_point_where_the_inherited_images_meet_is_skipped() {
    let c = &mut ctx();
    // x² − (u − 2)²·v over Q(u, v)(√2) is irreducible (v to the first power). From (5, 1) stage 0 finds x ∓ (u − 2);
    // at the first grid value u = 2 both images are x, so the image of f′ is not square-free there and the point is
    // skipped (the third outside review's Fixture 1, moved onto the grid).
    let t = tower(
        c,
        2,
        &[("a", &|c, t| vec![int(c, t, 0, -2), int(c, t, 0, 0), int(c, t, 0, 1)])],
    );
    let k = t.field(1).unwrap();
    let u = sym(c, &t, 1, 1);
    let v = sym(c, &t, 1, 0);
    let two = int(c, &t, 1, 2);
    let w = k.sub(c, &u, &two).unwrap();
    let ww = k.mul(c, &w, &w).unwrap();
    let r = k.mul(c, &ww, &v).unwrap();
    let neg_r = k.neg(c, &r).unwrap();
    let f = poly(c, &t, vec![neg_r, k.zero(), k.one()]);
    let prepared = crate::ef_point::prepare(c, &t, 1, &f).unwrap();
    let point = crate::ef_point::at_point(c, &prepared, &[BigInt::from(5), BigInt::from(1)])
        .unwrap()
        .expect("a good point");
    assert_eq!(point.factorization.factors.len(), 2);
    let factors = crate::ef_lift::lift(c, &prepared, &point, &t.field(t.height()).unwrap(), &f)
        .unwrap()
        .expect("the lift concludes");
    assert_eq!(factors.len(), 1);
    let (_, result) = run(c, &t, &f);
    // Proved by places alone (certificate (b)); the certificate survives the proof wire.
    assert!(
        matches!(&result.certificate.proof, Proof::Patterns(p) if p[0].points.is_empty() && !p[0].places.is_empty())
    );
    use crate::proof::ef_wire::{efactor_factorization, read_efactor_factorization};
    let node = efactor_factorization(&result).unwrap();
    let back = read_efactor_factorization(c, &t, 1, &node).unwrap();
    assert_eq!(efactor_factorization(&back).unwrap(), node);
    verify_efactor(&mut replay(), &t.field(1).unwrap(), &f, &back).unwrap();
    // A place whose root is moved is refused.
    let mut forged = back.clone();
    if let Proof::Patterns(p) = &mut forged.certificate.proof {
        p[0].places[0].root = (p[0].places[0].root + 1) % p[0].places[0].prime;
    }
    assert!(verify_efactor(&mut replay(), &t.field(1).unwrap(), &f, &forged).is_err());
}

#[test]
fn the_cap_is_exact_on_a_non_monic_input() {
    let c = &mut ctx();
    // The third outside review's Fixture 4: θ² = c² + 1, f = (θ − c)x² − (c³(θ − c) + 1)x + c³ = ((θ − c)x − 1)(x − c³),
    // monic factors x − (θ + c) and x − c³. M·(x − c³) has degree 5 in c; the Gauss-norm cap gives exactly 5.
    let t = tower(
        c,
        1,
        &[("a", &|c, t| {
            let s = t.base().symbol(c, 0).unwrap();
            let ss = t.base().mul(c, &s, &s).unwrap();
            let one = t.base().one();
            let ss1 = t.base().add(c, &ss, &one).unwrap();
            vec![
                Alg::Base(t.base().neg(c, &ss1).unwrap()),
                t.field(0).unwrap().zero(),
                t.field(0).unwrap().one(),
            ]
        })],
    );
    let k = t.field(1).unwrap();
    let theta = generator_at(c, &t, 1, 1);
    let s = sym(c, &t, 1, 0);
    let lead = k.sub(c, &theta, &s).unwrap();
    let s2 = k.mul(c, &s, &s).unwrap();
    let s3 = k.mul(c, &s2, &s).unwrap();
    let t1 = k.mul(c, &s3, &lead).unwrap();
    let one = k.one();
    let t1 = k.add(c, &t1, &one).unwrap();
    let middle = k.neg(c, &t1).unwrap();
    let f = poly(c, &t, vec![s3, middle, lead]);
    let prepared = crate::ef_point::prepare(c, &t, 1, &f).unwrap();
    assert_eq!(crate::ef_lift::caps(&prepared, 1), Some(vec![5]));
    assert_eq!(run(c, &t, &f).0, vec![1, 1]);
}

/// x^n − c over Q(c)(c^{1/n}).
fn radical(c: &mut Ctx, n: usize) -> (T, P) {
    let t = tower(
        c,
        1,
        &[("a", &|c, t| {
            let mut cs = vec![t.field(0).unwrap().zero(); n + 1];
            let s = t.base().symbol(c, 0).unwrap();
            cs[0] = Alg::Base(t.base().neg(c, &s).unwrap());
            cs[n] = t.field(0).unwrap().one();
            cs
        })],
    );
    let k = t.field(1).unwrap();
    let s = sym(c, &t, 1, 0);
    let mut cs = vec![k.zero(); n + 1];
    cs[0] = k.neg(c, &s).unwrap();
    cs[n] = k.one();
    let f = poly(c, &t, cs);
    (t, f)
}

fn sizes(groups: &[Vec<usize>]) -> Vec<usize> {
    let mut out: Vec<usize> = groups.iter().map(Vec::len).collect();
    out.sort_unstable();
    out
}

#[test]
fn systems_a_and_b_find_the_true_groups() {
    let c = &mut ctx();
    // x⁶ − c at c₀ = −3: six linear local factors (√−3 ∈ Q((−3)^{1/6})), true factors of degrees 1, 1, 2, 2.
    let (t, f) = radical(c, 6);
    let prepared = crate::ef_point::prepare(c, &t, 1, &f).unwrap();
    let point = crate::ef_point::at_point(c, &prepared, &[BigInt::from(-3)])
        .unwrap()
        .expect("a good point");
    assert_eq!(point.factorization.factors.len(), 6);
    let (_, a, b) = crate::ef_lift::kernels_at(c, &prepared, &point, 1).unwrap();
    assert_eq!(sizes(&a.expect("System A's partition at σ_B")), vec![1, 1, 2, 2]);
    assert_eq!(sizes(&b.expect("System B's partition at σ_B")), vec![1, 1, 2, 2]);
}

#[test]
fn twelve_local_factors_recombine_by_linear_algebra() {
    let c = &mut ctx();
    // x¹² − c at c₀ = −36: twelve linear local factors, more than the subset limit; six true factors (Φ_d(x/α)).
    let (t, f) = radical(c, 12);
    let prepared = crate::ef_point::prepare(c, &t, 1, &f).unwrap();
    let point = crate::ef_point::at_point(c, &prepared, &[BigInt::from(-36)])
        .unwrap()
        .expect("a good point");
    assert_eq!(point.factorization.factors.len(), 12);
    let factors = crate::ef_lift::lift(c, &prepared, &point, &t.field(t.height()).unwrap(), &f)
        .unwrap()
        .expect("the lift concludes");
    let mut degrees: Vec<isize> = factors.iter().map(Poly::degree).collect();
    degrees.sort_unstable();
    assert_eq!(degrees, vec![1, 1, 2, 2, 2, 4]);
    let (_, _, b) = crate::ef_lift::kernels_at(c, &prepared, &point, 1).unwrap();
    assert_eq!(sizes(&b.expect("System B's partition at σ_B")), vec![1, 1, 2, 2, 2, 4]);
}

/// [−e, 0, 1] at height h: the relation α² = e.
fn square_root(c: &mut Ctx, t: &T, h: usize, e: V) -> Vec<V> {
    let k = t.field(h).unwrap();
    let neg = k.neg(c, &e).unwrap();
    vec![neg, k.zero(), k.one()]
}

/// c_i^n at height h.
fn power(c: &mut Ctx, t: &T, h: usize, i: usize, n: u32) -> V {
    let k = t.field(h).unwrap();
    let s = sym(c, t, h, i);
    let mut out = k.one();
    for _ in 0..n {
        out = k.mul(c, &out, &s).unwrap();
    }
    out
}

/// x² − e at height h.
fn x2_minus(c: &mut Ctx, t: &T, h: usize, e: &V) -> P {
    let k = t.field(h).unwrap();
    let neg = k.neg(c, e).unwrap();
    poly(c, t, vec![neg, k.zero(), k.one()])
}

#[test]
fn denominators_c_and_c6_and_the_p3_counterexample() {
    let c = &mut ctx();
    // α² = c³ (Javadi–Monagan's Ex. 4): x² − c = (x ∓ α/c).
    let t = tower(
        c,
        1,
        &[("a", &|c, t| {
            let e = power(c, t, 0, 0, 3);
            square_root(c, t, 0, e)
        })],
    );
    let e = sym(c, &t, 1, 0);
    let f = x2_minus(c, &t, 1, &e);
    assert_eq!(run(c, &t, &f).0, vec![1, 1]);
    // α² = c¹³: x² − c = (x ∓ α/c⁶), the defect c⁶ sharp.
    let t = tower(
        c,
        1,
        &[("a", &|c, t| {
            let e = power(c, t, 0, 0, 13);
            square_root(c, t, 0, e)
        })],
    );
    let e = sym(c, &t, 1, 0);
    let f = x2_minus(c, &t, 1, &e);
    assert_eq!(run(c, &t, &f).0, vec![1, 1]);
    // P3's counterexample (α² = c): f = (c⁴x² − c²x − (c + 1))·(c²x − α), the quadratic irreducible.
    let t = tower(
        c,
        1,
        &[("a", &|c, t| {
            let e = sym(c, t, 0, 0);
            square_root(c, t, 0, e)
        })],
    );
    let k = t.field(1).unwrap();
    let (c2, c4, s) = (power(c, &t, 1, 0, 2), power(c, &t, 1, 0, 4), sym(c, &t, 1, 0));
    let one = k.one();
    let s1 = k.add(c, &s, &one).unwrap();
    let (n1, n2) = (k.neg(c, &s1).unwrap(), k.neg(c, &c2).unwrap());
    let quadratic = poly(c, &t, vec![n1, n2, c4]);
    let alpha = generator_at(c, &t, 1, 1);
    let na = k.neg(c, &alpha).unwrap();
    let linear = poly(c, &t, vec![na, c2]);
    let f = t.ring(1, "x").unwrap().mul(c, &quadratic, &linear).unwrap();
    assert_eq!(run(c, &t, &f).0, vec![1, 2]);
}

#[test]
fn thin_sets_unlucky_points_and_a_two_level_collapse() {
    let c = &mut ctx();
    // α² = c₁c₂: x² − (c₁² + c₂²) is irreducible, unlucky at every Pythagorean point.
    let t = tower(
        c,
        2,
        &[("a", &|c, t| {
            let k = t.field(0).unwrap();
            let (a, b) = (sym(c, t, 0, 0), sym(c, t, 0, 1));
            let e = k.mul(c, &a, &b).unwrap();
            square_root(c, t, 0, e)
        })],
    );
    let k = t.field(1).unwrap();
    let (a2, b2) = (power(c, &t, 1, 0, 2), power(c, &t, 1, 1, 2));
    let e = k.add(c, &a2, &b2).unwrap();
    let f = x2_minus(c, &t, 1, &e);
    assert_eq!(run(c, &t, &f).0, vec![2]);
    // √c: x⁴ − 2(c + 3)x² + (c − 1)² is irreducible, unlucky at c₀ = 2, 3, 7.
    let t = tower(
        c,
        1,
        &[("a", &|c, t| {
            let e = sym(c, t, 0, 0);
            square_root(c, t, 0, e)
        })],
    );
    let k = t.field(1).unwrap();
    let s = sym(c, &t, 1, 0);
    let (one, three) = (k.one(), int(c, &t, 1, 3));
    let m1 = k.sub(c, &s, &one).unwrap();
    let m1s = k.mul(c, &m1, &m1).unwrap();
    let p3 = k.add(c, &s, &three).unwrap();
    let two = int(c, &t, 1, -2);
    let middle = k.mul(c, &two, &p3).unwrap();
    let f = poly(c, &t, vec![m1s, k.zero(), middle, k.zero(), k.one()]);
    assert_eq!(run(c, &t, &f).0, vec![4]);
    // √c, √(c + 1), collapsing at c₀ = 3: x² − c(c + 1) = (x ∓ α₁α₂).
    let t = tower(
        c,
        1,
        &[
            ("a", &|c, t| {
                let e = sym(c, t, 0, 0);
                square_root(c, t, 0, e)
            }),
            ("b", &|c, t| {
                let k = t.field(1).unwrap();
                let s = sym(c, t, 1, 0);
                let one = k.one();
                let e = k.add(c, &s, &one).unwrap();
                square_root(c, t, 1, e)
            }),
        ],
    );
    let k = t.field(2).unwrap();
    let s = sym(c, &t, 2, 0);
    let one = k.one();
    let s1 = k.add(c, &s, &one).unwrap();
    let e = k.mul(c, &s, &s1).unwrap();
    let f = x2_minus(c, &t, 2, &e);
    assert_eq!(run(c, &t, &f).0, vec![1, 1]);
}

#[test]
fn a_bivariate_defect_and_a_cross_level_denominator() {
    let c = &mut ctx();
    // α² = c₁(c₁ + c₂)²: x² − c₁ = (x ∓ α/(c₁ + c₂)), the defect c₁ + c₂ in both constants.
    let t = tower(
        c,
        2,
        &[("a", &|c, t| {
            let k = t.field(0).unwrap();
            let (a, b) = (sym(c, t, 0, 0), sym(c, t, 0, 1));
            let ab = k.add(c, &a, &b).unwrap();
            let ab2 = k.mul(c, &ab, &ab).unwrap();
            let e = k.mul(c, &a, &ab2).unwrap();
            square_root(c, t, 0, e)
        })],
    );
    let e = sym(c, &t, 1, 0);
    let f = x2_minus(c, &t, 1, &e);
    assert_eq!(run(c, &t, &f).0, vec![1, 1]);
    // α₁² = c₁c₂, α₂² = c₂c₃: x² − c₁c₃ = (x ∓ α₁α₂/c₂), a denominator only the joint discriminant shows (spec §13's
    // amendment). Checked by replay; Trager's norms over three constants are left out for time.
    let t = tower(
        c,
        3,
        &[
            ("a", &|c, t| {
                let k = t.field(0).unwrap();
                let (a, b) = (sym(c, t, 0, 0), sym(c, t, 0, 1));
                let e = k.mul(c, &a, &b).unwrap();
                square_root(c, t, 0, e)
            }),
            ("b", &|c, t| {
                let k = t.field(1).unwrap();
                let (b, d) = (sym(c, t, 1, 1), sym(c, t, 1, 2));
                let e = k.mul(c, &b, &d).unwrap();
                square_root(c, t, 1, e)
            }),
        ],
    );
    let k = t.field(2).unwrap();
    let (a, d) = (sym(c, &t, 2, 0), sym(c, &t, 2, 2));
    let e = k.mul(c, &a, &d).unwrap();
    let f = x2_minus(c, &t, 2, &e);
    let result = efactor(c, &t, 2, &f).unwrap().expect("efactor concludes");
    verify_efactor(&mut replay(), &k, &f, &result).unwrap();
    assert_eq!(result.factors.iter().map(Poly::degree).collect::<Vec<_>>(), vec![1, 1]);
}

#[test]
fn the_jacobian_trap_at_two_is_refused() {
    let c = &mut ctx();
    // α² = 4c + 1: x² − x − c = (x − (1 + α)/2)(x − (1 − α)/2). At p = 2, c₀ = 1 the image x² + x + 1 is irreducible
    // over F₂, but χ_T = 2T vanishes there: a pattern proof using that place must be refused.
    let t = tower(
        c,
        1,
        &[("a", &|c, t| {
            let k = t.field(0).unwrap();
            let s = sym(c, t, 0, 0);
            let four = int(c, t, 0, 4);
            let one = k.one();
            let s4 = k.mul(c, &four, &s).unwrap();
            let e = k.add(c, &s4, &one).unwrap();
            square_root(c, t, 0, e)
        })],
    );
    let k = t.field(1).unwrap();
    let s = sym(c, &t, 1, 0);
    let (ns, minus_one) = (k.neg(c, &s).unwrap(), int(c, &t, 1, -1));
    let f = poly(c, &t, vec![ns, minus_one, k.one()]);
    let (degrees, good) = run(c, &t, &f);
    assert_eq!(degrees, vec![1, 1]);
    let forged = EfFactorization {
        unit: good.unit.clone(),
        factors: vec![f.clone()],
        certificate: Efactor {
            field: good.certificate.field.clone(),
            input: good.certificate.input.clone(),
            proof: Proof::Patterns(vec![FactorPatterns {
                points: Vec::new(),
                places: vec![crate::ef_patterns::PlaceEvidence {
                    point: vec![BigInt::from(1)],
                    prime: 2,
                    root: 1,
                }],
            }]),
        },
    };
    assert!(verify_efactor(&mut replay(), &k, &f, &forged).is_err());
}

#[test]
fn consistent_forgeries_are_refused() {
    let c = &mut ctx();
    // x⁴ − c over Q(c)(c^{1/4}) has three factors; each forgery claims two, x² − α² and x² + α², whose product is f.
    let (t, f) = radical(c, 4);
    let (_, good) = run(c, &t, &f);
    let k = t.field(1).unwrap();
    let ring = t.ring(1, "x").unwrap();
    let linear: Vec<&P> = good.factors.iter().filter(|g| g.degree() == 1).collect();
    assert_eq!(linear.len(), 2);
    let merged = vec![
        ring.mul(c, linear[0], linear[1]).unwrap(),
        good.factors.iter().find(|g| g.degree() == 2).unwrap().clone(),
    ];
    let forged = |input: P, evidence: PointEvidence| EfFactorization {
        unit: good.unit.clone(),
        factors: merged.clone(),
        certificate: Efactor {
            field: good.certificate.field.clone(),
            input,
            proof: Proof::Count(evidence),
        },
    };
    // Another polynomial's valid certificate: g = (x² + α²)(x² + 3α²) has two image factors at c₀ = 2.
    let alpha = generator_at(c, &t, 1, 1);
    let a2 = k.mul(c, &alpha, &alpha).unwrap();
    let three = int(c, &t, 1, 3);
    let a2_3 = k.mul(c, &three, &a2).unwrap();
    let g1 = poly(c, &t, vec![a2, k.zero(), k.one()]);
    let g2 = poly(c, &t, vec![a2_3, k.zero(), k.one()]);
    let g = ring.mul(c, &g1, &g2).unwrap();
    let prepared = crate::ef_point::prepare(c, &t, 1, &g).unwrap();
    let point = crate::ef_point::at_point(c, &prepared, &[BigInt::from(2)])
        .unwrap()
        .expect("a good point");
    assert_eq!(point.factorization.factors.len(), 2);
    let evidence = PointEvidence {
        point: point.point,
        field: point.field,
        factorization: point.factorization,
    };
    assert!(verify_efactor(&mut replay(), &k, &f, &forged(prepared.input.clone(), evidence)).is_err());
    // A point field that is not χ(c₀, T): over Q(ζ₈) the image x⁴ − 2 = (x² − √2)(x² + √2) has two factors.
    let mut l = AlgebraicTower::new(RationalField);
    let one = Alg::Base(crate::rational::Rational::one());
    let zero = Alg::Base(crate::rational::Rational::zero());
    let relation = l
        .ring(0, "g")
        .unwrap()
        .make(c, vec![one.clone(), zero.clone(), zero.clone(), zero, one])
        .unwrap();
    l.extend(c, "g", relation).unwrap();
    let lk = l.top();
    let (m2, z, u) = (lk.of_integer(c, &BigInt::from(-2)).unwrap(), lk.zero(), lk.one());
    let image = l
        .ring(1, "x")
        .unwrap()
        .make(c, vec![m2, z.clone(), z.clone(), z, u])
        .unwrap();
    let factorization = crate::rel_factor::factor_over_number_field(c, &lk, &image).unwrap();
    assert_eq!(factorization.factors.len(), 2);
    let evidence = PointEvidence {
        point: vec![BigInt::from(2)],
        field: l.clone(),
        factorization,
    };
    assert!(verify_efactor(&mut replay(), &k, &f, &forged(good.certificate.input.clone(), evidence)).is_err());
}

#[test]
fn tampered_certificates_are_refused() {
    let c = &mut ctx();
    let t = tower(
        c,
        1,
        &[("a", &|c, t| {
            let s = t.base().symbol(c, 0).unwrap();
            vec![
                Alg::Base(t.base().neg(c, &s).unwrap()),
                t.field(0).unwrap().zero(),
                t.field(0).unwrap().one(),
            ]
        })],
    );
    let k = t.field(1).unwrap();
    let s = sym(c, &t, 1, 0);
    let mut cs = vec![k.zero(); 5];
    cs[0] = k.neg(c, &s).unwrap();
    cs[4] = k.one();
    let f = poly(c, &t, cs);
    let (_, good) = run(c, &t, &f);
    // Claim the product irreducible: the point's factor count refuses it.
    let ring = t.ring(1, "x").unwrap();
    let mut merged = good.clone();
    merged.factors = vec![monic(c, &ring, &f).unwrap()];
    assert!(verify_efactor(&mut replay(), &k, &f, &merged).is_err());
    // Move the point: L no longer matches χ(c₀, T).
    let mut moved = good.clone();
    if let Proof::Count(e) = &mut moved.certificate.proof {
        e.point[0] = &e.point[0] + &BigInt::ONE;
    }
    assert!(verify_efactor(&mut replay(), &k, &f, &moved).is_err());
    // A presented input that is not the image of f.
    let mut input = good.clone();
    let ring_p = input.certificate.field.ring(1, "x").unwrap();
    let x = ring_p.x(c).unwrap();
    input.certificate.input = ring_p.mul(c, &input.certificate.input, &x).unwrap();
    assert!(verify_efactor(&mut replay(), &k, &f, &input).is_err());
    // An irreducibility claim for the reducible f with valid places: a proper degree stays reachable.
    let prepared = crate::ef_point::prepare(c, &t, 1, &f).unwrap();
    let lead = prepared.coordinates.last().cloned().unwrap();
    let places = crate::ef_patterns::find_places(c, &prepared.chi, &lead, &prepared.coordinates, 1, 4, 24).unwrap();
    assert!(!places.is_empty());
    let claimed = EfFactorization {
        unit: good.unit.clone(),
        factors: vec![monic(c, &ring, &f).unwrap()],
        certificate: Efactor {
            field: good.certificate.field.clone(),
            input: good.certificate.input.clone(),
            proof: Proof::Patterns(vec![FactorPatterns {
                points: Vec::new(),
                places: places.into_iter().map(|(p, _)| p).collect(),
            }]),
        },
    };
    assert!(verify_efactor(&mut replay(), &k, &f, &claimed).is_err());
    // On the wire, a presented level whose combination or inverse is forged does not read.
    use crate::proof::encode::N;
    use crate::proof::tree::Node;
    let node = crate::proof::ef_wire::efactor_factorization(&good).unwrap();
    let edit = |n: &N, at: usize, f: &dyn Fn(&N) -> N| -> N {
        let Node::List(xs) = &**n else { panic!("a list") };
        let mut ys = xs.clone();
        ys[at] = f(&ys[at]);
        alloc::rc::Rc::new(Node::List(ys))
    };
    let combination = edit(&node, 2, &|p| {
        edit(p, 2, &|_| crate::proof::encode::ints(&[BigInt::from(2)]))
    });
    assert!(crate::proof::ef_wire::read_efactor_factorization(c, &t, 1, &combination).is_err());
    let inverse = edit(&node, 2, &|p| {
        edit(p, 3, &|m| {
            edit(m, 0, &|row| {
                edit(row, 0, &|e| {
                    let Node::Element(arity, v) = &**e else {
                        panic!("a value")
                    };
                    let one = t.base().one();
                    let w = t.base().add(&mut ctx(), v, &one).unwrap();
                    alloc::rc::Rc::new(Node::Element(*arity, w))
                })
            })
        })
    });
    assert!(crate::proof::ef_wire::read_efactor_factorization(c, &t, 1, &inverse).is_err());
}

/// A proof's kind, for the timing printout.
fn describe(proof: &Proof) -> alloc::string::String {
    match proof {
        Proof::Count(_) => "count".into(),
        Proof::Patterns(each) => {
            let points: usize = each.iter().map(|p| p.points.len()).sum();
            let places: usize = each.iter().map(|p| p.places.len()).sum();
            alloc::format!("patterns ({points} points, {places} places)")
        }
    }
}

/// G2c's exit evidence, run by hand (`--ignored --nocapture`): xⁿ − c and xⁿ − (c + 1) over Q(c)(c^{1/n}), and
/// x² − c₁c₂c₃ over Q(c₁, c₂, c₃)(√c₁)(√c₂)(√c₃), each factored and checked with producers forbidden. Today's route
/// (Trager's norm over Q(c)) took 0.67 s at n = 6 and 20.7 s at n = 9, did not finish at n = 11, and took 15.8 s on
/// the three constants.
#[test]
#[ignore]
fn families_timed() {
    extern crate std;
    let top: usize = std::env::var("G2C_TOP").ok().and_then(|v| v.parse().ok()).unwrap_or(16);
    for shift in [0i64, 1] {
        for n in 4..=top.min(if std::env::var("G2C_SKIP").is_ok() { 3 } else { top }) {
            let c = &mut ctx();
            let t = tower(
                c,
                1,
                &[("a", &|c, t| {
                    let mut cs = vec![t.field(0).unwrap().zero(); n + 1];
                    let s = t.base().symbol(c, 0).unwrap();
                    cs[0] = Alg::Base(t.base().neg(c, &s).unwrap());
                    cs[n] = t.field(0).unwrap().one();
                    cs
                })],
            );
            let k = t.field(1).unwrap();
            let mut cs = vec![k.zero(); n + 1];
            let s = sym(c, &t, 1, 0);
            let offset = int(c, &t, 1, shift);
            let shifted = k.add(c, &s, &offset).unwrap();
            cs[0] = k.neg(c, &shifted).unwrap();
            cs[n] = k.one();
            let f = poly(c, &t, cs);
            for off in [false, true] {
                NO_PATTERNS.with(|f| f.set(off));
                let tag = if off { "patterns off" } else { "patterns on" };
                let start = std::time::Instant::now();
                let result = efactor(c, &t, 1, &f).unwrap();
                let produced = start.elapsed().as_millis();
                let Some(result) = result else {
                    std::eprintln!("x^{n} − (c + {shift}) [{tag}]: efactor did not conclude ({produced} ms)");
                    continue;
                };
                verify_efactor(&mut replay(), &k, &f, &result).unwrap();
                std::eprintln!(
                    "x^{n} − (c + {shift}) [{tag}]: {} factors, {}, factor {produced} ms, total {} ms",
                    result.factors.len(),
                    describe(&result.certificate.proof),
                    start.elapsed().as_millis()
                );
            }
            NO_PATTERNS.with(|f| f.set(false));
        }
    }
    let c = &mut ctx();
    let level = |i: usize| {
        move |c: &mut Ctx, t: &T| {
            let h = t.height();
            let s = sym(c, t, h, i);
            let k = t.field(h).unwrap();
            vec![k.neg(c, &s).unwrap(), k.zero(), k.one()]
        }
    };
    let (l0, l1, l2) = (level(0), level(1), level(2));
    let t = tower(c, 3, &[("a", &l0), ("b", &l1), ("d", &l2)]);
    let k = t.field(3).unwrap();
    let (s1, s2, s3) = (sym(c, &t, 3, 0), sym(c, &t, 3, 1), sym(c, &t, 3, 2));
    let p = k.mul(c, &s1, &s2).unwrap();
    let p = k.mul(c, &p, &s3).unwrap();
    let neg = k.neg(c, &p).unwrap();
    let f = poly(c, &t, vec![neg, k.zero(), k.one()]);
    for off in [false, true] {
        NO_PATTERNS.with(|f| f.set(off));
        let tag = if off { "patterns off" } else { "patterns on" };
        let start = std::time::Instant::now();
        let result = efactor(c, &t, 3, &f).unwrap().expect("efactor concludes");
        let produced = start.elapsed().as_millis();
        verify_efactor(&mut replay(), &k, &f, &result).unwrap();
        std::eprintln!(
            "x^2 − c1c2c3 [{tag}]: {} factors, {}, factor {produced} ms, total {} ms",
            result.factors.len(),
            describe(&result.certificate.proof),
            start.elapsed().as_millis()
        );
    }
    NO_PATTERNS.with(|f| f.set(false));
}
