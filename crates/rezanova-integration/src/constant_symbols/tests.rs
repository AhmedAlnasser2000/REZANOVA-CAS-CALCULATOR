// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use alloc::vec;

use super::provenance::{Claim, Theorem};
use super::*;
use crate::execution::Limits;
use crate::field::{Field, IntegralDomain};
use crate::multivariate::Term;
use crate::root_relations::Lattice;
use crate::zmv::{ZPoly, ZRing};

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

fn entries(e: &[(usize, i64)]) -> Vec<(usize, BigInt)> {
    e.iter().map(|&(j, v)| (j, BigInt::from(v))).collect()
}

fn mono(e: &[(usize, i64)]) -> NormalForm {
    NormalForm::Monomial(entries(e))
}

fn lin(e: &[(usize, i64)]) -> NormalForm {
    NormalForm::Linear(entries(e))
}

fn exp_kind(v: &[Rational]) -> Kind {
    Kind::Exp(v.to_vec())
}

/// e^r for a rational r.
fn exp(t: &ConstantTable, r: Rational) -> Constant {
    Constant::Exp(t.rational_value(&mut ctx(), &r).unwrap())
}

/// a + b·√d in the table's field Q(√d).
fn element(t: &ConstantTable, a: Rational, b: Rational) -> Alg<Rational> {
    t.exponent_field().top().native(&mut ctx(), &[a, b]).unwrap()
}

/// Q(√d).
fn quadratic(d: i64) -> AlgebraicTower<RationalField> {
    let c = &mut ctx();
    let mut t = AlgebraicTower::new(RationalField);
    let relation = {
        let r = t.ring(0, "t").unwrap();
        r.make(c, vec![Alg::Base(q(-d)), Alg::Base(q(0)), Alg::Base(q(1))])
            .unwrap()
    };
    t.extend(c, "t", relation).unwrap();
    t
}

/// Adds a request and checks everything with producers refused: the table, the substitution on the symbols, and
/// that the substitution carries every old request's value to its new value.
fn add(t: &mut ConstantTable, k: impl FnOnce(&ConstantTable) -> Constant) -> Added {
    let c = &mut ctx();
    let k = k(t);
    let old = t.clone();
    let added = t.add(c, k, "source").unwrap();
    let r = &mut replay();
    t.verify(r).unwrap();
    if let Some(s) = &added.substitution {
        verify_substitution(r, old.symbols(), t.symbols(), s).unwrap();
        for i in 0..old.requests().len() {
            let before = old.value(r, i).unwrap();
            let after = s.apply(r, before.symbolic().unwrap()).unwrap();
            assert_eq!(Value::Symbolic(after), t.value(r, i).unwrap(), "request {i}");
        }
    } else if !old.symbols().is_empty() {
        assert_eq!(old.symbols(), t.symbols());
    }
    added
}

#[test]
fn exponentials_of_rationals() {
    let mut t = ConstantTable::rational();
    add(&mut t, |t| exp(t, q(3)));
    add(&mut t, |t| exp(t, q(6)));
    assert_eq!(t.symbols(), &[exp_kind(&[q(3)])]);
    assert_eq!(t.form(1).unwrap(), &mono(&[(0, 2)]));
    let mut t = ConstantTable::rational();
    add(&mut t, |t| exp(t, frac(1, 2)));
    add(&mut t, |t| exp(t, frac(3, 2)));
    add(&mut t, |t| exp(t, q(0)));
    add(&mut t, |t| exp(t, q(-1)));
    assert_eq!(t.symbols(), &[exp_kind(&[frac(1, 2)])]);
    assert_eq!(t.form(1).unwrap(), &mono(&[(0, 3)]));
    assert_eq!(t.form(2).unwrap(), &mono(&[]));
    assert_eq!(t.form(3).unwrap(), &mono(&[(0, -2)]));
    let c = &mut ctx();
    let f = t.constants().symbolic().unwrap().clone();
    let e = f.symbol(c, 0).unwrap();
    let square = f.mul(c, &e, &e).unwrap();
    assert_eq!(t.value(c, 3).unwrap(), Value::Symbolic(f.inverse(c, &square).unwrap()));
}

#[test]
fn exponential_refinement_in_both_orders() {
    // e, then e^{1/2}: e = (e^{1/2})².
    let mut t = ConstantTable::rational();
    add(&mut t, |t| exp(t, q(1)));
    let a = add(&mut t, |t| exp(t, frac(1, 2)));
    let s = a.substitution.expect("refined");
    assert_eq!(s.images, vec![mono(&[(0, 2)])]);
    // e^{1/2}, then e: nothing changes.
    let mut u = ConstantTable::rational();
    add(&mut u, |u| exp(u, frac(1, 2)));
    assert_eq!(add(&mut u, |u| exp(u, q(1))).substitution, None);
    assert_eq!(t.symbols(), u.symbols());
    assert_eq!(t.form(0).unwrap(), u.form(1).unwrap());
}

#[test]
fn exponentials_in_a_number_field() {
    // e and e^{√2+1}: e^{√2+1} = e^{√2}·e, in either order.
    let mut t = ConstantTable::new(quadratic(2));
    add(&mut t, |t| exp(t, q(1)));
    let a = add(&mut t, |t| Constant::Exp(element(t, q(1), q(1))));
    assert_eq!(t.symbols(), &[exp_kind(&[q(1), q(0)]), exp_kind(&[q(0), q(1)])]);
    assert_eq!(t.form(1).unwrap(), &mono(&[(0, 1), (1, 1)]));
    assert_eq!(a.substitution.unwrap().images, vec![mono(&[(0, 1)])]);
    let mut u = ConstantTable::new(quadratic(2));
    add(&mut u, |u| Constant::Exp(element(u, q(1), q(1))));
    let a = add(&mut u, |u| exp(u, q(1)));
    assert_eq!(u.symbols(), t.symbols());
    assert_eq!(a.substitution.unwrap().images, vec![mono(&[(0, 1), (1, 1)])]);
    // With e^{(1+√2)/2}: e = (e^{(1+√2)/2})²·(e^{√2})^{−1}, a Laurent monomial.
    let a = add(&mut t, |t| Constant::Exp(element(t, frac(1, 2), frac(1, 2))));
    let s = a.substitution.unwrap();
    let half = exp_kind(&[frac(1, 2), frac(1, 2)]);
    let at = |k: &Kind| t.symbols().iter().position(|s| s == k).unwrap();
    let root = at(&exp_kind(&[q(0), q(1)]));
    let mut expected = entries(&[(at(&half), 2), (root, -1)]);
    expected.sort_by_key(|(j, _)| *j);
    assert_eq!(s.images[0], NormalForm::Monomial(expected));
    assert!(!t.provenance(0).unwrap().assumed);
    assert_eq!(t.independence(), Some(Theorem::LindemannWeierstrass));
}

#[test]
fn logarithms_of_rationals() {
    // log 6, then log 2: log 6 = log 2 + log 3.
    let mut t = ConstantTable::rational();
    add(&mut t, |_| Constant::Log(q(6)));
    assert_eq!(t.symbols(), &[Kind::Log(BigInt::from(6))]);
    let a = add(&mut t, |_| Constant::Log(q(2)));
    assert_eq!(t.symbols(), &[Kind::Log(BigInt::from(2)), Kind::Log(BigInt::from(3))]);
    assert_eq!(a.substitution.unwrap().images, vec![lin(&[(0, 1), (1, 1)])]);
    assert_eq!(t.sources(0), vec![0, 1]);
    assert_eq!(t.sources(1), vec![0]);
    // The other order ends with the same symbols and forms.
    let mut u = ConstantTable::rational();
    add(&mut u, |_| Constant::Log(q(2)));
    add(&mut u, |_| Constant::Log(q(6)));
    assert_eq!(u.symbols(), t.symbols());
    assert_eq!(u.form(1).unwrap(), t.form(0).unwrap());
    // log 4 = 2·log 2 and log(12/9) = 2·log 2 − log 3, alone; log 1 = 0.
    let mut t = ConstantTable::rational();
    add(&mut t, |_| Constant::Log(q(4)));
    assert_eq!(t.symbols(), &[Kind::Log(BigInt::from(2))]);
    assert_eq!(t.form(0).unwrap(), &lin(&[(0, 2)]));
    let mut t = ConstantTable::rational();
    add(&mut t, |_| Constant::Log(frac(12, 9)));
    assert_eq!(t.form(0).unwrap(), &lin(&[(0, 2), (1, -1)]));
    add(&mut t, |_| Constant::Log(q(1)));
    assert_eq!(t.form(1).unwrap(), &lin(&[]));
}

#[test]
fn a_logarithm_of_a_negative_constant_is_refused() {
    let c = &mut ctx();
    let mut t = ConstantTable::rational();
    add(&mut t, |_| Constant::Log(q(2)));
    let e = t.add(c, Constant::Log(q(-2)), "log(-2)").unwrap_err();
    assert_eq!(e.code, Code::Unsupported);
    assert!(e.reason.contains("decision 17") && e.reason.contains("region"));
    let negative = t.rational_value(c, &q(-3)).unwrap();
    let e = t.add(c, Constant::LogAlgebraic(negative), "log(-3)").unwrap_err();
    assert_eq!(e.code, Code::Unsupported);
    assert_eq!(
        t.add(c, Constant::Log(q(0)), "log 0").unwrap_err().code,
        Code::InvalidInput
    );
    let e = t.add(c, Constant::ExpPi(BigInt::ZERO), "1").unwrap_err();
    assert_eq!(e.code, Code::InvalidInput);
    assert_eq!(t.requests().len(), 1);
}

#[test]
fn pi_and_e_to_pi_sqrt_d() {
    let mut t = ConstantTable::rational();
    add(&mut t, |_| Constant::Pi);
    assert_eq!(t.independence(), Some(Theorem::Lindemann));
    assert_eq!(add(&mut t, |_| Constant::Pi).substitution, None);
    assert_eq!(t.symbols(), &[Kind::Pi]);
    // e^{π√8}, then e^{π√2}: e^{π√8} = (e^{π√2})²; e^{π√18} = (e^{π√2})³.
    add(&mut t, |_| Constant::ExpPi(BigInt::from(8)));
    let a = add(&mut t, |_| Constant::ExpPi(BigInt::from(2)));
    assert_eq!(a.substitution.unwrap().images, vec![lin(&[(0, 1)]), mono(&[(1, 2)])]);
    add(&mut t, |_| Constant::ExpPi(BigInt::from(18)));
    assert_eq!(t.form(4).unwrap(), &mono(&[(1, 3)]));
    // π with one e^{π√d}: Nesterenko.
    assert_eq!(t.independence(), Some(Theorem::Nesterenko));
    let p = t.provenance(1).unwrap();
    assert!(!p.assumed && p.proofs.iter().any(|x| x.theorem == Theorem::Nesterenko));
    // A second class: assumed.
    add(&mut t, |_| Constant::ExpPi(BigInt::from(3)));
    assert_eq!(t.symbols().len(), 3);
    assert_eq!(t.independence(), None);
    assert!(t.provenance(0).unwrap().assumed);
}

#[test]
fn provenance_names_the_theorems() {
    let mut t = ConstantTable::rational();
    add(&mut t, |_| Constant::Log(q(2)));
    assert_eq!(t.independence(), Some(Theorem::HermiteLindemann));
    add(&mut t, |_| Constant::Log(q(3)));
    let p = t.provenance(0).unwrap();
    assert!(p.assumed);
    let claims: Vec<(Claim, Theorem)> = p.proofs.iter().map(|x| (x.claim, x.theorem)).collect();
    assert_eq!(
        claims,
        vec![
            (Claim::Transcendental, Theorem::HermiteLindemann),
            (Claim::RationallyIndependent, Theorem::CoprimeBase),
            (Claim::LinearlyIndependentOverAlgebraics, Theorem::Baker),
        ]
    );
    assert_eq!(p.proofs[2].group, vec![0, 1]);
    // e with log 2: assumed (open, a case of Schanuel's conjecture).
    let mut t = ConstantTable::rational();
    add(&mut t, |t| exp(t, q(1)));
    add(&mut t, |_| Constant::Log(q(2)));
    assert_eq!(t.independence(), None);
    assert!(t.provenance(0).unwrap().assumed);
}

#[test]
fn roots_of_one_polynomial_by_zheng() {
    // log(2 + √2) and log(2 − √2): roots of x² − 4x + 2, proved independent.
    let mut t = ConstantTable::new(quadratic(2));
    add(&mut t, |t| Constant::LogAlgebraic(element(t, q(2), q(1))));
    add(&mut t, |t| Constant::LogAlgebraic(element(t, q(2), q(-1))));
    assert!(t.roots().is_some());
    let p = t.provenance(1).unwrap();
    assert!(p.assumed, "two logarithms: algebraic independence is open");
    assert!(p.proofs.iter().any(|x| x.theorem == Theorem::Zheng));
    assert!(p.proofs.iter().any(|x| x.theorem == Theorem::Baker));
    // (3 ± √5)/2, roots of x² − 3x + 1 with product 1: one alone is proved, both get no verdict.
    let mut t = ConstantTable::new(quadratic(5));
    add(&mut t, |t| Constant::LogAlgebraic(element(t, frac(3, 2), frac(1, 2))));
    assert_eq!(t.roots().map(|z| z.lattice), Some(Lattice::Ones));
    add(&mut t, |t| Constant::LogAlgebraic(element(t, frac(3, 2), frac(-1, 2))));
    assert!(t.roots().is_none());
    assert_eq!(t.provenance(0).unwrap().proofs.len(), 1);
    // A rational element of the field is a logarithm of a rational.
    add(&mut t, |t| Constant::LogAlgebraic(element(t, q(4), q(0))));
    assert_eq!(t.symbols()[2], Kind::Log(BigInt::from(2)));
}

/// A seeded generator (xorshift64*).
struct Seeded(u64);

impl Seeded {
    fn below(&mut self, n: u64) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D) % n
    }
}

/// A random polynomial of Z[c]: one to three terms, exponents up to two, coefficients in ±1…±3.
fn random_poly(c: &mut Ctx, k: usize, rng: &mut Seeded) -> ZPoly {
    let terms = (0..1 + rng.below(3))
        .map(|_| {
            let a = 1 + rng.below(3) as i64;
            Term {
                powers: (0..k).map(|_| rng.below(3)).collect(),
                coefficient: BigInt::from(if rng.below(2) == 0 { a } else { -a }),
            }
        })
        .collect();
    ZRing::new(k).make(c, terms).unwrap()
}

fn random(c: &mut Ctx, f: &SymbolicConstants, rng: &mut Seeded) -> Element {
    let k = f.symbols();
    loop {
        let (n, d) = (random_poly(c, k, rng), random_poly(c, k, rng));
        if !d.is_zero() {
            return f.tower().make(c, k, n, d).unwrap();
        }
    }
}

#[test]
fn the_substitution_is_a_ring_homomorphism() {
    let mut old = ConstantTable::new(quadratic(2));
    add(&mut old, |old| exp(old, q(1)));
    add(&mut old, |_| Constant::Log(q(6)));
    add(&mut old, |_| Constant::Pi);
    add(&mut old, |old| Constant::Exp(element(old, q(0), q(1))));
    add(&mut old, |_| Constant::ExpPi(BigInt::from(8)));
    let mut new = old.clone();
    add(&mut new, |new| Constant::Exp(element(new, frac(1, 2), frac(1, 2))));
    add(&mut new, |_| Constant::Log(q(2)));
    add(&mut new, |_| Constant::ExpPi(BigInt::from(2)));
    let c = &mut ctx();
    let r = &mut replay();
    let s = substitution::between(c, old.symbols(), new.symbols()).unwrap();
    verify_substitution(r, old.symbols(), new.symbols(), &s).unwrap();
    for i in 0..old.requests().len() {
        let v = old.value(r, i).unwrap();
        let image = s.apply(r, v.symbolic().unwrap()).unwrap();
        assert_eq!(Value::Symbolic(image), new.value(r, i).unwrap());
    }
    let (f, g) = (old.constants(), new.constants());
    let (f, g) = (f.symbolic().unwrap(), g.symbolic().unwrap());
    let mut rng = Seeded(0x9A61_0002);
    for _ in 0..8 {
        let (a, b) = (random(c, f, &mut rng), random(c, f, &mut rng));
        let (pa, pb) = (s.apply(r, &a).unwrap(), s.apply(r, &b).unwrap());
        let sum = f.add(c, &a, &b).unwrap();
        assert_eq!(s.apply(r, &sum).unwrap(), g.add(c, &pa, &pb).unwrap());
        let product = f.mul(c, &a, &b).unwrap();
        assert_eq!(s.apply(r, &product).unwrap(), g.mul(c, &pa, &pb).unwrap());
        if !f.is_zero(&b) {
            let quotient = f.exact_divide(c, &a, &b).unwrap();
            assert_eq!(s.apply(r, &quotient).unwrap(), g.exact_divide(c, &pa, &pb).unwrap());
        }
    }
    assert_eq!(s.apply(r, &f.one()).unwrap(), g.one());
}

#[test]
fn adding_needs_producers_and_checking_does_not() {
    let mut t = ConstantTable::rational();
    add(&mut t, |_| Constant::Log(q(6)));
    let r = &mut replay();
    assert!(t.add(r, Constant::Log(q(2)), "log 2").is_err());
    t.verify(r).unwrap();
}

/// Fails unless the check failed for `reason`.
fn rejects(result: Res<()>, reason: &str) {
    let e = result.unwrap_err();
    assert_eq!(e.code, Code::VerificationFailed, "{e}");
    assert!(e.reason.contains(reason), "{e}");
}

#[test]
fn tampered_tables_are_rejected() {
    let r = &mut replay();
    let mut t = ConstantTable::rational();
    add(&mut t, |t| exp(t, q(3)));
    add(&mut t, |t| exp(t, q(6)));
    let mut x = t.clone();
    x.forms[1] = mono(&[(0, 3)]);
    rejects(x.verify(r), "exponential request from its monomial");
    let mut x = t.clone();
    x.generation[0] = vec![BigInt::ZERO, BigInt::ZERO];
    rejects(x.verify(r), "exponential symbol from the requests");
    // e^{3/2} generates both, but is not in their module.
    let mut x = t.clone();
    x.symbols[0] = exp_kind(&[frac(3, 2)]);
    x.forms = vec![mono(&[(0, 2)]), mono(&[(0, 4)])];
    rejects(x.verify(r), "exponential symbol from the requests");
    let mut x = t.clone();
    x.symbols.push(Kind::Pi);
    x.generation.push(Vec::new());
    rejects(x.verify(r), "every symbol used by a request");
    let mut t = ConstantTable::rational();
    add(&mut t, |_| Constant::Log(q(6)));
    add(&mut t, |_| Constant::Log(q(2)));
    let mut x = t.clone();
    x.forms[0] = lin(&[(0, 2), (1, 1)]);
    rejects(x.verify(r), "coprime base exponents multiplied back");
    let mut x = t.clone();
    x.forms[0] = lin(&[(0, 1)]);
    rejects(x.verify(r), "every symbol used by a request");
    let mut x = t.clone();
    x.symbols[1] = Kind::Log(BigInt::from(9));
    rejects(x.verify(r), "not a perfect power");
    let mut t = ConstantTable::rational();
    add(&mut t, |_| Constant::ExpPi(BigInt::from(8)));
    add(&mut t, |_| Constant::ExpPi(BigInt::from(2)));
    let mut x = t.clone();
    x.forms[0] = mono(&[(0, 3)]);
    rejects(x.verify(r), "d = s^2 * g");
    let mut t = ConstantTable::new(quadratic(2));
    add(&mut t, |t| Constant::LogAlgebraic(element(t, q(2), q(1))));
    let mut x = t.clone();
    if let Some(z) = x.roots.as_mut() {
        z.lattice = Lattice::Twos;
    }
    rejects(x.verify(r), "relation lattice from the constant term");
}

#[test]
fn tampered_substitutions_are_rejected() {
    let r = &mut replay();
    let mut t = ConstantTable::rational();
    add(&mut t, |t| exp(t, q(1)));
    let old = t.symbols().to_vec();
    let s = add(&mut t, |t| exp(t, frac(1, 2))).substitution.unwrap();
    let mut x = s.clone();
    x.images[0] = mono(&[(0, 3)]);
    rejects(
        verify_substitution(r, &old, t.symbols(), &x),
        "old exponential from its image",
    );
    let mut x = s.clone();
    x.images[0] = lin(&[(0, 2)]);
    rejects(
        verify_substitution(r, &old, t.symbols(), &x),
        "substitution image shape",
    );
    let mut x = s.clone();
    x.to = 2;
    rejects(verify_substitution(r, &old, t.symbols(), &x), "substitution shape");
    // Exact on each symbol but not injective (the old symbols were dependent).
    let two = || Kind::Log(BigInt::from(2));
    let old = vec![two(), Kind::Log(BigInt::from(4))];
    let x = Substitution {
        from: 2,
        to: 1,
        images: vec![lin(&[(0, 1)]), lin(&[(0, 2)])],
    };
    rejects(verify_substitution(r, &old, &[two()], &x), "substitution injective");
    // An exponential's image may use only exponential symbols: (e^{1/2})² · log 2 is refused for its kind, before
    // the exponent check (which reads exponential symbols alone) could miss the logarithm.
    let old = vec![exp_kind(&[q(1)])];
    let new = vec![exp_kind(&[frac(1, 2)]), two()];
    let x = Substitution {
        from: 1,
        to: 2,
        images: vec![mono(&[(0, 2), (1, 1)])],
    };
    rejects(verify_substitution(r, &old, &new, &x), "substitution image kind");
}
