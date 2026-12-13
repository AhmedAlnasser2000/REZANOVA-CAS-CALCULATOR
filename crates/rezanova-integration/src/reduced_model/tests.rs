// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::reduced_curve::fixture::{ctx, elliptic};

#[test]
fn the_model_of_an_elliptic_curve() {
    let mut c = ctx();
    let model = elliptic(&mut c);
    assert_eq!(model.view.genus, 1);
    assert_eq!(model.global_functions.basis.len(), 1);
    let mut forged = model.clone();
    forged.view.genus = 2;
    assert!(verify_model(&mut c, &forged).is_err());
}
