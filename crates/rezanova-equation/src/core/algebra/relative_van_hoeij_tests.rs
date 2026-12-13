// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2b: the relative van Hoeij's proof step. Every partition of the modular factors of Φ₁₅ over ℚ(√5) is offered to
//! `prove_parts` at the rebuild precision. It proves a factorization, not irreducibility (that is the cut's), so the
//! partitions it proves are exactly the true one and its coarsening into one part; every other one is refused by
//! exact division in K[y]. In the whole algorithm the lattice's precision already exceeds the rebuild bound on the
//! stress set, so the lattice offers only true partitions there, and this is where the refusal is tested.

use super::*;
use crate::core::algebra::lll::tests::TEST_WORK;
use crate::core::algebra::trager::trager;

/// Every partition of 0..n, each a list of parts (by restricted growth strings).
fn partitions(n: usize) -> Vec<Vec<Vec<usize>>> {
    let mut out = Vec::new();
    let mut a = vec![0usize; n];
    loop {
        let blocks = a.iter().max().map_or(0, |m| m + 1);
        let mut parts = vec![Vec::new(); blocks];
        for (i, &b) in a.iter().enumerate() {
            parts[b].push(i);
        }
        out.push(parts);
        let mut i = n;
        loop {
            if i <= 1 {
                return out;
            }
            i -= 1;
            let largest = a[..i].iter().max().copied().unwrap_or(0);
            if a[i] <= largest {
                a[i] += 1;
                a[i + 1..].fill(0);
                break;
            }
        }
    }
}

#[test]
fn only_the_true_partition_and_the_whole_are_proved() {
    let mut ctx = Ctx::new(TEST_WORK, u64::MAX / 4);
    let ctx = &mut ctx;
    let m: Vec<BigInt> = [-5i64, 0, 1].iter().map(|&x| BigInt::from(x)).collect();
    let k = NumberField::from_integer(ctx, &m).expect("ℚ(√5)");
    let mut f: KPoly = Vec::new();
    for c in [1i64, -1, 0, 1, -1, 1, 0, -1, 1] {
        let q = r_from_integer(ctx, &BigInt::from(c)).expect("a rational");
        f.push(k.rational(ctx, &q).expect("an element"));
    }
    let it = integral(ctx, &k).expect("θ′");
    let sc = scaled(ctx, &k, &it, &f).expect("F");
    let choice = choose(ctx, &it, &sc, 8)
        .expect("chosen")
        .expect("a prime of degree one");
    assert_eq!(choice.factors.len(), 4, "four quadratic factors modulo 𝔭");
    // The rebuild precision, as in `relative_van_hoeij`: d·‖M‖₁·B₁·2^(n+1).
    let bound = {
        let t = imul(ctx, &BigInt::from(k.degree() as u64), &it.norm1).expect("a product");
        imul(ctx, &t, &sc.b1).expect("a product").shl(9)
    };
    let lattice = ideal_above(ctx, &it, &choice, 1, &bound).expect("𝔭^a");
    let image = image_mod(ctx, &sc, &lattice.ra, &lattice.pa).expect("F mod 𝔭^a");
    let mut e = 0u64;
    let mut x = BigInt::ONE;
    while x < lattice.pa {
        x = imul(ctx, &x, &BigInt::from(choice.p)).expect("a power");
        e += 1;
    }
    let (lifted, _) = hensel_lift_exponent(ctx, &image, &choice.factors, choice.p, e).expect("lifted");
    let multiplier = {
        let lc = r_from_integer(ctx, &sc.lc).expect("D");
        let dk = k.rational(ctx, &lc).expect("D in K");
        k.mul(ctx, &it.derivative, &dk).expect("M′(θ′)·D")
    };
    let multiplier_inverse = k.inverse(ctx, &multiplier).expect("its inverse");
    let all = partitions(4);
    assert_eq!(all.len(), 15, "the Bell number B₄");
    let mut proved = Vec::new();
    for parts in &all {
        let found = prove_parts(ctx, &k, &it, &sc, &lattice, &lifted, parts, &f, &multiplier_inverse).expect("decided");
        if let Some(found) = found {
            proved.push((parts.clone(), found));
        }
    }
    let shapes: Vec<usize> = proved.iter().map(|(parts, _)| parts.len()).collect();
    assert_eq!(
        shapes,
        vec![1, 2],
        "only the whole and the true partition are proved: {proved:?}"
    );
    assert_eq!(proved[0].1, vec![f.clone()], "the whole: f itself");
    let (_, mut found) = proved.remove(1);
    let mut expected = trager(ctx, &k, &f).expect("Trager's factors");
    found.sort_by_key(|g| format!("{g:?}"));
    expected.sort_by_key(|g| format!("{g:?}"));
    assert_eq!(found, expected);
}
