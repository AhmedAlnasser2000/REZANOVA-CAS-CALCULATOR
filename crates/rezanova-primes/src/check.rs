// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The certificate checker (PRIMES1 §3, `check.rs`): the trust anchor, to be machine-checked before the first
//! release. It trusts nothing the search code computed. It uses only `rezanova-bigint` arithmetic (modular powers,
//! products, exact quotients, comparisons) and its own trial division, holds no tables, and calls nothing in
//! `word/`.
//!
//! Version 1 checks word certificates, every prime below 2^128; P2 extends it to Pocklington, BLS and big primes. A
//! certificate is valid when it is either:
//! - a single `small` node with 2 ≤ p < 2^16 and p prime by trial division; or
//! - one or more `pratt` nodes, in strictly ascending order of p, each of which has:
//!   - 2^16 < p < 2^128 and 1 < a < p;
//!   - factors in strictly ascending order, each exponent at least 1 and below bits(p), whose product q₁^e₁·q₂^e₂·…
//!     equals p − 1;
//!   - every qᵢ prime: below 2^16 by trial division here, or else the p of an earlier node;
//!   - a^(p−1) ≡ 1 (mod p), and a^((p−1)/qᵢ) ≢ 1 (mod p) for every i;
//!
//!   and every node but the last is cited as a factor by a later node.
//!
//! By Lucas's theorem each node proves its p prime, given its factors are prime, and by induction over the nodes in
//! order every p is prime; the last node's p is the certified prime. The other rules make the form canonical: a
//! certificate the prover writes passes them, and a hand-built one that breaks them is refused even where it would
//! still prove its prime. The witness a need not be the smallest; the prover's is, which the tests check.
//!
//! The work is bounded by the certificate's size: every value is below 2^128, so each node takes at most one
//! modular power per factor plus one, on numbers below 2^128, and the trial division at most 254 divisions per leaf.

use alloc::vec;

use rezanova_bigint::BigInt;

use crate::cert::{Certificate, Node};

/// Leaves and `small` nodes are below 2^`LEAF_BITS`, and `pratt` nodes above.
const LEAF_BITS: u64 = 16;

/// Version 1 checks word certificates: every p below 2^`WORD_BITS`.
const WORD_BITS: u64 = 128;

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
        let Node::Pratt { p, a, factors } = node else {
            return false;
        };
        if i > 0 && prime_of(&c.nodes[i - 1]) >= p {
            return false;
        }
        if !pratt_node(p, a, factors, &c.nodes[..i], &mut cited[..i]) {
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
        | Node::BlsCombined { p, .. } => p,
    }
}

/// One `pratt` node, given the nodes before it, already checked and in ascending order, and their citation marks.
fn pratt_node(p: &BigInt, a: &BigInt, factors: &[(BigInt, u32)], earlier: &[Node], cited: &mut [bool]) -> bool {
    let leaf_bound = BigInt::ONE.shl(LEAF_BITS);
    if *p <= leaf_bound || p.bit_len() > WORD_BITS || *a <= BigInt::ONE || a >= p {
        return false;
    }
    let p_minus_1 = p - &BigInt::ONE;
    let mut product = BigInt::ONE;
    let mut previous: Option<&BigInt> = None;
    // One pass per factor; the product only grows, and a product past p − 1 ends the loop.
    for (q, e) in factors {
        // q ≥ 2 and q^e ≤ p − 1 < 2^bits(p) give e < bits(p).
        if previous.is_some_and(|r| r >= q) || *e == 0 || u64::from(*e) >= p.bit_len() {
            return false;
        }
        if *q < leaf_bound {
            if !small_prime(q) {
                return false;
            }
        } else {
            match earlier.binary_search_by(|node| prime_of(node).cmp(q)) {
                Ok(j) => cited[j] = true,
                Err(_) => return false,
            }
        }
        // Here q < p (below 2^16 < p, or an earlier node's p), so the power has fewer than 2^14 bits.
        product = &product * &q.pow(u64::from(*e));
        if product > p_minus_1 {
            return false;
        }
        previous = Some(q);
    }
    if product != p_minus_1 || a.mod_pow(&p_minus_1, p) != Some(BigInt::ONE) {
        return false;
    }
    factors.iter().all(|(q, _)| {
        let power = p_minus_1.div_exact(q).and_then(|e| a.mod_pow(&e, p));
        power.is_some_and(|x| !x.is_one())
    })
}

/// Whether q is a prime below 2^16, by trial division by every d ≥ 2 with d² ≤ q.
fn small_prime(q: &BigInt) -> bool {
    let Some(q) = q.to_u64().filter(|&q| (2..1 << LEAF_BITS).contains(&q)) else {
        return false;
    };
    // At most 254 divisions: d² ≤ q < 2^16.
    (2..).take_while(|d| d * d <= q).all(|d| q % d != 0)
}
