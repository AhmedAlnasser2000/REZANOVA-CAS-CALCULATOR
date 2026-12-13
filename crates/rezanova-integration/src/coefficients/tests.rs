// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::linear::Outcome;
use crate::tower::{Kind, Level};
use alloc::vec;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn q(n: i64) -> Rational {
    Rational::integer(BigInt::from(n))
}

/// Q(x)(t) with t = log x.
fn tower(c: &mut Ctx) -> Tower {
    let empty = Tower { levels: Vec::new() };
    let x = empty.generator(c, 1).unwrap();
    let rule = empty.inverse(c, 1, &x).unwrap();
    Tower::new(
        c,
        vec![Level {
            kind: Kind::Logarithmic,
            argument: x,
            rule,
            logarithm: true,
        }],
    )
    .unwrap()
}

#[test]
fn constant_solutions_over_a_tower_field() {
    let mut c = ctx();
    let t = tower(&mut c);
    let (g, x) = (t.generator(&mut c, 2).unwrap(), t.generator(&mut c, 1).unwrap());
    let x2 = t.embed(&mut c, 1, 2, &x).unwrap();
    let one = t.one(2);
    let num = |c: &mut Ctx, k: i64| t.rational(c, 2, &q(k)).unwrap();
    // t·c1 + c2 = (2t + 3)·x/x: c = (2, 3), after clearing the denominator x.
    let (two, three) = (num(&mut c, 2), num(&mut c, 3));
    let two_t = t.mul(&mut c, 2, &two, &g).unwrap();
    let rhs = t.add(&mut c, 2, &two_t, &three).unwrap();
    let system = TowerSystem {
        columns: 2,
        matrix: vec![vec![g.clone(), one.clone()]],
        rhs: vec![rhs],
    };
    let solution = solve_tower_system(&mut c, &t, 2, &system).unwrap();
    assert_eq!(
        solution.outcome,
        Outcome::Consistent {
            particular: vec![q(2), q(3)],
            nullspace: vec![]
        }
    );
    // x·c = 1 has no constant solution.
    let system = TowerSystem {
        columns: 1,
        matrix: vec![vec![x2.clone()]],
        rhs: vec![one.clone()],
    };
    assert!(matches!(
        solve_tower_system(&mut c, &t, 2, &system).unwrap().outcome,
        Outcome::Inconsistent { .. }
    ));
    // (t/x)·c1 + (t/x)·c2 = 0: the line c1 = −c2.
    let tx = t.div(&mut c, 2, &g, &x2).unwrap();
    let system = TowerSystem {
        columns: 2,
        matrix: vec![vec![tx.clone(), tx]],
        rhs: vec![t.zero(2)],
    };
    assert_eq!(
        solve_tower_system(&mut c, &t, 2, &system).unwrap().outcome,
        Outcome::Consistent {
            particular: vec![q(0), q(0)],
            nullspace: vec![vec![q(-1), q(1)]]
        }
    );
}
