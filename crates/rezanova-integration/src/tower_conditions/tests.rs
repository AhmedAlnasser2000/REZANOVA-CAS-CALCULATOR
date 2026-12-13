// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::field::Ring;
use crate::log_admission::build_logarithm;
use crate::rational::Rational;
use crate::tower_admission::CertifiedTower;
use crate::tower_field::{level_field, to_level};
use crate::tower_level::tower_residues;
use crate::tower_relations::qx;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

/// Q(x)(log x), by G2b's first-level admission.
fn log_x(c: &mut Ctx) -> CertifiedTower {
    let q = qx().unwrap();
    let x = q.ring.make(c, alloc::vec![Rational::zero(), Rational::one()]).unwrap();
    let x = q.make(c, &x, &q.ring.one()).unwrap();
    let Ok(field) = build_logarithm(c, &q, "t", &x).unwrap() else {
        panic!("log x is admitted")
    };
    CertifiedTower::first_level(c, FirstLevel::Logarithmic(field.admission)).unwrap()
}

#[test]
fn the_four_categories_by_path() {
    let mut c = ctx();
    let certified = log_x(&mut c);
    let t = certified.tower().clone();
    let field = level_field(&t, 2).unwrap();
    let g = t.generator(&mut c, 2).unwrap();
    let x = t.generator(&mut c, 1).unwrap();
    let x2 = t.embed(&mut c, 1, 2, &x).unwrap();
    // ∫ 1/(x·t) = log t.
    let xt = t.mul(&mut c, 2, &x2, &g).unwrap();
    let input = t.inverse(&mut c, 2, &xt).unwrap();
    let residual = to_level(&mut c, &field, &input).unwrap();
    let terms = tower_residues(&mut c, &field, &residual).unwrap().residue.terms;
    let p = FirstPrimitive {
        field_part: field.zero(),
        terms,
    };
    let cs = transcendental_conditions(&mut c, &certified, &input, Some((&field, &p))).unwrap();
    let entries = listed(&mut c, &cs, 100).unwrap();
    let find = |path: &str| entries.iter().find(|e| e.path == path).map(|e| e.category);
    assert_eq!(find("construction.2.argument.numerator"), Some(Category::Construction));
    assert_eq!(find("input"), Some(Category::OuterDenominator));
    assert_eq!(find("input.numerator.0"), Some(Category::CoefficientDenominator));
    assert_eq!(find("primitive.log.0.norm"), Some(Category::LogNorm));
    // The input's denominator in t is t itself.
    let den = entries.iter().find(|e| e.path == "input").unwrap();
    assert_eq!(den.value, g);
    // A subsidiary decision's conditions are all coefficient denominators, but the construction's.
    let sources = tower_sources(&mut c, &t, 2).unwrap();
    let raw = conditions(&mut c, &t, 2, &sources).unwrap();
    let sub = classify(&mut c, &t, (2, 2), &raw, Mode::Subsidiary).unwrap();
    for e in listed(&mut c, &sub, 100).unwrap() {
        assert_eq!(e.category, Category::Construction, "{}", e.path);
    }
}
