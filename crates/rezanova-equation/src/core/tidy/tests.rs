// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The rules of tidying, one by one (EQUATION-TIDY2 part 1).

use super::condition::{Tidied, shorter_condition};
use super::length::length;
use super::shorter_cases;
use super::value::shorter_value;
use crate::core::parameters::surd::Under;
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::relation::{Condition, ConditionKind, Domain};
use crate::core::representation::solution_set::{Case, PointValue, SolutionSet};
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
        r#"["Divide",["Sqrt",["Multiply",-24,["Subtract",["Power","y",2],4]]],6]"#,
        r#"["Divide",["Sqrt",["Subtract",24,["Multiply",6,["Power","y",2]]]],3]"#,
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
    // −(−1 − 2b − √c)/2: a minus in front of a sum of minuses.
    value(
        &[],
        r#"["Divide",["Negate",["Subtract",-1,["Multiply",2,"b"],["Sqrt","c"]]],2]"#,
        r#"["Divide",["Add",1,["Multiply",2,"b"],["Sqrt","c"]],2]"#,
    );
    // A minus in front of a sum under the root, with a number that has no square.
    value(
        &[],
        r#"["Sqrt",["Multiply",-6,["Subtract",["Negate","a"],"b"]]]"#,
        r#"["Sqrt",["Add",["Multiply",6,"a"],["Multiply",6,"b"]]]"#,
    );
    value(
        &[],
        r#"["Sqrt",["Multiply",-8,["Subtract",["Negate","a"],"b"]]]"#,
        r#"["Multiply",2,["Sqrt",["Add",["Multiply",2,"a"],["Multiply",2,"b"]]]]"#,
    );
    // −(−45 − 90n) is 45 + 90n, not 45(1 + 2n), and 2πk + π/6 does not become (12πk + π)/6.
    value(
        &[],
        r#"["Negate",["Subtract",-45,["Multiply",90,"n"]]]"#,
        r#"["Add",45,["Multiply",90,"n"]]"#,
    );
    value(
        &[],
        r#"["Subtract",1,["Add",["Multiply",2,"Pi","k"],["Divide","Pi",6]]]"#,
        r#"["Add",1,["Multiply",-2,"Pi","k"],["Divide","Pi",-6]]"#,
    );
    // Nothing gets shorter here: no square number, and a fraction under the root.
    for same in [
        r#"["Multiply",2,["Add","k",["Rational",1,6]]]"#,
        r#"["Multiply",2,["Add",["Multiply",4,"a"],["Multiply",6,"b"]]]"#,
        r#"["Subtract",["Multiply",-6,["Sqrt",3]],10]"#,
        r#"["Negate",["Divide",["Add",1,["Multiply",2,["Power","a",2]]],["Subtract",["Power","a",2],1]]]"#,
        r#"["Add",1,["Multiply",2,["Add","a","b"]]]"#,
        r#"["Root",["Multiply",["Rational",-1,34],["Subtract",-25,["Power","z",2]]],3]"#,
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
    // The principal cube root of −8 is 1 + i√3.
    value_in(Complex, &[], r#"["Root",-8,3]"#, r#"["Root",-8,3]"#);
    let letter = r#"["Sqrt",["Negate","u"]]"#;
    value_in(Complex, &[], letter, letter);
}

/// A minus goes into a sum in a divisor too: −1/(−1 − a) = 1/(1 + a), −fu/(f − u) = fu/(u − f). An even power has no
/// sign to give.
#[test]
fn a_minus_goes_into_a_divisor() {
    value(
        &[],
        r#"["Divide",-1,["Subtract",-1,"a"]]"#,
        r#"["Divide",1,["Add",1,"a"]]"#,
    );
    value(
        &[],
        r#"["Divide",["Multiply",-1,"f","u"],["Subtract","f","u"]]"#,
        r#"["Divide",["Multiply","f","u"],["Subtract","u","f"]]"#,
    );
    let cube = r#"["Divide",-1,["Power",["Subtract","f","u"],3]]"#;
    value(&[], cube, r#"["Divide",1,["Power",["Subtract","u","f"],3]]"#);
    let square = r#"["Divide",-1,["Power",["Subtract","f","u"],2]]"#;
    value(&[], square, square);
    let root = r#"["Divide",-1,["Sqrt",["Subtract","f","u"]]]"#;
    value(&[], root, root);
    // x = −√c/(a − b) stands beside x = √c/(a − b): the two are read as a pair.
    let pair = r#"["Divide",["Negate",["Sqrt","c"]],["Subtract","a","b"]]"#;
    value(&[], pair, pair);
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
    // What is left is made shorter too: (1 − a)/(1 − a²) is first −1/(−1 − a).
    let square = r#"["Subtract",1,["Power","a",2]]"#;
    value(
        &[(Nonzero, square)],
        &format!(r#"["Divide",["Subtract",1,"a"],{square}]"#),
        r#"["Divide",1,["Add",1,"a"]]"#,
    );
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
    // Below a fraction line the same: b/a² > 0 says nothing about the sign of a.
    let square = r#"["Divide","b",["Power","a",2]]"#;
    tidied(&[], (Positive, square), Some(square));
    let odd = r#"["Divide","b",["Power","a",3]]"#;
    tidied(&[], (Positive, odd), Some(r#"["Divide","b","a"]"#));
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
    let known = [a, (Positive, r#""b""#), (Positive, r#""d""#), (Positive, r#""k""#)];
    let c = r#"["Add","c",["Divide",["Sqrt","b"],"a"],["Divide",["Sqrt","d"],"a"],["Divide",["Sqrt","k"],"a"]]"#;
    tidied(&known, (Equal, c), Some(c));
    let one = r#"["Subtract",["Multiply",4,"a","c"],["Power","b",2]]"#;
    let other = r#"["Subtract",["Power","b",2],["Multiply",4,"a","c"]]"#;
    for e in [one, other] {
        tidied(&[], (Equal, e), Some(other));
        tidied(&[], (NotEqual, e), Some(other));
        tidied(&[], (Positive, e), Some(e));
    }
}

/// What a condition is solved for is written as a product where that is shorter, and its common number stays.
#[test]
fn the_value_of_a_solved_condition() {
    let open = r#"["Subtract","I",["Multiply",["Power","b",2],"g"],["Multiply","c","g","v"]]"#;
    let short = r#"["Subtract","I",["Multiply","g",["Add",["Power","b",2],["Multiply","c","v"]]]]"#;
    let square = r#"["Add","c",["Negate",["Divide",["Multiply","a","b"],2]],["Divide",["Power","a",2],4],["Divide",["Power","b",2],4]]"#;
    let short_square = r#"["Add","c",["Divide",["Power",["Subtract","a","b"],2],4]]"#;
    for kind in [Equal, NotEqual, Positive] {
        tidied(&[], (kind, open), Some(short));
        tidied(&[], (kind, short), Some(short));
        tidied(&[], (kind, square), Some(short_square));
        // A number in front of the letter changes nothing: (a − b)² + 4c.
        tidied(
            &[],
            (
                kind,
                r#"["Add",["Multiply",4,"c"],["Multiply",-2,"a","b"],["Power","a",2],["Power","b",2]]"#,
            ),
            Some(r#"["Add",["Multiply",4,"c"],["Power",["Subtract","a","b"],2]]"#),
        );
    }
    tidied(
        &[],
        (
            Positive,
            r#"["Add",["Multiply",-4,"c"],["Multiply",2,"a","b"],["Negate",["Power","a",2]],["Negate",["Power","b",2]]]"#,
        ),
        Some(r#"["Add",["Multiply",-4,"c"],["Negate",["Power",["Subtract","a","b"],2]]]"#),
    );
    // The common number is that of the whole sum, multiplied out: a(2b + 2d) + 4ac − 6a.
    tidied(
        &[],
        (
            Equal,
            r#"["Add","E",["Multiply","a",["Add",["Multiply",2,"b"],["Multiply",2,"d"]]],["Multiply",4,"a","c"],["Multiply",-6,"a"]]"#,
        ),
        Some(r#"["Add","E",["Multiply",2,"a",["Add","b",["Multiply",2,"c"],"d",-3]]]"#),
    );
    // r² − b² is shorter than (r − b)(r + b).
    let stays = r#"["Add","c",["Subtract",["Power","r",2],["Power","b",2]]]"#;
    tidied(&[], (Equal, stays), Some(stays));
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

/// The conditions of one case and what they become; `None` for a case that cannot hold.
fn conditions(given: &[C], list: &[C], expected: Option<&[C]>) {
    let everywhere = |s: &ExpressionStore, c: &Condition| format!("{} {}", c.kind.name(), written(s, c.expr));
    let mut orders = vec![list.to_vec(), list.to_vec()];
    orders[1].reverse();
    // Whatever the order in which they are written.
    for list in orders {
        let mut s = store();
        let given: Vec<Condition> = given.iter().map(|c| condition(&mut s, *c)).collect();
        let case = Case {
            conditions: list.iter().map(|c| condition(&mut s, *c)).collect(),
            set: SolutionSet::Truth(true),
        };
        let new = shorter_cases(&mut s, Domain::Real, &given, &[case]).unwrap();
        let Some(expected) = expected else {
            assert!(new.cases.is_empty() && new.leads_to == [None], "{list:?} can hold");
            continue;
        };
        let mut found: Vec<String> = new.cases[0].conditions.iter().map(|c| everywhere(&s, c)).collect();
        let mut expected: Vec<String> = expected
            .iter()
            .map(|c| {
                let c = condition(&mut s, *c);
                everywhere(&s, &c)
            })
            .collect();
        found.sort();
        expected.sort();
        assert_eq!(found, expected, "{list:?}");
    }
}

/// The benchmark's traps: J = 0 twice, kT ≠ 0 where k and T are positive, a case that cannot hold.
#[test]
fn a_case_keeps_only_what_it_needs() {
    let (j, q) = ((Equal, r#""J""#), (Equal, r#""q""#));
    let kt = (Nonzero, r#"["Multiply","k","T"]"#);
    let with_j = (
        Equal,
        r#"["Add","I",["Negate",["Multiply","J",["Subtract",["Exp","q"],1]]],["Negate","G"]]"#,
    );
    let without = (Equal, r#"["Subtract","I","G"]"#);
    conditions(&[], &[j, with_j, kt], Some(&[j, without, kt]));
    conditions(&[], &[q, with_j, kt], Some(&[q, without, kt]));
    conditions(&[(Positive, r#""k""#), (Positive, r#""T""#)], &[j, kt], Some(&[j]));
    // F = 0 beside FGmn > 0, and 2 = 0.
    conditions(&[], &[(Equal, r#""F""#), (Positive, r#"["Multiply","F","G"]"#)], None);
    conditions(&[], &[j, (Equal, "2")], None);
    conditions(&[], &[(Positive, r#""a""#), (Positive, r#"["Subtract",-1,"a"]"#)], None);
}

/// No two of these conditions exclude each other, and all three do.
#[test]
fn a_case_that_cannot_hold_goes() {
    let (a, b) = ((Positive, r#""a""#), (Positive, r#""b""#));
    let sum = (Positive, r#"["Add","c",["Negate","a"],["Negate","b"]]"#);
    let c = (Positive, r#"["Negate","c"]"#);
    conditions(&[], &[a, b, sum, c], None);
    // Conditions with roots are not used one beside the other, only all together.
    let above = (Positive, r#"["Subtract",["Sqrt","a"],"b"]"#);
    let below = (Positive, r#"["Subtract","b",["Add",["Sqrt","a"],1]]"#);
    conditions(&[], &[above, below], None);
}

/// 2a = 1 gives a = 1/2, and a = 0 gives b = c, which then goes into the last condition.
#[test]
fn equations_go_into_the_rest() {
    let half = (Equal, r#"["Subtract",["Multiply",2,"a"],1]"#);
    let other = (Nonzero, r#"["Subtract",["Multiply",2,"a","b"],"c"]"#);
    conditions(&[], &[half, other], Some(&[half, (Nonzero, r#"["Subtract","c","b"]"#)]));
    let a = (Equal, r#""a""#);
    let b = (Equal, r#"["Add","b",["Negate","c"],"a"]"#);
    let d = (Nonzero, r#"["Add","d","b",["Negate","c"]]"#);
    conditions(
        &[],
        &[a, b, d],
        Some(&[a, (Equal, r#"["Subtract","b","c"]"#), (Nonzero, r#""d""#)]),
    );
}

/// E = ghm beside E > 0: ghm > 0 is longer.
#[test]
fn equations_go_in_only_where_that_is_shorter() {
    let e = (Equal, r#"["Subtract","E",["Multiply","g","h","m"]]"#);
    let above = (Positive, r#""E""#);
    conditions(&[], &[e, above], Some(&[e, above]));
}

/// The value of x in the one case `list`, tidied.
fn value_beside(list: &[C], x: &str, expected: &str) {
    let mut s = store();
    let (x, expected) = (read(&mut s, x), read(&mut s, expected));
    let case = one_value(&mut s, list, x);
    let new = shorter_cases(&mut s, Domain::Real, &[], &[case]).unwrap();
    let SolutionSet::Finite { points, .. } = &new.cases[0].set else {
        panic!("another kind of set");
    };
    let PointValue::Expression(found) = points[0][0] else {
        panic!("a number");
    };
    assert_eq!(
        found,
        expected,
        "{} is not {}",
        written(&s, found),
        written(&s, expected)
    );
}

fn one_value(s: &mut ExpressionStore, list: &[C], x: ExprId) -> Case {
    Case {
        conditions: list.iter().map(|c| condition(s, *c)).collect(),
        set: SolutionSet::Finite {
            variables: vec!["x".to_string()],
            points: vec![vec![PointValue::Expression(x)]],
        },
    }
}

/// A case's equation goes into its values where that is shorter: J = 0, but not E = ghm for E.
#[test]
fn equations_go_into_the_values() {
    let sum = r#"["Add",["Multiply","J","k"],"c"]"#;
    value_beside(&[(Equal, r#""J""#)], sum, r#""c""#);
    let e = (Equal, r#"["Subtract","E",["Multiply","g","h","m"]]"#);
    value_beside(&[e], r#"["Add","E",1]"#, r#"["Add","E",1]"#);
    let value = r#"["Subtract",["Add","E","k"],["Multiply","g","h","m"]]"#;
    value_beside(&[e], value, r#""k""#);
}

/// Two cases that become the same are shown once.
#[test]
fn equal_cases_are_one() {
    let mut s = store();
    let x = read(&mut s, r#""c""#);
    let cases = [r#"["Multiply",4,"b"]"#, r#""b""#].map(|b| one_value(&mut s, &[(Equal, b)], x));
    let new = shorter_cases(&mut s, Domain::Real, &[], &cases).unwrap();
    assert_eq!((new.cases.len(), new.leads_to), (1, vec![Some(0), Some(0)]));
}

/// Two equal conditions imply each other, and one stays.
#[test]
fn one_of_two_equal_conditions_stays() {
    let a = (Equal, r#""a""#);
    conditions(&[], &[a, a], Some(&[a]));
    conditions(&[], &[a, (Equal, r#"["Multiply",5,"a"]"#)], Some(&[a]));
    let b = (Nonzero, r#""b""#);
    let square = (Positive, r#"["Power","b",2]"#);
    conditions(&[], &[b, b, square], Some(&[b]));
    conditions(&[], &[square], Some(&[b]));
}

/// A square is not negative.
#[test]
fn squares_have_a_sign() {
    let squares = |sign: &'static str| {
        let product = r#"["Multiply",["Power","a",2],["Power",["Subtract","b",1],2]]"#;
        if sign == "+" {
            product
        } else {
            r#"["Negate",["Multiply",["Power","a",2],["Power",["Subtract","b",1],2]]]"#
        }
    };
    let product = r#"["Multiply","a",["Subtract","b",1]]"#;
    conditions(&[], &[(Positive, squares("+"))], Some(&[(Nonzero, product)]));
    conditions(&[], &[(Nonnegative, squares("+"))], Some(&[]));
    conditions(&[], &[(Positive, squares("-"))], None);
    conditions(&[], &[(Nonnegative, squares("-"))], Some(&[(Equal, product)]));
    // ln(a)² ≥ 0 says that a > 0.
    let ln = (Nonnegative, r#"["Power",["Ln","a"],2]"#);
    conditions(&[], &[ln], Some(&[ln]));
}

/// Dolzmann and Sturm's order: from x > 0 ∧ y > 0 ∧ xy > 0 the long one goes; from xy > 0 ∧ x > 0 the shorter y > 0 is
/// not made up.
#[test]
fn the_longest_condition_goes_first() {
    let (x, y) = ((Positive, r#""a""#), (Positive, r#""b""#));
    conditions(&[], &[x, y, (Positive, r#"["Multiply","a","b"]"#)], Some(&[x, y]));
    conditions(
        &[],
        &[(Nonzero, r#""a""#), (Positive, r#"["Multiply","a","b"]"#)],
        Some(&[(Positive, r#"["Multiply","a","b"]"#)]),
    );
}

/// Whether eᵃ = a + 2 happens for a > 0 is not decided here, so the condition stays.
#[test]
fn an_open_question_drops_nothing() {
    let a = (Positive, r#""a""#);
    let open = (Nonzero, r#"["Add",["Exp","a"],["Negate","a"],-2]"#);
    conditions(&[], &[a, open], Some(&[a, open]));
}

/// A root needs a > 0, and a > 0 is still written: only plain conditions make another one needless.
#[test]
fn a_root_does_not_hide_a_condition() {
    let a = (Nonnegative, r#""a""#);
    let c = (Equal, r#"["Subtract","c",["Sqrt","a"]]"#);
    conditions(&[], &[a, c], Some(&[a, c]));
}

/// Powers and products of sums are multiplied out where that is shorter: (2a + 1)² − 4(a² + a + 1) is −3.
#[test]
fn a_polynomial_is_multiplied_out_where_that_is_shorter() {
    let square = r#"["Power",["Add",1,["Multiply",2,"a"]],2]"#;
    let rest = r#"["Multiply",-4,["Add",1,"a",["Power","a",2]]]"#;
    value(&[], &format!(r#"["Add",{square},{rest}]"#), "-3");
    let part = r#"["Multiply","c",["Subtract","a","b"]]"#;
    value(
        &[],
        &format!(r#"["Add",{part},["Multiply","b","c"]]"#),
        r#"["Multiply","a","c"]"#,
    );
    // Longer, so it stays.
    let kept = r#"["Add",["Power",["Subtract","b","c"],2],"a"]"#;
    value(&[], kept, kept);
    // ln a needs a > 0: it is not taken away.
    let gone = r#"["Add",["Multiply","b",["Subtract",["Ln","a"],1]],["Multiply",-1,"b",["Ln","a"]]]"#;
    value(&[], gone, gone);
}

/// A whole power of a root where the root is defined: (√u)² is u, also after a number came out of the root, and
/// inside another root. Where the root is not known to be defined it stays.
#[test]
fn a_square_of_a_root_is_its_radicand_where_the_root_is_defined() {
    let negative_a: &[C] = &[(Positive, r#"["Multiply",-1,"a"]"#)];
    let root_4a = r#"["Power",["Multiply",-4,"a"],["Rational",1,2]]"#;
    value(
        negative_a,
        &format!(r#"["Power",{root_4a},2]"#),
        r#"["Multiply",-4,"a"]"#,
    );
    let root_a = r#"["Power",["Multiply",-1,"a"],["Rational",1,2]]"#;
    let inner = format!(r#"["Add",["Multiply",-4,"a"],["Multiply",-3,["Power",{root_a},2]]]"#);
    value(negative_a, &format!(r#"["Power",{inner},["Rational",1,2]]"#), root_a);
    let mut s = store();
    let e = read(&mut s, &format!(r#"["Power",{root_a},2]"#));
    let once = shorter_value(&mut s, e, &Under::new(&[], Domain::Real, &[])).unwrap();
    assert_eq!(once, e, "(√(−a))² is not −a where a > 0: {}", written(&s, once));
}

/// One sign for one polynomial: m ≥ 0 and m ≠ 0 become m > 0, and m ≤ 0 with m ≠ 0 becomes m < 0.
#[test]
fn a_sign_and_a_nonzero_on_one_polynomial_are_one_sign() {
    for (sign, expected) in [
        (r#""m""#, r#""m""#),
        (r#"["Multiply",-1,"m"]"#, r#"["Multiply",-1,"m"]"#),
    ] {
        let mut s = store();
        let given = [
            condition(&mut s, (Nonnegative, sign)),
            condition(&mut s, (Nonzero, r#""m""#)),
        ];
        let x = read(&mut s, r#""x""#);
        let case = Case {
            conditions: given.to_vec(),
            set: SolutionSet::Finite {
                variables: vec!["x".into()],
                points: vec![vec![PointValue::Expression(x)]],
            },
        };
        let new = shorter_cases(&mut s, Domain::Real, &[], &[case]).unwrap();
        let positive = condition(&mut s, (Positive, expected));
        assert_eq!(new.cases[0].conditions, vec![positive]);
    }
}
