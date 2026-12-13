// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Unit tests for the bounded Pell solver: the TypeScript tests' cases over Q, Platonov 2014's examples (least-unit
//! degrees recomputed in `.task_tmp/port4-g5/checks/check2.py`), bounded absence, altered evidence and refusals.
use super::*;
use crate::execution::Limits;
use crate::field::RationalField;
use crate::rational::Rational;

type Q = Rational;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn ring() -> PolyRing<RationalField> {
    PolyRing::new(RationalField, "x").unwrap()
}

fn q(n: i64, d: i64) -> Q {
    Rational::new(&mut ctx(), &BigInt::from(n), &BigInt::from(d)).unwrap()
}

fn p(c: &mut Ctx, r: &PolyRing<RationalField>, cs: &[i64]) -> Poly<Q> {
    r.make(c, cs.iter().map(|n| q(*n, 1)).collect()).unwrap()
}

fn half(h: &Poly<Q>) -> usize {
    (h.degree() / 2) as usize
}

fn pell(c: &mut Ctx, r: &PolyRing<RationalField>, h: &Poly<Q>, bound: i64) -> Decision<Q> {
    solve(c, r, DivisionCheck::Polynomial, h, &BigInt::from(bound), half(h)).unwrap()
}

fn check(c: &mut Ctx, r: &PolyRing<RationalField>, h: &Poly<Q>, bound: i64, proof: &Decision<Q>) -> Res<()> {
    verify(c, r, DivisionCheck::Polynomial, h, &BigInt::from(bound), proof, half(h))
}

const ORDER29: [i64; 7] = [0, -16, 33, -12, 6, 4, 1];

#[test]
fn the_sourced_degree_29_unit_and_its_logarithmic_numerator() {
    let (c, r) = (&mut ctx(), ring());
    let h = p(c, &r, &ORDER29);
    let proof = pell(c, &r, &h, 29);
    assert_eq!(proof.kind, Kind::Unit);
    assert_eq!(proof.least_degree, Some(BigInt::from(29)));
    assert_eq!(proof.steps.len(), 22);
    let (numerator, denominator) = (proof.numerator.clone().unwrap(), proof.denominator.clone().unwrap());
    assert_eq!(denominator.degree(), 26);
    let derivative = r.derivative(c, &numerator).unwrap();
    let d = divide(c, &r, &derivative, &denominator).unwrap();
    assert!(d.remainder.is_zero());
    assert_eq!(d.quotient, p(c, &r, &[-3, 18, 29]));
    check(&mut ctx(), &r, &h, 29, &proof).unwrap();
}

#[test]
fn bounded_absence_through_degree_28_is_proved_and_bound_to_its_request() {
    let (c, r) = (&mut ctx(), ring());
    let h = p(c, &r, &ORDER29);
    let proof = pell(c, &r, &h, 28);
    assert_eq!(proof.kind, Kind::BoundedEmpty);
    assert!(proof.numerator.is_none() && proof.steps.last().unwrap().numerator.is_none());
    check(&mut ctx(), &r, &h, 28, &proof).unwrap();
    assert_eq!(
        check(&mut ctx(), &r, &h, 29, &proof).unwrap_err().code,
        Code::VerificationFailed
    );
    // Below m nothing is expanded.
    let quartic = p(c, &r, &[0, 4, 0, 0, 1]);
    let none = pell(c, &r, &quartic, 1);
    assert!(none.kind == Kind::BoundedEmpty && none.steps.is_empty());
    check(&mut ctx(), &r, &quartic, 1, &none).unwrap();
}

#[test]
fn platonovs_examples_give_their_least_unit_degrees() {
    let (c, r) = (&mut ctx(), ring());
    let integral: [(&[i64], i64); 15] = [
        (&[0, 4, 0, 0, 1], 3),
        (&[0, 8, 17, 6, 1], 5),
        (&[1, 6, 19, 6, 1], 6),
        (&[4, 20, 21, 6, 1], 7),
        (&[16, 40, 41, 14, 1], 8),
        (&[16, -8, -15, 10, 1], 9),
        (&[8, 8, 0, 0, 1], 4),
        (&[1, 4, 4, 2, 0, 0, 1], 7),
        (&[240, 0, 1, 0, 14, 0, 1], 8),
        (&[2, 0, 0, 0, 0, 0, 1], 3),
        (&[1, 2, 5, 2, 2, 0, 1], 11),
        (&[-8, 20, 4, -4, -4, 0, 1], 13),
        (&[4, 4, 9, 4, 6, 0, 1], 14),
        (&[64, -32, -44, -4, 13, 2, 1], 19),
        (&[4, 8, 0, -8, -3, -2, 1], 29),
    ];
    for (cs, degree) in integral {
        let h = p(c, &r, cs);
        let proof = pell(c, &r, &h, 40);
        assert_eq!(proof.least_degree, Some(BigInt::from(degree)), "{cs:?}");
        let (pp, qq) = (proof.numerator.unwrap(), proof.denominator.unwrap());
        let square = r.mul(c, &pp, &pp).unwrap();
        let q2 = r.mul(c, &qq, &qq).unwrap();
        let hq2 = r.mul(c, &h, &q2).unwrap();
        assert_eq!(r.sub(c, &square, &hq2).unwrap().degree(), 0);
    }
    // Proposition 2.1's f₁₂, with rational coefficients.
    let f12 = r
        .make(c, [q(1307041, 16), q(-840, 1), q(-1009, 2), q(0, 1), q(1, 1)].to_vec())
        .unwrap();
    assert_eq!(pell(c, &r, &f12, 40).least_degree, Some(BigInt::from(12)));
    // x⁴ + x + 1 has no unit of degree up to 40 (§8). The full verifier's per-step norm identities grow fast with the
    // heights of a non-Pellian expansion, so it checks the bound 12.
    let none = p(c, &r, &[1, 1, 0, 0, 1]);
    assert_eq!(pell(c, &r, &none, 40).kind, Kind::BoundedEmpty);
    let proof = pell(c, &r, &none, 12);
    check(&mut ctx(), &r, &none, 12, &proof).unwrap();
}

#[test]
fn altered_evidence_is_refused() {
    let (c, r) = (&mut ctx(), ring());
    let h = p(c, &r, &ORDER29);
    let proof = pell(c, &r, &h, 29);
    let one = r.one();
    let mut changed = alloc::vec![
        Decision {
            polynomial_part: one.clone(),
            ..proof.clone()
        },
        Decision {
            least_degree: Some(BigInt::from(28)),
            ..proof.clone()
        },
        Decision {
            numerator: proof.denominator.clone(),
            ..proof.clone()
        },
        Decision {
            steps: proof.steps[1..].to_vec(),
            ..proof.clone()
        },
    ];
    let mut offset = proof.clone();
    offset.steps[0].next_offset = one.clone();
    changed.push(offset);
    let mut sign = proof.clone();
    let norm = sign.steps[0].norm.clone().unwrap();
    sign.steps[0].norm = Some(r.neg(c, &norm).unwrap());
    changed.push(sign);
    for x in &changed {
        assert_eq!(
            check(&mut ctx(), &r, &h, 29, x).unwrap_err().code,
            Code::VerificationFailed
        );
    }
    let empty = pell(c, &r, &h, 28);
    let short = Decision {
        steps: empty.steps[..empty.steps.len() - 1].to_vec(),
        ..empty.clone()
    };
    assert_eq!(
        check(&mut ctx(), &r, &h, 28, &short).unwrap_err().code,
        Code::VerificationFailed
    );
}

#[test]
fn a_repeated_factor_is_refused_like_typescript() {
    let (c, r) = (&mut ctx(), ring());
    let h = p(c, &r, &[1, 2, 1]);
    let e = solve(c, &r, DivisionCheck::Polynomial, &h, &BigInt::from(3), 1).unwrap_err();
    assert_eq!(
        (e.code, e.reason.as_str()),
        (Code::InvalidInput, "square-free Pell input required")
    );
}

#[test]
fn the_finite_division_check_words_its_failure_as_typescript_does() {
    let (c, r) = (&mut ctx(), ring());
    let h = p(c, &r, &[0, 4, 0, 0, 1]);
    let mut proof = pell(c, &r, &h, 3);
    proof.steps[0].division.quotient = one_plus(c, &r, &proof.steps[0].division.quotient);
    let e = verify(c, &r, DivisionCheck::Finite, &h, &BigInt::from(3), &proof, 2).unwrap_err();
    assert_eq!(e.reason, "finite Pell exact quotient and remainder");
    let e = verify(c, &r, DivisionCheck::Polynomial, &h, &BigInt::from(3), &proof, 2).unwrap_err();
    assert_eq!(e.reason, "division reconstruction");
}

fn one_plus(c: &mut Ctx, r: &PolyRing<RationalField>, a: &Poly<Q>) -> Poly<Q> {
    r.add(c, a, &r.one()).unwrap()
}
