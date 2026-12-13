// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::field::RationalField;
use crate::rational::Rational;

fn setup() -> (Ctx, PolyRing<RationalField>) {
    (
        Ctx::new(Limits {
            work: 1 << 40,
            allocation: 1 << 40,
        }),
        PolyRing::new(RationalField, "z").unwrap(),
    )
}

fn p(c: &mut Ctx, r: &PolyRing<RationalField>, v: &[i64]) -> Poly<Rational> {
    r.make(c, v.iter().map(|&n| Rational::integer(BigInt::from(n))).collect())
        .unwrap()
}

#[test]
fn construction_requires_monic_square_free_modulus() {
    let (mut c, r) = setup();
    let c = &mut c;
    for bad in [&[1, 0, 2][..], &[3][..], &[1, 2, 1][..]] {
        let m = p(c, &r, bad);
        assert_eq!(Quotient::new(c, r.clone(), m).unwrap_err().code, Code::InvalidInput);
    }
    let m = p(c, &r, &[-2, 0, 1]);
    assert!(Quotient::new(c, r, m).is_ok());
}

#[test]
fn units_zero_divisors_and_zero() {
    let (mut c, r) = setup();
    let c = &mut c;
    // z^3 − z = z(z − 1)(z + 1): z^2 + z = z(z + 1) is a zero divisor; z + 2 is a unit.
    let m = p(c, &r, &[0, -1, 0, 1]);
    let k = Quotient::new(c, r.clone(), m).unwrap();
    let unit = p(c, &r, &[2, 1]);
    let analysis = k.analyze_unit(c, &unit).unwrap();
    k.verify_unit(c, &unit, &analysis).unwrap();
    let UnitAnalysis::Unit { inverse, .. } = &analysis else {
        panic!("expected a unit")
    };
    assert_eq!(k.mul(c, &unit, inverse).unwrap(), r.one());
    let divisor = p(c, &r, &[0, 1, 1]);
    let analysis = k.analyze_unit(c, &divisor).unwrap();
    k.verify_unit(c, &divisor, &analysis).unwrap();
    let UnitAnalysis::Nonunit { split, .. } = &analysis else {
        panic!("expected a zero divisor")
    };
    assert_eq!(split.factor, p(c, &r, &[0, 1, 1]));
    assert_eq!(split.complement, p(c, &r, &[-1, 1]));
    let modulus = k.modulus.clone();
    let zero = k.make(c, &modulus).unwrap();
    assert_eq!(k.analyze_unit(c, &zero).unwrap(), UnitAnalysis::Zero);
    // A tampered proof is rejected.
    let forged = UnitAnalysis::Zero;
    assert_eq!(
        k.verify_unit(c, &unit, &forged).unwrap_err().code,
        Code::VerificationFailed
    );
}

#[test]
fn trace_agrees_with_newton_sums() {
    let (mut c, r) = setup();
    let c = &mut c;
    // Roots of z^3 − 2z + 5: Tr(1) = 3, Tr(z) = 0, Tr(z^2) = 4.
    let m = p(c, &r, &[5, -2, 0, 1]);
    let k = Quotient::new(c, r.clone(), m).unwrap();
    for (v, expected) in [(&[1][..], 3), (&[0, 1][..], 0), (&[0, 0, 1][..], 4)] {
        let value = p(c, &r, v);
        assert_eq!(k.trace(c, &value).unwrap(), Rational::integer(BigInt::from(expected)));
    }
    let mut seed: u64 = 20_261_203;
    for _ in 0..20 {
        let mut v = Vec::new();
        for _ in 0..5 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223) % (1 << 32);
            v.push((seed % 19) as i64 - 9);
        }
        let value = p(c, &r, &v);
        assert_eq!(k.trace(c, &value).unwrap(), k.trace_by_newton_sums(c, &value).unwrap());
    }
}
