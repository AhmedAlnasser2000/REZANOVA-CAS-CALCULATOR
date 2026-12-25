// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use alloc::vec;

use rezanova_bigint::BigInt;

use super::*;
use crate::constant_nonzero::{Certificate, LogBasis, Verdict};
use crate::constant_obligations::{Independence, NonInteger, Status, Subject};
use crate::constant_symbols::Constant;
use crate::constant_symbols::provenance::Theorem;
use crate::execution::Limits;
use crate::field::{IntegralDomain, Ring};
use crate::poly::PolyRing;
use crate::rational::Rational;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn replay() -> Ctx {
    let mut c = ctx();
    c.forbid_producers();
    c
}

fn q(n: i64) -> Rational {
    Rational::integer(BigInt::from(n))
}

/// A checked table of the logarithms of these integers.
fn logarithms(arguments: &[i64]) -> ConstantTable {
    let c = &mut ctx();
    let mut t = ConstantTable::rational();
    for &n in arguments {
        t.add(c, Constant::Log(q(n)), "log").unwrap();
    }
    t
}

/// Σ a·c_{i₁}·c_{i₂}… over the terms (a, [i]), the symbols 0-based.
fn value(t: &ConstantTable, terms: &[(i64, &[usize])]) -> Element {
    let c = &mut ctx();
    let f = t.constants().symbolic().unwrap().clone();
    let mut sum = f.zero();
    for (a, symbols) in terms {
        let mut term = f.of_integer(c, &BigInt::from(*a)).unwrap();
        for &i in symbols.iter() {
            let s = f.symbol(c, i).unwrap();
            term = f.mul(c, &term, &s).unwrap();
        }
        sum = f.add(c, &sum, &term).unwrap();
    }
    sum
}

/// y² − c₁ over the table's Q(c).
fn root_polynomial(t: &ConstantTable) -> Poly<Element> {
    let c = &mut ctx();
    let f = t.constants().symbolic().unwrap().clone();
    let minus = value(t, &[(-1, &[0])]);
    PolyRing::new(f.clone(), "y")
        .unwrap()
        .make(c, vec![minus, f.zero(), f.one()])
        .unwrap()
}

/// Fails unless the check failed for `reason`.
fn rejects(result: Res<()>, reason: &str) {
    let e = result.unwrap_err();
    assert_eq!(e.code, Code::VerificationFailed, "{e}");
    assert!(e.reason.contains(reason), "{e}");
}

#[test]
fn an_unconditional_run() {
    let c = &mut ctx();
    let t = logarithms(&[2, 3]);
    let mut r = Conditions::new();
    // The denominator log 2 + log 3, the logarithm argument log 3 − 2·log 2 (decision 13's example), and the root
    // sum over y² − log 2.
    let denominator = Value::Symbolic(value(&t, &[(1, &[0]), (1, &[1])]));
    let i = r
        .add_value(c, &t, ConditionKind::Denominator, denominator.clone())
        .unwrap();
    let argument = Value::Symbolic(value(&t, &[(1, &[1]), (-2, &[0])]));
    r.add_value(c, &t, ConditionKind::LogarithmArgument, argument).unwrap();
    let [leading, discriminant] = r.add_root_sum(c, &t, &root_polynomial(&t)).unwrap();
    assert_eq!(r.conditions().len(), 4);
    assert_eq!((leading, discriminant), (2, 3));
    assert_eq!(r.conditions()[3].kind, ConditionKind::RootSumDiscriminant);
    // A repeated statement is recorded once; the same element under another kind is its own condition.
    assert_eq!(
        r.add_value(c, &t, ConditionKind::Denominator, denominator.clone())
            .unwrap(),
        i
    );
    assert_eq!(r.add_root_sum(c, &t, &root_polynomial(&t)).unwrap(), [2, 3]);
    assert_eq!(
        r.add_value(c, &t, ConditionKind::LogarithmArgument, denominator)
            .unwrap(),
        4
    );
    assert!(r.unconditional());
    assert!(r.assumed().is_empty());
    let Statement::Value { claim, .. } = &r.conditions()[0].statement else {
        panic!("a value condition");
    };
    assert_eq!(
        claim.numerator,
        Verdict::Proved(Certificate::Baker {
            basis: LogBasis::CoprimeBase
        })
    );
    r.verify(&mut replay(), &t, None).unwrap();
    // A record without symbols: rational conditions.
    let mut u = ConstantTable::rational();
    u.add(c, Constant::Log(q(1)), "log 1").unwrap();
    let mut s = Conditions::new();
    s.add_value(c, &u, ConditionKind::Denominator, Value::Rational(q(2)))
        .unwrap();
    assert!(s.unconditional());
    s.verify(&mut replay(), &u, None).unwrap();
}

#[test]
fn a_run_with_an_assumed_condition() {
    let c = &mut ctx();
    let t = logarithms(&[2, 3, 5]);
    let mut r = Conditions::new();
    r.add_value(
        c,
        &t,
        ConditionKind::Denominator,
        Value::Symbolic(value(&t, &[(1, &[0]), (1, &[1])])),
    )
    .unwrap();
    // (log 2)² − log 3·log 5: assumed.
    let hard = Value::Symbolic(value(&t, &[(1, &[0, 0]), (-1, &[1, 2])]));
    let i = r.add_value(c, &t, ConditionKind::Denominator, hard.clone()).unwrap();
    assert!(!r.unconditional());
    let assumed = r.assumed();
    assert_eq!(assumed.len(), 1);
    assert_eq!(assumed[0], &r.conditions()[i]);
    assert!(matches!(&assumed[0].statement, Statement::Value { element, .. } if *element == hard));
    r.verify(&mut replay(), &t, None).unwrap();
    // A record of algebraic conditions needs its field: Q(c₁)(√c₁), 1 + √c₁ ≠ 0.
    let u = logarithms(&[2]);
    let f = u.constants().symbolic().unwrap().clone();
    let mut k = AlgebraicTower::new(f.clone());
    let relation = root_polynomial(&u)
        .coefficients()
        .iter()
        .cloned()
        .map(Alg::Base)
        .collect();
    let relation = k.ring(0, "y").unwrap().make(c, relation).unwrap();
    k.extend(c, "y", relation).unwrap();
    let field = k.top();
    let y = field.generator(c).unwrap();
    let x = field.add(c, &field.one(), &y).unwrap();
    let mut s = Conditions::new();
    s.add_algebraic(c, &u, &k, ConditionKind::LogarithmArgument, x).unwrap();
    let minimal = crate::constant_nonzero::algebraic::minimal_polynomial(c, &u, &k).unwrap();
    s.add_root_sum(c, &u, &minimal).unwrap();
    assert!(s.unconditional());
    s.verify(&mut replay(), &u, Some(&k)).unwrap();
    rejects(
        s.verify(&mut replay(), &u, None),
        "an algebraic condition needs its field",
    );
    // Recording needs producers.
    assert!(
        s.add_value(&mut replay(), &u, ConditionKind::Denominator, Value::Rational(q(3)))
            .is_err()
    );
    let e = s
        .add_value(c, &u, ConditionKind::RootSumDiscriminant, Value::Rational(q(3)))
        .unwrap_err();
    assert_eq!(e.code, Code::InvalidInput);
}

#[test]
fn tampered_records_are_rejected() {
    let c = &mut ctx();
    let t = logarithms(&[2, 3]);
    let mut r = Conditions::new();
    r.add_value(
        c,
        &t,
        ConditionKind::Denominator,
        Value::Symbolic(value(&t, &[(1, &[0]), (1, &[1])])),
    )
    .unwrap();
    r.add_root_sum(c, &t, &root_polynomial(&t)).unwrap();
    // A proved claim's certificate swapped for one of another tier.
    let mut x = r.clone();
    if let Statement::Value { claim, .. } = &mut x.conditions[0].statement {
        claim.numerator = Verdict::Proved(Certificate::Monomial);
    }
    rejects(x.verify(&mut replay(), &t, None), "tier 2: one term");
    // A kind that does not match its statement.
    let mut x = r.clone();
    x.conditions[0].kind = ConditionKind::RootSumDiscriminant;
    rejects(x.verify(&mut replay(), &t, None), "condition kind and statement");
    // A discriminant whose resultant was changed.
    let mut x = r.clone();
    if let Statement::Discriminant { claim, .. } = &mut x.conditions[2].statement {
        let f = t.constants().symbolic().unwrap().clone();
        claim.resultant.resultant = f.one();
    }
    assert!(x.verify(&mut replay(), &t, None).is_err());
    // Turning an assumed claim into a proved one needs a valid certificate.
    let mut y = r.clone();
    let hard = Value::Symbolic(value(&t, &[(1, &[0, 0]), (-1, &[1, 1, 0])]));
    let i = y.add_value(c, &t, ConditionKind::Denominator, hard).unwrap();
    assert!(!y.unconditional());
    if let Statement::Value { claim, .. } = &mut y.conditions[i].statement {
        claim.numerator = Verdict::Proved(Certificate::Sign { sign: 1 });
    }
    rejects(
        y.verify(&mut replay(), &t, None),
        "tier 6: every term of the certificate's sign",
    );
    // The record checked against another state of the table (a third symbol) fails.
    let u = logarithms(&[2, 3, 5]);
    assert!(r.verify(&mut replay(), &u, None).is_err());
}

#[test]
fn typed_obligations_and_the_negative_answer() {
    let c = &mut ctx();
    let t = logarithms(&[2, 3]);
    let f = t.constants().symbolic().unwrap().clone();
    let (log2, log3) = (value(&t, &[(1, &[0])]), value(&t, &[(1, &[1])]));
    let ratio = Value::Symbolic(f.exact_divide(c, &log2, &log3).unwrap());
    let mut r = Conditions::new();
    // One obligation of each type, all proved: log 2 + log 3 ≠ 0, log 2/log 3 ∉ Z and ∉ Q, 1, log 2, log 3
    // Q-linearly independent, {log 2} algebraically independent.
    let sum = Value::Symbolic(value(&t, &[(1, &[0]), (1, &[1])]));
    r.add_value(c, &t, ConditionKind::Denominator, sum).unwrap();
    let pole = Subject::Value(ratio.clone());
    r.add_not_integer(c, &t, None, ConditionKind::PoleBound, pole.clone())
        .unwrap();
    r.add_not_rational(c, &t, None, ConditionKind::StructureRatio, pole.clone())
        .unwrap();
    let values = vec![
        Value::Symbolic(f.one()),
        Value::Symbolic(log2.clone()),
        Value::Symbolic(log3),
    ];
    r.add_independent(c, &t, ConditionKind::Residues, values).unwrap();
    r.add_algebraically_independent(c, &t, ConditionKind::Irreducibility, vec![0])
        .unwrap();
    let types: Vec<Obligation> = r.conditions().iter().map(Condition::obligation).collect();
    assert_eq!(
        types,
        vec![
            Obligation::NonZero,
            Obligation::NotInteger,
            Obligation::NotRational,
            Obligation::QLinearlyIndependent,
            Obligation::AlgebraicallyIndependent,
        ]
    );
    assert!(r.unconditional());
    assert_eq!(r.negative_answer(), NegativeAnswer::NotElementary);
    assert!(r.provisos().is_empty());
    r.verify(&mut replay(), &t, None).unwrap();
    // A repeated statement is recorded once.
    assert_eq!(
        r.add_not_integer(c, &t, None, ConditionKind::PoleBound, pole).unwrap(),
        1
    );
    // One assumed obligation, {log 2, log 3} algebraically independent: "undecided", naming it; an answer still
    // states no proviso.
    let mut s = r.clone();
    let i = s
        .add_algebraically_independent(c, &t, ConditionKind::Torsion, vec![0, 1])
        .unwrap();
    assert!(!s.unconditional());
    assert_eq!(s.negative_answer(), NegativeAnswer::Undecided(vec![&s.conditions()[i]]));
    assert!(s.provisos().is_empty());
    s.verify(&mut replay(), &t, None).unwrap();
    // An assumed nonzero condition is a proviso, and it blocks "not elementary" too.
    let hard = Value::Symbolic(value(&t, &[(1, &[0, 0]), (-1, &[1, 1, 0])]));
    let j = s.add_value(c, &t, ConditionKind::Denominator, hard).unwrap();
    assert_eq!(s.provisos(), vec![&s.conditions()[j]]);
    let both = vec![&s.conditions()[i], &s.conditions()[j]];
    assert_eq!(s.negative_answer(), NegativeAnswer::Undecided(both));
    // Kinds and types must agree, when recording and when checking.
    let e = r
        .add_independent(c, &t, ConditionKind::PoleBound, vec![Value::Symbolic(log2.clone())])
        .unwrap_err();
    assert_eq!(e.code, Code::InvalidInput);
    let e = r
        .add_value(c, &t, ConditionKind::Torsion, Value::Symbolic(log2))
        .unwrap_err();
    assert_eq!(e.code, Code::InvalidInput);
    let mut x = r.clone();
    x.conditions[3].kind = ConditionKind::PoleBound;
    rejects(x.verify(&mut replay(), &t, None), "condition kind and obligation");
    let mut x = r.clone();
    x.conditions[0].kind = ConditionKind::Irreducibility;
    rejects(x.verify(&mut replay(), &t, None), "condition kind and obligation");
    // A typed claim's certificate swapped for one of another type, and an assumed claim made proved without a valid
    // certificate.
    let mut x = r.clone();
    if let Statement::NotInteger { claim, .. } = &mut x.conditions[1].statement {
        *claim = Status::Proved(NonInteger::Fraction);
    }
    rejects(
        x.verify(&mut replay(), &t, None),
        "integer: a rational that is not an integer",
    );
    let mut y = s.clone();
    if let Statement::AlgebraicallyIndependent { claim, .. } = &mut y.conditions[i].statement {
        *claim = Status::Proved(Independence {
            theorem: Theorem::LindemannWeierstrass,
        });
    }
    rejects(
        y.verify(&mut replay(), &t, None),
        "independence: a Lindemann-Weierstrass group of exponentials",
    );
    // Recording needs producers.
    let subject = Subject::Value(ratio);
    assert!(
        r.add_not_rational(&mut replay(), &t, None, ConditionKind::DegreeBound, subject)
            .is_err()
    );
}
