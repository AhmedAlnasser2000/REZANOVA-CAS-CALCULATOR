// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The Equation engine's entry point on any request, as the page calls it. It must never panic, and must stop
//! within its own limits.
//!
//! A request names its own work and memory limits, and a fuzzer would soon ask for enormous ones. So every request
//! that is a JSON object has its limits replaced by small fixed ones before it runs: an input that then runs long,
//! or takes much memory, is the engine going past the limit it was given, which is a finding.
#![no_main]

use libfuzzer_sys::fuzz_target;
use rezanova_contract::json::{Json, parse};
use rezanova_equation_wasm::solve_bytes;

/// The work the engine may count before it must stop (the page's own default is 20,000,000,000). Measured on
/// recorded requests: 1,000,000 takes 0.07 s in an ordinary build and about 2 s in this instrumented one (24 times
/// slower); 200,000 gives 12 runs a second over the recorded requests, with 3% less code reached than 1,000,000.
const WORK: i64 = 200_000;
/// The memory, in the engine's own running count, it may take (the page's default is 1,000,000,000,000).
const ALLOCATION: i64 = 100_000_000;

fuzz_target!(|data: &[u8]| {
    let limited = match std::str::from_utf8(data).ok().and_then(|text| parse(text).ok()) {
        Some(Json::Object(fields)) => {
            let limits = Json::object(vec![("work", Json::int(WORK)), ("allocation", Json::int(ALLOCATION))]);
            let mut kept: Vec<(String, Json)> = fields.into_iter().filter(|(key, _)| key != "limits").collect();
            kept.push(("limits".to_string(), limits));
            Json::Object(kept).to_text().into_bytes()
        }
        // Not an object, not JSON, not text: the refusal paths, run as given.
        _ => data.to_vec(),
    };
    let (_status, output) = solve_bytes(&limited, &mut |preview| {
        assert!(std::str::from_utf8(preview).is_ok(), "a preview is not UTF-8");
    });
    assert!(std::str::from_utf8(&output).is_ok(), "the output is not UTF-8");
});
