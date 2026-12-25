// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The Lucas part of strengthened BPSW on `BigInt` (PRIMES2): the (U, V, Q) chain with halving of `word/prime.rs`,
//! with the same three checks, on [`MontgomeryCtx::mod_mul`]. Residues are ordinary ones in `[0, n)`.
//!
//! The number of products depends only on the bits of (n + 1) and on whether P is 1, so it is counted and charged
//! before the chain runs, once.

#[cfg(test)]
use core::cell::Cell;

use rezanova_bigint::{BigInt, MontgomeryCtx};

use super::symbols::jacobi;
use crate::meter::{Meter, Stop, jacobi_cost, modmul_chain_cost};

/// The results of the three checks, each on its own, so that each can be tested alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LucasChecks {
    /// The strong Lucas condition: U_k ≡ 0, or V_{k·2^r} ≡ 0 for some 0 ≤ r < s.
    pub(crate) strong: bool,
    /// V_{n+1} ≡ 2Q.
    pub(crate) v: bool,
    /// Euler's criterion on Q: Q^{(n+1)/2} ≡ Q·(Q/n).
    pub(crate) euler: bool,
}

impl LucasChecks {
    /// Whether all three hold: the Lucas part passes.
    pub(crate) fn pass(self) -> bool {
        self.strong && self.v && self.euler
    }
}

/// Arithmetic on residues in `[0, n)`, modulo the odd n > 1 of `ctx`.
struct Residues<'a> {
    ctx: &'a MontgomeryCtx,
    /// The products made, for the tests.
    #[cfg(test)]
    products: Cell<u64>,
}

impl<'a> Residues<'a> {
    fn new(ctx: &'a MontgomeryCtx) -> Residues<'a> {
        Residues {
            ctx,
            #[cfg(test)]
            products: Cell::new(0),
        }
    }

    fn n(&self) -> &BigInt {
        self.ctx.modulus()
    }

    /// The residue of any value.
    fn residue(&self, a: &BigInt) -> BigInt {
        // n > 1, so there is always a remainder.
        a.checked_rem_euclid(self.n()).unwrap_or(BigInt::ZERO)
    }

    /// The product of two residues; every product of the chain goes through here.
    fn mul(&self, a: &BigInt, b: &BigInt) -> BigInt {
        #[cfg(test)]
        self.products.set(self.products.get() + 1);
        self.ctx.mod_mul(a, b)
    }

    fn add(&self, a: &BigInt, b: &BigInt) -> BigInt {
        let sum = a + b;
        if sum < *self.n() { sum } else { &sum - self.n() }
    }

    fn sub(&self, a: &BigInt, b: &BigInt) -> BigInt {
        let difference = a - b;
        if difference.is_negative() {
            &difference + self.n()
        } else {
            difference
        }
    }

    /// a/2 mod n: a/2 for even a, (a + n)/2 for odd a, both below the odd n.
    fn half(&self, a: BigInt) -> BigInt {
        if a.is_even() {
            a.shr_floor(1)
        } else {
            (&a + self.n()).shr_floor(1)
        }
    }

    /// V_2j = V_j² − 2Q^j.
    fn double_v(&self, v: &BigInt, qk: &BigInt) -> BigInt {
        self.sub(&self.mul(v, v), &self.add(qk, qk))
    }
}

/// The number of products [`lucas`] makes for n + 1 = k·2^s with k odd, given k's bytes, little end first.
///
/// Below k's top bit: 3 a bit (U, V and Q^j doubled), and for each set bit 2 more (D·U and Q), or 4 when P ≠ 1
/// (P·U and P·V too). Then 2 for each of the s − 1 doublings of V and Q^j, and 1 for V_{n+1}.
fn chain_products(k: &[u8], k_bits: u64, s: u64, p_is_one: bool) -> u64 {
    let ones: u64 = k.iter().map(|byte| u64::from(byte.count_ones())).sum();
    let per_one = if p_is_one { 2 } else { 4 };
    3 * (k_bits - 1) + per_one * (ones - 1) + 2 * (s - 1) + 1
}

/// Steps 5–7 of the word test for odd n > 1, with `ctx` prepared for n, and D = p² − 4q. With gcd(n, 2QD) = 1
/// this is the Lucas part of the test.
///
/// Charges the chain's products before it runs, and the Jacobi symbol (q/n) before that is taken.
pub(crate) fn strong_lucas(
    n: &BigInt,
    ctx: &MontgomeryCtx,
    p: i64,
    q: i64,
    m: &mut dyn Meter,
) -> Result<LucasChecks, Stop> {
    debug_assert_eq!(ctx.modulus(), n);
    lucas(&Residues::new(ctx), n, p, q, m)
}

/// [`strong_lucas`] on residues the caller holds.
fn lucas(ring: &Residues<'_>, n: &BigInt, p: i64, q: i64, m: &mut dyn Meter) -> Result<LucasChecks, Stop> {
    let small_q = BigInt::from(q);
    let p_m = ring.residue(&BigInt::from(p));
    let q_m = ring.residue(&small_q);
    let d_m = ring.residue(&BigInt::from(p * p - 4 * q));
    let p_is_one = p_m.is_one();
    // n + 1 = k·2^s with k odd; n + 1 > 0 has a lowest set bit, and s ≥ 1.
    let above = n + &BigInt::ONE;
    let s = above.trailing_zeros().unwrap_or(0);
    let k = above.shr_floor(s);
    let k_bits = k.bit_len();
    let (_, bytes) = k.to_le_bytes();
    m.charge(modmul_chain_cost(n, chain_products(&bytes, k_bits, s, p_is_one)))?;

    // The chain starts at (U_1, V_1, Q^1) = (1, P, Q) and reads k's bits below the top one.
    let (mut u, mut v, mut qk) = (BigInt::ONE, p_m.clone(), q_m.clone());
    let times_p = |x: &BigInt| if p_is_one { x.clone() } else { ring.mul(&p_m, x) };
    for i in (0..k_bits - 1).rev() {
        u = ring.mul(&u, &v);
        v = ring.double_v(&v, &qk);
        qk = ring.mul(&qk, &qk);
        if (bytes[(i / 8) as usize] >> (i % 8)) & 1 == 1 {
            let (pu, pv, du) = (times_p(&u), times_p(&v), ring.mul(&d_m, &u));
            u = ring.half(ring.add(&pu, &v));
            v = ring.half(ring.add(&du, &pv));
            qk = ring.mul(&qk, &q_m);
        }
    }
    // Strong: U_k ≡ 0, or V_{k·2^r} ≡ 0 for some 0 ≤ r < s.
    let mut strong = u.is_zero() || v.is_zero();
    // s − 1 doublings, to V_{(n+1)/2} and Q^{(n+1)/2}.
    for _ in 1..s {
        v = ring.double_v(&v, &qk);
        qk = ring.mul(&qk, &qk);
        strong |= v.is_zero();
    }
    let v_n_plus_1 = ring.double_v(&v, &qk);

    m.charge(jacobi_cost(&small_q, n))?;
    let euler = match jacobi(&small_q, n) {
        Some(1) => q_m.clone(),
        Some(-1) => ring.sub(&BigInt::ZERO, &q_m),
        _ => BigInt::ZERO,
    };
    Ok(LucasChecks {
        strong,
        v: v_n_plus_1 == ring.add(&q_m, &q_m),
        euler: qk == euler,
    })
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use super::*;
    use crate::big::prime::{Selfridge, d_limit, selfridge};
    use crate::meter::{Counting, Unmetered, modmul_cost};
    use crate::word::prime::lucas_triple;

    const BPSW_150: &str = include_str!("../../tests/data/big/bpsw-150.tsv");
    const BPSW_300: &str = include_str!("../../tests/data/big/bpsw-300.tsv");

    fn checks(n: &BigInt, p: i64, q: i64) -> LucasChecks {
        let ctx = MontgomeryCtx::new(n).unwrap();
        strong_lucas(n, &ctx, p, q, &mut Unmetered).unwrap()
    }

    /// Selfridge's parameters, as `big/prime.rs` chooses them.
    fn parameters(n: &BigInt) -> (i64, i64) {
        match selfridge(n, d_limit(n), &mut Unmetered) {
            Ok(Selfridge::Params(p, q)) => (p, q),
            other => panic!("{n}: {other:?}"),
        }
    }

    fn rows(kinds: [&str; 2]) -> impl Iterator<Item = BigInt> {
        BPSW_150.lines().chain(BPSW_300.lines()).filter_map(move |line| {
            let cols: Vec<&str> = line.split('\t').collect();
            kinds
                .contains(&cols[1])
                .then(|| BigInt::from_str_decimal(cols[0]).unwrap())
        })
    }

    #[test]
    fn chain_charge_matches_calls() {
        let mut numbers: Vec<BigInt> = (3..400u64).step_by(2).map(BigInt::from).collect();
        // n + 1 with a long run of factors of 2, a small odd part, and a long odd part of ones.
        for k in [64, 128, 200, 521] {
            let power = BigInt::ONE.shl(k);
            numbers.push(&power - &BigInt::ONE);
            numbers.push(&power + &BigInt::ONE);
            numbers.push(&(&power * &BigInt::from(3)) - &BigInt::ONE);
        }
        numbers.extend(rows(["prime", "random"]).filter(|n| n.is_odd()).take(20));
        for n in &numbers {
            let ctx = MontgomeryCtx::new(n).unwrap();
            // P = Q = 5, and P = 1 with Q of either sign.
            for (p, q) in [(5, 5), (1, 2), (1, -2)] {
                let ring = Residues::new(&ctx);
                let mut meter = Counting::default();
                lucas(&ring, n, p, q, &mut meter).unwrap();
                let jacobi = jacobi_cost(&BigInt::from(q), n);
                let calls = ring.products.get();
                assert_eq!(meter.work, calls * modmul_cost(n).work + jacobi.work, "{n} ({p}, {q})");
                assert_eq!(meter.words, modmul_cost(n).words + jacobi.words, "{n} ({p}, {q})");
            }
        }
    }

    /// A chain the meter refuses makes no product.
    #[test]
    fn a_refused_chain_does_not_run() {
        let n = &BigInt::ONE.shl(200) + &BigInt::from(235);
        let ctx = MontgomeryCtx::new(&n).unwrap();
        let ring = Residues::new(&ctx);
        let mut short = crate::meter::Budget {
            work_left: 1,
            words_left: u64::MAX,
        };
        assert_eq!(lucas(&ring, &n, 1, 2, &mut short), Err(Stop::Work));
        assert_eq!(ring.products.get(), 0);
    }

    /// Every check equals the word test's, over small odd numbers and 128-bit ones.
    #[test]
    fn lucas_matches_word() {
        let mut stream = crate::rng::Stream::new(&[0x6c75_6361], 0, 0);
        let small = (3..40_000u128).step_by(2);
        let wide: Vec<u128> = (0..300)
            .map(|_| u128::from(stream.next_u64()) << 64 | u128::from(stream.next_u64()) | 1)
            .chain([u128::MAX, u128::MAX - 158, (1 << 127) - 1, (1 << 89) - 1])
            .collect();
        let mut compared = 0;
        for n in small.chain(wide) {
            if n.isqrt() * n.isqrt() == n {
                continue;
            }
            let Some(((_, p, q), word)) = lucas_triple(n) else {
                continue;
            };
            let big = BigInt::from(n);
            assert_eq!(parameters(&big), (p, q), "{n}");
            let got = checks(&big, p, q);
            assert_eq!([got.strong, got.v, got.euler], word, "{n}");
            compared += 1;
        }
        assert!(compared > 20_000, "{compared}");
    }

    /// Each check's own value is pinned, so a check removed alone (made to hold) fails here: on the large frozen
    /// composites, and on small ones where exactly one check holds. 5459 = 53·103 and 5777 = 53·109 are strong Lucas
    /// pseudoprimes; 913 = 11·83 passes only V, and 781 = 11·71 only Euler's criterion. No composite below 3·10^6 has
    /// one check as its only rejecter.
    #[test]
    fn lucas_checks_separately() {
        let mut rejected = [0; 3];
        let mut count = 0;
        for n in rows(["spsp2", "carmichael"]) {
            let (p, q) = parameters(&n);
            let got = checks(&n, p, q);
            for (i, held) in [got.strong, got.v, got.euler].into_iter().enumerate() {
                rejected[i] += u32::from(!held);
            }
            count += 1;
        }
        assert_eq!(count, 80);
        assert_eq!(rejected, [80, 80, 17]);
        for (n, p, q, held) in [
            (5459, 1, 2, [true, false, false]),
            (5777, 5, 5, [true, false, false]),
            (913, 5, 5, [false, true, false]),
            (781, 1, 5, [false, false, true]),
        ] {
            let n = BigInt::from(n);
            assert_eq!(parameters(&n), (p, q), "{n}");
            let got = checks(&n, p, q);
            assert_eq!([got.strong, got.v, got.euler], held, "{n}");
        }
    }

    #[test]
    fn lucas_passes_only_when_all_three_hold() {
        for bits in 0..8u8 {
            let got = LucasChecks {
                strong: bits & 1 != 0,
                v: bits & 2 != 0,
                euler: bits & 4 != 0,
            };
            assert_eq!(got.pass(), bits == 7, "{got:?}");
        }
    }

    #[test]
    fn primes_pass_all_three() {
        let mut primes = 0;
        for n in rows(["prime", "prime"]) {
            let (p, q) = parameters(&n);
            assert!(checks(&n, p, q).pass(), "{n}");
            primes += 1;
        }
        assert_eq!(primes, 70);
    }
}
