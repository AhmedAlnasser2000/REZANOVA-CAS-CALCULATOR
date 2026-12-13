// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The bound-problem contract (part 4c-1, spec §14): pinned documents, the rows document read strictly, every
//! position in UTF-16 checked against the binder's byte ranges, and the corpus's contract digest, which the
//! WebAssembly module must reproduce byte for byte (`tools/input-wasm-check.mjs` reads `tests/data/`).

mod common;

use common::{parse_json, rows};
use rezanova_input::bind::{Bound, Field, Location, RowInput, bind};
use rezanova_input::contract::{bind_json, bound_json, json, rows_from_json, rows_json};
use rezanova_input::parse_math;

const DATA: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/corpus-contract.txt");

fn contract(spec: &[&str]) -> String {
    let input = rows(spec);
    bound_json(&input, &bind(&input))
}

/// A declaration row with a `where` field, its conditions bound in that field.
#[test]
fn declarations_and_where() {
    assert_eq!(
        contract(&["!param a, b where a < b", "a+b=1"]),
        r#"{"contract":"rezanova-input/bound-problem","version":2,"rows":[{"kind":"decl","keyword":"param","symbols":[0,1],"value":null,"conditions":[{"k":"infix","at":[0,5],"first":{"k":"sym","at":[0,1],"id":0},"rest":[{"op":"lt","operand":{"k":"sym","at":[4,5],"id":1}}]}]},{"kind":"math","tree":{"k":"infix","at":[0,5],"first":{"k":"infix","at":[0,3],"first":{"k":"sym","at":[0,1],"id":0},"rest":[{"op":"add","operand":{"k":"sym","at":[2,3],"id":1}}]},"rest":[{"op":"eq","operand":{"k":"num","at":[4,5],"value":"1"}}]}}],"symbols":[{"id":0,"key":"a","display":"a","kind":{"k":"param"},"origin":{"k":"declared","row":0},"target":false,"guards":[],"vars":[],"uses":2},{"id":1,"key":"b","display":"b","kind":{"k":"param"},"origin":{"k":"declared","row":0},"target":false,"guards":[],"vars":[],"uses":2}],"free":[],"targets":[],"blocked":false,"readings":[],"diagnostics":[]}"#
    );
}

/// Positions count UTF-16 code units: é is one unit (two bytes), 😀 two units (four bytes). A text whose removal
/// would leave a row that does not read offers no fix.
#[test]
fn positions_are_utf16() {
    assert_eq!(
        contract(&[r"x+\text{été}=2", r"y=\text{😀}"]),
        r#"{"contract":"rezanova-input/bound-problem","version":2,"rows":[{"kind":"math","tree":{"k":"infix","at":[0,14],"first":{"k":"infix","at":[0,12],"first":{"k":"sym","at":[0,1],"id":0},"rest":[{"op":"add","operand":{"k":"invalid","at":[2,12]}}]},"rest":[{"op":"eq","operand":{"k":"num","at":[13,14],"value":"2"}}]}},{"kind":"math","tree":{"k":"infix","at":[0,11],"first":{"k":"sym","at":[0,1],"id":1},"rest":[{"op":"eq","operand":{"k":"invalid","at":[2,11]}}]}}],"symbols":[{"id":0,"key":"x","display":"x","kind":{"k":"free"},"origin":{"k":"undeclared"},"target":false,"guards":[],"vars":[],"uses":1},{"id":1,"key":"y","display":"y","kind":{"k":"free"},"origin":{"k":"undeclared"},"target":false,"guards":[],"vars":[],"uses":1}],"free":[0,1],"targets":[],"blocked":true,"readings":[],"diagnostics":[{"rule":"text-in-math","level":"error","at":{"row":0,"field":"main","start":2,"end":12},"message":"Text is not read in a math row: “été”.","fixes":[]},{"rule":"text-in-math","level":"error","at":{"row":1,"field":"main","start":2,"end":11},"message":"Text is not read in a math row: “😀”.","fixes":[]}]}"#
    );
}

/// A `constant` row's meaning field (contract version 2): its positions are UTF-16 code units of that field, and a
/// fix's added row carries its meaning.
#[test]
fn meaning_field_positions() {
    let input = rows(&["!constant e: é-charge", r"F=k\cdot e^2"]);
    let b = bind(&input);
    let out = bound_json(&input, &b);
    let doc = json::parse_bounded(&out, 1 << 10).expect("the contract");
    check_positions(&input, &b, &doc);
    assert!(
        out.contains(r#""rule":"unknown-meaning","level":"error","at":{"row":0,"field":"meaning","start":0,"end":8}"#),
        "{out}"
    );
    let declared = bound_json(&rows(&[r"F=k\cdot e^2"]), &bind(&rows(&[r"F=k\cdot e^2"])));
    assert!(
        declared
            .contains(r#""addRows":[{"keyword":"constant","main":"e","where":null,"meaning":"elementary-charge"}]"#),
        "{declared}"
    );
}

/// A fix that adds a row, and a fix that only moves the cursor.
#[test]
fn fixes_with_rows_and_jumps() {
    assert_eq!(
        contract(&["1<x>2"]),
        r#"{"contract":"rezanova-input/bound-problem","version":2,"rows":[{"kind":"math","tree":{"k":"infix","at":[0,5],"first":{"k":"num","at":[0,1],"value":"1"},"rest":[{"op":"lt","operand":{"k":"sym","at":[2,3],"id":0}},{"op":"gt","operand":{"k":"num","at":[4,5],"value":"2"}}]}}],"symbols":[{"id":0,"key":"x","display":"x","kind":{"k":"free"},"origin":{"k":"undeclared"},"target":false,"guards":[],"vars":[],"uses":1}],"free":[0],"targets":[],"blocked":false,"readings":[],"diagnostics":[{"rule":"relation-both-ways","level":"warning","at":{"row":0,"field":"main","start":0,"end":5},"message":"This chain of relations points both ways.","fixes":[{"title":"split into \\(1<x\\) and \\(x>2\\)","edits":[{"at":{"row":0,"field":"main","start":0,"end":5},"text":"1<x"}],"addRows":[{"math":"x>2"}],"removeRows":[],"jump":null}]}]}"#
    );
    assert_eq!(
        contract(&[r"\placeholder{}+1=2"]),
        r#"{"contract":"rezanova-input/bound-problem","version":2,"rows":[{"kind":"math","tree":{"k":"infix","at":[0,18],"first":{"k":"infix","at":[0,16],"first":{"k":"invalid","at":[0,14]},"rest":[{"op":"add","operand":{"k":"num","at":[15,16],"value":"1"}}]},"rest":[{"op":"eq","operand":{"k":"num","at":[17,18],"value":"2"}}]}}],"symbols":[],"free":[],"targets":[],"blocked":true,"readings":[],"diagnostics":[{"rule":"empty-slot","level":"error","at":{"row":0,"field":"main","start":0,"end":14},"message":"This slot is empty.","fixes":[{"title":"go to the slot","edits":[],"addRows":[],"removeRows":[],"jump":{"row":0,"field":"main","start":0,"end":14}}]}]}"#
    );
}

/// The rows document round-trips, and anything else is refused with a reason, never guessed.
#[test]
fn rows_documents_are_read_strictly() {
    let input = vec![
        RowInput::Math("x+\"é\"\\n=😀".into()),
        RowInput::Decl {
            keyword: "param".into(),
            main: "a > 0".into(),
            where_field: Some("a < b".into()),
            meaning: None,
        },
        RowInput::Decl {
            keyword: "var".into(),
            main: "x".into(),
            where_field: None,
            meaning: None,
        },
        RowInput::Decl {
            keyword: "constant".into(),
            main: "q".into(),
            where_field: None,
            meaning: Some("elementary-charge".into()),
        },
    ];
    assert_eq!(rows_from_json(&rows_json(&input)), Ok(input));
    let refused = |doc: &str| rows_from_json(doc).map(|_| ()).unwrap_err().message;
    let doc = |body: &str| format!(r#"{{"contract":"rezanova-input/rows","version":2,"rows":[{body}]}}"#);
    assert_eq!(
        refused(r#"{"contract":"rezanova-input/rows","version":2.0,"rows":[]}"#),
        "the version is not 2"
    );
    assert_eq!(
        refused(r#"{"contract":"rows","version":2,"rows":[]}"#),
        r#"the contract is not "rezanova-input/rows""#
    );
    assert_eq!(
        refused(r#"{"contract":"rezanova-input/rows","version":2,"rows":[],"extra":1}"#),
        r#"the document has an unknown key "extra""#
    );
    assert_eq!(
        refused(&doc(r#"{"math":"x","main":"y"}"#)),
        r#"row 0 has an unknown key "main""#
    );
    assert_eq!(refused(&doc(r#"{"math":1}"#)), "row 0's math is not a string");
    assert_eq!(refused(&doc(r#"{"keyword":"var"}"#)), "row 0's main is not a string");
    assert_eq!(refused(&doc("1")), "row 0 is not an object");
    assert_eq!(refused("[]"), "the document is not an object");
    assert!(refused("{").starts_with("not JSON: "));
    assert!(bind_json(&doc(r#"{"math":"x+1=2"}"#)).is_ok());
}

/// Every position of a bound problem's contract, back in bytes, is the binder's own range.
fn check_positions(input: &[RowInput], b: &Bound, doc: &json::Value) {
    let text = |at: &Location| match (&input[at.row], at.field) {
        (RowInput::Math(t), _) => t.as_str(),
        (RowInput::Decl { main, .. }, Field::Main) => main.as_str(),
        (RowInput::Decl { where_field, .. }, Field::Where) => where_field.as_deref().unwrap_or(""),
        (RowInput::Decl { meaning, .. }, Field::Meaning) => meaning.as_deref().unwrap_or(""),
    };
    let units = |t: &str, byte: usize| t[..byte].encode_utf16().count().to_string();
    let num = |v: Option<&json::Value>| match v {
        Some(json::Value::Number(n)) => n.clone(),
        other => panic!("not a number: {other:?}"),
    };
    let same = |at: &Location, j: &json::Value| {
        let t = text(at);
        assert_eq!(num(j.get("row")), at.row.to_string(), "{input:?}");
        assert_eq!(num(j.get("start")), units(t, at.start), "{input:?} {at:?}");
        assert_eq!(num(j.get("end")), units(t, at.end), "{input:?} {at:?}");
    };
    let list = |key: &str| match doc.get(key) {
        Some(json::Value::Array(items)) => items.clone(),
        _ => panic!("{key} missing"),
    };
    assert_eq!(list("readings").len(), b.readings.len());
    assert_eq!(list("diagnostics").len(), b.diagnostics.len());
    for (r, j) in b.readings.iter().zip(list("readings")) {
        same(&r.at, j.get("at").expect("at"));
    }
    for (d, j) in b.diagnostics.iter().zip(list("diagnostics")) {
        same(&d.at, j.get("at").expect("at"));
        let Some(json::Value::Array(fixes)) = j.get("fixes") else {
            panic!("fixes")
        };
        for (f, jf) in d.fixes.iter().zip(fixes) {
            let Some(json::Value::Array(edits)) = jf.get("edits") else {
                panic!("edits")
            };
            for (e, je) in f.edits.iter().zip(edits) {
                same(&e.at, je.get("at").expect("at"));
            }
        }
    }
}

/// FNV-1a, 64 bits: the digest the WebAssembly check recomputes.
fn fnv(hash: &mut u64, bytes: &[u8]) {
    for &b in bytes {
        *hash ^= u64::from(b);
        *hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
}

/// Every corpus row's contract reads back with our own reader and the test helpers' independent one, its positions
/// are the binder's ranges in UTF-16, and the digest of all of them is pinned for the WebAssembly check.
#[test]
fn corpus_contracts_read_back_and_are_pinned() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/equation-parity/corpus.json");
    let corpus = parse_json(&std::fs::read_to_string(path).expect("corpus.json"));
    let (mut hash, mut total, mut math, mut blocked) = (0xcbf2_9ce4_8422_2325_u64, 0, 0, 0);
    for case in corpus.get("cases").expect("cases").as_array() {
        let latex = case.get("latex").and_then(|l| l.as_str()).expect("latex");
        let input = [RowInput::Math(latex.into())];
        let b = bind(&input);
        let out = bind_json(&rows_json(&input)).expect("the corpus binds");
        assert_eq!(out, bound_json(&input, &b));
        let doc = json::parse_bounded(&out, 1 << 10).unwrap_or_else(|e| panic!("{latex:?}: {e}"));
        parse_json(&out);
        check_positions(&input, &b, &doc);
        fnv(&mut hash, out.as_bytes());
        fnv(&mut hash, b"\n");
        total += 1;
        math += usize::from(parse_math(latex).is_ok());
        blocked += usize::from(b.blocked());
    }
    let pinned = format!("fnv1a64 {hash:016x}\nrows {total}\nmath {math}\nblocked {blocked}\n");
    let file = std::fs::read_to_string(DATA).unwrap_or_default();
    assert_eq!(file, pinned, "update {DATA} after reviewing the contract change");
}
