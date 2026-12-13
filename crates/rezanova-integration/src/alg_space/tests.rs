// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::{Scope, integral_basis};
use crate::alg_derivative::differentiate;
use crate::alg_model::integral_model;
use crate::alg_order::tests::{ctx, radical};
use crate::nf_present::{present, presentation_embedding};

#[test]
fn the_constants_of_typescripts_three_curves() {
    let c = &mut ctx();
    for (p, dimension) in [(&[0i64, 1][..], 1usize), (&[0, 0, 2][..], 2), (&[0, 0, 0, 1][..], 1)] {
        let owner = radical(c, 2, p);
        let presentation = present(c, &owner, 1).unwrap();
        let field = &presentation.field;
        let finite = integral_model(c, field, false).unwrap();
        let infinity = integral_model(c, field, true).unwrap();
        let a = integral_basis(c, &finite, Scope::Outside).unwrap();
        let b = integral_basis(c, &infinity, Scope::Outside).unwrap();
        let space = constant_space(c, field, &finite, &a.maximal, &infinity, &b.maximal).unwrap();
        verify_constant_space(c, field, &finite, &a.maximal, &infinity, &b.maximal, &space).unwrap();
        assert_eq!(space.basis.len(), dimension, "{p:?}");
        let embedding = presentation_embedding(c, &owner.top(), &presentation).unwrap();
        for v in &space.basis {
            let native = embedding.map(c, &field.top(), &owner.top(), v).unwrap();
            let d = differentiate(c, &owner, 1, &native).unwrap();
            assert!(owner.top().is_zero(&d.value), "{p:?}");
        }
        let mut forged = space.clone();
        forged.basis.clear();
        assert!(verify_constant_space(c, field, &finite, &a.maximal, &infinity, &b.maximal, &forged).is_err());
    }
}
