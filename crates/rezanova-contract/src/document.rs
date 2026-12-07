//! Schema-7 result documents (`src/lib/result-contract/current/`), built as TypeScript's builders build them so the
//! texts compare byte for byte. W0C-1 PORT1 has the error document; the answer documents come with PORT2.

use crate::json::Json;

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
