// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::restrictions::materialize;
use crate::tower::{Kind, Level};

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

/// Q(x)(t) with t = log x.
fn log_tower(c: &mut Ctx) -> Tower {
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

fn listed(c: &mut Ctx, t: &Tower, cs: &Conditions) -> Vec<(ConditionKind, String, String)> {
    materialize(c, cs, 100)
        .unwrap()
        .into_iter()
        .map(|e| (e.kind, e.path, t.text(c, &e.value).unwrap()))
        .collect()
}

#[test]
fn every_coefficient_path_and_the_construction() {
    let mut c = ctx();
    let t = log_tower(&mut c);
    let x = t.generator(&mut c, 1).unwrap();
    let g = t.generator(&mut c, 2).unwrap();
    let x2 = t.embed(&mut c, 1, 2, &x).unwrap();
    // a = 1/(x·t + x): its view is (1/x)/(t + 1).
    let xt = t.mul(&mut c, 2, &x2, &g).unwrap();
    let bottom = t.add(&mut c, 2, &xt, &x2).unwrap();
    let a = t.inverse(&mut c, 2, &bottom).unwrap();
    let mut sources = tower_sources(&mut c, &t, 2).unwrap();
    sources.push(ConditionSource {
        path: String::from("request.a"),
        height: 2,
        value: a,
        nonzero: false,
    });
    let cs = conditions(&mut c, &t, 2, &sources).unwrap();
    let one = t.text(&mut c, &t.one(2)).unwrap();
    let x_text = t.text(&mut c, &x2).unwrap();
    let t_plus_1 = t.add(&mut c, 2, &g, &t.one(2)).unwrap();
    let t_plus_1 = t.text(&mut c, &t_plus_1).unwrap();
    let d = ConditionKind::Denominator;
    let expected = vec![
        (d, String::from("construction.2.rate"), x_text.clone()),
        (
            ConditionKind::LogarithmArgument,
            String::from("construction.2.argument"),
            x_text.clone(),
        ),
        (d, String::from("construction.2.argument"), one.clone()),
        (d, String::from("request.a"), t_plus_1),
        (d, String::from("request.a.numerator.0"), x_text),
        (d, String::from("request.a.denominator.0"), one.clone()),
        (d, String::from("request.a.denominator.1"), one),
    ];
    assert_eq!(listed(&mut c, &t, &cs), expected);
}

#[test]
fn a_zero_logarithm_argument_is_refused() {
    let mut c = ctx();
    let t = log_tower(&mut c);
    let source = ConditionSource {
        path: String::from("p"),
        height: 1,
        value: t.zero(1),
        nonzero: true,
    };
    assert!(conditions(&mut c, &t, 2, &[source]).is_err());
}
