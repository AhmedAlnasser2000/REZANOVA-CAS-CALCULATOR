// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The stored problem (port of `storesRows`, `src/lib/new-equation/problem-record.ts`; the page builds the record,
//! the solver only checks it): whether a record stores exactly the request's rows.

use rezanova_contract::json::{Json, write_string};

/// A row as stored: only the fields it has, in the binder's order.
fn stored_row(row: &Json) -> Json {
    if let Some(math) = row.get("math") {
        return Json::Object(vec![("math".to_string(), math.clone())]);
    }
    let mut out = Vec::new();
    for key in ["keyword", "main", "where", "meaning"] {
        if let Some(v) = row.get(key) {
            out.push((key.to_string(), v.clone()));
        }
    }
    Json::Object(out)
}

/// `canonical`: JSON with every object's keys sorted (by UTF-16 code units), so two records compare by content alone.
fn canonical(v: &Json, out: &mut String) {
    match v {
        Json::Array(items) => {
            out.push('[');
            for (i, x) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                canonical(x, out);
            }
            out.push(']');
        }
        Json::Object(pairs) => {
            let mut sorted: Vec<&(String, Json)> = pairs.iter().collect();
            sorted.sort_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
            out.push('{');
            for (i, (k, x)) in sorted.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_string(k, out);
                out.push(':');
                canonical(x, out);
            }
            out.push('}');
        }
        other => out.push_str(&other.to_text()),
    }
}

fn canonical_text(v: &Json) -> String {
    let mut out = String::new();
    canonical(v, &mut out);
    out
}

/// `storesRows`: whether the record's rows are exactly these rows, field for field.
pub fn stores_rows(problem: &Json, rows: &[Json]) -> bool {
    let stored = problem
        .get("rows")
        .map_or_else(|| "undefined".to_string(), canonical_text);
    stored == canonical_text(&Json::Array(rows.iter().map(stored_row).collect()))
}
