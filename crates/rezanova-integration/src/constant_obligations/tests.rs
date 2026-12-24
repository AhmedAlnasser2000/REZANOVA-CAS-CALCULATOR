// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use super::*;
use crate::constant_conditions::{ConditionKind, Conditions, NegativeAnswer};
use crate::constant_nonzero::{Verdict, certify};
use crate::constant_symbols::Constant;
use crate::execution::Limits;
use crate::field::{Field, IntegralDomain, RationalField, Ring};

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

fn frac(n: i64, d: i64) -> Rational {
    Rational::new(&mut ctx(), &BigInt::from(n), &BigInt::from(d)).unwrap()
}

/// Q.
fn rationals() -> AlgebraicTower<RationalField> {
    AlgebraicTower::new(RationalField)
}

/// Q(√d).
fn quadratic(d: i64) -> AlgebraicTower<RationalField> {
    let c = &mut ctx();
    let mut t = rationals();
    let relation = {
        let r = t.ring(0, "t").unwrap();
        r.make(c, vec![Alg::Base(q(-d)), Alg::Base(q(0)), Alg::Base(q(1))])
            .unwrap()
    };
    t.extend(c, "t", relation).unwrap();
    t
}

/// A request, its exponent or argument by coordinates in the table's field.
enum R {
    /// e^α.
    E(Vec<Rational>),
    /// e^{π√d}.
    EPi(i64),
    /// log(n/d).
    L(i64, i64),
    /// log β.
    La(Vec<Rational>),
    /// π.
    Pi,
}

/// A checked table of these requests.
fn table(field: AlgebraicTower<RationalField>, requests: &[R]) -> ConstantTable {
    let c = &mut ctx();
    let mut t = ConstantTable::new(field);
    for r in requests {
        let native = |c: &mut Ctx, v: &[Rational]| t.exponent_field().top().native(c, v).unwrap();
        let k = match r {
            R::E(v) => Constant::Exp(native(c, v)),
            R::EPi(d) => Constant::ExpPi(BigInt::from(*d)),
            R::L(n, d) => Constant::Log(frac(*n, *d)),
            R::La(v) => Constant::LogAlgebraic(native(c, v)),
            R::Pi => Constant::Pi,
        };
        t.add(c, k, "source").unwrap();
    }
    t.verify(&mut replay()).unwrap();
    t
}

/// A term: its integer coefficient and its factors (request index, power).
type T<'a> = (i64, &'a [(usize, u64)]);

/// Σ a·Π (request i)^e over the terms, in the table's Q(c).
fn value(t: &ConstantTable, terms: &[T<'_>]) -> Element {
    let c = &mut ctx();
    let f = t.constants().symbolic().unwrap().clone();
    let mut sum = f.zero();
    for (a, factors) in terms {
        let mut term = f.of_integer(c, &BigInt::from(*a)).unwrap();
        for &(i, e) in factors.iter() {
            let x = t.value(c, i).unwrap().symbolic().unwrap().clone();
            for _ in 0..e {
                term = f.mul(c, &term, &x).unwrap();
            }
        }
        sum = f.add(c, &sum, &term).unwrap();
    }
    sum
}

fn element(t: &ConstantTable, terms: &[T<'_>]) -> Value {
    Value::Symbolic(value(t, terms))
}

/// n/d as a subject.
fn ratio(t: &ConstantTable, n: &[T<'_>], d: &[T<'_>]) -> Subject {
    let c = &mut ctx();
    let f = t.constants().symbolic().unwrap().clone();
    let (n, d) = (value(t, n), value(t, d));
    Subject::Value(Value::Symbolic(f.exact_divide(c, &n, &d).unwrap()))
}

/// The symbol a request is (a request that is one symbol).
fn at(t: &ConstantTable, request: usize) -> usize {
    t.form(request).unwrap().entries()[0].0
}

/// Fails unless the check failed for `reason`.
fn rejects(result: Res<()>, reason: &str) {
    let e = result.unwrap_err();
    assert_eq!(e.code, Code::VerificationFailed, "{e}");
    assert!(e.reason.contains(reason), "{e}");
}

/// Certifies "not rational", checks the claim with producers refused, and returns it.
fn not_rational(t: &ConstantTable, s: &Subject) -> Status<Irrational> {
    let claim = certify_not_rational(&mut ctx(), t, None, s).unwrap();
    verify_not_rational(&mut replay(), t, None, s, &claim).unwrap();
    claim
}

/// Certifies "not an integer", checks the claim with producers refused, and returns it.
fn not_integer(t: &ConstantTable, s: &Subject) -> Status<NonInteger> {
    let claim = certify_not_integer(&mut ctx(), t, None, s).unwrap();
    verify_not_integer(&mut replay(), t, None, s, &claim).unwrap();
    claim
}

/// Certifies Q-linear independence, checks the claim with producers refused, and returns it.
fn independent(t: &ConstantTable, values: &[Value]) -> Status<Linear> {
    let claim = certify_independent(&mut ctx(), t, values).unwrap();
    verify_independent(&mut replay(), t, values, &claim).unwrap();
    claim
}

/// Certifies algebraic independence, checks the claim with producers refused, and returns it.
fn algebraic(t: &ConstantTable, symbols: &[usize]) -> Status<Independence> {
    let claim = certify_algebraically_independent(&mut ctx(), t, symbols).unwrap();
    verify_algebraically_independent(&mut replay(), t, symbols, &claim).unwrap();
    claim
}

fn by(theorem: Theorem) -> Status<Independence> {
    Status::Proved(Independence { theorem })
}

fn sorted(mut v: Vec<usize>) -> Vec<usize> {
    v.sort_unstable();
    v
}

/// The basis of a proved Baker certificate.
fn baker(claim: &Status<Linear>) -> Option<LogBasis> {
    match claim {
        Status::Proved(Linear::Baker { basis, .. }) => Some(*basis),
        _ => None,
    }
}

/// The theorem of a proved group certificate.
fn group(claim: &Status<Linear>) -> Option<Theorem> {
    match claim {
        Status::Proved(Linear::Group { independence, .. }) => Some(independence.theorem),
        _ => None,
    }
}

/// The Q-linear claim inside a "not rational" claim.
fn pair_claim(claim: &Status<Irrational>) -> Status<Linear> {
    match claim {
        Status::Proved(Irrational::Ratio(l)) => Status::Proved(l.clone()),
        _ => Status::Assumed,
    }
}

/// A rank witness for the fractions' matrix.
fn witness_of(fractions: &[(ZPoly, ZPoly)], k: usize) -> RankWitness {
    let c = &mut ctx();
    let m = matrix(c, k, fractions).unwrap();
    rank_witness(c, &m).unwrap()
}

#[test]
fn algebraic_independence() {
    // {e^{1/2}, e^{√2}} in Q(√2): one Lindemann–Weierstrass group.
    let t = table(quadratic(2), &[R::E(vec![frac(1, 2), q(0)]), R::E(vec![q(0), q(1)])]);
    assert_eq!(t.symbols().len(), 2);
    assert_eq!(algebraic(&t, &[0, 1]), by(Theorem::LindemannWeierstrass));
    let u = table(
        rationals(),
        &[R::Pi, R::EPi(2), R::L(2, 1), R::L(3, 1), R::E(vec![q(1)])],
    );
    let (pi, epi, log2, log3, e) = (at(&u, 0), at(&u, 1), at(&u, 2), at(&u, 3), at(&u, 4));
    // {π, e^{π√2}}: Nesterenko; one symbol: its transcendence theorem.
    assert_eq!(algebraic(&u, &sorted(vec![pi, epi])), by(Theorem::Nesterenko));
    assert_eq!(algebraic(&u, &[pi]), by(Theorem::Lindemann));
    assert_eq!(algebraic(&u, &[epi]), by(Theorem::GelfondSchneider));
    assert_eq!(algebraic(&u, &[log2]), by(Theorem::HermiteLindemann));
    assert_eq!(algebraic(&u, &[e]), by(Theorem::HermiteLindemann));
    // Assumed: two logarithms (Baker gives linear independence only), a logarithm with an exponential, e with π.
    assert_eq!(algebraic(&u, &sorted(vec![log2, log3])), Status::Assumed);
    assert_eq!(algebraic(&u, &sorted(vec![log2, e])), Status::Assumed);
    assert_eq!(algebraic(&u, &sorted(vec![e, pi])), Status::Assumed);
    // The producer refuses an empty set, one out of order, and an index outside the table.
    for bad in [vec![], vec![1, 0], vec![9]] {
        let e = certify_algebraically_independent(&mut ctx(), &u, &bad).unwrap_err();
        assert_eq!(e.code, Code::InvalidInput);
    }
}

#[test]
fn not_rational_and_not_integer() {
    // Requests: log 2, log 3, log 4 = 2·log 2, e^{1/2}, π.
    let t = table(
        rationals(),
        &[R::L(2, 1), R::L(3, 1), R::L(4, 1), R::E(vec![frac(1, 2)]), R::Pi],
    );
    // log 2/log 3 ∉ Q, by Baker on the coprime base; so it is not an integer either.
    let s = ratio(&t, &[(1, &[(0, 1)])], &[(1, &[(1, 1)])]);
    assert_eq!(baker(&pair_claim(&not_rational(&t, &s))), Some(LogBasis::CoprimeBase));
    assert!(matches!(
        not_integer(&t, &s),
        Status::Proved(NonInteger::Irrational(Irrational::Ratio(_)))
    ));
    // log 4/log 2 is the rational 2: no proof, the run gets the rational.
    let s = ratio(&t, &[(1, &[(2, 1)])], &[(1, &[(0, 1)])]);
    assert_eq!(formal_rational(&mut ctx(), &t, None, &s).unwrap(), Some(q(2)));
    for e in [
        certify_not_rational(&mut ctx(), &t, None, &s).map(|_| ()).unwrap_err(),
        certify_not_integer(&mut ctx(), &t, None, &s).map(|_| ()).unwrap_err(),
    ] {
        assert_eq!(e.code, Code::InvalidInput, "{e}");
    }
    // log 4/(3·log 2) = 2/3: not an integer, by the rational itself.
    let s = ratio(&t, &[(1, &[(2, 1)])], &[(3, &[(0, 1)])]);
    assert_eq!(formal_rational(&mut ctx(), &t, None, &s).unwrap(), Some(frac(2, 3)));
    assert_eq!(not_integer(&t, &s), Status::Proved(NonInteger::Fraction));
    // (1 + log 2)/log 3 (a constant term), and 3·e^{1/2} + 1 (one transcendental symbol).
    let s = ratio(&t, &[(1, &[]), (1, &[(0, 1)])], &[(1, &[(1, 1)])]);
    assert_eq!(baker(&pair_claim(&not_rational(&t, &s))), Some(LogBasis::CoprimeBase));
    let s = Subject::Value(element(&t, &[(3, &[(3, 1)]), (1, &[])]));
    assert_eq!(
        group(&pair_claim(&not_rational(&t, &s))),
        Some(Theorem::HermiteLindemann)
    );
    // Assumed: e^{1/2}/π (an exponential with π) and (log 2)²/log 3 (degree two in two logarithms).
    let s = ratio(&t, &[(1, &[(3, 1)])], &[(1, &[(4, 1)])]);
    assert_eq!(not_rational(&t, &s), Status::Assumed);
    assert_eq!(not_integer(&t, &s), Status::Assumed);
    let s = ratio(&t, &[(1, &[(0, 2)])], &[(1, &[(1, 1)])]);
    assert_eq!(not_rational(&t, &s), Status::Assumed);
    // With no symbol: 1/2 is not an integer, 3 is.
    let mut r = ConstantTable::rational();
    r.add(&mut ctx(), Constant::Log(q(1)), "log 1").unwrap();
    assert_eq!(
        not_integer(&r, &Subject::Value(Value::Rational(frac(1, 2)))),
        Status::Proved(NonInteger::Fraction)
    );
    let three = Subject::Value(Value::Rational(q(3)));
    let e = certify_not_integer(&mut ctx(), &r, None, &three).unwrap_err();
    assert_eq!(e.code, Code::InvalidInput);
    // Numbers of K = Q(√2): √2 ∉ Q, √2/2 ∉ Z, 3 is rational.
    let k = table(quadratic(2), &[R::E(vec![q(1), q(0)])]);
    let number =
        |a: Rational, b: Rational| Subject::Number(k.exponent_field().top().native(&mut ctx(), &[a, b]).unwrap());
    assert_eq!(
        not_rational(&k, &number(q(0), q(1))),
        Status::Proved(Irrational::Number)
    );
    assert_eq!(
        not_integer(&k, &number(q(0), frac(1, 2))),
        Status::Proved(NonInteger::Irrational(Irrational::Number))
    );
    assert_eq!(
        formal_rational(&mut ctx(), &k, None, &number(q(3), q(0))).unwrap(),
        Some(q(3))
    );
    assert!(certify_not_rational(&mut ctx(), &k, None, &number(q(3), q(0))).is_err());
}

#[test]
fn elements_of_an_algebraic_constant_field() {
    let c = &mut ctx();
    // Q(c₁, c₂)(√c₁), c₁ = log 2, c₂ = log 3.
    let t = table(rationals(), &[R::L(2, 1), R::L(3, 1)]);
    let f = t.constants().symbolic().unwrap().clone();
    let (c1, c2) = (f.symbol(c, 0).unwrap(), f.symbol(c, 1).unwrap());
    let mut k = AlgebraicTower::new(f.clone());
    let minus = f.neg(c, &c1).unwrap();
    let relation = k
        .ring(0, "y")
        .unwrap()
        .make(c, vec![Alg::Base(minus), Alg::Base(f.zero()), Alg::Base(f.one())])
        .unwrap();
    k.extend(c, "y", relation).unwrap();
    let field = k.top();
    // c₁/c₂ in Q(c)(√c₁) is read in Q(c): proved by Baker.
    let quotient = f.exact_divide(c, &c1, &c2).unwrap();
    let x = Subject::Algebraic(field.base(c, quotient).unwrap());
    let claim = certify_not_rational(c, &t, Some(&k), &x).unwrap();
    verify_not_rational(&mut replay(), &t, Some(&k), &x, &claim).unwrap();
    assert_eq!(baker(&pair_claim(&claim)), Some(LogBasis::CoprimeBase));
    // √c₁ is not in Q(c) by its coordinates: assumed. 5/2 is a formal rational, not an integer.
    let root = Subject::Algebraic(field.generator(c).unwrap());
    assert_eq!(certify_not_integer(c, &t, Some(&k), &root).unwrap(), Status::Assumed);
    let half = Subject::Algebraic(field.rational(c, &frac(5, 2)).unwrap());
    assert_eq!(formal_rational(c, &t, Some(&k), &half).unwrap(), Some(frac(5, 2)));
    let claim = certify_not_integer(c, &t, Some(&k), &half).unwrap();
    assert_eq!(claim, Status::Proved(NonInteger::Fraction));
    verify_not_integer(&mut replay(), &t, Some(&k), &half, &claim).unwrap();
    // Without its field, an element of Q(c)(√c₁) is refused.
    assert_eq!(
        formal_rational(c, &t, None, &half).unwrap_err().code,
        Code::DomainMismatch
    );
}

#[test]
fn review_fixture_f1_stays_assumed() {
    // s₁ = log(3 + 2√2), s₂ = log(17 + 12√2): both arguments totally positive, with minimal polynomials
    // x² − 6x + 1 and x² − 34x + 1, so there is no Zheng verdict.
    let t = table(quadratic(2), &[R::La(vec![q(3), q(2)]), R::La(vec![q(17), q(12)])]);
    assert_eq!(t.symbols().len(), 2);
    assert!(t.roots().is_none());
    // The truth: (3 + 2√2)² = 17 + 12√2, so s₂ = 2·s₁.
    let c = &mut ctx();
    let k = t.exponent_field().top();
    let a = k.native(c, &[q(3), q(2)]).unwrap();
    assert_eq!(k.mul(c, &a, &a).unwrap(), k.native(c, &[q(17), q(12)]).unwrap());
    // s₂/s₁ is not formally rational, and "not an integer" and "not rational" stay assumed.
    let s = ratio(&t, &[(1, &[(1, 1)])], &[(1, &[(0, 1)])]);
    assert_eq!(formal_rational(c, &t, None, &s).unwrap(), None);
    assert_eq!(not_rational(&t, &s), Status::Assumed);
    assert_eq!(not_integer(&t, &s), Status::Assumed);
    let (s1, s2) = (element(&t, &[(1, &[(0, 1)])]), element(&t, &[(1, &[(1, 1)])]));
    assert_eq!(independent(&t, &[s1, s2]), Status::Assumed);
    assert_eq!(algebraic(&t, &[0, 1]), Status::Assumed);
    // No forged certificate is accepted.
    let Subject::Value(v) = &s else { unreachable!() };
    let (n, d) = parts(c, &t, v).unwrap();
    let witness = witness_of(&pair(2, &n, &d), 2);
    let check = |l: Linear| verify_not_rational(&mut replay(), &t, None, &s, &Status::Proved(Irrational::Ratio(l)));
    let with_basis = |basis| Linear::Baker {
        basis,
        witness: witness.clone(),
    };
    rejects(
        check(with_basis(LogBasis::CoprimeBase)),
        "linear: a symbol outside the basis",
    );
    rejects(check(with_basis(LogBasis::Zheng)), "linear: Zheng's verdict");
    let grouped = |theorem| Linear::Group {
        symbols: vec![0, 1],
        independence: Independence { theorem },
        witness: witness.clone(),
    };
    rejects(
        check(grouped(Theorem::LindemannWeierstrass)),
        "independence: a Lindemann-Weierstrass group of exponentials",
    );
    rejects(
        check(grouped(Theorem::HermiteLindemann)),
        "independence: one symbol, transcendental by the theorem",
    );
    // In a record, "s₂/s₁ is not an integer" makes the negative answer "undecided", naming it; an answer states no
    // proviso for it.
    let mut r = Conditions::new();
    let i = r.add_not_integer(c, &t, None, ConditionKind::PoleBound, s).unwrap();
    assert_eq!(r.negative_answer(), NegativeAnswer::Undecided(vec![&r.conditions()[i]]));
    assert!(r.provisos().is_empty());
    r.verify(&mut replay(), &t, None).unwrap();
}

#[test]
fn review_fixtures_f3_and_f4_stay_assumed() {
    // F3: log(2 + √3) + log(2 − √3) = log 1 = 0. The arguments are roots of x² − 4x + 1, whose roots' product is 1,
    // so Zheng's lattice is Z·(1, 1): no verdict for both.
    let t = table(quadratic(3), &[R::La(vec![q(2), q(1)]), R::La(vec![q(2), q(-1)])]);
    assert!(t.roots().is_none());
    let sum = element(&t, &[(1, &[(0, 1)]), (1, &[(1, 1)])]);
    assert_eq!(certify(&mut ctx(), &t, &sum).unwrap().numerator, Verdict::Assumed);
    let values = [element(&t, &[(1, &[(0, 1)])]), element(&t, &[(1, &[(1, 1)])])];
    assert_eq!(independent(&t, &values), Status::Assumed);
    let c = &mut ctx();
    let forged = Status::Proved(Linear::Baker {
        basis: LogBasis::Zheng,
        witness: witness_of(&fractions(c, &t, &values).unwrap(), 2),
    });
    rejects(
        verify_independent(&mut replay(), &t, &values, &forged),
        "linear: Zheng's verdict",
    );
    // F4: log(2 + √2) + log(2 − √2) − log 2 = 0. Zheng proves the two algebraic logarithms independent, but not
    // together with the coprime base's log 2.
    let u = table(
        quadratic(2),
        &[R::L(2, 1), R::La(vec![q(2), q(1)]), R::La(vec![q(2), q(-1)])],
    );
    assert!(u.roots().is_some());
    let zero = element(&u, &[(1, &[(1, 1)]), (1, &[(2, 1)]), (-1, &[(0, 1)])]);
    assert_eq!(certify(&mut ctx(), &u, &zero).unwrap().numerator, Verdict::Assumed);
    let (log2, plus, minus) = (
        element(&u, &[(1, &[(0, 1)])]),
        element(&u, &[(1, &[(1, 1)])]),
        element(&u, &[(1, &[(2, 1)])]),
    );
    let three = [plus.clone(), minus.clone(), log2.clone()];
    assert_eq!(independent(&u, &three), Status::Assumed);
    let sum = element(&u, &[(1, &[(1, 1)]), (1, &[(2, 1)])]);
    assert_eq!(independent(&u, &[sum, log2]), Status::Assumed);
    // The two algebraic logarithms alone: Zheng's basis.
    assert_eq!(baker(&independent(&u, &[plus, minus])), Some(LogBasis::Zheng));
    let witness = witness_of(&fractions(c, &u, &three).unwrap(), 3);
    for (basis, reason) in [
        (
            LogBasis::CoprimeBase,
            "linear: a symbol outside the basis (the coprime base's logarithms and pi)",
        ),
        (
            LogBasis::Zheng,
            "linear: a symbol outside the basis (Zheng's roots alone)",
        ),
    ] {
        let forged = Status::Proved(Linear::Baker {
            basis,
            witness: witness.clone(),
        });
        rejects(verify_independent(&mut replay(), &u, &three, &forged), reason);
    }
}

#[test]
fn linear_independence() {
    // 1, log 2, log 3, π: Baker on the coprime base with π.
    let t = table(rationals(), &[R::L(2, 1), R::L(3, 1), R::Pi, R::L(6, 1)]);
    let one = element(&t, &[(1, &[])]);
    let (log2, log3, pi, log6) = (
        element(&t, &[(1, &[(0, 1)])]),
        element(&t, &[(1, &[(1, 1)])]),
        element(&t, &[(1, &[(2, 1)])]),
        element(&t, &[(1, &[(3, 1)])]),
    );
    let four = [one.clone(), log2.clone(), log3.clone(), pi];
    assert_eq!(baker(&independent(&t, &four)), Some(LogBasis::CoprimeBase));
    // log 2, log 3, log 6 = log 2 + log 3: formally dependent, refused; never proved.
    let dependent = [log2.clone(), log3.clone(), log6];
    let e = certify_independent(&mut ctx(), &t, &dependent).unwrap_err();
    assert_eq!(e.code, Code::InvalidInput);
    assert!(e.reason.contains("formally dependent"), "{e}");
    let two = independent(&t, &[log2.clone(), log3.clone()]);
    rejects(
        verify_independent(&mut replay(), &t, &dependent, &two),
        "rank witness dimensions",
    );
    // (log 2, (log 2)²): polynomials in one transcendental symbol; log 2·log 3 with 1: assumed.
    let square = element(&t, &[(1, &[(0, 2)])]);
    assert_eq!(
        group(&independent(&t, &[log2, square])),
        Some(Theorem::HermiteLindemann)
    );
    let product = element(&t, &[(1, &[(0, 1), (1, 1)])]);
    assert_eq!(independent(&t, &[product, one]), Status::Assumed);
    // 1, e^{1/2}, e^{√2}, e^{1/2 + √2}, e^{−1/2} in Q(√2): Lindemann–Weierstrass, denominators included.
    let u = table(quadratic(2), &[R::E(vec![frac(1, 2), q(0)]), R::E(vec![q(0), q(1)])]);
    let f = u.constants().symbolic().unwrap().clone();
    let half = element(&u, &[(1, &[(0, 1)])]);
    let inverse = Value::Symbolic(f.inverse(&mut ctx(), half.symbolic().unwrap()).unwrap());
    let values = [
        element(&u, &[(1, &[])]),
        half,
        element(&u, &[(1, &[(1, 1)])]),
        element(&u, &[(1, &[(0, 1), (1, 1)])]),
        inverse,
    ];
    assert_eq!(group(&independent(&u, &values)), Some(Theorem::LindemannWeierstrass));
    // π, π² + e^{π√2}, e^{π√2}: Nesterenko.
    let v = table(rationals(), &[R::Pi, R::EPi(2)]);
    let values = [
        element(&v, &[(1, &[(0, 1)])]),
        element(&v, &[(1, &[(0, 2)]), (1, &[(1, 1)])]),
        element(&v, &[(1, &[(1, 1)])]),
    ];
    assert_eq!(group(&independent(&v, &values)), Some(Theorem::Nesterenko));
    // Refused: no value, a zero value. With no symbol, one nonzero rational is independent and two are not.
    let c = &mut ctx();
    assert_eq!(certify_independent(c, &t, &[]).unwrap_err().code, Code::InvalidInput);
    let zero = element(&t, &[]);
    assert_eq!(
        certify_independent(c, &t, &[zero]).unwrap_err().code,
        Code::InvalidInput
    );
    let mut r = ConstantTable::rational();
    r.add(c, Constant::Log(q(1)), "log 1").unwrap();
    assert_eq!(
        baker(&independent(&r, &[Value::Rational(q(2))])),
        Some(LogBasis::CoprimeBase)
    );
    let pair = [Value::Rational(q(2)), Value::Rational(q(3))];
    assert_eq!(certify_independent(c, &r, &pair).unwrap_err().code, Code::InvalidInput);
}

#[test]
fn tampered_certificates_are_rejected() {
    let t = table(
        rationals(),
        &[R::L(2, 1), R::L(3, 1), R::E(vec![frac(1, 2)]), R::L(4, 1)],
    );
    let (log2_symbol, exp_symbol) = (at(&t, 0), at(&t, 2));
    let s = ratio(&t, &[(1, &[(0, 1)])], &[(1, &[(1, 1)])]);
    let claim = not_rational(&t, &s);
    let check_r = |s: &Subject, c: Status<Irrational>| verify_not_rational(&mut replay(), &t, None, s, &c);
    let check_i = |s: &Subject, c: Status<NonInteger>| verify_not_integer(&mut replay(), &t, None, s, &c);
    // Wrong type: a number of K, or a fraction, claimed for log 2/log 3.
    rejects(
        check_r(&s, Status::Proved(Irrational::Number)),
        "irrational: a non-rational number of K",
    );
    rejects(
        check_i(&s, Status::Proved(NonInteger::Fraction)),
        "integer: a rational that is not an integer",
    );
    // A proportional pair: log 2/log 3's certificate replayed on log 4/log 2 = 2.
    let two = ratio(&t, &[(1, &[(3, 1)])], &[(1, &[(0, 1)])]);
    rejects(check_r(&two, claim.clone()), "rank witness dimensions");
    let Status::Proved(irrational) = &claim else {
        panic!("a proved claim");
    };
    let as_integer = Status::Proved(NonInteger::Irrational(irrational.clone()));
    rejects(check_i(&two, as_integer), "rank witness dimensions");
    // A changed coefficient: (log 2, log 3)'s certificate on (log 2, log 3 + log 2); a changed inverse entry.
    let (log2, log3) = (element(&t, &[(1, &[(0, 1)])]), element(&t, &[(1, &[(1, 1)])]));
    let both = [log2.clone(), log3];
    let proved = independent(&t, &both);
    let shifted = [log2.clone(), element(&t, &[(1, &[(1, 1)]), (1, &[(0, 1)])])];
    rejects(
        verify_independent(&mut replay(), &t, &shifted, &proved),
        "rank witness inverse",
    );
    let mut bad = proved.clone();
    if let Status::Proved(Linear::Baker { witness, .. }) = &mut bad {
        witness.inverse[0][0] = q(2);
    }
    rejects(
        verify_independent(&mut replay(), &t, &both, &bad),
        "rank witness inverse",
    );
    // A symbol outside the basis: e^{1/2} under the coprime base; a constant-term "basis".
    let exp = [log2, element(&t, &[(1, &[(2, 1)])])];
    rejects(
        verify_independent(&mut replay(), &t, &exp, &proved),
        "linear: a symbol outside the basis (the coprime base's logarithms and pi)",
    );
    let Status::Proved(Linear::Baker { witness, .. }) = &proved else {
        panic!("a Baker certificate");
    };
    let constant = Status::Proved(Linear::Baker {
        basis: LogBasis::ConstantTerm,
        witness: witness.clone(),
    });
    rejects(
        verify_independent(&mut replay(), &t, &both, &constant),
        "linear: not a basis",
    );
    // A group that leaves a symbol out, one out of order, and a theorem that is not one of independence.
    let grouped = |symbols: Vec<usize>, theorem| {
        Status::Proved(Linear::Group {
            symbols,
            independence: Independence { theorem },
            witness: witness.clone(),
        })
    };
    let check = |c: Status<Linear>| verify_independent(&mut replay(), &t, &both, &c);
    rejects(
        check(grouped(vec![0], Theorem::HermiteLindemann)),
        "linear: a symbol outside the group",
    );
    rejects(
        check(grouped(vec![1, 0], Theorem::LindemannWeierstrass)),
        "independence: symbol indices",
    );
    rejects(
        check(grouped(vec![0, 1], Theorem::Baker)),
        "independence: an algebraic-independence theorem",
    );
    // Algebraic independence: the wrong theorem for one symbol, Lindemann–Weierstrass on logarithms, Nesterenko on a
    // logarithm with an exponential, an empty set.
    let check = |symbols: &[usize], theorem| verify_algebraically_independent(&mut replay(), &t, symbols, &by(theorem));
    rejects(
        check(&[log2_symbol], Theorem::Lindemann),
        "independence: one symbol, transcendental by the theorem",
    );
    rejects(
        check(&[0, 1], Theorem::LindemannWeierstrass),
        "independence: a Lindemann-Weierstrass group",
    );
    rejects(
        check(&sorted(vec![log2_symbol, exp_symbol]), Theorem::Nesterenko),
        "independence: Nesterenko's pi with one e^(pi*sqrt(g))",
    );
    rejects(
        check(&[], Theorem::LindemannWeierstrass),
        "independence: symbols increasing",
    );
    // A ratio certificate claimed for a number of K.
    let k = table(quadratic(2), &[R::L(2, 1), R::L(3, 1)]);
    let root = Subject::Number(k.exponent_field().top().native(&mut ctx(), &[q(0), q(1)]).unwrap());
    rejects(
        verify_not_rational(&mut replay(), &k, None, &root, &claim),
        "irrational: a ratio in Q(c)",
    );
}

#[test]
fn certification_needs_producers_and_verification_does_not() {
    let t = table(rationals(), &[R::L(2, 1), R::L(3, 1)]);
    let s = ratio(&t, &[(1, &[(0, 1)])], &[(1, &[(1, 1)])]);
    let values = [element(&t, &[(1, &[(0, 1)])]), element(&t, &[(1, &[(1, 1)])])];
    let r = &mut replay();
    for e in [
        certify_not_rational(r, &t, None, &s).map(|_| ()).unwrap_err(),
        certify_not_integer(r, &t, None, &s).map(|_| ()).unwrap_err(),
        certify_independent(r, &t, &values).map(|_| ()).unwrap_err(),
        certify_algebraically_independent(r, &t, &[0]).map(|_| ()).unwrap_err(),
    ] {
        assert!(e.reason.contains("producer constant_obligations"), "{e}");
    }
    // formal_rational is not a producer.
    assert_eq!(formal_rational(r, &t, None, &s).unwrap(), None);
    let claim = certify_independent(&mut ctx(), &t, &values).unwrap();
    verify_independent(r, &t, &values, &claim).unwrap();
    // An assumed claim needs no certificate, but its subject is still checked against the table.
    let u = table(rationals(), &[R::Pi]);
    assert!(verify_independent(r, &u, &values, &Status::Assumed).is_err());
    assert!(verify_not_rational(r, &u, None, &s, &Status::Assumed).is_err());
}
