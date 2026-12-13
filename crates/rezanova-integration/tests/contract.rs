// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT1 G5: the boundary contract (`rezanova-integration/problem` in, `rezanova-integration/result` out).
//! - **A classic integral** solves end to end: the answer, the familiar form, and a proof that replays against the
//!   same input with no producer.
//! - **Typed outcomes:** exponentials solve (PORT2) unless they form independent families (`unsupported`); stops and
//!   domain errors are `error` with their code; malformed documents are `invalid-input`, never a panic.
//! - **Exponential proofs replay (PORT2 G5):** every exponential corpus result's proof, of kind 1 to 4, replays
//!   against its own problem.
//! - **Determinism:** the same document gives the same bytes.

use rezanova_integration::contract::json::{JSON_BOUNDS, Value, parse};
use rezanova_integration::contract::{compared_part, parse_problem, solve_json};
use rezanova_integration::harness::ctx;
use rezanova_integration::proof::{DEFAULT_BOUNDS, replay_rational};

fn poly(cs: &[&str]) -> String {
    let items: Vec<String> = cs.iter().map(|c| format!("\"{c}\"")).collect();
    format!("[{}]", items.join(","))
}

fn atom(n: &[&str], d: &[&str]) -> String {
    format!("{{\"q\":{{\"n\":{},\"d\":{}}}}}", poly(n), poly(d))
}

fn problem(nodes: &[String], root: usize, extra: &str) -> String {
    format!(
        "{{\"contract\":\"rezanova-integration/problem\",\"version\":1,\"variable\":\"x\",\"nodes\":[{}],\"root\":{root},\"supplied\":[]{extra}}}",
        nodes.join(",")
    )
}

fn field<'a>(doc: &'a Value, key: &str) -> &'a Value {
    doc.get(key).unwrap_or_else(|| panic!("no {key}"))
}

fn result(text: &str) -> Value {
    parse(text, JSON_BOUNDS).unwrap_or_else(|e| panic!("{}: {text}", e.reason))
}

fn outcome(text: &str) -> (String, Option<String>) {
    let doc = result(text);
    let code = doc.get("error").map(|e| field(e, "code").as_str().unwrap().to_string());
    (field(&doc, "outcome").as_str().unwrap().to_string(), code)
}

fn unbase64(text: &str) -> Vec<u8> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => c - b'A',
        b'a'..=b'z' => c - b'a' + 26,
        b'0'..=b'9' => c - b'0' + 52,
        b'+' => 62,
        b'/' => 63,
        _ => panic!("not base64"),
    };
    let mut out = Vec::new();
    for chunk in text.as_bytes().chunks(4) {
        let data: Vec<u8> = chunk.iter().copied().filter(|&c| c != b'=').map(value).collect();
        let n = data
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, &v)| n | (u32::from(v) << (18 - 6 * i)));
        out.extend(n.to_be_bytes()[1..data.len()].iter());
    }
    out
}

#[test]
fn a_classic_integral_solves_and_its_proof_replays() {
    // ∫ 1/(x²+1) dx = arctan x.
    let text = problem(&[atom(&["1"], &["1", "0", "1"])], 0, "");
    let out = solve_json(&text);
    assert_eq!(out, solve_json(&text), "the same document gives the same bytes");
    let doc = result(&out);
    assert_eq!(outcome(&out), ("antiderivative".into(), None));
    let answer = field(&doc, "answer");
    assert_eq!(field(answer, "terms").as_array().unwrap().len(), 1);
    let pieces = field(
        &field(field(&doc, "readable"), "groups").as_array().unwrap()[0],
        "pieces",
    );
    assert!(
        pieces.as_array().unwrap().iter().any(|p| p.get("atan").is_some()),
        "{out}"
    );
    let usage = field(&doc, "usage");
    assert!(field(usage, "work").as_str().unwrap().parse::<u64>().unwrap() > 0);

    // The proof replays against the same lowered input, with no producer.
    let bytes = unbase64(field(&doc, "proof").as_str().unwrap());
    let c = &mut ctx();
    let p = parse_problem(c, &text).unwrap();
    let (_, proof) = replay_rational(c, &p.domain, &p.input, &bytes, DEFAULT_BOUNDS).unwrap();
    assert_eq!(proof.candidate.terms.len(), 1);

    // The compared part keeps the header, the outcome and the answer, and drops the Rust-only parts.
    let compared = compared_part(&out).unwrap();
    assert!(compared.starts_with(
        "{\"contract\":\"rezanova-integration/result\",\"version\":1,\"outcome\":\"antiderivative\",\"answer\":{\"variable\":\"x\""
    ));
    assert!(compared.ends_with("}}}") && !compared.contains("readable") && !compared.contains("proof"));
    assert!(out.starts_with(&compared[..compared.len() - 1]));
}

#[test]
fn outcomes_are_typed() {
    // An exponential atom solves (PORT2): ∫ e^x dx; two independent families stay unsupported: e^x + e^{x²}.
    let exp = problem(&["{\"exp\":{\"n\":[\"0\",\"1\"],\"d\":[\"1\"]}}".into()], 0, "");
    assert_eq!(outcome(&solve_json(&exp)), ("exponential-antiderivative".into(), None));
    let families = problem(
        &[
            "{\"exp\":{\"n\":[\"0\",\"1\"],\"d\":[\"1\"]}}".into(),
            "{\"exp\":{\"n\":[\"0\",\"0\",\"1\"],\"d\":[\"1\"]}}".into(),
            "{\"add\":[0,1]}".into(),
        ],
        2,
        "",
    );
    assert_eq!(outcome(&solve_json(&families)), ("unsupported".into(), None));
    // An exponential problem under budgets too small to finish stops with a typed resource error, at every size.
    let arctan = |extra: &str| {
        problem(
            &[
                "{\"exp\":{\"n\":[\"0\",\"1\"],\"d\":[\"1\"]}}".into(),
                "{\"exp\":{\"n\":[\"0\",\"2\"],\"d\":[\"1\"]}}".into(),
                atom(&["1"], &["1"]),
                "{\"add\":[1,2]}".into(),
                "{\"div\":[0,3]}".into(),
            ],
            4,
            extra,
        )
    };
    assert_eq!(outcome(&solve_json(&arctan(""))).0, "exponential-antiderivative");
    for work in [1u64, 100, 10_000, 1_000_000] {
        let text = arctan(&format!(",\"limits\":{{\"work\":\"{work}\"}}"));
        assert_eq!(
            outcome(&solve_json(&text)),
            ("error".into(), Some("resource-limit".into())),
            "work {work}"
        );
    }
    // A budget too small to finish stops with a typed resource error.
    let small = problem(
        &[atom(&["1"], &["-1", "0", "0", "0", "0", "0", "0", "1"])],
        0,
        ",\"limits\":{\"work\":\"1000\"}",
    );
    assert_eq!(
        outcome(&solve_json(&small)),
        ("error".into(), Some("resource-limit".into()))
    );
    // 1 / 0 is a domain error of the integrand.
    let zero = problem(
        &[atom(&["1"], &["1"]), atom(&[], &["1"]), "{\"div\":[0,1]}".into()],
        2,
        "",
    );
    assert_eq!(
        outcome(&solve_json(&zero)),
        ("error".into(), Some("division-by-zero".into()))
    );
}

#[test]
fn malformed_documents_are_invalid_input() {
    let good = problem(&[atom(&["1"], &["0", "1"])], 0, "");
    assert_eq!(outcome(&solve_json(&good)).0, "antiderivative");
    let cases = [
        "{\"contract\":".to_string(),
        good.replace("\"version\":1", "\"version\":2"),
        good.replace("integration/problem", "integration/result"),
        good.replace("\"n\":[\"1\"]", "\"n\":[\"2/4\"]"),
        good.replace("\"n\":[\"1\"]", "\"n\":[\"1/0\"]"),
        good.replace("\"n\":[\"1\"]", "\"n\":[\"01\"]"),
        good.replace("\"n\":[\"1\"]", "\"n\":[1]"),
        good.replace("\"root\":0", "\"root\":3"),
        good.replace("\"q\":", "\"r\":"),
        good.replace("\"d\":[\"0\",\"1\"]", "\"d\":[]"),
        problem(&[atom(&["1"], &["1"]), "{\"neg\":5}".into()], 1, ""),
        problem(
            &[atom(&["1"], &["1"]), atom(&["1"], &["1"]), "{\"add\":[1,0]}".into()],
            2,
            "",
        ),
        good.replace("}}]", "},\"z\":1}]"),
        good.replace("\"supplied\":[]", "\"supplied\":[{\"root\":0}]"),
        good.replace("\"supplied\":[]", "\"supplied\":[],\"limits\":{\"work\":\"-1\"}"),
        format!("{good} x"),
    ];
    for text in cases {
        assert_eq!(
            outcome(&solve_json(&text)),
            ("error".into(), Some("invalid-input".into())),
            "{text}"
        );
    }
}

const EXP_RECORDS: &str = include_str!("vectors/records-exp.tsv");

#[test]
fn every_exponential_result_proof_replays() {
    use rezanova_integration::proof::exp::replay_exponential;
    use rezanova_integration::proof::negative::replay_nonelementary;
    let mut kinds = [0; 4];
    for line in EXP_RECORDS.lines() {
        let f: Vec<&str> = line.split('\t').collect();
        let out = solve_json(f[1]);
        let doc = result_unbounded(&out);
        let Some(proof) = doc.get("proof").and_then(Value::as_str) else {
            continue;
        };
        let bytes = unbase64(proof);
        let c = &mut ctx();
        let p = parse_problem(c, f[1]).unwrap();
        let (o, input) = (&p.domain, &p.input);
        match field(&doc, "outcome").as_str().unwrap() {
            "antiderivative" => {
                replay_rational(c, o, input, &bytes, DEFAULT_BOUNDS)
                    .unwrap_or_else(|e| panic!("{}: {}", f[0], e.reason));
                kinds[0] += 1;
            }
            "exponential-antiderivative" => {
                replay_exponential(c, o, input, &bytes, DEFAULT_BOUNDS)
                    .unwrap_or_else(|e| panic!("{}: {}", f[0], e.reason));
                kinds[1] += 1;
            }
            "non-elementary" => {
                let (_, proof) = replay_nonelementary(c, o, input, &bytes, DEFAULT_BOUNDS)
                    .unwrap_or_else(|e| panic!("{}: {}", f[0], e.reason));
                let residue = matches!(
                    proof.obstruction,
                    rezanova_integration::exp_certificate::Obstruction::Residue(_)
                );
                kinds[if residue { 2 } else { 3 }] += 1;
            }
            other => panic!("{}: {other} with a proof", f[0]),
        }
    }
    assert_eq!(
        kinds,
        [4, 69, 26, 6],
        "cancelled, exponential, nonconstant residue, Laurent"
    );
}

fn result_unbounded(text: &str) -> Value {
    let bounds = rezanova_integration::contract::json::JsonBounds {
        bytes: usize::MAX,
        values: usize::MAX,
        ..JSON_BOUNDS
    };
    parse(text, bounds).unwrap_or_else(|e| panic!("{}: {text}", e.reason))
}
