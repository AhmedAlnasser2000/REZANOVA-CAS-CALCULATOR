// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The certificate checker (PRIMES1 §3, PRIMES2 §5, `check.rs`): the trust anchor, to be machine-checked before the
//! first release. It trusts nothing the search code computed, and nothing the text parser checked: a certificate built
//! in code meets the same rules. It uses only `rezanova-bigint` arithmetic (modular powers, products, quotients, gcds,
//! integer square roots, comparisons), its own trial division, its own Jacobi symbol and its own Lucas sequences,
//! holds no tables (ψ13 is its one constant from the literature), calls nothing in `word/`, `big/` or `interop/`, and
//! is unmetered.
//!
//! A certificate is valid when it is either a single `small` node with 2 ≤ p < 2^16 and p prime by trial division, or
//! one or more of the other steps, in strictly ascending order of p, each valid as below, and every one but the last
//! cited as a factor by a later step. Every step's factors keep these rules: strictly ascending, each exponent at
//! least 1 and below the bit length of the number they divide (p − 1, or p + 1 for the N + 1 side; checked as
//! (bits(q) − 1)·e < bits, before q^e is formed), their product at most that number, and each q prime: below 2^16 by
//! trial division here, or else the p of an earlier step.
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
//! **`morrison`, `bls-cube-plus` and `bls-combined`** (version 2) are BLS's N + 1 theorems, with N the step's p, F₂ the
//! product of its `f` factors after `d`, and R₂ = (N + 1)/F₂; `bls-combined` adds the N − 1 side above, with its F₁
//! and R₁. Their statements, verbatim (pp. 627–635):
//!
//! > The Lucas sequences {U_k} and {V_k} are defined recursively by the formulas:
//! > U_(k+2) = PU_(k+1) − QU_k, k ≥ 0, U₀ = 0, U₁ = 1,
//! > V_(k+2) = PV_(k+1) − QV_k, k ≥ 0, V₀ = 2, V₁ = P,
//! > where P and Q are integers such that D = P² − 4Q ≠ 0. (p. 627)
//!
//! > In what follows the notation ε_t will be used for the value of the Jacobi symbol (D/t). (p. 627)
//!
//! > To compute U_m (mod N) one can use the formulas: U_2k = U_kV_k and V_2k = V_k² − 2Q^k for doubling the subscript,
//! > and U_(2k+1) = (PU_2k + V_2k)/2 and V_(2k+1) = (DU_2k + PV_2k)/2 for a "side-step" of 1. (p. 628)
//!
//! > Throughout this section the notation N + 1 = F₂R₂ will be used, where F₂ is the even factored portion of N + 1,
//! > R₂ is > 1, and (F₂, R₂) = 1. (p. 631)
//!
//! > THEOREM 16 (MORRISON [12]). Consider the set U of Lucus [sic] sequences {U_n^(i)} with the given discriminant D
//! > for which (D/N) = −1. If for each prime qᵢ dividing F₂ there exists a Lucas sequence in U such that
//! > N | U_(N+1)^(i) and (U_((N+1)/qᵢ)^(i), N) = 1, then each prime divisor n of N is ≡ ε_n (mod F₂).
//!
//! > (III) For each prime qᵢ dividing F₂ there exists a Lucas sequence {U_k^(i)} with discriminant D for which
//! > (D/N) = −1, N | U_(N+1)^(i), and (U_((N+1)/qᵢ)^(i), N) = 1.
//!
//! > COROLLARY 8. Assume (III). If F₂ > √N + 1, then N is prime.
//!
//! > In what follows the notation F̄₁ = F₁/2 and F̄₂ = F₂/2 will be used.
//!
//! > THEOREM 17. Assume (III) and let m be ≥ 1. When m > 1, then assume further that λF₂ ± 1 ∤ N, 1 ≤ λ < m. If
//! > N < (mF₂ − 1)[2F₂² + (m − |r|)F₂ + 1],
//! > where r and s are defined by R₂ = 2F₂s + r, |r| < F₂, then N is prime if and only if s = 0 or r² + 8s ≠ □.
//! > (pp. 631–632)
//!
//! > Remark. The value of r in Theorem 17 is chosen to be the absolutely least remainder because c − d may well be
//! > negative. (p. 632)
//!
//! > (IV) For some Lucas sequence {U_k} for which (D/N) = −1, N | U_(N+1) and (U_((N+1)/R₂), N) = 1. (p. 633)
//!
//! > COROLLARY 10. Assume (III) and (IV). If all the prime factors of R₂ are ≥ B₂ and B₂F₂ > √N + 1, then N is
//! > prime.
//!
//! > THEOREM 19. Assume (III) and (IV), and also that the prime factors of R₂ are ≥ B₂. If
//! > (22) N < (B₂F₂ − 1)[2F₂² + (B₂ − |r|)F₂ + 1],
//! > where r and s are defined by R₂ = 2F₂s + r, |r| < F₂, then N is prime if and only if s = 0 or r² + 8s ≠ □.
//!
//! > THEOREM 20. Assume (I)–(IV), and suppose the prime factors of R₁ and R₂ are respectively ≥ B₁ and B₂. Define r
//! > and s by R₁ = F̄₂s + r, 0 ≤ r < F̄₂, and let
//! > G = max(B₁F₁ + 1, B₂F₂ − 1, mF₁F̄₂ + rF₁ + 1), m ≥ 1.
//! > Further, in the case that G = mF₁F̄₂ + rF₁ + 1, assume (λF₁F̄₂ + rF₁ + 1) ∤ N, δ₀^r ≤ λ < m, where δ₀^r is the
//! > Kronecker delta. (Note: When r = 0 and m = 1, the λ interval is empty.) If N < G(B₁B₂F₁F̄₂ + 1), then N is
//! > prime. (pp. 634–635)
//!
//! Morrison's own statement (*Math. Comp.* 29 (1975), 181–182) names the one D at the start: "Let D be an integer
//! such that the Jacobi symbol (D/N) = −1, and let N + 1 = R∏pᵢ^αᵢ where, for all i, pᵢ is prime and (R, pᵢ) = 1. If
//! for each i there exists a Lucas sequence {U_k^(i)} with discriminant D such that (1) N | U_(N+1)^(i) and
//! (2) (U_((N+1)/pᵢ)^(i), N) = 1, then every prime divisor n of N satisfies n ≡ ±1 (mod ∏pᵢ^αᵢ)."
//!
//! The step's `pairs[i]` is (P, Q) of the sequence for qᵢ = `factors[i]`'s prime, its `d` is D, and a bound
//! (B₂, (P, Q)) gives B₂ and (IV)'s sequence. The five forms are `morrison` without a bound (Theorem 16 with
//! Corollary 8), `morrison` with one (Corollary 10), `bls-cube-plus` without one (Theorem 17 with its m),
//! `bls-cube-plus` with one (Theorem 19), and `bls-combined` (Theorem 20, with its m, both bounds, the witnesses of
//! (I) and (II) on the N − 1 side, and the pairs of (III) and (IV) on the N + 1 side). Each is accepted exactly when
//! the hypotheses hold, and for Theorems 17 and 19 the outcome is "N is prime"; checked as stated, together with:
//! - N odd, N > 1 and N at most [`MAX_PROOF_BITS`] bits; F₂R₂ = N + 1 exactly, F₂ even and (F₂, R₂) = 1;
//! - R₂ = 1 allowed only with Corollary 8, whose proof uses only Theorem 16 (then F₂ = N + 1); every other form needs
//!   R₂ > 1;
//! - one discriminant, as Theorem 16's "the given discriminant D" and Morrison's statement have it: D is shared by
//!   every sequence of (III) and by (IV)'s, since Corollary 9 joins Theorems 16 and 18 into one ε_n. Every pair has
//!   P² − 4Q = D, Q ≠ 0 and (N, Q) = 1, and (D/N) = −1 by the checker's own Jacobi symbol. D, P and Q have at most
//!   `MAX_PROOF_BITS` bits each, checked before any is squared;
//! - F₂ > √N + 1 tested as (F₂ − 1)² > N, and B₂F₂ > √N + 1 as (B₂F₂ − 1)² > N (both sides positive);
//! - "the prime factors of R₂ are ≥ B₂" checked by trial division of R₂ by every d with 2 ≤ d < B₂, so
//!   2 ≤ B₂ ≤ 2^16, and B₁ likewise for Theorem 20; for Theorems 17 and 20, 1 ≤ m ≤ 2^16, refused before any λ test,
//!   and with Theorem 19, which has no m, the canonical m = 1;
//! - Theorems 17 and 19: r the absolutely least remainder, s ≥ 0 and |r| < F₂ as printed, |r| in the inequality, and
//!   r² + 8s; Theorem 20: G compared exactly, the λ test whenever G equals the third term (ties included), and λ from
//!   δ₀^r, that is from 1 when r = 0 and from 0 otherwise. Every inequality is strict, as printed.
//!
//! U_k (mod N) is computed by the chain of p. 628 above, from U₁ = 1, V₁ = P and Q¹ = Q, with the halving taken modulo
//! the odd N; N | U_(N+1) is checked once for each distinct pair.
//!
//! By the theorems each step proves its p prime, given its factors are prime, and by induction over the steps in order
//! every p is prime; the last step's p is the certified prime. The canonical-form rules (ascending order, citations,
//! the witness and pair counts, m = 1 with Theorems 7 and 19) refuse a hand-built certificate that breaks them even
//! where it would still prove its prime. A witness or pair need not be the smallest; the prover's are.
//!
//! **`strong-bases`** (version 2): p odd with 41 < p < ψ13 = 3,317,044,064,679,887,385,961,981, and p a strong
//! probable prime to every prime base b ≤ 41: with p − 1 = 2^s·d and d odd, b^d ≡ 1, or b^(d·2^r) ≡ −1 for some
//! 0 ≤ r < s (mod p). ψ13 is the smallest composite that passes all thirteen (J. Sorenson and J. Webster, "Strong
//! pseudoprimes to twelve prime bases", *Math. Comp.* 86 (2017), Theorem 1.1), so such a p is prime. The theorem
//! rests on their published exhaustive computation, which the checker does not repeat. The step cites no factor; the
//! checker makes the bases itself, by trial division of 2 to 41. Primes up to 41 take a `small` step.
//!
//! The work is bounded by the certificate's size: every number is below 2^`MAX_PROOF_BITS`, a step takes one modular
//! power of N's size per witness and at most two Lucas chains of N's size per pair, at most 2^16 trial divisions by a
//! single word per bound, at most 2^16 − 1 rounds of a λ test, and 254 divisions per trial-divided factor (a
//! `strong-bases` step takes thirteen powers below ψ13 and at most 81 squarings after each); every exponent and
//! parameter is bounded before it is used. A step may be refused only at its last witness or pair, so a refusal can
//! cost as much as an acceptance: every modular power and Lucas chain of the step. The λ loops at m = 2^16 do one or
//! two divisions of N, of full size, in each round.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::{BigInt, MontgomeryCtx};

use crate::cert::{Bound1, Bound2, Certificate, MAX_PROOF_BITS, NMinus1, NPlus1, Node};

/// Factors below 2^`LEAF_BITS` are proved by trial division; `small` nodes are below it, and `pratt` nodes above.
const LEAF_BITS: u64 = 16;

/// `pratt` steps prove primes below 2^`WORD_BITS`.
const WORD_BITS: u64 = 128;

/// The largest B₁, B₂ and m: the bounds are confirmed by trial division, and m sets the length of the λ tests.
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
            Node::Morrison { p, plus } => plus_step(p, plus, None, earlier, marks),
            Node::BlsCubePlus { p, plus, m } => plus_step(p, plus, Some(*m), earlier, marks),
            Node::BlsCombined { p, minus, plus, m } => combined_step(p, minus, plus, *m, earlier, marks),
            Node::StrongBases { p } => strong_bases_step(p),
            // A `small` node beside others.
            Node::Small { .. } => false,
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

/// The product q₁^e₁·q₂^e₂·… of a step's factors, if they keep the rules every step shares (module documentation) for
/// the number `target` they divide (p − 1, or p + 1) and the product is at most `target`; `None` otherwise. Each cited
/// earlier step is marked. `earlier` holds the steps before this one, already checked and in ascending order.
fn factored_part(target: &BigInt, factors: &[(BigInt, u32)], earlier: &[Node], cited: &mut [bool]) -> Option<BigInt> {
    let leaf_bound = BigInt::ONE.shl(LEAF_BITS);
    let bits = target.bit_len();
    let mut previous: Option<&BigInt> = None;
    // One pass per factor; the product only grows, and a product past the target ends the pass.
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
        (product <= *target).then_some(product)
    })
}

/// q^e if (bits(q) − 1)·e < `bits`, else `None`, decided before the power is formed: the exponent bound. For q ≥ 2,
/// q^e ≥ 2^((bits(q) − 1)·e), so a q^e dividing a number t < 2^bits(t) meets the bound with `bits` = bits(t). It
/// implies e < bits(t), and keeps q^e below 2^(2·bits(t)).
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
    if factored_part(&p_minus_1, factors, earlier, cited).as_ref() != Some(&p_minus_1) {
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
    if !n.is_odd() || *n <= BigInt::ONE || n.bit_len() > u64::from(MAX_PROOF_BITS) {
        return false;
    }
    // R₁ > 1 in every form but Corollary 1.
    let corollary_1 = m.is_none() && minus.bound.is_none();
    let Some((f1, r1)) = minus_side(n, minus, corollary_1, earlier, cited) else {
        return false;
    };
    let theorem = match (m, &minus.bound) {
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
    theorem && minus_powers(n, minus, &r1)
}

/// The conditions of an N − 1 side that need no modular power, for an odd N = `n` > 1 of at most `MAX_PROOF_BITS`
/// bits: at least one factor and one witness for each; F₁R₁ = N − 1 exactly, F₁ even and (F₁, R₁) = 1 (the standing
/// notation); R₁ > 1 unless `r1_may_be_one`; every witness in the psp range 1 < a < N − 1; and, with a bound,
/// 2 ≤ B₁ ≤ 2^16 and no prime factor of R₁ below B₁. Gives (F₁, R₁).
fn minus_side(
    n: &BigInt,
    minus: &NMinus1,
    r1_may_be_one: bool,
    earlier: &[Node],
    cited: &mut [bool],
) -> Option<(BigInt, BigInt)> {
    let NMinus1 {
        factors,
        witnesses,
        bound,
    } = minus;
    if factors.is_empty() || witnesses.len() != factors.len() {
        return None;
    }
    let n_minus_1 = n - &BigInt::ONE;
    let f1 = factored_part(&n_minus_1, factors, earlier, cited)?;
    let r1 = n_minus_1.div_exact(&f1)?;
    if !f1.is_even() || !f1.gcd(&r1).is_one() || (r1.is_one() && !r1_may_be_one) {
        return None;
    }
    let in_range = |a: &BigInt| *a > BigInt::ONE && *a < n_minus_1;
    if !witnesses
        .iter()
        .chain(bound.as_ref().map(|b| &b.r_witness))
        .all(in_range)
    {
        return None;
    }
    if let Some(Bound1 { b, .. }) = bound
        && !((2..=MAX_PARAMETER).contains(b) && no_factor_below(&r1, *b))
    {
        return None;
    }
    Some((f1, r1))
}

/// (I) for every factor, and (II) when there is a bound: one modular power of N's size each.
fn minus_powers(n: &BigInt, minus: &NMinus1, r1: &BigInt) -> bool {
    let Some(ctx) = MontgomeryCtx::new(n) else {
        return false;
    };
    let n_minus_1 = n - &BigInt::ONE;
    let condition_1 = |((q, _), a): (&(BigInt, u32), &BigInt)| psp_coprime(&ctx, &n_minus_1, a, q);
    let condition_2 = |b: &Bound1| psp_coprime(&ctx, &n_minus_1, &b.r_witness, r1);
    minus.factors.iter().zip(&minus.witnesses).all(condition_1) && minus.bound.as_ref().is_none_or(condition_2)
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

/// Whether r has no prime factor below B, by trial division by every d with 2 ≤ d < B ≤ 2^16: B₁ for R₁, B₂ for R₂.
fn no_factor_below(r: &BigInt, b: u32) -> bool {
    (2..b).all(|d| r.rem_euclid_u64(u64::from(d)).is_some_and(|rest| rest != 0))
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
    s.is_zero() || t.is_negative() || t.isqrt().is_some_and(|root| root.square() != t)
}

/// One `morrison` step (`m` is `None`) or `bls-cube-plus` step on N = `n`, given the nodes before it, already checked
/// and in ascending order, and their citation marks. Every cheap condition is checked before the first Lucas chain.
fn plus_step(n: &BigInt, plus: &NPlus1, m: Option<u32>, earlier: &[Node], cited: &mut [bool]) -> bool {
    // R₂ > 1 in every form but Corollary 8.
    let corollary_8 = m.is_none() && plus.bound.is_none();
    let Some((f2, r2)) = plus_side(n, plus, corollary_8, earlier, cited) else {
        return false;
    };
    let theorem = match (m, &plus.bound) {
        // Corollary 8: F₂ > √N + 1, that is F₂ − 1 > √N with F₂ − 1 ≥ 1.
        (None, None) => (&f2 - &BigInt::ONE).square() > *n,
        // Corollary 10: B₂F₂ > √N + 1.
        (None, Some(Bound2 { b, .. })) => (&(&BigInt::from(*b) * &f2) - &BigInt::ONE).square() > *n,
        // Theorem 17: 1 ≤ m ≤ 2^16, its inequality and the prime outcome, then λF₂ ± 1 ∤ N for 1 ≤ λ < m.
        (Some(m), None) => {
            (1..=MAX_PARAMETER).contains(&m) && cube_plus_theorem(n, &f2, &r2, m) && no_plus_lambda_divisor(n, &f2, m)
        }
        // Theorem 19: (22) and the prime outcome, with the canonical m = 1.
        (Some(m), Some(Bound2 { b, .. })) => m == 1 && cube_plus_theorem(n, &f2, &r2, *b),
    };
    theorem && plus_lucas(n, plus, &r2)
}

/// One `bls-combined` step on N = `n` (Theorem 20), given the nodes before it and their citation marks. Every cheap
/// condition of both sides is checked before the first modular power or Lucas chain.
fn combined_step(n: &BigInt, minus: &NMinus1, plus: &NPlus1, m: u32, earlier: &[Node], cited: &mut [bool]) -> bool {
    let (Some(Bound1 { b: b1, .. }), Some(Bound2 { b: b2, .. })) = (&minus.bound, &plus.bound) else {
        return false;
    };
    // N's own conditions are `plus_side`'s first.
    let Some((f2, r2)) = plus_side(n, plus, false, earlier, cited) else {
        return false;
    };
    let Some((f1, r1)) = minus_side(n, minus, false, earlier, cited) else {
        return false;
    };
    (1..=MAX_PARAMETER).contains(&m)
        && combined_theorem(n, &f1, &r1, &f2, (*b1, *b2), m)
        && minus_powers(n, minus, &r1)
        && plus_lucas(n, plus, &r2)
}

/// The conditions of an N + 1 side that need no Lucas chain: N = `n` odd, N > 1 and of at most `MAX_PROOF_BITS` bits
/// (the step's own conditions on N, checked here for every N + 1 and combined step); at least one factor and one pair
/// for each; F₂R₂ = N + 1 exactly, F₂ even and (F₂, R₂) = 1 (the standing notation); R₂ > 1 unless `r2_may_be_one`;
/// D, P and Q of at most `MAX_PROOF_BITS` bits; P² − 4Q = D, Q ≠ 0 and (N, Q) = 1 for every pair, (IV)'s included;
/// (D/N) = −1; and, with a bound, 2 ≤ B₂ ≤ 2^16 and no prime factor of R₂ below B₂. Gives (F₂, R₂).
fn plus_side(
    n: &BigInt,
    plus: &NPlus1,
    r2_may_be_one: bool,
    earlier: &[Node],
    cited: &mut [bool],
) -> Option<(BigInt, BigInt)> {
    let NPlus1 {
        factors,
        d,
        pairs,
        bound,
    } = plus;
    if !n.is_odd() || *n <= BigInt::ONE || n.bit_len() > u64::from(MAX_PROOF_BITS) {
        return None;
    }
    if factors.is_empty() || pairs.len() != factors.len() {
        return None;
    }
    let n_plus_1 = n + &BigInt::ONE;
    let f2 = factored_part(&n_plus_1, factors, earlier, cited)?;
    let r2 = n_plus_1.div_exact(&f2)?;
    if !f2.is_even() || !f2.gcd(&r2).is_one() || (r2.is_one() && !r2_may_be_one) {
        return None;
    }
    let all_pairs = || pairs.iter().chain(bound.as_ref().map(|b| &b.r_pair));
    let fits = |x: &BigInt| x.bit_len() <= u64::from(MAX_PROOF_BITS);
    if !fits(d) || !all_pairs().all(|(p, q)| fits(p) && fits(q)) {
        return None;
    }
    let one_discriminant = |(p, q): &(BigInt, BigInt)| &p.square() - &q.shl(2) == *d;
    if !all_pairs().all(|pair| !pair.1.is_zero() && one_discriminant(pair) && pair.1.gcd(n).is_one()) {
        return None;
    }
    if jacobi(d, n) != -1 {
        return None;
    }
    if let Some(Bound2 { b, .. }) = bound
        && !((2..=MAX_PARAMETER).contains(b) && no_factor_below(&r2, *b))
    {
        return None;
    }
    Some((f2, r2))
}

/// (III) for every factor, and (IV) when there is a bound: N | U_(N+1) for each distinct pair, and
/// (U_((N+1)/qᵢ), N) = 1 with qᵢ's pair, and (U_((N+1)/R₂), N) = 1 with (IV)'s; two Lucas chains of N's size per pair
/// at most.
fn plus_lucas(n: &BigInt, plus: &NPlus1, r2: &BigInt) -> bool {
    let Some(ctx) = MontgomeryCtx::new(n) else {
        return false;
    };
    let n_plus_1 = n + &BigInt::ONE;
    let r_pair = plus.bound.as_ref().map(|b| &b.r_pair);
    let mut distinct: Vec<&(BigInt, BigInt)> = plus.pairs.iter().chain(r_pair).collect();
    distinct.sort_unstable();
    distinct.dedup();
    let divides = |pair: &&(BigInt, BigInt)| lucas_u(&ctx, pair, &plus.d, &n_plus_1).is_zero();
    let coprime = |pair: &(BigInt, BigInt), e: &BigInt| {
        let k = n_plus_1.div_exact(e);
        k.is_some_and(|k| lucas_u(&ctx, pair, &plus.d, &k).gcd(n).is_one())
    };
    let condition_3 = |((q, _), pair): (&(BigInt, u32), &(BigInt, BigInt))| coprime(pair, q);
    distinct.iter().all(divides)
        && plus.factors.iter().zip(&plus.pairs).all(condition_3)
        && r_pair.is_none_or(|pair| coprime(pair, r2))
}

/// U_k modulo N, `ctx`'s modulus, for the Lucas sequence of P and Q with discriminant D = P² − 4Q (checked before),
/// by the chain of BLS p. 628: from U₁ = 1, V₁ = P and Q¹ = Q, one doubling per bit of k after its top bit,
/// U₂ⱼ = UⱼVⱼ, V₂ⱼ = Vⱼ² − 2Qʲ and Q²ʲ = (Qʲ)², and after it, where the bit is 1, the side-step
/// U₂ⱼ₊₁ = (PU₂ⱼ + V₂ⱼ)/2, V₂ⱼ₊₁ = (DU₂ⱼ + PV₂ⱼ)/2 and Q²ʲ⁺¹ = Q²ʲ·Q, the halving taken modulo the odd N. U₀ = 0 for
/// k = 0. At most bits(k) − 1 ≤ `MAX_PROOF_BITS` steps, each of at most seven modular products.
fn lucas_u(ctx: &MontgomeryCtx, (p, q): &(BigInt, BigInt), d: &BigInt, k: &BigInt) -> BigInt {
    let n = ctx.modulus();
    if k.is_zero() {
        return BigInt::ZERO;
    }
    let reduce = |x: &BigInt| x.checked_rem_euclid(n).unwrap_or(BigInt::ZERO);
    let (p, q, d) = (reduce(p), reduce(q), reduce(d));
    // Sums, differences and halves of residues in [0, N), each back in [0, N).
    let add = |a: &BigInt, b: &BigInt| {
        let sum = a + b;
        if sum >= *n { &sum - n } else { sum }
    };
    let sub = |a: &BigInt, b: &BigInt| if a >= b { a - b } else { &(a + n) - b };
    let half = |x: BigInt| {
        if x.is_odd() {
            (&x + n).shr_floor(1)
        } else {
            x.shr_floor(1)
        }
    };
    let (mut u, mut v, mut q_power) = (BigInt::ONE, p.clone(), q.clone());
    for i in (0..k.bit_len() - 1).rev() {
        let u2 = ctx.mod_mul(&u, &v);
        let v2 = sub(&ctx.mod_mul(&v, &v), &add(&q_power, &q_power));
        let q2 = ctx.mod_mul(&q_power, &q_power);
        (u, v, q_power) = if k.bit(i) {
            let u_side = half(add(&ctx.mod_mul(&p, &u2), &v2));
            let v_side = half(add(&ctx.mod_mul(&d, &u2), &ctx.mod_mul(&p, &v2)));
            (u_side, v_side, ctx.mod_mul(&q2, &q))
        } else {
            (u2, v2, q2)
        };
    }
    u
}

/// The Jacobi symbol (a/n) for odd n > 0, and 0 for any other n: the checker's own, by the binary method with
/// quadratic reciprocity (H. Cohen, *A Course in Computational Algebraic Number Theory*, Algorithm 1.4.10). With
/// a reduced modulo n, each pass takes out a's factors of 2, (2/n) = −1 when n ≡ ±3 (mod 8), turns (a/n) into (n/a)
/// with a sign when a ≡ n ≡ 3 (mod 4), and reduces n modulo a. As n mod a < n/2 when a ≤ n, two passes at least halve
/// n: at most 2·bits(n) + 1 passes before a = 0, where (0/n) is 1 for n = 1 and 0 otherwise.
fn jacobi(a: &BigInt, n: &BigInt) -> i8 {
    if !n.is_odd() || !n.is_positive() {
        return 0;
    }
    let (Some(mut a), mut n) = (a.checked_rem_euclid(n), n.clone()) else {
        return 0;
    };
    let mut sign = 1;
    for _ in 0..2 * n.bit_len() + 2 {
        let Some(twos) = a.trailing_zeros() else {
            return if n.is_one() { sign } else { 0 };
        };
        let odd = a.shr_floor(twos);
        let n_mod_8 = n.rem_euclid_u64(8).unwrap_or(0);
        if twos % 2 == 1 && matches!(n_mod_8, 3 | 5) {
            sign = -sign;
        }
        if n_mod_8 % 4 == 3 && odd.rem_euclid_u64(4) == Some(3) {
            sign = -sign;
        }
        let Some(rest) = n.checked_rem_euclid(&odd) else {
            return 0;
        };
        (a, n) = (rest, odd);
    }
    0
}

/// Theorem 17's inequality with k = m, or Theorem 19's (22) with k = B₂, and their outcome "N is prime": with
/// R₂ = 2F₂s + r, r the absolutely least remainder (|r| < F₂) and s ≥ 0,
/// N < (kF₂ − 1)[2F₂² + (k − |r|)F₂ + 1], and s = 0 or r² + 8s is not a square.
fn cube_plus_theorem(n: &BigInt, f2: &BigInt, r2: &BigInt, k: u32) -> bool {
    let two_f2 = f2.shl(1);
    let Some((s, r)) = r2.checked_div_rem_euclid(&two_f2) else {
        return false;
    };
    // 0 ≤ r < 2F₂ here; the absolutely least remainder is r − 2F₂ when r > F₂.
    let (s, r) = if r > *f2 {
        (&s + &BigInt::ONE, &r - &two_f2)
    } else {
        (s, r)
    };
    // As printed; R₂ odd and positive with F₂ even makes both hold.
    let r_abs = r.abs();
    if s.is_negative() || r_abs >= *f2 {
        return false;
    }
    let k = BigInt::from(k);
    let bracket = &(&f2.square().shl(1) + &(&(&k - &r_abs) * f2)) + &BigInt::ONE;
    let right = &(&(&k * f2) - &BigInt::ONE) * &bracket;
    if *n >= right {
        return false;
    }
    // r² + 8s ≥ 0, as s ≥ 0.
    let t = &r.square() + &s.shl(3);
    s.is_zero() || t.isqrt().is_none_or(|root| root.square() != t)
}

/// λF₂ ± 1 ∤ N for 1 ≤ λ < m (Theorem 17, when m > 1): at most 2·(2^16 − 1) divisions. For F₂ = 2, λF₂ − 1 = 1
/// divides N at λ = 1, as the hypothesis reads.
fn no_plus_lambda_divisor(n: &BigInt, f2: &BigInt, m: u32) -> bool {
    (1..m).all(|lambda| {
        let x = &BigInt::from(lambda) * f2;
        n.div_exact(&(&x + &BigInt::ONE)).is_none() && n.div_exact(&(&x - &BigInt::ONE)).is_none()
    })
}

/// Theorem 20 after (I)–(IV) and the bounds' trial division: with F̄₂ = F₂/2 (F₂ even), R₁ = F̄₂s + r and
/// 0 ≤ r < F̄₂, G = max(B₁F₁ + 1, B₂F₂ − 1, mF₁F̄₂ + rF₁ + 1); when G equals the third term,
/// (λF₁F̄₂ + rF₁ + 1) ∤ N for δ₀^r ≤ λ < m (at most 2^16 − 1 divisions); and N < G(B₁B₂F₁F̄₂ + 1).
fn combined_theorem(n: &BigInt, f1: &BigInt, r1: &BigInt, f2: &BigInt, (b1, b2): (u32, u32), m: u32) -> bool {
    let half_f2 = f2.shr_floor(1);
    let Some((_, r)) = r1.checked_div_rem_euclid(&half_f2) else {
        return false;
    };
    let (b1, b2) = (BigInt::from(b1), BigInt::from(b2));
    let f1_half_f2 = f1 * &half_f2;
    // rF₁ + 1, the least positive remainder of N modulo F₁F̄₂ in the paper's proof.
    let r_f1_1 = &(&r * f1) + &BigInt::ONE;
    let term = |lambda: u32| &(&BigInt::from(lambda) * &f1_half_f2) + &r_f1_1;
    let third = term(m);
    let first = &(&b1 * f1) + &BigInt::ONE;
    let second = &(&b2 * f2) - &BigInt::ONE;
    let g = first.max(second).max(third.clone());
    // δ₀^r is 1 when r = 0 (λ = 0 would test rF₁ + 1 = 1) and 0 otherwise.
    let delta = u32::from(r.is_zero());
    if g == third && !(delta..m).all(|lambda| n.div_exact(&term(lambda)).is_none()) {
        return false;
    }
    *n < &g * &(&(&(&b1 * &b2) * &f1_half_f2) + &BigInt::ONE)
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
    // The thirteen primes up to 41, counted as they run: `all` over no base would hold.
    let mut bases = 0;
    let passed = (2..=LAST_BASE).map(BigInt::from).filter(small_prime).all(|b| {
        bases += 1;
        strong_probable_prime(&ctx, &p_minus_1, &d, s, &b)
    });
    passed && bases == 13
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

    fn big(x: i64) -> BigInt {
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
        // p = 3·2^10 + 1 = 3073, so p − 1 = 3072 has 12 bits.
        let target = big(3072);
        let list =
            |factors: &[(i64, u32)]| -> Vec<(BigInt, u32)> { factors.iter().map(|&(q, e)| (big(q), e)).collect() };
        assert_eq!(
            factored_part(&target, &list(&[(2, 10), (3, 1)]), &[], &mut []),
            Some(big(3072))
        );
        // 2^11 ≤ p − 1 and 3^11 meets the exponent bound ((2 − 1)·11 < 12), but 2^11·3^11 passes p − 1.
        assert_eq!(factored_part(&target, &list(&[(2, 11), (3, 11)]), &[], &mut []), None);
        // Every prime below 256, each to the largest exponent the bound allows: refused at the second factor.
        let oversize: Vec<(BigInt, u32)> = (2..256)
            .filter(|&q| small_prime(&big(q)))
            .map(|q| {
                let e = 11 / (big(q).bit_len() - 1);
                (big(q), u32::try_from(e).expect("e"))
            })
            .collect();
        assert_eq!(oversize.len(), 54);
        assert_eq!(factored_part(&target, &oversize, &[], &mut []), None);
        assert_eq!(factored_part(&target, &oversize[..1], &[], &mut []), Some(big(2048)));
    }

    #[test]
    fn factored_part_takes_bits_of_p_plus_1() {
        let list =
            |factors: &[(i64, u32)]| -> Vec<(BigInt, u32)> { factors.iter().map(|&(q, e)| (big(q), e)).collect() };
        // On the N + 1 side the target is p + 1, which may be a power of two: 2^13 = 8191 + 1, the Mersenne prime's
        // F₂, has 14 bits, so 2^13 meets the bound; a bound from bits(p) = 13 would refuse it.
        let mersenne = big(8192);
        assert_eq!(
            factored_part(&mersenne, &list(&[(2, 13)]), &[], &mut []),
            Some(big(8192))
        );
        assert_eq!(factored_part(&mersenne, &list(&[(2, 14)]), &[], &mut []), None);
    }

    #[test]
    fn jacobi_matches_pari() {
        // PARI's `kronecker(a, n)`, frozen; for odd n > 0 it is the Jacobi symbol.
        let rows = include_str!("../tests/data/big/kronecker.tsv");
        let mut count = 0;
        for line in rows.lines() {
            let cols: Vec<&str> = line.split('\t').collect();
            let [a, n, expected] = cols[..] else { panic!("{line}") };
            let (a, n): (BigInt, BigInt) = (a.parse().expect("a"), n.parse().expect("n"));
            if n.is_positive() && n.is_odd() {
                assert_eq!(jacobi(&a, &n), expected.parse::<i8>().expect("symbol"), "({a}/{n})");
                count += 1;
            }
        }
        assert_eq!(count, 605);
        // Any other n gives 0, which the checker refuses like (D/N) = 0.
        for n in [0, 2, -3, -7, 10] {
            assert_eq!(jacobi(&big(5), &big(n)), 0, "(5/{n})");
        }
        assert_eq!(jacobi(&big(-3), &big(1)), 1);
    }

    #[test]
    fn plus_side_refuses_past_the_size_limit() {
        // N = 2^32768 − 1 has 32,768 bits, the most, with F₂ = 2^32768 = N + 1 and (−4/N) = −1; N = 2^32768 + 1 has
        // 32,769, with F₂ = 2 and (5/N) = −1. Every other condition that needs no chain holds for both, so the size
        // alone decides, here, before any chain.
        let power = BigInt::ONE.shl(32_768);
        let side = |n: &BigInt, e: u32, d: i64, pair: (i64, i64)| {
            let plus = NPlus1 {
                factors: alloc::vec![(big(2), e)],
                d: big(d),
                pairs: alloc::vec![(big(pair.0), big(pair.1))],
                bound: None,
            };
            plus_side(n, &plus, true, &[], &mut [])
        };
        let within = &power - &BigInt::ONE;
        assert_eq!(side(&within, 32_768, -4, (2, 2)), Some((power.clone(), BigInt::ONE)));
        let past = &power + &BigInt::ONE;
        assert_eq!(jacobi(&big(5), &past), -1);
        assert_eq!(side(&past, 1, 5, (1, -1)), None);
    }

    #[test]
    fn lucas_u_matches_the_recurrence() {
        // U_k mod N from U_(k+2) = PU_(k+1) − QU_k, U₀ = 0, U₁ = 1, against the chain, for every k ≤ 200, on moduli
        // prime and composite, and P, Q of both signs and past N.
        for n in [3, 5, 7, 9, 15, 21, 101, 209, 341, 1009] {
            let modulus = big(n);
            let ctx = MontgomeryCtx::new(&modulus).expect("odd modulus");
            for (p, q) in [
                (1, -1),
                (3, 2),
                (-5, 7),
                (4, 1),
                (1, 1),
                (0, 3),
                (2 * n + 3, -n - 2),
                (-7, 3 * n),
            ] {
                let d = big(p * p - 4 * q);
                let (mut previous, mut current) = (0, 1);
                for k in 1..=200 {
                    let u = lucas_u(&ctx, &(big(p), big(q)), &d, &big(k));
                    assert_eq!(u, big(current), "N = {n}, P = {p}, Q = {q}, k = {k}");
                    (previous, current) = (current, (p * current - q * previous).rem_euclid(n));
                }
                assert_eq!(lucas_u(&ctx, &(big(p), big(q)), &d, &BigInt::ZERO), BigInt::ZERO);
            }
        }
    }
}
