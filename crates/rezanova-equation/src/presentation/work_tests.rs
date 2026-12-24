// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! EQUATION-TIDY2 part 5: laying an answer out repeats nothing that the run has already done.

use rezanova_contract::json::{Json, parse};

use super::{Shared, present_all};
use crate::core::decide::decide_equation;
use crate::core::execution::Ctx;
use crate::core::representation::expression::ExpressionStore;
use crate::new_equation::types::{OutputStyle, read_request};
use crate::result::preview_equation_document;
use crate::service::input::lower_equation;

/// The run's store after deciding x⁷ − 3x + 1 = 0 over ℝ (three real roots of one polynomial), and the answer.
fn decided() -> (ExpressionStore, Json) {
    let request = parse(
        r#"{"rows":[{"kind":"relation","json":["Equal",["Add",["Power","x",7],["Multiply",-3,"x"],1],0],"symbols":["x"],"signs":["eq"],"source":0}],"input":[{"math":"x^7-3x+1=0"}],"targets":["x"],"domain":"real","limits":{"work":20000000000,"allocation":1000000000000},"digits":6}"#,
    )
    .expect("request");
    let request = read_request(&request).expect("a valid request");
    let mut store = ExpressionStore::new(Ctx::new(request.work, request.allocation));
    let problem = lower_equation(&mut store, &request).expect("rows").problem;
    let outcome = decide_equation(&mut store, &problem).expect("decided");
    let doc = preview_equation_document(&mut store, &problem, &outcome, &[]).expect("a document");
    (store, doc)
}

#[test]
fn the_display_uses_what_the_run_has_proven() {
    let (mut store, doc) = decided();
    let start = store.ctx.usage().0;
    let shown = present_all(&mut store, &doc, 6).expect("rows");
    let known = store.ctx.usage().0 - start;
    // The same document, laid out by a run that has proven nothing yet.
    let mut fresh = ExpressionStore::new(Ctx::unbounded());
    let again = present_all(&mut fresh, &doc, 6).expect("rows");
    assert_eq!(shown, again, "the same rows either way");
    assert!(
        known * 3 < fresh.ctx.usage().0 * 2,
        "{known} of {}",
        fresh.ctx.usage().0
    );
    // The roots go back to the run: a second layout does not isolate them again.
    let start = store.ctx.usage().0;
    present_all(&mut store, &doc, 6).expect("rows");
    assert!(store.ctx.usage().0 - start <= known);
}

#[test]
fn digits_and_positions_are_found_once() {
    let (store, doc) = decided();
    let mut shared = Shared::new(store.ctx, store.roots);
    let mut last = shared.work();
    let mut costs = Vec::new();
    for style in [OutputStyle::Exact, OutputStyle::Decimal, OutputStyle::Both] {
        shared.present(&doc, style, 6).expect("rows");
        costs.push(shared.work() - last);
        last = shared.work();
    }
    assert!(costs[1] * 10 < costs[0] && costs[2] * 10 < costs[0], "{costs:?}");
}
