//! The Equation response's vectors (W0C-1 PORT2b, `docs/architecture/equation/w0c1-port-spec.md` §12), written by
//! `tools/equation-port/responses.ts`:
//! - `respond`: a request answered by [`execute_equation_with`], preview included, written as
//!   `{ response, preview }` without the response's `usage` (the engine's own work count);
//! - `route`: a corpus run's rows read as `lowerEquation` reads them and routed by [`route_of`], or `input-refused`.

use rezanova_contract::json::Json;

use crate::core::algebraic::root_of::{RealRoot, RootOf};
use crate::core::decide::{Route, route_of};
use crate::core::execution::{Ctx, Refinement};
use crate::core::float;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::solution_set::PointValue;
use crate::new_equation::types::read_request;
use crate::result_read::read_root_binders;
use crate::service::input::{LowerError, lower_equation};
use crate::service::service::execute_equation_with;

use super::{Table, eq};

/// The routes TypeScript takes where Rust says the CAD check is needed first (`routesToCad`'s guard passed, spec §12).
const CAD_CHECKED: [&str; 4] = ["cad", "system", "parametric", "formulas"];

/// A response vector's output, `{ response, preview }`, and the run's usage `(work, allocation)`.
pub(super) fn respond(input: &Json, refinement: Refinement) -> Result<(Json, (u64, u64)), String> {
    let request = input.get("request").ok_or("request")?;
    let mut previews = Vec::new();
    let response = execute_equation_with(request, &mut |p| previews.push(p.clone()), refinement);
    if previews.len() > 1 {
        return Err(format!("{} previews", previews.len()));
    }
    let Json::Object(fields) = response else {
        return Err("the response is not an object".into());
    };
    let usage = fields.iter().find(|(k, _)| k == "usage").map(|(_, u)| u);
    let count = |k: &str| usage.and_then(|u| u.get(k)).and_then(Json::as_f64).unwrap_or(0.0) as u64;
    let usage = (count("work"), count("allocation"));
    let response = Json::Object(fields.into_iter().filter(|(k, _)| k != "usage").collect());
    let preview = previews.pop().unwrap_or(Json::Null);
    Ok((Json::object(vec![("response", response), ("preview", preview)]), usage))
}

/// A route vector's output: the route's name, or `input-refused` when reading the rows refuses them.
pub(super) fn route(input: &Json) -> Result<Json, String> {
    let request = read_request(input.get("request").ok_or("request")?).ok_or("an invalid request")?;
    let mut store = ExpressionStore::new(Ctx::new(request.work, request.allocation));
    let lowered = match lower_equation(&mut store, &request) {
        Ok(lowered) => lowered,
        Err(LowerError::Input { .. }) => return Ok(Json::str("input-refused")),
        Err(LowerError::Core(e)) => return Err(eq(e)),
    };
    Ok(Json::str(route_of(&mut store, &lowered.problem).map_err(eq)?.name()))
}

/// Whether Rust's route is accepted for TypeScript's: the same, or the CAD check before CAD, systems, parametric
/// problems or formulas.
pub(super) fn needs_cad_check(expected: &str, got: &str) -> bool {
    got == format!("\"{}\"", Route::NeedsCadCheck.name()) && CAD_CHECKED.iter().any(|r| expected == format!("\"{r}\""))
}

/// The region fields of a root binder: they may differ where the roots are the same (quadratic refinement narrows
/// them differently, and a complex root's disk follows the guesses' floats).
fn region_fields(kind: &str) -> &'static [&'static str] {
    match kind {
        "real-algebraic" | "indexed-real-root" => &["lo", "hi"],
        "complex-algebraic" => &["re", "im", "radius"],
        _ => &[],
    }
}

/// Where the copy text prints a root's region (`describe` in the layout): a complex root's disk, a real root's interval.
const LATEX_REGIONS: [&str; 2] = ["\\text{ with } \\left|", "\\text{ in } \\left("];
const TEXT_REGIONS: [&str; 2] = [" with |", " in ("];

/// Copy text with each row cut where it starts printing a root's region.
fn cut_regions(text: &str, separator: &str, markers: &[&str]) -> String {
    text.split(separator)
        .map(
            |row| match markers.iter().filter_map(|m| row.find(m).map(|at| at + m.len())).min() {
                Some(end) => &row[..end],
                None => row,
            },
        )
        .collect::<Vec<_>>()
        .join(separator)
}

/// The text with every root binder's region left out, and the copy text cut where it prints one.
fn without_regions(v: &Json) -> Json {
    match v {
        Json::Object(fields) => {
            let kind = v.get("kind").and_then(Json::as_str).unwrap_or("");
            let skip = if v.has("symbol") { region_fields(kind) } else { &[] };
            Json::Object(
                fields
                    .iter()
                    .filter(|(k, _)| !skip.contains(&k.as_str()))
                    .map(|(k, x)| {
                        let x = match (k.as_str(), x) {
                            ("copyLatex", Json::String(t)) => Json::str(cut_regions(t, " \\\\ ", &LATEX_REGIONS)),
                            ("plainText", Json::String(t)) => Json::str(cut_regions(t, "\n", &TEXT_REGIONS)),
                            _ => without_regions(x),
                        };
                        (k.clone(), x)
                    })
                    .collect(),
            )
        }
        Json::Array(items) => Json::Array(items.iter().map(without_regions).collect()),
        other => other.clone(),
    }
}

/// A document's algebraic binders, read in the mode that wrote it: a complex binder is read by its exact disk, which
/// must be the reading store's own canonical disk, and that follows the guesses' floats (spec §12).
fn binders(doc: &Json, floats: Option<&Table>, refinement: Refinement) -> Result<Vec<(String, RootOf)>, String> {
    let read = || -> Result<Vec<(String, RootOf)>, String> {
        let mut ctx = Ctx::unbounded();
        ctx.set_refinement(refinement);
        let mut store = ExpressionStore::new(ctx);
        let b = read_root_binders(&mut store, doc).map_err(eq)?;
        Ok(b.algebraic
            .iter()
            .filter_map(|(s, v)| match v {
                PointValue::Algebraic { root, .. } => Some((s.clone(), root.as_ref().clone())),
                _ => None,
            })
            .collect())
    };
    match floats {
        Some(table) => float::with_referee_values(table.clone(), read),
        None => read(),
    }
}

/// A root with a fresh identity in `ctx` (a real root's identity keys its refinement cache).
fn fresh(ctx: &mut Ctx, r: RootOf) -> RootOf {
    match r {
        RootOf::Real(x) => RootOf::Real(RealRoot { id: ctx.root_id(), ..x }),
        complex => complex,
    }
}

/// The same response by meaning: equal everywhere but the root binders' regions and the copy text that prints them,
/// each pair of binders the same algebraic number (an indexed root is fixed by its polynomial and index, which must be
/// equal). The expected response was written with the referee's floats (`table`) in the referee mode; the response
/// checked was written with this crate's floats and `refinement`.
pub(super) fn same_by_meaning(
    expected: &Json,
    got: &Json,
    table: &Table,
    refinement: Refinement,
) -> Result<bool, String> {
    if without_regions(expected) != without_regions(got) {
        return Ok(false);
    }
    let document = |v: &Json| {
        v.get("response")
            .and_then(|r| r.get("document"))
            .cloned()
            .unwrap_or(Json::Null)
    };
    let a = binders(&document(expected), Some(table), Refinement::Bisection)?;
    let b = binders(&document(got), None, refinement)?;
    if a.len() != b.len() {
        return Ok(false);
    }
    let mut store = ExpressionStore::new(Ctx::unbounded());
    for ((s, x), (t, y)) in a.into_iter().zip(b) {
        let (x, y) = (fresh(&mut store.ctx, x), fresh(&mut store.ctx, y));
        if s != t || !store.roots.same(&mut store.ctx, &x, &y).map_err(eq)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The response's document, from a vector's expected or output text.
fn document_of(text: &str) -> Option<Json> {
    let v = rezanova_contract::json::parse(text).ok()?;
    v.get("response").and_then(|r| r.get("document")).cloned()
}

/// Whether a response's document is the work-limit stop ("No answer (stopped).").
pub(super) fn stopped(text: &str) -> bool {
    document_of(text).is_some_and(|d| d.get("error").and_then(Json::as_str) == Some("No answer (stopped)."))
}

/// Whether a response's document is an answer: a success, which the service gives only after independent
/// verification.
pub(super) fn answered(text: &str) -> bool {
    document_of(text).is_some_and(|d| d.get("outcomeKind").and_then(Json::as_str) == Some("success"))
}
