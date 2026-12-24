// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-equation-wasm`: Equation's WebAssembly boundary (W0C-1 PORT1; `docs/architecture/equation/w0c1-port-spec.md`
//! §6). Raw exports in INPUT1's and Integration's style:
//!
//! - `req_alloc(len) → ptr` and `req_free(ptr, len)` for the input buffer;
//! - `req_solve(ptr, len) → status` reads an `EquationRequest` (UTF-8 JSON) and keeps the response as the output: an
//!   `EquationResponse` without `elapsedMs`, which the page measures. The engine answers it (`execute_equation`,
//!   W0C-1 PORT2b–PORT4; the Equation page's engine since W0C-2 PARITY1). A decided answer's preview (laid out, not
//!   verified yet) is handed over first, through the imported
//!   `env.req_preview(ptr, len)` with the preview's UTF-8 JSON, valid only during that call (spec §6);
//! - `req_out_ptr()` and `req_out_len()` locate the last output; `req_version()` gives the boundary's version;
//! - `req_build() → status` keeps the module's build identity ([`BUILD`]) as the output;
//! - `req_out_of_memory()` is 1 once an allocation has failed: after a trap, the worker reads it to tell the memory
//!   stop from a crash.
//!
//! Test builds only (cargo feature `harness`): `req_vectors(ptr, len)` replays parity vectors (the output is the tally
//! or the first mismatch), `req_outputs(ptr, len)` gives the vectors' total work and allocation and the digest of every output, and
//! `req_test(ptr, len)`
//! traps or spins on purpose: `memory` allocates until memory runs out, `panic` panics, `spin` never returns.
//!
//! Status: 0 ok, 1 input not UTF-8, 2 refused (the reason is the output), 3 a vector mismatch (harness), 4 an unknown
//! kind (harness). The module imports its memory (`build.rs`), so the loader sets its maximum, and `req_preview`.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};

use rezanova_contract::json::{Json, parse};
pub use rezanova_equation::service::service::INVALID_REQUEST;
use rezanova_equation::service::service::execute_equation;

/// The boundary's version.
pub const VERSION: u32 = 1;

/// The module's build identity: the engine crate's version and the FNV-1a 64 hash of the sources it is built from.
pub const BUILD: &str = concat!(
    "rezanova-equation ",
    env!("CARGO_PKG_VERSION"),
    " fnv1a64:",
    env!("REQ_SOURCE_FNV")
);

/// Status: the output is the response (or the harness's result).
pub const OK: u32 = 0;
/// Status: the input is not UTF-8.
pub const NOT_UTF8: u32 = 1;
/// Status: refused; the reason is the output.
pub const REFUSED: u32 = 2;
/// Status (harness): a vector does not match; the output says which.
pub const MISMATCH: u32 = 3;
/// Status (harness): an unknown test kind.
pub const UNKNOWN_KIND: u32 = 4;

static OUT_OF_MEMORY: AtomicBool = AtomicBool::new(false);

/// The system allocator, recording a failed allocation before the module aborts (spec §6).
struct Watched;

// SAFETY: every method forwards to the system allocator with the caller's own arguments and only records whether
// it returned null.
unsafe impl GlobalAlloc for Watched {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: forwarded unchanged.
        let p = unsafe { System.alloc(layout) };
        if p.is_null() {
            OUT_OF_MEMORY.store(true, Ordering::Relaxed);
        }
        p
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: forwarded unchanged.
        let p = unsafe { System.alloc_zeroed(layout) };
        if p.is_null() {
            OUT_OF_MEMORY.store(true, Ordering::Relaxed);
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: forwarded unchanged.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: forwarded unchanged.
        let p = unsafe { System.realloc(ptr, layout, new_size) };
        if p.is_null() {
            OUT_OF_MEMORY.store(true, Ordering::Relaxed);
        }
        p
    }
}

/// In WebAssembly small blocks come from the pool (CORE-ALLOC1). It returns null only when `Watched` does, so a
/// failure is always recorded. Native test builds have threads and keep the system allocator.
#[cfg(target_arch = "wasm32")]
#[global_allocator]
static ALLOCATOR: rezanova_alloc::Pool<Watched> = rezanova_alloc::Pool::new(Watched);
#[cfg(not(target_arch = "wasm32"))]
#[global_allocator]
static ALLOCATOR: Watched = Watched;

thread_local! {
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Solves a request's bytes: the status and the output. A decided answer's preview is handed to `on_preview` (UTF-8
/// JSON) before verification.
pub fn solve_bytes(input: &[u8], on_preview: &mut dyn FnMut(&[u8])) -> (u32, Vec<u8>) {
    let Ok(text) = std::str::from_utf8(input) else {
        return (NOT_UTF8, b"the input is not UTF-8".to_vec());
    };
    let request = match parse(text) {
        Ok(v @ Json::Object(_)) => v,
        Ok(_) => return (REFUSED, b"the request is not a JSON object".to_vec()),
        Err(e) => {
            return (
                REFUSED,
                format!("the request is not JSON: {} at byte {}", e.message, e.at).into_bytes(),
            );
        }
    };
    let response = execute_equation(&request, &mut |preview| on_preview(preview.to_text().as_bytes()));
    (OK, response.to_text().into_bytes())
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    /// The loader's preview listener: `ptr[..len]` is the preview's UTF-8 JSON, valid only during the call.
    #[link_name = "req_preview"]
    fn preview_import(ptr: *const u8, len: usize);
}

/// Hands a preview to the loader (in WebAssembly; natively there is no listener).
fn send_preview(bytes: &[u8]) {
    #[cfg(target_arch = "wasm32")]
    // SAFETY: the import reads `ptr[..len]` during the call only, and the bytes outlive it.
    unsafe {
        preview_import(bytes.as_ptr(), bytes.len());
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = bytes;
}

fn keep(status: u32, out: Vec<u8>) -> u32 {
    OUT.with(|o| *o.borrow_mut() = out);
    status
}

/// A buffer of `len` bytes for the input; free it with `req_free`.
#[unsafe(no_mangle)]
pub extern "C" fn req_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// Frees a buffer from `req_alloc`.
///
/// # Safety
/// `ptr` and `len` must be exactly a pointer returned by `req_alloc(len)`, not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn req_free(ptr: *mut u8, len: usize) {
    // SAFETY: the caller passes a buffer from `req_alloc(len)`, whose capacity is `len.max(1)`; length 0 drops no
    // elements.
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len.max(1)) });
}

fn input<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
    if len == 0 {
        return &[];
    }
    // SAFETY: the caller passes `ptr[..len]` from `req_alloc`, filled with the input (the exports' contract).
    unsafe { std::slice::from_raw_parts(ptr, len) }
}

/// Solves the request in `ptr[..len]`; the output is the response or the reason it was refused.
///
/// # Safety
/// `ptr[..len]` must be readable bytes (a buffer from `req_alloc` the caller filled).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn req_solve(ptr: *const u8, len: usize) -> u32 {
    let (status, out) = solve_bytes(input(ptr, len), &mut send_preview);
    keep(status, out)
}

/// The last output's address.
#[unsafe(no_mangle)]
pub extern "C" fn req_out_ptr() -> *const u8 {
    OUT.with(|o| o.borrow().as_ptr())
}

/// The last output's length.
#[unsafe(no_mangle)]
pub extern "C" fn req_out_len() -> usize {
    OUT.with(|o| o.borrow().len())
}

/// The boundary's version.
#[unsafe(no_mangle)]
pub extern "C" fn req_version() -> u32 {
    VERSION
}

/// Keeps the build identity as the output.
#[unsafe(no_mangle)]
pub extern "C" fn req_build() -> u32 {
    keep(OK, BUILD.as_bytes().to_vec())
}

/// 1 once an allocation has failed.
#[unsafe(no_mangle)]
pub extern "C" fn req_out_of_memory() -> u32 {
    u32::from(OUT_OF_MEMORY.load(Ordering::Relaxed))
}

/// Replays the parity vectors in `ptr[..len]` (harness builds only).
///
/// # Safety
/// As [`req_solve`].
#[cfg(feature = "harness")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn req_vectors(ptr: *const u8, len: usize) -> u32 {
    let Ok(text) = std::str::from_utf8(input(ptr, len)) else {
        return keep(NOT_UTF8, b"the input is not UTF-8".to_vec());
    };
    match rezanova_equation::harness::replay(text) {
        Ok(tally) => keep(OK, tally.text().into_bytes()),
        Err(e) => keep(MISMATCH, e.into_bytes()),
    }
}

/// The parity vectors' total work and allocation and the digest of every output, `"work allocation fnv1a64:digest"`
/// (harness builds only).
///
/// # Safety
/// As [`req_solve`].
#[cfg(feature = "harness")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn req_outputs(ptr: *const u8, len: usize) -> u32 {
    let Ok(text) = std::str::from_utf8(input(ptr, len)) else {
        return keep(NOT_UTF8, b"the input is not UTF-8".to_vec());
    };
    match rezanova_equation::harness::outputs(text) {
        Ok(outputs) => keep(OK, outputs.text().into_bytes()),
        Err(e) => keep(MISMATCH, e.into_bytes()),
    }
}

/// Traps or spins on purpose (harness builds only), by the input text: `memory` allocates until memory runs out,
/// `panic` panics, `spin` never returns (for Stop).
///
/// # Safety
/// As [`req_solve`].
#[cfg(feature = "harness")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn req_test(ptr: *const u8, len: usize) -> u32 {
    match input(ptr, len) {
        b"memory" => {
            let mut hoard: Vec<Vec<u8>> = Vec::new();
            loop {
                let mut block = Vec::<u8>::with_capacity(1 << 20);
                block.resize(1 << 20, 1);
                hoard.push(block);
            }
        }
        // Small blocks come from the pool (CORE-ALLOC1), so running out of them is its own path.
        b"small-memory" => {
            let mut last: Option<Box<(u64, [u32; 8], *mut u8)>> = None;
            loop {
                let below = last
                    .take()
                    .map_or(std::ptr::null_mut(), |b| Box::into_raw(b).cast::<u8>());
                last = Some(Box::new((1, [2; 8], std::hint::black_box(below))));
            }
        }
        b"panic" => panic!("a deliberate crash (harness)"),
        b"spin" => {
            let mut x: u64 = 1;
            loop {
                x = std::hint::black_box(x.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1));
            }
        }
        _ => keep(UNKNOWN_KIND, b"unknown test kind".to_vec()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(out: &[u8]) -> &str {
        std::str::from_utf8(out).expect("UTF-8")
    }

    const REQUEST: &str = r#"{"rows":[{"kind":"relation","json":["Equal",["Power","x",2],4],"symbols":["x"],"signs":["eq"],"source":0}],"input":[{"math":"x^2=4"}],"targets":["x"],"domain":"real","limits":{"work":20000000000,"allocation":1000000000000},"digits":6}"#;

    fn solve(request: &str) -> (u32, String, Vec<String>) {
        let mut previews = Vec::new();
        let (status, out) = solve_bytes(request.as_bytes(), &mut |p| previews.push(text(p).to_string()));
        (status, text(&out).to_string(), previews)
    }

    #[test]
    fn a_request_is_answered_by_the_engine_with_its_preview_first() {
        let (status, out, previews) = solve(REQUEST);
        assert_eq!(status, OK);
        let response = parse(&out).expect("JSON");
        let document = response.get("document").expect("a document");
        assert_eq!(document.get("outcomeKind").and_then(Json::as_str), Some("success"));
        assert!(
            response
                .get("usage")
                .is_some_and(|u| u.get("work").and_then(Json::as_f64).is_some_and(|w| w > 0.0))
        );
        assert_eq!(previews.len(), 1);
        let preview = parse(&previews[0]).expect("JSON");
        let keys: Vec<&str> = match &preview {
            Json::Object(fields) => fields.iter().map(|(k, _)| k.as_str()).collect(),
            _ => Vec::new(),
        };
        assert_eq!(keys, ["request", "presentations", "rowNotes", "assumptionsComplete"]);
        assert_eq!(preview.get("presentations"), response.get("presentations"));
    }

    #[test]
    fn a_refusal_and_an_invalid_request_have_no_preview() {
        // No unknown chosen: x is a parameter, and the systems gate refuses.
        let parametric = REQUEST.replace(r#""targets":["x"]"#, r#""targets":[]"#);
        let (status, out, previews) = solve(&parametric);
        assert_eq!(status, OK);
        assert!(out.contains(r#""reason":"several target variables""#), "{out}");
        assert!(previews.is_empty());
        let (status, out, previews) = solve(r#"{"rows":[],"targets":"x"}"#);
        assert_eq!(status, OK);
        assert!(out.contains(INVALID_REQUEST));
        assert!(previews.is_empty());
    }

    #[test]
    fn unreadable_input_is_refused() {
        let none = &mut |_: &[u8]| {};
        assert_eq!(solve_bytes(&[0xff, 0xfe], none).0, NOT_UTF8);
        assert_eq!(solve_bytes(b"[1]", none).0, REFUSED);
        assert_eq!(solve_bytes(b"{", none).0, REFUSED);
        assert!(BUILD.starts_with("rezanova-equation 0.1.0 fnv1a64:"));
        assert_eq!(req_out_of_memory(), 0);
    }
}
