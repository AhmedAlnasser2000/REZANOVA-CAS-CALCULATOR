// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L60 tests: the outside review's vectors (each checked exactly beforehand: the antiderivatives differentiated back
//! modulo the curve, the non-torsion divisors' orders at good primes), decided on the rupture fields and verified.
//! An elementary answer is checked inside by differentiating it back to the integrand.

extern crate std;

use crate::alg_curve::CurveSetting;
use crate::alg_decision::NON_TORSION;
use crate::alg_decision::tests::{ELLIPTIC, Input, Seen, decide_on, div, over_y, px};
use crate::algebraic::Alg;
use crate::execution::Ctx;
use crate::field::Ring;
use crate::tower::Element;

/// A(x)/D(x) + B(x)/(D(x)·y), coefficients low first.
fn form(c: &mut Ctx, s: &CurveSetting<'_>, a: &[i64], b: &[i64], d: &[i64]) -> Alg<Element> {
    let (na, dd) = (px(c, s, a), px(c, s, d));
    let first = div(c, s, &na, &dd);
    let second = over_y(c, s, b, d);
    s.owner.add(c, &first, &second).unwrap()
}

/// y² = x³ + x² + 2x + 4.
const CURVE_B: &[&[i64]] = &[&[-4, -2, -1, -1], &[], &[1]];
/// y² = x³ + x² + 8.
const CURVE_C: &[&[i64]] = &[&[-8, 0, -1, -1], &[], &[1]];
/// y² = x³ + 3.
const CURVE_F: &[&[i64]] = &[&[-3, 0, 0, -1], &[], &[1]];

fn run(curve: &[&[i64]], input: &Input) -> Seen {
    let at = std::time::Instant::now();
    let seen = decide_on(curve, input);
    std::println!(
        "{seen:?} in {:.2} s (decision and its check)",
        at.elapsed().as_secs_f64()
    );
    seen
}

fn elementary(seen: &Seen, degree: usize) {
    assert_eq!(
        (seen.kind, seen.reason, seen.degree),
        ("elementary", None, degree),
        "{seen:?}"
    );
}

fn non_torsion(seen: &Seen, degree: usize) {
    assert_eq!(
        (seen.kind, seen.reason, seen.degree),
        ("non-elementary", Some(NON_TORSION), degree),
        "{seen:?}"
    );
}

/// (a) S₄: residues the roots of t⁴ − t − 1 on y² = x³ + 1, ∫ = Σ_α α·log(y − α); the splitting field has degree 24,
/// the rupture field 4.
#[test]
fn s4_elementary() {
    let seen = run(ELLIPTIC, &|c, s| {
        form(
            c,
            s,
            &[0, 0, 12, 0, 0, 18, 0, 0, 9],
            &[0, 0, 9, 0, 0, 33, 0, 0, 12],
            &[-2, 0, 0, -2, 0, 0, 8, 0, 0, 8, 0, 0, 2],
        )
    });
    elementary(&seen, 4);
}

/// (b) S₄, not elementary: residue α at (2α, 2α² + 2α) on y² = x³ + x² + 2x + 4; D′₁ (the one trace divisor) has
/// orders 329, 201 and 825 at good primes.
#[test]
fn s4_non_elementary() {
    let seen = run(CURVE_B, &|c, s| {
        form(c, s, &[16, 6], &[0, 16, 14, 3], &[-16, -8, 0, 0, 1])
    });
    non_torsion(&seen, 4);
}

/// (c) D₄, not elementary: residues ±α, ±iα (α⁴ = 2) on y² = x³ + x² + 8; the trace divisor P_α − P₋α is not torsion
/// (orders 38, 97, 17 at good primes); the splitting field has degree 8, the rupture field 4.
#[test]
fn d4_non_elementary() {
    let seen = run(CURVE_C, &|c, s| form(c, s, &[32], &[0, 32, 16], &[-32, 0, 0, 0, 1]));
    non_torsion(&seen, 4);
}

/// (d) D₅ (rationally trivial, not 2-transitive): residues the roots of t⁵ − 5t + 12 on y² = x³ + 1,
/// ∫ = Σ_α α·log(y − α); splitting degree 10, rupture degree 5.
#[test]
fn d5_elementary() {
    let seen = run(ELLIPTIC, &|c, s| {
        form(
            c,
            s,
            &[0, 0, 0, 0, 0, -180, 0, 0, -90],
            &[0, 0, 960, 0, 0, -60, 0, 0, 90, 0, 0, 30],
            &[-128, 0, 0, 0, 0, 0, -20, 0, 0, 0, 0, 0, 5, 0, 0, 1],
        )
    });
    elementary(&seen, 5);
}

/// (e) Two S₄ factors, R₂(t) = R₁(1 − t), with rational residues 1 and −8: one field covers both (R₂ has a root in
/// it); ∫ = Tr(α·log((y − 2α² − 2α)/(x − 2α))) + log(x⁴ − 8x − 16). D′₁ of either factor is not torsion and not a
/// trace divisor, so a refusal through it would be wrong.
#[test]
fn two_factors_elementary() {
    let seen = run(CURVE_B, &|c, s| {
        form(
            c,
            s,
            &[-7488, -1440, -2656, -1360, -1292, -376, -178, -52, 26, 44, 16, 4],
            &[3328, 5056, 7552, 4304, 2160, 1444, 210, 262, 177, 105, 33, 9],
            &[-2816, -768, -448, -640, -352, -432, -272, -160, -23, 4, 14, 4, 1],
        )
    });
    elementary(&seen, 4);
}

/// (f) D₄, elementary although D′₁ is not torsion (2(Q₀′ − Q₀), orders 13, 9, 6, 43 at good primes) and not a trace
/// divisor: the one trace divisor E_α − E₋α is principal; ∫ = ½·Tr(α·log F_α) on y² = x³ + 3.
#[test]
fn d4_elementary_with_non_torsion_d1() {
    let seen = run(CURVE_F, &|c, s| {
        form(
            c,
            s,
            &[0, 192, 0, 128, 0, 16],
            &[0, 576, 384, 0, 96, -64, 0, -8],
            &[-288, 0, 0, 0, 64, 0, 16, 0, 1],
        )
    });
    elementary(&seen, 4);
}

// ---- Proofs (kind 11 or 12), replayed with every producer refused, their bytes round-tripped. ----

fn proved(curve: &[&[i64]], a: &'static [i64], b: &'static [i64], d: &'static [i64]) -> u8 {
    crate::alg_certificate::tests::proved(curve, &move |c, s| form(c, s, a, b, d))
}

#[test]
fn s4_proofs() {
    assert_eq!(
        proved(
            ELLIPTIC,
            &[0, 0, 12, 0, 0, 18, 0, 0, 9],
            &[0, 0, 9, 0, 0, 33, 0, 0, 12],
            &[-2, 0, 0, -2, 0, 0, 8, 0, 0, 8, 0, 0, 2],
        ),
        11
    );
    assert_eq!(proved(CURVE_B, &[16, 6], &[0, 16, 14, 3], &[-16, -8, 0, 0, 1]), 12);
}

#[test]
fn d4_proofs() {
    assert_eq!(proved(CURVE_C, &[32], &[0, 32, 16], &[-32, 0, 0, 0, 1]), 12);
    assert_eq!(
        proved(
            CURVE_F,
            &[0, 192, 0, 128, 0, 16],
            &[0, 576, 384, 0, 96, -64, 0, -8],
            &[-288, 0, 0, 0, 64, 0, 16, 0, 1],
        ),
        11
    );
}

// ---- Planted faults: the trace-divisor certificate and the route, tampered, refused. ----

/// The refusing field's trace-divisor certificate for a non-elementary vector: checked with producers refused, then
/// forged copies refused (a class value off its trace, a reducible class polynomial, a dropped class, a coordinate
/// off); and the decision's route tampered (a trace, the field list) refused by the decision's check.
fn faults(curve: &[&[i64]], a: &[i64], b: &[i64], d: &[i64]) {
    use crate::alg_basis::Scope;
    use crate::alg_constants::certify_constant_field;
    use crate::alg_curve::certify_curve;
    use crate::alg_curve::tests::tower;
    use crate::alg_decision::{Decision, ResidueRoute, decide, verify_decision};
    use crate::alg_geometry::curve_geometry;
    use crate::alg_infinity::reducer;
    use crate::alg_order::tests::ctx;
    use crate::alg_residue_divisors::{Candidates, certify_divisors, check_residue_divisors};
    use crate::field::RationalField;
    use crate::rational::Rational;
    use rezanova_bigint::BigInt;

    let c = &mut ctx();
    let t = tower(c, curve);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let cv = certify_curve(c, &s).unwrap();
    let geometry = curve_geometry(c, &s, &cv).unwrap();
    let red = reducer(c, &s, &cv, &geometry).unwrap();
    let h = form(c, &s, a, b, d);
    let decision = decide(c, &s, &cv, &geometry, &red, &h).unwrap();
    let Decision::NonTorsion(path) = &decision.decision else {
        panic!("a non-torsion decision");
    };
    let ResidueRoute::Rupture(route) = &path.route else {
        panic!("the rupture route");
    };
    let (field, _) = super::refusal(route).unwrap();
    let ext = &field.extension;
    let target = &ext.change.constants;
    let gamma = s.c.generator(c).unwrap();
    let image = ext.embedding.map(c, &s.c, &target.top(), &gamma).unwrap();
    let mut polys = alloc::vec::Vec::new();
    for e in &field.residues.entries {
        if let Some(m) = &e.minimal
            && !polys.contains(m)
        {
            polys.push(m.clone());
        }
    }
    let cert = certify_divisors(
        c,
        &s,
        &cv,
        &red.normal,
        &path.remainder,
        &path.residues.denominator,
        target,
        &image,
        Candidates::Polynomials(&polys),
    )
    .unwrap();
    let replay = &mut ctx();
    replay.forbid_producers();
    let checked = check_residue_divisors(replay, &s, &cv, &cert).unwrap();
    assert!(!checked.divisors.is_empty());
    let classes = cert.finite_classes.as_ref().expect("classes over D_u");
    assert!(
        classes.polynomials.iter().any(|g| g.degree() >= 2),
        "a class by a nonlinear polynomial"
    );
    let l = target.top();
    // A class value off its trace.
    let mut forged = cert.clone();
    let v = &mut forged.finite_classes.as_mut().unwrap().values[0];
    *v = l.add(c, v, &l.one()).unwrap();
    assert!(check_residue_divisors(&mut ctx(), &s, &cv, &forged).is_err());
    // A reducible class polynomial: two classes merged into their product, its value the product's trace.
    let mut forged = cert.clone();
    let k2 = forged.finite_classes.as_mut().unwrap();
    if k2.polynomials.len() >= 2 {
        let rt = crate::poly::PolyRing::new(l, "t").unwrap();
        let g = rt.mul(c, &k2.polynomials[0], &k2.polynomials[1]).unwrap();
        k2.values[0] = crate::alg_places::polynomial_trace(c, l, &g).unwrap();
        k2.polynomials[0] = g;
        assert!(check_residue_divisors(&mut ctx(), &s, &cv, &forged).is_err());
    }
    // A dropped class (a missing pole).
    let mut forged = cert.clone();
    let k3 = forged.finite_classes.as_mut().unwrap();
    k3.values.pop();
    k3.polynomials.pop();
    k3.idempotents.pop();
    k3.ideals.pop();
    assert!(check_residue_divisors(&mut ctx(), &s, &cv, &forged).is_err());
    // A coordinate off.
    let mut forged = cert.clone();
    if let Some(x) = forged.coordinates.first_mut().and_then(|r| r.first_mut()) {
        *x = RationalField.add(c, x, &Rational::integer(BigInt::from(1u64))).unwrap();
        assert!(check_residue_divisors(&mut ctx(), &s, &cv, &forged).is_err());
    }
    // The route tampered: a trace, then the field list.
    let mut tampered = decision.clone();
    if let Decision::NonTorsion(p) = &mut tampered.decision
        && let ResidueRoute::Rupture(r) = &mut p.route
    {
        let f = &mut r.fields[0];
        let i = f.traces.iter().position(|x| !l.is_zero(x)).unwrap();
        f.traces[i] = l.add(c, &f.traces[i], &l.one()).unwrap();
    }
    assert!(verify_decision(&mut ctx(), &s, &cv, &geometry, &red, &h, &tampered).is_err());
    let mut tampered = decision.clone();
    if let Decision::NonTorsion(p) = &mut tampered.decision
        && let ResidueRoute::Rupture(r) = &mut p.route
    {
        r.fields.clear();
    }
    assert!(verify_decision(&mut ctx(), &s, &cv, &geometry, &red, &h, &tampered).is_err());
}

#[test]
fn faults_refused() {
    faults(CURVE_B, &[16, 6], &[0, 16, 14, 3], &[-16, -8, 0, 0, 1]);
    faults(CURVE_C, &[32], &[0, 32, 16], &[-32, 0, 0, 0, 1]);
}
