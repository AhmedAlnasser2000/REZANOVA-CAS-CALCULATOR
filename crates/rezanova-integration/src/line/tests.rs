// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::factor::factor_rational;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn mv(c: &mut Ctx, r: &MvRing<RationalField>, terms: &[(i64, &[u64])]) -> Mv<Rational> {
    let terms = terms.iter().map(|&(k, p)| Term {
        powers: p.into(),
        coefficient: Rational::integer(BigInt::from(k)),
    });
    r.make(c, terms.collect()).unwrap()
}

fn seeds(c: &mut Ctx, cs: &[BigInt]) -> Res<Vec<Poly<Rational>>> {
    let q = PolyRing::new(RationalField, "y").unwrap();
    let p = q.make(c, cs.iter().cloned().map(Rational::integer).collect())?;
    Ok(factor_rational(c, &q, &p)?
        .unwrap()
        .factors
        .into_iter()
        .map(|(g, _)| g)
        .collect())
}

/// (x + y + z)^4 + 1 is irreducible over Q but splits modulo every prime; on a line it stays irreducible over Q, so
/// the line alone certifies it.
#[test]
fn non_absolutely_irreducible_inputs() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 3));
    let s = mv(c, &r, &[(1, &[1, 0, 0]), (1, &[0, 1, 0]), (1, &[0, 0, 1])]);
    let s4 = crate::field::ring_power(c, &r, &s, 4).unwrap();
    let one = r.one();
    let f = r.add(c, &s4, &one).unwrap();
    let line = factor_line(c, &r, &f, &mut seeds).unwrap().unwrap();
    assert_eq!(line.factors, core::slice::from_ref(&f));
    // Times x − yz + 1: two factors, recovered by the modular lift.
    let g = mv(c, &r, &[(1, &[1, 0, 0]), (-1, &[0, 1, 1]), (1, &[0, 0, 0])]);
    let fg = r.mul(c, &f, &g).unwrap();
    let line = factor_line(c, &r, &fg, &mut seeds).unwrap().unwrap();
    assert_eq!(line.factors.len(), 2);
    assert!(line.factors.contains(&f) && line.factors.contains(&g));
}

#[test]
fn three_inner_variables_and_the_certificate() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 4));
    // (x^2 − yz + w)(x + 2y − w^2 + 3)(3x − z).
    let a = mv(c, &r, &[(1, &[2, 0, 0, 0]), (-1, &[0, 1, 1, 0]), (1, &[0, 0, 0, 1])]);
    let b = mv(
        c,
        &r,
        &[
            (1, &[1, 0, 0, 0]),
            (2, &[0, 1, 0, 0]),
            (-1, &[0, 0, 0, 2]),
            (3, &[0, 0, 0, 0]),
        ],
    );
    let e = mv(c, &r, &[(3, &[1, 0, 0, 0]), (-1, &[0, 0, 1, 0])]);
    let ab = r.mul(c, &a, &b).unwrap();
    let f = r.mul(c, &ab, &e).unwrap();
    let line = factor_line(c, &r, &f, &mut seeds).unwrap().unwrap();
    assert_eq!(line.factors.len(), 3);
    for p in [&a, &b, &e] {
        assert!(line.factors.contains(p));
    }
    // The certificate: the image's seeds and the line's lifts prove three factors, and no other count.
    let (_, top) = top_coefficient(c, &f, &line.slopes).unwrap();
    assert!(!top.is_zero());
    let g = substitute(c, &r, &f, &line.slopes, &line.shifts).unwrap();
    let image = at_origin(c, &r, &g).unwrap();
    let cs = integral_image(c, &image).unwrap();
    let s = seeds(c, &cs).unwrap();
    verify_line(
        c,
        &r,
        &f,
        &line.slopes,
        &line.shifts,
        &line.direction,
        &s,
        &line.lifted,
        3,
    )
    .unwrap();
    for wrong in [1, 2, 4] {
        let e = verify_line(
            c,
            &r,
            &f,
            &line.slopes,
            &line.shifts,
            &line.direction,
            &s,
            &line.lifted,
            wrong,
        );
        assert_eq!(e.unwrap_err().code, Code::VerificationFailed);
    }
}

#[test]
fn restriction_to_a_line() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 3));
    // x^2 − 2yz + 3y on z = (2t, −t) in (y, z): x^2 + 4t^2 + 6t.
    let f = mv(c, &r, &[(1, &[2, 0, 0]), (-2, &[0, 1, 1]), (3, &[0, 1, 0])]);
    let h = restrict(c, &f, &[BigInt::from(2), BigInt::from(-1)]).unwrap();
    let line = MvRing::new(RationalField, 2);
    assert_eq!(h, mv(c, &line, &[(1, &[2, 0]), (4, &[0, 2]), (6, &[0, 1])]));
}
