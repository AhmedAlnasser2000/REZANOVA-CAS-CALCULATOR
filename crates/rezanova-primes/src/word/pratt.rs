// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Pratt certificates for primes below 2^128 (PRIMES1 §3, `word/pratt.rs`; Pratt, "Every prime has a succinct
//! certificate", SIAM J. Comput. 4, 1975).
//!
//! A prime p below 2^16 gets the one-node certificate `small p`, which the checker proves by trial division. Above
//! 2^16, p − 1 is factored completely by the cascade ([`crate::factor_u128`]), which certifies every prime factor the
//! same way; when a part of p − 1 stays open, its primes are left uncertified, since p's certificate cannot be
//! finished. p's certificate is the union of the `pratt` nodes of its factors' certificates, each prime once and in
//! ascending order, followed by p's own node: the factorization of p − 1 and the smallest a ≥ 2 with a^(p−1) ≡ 1 and
//! a^((p−1)/q) ≢ 1 (mod p) for every prime q dividing p − 1. No factor is proved twice: the certificates the cascade
//! attaches are reused.
//!
//! **Recursion.** Certifying p factors p − 1, and factoring certifies each prime factor q of p − 1, so certifying q
//! factors q − 1, and so on. Every such q is 2, which needs no node, or odd and at most (p − 1)/2: each level at least
//! halves the prime, and the chain stops below 2^16, so it is at most 128 − 16 = 112 levels deep.
//!
//! The candidates are filtered by Euler's criterion before any power is run: for a prime p, a^((p−1)/2) ≡ (a/p), so
//! a Jacobi symbol of 1 rules a out (about half of them) at a fraction of a power's cost.
//!
//! **Charges**, each before its step, all on the caller's meter: BPSW as [`crate::is_prime_u128`] charges it; the
//! factorization of p − 1 as [`crate::factor_u128`] charges it, the certificates of its factors included; and each
//! witness candidate a, (k + 1)·2·bits(p) modular products at p's width (64-bit below 2^64, else 128-bit), for k + 1
//! powers of at most bits(p) squarings and bits(p) multiplications, k being the number of distinct primes of p − 1.
//! (The last power, a^(p−1), is now the square of a^((p−1)/2); the declared figure is kept as a bound.) Each
//! candidate's Euler filter is charged a gcd's worth of products before its Jacobi symbol.
//!
//! **Bounds.** The candidates are a = 2, 3, … below p, at most [`WITNESS_CANDIDATES`] of them. A prime always has a
//! primitive root and the smallest is small in practice, but no small bound is proved unconditionally; reaching the
//! bound leaves p undecided.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;
use rezanova_bigint::cost::Cost;

use super::arith::{Modular, Mont64, Mont128};
use super::ecm;
use super::factor::{factor_for_proof, products};
use super::prime::{is_prime_u128, jacobi_small};
use crate::cert::{Certificate, Node};
use crate::factored::FactorStatus;
use crate::meter::{Meter, Stop};
use crate::outcome::{Attempt, Effort, Primality, Witness};

/// Primes below this bound get a `small` certificate; above it a `pratt` node.
const SMALL_BOUND: u128 = 1 << 16;

/// The most witness candidates tried per prime.
const WITNESS_CANDIDATES: u64 = 1 << 16;

/// Proves `n` prime with a certificate that [`check`](fn@crate::check) accepts, or shows it composite.
///
/// The answers:
/// - `Prime` with a certificate: `small n` below 2^16, a Pratt tree above;
/// - `Composite` with the witness [`crate::is_prime_u64`] gives (`Small` for 0, 1 and even n > 2), or `Base(a)` if
///   a^(n−1) ≢ 1 (mod n) for a witness candidate a, which no input is known to reach;
/// - `Undecided` with the effort spent when a charge is refused, when a part of p − 1 (for p = n or a prime below it
///   in the tree) is left unsplit by the cascade's bounds, or when the witness bound is reached. The ledger holds the
///   attempts on the parts of n − 1 left open. The open answer of [`crate::is_prime_u128`] (no D, for an n from
///   ψ13 ≈ 3.317·10^24 up) is passed on as it is.
///
/// The answer and the work are those of [`prove_u128`] for the same n.
pub fn prove_u64(n: u64, m: &mut dyn Meter) -> Primality {
    prove(u128::from(n), m)
}

/// Proves `n` prime or shows it composite, as [`prove_u64`] does.
pub fn prove_u128(n: u128, m: &mut dyn Meter) -> Primality {
    prove(n, m)
}

/// Why a probable prime got no certificate.
pub(crate) enum Unproved {
    /// a^(p−1) ≢ 1 (mod p) for this a < p: p is composite.
    Fermat(u64),
    /// No proof within the bounds and the budget, with the attempts on the parts of p − 1 left open.
    Open(Vec<Attempt>),
}

/// A meter that passes every charge on, adding up the work accepted and keeping the strongest refusal.
struct Tally<'a> {
    inner: &'a mut dyn Meter,
    work: u64,
    stop: Option<Stop>,
}

impl Meter for Tally<'_> {
    fn charge(&mut self, cost: Cost) -> Result<(), Stop> {
        let result = self.inner.charge(cost);
        match result {
            Ok(()) => self.work = self.work.saturating_add(cost.work),
            Err(stop) => self.stop = self.stop.max(Some(stop)),
        }
        result
    }
}

/// BPSW, then the certificate.
fn prove(n: u128, meter: &mut dyn Meter) -> Primality {
    let mut tally = Tally {
        inner: meter,
        work: 0,
        stop: None,
    };
    match is_prime_u128(n, &mut tally) {
        // The prime test never proves; the certificate is made here.
        Primality::Probable(_) | Primality::Prime(_) => {}
        answer @ (Primality::Composite(_) | Primality::Undecided(_)) => return answer,
    }
    match certify(n, &mut tally) {
        Ok(c) => Primality::Prime(c),
        Err(Unproved::Fermat(a)) => Primality::Composite(Witness::Base(a)),
        Err(Unproved::Open(ledger)) => Primality::Undecided(Effort {
            stop: tally.stop,
            work: tally.work,
            ledger,
        }),
    }
}

/// The certificate of `p`, which BPSW or trial division has already found prime (see the module documentation).
pub(crate) fn certify(p: u128, meter: &mut dyn Meter) -> Result<Certificate, Unproved> {
    if p < SMALL_BOUND {
        return Ok(Certificate {
            nodes: vec![Node::Small { p: BigInt::from(p) }],
        });
    }
    // p − 1 < p: the recursion ends (see the module documentation). With a part of p − 1 left open the certificate
    // cannot be finished, so its primes are not certified (`factor_for_proof`).
    let factorization = factor_for_proof(p - 1, meter);
    let mut nodes = Vec::new();
    let mut ledger = Vec::new();
    let mut proved = true;
    let mut quotients = Vec::with_capacity(factorization.factors.len());
    let mut factors = Vec::with_capacity(factorization.factors.len());
    // One pass per prime of p − 1, at most 26 (the product of the first 27 primes passes 2^128). The factors'
    // certificates are taken, not copied: they are p's own nodes.
    for factor in factorization.factors {
        match factor.status {
            FactorStatus::Prime(c) => {
                nodes.extend(c.nodes.into_iter().filter(|node| matches!(node, Node::Pratt { .. })));
            }
            FactorStatus::Probable(_) => proved = false,
            FactorStatus::Composite(effort) | FactorStatus::Undecided(effort) => {
                proved = false;
                ledger.extend(effort.ledger);
            }
        }
        // Every factor of p − 1 is below 2^128.
        quotients.extend(factor.value.to_u128().map(|q| (p - 1) / q));
        factors.push((factor.value, factor.exponent));
    }
    if !proved {
        ledger.sort();
        return Err(Unproved::Open(ledger));
    }
    let a = match u64::try_from(p) {
        Ok(narrow) => Mont64::new(narrow).map(|ar| witness(&ar, &quotients, WITNESS_CANDIDATES, meter)),
        Err(_) => Mont128::new(p).map(|ar| witness(&ar, &quotients, WITNESS_CANDIDATES, meter)),
    };
    // `new` refuses only even moduli, and an odd p passed BPSW.
    let a = a.unwrap_or(Err(Unproved::Open(Vec::new())))?;
    // Equal primes have equal nodes: the prover is deterministic.
    nodes.sort();
    nodes.dedup_by(|later, kept| later.prime() == kept.prime());
    nodes.push(Node::Pratt {
        p: BigInt::from(p),
        a: BigInt::from(a),
        factors,
    });
    Ok(Certificate { nodes })
}

/// The smallest a ≥ 2 of order p − 1 modulo the prime p = `ar.modulus()`, among the first `cap` candidates below p;
/// `quotients` holds (p − 1)/q for each prime q dividing p − 1.
fn witness<M: Modular>(ar: &M, quotients: &[u128], cap: u64, meter: &mut dyn Meter) -> Result<u64, Unproved> {
    let p: u128 = ar.modulus().into();
    let bits = u64::from(u128::BITS - p.leading_zeros());
    let cost = products::<M>((quotients.len() as u64 + 1) * 2 * bits);
    // 2 divides p − 1 for every odd prime p above 2, so (p − 1)/2 is one of the quotients and Euler's criterion
    // applies: for a prime p, a^((p−1)/2) ≡ (a/p), so (a/p) = 1 rules a out at the price of a Jacobi symbol instead
    // of a power (charged, like a gcd, as `gcd_products` products). (a/p) = 0 or −1 goes on to the powers, which
    // decide: a composite p is caught there, as before.
    let euler = quotients.contains(&((p - 1) / 2));
    let filter = ecm::gcd_products(M::BITS);
    let one = ar.one();
    // At most `cap` candidates.
    for a in (2..).take_while(|&a| u128::from(a) < p).take(cap as usize) {
        if euler {
            if meter.charge(products::<M>(filter)).is_err() {
                return Err(Unproved::Open(Vec::new()));
            }
            if jacobi_small(a, p) == 1 {
                continue;
            }
        }
        if meter.charge(cost).is_err() {
            return Err(Unproved::Open(Vec::new()));
        }
        let base = ar.to_m(M::W::from(a));
        // If a^((p−1)/q) ≡ 1 for some q, a is no witness, and a^(p−1) ≡ 1 follows. Otherwise a^(p−1) is the square of
        // a^((p−1)/2), since 2 divides p − 1: one product instead of a power.
        let mut half = None;
        let mut order = true;
        for &e in quotients {
            let power = pow(ar, base, e);
            if power == one {
                order = false;
                break;
            }
            if e == (p - 1) / 2 {
                half = Some(power);
            }
        }
        if !order {
            continue;
        }
        let full = half.map_or_else(|| pow(ar, base, p - 1), |h| ar.sqr(h));
        if full != one {
            return Err(Unproved::Fermat(a));
        }
        return Ok(a);
    }
    Err(Unproved::Open(Vec::new()))
}

/// A residue to the power `e`, left to right.
fn pow<M: Modular>(ar: &M, base: M::W, e: u128) -> M::W {
    let mut acc = ar.one();
    // At most 128 passes, one per bit of e.
    for i in (0..u128::BITS - e.leading_zeros()).rev() {
        acc = ar.sqr(acc);
        if (e >> i) & 1 == 1 {
            acc = ar.mul(acc, base);
        }
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meter::{Budget, Counting, Unmetered};
    use crate::word::arith::tally::Tallied;

    /// (p − 1)/q for each prime q of p − 1, from its factorization.
    fn quotients(p: u128, primes: &[u128]) -> Vec<u128> {
        primes.iter().map(|q| (p - 1) / q).collect()
    }

    #[test]
    fn the_witness_is_the_smallest_element_of_order_p_minus_1() {
        // 65537: 2 has order 32, 3 is a primitive root.
        let ar = Mont64::new(65_537).unwrap();
        assert!(matches!(
            witness(&ar, &quotients(65_537, &[2]), 10, &mut Unmetered),
            Ok(3)
        ));
        // 2^64 − 59 at both widths: 2 is a primitive root.
        let p = (1u128 << 64) - 59;
        let primes = [2, 11, 137, 547, 5_594_472_617_641];
        let narrow = witness(
            &Mont64::new(p as u64).unwrap(),
            &quotients(p, &primes),
            10,
            &mut Unmetered,
        );
        let wide = witness(&Mont128::new(p).unwrap(), &quotients(p, &primes), 10, &mut Unmetered);
        assert!(matches!((narrow, wide), (Ok(2), Ok(2))));
        // 2^127 − 1, whose smallest primitive root is 43.
        let p = (1u128 << 127) - 1;
        let primes = [2, 3, 7, 19, 43, 73, 127, 337, 5419, 92_737, 649_657, 77_158_673_929];
        let ar = Mont128::new(p).unwrap();
        assert!(matches!(
            witness(&ar, &quotients(p, &primes), 100, &mut Unmetered),
            Ok(43)
        ));
    }

    #[test]
    fn the_candidate_bound_leaves_the_prime_open() {
        // 65537 with room for one candidate: 2 is no witness, so the bound is reached.
        let ar = Mont64::new(65_537).unwrap();
        let mut meter = Counting::default();
        assert!(matches!(
            witness(&ar, &quotients(65_537, &[2]), 1, &mut meter),
            Err(Unproved::Open(ledger)) if ledger.is_empty()
        ));
        // (2/65537) = 1 (65537 ≡ 1 mod 8), so the Euler filter alone rules 2 out: one gcd's worth of products.
        assert_eq!(meter.work, ecm::gcd_products(64));
        // With the quotient (p − 1)/2 left out there is no filter, and the candidate costs (1 + 1) powers of 2·17
        // products at 64 bits. (2 has order 32 modulo 65537, so 2^16384 ≡ 1 rules it out.)
        let mut meter = Counting::default();
        assert!(witness(&ar, &quotients(65_537, &[4]), 1, &mut meter).is_err());
        assert_eq!(meter.work, 2 * 2 * 17);
    }

    #[test]
    fn a_fermat_failure_shows_the_modulus_composite() {
        // 65537·65539 is composite: with the primes of its n − 1 = 2·7·306802103 (as if n were prime), 2's quotient
        // powers are all ≠ 1 and Fermat's test fails, at both widths.
        let n = 65_537u128 * 65_539;
        let primes = [2, 7, 306_802_103];
        let narrow = witness(
            &Mont64::new(n as u64).unwrap(),
            &quotients(n, &primes),
            100,
            &mut Unmetered,
        );
        let wide = witness(&Mont128::new(n).unwrap(), &quotients(n, &primes), 100, &mut Unmetered);
        assert!(matches!(
            (narrow, wide),
            (Err(Unproved::Fermat(2)), Err(Unproved::Fermat(2)))
        ));
        let power = BigInt::from(2u64)
            .mod_pow(&BigInt::from(n - 1), &BigInt::from(n))
            .unwrap();
        assert_eq!(power, BigInt::from(1_610_833_927u64));
    }

    #[test]
    fn candidates_are_charged_before_they_run() {
        // 2^127 − 1 reaches a = 43, the 42nd candidate. Each of the 42 is charged its Euler filter (a gcd's worth of
        // products at 128 bits); those the filter lets through are charged (12 + 1)·2·127 products as well.
        let p = (1u128 << 127) - 1;
        let primes = [2, 3, 7, 19, 43, 73, 127, 337, 5419, 92_737, 649_657, 77_158_673_929];
        let ar = Mont128::new(p).unwrap();
        let through = (2..=43).filter(|&a| jacobi_small(a, p) != 1).count() as u64;
        assert!(through < 42, "{through}");
        let total = 4 * (42 * ecm::gcd_products(128) + through * 13 * 2 * 127);
        let mut meter = Counting::default();
        assert!(witness(&ar, &quotients(p, &primes), 100, &mut meter).is_ok());
        assert_eq!(meter.work, total);
        // A budget one unit short of the last candidate's powers stops before them.
        let mut budget = Budget {
            work_left: total - 1,
            words_left: u64::MAX,
        };
        assert!(matches!(
            witness(&ar, &quotients(p, &primes), 100, &mut budget),
            Err(Unproved::Open(_))
        ));
        // Each candidate runs at most its declared products: k + 1 powers of 2·bits(p).
        let tallied = Tallied::new(Mont128::new(p).unwrap());
        assert!(witness(&tallied, &quotients(p, &primes), 100, &mut Unmetered).is_ok());
        assert!(tallied.products.get() <= through * 13 * 2 * 127);
    }

    #[test]
    fn pow_matches_repeated_products() {
        let ar = Mont128::new((1u128 << 89) - 1).unwrap();
        let base = ar.to_m(3);
        let mut slow = ar.one();
        for e in 0..300u128 {
            assert_eq!(pow(&ar, base, e), slow, "{e}");
            slow = ar.mul(slow, base);
        }
        // Wide exponents, against the bigint power.
        let n = (1u128 << 89) - 1;
        for e in [n - 1, (n - 1) / 2, u128::MAX, 1 << 127, 12_345_678_901_234_567_890_123] {
            let want = BigInt::from(3u64).mod_pow(&BigInt::from(e), &BigInt::from(n)).unwrap();
            assert_eq!(BigInt::from(ar.from_m(pow(&ar, base, e))), want, "{e}");
        }
    }
}
