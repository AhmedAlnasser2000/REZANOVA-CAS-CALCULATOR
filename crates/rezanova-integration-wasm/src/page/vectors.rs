// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The switch-over's parity check (Integration PORT4 G1, harness builds and tests only): every case of
//! `tests/vectors/page.tsv`, which TypeScript's page service answered once each (`tools/integration-port/page-cases.ts`),
//! answered again by [`super::respond`].
//!
//! - **Where TypeScript answered:** Rust's document is the same text, and its early answer is the document's primary
//!   part (TypeScript's early answer is the presentation of its document's primary part on every such case: the
//!   vectors' `same`).
//! - **Where TypeScript gave an error document:** Rust's is the same text, except where TypeScript stopped on its own
//!   integer-size cap or crashed (a JavaScript stack overflow), or on a test's tiny budgets counted in TypeScript's
//!   units: there a Rust answer is better, and a Rust stop on the same budget is the same kind of outcome.
//!
//! - **Where the page's Compute Engine parse failed** (the tree holds `parseError`): the page shows its message in
//!   `integrationError`'s document, as before; the case checks that document.
//!
//! The summary is `identical better`, or the first case that differs.

use rezanova_contract::json::{Json, parse};

/// TypeScript stops Rust does not have: its integer-size caps and its call stack.
fn typescript_only(document: &str) -> bool {
    document.contains("resource-limit: integer") || document.contains("Maximum call stack size exceeded")
}

/// Replays the vectors: `identical better` or the first difference.
pub fn replay(text: &str) -> Result<String, String> {
    let (mut identical, mut better) = (0, 0);
    for line in text.lines().filter(|l| !l.is_empty()) {
        let cols: Vec<&str> = line.split('\t').collect();
        let [
            name,
            source,
            limits,
            tree,
            outcome,
            _stop,
            document,
            _preview,
            flag,
            _ms,
        ] = cols[..]
        else {
            return Err(format!("a malformed line: {line:.80}"));
        };
        let source = parse(source)
            .ok()
            .and_then(|s| s.as_str().map(String::from))
            .ok_or("a source")?;
        // The Compute Engine's parse stays on the page: when it fails, the page shows its message, as before.
        if let Some(message) = parse(tree)
            .ok()
            .and_then(|t| t.get("parseError").and_then(Json::as_str).map(String::from))
        {
            if super::document::error_document(&message, super::document::DEFAULT_TITLE).to_text() != document {
                return Err(format!("{name}: the page's parse failure differs"));
            }
            identical += 1;
            continue;
        }
        let (work, allocation) = match limits.split_once(',') {
            Some((w, a)) => (
                w.parse::<u64>().map_err(|_| "work")?,
                a.parse::<u64>().map_err(|_| "allocation")?,
            ),
            None => {
                let d = rezanova_integration::contract::DEFAULT_LIMITS;
                (d.work, d.allocation)
            }
        };
        let request = Json::object(vec![
            ("action", Json::str("solve")),
            ("source", Json::str(source)),
            ("limits", super::saved::limits_json((work, allocation))),
            ("tree", Json::str(tree)),
        ])
        .to_text();
        let mut previews = Vec::new();
        let response = parse(&super::respond(&request, &mut |p| previews.push(p.to_string())))
            .map_err(|_| format!("{name}: an unreadable response"))?;
        let got = response.get("document").ok_or(format!("{name}: no document"))?;
        let got_text = got.to_text();
        let answered = got.get("outcomeKind").and_then(Json::as_str) == Some("success");
        if got_text == document {
            if answered {
                let [preview] = &previews[..] else {
                    return Err(format!("{name}: {} early answers", previews.len()));
                };
                let primary = parse(preview).ok().and_then(|p| p.get("primary").cloned());
                if primary.as_ref() != got.get("primary") || flag != "same" {
                    return Err(format!("{name}: the early answer is not the document's primary part"));
                }
            }
            identical += 1;
            continue;
        }
        let limited = limits != "-" && got.get("title").and_then(Json::as_str) == Some("Execution limit reached");
        if outcome == "error" && (typescript_only(document) || limits != "-") && (answered || limited) {
            better += usize::from(answered);
            identical += usize::from(!answered);
            continue;
        }
        return Err(format!(
            "{name}: Rust's document differs\n  Rust:       {got_text:.600}\n  TypeScript: {document:.600}"
        ));
    }
    Ok(format!("{identical} {better}"))
}
