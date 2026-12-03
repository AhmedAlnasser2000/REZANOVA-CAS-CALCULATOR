//! The bound-problem contract (W0A-4 INPUT1 part 4c-1, spec §14): rows in, the bound problem out, both as
//! versioned JSON, for the WebAssembly boundary and every later consumer (the page, the engine, History).
//!
//! - **In** (`rezanova-input/rows`, version 1): `{"contract", "version", "rows": [{"math"} | {"keyword", "main",
//!   "where"?}]}`. Unknown keys, a wrong contract name or version, and malformed JSON are typed errors.
//! - **Out** (`rezanova-input/bound-problem`, version 1): the rows with their bound trees, the symbols, the free names
//!   and targets, the readings with their switches, and the diagnostics with their fixes (see [`write`]).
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
/// The contracts' version.
pub const VERSION: u32 = 1;

/// Why a rows document was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContractError {
    /// What was wrong, in plain English.
    pub message: String,
}

fn refuse(message: String) -> ContractError {
    ContractError { message }
}

/// Reads a rows document (`rezanova-input/rows`, version 1).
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
    only(fields, &["keyword", "main", "where"], &what)?;
    let where_field = match r.get("where") {
        None | Some(Value::Null) => None,
        w => Some(text(w, &format!("{what}'s where"))?),
    };
    Ok(RowInput::Decl {
        keyword: text(r.get("keyword"), &format!("{what}'s keyword"))?,
        main: text(r.get("main"), &format!("{what}'s main"))?,
        where_field,
    })
}

/// Binds a rows document and writes the bound problem: the whole contract in one call.
pub fn bind_json(src: &str) -> Result<String, ContractError> {
    let rows = rows_from_json(src)?;
    let bound = bind(&rows);
    Ok(bound_json(&rows, &bound))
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
