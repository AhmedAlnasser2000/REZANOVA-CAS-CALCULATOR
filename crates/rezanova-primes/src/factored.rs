// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Factorizations in canonical form: factors ascending, exponents merged.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::cert::Certificate;
use crate::outcome::{Effort, ProbableTest};

/// One factor with its exponent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Factor {
    /// The factor.
    pub value: BigInt,
    /// How many times it divides the number.
    pub exponent: u32,
    /// What is known about the factor.
    pub status: FactorStatus,
}

/// What is known about a factor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FactorStatus {
    /// Proved prime.
    Prime(Certificate),
    /// Passed a test that proves nothing.
    Probable(ProbableTest),
    /// Composite and left unsplit, with the effort spent on it.
    Composite(Effort),
    /// Neither proved, probable nor shown composite before the work stopped; may be prime. The effort says what was
    /// spent on it.
    Undecided(Effort),
}

impl FactorStatus {
    /// Takes in a second status for the same value. Proved beats probable beats composite beats undecided; two of
    /// one kind keep the smaller certificate or test, or combine their efforts. The result does not depend on which
    /// came first.
    fn merge(&mut self, other: FactorStatus) {
        use FactorStatus::{Composite, Prime, Probable, Undecided};
        match (self, other) {
            (Prime(kept), Prime(new)) if new < *kept => *kept = new,
            (Probable(kept), Probable(new)) if new < *kept => *kept = new,
            (Composite(kept), Composite(new)) | (Undecided(kept), Undecided(new)) => kept.combine(new),
            (kept @ (Composite(_) | Undecided(_)), new @ (Prime(_) | Probable(_))) => *kept = new,
            (kept @ Undecided(_), new @ Composite(_)) => *kept = new,
            (kept @ Probable(_), new @ Prime(_)) => *kept = new,
            _ => {}
        }
    }
}

/// A product of factors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Factorization {
    /// The factors. [`Factorization::new`] puts them in ascending order of value, each value once.
    pub factors: Vec<Factor>,
}

impl Factorization {
    /// Sorts the factors by value and merges equal values, adding their exponents (saturating). Of two statuses for
    /// one value the stronger is kept (proved, then probable, then composite, then undecided). Two proofs or two tests
    /// keep the smaller one; two composite or two undecided efforts are combined: work added (saturating), ledgers
    /// joined and sorted, and the greater stop (memory, then work, then none). The order of the input does not
    /// matter.
    ///
    /// The values and exponents are not checked: the caller gives values of at least 2 with exponents of at least 1.
    /// An entry with exponent 0 or value 0 or 1 is not rejected or dropped.
    pub fn new(mut factors: Vec<Factor>) -> Factorization {
        factors.sort_by(|a, b| a.value.cmp(&b.value));
        factors.dedup_by(|later, kept| {
            if later.value != kept.value {
                return false;
            }
            kept.exponent = kept.exponent.saturating_add(later.exponent);
            // `later` is removed, so its status can be moved out; the placeholder left behind is never read.
            let taken = core::mem::replace(&mut later.status, FactorStatus::Probable(ProbableTest::Bpsw2021));
            kept.status.merge(taken);
            true
        });
        Factorization { factors }
    }

    /// The product of the factors raised to their exponents; 1 if there are none. It is not metered.
    pub fn product(&self) -> BigInt {
        self.factors
            .iter()
            .fold(BigInt::ONE, |product, f| &product * &f.value.pow(u64::from(f.exponent)))
    }

    /// The number of positive divisors of the product, the product of each exponent plus one; 1 if there are no
    /// factors. `None` if a factor is composite or undecided. A probable prime is counted as a prime, so the count is
    /// then only as sure as that test. The values must be distinct, as [`Factorization::new`] leaves them. It is not
    /// metered.
    pub fn divisor_count(&self) -> Option<BigInt> {
        self.factors.iter().try_fold(BigInt::ONE, |count, f| {
            if matches!(f.status, FactorStatus::Composite(_) | FactorStatus::Undecided(_)) {
                return None;
            }
            Some(&count * &BigInt::from(u64::from(f.exponent) + 1))
        })
    }

    /// Whether every factor is proved prime. The caller compares [`Factorization::product`] with the number factored.
    pub fn is_proved(&self) -> bool {
        self.factors.iter().all(|f| matches!(f.status, FactorStatus::Prime(_)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cert::Certificate;
    use crate::meter::Stop;
    use crate::outcome::{Attempt, Effort, Method, ProbableTest};
    use alloc::vec;

    fn proved() -> FactorStatus {
        FactorStatus::Prime(Certificate { nodes: Vec::new() })
    }

    fn factor(value: u64, exponent: u32, status: FactorStatus) -> Factor {
        Factor {
            value: BigInt::from(value),
            exponent,
            status,
        }
    }

    fn pairs(f: &Factorization) -> Vec<(u64, u32)> {
        f.factors
            .iter()
            .map(|x| (x.value.to_u64().unwrap(), x.exponent))
            .collect()
    }

    #[test]
    fn factorization_sorts_and_merges() {
        let f = Factorization::new(vec![
            factor(7, 2, proved()),
            factor(3, 1, proved()),
            factor(7, 1, proved()),
        ]);
        assert_eq!(pairs(&f), [(3, 1), (7, 3)]);
        assert_eq!(f.product(), BigInt::from(1029u64));
        assert!(f.is_proved());
    }

    #[test]
    fn merging_keeps_the_strongest_status_in_either_order() {
        let composite = || {
            FactorStatus::Composite(Effort {
                stop: None,
                work: 0,
                ledger: Vec::new(),
            })
        };
        let probable = || FactorStatus::Probable(ProbableTest::Bpsw2021);
        for [first, second] in [[composite(), probable()], [probable(), proved()]] {
            let ab = Factorization::new(vec![factor(7, 1, first.clone()), factor(7, 1, second.clone())]);
            let ba = Factorization::new(vec![factor(7, 1, second.clone()), factor(7, 1, first)]);
            assert_eq!(ab, ba);
            assert_eq!(ab.factors, [factor(7, 2, second)]);
        }
    }

    #[test]
    fn only_certificates_prove_and_the_empty_product_is_one() {
        let f = Factorization::new(vec![
            factor(3, 1, proved()),
            factor(5, 1, FactorStatus::Probable(ProbableTest::Bpsw2021)),
        ]);
        assert!(!f.is_proved());
        let empty = Factorization::new(Vec::new());
        assert!(empty.is_proved());
        assert_eq!(empty.product(), BigInt::from(1u64));
    }

    fn attempt(method: Method, first_param: u64) -> Attempt {
        Attempt {
            method,
            params: [first_param, 0, 0],
            runs: 1,
        }
    }

    fn composite(stop: Option<Stop>, work: u64, ledger: Vec<Attempt>) -> FactorStatus {
        FactorStatus::Composite(Effort { stop, work, ledger })
    }

    fn both_orders(a: FactorStatus, b: FactorStatus) -> FactorStatus {
        let ab = Factorization::new(vec![factor(91, 1, a.clone()), factor(91, 1, b.clone())]);
        let ba = Factorization::new(vec![factor(91, 1, b), factor(91, 1, a)]);
        assert_eq!(ab, ba);
        assert_eq!(pairs(&ab), [(91, 2)]);
        ab.factors[0].status.clone()
    }

    #[test]
    fn merging_two_composites_combines_their_efforts() {
        let a = composite(None, 5, vec![attempt(Method::Ecm, 1), attempt(Method::Rho, 9)]);
        let b = composite(Some(Stop::Work), 7, vec![attempt(Method::Rho, 2)]);
        let ledger = vec![
            attempt(Method::Rho, 2),
            attempt(Method::Rho, 9),
            attempt(Method::Ecm, 1),
        ];
        assert_eq!(both_orders(a, b), composite(Some(Stop::Work), 12, ledger));
    }

    #[test]
    fn merging_composites_keeps_the_larger_stop_and_saturates_work() {
        let a = composite(Some(Stop::Memory), u64::MAX, Vec::new());
        let b = composite(Some(Stop::Work), 1, Vec::new());
        assert_eq!(both_orders(a, b), composite(Some(Stop::Memory), u64::MAX, Vec::new()));
    }

    fn undecided(stop: Option<Stop>, work: u64, ledger: Vec<Attempt>) -> FactorStatus {
        FactorStatus::Undecided(Effort { stop, work, ledger })
    }

    #[test]
    fn composite_outranks_undecided_and_two_undecided_combine() {
        let c = composite(None, 5, vec![attempt(Method::Rho, 1)]);
        let u = undecided(Some(Stop::Work), 7, vec![attempt(Method::TrialDivision, 3)]);
        assert_eq!(both_orders(c.clone(), u.clone()), c);
        let probable = FactorStatus::Probable(ProbableTest::Bpsw2021);
        assert_eq!(both_orders(u.clone(), probable.clone()), probable);
        assert_eq!(both_orders(u.clone(), proved()), proved());
        let v = undecided(None, 2, vec![attempt(Method::Ecm, 9)]);
        let ledger = vec![attempt(Method::TrialDivision, 3), attempt(Method::Ecm, 9)];
        assert_eq!(both_orders(u, v), undecided(Some(Stop::Work), 9, ledger));
    }

    #[test]
    fn an_undecided_factor_proves_nothing_and_counts_no_divisors() {
        let f = Factorization::new(vec![
            factor(2, 3, proved()),
            factor(91, 1, undecided(Some(Stop::Work), 0, Vec::new())),
        ]);
        assert!(!f.is_proved());
        assert_eq!(f.divisor_count(), None);
    }

    #[test]
    fn merging_two_proofs_keeps_the_smaller_certificate_in_either_order() {
        use crate::cert::Node;
        // The merge compares certificates by their derived order only; it does not read them.
        let pratt = |a: u64| {
            FactorStatus::Prime(Certificate {
                nodes: vec![Node::Pratt {
                    p: BigInt::from(65_537u64),
                    a: BigInt::from(a),
                    factors: vec![(BigInt::from(2u64), 16)],
                }],
            })
        };
        let small = FactorStatus::Prime(Certificate {
            nodes: vec![Node::Small { p: BigInt::from(91u64) }],
        });
        assert_eq!(both_orders(pratt(5), pratt(3)), pratt(3));
        assert_eq!(both_orders(small.clone(), pratt(5)), pratt(5));
        assert_eq!(both_orders(small.clone(), proved()), proved());
        assert_eq!(both_orders(small.clone(), small.clone()), small);
    }

    #[test]
    fn two_probable_entries_merge_to_one() {
        let probable = FactorStatus::Probable(ProbableTest::Bpsw2021);
        assert_eq!(both_orders(probable.clone(), probable.clone()), probable);
    }

    #[test]
    fn divisor_count_needs_every_composite_split() {
        let f = Factorization::new(vec![factor(2, 3, proved()), factor(3, 1, proved())]);
        assert_eq!(f.divisor_count(), Some(BigInt::from(8u64)));
        assert_eq!(Factorization::new(Vec::new()).divisor_count(), Some(BigInt::ONE));
        let open = Factorization::new(vec![
            factor(2, 3, proved()),
            factor(91, 1, composite(None, 0, Vec::new())),
        ]);
        assert_eq!(open.divisor_count(), None);
    }
}
