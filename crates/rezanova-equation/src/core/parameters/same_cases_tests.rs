// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The comparison of an answer with its tidied form: right forms are accepted, and every trap of the outside review
//! (the gate's dossier, `review-evaluation.md` §2 and §6) is refused.

use super::says_the_same;
use crate::core::execution::Res;
use crate::core::periodic::families::full_line;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Condition, ConditionKind, Domain};
use crate::core::representation::solution_set::{Case, PointValue, SolutionSet};
use crate::core::test_support::{read, store};
use ConditionKind::{Equal, Nonnegative, Nonzero, NotEqual, Positive};

type C = (ConditionKind, &'static str);
type L = (&'static [C], &'static str);

fn conditions(s: &mut ExpressionStore, list: &[C]) -> Vec<Condition> {
    list.iter()
        .map(|(k, json)| {
            let e = read(s, json);
            let zero = s.integer(0).unwrap();
            match k {
                Equal | NotEqual => Condition::binary(*k, e, zero),
                _ => Condition::unary(*k, e),
            }
        })
        .collect()
}

/// A set by its text: `all`, `none`, or the values of x between bars.
fn set(s: &mut ExpressionStore, text: &str) -> SolutionSet {
    let variables = vec!["x".to_string()];
    match text {
        "all" => SolutionSet::Intervals {
            variables,
            intervals: vec![full_line()],
        },
        "none" => SolutionSet::Finite {
            variables,
            points: Vec::new(),
        },
        values => SolutionSet::Finite {
            variables,
            points: values
                .split('|')
                .map(|v| vec![PointValue::Expression(read(s, v))])
                .collect(),
        },
    }
}

fn cases(s: &mut ExpressionStore, list: &[L]) -> Vec<Case> {
    list.iter()
        .map(|(c, x)| Case {
            conditions: conditions(s, c),
            set: set(s, x),
        })
        .collect()
}

fn compare(domain: Domain, given: &[C], before: &[L], after: &[L], leads_to: &[Option<usize>]) -> Res<bool> {
    let mut s = store();
    let given = conditions(&mut s, given);
    let (before, after) = (cases(&mut s, before), cases(&mut s, after));
    says_the_same(&mut s, domain, &given, &before, &after, leads_to)
}

/// Over ℝ, case by case.
fn same(given: &[C], before: &[L], after: &[L]) -> bool {
    let to: Vec<_> = (0..before.len()).map(Some).collect();
    compare(Domain::Real, given, before, after, &to).unwrap()
}

const M: &str = r#""m""#;
const E_GHM: &str = r#"["Subtract","E",["Multiply","g","h","m"]]"#;
const E_GH: &str = r#"["Subtract","E",["Multiply","g","h"]]"#;
const M_E_GH: &str = r#"["Multiply","m",["Subtract","E",["Multiply","g","h"]]]"#;

#[test]
fn cancelling_needs_the_sign() {
    let before: &[L] = &[(&[(Positive, M_E_GH), (Nonzero, M)], "1")];
    let after: &[L] = &[(&[(Positive, E_GH), (Nonzero, M)], "1")];
    assert!(!same(&[], before, after));
    assert!(same(&[(Positive, M)], before, after));
    // Beside m ≠ 0 the sign does not matter for an equation.
    let before: &[L] = &[(&[(Equal, M_E_GH), (Nonzero, M)], "1")];
    let after: &[L] = &[(&[(Equal, E_GH), (Nonzero, M)], "1")];
    assert!(same(&[], before, after));
    let after: &[L] = &[(&[(Equal, E_GH)], "1")];
    assert!(!same(&[], before, after));
}

const I_J: &str = r#"["Subtract","I","J"]"#;
const I_J_Q: &str = r#"["Subtract","I",["Add","J",["Divide","q","k"]]]"#;
const I_J_EXP: &str = r#"["Subtract","I",["Multiply","J",["Exp",["Divide","q",["Multiply","k","T"]]]]]"#;
const KT: &str = r#"["Multiply","k","T"]"#;
const Q: &str = r#""q""#;
const K: &str = r#""k""#;

#[test]
fn lost_conditions_are_refused() {
    let before: &[L] = &[
        (&[(Equal, I_J_Q), (Equal, Q), (Nonzero, K)], "all"),
        (&[(Equal, K)], "none"),
    ];
    let kept: &[L] = &[
        (&[(Equal, I_J), (Equal, Q), (Nonzero, K)], "all"),
        (&[(Equal, K)], "none"),
    ];
    assert!(same(&[], before, kept));
    let lost: &[L] = &[(&[(Equal, I_J), (Equal, Q)], "all"), (&[(Equal, K)], "none")];
    assert!(!same(&[], before, lost));
    // The same with an exponential, whose exponent is what has no value.
    let before: &[L] = &[(&[(Equal, I_J_EXP), (Equal, Q), (Nonzero, KT)], "all")];
    assert!(same(
        &[],
        before,
        &[(&[(Equal, I_J), (Equal, Q), (Nonzero, KT)], "all")]
    ));
    assert!(!same(&[], before, &[(&[(Equal, I_J), (Equal, Q)], "all")]));
    // a ≠ 0 and 0/a = 0, one after the other.
    let before: &[L] = &[(
        &[(Nonzero, r#""a""#), (Equal, r#"["Divide",["Subtract","b","b"],"a"]"#)],
        "1",
    )];
    assert!(same(&[], before, &[(&[(Nonzero, r#""a""#)], "1")]));
    assert!(!same(&[], before, &[(&[], "1")]));
}

/// The old list says nothing about k = 0, and the new one claims a solution there: no old case contradicts it.
#[test]
fn a_case_where_nothing_was_claimed_is_refused() {
    let before: &[L] = &[(&[(Equal, I_J_Q), (Equal, Q), (Nonzero, K)], "all")];
    let after: &[L] = &[(&[(Equal, I_J), (Equal, Q)], "all")];
    assert!(!same(&[], before, after));
    assert!(same(&[(Nonzero, K)], before, after));
    // A new case that no old one became.
    let before: &[L] = &[(&[(Nonzero, K)], "1")];
    let after: &[L] = &[(&[(Nonzero, K)], "1"), (&[(Equal, K)], "2")];
    assert!(!compare(Domain::Real, &[], before, after, &[Some(0)]).unwrap());
    assert!(!compare(Domain::Real, &[], before, after, &[Some(7)]).unwrap());
    assert!(!compare(Domain::Real, &[], before, after, &[]).unwrap());
}

const A: &str = r#""a""#;
const AT_LEAST: &[L] = &[(&[(Nonnegative, A)], "1")];
const ABOVE: &[L] = &[(&[(Positive, A)], "1")];

/// a ≥ 0 does not become a > 0: the answer at a = 0 would be lost.
#[test]
fn a_narrower_case_is_refused() {
    assert!(!same(&[], AT_LEAST, ABOVE));
    assert!(!same(&[], ABOVE, AT_LEAST));
    assert!(same(&[(Nonzero, A)], AT_LEAST, ABOVE));
}

#[test]
fn only_an_impossible_case_may_go() {
    let before: &[L] = &[
        (&[(Nonzero, M)], "1"),
        (&[(Equal, M), (Positive, r#"["Power","m",2]"#)], "2"),
    ];
    let after: &[L] = &[(&[(Nonzero, M)], "1")];
    assert!(compare(Domain::Real, &[], before, after, &[Some(0), None]).unwrap());
    assert!(!compare(Domain::Real, &[], before, after, &[None, Some(0)]).unwrap());
    let before: &[L] = &[(&[(Nonzero, M)], "1"), (&[(Equal, M)], "none")];
    assert!(!compare(Domain::Real, &[], before, after, &[Some(0), None]).unwrap());
}

#[test]
fn zero_over_m_is_zero_inside_its_case() {
    const ZERO_M: &str = r#"["Divide",["Subtract","b","b"],"m"]"#;
    assert!(same(&[], &[(&[(Nonzero, M)], ZERO_M)], &[(&[(Nonzero, M)], "0")]));
    assert!(!same(&[], &[(&[], ZERO_M)], &[(&[], "0")]));
    // Equal only through the case's own equation E = ghm.
    let of = |v: &'static str| -> Vec<L> { vec![(&[(Equal, E_GHM)], v)] };
    assert!(same(&[], &of(r#""E""#), &of(r#"["Multiply","g","h","m"]"#)));
    assert!(!same(&[], &of(r#""E""#), &of(r#"["Multiply","g","h"]"#)));
}

/// Both must have a value at the same places, whatever they are there.
#[test]
fn both_have_a_value() {
    let one = |v: &'static str| -> Vec<L> { vec![(&[], v)] };
    assert!(!same(&[], &one(r#"["Divide","a","a"]"#), &one("1")));
    assert!(!same(
        &[],
        &one(r#"["Multiply",["Sqrt","a"],["Sqrt","a"]]"#),
        &one(r#""a""#)
    ));
    assert!(same(
        &[(Nonnegative, r#""a""#)],
        &one(r#"["Multiply",["Sqrt","a"],["Sqrt","a"]]"#),
        &one(r#""a""#)
    ));
    // Over ℂ ln a exists for a ≠ 0 only.
    let zero = r#"["Multiply",0,["Ln","a"]]"#;
    let to = &[Some(0)];
    assert!(!compare(Domain::Complex, &[], &one(zero), &one("0"), to).unwrap());
    let a = (Nonzero, r#""a""#);
    assert!(compare(Domain::Complex, &[a], &one(zero), &one("0"), to).unwrap());
}

#[test]
fn numbers_come_out_of_roots_and_letters_do_not() {
    let one = |v: &'static str| -> Vec<L> { vec![(&[], v)] };
    let circle = r#"["Divide",["Add",["Sqrt",["Subtract",["Multiply",4,["Power","r",2]],["Multiply",4,["Power","b",2]]]],["Multiply",2,"a"]],2]"#;
    let short = r#"["Add","a",["Sqrt",["Subtract",["Power","r",2],["Power","b",2]]]]"#;
    assert!(same(&[], &one(circle), &one(short)));
    let wrong = r#"["Add","a",["Sqrt",["Subtract",["Power","r",2],["Multiply",4,["Power","b",2]]]]]"#;
    assert!(!same(&[], &one(circle), &one(wrong)));
    assert!(same(&[], &one(r#"["Sqrt",12]"#), &one(r#"["Multiply",2,["Sqrt",3]]"#)));
    assert!(same(
        &[],
        &one(r#"["Sqrt",["Rational",3,4]]"#),
        &one(r#"["Divide",["Sqrt",3],2]"#)
    ));
    assert!(!same(&[], &one(r#"["Sqrt",12]"#), &one(r#"["Multiply",3,["Sqrt",2]]"#)));
    // √(a²·b) is |a|·√b.
    let root = r#"["Sqrt",["Multiply",["Power","a",2],"b"]]"#;
    let bare = r#"["Multiply","a",["Sqrt","b"]]"#;
    assert!(!same(&[(Nonnegative, r#""b""#)], &one(root), &one(bare)));
    // Cube roots.
    let cube = r#"["Root",["Add",["Multiply",8,"a"],["Multiply",16,"b"]],3]"#;
    let short = r#"["Multiply",2,["Root",["Add","a",["Multiply",2,"b"]],3]]"#;
    assert!(same(&[], &one(cube), &one(short)));
}

/// Over ℝ 1/√(e^(2a)) = e^(−a). Over ℂ √(e^(2a)) is −eᵃ at a = πi.
#[test]
fn powers_of_e() {
    let long = r#"["Divide",1,["Sqrt",["Exp",["Multiply",2,"a"]]]]"#;
    let short = r#"["Exp",["Negate","a"]]"#;
    assert!(same(&[], &[(&[], long)], &[(&[], short)]));
    assert!(!same(&[], &[(&[], long)], &[(&[], r#"["Exp","a"]"#)]));
    let to = &[Some(0)];
    assert!(!compare(Domain::Complex, &[], &[(&[], long)], &[(&[], short)], to).unwrap_or(false));
    let (root, half) = (r#"["Sqrt",["Exp",["Multiply",2,"a"]]]"#, r#"["Exp","a"]"#);
    assert!(same(&[], &[(&[], root)], &[(&[], half)]));
    assert!(!compare(Domain::Complex, &[], &[(&[], root)], &[(&[], half)], to).unwrap_or(false));
    // What stands under the root is a power of e only once it is multiplied out: √(4 − 4(1 − e^(2a)))/2 = eᵃ.
    let hidden = r#"["Divide",["Sqrt",["Subtract",4,["Multiply",4,["Subtract",1,["Exp",["Multiply",2,"a"]]]]]],2]"#;
    assert!(same(&[], &[(&[], hidden)], &[(&[], half)]));
    // e^((a + 1)²) = e^(a² + 2a + 1).
    let square = r#"["Exp",["Power",["Add","a",1],2]]"#;
    let open = r#"["Exp",["Add",["Power","a",2],["Multiply",2,"a"],1]]"#;
    assert!(same(&[], &[(&[], square)], &[(&[], open)]));
}

/// √(−4a)/2 = √(−a): the number stands beside letters, not in a sum.
#[test]
fn numbers_come_out_of_products_under_roots() {
    let long = r#"["Divide",["Sqrt",["Multiply",-4,"a"]],2]"#;
    let minus = (Nonnegative, r#"["Negate","a"]"#);
    let short = r#"["Sqrt",["Negate","a"]]"#;
    assert!(same(&[minus], &[(&[], long)], &[(&[], short)]));
    let two: &[Option<usize>] = &[Some(0)];
    assert!(compare(Domain::Complex, &[], &[(&[], long)], &[(&[], short)], two).unwrap());
    for wrong in [
        r#"["Sqrt",["Multiply",-2,"a"]]"#,
        r#"["Negate",["Sqrt",["Negate","a"]]]"#,
        r#"["Multiply","ImaginaryUnit",["Sqrt","a"]]"#,
    ] {
        assert!(!compare(Domain::Complex, &[], &[(&[], long)], &[(&[], wrong)], two).unwrap_or(false));
    }
}

#[test]
fn the_root_of_a_negative_number_over_c() {
    let to = [Some(0)];
    let over = |domain, a: &'static str, b: &'static str| compare(domain, &[], &[(&[], a)], &[(&[], b)], &to).unwrap();
    let (root, i) = (r#"["Sqrt",-4]"#, r#"["Multiply",2,"ImaginaryUnit"]"#);
    assert!(over(Domain::Complex, root, i));
    assert!(!over(Domain::Complex, root, r#"["Multiply",-2,"ImaginaryUnit"]"#));
    // √(−a) is not i·√a: it is −i·√a at a = −1.
    let (root, i) = (
        r#"["Sqrt",["Negate","a"]]"#,
        r#"["Multiply","ImaginaryUnit",["Sqrt","a"]]"#,
    );
    assert!(!over(Domain::Complex, root, i));
}

#[test]
fn every_solution_is_there() {
    let both = r#"["Sqrt","a"]|["Negate",["Sqrt","a"]]"#;
    let turned = r#"["Negate",["Sqrt","a"]]|["Sqrt","a"]"#;
    let of = |v: &'static str| -> Vec<L> { vec![(&[(Positive, r#""a""#)], v)] };
    assert!(same(&[], &of(both), &of(turned)));
    assert!(!same(&[], &of(both), &of(r#"["Sqrt","a"]"#)));
    assert!(!same(&[], &of(r#"["Sqrt","a"]"#), &of(both)));
    assert!(!same(&[], &of(both), &of("none")));
}

/// Under a root, powers of sums are multiplied out: (2a + 1)² − 4(a² + a + 1) is −3.
#[test]
fn a_root_of_a_polynomial_is_read_multiplied_out() {
    macro_rules! root {
        ($c:literal) => {
            concat!(
                r#"["Sqrt",["Add",["Power",["Add",1,["Multiply",2,"a"]],2],["Multiply",-4,["Add","#,
                $c,
                r#","a",["Power","a",2]]]]]"#
            )
        };
    }
    let i_root = r#"["Multiply","ImaginaryUnit",["Sqrt",3]]"#;
    let to = &[Some(0)];
    let over =
        |domain, a: &'static str, b: &'static str| compare(domain, &[], &[(&[], a)], &[(&[], b)], to).unwrap_or(false);
    assert!(over(Domain::Complex, root!("1"), i_root));
    assert!(!over(Domain::Complex, root!("2"), i_root));
    assert!(over(Domain::Real, root!("0"), "1"));
    assert!(!over(Domain::Real, root!("0"), "-1"));
    // (a² − 1)/(a − 1) under a root has no value at a = 1.
    let gap = r#"["Sqrt",["Add",["Power",["Add","a",1],2],["Divide",["Subtract","a",1],["Subtract","a",1]]]]"#;
    let whole = r#"["Sqrt",["Add",["Power",["Add","a",1],2],1]]"#;
    assert!(!over(Domain::Real, gap, whole));
}

/// Values are compared where they are defined: there 0·u is 0 and (√u)² is u, as the store does not write them, and
/// like terms that cancel leave no 0·u behind. Where a value may not be defined the comparison still refuses.
#[test]
fn values_are_compared_where_they_are_defined() {
    let check = |known: &[C], a: &str, b: &str| -> bool {
        let mut s = store();
        let known = conditions(&mut s, known);
        let (a, b) = (read(&mut s, a), read(&mut s, b));
        super::same_value(&mut s, Domain::Real, &known, a, b).unwrap()
    };
    let zero_over_a = r#"["Multiply",0,["Power","a",-1]]"#;
    let c_zero_a_not_c: &[C] = &[(Equal, r#""c""#), (NotEqual, r#"["Add","a",["Multiply",-1,"c"]]"#)];
    let y =
        format!(r#"["Multiply",-1,["Power",["Add",1,["Multiply",-1,["Power",{zero_over_a},2]]],["Rational",1,2]]]"#);
    assert!(check(c_zero_a_not_c, &y, "-1"));
    assert!(check(&[(Nonzero, r#""a""#)], zero_over_a, "0"));
    assert!(!check(&[], zero_over_a, "0"), "0/a is not 0 where a = 0");
    let negative_a: &[C] = &[(Positive, r#"["Multiply",-1,"a"]"#)];
    let root_a = r#"["Power",["Multiply",-1,"a"],["Rational",1,2]]"#;
    let nested =
        format!(r#"["Power",["Add",["Multiply",-4,"a"],["Multiply",-3,["Power",{root_a},2]]],["Rational",1,2]]"#);
    assert!(check(negative_a, &nested, root_a));
    let square = format!(r#"["Power",{root_a},2]"#);
    assert!(
        !check(&[(Positive, r#""a""#)], &square, r#"["Multiply",-1,"a"]"#),
        "(√(−a))² has no value where a > 0"
    );
    let cancelled =
        format!(r#"["Add",["Multiply",["Rational",1,2],{root_a}],["Multiply",["Rational",-1,2],{root_a}]]"#);
    assert!(check(negative_a, &cancelled, "0"));
    assert!(
        !check(&[], &cancelled, "0"),
        "√(−a)/2 − √(−a)/2 has no value where a > 0"
    );
}
