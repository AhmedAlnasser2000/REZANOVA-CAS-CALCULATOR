// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Primality answers, and the record of effort spent when a question stays open.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::cert::Certificate;
use crate::meter::Stop;

/// The answer to "is n prime?".
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Primality {
    /// Proved prime; the certificate can be checked without trusting the search.
    Prime(Certificate),
    /// Not prime, with the reason. This means "not prime", not "composite": 0 and 1 answer `Composite(Small)`, though
    /// neither is composite, and so does every negative n given to [`crate::is_prime`].
    Composite(Witness),
    /// Passed the named test, which proves nothing.
    Probable(ProbableTest),
    /// Not decided.
    Undecided(Effort),
}

/// Why a number is not prime. Each witness can be checked, in the way its variant says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Witness {
    /// A non-trivial factor f. Check it by dividing: 1 < f < n and f divides n.
    Factor(BigInt),
    /// A strong-probable-prime test to this base fails. Check it by re-running the strong test to that base.
    Base(u64),
    /// The Lucas part of BPSW fails. Check it by re-running [`crate::is_prime_u64`] or [`crate::is_prime_u128`] (or
    /// [`crate::is_prime`] for larger n), whose Lucas part fails for this n.
    Lucas,
    /// n is below 2 (negatives included), or n is even and greater than 2. Check it by looking at n.
    Small,
}

/// A test whose "pass" is not a proof.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ProbableTest {
    /// The 2021 form of the Baillie-PSW test. In the one case where its parameter search finds no D (never seen), a
    /// pass is strong tests to the prime bases 2 to 41 instead, which is exact below ψ13 ≈ 3.317·10^24 and reported
    /// with this same label. From ψ13 up, the no-D case is [`Primality::Undecided`].
    Bpsw2021,
}

/// The effort spent on a question that stays open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Effort {
    /// The meter's refusal that stopped the work, or `None` if the meter refused nothing.
    pub stop: Option<Stop>,
    /// Work units charged.
    pub work: u64,
    /// The methods tried.
    pub ledger: Vec<Attempt>,
}

/// One entry of an effort ledger.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Attempt {
    /// The method tried.
    pub method: Method,
    /// The method's parameters; their meaning depends on the method.
    pub params: [u64; 3],
    /// How many times it ran with these parameters.
    pub runs: u64,
}

impl Effort {
    /// Adds the effort of a second record of the same question, in a way that does not depend on which came first.
    pub(crate) fn combine(&mut self, other: Effort) {
        // `None < Some(Work) < Some(Memory)`, so a refusal is never lost.
        self.stop = self.stop.max(other.stop);
        self.work = self.work.saturating_add(other.work);
        self.ledger.extend(other.ledger);
        self.ledger.sort();
    }
}

/// A factoring method.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Method {
    /// Division by small primes.
    TrialDivision,
    /// Pollard's rho.
    Rho,
    /// Shanks's square forms factorization.
    Squfof,
    /// Hart's one-line method.
    Hart,
    /// The elliptic curve method.
    Ecm,
    /// The partial factorization of N − 1 and N + 1 behind a proof. Its `params` are the bits of F₁, of F₂ and of N.
    PartialFactor,
}
