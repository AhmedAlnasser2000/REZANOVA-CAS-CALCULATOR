// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The elliptic curve method for machine words (PRIMES1 §3, `word/ecm.rs`): micro-ECM for cofactors of at most 64
//! bits and tiny ECM to 128 bits, on the same code at both widths.
//!
//! **Curves.** Montgomery curves B·y² = x³ + A·x² + x by Suyama's parametrization: for the curve σ = 6, 7, 8, …,
//! u = σ² − 5, v = 4σ, the start point (x₀ : z₀) = (u³ : v³), and a24 = (A + 2)/4 = (v − u)³(3u + v)/(16·u³·v)
//! mod n, with one inverse per curve. When the inverse fails, gcd(16·u³·v, n) is a factor, or the curve is skipped
//! (counted all the same). A run starts at a given σ: tiny ECM goes on from the σ after micro-ECM's last curve on
//! the same part, instead of running those curves again.
//!
//! **Stage 1** works on x-coordinates only: the point is multiplied by every prime p ≤ B1 as many times as the
//! largest power of p that is at most B1, then gcd(Z, n) is taken. The power of 2 is that many doublings. Each odd
//! prime is multiplied in by a Lucas chain built from Montgomery's PRAC splits ([`chain_cost`] counts its products
//! and [`multiply_prime`] runs it): an initial doubling, a final addition, and between them one addition, or one
//! addition and one doubling, per step of the descent. A plan keeps the cheapest split per prime among those it
//! tries, all ten for micro-ECM's bands and the first three for tiny ECM. A prime none of whose tried splits gives a
//! chain is multiplied in by the binary Montgomery ladder ([`ladder`]) instead; with all ten splits no prime below
//! 2^16 needs it. The formulas:
//! - `xDBL`: t₁ = (X + Z)², t₂ = (X − Z)², X' = t₁·t₂, Z' = (t₁ − t₂)·(t₂ + a24·(t₁ − t₂)) (5 products);
//! - `xADD` of P and Q with difference (X_d : Z_d): u = (X_P − Z_P)(X_Q + Z_Q), w = (X_P + Z_P)(X_Q − Z_Q),
//!   X' = Z_d·(u + w)², Z' = X_d·(u − w)² (6 products); it is symmetric in P and Q;
//! - a ladder step is one of each (11 products), and multiplying by k with the ladder takes 5 + 11·(bits(k) − 1).
//!   Stage 2 uses the ladder for `[D]Q` and for its first giant steps.
//!
//! **Stage 2** covers each prime in (B1, B2] by baby-step giant-step on x-coordinates. The baby-step size D is the
//! largest of 30, 60, 210 and 2310 with D/2 ≤ B1 (a function of B1 alone, for B1 ≥ 15), so the first giant step is
//! at least D. A prime p is written m·D ± j with m = round(p/D) and j odd, coprime to D and below D/2. Modulo a prime
//! of n, x(`[m·D]Q`) = x(`[j]Q`), that is X_mD·Z_j − X_j·Z_mD ≡ 0, exactly when `[m·D + j]Q` or `[m·D − j]Q` is the
//! identity. Each cross difference is (X_mD − X_j)(Z_mD + Z_j) − X_mD·Z_mD + X_j·Z_j: with X·Z kept for every baby
//! and giant step, a pair (m, j) that covers a prime costs 2 products (a pair m·D ± j of two primes is paid once).
//! The differences go into two accumulators by turns, so that consecutive products do not wait on each other; one
//! product joins them and one gcd is taken at the end. When a plan's baby and giant steps fit one table
//! ([`NORMALIZED_POINTS`]: every micro-ECM band, and not tiny ECM's plan), they are instead normalized to Z = 1 by one
//! inversion (Montgomery's trick, 4 products a point); a pair is then the single product by X_mD − X_j, and no X·Z
//! is kept. Which pairs cover primes is decided once per (B1, B2): at compile time for micro-ECM's bands
//! ([`MICRO_PLANS`]), at run time for tiny ECM ([`OwnedPlan`]).
//!
//! **Costs.** Each curve is charged before it runs ([`Plan::curve_products`]), in modular products at its width w
//! (1 unit each at 64 bits, 4 at 128), the sum of:
//! - the set-up, [`SETUP_PRODUCTS`] = 18 products, and one inverse, w/2 products;
//! - stage 1 ([`stage1_chains`]): 5 products per doubling for the power of 2, and for each odd prime power p^e ≤ B1,
//!   e times the products of p's chain, or of the ladder where p has no chain;
//! - a gcd, w²/256 products (16 at 64 bits, 64 at 128);
//! - when there is a stage 2, its products ([`stage2_products`]) and a second gcd, and a second inverse when its
//!   points are normalized.
//!
//! The set-up, stage-1 and stage-2 figures are exact counts of the products the curve runs, computed from B1, B2
//! and D with the plan; the inverse and gcd figures are declared equivalents, measured against the products they
//! replace. Curves that run in step share the set-up's inversion and stage 2's, and each is still charged for its
//! own, so the charge does not depend on the lane count. A tiny-ECM plan is charged before it is built: one unit per
//! [`PLAN_NUMBERS_PER_UNIT`] integers in (B1, B2], and its size in words. Micro-ECM's plans are built with the crate
//! and cost nothing at run time.

use alloc::vec;
use alloc::vec::Vec;
use rezanova_bigint::cost::Cost;

use super::arith::Modular;
use super::factor::{Split, TRIAL_COUNT, TRIAL_PRIMES, products};
use crate::meter::Meter;
use crate::outcome::{Attempt, Method};
use crate::sieve::primes_in;

/// The first curve's σ; each later curve takes the next integer. σ = 5 would give u = v.
pub(super) const FIRST_SIGMA: u64 = 6;

/// Micro-ECM's bands, ascending: (largest bit length of n, B1, B2, curve cap, curves run in step).
///
/// **B1 and B2** (Task 11, native, release). Over 2,500 of the frozen 64-bit semiprimes the median work of
/// `factor_u64` is flat across this range — 24,441 units at (300, 18000), 24,521 at (205, 5125), 25,308 at
/// (250, 5000), 25,526 at (205, 8200) and 26,000 at (165, 3300) — as ECM's theory says it should be: a larger B1
/// buys a higher chance per curve at a proportionally dearer curve. The plan's starting values are kept, since
/// nothing measured beats them; smaller B1 for the lower bands keeps a cheap curve where the factors are small.
///
/// **The curve caps** are 32 to 80, growing with the band: at the top band the median semiprime needs 4 curves and
/// the 90th percentile 12, and a part micro-ECM's cap leaves is still tried by SQUFOF, Hart's method, tiny ECM and
/// rho, so a larger cap only delays those.
///
/// **The lane count** is how many curves run in step on the same modulus, so that their independent products fill
/// the pipeline: 2 is the measured optimum. At the top band one curve alone takes 9.1 µs, two together 14.0 µs
/// (7.0 each), three 17.5 µs (5.8 each) and four 23.2 µs (5.8 each), but the wider groups overrun the curves a part
/// needs: with 4 in step `factor_u64` on the frozen semiprimes measured 44.4 µs against 43.8 µs at 2, and its 90th
/// percentile on random input rose from 25.0 to 35.9 µs.
pub(super) const MICRO_BANDS: [(u32, u64, u64, u32, usize); 7] = [
    (40, 27, 675, 32, 2),
    (44, 47, 1175, 40, 2),
    (48, 70, 1750, 48, 2),
    (52, 85, 2125, 56, 2),
    (58, 125, 3125, 64, 2),
    (62, 165, 4125, 72, 2),
    (64, 205, 5125, 80, 2),
];

/// The lane counts a band may ask for ([`MICRO_BANDS`]), in [`run_micro`].
pub(super) const MICRO_LANE_CHOICES: [usize; 3] = [1, 2, 4];

/// Tiny ECM's curves run this many at a time. At 128 bits a lane needs twice the registers of a 64-bit one and the
/// second lane loses more to spilling than it gains: Task 11 measured the frozen 128-bit semiprimes at a median of
/// 63.6 ms with one lane, 100.9 ms with two and 91.8 ms with three.
pub(super) const TINY_LANES: usize = 1;

/// Tiny ECM's B1, for every cofactor up to 128 bits.
pub(super) const TINY_B1: u64 = 11_000;

/// Tiny ECM's B2 as a multiple of B1.
pub(super) const TINY_B2_PER_B1: u64 = 100;

/// Tiny ECM's curve cap. At B1 = 11,000 a 20-digit factor takes about 90 curves on average, so 384 is a little over
/// four times the mean: Task 11 measured every one of the 1,000 frozen 128-bit semiprimes split (the five that a cap
/// of 200 left unsplit need 237, 243, 261, 275 and 353 curves), with the same median and p90 as at 200, because the
/// extra curves replace rho's 2^20 iterations, which cannot find a 64-bit factor anyway.
pub(super) const TINY_CURVES: u32 = 384;

/// A tiny-ECM plan is charged one work unit per this many integers in (B1, B2].
pub(super) const PLAN_NUMBERS_PER_UNIT: u64 = 4;

/// The modular products of a curve's set-up, besides its inversion: u, v, u³, v³, a24's numerator and denominator,
/// the product d·v³ and its place in the group's running product, the two conversions around the inversion, that
/// product's own share of the inverse, and a24 and the normalized x₀ (see [`setup_group`], whose products are
/// exactly this many a curve, whatever the lane count).
const SETUP_PRODUCTS: u64 = 18;

/// The baby-step sizes, ascending; [`baby_step_size`] takes the largest with D/2 ≤ B1.
const BABY_STEP_SIZES: [u64; 4] = [30, 60, 210, 2310];

/// The most baby steps: the odd j < 2310/2 coprime to 2310, φ(2310)/2.
const MAX_BABY: usize = 240;

/// 64-bit words per giant step's mask in a tiny-ECM plan, enough for [`MAX_BABY`] bits.
const MASK_WORDS: usize = MAX_BABY.div_ceil(64);

/// The most baby steps of a micro-ECM plan: B1 < 1155 gives D ≤ 210, and φ(210)/2 = 24, one mask word per step.
const MICRO_BABY: usize = 24;

/// The most giant steps a micro-ECM plan holds.
const MICRO_STEPS: usize = 96;

/// The products of one `xDBL` and of one `xADD` with a general difference.
const DBL_PRODUCTS: u64 = 5;
const ADD_PRODUCTS: u64 = 6;

/// The splits a chain tries, as v = value/[`CHAIN_SCALE`]: Montgomery's PRAC multipliers, the golden ratio first.
const CHAIN_SPLITS: [u64; 10] = [16180, 17236, 16183, 16179, 16124, 16328, 16202, 15802, 16172, 13820];

/// What [`CHAIN_SPLITS`] are scaled by.
const CHAIN_SCALE: u64 = 10_000;

/// A descent's step bound. The golden-ratio case takes about 1.44·log2(k) steps; a drifting ratio takes more, and a
/// descent that has not reached d = e within this many steps is dropped in favour of the ladder.
const CHAIN_STEPS: u32 = 1 << 12;

/// How many of [`CHAIN_SPLITS`] tiny ECM's plan tries per prime. Its plan is built once per factorization, so the
/// search is paid then: 3 splits leave stage 1 8.4 % shorter than the ladder and all 10 leave it 10.6 % shorter, at
/// three times the search. Micro-ECM's plans are built with the crate and try them all.
const TINY_CHAIN_SPLITS: usize = 3;

/// Odd primes a micro-ECM plan's chain table holds: all below 1155, the largest B1 a band may have.
const MICRO_CHAIN_PRIMES: usize = odd_primes_below(1155);

/// How many odd primes are below `bound`.
const fn odd_primes_below(bound: u64) -> usize {
    let mut count = 0;
    // At most one pass per odd prime below 2^16.
    while count < TRIAL_COUNT && (TRIAL_PRIMES[count] as u64) < bound {
        count += 1;
    }
    count
}

/// Stage 2's accumulators, used by turns.
const ACCUMULATORS: usize = 2;

/// Points stage 2 can normalize at once: a micro-ECM plan's baby and giant steps together. A plan with more giant
/// steps (tiny ECM's have hundreds) keeps the general pairs instead.
const NORMALIZED_POINTS: usize = MICRO_BABY + MICRO_STEPS;

/// The products of normalizing `count` points by one inversion (Montgomery's trick): the prefix products, the two
/// conversions around the inversion, the walk back and X/Z for each.
const fn normalize_products(count: usize) -> u64 {
    4 * count as u64
}

/// The modular products a gcd with n is counted as, at a width of `bits`: bits²/256, 16 at 64 bits and 64 at 128
/// (a binary gcd takes about 17 products' time at 64 bits and 55 at 128).
pub(super) fn gcd_products(bits: u32) -> u64 {
    u64::from(bits) * u64::from(bits) / 256
}

/// The modular products an inverse modulo n is counted as, at a width of `bits`: bits/2 (about 33 products' time at
/// 64 bits and 67 at 128).
fn inverse_products(bits: u32) -> u64 {
    u64::from(bits) / 2
}

/// The baby-step size for B1 ≥ 15: the largest of [`BABY_STEP_SIZES`] with D/2 ≤ B1 (below 15 even D = 30 would
/// leave primes in (B1, 15) uncovered, which [`OwnedPlan::new`] and [`MicroPlan::new`] rule out).
const fn baby_step_size(b1: u64) -> u64 {
    let mut i = BABY_STEP_SIZES.len();
    // At most 3 passes.
    while i > 1 {
        i -= 1;
        if BABY_STEP_SIZES[i] / 2 <= b1 {
            return BABY_STEP_SIZES[i];
        }
    }
    BABY_STEP_SIZES[0]
}

/// The modular products of multiplying a point by k ≥ 1 with the ladder.
const fn ladder_products(k: u64) -> u64 {
    5 + 11 * (u64::BITS - k.leading_zeros()).saturating_sub(1) as u64
}

/// The largest e with p^e ≤ B1, for 2 ≤ p ≤ B1.
const fn stage1_exponent(p: u64, b1: u64) -> u32 {
    let (mut power, mut e) = (p, 1);
    // At most 63 passes: the power at least doubles and stays at most B1 < 2^64.
    while e < u64::BITS {
        match power.checked_mul(p) {
            Some(next) if next <= b1 => {
                power = next;
                e += 1;
            }
            _ => break,
        }
    }
    e
}

/// The products of the Lucas chain that multiplies a point by the odd prime `k`, split at `r`; 0 when the descent
/// does not reach d = e = 1 within [`CHAIN_STEPS`] steps.
///
/// The chain keeps three points A = `[a]Q`, B = `[b]Q` and C = `[a − b]Q`, and a pair (d, e) whose invariant is
/// k = d·a + e·b. It starts at (A, B, C) = (2Q, Q, Q) with (d, e) = (k − r, 2r − k), so that 2(k − r) + (2r − k) = k,
/// and every move keeps both that invariant and C = A − B ([`multiply_prime`] walks the same descent over the
/// points). When d = e = 1 the answer is A + B, one addition away. With r ≈ k/φ the descent is Fibonacci-like —
/// d − e = e again and again, about 1.44·log2(k) single additions, 8.7 products a bit against the binary ladder's 10
/// (Task 11: 14.7 % off stage 1 at B1 = 205; an exhaustive search over a smaller move set reached 13.1 %).
const fn chain_cost(k: u64, r: u64) -> u64 {
    if k < 3 || k.is_multiple_of(2) || 2 * r <= k || r >= k {
        return 0;
    }
    let (mut d, mut e) = (k - r, 2 * r - k);
    // The initial doubling and the final addition.
    let mut cost = DBL_PRODUCTS + ADD_PRODUCTS;
    let mut steps = 0;
    // At most `CHAIN_STEPS` passes.
    while d != e {
        if steps == CHAIN_STEPS {
            return 0;
        }
        steps += 1;
        if d < e {
            (d, e) = (e, d);
        }
        if d <= 2 * e {
            d -= e;
            cost += ADD_PRODUCTS;
        } else if d % 2 == 0 {
            d /= 2;
            cost += ADD_PRODUCTS + DBL_PRODUCTS;
        } else if (d - e) % 2 == 0 {
            d = (d - e) / 2;
            cost += ADD_PRODUCTS + DBL_PRODUCTS;
        } else {
            d -= e;
            cost += ADD_PRODUCTS;
        }
    }
    if d == 1 { cost } else { 0 }
}

/// The cheapest chain for the odd prime `k` among the first `splits` of [`CHAIN_SPLITS`]: its split r and its
/// products. r = 0 means that no split gave a chain, and the ladder is used instead, at the ladder's cost.
const fn best_chain(k: u64, splits: usize) -> (u64, u64) {
    let (mut best_r, mut best) = (0, 0);
    let mut i = 0;
    // One pass per split tried, at most ten.
    while i < splits && i < CHAIN_SPLITS.len() {
        // r = round(k/v) for v = CHAIN_SPLITS[i]/CHAIN_SCALE; k < 2^16, so k·CHAIN_SCALE fits.
        let split = CHAIN_SPLITS[i];
        let r = (k * CHAIN_SCALE + split / 2) / split;
        let cost = chain_cost(k, r);
        if cost != 0 && (best == 0 || cost < best) {
            best = cost;
            best_r = r;
        }
        i += 1;
    }
    if best == 0 {
        (0, ladder_products(k))
    } else {
        (best_r, best)
    }
}

/// Stage 1's chain splits for a B1, one per odd prime p ≤ B1 in [`TRIAL_PRIMES`]'s order, how many there are, and
/// stage 1's products: a doubling per power of 2 in the largest 2^e ≤ B1, and for every other prime power p^e, e
/// chains for p (or e ladders, where a prime has no chain).
const fn stage1_chains<const N: usize>(b1: u64, splits: usize) -> ([u16; N], usize, u64) {
    let mut chain = [0u16; N];
    let mut count = 0;
    let mut products = DBL_PRODUCTS * stage1_exponent(2, b1) as u64;
    // At most one pass per odd prime below 2^16.
    while count < TRIAL_COUNT && (TRIAL_PRIMES[count] as u64) <= b1 {
        let p = TRIAL_PRIMES[count] as u64;
        let (r, cost) = best_chain(p, splits);
        assert!(count < N, "stage 1's chain table is too small for this B1");
        chain[count] = r as u16;
        products += cost * stage1_exponent(p, b1) as u64;
        count += 1;
    }
    (chain, count, products)
}

/// Calls `f(p)` for each prime p with lo < p ≤ hi and p > 2, from the trial-division table below 2^16 and from the
/// sieve above.
fn for_each_prime_between(lo: u64, hi: u64, mut f: impl FnMut(u64)) {
    if hi < 1 << 16 {
        let start = TRIAL_PRIMES.partition_point(|&p| u64::from(p) <= lo);
        for &p in TRIAL_PRIMES[start..].iter().take_while(|&&p| u64::from(p) <= hi) {
            f(u64::from(p));
        }
    } else {
        for p in primes_in(lo.saturating_add(1), hi.saturating_add(1)) {
            if p > 2 {
                f(p);
            }
        }
    }
}

/// The giant steps of stage 2 for (B1, B2) with baby-step size D: the first m and how many there are.
const fn giant_steps(b1: u64, b2: u64, d: u64) -> (u64, usize) {
    let half = d / 2;
    // m = round(p/D) for the smallest and largest primes; at least 1, so that [m·D]Q is never the identity.
    let first = (b1 + 1 + half) / d;
    let first = if first == 0 { 1 } else { first };
    let last = b2.saturating_add(half) / d;
    let count = if b2 > b1 && last >= first { last - first + 1 } else { 0 };
    (first, count as usize)
}

/// gcd(a, b) by Euclid's algorithm, for the plans' small numbers.
const fn small_gcd(mut a: u64, mut b: u64) -> u64 {
    // At most 93 passes: the remainders fall at least as fast as Fibonacci numbers, and F₉₃ > 2^64.
    let mut i = 0;
    while b != 0 && i < 93 {
        (a, b) = (b, a % b);
        i += 1;
    }
    a
}

/// The odd j < D/2 coprime to D, ascending, in an array of `N` (enough for D), and how many there are.
const fn babies<const N: usize>(d: u64) -> ([u16; N], usize) {
    let mut baby = [0u16; N];
    let mut count = 0;
    let mut j = 1;
    // At most 578 passes, one per odd j below D/2 ≤ 1155.
    while j < d / 2 {
        if small_gcd(j, d) == 1 && count < N {
            baby[count] = j as u16;
            count += 1;
        }
        j += 2;
    }
    (baby, count)
}

/// The modular products of stage 2, or 0 without giant steps: 2Q and the chain of odd multiples below D/2, X·Z of
/// each baby step, `[D]Q`, `[m_first·D]Q` and the next, the later giant steps, X·Z of each giant step, 2 per pair and
/// one to join the accumulators.
const fn stage2_products(d: u64, baby_count: usize, m_first: u64, steps: usize, pairs: u64) -> u64 {
    if steps == 0 {
        return 0;
    }
    let chain = (d / 4).saturating_sub(1);
    let walk = 5 + 6 * chain + ladder_products(d) + ladder_products(m_first) + 6 * (steps as u64).saturating_sub(2);
    let join = ACCUMULATORS as u64 - 1;
    if normalizes(baby_count, steps) {
        // The baby and giant steps normalized together (the inversion is charged in `curve_products`, which knows
        // the width), then one product a pair.
        walk + normalize_products(baby_count + steps) + pairs + join
    } else {
        // X·Z of each baby step and of each giant step, then two products a pair.
        walk + baby_count as u64 + steps as u64 + 2 * pairs + join
    }
}

/// Whether stage 2 normalizes its points, which needs room for them all in [`NORMALIZED_POINTS`].
const fn normalizes(baby_count: usize, steps: usize) -> bool {
    baby_count + steps <= NORMALIZED_POINTS && baby_count <= MICRO_BABY
}

/// What a tiny-ECM plan charges before it is built.
pub(super) fn plan_cost(b1: u64, b2: u64) -> Cost {
    let (_, steps) = giant_steps(b1, b2, baby_step_size(b1));
    Cost {
        work: b2.saturating_sub(b1).div_ceil(PLAN_NUMBERS_PER_UNIT),
        words: (steps * MASK_WORDS) as u64,
    }
}

/// The fixed part of ECM for one (B1, B2), as a curve reads it: borrowed from a [`MicroPlan`] or an [`OwnedPlan`].
#[derive(Clone, Copy)]
pub(super) struct Plan<'a> {
    /// The stage-1 bound.
    pub(super) b1: u64,
    /// The stage-2 bound.
    pub(super) b2: u64,
    /// The baby-step size.
    d: u64,
    /// The odd j < D/2 coprime to D, ascending.
    baby: &'a [u16],
    /// The first giant step m.
    m_first: u64,
    /// `words` words per giant step m from `m_first`: bit i is set when m·D + `baby[i]` or m·D − `baby[i]` is a
    /// prime in (B1, B2].
    masks: &'a [u64],
    /// Mask words per giant step.
    words: usize,
    /// Stage 1's chain split per odd prime p ≤ B1, in [`TRIAL_PRIMES`]'s order ([`stage1_chains`]).
    chain: &'a [u16],
    /// The largest e with 2^e ≤ B1: stage 1 starts with that many doublings.
    twos: u32,
    /// The modular products of stage 1.
    stage1: u64,
    /// The modular products of stage 2; 0 when there is none.
    stage2: u64,
    /// Whether stage 2 normalizes its points, which costs one more inversion and saves a product a pair.
    normalized: bool,
}

impl Plan<'_> {
    /// The modular products one curve is charged at a width of `bits`.
    pub(super) fn curve_products(&self, bits: u32) -> u64 {
        let stage2 = if self.stage2 == 0 {
            0
        } else if self.normalized {
            self.stage2 + gcd_products(bits) + inverse_products(bits)
        } else {
            self.stage2 + gcd_products(bits)
        };
        SETUP_PRODUCTS + inverse_products(bits) + self.stage1 + gcd_products(bits) + stage2
    }
}

/// A micro-ECM band's plan, computed at compile time.
#[derive(Clone, Copy)]
pub(super) struct MicroPlan {
    /// The band: n of at most this many bits (the last band takes every larger n).
    pub(super) bits: u32,
    /// The curve cap.
    pub(super) curves: u32,
    /// How many of its curves run in step ([`run_micro`]).
    pub(super) lanes: usize,
    b1: u64,
    b2: u64,
    d: u64,
    baby: [u16; MICRO_BABY],
    baby_count: usize,
    m_first: u64,
    /// One mask word per giant step (see [`Plan::masks`]).
    masks: [u64; MICRO_STEPS],
    steps: usize,
    chain: [u16; MICRO_CHAIN_PRIMES],
    chain_len: usize,
    twos: u32,
    stage1: u64,
    stage2: u64,
}

impl MicroPlan {
    /// The plan for a band, for 15 ≤ B1 < 1155 and B1 ≤ B2 < 2^16; anything else fails the build.
    const fn new((bits, b1, b2, curves, lanes): (u32, u64, u64, u32, usize)) -> MicroPlan {
        assert!(15 <= b1 && b1 < 1155 && b1 <= b2 && b2 < 1 << 16);
        assert!(lanes == MICRO_LANE_CHOICES[0] || lanes == MICRO_LANE_CHOICES[1] || lanes == MICRO_LANE_CHOICES[2]);
        let d = baby_step_size(b1);
        let (baby, baby_count) = babies::<MICRO_BABY>(d);
        let (m_first, steps) = giant_steps(b1, b2, d);
        assert!(steps <= MICRO_STEPS);
        let mut masks = [0u64; MICRO_STEPS];
        let mut pairs = 0;
        let mut i = 0;
        // At most one pass per odd prime below 2^16, up to B2.
        while i < TRIAL_COUNT && (TRIAL_PRIMES[i] as u64) <= b2 {
            let p = TRIAL_PRIMES[i] as u64;
            i += 1;
            if p <= b1 {
                continue;
            }
            // As in `OwnedPlan::new`: p > B1 ≥ D/2 is coprime to D, so its j is a baby step, and m ≥ m_first.
            let m = (p + d / 2) / d;
            let j = p.abs_diff(m * d);
            let mut index = 0;
            // At most 24 passes.
            while index < baby_count && baby[index] as u64 != j {
                index += 1;
            }
            if index < baby_count && m >= m_first && ((m - m_first) as usize) < steps {
                let s = (m - m_first) as usize;
                if masks[s] & (1 << index) == 0 {
                    masks[s] |= 1 << index;
                    pairs += 1;
                }
            }
        }
        let (chain, chain_len, stage1) = stage1_chains::<MICRO_CHAIN_PRIMES>(b1, CHAIN_SPLITS.len());
        let twos = stage1_exponent(2, b1);
        MicroPlan {
            bits,
            curves,
            lanes,
            b1,
            b2,
            d,
            baby,
            baby_count,
            m_first,
            masks,
            steps,
            chain,
            chain_len,
            twos,
            stage1,
            stage2: stage2_products(d, baby_count, m_first, steps, pairs),
        }
    }

    /// The plan as curves read it.
    pub(super) fn plan(&self) -> Plan<'_> {
        Plan {
            b1: self.b1,
            b2: self.b2,
            d: self.d,
            baby: &self.baby[..self.baby_count],
            m_first: self.m_first,
            masks: &self.masks[..self.steps],
            words: 1,
            chain: &self.chain[..self.chain_len],
            twos: self.twos,
            stage1: self.stage1,
            stage2: self.stage2,
            normalized: normalizes(self.baby_count, self.steps),
        }
    }
}

/// Micro-ECM's plans, one per band of [`MICRO_BANDS`], in its order.
pub(super) static MICRO_PLANS: [MicroPlan; MICRO_BANDS.len()] = {
    let mut plans = [MicroPlan::new(MICRO_BANDS[0]); MICRO_BANDS.len()];
    let mut i = 1;
    // One pass per band.
    while i < MICRO_BANDS.len() {
        plans[i] = MicroPlan::new(MICRO_BANDS[i]);
        i += 1;
    }
    plans
};

/// A plan built at run time, for tiny ECM.
pub(super) struct OwnedPlan {
    b1: u64,
    b2: u64,
    d: u64,
    baby: [u16; MAX_BABY],
    baby_count: usize,
    m_first: u64,
    /// [`MASK_WORDS`] words per giant step (see [`Plan::masks`]).
    masks: Vec<u64>,
    chain: Vec<u16>,
    twos: u32,
    stage1: u64,
    stage2: u64,
}

impl OwnedPlan {
    /// The plan for (B1, B2), for 15 ≤ B1 < 2^16. Charge [`plan_cost`] first.
    pub(super) fn new(b1: u64, b2: u64) -> OwnedPlan {
        debug_assert!((15..1 << 16).contains(&b1), "B1 = {b1} is outside [15, 2^16)");
        let d = baby_step_size(b1);
        let half = d / 2;
        let (baby, baby_count) = babies::<MAX_BABY>(d);
        // The baby index of each odd j < D/2 coprime to D; D/2 ≤ 1155.
        let mut index = [u8::MAX; 1156];
        for (i, &j) in baby[..baby_count].iter().enumerate() {
            index[usize::from(j)] = i as u8;
        }
        let (m_first, steps) = giant_steps(b1, b2, d);
        let mut masks = vec![0u64; steps * MASK_WORDS];
        let mut pairs = 0u64;
        if steps > 0 {
            for_each_prime_between(b1, b2, |p| {
                let m = (p + half) / d;
                let j = p.abs_diff(m * d);
                // A prime above B1 ≥ D/2 is coprime to D (whose primes are at most 11), so its j has an index; m is
                // below `m_first` only for primes below D/2, which are not above B1.
                let i = index.get(j as usize).copied().unwrap_or(u8::MAX);
                let Some(s) = m.checked_sub(m_first).map(|s| s as usize).filter(|&s| s < steps) else {
                    return;
                };
                if i != u8::MAX {
                    let word = s * MASK_WORDS + usize::from(i) / 64;
                    let bit = 1u64 << (i % 64);
                    if masks[word] & bit == 0 {
                        masks[word] |= bit;
                        pairs += 1;
                    }
                }
            });
        }
        // The chain table is sized for every odd prime below 2^16 and cut to the primes up to B1.
        let (table, chain_len, stage1) = stage1_chains::<TRIAL_COUNT>(b1, TINY_CHAIN_SPLITS);
        let chain = table[..chain_len].to_vec();
        let twos = stage1_exponent(2, b1);
        OwnedPlan {
            b1,
            b2,
            d,
            baby,
            baby_count,
            m_first,
            masks,
            stage1,
            chain,
            twos,
            stage2: stage2_products(d, baby_count, m_first, steps, pairs),
        }
    }

    /// The plan as curves read it.
    pub(super) fn plan(&self) -> Plan<'_> {
        Plan {
            b1: self.b1,
            b2: self.b2,
            d: self.d,
            baby: &self.baby[..self.baby_count],
            m_first: self.m_first,
            masks: &self.masks,
            words: MASK_WORDS,
            chain: &self.chain,
            twos: self.twos,
            stage1: self.stage1,
            stage2: self.stage2,
            normalized: normalizes(self.baby_count, self.masks.len() / MASK_WORDS),
        }
    }
}

/// A point (X : Z) in x-only coordinates.
#[derive(Clone, Copy)]
struct Point<W> {
    x: W,
    z: W,
}

/// The a24 and the start x₀ of each of the `L` curves a group sets up, or `Err` as [`setup_group`] describes.
type Group<M, const L: usize> = Result<([<M as Modular>::W; L], [<M as Modular>::W; L]), Option<<M as Modular>::W>>;

/// One point per curve, for the `L` curves a run keeps in step.
type Points<M, const L: usize> = [Point<<M as Modular>::W>; L];

/// X_j, Z_j and X_j·Z_j of each of at most `B` baby steps, for each of `L` curves.
type Babies<M, const L: usize, const B: usize> = [[(<M as Modular>::W, <M as Modular>::W, <M as Modular>::W); B]; L];

/// `[2]P` on the curve with a24 = (A + 2)/4 (5 products).
#[inline(always)]
fn dbl<M: Modular>(ar: &M, a24: M::W, p: Point<M::W>) -> Point<M::W> {
    let t1 = ar.sqr(ar.add(p.x, p.z));
    let t2 = ar.sqr(ar.sub(p.x, p.z));
    let t3 = ar.sub(t1, t2);
    Point {
        x: ar.mul(t1, t2),
        z: ar.mul(t3, ar.add(t2, ar.mul(a24, t3))),
    }
}

/// P + Q, given P − Q (6 products); it does not depend on the curve.
#[inline(always)]
fn add<M: Modular>(ar: &M, p: Point<M::W>, q: Point<M::W>, diff: Point<M::W>) -> Point<M::W> {
    let u = ar.mul(ar.sub(p.x, p.z), ar.add(q.x, q.z));
    let w = ar.mul(ar.add(p.x, p.z), ar.sub(q.x, q.z));
    Point {
        x: ar.mul(diff.z, ar.sqr(ar.add(u, w))),
        z: ar.mul(diff.x, ar.sqr(ar.sub(u, w))),
    }
}

/// `[k]Q` on each of `L` curves at once, for the odd prime k ≥ 3 split at `r`, by the Lucas chain [`chain_cost`]
/// counts: the same descent, with the points beside it.
///
/// The three registers hold A = `[a]Q`, B = `[b]Q` and C = `[a − b]Q`, with k = d·a + e·b throughout. Each move below is
/// derived from that invariant, and x(−P) = x(P) lets A and B swap with C unchanged:
/// - **d ← d − e**: B' = A + B (difference C), C' = B, A' = A, since (d − e)a + e(a + b) = da + eb and
///   A' − B' = −B;
/// - **d ← d/2**: C' = A + C (difference B, as A − C = B), A' = 2A, B' = B, since (d/2)(2a) + eb = da + eb and
///   A' − B' = 2a − b = a + (a − b);
/// - **d ← (d − e)/2**: B' = A + B (difference C), A' = 2A, C' = C, since ((d − e)/2)(2a) + e(a + b) = da + eb and
///   A' − B' = 2a − (a + b) = a − b.
fn multiply_prime<M: Modular, const L: usize>(
    ar: &M,
    a24: &[M::W; L],
    q: Points<M, L>,
    k: u64,
    r: u64,
) -> Points<M, L> {
    if r == 0 {
        // No chain for this prime: the ladder, as `best_chain` charged for.
        return ladder(ar, a24, q, k).0;
    }
    let mut a: Points<M, L> = core::array::from_fn(|l| dbl(ar, a24[l], q[l]));
    let (mut b, mut c) = (q, q);
    let (mut d, mut e) = (k - r, 2 * r - k);
    // At most `CHAIN_STEPS` passes, as in `chain_cost`, which walked this descent to count its products.
    for _ in 0..CHAIN_STEPS {
        if d == e {
            break;
        }
        if d < e {
            core::mem::swap(&mut d, &mut e);
            core::mem::swap(&mut a, &mut b);
        }
        if d <= 2 * e {
            d -= e;
            for l in 0..L {
                let sum = add(ar, a[l], b[l], c[l]);
                c[l] = b[l];
                b[l] = sum;
            }
        } else if d % 2 == 0 {
            d /= 2;
            for l in 0..L {
                c[l] = add(ar, a[l], c[l], b[l]);
                a[l] = dbl(ar, a24[l], a[l]);
            }
        } else if (d - e) % 2 == 0 {
            d = (d - e) / 2;
            for l in 0..L {
                b[l] = add(ar, a[l], b[l], c[l]);
                a[l] = dbl(ar, a24[l], a[l]);
            }
        } else {
            d -= e;
            for l in 0..L {
                let sum = add(ar, a[l], b[l], c[l]);
                c[l] = b[l];
                b[l] = sum;
            }
        }
    }
    // d = e = 1, so [k]Q = A + B (`chain_cost` returns 0 for a split that ends anywhere else, and the plan then
    // takes the ladder instead).
    core::array::from_fn(|l| add(ar, a[l], b[l], c[l]))
}

/// Stage 1 on each of `L` curves at once: the doublings for the power of 2, then each odd prime power p^e of the
/// plan's B1 as e chains for p.
fn stage1<M: Modular, const L: usize>(ar: &M, a24: &[M::W; L], x0: &[M::W; L], plan: &Plan<'_>) -> Points<M, L> {
    let mut q: Points<M, L> = core::array::from_fn(|l| Point { x: x0[l], z: ar.one() });
    // At most 63 passes: 2^twos ≤ B1 < 2^16.
    for _ in 0..plan.twos {
        for l in 0..L {
            q[l] = dbl(ar, a24[l], q[l]);
        }
    }
    // One pass per odd prime up to B1.
    for (&p, &r) in TRIAL_PRIMES.iter().zip(plan.chain) {
        let p = u64::from(p);
        // At most 15 passes: p^e ≤ B1 < 2^16.
        for _ in 0..stage1_exponent(p, plan.b1) {
            q = multiply_prime(ar, a24, q, p, u64::from(r));
        }
    }
    q
}

/// (`[k]P`, `[k + 1]P`) for k ≥ 1 on each of `L` curves at once, by the Montgomery ladder ([`ladder_products`] per
/// curve). The curves share k's bits, so their independent products overlap.
fn ladder<M: Modular, const L: usize>(
    ar: &M,
    a24: &[M::W; L],
    p: Points<M, L>,
    k: u64,
) -> (Points<M, L>, Points<M, L>) {
    let mut r0 = p;
    let mut r1 = core::array::from_fn(|l| dbl(ar, a24[l], p[l]));
    // One pass per bit of k below the top one, at most 63; r1 − r0 = P throughout. (A branch on the bit measured
    // faster than selecting by mask, which puts the selection on the doubling's critical path.)
    for i in (0..(u64::BITS - k.leading_zeros()).saturating_sub(1)).rev() {
        if (k >> i) & 1 == 1 {
            for l in 0..L {
                r0[l] = add(ar, r1[l], r0[l], p[l]);
                r1[l] = dbl(ar, a24[l], r1[l]);
            }
        } else {
            for l in 0..L {
                r1[l] = add(ar, r0[l], r1[l], p[l]);
                r0[l] = dbl(ar, a24[l], r0[l]);
            }
        }
    }
    (r0, r1)
}

/// A proper factor of n from a gcd, if it is one.
fn proper<M: Modular>(ar: &M, g: M::W) -> Option<M::W> {
    (g != M::W::from(1) && g != ar.modulus()).then_some(g)
}

/// Suyama's values for the curve σ: the numerator of a24, u³, the denominator 16·u³·v and v³.
fn curve_parts<M: Modular>(ar: &M, sigma: u64) -> (M::W, M::W, M::W, M::W) {
    // σ ≥ 6 and, with curve caps far below 2^32, σ² − 5 fits; wrapping keeps an absurd cap from panicking (any gcd
    // found is still a true divisor of n).
    let u = ar.to_m(M::W::from(sigma.wrapping_mul(sigma).wrapping_sub(5)));
    let v = ar.to_m(M::W::from(sigma.wrapping_mul(4)));
    let u3 = ar.mul(ar.sqr(u), u);
    let v3 = ar.mul(ar.sqr(v), v);
    let v_minus_u = ar.sub(v, u);
    let numerator = ar.mul(ar.mul(ar.sqr(v_minus_u), v_minus_u), ar.add(ar.add(ar.add(u, u), u), v));
    let mut denominator = ar.mul(u3, v);
    // Four doublings: 16·u³·v.
    for _ in 0..4 {
        denominator = ar.add(denominator, denominator);
    }
    (numerator, u3, denominator, v3)
}

/// a24 and x₀ from those values and the inverse of d·v³, where d is the denominator: a24 = numerator/d = numerator·
/// (d·v³)⁻¹·v³ and x₀ = u³/v³ = u³·(d·v³)⁻¹·d.
fn curve_from_inverse<M: Modular>(ar: &M, parts: (M::W, M::W, M::W, M::W), inverse: M::W) -> (M::W, M::W) {
    let (numerator, u3, denominator, v3) = parts;
    (
        ar.mul(numerator, ar.mul(inverse, v3)),
        ar.mul(u3, ar.mul(inverse, denominator)),
    )
}

/// The curves σ, σ + 1, …, σ + L − 1: their a24 and the x₀ of their start points (normalized, z₀ = 1), with one
/// inversion for the whole group, as [`normalize`] does for stage 2's points (each curve is charged for its own).
/// `Err` holds a factor of n when one is found, or `None` when a denominator is not invertible without one, and the
/// caller then sets the curves up one at a time.
fn setup_group<M: Modular, const L: usize>(ar: &M, sigma: u64) -> Group<M, L> {
    let zero = M::W::from(0);
    let mut parts = [(zero, zero, zero, zero); L];
    let (mut both, mut prefix) = ([zero; L], [zero; L]);
    let mut running = ar.one();
    // One pass per curve of the group: prefix[l] is the product of the first l + 1 values d·v³.
    for l in 0..L {
        parts[l] = curve_parts(ar, sigma.saturating_add(l as u64));
        both[l] = ar.mul(parts[l].2, parts[l].3);
        running = ar.mul(running, both[l]);
        prefix[l] = running;
    }
    let product = ar.from_m(running);
    let Some(inverse) = ar.inverse(product) else {
        return Err(proper(ar, ar.gcd(product)));
    };
    let mut inverse = ar.to_m(inverse);
    let (mut a24, mut x0) = ([zero; L], [zero; L]);
    // The same curves backwards, as in `normalize`.
    for l in (0..L).rev() {
        let own = if l == 0 {
            inverse
        } else {
            ar.mul(inverse, prefix[l - 1])
        };
        let (a, x) = curve_from_inverse(ar, parts[l], own);
        a24[l] = a;
        x0[l] = x;
        if l > 0 {
            inverse = ar.mul(inverse, both[l]);
        }
    }
    Ok((a24, x0))
}

/// The curves σ, σ + 1, …, σ + L − 1 run together: for each, a proper factor of n or `None`, exactly as each curve
/// run alone gives (`curves::<M, 1>`). The two inversions the curves share cannot make one curve's result another's:
/// when the set-up's fails, the curves run alone; a curve that stage 1 ends takes no part in stage 2's; and when
/// stage 2's fails, the curves are normalized one at a time ([`stage2`]).
fn curves<M: Modular, const L: usize>(ar: &M, plan: &Plan<'_>, sigma: u64) -> [Option<M::W>; L] {
    let (a24, x0) = match setup_group::<M, L>(ar, sigma) {
        Ok(group) => group,
        // A denominator with a factor of n in it ends that curve; with more than one in the group they run alone,
        // so that the others still run (a rare case).
        Err(factor) if L == 1 => return [factor; L],
        Err(_) => return core::array::from_fn(|i| curves::<M, 1>(ar, plan, sigma.saturating_add(i as u64))[0]),
    };
    let q = stage1(ar, &a24, &x0, plan);
    let mut found = [None; L];
    let mut open = [false; L];
    for l in 0..L {
        let g = ar.gcd(q[l].z);
        if g == M::W::from(1) {
            open[l] = true;
        } else {
            found[l] = Some(proper(ar, g));
        }
    }
    if !open.contains(&true) || plan.masks.is_empty() {
        return found.map(Option::flatten);
    }
    // The baby steps' table, sized for the plan: micro-ECM's fit the small one. A curve already ended by stage 1
    // runs stage 2 too, which keeps the curves in step, and its result there is not used.
    let acc = if plan.baby.len() <= MICRO_BABY {
        stage2::<M, L, MICRO_BABY>(ar, &a24, q, plan, open)
    } else {
        stage2::<M, L, MAX_BABY>(ar, &a24, q, plan, open)
    };
    core::array::from_fn(|l| found[l].unwrap_or_else(|| proper(ar, ar.gcd(acc[l]))))
}

/// X_j, Z_j and X_j·Z_j of each baby step `[j]Q` of the plan, for each of `L` curves.
fn baby_steps<M: Modular, const L: usize, const B: usize>(
    ar: &M,
    a24: &[M::W; L],
    q: Points<M, L>,
    plan: &Plan<'_>,
) -> Babies<M, L, B> {
    let zero = M::W::from(0);
    let mut baby = [[(zero, zero, zero); B]; L];
    let q2: Points<M, L> = core::array::from_fn(|l| dbl(ar, a24[l], q[l]));
    // [j]Q for odd j: [j + 2]Q = [j]Q + [2]Q with difference [j − 2]Q, and x([−1]Q) = x(Q) starts the chain.
    let (mut prev, mut cur) = (q, q);
    let half = plan.d / 2;
    let mut next = 0;
    // At most 577 passes, one per odd j below D/2 ≤ 1155.
    for j in (1..half).step_by(2) {
        if next < plan.baby.len() && u64::from(plan.baby[next]) == j {
            for l in 0..L {
                // X·Z is for the general pairs; the normalized ones take X/Z from `normalize` instead.
                let xz = if plan.normalized {
                    zero
                } else {
                    ar.mul(cur[l].x, cur[l].z)
                };
                baby[l][next] = (cur[l].x, cur[l].z, xz);
            }
            next += 1;
        }
        if j + 2 < half {
            for l in 0..L {
                let following = add(ar, cur[l], q2[l], prev[l]);
                prev[l] = cur[l];
                cur[l] = following;
            }
        }
    }
    baby
}

/// For each of `L` curves, the product of X_mD·Z_j − X_j·Z_mD over the plan's pairs (see the module documentation),
/// for at most `B` baby steps; `open` marks the curves that stage 1 left open, and the others' results are not used.
/// (The baby steps, the giant steps' start and the pairs are three functions: kept in one, the compiler's code for
/// the pairs ran 1.7 times slower.)
///
/// When the points are normalized and a Z shares a factor with n, a curve's result is that divisor of n instead, as
/// [`normalize`] gives it for the curve alone: a group whose shared inversion fails normalizes its open curves one at
/// a time, so that each gets what it gets alone.
fn stage2<M: Modular, const L: usize, const B: usize>(
    ar: &M,
    a24: &[M::W; L],
    q: Points<M, L>,
    plan: &Plan<'_>,
    open: [bool; L],
) -> [M::W; L] {
    let baby = baby_steps::<M, L, B>(ar, a24, q, plan);
    let giant = ladder(ar, a24, q, plan.d).0;
    let (g, g_next) = ladder(ar, a24, giant, plan.m_first);
    if !plan.normalized {
        return pairs(ar, &baby, giant, g, g_next, plan);
    }
    // The baby and giant steps together, normalized by one inversion a curve, so that a pair is one product.
    let zero = M::W::from(0);
    let mut points = [[Point { x: zero, z: zero }; NORMALIZED_POINTS]; L];
    let baby_count = plan.baby.len();
    let steps = plan.masks.len() / plan.words;
    for l in 0..L {
        for i in 0..baby_count {
            points[l][i] = Point {
                x: baby[l][i].0,
                z: baby[l][i].1,
            };
        }
    }
    let (mut at, mut next) = (g, g_next);
    for s in 0..steps {
        for l in 0..L {
            points[l][baby_count + s] = at[l];
        }
        // [(m + 2)·D]Q = [(m + 1)·D]Q + [D]Q with difference [m·D]Q, only while it is still needed.
        let following: Points<M, L> = core::array::from_fn(|l| {
            if s + 2 < steps {
                add(ar, next[l], giant[l], at[l])
            } else {
                next[l]
            }
        });
        at = next;
        next = following;
    }
    let count = baby_count + steps;
    // A curve that stage 1 ended is the identity modulo a prime of n, and so is every multiple of its point: its Z
    // would make the shared product 0, so it takes Z = 1 instead. At most `L` passes, one per curve.
    for l in 0..L {
        if !open[l] {
            for point in &mut points[l][..count] {
                point.z = ar.one();
            }
        }
    }
    match normalize::<M, L>(ar, &points, count) {
        Ok(normalized) => normalized_pairs(ar, &normalized, baby_count, plan),
        // A Z with a factor of n in common: that divisor is the curve's answer, as a zero accumulator would be.
        Err(divisor) if L == 1 => [divisor; L],
        // In a group, one curve's divisor would hide the others' results: each open curve is normalized alone (a
        // rare case), and gets its own pairs or its own divisor. At most `L` passes, one per curve.
        Err(_) => core::array::from_fn(|l| {
            if !open[l] {
                return ar.one();
            }
            match normalize::<M, 1>(ar, &[points[l]], count) {
                Ok(normalized) => normalized_pairs::<M, 1>(ar, &normalized, baby_count, plan)[0],
                Err(divisor) => divisor,
            }
        }),
    }
}

/// Normalizes `count` points of each curve to (X/Z : 1) by one inversion for all of them (Montgomery's trick: the
/// prefix products of the Z, one inversion of the last, then the walk back), and returns their x-coordinates.
///
/// `Err` holds gcd(P, n), where P is the product of every Z of every curve, when P has no inverse: a divisor of n
/// above 1. For one curve it is that curve's answer (proper unless its Z, taken together, are 0 modulo every prime of
/// n); a group normalizes its curves one at a time instead ([`stage2`]).
fn normalize<M: Modular, const L: usize>(
    ar: &M,
    points: &[[Point<M::W>; NORMALIZED_POINTS]; L],
    count: usize,
) -> Result<[[M::W; NORMALIZED_POINTS]; L], M::W> {
    let zero = M::W::from(0);
    let mut out = [[zero; NORMALIZED_POINTS]; L];
    let mut prefix = [[zero; NORMALIZED_POINTS]; L];
    let mut running = ar.one();
    // One pass per point of every curve: prefix holds the running product of all the Z before it, inclusive, so the
    // curves of a group share the one inversion below (each is charged for its own).
    for l in 0..L {
        for i in 0..count {
            running = ar.mul(running, points[l][i].z);
            prefix[l][i] = running;
        }
    }
    let product = ar.from_m(running);
    let Some(inverse) = ar.inverse(product) else {
        return Err(ar.gcd(product));
    };
    let mut inverse = ar.to_m(inverse);
    // The same points backwards: Z's inverse is the product before it times the inverse of the product from it on.
    for l in (0..L).rev() {
        for i in (0..count).rev() {
            let first = l == 0 && i == 0;
            let before = if i == 0 {
                prefix[l.wrapping_sub(1).min(l)][count - 1]
            } else {
                prefix[l][i - 1]
            };
            let z_inverse = if first { inverse } else { ar.mul(inverse, before) };
            out[l][i] = ar.mul(points[l][i].x, z_inverse);
            if !first {
                inverse = ar.mul(inverse, points[l][i].z);
            }
        }
    }
    Ok(out)
}

/// The pairs of stage 2 over normalized points: X_mD − X_j, one product a pair.
#[inline(never)]
fn normalized_pairs<M: Modular, const L: usize>(
    ar: &M,
    points: &[[M::W; NORMALIZED_POINTS]; L],
    baby_count: usize,
    plan: &Plan<'_>,
) -> [M::W; L] {
    let (mut acc, mut other) = ([ar.one(); L], [ar.one(); L]);
    for (s, mask) in plan.masks.chunks_exact(plan.words).enumerate() {
        for (w, &word) in mask.iter().enumerate() {
            let mut bits = word;
            // At most 64 passes, one per set bit.
            while bits != 0 {
                let i = w * 64 + bits.trailing_zeros() as usize;
                bits &= bits - 1;
                for l in 0..L {
                    let difference = ar.sub(points[l][baby_count + s], points[l][i]);
                    acc[l] = ar.mul(acc[l], difference);
                }
                core::mem::swap(&mut acc, &mut other);
            }
        }
    }
    core::array::from_fn(|l| ar.mul(acc[l], other[l]))
}

/// The pairs of stage 2, from the baby steps, `[D]Q` and the first two giant steps.
#[inline(never)]
fn pairs<M: Modular, const L: usize, const B: usize>(
    ar: &M,
    baby: &Babies<M, L, B>,
    giant: Points<M, L>,
    mut g: Points<M, L>,
    mut g_next: Points<M, L>,
    plan: &Plan<'_>,
) -> [M::W; L] {
    // Two accumulators per curve, swapped after each pair so that consecutive products into them do not wait on each
    // other (kept in registers: an indexed array measured slower). Their product is the same either way.
    let (mut acc, mut other) = ([ar.one(); L], [ar.one(); L]);
    let steps = plan.masks.len() / plan.words;
    for (s, mask) in plan.masks.chunks_exact(plan.words).enumerate() {
        let gxz: [M::W; L] = core::array::from_fn(|l| ar.mul(g[l].x, g[l].z));
        for (w, &word) in mask.iter().enumerate() {
            let mut bits = word;
            // At most 64 passes, one per set bit.
            while bits != 0 {
                let i = w * 64 + bits.trailing_zeros() as usize;
                bits &= bits - 1;
                for l in 0..L {
                    let (bx, bz, bxz) = baby[l][i];
                    let difference = ar.mul(ar.sub(g[l].x, bx), ar.add(g[l].z, bz));
                    acc[l] = ar.mul(acc[l], ar.add(ar.sub(difference, gxz[l]), bxz));
                }
                core::mem::swap(&mut acc, &mut other);
            }
        }
        // [(m + 2)·D]Q = [(m + 1)·D]Q + [D]Q with difference [m·D]Q, only while it is still needed.
        for l in 0..L {
            let following = if s + 2 < steps {
                add(ar, g_next[l], giant[l], g[l])
            } else {
                g_next[l]
            };
            g[l] = g_next[l];
            g_next[l] = following;
        }
    }
    core::array::from_fn(|l| ar.mul(acc[l], other[l]))
}

/// Runs a micro-ECM band's curves, as many in step as the band asks for.
pub(super) fn run_micro<M: Modular>(
    ar: &M,
    micro: &MicroPlan,
    meter: &mut dyn Meter,
    ledger: &mut Vec<Attempt>,
) -> Split {
    let plan = micro.plan();
    let (curves, sigma) = (micro.curves, FIRST_SIGMA);
    match micro.lanes {
        1 => run::<M, 1>(ar, &plan, curves, sigma, meter, ledger),
        4 => run::<M, 4>(ar, &plan, curves, sigma, meter, ledger),
        // `MicroPlan::new` allows no other lane count.
        _ => run::<M, 2>(ar, &plan, curves, sigma, meter, ledger),
    }
}

/// Runs up to `curves` curves, σ = `first_sigma`, `first_sigma` + 1, …, `L` at a time, and records the attempt
/// (`Ecm`, [B1, B2, first σ], runs = curves run). Each curve is charged before it runs; the curves of a group are
/// charged together, and a refusal leaves the group with the curves charged before it. When curves of a group find
/// factors, the smallest σ's is taken.
pub(super) fn run<M: Modular, const L: usize>(
    ar: &M,
    plan: &Plan<'_>,
    curves_cap: u32,
    first_sigma: u64,
    meter: &mut dyn Meter,
    ledger: &mut Vec<Attempt>,
) -> Split {
    let cost = products::<M>(plan.curve_products(M::BITS));
    let cap = u64::from(curves_cap);
    let mut ran = 0;
    let mut outcome = Split::Failed;
    // At most `cap` passes: a pass runs at least one curve, or breaks below.
    while ran < cap {
        let mut charged = 0;
        let mut stop = None;
        // At most `L` passes, one per curve of the group.
        while charged < L && ran + (charged as u64) < cap {
            if let Err(refusal) = meter.charge(cost) {
                stop = Some(refusal);
                break;
            }
            charged += 1;
        }
        if charged == 0 {
            // Only a refusal before the group's first curve: `ran < cap` leaves room for one.
            outcome = stop.map_or(Split::Failed, Split::Stopped);
            break;
        }
        let sigma = first_sigma.saturating_add(ran);
        let factor = if charged == L {
            curves::<M, L>(ar, plan, sigma).into_iter().flatten().next()
        } else {
            (0..charged as u64).find_map(|i| curves::<M, 1>(ar, plan, sigma.saturating_add(i))[0])
        };
        ran += charged as u64;
        if let Some(factor) = factor {
            outcome = Split::Found(factor.into());
            break;
        }
        if let Some(refusal) = stop {
            outcome = Split::Stopped(refusal);
            break;
        }
    }
    if ran > 0 {
        ledger.push(Attempt {
            method: Method::Ecm,
            params: [plan.b1, plan.b2, first_sigma],
            runs: ran,
        });
    }
    outcome
}

/// What this module's arithmetic is checked against: the stage-1 ladder the chains replaced, the multiplier it ran
/// over, and one curve's own set-up, which the group's batched inversion must match.
#[cfg(test)]
#[path = "ecm_reference.rs"]
mod reference;

/// The shared inversions checked against one curve at a time: the group set-up against [`reference::setup`], stage
/// 2's normalized pairs against the general ones, [`normalize`]'s refusal, and a group against each curve alone.
#[cfg(test)]
#[path = "ecm_tests.rs"]
mod equivalence;

#[cfg(test)]
mod tests {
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
            assert_eq!(
                1 << stage1_exponent(2, b1) <= b1,
                1 << (stage1_exponent(2, b1) + 1) > b1
            );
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
}
