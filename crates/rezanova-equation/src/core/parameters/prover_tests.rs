// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The prover and the assumptions it serves (EQUATION-CHECK1 part 2).

use rezanova_contract::json::parse;

use crate::core::cad::feasible::feasible_point;
use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::evidence::Evidence;
use crate::core::execution::Ctx;
use crate::core::parameters::assume::{assume_outcome, assumption_condition, verify_assumed_outcome};
use crate::core::parameters::prover::{Held, Implied, all_hold, can_hold, implies, look_inside, needs, written};
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::mathjson::read_relations;
use crate::core::representation::relation::{Condition, Domain, canonical_relation, condition_negation};
use crate::core::test_support::{TEST_BUDGET, problem_in, read, store};

/// Conditions from MathJSON relations.
fn conditions(s: &mut ExpressionStore, list: &[&str]) -> Vec<Condition> {
    let mut out = Vec::new();
    for json in list {
        let j = parse(json).unwrap_or_else(|e| panic!("{json}: {}", e.message));
        for r in read_relations(s, &j).unwrap().unwrap() {
            let r = canonical_relation(s, &r);
            out.push(assumption_condition(s, &r).unwrap());
        }
    }
    out
}

/// "never", "unknown", or the values, which are checked to satisfy every condition.
fn held(list: &[&str]) -> String {
    held_in(list, Domain::Real)
}

fn held_in(list: &[&str], domain: Domain) -> String {
    let mut s = store();
    let cs = conditions(&mut s, list);
    match can_hold(&mut s, &cs, domain).unwrap() {
        Held::Never => "never".into(),
        Held::Unknown => "unknown".into(),
        Held::At(v) => {
            assert_eq!(all_hold(&mut s, &cs, &v, domain).unwrap(), Some(true), "{list:?}");
            written(&mut s, &v).unwrap()
        }
    }
}

/// Whether the first conditions imply the last.
fn implied(list: &[&str]) -> String {
    let mut s = store();
    let cs = conditions(&mut s, list);
    let (given, c) = cs.split_at(cs.len() - 1);
    match implies(&mut s, given, &c[0], Domain::Real).unwrap() {
        Implied::Yes => "yes".into(),
        Implied::Unknown => "unknown".into(),
        Implied::No(v) => {
            assert_eq!(all_hold(&mut s, given, &v, Domain::Real).unwrap(), Some(true));
            assert_eq!(all_hold(&mut s, c, &v, Domain::Real).unwrap(), Some(false));
            format!("no: {}", written(&mut s, &v).unwrap())
        }
    }
}

#[test]
fn signs_exclude_what_cannot_hold() {
    // A product, a sum of one sign, and an equation between them.
    assert_eq!(
        held(&[
            r#"["Greater","a",0]"#,
            r#"["Greater","b",0]"#,
            r#"["Less",["Multiply","a","b"],0]"#
        ]),
        "never"
    );
    assert_eq!(
        held(&[
            r#"["Greater","a",0]"#,
            r#"["Greater","b",0]"#,
            r#"["Equal",["Add","a","b",1],0]"#
        ]),
        "never"
    );
    assert_eq!(
        held(&[
            r#"["Greater",["Subtract","a","b"],0]"#,
            r#"["Less",["Subtract",["Power","a",2],["Multiply","a","b"]],0]"#,
            r#"["Greater","a",0]"#
        ]),
        "never"
    );
}

#[test]
fn an_example_is_an_exact_point() {
    assert_eq!(
        held(&[r#"["Greater",["Add","a","b","c","d"],0]"#]),
        "a = 1, b = 1, c = 1, d = 1"
    );
    assert_eq!(
        held(&[r#"["Less",["Add","a","b","c","d"],0]"#]),
        "a = -1, b = -1, c = -1, d = -1"
    );
    // An equation that is linear in a letter fixes it.
    assert_eq!(
        held(&[
            r#"["Equal",["Subtract",["Power","b",2],["Multiply",4,"a","c"]],0]"#,
            r#"["Greater","b",0]"#,
            r#"["Greater","c",0]"#
        ]),
        "a = 1/4, b = 1, c = 1"
    );
}

#[test]
fn the_decomposition_answers_what_signs_and_examples_do_not() {
    // (a − b)² + 4c < 0 with c > 0, expanded: a sum of squares the signs do not see.
    let e = r#"["Less",["Add",["Power","a",2],["Multiply",-2,"a","b"],["Power","b",2],["Multiply",4,"c"]],0]"#;
    assert_eq!(held(&[e, r#"["Greater","c",0]"#]), "never");
    // a² + b² = 7 is linear in neither letter: the decomposition gives the point.
    let e = r#"["Equal",["Add",["Power","a",2],["Power","b",2]],7]"#;
    assert_ne!(held(&[e, r#"["Greater","a","b"]"#]), "never");
}

/// Where (z+a)/(z+b) + (z+c)/(z+d) = k has no real solution for k near e: no two of the letters are equal at the simplest
/// values, (2, 1, −2, −1), which the solver's short search does not reach and the checker's does.
#[test]
fn the_checker_looks_further_for_values_than_the_solver() {
    let square = r#"["Power",["Subtract",["Add","a","b","c","d"],["Multiply","k",["Add","b","d"]]],2]"#;
    let product = r#"["Subtract",["Add",["Multiply","a","d"],["Multiply","b","c"]],["Multiply","k","b","d"]]"#;
    let below = format!(r#"["Less",["Subtract",{square},["Multiply",4,["Subtract",2,"k"],{product}]],0]"#);
    let apart = r#"["NotEqual",["Multiply",["Subtract","b","d"],["Subtract","c","d"]],0]"#;
    let other = r#"["NotEqual",["Multiply",["Subtract","a","b"],["Subtract","b","d"]],0]"#;
    let near = [
        r#"["Greater","k",["Rational",271,100]]"#,
        r#"["Less","k",["Rational",272,100]]"#,
    ];
    let list = [&below, apart, other, near[0], near[1]];
    assert_eq!(held(&list), "unknown");
    let mut s = store();
    let cs = conditions(&mut s, &list);
    let Held::At(v) = look_inside(&mut s, &cs, Domain::Real).unwrap() else {
        panic!("no values found");
    };
    assert_eq!(all_hold(&mut s, &cs, &v, Domain::Real).unwrap(), Some(true));
    // What cannot hold stays so.
    let never = [
        r#"["Greater","a",0]"#,
        r#"["Greater","b",0]"#,
        r#"["Less",["Multiply","a","b"],0]"#,
    ];
    let cs = conditions(&mut s, &never);
    assert!(matches!(look_inside(&mut s, &cs, Domain::Real).unwrap(), Held::Never));
}

#[test]
fn a_condition_is_implied_only_where_it_is_defined() {
    let quotient = r#"["Greater",["Divide","b","a"],0]"#;
    // b/a > 0 fails at a = 0, where it has no value, and for a < 0.
    assert!(implied(&[r#"["Greater","b",0]"#, quotient]).starts_with("no: "));
    assert_eq!(
        implied(&[r#"["Greater","b",0]"#, r#"["Greater","a",0]"#, quotient]),
        "yes"
    );
    // b/a ≥ 0 or its negation: neither covers a = 0.
    let not_negative = r#"["GreaterEqual",["Divide",["Power","b",2],["Power","a",2]],0]"#;
    assert_eq!(implied(&[r#"["Greater","b",0]"#, not_negative]), "no: a = 0, b = 1");
}

#[test]
fn an_expression_with_a_root_is_never_guessed() {
    let root = r#"["Less","b",["Sqrt",["Add","a","c"]]]"#;
    // It contradicts its own negation, and nothing else.
    let mut s = store();
    let mut cs = conditions(&mut s, &[root]);
    cs.push(condition_negation(&mut s, &cs[0].clone()).unwrap().unwrap());
    assert!(matches!(can_hold(&mut s, &cs, Domain::Real).unwrap(), Held::Never));
    // b < √(a + c) follows from b < 0 only where a + c ≥ 0.
    assert_eq!(implied(&[r#"["Less","b",0]"#, root]), "no: a = -1, b = -2, c = -1");
    let defined = r#"["GreaterEqual",["Add","a","c"],0]"#;
    assert_eq!(implied(&[r#"["Less","b",0]"#, defined, root]), "yes");
    // Named, with g² = a + c and g ≥ 0: b < g with b > 0 and b² > a + c cannot hold.
    let above = r#"["Greater",["Power","b",2],["Add","a","c"]]"#;
    assert_eq!(held(&[root, r#"["Greater","b",0]"#, above]), "never");
    // It is implied by itself, and its example is checked exactly.
    assert_eq!(implied(&[root, root]), "yes");
    assert_eq!(held(&[root, r#"["Greater","b",1]"#]), "a = 5, b = 2, c = 1");
}

/// A sign read from the form: sums, products and powers of eᵘ, π and numbers above 0, where they have a value.
#[test]
fn a_sign_can_be_read_from_the_form() {
    let e = r#"["Exp","a"]"#;
    for (left, right) in [
        (e, "yes"),
        (r#"["Divide",1,["Sqrt",["Exp",["Power","a",2]]]]"#, "yes"),
        (r#"["Add",["Multiply","Pi",["Exp","a"]],1]"#, "yes"),
        (r#"["Exp",["Sqrt","a"]]"#, "no"),
        (r#"["Multiply",-1,["Exp","a"]]"#, "no"),
        (r#"["Add",["Exp","a"],-1]"#, "no"),
        (r#"["Multiply","a",["Exp","a"]]"#, "no"),
    ] {
        for op in ["Greater", "GreaterEqual", "NotEqual"] {
            let said = implied(&[&format!(r#"["{op}",{left},0]"#)]);
            let expected = right == "yes" || op == "NotEqual" && left.contains("-1,[\"Exp");
            assert_eq!(said == "yes", expected, "{left} {op} 0: {said}");
        }
        assert_ne!(implied(&[&format!(r#"["Equal",{left},0]"#)]), "yes", "{left}");
    }
    // Over ℂ eᵃ + 1 is 0 at a = πi.
    let mut s = store();
    let cs = conditions(&mut s, &[r#"["NotEqual",["Add",["Exp","a"],1],0]"#]);
    let said = implies(&mut s, &[], &cs[0], Domain::Complex).unwrap();
    assert!(!matches!(said, Implied::Yes));
}

/// c ≥ 0 and c ≠ √(c²) cannot hold together: a root is named beside a single letter too.
#[test]
fn a_root_of_one_letter_is_named() {
    let list = [
        r#"["GreaterEqual","c",0]"#,
        r#"["NotEqual","c",["Sqrt",["Power","c",2]]]"#,
    ];
    assert_eq!(held(&list), "never");
    assert_eq!(held(&list[1..]), "c = -3");
}

/// arcsin a and arccos a have a value from −1 to 1.
#[test]
fn where_inverse_functions_have_a_value() {
    for f in ["Arcsin", "Arccos"] {
        let mut s = store();
        let e = read(&mut s, &format!(r#"["{f}","a"]"#));
        let list = needs(&mut s, e, Domain::Real).unwrap().unwrap();
        for (n, inside) in [(-2, false), (-1, true), (0, true), (1, true), (2, false)] {
            let at = [("a".to_string(), s.integer(n).unwrap())].into();
            assert_eq!(
                all_hold(&mut s, &list, &at, Domain::Real).unwrap(),
                Some(inside),
                "{f} at {n}"
            );
        }
    }
}

#[test]
fn equations_over_c_are_decided_both_ways() {
    // (a + b)²c² = −4 holds for a = −1 ± 2i when b = c = 1, and for no real values.
    let sum = r#"["Power",["Multiply",["Add","a","b"],"c"],2]"#;
    let minus_four = format!(r#"["Equal",["Add",{sum},4],0]"#);
    let at = held_in(&[&minus_four], Domain::Complex);
    assert!(at.starts_with("a ≈ -1") && at.ends_with("i, b = 1, c = 1"), "{at}");
    assert_eq!(held_in(&[&minus_four], Domain::Real), "never");
    // Beside it (a + b)c = 2 cannot hold: its square is 4.
    let two = r#"["Equal",["Multiply",["Add","a","b"],"c"],2]"#;
    assert_eq!(held_in(&[&minus_four, two], Domain::Complex), "never");
    // ab = 1 with a = 0, through a² = 0.
    let one = r#"["Equal",["Multiply","a","b"],1]"#;
    let zero = r#"["Equal",["Multiply",["Power","a",2],["Add","b","c"]],0]"#;
    let apart = r#"["NotEqual",["Add","b","c"],0]"#;
    assert_eq!(held_in(&[one, zero, apart], Domain::Complex), "never");
}

/// A small seeded generator (Marsaglia's xorshift).
struct Seeded(u64);
impl Seeded {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

/// 400 seeded sets of conditions on two letters: the prover never contradicts the decomposition, and it leaves none
/// of them open.
#[test]
fn the_prover_agrees_with_the_decomposition() {
    const POLYNOMIALS: [&str; 12] = [
        r#""a""#,
        r#""b""#,
        r#"["Subtract","a","b"]"#,
        r#"["Add","a","b"]"#,
        r#"["Subtract","a",2]"#,
        r#"["Add","a","b",-1]"#,
        r#"["Subtract",["Power","a",2],"b"]"#,
        r#"["Add",["Power","a",2],["Power","b",2],-1]"#,
        r#"["Subtract",["Multiply","a","b"],1]"#,
        r#"["Add",["Multiply","a","b"],["Power","b",2]]"#,
        r#"["Subtract",["Power","a",2],["Multiply",4,"b"]]"#,
        r#"["Add",["Power","a",2],["Multiply","a","b"],["Power","b",2]]"#,
    ];
    const SIGNS: [&str; 6] = ["Greater", "GreaterEqual", "Less", "LessEqual", "Equal", "NotEqual"];
    let mut seeded = Seeded(0x2545_f491_4f6c_dd1d);
    let (mut never, mut held) = (0, 0);
    for round in 0..400 {
        let count = 2 + seeded.below(3);
        let list: Vec<String> = (0..count)
            .map(|_| {
                let p = POLYNOMIALS[seeded.below(12) as usize];
                let sign = SIGNS[seeded.below(6) as usize];
                format!(r#"["{sign}",{p},0]"#)
            })
            .collect();
        let refs: Vec<&str> = list.iter().map(String::as_str).collect();
        let mut s = store();
        let cs = conditions(&mut s, &refs);
        let truth = feasible_point(&mut s, &cs).unwrap().map(|p| p.is_some());
        match can_hold(&mut s, &cs, Domain::Real).unwrap() {
            Held::Never => {
                assert_ne!(truth, Some(true), "round {round}: {list:?} can hold");
                never += 1;
            }
            Held::At(v) => {
                assert_eq!(
                    all_hold(&mut s, &cs, &v, Domain::Real).unwrap(),
                    Some(true),
                    "round {round}: {list:?}"
                );
                held += 1;
            }
            Held::Unknown => panic!("round {round}: {list:?} left open"),
        }
    }
    assert!(never > 60 && held > 60, "{never} never, {held} held");
}

/// Decided, assumed and checked, as the page does it: the evidence of the assumptions' own step, the number of cases
/// kept, and the work and allocation used.
fn assumed(json: &str, target: &str, given: &[String], limit: u64) -> (Evidence, usize, u64, u64) {
    let mut s = ExpressionStore::new(Ctx::new(limit, TEST_BUDGET));
    let problem = problem_in(&mut s, json, Domain::Real, &[target]);
    let mut assumptions = Vec::new();
    for a in given {
        let j = parse(a).unwrap();
        for r in read_relations(&mut s, &j).unwrap().unwrap() {
            assumptions.push(canonical_relation(&s, &r));
        }
    }
    let full = decide_equation(&mut s, &problem).unwrap();
    let outcome = assume_outcome(&mut s, &problem, &assumptions, &full).unwrap().outcome;
    let _ =
        verify_equation_outcome(&mut s, &problem, &full).unwrap_or_else(|e| panic!("{json}: the full answer: {e:?}"));
    let e = verify_assumed_outcome(&mut s, &problem, &assumptions, &full, &outcome)
        .unwrap_or_else(|e| panic!("{json}: {e:?} {:?}", s.ctx.refutation()));
    let kept = crate::core::parameters::verify::cases_of(&outcome, &problem.targets)
        .unwrap()
        .len();
    let (work, allocation) = s.ctx.usage();
    (e, kept, work, allocation)
}

fn positive(letters: &[&str]) -> Vec<String> {
    letters.iter().map(|l| format!(r#"["Greater","{l}",0]"#)).collect()
}

/// I = J(e^(qV/(kT)) − 1) + g(cv + b²), nine letters, J, q, k, T > 0: the grid of values died at 1 GiB.
#[test]
fn the_diode_with_nine_letters_is_proven() {
    let json = r#"["Equal","I",["Add",["Multiply","J",["Add",["Exp",["Divide",["Multiply","q","V"],["Multiply","k","T"]]],-1]],["Multiply","g",["Add",["Multiply","c","v"],["Power","b",2]]]]]"#;
    let (evidence, kept, work, _) = assumed(json, "V", &positive(&["J", "q", "k", "T"]), 20_000_000);
    println!("diode: {work} work");
    assert_eq!((evidence, kept), (Evidence::Proven, 2));
}

/// a·x = b + c + …, x² and e^(ax) alike, from 2 to 11 letters under one limit of work, with the assumptions proven.
#[test]
fn the_check_does_not_grow_out_of_its_limit_with_the_letters() {
    const NAMES: [&str; 10] = ["b", "c", "d", "f", "g", "h", "m", "n", "p", "r"];
    for left in [
        r#"["Multiply","a","x"]"#,
        r#"["Exp",["Multiply","a","x"]]"#,
        r#"["Multiply","a",["Power","x",2]]"#,
    ] {
        for count in [1, 2, 3, 5, 7, 10] {
            let names: Vec<String> = NAMES[..count].iter().map(|n| format!("\"{n}\"")).collect();
            let right = if count == 1 {
                names[0].clone()
            } else {
                format!(r#"["Add",{}]"#, names.join(","))
            };
            let json = format!(r#"["Equal",{left},{right}]"#);
            let mut all = vec!["a"];
            all.extend(&NAMES[..count]);
            // Every letter positive, then only a: the case ax² = b + c + … that did not finish before.
            for given in [&all[..], &all[..1]] {
                let (evidence, _, work, allocation) = assumed(&json, "x", &positive(given), 20_000_000);
                println!(
                    "{left} with {count}, {} assumed: {work} work, {allocation} words",
                    given.len()
                );
                assert_eq!(evidence, Evidence::Proven, "{json}");
            }
        }
    }
}
