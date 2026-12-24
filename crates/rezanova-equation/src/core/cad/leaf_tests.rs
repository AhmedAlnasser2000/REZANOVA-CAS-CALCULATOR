// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! TypeScript's `cad/algebra.test.ts` and `cad/cad.test.ts`, ported with their cases and expected answers (W0C-1
//! PORT4). The rows are written as the MathJSON the LaTeX reader gives for them.

use rezanova_bigint::BigInt;
use rezanova_contract::json::parse;

use crate::core::algebra::domain::ZZ;
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::rational::rational;
use crate::core::algebraic::root_of::{RootOf, real_roots_z};
use crate::core::cad::atoms::cad_problem;
use crate::core::cad::decompose::{CadCell, Decomposition, decompose};
use crate::core::cad::fiber::{fiber_roots, lazard_polynomial, sign_at};
use crate::core::cad::locate::locate;
use crate::core::cad::recursive as r;
use crate::core::cad::recursive::RPoly;
use crate::core::cad::region::region_set;
use crate::core::execution::Ctx;
use crate::core::representation::evaluate::{ExactValue, normalize_value};
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::formula::canonical_formula;
use crate::core::representation::mathjson::read_formula;
use crate::core::representation::relation::{Domain, Formula, ProblemInput, relation_problem};
use crate::core::test_support::{describe_set, store};

/// A level-n polynomial from terms [coefficient, e₁, …, eₙ].
fn p(ctx: &mut Ctx, n: usize, ts: &[&[i64]]) -> RPoly {
    let list: Vec<(Vec<usize>, BigInt)> = ts
        .iter()
        .map(|t| (t[1..].iter().map(|e| *e as usize).collect(), BigInt::from(t[0])))
        .collect();
    r::from_terms(ctx, &list, n).unwrap()
}

fn q(ctx: &mut Ctx, a: i64, b: i64) -> ExactValue {
    ExactValue::Rational(rational(ctx, BigInt::from(a), BigInt::from(b)).unwrap())
}

/// The real roots of an integer polynomial (ascending coefficients) as exact values.
fn roots(ctx: &mut Ctx, c: &[i64]) -> Vec<ExactValue> {
    let m = poly::make::<ZZ>(ctx, c.iter().map(|v| BigInt::from(*v)).collect()).unwrap();
    real_roots_z(ctx, &m)
        .unwrap()
        .into_iter()
        .map(|(root, _)| normalize_value(RootOf::Real(root)))
        .collect()
}

fn is_rational(v: &ExactValue, n: i64) -> bool {
    matches!(v, ExactValue::Rational(x) if x.num == BigInt::from(n) && x.den == BigInt::ONE)
}

#[test]
fn multiplies_divides_exactly_and_takes_gcds_and_resultants() {
    let mut s = store();
    let ctx = &mut s.ctx;
    // a = x² + y² − 1, b = y − x (level 2: x = x₁, y = x₂).
    let a = p(ctx, 2, &[&[1, 2, 0], &[1, 0, 2], &[-1, 0, 0]]);
    let b = p(ctx, 2, &[&[1, 0, 1], &[-1, 1, 0]]);
    let ab = r::multiply(ctx, &a, &b, 2).unwrap();
    assert!(r::equal(&r::divide(ctx, &ab, &b, 2).unwrap(), &a));
    let bb = r::multiply(ctx, &b, &b, 2).unwrap();
    assert!(r::equal(&r::gcd(ctx, &ab, &bb, 2).unwrap(), &b));
    // res_y(a, b) = 2x² − 1.
    let res = r::resultant(ctx, &a, &b, 2).unwrap();
    assert!(r::equal(&res, &p(ctx, 1, &[&[2, 2], &[-1, 0]])));
    // disc_y(a) ∝ x² − 1.
    let disc = r::discriminant(ctx, &a, 2).unwrap();
    let d = r::primitive(ctx, &disc, 1).unwrap();
    assert!(r::equal(&d, &p(ctx, 1, &[&[1, 2], &[-1, 0]])));
    // A coprime basis of (x² + y² − 1)(y − x)² and y² − x² is {x² + y² − 1, y − x, y + x}.
    let abb = r::multiply(ctx, &ab, &b, 2).unwrap();
    let diff = p(ctx, 2, &[&[1, 0, 2], &[-1, 2, 0]]);
    let mut got: Vec<String> = r::coprime_basis(ctx, &[abb, diff], 2)
        .unwrap()
        .iter()
        .map(r::key)
        .collect();
    got.sort();
    let sum = p(ctx, 2, &[&[1, 0, 1], &[1, 1, 0]]);
    let mut want: Vec<String> = [a, b, sum].iter().map(r::key).collect();
    want.sort();
    assert_eq!(got, want);
}

#[test]
fn takes_contents_and_three_variable_resultants() {
    let mut s = store();
    let ctx = &mut s.ctx;
    // (x − 1)·(z² + y) at level 3 has content x − 1 in z.
    let x1 = p(ctx, 3, &[&[1, 1, 0, 0], &[-1, 0, 0, 0]]);
    let zy = p(ctx, 3, &[&[1, 0, 0, 2], &[1, 0, 1, 0]]);
    let f = r::multiply(ctx, &x1, &zy, 3).unwrap();
    assert!(r::equal(
        &r::content(ctx, &f, 3).unwrap(),
        &p(ctx, 2, &[&[1, 1, 0], &[-1, 0, 0]])
    ));
    // res_z(x² + y² + z² − 1, z − x − y) = 2x² + 2xy + 2y² − 1.
    let ball = p(ctx, 3, &[&[1, 2, 0, 0], &[1, 0, 2, 0], &[1, 0, 0, 2], &[-1, 0, 0, 0]]);
    let plane = p(ctx, 3, &[&[1, 0, 0, 1], &[-1, 1, 0, 0], &[-1, 0, 1, 0]]);
    let g = r::resultant(ctx, &ball, &plane, 3).unwrap();
    assert!(r::equal(
        &g,
        &p(ctx, 2, &[&[2, 2, 0], &[2, 1, 1], &[2, 0, 2], &[-1, 0, 0]])
    ));
}

#[test]
fn decides_signs_exactly_zero_included() {
    let mut s = store();
    let ctx = &mut s.ctx;
    let r2 = roots(ctx, &[-2, 0, 1])[1].clone(); // √2
    let f = p(ctx, 2, &[&[1, 2, 0], &[1, 0, 2], &[-4, 0, 0]]); // x² + y² − 4 at (√2, √2) is 0
    assert_eq!(sign_at(ctx, &f, 2, &[r2.clone(), r2.clone()]).unwrap(), 0);
    let one = q(ctx, 1, 1);
    assert_eq!(sign_at(ctx, &f, 2, &[r2.clone(), one]).unwrap(), -1);
    let three_halves = q(ctx, 3, 2);
    assert_eq!(sign_at(ctx, &f, 2, &[r2, three_halves]).unwrap(), 1);
}

#[test]
fn isolates_the_fibre_of_a_circle_over_rational_and_algebraic_points() {
    let mut s = store();
    let circle = p(&mut s.ctx, 2, &[&[1, 2, 0], &[1, 0, 2], &[-1, 0, 0]]);
    for (x, count) in [(0, 2), (1, 1), (2, 0)] {
        let at = q(&mut s.ctx, x, 1);
        assert_eq!(fiber_roots(&mut s, &circle, 2, &[at]).unwrap().unwrap().len(), count);
    }
    // Over x = 1/√2 the roots are ±1/√2.
    let half = roots(&mut s.ctx, &[-1, 0, 2])[1].clone();
    let fr = fiber_roots(&mut s, &circle, 2, std::slice::from_ref(&half))
        .unwrap()
        .unwrap();
    assert_eq!(fr.len(), 2);
    assert!(fr.iter().all(|v| matches!(v, ExactValue::Algebraic(_))));
    // y − x over x = 1/√2: the norm (y² − 1/2) has two roots, one of which is the fibre.
    let line = p(&mut s.ctx, 2, &[&[1, 0, 1], &[-1, 1, 0]]);
    assert_eq!(fiber_roots(&mut s, &line, 2, &[half]).unwrap().unwrap().len(), 1);
}

#[test]
fn uses_the_coefficient_norm_and_lazard_evaluation() {
    let mut s = store();
    let r2 = roots(&mut s.ctx, &[-2, 0, 1])[1].clone();
    // g = (x + y)(z − 1) over (√2, √2): the conjugate tuple (√2, −√2) nullifies it, so the iterated norm is 0.
    let g = p(
        &mut s.ctx,
        3,
        &[&[1, 1, 0, 1], &[1, 0, 1, 1], &[-1, 1, 0, 0], &[-1, 0, 1, 0]],
    );
    let fr = fiber_roots(&mut s, &g, 3, &[r2.clone(), r2]).unwrap().unwrap();
    assert!(fr.len() == 1 && is_rational(&fr[0], 1));
    // Over (0, 0) g vanishes identically; its Lazard evaluation is ∂g/∂y = z − 1.
    let zero = [q(&mut s.ctx, 0, 1), q(&mut s.ctx, 0, 1)];
    assert!(fiber_roots(&mut s, &g, 3, &zero).unwrap().is_none());
    let (l, orders) = lazard_polynomial(&mut s, &g, 3, &zero).unwrap();
    assert_eq!(orders, vec![0, 1]);
    let lr = fiber_roots(&mut s, &l, 3, &zero).unwrap().unwrap();
    assert!(lr.len() == 1 && is_rational(&lr[0], 1));
}

// ---- cylindrical decomposition (cad.test.ts) ----

fn cad(rows: &[&str], targets: &[&str]) -> (ExpressionStore, Decomposition) {
    let mut s = store();
    let mut relations = Vec::new();
    let mut formulas = Vec::new();
    for row in rows {
        let j = parse(row).unwrap_or_else(|e| panic!("{row}: {}", e.message));
        let f = read_formula(&mut s, &j)
            .unwrap()
            .unwrap_or_else(|e| panic!("{row}: {e:?}"));
        match canonical_formula(&mut s, &f, false).unwrap() {
            Formula::Rel(r) => relations.push(r),
            other => formulas.push(other),
        }
    }
    let names: Vec<String> = targets.iter().map(|t| t.to_string()).collect();
    let mut input = ProblemInput::new(Domain::Real, relations, names.clone());
    input.formulas = formulas;
    let problem = relation_problem(&mut s, input).unwrap();
    let cp = cad_problem(&mut s, &problem, &names).unwrap().expect("polynomial");
    let d = decompose(&mut s, &cp, false).unwrap();
    (s, d)
}

fn truth(s: &mut ExpressionStore, d: &Decomposition, point: &[(i64, i64)]) -> bool {
    let at: Vec<ExactValue> = point.iter().map(|(n, m)| q(&mut s.ctx, *n, *m)).collect();
    locate(s, d, &at).unwrap().1
}

fn leaves(c: &CadCell) -> Vec<&CadCell> {
    match &c.children {
        Some(children) => children.iter().flat_map(leaves).collect(),
        None => vec![c],
    }
}

const DISC: &str = r#"["Less",["Add",["Power","x",2],["Power","y",2]],1]"#;

#[test]
fn the_disc_above_the_diagonal() {
    let (mut s, d) = cad(&[DISC, r#"["Greater","y","x"]"#], &["x", "y"]);
    assert!(truth(&mut s, &d, &[(0, 1), (1, 2)]));
    assert!(!truth(&mut s, &d, &[(1, 2), (0, 1)]));
    assert!(truth(&mut s, &d, &[(-9, 10), (0, 1)]));
    assert!(!truth(&mut s, &d, &[(-9, 10), (-1, 2)]));
    assert!(!truth(&mut s, &d, &[(0, 1), (0, 1)]));
    assert!(truth(&mut s, &d, &[(1, 2), (7, 10)]));
    // The level-1 critical points are ±1, ±1/√2 and 0 (Lazard's trailing coefficient −x of y − x).
    assert_eq!(d.root.children.as_ref().unwrap().len(), 11);
}

#[test]
fn an_equational_constraint() {
    let (mut s, d) = cad(
        &[
            r#"["Equal",["Add",["Power","x",2],["Power","y",2]],1]"#,
            r#"["Greater","x",0]"#,
            r#"["Greater","y",0]"#,
        ],
        &["x", "y"],
    );
    assert!(d.projection.equational.is_some());
    // One open arc: over 0 < x < 1, the upper root.
    assert_eq!(leaves(&d.root).iter().filter(|c| c.truth == Some(true)).count(), 1);
    assert!(truth(&mut s, &d, &[(3, 5), (4, 5)]));
    assert!(!truth(&mut s, &d, &[(3, 5), (-4, 5)]));
}

#[test]
fn a_ball_and_a_plane_in_three_variables() {
    let (mut s, d) = cad(
        &[
            r#"["LessEqual",["Add",["Power","x",2],["Power","y",2],["Power","z",2]],1]"#,
            r#"["Equal","z",["Add","x","y"]]"#,
        ],
        &["x", "y", "z"],
    );
    assert!(truth(&mut s, &d, &[(0, 1), (0, 1), (0, 1)]));
    assert!(!truth(&mut s, &d, &[(1, 2), (1, 2), (1, 1)]));
    assert!(truth(&mut s, &d, &[(1, 2), (0, 1), (1, 2)]));
}

#[test]
fn or_across_variables_and_an_empty_region() {
    let or = format!(r#"["Or",{DISC},["Greater","x",2]]"#);
    let (mut s, d) = cad(&[&or], &["x", "y"]);
    assert!(truth(&mut s, &d, &[(3, 1), (5, 1)]));
    assert!(!truth(&mut s, &d, &[(3, 2), (0, 1)]));
    let (_, empty) = cad(&[DISC, r#"["Greater",["Add","x","y"],2]"#], &["x", "y"]);
    assert!(!leaves(&empty.root).iter().any(|c| c.truth == Some(true)));
}

fn text(rows: &[&str], targets: &[&str]) -> String {
    let (mut s, d) = cad(rows, targets);
    let names: Vec<String> = targets.iter().map(|t| t.to_string()).collect();
    match region_set(&mut s, &d, &names).unwrap() {
        Some(set) => describe_set(&mut s, &set),
        None => "empty".to_string(),
    }
}

fn sqrt(inner: &str) -> String {
    format!(r#"["Power",{inner},["Rational",1,2]]"#)
}

fn neg(e: &str) -> String {
    format!(r#"["Multiply",-1,{e}]"#)
}

#[test]
fn writes_reduce_style_cells_with_closed_form_bounds() {
    let one_minus_x2 = sqrt(r#"["Add",1,["Multiply",-1,["Power","x",2]]]"#);
    let m = neg(&one_minus_x2);
    let closed_disc = r#"["LessEqual",["Add",["Power","x",2],["Power","y",2]],1]"#;
    assert_eq!(
        text(&[closed_disc], &["x", "y"]),
        format!("x ∈ [-1, 1] ∧ y ∈ [{m}, {one_minus_x2}]")
    );
    // x = ±1 hold no point of the open disc: they stay boundaries.
    let or = format!(r#"["Or",{DISC},["Greater","x",2]]"#);
    assert_eq!(
        text(&[&or], &["x", "y"]),
        format!("x ∈ (-1, 1) ∧ y ∈ ({m}, {one_minus_x2}) ∨ x ∈ (2, +inf)")
    );
    assert_eq!(
        text(&[DISC, r#"["Greater","y","x"]"#], &["x", "y"]),
        format!(
            r#"x ∈ (-1, ≈-0.707107] ∧ y ∈ ({m}, {one_minus_x2}) ∨ x ∈ (≈-0.707107, ≈0.707107) ∧ y ∈ ("x", {one_minus_x2})"#
        )
    );
    assert_eq!(
        text(
            &[
                r#"["Equal",["Add",["Power","x",2],["Power","y",2]],1]"#,
                r#"["Greater","x",0]"#,
                r#"["Greater","y",0]"#
            ],
            &["x", "y"]
        ),
        format!("x ∈ (0, 1) ∧ y = {one_minus_x2}")
    );
    assert_eq!(
        text(&[r#"["Greater",["Multiply","x","y"],1]"#], &["x", "y"]),
        r#"x ∈ (-inf, 0) ∧ y ∈ (-inf, ["Power","x",-1]) ∨ x ∈ (0, +inf) ∧ y ∈ (["Power","x",-1], +inf)"#
    );
}

#[test]
fn gives_points_the_whole_space_and_empty_in_their_own_kinds() {
    assert_eq!(
        text(
            &[
                r#"["Equal",["Add",["Power","x",2],["Power","y",2]],5]"#,
                r#"["Equal",["Multiply","x","y"],2]"#,
                r#"["Greater","x",0]"#
            ],
            &["x", "y"]
        ),
        "{(1, 2), (2, 1)}"
    );
    assert_eq!(
        text(
            &[r#"["GreaterEqual",["Add",["Power","x",2],["Power","y",2]],0]"#],
            &["x", "y"]
        ),
        "x ∈ (-inf, +inf)"
    );
    assert_eq!(text(&[DISC, r#"["Greater",["Add","x","y"],2]"#], &["x", "y"]), "empty");
}

#[test]
fn merges_across_lazard_only_critical_points_in_three_variables() {
    let half = |s: i64| {
        format!(
            r#"["Add",["Multiply",["Rational",-1,2],"x"],["Multiply",["Rational",{s},2],{}]]"#,
            sqrt(r#"["Add",2,["Multiply",-3,["Power","x",2]]]"#)
        )
    };
    assert_eq!(
        text(
            &[
                r#"["LessEqual",["Add",["Power","x",2],["Power","y",2],["Power","z",2]],1]"#,
                r#"["Equal","z",["Add","x","y"]]"#
            ],
            &["x", "y", "z"]
        ),
        format!(
            r#"x ∈ [≈-0.816497, ≈0.816497] ∧ y ∈ [{}, {}] ∧ z = ["Add","y","x"]"#,
            half(-1),
            half(1)
        )
    );
}

// ---- W2d: known zeros (spec §7.2.2) ----

/// The relation problem of MathJSON rows with the given targets, on a store with the given settings.
fn rows_problem(
    rows: &[&str],
    targets: &[&str],
    settings: crate::core::cad::CadSettings,
) -> (ExpressionStore, crate::core::representation::relation::RelationProblem) {
    let mut s = store();
    s.ctx.set_cad(settings);
    let mut relations = Vec::new();
    let mut formulas = Vec::new();
    for row in rows {
        let j = parse(row).unwrap_or_else(|e| panic!("{row}: {}", e.message));
        let f = read_formula(&mut s, &j)
            .unwrap()
            .unwrap_or_else(|e| panic!("{row}: {e:?}"));
        match canonical_formula(&mut s, &f, false).unwrap() {
            Formula::Rel(r) => relations.push(r),
            other => formulas.push(other),
        }
    }
    let names: Vec<String> = targets.iter().map(|t| t.to_string()).collect();
    let mut input = ProblemInput::new(Domain::Real, relations, names);
    input.formulas = formulas;
    let problem = relation_problem(&mut s, input).unwrap();
    (s, problem)
}

/// The decomposition's leaves as (sample, truth), with the given settings.
fn leaf_truths(
    rows: &[&str],
    targets: &[&str],
    settings: crate::core::cad::CadSettings,
) -> Vec<(Vec<ExactValue>, Option<bool>)> {
    let mut s = store();
    s.ctx.set_cad(settings);
    let mut relations = Vec::new();
    let mut formulas = Vec::new();
    for row in rows {
        let j = parse(row).unwrap_or_else(|e| panic!("{row}: {}", e.message));
        let f = read_formula(&mut s, &j)
            .unwrap()
            .unwrap_or_else(|e| panic!("{row}: {e:?}"));
        match canonical_formula(&mut s, &f, false).unwrap() {
            Formula::Rel(r) => relations.push(r),
            other => formulas.push(other),
        }
    }
    let names: Vec<String> = targets.iter().map(|t| t.to_string()).collect();
    let mut input = ProblemInput::new(Domain::Real, relations, names.clone());
    input.formulas = formulas;
    let problem = relation_problem(&mut s, input).unwrap();
    let cp = cad_problem(&mut s, &problem, &names).unwrap().expect("polynomial");
    let d = decompose(&mut s, &cp, false).unwrap();
    leaves(&d.root).iter().map(|c| (c.sample.clone(), c.truth)).collect()
}

#[test]
fn known_zeros_give_the_same_decomposition() {
    let on = crate::core::cad::CadSettings::default();
    let off = crate::core::cad::CadSettings {
        known_zeros: false,
        ..on
    };
    let cases: &[(&[&str], &[&str])] = &[
        // An atom divided by the equational constraint: zero at every section the constraint lifts.
        (
            &[
                r#"["Equal",["Add",["Power","x",2],["Power","y",2]],1]"#,
                r#"["GreaterEqual",["Multiply","y",["Subtract",["Add",["Power","x",2],["Power","y",2]],1]],0]"#,
            ],
            &["x", "y"],
        ),
        // A product of basis elements: zero at each one's sections.
        (
            &[
                r#"["Greater",["Multiply",["Subtract","y",["Power","x",2]],["Add","y","x"]],0]"#,
                r#"["Less",["Add",["Power","x",2],["Power","y",2]],4]"#,
            ],
            &["x", "y"],
        ),
        // A polynomial nullified over x = y = 0 (xz − y): zero on that whole stack.
        (
            &[
                r#"["GreaterEqual",["Subtract",["Multiply","x","z"],"y"],0]"#,
                r#"["Less",["Add",["Power","x",2],["Power","y",2],["Power","z",2]],1]"#,
            ],
            &["x", "y", "z"],
        ),
    ];
    for (rows, targets) in cases {
        let a = leaf_truths(rows, targets, on);
        let b = leaf_truths(rows, targets, off);
        assert_eq!(a.len(), b.len(), "{rows:?}");
        for ((sa, ta), (sb, tb)) in a.iter().zip(&b) {
            assert_eq!(ta, tb, "{rows:?}");
            // The same values: root identities (refinement-cache keys) may differ.
            let text = |v: &Vec<ExactValue>| {
                let t = format!("{v:?}");
                let mut out = String::new();
                let mut rest = t.as_str();
                while let Some(i) = rest.find("id: ") {
                    out.push_str(&rest[..i]);
                    rest = &rest[i + 4..];
                    rest = rest.trim_start_matches(|c: char| c.is_ascii_digit());
                }
                out + rest
            };
            assert_eq!(text(sa), text(sb), "{rows:?}");
        }
    }
}

/// W2d (spec §7.2.3): a closed formula under ∀ (homogeneous, ab ≤ m(a² + b²)) and an open one under ∃ decided by
/// sectors only give the truths of lifting every cell, at every free cell.
#[test]
fn sectors_only_gives_the_same_truths() {
    let on = crate::core::cad::CadSettings::default();
    let off = crate::core::cad::CadSettings {
        sectors_first: false,
        sectors_only: false,
        ..on
    };
    let cases: &[(&[&str], &[&str])] = &[
        (
            &[
                r#"["ForAll","a",["ForAll","b",["LessEqual",["Multiply","a","b"],["Multiply","m",["Add",["Power","a",2],["Power","b",2]]]]]]"#,
            ],
            &["m"],
        ),
        (
            &[
                r#"["Exists","y",["Exists","z",["Less",["Add",["Power","y",2],["Power","z",2],["Multiply","x","y","z"]],["Subtract",1,"x"]]]]"#,
            ],
            &["x"],
        ),
    ];
    for (rows, targets) in cases {
        let a = leaf_truths(rows, targets, on);
        let b = leaf_truths(rows, targets, off);
        assert_eq!(a.len(), b.len(), "{rows:?}");
        for ((_, ta), (_, tb)) in a.iter().zip(&b) {
            assert_eq!(ta, tb, "{rows:?}");
        }
    }
}

/// W2d (spec §7.2.1): sectors only with the fibres' roots isolated over ℚ(θ) give the truths of the norm route and of
/// lifting every cell, at every free cell, over algebraic free samples (±√2 below, with a double root over each).
#[test]
fn field_sectors_give_the_same_truths() {
    let on = crate::core::cad::CadSettings::default();
    let norm = crate::core::cad::CadSettings {
        field_sectors: false,
        ..on
    };
    let every = crate::core::cad::CadSettings {
        sectors_first: false,
        sectors_only: false,
        field_sectors: false,
        ..on
    };
    let cases: &[(&[&str], &[&str])] = &[
        (
            &[r#"["ForAll","y",["GreaterEqual",["Add",["Power","y",2],["Multiply","x","y"],["Rational",1,2]],0]]"#],
            &["x"],
        ),
        (
            &[r#"["Exists","y",["Less",["Add",["Power","y",2],["Multiply","x","y"],["Rational",1,2]],0]]"#],
            &["x"],
        ),
        (
            &[
                r#"["ForAll","y",["ForAll","z",["GreaterEqual",["Add",["Power","y",2],["Power","z",2],["Multiply","x","y","z"],["Power","x",2]],2]]]"#,
            ],
            &["x"],
        ),
        (
            &[
                r#"["Exists","y",["Exists","z",["Less",["Add",["Power","y",2],["Power","z",2],["Multiply",-1,"x","y"],["Power","x",2]],["Add","z",2]]]]"#,
            ],
            &["x"],
        ),
    ];
    for (rows, targets) in cases {
        let a = leaf_truths(rows, targets, on);
        assert!(
            a.iter()
                .any(|(s, _)| s.iter().any(|v| matches!(v, ExactValue::Algebraic(_)))),
            "{rows:?}"
        );
        for settings in [norm, every] {
            let b = leaf_truths(rows, targets, settings);
            assert_eq!(a.len(), b.len(), "{rows:?}");
            for ((_, ta), (_, tb)) in a.iter().zip(&b) {
                assert_eq!(ta, tb, "{rows:?}");
            }
        }
    }
}

/// W2d (spec §7.2.4, decision 42): a problem homogeneous in bound variables of its innermost block is split on the
/// outermost of them, and its answer, verified, is the answer without the split. The split applies to each case below.
#[test]
fn the_homogeneity_split_gives_the_same_answers() {
    use crate::core::decide::{decide_equation, verify_equation_outcome};
    // Off by default (decision 52).
    let off = crate::core::cad::CadSettings::default();
    let on = crate::core::cad::CadSettings {
        homogeneity: true,
        ..off
    };
    // (row, targets, the answer)
    let cases: &[(&str, &[&str], &str)] = &[
        // Even degree 2 in {a, b}: the case a = −1 is dropped.
        (
            r#"["ForAll","a",["ForAll","b",["LessEqual",["Multiply","a","b"],["Multiply","m",["Add",["Power","a",2],["Power","b",2]]]]]]"#,
            &["m"],
            "[1/2, +inf)",
        ),
        // Odd degree 1 in {y}: the cases y = 1, −1 and 0.
        (
            r#"["ForAll","y",["GreaterEqual",["Multiply","x","y"],0]]"#,
            &["x"],
            "{0}",
        ),
        (
            r#"["Exists","y",["Greater",["Multiply",["Add","x",1],["Power","y",2]],0]]"#,
            &["x"],
            "(-1, +inf)",
        ),
        (
            r#"["Exists","y",["Exists","z",["Less",["Add",["Power","y",2],["Multiply","x","y","z"],["Power","z",2]],0]]]"#,
            &["x"],
            "(-inf, -2) ∪ (2, +inf)",
        ),
        (
            r#"["ForAll","y",["GreaterEqual",["Multiply",["Power","y",3],["Subtract","x",1]],0]]"#,
            &["x"],
            "{1}",
        ),
        // The innermost block only: {b} under ∃, inside ∀a.
        (
            r#"["ForAll","a",["Exists","b",["GreaterEqual",["Multiply","a","b"],0]]]"#,
            &[],
            "True",
        ),
    ];
    for (row, targets, expected) in cases {
        let (mut s, problem) = rows_problem(&[row], targets, on);
        let names: Vec<String> = targets.iter().map(|t| t.to_string()).collect();
        let cp = cad_problem(&mut s, &problem, &names).unwrap().expect("polynomial");
        let split = crate::core::cad::homogeneous::split(&mut s.ctx, &cp).unwrap();
        assert!(split.is_some_and(|p| p.n == cp.n - 1), "{row}");
        let mut answers = Vec::new();
        for settings in [on, off] {
            let (mut s, problem) = rows_problem(&[row], targets, settings);
            let o = decide_equation(&mut s, &problem).unwrap_or_else(|e| panic!("{row}: {e:?}"));
            let _ = verify_equation_outcome(&mut s, &problem, &o).unwrap_or_else(|e| panic!("{row}: {e:?}"));
            answers.push(crate::core::test_support::describe(&mut s, &o));
        }
        assert_eq!(answers[0], answers[1], "{row}");
        assert_eq!(answers[0], *expected, "{row}");
    }
}

/// The split does not apply without homogeneity in the innermost block, nor without quantifiers.
#[test]
fn the_homogeneity_split_steps_aside() {
    let on = crate::core::cad::CadSettings::default();
    for (row, targets) in [
        (
            r#"["ForAll","y",["Greater",["Add",["Power","y",2],["Multiply","x","y"],1],0]]"#,
            &["x"][..],
        ),
        (r#"["Less",["Add",["Power","x",2],["Power","y",2]],1]"#, &["x", "y"][..]),
    ] {
        let (mut s, problem) = rows_problem(&[row], targets, on);
        let names: Vec<String> = targets.iter().map(|t| t.to_string()).collect();
        let cp = cad_problem(&mut s, &problem, &names).unwrap().expect("polynomial");
        assert!(
            crate::core::cad::homogeneous::split(&mut s.ctx, &cp).unwrap().is_none(),
            "{row}"
        );
    }
}

/// W2d (spec §7.2.2, decision 53): signs tested for zero exactly give the decomposition and the answer of signs
/// refined to Liouville's bound. On the circle x² + y² = 4 (the equational constraint, the only polynomial lifted at
/// the top level), xy − 2 vanishes at the algebraic samples (±√2, ±√2), a zero no enclosure decides.
#[test]
fn exact_zero_signs_give_the_same_decomposition() {
    use crate::core::decide::{decide_equation, verify_equation_outcome};
    let on = crate::core::cad::CadSettings::default();
    let off = crate::core::cad::CadSettings {
        exact_zeros: false,
        ..on
    };
    let rows: &[&str] = &[
        r#"["Equal",["Add",["Power","x",2],["Power","y",2]],4]"#,
        r#"["GreaterEqual",["Subtract",["Multiply","x","y"],2],0]"#,
    ];
    let a = leaf_truths(rows, &["x", "y"], on);
    let b = leaf_truths(rows, &["x", "y"], off);
    assert_eq!(a.len(), b.len());
    for ((sa, ta), (sb, tb)) in a.iter().zip(&b) {
        assert_eq!(ta, tb);
        assert_eq!(sa.len(), sb.len());
    }
    assert_eq!(a.iter().filter(|(_, t)| *t == Some(true)).count(), 2);
    let mut answers = Vec::new();
    for settings in [on, off] {
        let (mut s, problem) = rows_problem(rows, &["x", "y"], settings);
        let o = decide_equation(&mut s, &problem).unwrap();
        let _ = verify_equation_outcome(&mut s, &problem, &o).unwrap();
        answers.push(crate::core::test_support::describe(&mut s, &o));
    }
    assert_eq!(answers[0], answers[1]);
}

/// The exact zero test itself: xy − 2 vanishes at (√2, √2) and not at (√2, −√2); x² − 2 vanishes at x = √2 whatever
/// y is (the test reaches the highest coordinate the polynomial depends on); y − 1 vanishes at neither.
#[test]
fn vanishes_exactly_decides_zeros() {
    use crate::core::cad::fiber::vanishes_exactly;
    let mut s = store();
    let x2 = p(&mut s.ctx, 1, &[&[1, 2], &[-2, 0]]);
    let sqrt2 = fiber_roots(&mut s, &x2, 1, &[]).unwrap().unwrap().pop().unwrap();
    let y2 = p(&mut s.ctx, 2, &[&[1, 0, 2], &[-2, 0, 0]]);
    let ys = fiber_roots(&mut s, &y2, 2, std::slice::from_ref(&sqrt2))
        .unwrap()
        .unwrap();
    let xy = p(&mut s.ctx, 2, &[&[1, 1, 1], &[-2, 0, 0]]);
    let tower = [Some(x2.clone()), Some(y2.clone())];
    let at = |y: &ExactValue| vec![sqrt2.clone(), y.clone()];
    assert!(!vanishes_exactly(&mut s, &xy, 2, &at(&ys[0]), Some(&tower)).unwrap());
    assert!(vanishes_exactly(&mut s, &xy, 2, &at(&ys[1]), Some(&tower)).unwrap());
    let x2_at_level2 = p(&mut s.ctx, 2, &[&[1, 2, 0], &[-2, 0, 0]]);
    assert!(vanishes_exactly(&mut s, &x2_at_level2, 2, &at(&ys[0]), None).unwrap());
    // A fibre root on either side of the coordinate is not it: y − 1 has the root 1, below √2 and above −√2.
    let y1 = p(&mut s.ctx, 2, &[&[1, 0, 1], &[-1, 0, 0]]);
    assert!(!vanishes_exactly(&mut s, &y1, 2, &at(&ys[1]), Some(&tower)).unwrap());
    assert!(!vanishes_exactly(&mut s, &y1, 2, &at(&ys[0]), Some(&tower)).unwrap());
}
