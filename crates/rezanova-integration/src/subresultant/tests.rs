// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::field::RationalField;
use crate::rational::Rational;
use alloc::vec;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn q(n: i64) -> Rational {
    Rational::integer(BigInt::from(n))
}

fn p(c: &mut Ctx, r: &PolyRing<RationalField>, v: &[i64]) -> Poly<Rational> {
    r.make(c, v.iter().map(|&n| q(n)).collect()).unwrap()
}

/// The Sylvester-matrix determinant, by fraction-free Gaussian elimination: an independent resultant oracle.
fn sylvester(c: &mut Ctx, a: &Poly<Rational>, b: &Poly<Rational>) -> Rational {
    let (m, n) = (a.degree() as usize, b.degree() as usize);
    let size = m + n;
    if size == 0 {
        return Rational::one();
    }
    let mut rows: Vec<Vec<Rational>> = Vec::new();
    for i in 0..n {
        let mut row = vec![Rational::zero(); size];
        for (k, v) in a.coefficients().iter().rev().enumerate() {
            row[i + k] = v.clone();
        }
        rows.push(row);
    }
    for i in 0..m {
        let mut row = vec![Rational::zero(); size];
        for (k, v) in b.coefficients().iter().rev().enumerate() {
            row[i + k] = v.clone();
        }
        rows.push(row);
    }
    let mut det = Rational::one();
    for col in 0..size {
        let Some(pivot) = (col..size).find(|&r| !rows[r][col].is_zero()) else {
            return Rational::zero();
        };
        if pivot != col {
            rows.swap(pivot, col);
            det = det.neg(c).unwrap();
        }
        let pv = rows[col][col].clone();
        det = det.mul(c, &pv).unwrap();
        for r in col + 1..size {
            let f = rows[r][col].div(c, &pv).unwrap();
            for k in col..size {
                let t = f.mul(c, &rows[col][k]).unwrap();
                rows[r][k] = rows[r][k].sub(c, &t).unwrap();
            }
        }
    }
    det
}

struct Lcg(u32);
impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0
    }
}

#[test]
fn resultants_match_the_sylvester_oracle_and_the_swap_rule() {
    let (c, r) = (&mut ctx(), PolyRing::new(RationalField, "x").unwrap());
    let mut g = Lcg(161_803);
    for _ in 0..120 {
        let da = 1 + g.next() % 5;
        let db = 1 + g.next() % 5;
        let mut va: Vec<i64> = (0..=da).map(|_| i64::from(g.next() % 9) - 4).collect();
        let mut vb: Vec<i64> = (0..=db).map(|_| i64::from(g.next() % 9) - 4).collect();
        *va.last_mut().unwrap() = 1 + i64::from(g.next() % 3);
        *vb.last_mut().unwrap() = -1 - i64::from(g.next() % 3);
        let (a, b) = (p(c, &r, &va), p(c, &r, &vb));
        let s = subresultants(c, &r, &a, &b).unwrap();
        assert_eq!(s.resultant, sylvester(c, &a, &b), "res({va:?}, {vb:?})");
        let back = resultant(c, &r, &b, &a).unwrap();
        let sign = if (da * db) % 2 == 1 { q(-1) } else { q(1) };
        assert_eq!(back, s.resultant.mul(c, &sign).unwrap());
        if let Some(first) = s.indexed.first() {
            assert_eq!(first.principal, s.resultant);
        }
    }
}

#[test]
fn indexed_subresultants_of_a_known_pair() {
    // a = x^4 + x^3 − 1, b = x^2 + 1: the classical boundary and ordinary indices.
    let (c, r) = (&mut ctx(), PolyRing::new(RationalField, "x").unwrap());
    let a = p(c, &r, &[-1, 0, 0, 1, 1]);
    let b = p(c, &r, &[1, 0, 1]);
    let s = subresultants(c, &r, &a, &b).unwrap();
    assert_eq!(s.indexed.len(), 3);
    assert_eq!(s.indexed[2].kind, IndexKind::HighestBoundary);
    assert_eq!(s.indexed[2].polynomial, b);
    assert_eq!(s.resultant, sylvester(c, &a, &b));
    for e in &s.indexed {
        assert!(e.degree <= e.index as isize);
    }
}

#[test]
fn degenerate_inputs() {
    let (c, r) = (&mut ctx(), PolyRing::new(RationalField, "x").unwrap());
    let a = p(c, &r, &[1, 0, 1]);
    let three = p(c, &r, &[3]);
    let s = subresultants(c, &r, &a, &three).unwrap();
    assert_eq!(s.resultant, q(9));
    assert!(s.indexed.len() == 1 && s.steps.is_empty());
    assert_eq!(resultant(c, &r, &a, &r.zero()).unwrap(), Rational::zero());
    let common = p(c, &r, &[-1, 1]);
    let a2 = r.mul(c, &a, &common).unwrap();
    let b2 = r.mul(c, &three, &common).unwrap();
    let b3 = r.mul(c, &b2, &common).unwrap();
    assert_eq!(resultant(c, &r, &a2, &b3).unwrap(), Rational::zero());
}
