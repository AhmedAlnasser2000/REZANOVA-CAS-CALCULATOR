// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_order::tests::{ctx, radical};
use crate::field::Ring;

#[test]
fn construction_paths_count_q_x_as_height_one() {
    let c = &mut ctx();
    let owner = radical(c, 2, &[0, 1]);
    let sources = construction_sources(c, &owner, 1).unwrap();
    let paths: Vec<&str> = sources.iter().map(|s| s.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "construction.2.coefficient.0",
            "construction.2.coefficient.1",
            "construction.2.coefficient.2",
            "construction.2.leading"
        ]
    );
    assert!(sources[3].nonzero && sources.iter().all(|s| s.level == 0));
    let list = conditions(c, &owner, 1, &sources).unwrap();
    // The leading coefficient's nonzero condition, then one denominator per Q(x) leaf.
    assert_eq!(list.len(), 5);
    assert_eq!(list[3].kind, ConditionKind::Nonzero);
    assert!(
        list.iter()
            .filter(|x| x.kind == ConditionKind::Denominator)
            .all(|x| x.value == owner.top().one())
    );
    verify_conditions(c, &owner, 1, &sources, &list).unwrap();
    assert!(verify_conditions(c, &owner, 1, &sources, &list[1..]).is_err());
}

#[test]
fn powers_by_binary_exponentiation() {
    let c = &mut ctx();
    let owner = radical(c, 2, &[0, 1]);
    let k = owner.top();
    let y = k.generator(c).unwrap();
    let y5 = function_power(c, &k, &y, &BigInt::from(5u64)).unwrap();
    let mut expected = k.one();
    for _ in 0..5 {
        expected = k.mul(c, &expected, &y).unwrap();
    }
    assert_eq!(y5, expected);
    assert_eq!(function_power(c, &k, &y, &BigInt::from(0u64)).unwrap(), k.one());
    let e = function_power(c, &k, &y, &BigInt::from(-1i64)).unwrap_err();
    assert_eq!(e.reason, "negative algebraic function power");
}
