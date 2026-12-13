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

fn q(c: &mut Ctx, n: i64, d: i64) -> Rational {
    Rational::new(c, &BigInt::from(n), &BigInt::from(d)).unwrap()
}

/// Q(x)(t): t = log x, or θ = e^x.
fn tower(c: &mut Ctx, kind: Kind) -> Tower {
    let empty = Tower { levels: Vec::new() };
    let x = empty.generator(c, 1).unwrap();
    let rule = match kind {
        Kind::Logarithmic => empty.inverse(c, 1, &x).unwrap(),
        Kind::Exponential => empty.one(1),
    };
    Tower::new(
        c,
        vec![Level {
            kind,
            argument: x,
            rule,
            logarithm: kind == Kind::Logarithmic,
        }],
    )
    .unwrap()
}

#[test]
fn logarithmic_derivatives_at_every_level() {
    let mut c = ctx();
    let t = tower(&mut c, Kind::Logarithmic);
    let x = t.generator(&mut c, 1).unwrap();
    let g = t.generator(&mut c, 2).unwrap();
    let inv_x = t.inverse(&mut c, 1, &x).unwrap();
    let inv_x2 = t.embed(&mut c, 1, 2, &inv_x).unwrap();
    // D(t)/t = 1/(x·t) and 1/x = D(x)/x: two independent relations, with the factors t (this level) and x (below).
    let dt_t = t.div(&mut c, 2, &inv_x2, &g).unwrap();
    let r = tower_relations(&mut c, &t, 2, &[dt_t, inv_x2.clone()]).unwrap();
    assert_eq!(r.top().factors.len(), 2);
    assert_eq!(r.top().factors[0].input, g);
    assert_eq!(r.basis().len(), 2);
    verify_tower_relations(&mut c, &t, 2, &r.top().inputs.clone(), &r).unwrap();
    // 1/(2x) is only a radical logarithmic derivative (index 2).
    let half = q(&mut c, 1, 2);
    let half = t.rational(&mut c, 2, &half).unwrap();
    let a = t.mul(&mut c, 2, &half, &inv_x2).unwrap();
    let m = tower_membership(&mut c, &t, 2, &a).unwrap();
    assert!(m.radical && !m.actual);
    assert_eq!(m.witness.unwrap().index, BigInt::from(2));
    // t is not one.
    let m = tower_membership(&mut c, &t, 2, &g).unwrap();
    assert!(!m.radical && m.witness.is_none());
}

#[test]
fn the_exponential_generator_and_resonance() {
    let mut c = ctx();
    let t = tower(&mut c, Kind::Exponential);
    // 1 = Dθ/θ: the relation −1·1 = −1·Dθ/θ (reduced echelon form's sign).
    let one = t.one(2);
    let r = tower_relations(&mut c, &t, 2, &[one]).unwrap();
    assert_eq!(r.factor_values(), vec![t.generator(&mut c, 2).unwrap()]);
    let minus = q(&mut c, -1, 1);
    assert_eq!(r.basis().len(), 1);
    assert_eq!(r.basis()[0].coefficients, vec![minus.clone()]);
    assert_eq!(r.basis()[0].valuations, vec![minus]);
    // α = 3: a rational multiple of η = 1.
    let three = q(&mut c, 3, 1);
    let three = t.rational(&mut c, 1, &three).unwrap();
    let e = hyperexponential_resonance(&mut c, &t, 2, &three).unwrap();
    assert!(e.relations.is_none() && e.actual);
    let expected = q(&mut c, 3, 1);
    assert_eq!(e.exponent, Some(expected));
    // α = 1/x + 2: α − 2·η = D(x)/x.
    let x = t.generator(&mut c, 1).unwrap();
    let inv_x = t.inverse(&mut c, 1, &x).unwrap();
    let two = q(&mut c, 2, 1);
    let two = t.rational(&mut c, 1, &two).unwrap();
    let alpha = t.add(&mut c, 1, &inv_x, &two).unwrap();
    let e = hyperexponential_resonance(&mut c, &t, 2, &alpha).unwrap();
    assert!(e.relations.is_some() && e.actual);
    let expected = q(&mut c, 2, 1);
    assert_eq!(e.exponent, Some(expected));
    // α = x: no n.
    let e = hyperexponential_resonance(&mut c, &t, 2, &x).unwrap();
    assert!(!e.actual && e.exponent.is_none());
}

#[test]
fn a_tampered_relation_is_refused() {
    let mut c = ctx();
    let t = tower(&mut c, Kind::Logarithmic);
    let x = t.generator(&mut c, 1).unwrap();
    let inv_x = t.inverse(&mut c, 1, &x).unwrap();
    let inv_x2 = t.embed(&mut c, 1, 2, &inv_x).unwrap();
    let r = tower_relations(&mut c, &t, 2, core::slice::from_ref(&inv_x2)).unwrap();
    let inputs = [inv_x2];
    verify_tower_relations(&mut c, &t, 2, &inputs, &r).unwrap();
    let two = q(&mut c, 2, 1);
    let mut bad = r.clone();
    bad.levels[0].basis[0].valuations[0] = two;
    assert!(verify_tower_relations(&mut c, &t, 2, &inputs, &bad).is_err());
    // A dropped relation at the base, a dropped level, a wrong descent value, a wrong factor derivative.
    let mut bad = r.clone();
    bad.levels[1].basis.clear();
    assert!(verify_tower_relations(&mut c, &t, 2, &inputs, &bad).is_err());
    let mut bad = r.clone();
    bad.levels.pop();
    assert!(verify_tower_relations(&mut c, &t, 2, &inputs, &bad).is_err());
    let mut bad = r.clone();
    if let Route::Recursive(d) = &mut bad.levels[0].route {
        d.lower.push(t.one(1));
    }
    assert!(verify_tower_relations(&mut c, &t, 2, &inputs, &bad).is_err());
    let mut bad = r.clone();
    // The factor is x, whose derivative is 1; claim 2.
    let two = q(&mut c, 2, 1);
    bad.levels[1].factors[0].derivative = t.rational(&mut c, 1, &two).unwrap();
    assert!(verify_tower_relations(&mut c, &t, 2, &inputs, &bad).is_err());
}

/// Q(x)(t1)(t2): t1 = log x, t2 = e^{t1/x}.
fn two_levels(c: &mut Ctx) -> Tower {
    let t = tower(c, Kind::Logarithmic);
    let x = t.generator(c, 1).unwrap();
    let x2 = t.embed(c, 1, 2, &x).unwrap();
    let t1 = t.generator(c, 2).unwrap();
    let argument = t.div(c, 2, &t1, &x2).unwrap();
    let rate = t.derive(c, 2, &argument).unwrap();
    let mut levels = t.levels.clone();
    levels.push(Level {
        kind: Kind::Exponential,
        argument,
        rule: rate,
        logarithm: false,
    });
    Tower::new(c, levels).unwrap()
}

#[test]
fn every_level_checks_without_producers() {
    let mut c = ctx();
    let t = two_levels(&mut c);
    let x = t.generator(&mut c, 1).unwrap();
    let x3 = t.embed(&mut c, 1, 3, &x).unwrap();
    let t1 = t.generator(&mut c, 2).unwrap();
    let t13 = t.embed(&mut c, 2, 3, &t1).unwrap();
    let t2 = t.generator(&mut c, 3).unwrap();
    let one = t.one(3);
    // Inputs mixing every level: 1/(x·t1), 1/(t2 + x), the rate of t2, and t1/(t2 − 1).
    let inv_x = t.inverse(&mut c, 3, &x3).unwrap();
    let a = t.div(&mut c, 3, &inv_x, &t13).unwrap();
    let b = t.add(&mut c, 3, &t2, &x3).unwrap();
    let b = t.inverse(&mut c, 3, &b).unwrap();
    let rate = t.embed(&mut c, 2, 3, &t.levels[1].rule).unwrap();
    let d = t.sub(&mut c, 3, &t2, &one).unwrap();
    let d = t.div(&mut c, 3, &t13, &d).unwrap();
    let inputs = vec![a.clone(), b, rate, d];
    let r = tower_relations(&mut c, &t, 3, &inputs).unwrap();
    assert_eq!(r.levels.len(), 3);
    let m = tower_membership(&mut c, &t, 3, &a).unwrap();
    let alpha = t.embed(&mut c, 1, 2, &x).unwrap();
    let res = hyperexponential_resonance(&mut c, &t, 3, &alpha).unwrap();
    let two = q(&mut c, 2, 1);
    let two = t.rational(&mut c, 2, &two).unwrap();
    let rule = t.levels[1].rule.clone();
    let proportional = t.mul(&mut c, 2, &two, &rule).unwrap();
    let ratio = hyperexponential_resonance(&mut c, &t, 3, &proportional).unwrap();
    assert!(ratio.relations.is_none());
    c.forbid_producers();
    verify_tower_relations(&mut c, &t, 3, &inputs, &r).unwrap();
    verify_membership(&mut c, &t, 3, &a, &m).unwrap();
    verify_resonance(&mut c, &t, 3, &alpha, &res).unwrap();
    verify_resonance(&mut c, &t, 3, &proportional, &ratio).unwrap();
    assert!(tower_relations(&mut c, &t, 3, &inputs).is_err());
    let mut bad = m.clone();
    bad.actual = !bad.actual;
    assert!(verify_membership(&mut c, &t, 3, &a, &bad).is_err());
    let mut bad = ratio.clone();
    bad.exponent = Some(q(&mut c, 3, 1));
    assert!(verify_resonance(&mut c, &t, 3, &proportional, &bad).is_err());
}
