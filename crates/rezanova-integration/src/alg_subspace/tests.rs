// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L48 tests: the second outside review's level-2 vectors recomputed (y² = x³ + 17, P = (−2, 3), p = 5, D₀ = 2·(x)∞:
//! every matrix of the first add-flip, the chain to N = 3, the end test), our start's point L(3(x)∞ − 2P) on both
//! curves, the torsion divisor on y² = x³ + 1 refused, and forged data refused.

use super::*;
use crate::execution::Limits;
use crate::fq::Fq;
use crate::gr::Gr;
use crate::poly::PolyRing;
use rezanova_bigint::BigInt;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

/// y² = x³ + c over Z/25: η = (1, y), weights (0, 2).
fn curve(c: &mut Ctx, constant: i64) -> LiftedCurve {
    curve_at(c, 5, 2, constant)
}

/// y² = x³ + c over Z/p^level.
fn curve_at(c: &mut Ctx, p: u64, level: u32, constant: i64) -> LiftedCurve {
    let prime = Fq::prime(c, &BigInt::from(p)).unwrap();
    let ring = PolyRing::new(prime.clone(), "beta").unwrap();
    let m = ring.make(c, vec![FqE::W(0), FqE::W(1)]).unwrap();
    let field = Fq::extension_proven(c, &prime, "beta", &m).unwrap();
    let gr = Gr::new(c, &prime, &field, level, &[BigInt::ZERO, BigInt::from(1u64)]).unwrap();
    let x = PolyRing::new(gr.clone(), "x").unwrap();
    let e1 = gr.of_integer(c, &BigInt::from(1u64)).unwrap();
    let e0 = gr.zero();
    let ec = gr.of_integer(c, &BigInt::from(constant)).unwrap();
    let one = x.make(c, vec![e1.clone()]).unwrap();
    let cubic = x.make(c, vec![ec, e0.clone(), e0, e1]).unwrap();
    let z = x.zero();
    // eta[a][i][b]: the i-th coordinate of η_a·η_b.
    let eta = vec![
        vec![vec![one.clone(), z.clone()], vec![z.clone(), one.clone()]],
        vec![vec![z.clone(), cubic], vec![one.clone(), z.clone()]],
    ];
    LiftedCurve {
        x,
        n: 2,
        weights: vec![0, 2],
        genus: 1,
        eta,
        to_order: vec![vec![one.clone(), z.clone()], vec![z, one]],
    }
}

fn sys(c: &mut Ctx, lc: &LiftedCurve, level: usize, pivots: &[usize], block: &[&[i64]]) -> Systematic {
    let g = ring(lc);
    Systematic {
        level,
        pivots: pivots.to_vec(),
        block: block
            .iter()
            .map(|r| r.iter().map(|v| g.of_integer(c, &BigInt::from(*v)).unwrap()).collect())
            .collect(),
    }
}

/// L(m·(x)∞ − P) for a point P = (a, b) by its evaluation kernel.
fn minus_point(c: &mut Ctx, lc: &LiftedCurve, m: usize, a: i64, b: i64) -> Systematic {
    let g = ring(lc);
    let n = dim(lc, m);
    let mut row = Vec::with_capacity(n);
    for j in 0..=m {
        row.push(g.of_integer(c, &BigInt::from(a).pow(j as u64)).unwrap());
    }
    for j in 0..m - 1 {
        row.push(
            g.of_integer(c, &(BigInt::from(a).pow(j as u64) * BigInt::from(b)))
                .unwrap(),
        );
    }
    let k = kernel(c, g, &[row], n).unwrap();
    span(c, lc, &k, m).unwrap()
}

/// W_(E_P) = L(3(x)∞ − 2P) ⊂ V(4): E_P = 2P + 2·O, [E_P − D₀] = 2·[P − O] (our start, n = 2, d_P = 1, r₀ = 2).
fn point(c: &mut Ctx, lc: &LiftedCurve, a: i64, b: i64) -> Systematic {
    let l2 = minus_point(c, lc, 2, a, b);
    let p = make_product(c, lc, &l2, &l2).unwrap();
    check_product(c, lc, &l2, &l2, &p, dim(lc, 4) - 2).unwrap();
    let one = monomial(lc, 0).unwrap();
    let x1 = monomial(lc, 1).unwrap();
    let w = make_division(c, lc, 3, &[(one.clone(), 0), (x1.clone(), 1)], &p.space).unwrap();
    check_division(c, lc, &w, &[(one, 0), (x1, 1)], &p.space).unwrap();
    let embedded: Vec<Vector> = w.basis(lc).iter().map(|v| embed(c, lc, v, 3, 4).unwrap()).collect();
    span(c, lc, &embedded, 4).unwrap()
}

fn origin(c: &mut Ctx, lc: &LiftedCurve) -> Systematic {
    let vs: Vec<Vector> = (0..dim(lc, 2))
        .map(|i| {
            let mut v = vec![ring(lc).zero(); dim(lc, 2)];
            v[i] = ring(lc).one();
            embed(c, lc, &v, 2, 4).unwrap()
        })
        .collect();
    span(c, lc, &vs, 4).unwrap()
}

fn step(c: &mut Ctx, lc: &LiftedCurve, model: &Model, a: &Systematic, b: &Systematic) -> (AddFlip, Systematic) {
    let s = make_addflip(c, lc, model, a, b).unwrap();
    check_addflip(c, lc, model, a, b, &s).unwrap();
    let r = s.result.clone();
    (s, r)
}

#[test]
fn the_reviews_level_two_chain_recomputed() {
    let c = &mut ctx();
    let lc = curve(c, 17);
    let model = Model::new(&lc, 2).unwrap();
    let w1 = sys(
        c,
        &lc,
        4,
        &[0, 1, 2, 3],
        &[&[0, 0, 0, 0], &[8, 0, 18, 11], &[0, 8, 16, 0], &[0, 0, 0, 0]],
    );
    let (af1, w2) = step(c, &lc, &model, &w1, &w1);
    assert_eq!(af1.product.space.pivots, vec![0, 1, 2, 3, 4, 5, 6, 9]);
    let expected12 = sys(
        c,
        &lc,
        8,
        &[0, 1, 2, 3, 4, 5, 6, 9],
        &[
            &[0; 8],
            &[0; 8],
            &[10, 10, 21, 9, 9, 4, 16, 24],
            &[5, 0, 14, 12, 0, 5, 13, 7],
            &[9, 0, 22, 2, 0, 3, 17, 6],
            &[15, 19, 1, 1, 6, 24, 24, 11],
            &[0; 8],
            &[0; 8],
        ],
    );
    assert_eq!(af1.product.space, expected12);
    let quotient = sys(
        c,
        &lc,
        6,
        &[0, 1, 2, 3],
        &[
            &[19, 1, 1, 6],
            &[0; 4],
            &[0; 4],
            &[11, 0, 13, 8],
            &[20, 19, 17, 5],
            &[7, 0, 5, 18],
            &[0; 4],
            &[0; 4],
        ],
    );
    assert_eq!(af1.quotient, quotient);
    let expected2 = sys(
        c,
        &lc,
        4,
        &[0, 1, 2, 3],
        &[&[19, 23, 6, 17], &[11, 19, 5, 3], &[20, 21, 7, 23], &[7, 10, 4, 5]],
    );
    assert_eq!(w2, expected2);
    let w0 = origin(c, &lc);
    let (_, w3) = step(c, &lc, &model, &w2, &w0);
    let expected3 = sys(
        c,
        &lc,
        4,
        &[0, 1, 2, 3],
        &[&[19, 1, 1, 6], &[11, 0, 13, 8], &[20, 19, 17, 5], &[7, 0, 5, 18]],
    );
    assert_eq!(w3, expected3);
    let (_, wf) = step(c, &lc, &model, &w3, &w1);
    let expected_f = sys(
        c,
        &lc,
        4,
        &[0, 1, 2, 3],
        &[&[11, 19, 24, 23], &[6, 7, 14, 2], &[0, 6, 4, 17], &[17, 1, 20, 3]],
    );
    assert_eq!(wf, expected_f);
    let end = make_end(c, &lc, &model, &wf).unwrap().expect("non-torsion at level 2");
    check_end(c, &lc, &model, &wf, &end).unwrap();
    // The review's own certificate also passes: F₀ = 4 + 2x + 2x² + y, λ = (3, 0, 2, 1; 0, 0, 0, 0).
    let g = ring(&lc);
    let f0 = [4, 2, 2, 1]
        .iter()
        .map(|v| g.of_integer(c, &BigInt::from(*v)).unwrap())
        .collect();
    let lambda = [3, 0, 2, 1, 0, 0, 0, 0].iter().map(|v| FqE::W(*v)).collect();
    check_end(c, &lc, &model, &wf, &EndTest { f0, lambda }).unwrap();
}

#[test]
fn our_start_certifies_and_refuses() {
    let c = &mut ctx();
    for (constant, (a, b), certified) in [(17, (-2, 3), true), (1, (2, 3), false)] {
        let lc = curve(c, constant);
        let model = Model::new(&lc, 2).unwrap();
        let wp = point(c, &lc, a, b);
        assert_eq!(wp.pivots.len(), model.point_rank());
        let w0 = origin(c, &lc);
        let (_, w2) = step(c, &lc, &model, &wp, &wp); // −2
        let (_, w3) = step(c, &lc, &model, &w2, &w0); // +2
        let (_, wf) = step(c, &lc, &model, &w3, &wp); // −3
        let end = make_end(c, &lc, &model, &wf).unwrap();
        assert_eq!(end.is_some(), certified, "y² = x³ + {constant}");
    }
}

#[test]
fn forged_data_is_refused() {
    let c = &mut ctx();
    let lc = curve(c, 17);
    let model = Model::new(&lc, 2).unwrap();
    let wp = point(c, &lc, -2, 3);
    let (mut af, _) = step(c, &lc, &model, &wp, &wp);
    let g = ring(&lc).clone();
    // A W₁₂ entry moved by p: still ≡ mod 5, refused at level 2.
    let five = g.of_integer(c, &BigInt::from(5u64)).unwrap();
    let mut bad = af.clone();
    let e = bad.product.space.block[2][0].clone();
    bad.product.space.block[2][0] = g.add(c, &e, &five).unwrap();
    assert!(check_addflip(c, &lc, &model, &wp, &wp, &bad).is_err());
    // Pivots out of order.
    let mut bad = af.clone();
    bad.result.pivots.swap(0, 1);
    assert!(check_addflip(c, &lc, &model, &wp, &wp, &bad).is_err());
    // A wrong inverse Q.
    af.product.inverse[0][0] = g.field().add(c, &af.product.inverse[0][0], &FqE::W(1)).unwrap();
    assert!(check_addflip(c, &lc, &model, &wp, &wp, &af).is_err());
    // The end test with λ changed in a coordinate that κ reads.
    let w0 = origin(c, &lc);
    let (_, w2) = step(c, &lc, &model, &wp, &wp);
    let (_, w3) = step(c, &lc, &model, &w2, &w0);
    let (_, wf) = step(c, &lc, &model, &w3, &wp);
    let mut end = make_end(c, &lc, &model, &wf).unwrap().unwrap();
    end.lambda = vec![FqE::W(0); end.lambda.len()];
    assert!(check_end(c, &lc, &model, &wf, &end).is_err());
}

/// G15e (owner decision 34): the level climb beyond 2. On y² = x³ + 17 at p = 7, #E(F₇) = 13 = ord D̄ and
/// v₇(∫_D dx/2y) = 2, so λ first exists at level r = 0 + 2 + 1 = 3: none at level 2, one at level 3.
#[test]
fn the_level_climbs_to_three_at_seven() {
    let c = &mut ctx();
    for (level, certified) in [(2u32, false), (3, true)] {
        let lc = curve_at(c, 7, level, 17);
        let model = Model::new(&lc, 2).unwrap();
        let w1 = point(c, &lc, -2, 3);
        let w0 = origin(c, &lc);
        // +1 → −2 → +2 → −4 → +4 → −8 → +8 → −12 → +12 → −13.
        let (_, m2) = step(c, &lc, &model, &w1, &w1);
        let (_, p2) = step(c, &lc, &model, &m2, &w0);
        let (_, m4) = step(c, &lc, &model, &p2, &p2);
        let (_, p4) = step(c, &lc, &model, &m4, &w0);
        let (_, m8) = step(c, &lc, &model, &p4, &p4);
        let (_, p8) = step(c, &lc, &model, &m8, &w0);
        let (_, m12) = step(c, &lc, &model, &p8, &p4);
        let (_, p12) = step(c, &lc, &model, &m12, &w0);
        let (_, wf) = step(c, &lc, &model, &p12, &w1);
        let end = make_end(c, &lc, &model, &wf).unwrap();
        assert_eq!(end.is_some(), certified, "level {level}");
        if let Some(e) = end {
            check_end(c, &lc, &model, &wf, &e).unwrap();
        }
    }
}

/// G15e (L59): the residue pairing at route C's level 3 on y² = x³ + 17 at p = 7 is nonzero, with ω̄ = η₁·dx/r̄ = dx/4y.
/// The chain's value is −13·[2P − 2O] = −26·D; ∫_D dx/4y ≡ 49·5 (mod 7³), so p^(−2)·∫_(−26D) ω ≡ 3 (mod 7): the
/// pairing is +3: ⟨[f], ω̄⟩ = p^(−(r−1))·∫_([F − D₀]) ω (mod p), with no sign and no Frobenius twist (the outside
/// review's open point, settled here; Poonen 2001, Lemma 7, at r = 2).
#[test]
fn the_pairing_at_level_three() {
    let c = &mut ctx();
    let lc = curve_at(c, 7, 3, 17);
    let model = Model::new(&lc, 2).unwrap();
    let w1 = point(c, &lc, -2, 3);
    let w0 = origin(c, &lc);
    let (_, m2) = step(c, &lc, &model, &w1, &w1);
    let (_, p2) = step(c, &lc, &model, &m2, &w0);
    let (_, m4) = step(c, &lc, &model, &p2, &p2);
    let (_, p4) = step(c, &lc, &model, &m4, &w0);
    let (_, m8) = step(c, &lc, &model, &p4, &p4);
    let (_, p8) = step(c, &lc, &model, &m8, &w0);
    let (_, m12) = step(c, &lc, &model, &p8, &p4);
    let (_, p12) = step(c, &lc, &model, &m12, &w0);
    let (_, wf) = step(c, &lc, &model, &p12, &w1);
    let end = make_end(c, &lc, &model, &wf).unwrap().expect("level 3");
    let cl = crate::alg_pairing::class(c, &lc, 2, &wf, &end.f0).unwrap();
    let x = &cl.x;
    let rbar = x
        .make(c, vec![FqE::W(68 % 7), FqE::W(0), FqE::W(0), FqE::W(4)])
        .unwrap();
    let w = vec![x.zero(), x.one()];
    let v = crate::alg_pairing::pair(c, &cl, &rbar, &w).unwrap();
    assert_eq!(v, FqE::W(3), "pairing {v:?}, expected ±3");
}
