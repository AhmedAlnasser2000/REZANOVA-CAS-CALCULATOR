// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use alloc::vec;

use super::algebraic::{
    Through, certify_algebraic, certify_discriminant, minimal_polynomial, verify_algebraic, verify_discriminant,
};
use super::*;
use crate::algebraic::{Alg, AlgebraicTower};
use crate::constant_symbols::{Constant, Constants, NEGATIVE_LOGARITHM, UNSIGNED_LOGARITHM};
use crate::execution::Limits;
use crate::field::{Field, IntegralDomain, RationalField, Ring};
use crate::tower::Element;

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

/// Q(t) with t a root of the monic relation whose lower coefficients are `lower` (lowest first).
fn number_field(lower: &[Rational]) -> AlgebraicTower<RationalField> {
    let c = &mut ctx();
    let mut t = rationals();
    let relation = {
        let r = t.ring(0, "t").unwrap();
        let mut cs: Vec<Alg<Rational>> = lower.iter().cloned().map(Alg::Base).collect();
        cs.push(Alg::Base(q(1)));
        r.make(c, cs).unwrap()
    };
    t.extend(c, "t", relation).unwrap();
    t
}

/// Q(√d).
fn quadratic(d: i64) -> AlgebraicTower<RationalField> {
    number_field(&[q(-d), q(0)])
}

/// Q(θ), θ = √2 + √3: θ⁴ − 10θ² + 1 = 0, √2 = (θ³ − 9θ)/2, √3 = (11θ − θ³)/2.
fn quartic() -> AlgebraicTower<RationalField> {
    number_field(&[q(1), q(0), q(-10), q(0)])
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

fn constant(c: &mut Ctx, t: &ConstantTable, r: &R) -> Constant {
    let native = |c: &mut Ctx, v: &[Rational]| t.exponent_field().top().native(c, v).unwrap();
    match r {
        R::E(v) => Constant::Exp(native(c, v)),
        R::EPi(d) => Constant::ExpPi(BigInt::from(*d)),
        R::L(n, d) => Constant::Log(frac(*n, *d)),
        R::La(v) => Constant::LogAlgebraic(native(c, v)),
        R::Pi => Constant::Pi,
    }
}

/// A checked table of these requests.
fn table(field: AlgebraicTower<RationalField>, requests: &[R]) -> ConstantTable {
    let c = &mut ctx();
    let mut t = ConstantTable::new(field);
    for r in requests {
        let k = constant(c, &t, r);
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

/// n/d.
fn ratio(t: &ConstantTable, n: &[T<'_>], d: &[T<'_>]) -> Value {
    let c = &mut ctx();
    let f = t.constants().symbolic().unwrap().clone();
    let (n, d) = (value(t, n), value(t, d));
    Value::Symbolic(f.exact_divide(c, &n, &d).unwrap())
}

/// Certifies x, checks the claim with producers refused, and returns it.
fn claim(t: &ConstantTable, x: &Value) -> Nonzero {
    let n = certify(&mut ctx(), t, x).unwrap();
    verify(&mut replay(), t, x, &n).unwrap();
    n
}

/// The numerator's verdict (the denominator a nonzero rational).
fn numerator(t: &ConstantTable, x: &Value) -> Verdict {
    let n = claim(t, x);
    assert_eq!(n.denominator, Verdict::Proved(Certificate::Rational));
    n.numerator
}

/// Checks x against a numerator certificate, with producers refused.
fn check_with(t: &ConstantTable, x: &Value, c: Certificate) -> Res<()> {
    let claim = Nonzero {
        numerator: Verdict::Proved(c),
        denominator: Verdict::Proved(Certificate::Rational),
    };
    verify(&mut replay(), t, x, &claim)
}

/// Fails unless the check failed for `reason`.
fn rejects(result: Res<()>, reason: &str) {
    let e = result.unwrap_err();
    assert_eq!(e.code, Code::VerificationFailed, "{e}");
    assert!(e.reason.contains(reason), "{e}");
}

fn at(t: &ConstantTable, kind: &Kind) -> usize {
    t.symbols().iter().position(|s| s == kind).unwrap()
}

fn proved(c: Certificate) -> Verdict {
    Verdict::Proved(c)
}

fn group(theorem: Theorem, mut symbols: Vec<usize>) -> Certificate {
    symbols.sort();
    Certificate::Group { theorem, symbols }
}

#[test]
fn rationals_and_a_table_without_symbols() {
    let c = &mut ctx();
    let mut t = ConstantTable::rational();
    t.add(c, Constant::Log(q(1)), "log 1").unwrap();
    let zero = t.rational_value(c, &q(0)).unwrap();
    t.add(c, Constant::Exp(zero), "e^0").unwrap();
    t.verify(&mut replay()).unwrap();
    assert_eq!(t.constants(), Constants::Rational);
    assert_eq!(t.value(c, 0).unwrap(), Value::Rational(q(0)));
    assert_eq!(t.value(c, 1).unwrap(), Value::Rational(q(1)));
    assert!(t.constants().symbolic().is_err());
    // Tier 1 at k = 0.
    let x = Value::Rational(frac(-3, 2));
    let n = claim(&t, &x);
    assert!(n.proved() && n.numerator == proved(Certificate::Rational));
    let e = certify(c, &t, &Value::Rational(q(0))).unwrap_err();
    assert_eq!(e.code, Code::InvalidInput);
    // A symbol arrives: the trivial requests become elements of Q(c₁).
    t.add(c, Constant::Log(q(2)), "log 2").unwrap();
    let f = t.constants().symbolic().unwrap().clone();
    assert_eq!(t.value(c, 0).unwrap(), Value::Symbolic(f.zero()));
    assert_eq!(t.value(c, 1).unwrap(), Value::Symbolic(f.one()));
    let five = f.of_integer(c, &BigInt::from(5)).unwrap();
    assert_eq!(Value::Rational(q(5)).in_field(c, &f).unwrap(), five);
    // Tier 1 does not prove log 2 + 1 (tier 3 does).
    let x = element(&t, &[(1, &[(2, 1)]), (1, &[])]);
    assert!(matches!(
        numerator(&t, &x),
        Verdict::Proved(Certificate::Transcendental { .. })
    ));
    rejects(check_with(&t, &x, Certificate::Rational), "tier 1: a nonzero rational");
    let x = element(&t, &[(7, &[])]);
    assert_eq!(numerator(&t, &x), proved(Certificate::Rational));
}

#[test]
fn a_logarithm_needs_an_exactly_positive_argument() {
    let c = &mut ctx();
    let mut t = ConstantTable::new(quadratic(2));
    let beta =
        |c: &mut Ctx, t: &ConstantTable, a: i64, b: i64| t.exponent_field().top().native(c, &[q(a), q(b)]).unwrap();
    // 2 + √2 > 0 in both embeddings; 1 + √2 is not (1 − √2 < 0); −2 − √2 < 0 in both.
    let (two_plus, one_plus, negative) = (beta(c, &t, 2, 1), beta(c, &t, 1, 1), beta(c, &t, -2, -1));
    assert_eq!(t.real_signs(c, &[q(2), q(1)]).unwrap(), Some(vec![1, 1]));
    assert_eq!(t.real_signs(c, &[q(1), q(1)]).unwrap(), Some(vec![1, -1]));
    let e = t.add(c, Constant::LogAlgebraic(one_plus), "log(1+sqrt2)").unwrap_err();
    assert_eq!((e.code, e.reason.as_str()), (Code::Unsupported, UNSIGNED_LOGARITHM));
    assert!(e.reason.contains("G7"));
    let e = t.add(c, Constant::LogAlgebraic(negative), "log(-2-sqrt2)").unwrap_err();
    assert_eq!((e.code, e.reason.as_str()), (Code::Unsupported, NEGATIVE_LOGARITHM));
    t.add(c, Constant::LogAlgebraic(two_plus), "log(2+sqrt2)").unwrap();
    t.verify(&mut replay()).unwrap();
    assert_eq!(t.requests().len(), 1);
    // Q(i) and a quartic field: the sign is not decided without numerics.
    let mut u = ConstantTable::new(number_field(&[q(1), q(0)]));
    let one_plus_i = beta(c, &u, 1, 1);
    let e = u.add(c, Constant::LogAlgebraic(one_plus_i), "log(1+i)").unwrap_err();
    assert_eq!(e.reason, UNSIGNED_LOGARITHM);
    let mut u = ConstantTable::new(quartic());
    let theta = u.exponent_field().top().native(c, &[q(0), q(1), q(0), q(0)]).unwrap();
    let e = u.add(c, Constant::LogAlgebraic(theta), "log(sqrt2+sqrt3)").unwrap_err();
    assert_eq!(e.reason, UNSIGNED_LOGARITHM);
    // A rational of the field is a logarithm of a rational, its sign exact.
    let four = u.rational_value(c, &q(4)).unwrap();
    u.add(c, Constant::LogAlgebraic(four), "log 4").unwrap();
    assert_eq!(u.symbols(), &[Kind::Log(BigInt::from(2))]);
}

#[test]
fn monomials() {
    let t = table(rationals(), &[R::L(2, 1), R::L(3, 1), R::E(vec![q(-1)])]);
    // 3·(log 2)²/log 3: two monomials.
    let x = ratio(&t, &[(3, &[(0, 2)])], &[(1, &[(1, 1)])]);
    let n = claim(&t, &x);
    assert_eq!(n.numerator, proved(Certificate::Monomial));
    assert_eq!(n.denominator, proved(Certificate::Monomial));
    // e^{−1}·log 2 = log 2 / e: a Laurent monomial, numerator and denominator.
    let x = element(&t, &[(1, &[(2, 1), (0, 1)])]);
    let n = claim(&t, &x);
    assert!(n.proved() && n.denominator == proved(Certificate::Monomial));
    // Not log 2 + log 3: two terms.
    let x = element(&t, &[(1, &[(0, 1)]), (1, &[(1, 1)])]);
    assert_eq!(
        numerator(&t, &x),
        proved(Certificate::Baker {
            basis: LogBasis::CoprimeBase
        })
    );
    rejects(check_with(&t, &x, Certificate::Monomial), "tier 2: one term");
}

#[test]
fn one_transcendental_symbol() {
    let t = table(
        rationals(),
        &[R::L(2, 1), R::Pi, R::EPi(2), R::E(vec![q(1)]), R::L(3, 1)],
    );
    let one = |symbol: usize, theorem| Certificate::Transcendental { symbol, theorem };
    let (log2, pi, epi, e) = (
        at(&t, &Kind::Log(BigInt::from(2))),
        at(&t, &Kind::Pi),
        at(&t, &Kind::ExpPi(BigInt::from(2))),
        at(&t, &Kind::Exp(vec![q(1)])),
    );
    // (log 2)³ − 5, π² − 10, e^{π√2} − 23, e − 3.
    let x = element(&t, &[(1, &[(0, 3)]), (-5, &[])]);
    assert_eq!(numerator(&t, &x), proved(one(log2, Theorem::HermiteLindemann)));
    let y = element(&t, &[(1, &[(1, 2)]), (-10, &[])]);
    assert_eq!(numerator(&t, &y), proved(one(pi, Theorem::Lindemann)));
    let z = element(&t, &[(1, &[(2, 1)]), (-23, &[])]);
    assert_eq!(numerator(&t, &z), proved(one(epi, Theorem::GelfondSchneider)));
    let w = element(&t, &[(1, &[(3, 1)]), (-3, &[])]);
    assert_eq!(numerator(&t, &w), proved(one(e, Theorem::HermiteLindemann)));
    // Not (log 2)³ − log 3: two symbols, mixed signs.
    let v = element(&t, &[(1, &[(0, 3)]), (-1, &[(4, 1)])]);
    assert_eq!(numerator(&t, &v), Verdict::Assumed);
    rejects(
        check_with(&t, &v, one(log2, Theorem::HermiteLindemann)),
        "tier 3: a polynomial in its one symbol",
    );
    rejects(
        check_with(&t, &x, one(log2, Theorem::Lindemann)),
        "tier 3: the symbol's transcendence theorem",
    );
    rejects(
        check_with(&t, &x, one(pi, Theorem::Lindemann)),
        "tier 3: a polynomial in its one symbol",
    );
}

#[test]
fn linear_forms_in_logarithms() {
    let t = table(rationals(), &[R::L(2, 1), R::L(3, 1), R::L(5, 1), R::Pi]);
    let coprime = proved(Certificate::Baker {
        basis: LogBasis::CoprimeBase,
    });
    // 3·log 2 − 2·log 3 + 1, log 2 − log 3, log 2 − π.
    let x = element(&t, &[(3, &[(0, 1)]), (-2, &[(1, 1)]), (1, &[])]);
    assert_eq!(numerator(&t, &x), coprime);
    let y = element(&t, &[(1, &[(0, 1)]), (-1, &[(1, 1)])]);
    assert_eq!(numerator(&t, &y), coprime);
    let z = element(&t, &[(1, &[(0, 1)]), (-1, &[(3, 1)])]);
    assert_eq!(numerator(&t, &z), coprime);
    // Not (log 2)² − log 3·log 5.
    let w = element(&t, &[(1, &[(0, 2)]), (-1, &[(1, 1), (2, 1)])]);
    assert_eq!(numerator(&t, &w), Verdict::Assumed);
    rejects(
        check_with(
            &t,
            &w,
            Certificate::Baker {
                basis: LogBasis::CoprimeBase,
            },
        ),
        "tier 4: a linear form",
    );
    // log(2 + √2) − 2·log(2 − √2): Zheng's verdict.
    let u = table(quadratic(2), &[R::La(vec![q(2), q(1)]), R::La(vec![q(2), q(-1)])]);
    assert!(u.roots().is_some());
    let x = element(&u, &[(1, &[(0, 1)]), (-2, &[(1, 1)])]);
    assert_eq!(numerator(&u, &x), proved(Certificate::Baker { basis: LogBasis::Zheng }));
    // 1 + log 2 − log(2 + √2): a nonzero constant term (Thm 2.2), with no independence known.
    let u = table(quadratic(2), &[R::L(2, 1), R::La(vec![q(2), q(1)])]);
    let x = element(&u, &[(1, &[]), (1, &[(0, 1)]), (-1, &[(1, 1)])]);
    assert_eq!(
        numerator(&u, &x),
        proved(Certificate::Baker {
            basis: LogBasis::ConstantTerm
        })
    );
    rejects(
        check_with(
            &u,
            &x,
            Certificate::Baker {
                basis: LogBasis::CoprimeBase,
            },
        ),
        "tier 4: logarithms of the coprime base, and pi",
    );
    rejects(
        check_with(&u, &x, Certificate::Baker { basis: LogBasis::Zheng }),
        "tier 4: algebraic logarithms under Zheng's verdict",
    );
    // log(2 + √2) + log(2 − √2) − log 2 is truly 0 ((2 + √2)(2 − √2) = 2), though formally not: never proved.
    let u = table(
        quadratic(2),
        &[R::L(2, 1), R::La(vec![q(2), q(1)]), R::La(vec![q(2), q(-1)])],
    );
    let zero = element(&u, &[(1, &[(1, 1)]), (1, &[(2, 1)]), (-1, &[(0, 1)])]);
    assert_eq!(numerator(&u, &zero), Verdict::Assumed);
    for basis in [LogBasis::CoprimeBase, LogBasis::Zheng, LogBasis::ConstantTerm] {
        assert!(check_with(&u, &zero, Certificate::Baker { basis }).is_err());
    }
}

#[test]
fn algebraically_independent_groups() {
    // e^{√2} + e^{√3} − 7 in Q(√2 + √3).
    let root2 = vec![q(0), frac(-9, 2), q(0), frac(1, 2)];
    let root3 = vec![q(0), frac(11, 2), q(0), frac(-1, 2)];
    let t = table(quartic(), &[R::E(root2), R::E(root3)]);
    assert_eq!(t.symbols().len(), 2);
    let x = element(&t, &[(1, &[(0, 1)]), (1, &[(1, 1)]), (-7, &[])]);
    let n = claim(&t, &x);
    assert_eq!(n.numerator, proved(group(Theorem::LindemannWeierstrass, vec![0, 1])));
    assert!(n.proved());
    // e^{√2}·e − 7 in Q(√2).
    let u = table(quadratic(2), &[R::E(vec![q(0), q(1)]), R::E(vec![q(1), q(0)])]);
    let x = element(&u, &[(1, &[(0, 1), (1, 1)]), (-7, &[])]);
    assert_eq!(
        numerator(&u, &x),
        proved(group(Theorem::LindemannWeierstrass, vec![0, 1]))
    );
    rejects(
        check_with(&u, &x, group(Theorem::LindemannWeierstrass, vec![0])),
        "tier 5: a symbol outside the group",
    );
    // π² − e^{π√2}: Nesterenko.
    let v = table(rationals(), &[R::Pi, R::EPi(2), R::EPi(3), R::E(vec![q(1)])]);
    let (pi, two, three, e) = (
        at(&v, &Kind::Pi),
        at(&v, &Kind::ExpPi(BigInt::from(2))),
        at(&v, &Kind::ExpPi(BigInt::from(3))),
        at(&v, &Kind::Exp(vec![q(1)])),
    );
    let x = element(&v, &[(1, &[(0, 2)]), (-1, &[(1, 1)])]);
    assert_eq!(numerator(&v, &x), proved(group(Theorem::Nesterenko, vec![pi, two])));
    // Not π − e^{π√2} + e^{π√3} (two classes), nor e·π − 1 (an exponential with π).
    let y = element(&v, &[(1, &[(0, 1)]), (-1, &[(1, 1)]), (1, &[(2, 1)])]);
    assert_eq!(numerator(&v, &y), Verdict::Assumed);
    rejects(
        check_with(&v, &y, group(Theorem::Nesterenko, vec![pi, two, three])),
        "tier 5: Nesterenko's pi with one e^(pi*sqrt(g))",
    );
    let z = element(&v, &[(1, &[(3, 1), (0, 1)]), (-1, &[])]);
    assert_eq!(numerator(&v, &z), Verdict::Assumed);
    rejects(
        check_with(&v, &z, group(Theorem::LindemannWeierstrass, vec![e, pi])),
        "tier 5: a Lindemann-Weierstrass group of exponentials",
    );
}

#[test]
fn signs_across_kinds() {
    let t = table(rationals(), &[R::E(vec![q(1)]), R::Pi]);
    // e + π > 0, −e − π < 0.
    let x = element(&t, &[(1, &[(0, 1)]), (1, &[(1, 1)])]);
    assert_eq!(numerator(&t, &x), proved(Certificate::Sign { sign: 1 }));
    let y = element(&t, &[(-1, &[(0, 1)]), (-1, &[(1, 1)])]);
    assert_eq!(numerator(&t, &y), proved(Certificate::Sign { sign: -1 }));
    // Not e·π − 1, nor e − π: mixed signs.
    let z = element(&t, &[(1, &[(0, 1), (1, 1)]), (-1, &[])]);
    assert_eq!(numerator(&t, &z), Verdict::Assumed);
    let w = element(&t, &[(1, &[(0, 1)]), (-1, &[(1, 1)])]);
    assert_eq!(numerator(&t, &w), Verdict::Assumed);
    // A changed coefficient (e + π's certificate on e − π) and a wrong sign.
    rejects(
        check_with(&t, &w, Certificate::Sign { sign: 1 }),
        "tier 6: every term of the certificate's sign",
    );
    rejects(
        check_with(&t, &x, Certificate::Sign { sign: -1 }),
        "tier 6: every term of the certificate's sign",
    );
    // e^{1/2} + log 2 + 3 > 0.
    let u = table(rationals(), &[R::E(vec![frac(1, 2)]), R::L(2, 1)]);
    let x = element(&u, &[(1, &[(0, 1)]), (1, &[(1, 1)]), (3, &[])]);
    assert_eq!(numerator(&u, &x), proved(Certificate::Sign { sign: 1 }));
    // e − log((2 + √2)/4) > 0: 0 < (2 ± √2)/4 < 1, so the logarithm is negative in both embeddings.
    let v = table(
        quadratic(2),
        &[R::E(vec![q(1), q(0)]), R::La(vec![frac(1, 2), frac(1, 4)])],
    );
    let x = element(&v, &[(1, &[(0, 1)]), (-1, &[(1, 1)])]);
    assert_eq!(numerator(&v, &x), proved(Certificate::Sign { sign: 1 }));
    // log(2 + √2) has no sign the table can use (2 + √2 − 1 changes sign between the embeddings).
    let s = table(quadratic(2), &[R::E(vec![q(1), q(0)]), R::La(vec![q(2), q(1)])]);
    let x = element(&s, &[(1, &[(0, 1)]), (1, &[(1, 1)])]);
    assert_eq!(numerator(&s, &x), Verdict::Assumed);
    rejects(
        check_with(&s, &x, Certificate::Sign { sign: 1 }),
        "tier 6: every symbol of known sign",
    );
}

#[test]
fn denominators_are_certified_too() {
    let t = table(
        rationals(),
        &[R::E(vec![q(1)]), R::Pi, R::L(2, 1), R::L(3, 1), R::L(5, 1)],
    );
    // (e + π)/(log 2 − log 3), kept as −(e + π)/(log 3 − log 2) (the denominator's leading coefficient positive):
    // both parts proved.
    let x = ratio(
        &t,
        &[(1, &[(0, 1)]), (1, &[(1, 1)])],
        &[(1, &[(2, 1)]), (-1, &[(3, 1)])],
    );
    let n = claim(&t, &x);
    assert_eq!(n.numerator, proved(Certificate::Sign { sign: -1 }));
    assert_eq!(
        n.denominator,
        proved(Certificate::Baker {
            basis: LogBasis::CoprimeBase
        })
    );
    assert!(n.proved());
    // 1/((log 2)² − log 3·log 5): the numerator is proved, the denominator assumed.
    let y = ratio(&t, &[(1, &[])], &[(1, &[(2, 2)]), (-1, &[(3, 1), (4, 1)])]);
    let n = claim(&t, &y);
    assert_eq!(n.numerator, proved(Certificate::Rational));
    assert_eq!(n.denominator, Verdict::Assumed);
    assert!(!n.proved());
    // A denominator's certificate is checked like a numerator's.
    let bad = Nonzero {
        numerator: proved(Certificate::Sign { sign: -1 }),
        denominator: proved(Certificate::Monomial),
    };
    rejects(verify(&mut replay(), &t, &x, &bad), "tier 2: one term");
}

#[test]
fn certification_needs_producers_and_verification_does_not() {
    let t = table(rationals(), &[R::E(vec![q(1)]), R::Pi]);
    let x = element(&t, &[(1, &[(0, 1)]), (1, &[(1, 1)])]);
    let e = certify(&mut replay(), &t, &x).unwrap_err();
    assert!(e.reason.contains("producer constant_nonzero"), "{e}");
    let n = certify(&mut ctx(), &t, &x).unwrap();
    verify(&mut replay(), &t, &x, &n).unwrap();
    // A formal zero is refused, and a value of another arity.
    let zero = element(&t, &[]);
    assert_eq!(certify(&mut ctx(), &t, &zero).unwrap_err().code, Code::InvalidInput);
    let u = table(rationals(), &[R::Pi]);
    assert!(certify(&mut ctx(), &u, &x).is_err());
    assert!(verify(&mut replay(), &u, &x, &n).is_err());
}

#[test]
fn tampered_certificates_are_rejected() {
    let t = table(rationals(), &[R::E(vec![q(1)]), R::Pi, R::L(2, 1), R::L(3, 1)]);
    // Wrong tier: e + π is not a monomial, a rational, nor a linear form in logarithms.
    let x = element(&t, &[(1, &[(0, 1)]), (1, &[(1, 1)])]);
    rejects(check_with(&t, &x, Certificate::Monomial), "tier 2: one term");
    rejects(check_with(&t, &x, Certificate::Rational), "tier 1: a nonzero rational");
    rejects(
        check_with(
            &t,
            &x,
            Certificate::Baker {
                basis: LogBasis::ConstantTerm,
            },
        ),
        "tier 4: logarithms only",
    );
    // A changed coefficient: the constant term of 1 + log 2 − log 3 removed.
    let y = element(&t, &[(1, &[(2, 1)]), (-1, &[(3, 1)])]);
    rejects(
        check_with(
            &t,
            &y,
            Certificate::Baker {
                basis: LogBasis::ConstantTerm,
            },
        ),
        "tier 4: a nonzero constant term (Baker's Thm 2.2)",
    );
    // No Zheng certificate in this table.
    rejects(
        check_with(&t, &y, Certificate::Baker { basis: LogBasis::Zheng }),
        "tier 4: Zheng's verdict",
    );
    // A group theorem that is not one, and out-of-order indices.
    let raw = |theorem, symbols| Certificate::Group { theorem, symbols };
    rejects(
        check_with(&t, &x, raw(Theorem::Baker, vec![0, 1])),
        "tier 5: a group theorem",
    );
    rejects(
        check_with(&t, &x, raw(Theorem::LindemannWeierstrass, vec![1, 0])),
        "tier 5: group indices",
    );
    // A strict sign is 1 or −1; a symbol index outside the table.
    rejects(
        check_with(&t, &x, Certificate::Sign { sign: 0 }),
        "tier 6: a strict sign",
    );
    let far = Certificate::Transcendental {
        symbol: 9,
        theorem: Theorem::Lindemann,
    };
    rejects(check_with(&t, &x, far), "tier 3: a polynomial in its one symbol");
}

/// A tower over the table's Q(c) with one level from `relation` (lowest coefficient first).
fn tower(c: &mut Ctx, t: &ConstantTable, relation: &[Element]) -> AlgebraicTower<SymbolicConstants> {
    let f = t.constants().symbolic().unwrap().clone();
    let mut k = AlgebraicTower::new(f);
    let cs = relation.iter().cloned().map(Alg::Base).collect();
    let relation = k.ring(0, "y").unwrap().make(c, cs).unwrap();
    k.extend(c, "y", relation).unwrap();
    k
}

/// Certifies x ∈ Q(c)(α) and checks the claim with producers refused.
fn algebraic(t: &ConstantTable, k: &AlgebraicTower<SymbolicConstants>, x: &Alg<Element>) -> Through {
    let claim = certify_algebraic(&mut ctx(), t, k, x).unwrap();
    verify_algebraic(&mut replay(), t, k, x, &claim).unwrap();
    claim
}

#[test]
fn algebraic_constants_through_their_norm() {
    let c = &mut ctx();
    // Q(c₁)(√c₁), c₁ = log 2.
    let t = table(rationals(), &[R::L(2, 1)]);
    let f = t.constants().symbolic().unwrap().clone();
    let c1 = f.symbol(c, 0).unwrap();
    let minus = f.neg(c, &c1).unwrap();
    let k = tower(c, &t, &[minus, f.zero(), f.one()]);
    let field = k.top();
    let y = field.generator(c).unwrap();
    // 1 + √c₁: N = 1 − c₁, one transcendental symbol.
    let x = field.add(c, &field.one(), &y).unwrap();
    let claim = algebraic(&t, &k, &x);
    let one_minus = f.sub(c, &f.one(), &c1).unwrap();
    assert_eq!(claim.resultant.resultant, one_minus);
    assert!(claim.proved());
    assert!(matches!(
        claim.value.numerator,
        Verdict::Proved(Certificate::Transcendental { .. })
    ));
    // √c₁/(1 − c₁): N = −c₁/(1 − c₁)², and the coefficient's denominator 1 − c₁ is certified defined.
    let scale = f.inverse(c, &one_minus).unwrap();
    let scale = field.base(c, scale).unwrap();
    let x = field.mul(c, &y, &scale).unwrap();
    let claim = algebraic(&t, &k, &x);
    assert_eq!(claim.value.numerator, proved(Certificate::Monomial));
    assert!(matches!(
        claim.value.denominator,
        Verdict::Proved(Certificate::Transcendental { .. })
    ));
    assert_eq!(claim.defined.len(), 2);
    assert!(claim.proved());
    // The minimal polynomial y² − c₁: leading coefficient 1, discriminant through res(R, R′) = ±4c₁.
    let r = minimal_polynomial(c, &t, &k).unwrap();
    let d = certify_discriminant(c, &t, &r).unwrap();
    verify_discriminant(&mut replay(), &t, &r, &d).unwrap();
    assert_eq!(d.value.numerator, proved(Certificate::Monomial));
    // Tampered: the norm's value, the claim on another element, a missing verdict; a formal zero is refused.
    let mut bad = claim.clone();
    bad.resultant.resultant = f.one();
    assert!(verify_algebraic(&mut replay(), &t, &k, &x, &bad).is_err());
    let other = field.add(c, &field.one(), &y).unwrap();
    assert!(verify_algebraic(&mut replay(), &t, &k, &other, &claim).is_err());
    let mut bad = claim.clone();
    bad.defined.pop();
    rejects(
        verify_algebraic(&mut replay(), &t, &k, &x, &bad),
        "a definedness verdict per coefficient",
    );
    let zero = field.zero();
    assert_eq!(
        certify_algebraic(c, &t, &k, &zero).unwrap_err().code,
        Code::InvalidInput
    );
    assert!(certify_algebraic(&mut replay(), &t, &k, &x).is_err());
    // Q(c₁, c₂)(√(c₁c₂)), c₂ = log 3: N(√(c₁c₂) + c₂) = c₂² − c₁c₂, assumed.
    let t = table(rationals(), &[R::L(2, 1), R::L(3, 1)]);
    let f = t.constants().symbolic().unwrap().clone();
    let (c1, c2) = (f.symbol(c, 0).unwrap(), f.symbol(c, 1).unwrap());
    let product = f.mul(c, &c1, &c2).unwrap();
    let minus = f.neg(c, &product).unwrap();
    let k = tower(c, &t, &[minus, f.zero(), f.one()]);
    let field = k.top();
    let y = field.generator(c).unwrap();
    let shift = field.base(c, c2.clone()).unwrap();
    let x = field.add(c, &y, &shift).unwrap();
    let claim = algebraic(&t, &k, &x);
    assert_eq!(claim.value.numerator, Verdict::Assumed);
    assert!(!claim.proved());
    let square = f.mul(c, &c2, &c2).unwrap();
    assert_eq!(claim.resultant.resultant, f.sub(c, &square, &product).unwrap());
}
