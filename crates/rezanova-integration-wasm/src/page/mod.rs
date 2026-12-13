// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! New Integration's page in Rust (Integration PORT4 G1; `integration-port4-spec.md`, G1): the page parses the typed
//! source with the Compute Engine and sends the tree; Rust reads it ([`read`]), solves and checks it (PORT1–2), and
//! answers with the page's schema-7 document ([`document`]), byte for byte with TypeScript's service before the switch,
//! its early answer before the check, Rust's own usage and checks, and the saved file ([`saved`]).
//!
//! **The request** (JSON): `action` (`solve`, `open` or `verify`), `source`, `limits` (`{work, allocation}`), `tree`
//! (the parse as JSON text), and for `open` and `verify` the saved `file`. Neither solves: `open` replays the file's
//! proof against its own source (the tree is the parse of the file's source); `verify` replays it against the file's
//! source (`savedTree`, its parse) and shows the page's integral (`tree`) equal to it, so a saved answer is checked for
//! the integral on the page, written however it is.
//!
//! **The response** (JSON): `document`, `request` (for `open`, the file's source with the page's limits), `usage`,
//! `checks`, and when they apply
//! `stop` (a limit's reason), `failedStage` (`solve` or `verify`) and `artifact` (the saved file).
//!
//! **The early answer** (JSON, through `preview`): `{primary, usage}`, the unchecked answer's primary part.

pub mod document;
pub mod math;
pub mod read;
pub mod saved;
#[cfg(any(test, feature = "harness"))]
pub mod vectors;

use rezanova_contract::json::{Json, parse};
use rezanova_integration::contract::{Problem, solve_problem, verify_problem};
use rezanova_integration::execution::{Code, Ctx, Limits};
use rezanova_integration::proof::wire::DEFAULT_BOUNDS;

use document::{DEFAULT_TITLE, answer_document, error_document, primary};
use read::Stop;

const SOLVED: [&str; 3] = ["antiderivative", "exponential-antiderivative", "non-elementary"];

/// A response under construction.
struct Response {
    document: Json,
    request: (String, (u64, u64)),
    usage: (u64, u64),
    checks: Vec<String>,
    stop: Option<String>,
    failed: Option<&'static str>,
    artifact: Option<String>,
}

impl Response {
    fn failure(
        message: &str,
        title: &str,
        request: (String, (u64, u64)),
        usage: (u64, u64),
        stage: &'static str,
    ) -> Response {
        Response {
            document: error_document(message, title),
            request,
            usage,
            checks: Vec::new(),
            stop: None,
            failed: Some(stage),
            artifact: None,
        }
    }

    fn text(self) -> String {
        let mut pairs = vec![
            ("document", self.document),
            (
                "request",
                Json::object(vec![
                    ("source", Json::str(self.request.0)),
                    ("limits", saved::limits_json(self.request.1)),
                ]),
            ),
            ("usage", saved::limits_json(self.usage)),
            ("checks", Json::Array(self.checks.into_iter().map(Json::str).collect())),
        ];
        if let Some(stop) = self.stop {
            pairs.push(("stop", Json::str(stop)));
        }
        if let Some(stage) = self.failed {
            pairs.push(("failedStage", Json::str(stage)));
        }
        if let Some(file) = self.artifact {
            pairs.push(("artifact", Json::str(file)));
        }
        Json::object(pairs).to_text()
    }
}

/// TypeScript's title for an algebra error's code.
fn title(code: &str) -> &'static str {
    match code {
        "resource-limit" => "Execution limit reached",
        "verification-failed" => "Verification failed",
        _ => "Invalid input",
    }
}

/// TypeScript's sentence for an unsupported family (`execution-input.ts`).
fn unsupported_sentence(reason: &str) -> String {
    match reason.rsplit(' ').next().unwrap_or_default() {
        "independent-families" => {
            "The surviving expression uses independent exponential families. Their broader decision procedure is not supported yet.".into()
        }
        "constant-extension" => "The surviving expression requires a constant extension, which is not supported yet.".into(),
        other => other.to_string(),
    }
}

/// The checks Rust made for an answer.
fn checks(outcome: &str, obstruction: Option<&str>, replayed: bool) -> Vec<String> {
    let third = if replayed {
        "Saved Rust proof replayed against this integral"
    } else {
        match outcome {
            "antiderivative" => "Checked formal rational primitive",
            "exponential-antiderivative" => "Certified exponential construction and primitive",
            _ => "Certified exponential construction and complete reduction decision",
        }
    };
    let fourth = match (outcome, obstruction) {
        ("non-elementary", Some("laurent")) => "Complete negative Laurent-component rational RDE certificate",
        ("non-elementary", _) => "Checked nonconstant normal residue obstruction",
        _ => "Complete derivative identity",
    };
    [
        "Exact source lowering and exclusions",
        "Checked exponential normalization and complete coverage",
        third,
        fourth,
        "Retained conditions",
        "Exact result conversion and authority",
    ]
    .map(String::from)
    .to_vec()
}

fn usage_of(record: &Json) -> (u64, u64) {
    let one = |key: &str| {
        record
            .get("usage")
            .and_then(|u| u.get(key))
            .and_then(Json::as_str)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0)
    };
    (one("work"), one("allocation"))
}

fn add(a: (u64, u64), b: (u64, u64)) -> (u64, u64) {
    (a.0.saturating_add(b.0), a.1.saturating_add(b.1))
}

/// A result record as the page's response. `answered`: whether the early answer was given (a failure after it is a
/// failure to check). `replayed`: a saved file's proof was replayed.
fn respond_to_record(
    record: &str,
    read_usage: (u64, u64),
    request: (String, (u64, u64)),
    answered: bool,
    replayed: bool,
    proof_source: (&str, (u64, u64)),
) -> Response {
    let Ok(record) = parse(record) else {
        return Response::failure(
            "The engine's result could not be read.",
            DEFAULT_TITLE,
            request,
            read_usage,
            "verify",
        );
    };
    let usage = add(read_usage, usage_of(&record));
    let outcome = record.get("outcome").and_then(Json::as_str).unwrap_or_default();
    let reason = record.get("reason").and_then(Json::as_str).unwrap_or_default();
    let stage = if answered || replayed { "verify" } else { "solve" };
    match outcome {
        "unsupported" => Response::failure(
            &unsupported_sentence(reason),
            "Unsupported structure",
            request,
            usage,
            "solve",
        ),
        "error" => {
            let code = record
                .get("error")
                .and_then(|e| e.get("code"))
                .and_then(Json::as_str)
                .unwrap_or_default();
            let mut r = Response::failure(&format!("{code}: {reason}"), title(code), request, usage, stage);
            if code == "resource-limit" {
                r.stop = Some(reason.to_string());
            }
            r
        }
        _ if SOLVED.contains(&outcome) => {
            let answer = record.get("answer").cloned().unwrap_or(Json::Null);
            match answer_document(outcome, &answer) {
                Err(message) => Response::failure(&message, DEFAULT_TITLE, request, usage, "verify"),
                Ok(document) => {
                    let proof = record.get("proof").and_then(Json::as_str).unwrap_or_default();
                    let obstruction = answer.get("obstruction").and_then(Json::as_str);
                    Response {
                        document,
                        artifact: Some(saved::write(proof_source.0, proof_source.1, outcome, proof)),
                        request,
                        usage,
                        checks: checks(outcome, obstruction, replayed),
                        stop: None,
                        failed: None,
                    }
                }
            }
        }
        _ => Response::failure(
            "The engine's result could not be read.",
            DEFAULT_TITLE,
            request,
            usage,
            stage,
        ),
    }
}

/// Reads the tree text into a problem within `limits`, or the failure response.
fn problem(
    tree: &str,
    limits: (u64, u64),
    request: &(String, (u64, u64)),
) -> Result<(Problem, (u64, u64)), Box<Response>> {
    let ctx = &mut Ctx::new(Limits {
        work: limits.0,
        allocation: limits.1,
    });
    let usage = |ctx: &Ctx| {
        let u = ctx.usage();
        (u.work, u.allocation)
    };
    let stop = |ctx: &Ctx, s: Stop| match s {
        Stop::Unsupported(message) => {
            Response::failure(&message, "Unsupported structure", request.clone(), usage(ctx), "solve")
        }
        Stop::Algebra(e) => {
            let mut r = Response::failure(
                &format!("{}: {}", e.code.name(), e.reason),
                title(e.code.name()),
                request.clone(),
                usage(ctx),
                "solve",
            );
            if matches!(e.code, Code::Resource(_)) {
                r.stop = Some(e.reason.clone());
            }
            r
        }
    };
    let tree = match parse(tree) {
        Ok(t) => t,
        // Only a tree nested past JSON's reading depth fails to parse: far past the reading's depth bound.
        Err(_) => {
            return Err(Box::new(stop(
                ctx,
                Stop::Algebra(rezanova_integration::execution::Error {
                    code: read::BOUND,
                    reason: "expression structure".into(),
                }),
            )));
        }
    };
    match read::read(
        ctx,
        &tree,
        Limits {
            work: limits.0,
            allocation: limits.1,
        },
    ) {
        Err(s) => Err(Box::new(stop(ctx, s))),
        Ok(mut p) => {
            let spent = usage(ctx);
            // The reading spent part of the budgets; the solve has the rest.
            p.limits = Limits {
                work: limits.0.saturating_sub(spent.0),
                allocation: limits.1.saturating_sub(spent.1),
            };
            Ok((p, spent))
        }
    }
}

/// Answers a page request (the module's `rint_solve`). `preview` hears the early answer.
pub fn respond(text: &str, preview: &mut dyn FnMut(&str)) -> String {
    let invalid = || {
        Response::failure(
            "Invalid request or source exceeds 64 KiB.",
            DEFAULT_TITLE,
            (String::new(), (0, 0)),
            (0, 0),
            "solve",
        )
        .text()
    };
    let Ok(request) = parse(text) else { return invalid() };
    let action = request.get("action").and_then(Json::as_str).unwrap_or_default();
    let source = request
        .get("source")
        .and_then(Json::as_str)
        .filter(|s| saved::bounded_source(s));
    let limits = request.get("limits").and_then(saved::read_limits);
    let tree = request.get("tree").and_then(Json::as_str);
    let (Some(source), Some(limits), Some(tree)) = (source, limits, tree) else {
        return invalid();
    };
    let asked = (source.to_string(), limits);
    match action {
        "solve" => {
            let (problem, read_usage) = match problem(tree, limits, &asked) {
                Ok(p) => p,
                Err(r) => return r.text(),
            };
            let mut answered = false;
            let mut early_failure = None;
            let record = solve_problem(&problem, &mut |ctx, outcome, answer| {
                answered = true;
                let u = ctx.usage();
                let shown = parse(answer)
                    .map_err(|_| "The engine's answer could not be read.".to_string())
                    .and_then(|a| primary(outcome, &a));
                match shown {
                    Ok(primary) => preview(
                        &Json::object(vec![
                            ("primary", primary),
                            ("usage", saved::limits_json(add(read_usage, (u.work, u.allocation)))),
                        ])
                        .to_text(),
                    ),
                    Err(message) => early_failure = Some(message),
                }
            });
            if let Some(message) = early_failure {
                // TypeScript stopped at the early answer's projection, before checking.
                return Response::failure(&message, DEFAULT_TITLE, asked, read_usage, "solve").text();
            }
            respond_to_record(&record, read_usage, asked.clone(), answered, false, (source, limits)).text()
        }
        "open" | "verify" => {
            let file = request.get("file").and_then(Json::as_str).unwrap_or_default();
            let saved = match saved::read(file) {
                Ok(s) => s,
                Err(message) => {
                    let title = if message == saved::OLDER_FILE {
                        "Saved file not supported"
                    } else {
                        "Invalid saved file"
                    };
                    return Response::failure(&message, title, asked, (0, 0), "verify").text();
                }
            };
            let (shown_request, budget) = if action == "open" {
                if saved.source != source {
                    return Response::failure(
                        "The parsed source is not the saved file's.",
                        "Invalid saved file",
                        asked,
                        (0, 0),
                        "verify",
                    )
                    .text();
                }
                // As TypeScript did: the file's source, run within the page's limits.
                ((saved.source.clone(), limits), limits)
            } else {
                (asked.clone(), limits)
            };
            let (current, read_usage) = match problem(tree, budget, &shown_request) {
                Ok(p) => p,
                Err(mut r) => {
                    r.failed = Some("verify");
                    return r.text();
                }
            };
            let record = if action == "open" {
                verify_problem(&current, &current, &saved.outcome, &saved.proof, DEFAULT_BOUNDS)
            } else {
                let saved_tree = request.get("savedTree").and_then(Json::as_str).unwrap_or("null");
                match problem(saved_tree, budget, &shown_request) {
                    Ok((saved_problem, _)) => {
                        verify_problem(&current, &saved_problem, &saved.outcome, &saved.proof, DEFAULT_BOUNDS)
                    }
                    Err(mut r) => {
                        r.failed = Some("verify");
                        return r.text();
                    }
                }
            };
            let (file_source, file_limits) = (shown_request.0.clone(), shown_request.1);
            respond_to_record(
                &record,
                read_usage,
                shown_request,
                false,
                true,
                (&file_source, file_limits),
            )
            .text()
        }
        _ => invalid(),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_page_matches_typescript_on_every_case() {
        let text = include_str!("../../../rezanova-integration/tests/vectors/page.tsv");
        let summary = super::vectors::replay(text).unwrap_or_else(|e| panic!("{e}"));
        // The counts the WebAssembly check (tools/integration-port/wasm-parity.mjs) compares with.
        let pinned = include_str!("../../../rezanova-integration/tests/vectors/records-digest.txt");
        let count = |key: &str| {
            pinned
                .lines()
                .find_map(|l| l.strip_prefix(key))
                .unwrap_or_default()
                .trim()
                .to_string()
        };
        assert_eq!(
            summary,
            format!("{} {}", count("page-identical "), count("page-better ")),
            "identical, better"
        );
    }
}
