// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The page's answer documents (Integration PORT4 G1): TypeScript's `projectResultRecord` (`rust-records.ts`), which
//! rebuilds `rationalDecisionResultWithin`'s and `exponentialDecisionResultWithin`'s schema-7 documents byte for byte
//! from a result record's `answer`, ported with its order of work, so a size refusal names the same part; and
//! `integrationError`'s error documents.
//!
//! A failure is TypeScript's message for it (the proved-value or the document bounds); the caller makes it an error
//! document, as TypeScript's service did.

use std::collections::HashSet;

use rezanova_contract::document::{authority_message, build_document};
use rezanova_contract::json::Json;

use super::math::{
    Printer, fraction_tree, fresh_name, is_num, op, polynomial_tree, powers_tree, proven, rational_tree,
};

type Doc<T> = Result<T, String>;

const LOCAL_WARNING: &str = "Formal local complex primitive; logarithm choices differ locally by constants.";

fn texts(v: &Json) -> Vec<String> {
    v.as_array()
        .unwrap_or_default()
        .iter()
        .map(|c| c.as_str().unwrap_or_default().to_string())
        .collect()
}

fn field<'a>(v: &'a Json, key: &str) -> &'a Json {
    v.get(key).unwrap_or(&Json::Null)
}

fn items(v: &Json) -> &[Json] {
    v.as_array().unwrap_or_default()
}

/// `{kind: 'nonzero', value, origins: [{category, path}]}`.
fn nonzero(value: Json, category: &str, path: &str) -> Json {
    Json::object(vec![
        ("kind", Json::str("nonzero")),
        ("value", value),
        (
            "origins",
            Json::Array(vec![Json::object(vec![
                ("category", Json::str(category)),
                ("path", Json::str(path)),
            ])]),
        ),
    ])
}

/// A record restriction's origin path: its provenance, or `source.node.<node>.<kind>`.
fn origin_path(r: &Json) -> String {
    match field(r, "provenance").as_str() {
        Some(p) if !p.is_empty() => p.to_string(),
        _ => format!(
            "source.node.{}.{}",
            rezanova_contract::json::number_text(field(r, "node").as_f64().unwrap_or_default()),
            field(r, "kind").as_str().unwrap_or_default()
        ),
    }
}

fn source_category(r: &Json) -> &'static str {
    if field(r, "kind").as_str() == Some("argument-denominator") {
        "argument-denominator"
    } else {
        "source"
    }
}

/// `qxTree`: an element of Q(x) as `elementTree` prints it.
fn qx_tree(f: &Json, x: &str) -> Json {
    let n = powers_tree(texts(field(f, "n")).iter().map(|c| rational_tree(c)).collect(), x);
    let d = powers_tree(texts(field(f, "d")).iter().map(|c| rational_tree(c)).collect(), x);
    if is_num(&d, "1") { n } else { op("Divide", vec![n, d]) }
}

/// `mvRestriction`: a restriction over the exponential basis, as `normalizationRestrictions` prints it.
fn mv_restriction(basis: &[Json], r: &Json, x: &str) -> Doc<Json> {
    let args: Vec<Json> = basis.iter().map(|b| qx_tree(b, x)).collect();
    let tree = |p: &Json| {
        let terms: Vec<Json> = items(p)
            .iter()
            .map(|term| {
                let mut factors = vec![qx_tree(field(term, "coefficient"), x)];
                for (i, n) in items(field(term, "powers")).iter().enumerate() {
                    let n = n.as_f64().unwrap_or_default();
                    if n != 0.0 {
                        let e = op("Exp", vec![args[i].clone()]);
                        factors.push(if n == 1.0 {
                            e
                        } else {
                            op("Power", vec![e, Json::Number(n)])
                        });
                    }
                }
                if factors.len() == 1 {
                    factors.pop().expect("one factor")
                } else {
                    op("Multiply", factors)
                }
            })
            .collect();
        match terms.len() {
            0 => super::math::num("0"),
            1 => terms.into_iter().next().expect("one term"),
            _ => op("Add", terms),
        }
    };
    let denominator = items(field(r, "denominator"));
    let one = denominator.len() == 1
        && items(field(&denominator[0], "powers"))
            .iter()
            .all(|n| n.as_f64() == Some(0.0))
        && texts(field(field(&denominator[0], "coefficient"), "n")) == ["1"]
        && texts(field(field(&denominator[0], "coefficient"), "d")) == ["1"];
    let n = tree(field(r, "numerator"));
    let value = proven(
        if one {
            n
        } else {
            op("Divide", vec![n, tree(field(r, "denominator"))])
        },
        Printer::Integration,
    )?;
    Ok(nonzero(value, source_category(r), &origin_path(r)))
}

/// A rational answer's primary part (`projectResultRecord`'s rational branch).
fn rational_primary(a: &Json) -> Doc<Json> {
    let x = field(a, "variable").as_str().unwrap_or_default().to_string();
    let polynomial = |p: &Json, variable: &str| proven(polynomial_tree(&texts(p), variable), Printer::Arithmetic);
    let mut used = HashSet::from([x.clone()]);
    let constant = fresh_name("C", &mut used);
    let rational_part = field(a, "rationalPart");
    let rational_tree_out = fraction_tree(&texts(field(rational_part, "n")), &texts(field(rational_part, "d")), &x);
    let conditions = field(a, "conditions");
    let input_denominator = polynomial(field(conditions, "inputDenominator"), &x)?;
    let rational_denominator = polynomial(field(conditions, "rationalDenominator"), &x)?;
    let log_norms = items(field(conditions, "logNorms"))
        .iter()
        .map(|p| polynomial(p, &x))
        .collect::<Doc<Vec<_>>>()?;
    let mut terms = Vec::new();
    for (index, t) in items(field(a, "terms")).iter().enumerate() {
        let root = fresh_name("a", &mut used);
        let coefficients = items(field(t, "argument"))
            .iter()
            .map(|c| polynomial(c, &root))
            .collect::<Doc<Vec<_>>>()?;
        let parts: Vec<Json> = coefficients
            .into_iter()
            .enumerate()
            .map(|(i, c)| {
                let tree = field(&c, "mathJson").clone();
                match i {
                    0 => tree,
                    1 => op("Multiply", vec![tree, Json::str(&x)]),
                    _ => op(
                        "Multiply",
                        vec![tree, op("Power", vec![Json::str(&x), Json::int(i as i64)])],
                    ),
                }
            })
            .collect();
        let argument = if parts.len() == 1 {
            parts.into_iter().next().expect("one part")
        } else {
            op("Add", parts)
        };
        let modulus = polynomial(field(t, "modulus"), &root)?;
        let weight = polynomial(field(t, "weight"), &root)?;
        let argument = proven(argument, Printer::Arithmetic)?;
        terms.push(Json::object(vec![
            ("rootVariable", Json::str(root)),
            ("modulus", modulus),
            ("weight", weight),
            ("argument", argument),
            ("norm", log_norms[index].clone()),
        ]));
    }
    let rational_part = proven(rational_tree_out, Printer::Arithmetic)?;
    let mut restrictions = Vec::new();
    let basis = items(field(a, "basis"));
    for r in items(field(a, "restrictions")) {
        restrictions.push(if r.has("numerator") {
            mv_restriction(basis, r, &x)?
        } else {
            let value = qx_tree(field(r, "value"), &x);
            nonzero(
                proven(value, Printer::Integration)?,
                source_category(r),
                &origin_path(r),
            )
        });
    }
    restrictions.push(nonzero(input_denominator, "input-denominator", "input.denominator"));
    restrictions.push(nonzero(
        rational_denominator,
        "primitive-denominator",
        "primitive.denominator",
    ));
    for (i, value) in log_norms.into_iter().enumerate() {
        restrictions.push(nonzero(value, "log-norm", &format!("primitive.log.{i}")));
    }
    Ok(Json::object(vec![
        ("kind", Json::str("rational-antiderivative")),
        ("semantics", Json::str("formal-local-complex")),
        ("variable", Json::str(&x)),
        ("integrationConstant", Json::str(constant)),
        ("rationalPart", rational_part),
        ("terms", Json::Array(terms)),
        ("restrictions", Json::Array(restrictions)),
    ]))
}

/// An exponential answer's or a non-elementary result's primary part (`projectExponential`).
fn exponential_primary(outcome: &str, a: &Json) -> Doc<Json> {
    let x = field(a, "variable").as_str().unwrap_or_default().to_string();
    let mut used = HashSet::from([x.clone()]);
    let generator = fresh_name("t", &mut used);
    let constant = fresh_name("C", &mut used);
    let element = |e: &Json| {
        let n = powers_tree(
            items(field(e, "n")).iter().map(|c| qx_tree(c, &x)).collect(),
            &generator,
        );
        let d = powers_tree(
            items(field(e, "d")).iter().map(|c| qx_tree(c, &x)).collect(),
            &generator,
        );
        if is_num(&d, "1") { n } else { op("Divide", vec![n, d]) }
    };
    let construction = Json::object(vec![
        ("kind", Json::str("rational-exponential")),
        ("generator", Json::str(&generator)),
        (
            "argument",
            proven(qx_tree(field(a, "argument"), &x), Printer::Integration)?,
        ),
    ]);
    let mut restrictions = Vec::new();
    let basis = items(field(a, "basis"));
    for r in items(field(a, "restrictions")) {
        restrictions.push(mv_restriction(basis, r, &x)?);
    }
    for c in items(field(a, "conditions")) {
        let path = field(c, "path").as_str().unwrap_or_default();
        let category = match field(c, "category").as_str().unwrap_or_default() {
            "construction" => "argument-denominator",
            "outer-denominator" if path.starts_with("input") => "input-denominator",
            "outer-denominator" => "primitive-denominator",
            other => other,
        };
        let category = category.to_string();
        restrictions.push(nonzero(
            proven(element(field(c, "value")), Printer::Integration)?,
            &category,
            path,
        ));
    }
    if outcome == "non-elementary" {
        let subject = proven(element(field(a, "integrand")), Printer::Integration)?;
        let obstruction = if field(a, "obstruction").as_str() == Some("laurent") {
            "laurent-component"
        } else {
            "nonconstant-residue"
        };
        return Ok(Json::object(vec![
            ("kind", Json::str("non-elementary")),
            ("variable", Json::str(&x)),
            ("subject", subject),
            ("construction", construction),
            ("supportedClass", Json::str("rational-in-one-rational-exponential")),
            ("obstruction", Json::str(obstruction)),
            ("restrictions", Json::Array(restrictions)),
        ]));
    }
    let mut terms = Vec::new();
    for t in items(field(a, "terms")) {
        let root = fresh_name("a", &mut used);
        let q = |p: &Json| proven(polynomial_tree(&texts(p), &root), Printer::Integration);
        let modulus = q(field(t, "modulus"))?;
        let weight = q(field(t, "weight"))?;
        let argument = proven(
            powers_tree(items(field(t, "argument")).iter().map(&element).collect(), &root),
            Printer::Integration,
        )?;
        let norm = proven(element(field(t, "norm")), Printer::Integration)?;
        terms.push(Json::object(vec![
            ("rootVariable", Json::str(root)),
            ("modulus", modulus),
            ("weight", weight),
            ("argument", argument),
            ("norm", norm),
        ]));
    }
    let field_part = proven(element(field(a, "fieldPart")), Printer::Integration)?;
    Ok(Json::object(vec![
        ("kind", Json::str("exponential-antiderivative")),
        ("semantics", Json::str("formal-local-complex")),
        ("variable", Json::str(&x)),
        ("integrationConstant", Json::str(constant)),
        ("construction", construction),
        ("fieldPart", field_part),
        ("terms", Json::Array(terms)),
        ("restrictions", Json::Array(restrictions)),
    ]))
}

/// The primary part of an answer record (`outcome` and its `answer`): what the early answer shows.
pub fn primary(outcome: &str, answer: &Json) -> Doc<Json> {
    match outcome {
        "antiderivative" => rational_primary(answer),
        _ => exponential_primary(outcome, answer),
    }
}

/// The checked answer's document.
pub fn answer_document(outcome: &str, answer: &Json) -> Doc<Json> {
    let primary = primary(outcome, answer)?;
    let (title, warnings) = match outcome {
        "non-elementary" => ("Verified non-elementary", vec![]),
        _ => ("Verified antiderivative", vec![Json::str(LOCAL_WARNING)]),
    };
    build_document(vec![
        ("outcomeKind", Json::str("success")),
        ("title", Json::str(title)),
        ("warnings", Json::Array(warnings)),
        ("primary", primary),
    ])
    .map_err(|f| authority_message(&f))
}

/// The default error title (`integrationError`).
pub const DEFAULT_TITLE: &str = "Integration could not complete";

/// `integrationError(message, title)`.
pub fn error_document(message: &str, title: &str) -> Json {
    let draft = vec![
        ("outcomeKind", Json::str("error")),
        ("title", Json::str(title)),
        ("error", Json::str(message)),
        ("warnings", Json::Array(vec![])),
    ];
    // An error document is a few short strings; only an enormous message could pass the bounds.
    build_document(draft.clone()).unwrap_or_else(|f| {
        let mut draft = draft;
        draft[2].1 = Json::str(authority_message(&f));
        build_document(draft).expect("a short error document")
    })
}
