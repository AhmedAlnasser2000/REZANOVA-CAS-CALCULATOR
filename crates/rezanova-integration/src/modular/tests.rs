// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn ints(values: &[i64]) -> Vec<BigInt> {
    values.iter().map(|&v| BigInt::from(v)).collect()
}

#[test]
fn residues_and_units() {
    let c = &mut ctx();
    assert_eq!(ModularRing::new(BigInt::ONE).unwrap_err().code, Code::InvalidInput);
    let r = ModularRing::new(BigInt::from(81)).unwrap();
    assert_eq!(r.of_integer(c, &BigInt::from(-1)).unwrap(), BigInt::from(80));
    assert_eq!(r.of_integer(c, &BigInt::from(-162)).unwrap(), BigInt::ZERO);
    assert_eq!(r.mul(c, &BigInt::from(40), &BigInt::from(5)).unwrap(), BigInt::from(38));
    assert_eq!(r.sub(c, &BigInt::from(3), &BigInt::from(5)).unwrap(), BigInt::from(79));
    assert_eq!(r.neg(c, &BigInt::from(3)).unwrap(), BigInt::from(78));
    assert_eq!(r.inverse(c, &BigInt::from(2)).unwrap(), BigInt::from(41));
    assert_eq!(r.inverse(c, &BigInt::from(-2)).unwrap(), BigInt::from(40));
    for bad in [0, 3, 27, 162] {
        assert_eq!(
            r.inverse(c, &BigInt::from(bad)).unwrap_err().code,
            Code::NonexactDivision
        );
    }
    // Every unit of Z/81 has an inverse that multiplies back to one.
    for a in 1..81 {
        let a = BigInt::from(a);
        if let Ok(inv) = r.inverse(c, &a) {
            assert!(r.mul(c, &a, &inv).unwrap().is_one());
        } else {
            assert!(r.residue(c, &a).unwrap().rem_euclid_u64(3) == Some(0));
        }
    }
}

#[test]
fn division_by_a_unit_leading_coefficient() {
    let c = &mut ctx();
    let r = PolyRing::new(ModularRing::new(BigInt::from(625)).unwrap(), "z").unwrap();
    let a = reduce(c, &r, &ints(&[7, -3, 11, 0, 5, 2])).unwrap();
    let b = reduce(c, &r, &ints(&[1, 4, 2])).unwrap();
    let d = modular_divide(c, &r, &a, &b).unwrap();
    assert!(d.remainder.degree() < b.degree());
    let qb = r.mul(c, &d.quotient, &b).unwrap();
    assert_eq!(r.add(c, &qb, &d.remainder).unwrap(), a);
    // Dividing by a lower degree, or by a constant unit.
    let small = modular_divide(c, &r, &b, &a).unwrap();
    assert_eq!((small.quotient, small.remainder), (r.zero(), b.clone()));
    let unit = reduce(c, &r, &ints(&[3])).unwrap();
    let by_unit = modular_divide(c, &r, &a, &unit).unwrap();
    assert_eq!(r.scale(c, &by_unit.quotient, &BigInt::from(3)).unwrap(), a);
    // A leading coefficient that is a multiple of 5 is not a unit modulo 5^4.
    let bad = reduce(c, &r, &ints(&[1, 10])).unwrap();
    assert_eq!(
        modular_divide(c, &r, &a, &bad).unwrap_err().code,
        Code::NonexactDivision
    );
    assert_eq!(
        modular_divide(c, &r, &a, &r.zero()).unwrap_err().code,
        Code::DivisionByZero
    );
    let m = modular_monic(c, &r, &b).unwrap();
    assert!(r.leading(&m).unwrap().is_one());
    assert_eq!(r.scale(c, &m, &BigInt::from(2)).unwrap(), b);
    assert_eq!(modular_monic(c, &r, &r.zero()).unwrap_err().code, Code::InvalidInput);
}

#[test]
fn multiplication_modulo_a_polynomial() {
    let c = &mut ctx();
    let r = PolyRing::new(ModularRing::new(BigInt::from(343)).unwrap(), "z").unwrap();
    let f = reduce(c, &r, &ints(&[5, 0, 1, 3])).unwrap();
    let a = reduce(c, &r, &ints(&[2, -1, 9, 4, 1])).unwrap();
    let b = reduce(c, &r, &ints(&[-8, 6, 0, 0, 0, 1])).unwrap();
    let product = r.mul(c, &a, &b).unwrap();
    let expected = modular_divide(c, &r, &product, &f).unwrap().remainder;
    assert_eq!(multiply_mod(c, &r, &a, &b, &f).unwrap(), expected);
    assert_eq!(multiply_mod(c, &r, &a, &r.zero(), &f).unwrap(), r.zero());
}

/// The reconstruction is the unique fraction within the bounds, found whenever one exists.
#[test]
fn rational_reconstruction_matches_an_exhaustive_search() {
    let c = &mut ctx();
    for m in 2i64..=160 {
        let modulus = BigInt::from(m);
        let bound = ((m - 1) / 2).isqrt();
        for residue in 0..m {
            let got = rational_reconstruction(c, &BigInt::from(residue), &modulus).unwrap();
            let mut found = None;
            for d in 1..=bound {
                for n in -bound..=bound {
                    if gcd_i64(d, m) == 1 && gcd_i64(n, d) == 1 && (n - d * residue).rem_euclid(m) == 0 {
                        assert!(found.is_none(), "two fractions for {residue} mod {m}");
                        found = Some((n, d));
                    }
                }
            }
            if residue == 0 {
                found = Some((0, 1));
            }
            let got = got.map(|q| (q.numerator().to_i64().unwrap(), q.denominator().to_i64().unwrap()));
            assert_eq!(got, found, "{residue} mod {m}");
        }
    }
    let big = BigInt::from(1_000_003i64).pow(4);
    let target = Rational::new(c, &BigInt::from(-12345), &BigInt::from(6789)).unwrap();
    let inverse = ModularRing::new(big.clone())
        .unwrap()
        .inverse(c, &BigInt::from(6789))
        .unwrap();
    let residue = ModularRing::new(big.clone())
        .unwrap()
        .residue(c, &(BigInt::from(-12345) * inverse))
        .unwrap();
    assert_eq!(rational_reconstruction(c, &residue, &big).unwrap(), Some(target));
    assert_eq!(
        rational_reconstruction(c, &BigInt::from(7), &BigInt::from(7))
            .unwrap_err()
            .code,
        Code::InvalidInput
    );
    assert_eq!(
        rational_reconstruction(c, &BigInt::from(-1), &BigInt::from(7))
            .unwrap_err()
            .code,
        Code::InvalidInput
    );
}

fn gcd_i64(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}
