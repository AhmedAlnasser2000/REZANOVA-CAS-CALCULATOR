// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::tower::Level;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn k(c: &mut Ctx, t: &Tower, h: usize, n: i64, d: i64) -> Element {
    let q = Rational::new(c, &BigInt::from(n), &BigInt::from(d)).unwrap();
    t.rational(c, h, &q).unwrap()
}

/// Q(x)(t1)…: each level `log` of the previous generator (log x first), or `exp` of x.
fn tower(c: &mut Ctx, kinds: &[Kind]) -> Tower {
    let mut t = Tower { levels: Vec::new() };
    for (i, kind) in kinds.iter().enumerate() {
        let base = i + 1;
        let (argument, rule) = match kind {
            Kind::Logarithmic => {
                let g = t.generator(c, base).unwrap();
                let dg = t.derive(c, base, &g).unwrap();
                let rule = t.div(c, base, &dg, &g).unwrap();
                (g, rule)
            }
            Kind::Exponential => {
                let x = t.generator(c, 1).unwrap();
                let x = t.embed(c, 1, base, &x).unwrap();
                (x, t.one(base))
            }
        };
        t.levels.push(Level {
            kind: *kind,
            argument,
            rule,
            logarithm: *kind == Kind::Logarithmic,
        });
    }
    Tower::new(c, t.levels).unwrap()
}

#[test]
fn limited_integration_finds_or_refuses_antiderivatives() {
    let mut c = ctx();
    let t = tower(&mut c, &[Kind::Logarithmic]);
    let g = t.generator(&mut c, 2).unwrap();
    let x = t.generator(&mut c, 1).unwrap();
    let x2 = t.embed(&mut c, 1, 2, &x).unwrap();
    // ∫ log(x)/x = log(x)^2/2, constant-free.
    let f = t.div(&mut c, 2, &g, &x2).unwrap();
    let l = solve_limited(&mut c, &t, 2, &f, &[]).unwrap();
    let family = l.family.as_ref().unwrap();
    let half = k(&mut c, &t, 2, 1, 2);
    let g2 = t.mul(&mut c, 2, &g, &g).unwrap();
    let expected = t.mul(&mut c, 2, &half, &g2).unwrap();
    assert_eq!(family.particular.value, expected);
    assert!(family.directions.is_empty());
    // 1/(x·log x) = D(log log x) has no antiderivative in Q(x)(log x)…
    let xg = t.mul(&mut c, 2, &x2, &g).unwrap();
    let f = t.inverse(&mut c, 2, &xg).unwrap();
    assert!(solve_limited(&mut c, &t, 2, &f, &[]).unwrap().family.is_none());
    // …but one in Q(x)(log x)(log log x): the generator itself.
    let t3 = tower(&mut c, &[Kind::Logarithmic, Kind::Logarithmic]);
    let f3 = t3.embed(&mut c, 2, 3, &f).unwrap();
    let l = solve_limited(&mut c, &t3, 3, &f3, &[]).unwrap();
    let top = t3.generator(&mut c, 3).unwrap();
    assert_eq!(l.family.as_ref().unwrap().particular.value, top);
    // With the generator 1/(x·log x) itself, c = −1 cancels it.
    let l = solve_limited(&mut c, &t, 2, &f, core::slice::from_ref(&f)).unwrap();
    let family = l.family.clone().unwrap();
    assert_eq!(
        family.particular.coefficients,
        vec![Rational::integer(BigInt::from(-1))]
    );
    assert!(t.is_zero(&family.particular.value));
}

#[test]
fn exponential_rdes_and_the_compact_variants() {
    let mut c = ctx();
    let t = tower(&mut c, &[Kind::Exponential]);
    let theta = t.generator(&mut c, 2).unwrap();
    let one = t.one(2);
    // y′ + y = θ: y = θ/2.
    let p = solve_parametric(&mut c, &t, 2, &one, &theta, &[]).unwrap();
    let half = k(&mut c, &t, 2, 1, 2);
    let expected = t.mul(&mut c, 2, &half, &theta).unwrap();
    assert_eq!(p.family.as_ref().unwrap().particular.value, expected);
    let compact = solve_compact_parametric(&mut c, &t, 2, &one, &theta, &[]).unwrap();
    assert_eq!(compact.family, p.family);
    assert_eq!(compact.conditions, p.conditions);
    // y′ − y = 0: one direction, a constant multiple of θ.
    let minus = k(&mut c, &t, 2, -1, 1);
    let h = solve_homogeneous(&mut c, &t, 2, &minus, &[]).unwrap();
    assert_eq!(h.basis.len(), 1);
    let ratio = t.div(&mut c, 2, &h.basis[0].value, &theta).unwrap();
    assert!(ratio.num.terms().iter().all(|t| t.powers.iter().all(|&e| e == 0)));
    // ∫ θ = θ, by both solvers.
    let l = solve_limited(&mut c, &t, 2, &theta, &[]).unwrap();
    assert_eq!(l.family.as_ref().unwrap().particular.value, theta);
    let lc = solve_compact_limited(&mut c, &t, 2, &theta, &[]).unwrap();
    assert_eq!(lc.family, l.family);
}

#[test]
fn degree_bounds_and_polynomial_solutions() {
    let mut c = ctx();
    let t = tower(&mut c, &[Kind::Logarithmic]);
    let r = level_ring(&t, 2).unwrap();
    // P′ = c·t^2 over Q(x)(log x) (A = 1, B = 0): deg P ≤ 3 by the baseline.
    let one = r.one();
    let zero = r.zero();
    let t2 = r.make(&mut c, vec![t.zero(1), t.zero(1), t.one(1)]).unwrap();
    let d = bound_degree(&mut c, &t, 2, &one, &zero, core::slice::from_ref(&t2)).unwrap();
    assert_eq!(d.baseline, 3);
    // Every member solves its equation within the bound.
    let basis = solve_polynomial(&mut c, &t, 2, &one, &zero, core::slice::from_ref(&t2), d.bound as i64).unwrap();
    assert!(!basis.basis.is_empty());
    let p2 = value(&mut c, &r, 2, &t2).unwrap();
    for m in basis.basis.iter() {
        let dp = t.derive(&mut c, 2, &m.value).unwrap();
        let cp = t.rational(&mut c, 2, &m.coefficients[0]).unwrap();
        let expected = t.mul(&mut c, 2, &cp, &p2).unwrap();
        assert_eq!(dp, expected);
    }
}
