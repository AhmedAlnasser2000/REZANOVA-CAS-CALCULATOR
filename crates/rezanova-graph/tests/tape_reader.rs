// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Graphing's JSON reader and the loading of a tape (K1 specification G5): what is read, what is refused and with
//! which reason, and the merging of instructions that compute the same thing.

use rezanova_graph::base::json::{self, Json, JsonErrorKind, MAX_DEPTH};
use rezanova_graph::base::rational::Rational;
use rezanova_graph::base::tape::{
    Instruction, Kind, MAX_INSTRUCTIONS, MAX_LIST_LENGTH, MAX_SYMBOLS, Part, SymbolKind, Tape, TapeError, Unary,
};

fn tape(symbols: &str, code: &str, result: usize) -> String {
    format!(
        r#"{{"contract":"rezanova-graph/tape","version":1,"symbols":[{symbols}],"code":[{code}],"result":{result}}}"#
    )
}

const XY: &str = r#"{"name":"x","kind":"box"},{"name":"y","kind":"box"}"#;
const XA: &str = r#"{"name":"x","kind":"box"},{"name":"a","kind":"parameter"}"#;

#[test]
fn json_values_are_read() {
    let value = json::read(
        " { \"a\" : [1, -2.5e+3, true, false, null, \"x\\n\\u00e9\\ud83d\\ude00\"], \"b\": {} , \"c\":[] } ",
    )
    .unwrap();
    let a = value.get("a").unwrap().as_array().unwrap();
    assert_eq!(a[0], Json::Number("1".into()));
    assert_eq!(a[1], Json::Number("-2.5e+3".into()));
    assert_eq!(
        (&a[2], &a[3], &a[4]),
        (&Json::Bool(true), &Json::Bool(false), &Json::Null)
    );
    assert_eq!(a[5].as_str(), Some("x\né😀"));
    assert_eq!(value.get("b"), Some(&Json::Object(vec![])));
    assert_eq!(value.get("c"), Some(&Json::Array(vec![])));
    assert_eq!(json::read("\"θ ≤ π\"").unwrap().as_str(), Some("θ ≤ π"));
    assert_eq!(json::read("12").unwrap().as_index(), Some(12));
    assert_eq!(json::read("-12").unwrap().as_whole(), Some(-12));
    assert_eq!(
        (
            json::read("-12").unwrap().as_index(),
            json::read("1.0").unwrap().as_whole()
        ),
        (None, None)
    );
}

#[test]
fn json_that_is_not_json_is_refused_where_it_goes_wrong() {
    use JsonErrorKind::*;
    let cases: [(&str, JsonErrorKind, usize); 22] = [
        ("", UnexpectedEnd, 0),
        ("[1,", UnexpectedEnd, 3),
        ("[1 2]", UnexpectedByte, 3),
        ("{\"a\" 1}", UnexpectedByte, 5),
        ("{a:1}", UnexpectedByte, 1),
        ("[1,]", UnexpectedByte, 3),
        ("tru", UnexpectedByte, 0),
        ("nul", UnexpectedByte, 0),
        ("01", BadNumber, 2),
        ("-", BadNumber, 1),
        ("1.", BadNumber, 2),
        ("1e", BadNumber, 2),
        (".5", UnexpectedByte, 0),
        ("+1", UnexpectedByte, 0),
        ("\"a", UnexpectedEnd, 2),
        ("\"a\tb\"", BadString, 2),
        ("\"\\x\"", BadString, 2),
        ("\"\\u12g4\"", BadString, 5),
        ("\"\\ud83d\"", BadString, 7),
        ("\"\\ud83d\\u0041\"", BadString, 13),
        ("{\"a\":1,\"a\":2}", RepeatedKey, 7),
        ("1 2", TrailingText, 2),
    ];
    for (text, kind, at) in cases {
        let error = json::read(text).expect_err(text);
        assert_eq!((error.kind, error.at), (kind, at), "{text}");
    }
}

#[test]
fn json_nesting_is_bounded_without_recursion() {
    let nested = |depth: usize| "[".repeat(depth) + &"]".repeat(depth);
    assert!(json::read(&nested(MAX_DEPTH)).is_ok());
    let error = json::read(&nested(MAX_DEPTH + 1)).unwrap_err();
    assert_eq!((error.kind, error.at), (JsonErrorKind::TooDeep, MAX_DEPTH));
    // A million brackets are refused at once, not followed.
    assert_eq!(
        json::read(&"[".repeat(1_000_000)).unwrap_err().kind,
        JsonErrorKind::TooDeep
    );
    assert_eq!(
        json::read(&"{\"a\":".repeat(1_000_000)).unwrap_err().kind,
        JsonErrorKind::TooDeep
    );
}

#[test]
fn a_tape_is_loaded() {
    let loaded = Tape::load(&tape(
        XA,
        r#"["symbol",0],["symbol",1],["mul",0,1],["number","0.1"],["add",2,3]"#,
        4,
    ))
    .unwrap();
    // x·a + 0.1 is one form of x, with the slider as its factor and the number as its addend (G8).
    assert_eq!(
        loaded.code(),
        [
            Instruction::Symbol(0),
            Instruction::Symbol(1),
            Instruction::Number(Rational::from_decimal("0.1").unwrap()),
            Instruction::Affine {
                value: 0,
                scale: 1,
                shift: 2
            },
        ]
    );
    assert_eq!(loaded.exact(), [false, true, true, false]);
    assert_eq!(loaded.result(), 3);
    assert_eq!(
        (loaded.count(SymbolKind::Box), loaded.count(SymbolKind::Parameter)),
        (1, 1)
    );
    assert_eq!(loaded.symbols()[1].name, "a");
    assert!(loaded.kinds().iter().all(|kind| *kind == Kind::Scalar));
}

/// A ring, max(√(x²+y²) − 1, 0.5 − √(x²+y²)), written as a tree: the root appears twice, with everything under it.
const RING: &str = r#"["symbol",0],["pown",0,2],["symbol",1],["pown",2,2],["add",1,3],["sqrt",4],["number","1"],["sub",5,6],
    ["number","0.5"],["symbol",0],["pown",9,2],["symbol",1],["pown",11,2],["add",12,10],["sqrt",13],["sub",8,14],["max",7,15]"#;

#[test]
fn repeated_parts_are_merged_on_loading() {
    let loaded = Tape::load(&tape(XY, RING, 16)).unwrap();
    // 17 written instructions; x, y, x², y², their sum (written in both orders) and its root are each kept once.
    // The two sides are forms of the root, 1·r − 1 and −1·r + 0.5, with the numbers 1, −1 and 0.5 (G8).
    assert_eq!(loaded.code().len(), 12, "{:?}", loaded.code());
    let roots = loaded
        .code()
        .iter()
        .filter(|i| matches!(i, Instruction::Unary(Unary::Sqrt, _)))
        .count();
    assert_eq!(roots, 1);
    assert_eq!(loaded.result(), 11);
    // A difference and a quotient depend on the order of their operands and are not merged across it.
    let apart = Tape::load(&tape(
        XY,
        r#"["symbol",0],["symbol",1],["sub",0,1],["sub",1,0],["div",2,3]"#,
        4,
    ))
    .unwrap();
    assert_eq!(apart.code().len(), 5);
    // What the result does not need is dropped.
    let unused = Tape::load(&tape(XY, r#"["symbol",0],["symbol",1],["sqrt",1],["neg",0]"#, 3)).unwrap();
    assert_eq!(
        unused.code(),
        [Instruction::Symbol(0), Instruction::Unary(Unary::Neg, 0)]
    );
}

#[test]
fn a_tape_that_breaks_the_contract_is_refused_with_its_reason() {
    let refused = |text: String| Tape::load(&text).unwrap_err();
    let code = |code: &str| refused(tape(XA, code, 0));
    assert!(matches!(refused("[1".into()), TapeError::Json(_)));
    assert_eq!(refused("[]".into()), TapeError::Field("tape"));
    assert_eq!(
        refused(r#"{"contract":"rezanova-graph/tape","version":1,"symbols":[],"code":[["number","1"]]}"#.into()),
        TapeError::Field("result")
    );
    assert_eq!(
        refused(tape(XA, r#"["number","1"]"#, 0).replace("\"result\"", "\"extra\":1,\"result\"")),
        TapeError::Field("unknown")
    );
    assert_eq!(
        refused(tape(XA, r#"["number","1"]"#, 0).replace("\"version\":1", "\"version\":2")),
        TapeError::Contract
    );
    assert_eq!(
        refused(tape(XA, r#"["number","1"]"#, 0).replace("rezanova-graph/tape", "another/tape")),
        TapeError::Contract
    );
    assert_eq!(
        refused(tape(r#"{"name":"x","kind":"axis"}"#, r#"["number","1"]"#, 0)),
        TapeError::Field("symbols")
    );
    assert_eq!(
        refused(tape(r#"{"name":"x","kind":"box","unit":"m"}"#, r#"["number","1"]"#, 0)),
        TapeError::Field("symbols")
    );
    assert_eq!(refused(tape(XA, "", 0)), TapeError::InstructionCount);
    assert_eq!(refused(tape(XA, r#"["number","1"]"#, 1)), TapeError::Result);
    assert_eq!(code(r#""number""#), TapeError::Shape(0));
    assert_eq!(code(r#"["number"]"#), TapeError::Shape(0));
    assert_eq!(code(r#"["number",1]"#), TapeError::Shape(0));
    assert_eq!(code(r#"["symbol",0],["add",0]"#), TapeError::Shape(1));
    assert_eq!(code(r#"["symbol",0],["pown",0,"2"]"#), TapeError::Shape(1));
    assert_eq!(code(r#"["symbol",0],["pown",0,1.5]"#), TapeError::Shape(1));
    assert_eq!(code(r#"["constant","tau"]"#), TapeError::Shape(0));
    assert!(matches!(code(r#"["number","1,5"]"#), TapeError::Number(0, _)));
    assert!(matches!(code(r#"["number","inf"]"#), TapeError::Number(0, _)));
    assert_eq!(code(r#"["symbol",2]"#), TapeError::Operand(0));
    assert_eq!(code(r#"["symbol",0],["neg",1]"#), TapeError::Operand(1));
    assert_eq!(code(r#"["symbol",0],["neg",5]"#), TapeError::Operand(1));
    assert_eq!(code(r#"["symbol",0],["neg",-1]"#), TapeError::Operand(1));
    // An operator of a later part is named with the part; one that no part has is unknown.
    assert_eq!(code(r#"["symbol",0],["sin",0]"#), TapeError::NotYet(1, Part::K2));
    assert_eq!(code(r#"["symbol",0],["pow",0,0]"#), TapeError::NotYet(1, Part::K2));
    assert_eq!(code(r#"["symbol",0],["conj",0]"#), TapeError::NotYet(1, Part::K4));
    assert_eq!(code(r#"["symbol",0],["frobnicate",0]"#), TapeError::UnknownOperator(1));
    // Lists: no list inside a list; a position and a range's ends are exact numbers or parameters.
    assert_eq!(code(r#"["numbers",["1","2"]],["list",[0]]"#), TapeError::Kind(1));
    assert_eq!(code(r#"["symbol",0],["length",0]"#), TapeError::Kind(1));
    assert_eq!(code(r#"["symbol",0],["number","1"],["index",0,1]"#), TapeError::Kind(2));
    assert_eq!(
        code(r#"["numbers",["1","2"]],["symbol",0],["index",0,1]"#),
        TapeError::NotExact(2)
    );
    assert_eq!(
        code(r#"["symbol",0],["number","1"],["range",1,1,0]"#),
        TapeError::NotExact(2)
    );
    assert_eq!(
        code(r#"["number","1"],["neg",0],["range",0,0,1]"#),
        TapeError::NotExact(2)
    );
    // The limits, read from the exported constants.
    let many = |n: usize| vec![r#"["number","1"]"#; n].join(",");
    assert!(Tape::load(&tape(XA, &many(MAX_INSTRUCTIONS), 0)).is_ok());
    assert_eq!(
        refused(tape(XA, &many(MAX_INSTRUCTIONS + 1), 0)),
        TapeError::InstructionCount
    );
    let numbers = |n: usize| format!(r#"["numbers",[{}]]"#, vec![r#""1""#; n].join(","));
    assert!(Tape::load(&tape(XA, &numbers(MAX_LIST_LENGTH), 0)).is_ok());
    assert_eq!(
        refused(tape(XA, &numbers(MAX_LIST_LENGTH + 1), 0)),
        TapeError::ListLength(0)
    );
    let symbols = |n: usize| vec![r#"{"name":"s","kind":"box"}"#; n].join(",");
    assert!(Tape::load(&tape(&symbols(MAX_SYMBOLS), r#"["number","1"]"#, 0)).is_ok());
    assert_eq!(
        refused(tape(&symbols(MAX_SYMBOLS + 1), r#"["number","1"]"#, 0)),
        TapeError::SymbolCount
    );
}
