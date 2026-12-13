// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The input language's contract checks the stored problem uses (the part of `src/lib/input-language/contract.ts`
//! that `equation-problem-schema.ts` imports): page rows, symbol kinds, origins and the binder's build identity. Key
//! order is part of a shape, as TypeScript's `Object.keys(v).join()` comparison makes it.

use crate::json::Json;

/// The bound problem's contract name.
pub const BOUND_PROBLEM: &str = "rezanova-input/bound-problem";
/// The bound problem's contract version.
pub const VERSION: i64 = 2;

const KEYWORDS: [&str; 7] = ["var", "param", "constant", "let", "function", "sequence", "index"];
const DOMAINS: [&str; 6] = ["R", "C", "Q", "Z", "N0", "N1"];

/// Whether `v` has exactly these keys, in this order.
fn keys_are(v: &Json, want: &[&str]) -> bool {
    v.as_object()
        .is_some_and(|p| p.len() == want.len() && p.iter().zip(want).all(|((k, _), w)| k == w))
}

fn is_str(v: Option<&Json>) -> bool {
    v.is_some_and(|x| x.as_str().is_some())
}

/// `count`: a safe integer ≥ 0.
pub fn is_count(v: Option<&Json>) -> bool {
    v.and_then(Json::as_safe_integer).is_some_and(|n| n >= 0)
}

/// `isSymKind`: a symbol kind of the bound problem.
pub fn is_sym_kind(v: &Json) -> bool {
    let k = v.get("k").and_then(Json::as_str);
    match k {
        Some("var" | "param" | "sequence" | "matrix" | "local" | "independent" | "free") => keys_are(v, &["k"]),
        Some("index") => {
            keys_are(v, &["k", "domain"])
                && v.get("domain")
                    .is_some_and(|d| matches!(d, Json::Null) || d.as_str().is_some_and(|s| DOMAINS.contains(&s)))
        }
        Some("let" | "function" | "field") => keys_are(v, &["k", "arity"]) && is_count(v.get("arity")),
        Some("builtin" | "constant") => keys_are(v, &["k", "id"]) && is_str(v.get("id")),
        _ => false,
    }
}

/// `isOrigin`: where a symbol of the bound problem comes from.
pub fn is_origin(v: &Json) -> bool {
    match v.get("k").and_then(Json::as_str) {
        Some("declared" | "inline" | "meaning" | "local") => keys_are(v, &["k", "row"]) && is_count(v.get("row")),
        Some("builtin" | "undeclared") => keys_are(v, &["k"]),
        Some("default" | "inferred") => keys_are(v, &["k", "rule"]) && is_str(v.get("rule")),
        _ => false,
    }
}

/// `validRowInput`: a page row as the binder takes it, `{ math }` or a declaration row.
pub fn valid_row_input(v: &Json) -> bool {
    let Some(pairs) = v.as_object() else {
        return false;
    };
    if v.has("math") {
        return pairs.len() == 1 && is_str(v.get("math"));
    }
    let optional_text = |x: Option<&Json>| x.is_none_or(|x| matches!(x, Json::Null | Json::String(_)));
    v.get("keyword")
        .and_then(Json::as_str)
        .is_some_and(|k| KEYWORDS.contains(&k))
        && is_str(v.get("main"))
        && optional_text(v.get("where"))
        && optional_text(v.get("meaning"))
        && pairs
            .iter()
            .all(|(k, _)| matches!(k.as_str(), "keyword" | "main" | "where" | "meaning"))
}

/// `BUILD_IDENTITY`: `rezanova-input <major>.<minor>.<patch> fnv1a64:<16 lowercase hex digits>`.
pub fn is_build_identity(s: &str) -> bool {
    let Some(rest) = s.strip_prefix("rezanova-input ") else {
        return false;
    };
    let Some((version, hash)) = rest.split_once(" fnv1a64:") else {
        return false;
    };
    let parts: Vec<&str> = version.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
        && hash.len() == 16
        && hash.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse;

    fn j(text: &str) -> Json {
        parse(text).expect("parse")
    }

    #[test]
    fn row_inputs_as_typescript_accepts_them() {
        for (text, ok) in [
            (r#"{"math":"x"}"#, true),
            (r#"{"math":1}"#, false),
            (r#"{"math":"x","main":"y"}"#, false),
            (r#"{"keyword":"var","main":"x"}"#, true),
            (r#"{"main":"x","keyword":"var","where":null,"meaning":"m"}"#, true),
            (r#"{"keyword":"vars","main":"x"}"#, false),
            (r#"{"keyword":"var","main":"x","where":1}"#, false),
            (r#"{"keyword":"var","main":"x","extra":""}"#, false),
            ("[]", false),
            ("null", false),
        ] {
            assert_eq!(valid_row_input(&j(text)), ok, "{text}");
        }
    }

    #[test]
    fn kinds_and_origins_keep_key_order() {
        assert!(is_sym_kind(&j(r#"{"k":"var"}"#)));
        assert!(is_sym_kind(&j(r#"{"k":"index","domain":null}"#)));
        assert!(is_sym_kind(&j(r#"{"k":"index","domain":"N0"}"#)));
        assert!(!is_sym_kind(&j(r#"{"domain":"N0","k":"index"}"#)));
        assert!(!is_sym_kind(&j(r#"{"k":"index","domain":"N2"}"#)));
        assert!(is_sym_kind(&j(r#"{"k":"let","arity":0}"#)));
        assert!(!is_sym_kind(&j(r#"{"k":"let","arity":-1}"#)));
        assert!(!is_sym_kind(&j(r#"{"k":"let","arity":1.5}"#)));
        assert!(is_sym_kind(&j(r#"{"k":"constant","id":"pi"}"#)));
        assert!(!is_sym_kind(&j(r#"{"k":"other"}"#)));
        assert!(is_origin(&j(r#"{"k":"declared","row":3}"#)));
        assert!(is_origin(&j(r#"{"k":"undeclared"}"#)));
        assert!(is_origin(&j(r#"{"k":"inferred","rule":"r"}"#)));
        assert!(!is_origin(&j(r#"{"k":"inferred"}"#)));
        assert!(!is_origin(&j(r#"{"row":3,"k":"declared"}"#)));
    }

    #[test]
    fn build_identities() {
        assert!(is_build_identity("rezanova-input 0.1.0 fnv1a64:0123456789abcdef"));
        for bad in [
            "rezanova-input 0.1 fnv1a64:0123456789abcdef",
            "rezanova-input 0.1.0 fnv1a64:0123456789ABCDEF",
            "rezanova-input 0.1.0 fnv1a64:0123456789abcde",
            "rezanova-input 0..0 fnv1a64:0123456789abcdef",
            "rezanova-input 0.1.0 fnv1a64:0123456789abcdef\n",
            "rezanova-equation 0.1.0 fnv1a64:0123456789abcdef",
        ] {
            assert!(!is_build_identity(bad), "{bad}");
        }
    }
}
