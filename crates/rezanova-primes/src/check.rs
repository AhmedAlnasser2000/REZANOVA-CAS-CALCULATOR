// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The certificate checker (PRIMES1 §3, PRIMES2 §5, `check.rs`): the trust anchor, to be machine-checked before the
//! first release. It trusts nothing the search code computed, and nothing the text parser checked: a certificate built
//! in code meets the same rules. It uses only `rezanova-bigint` arithmetic (modular powers, products, quotients, gcds,
//! integer square roots, comparisons) and its own trial division, holds no tables (ψ13 is its one constant from the
//! literature), calls nothing in `word/`, `big/` or `interop/`, and is unmetered.
//!
//! A certificate is valid when it is either a single `small` node with 2 ≤ p < 2^16 and p prime by trial division, or
//! one or more of the other steps, in strictly ascending order of p, each valid as below, and every one but the last
//! cited as a factor by a later step. Every step's factors keep these rules: strictly ascending, each exponent at
//! least 1 and below bits(p) (checked as (bits(q) − 1)·e < bits(p), before q^e is formed), and each q prime: below
//! 2^16 by trial division here, or else the p of an earlier step.
//!
//! **`pratt`** (version 1): 2^16 < p < 2^128 and 1 < a < p; the factors' product q₁^e₁·q₂^e₂·… equals p − 1; and
//! a^(p−1) ≡ 1 (mod p), and a^((p−1)/qᵢ) ≢ 1 (mod p) for every i. By Lucas's theorem the step proves p prime, given
//! its factors are prime.
//!
//! **`pocklington` and `bls-cube`** (version 2) are the N − 1 theorems of Brillhart, Lehmer and Selfridge, "New
//! primality criteria and factorizations of 2^m ± 1", *Math. Comp.* 29 (1975), 620–647 ("BLS"), with N the step's p,
//! F₁ the product of its factors and R₁ = (N − 1)/F₁. Their statements, verbatim (pp. 621–626):
//!
//! > The expression "N is a psp base a" will be used for a number N which satisfies the congruence
//! > a^(N−1) ≡ 1 (mod N), 1 < a < N − 1, i.e., N is a "pseudoprime" base a. (p. 621–622)
//!
//! > Throughout the rest of this paper the notation N − 1 = F₁R₁ will be used, where F₁ is the even factored portion
//! > of N − 1, R₁ is > 1, and (F₁, R₁) = 1. (p. 623)
//!
//! > THEOREM 4 (POCKLINGTON). If for each prime pᵢ dividing F₁ there exists an aᵢ such that N is a psp base aᵢ and
//! > (aᵢ^((N−1)/pᵢ) − 1, N) = 1, then each prime divisor of N is ≡ 1 (mod F₁).
//!
//! > (I) For each prime pᵢ dividing F₁ there exists an aᵢ such that N is a psp base aᵢ and
//! > (aᵢ^((N−1)/pᵢ) − 1, N) = 1.
//!
//! > COROLLARY 1. Assume (I). If F₁ > √N, then N is prime.
//!
//! > THEOREM 5. Assume (I) and let m be ≥ 1. When m > 1, assume further that λF₁ + 1 ∤ N for 1 ≤ λ < m. If
//! > (4) N < (mF₁ + 1)[2F₁² + (r − m)F₁ + 1],
//! > where r and s are defined by R₁ = (N − 1)/F₁ = 2F₁s + r, 1 ≤ r < 2F₁, then N is prime if and only if s = 0 or
//! > r² − 8s ≠ □. (r ≠ 0 since R₁ is odd.)
//!
//! > (II) For some a, N is a psp base a and (a^((N−1)/R₁) − 1, N) = 1. (p. 625)
//!
//! > COROLLARY 3. Assume (I) and (II). If all the prime factors of R₁ are ≥ B₁ and B₁F₁ > √N, then N is prime.
//! > (p. 626)
//!
//! > THEOREM 7. Assume (I) and (II), and also that the prime factors of R₁ are ≥ B₁. If
//! > (10) N < (B₁F₁ + 1)[2F₁² + (r − B₁)F₁ + 1],
//! > where r and s are defined by R₁ = 2F₁s + r, 1 ≤ r < 2F₁, then N is prime if and only if s = 0 or r² − 8s ≠ □.
//!
//! The step's `witnesses[i]` is aᵢ for pᵢ = `factors[i]`'s prime, and a bound (B₁, a) gives B₁ and (II)'s a. The four
//! forms are `pocklington` without a bound (Theorem 4 with Corollary 1), `pocklington` with one (Corollary 3),
//! `bls-cube` without one (Theorem 5 with its m) and `bls-cube` with one (Theorem 7). Each is accepted exactly when
//! the hypotheses hold, and for Theorems 5 and 7 the outcome is "N is prime"; checked as stated, together with:
//! - the explicit checks of the outside review (spec §15): N odd and N > 1; F₁R₁ = N − 1 exactly; 2 ≤ a < N (inside
//!   the psp range 1 < a < N − 1, which is what is checked); s ≥ 0 and 1 ≤ r < 2F₁; r² − 8s in signed arithmetic,
//!   with a negative value not a square; the inequalities strict, as printed. F₁ > √N is tested as F₁² > N, and
//!   B₁F₁ > √N as (B₁F₁)² > N;
//! - R₁ = 1 allowed only with Corollary 1, whose proof does not use R₁ > 1 (then F₁ = N − 1); every other form needs
//!   R₁ > 1;
//! - "the prime factors of R₁ are ≥ B₁" checked by trial division of R₁ by every d with 2 ≤ d < B₁, so
//!   2 ≤ B₁ ≤ 2^16; for Theorem 5, 1 ≤ m ≤ 2^16, refused before the λ test, and with Theorem 7, which has no m,
//!   the canonical m = 1;
//! - N at most [`MAX_PROOF_BITS`] bits.
//!
//! By the theorems each step proves its p prime, given its factors are prime, and by induction over the steps in order
//! every p is prime; the last step's p is the certified prime. The canonical-form rules (ascending order, citations,
//! the witness count, m = 1 with Theorem 7) refuse a hand-built certificate that breaks them even where it would still
//! prove its prime. A witness need not be the smallest; the prover's are.
//!
//! **`strong-bases`** (version 2): p odd with 41 < p < ψ13 = 3,317,044,064,679,887,385,961,981, and p a strong
//! probable prime to every prime base b ≤ 41: with p − 1 = 2^s·d and d odd, b^d ≡ 1, or b^(d·2^r) ≡ −1 for some
//! 0 ≤ r < s (mod p). ψ13 is the smallest composite that passes all thirteen (J. Sorenson and J. Webster, "Strong
//! pseudoprimes to twelve prime bases", *Math. Comp.* 86 (2017), Theorem 1.1), so such a p is prime. The theorem
//! rests on their published exhaustive computation, which the checker does not repeat. The step cites no factor; the
//! checker makes the bases itself, by trial division of 2 to 41. Primes up to 41 take a `small` step.
//!
//! The work is bounded by the certificate's size: every number is below 2^`MAX_PROOF_BITS`, a step takes one modular
//! power of N's size per witness, at most 2^16 trial divisions by a single word, at most 2^16 − 1 divisions for the λ
//! test, and 254 divisions per trial-divided factor (a `strong-bases` step takes thirteen powers below ψ13 and at most
//! 81 squarings after each); every exponent and parameter is bounded before it is used.

use alloc::vec;

use rezanova_bigint::{BigInt, MontgomeryCtx};

use crate::cert::{Bound1, Certificate, MAX_PROOF_BITS, NMinus1, Node};

/// Factors below 2^`LEAF_BITS` are proved by trial division; `small` nodes are below it, and `pratt` nodes above.
const LEAF_BITS: u64 = 16;

/// `pratt` steps prove primes below 2^`WORD_BITS`.
const WORD_BITS: u64 = 128;

/// The largest B₁ and m: B₁ is confirmed by trial division, and m sets the length of Theorem 5's λ test.
const MAX_PARAMETER: u32 = 1 << 16;

/// ψ13, the smallest composite that is a strong probable prime to each of the prime bases 2 to 41 (Sorenson and
/// Webster, Math. Comp. 86, 2017, Theorem 1.1). The checker's own copy: it takes nothing from the search code.
const PSI_13: u128 = 3_317_044_064_679_887_385_961_981;

/// The largest base of a `strong-bases` step; the step proves primes above it only.
const LAST_BASE: u64 = 41;

/// Whether the certificate proves its prime (see the module documentation for the rules). Unmetered; never panics.
pub fn check(c: &Certificate) -> bool {
    if let [Node::Small { p }] = c.nodes.as_slice() {
        return small_prime(p);
    }
    let Some(last) = c.nodes.len().checked_sub(1) else {
        return false;
    };
    let mut cited = vec![false; c.nodes.len()];
    // One pass per node.
    for (i, node) in c.nodes.iter().enumerate() {
        if i > 0 && prime_of(&c.nodes[i - 1]) >= prime_of(node) {
            return false;
        }
        let (earlier, marks) = (&c.nodes[..i], &mut cited[..i]);
        let valid = match node {
            Node::Pratt { p, a, factors } => pratt_node(p, a, factors, earlier, marks),
            Node::Pocklington { p, minus } => minus_step(p, minus, None, earlier, marks),
            Node::BlsCube { p, minus, m } => minus_step(p, minus, Some(*m), earlier, marks),
            Node::StrongBases { p } => strong_bases_step(p),
            // A `small` node beside others, and the N + 1 steps, which this version does not check yet.
            _ => false,
        };
        if !valid {
            return false;
        }
    }
    cited[..last].iter().all(|&was_cited| was_cited)
}

/// The prime a node names. It repeats `Node::prime` on purpose: the checker is self-contained and takes nothing from
/// the code that builds certificates.
fn prime_of(node: &Node) -> &BigInt {
    match node {
        Node::Pratt { p, .. }
        | Node::Small { p }
        | Node::Pocklington { p, .. }
        | Node::BlsCube { p, .. }
        | Node::Morrison { p, .. }
        | Node::BlsCubePlus { p, .. }
        | Node::BlsCombined { p, .. }
        | Node::StrongBases { p } => p,
    }
}

/// The product q₁^e₁·q₂^e₂·… of a step's factors, if they keep the rules every step shares (module documentation) and
/// the product is at most p − 1; `None` otherwise. Each cited earlier step is marked. `earlier` holds the steps before
/// this one, already checked and in ascending order.
fn factored_part(p: &BigInt, factors: &[(BigInt, u32)], earlier: &[Node], cited: &mut [bool]) -> Option<BigInt> {
    let leaf_bound = BigInt::ONE.shl(LEAF_BITS);
    let p_minus_1 = p - &BigInt::ONE;
    let bits = p.bit_len();
    let mut previous: Option<&BigInt> = None;
    // One pass per factor; the product only grows, and a product past p − 1 ends the pass.
    factors.iter().try_fold(BigInt::ONE, |product, (q, e)| {
        let e = u64::from(*e);
        if previous.replace(q).is_some_and(|r| r >= q) || e == 0 {
            return None;
        }
        if *q < leaf_bound {
            if !small_prime(q) {
                return None;
            }
        } else {
            let j = earlier.binary_search_by(|node| prime_of(node).cmp(q)).ok()?;
            cited[j] = true;
        }
        // q ≥ 2 here; the exponent bound comes before the power.
        let product = &product * &bounded_pow(q, e, bits)?;
        (product <= p_minus_1).then_some(product)
    })
}

/// q^e if (bits(q) − 1)·e < `bits`, else `None`, decided before the power is formed: the exponent bound. For q ≥ 2,
/// q^e ≥ 2^((bits(q) − 1)·e), so a q^e dividing p − 1 < 2^bits(p) meets the bound with `bits` = bits(p). It implies
/// e < bits(p), and keeps q^e below 2^(2·bits(p)).
fn bounded_pow(q: &BigInt, e: u64, bits: u64) -> Option<BigInt> {
    (q.bit_len().saturating_sub(1).saturating_mul(e) < bits).then(|| q.pow(e))
}

/// One `pratt` node, given the nodes before it, already checked and in ascending order, and their citation marks.
fn pratt_node(p: &BigInt, a: &BigInt, factors: &[(BigInt, u32)], earlier: &[Node], cited: &mut [bool]) -> bool {
    let leaf_bound = BigInt::ONE.shl(LEAF_BITS);
    if *p <= leaf_bound || p.bit_len() > WORD_BITS || *a <= BigInt::ONE || a >= p {
        return false;
    }
    let p_minus_1 = p - &BigInt::ONE;
    if factored_part(p, factors, earlier, cited).as_ref() != Some(&p_minus_1) {
        return false;
    }
    if a.mod_pow(&p_minus_1, p) != Some(BigInt::ONE) {
        return false;
    }
    factors.iter().all(|(q, _)| {
        let power = p_minus_1.div_exact(q).and_then(|e| a.mod_pow(&e, p));
        power.is_some_and(|x| !x.is_one())
    })
}

/// One `pocklington` step (`m` is `None`) or `bls-cube` step on N = `n`, given the nodes before it, already checked and
/// in ascending order, and their citation marks. Every cheap condition is checked before the first modular power.
fn minus_step(n: &BigInt, minus: &NMinus1, m: Option<u32>, earlier: &[Node], cited: &mut [bool]) -> bool {
    let NMinus1 {
        factors,
        witnesses,
        bound,
    } = minus;
    // N odd, N > 1, at most MAX_PROOF_BITS bits; at least one factor, and one witness for each.
    if !n.is_odd() || *n <= BigInt::ONE || n.bit_len() > u64::from(MAX_PROOF_BITS) {
        return false;
    }
    if factors.is_empty() || witnesses.len() != factors.len() {
        return false;
    }
    let Some(f1) = factored_part(n, factors, earlier, cited) else {
        return false;
    };
    let n_minus_1 = n - &BigInt::ONE;
    // F₁R₁ = N − 1 exactly, F₁ even and (F₁, R₁) = 1: the standing notation.
    let Some(r1) = n_minus_1.div_exact(&f1) else {
        return false;
    };
    if !f1.is_even() || !f1.gcd(&r1).is_one() {
        return false;
    }
    // R₁ ≥ 1 here; R₁ > 1 in every form but Corollary 1.
    if (m.is_some() || bound.is_some()) && r1.is_one() {
        return false;
    }
    // Every witness in the psp range 1 < a < N − 1.
    let in_range = |a: &BigInt| *a > BigInt::ONE && *a < n_minus_1;
    if !witnesses
        .iter()
        .chain(bound.as_ref().map(|b| &b.r_witness))
        .all(in_range)
    {
        return false;
    }
    if let Some(Bound1 { b, .. }) = bound
        && !((2..=MAX_PARAMETER).contains(b) && no_factor_below(&r1, *b))
    {
        return false;
    }
    let theorem = match (m, bound) {
        // Corollary 1: F₁ > √N.
        (None, None) => f1.square() > *n,
        // Corollary 3: B₁F₁ > √N.
        (None, Some(Bound1 { b, .. })) => (&BigInt::from(*b) * &f1).square() > *n,
        // Theorem 5: 1 ≤ m ≤ 2^16, (4) and the prime outcome, then λF₁ + 1 ∤ N for 1 ≤ λ < m.
        (Some(m), None) => {
            (1..=MAX_PARAMETER).contains(&m) && cube_theorem(n, &f1, &r1, m) && no_lambda_divisor(n, &f1, m)
        }
        // Theorem 7: (10) and the prime outcome, with the canonical m = 1.
        (Some(m), Some(Bound1 { b, .. })) => m == 1 && cube_theorem(n, &f1, &r1, *b),
    };
    if !theorem {
        return false;
    }
    // (I) for every factor, and (II) when there is a bound: one modular power of N's size each.
    let Some(ctx) = MontgomeryCtx::new(n) else {
        return false;
    };
    let condition_1 = |((q, _), a): (&(BigInt, u32), &BigInt)| psp_coprime(&ctx, &n_minus_1, a, q);
    let condition_2 = |b: &Bound1| psp_coprime(&ctx, &n_minus_1, &b.r_witness, &r1);
    factors.iter().zip(witnesses).all(condition_1) && bound.as_ref().is_none_or(condition_2)
}

/// Whether N, `ctx`'s modulus, is a psp base a and (a^((N−1)/d) − 1, N) = 1: condition (I) for d = pᵢ, and (II) for
/// d = R₁. With x = a^((N−1)/d) mod N, a^(N−1) ≡ x^d (mod N), so one power of N's size serves both (BLS, Remark 2 to
/// Theorem 1). The gcd of x − 1 with N is that of a^((N−1)/d) − 1, as the two are congruent modulo N.
fn psp_coprime(ctx: &MontgomeryCtx, n_minus_1: &BigInt, a: &BigInt, d: &BigInt) -> bool {
    let Some(x) = n_minus_1.div_exact(d).and_then(|e| ctx.mod_pow(a, &e)) else {
        return false;
    };
    let psp = ctx.mod_pow(&x, d).is_some_and(|y| y.is_one());
    psp && (&x - &BigInt::ONE).gcd(ctx.modulus()).is_one()
}

/// Whether R₁ has no prime factor below B₁, by trial division by every d with 2 ≤ d < B₁ ≤ 2^16.
fn no_factor_below(r1: &BigInt, b1: u32) -> bool {
    (2..b1).all(|d| r1.rem_euclid_u64(u64::from(d)) != Some(0))
}

/// λF₁ + 1 ∤ N for 1 ≤ λ < m (Theorem 5, when m > 1): at most 2^16 − 1 divisions.
fn no_lambda_divisor(n: &BigInt, f1: &BigInt, m: u32) -> bool {
    (1..m).all(|lambda| n.div_exact(&(&(&BigInt::from(lambda) * f1) + &BigInt::ONE)).is_none())
}

/// Theorem 5's inequality (4) with k = m, or Theorem 7's (10) with k = B₁, and their outcome "N is prime": with
/// R₁ = 2F₁s + r, 1 ≤ r < 2F₁ and s ≥ 0, N < (kF₁ + 1)[2F₁² + (r − k)F₁ + 1], and s = 0 or r² − 8s is not a square.
fn cube_theorem(n: &BigInt, f1: &BigInt, r1: &BigInt, k: u32) -> bool {
    let two_f1 = f1.shl(1);
    let Some((s, r)) = r1.checked_div_rem_euclid(&two_f1) else {
        return false;
    };
    // As printed; R₁ odd and positive makes both hold.
    if s.is_negative() || r < BigInt::ONE || r >= two_f1 {
        return false;
    }
    let k = BigInt::from(k);
    // Signed: r − k, and with it the bracket, may be negative.
    let bracket = &(&f1.square().shl(1) + &(&(&r - &k) * f1)) + &BigInt::ONE;
    let right = &(&(&k * f1) + &BigInt::ONE) * &bracket;
    if *n >= right {
        return false;
    }
    // r² − 8s, signed; `isqrt` has no root for a negative value, which is not a square.
    let t = &r.square() - &s.shl(3);
    s.is_zero() || t.isqrt().is_none_or(|root| root.square() != t)
}

/// One `strong-bases` step: p odd, 41 < p < ψ13, and a strong probable prime to every prime base up to 41.
fn strong_bases_step(p: &BigInt) -> bool {
    if !p.is_odd() || *p <= BigInt::from(LAST_BASE) || *p >= BigInt::from(PSI_13) {
        return false;
    }
    let Some(ctx) = MontgomeryCtx::new(p) else {
        return false;
    };
    // p − 1 = 2^s·d with d odd; p − 1 ≥ 42 is not zero.
    let p_minus_1 = p - &BigInt::ONE;
    let Some(s) = p_minus_1.trailing_zeros() else {
        return false;
    };
    let d = p_minus_1.shr_floor(s);
    // The thirteen primes up to 41.
    (2..=LAST_BASE)
        .map(BigInt::from)
        .filter(small_prime)
        .all(|b| strong_probable_prime(&ctx, &p_minus_1, &d, s, &b))
}

/// Whether p, `ctx`'s modulus, is a strong probable prime to base b, with p − 1 = 2^s·d and d odd: b^d ≡ 1, or
/// b^(d·2^r) ≡ −1 for some 0 ≤ r < s.
fn strong_probable_prime(ctx: &MontgomeryCtx, p_minus_1: &BigInt, d: &BigInt, s: u64, b: &BigInt) -> bool {
    let Some(mut x) = ctx.mod_pow(b, d) else {
        return false;
    };
    if x.is_one() || x == *p_minus_1 {
        return true;
    }
    // At most s − 1 < 82 squarings, p being below ψ13 < 2^82.
    for _ in 1..s {
        x = ctx.mod_mul(&x, &x);
        if x == *p_minus_1 {
            return true;
        }
    }
    false
}

/// Whether q is a prime below 2^16, by trial division by every d ≥ 2 with d² ≤ q.
fn small_prime(q: &BigInt) -> bool {
    let Some(q) = q.to_u64().filter(|&q| (2..1 << LEAF_BITS).contains(&q)) else {
        return false;
    };
    // At most 254 divisions: d² ≤ q < 2^16.
    (2..).take_while(|d| d * d <= q).all(|d| q % d != 0)
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use super::*;

    fn big(x: u64) -> BigInt {
        BigInt::from(x)
    }

    #[test]
    fn bounded_pow_refuses_before_forming_the_power() {
        // q = 1185·2^980 + 1, the 991-bit prime that `tests/check_minus.rs` cites to the power 32767.
        let q = &(&big(1185) * &BigInt::ONE.shl(980)) + &BigInt::ONE;
        assert_eq!(q.bit_len(), 991);
        // Each side of (bits(q) − 1)·e < bits: 990·33 = 32670 < 32768 ≤ 33660 = 990·34. These come first, so that a
        // checker without the bound fails here at once.
        assert_eq!(bounded_pow(&q, 33, 32_768), Some(q.pow(33)));
        assert_eq!(bounded_pow(&q, 34, 32_768), None);
        // Equality is refused: 257 has 9 bits, 8·7 = 56 < 64 = 8·8.
        assert_eq!(bounded_pow(&big(257), 7, 64), Some(big(257).pow(7)));
        assert_eq!(bounded_pow(&big(257), 8, 64), None);
        // For 2 and 3, bits(q) − 1 = 1: the bound is e < bits exactly.
        assert_eq!(bounded_pow(&big(3), 32_767, 32_768), Some(big(3).pow(32_767)));
        assert_eq!(bounded_pow(&big(2), 32_768, 32_768), None);
        // q^32767 would have 32 million bits: (991 − 1)·32767 ≥ 32768.
        assert_eq!(bounded_pow(&q, 32_767, 32_768), None);
        assert_eq!(bounded_pow(&big(2), u64::from(u32::MAX), 32_768), None);
    }

    #[test]
    fn factored_part_stops_past_p_minus_1() {
        // p = 3·2^10 + 1 = 3073, 12 bits.
        let p = big(3073);
        let list =
            |factors: &[(u64, u32)]| -> Vec<(BigInt, u32)> { factors.iter().map(|&(q, e)| (big(q), e)).collect() };
        assert_eq!(
            factored_part(&p, &list(&[(2, 10), (3, 1)]), &[], &mut []),
            Some(big(3072))
        );
        // 2^11 ≤ p − 1 and 3^11 meets the exponent bound ((2 − 1)·11 < 12), but 2^11·3^11 passes p − 1.
        assert_eq!(factored_part(&p, &list(&[(2, 11), (3, 11)]), &[], &mut []), None);
        // Every prime below 256, each to the largest exponent the bound allows: refused at the second factor.
        let oversize: Vec<(BigInt, u32)> = (2..256)
            .filter(|&q| small_prime(&big(q)))
            .map(|q| {
                let e = 11 / (big(q).bit_len() - 1);
                (big(q), u32::try_from(e).expect("e"))
            })
            .collect();
        assert_eq!(oversize.len(), 54);
        assert_eq!(factored_part(&p, &oversize, &[], &mut []), None);
        assert_eq!(factored_part(&p, &oversize[..1], &[], &mut []), Some(big(2048)));
    }
}
