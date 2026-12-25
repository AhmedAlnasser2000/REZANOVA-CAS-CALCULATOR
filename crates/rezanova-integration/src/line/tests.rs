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

fn replay() -> Ctx {
    let mut c = ctx();
    c.forbid_producers();
    c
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
    // The certificate: the image's seeds and the line's lifts prove three factors, and no other count. With its rank
    // witness it is checked with every producer refused (9A G2a); without one the kernel is solved, a producer.
    let (_, top) = top_coefficient(c, &f, &line.slopes).unwrap();
    assert!(!top.is_zero());
    let g = substitute(c, &r, &f, &line.slopes, &line.shifts).unwrap();
    let image = at_origin(c, &r, &g).unwrap();
    let cs = integral_image(c, &image).unwrap();
    let s = seeds(c, &cs).unwrap();
    let check = |c: &mut Ctx, count: usize, w: Option<&RankWitness>| {
        verify_line(
            c,
            &r,
            &f,
            &line.slopes,
            &line.shifts,
            &line.direction,
            &s,
            &line.lifted,
            count,
            w,
        )
    };
    check(&mut replay(), 3, Some(&line.witness)).unwrap();
    check(c, 3, None).unwrap();
    assert!(
        check(&mut replay(), 3, None)
            .unwrap_err()
            .reason
            .contains("solve_linear_system")
    );
    for wrong in [1, 2, 4] {
        for w in [Some(&line.witness), None] {
            assert_eq!(check(c, wrong, w).unwrap_err().code, Code::VerificationFailed);
        }
    }
    // A tampered witness: a perturbed inverse, a repeated row, a row dropped.
    assert!(line.lifted.len() > 3, "the image splits further than the input");
    let mut forged = line.witness.clone();
    forged.inverse[0][0] = forged.inverse[0][0].add(c, &Rational::one()).unwrap();
    let mut repeated = line.witness.clone();
    let first = repeated.rows[0];
    *repeated.rows.last_mut().unwrap() = first;
    let mut short = line.witness.clone();
    short.rows.pop();
    for w in [&forged, &repeated, &short] {
        assert!(w == &line.witness || check(&mut replay(), 3, Some(w)).unwrap_err().code == Code::VerificationFailed);
    }
}

/// x² + y − z depends on y and z only through y − z, which the first direction (−1, −1) kills: that line's
/// restriction is free of t, so it is skipped as a bad line (before 9A G2a Lecerf's bivariate step stopped on it with
/// a zero leading coefficient), the next direction (−1, 0) certifies, and the checker refuses the degenerate one.
#[test]
fn degenerate_lines_are_skipped_and_refused() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 3));
    let f = mv(c, &r, &[(1, &[2, 0, 0]), (1, &[0, 1, 0]), (-1, &[0, 0, 1])]);
    let line = factor_line(c, &r, &f, &mut seeds).unwrap().unwrap();
    assert_eq!(line.factors, core::slice::from_ref(&f));
    assert_eq!(line.direction, [BigInt::from(-1), BigInt::ZERO]);
    let g = substitute(c, &r, &f, &line.slopes, &line.shifts).unwrap();
    let image = at_origin(c, &r, &g).unwrap();
    let cs = integral_image(c, &image).unwrap();
    let s = seeds(c, &cs).unwrap();
    let w = Some(&line.witness);
    verify_line(
        &mut replay(),
        &r,
        &f,
        &line.slopes,
        &line.shifts,
        &line.direction,
        &s,
        &line.lifted,
        1,
        w,
    )
    .unwrap();
    let degenerate = [BigInt::from(-1), BigInt::from(-1)];
    let e = verify_line(
        c,
        &r,
        &f,
        &line.slopes,
        &line.shifts,
        &degenerate,
        &s,
        &line.lifted,
        1,
        w,
    )
    .unwrap_err();
    assert_eq!(
        (e.code, e.reason.as_str()),
        (Code::VerificationFailed, "a line whose restriction keeps t")
    );
    // Two factors in y − z only: every line through (1, 1) stays degenerate, and the factors are still found.
    let h = mv(
        c,
        &r,
        &[(1, &[2, 0, 0]), (2, &[0, 1, 0]), (-2, &[0, 0, 1]), (1, &[0, 0, 0])],
    );
    let fh = r.mul(c, &f, &h).unwrap();
    let line = factor_line(c, &r, &fh, &mut seeds).unwrap().unwrap();
    assert_eq!(line.factors.len(), 2);
    assert!(line.factors.contains(&f) && line.factors.contains(&h));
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
