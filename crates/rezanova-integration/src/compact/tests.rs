// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::field::RationalField;
use crate::linear::{Outcome, solve_linear_system};

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn q(n: i64, d: i64) -> Rational {
    Rational::new(&mut ctx(), &BigInt::from(n), &BigInt::from(d)).unwrap()
}

/// A deterministic generator (xorshift).
struct Seed(u64);
impl Seed {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn small(&mut self, bound: i64) -> i64 {
        (self.next() % (2 * bound as u64 + 1)) as i64 - bound
    }
}

fn system(seed: &mut Seed, m: usize, n: usize, rank: usize) -> LinearSystem<Rational> {
    // A product of an m×rank and a rank×n matrix, so the rank is at most `rank`; rational entries.
    let left: Vec<Vec<Rational>> = (0..m)
        .map(|_| (0..rank).map(|_| q(seed.small(9), 1 + seed.small(3).abs())).collect())
        .collect();
    let right: Vec<Vec<Rational>> = (0..rank)
        .map(|_| (0..n).map(|_| q(seed.small(9), 1 + seed.small(4).abs())).collect())
        .collect();
    let mut c = ctx();
    let matrix = (0..m)
        .map(|i| {
            (0..n)
                .map(|j| {
                    dot(
                        &mut c,
                        &left[i],
                        &right.iter().map(|r| r[j].clone()).collect::<Vec<_>>(),
                    )
                    .unwrap()
                })
                .collect()
        })
        .collect();
    let rhs = (0..m).map(|_| q(seed.small(5), 1)).collect();
    LinearSystem {
        columns: n,
        matrix,
        rhs,
    }
}

#[test]
fn agrees_with_reduced_echelon_form() {
    let mut seed = Seed(0x9e37_79b9_7f4a_7c15);
    let mut consistent = 0;
    for case in 0..300 {
        let (m, n) = (seed.next() as usize % 7, seed.next() as usize % 7);
        let rank = seed.next() as usize % (m.min(n) + 1);
        let mut s = system(&mut seed, m, n, rank);
        // Every third case is made consistent: rhs = matrix · v.
        if case % 3 == 0 {
            let v: Vec<Rational> = (0..n).map(|_| q(seed.small(4), 1)).collect();
            let mut c = ctx();
            s.rhs = s.matrix.iter().map(|row| dot(&mut c, row, &v).unwrap()).collect();
        }
        let compact = solve_compact(&mut ctx(), &s).unwrap();
        let reference = solve_linear_system(&mut ctx(), &RationalField, &s).unwrap();
        match (&compact.outcome, &reference.outcome) {
            (CompactOutcome::Consistent(p), Outcome::Consistent { particular, nullspace }) => {
                consistent += 1;
                assert_eq!(p, particular, "case {case}");
                assert_eq!(&compact.nullspace, nullspace, "case {case}");
            }
            (CompactOutcome::Inconsistent(_), Outcome::Inconsistent { .. }) => {}
            _ => panic!("case {case}: outcomes differ"),
        }
        assert!(compact.rank() <= rank);
    }
    assert!(consistent >= 100);
}

#[test]
fn wide_coefficients_and_a_tampered_proof() {
    // A 5×5 nonsingular block with 60-bit entries: several p-adic digits.
    let mut seed = Seed(77);
    let big = |seed: &mut Seed| {
        let n = BigInt::from(seed.next() >> 4) - BigInt::from(1u64 << 59);
        Rational::new(&mut ctx(), &n, &BigInt::from(1 + seed.next() % 1000)).unwrap()
    };
    let matrix: Vec<Vec<Rational>> = (0..5).map(|_| (0..5).map(|_| big(&mut seed)).collect()).collect();
    let rhs = (0..5).map(|_| big(&mut seed)).collect();
    let s = LinearSystem {
        columns: 5,
        matrix,
        rhs,
    };
    let proof = solve_compact(&mut ctx(), &s).unwrap();
    assert_eq!(proof.rank(), 5);
    let reference = solve_linear_system(&mut ctx(), &RationalField, &s).unwrap();
    let Outcome::Consistent { particular, .. } = reference.outcome else {
        panic!("nonsingular")
    };
    assert_eq!(proof.outcome, CompactOutcome::Consistent(particular));
    let mut bad = proof.clone();
    bad.inverse[0][0] = bad.inverse[0][0].add(&mut ctx(), &Rational::one()).unwrap();
    assert!(verify_compact(&mut ctx(), &s, &bad).is_err());
    let mut bad = proof;
    bad.pivots.swap(0, 1);
    assert!(verify_compact(&mut ctx(), &s, &bad).is_err());
}

#[test]
fn a_huge_count_of_unknowns_is_refused_or_stopped() {
    // Rows that cannot have that many entries: invalid input, as TypeScript.
    let rows = LinearSystem {
        columns: usize::MAX,
        matrix: vec![vec![Rational::one(); 2]],
        rhs: vec![Rational::one()],
    };
    let e = solve_compact(&mut ctx(), &rows).unwrap_err();
    assert_eq!(e.code, Code::InvalidInput);
    // No rows: a resource stop, not an overflow.
    let none = LinearSystem {
        columns: usize::MAX,
        matrix: Vec::new(),
        rhs: Vec::new(),
    };
    assert!(matches!(
        solve_compact(&mut ctx(), &none).unwrap_err().code,
        Code::Resource(_)
    ));
}

#[test]
fn a_block_singular_modulo_the_first_prime_falls_back() {
    // [[p, 1], [0, p]] with p = 2^31 − 1 is singular modulo p, not over Q.
    let p = Rational::integer(BigInt::from(DIXON_PRIME));
    let block = vec![vec![p.clone(), Rational::one()], vec![Rational::zero(), p.clone()]];
    let inverse = invert_padic(&mut ctx(), &block).unwrap();
    let one_over_p = Rational::one().div(&mut ctx(), &p).unwrap();
    let square = p.mul(&mut ctx(), &p).unwrap();
    let corner = Rational::one()
        .div(&mut ctx(), &square)
        .unwrap()
        .neg(&mut ctx())
        .unwrap();
    assert_eq!(
        inverse,
        vec![vec![one_over_p.clone(), corner], vec![Rational::zero(), one_over_p]]
    );
}

#[test]
fn empty_and_zero_systems() {
    let empty = LinearSystem {
        columns: 0,
        matrix: Vec::new(),
        rhs: Vec::new(),
    };
    let s = solve_compact(&mut ctx(), &empty).unwrap();
    assert_eq!(s.outcome, CompactOutcome::Consistent(Vec::new()));
    // 0·c = 1 has no solution; its witness is the row itself.
    let zero = LinearSystem {
        columns: 1,
        matrix: vec![vec![Rational::zero()]],
        rhs: vec![Rational::one()],
    };
    let s = solve_compact(&mut ctx(), &zero).unwrap();
    assert_eq!(s.outcome, CompactOutcome::Inconsistent(vec![Rational::one()]));
    assert_eq!(s.nullspace, vec![vec![Rational::one()]]);
}
