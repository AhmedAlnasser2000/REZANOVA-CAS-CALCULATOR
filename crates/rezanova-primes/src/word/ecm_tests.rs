// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The equivalence tests of `word/ecm.rs`'s shared inversions (tests only, never built into the library). The curves
//! of a group share the inversion of their set-up and of stage 2's normalization, and stage 2 normalizes its points
//! to save a product a pair; each must give what one curve on its own, with the general pairs, gives.

use super::reference::{Setup, setup};
use super::*;
use crate::meter::Counting;
use crate::word::arith::{Mont64, Mont128};
use crate::word::prime::bpsw64;

/// The largest prime below 2^64.
const P64: u64 = u64::MAX - 58;

/// The largest prime below 2^128.
const P128: u128 = u128::MAX - 158;

/// n = 4099 · 1,048,583, in micro-ECM's first band (B1 = 27, B2 = 675), where the curve σ = 886 ends in stage 1 at
/// the identity modulo both primes and the curve σ = 887 finds 4099 in stage 2: the case the task review found.
const REVIEW_N: u64 = 4_298_141_717;

/// The first prime at or above the odd `x ≥ 3`.
fn prime_from(x: u64) -> u64 {
    // At most 2^16 candidates: no gap between primes below 2^64 comes near 2^17.
    (x | 1..)
        .step_by(2)
        .take(1 << 16)
        .find(|&p| bpsw64(p))
        .expect("a prime in the window")
}

/// Semiprimes with a prime of 13 bits and one of 21, in micro-ECM's first band: the shape where a curve ends in
/// stage 1 or meets a Z that shares a factor with n often enough for a test to see it. The first is [`REVIEW_N`].
fn small_semiprimes(count: u64) -> Vec<u64> {
    (0..count)
        .map(|i| prime_from(4099 + 37 * i) * prime_from((1 << 20) + 7717 * i))
        .collect()
}

/// gcd(x, n) as a plain integer, for a residue or a value.
fn gcd<M: Modular>(ar: &M, x: M::W) -> u128 {
    ar.gcd(x).into()
}

/// A set-up as plain integers, to compare.
fn plain<M: Modular>(setup: Setup<M>) -> Result<(u128, u128), Option<u128>> {
    setup
        .map(|(a24, x0)| (a24.into(), x0.into()))
        .map_err(|f| f.map(Into::into))
}

/// Checks [`setup_group`] at σ against [`setup`] for each of its curves, and returns whether the group refused.
fn check_group<M: Modular, const L: usize>(ar: &M, sigma: u64) -> bool {
    let n: u128 = ar.modulus().into();
    let singles: [Result<(u128, u128), Option<u128>>; L] =
        core::array::from_fn(|l| plain::<M>(setup(ar, sigma + l as u64)));
    match setup_group::<M, L>(ar, sigma) {
        Ok((a24, x0)) => {
            for l in 0..L {
                assert_eq!(
                    singles[l],
                    Ok((a24[l].into(), x0[l].into())),
                    "n {n} σ {sigma} lane {l}"
                );
            }
            false
        }
        Err(factor) => {
            let refused: Vec<_> = singles.iter().filter(|s| s.is_err()).collect();
            assert!(
                !refused.is_empty(),
                "n {n} σ {sigma}: the group refused, and none of its curves does alone"
            );
            let factor = factor.map(Into::<u128>::into);
            if let Some(f) = factor {
                assert!(f > 1 && f < n && n.is_multiple_of(f), "n {n} σ {sigma}: {f}");
            }
            // With one curve refusing, the others' values are invertible and the group's gcd is that curve's.
            if let [only] = refused.as_slice() {
                assert_eq!(**only, Err(factor), "n {n} σ {sigma}");
            }
            true
        }
    }
}

#[test]
fn the_group_set_up_matches_one_curve_at_a_time() {
    // Two primes, a 64-bit semiprime, 93 = 3·31 (σ = 6 has 16·u³·v ≡ 0, so the curve is skipped), 31·1,000,003
    // (σ = 6 gives the factor 31), and small semiprimes, whose denominators often share a prime with n.
    let mut moduli = vec![P64, 1_000_000_007, 3_596_218_603 * 3_689_862_217, 93, 31 * 1_000_003];
    moduli.extend(small_semiprimes(12));
    let (mut groups, mut refused) = (0, 0);
    for &n in &moduli {
        let ar = Mont64::new(n).unwrap();
        for sigma in FIRST_SIGMA..FIRST_SIGMA + 120 {
            for refusal in [check_group::<_, 2>(&ar, sigma), check_group::<_, 4>(&ar, sigma)] {
                groups += 1;
                refused += u32::from(refusal);
            }
        }
    }
    for n in [P128, 93, 31 * 1_000_003, u128::from(P64) * 3_689_862_217] {
        let ar = Mont128::new(n).unwrap();
        for sigma in FIRST_SIGMA..FIRST_SIGMA + 40 {
            for refusal in [check_group::<_, 2>(&ar, sigma), check_group::<_, 4>(&ar, sigma)] {
                groups += 1;
                refused += u32::from(refusal);
            }
        }
    }
    // Both outcomes must have been seen, the refusal with and without a factor (93 and 31·1,000,003 at σ = 6).
    assert!(refused > 0 && refused < groups, "{refused} of {groups}");
    let ar = Mont64::new(93).unwrap();
    assert!(matches!(setup_group::<_, 2>(&ar, 6), Err(None)));
    let ar = Mont64::new(31 * 1_000_003).unwrap();
    assert!(matches!(setup_group::<_, 2>(&ar, 6), Err(Some(31))));
    let ar = Mont128::new(31 * 1_000_003).unwrap();
    assert!(matches!(setup_group::<_, 4>(&ar, 6), Err(Some(31))));
}

/// The product of the Z of every point stage 2 normalizes for one curve, walked as [`stage2`] walks them: the baby
/// steps, then the giant steps from m_first.
fn stage2_z_product<M: Modular>(ar: &M, a24: M::W, q: Point<M::W>, plan: &Plan<'_>) -> M::W {
    let baby = baby_steps::<M, 1, MICRO_BABY>(ar, &[a24], [q], plan);
    let mut product = ar.one();
    for step in &baby[0][..plan.baby.len()] {
        product = ar.mul(product, step.1);
    }
    let giant = ladder(ar, &[a24], [q], plan.d).0;
    let (mut at, mut next) = ladder(ar, &[a24], giant, plan.m_first);
    // One pass per giant step.
    for _ in 0..plan.masks.len() / plan.words {
        product = ar.mul(product, at[0].z);
        let following = add(ar, next[0], giant[0], at[0]);
        at = next;
        next = [following];
    }
    product
}

#[test]
fn normalized_pairs_find_what_the_general_pairs_find() {
    // For every band, semiprimes of its size (the smaller prime of half, a third and 13 bits of it) and a run of
    // curves that stage 1 leaves open: when every Z of stage 2 is invertible the two shapes must give the same gcd,
    // since modulo each prime X_mD/Z_mD − X_j/Z_j is X_mD·Z_j − X_j·Z_mD over a unit; otherwise the normalized shape
    // gives gcd(ΠZ, n), the divisor `normalize` refuses with.
    let (mut same, mut refusals) = (0, 0);
    for micro in &MICRO_PLANS {
        let plan = micro.plan();
        assert!(plan.normalized, "band {}", micro.bits);
        let general = Plan {
            normalized: false,
            ..plan
        };
        let bits = u64::from(micro.bits);
        for k in 0..6u64 {
            let small = [bits / 2, bits / 3, 13][(k % 3) as usize];
            let p = prime_from((1 << (small - 1)) + k * 7919);
            let q = prime_from(((1u128 << (bits - 1)) / u128::from(p)) as u64 + 1 + k * 104_729);
            let n = p * q;
            let ar = Mont64::new(n).unwrap();
            for sigma in FIRST_SIGMA..FIRST_SIGMA + 60 {
                let Ok((a24, x0)) = setup(&ar, sigma) else { continue };
                let after = stage1(&ar, &[a24], &[x0], &plan);
                if gcd(&ar, after[0].z) != 1 {
                    continue;
                }
                let normalized = stage2::<_, 1, MICRO_BABY>(&ar, &[a24], after, &plan, [true])[0];
                let pairs = stage2::<_, 1, MICRO_BABY>(&ar, &[a24], after, &general, [true])[0];
                let shared = gcd(&ar, stage2_z_product(&ar, a24, after[0], &plan));
                if shared == 1 {
                    assert_eq!(gcd(&ar, normalized), gcd(&ar, pairs), "n {n} σ {sigma}");
                    same += 1;
                } else {
                    assert_eq!(u128::from(normalized), shared, "n {n} σ {sigma}");
                    refusals += 1;
                }
            }
        }
    }
    // Both paths must have been taken: in this sample 36 of 1,891 curves meet a Z that shares a factor with n.
    assert!(same > 1000 && refusals > 0, "{same} compared, {refusals} refused");
}

/// Points (x·Z : Z) of one curve for each Z given, in Montgomery form.
fn points_with<M: Modular>(ar: &M, zs: &[u64]) -> [Point<M::W>; NORMALIZED_POINTS] {
    let zero = M::W::from(0);
    let mut points = [Point { x: zero, z: zero }; NORMALIZED_POINTS];
    for (i, &z) in zs.iter().enumerate() {
        let z = ar.to_m(M::W::from(z));
        points[i] = Point {
            x: ar.mul(ar.to_m(M::W::from(i as u64 + 2)), z),
            z,
        };
    }
    points
}

#[test]
fn normalize_refuses_with_the_divisor_its_product_shares() {
    for n in [REVIEW_N, P64] {
        let ar = Mont64::new(n).unwrap();
        let zs = [3, 5, 7, 1 << 30, 123_456_789, 2];
        // Every Z invertible: each point comes back as its x, here i + 2, for one curve and for two.
        let Ok(one) = normalize::<_, 1>(&ar, &[points_with(&ar, &zs)], zs.len()) else {
            panic!("{n}: no inverse");
        };
        let Ok(two) = normalize::<_, 2>(&ar, &[points_with(&ar, &zs), points_with(&ar, &zs[1..])], 5) else {
            panic!("{n}: no inverse");
        };
        for i in 0..5 {
            assert_eq!(ar.from_m(one[0][i]), i as u64 + 2);
            assert_eq!(
                (ar.from_m(two[0][i]), ar.from_m(two[1][i])),
                (i as u64 + 2, i as u64 + 2)
            );
        }
    }
    let (p, q) = (4099, 1_048_583);
    let ar = Mont64::new(REVIEW_N).unwrap();
    // One Z with the factor 4099: the refusal holds it, alone or in a group.
    let with_p = points_with(&ar, &[3, 5 * p, 7]);
    let clean = points_with(&ar, &[11, 13, 17]);
    assert!(matches!(normalize::<_, 1>(&ar, &[with_p], 3), Err(4099)));
    assert!(matches!(normalize::<_, 2>(&ar, &[clean, with_p], 3), Err(4099)));
    // Two curves whose Z are 0 modulo different primes: the group's product is 0 modulo n, and the refusal is n
    // itself, which is why a group then normalizes its curves one at a time.
    let with_q = points_with(&ar, &[q, 5, 7]);
    assert!(matches!(normalize::<_, 2>(&ar, &[with_p, with_q], 3), Err(REVIEW_N)));
    assert!(matches!(normalize::<_, 1>(&ar, &[with_q], 3), Err(1_048_583)));
    // A Z of 0, as a curve at the identity modulo n has: the refusal is n.
    assert!(matches!(
        normalize::<_, 1>(&ar, &[points_with(&ar, &[3, 0])], 2),
        Err(REVIEW_N)
    ));
    // At 128 bits.
    let n = u128::from(P64) * u128::from(p);
    let ar = Mont128::new(n).unwrap();
    let wide = points_with(&ar, &[3, 5, 7 * p]);
    assert!(matches!(normalize::<_, 1>(&ar, &[wide], 3), Err(4099)));
    let Ok(two) = normalize::<_, 1>(&ar, &[wide], 2) else {
        panic!("no inverse at 128 bits");
    };
    assert_eq!((ar.from_m(two[0][0]), ar.from_m(two[0][1])), (2, 3));
}

#[test]
fn a_curve_ended_by_stage1_leaves_the_others_in_its_group_alone() {
    // The case the task review reproduced: n = 4099 · 1,048,583 in the first band, two curves from σ = 886.
    assert_eq!(REVIEW_N, 4099 * 1_048_583);
    let plan = MICRO_PLANS[0].plan();
    assert_eq!((plan.b1, plan.b2, MICRO_PLANS[0].lanes), (27, 675, 2));
    let ar = Mont64::new(REVIEW_N).unwrap();
    let (Ok((a24, x0)), Ok((b24, y0))) = (setup(&ar, 886), setup(&ar, 887)) else {
        panic!("the curve set-up failed");
    };
    let after = stage1(&ar, &[a24, b24], &[x0, y0], &plan);
    // σ = 886 ends stage 1 at the identity modulo both primes: gcd = n, no factor. σ = 887 is open.
    assert_eq!((gcd(&ar, after[0].z), gcd(&ar, after[1].z)), (u128::from(REVIEW_N), 1));
    assert_eq!(curves::<_, 1>(&ar, &plan, 886), [None]);
    // Alone, σ = 887 finds 4099 in stage 2; in the group it must too (it found nothing there before the fix).
    assert_eq!(curves::<_, 1>(&ar, &plan, 887), [Some(4099)]);
    assert_eq!(curves::<_, 2>(&ar, &plan, 886), [None, Some(4099)]);
    // So a run of two curves from σ = 886 splits n, with both curves charged and recorded.
    let mut meter = Counting::default();
    let mut ledger = Vec::new();
    let split = run::<_, 2>(&ar, &plan, 2, 886, &mut meter, &mut ledger);
    assert!(matches!(split, Split::Found(4099)));
    assert_eq!((ledger[0].runs, meter.work), (2, 2 * plan.curve_products(64)));
    // The fallback when a group's stage-2 inversion fails: with σ = 886 marked open, its Z of 0 refuses the group's
    // inversion, and each curve is then normalized alone: σ = 886 gets its own divisor (n), and σ = 887 its own
    // accumulator, exactly what it gets alone.
    let alone = stage2::<_, 1, MICRO_BABY>(&ar, &[b24], [after[1]], &plan, [true]);
    let forced = stage2::<_, 2, MICRO_BABY>(&ar, &[a24, b24], after, &plan, [true, true]);
    assert_eq!(forced, [REVIEW_N, alone[0]]);
    assert_eq!(gcd(&ar, alone[0]), 4099);
}

/// What a group of curves goes through, for the coverage of [`a_group_of_curves_gives_what_each_curve_gives_alone`].
#[derive(Default)]
struct Paths {
    /// Groups whose set-up refused.
    setup_refused: u32,
    /// Groups where stage 1 ended a curve while another stayed open.
    ended_beside_open: u32,
    /// Groups whose shared stage-2 inversion failed, so that its curves were normalized one at a time.
    stage2_refused: u32,
    /// Groups compared.
    groups: u32,
}

/// Checks `curves::<M, L>` at σ against each of its curves run alone, and notes which paths the group took.
fn check_against_alone<M: Modular, const L: usize>(ar: &M, plan: &Plan<'_>, sigma: u64, paths: &mut Paths) {
    let n: u128 = ar.modulus().into();
    let group = curves::<M, L>(ar, plan, sigma).map(|f| f.map(Into::<u128>::into));
    let alone: [Option<u128>; L] =
        core::array::from_fn(|l| curves::<M, 1>(ar, plan, sigma + l as u64)[0].map(Into::into));
    assert_eq!(group, alone, "n {n} σ {sigma}, {L} in step");
    paths.groups += 1;
    let Ok((a24, x0)) = setup_group::<M, L>(ar, sigma) else {
        paths.setup_refused += 1;
        return;
    };
    let after = stage1(ar, &a24, &x0, plan);
    let open: Vec<usize> = (0..L).filter(|&l| gcd(ar, after[l].z) == 1).collect();
    if open.is_empty() {
        return;
    }
    paths.ended_beside_open += u32::from(open.len() < L);
    if plan.normalized && !plan.masks.is_empty() {
        let mut product = ar.one();
        for &l in &open {
            product = ar.mul(product, stage2_z_product(ar, a24[l], after[l], plan));
        }
        paths.stage2_refused += u32::from(gcd(ar, product) != 1);
    }
}

#[test]
fn a_group_of_curves_gives_what_each_curve_gives_alone() {
    // The first band, where curves end in stage 1 and meet Z that share a factor with n often enough to see every
    // path: two in step, as the bands run, and four.
    let plan = MICRO_PLANS[0].plan();
    let mut paths = Paths::default();
    for n in small_semiprimes(24) {
        let ar = Mont64::new(n).unwrap();
        for sigma in (FIRST_SIGMA..FIRST_SIGMA + 1000).step_by(2) {
            check_against_alone::<_, 2>(&ar, &plan, sigma, &mut paths);
        }
        for sigma in (FIRST_SIGMA..FIRST_SIGMA + 200).step_by(4) {
            check_against_alone::<_, 4>(&ar, &plan, sigma, &mut paths);
        }
    }
    // The review's case: σ = 886 ends in stage 1 beside σ = 887, which finds 4099 in stage 2.
    let ar = Mont64::new(REVIEW_N).unwrap();
    check_against_alone::<_, 2>(&ar, &plan, 886, &mut paths);
    // The top band on a 64-bit semiprime, and 31·1,000,003, whose σ = 6 refuses the group's set-up.
    let top = MICRO_PLANS[MICRO_PLANS.len() - 1].plan();
    let ar = Mont64::new(3_596_218_603 * 3_689_862_217).unwrap();
    for sigma in (FIRST_SIGMA..FIRST_SIGMA + 16).step_by(2) {
        check_against_alone::<_, 2>(&ar, &top, sigma, &mut paths);
    }
    check_against_alone::<_, 2>(&Mont64::new(31 * 1_000_003).unwrap(), &plan, 6, &mut paths);
    // At 128 bits, on a semiprime with a 13-bit prime.
    let ar = Mont128::new(u128::from(P64) * 4099).unwrap();
    for sigma in (FIRST_SIGMA..FIRST_SIGMA + 40).step_by(2) {
        check_against_alone::<_, 2>(&ar, &plan, sigma, &mut paths);
    }
    let Paths {
        setup_refused,
        ended_beside_open,
        stage2_refused,
        groups,
    } = paths;
    assert!(
        setup_refused > 0 && ended_beside_open > 0 && stage2_refused > 0,
        "of {groups} groups: {setup_refused} set-ups refused, {ended_beside_open} with a curve ended beside an open \
         one, {stage2_refused} stage-2 inversions refused"
    );
}
