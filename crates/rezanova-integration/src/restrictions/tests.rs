// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use alloc::format;
use alloc::string::ToString;

use super::*;
use crate::execution::Limits;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Denominator {
    path: String,
    value: i64,
}

impl Restriction for Denominator {
    fn path(&self) -> &str {
        &self.path
    }
    fn with_path(&self, path: String) -> Self {
        Denominator {
            path,
            value: self.value,
        }
    }
}

fn leaf(value: i64) -> Restrictions<Denominator> {
    entry(Denominator {
        path: String::new(),
        value,
    })
}

fn equal(a: &Denominator, b: &Denominator) -> Res<()> {
    demand(a == b, Code::VerificationFailed, "fixture restriction identity")
}

#[test]
fn every_ordered_occurrence_with_its_relative_path() {
    let mut c = ctx();
    let l = leaf(3);
    let parts = vec![
        empty(),
        prefix(&mut c, "input.numerator.0", l.clone()).unwrap(),
        prefix(&mut c, "input.denominator.0", l).unwrap(),
    ];
    let root = concatenate(&mut c, parts).unwrap();
    let entries = materialize(&mut c, &root, 2).unwrap();
    let paths: Vec<_> = entries.iter().map(|e| (e.path.clone(), e.value)).collect();
    assert_eq!(
        paths,
        vec![
            ("input.numerator.0".to_string(), 3),
            ("input.denominator.0".to_string(), 3)
        ]
    );
    // A stop exhausts its context, as in TypeScript: it gets its own.
    assert!(matches!(
        materialize(&mut ctx(), &root, 1).unwrap_err().code,
        Code::Resource(_)
    ));
    assert!(some(&mut c, &root, |e| e.path.ends_with("denominator.0")).unwrap());
    assert!(!some(&mut c, &root, |e| e.value == 4).unwrap());
}

#[test]
fn billions_of_occurrences_are_checked_without_expansion() {
    let build = |c: &mut Ctx| {
        let mut node = leaf(1);
        for _ in 0..32 {
            let parts = vec![
                prefix(c, ".numerator.0", node.clone()).unwrap(),
                prefix(c, ".denominator.0", node).unwrap(),
            ];
            node = concatenate(c, parts).unwrap();
        }
        node
    };
    let mut c = ctx();
    let (a, b) = (build(&mut c), build(&mut c));
    // 2^32 occurrences, compared in linear work.
    verify(&mut c, &a, &b, equal).unwrap();
    assert!(matches!(
        materialize(&mut ctx(), &a, 2).unwrap_err().code,
        Code::Resource(_)
    ));
    // Mapping a shared subtree once per state keeps it shared: the depth of the prefix chain as the state.
    let mapped = map(
        &mut c,
        &a,
        0usize,
        |s| format!("{s}"),
        |s, _| s + 1,
        |_, e, s| {
            Ok(Denominator {
                path: e.path.clone(),
                value: e.value + *s as i64,
            })
        },
    )
    .unwrap();
    let (Node::Concat(parts), Node::Concat(_)) = (&*mapped, &*a) else {
        panic!("shape")
    };
    assert_eq!(parts.len(), 2);
}

#[test]
fn altered_paths_and_missing_coverage_are_rejected() {
    let mut c = ctx();
    let l = leaf(1);
    let expected = prefix(&mut c, "input", l.clone()).unwrap();
    for actual in [prefix(&mut c, "changed", l.clone()).unwrap(), empty(), leaf(1), leaf(2)] {
        assert_eq!(
            verify(&mut c, &expected, &actual, equal).unwrap_err().code,
            Code::VerificationFailed
        );
    }
    let two = concatenate(&mut c, vec![l.clone(), leaf(2)]).unwrap();
    let one = concatenate(&mut c, vec![l.clone()]).unwrap();
    assert!(verify(&mut c, &two, &one, equal).is_err());
    let same = concatenate(&mut c, vec![leaf(1), leaf(2)]).unwrap();
    verify(&mut c, &two, &same, equal).unwrap();
}
