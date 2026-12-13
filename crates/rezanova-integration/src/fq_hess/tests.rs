// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::field::Ring;
use crate::reduced_curve::fixture::{ctx, view};

#[test]
fn global_functions_are_the_constants_and_forgeries_are_refused() {
    let mut c = ctx();
    let v = view(&mut c);
    let space = solve_hess(
        &mut c,
        &v.finite.field,
        &v.finite.lattice,
        &v.infinity.field,
        &v.infinity.lattice,
    )
    .unwrap();
    assert_eq!(space.basis.len(), 1);
    let mut forged = space.clone();
    forged.weights[0] -= 1;
    assert!(
        verify_hess(
            &mut c,
            &v.finite.field,
            &v.finite.lattice,
            &v.infinity.field,
            &v.infinity.lattice,
            &forged
        )
        .is_err()
    );
    let mut forged = space.clone();
    forged.inverse[0][0] = v.finite.field.ring.zero();
    assert!(
        verify_hess(
            &mut c,
            &v.finite.field,
            &v.finite.lattice,
            &v.infinity.field,
            &v.infinity.lattice,
            &forged
        )
        .is_err()
    );
}
