// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::field::{RationalField, Ring};
use crate::rational::Rational;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn q(n: i64) -> Rational {
    Rational::integer(BigInt::from(n))
}

#[test]
fn inverse_determinant_and_singularity_over_q() {
    let c = &mut ctx();
    let f = RationalField;
    let a = vec![vec![q(0), q(2), q(1)], vec![q(1), q(1), q(0)], vec![q(3), q(0), q(1)]];
    let Inversion::Inverse { inverse, first } = invert(c, &f, &a).unwrap() else {
        panic!("invertible")
    };
    let product = multiply(c, &f, &a, &inverse, 3).unwrap();
    assert_eq!(product[1], vec![q(0), q(1), q(0)]);
    // det = 0·(1) − 2·(1 − 0) + 1·(0 − 3) = −5.
    assert_eq!(determinant(c, &f, 3, &first).unwrap(), q(-5));
    let singular = vec![vec![q(1), q(2)], vec![q(2), q(4)]];
    let Inversion::Singular { kernel } = invert(c, &f, &singular).unwrap() else {
        panic!("singular")
    };
    assert!(kernel.iter().any(|v| !f.is_zero(v)));
    let bad = Inversion::Singular {
        kernel: vec![q(1), q(1)],
    };
    assert!(verify(c, &f, &singular, &bad).is_err());
    assert_eq!(transpose(c, &a, 3).unwrap()[0], vec![q(0), q(1), q(3)]);
}
