// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The input module's entry point on any bytes, as the page calls it: a rows document in, the bound problem or a
//! refusal out. It must never panic, hang or run out of memory, and its status is one of the three it names.
#![no_main]

use libfuzzer_sys::fuzz_target;
use rezanova_input_wasm::{NOT_UTF8, OK, REFUSED, bind_bytes};

fuzz_target!(|data: &[u8]| {
    let (status, output) = bind_bytes(data);
    assert!(status == OK || status == NOT_UTF8 || status == REFUSED, "an unknown status {status}");
    assert!(std::str::from_utf8(&output).is_ok(), "the output is not UTF-8");
});
