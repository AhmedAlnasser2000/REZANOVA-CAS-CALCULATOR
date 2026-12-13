// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::poly::PolyRing;

fn setup() -> (Ctx, Qx) {
    (
        Ctx::new(Limits {
            work: 1 << 40,
            allocation: 1 << 40,
        }),
        FractionField::new(PolyRing::new(RationalField, "x").unwrap()),
    )
}

/// An element of Q(x), built with its own context so it can sit inside other calls.
fn qx(k: &Qx, n: &[i64], d: &[i64]) -> QxElement {
    let c = &mut Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    });
    let p = |c: &mut Ctx, v: &[i64]| {
        k.ring
            .make(c, v.iter().map(|&n| Rational::integer(BigInt::from(n))).collect())
            .unwrap()
    };
    let (n, d) = (p(c, n), p(c, d));
    k.make(c, &n, &d).unwrap()
}

fn admitted(c: &mut Ctx, k: &Qx, args: &[QxElement]) -> (FirstField, ExponentialAdmission, Vec<FirstElement>) {
    match build_exponential(c, k, "t", args).unwrap() {
        Ok(Admitted::Field(a)) => (a.field, a.admission, a.aliases),
        other => panic!("not admitted: {other:?}"),
    }
}

fn exponents(a: &ExponentialAdmission) -> Vec<i64> {
    a.exponents.iter().map(|n| n.to_i64().unwrap()).collect()
}

#[test]
fn batches_are_scaled_to_primitive_positive_exponents() {
    let (mut c, k) = setup();
    let c = &mut c;
    // e^x and e^{2x}: a = x, aliases t and t².
    let (field, a, aliases) = admitted(c, &k, &[qx(&k, &[0, 1], &[1]), qx(&k, &[0, 2], &[1])]);
    assert_eq!(
        (a.argument.clone(), exponents(&a), a.obstruction),
        (qx(&k, &[0, 1], &[1]), alloc::vec![1, 2], Obstruction::PolynomialPart)
    );
    let t = field.generator(c).unwrap();
    assert_eq!(aliases, alloc::vec![t.clone(), field.mul(c, &t, &t).unwrap()]);
    // e^{-2x} and e^{4x}: a = 2x, exponents −1 and 2 (orientation makes a's leading coefficient positive).
    let (_, a, _) = admitted(c, &k, &[qx(&k, &[0, -2], &[1]), qx(&k, &[0, 4], &[1])]);
    assert_eq!(
        (a.argument.clone(), exponents(&a)),
        (qx(&k, &[0, 2], &[1]), alloc::vec![-1, 2])
    );
    // e^{x/2} and e^{x/3}: a = x/6, exponents 3 and 2.
    let (_, a, _) = admitted(c, &k, &[qx(&k, &[0, 1], &[2]), qx(&k, &[0, 1], &[3])]);
    assert_eq!(
        (a.argument.clone(), exponents(&a)),
        (qx(&k, &[0, 1], &[6]), alloc::vec![3, 2])
    );
    // e^{1/x}: a finite pole of order 1, where a′ = −1/x² has order 2.
    let (_, a, _) = admitted(c, &k, &[qx(&k, &[1], &[0, 1])]);
    assert_eq!(
        (a.obstruction, a.derivative.clone()),
        (Obstruction::FinitePole, qx(&k, &[-1], &[0, 0, 1]))
    );
}

#[test]
fn refusals_keep_the_typescript_reasons() {
    let (mut c, k) = setup();
    let c = &mut c;
    let one = k.one();
    assert_eq!(
        build_exponential(c, &k, "t", &[qx(&k, &[0, 1], &[1]), one]).unwrap(),
        Err(Refused::ConstantExtension)
    );
    assert_eq!(
        build_exponential(c, &k, "t", &[qx(&k, &[0, 1], &[1]), qx(&k, &[0, 0, 1], &[1])]).unwrap(),
        Err(Refused::NotRationalMultiples)
    );
    assert_eq!(build_exponential(c, &k, "t", &[k.zero()]).unwrap(), Ok(Admitted::Base));
    assert_eq!(build_exponential(c, &k, "t", &[]).unwrap_err().code, Code::InvalidInput);
    // A zero argument beside a nonconstant one is the alias t⁰ = 1.
    let (_, a, aliases) = admitted(c, &k, &[k.zero(), qx(&k, &[0, 1], &[1])]);
    assert_eq!(
        (exponents(&a), aliases[0].clone()),
        (alloc::vec![0, 1], k_one_in(c, &k))
    );
}

fn k_one_in(c: &mut Ctx, k: &Qx) -> FirstElement {
    let rate = k.one();
    let f = Monomial::exponential(k.clone(), "t", rate).unwrap();
    let _ = c;
    f.one()
}

#[test]
fn the_check_rejects_every_broken_hypothesis() {
    let (mut c, k) = setup();
    let c = &mut c;
    let (field, good, _) = admitted(c, &k, &[qx(&k, &[0, 1], &[1]), qx(&k, &[0, 2], &[1])]);
    assert!(check_admission(c, &k, &field, &good).is_ok());
    let mut broken = alloc::vec::Vec::new();
    let mut a = good.clone();
    a.argument = qx(&k, &[3], &[1]);
    broken.push(("constant argument", a));
    let mut a = good.clone();
    a.exponents = alloc::vec![BigInt::from(2), BigInt::from(4)];
    a.arguments = alloc::vec![qx(&k, &[0, 2], &[1]), qx(&k, &[0, 4], &[1])];
    broken.push(("exponents with gcd 2", a));
    let mut a = good.clone();
    a.arguments[1] = qx(&k, &[0, 3], &[1]);
    broken.push(("an alias that does not reconstruct", a));
    let mut a = good.clone();
    a.obstruction = Obstruction::FinitePole;
    broken.push(("the wrong obstruction", a));
    let mut a = good.clone();
    a.conditions = alloc::vec![];
    broken.push(("missing conditions", a));
    for (what, a) in broken {
        assert_eq!(
            check_admission(c, &k, &field, &a).unwrap_err().code,
            Code::VerificationFailed,
            "{what}"
        );
    }
    // A field whose rule is not t′ = a′t.
    let wrong = Monomial::exponential(k.clone(), "t", qx(&k, &[2], &[1])).unwrap();
    assert_eq!(
        check_admission(c, &k, &wrong, &good).unwrap_err().code,
        Code::VerificationFailed
    );
    // A negative leading coefficient breaks the orientation.
    let mut a = good.clone();
    a.argument = qx(&k, &[0, -1], &[1]);
    a.derivative = qx(&k, &[-1], &[1]);
    a.exponents = alloc::vec![BigInt::from(-1), BigInt::from(-2)];
    let negative = Monomial::exponential(k.clone(), "t", a.derivative.clone()).unwrap();
    assert_eq!(
        check_admission(c, &k, &negative, &a).unwrap_err().code,
        Code::VerificationFailed
    );
}
