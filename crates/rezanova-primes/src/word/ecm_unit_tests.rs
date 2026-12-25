// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `word/ecm.rs`'s unit tests (tests only, never built into the library).

use super::reference::{multiplier_words, setup, stage1_ladder, stage1_multiplier};
use super::*;
use crate::meter::{Budget, Counting, Stop};
use crate::word::arith::tally::Tallied;
use crate::word::arith::{Mont64, Mont128, gcd64};
use crate::word::prime::bpsw64;

const P64: u64 = u64::MAX - 58;
const P128: u128 = u128::MAX - 158;

#[test]
fn baby_step_size_is_a_function_of_b1() {
    for (b1, d) in [
        (15, 30),
        (27, 30),
        (29, 30),
        (30, 60),
        (47, 60),
        (85, 60),
        (104, 60),
        (105, 210),
        (205, 210),
        (1154, 210),
        (1155, 2310),
        (11_000, 2310),
    ] {
        assert_eq!(baby_step_size(b1), d, "{b1}");
    }
}

/// Checks that a plan's pairs cover every prime in (B1, B2] and nothing else, and returns how many pairs it has.
fn check_coverage(plan: &Plan<'_>) -> u64 {
    let (b1, b2, d) = (plan.b1, plan.b2, plan.d);
    let babies: Vec<u16> = (1..d / 2)
        .step_by(2)
        .filter(|&j| gcd64(j, d) == 1)
        .map(|j| j as u16)
        .collect();
    assert_eq!(plan.baby, babies.as_slice(), "{b1}");
    let mut covered = Vec::new();
    let mut pairs = 0;
    for (s, mask) in plan.masks.chunks_exact(plan.words).enumerate() {
        let m = plan.m_first + s as u64;
        for i in 0..64 * plan.words {
            if (mask[i / 64] >> (i % 64)) & 1 == 0 {
                continue;
            }
            assert!(i < plan.baby.len(), "{b1}");
            pairs += 1;
            let j = u64::from(plan.baby[i]);
            let hits: Vec<u64> = [m * d - j, m * d + j]
                .into_iter()
                .filter(|&x| x > b1 && x <= b2 && bpsw64(x))
                .collect();
            assert!(!hits.is_empty(), "{b1}: a pair covers no prime");
            covered.extend(hits);
        }
    }
    covered.sort_unstable();
    let primes: Vec<u64> = (b1 + 1..=b2).filter(|&x| bpsw64(x)).collect();
    assert_eq!(covered, primes, "{b1}");
    pairs
}

#[test]
fn plans_cover_every_prime_in_the_range_once() {
    for (b1, b2) in [(TINY_B1, TINY_B2_PER_B1 * TINY_B1), (1000, 70_000), (30, 30), (15, 400)] {
        let owned = OwnedPlan::new(b1, b2);
        let plan = owned.plan();
        let pairs = check_coverage(&plan);
        // The stage-2 count holds 2 products per pair.
        if plan.masks.is_empty() {
            assert_eq!(plan.stage2, 0);
        } else {
            assert!(plan.stage2 > 2 * pairs);
        }
        assert_eq!(plan_cost(b1, b2).words, plan.masks.len() as u64);
    }
    // Each compile-time plan covers its range, and is the plan built at run time for the same bounds.
    for (micro, &(bits, b1, b2, curves, lanes)) in MICRO_PLANS.iter().zip(&MICRO_BANDS) {
        assert_eq!((micro.bits, micro.curves, micro.lanes), (bits, curves, lanes));
        let plan = micro.plan();
        assert_eq!((plan.b1, plan.b2, plan.words), (b1, b2, 1));
        check_coverage(&plan);
        let owned = OwnedPlan::new(b1, b2);
        let built = owned.plan();
        assert_eq!((plan.d, plan.baby, plan.m_first), (built.d, built.baby, built.m_first));
        assert_eq!(plan.stage2, built.stage2, "{b1}");
        // The band tries every split and the run-time plan only the first few, so the band's stage 1 is at most
        // as long, and the splits it keeps agree wherever the run-time plan found the same best one.
        assert!(plan.stage1 <= built.stage1, "{b1}: {} > {}", plan.stage1, built.stage1);
        assert_eq!(plan.chain.len(), built.chain.len(), "{b1}");
        let first_words: Vec<u64> = built.masks.chunks_exact(built.words).map(|m| m[0]).collect();
        assert_eq!(plan.masks, first_words.as_slice(), "{b1}");
    }
}

#[test]
fn the_stage1_multiplier_is_the_product_of_the_odd_prime_powers() {
    for b1 in [15u64, 27, 47, 70, 85, 125, 165, 205, 300, 1154, TINY_B1] {
        let mut words = vec![0u64; multiplier_words(b1)];
        let len = stage1_multiplier(b1, &mut words);
        assert!(len < words.len() && words[len - 1] != 0, "{b1}");
        // Reduce the product modulo a few primes, prime power by prime power, and compare.
        for m in [1_000_000_007u64, 998_244_353, (1 << 61) - 1] {
            let mut want = 1u128;
            for p in (3..=b1).step_by(2).filter(|&p| bpsw64(p)) {
                let mut power = p;
                while power * p <= b1 {
                    power *= p;
                }
                want = want * u128::from(power) % u128::from(m);
            }
            let got = words[..len]
                .iter()
                .rev()
                .fold(0u128, |acc, &w| ((acc << 64) | u128::from(w)) % u128::from(m));
            assert_eq!(got, want, "{b1} mod {m}");
        }
        assert!(1 << stage1_exponent(2, b1) <= b1, "{b1}");
        assert!(1 << (stage1_exponent(2, b1) + 1) > b1, "{b1}");
    }
}

/// Whether two x-only points stand for the same multiple of the start point: x₁·z₂ = x₂·z₁, with Z = 0 (the
/// identity, which a smooth enough curve order reaches) matching only Z = 0.
fn same_point<M: Modular>(ar: &M, a: Point<M::W>, b: Point<M::W>) -> bool {
    let zero = M::W::from(0);
    if a.z == zero || b.z == zero {
        return a.z == b.z;
    }
    ar.mul(a.x, b.z) == ar.mul(b.x, a.z)
}

#[test]
fn stage1_by_chains_lands_where_the_ladder_does() {
    // Every band's B1 and tiny ECM's, on moduli of both widths, for a run of curves: the chains must reach the
    // same point as the ladder over the product of the prime powers, up to the projective factor.
    let plans: Vec<OwnedPlan> = MICRO_BANDS
        .iter()
        .map(|&(_, b1, b2, _, _)| OwnedPlan::new(b1, b2))
        .chain([OwnedPlan::new(TINY_B1, TINY_B2_PER_B1 * TINY_B1)])
        .collect();
    let moduli64 = [P64, 0xffff_ffff_ffff_fffb, 3_596_218_603 * 3_689_862_217, 1_000_000_007];
    for owned in &plans {
        let plan = owned.plan();
        let mut words = vec![0u64; multiplier_words(plan.b1)];
        let len = stage1_multiplier(plan.b1, &mut words);
        words.truncate(len);
        for n in moduli64 {
            let ar = Mont64::new(n).unwrap();
            for sigma in FIRST_SIGMA..FIRST_SIGMA + 8 {
                let Ok((a24, x0)) = setup(&ar, sigma) else { continue };
                // The ladder runs over the odd part of the multiplier, so the doublings for 2^e follow it here
                // (the two multiplications commute).
                let mut reference = stage1_ladder(&ar, &[a24], &[x0], &words);
                for _ in 0..plan.twos {
                    reference[0] = dbl(&ar, a24, reference[0]);
                }
                let chained = stage1(&ar, &[a24], &[x0], &plan);
                assert!(
                    same_point(&ar, chained[0], reference[0]),
                    "B1 {} n {n} σ {sigma}",
                    plan.b1
                );
                // Two curves in step give each curve its own point.
                let Ok((b24, y0)) = setup(&ar, sigma + 1) else { continue };
                let pair = stage1(&ar, &[a24, b24], &[x0, y0], &plan);
                let other = stage1(&ar, &[b24], &[y0], &plan);
                assert!(same_point(&ar, pair[0], chained[0]) && same_point(&ar, pair[1], other[0]));
            }
        }
        // One 128-bit modulus per band.
        let ar = Mont128::new(P128).unwrap();
        let Ok((a24, x0)) = setup(&ar, FIRST_SIGMA) else {
            panic!("the curve set-up failed");
        };
        let mut wide = stage1_ladder(&ar, &[a24], &[x0], &words);
        for _ in 0..plan.twos {
            wide[0] = dbl(&ar, a24, wide[0]);
        }
        let chained = stage1(&ar, &[a24], &[x0], &plan);
        assert!(same_point(&ar, chained[0], wide[0]), "B1 {} at 128 bits", plan.b1);
    }
}

#[test]
fn every_chain_reaches_its_prime() {
    // The descent's integer side: for every odd prime below 2^16, the chain its split gives must end at d = e = 1
    // (or be refused in favour of the ladder), and its cost must be the products `multiply_prime` runs.
    let mut ladders = 0;
    for &p in TRIAL_PRIMES.iter() {
        let (r, cost) = best_chain(u64::from(p), CHAIN_SPLITS.len());
        if r == 0 {
            ladders += 1;
            assert_eq!(cost, ladder_products(u64::from(p)));
            continue;
        }
        assert_eq!(chain_cost(u64::from(p), r), cost);
        assert!(cost < ladder_products(u64::from(p)) + ADD_PRODUCTS, "{p}: {cost}");
    }
    assert_eq!(ladders, 0, "{ladders} primes below 2^16 have no chain");
    // A split that cannot work is refused.
    assert_eq!(chain_cost(101, 0), 0);
    assert_eq!(chain_cost(101, 101), 0);
    assert_eq!(chain_cost(101, 50), 0);
    assert_eq!(chain_cost(100, 62), 0);
}

#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "outside [15, 2^16)")]
fn a_plan_needs_b1_of_at_least_15() {
    // With B1 = 14, D = 30 and the primes 7, 11 and 13 below D/2 would have no giant step.
    OwnedPlan::new(14, 400);
}

/// One curve on a prime modulus, which no curve splits, so that both stages run in full: the declared cost must
/// match the products run, plus the declared equivalents of one inverse and two gcds.
fn check_curve_cost<M: Modular>(ar: M, plan: &Plan<'_>) {
    let tallied = Tallied::new(ar);
    assert!(curves::<_, 1>(&tallied, plan, FIRST_SIGMA)[0].is_none());
    // The curve's own inversion, and stage 2's when it normalizes its points.
    let inverses = 1 + u64::from(plan.normalized);
    assert_eq!(
        (tallied.inverses.get(), tallied.gcds.get()),
        (inverses, 2),
        "{}",
        plan.b1
    );
    let declared = tallied.products.get() + inverses * inverse_products(M::BITS) + 2 * gcd_products(M::BITS);
    assert_eq!(plan.curve_products(M::BITS), declared, "{}", plan.b1);
}

#[test]
fn curve_costs_count_every_product() {
    for (b1, b2) in [(15, 375), (27, 675), (205, 5125), (TINY_B1, TINY_B2_PER_B1 * TINY_B1)] {
        let owned = OwnedPlan::new(b1, b2);
        check_curve_cost(Mont64::new(P64).unwrap(), &owned.plan());
        check_curve_cost(Mont128::new(P128).unwrap(), &owned.plan());
    }
    for micro in &MICRO_PLANS {
        check_curve_cost(Mont64::new(P64).unwrap(), &micro.plan());
    }
    assert_eq!((gcd_products(64), gcd_products(128)), (16, 64));
    assert_eq!((inverse_products(64), inverse_products(128)), (32, 64));
}

#[test]
fn the_ladder_matches_repeated_addition() {
    let ar = Mont64::new(1_000_000_007).unwrap();
    let (Ok((a24, x0)), Ok((b24, y0))) = (setup(&ar, FIRST_SIGMA), setup(&ar, FIRST_SIGMA + 1)) else {
        panic!("the curve set-up failed");
    };
    let (start, other) = (Point { x: x0, z: ar.one() }, Point { x: y0, z: ar.one() });
    // [k]P = [k − 1]P + P with difference [k − 2]P.
    let mut chain = vec![start, dbl(&ar, a24, start)];
    for k in 3..=200 {
        let next = add(&ar, chain[k - 2], start, chain[k - 3]);
        chain.push(next);
    }
    let same = |a: Point<u64>, b: Point<u64>| ar.mul(a.x, b.z) == ar.mul(b.x, a.z) && a.z != 0 && b.z != 0;
    for k in 1..200u64 {
        let (at, next) = ladder(&ar, &[a24], [start], k);
        assert!(same(at[0], chain[k as usize - 1]), "{k}");
        assert!(same(next[0], chain[k as usize]), "{k}");
        // Two curves at once give each curve's own points.
        let (both, _) = ladder(&ar, &[a24, b24], [start, other], k);
        assert!(
            same(both[0], at[0]) && same(both[1], ladder(&ar, &[b24], [other], k).0[0]),
            "{k}"
        );
        // The normalized ladder over a one-word multiplier gives the same points.
        if k >= 2 {
            let normalized = stage1_ladder(&ar, &[a24, b24], &[x0, y0], &[k]);
            assert!(same(normalized[0], at[0]) && same(normalized[1], both[1]), "{k}");
        }
    }
    // A two-word multiplier k = a·b: [k]P = [a]([b]P).
    for (a, b) in [
        (0x9abc_def0_1357_9bdfu64, 0x1234_5678u64),
        (u64::MAX, 3),
        (1 << 40, (1 << 40) + 1),
    ] {
        let k = u128::from(a) * u128::from(b);
        let normalized = stage1_ladder(&ar, &[a24], &[x0], &[k as u64, (k >> 64) as u64])[0];
        let inner = ladder(&ar, &[a24], [start], b).0;
        assert!(same(normalized, ladder(&ar, &[a24], inner, a).0[0]), "{a}·{b}");
    }
}

#[test]
fn a_failed_inverse_is_a_factor_or_a_skipped_curve() {
    // For σ = 6, 16·u³·v = 16·31³·24.
    let owned = OwnedPlan::new(27, 675);
    assert_eq!(
        curves::<_, 1>(&Mont64::new(31 * 1_000_003).unwrap(), &owned.plan(), 6),
        [Some(31)]
    );
    // A group whose first curve has no inverse falls back to one curve at a time and finds the same factor.
    let pair = curves::<_, 2>(&Mont64::new(31 * 1_000_003).unwrap(), &owned.plan(), 6);
    assert_eq!(pair[0], Some(31));
    // Modulo 93 = 3·31 it is 0: no factor from the gcd, and the curve is skipped.
    assert!(matches!(setup(&Mont64::new(93).unwrap(), 6), Err(None)));
    assert!(matches!(setup(&Mont128::new(93).unwrap(), 6), Err(None)));
}

#[test]
fn curves_find_factors_at_both_widths() {
    let (p, q) = (3_596_218_603u64, 3_689_862_217u64);
    let owned = OwnedPlan::new(205, 5125);
    let plan = owned.plan();
    let mut meter = Counting::default();
    let mut ledger = Vec::new();
    let Split::Found(f) = run::<_, 1>(
        &Mont64::new(p * q).unwrap(),
        &plan,
        80,
        FIRST_SIGMA,
        &mut meter,
        &mut ledger,
    ) else {
        panic!("no factor");
    };
    assert!(f == p.into() || f == q.into());
    let curves = ledger[0].runs;
    let attempt = Attempt {
        method: Method::Ecm,
        params: [205, 5125, FIRST_SIGMA],
        runs: curves,
    };
    assert_eq!(ledger, [attempt]);
    assert_eq!(meter.work, curves * plan.curve_products(64));
    // A run that starts later records its first σ, and its first curve is that σ's.
    let mut later = Vec::new();
    let split = run::<_, 1>(
        &Mont64::new(p * q).unwrap(),
        &plan,
        1,
        FIRST_SIGMA + curves - 1,
        &mut Counting::default(),
        &mut later,
    );
    assert!(matches!(split, Split::Found(_)));
    assert_eq!(later[0].params, [205, 5125, FIRST_SIGMA + curves - 1]);
    // A 96-bit semiprime at 128 bits.
    let (p, q) = (263_269_037_556_253u128, 281_413_938_486_539u128);
    let owned = OwnedPlan::new(TINY_B1, TINY_B2_PER_B1 * TINY_B1);
    let plan = owned.plan();
    let mut meter = Counting::default();
    let mut ledger = Vec::new();
    let Split::Found(f) = run::<_, 1>(
        &Mont128::new(p * q).unwrap(),
        &plan,
        TINY_CURVES,
        FIRST_SIGMA,
        &mut meter,
        &mut ledger,
    ) else {
        panic!("no factor");
    };
    assert!(f == p || f == q);
    assert_eq!(meter.work, 4 * ledger[0].runs * plan.curve_products(128));
}

#[test]
fn a_refused_curve_stops_the_run() {
    let owned = OwnedPlan::new(27, 675);
    let plan = owned.plan();
    let cost = plan.curve_products(64);
    let mut budget = Budget {
        work_left: 2 * cost + cost - 1,
        words_left: u64::MAX,
    };
    let mut ledger = Vec::new();
    assert!(matches!(
        run::<_, 1>(
            &Mont64::new(P64).unwrap(),
            &plan,
            32,
            FIRST_SIGMA,
            &mut budget,
            &mut ledger
        ),
        Split::Stopped(Stop::Work)
    ));
    assert_eq!(ledger[0].runs, 2);
    assert_eq!(budget.work_left, cost - 1);
    // A run refused before its first curve records nothing.
    let mut budget = Budget {
        work_left: 0,
        words_left: u64::MAX,
    };
    let mut ledger = Vec::new();
    let outcome = run::<_, 1>(
        &Mont64::new(P64).unwrap(),
        &plan,
        32,
        FIRST_SIGMA,
        &mut budget,
        &mut ledger,
    );
    assert!(matches!(outcome, Split::Stopped(Stop::Work)) && ledger.is_empty());
}
