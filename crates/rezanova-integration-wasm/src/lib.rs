// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-integration-wasm`: Integration's WebAssembly boundary (PORT1 G5; PORT4 G1, `integration-port4-spec.md`),
//! on the shared loader's convention (W0C-1, `src/lib/wasm-engine/`). Raw exports:
//!
//! - `rint_alloc(len) → ptr` and `rint_free(ptr, len)` for the input buffer;
//! - `rint_solve(ptr, len) → status` answers New Integration's page ([`page`]): the request (the parsed integral, its
//!   limits, and for a saved file its text) in, the response (the schema-7 document, the usage, the checks and the
//!   saved file) out, as UTF-8 JSON. The early answer (the unchecked answer's primary part) is handed over first,
//!   through the imported `env.rint_preview(ptr, len)`, valid only during that call;
//! - `rint_out_ptr()` and `rint_out_len()` locate the last output; `rint_version()` gives the contracts' version;
//! - `rint_build() → status` keeps the module's build identity ([`BUILD`]) as the output;
//! - `rint_out_of_memory()` is 1 once an allocation has failed: after a trap, the loader reads it to tell the memory
//!   stop from a crash.
//!
//! The module imports its memory (`build.rs`), so the loader sets its maximum.
//!
//! Test builds only (cargo feature `harness`): `rint_record(ptr, len) → status` solves a problem document
//! (`rezanova-integration/problem`, version 1) into its result document (`rezanova-integration/result`, version 1),
//! the record-level parity of PORT1–2; `rint_vectors(kind, ptr, len) → status` replays the G1 (`kind` 1) or G2 (`kind`
//! 2) differential vectors, PORT2 G1's exponential vectors (`kind` 3) and field laws (`kind` 4), PORT2 G2's decision
//! vectors (`kind` 5), PORT3 G1's factorization vectors (`kind` 6), PORT3 G2a's Q(x) building blocks (`kind` 7), PORT3
//! G2b's logarithmic decision (`kind` 8), PORT3 G3a's tower arithmetic (`kind` 9), PORT3 G3b1's recursive building
//! blocks (`kind` 10), PORT3 G3b2a's RDE reductions (`kind` 11), PORT3 G3b2b's recursive RDE and limited integration
//! (`kind` 12), PORT3 G3c's tower admission (`kind` 13), PORT3 G4a's decision pieces (`kind` 14), PORT3 G4b's
//! transcendental decision (`kind` 15), PORT3 G5a's evidence (`kind` 16), PORT3 G5b's decision evidence (`kind` 17)
//! or its certificate verdicts on g2b.tsv and g4a.tsv concatenated (`kind` 18), PORT3 G5c's tampered copies (`kind`
//! 19), PORT3 G6's tower records (`kind` 20), PORT4 G1's page vectors (`kind` 21), PORT4 G2a's number-field vectors
//! (`kind` 22) or G2b's (`kind` 23, its counts and the skipped ones), PORT4 G3's captured finite-field vectors (`kind` 24)
//! or its recorded reduced-curve vectors (`kind` 25), PORT4 G4's number-field presentation vectors (`kind` 26) or its
//! recorded ones (`kind` 27), PORT4 G5's Cantor and balanced divisor vectors (`kind` 28) or G5b's Pell vectors (`kind`
//! 29), PORT4 G7's finite-field Cantor, balanced, Pell and class-order vectors (`kind` 30), PORT4 G8's function-field
//! vectors (`kind` 31) or its recorded ones (`kind` 32), PORT4 G9's curve vectors over their exact constants (`kind` 33)
//! or its recorded ones (`kind` 34), PORT4 G10's places, divisors, Riemann–Roch and hyperelliptic class vectors (`kind`
//! 35) or its recorded ones (`kind` 36), PORT4 G11's differentials, reductions, residues, primitives and genus-zero
//! vectors (`kind` 37) or its recorded ones (`kind` 38), PORT4 G12's divisor specialization and torsion vectors (`kind`
//! 39) or its recorded ones (`kind` 40), PORT4 G13's algebraic decision vectors (`kind` 41) or its recorded ones (`kind`
//! 42), PORT4 G15a's proof round trips over G13's vectors (`kind` 43) or its recorded ones (`kind` 44, the elementary,
//! holomorphic, infinity and non-torsion counts), PORT4 G15b's residue-divisor round trips over the same files (`kind`
//! 45 and 46, the problems, components and divisors), PORT4 G15c's non-torsion proofs over them (`kind` 47 and 48, the
//! problems, two-prime proofs and bound proofs), PORT4 G15d's route C over them (`kind` 49 and 50, the problems and
//! route C proofs), PORT4 G15e's route D over them (`kind` 51 and 52), and PORT4 G17's canonical records (`kind` 53,
//! `records-alg.jsonl`: the problems, elementary and not elementary counts and the canon's digest), each with its
//! identical, better, both-stop and deferred counts; the output is
//! the number of vectors checked (for `kind` 21, the identical and better counts; for `kind` 22, the identical, better,
//! both-stop and deferred counts), or the first mismatch. Without the feature nothing refers to the harness, so the
//! product module carries none of it.
//!
//! Status: 0 ok, 1 input not UTF-8, 2 a vector mismatch (harness only), 3 an unknown vector kind (harness only).
//! Every walk of the integrand is a loop over flat arrays, so no input depth overflows the stack, and a failed
//! problem leaves the module usable.

pub mod page;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};

use rezanova_integration::contract::{VERSION, solve_json};

/// The module's build identity: the kernel crate's version and the FNV-1a 64 hash of the sources it is built from.
pub const BUILD: &str = concat!(
    "rezanova-integration ",
    env!("CARGO_PKG_VERSION"),
    " fnv1a64:",
    env!("RINT_SOURCE_FNV")
);

static OUT_OF_MEMORY: AtomicBool = AtomicBool::new(false);

/// The system allocator, recording a failed allocation before the module aborts (the loader's convention).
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

/// Status: the output is the response (or, in the harness, the result document or the number of vectors checked).
pub const OK: u32 = 0;
/// Status: the input is not UTF-8.
pub const NOT_UTF8: u32 = 1;
/// Status (harness): a vector does not match; the output says which.
pub const MISMATCH: u32 = 2;
/// Status (harness): the vector kind is not 1 to 53.
pub const UNKNOWN_KIND: u32 = 3;

/// Answers a page request's bytes: the status and the output (the response). The early answer goes to `on_preview`.
pub fn solve_bytes(input: &[u8], on_preview: &mut dyn FnMut(&[u8])) -> (u32, Vec<u8>) {
    match std::str::from_utf8(input) {
        Err(_) => (NOT_UTF8, b"the input is not UTF-8".to_vec()),
        Ok(text) => (OK, page::respond(text, &mut |p| on_preview(p.as_bytes())).into_bytes()),
    }
}

/// Solves a problem document's bytes into its result document (exported as `rint_record` in harness builds only).
pub fn record_bytes(input: &[u8]) -> (u32, Vec<u8>) {
    match std::str::from_utf8(input) {
        Err(_) => (NOT_UTF8, b"the input is not UTF-8".to_vec()),
        Ok(text) => (OK, solve_json(text).into_bytes()),
    }
}

/// Replays differential vectors: the status and the output (exported as `rint_vectors` in harness builds only).
pub fn vectors_bytes(kind: u32, input: &[u8]) -> (u32, Vec<u8>) {
    use rezanova_integration::harness::exp::{replay_exp_g1, replay_exp_g2, replay_exp_laws};
    use rezanova_integration::harness::factor::replay_factor_g1;
    use rezanova_integration::harness::g2a::replay_g2a;
    use rezanova_integration::harness::g2b::replay_g2b;
    use rezanova_integration::harness::g3a::replay_g3a;
    use rezanova_integration::harness::g3b1::replay_g3b1;
    use rezanova_integration::harness::g3b2a::replay_g3b2a;
    use rezanova_integration::harness::g3b2b::replay_g3b2b;
    use rezanova_integration::harness::g3c::replay_g3c;
    use rezanova_integration::harness::g4a::replay_g4a;
    use rezanova_integration::harness::g4b::replay_g4b;
    use rezanova_integration::harness::g5a::replay_g5a;
    use rezanova_integration::harness::g5b::{replay_g5b, verdicts_g5b};
    use rezanova_integration::harness::g5c::compare_g5c;
    use rezanova_integration::harness::g6::records_tower;
    use rezanova_integration::harness::port4_g2a::replay_port4_g2a;
    use rezanova_integration::harness::port4_g2b::replay_port4_g2b;
    use rezanova_integration::harness::port4_g3::replay_port4_g3;
    use rezanova_integration::harness::port4_g3r::replay_port4_g3r;
    use rezanova_integration::harness::port4_g4::replay_port4_g4;
    use rezanova_integration::harness::port4_g5::replay_port4_g5;
    use rezanova_integration::harness::port4_g7::replay_port4_g7;
    use rezanova_integration::harness::port4_g8::replay_port4_g8;
    use rezanova_integration::harness::port4_g9::replay_port4_g9;
    use rezanova_integration::harness::port4_g10::replay_port4_g10;
    use rezanova_integration::harness::port4_g11::replay_port4_g11;
    use rezanova_integration::harness::port4_g12::replay_port4_g12;
    use rezanova_integration::harness::port4_g13::replay_port4_g13;
    use rezanova_integration::harness::port4_g15a::replay_port4_g15a;
    use rezanova_integration::harness::port4_g15b::replay_port4_g15b;
    use rezanova_integration::harness::port4_g15c::replay_port4_g15c;
    use rezanova_integration::harness::port4_g15d::replay_port4_g15d;
    use rezanova_integration::harness::port4_g15e::replay_port4_g15e;
    use rezanova_integration::harness::port4_g17::replay_port4_g17;
    use rezanova_integration::harness::{replay_g1, replay_g2};
    let Ok(text) = std::str::from_utf8(input) else {
        return (NOT_UTF8, b"the input is not UTF-8".to_vec());
    };
    let replayed = match kind {
        1 => replay_g1(text),
        2 => replay_g2(text),
        3 => replay_exp_g1(text),
        4 => replay_exp_laws(text),
        5 => replay_exp_g2(text),
        6 => replay_factor_g1(text),
        7 => replay_g2a(text),
        8 => replay_g2b(text),
        9 => replay_g3a(text),
        10 => replay_g3b1(text),
        11 => replay_g3b2a(text),
        12 => replay_g3b2b(text),
        13 => replay_g3c(text),
        14 => replay_g4a(text),
        15 => replay_g4b(text),
        16 => replay_g5a(text),
        17 => replay_g5b(text),
        18 => verdicts_g5b(text, text),
        19 => compare_g5c(text).and_then(|t| match t.mismatches.first() {
            None => Ok(t.compared),
            Some(m) => Err(m.clone()),
        }),
        20 => records_tower(text, &|| 0).map(|stats| stats.len()),
        21 => return page_vectors(text),
        22 => {
            return match replay_port4_g2a(text) {
                Ok(tally) => (OK, tally.summary().into_bytes()),
                Err(e) => (MISMATCH, e.into_bytes()),
            };
        }
        23 => {
            return match replay_port4_g2b(text) {
                Ok(tally) => (OK, tally.summary().into_bytes()),
                Err(e) => (MISMATCH, e.into_bytes()),
            };
        }
        24 | 25 => {
            let tally = if kind == 24 {
                replay_port4_g3(text)
            } else {
                replay_port4_g3r(text)
            };
            return match tally {
                Ok(tally) => (OK, tally.summary().into_bytes()),
                Err(e) => (MISMATCH, e.into_bytes()),
            };
        }
        26 | 27 => {
            return match replay_port4_g4(text) {
                Ok(tally) => (OK, tally.summary().into_bytes()),
                Err(e) => (MISMATCH, e.into_bytes()),
            };
        }
        28 | 29 => {
            return match replay_port4_g5(text) {
                Ok(tally) => (OK, tally.summary().into_bytes()),
                Err(e) => (MISMATCH, e.into_bytes()),
            };
        }
        30 => {
            return match replay_port4_g7(text) {
                Ok(tally) => (OK, tally.summary().into_bytes()),
                Err(e) => (MISMATCH, e.into_bytes()),
            };
        }
        31 | 32 => {
            return match replay_port4_g8(text) {
                Ok(tally) => (OK, tally.summary().into_bytes()),
                Err(e) => (MISMATCH, e.into_bytes()),
            };
        }
        33 | 34 => {
            return match replay_port4_g9(text) {
                Ok(tally) => (OK, tally.summary().into_bytes()),
                Err(e) => (MISMATCH, e.into_bytes()),
            };
        }
        35 | 36 => {
            return match replay_port4_g10(text) {
                Ok(tally) => (OK, tally.summary().into_bytes()),
                Err(e) => (MISMATCH, e.into_bytes()),
            };
        }
        37 | 38 => {
            return match replay_port4_g11(text) {
                Ok(tally) => (OK, tally.summary().into_bytes()),
                Err(e) => (MISMATCH, e.into_bytes()),
            };
        }
        39 | 40 => {
            return match replay_port4_g12(text) {
                Ok(tally) => (OK, tally.summary().into_bytes()),
                Err(e) => (MISMATCH, e.into_bytes()),
            };
        }
        41 | 42 => {
            return match replay_port4_g13(text) {
                Ok(tally) => (OK, tally.summary().into_bytes()),
                Err(e) => (MISMATCH, e.into_bytes()),
            };
        }
        43 | 44 => {
            return match replay_port4_g15a(text) {
                Ok(tally) => (OK, tally.summary().into_bytes()),
                Err(e) => (MISMATCH, e.into_bytes()),
            };
        }
        45 | 46 => {
            return match replay_port4_g15b(text) {
                Ok(tally) => (OK, tally.summary().into_bytes()),
                Err(e) => (MISMATCH, e.into_bytes()),
            };
        }
        47 | 48 => {
            return match replay_port4_g15c(text) {
                Ok(tally) => (OK, tally.summary().into_bytes()),
                Err(e) => (MISMATCH, e.into_bytes()),
            };
        }
        49 | 50 => {
            return match replay_port4_g15d(text) {
                Ok(tally) => (OK, tally.summary().into_bytes()),
                Err(e) => (MISMATCH, e.into_bytes()),
            };
        }
        51 | 52 => {
            return match replay_port4_g15e(text) {
                Ok(tally) => (OK, tally.summary().into_bytes()),
                Err(e) => (MISMATCH, e.into_bytes()),
            };
        }
        53 => {
            return match replay_port4_g17(text) {
                Ok(summary) => (OK, summary.into_bytes()),
                Err(e) => (MISMATCH, e.into_bytes()),
            };
        }
        _ => return (UNKNOWN_KIND, b"the vector kind is not 1 to 53".to_vec()),
    };
    match replayed {
        Ok(n) => (OK, n.to_string().into_bytes()),
        Err(e) => (MISMATCH, e.into_bytes()),
    }
}

/// PORT4 G1's page vectors: `identical better`, or the first difference.
#[cfg(any(test, feature = "harness"))]
fn page_vectors(text: &str) -> (u32, Vec<u8>) {
    match page::vectors::replay(text) {
        Ok(summary) => (OK, summary.into_bytes()),
        Err(e) => (MISMATCH, e.into_bytes()),
    }
}

#[cfg(not(any(test, feature = "harness")))]
fn page_vectors(_: &str) -> (u32, Vec<u8>) {
    (UNKNOWN_KIND, Vec::new())
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    /// The loader's preview listener: `ptr[..len]` is the early answer's UTF-8 JSON, valid only during the call.
    #[link_name = "rint_preview"]
    fn preview_import(ptr: *const u8, len: usize);
}

/// Hands the early answer to the loader (in WebAssembly; natively there is no listener).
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

/// A buffer of `len` bytes for the input; free it with `rint_free`.
#[unsafe(no_mangle)]
pub extern "C" fn rint_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// Frees a buffer from `rint_alloc`.
///
/// # Safety
/// `ptr` and `len` must be exactly a pointer returned by `rint_alloc(len)`, not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rint_free(ptr: *mut u8, len: usize) {
    // SAFETY: the caller passes a buffer from `rint_alloc(len)`, whose capacity is `len.max(1)`; length 0 drops no
    // elements.
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len.max(1)) });
}

fn input<'a>(ptr: *const u8, len: usize) -> &'a [u8] {
    if len == 0 {
        return &[];
    }
    // SAFETY: the caller passes `ptr[..len]` from `rint_alloc`, filled with the input (the exports' contract).
    unsafe { std::slice::from_raw_parts(ptr, len) }
}

/// Answers the page request in `ptr[..len]`; the output is the response.
///
/// # Safety
/// `ptr[..len]` must be readable bytes (a buffer from `rint_alloc` the caller filled).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rint_solve(ptr: *const u8, len: usize) -> u32 {
    let (status, out) = solve_bytes(input(ptr, len), &mut send_preview);
    keep(status, out)
}

/// Solves the problem document in `ptr[..len]`; the output is its result document (harness builds only).
///
/// # Safety
/// `ptr[..len]` must be readable bytes (a buffer from `rint_alloc` the caller filled).
#[cfg(feature = "harness")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rint_record(ptr: *const u8, len: usize) -> u32 {
    let (status, out) = record_bytes(input(ptr, len));
    keep(status, out)
}

/// Replays the vector text in `ptr[..len]` of `kind` 1 to 29 (see the module's documentation; harness builds only).
///
/// # Safety
/// `ptr[..len]` must be readable bytes (a buffer from `rint_alloc` the caller filled).
#[cfg(feature = "harness")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rint_vectors(kind: u32, ptr: *const u8, len: usize) -> u32 {
    let (status, out) = vectors_bytes(kind, input(ptr, len));
    keep(status, out)
}

/// Where the last output starts.
#[unsafe(no_mangle)]
pub extern "C" fn rint_out_ptr() -> *const u8 {
    OUT.with(|o| o.borrow().as_ptr())
}

/// The last output's length in bytes.
#[unsafe(no_mangle)]
pub extern "C" fn rint_out_len() -> usize {
    OUT.with(|o| o.borrow().len())
}

/// The contracts' version.
#[unsafe(no_mangle)]
pub extern "C" fn rint_version() -> u32 {
    VERSION
}

/// Keeps the build identity as the output.
#[unsafe(no_mangle)]
pub extern "C" fn rint_build() -> u32 {
    keep(OK, BUILD.as_bytes().to_vec())
}

/// 1 once an allocation has failed.
#[unsafe(no_mangle)]
pub extern "C" fn rint_out_of_memory() -> u32 {
    u32::from(OUT_OF_MEMORY.load(Ordering::Relaxed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rezanova_contract::json::{Json, parse};

    /// The page's parse of `\int \frac{1}{x^2+1}\,dx`, and of the same integral written as `\frac{1}{1+x^2}`.
    const TREE: &str = r#"{"fn":["Integrate",{"fn":["Divide",{"num":"1"},{"fn":["Add",{"fn":["Power",{"sym":"x"},{"num":"2"}]},{"num":"1"}]}]},{"sym":"x"}]}"#;
    const SAME: &str = r#"{"fn":["Integrate",{"fn":["Divide",{"num":"1"},{"fn":["Add",{"num":"1"},{"fn":["Power",{"sym":"x"},{"num":"2"}]}]}]},{"sym":"x"}]}"#;

    fn request(action: &str, source: &str, tree: &str, file: Option<&str>) -> String {
        let saved_tree = if action == "verify" {
            Some(Json::str(TREE))
        } else {
            None
        };
        let mut pairs = vec![
            ("action", Json::str(action)),
            ("source", Json::str(source)),
            ("limits", page::saved::limits_json((38_600_000_000, 11_600_000_000))),
            ("tree", Json::str(tree)),
        ];
        if let Some(f) = file {
            pairs.push(("file", Json::str(f)));
        }
        if let Some(t) = saved_tree {
            pairs.push(("savedTree", t));
        }
        Json::object(pairs).to_text()
    }

    fn answer(text: &str) -> (Json, Vec<String>) {
        let mut previews = Vec::new();
        let (status, out) = solve_bytes(text.as_bytes(), &mut |p| {
            previews.push(String::from_utf8(p.to_vec()).unwrap())
        });
        assert_eq!(status, OK);
        (parse(&String::from_utf8(out).unwrap()).unwrap(), previews)
    }

    #[test]
    fn solves_through_the_interface() {
        let input = br#"{"contract":"rezanova-integration/problem","version":1,"variable":"x","nodes":[{"q":{"n":["1"],"d":["1","0","1"]}}],"root":0,"supplied":[]}"#;
        let (status, out) = record_bytes(input);
        assert_eq!(status, OK);
        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with(
            r#"{"contract":"rezanova-integration/result","version":1,"outcome":"antiderivative","answer":"#
        ));
        let (_, out) = record_bytes(br#"{"contract":"rezanova-integration/problem","version":2}"#);
        assert!(
            String::from_utf8(out)
                .unwrap()
                .contains(r#""outcome":"error","error":{"code":"invalid-input"}"#)
        );
        assert_eq!(record_bytes(&[0xff, 0xfe]).0, NOT_UTF8);
        assert_eq!(solve_bytes(&[0xff, 0xfe], &mut |_| {}).0, NOT_UTF8);

        // The page: the early answer first, then the checked document with Rust's usage, checks and saved file.
        let (response, previews) = answer(&request("solve", r"\int \frac{1}{x^2+1}\,dx", TREE, None));
        let document = response.get("document").unwrap();
        assert_eq!(document.get("outcomeKind").and_then(Json::as_str), Some("success"));
        let [preview] = &previews[..] else {
            panic!("one early answer")
        };
        assert_eq!(parse(preview).unwrap().get("primary"), document.get("primary"));
        assert!(
            response
                .get("usage")
                .and_then(|u| u.get("work"))
                .and_then(Json::as_f64)
                .unwrap()
                > 0.0
        );
        assert_eq!(
            response.get("checks").and_then(Json::as_array).map(<[Json]>::len),
            Some(6)
        );

        // The raw exports, natively: a buffer in, the status, the output read back.
        let text = request("solve", r"\int \frac{1}{x^2+1}\,dx", TREE, None);
        let p = rint_alloc(text.len());
        // SAFETY: `p` has room for `text.len()` bytes; it is freed once, with the same length.
        unsafe {
            std::ptr::copy_nonoverlapping(text.as_ptr(), p, text.len());
            assert_eq!(rint_solve(p, text.len()), OK);
            rint_free(p, text.len());
        }
        assert!(rint_out_len() > 0 && !rint_out_ptr().is_null());
        assert_eq!(rint_version(), 1);
        assert_eq!(rint_build(), OK);
        assert!(
            OUT.with(|o| String::from_utf8(o.borrow().clone()).unwrap())
                .starts_with("rezanova-integration 0.1.0 fnv1a64:")
        );
        assert_eq!(rint_out_of_memory(), 0);
    }

    #[test]
    fn a_saved_file_opens_and_checks_without_solving() {
        let source = r"\int \frac{1}{x^2+1}\,dx";
        let (solved, _) = answer(&request("solve", source, TREE, None));
        let file = solved.get("artifact").and_then(Json::as_str).unwrap().to_string();
        assert!(file.starts_with(r#"{"kind":"new-integration","version":4,"request":{"source":"#));
        let checked = |r: &Json| {
            (
                r.get("document").unwrap().clone(),
                r.get("checks").unwrap().as_array().unwrap()[2]
                    .as_str()
                    .unwrap()
                    .to_string(),
            )
        };

        // Opening replays the proof against the file's own source: the same document, no early answer.
        let (opened, previews) = answer(&request("open", source, TREE, Some(&file)));
        assert!(previews.is_empty());
        assert_eq!(
            checked(&opened),
            (
                solved.get("document").unwrap().clone(),
                "Saved Rust proof replayed against this integral".to_string()
            )
        );

        // Checking binds the proof to the page's integral: the same integral written otherwise passes, another fails.
        let (verified, _) = answer(&request("verify", r"\int \frac{1}{1+x^2}\,dx", SAME, Some(&file)));
        assert_eq!(
            verified
                .get("document")
                .unwrap()
                .get("outcomeKind")
                .and_then(Json::as_str),
            Some("success")
        );
        let other = TREE.replace(r#"{"num":"1"}]}]}"#, r#"{"num":"2"}]}]}"#);
        let (refused, _) = answer(&request("verify", r"\int \frac{1}{x^2+2}\,dx", &other, Some(&file)));
        let document = refused.get("document").unwrap();
        assert_eq!(
            document.get("title").and_then(Json::as_str),
            Some("Verification failed")
        );
        assert_eq!(
            document.get("error").and_then(Json::as_str),
            Some("verification-failed: saved integrand differs from current problem")
        );
        assert_eq!(refused.get("failedStage").and_then(Json::as_str), Some("verify"));

        // A tampered proof and an older file are refused.
        let saved = parse(&file).unwrap();
        let proof = saved.get("proof").and_then(Json::as_str).unwrap();
        let flipped = format!("{}{}", if proof.starts_with('A') { "B" } else { "A" }, &proof[1..]);
        let (tampered, _) = answer(&request("open", source, TREE, Some(&file.replace(proof, &flipped))));
        assert_ne!(
            tampered
                .get("document")
                .unwrap()
                .get("outcomeKind")
                .and_then(Json::as_str),
            Some("success")
        );
        let older = r#"{"kind":"new-integration","version":2,"request":{"source":"x","limits":{}},"normalization":{},"decision":{},"correspondence":null}"#;
        let (refused, _) = answer(&request("open", source, TREE, Some(older)));
        assert_eq!(
            refused.get("document").unwrap().get("error").and_then(Json::as_str),
            Some(page::saved::OLDER_FILE)
        );
    }

    #[test]
    fn the_harness_replays_vectors() {
        let g2 = include_str!("../../rezanova-integration/tests/vectors/g2.tsv");
        let (status, out) = vectors_bytes(2, g2.as_bytes());
        assert_eq!(
            (status, String::from_utf8(out).unwrap()),
            (OK, g2.lines().count().to_string())
        );
        let tampered = g2.replacen("=>\t", "=>\t9", 1);
        assert_eq!(vectors_bytes(2, tampered.as_bytes()).0, MISMATCH);
        assert_eq!(vectors_bytes(22, b""), (OK, b"0 0 0 0".to_vec()));
        assert_eq!(vectors_bytes(23, b""), (OK, b"0 0 0 0".to_vec()));
        assert_eq!(vectors_bytes(24, b""), (OK, b"0 0 0 0".to_vec()));
        assert_eq!(vectors_bytes(25, b""), (OK, b"0 0 0 0".to_vec()));
        assert_eq!(vectors_bytes(26, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(27, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(28, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(29, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(30, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(31, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(32, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(33, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(34, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(35, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(36, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(37, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(38, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(39, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(40, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(41, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(42, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(43, b""), (OK, b"0 0 0 0".to_vec()));
        assert_eq!(vectors_bytes(44, b""), (OK, b"0 0 0 0".to_vec()));
        assert_eq!(vectors_bytes(45, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(46, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(47, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(48, b""), (OK, b"0 0 0".to_vec()));
        assert_eq!(vectors_bytes(49, b""), (OK, b"0 0".to_vec()));
        assert_eq!(vectors_bytes(50, b""), (OK, b"0 0".to_vec()));
        assert_eq!(vectors_bytes(51, b""), (OK, b"0 0 0 0".to_vec()));
        assert_eq!(vectors_bytes(52, b""), (OK, b"0 0 0 0".to_vec()));
        assert_eq!(vectors_bytes(53, b""), (OK, b"0 0 0 cbf29ce484222325".to_vec()));
        assert_eq!(vectors_bytes(54, b"").0, UNKNOWN_KIND);
    }
}
