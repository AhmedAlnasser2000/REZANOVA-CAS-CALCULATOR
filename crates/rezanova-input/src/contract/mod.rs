// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The bound-problem contract (W0A-4 INPUT1 part 4c-1, spec §14): rows in, the bound problem out, both as
//! versioned JSON, for the WebAssembly boundary and every later consumer (the page, the engine, History).
//!
//! - **In** (`rezanova-input/rows`, version 2): `{"contract", "version", "rows": [{"math"} | {"keyword", "main",
//!   "where"?, "meaning"?}]}`. Unknown keys, a wrong contract name or version, and malformed JSON are typed errors.
//! - **Out** (`rezanova-input/bound-problem`, version 2): the rows with their bound trees, the symbols, the free names
//!   and targets, the readings with their switches, and the diagnostics with their fixes (see [`write`]).
//! - **Meanings** (`rezanova-input/meanings`, version 2): the meaning registry, for the page's suggestions.
//! - **Version 2** (W0A-8, 2026-12-03): declaration rows gain `meaning` (`constant` rows), and a location's
//!   `field` may be `"meaning"`.
//! - **Positions** are UTF-16 code units of the row's field, as JavaScript strings index them.

pub mod json;
mod write;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::bind::{RowInput, bind};
use json::Value;
pub use write::bound_json;

/// The name of the rows contract.
pub const ROWS: &str = "rezanova-input/rows";
/// The name of the bound-problem contract.
pub const BOUND_PROBLEM: &str = "rezanova-input/bound-problem";
/// The name of the meanings document.
pub const MEANINGS: &str = "rezanova-input/meanings";
/// The rules document's name (W0B-1 WIRING1 part 1b).
pub const RULES: &str = "rezanova-input/rules";
/// The contracts' version.
pub const VERSION: u32 = 2;

/// Why a rows document was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContractError {
    /// What was wrong, in plain English.
    pub message: String,
}

fn refuse(message: String) -> ContractError {
    ContractError { message }
}

/// Reads a rows document (`rezanova-input/rows`, version 2).
pub fn rows_from_json(src: &str) -> Result<Vec<RowInput>, ContractError> {
    let doc = json::parse(src).map_err(|e| refuse(format!("not JSON: {e}")))?;
    let Value::Object(fields) = &doc else {
        return Err(refuse("the document is not an object".into()));
    };
    only(fields, &["contract", "version", "rows"], "the document")?;
    match doc.get("contract") {
        Some(Value::String(c)) if c == ROWS => {}
        _ => return Err(refuse(format!("the contract is not {ROWS:?}"))),
    }
    match doc.get("version") {
        Some(Value::Number(v)) if *v == format!("{VERSION}") => {}
        _ => return Err(refuse(format!("the version is not {VERSION}"))),
    }
    let Some(Value::Array(rows)) = doc.get("rows") else {
        return Err(refuse("rows is not an array".into()));
    };
    rows.iter().enumerate().map(|(k, r)| row(k, r)).collect()
}

fn only(fields: &[(String, Value)], allowed: &[&str], what: &str) -> Result<(), ContractError> {
    match fields.iter().find(|(k, _)| !allowed.contains(&k.as_str())) {
        Some((k, _)) => Err(refuse(format!("{what} has an unknown key {k:?}"))),
        None => Ok(()),
    }
}

fn text(v: Option<&Value>, what: &str) -> Result<String, ContractError> {
    match v {
        Some(Value::String(s)) => Ok(s.clone()),
        _ => Err(refuse(format!("{what} is not a string"))),
    }
}

fn row(k: usize, r: &Value) -> Result<RowInput, ContractError> {
    let what = format!("row {k}");
    let Value::Object(fields) = r else {
        return Err(refuse(format!("{what} is not an object")));
    };
    if r.get("math").is_some() {
        only(fields, &["math"], &what)?;
        return Ok(RowInput::Math(text(r.get("math"), &format!("{what}'s math"))?));
    }
    only(fields, &["keyword", "main", "where", "meaning"], &what)?;
    let where_field = match r.get("where") {
        None | Some(Value::Null) => None,
        w => Some(text(w, &format!("{what}'s where"))?),
    };
    let meaning = match r.get("meaning") {
        None | Some(Value::Null) => None,
        m => Some(text(m, &format!("{what}'s meaning"))?),
    };
    Ok(RowInput::Decl {
        keyword: text(r.get("keyword"), &format!("{what}'s keyword"))?,
        main: text(r.get("main"), &format!("{what}'s main"))?,
        where_field,
        meaning,
    })
}

/// Binds a rows document and writes the bound problem: the whole contract in one call.
pub fn bind_json(src: &str) -> Result<String, ContractError> {
    let rows = rows_from_json(src)?;
    let bound = bind(&rows);
    Ok(bound_json(&rows, &bound))
}

/// The meaning registry as a document, for the page's suggestions (W0A-8): every meaning's id, kind, name, own
/// symbol, conventional symbols, and whether a `constant` row takes it.
///
/// `{"contract", "version", "meanings": [{"id", "kind": "math-constant" | "exact-constant" | "measured-constant" |
/// "set" | "name", "name", "symbol", "symbols": [text], "constant": bool}]}`
pub fn meanings_json() -> String {
    use crate::bind::meanings::{MEANINGS as REGISTRY, MeaningKind, accepts_constant};
    let mut out = format!("{{\"contract\":\"{MEANINGS}\",\"version\":{VERSION},\"meanings\":[");
    for (k, m) in REGISTRY.iter().enumerate() {
        if k > 0 {
            out.push(',');
        }
        let kind = match m.kind {
            MeaningKind::MathConstant => "math-constant",
            MeaningKind::PhysicalConstant { exact: true } => "exact-constant",
            MeaningKind::PhysicalConstant { exact: false } => "measured-constant",
            MeaningKind::Set => "set",
            MeaningKind::Name => "name",
        };
        out.push_str("{\"id\":");
        json::string(&mut out, m.id);
        out.push_str(&format!(",\"kind\":\"{kind}\",\"name\":"));
        json::string(&mut out, m.name);
        out.push_str(",\"symbol\":");
        json::string(&mut out, m.symbol);
        out.push_str(",\"symbols\":[");
        for (j, s) in m.symbols.iter().enumerate() {
            if j > 0 {
                out.push(',');
            }
            json::string(&mut out, s);
        }
        out.push_str(&format!("],\"constant\":{}}}", accepts_constant(m)));
    }
    out.push_str("]}");
    out
}

/// The binder's rules as a document, for the page's Settings and Problems panel (W0B-1 WIRING1 part 1b): every
/// rule's id, the level of its diagnostics (readings say "reading") and a plain-words title.
///
/// `{"contract", "version", "rules": [{"id", "level": "error" | "warning" | "hint" | "reading", "title"}]}`
pub fn rules_json() -> String {
    use crate::bind::rules::{Level, Rule};
    let mut out = format!("{{\"contract\":\"{RULES}\",\"version\":{VERSION},\"rules\":[");
    for (k, r) in Rule::ALL.iter().enumerate() {
        if k > 0 {
            out.push(',');
        }
        let level = if r.is_reading() {
            "reading"
        } else {
            match r.level() {
                Level::Error => "error",
                Level::Warning => "warning",
                Level::Hint => "hint",
            }
        };
        out.push_str("{\"id\":");
        json::string(&mut out, r.id());
        out.push_str(&format!(",\"level\":\"{level}\",\"title\":"));
        json::string(&mut out, r.title());
        out.push('}');
    }
    out.push_str("]}");
    out
}

/// Writes a rows document for these rows (the inverse of [`rows_from_json`]).
pub fn rows_json(rows: &[RowInput]) -> String {
    let mut out = format!("{{\"contract\":\"{ROWS}\",\"version\":{VERSION},\"rows\":[");
    for (k, r) in rows.iter().enumerate() {
        if k > 0 {
            out.push(',');
        }
        write::row_input(&mut out, r);
    }
    out.push_str("]}");
    out
}
