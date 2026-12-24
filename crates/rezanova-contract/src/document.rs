// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Schema-7 result documents (`src/lib/result-contract/current/`), built as TypeScript's builders build them so the
//! texts compare byte for byte. W0C-1 PORT1 has the error document; PORT2b adds the builder the answer documents use.
//!
//! TypeScript's builders validate the shape and the size. Rust builds documents of the right shape by construction
//! (TypeScript's schema-7 validator checks every Rust document, spec §1), so only the size is checked here, with the
//! same bounds, reasons and messages.

use crate::json::Json;
use crate::limits::{Failure, Limits, size_sentence};
use crate::structured_value::{inspect, measure};

/// The label TypeScript's validator puts in its messages.
pub const LABEL: &str = "Canonical result";

/// The size part of `validateCanonicalResultDocument` with the shared bounds.
pub fn check_document(document: &Json) -> Result<(), Failure> {
    inspect(document, LABEL, Limits::DEFAULT).map(|_| ())
}

/// A draft's pairs, then `version: 7`: a document whose size is not checked yet.
pub fn unchecked_document(draft: Vec<(&str, Json)>) -> Json {
    let mut pairs = draft;
    pairs.push(("version", Json::int(SCHEMA_VERSION)));
    Json::object(pairs)
}

/// `buildCanonicalResultDocument(draft)`: the draft's pairs, then `version: 7`, checked as TypeScript checks it.
pub fn build_document(draft: Vec<(&str, Json)>) -> Result<Json, Failure> {
    let document = unchecked_document(draft);
    check_document(&document)?;
    Ok(document)
}

/// The title of an answer that was found and checked but is over a size bound (EQUATION-TIDY2 part 5).
pub const TOO_LARGE_TITLE: &str = "Solved, but too large to show";

/// What the page says about an answer that is over a size bound, for a document refused with `failure`; `None` when it
/// was refused for another reason.
pub fn too_large_message(document: &Json, failure: &Failure) -> Option<String> {
    if !failure.reason.is_size() {
        return None;
    }
    let size = size_sentence(failure.reason, measure(document), Limits::DEFAULT)?;
    Some(format!("The answer was found and checked. {size}"))
}

/// The message of TypeScript's `CanonicalResultAuthorityError` for a refused document.
pub fn authority_message(failure: &Failure) -> String {
    format!("Canonical result rejected: {}", failure.message)
}

/// The result contract's schema version.
pub const SCHEMA_VERSION: i64 = 7;

/// The title TypeScript's `equationError` uses by default.
pub const DEFAULT_ERROR_TITLE: &str = "Equation could not be solved";

/// An error document, as `equationError(message, title)` builds it (`src/lib/new-equation/error.ts`).
pub fn error_document(message: &str, title: &str) -> Json {
    Json::object(vec![
        ("outcomeKind", Json::str("error")),
        ("title", Json::str(title)),
        ("error", Json::str(message)),
        ("warnings", Json::Array(Vec::new())),
        ("version", Json::int(SCHEMA_VERSION)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::limits::Reason;

    #[test]
    fn the_builder_appends_the_version_and_refuses_an_oversized_document() {
        let d = build_document(vec![
            ("outcomeKind", Json::str("success")),
            ("warnings", Json::Array(Vec::new())),
        ]);
        assert_eq!(
            d.map(|d| d.to_text()),
            Ok(r#"{"outcomeKind":"success","warnings":[],"version":7}"#.to_string())
        );
        // The root, the array and 9,998 numbers are 10,000 values; the version is the 10,001st.
        let many = |n: usize| vec![("primary", Json::Array(vec![Json::int(1); n]))];
        assert!(build_document(many(9_997)).is_ok());
        let e = build_document(many(9_998)).expect_err("too many");
        assert_eq!(e.reason, Reason::NodeLimit);
        assert_eq!(
            too_large_message(&unchecked_document(many(9_998)), &e).as_deref(),
            Some("The answer was found and checked. It has 10,001 values, and the limit is 10,000.")
        );
        assert_eq!(
            authority_message(&e),
            "Canonical result rejected: Canonical result exceeds the 10000 node limit."
        );
    }

    #[test]
    fn the_error_document_reads_as_typescript_writes_it() {
        // JSON.stringify(equationError('Not solved by the Rust engine yet.')) in Node 24.
        assert_eq!(
            error_document("Not solved by the Rust engine yet.", DEFAULT_ERROR_TITLE).to_text(),
            r#"{"outcomeKind":"error","title":"Equation could not be solved","error":"Not solved by the Rust engine yet.","warnings":[],"version":7}"#
        );
        assert_eq!(
            error_document("a \"quoted\" message", "Check the rows").to_text(),
            r#"{"outcomeKind":"error","title":"Check the rows","error":"a \"quoted\" message","warnings":[],"version":7}"#
        );
    }
}
