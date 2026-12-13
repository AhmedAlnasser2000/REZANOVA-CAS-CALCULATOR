// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The range and derivative substrate: the TypeScript suite's cases (`composition.test.ts`, "range and derivative
//! substrate"), with its mpmath reference values.

use rezanova_bigint::BigInt;
use rezanova_contract::json::parse;

use crate::core::algebra::rational::rational;
use crate::core::execution::Ctx;
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::mathjson::{read_expression, write_expression};

use super::derivative::derivative;
use super::range::{XRange, excludes_zero, range_of};

fn store() -> ExpressionStore {
    ExpressionStore::new(Ctx::new(20_000_000_000, 1_000_000_000_000))
}

fn read(s: &mut ExpressionStore, json: &str) -> ExprId {
    read_expression(s, &parse(json).unwrap()).unwrap().unwrap()
}

fn point(s: &mut ExpressionStore, n: i64) -> XRange {
    let q = rational(&mut s.ctx, BigInt::from(n), BigInt::ONE).unwrap();
    XRange {
        lo: Some(q.clone()),
        hi: Some(q),
        lo_open: false,
        hi_open: false,
    }
}

/// The range is narrower than 10⁻¹⁵ and contains the reference value (to its last digit, ±1).
fn contains(r: &XRange, digits: &str) -> bool {
    let negative = digits.starts_with('-');
    let (int, frac) = digits.trim_start_matches('-').split_once('.').unwrap();
    let scale = BigInt::from(10).pow(frac.len() as u64);
    let mut v: BigInt = format!("{int}{frac}").parse().unwrap();
    if negative {
        v = -v;
    }
    let (Some(lo), Some(hi)) = (&r.lo, &r.hi) else {
        return false;
    };
    let one = BigInt::ONE;
    &lo.num * &scale <= (&v + &one) * &lo.den
        && (&v - &one) * &hi.den <= &hi.num * &scale
        && (&hi.num * &lo.den - &lo.num * &hi.den) * BigInt::from(10).pow(15) < &lo.den * &hi.den
}

#[test]
fn encloses_point_values_against_mpmath() {
    let mut s = store();
    let cases = [
        (
            r#"["Add",["Arctan","x"],["Exp","x"]]"#,
            1,
            "3.5036799918564935449759483171725382",
        ),
        (
            r#"["Add",["Sin",["Exp","x"]],["Sqrt",2]]"#,
            1,
            "1.8249948528760037442776982162280587",
        ),
        (
            r#"["Multiply",["Ln","x"],["Cos",["Add","x",-1]]]"#,
            3,
            "-0.45718402852104985218179874516352405",
        ),
    ];
    for (json, at, value) in cases {
        let f = read(&mut s, json);
        let p = point(&mut s, at);
        let r = range_of(&mut s, f, "x", &p, 64).unwrap();
        assert!(contains(&r, value), "{json} at {at}: {r:?}");
    }
}

#[test]
fn keeps_strict_kernel_bounds_on_unbounded_intervals() {
    let mut s = store();
    let line = XRange {
        lo: None,
        hi: None,
        lo_open: true,
        hi_open: true,
    };
    for (json, excludes) in [
        (r#"["Add",["Exp","x"],["Sin","x"],1]"#, true),
        (r#"["Add",["Power","x",2],["Cos","x"],1]"#, false),
        (r#"["Add",["Arctan","x"],2]"#, true),
    ] {
        let f = read(&mut s, json);
        assert_eq!(
            excludes_zero(&range_of(&mut s, f, "x", &line, 64).unwrap()),
            excludes,
            "{json}"
        );
    }
}

#[test]
fn differentiates_over_the_vocabulary() {
    let mut s = store();
    for (json, expected) in [
        (r#"["Add","x",["Sin","x"]]"#, r#"["Add",1,["Cos","x"]]"#),
        (
            r#"["Exp",["Power","x",2]]"#,
            r#"["Multiply",2,"x",["Exp",["Power","x",2]]]"#,
        ),
        (r#"["Arctan","x"]"#, r#"["Power",["Add",1,["Power","x",2]],-1]"#),
    ] {
        let f = read(&mut s, json);
        let d = derivative(&mut s, f, "x").unwrap().unwrap();
        let got = write_expression(&mut s, d).unwrap().to_text();
        let e = read(&mut s, expected);
        assert_eq!(got, write_expression(&mut s, e).unwrap().to_text(), "{json}");
    }
}
