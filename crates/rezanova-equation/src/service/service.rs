// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The worker-owned entry (port of `service/service.ts`, `executeEquation`): one execution context covers reading the
//! rows, deciding, verification, projection and presentation. A typed stop while presenting falls back to the plain
//! presentation. With a preview callback, a decided answer is handed over (laid out, not checked yet) before
//! verification starts.
//!
//! The response is TypeScript's `EquationResponse` without `elapsedMs`, which the worker measures; `usage` is this
//! engine's own work and allocation (spec §5: not compared). A run on a route not ported yet answers PORT1's
//! "Not solved by the Rust engine yet.".

use rezanova_contract::document::TOO_LARGE_TITLE;
use rezanova_contract::json::Json;

use crate::core::decide::decide_equation;
use crate::core::execution::{Code, Ctx, EqError, Refinement, Stop};
use crate::core::parameters::assume::{assume_outcome, assumption_condition};
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::solution_set::{EquationOutcome, resource_outcome};
use crate::core::tidy;
use crate::new_equation::error::equation_error;
use crate::new_equation::rows::RowNote;
use crate::new_equation::types::{EquationRequest, read_request};
use crate::presentation::{present_all, present_condition_list};
use crate::result::{
    EquationAssumed, ResultError, preview_equation_document, project_conditions, project_equation_outcome,
    with_stored_problem,
};
use crate::service::input::{LowerError, domain_conditions, lower_equation};

/// TypeScript's message for a request it refuses.
pub const INVALID_REQUEST: &str =
    "Invalid request: rows exceed 64 KiB, no unknown is chosen, or the limits are invalid.";

/// Why a run failed, before it is written as a failed response.
enum Failure {
    Input(String, Vec<RowNote>),
    Core(EqError),
    /// An answer over a size bound, and what the page says about it.
    TooLarge(String),
    Message(String),
}

impl From<EqError> for Failure {
    fn from(e: EqError) -> Self {
        Failure::Core(e)
    }
}

impl From<LowerError> for Failure {
    fn from(e: LowerError) -> Self {
        match e {
            LowerError::Input { message, notes } => Failure::Input(message, notes),
            LowerError::Core(e) => Failure::Core(e),
        }
    }
}

impl From<ResultError> for Failure {
    fn from(e: ResultError) -> Self {
        match e {
            ResultError::Core(e) => Failure::Core(e),
            ResultError::TooLarge(m) => Failure::TooLarge(m),
            ResultError::Authority(m) | ResultError::Other(m) => Failure::Message(m),
        }
    }
}

fn code_name(code: Code) -> &'static str {
    match code {
        Code::InvalidInput => "invalid-input",
        Code::DomainMismatch => "domain-mismatch",
        Code::DivisionByZero => "division-by-zero",
        Code::NonexactDivision => "nonexact-division",
        Code::Resource(_) => "resource",
        Code::VerificationFailed => "verification-failed",
        Code::NotChecked => "not-checked",
    }
}

fn usage(ctx: Option<&Ctx>) -> Json {
    let (work, allocation) = ctx.map_or((0, 0), Ctx::usage);
    Json::object(vec![
        ("work", Json::int(work as i64)),
        ("allocation", Json::int(allocation as i64)),
    ])
}

fn notes_json(notes: &[RowNote]) -> Json {
    Json::Array(notes.iter().map(RowNote::to_json).collect())
}

/// A failed run's response (`failed`): the controlled error document and one note per row.
fn failed(request: &Json, message: &str, title: Option<&str>, notes: Option<&[RowNote]>, ctx: Option<&Ctx>) -> Json {
    let rows = request.get("rows").and_then(Json::as_array).map_or(0, <[Json]>::len);
    let notes = match notes {
        Some(n) => notes_json(n),
        None => Json::Array((0..rows).map(|_| RowNote::Empty.to_json()).collect()),
    };
    Json::object(vec![
        ("request", request.clone()),
        ("domainConditions", Json::Array(Vec::new())),
        ("assumptionsComplete", Json::Bool(true)),
        ("document", equation_error(message, title)),
        ("rowNotes", notes),
        ("usage", usage(ctx)),
    ])
}

fn stop_message(stop: Stop) -> &'static str {
    match stop {
        Stop::Work => "Stopped: the work limit was reached.",
        Stop::Allocation => "Stopped: the memory limit was reached.",
    }
}

/// What the checker found instead of accepting the answer (EQUATION-CHECK1), beside the failed run's document:
/// `failed`, a contradiction with the exact values where the answer and the rows disagree (`at`; without them it is a
/// broken certificate of the engine's own), or `not-checked`, where no method applies, and `at` names the part of the
/// answer.
fn with_check(mut response: Json, code: Code, reason: &str, at: Option<&str>) -> Json {
    let status = match code {
        Code::VerificationFailed => "failed",
        Code::NotChecked => "not-checked",
        _ => return response,
    };
    let mut check = vec![("status", Json::str(status)), ("reason", Json::str(reason))];
    if let Some(at) = at {
        check.push(("at", Json::str(at)));
    }
    if let Json::Object(pairs) = &mut response {
        pairs.push(("check".to_string(), Json::object(check)));
    }
    response
}

/// `executeEquation` with the product's refinement (quadratic).
pub fn execute_equation(request: &Json, on_preview: &mut dyn FnMut(&Json)) -> Json {
    execute_equation_with(request, on_preview, Refinement::Quadratic)
}

/// `executeEquation`, narrowing roots by `refinement` (bisection is the recording mode, the method the recorded vectors use).
pub fn execute_equation_with(request: &Json, on_preview: &mut dyn FnMut(&Json), refinement: Refinement) -> Json {
    let Some(checked) = read_request(request) else {
        return failed(request, INVALID_REQUEST, None, None, None);
    };
    let mut ctx = Ctx::new(checked.work, checked.allocation);
    ctx.set_refinement(refinement);
    let mut store = ExpressionStore::new(ctx);
    match run(&mut store, &checked, on_preview) {
        Ok(response) => response,
        Err(failure) => {
            let ctx = Some(&store.ctx);
            match failure {
                Failure::Input(message, notes) => failed(request, &message, Some("Check the rows"), Some(&notes), ctx),
                Failure::Core(EqError {
                    code: Code::Resource(stop),
                    ..
                }) => failed(request, stop_message(stop), Some("Stopped"), None, ctx),
                Failure::Core(EqError {
                    code: Code::InvalidInput,
                    reason,
                }) => failed(
                    request,
                    &format!("The rows could not be solved as entered ({reason})."),
                    Some("Check the rows"),
                    None,
                    ctx,
                ),
                Failure::Core(e) => with_check(
                    failed(
                        request,
                        &format!("{}: {}", code_name(e.code), e.reason),
                        None,
                        None,
                        ctx,
                    ),
                    e.code,
                    e.reason,
                    store.ctx.refutation(),
                ),
                Failure::TooLarge(m) => failed(request, &m, Some(TOO_LARGE_TITLE), None, ctx),
                Failure::Message(m) => failed(request, &m, None, None, ctx),
            }
        }
    }
}

fn run(
    store: &mut ExpressionStore,
    request: &EquationRequest,
    on_preview: &mut dyn FnMut(&Json),
) -> Result<Json, Failure> {
    let lowered = lower_equation(store, request)?;
    let (problem, assumptions, notes) = (lowered.problem, lowered.assumptions, lowered.notes);
    let full = decide_equation(store, &problem)?;
    let (outcome, complete) = match assume_outcome(store, &problem, &assumptions, &full) {
        Ok(assumed) => (assumed.outcome, assumed.complete),
        Err(e) => (resource_outcome(e)?, true),
    };
    let mut given = Vec::with_capacity(assumptions.len());
    for r in &assumptions {
        given.push(assumption_condition(store, r)?);
    }
    // The answer as it is shown; `outcome` is what the checker checks (EQUATION-TIDY2).
    let shown = tidy::shown(store, &problem, &given, &outcome)?;
    let digits = request.digits as usize;
    if matches!(outcome, EquationOutcome::Solved { .. } | EquationOutcome::Empty { .. }) {
        let preview = preview_equation_document(store, &problem, &shown, &assumptions)
            .map_err(Failure::from)
            .and_then(|doc| present_all(store, &doc, digits).map_err(Failure::from));
        match preview {
            Ok(presentations) => on_preview(&Json::object(vec![
                ("request", request.json.clone()),
                ("presentations", presentations),
                ("rowNotes", notes_json(&notes)),
                ("assumptionsComplete", Json::Bool(complete)),
            ])),
            // No preview when it cannot be laid out (a typed stop or an oversized answer); verification still decides.
            Err(
                Failure::Core(EqError {
                    code: Code::Resource(_),
                    ..
                })
                | Failure::TooLarge(_)
                | Failure::Message(_),
            ) => {}
            Err(other) => return Err(other),
        }
    }
    let assumed = EquationAssumed {
        assumptions: &assumptions,
        full: if matches!(outcome, EquationOutcome::Resource(_)) {
            &outcome
        } else {
            &full
        },
    };
    let assumed = (!assumptions.is_empty()).then_some(assumed);
    let projected = project_equation_outcome(store, &problem, &outcome, &shown, assumed)?.document;
    // The problem as the page read it, copied into the answer unchanged (W0B-2 CONTRACT1).
    let document = with_stored_problem(projected, request.json.get("problem"))?;
    let presentations = present_all(store, &document, digits)?;
    // A typed stop leaves the conditions out; any other failure is the run's.
    let needs = domain_conditions(store, &problem)
        .and_then(|conditions| tidy::conditions_used(store, problem.domain, &given, conditions));
    let used = match needs {
        Ok(conditions) => match project_conditions(store, &problem, &conditions) {
            Ok(projected) => present_condition_list(&projected),
            Err(ResultError::Core(EqError {
                code: Code::Resource(_),
                ..
            })) => Json::Array(Vec::new()),
            Err(e) => return Err(e.into()),
        },
        Err(EqError {
            code: Code::Resource(_),
            ..
        }) => Json::Array(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    Ok(Json::object(vec![
        ("request", request.json.clone()),
        ("document", document),
        ("rowNotes", notes_json(&notes)),
        ("presentations", presentations),
        ("domainConditions", used),
        ("assumptionsComplete", Json::Bool(complete)),
        ("usage", usage(Some(&store.ctx))),
    ]))
}

#[cfg(test)]
mod tests {
    use rezanova_contract::json::{Json, parse};

    use super::execute_equation;

    /// x² = 2, with a work limit.
    fn request(work: u64) -> Json {
        parse(&format!(
            r#"{{"rows":[{{"kind":"relation","json":["Equal",["Power","x",2],2],"symbols":["x"],"signs":["eq"],"source":0}}],"input":[{{"math":"x^2=2"}}],"targets":["x"],"domain":"real","limits":{{"work":{work},"allocation":1000000000000}},"digits":6}}"#
        ))
        .expect("request")
    }

    /// The answer's document (its outcome kind, and the primary outcome's kind when there is one), whether a preview
    /// was handed over, and the work used.
    fn run(work: u64) -> (String, bool, u64) {
        let mut previews = 0;
        let r = execute_equation(&request(work), &mut |_| previews += 1);
        let document = r.get("document");
        let kind = document
            .and_then(|d| d.get("outcomeKind"))
            .and_then(Json::as_str)
            .unwrap_or("");
        let primary = document
            .and_then(|d| d.get("primary"))
            .and_then(|p| p.get("outcome"))
            .and_then(|o| o.get("kind"))
            .and_then(Json::as_str)
            .unwrap_or("-");
        let used = r.get("usage").and_then(|u| u.get("work")).and_then(Json::as_f64);
        (format!("{kind} {primary}"), previews > 0, used.unwrap_or(0.0) as u64)
    }

    #[test]
    fn the_preview_is_handed_over_before_verification() {
        let (answer, preview, full) = run(20_000_000_000);
        assert_eq!((answer.as_str(), preview), ("success solved", true));
        // The smallest work limit at which a preview is handed over: the decided answer is laid out, but projecting
        // and verifying it still need work, so the answer there is a typed stop with the preview already sent.
        let (mut lo, mut hi) = (1, full);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if run(mid).1 {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        let (answer, preview, _) = run(lo);
        assert!(preview);
        assert_ne!(
            answer, "success solved",
            "at the first limit with a preview ({lo} of {full})"
        );
        println!("at the first limit with a preview ({lo} of {full}): {answer}");
    }

    /// A request in x (and the parameter a) from page rows, with a work limit.
    fn rows_request(rows: &[(&str, &str, &str)], work: u64) -> Json {
        let rows: Vec<String> = rows
            .iter()
            .enumerate()
            .map(|(i, (json, symbols, sign))| {
                format!(r#"{{"kind":"relation","json":{json},"symbols":{symbols},"signs":["{sign}"],"source":{i}}}"#)
            })
            .collect();
        let input: Vec<String> = (0..rows.len()).map(|i| format!(r#"{{"math":"row {i}"}}"#)).collect();
        parse(&format!(
            r#"{{"rows":[{}],"input":[{}],"targets":["x"],"domain":"real","limits":{{"work":{work},"allocation":1000000000000}},"digits":6}}"#,
            rows.join(","),
            input.join(",")
        ))
        .expect("request")
    }

    fn outcome_and_text(r: &Json) -> (String, String) {
        let document = r.get("document");
        let kind = document
            .and_then(|d| d.get("primary"))
            .and_then(|p| p.get("outcome"))
            .and_then(|o| o.get("kind"))
            .and_then(Json::as_str)
            .unwrap_or("-");
        let text = r
            .get("presentations")
            .and_then(|p| p.get("exact"))
            .and_then(|e| e.get("plainText"))
            .and_then(Json::as_str)
            .unwrap_or("");
        (kind.to_string(), text.to_string())
    }

    /// "Conditions used" without those that the others or the assumptions imply (EQUATION-TIDY2 part 2).
    #[test]
    fn conditions_used_are_needed() {
        let conditions = |rows: &[(&str, &str, &str)]| {
            let r = execute_equation(&rows_request(rows, 20_000_000_000), &mut |_| {});
            r.get("domainConditions").map(Json::to_text).unwrap_or_default()
        };
        const RATIO: (&str, &str, &str) = (
            r#"["Equal",["Divide","x",["Multiply","k","T"]],1]"#,
            r#"["T","k","x"]"#,
            "eq",
        );
        const K: (&str, &str, &str) = (r#"["Greater","k",0]"#, r#"["k"]"#, "order");
        const T: (&str, &str, &str) = (r#"["Greater","T",0]"#, r#"["T"]"#, "order");
        assert!(conditions(&[RATIO]).contains("≠ 0"), "{}", conditions(&[RATIO]));
        assert!(conditions(&[RATIO, K]).contains("≠ 0"));
        assert_eq!(conditions(&[RATIO, K, T]), "[]");
        // x > 0 of the logarithm says x ≠ 0 of the quotient.
        const LN: (&str, &str, &str) = (r#"["Equal",["Divide",["Ln","x"],"x"],0]"#, r#"["x"]"#, "eq");
        let ln = conditions(&[LN]);
        assert!(ln.contains("> 0") && !ln.contains("≠"), "{ln}");
    }

    /// |x − |x − 1|| = 1 (W1a): answered with little work, shown as a point beside an interval; with a parameter,
    /// a typed refusal at once (W3's parametric gate owns it), never a stop.
    #[test]
    fn nested_absolute_values_answer_without_running_to_the_limit() {
        const NESTED: &str = r#"["Equal",["Abs",["Subtract","x",["Abs",["Subtract","x",1]]]],1]"#;
        let r = execute_equation(&rows_request(&[(NESTED, r#"["x"]"#, "eq")], 10_000_000), &mut |_| {});
        assert_eq!(
            outcome_and_text(&r),
            ("solved".to_string(), "x ∈ {0} ∪ [1, ∞)".to_string())
        );
        const PARAMETER: &str = r#"["Equal",["Abs",["Subtract","x",["Abs",["Subtract","x","a"]]]],"a"]"#;
        let rows = [
            (PARAMETER, r#"["a","x"]"#, "eq"),
            (r#"["Greater","a",0]"#, r#"["a"]"#, "order"),
        ];
        let r = execute_equation(&rows_request(&rows, 10_000_000), &mut |_| {});
        assert_eq!(outcome_and_text(&r).0, "incomplete");
    }
}
