// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The Lucas part of strengthened BPSW on `BigInt` (PRIMES2): the (U, V, Q) chain with halving of `word/prime.rs`,
//! with the same three checks. U, V and Q^k are [`Residue`]s of [`MontgomeryCtx`], in Montgomery form for the whole
//! chain. P, D and Q are small, so a multiplication by one of them is bigint's product with a small number.
//!
//! The number of products depends only on the bits of (n + 1) and on whether P is 1, so it is counted and charged
//! before the chain runs, once. A multiplication by P, D or Q counts as a product.

use rezanova_bigint::{BigInt, MontScratch, MontgomeryCtx, Residue};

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

/// The multiplications of the chain, modulo the odd n > 1 of `ctx`, with the working memory they share. Every
/// multiplication that [`chain_products`] counts goes through here.
struct Products<'a> {
    ctx: &'a MontgomeryCtx,
    scratch: MontScratch,
    /// The products made, for the tests.
    #[cfg(test)]
    made: u64,
}

impl<'a> Products<'a> {
    fn new(ctx: &'a MontgomeryCtx) -> Products<'a> {
        Products {
            ctx,
            scratch: MontScratch::default(),
            #[cfg(test)]
            made: 0,
        }
    }

    fn count(&mut self) {
        #[cfg(test)]
        {
            self.made += 1;
        }
    }

    /// x ← x·y.
    fn mul(&mut self, x: &mut Residue, y: &Residue) {
        self.count();
        self.ctx.mul_assign(x, y, &mut self.scratch);
    }

    /// x ← x².
    fn square(&mut self, x: &mut Residue) {
        self.count();
        self.ctx.square_assign(x, &mut self.scratch);
    }

    /// x ← x·k.
    fn mul_small(&mut self, x: &mut Residue, k: i64) {
        self.count();
        self.ctx.mul_small_assign(x, k, &mut self.scratch);
    }

    /// out ← x·k.
    fn mul_small_into(&mut self, out: &mut Residue, x: &Residue, k: i64) {
        self.count();
        self.ctx.mul_small_into(out, x, k, &mut self.scratch);
    }

    /// V_2j = V_j² − 2Q^j, in place; `twice` is overwritten.
    fn double_v(&mut self, v: &mut Residue, qk: &Residue, twice: &mut Residue) {
        self.square(v);
        self.ctx.double_into(twice, qk);
        self.ctx.sub_assign(v, twice);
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
    lucas(&mut Products::new(ctx), n, p, q, m)
}

/// [`strong_lucas`] with the products the caller holds.
fn lucas(products: &mut Products<'_>, n: &BigInt, p: i64, q: i64, m: &mut dyn Meter) -> Result<LucasChecks, Stop> {
    let ctx = products.ctx;
    let small_q = BigInt::from(q);
    let d = p * p - 4 * q;
    let p_m = ctx.enter(&BigInt::from(p));
    let q_m = ctx.enter(&small_q);
    let p_is_one = ctx.is_one(&p_m);
    // n + 1 = k·2^s with k odd; n + 1 > 0 has a lowest set bit, and s ≥ 1.
    let above = n + &BigInt::ONE;
    let s = above.trailing_zeros().unwrap_or(0);
    let k = above.shr_floor(s);
    let k_bits = k.bit_len();
    let (_, bytes) = k.to_le_bytes();
    m.charge(modmul_chain_cost(n, chain_products(&bytes, k_bits, s, p_is_one)))?;

    // The chain starts at (U_1, V_1, Q^1) = (1, P, Q) and reads k's bits below the top one.
    let (mut u, mut v, mut qk) = (ctx.one(), p_m, q_m.clone());
    // D·U in an add-one step, and 2Q^j in a doubling of V.
    let mut spare = ctx.zero();
    for i in (0..k_bits - 1).rev() {
        products.mul(&mut u, &v);
        products.double_v(&mut v, &qk, &mut spare);
        products.square(&mut qk);
        if (bytes[(i / 8) as usize] >> (i % 8)) & 1 == 1 {
            // U ← (P·U + V)/2 and V ← (D·U + P·V)/2: D·U first, then the new U from the old V.
            products.mul_small_into(&mut spare, &u, d);
            if !p_is_one {
                products.mul_small(&mut u, p);
            }
            ctx.add_assign(&mut u, &v);
            ctx.halve_assign(&mut u);
            if !p_is_one {
                products.mul_small(&mut v, p);
            }
            ctx.add_assign(&mut v, &spare);
            ctx.halve_assign(&mut v);
            products.mul_small(&mut qk, q);
        }
    }
    // Strong: U_k ≡ 0, or V_{k·2^r} ≡ 0 for some 0 ≤ r < s.
    let mut strong = ctx.is_zero(&u) || ctx.is_zero(&v);
    // s − 1 doublings, to V_{(n+1)/2} and Q^{(n+1)/2}.
    for _ in 1..s {
        products.double_v(&mut v, &qk, &mut spare);
        products.square(&mut qk);
        strong |= ctx.is_zero(&v);
    }
    // V_{n+1}.
    products.double_v(&mut v, &qk, &mut spare);

    m.charge(jacobi_cost(&small_q, n))?;
    let euler = match jacobi(&small_q, n) {
        Some(1) => q_m.clone(),
        Some(-1) => {
            let mut minus_q = ctx.zero();
            ctx.neg_into(&mut minus_q, &q_m);
            minus_q
        }
        _ => ctx.zero(),
    };
    ctx.double_into(&mut spare, &q_m);
    Ok(LucasChecks {
        strong,
        v: v == spare,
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
                let mut products = Products::new(&ctx);
                let mut meter = Counting::default();
                lucas(&mut products, n, p, q, &mut meter).unwrap();
                let jacobi = jacobi_cost(&BigInt::from(q), n);
                let calls = products.made;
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
        let mut products = Products::new(&ctx);
        let mut short = crate::meter::Budget {
            work_left: 1,
            words_left: u64::MAX,
        };
        assert_eq!(lucas(&mut products, &n, 1, 2, &mut short), Err(Stop::Work));
        assert_eq!(products.made, 0);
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
