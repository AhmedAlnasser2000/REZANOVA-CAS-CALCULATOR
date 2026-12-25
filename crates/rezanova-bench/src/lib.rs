// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-bench`: the core benchmark's own cases (CORE-BENCH1, not shipped). `tools/core-bench.mjs` times Equation's
//! and Integration's page problems through the modules the app ships; this crate adds the kernels those modules do not
//! export: Equation's CAD and Gröbner cases from SPIKE1 ([`equation_cases`]) and Graphing's exact tier
//! ([`graph_cases`]).
//!
//! Exports (sizes in bytes): `bn_alloc(len) → ptr` and `bn_free(ptr, len)` for input buffers; `bn_load(ptr, len)`
//! reads one case (JSON text, as in `benchmarks/core/cases.json`) and keeps it ready; `bn_run()` runs it;
//! `bn_out_ptr()` and `bn_out_len()` locate the last output (the answer's text, or why it failed). Status: 0 done,
//! 1 nothing loaded, 2 a malformed case, 3 an engine failure.

pub mod equation_cases;
pub mod graph_cases;

use std::cell::RefCell;

use equation_cases::EquationCase;
use graph_cases::GraphCase;
use rezanova_contract::json::{Json, parse};
use rezanova_equation::core::execution::EqError;

/// The allocator the app's modules use (CORE-ALLOC1), so these cases are timed as theirs are.
#[cfg(target_arch = "wasm32")]
#[global_allocator]
static ALLOCATOR: rezanova_alloc::Pool<std::alloc::System> = rezanova_alloc::Pool::new(std::alloc::System);

/// Why a case could not be read or run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BenchError {
    /// The case is malformed.
    Case(String),
    /// The engine failed.
    Engine(String),
}

impl From<EqError> for BenchError {
    fn from(e: EqError) -> BenchError {
        BenchError::Engine(format!("{:?}: {}", e.code, e.reason))
    }
}

pub(crate) fn bad(what: &str) -> BenchError {
    BenchError::Case(what.to_string())
}

/// A case ready to run.
enum Case {
    Equation(EquationCase),
    Graph(GraphCase),
}

thread_local! {
    static LOADED: RefCell<Option<Case>> = const { RefCell::new(None) };
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn keep(status: u32, out: Vec<u8>) -> u32 {
    OUT.with(|o| *o.borrow_mut() = out);
    status
}

fn failed(e: BenchError) -> u32 {
    match e {
        BenchError::Case(s) => keep(2, s.into_bytes()),
        BenchError::Engine(s) => keep(3, s.into_bytes()),
    }
}

fn read(text: &[u8]) -> Result<Case, BenchError> {
    let text = std::str::from_utf8(text).map_err(|_| bad("the case is not UTF-8"))?;
    let case = parse(text).map_err(|_| bad("the case is not JSON"))?;
    Ok(match case.get("kernel").and_then(Json::as_str) {
        Some("cad") => Case::Equation(EquationCase::cad(&case)?),
        Some("groebner") => Case::Equation(EquationCase::groebner(&case)?),
        Some(kernel) => Case::Graph(GraphCase::new(kernel)?),
        None => return Err(bad("a case names its kernel")),
    })
}

/// Reads one case from its JSON text and keeps it ready; status 0, 2 or 3.
pub fn load_case(text: &[u8]) -> u32 {
    let case = read(text);
    LOADED.with(|l| *l.borrow_mut() = None);
    match case {
        Ok(case) => {
            LOADED.with(|l| *l.borrow_mut() = Some(case));
            keep(0, Vec::new())
        }
        Err(e) => failed(e),
    }
}

/// Runs the loaded case; status 0, 1, 2 or 3.
pub fn run_loaded() -> u32 {
    let ran = LOADED.with(|l| {
        l.borrow().as_ref().map(|case| match case {
            Case::Equation(c) => c.run(),
            Case::Graph(c) => c.run(),
        })
    });
    match ran {
        None => keep(1, b"no case is loaded".to_vec()),
        Some(Ok(text)) => keep(0, text.into_bytes()),
        Some(Err(e)) => failed(e),
    }
}

/// The last output.
pub fn output() -> Vec<u8> {
    OUT.with(|o| o.borrow().clone())
}

/// A buffer of `len` bytes for the input; free it with `bn_free`.
#[unsafe(no_mangle)]
pub extern "C" fn bn_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// Frees a buffer from `bn_alloc`.
///
/// # Safety
/// `ptr` and `len` must be exactly a pointer returned by `bn_alloc(len)`, not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bn_free(ptr: *mut u8, len: usize) {
    // SAFETY: the caller passes a buffer from `bn_alloc(len)`, whose capacity is `len.max(1)`; length 0 drops no
    // elements.
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len.max(1)) });
}

/// Reads the case in `ptr[..len]` and keeps it ready.
///
/// # Safety
/// `ptr[..len]` must be a buffer from `bn_alloc` the caller filled.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bn_load(ptr: *const u8, len: usize) -> u32 {
    // SAFETY: the caller passes `ptr[..len]` from `bn_alloc`, filled with the case.
    load_case(unsafe { std::slice::from_raw_parts(ptr, len) })
}

/// Runs the loaded case.
#[unsafe(no_mangle)]
pub extern "C" fn bn_run() -> u32 {
    run_loaded()
}

/// Where the last output starts.
#[unsafe(no_mangle)]
pub extern "C" fn bn_out_ptr() -> *const u8 {
    OUT.with(|o| o.borrow().as_ptr())
}

/// The last output's length in bytes.
#[unsafe(no_mangle)]
pub extern "C" fn bn_out_len() -> usize {
    OUT.with(|o| o.borrow().len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bad_case_is_refused_and_never_run() {
        for text in [
            &b"{"[..],
            b"\xff",
            b"{}",
            br#"{"kernel":"nope"}"#,
            br#"{"kernel":"cad","n":4}"#,
        ] {
            assert_eq!(load_case(text), 2, "{:?}", String::from_utf8_lossy(text));
            assert!(!output().is_empty(), "a refusal says why");
            assert_eq!(run_loaded(), 1, "nothing is left to run");
        }
    }

    #[test]
    fn a_loaded_case_runs_again_with_the_same_answer() {
        assert_eq!(
            load_case(br#"{"kernel":"groebner","polys":[[{"e":[1],"c":"2/3"}]]}"#),
            0
        );
        assert_eq!(run_loaded(), 0);
        let first = output();
        assert_eq!(run_loaded(), 0);
        assert_eq!(output(), first);
        assert!(first.starts_with(b"{\"basis\":"));
    }
}
