// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The rules of tidying, one by one (EQUATION-TIDY2 part 1).

use super::condition::{Tidied, shorter_condition};
use super::length::length;
use super::value::shorter_value;
use crate::core::parameters::surd::Under;
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::relation::{Condition, ConditionKind, Domain};
use crate::core::test_support::{read, store};
use ConditionKind::{Equal, Nonnegative, Nonzero, NotEqual, Positive};

type C = (ConditionKind, &'static str);

fn condition(s: &mut ExpressionStore, (kind, json): C) -> Condition {
    let e = read(s, json);
    match kind {
        Equal | NotEqual => Condition::binary(kind, e, s.integer(0).unwrap()),
        _ => Condition::unary(kind, e),
    }
}

/// Whether the tidied value of `json` beside `given` is `expected`, and stays it.
fn value_in(domain: Domain, given: &[C], json: &str, expected: &str) {
    let mut s = store();
    let (e, expected_id) = (read(&mut s, json), read(&mut s, expected));
    let known: Vec<Condition> = given.iter().map(|c| condition(&mut s, *c)).collect();
    let once = shorter_value(&mut s, e, &Under::new(&known, domain, &[])).unwrap();
    assert_eq!(once, expected_id, "{json}: {} is not {expected}", written(&s, once));
    let twice = shorter_value(&mut s, once, &Under::new(&known, domain, &[])).unwrap();
    assert_eq!(once, twice, "{json}: tidying twice changes it");
}

fn written(s: &ExpressionStore, e: ExprId) -> String {
    match s.node(e).clone() {
        Node::Symbol(n) => n,
        Node::Number(q) => q.text(),
        Node::Add(v) => format!("({})", v.iter().map(|x| written(s, *x)).collect::<Vec<_>>().join(" + ")),
        Node::Mul(v) => format!("({})", v.iter().map(|x| written(s, *x)).collect::<Vec<_>>().join("·")),
        Node::Pow { base, exponent } => format!("{}^{}", written(s, base), written(s, exponent)),
        other => format!("{other:?}"),
    }
}

fn value(given: &[C], json: &str, expected: &str) {
    value_in(Domain::Real, given, json, expected);
}

/// What `c` becomes beside `given`: `expected` compared with zero, or `None` for a condition that is decided.
fn tidied(given: &[C], c: C, expected: Option<&str>) -> Option<bool> {
    let mut s = store();
    let known: Vec<Condition> = given.iter().map(|c| condition(&mut s, *c)).collect();
    let (kind, json) = c;
    let c = condition(&mut s, c);
    let case = Under::new(&known, Domain::Real, &[]);
    let new = match shorter_condition(&mut s, &c, &case).unwrap() {
        Tidied::Always => return Some(true),
        Tidied::Never => return Some(false),
        Tidied::Is(c) => c,
    };
    assert_eq!(new.kind, kind);
    let e = read(&mut s, expected.expect("a condition that is decided"));
    // "= 0" and "≠ 0" say the same of −e.
    let sum = s.add(&[new.expr, e]).unwrap();
    let turned = s.number_value(sum).is_some_and(|q| q.num.is_zero());
    let same = new.expr == e || turned && matches!(kind, Equal | NotEqual | Nonzero);
    assert!(same, "{json}: {} is not {expected:?}", written(&s, new.expr));
    let Tidied::Is(again) = shorter_condition(&mut s, &new, &case).unwrap() else {
        panic!("tidying twice decides {json}");
    };
    assert_eq!(new.expr, again.expr, "tidying twice changes {json}");
    None
}

/// The owner's examples of 2026-12-24: every letter twice, every number and sign once.
#[test]
fn letters_count_twice() {
    let long = |json: &str| {
        let mut s = store();
        let e = read(&mut s, json);
        length(&mut s, e).unwrap()
    };
    for (open, product) in [
        (
            r#"["Subtract",["Multiply","g","m"],["Multiply","a","m"]]"#,
            r#"["Multiply","m",["Subtract","g","a"]]"#,
        ),
        (
            r#"["Add",["Multiply","a","b"],["Multiply","a","c"]]"#,
            r#"["Multiply","a",["Add","b","c"]]"#,
        ),
        (
            r#"["Subtract",["Multiply",["Power","b",2],"c"],"b"]"#,
            r#"["Multiply","b",["Subtract",["Multiply","b","c"],1]]"#,
        ),
        (
            r#"["Subtract",["Power","z",2],["Multiply","a","z"]]"#,
            r#"["Multiply","z",["Subtract","z","a"]]"#,
        ),
        (
            r#"["Add",["Power","c",2],["Power","d",2],["Multiply",-2,"c","d"],-4]"#,
            r#"["Multiply",["Add","d",["Negate","c"],-2],["Add","d",["Negate","c"],2]]"#,
        ),
    ] {
        assert!(
            long(product) < long(open),
            "{product}: {} {}",
            long(product),
            long(open)
        );
    }
    let squares = r#"["Subtract",["Power","r",2],["Power","b",2]]"#;
    let product = r#"["Multiply",["Subtract","r","b"],["Add","r","b"]]"#;
    assert!(long(squares) < long(product));
    // The names of the letters do not matter.
    assert_eq!(
        long(r#"["Add","a",["Power","b",2]]"#),
        long(r#"["Add","N_0",["Power","alpha",2]]"#)
    );
}

#[test]
fn numbers_come_out_of_roots_and_fractions() {
    let a = (Nonzero, r#""a""#);
    value(
        &[],
        r#"["Divide",["Add",["Sqrt",["Subtract",["Multiply",4,["Power","r",2]],["Multiply",4,["Power","b",2]]]],["Multiply",2,"a"]],2]"#,
        r#"["Add","a",["Sqrt",["Subtract",["Power","r",2],["Power","b",2]]]]"#,
    );
    value(
        &[a],
        r#"["Divide",["Add",["Multiply",-2,"b"],["Sqrt",["Subtract",["Multiply",4,["Power","b",2]],["Multiply",4,"a","c"]]]],["Multiply",2,"a"]]"#,
        r#"["Divide",["Add",["Negate","b"],["Sqrt",["Subtract",["Power","b",2],["Multiply","a","c"]]]],"a"]"#,
    );
    value(&[], r#"["Sqrt",12]"#, r#"["Multiply",2,["Sqrt",3]]"#);
    value(
        &[],
        r#"["Sqrt",["Add",["Multiply",8,"a"],["Multiply",8,"b"]]]"#,
        r#"["Multiply",2,["Sqrt",["Add",["Multiply",2,"a"],["Multiply",2,"b"]]]]"#,
    );
    value(
        &[],
        r#"["Root",["Add",["Multiply",8,"a"],["Multiply",16,"b"]],3]"#,
        r#"["Multiply",2,["Root",["Add","a",["Multiply",2,"b"]],3]]"#,
    );
    value(
        &[],
        r#"["Divide",["Subtract",4,["Sqrt",["Subtract",16,["Multiply",16,["Subtract",1,"a"]]]]],8]"#,
        r#"["Divide",["Subtract",1,["Sqrt","a"]],2]"#,
    );
    // Nothing gets shorter here: no square number, and a fraction under the root.
    for same in [
        r#"["Sqrt",["Add",["Multiply",2,"a"],["Multiply",2,"b"]]]"#,
        r#"["Sqrt",6]"#,
        r#"["Sqrt",["Subtract",["Divide",["Power","a",2],4],"b"]]"#,
        r#"["Add",["Multiply",2,"a"],["Multiply",2,"b"]]"#,
        r#"["Subtract",["Negate",["Divide","Pi",6]],["Multiply",2,"Pi","k"]]"#,
    ] {
        value(&[], same, same);
    }
}

#[test]
fn the_root_of_a_negative_number() {
    use Domain::{Complex, Real};
    let two_i = r#"["Multiply",2,"ImaginaryUnit"]"#;
    value_in(Complex, &[], r#"["Sqrt",-4]"#, two_i);
    value_in(
        Complex,
        &[],
        r#"["Negate",["Sqrt",-4]]"#,
        r#"["Multiply",-2,"ImaginaryUnit"]"#,
    );
    value_in(
        Complex,
        &[],
        r#"["Divide",["Add",2,["Sqrt",-12]],2]"#,
        r#"["Add",1,["Multiply","ImaginaryUnit",["Sqrt",3]]]"#,
    );
    value_in(Real, &[], r#"["Sqrt",-4]"#, r#"["Sqrt",-4]"#);
    let letter = r#"["Sqrt",["Negate","u"]]"#;
    value_in(Complex, &[], letter, letter);
}

#[test]
fn letters_stay_under_roots() {
    let root = r#"["Sqrt",["Multiply",["Power","a",2],"u"]]"#;
    value(&[], root, root);
    value(&[(Positive, r#""u""#)], root, root);
}

#[test]
fn a_letter_is_cancelled_only_where_it_is_not_zero() {
    let zero = r#"["Divide",["Multiply",0,"b"],"m"]"#;
    let sum = r#"["Divide",["Add",["Multiply","a","m"],["Multiply","k","m"]],"m"]"#;
    let m = (Nonzero, r#""m""#);
    value(&[m], zero, "0");
    value(&[m], sum, r#"["Add","a","k"]"#);
    value(&[], zero, zero);
    value(&[], sum, sum);
}

#[test]
fn conditions_lose_their_numbers() {
    assert_eq!(tidied(&[], (Equal, r#"["Multiply",4,"b"]"#), Some(r#""b""#)), None);
    assert_eq!(tidied(&[], (Nonzero, r#"["Divide","m",2]"#), Some(r#""m""#)), None);
    assert_eq!(tidied(&[], (Equal, "2"), None), Some(false));
    assert_eq!(tidied(&[], (NotEqual, "2"), None), Some(true));
    assert_eq!(tidied(&[], (Positive, "-2"), None), Some(false));
    let squares = r#"["Subtract",["Multiply",4,["Power","r",2]],["Multiply",4,["Power","b",2]]]"#;
    let short = r#"["Subtract",["Power","r",2],["Power","b",2]]"#;
    tidied(&[], (Positive, squares), Some(short));
}

#[test]
fn factors_go_where_the_case_shows_their_sign() {
    let a = r#""a""#;
    let sum = r#"["Add",["Multiply",4,"a","c"],["Multiply",4,"a","b"]]"#;
    let b_c = r#"["Add","b","c"]"#;
    tidied(&[(Positive, a)], (Positive, sum), Some(b_c));
    tidied(
        &[(Positive, r#"["Negate","a"]"#)],
        (Positive, sum),
        Some(r#"["Add",["Negate","b"],["Negate","c"]]"#),
    );
    tidied(
        &[(Nonzero, a)],
        (Positive, sum),
        Some(r#"["Multiply","a",["Add","b","c"]]"#),
    );
    tidied(&[(Nonzero, a)], (Equal, sum), Some(b_c));
    // A square, and a factor that is positive everywhere.
    let square = r#"["Multiply",["Power","a",2],["Add","b","c"]]"#;
    tidied(&[(Nonzero, a)], (Positive, square), Some(b_c));
    tidied(&[], (Positive, square), Some(square));
    let above = r#"["Multiply",["Add",["Power","a",2],1],["Add","b","c"]]"#;
    tidied(&[], (Positive, above), Some(b_c));
    tidied(&[], (Nonnegative, above), Some(b_c));
    // An energy with m ≠ 0, as the benchmark has it.
    let energy = r#"["Subtract",["Multiply",2,"E","m"],["Multiply",2,"g","h",["Power","m",2]]]"#;
    let short = r#"["Subtract","E",["Multiply","g","h","m"]]"#;
    tidied(&[(Nonzero, r#"["Divide","m",2]"#)], (Equal, energy), Some(short));
}

/// The sign of a product goes into the factor where it costs least; the square of a letter is under its order.
#[test]
fn a_negative_product_turns_a_factor_around() {
    let a = (Positive, r#"["Negate","a"]"#);
    let e = r#"["Multiply","a","b",["Subtract","c",["Multiply","b","d"]]]"#;
    let short = r#"["Multiply","b",["Subtract",["Multiply","b","d"],"c"]]"#;
    tidied(&[a], (Positive, e), Some(short));
}

/// A condition that gives a letter keeps giving it, and the same polynomial takes one form whatever its sign.
#[test]
fn solved_conditions_and_opposite_signs() {
    let a = (Positive, r#""a""#);
    let c = r#"["Subtract","c",["Divide",["Multiply",2,["Sqrt","b"]],["Multiply",9,"a"]]]"#;
    tidied(&[a], (Equal, c), Some(c));
    let one = r#"["Subtract",["Multiply",4,"a","c"],["Power","b",2]]"#;
    let other = r#"["Subtract",["Power","b",2],["Multiply",4,"a","c"]]"#;
    for e in [one, other] {
        tidied(&[], (Equal, e), Some(other));
        tidied(&[], (NotEqual, e), Some(other));
        tidied(&[], (Positive, e), Some(e));
    }
}

/// A function or a root is a letter of its own.
#[test]
fn conditions_with_functions() {
    let e = r#"["Subtract",["Multiply",3,"I"],["Multiply",3,"J",["Exp","q"]]]"#;
    tidied(
        &[],
        (NotEqual, e),
        Some(r#"["Subtract","I",["Multiply","J",["Exp","q"]]]"#),
    );
    let e = r#"["Multiply","a",["Sqrt","b"]]"#;
    tidied(&[(Positive, r#""a""#)], (Positive, e), Some(r#"["Sqrt","b"]"#));
}
