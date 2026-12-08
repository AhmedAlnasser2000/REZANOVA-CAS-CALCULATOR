//! The worker-owned entry (port of `service/service.ts`, `executeEquation`): one execution context covers reading the
//! rows, deciding, verification, projection and presentation. A typed stop while presenting falls back to the plain
//! presentation. With a preview callback, a decided answer is handed over (laid out, not checked yet) before
//! verification starts.
//!
//! The response is TypeScript's `EquationResponse` without `elapsedMs`, which the worker measures; `usage` is this
//! engine's own work and allocation (spec §5: not compared). A run on a route not ported yet answers PORT1's
//! "Not solved by the Rust engine yet.".

use rezanova_contract::json::Json;

use crate::core::decide::decide_equation;
use crate::core::execution::{Code, Ctx, EqError, Refinement, Stop};
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::solution_set::EquationOutcome;
use crate::new_equation::error::equation_error;
use crate::new_equation::rows::RowNote;
use crate::new_equation::types::{EquationRequest, read_request};
use crate::presentation::{present_all, present_condition_list};
use crate::result::{
    ResultError, preview_equation_document, project_conditions, project_equation_outcome, with_stored_problem,
};
use crate::service::input::{LowerError, domain_conditions, lower_equation};

/// The answer to a run on a route not ported yet (PORT1's response).
pub const NOT_PORTED: &str = "Not solved by the Rust engine yet.";
/// TypeScript's message for a request it refuses.
pub const INVALID_REQUEST: &str =
    "Invalid request: rows exceed 64 KiB, no unknown is chosen, or the limits are invalid.";

/// Why a run failed, before it is written as a failed response.
enum Failure {
    Input(String, Vec<RowNote>),
    Core(EqError),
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
        Code::NotPorted => "not-ported",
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

/// `executeEquation` with the product's refinement (quadratic).
pub fn execute_equation(request: &Json, on_preview: &mut dyn FnMut(&Json)) -> Json {
    execute_equation_with(request, on_preview, Refinement::Quadratic)
}

/// `executeEquation`, narrowing roots by `refinement` (bisection is TypeScript's method, the referee mode).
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
                Failure::Core(EqError {
                    code: Code::NotPorted, ..
                }) => failed(request, NOT_PORTED, None, None, None),
                Failure::Core(e) => failed(
                    request,
                    &format!("{}: {}", code_name(e.code), e.reason),
                    None,
                    None,
                    ctx,
                ),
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
    // `assumeOutcome` returns at once without assumptions (with assumptions, reading the rows already stopped).
    let (outcome, complete) = (full, true);
    let digits = request.digits as usize;
    if matches!(outcome, EquationOutcome::Solved { .. } | EquationOutcome::Empty { .. }) {
        let preview = preview_equation_document(store, &problem, &outcome, &assumptions)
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
                | Failure::Message(_),
            ) => {}
            Err(other) => return Err(other),
        }
    }
    let projected = project_equation_outcome(store, &problem, &outcome, &assumptions)?.document;
    // The problem as the page read it, copied into the answer unchanged (W0B-2 CONTRACT1).
    let document = with_stored_problem(projected, request.json.get("problem"))?;
    let presentations = present_all(store, &document, digits)?;
    // A typed stop leaves the conditions out; any other failure is the run's.
    let shown = match domain_conditions(store, &problem) {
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
        ("domainConditions", shown),
        ("assumptionsComplete", Json::Bool(complete)),
        ("usage", usage(Some(&store.ctx))),
    ]))
}
