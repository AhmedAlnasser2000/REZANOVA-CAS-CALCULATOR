// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-graph-wasm`: Graphing's WebAssembly boundary (GRAPH-KERNEL1 K1; `docs/architecture/graphing/k1-core-spec.md`
//! G6). Raw exports in the thin-interface style of `rezanova-input-wasm` (no binding generator), over
//! [`rezanova_graph`].
//!
//! - `rg_alloc(len) → ptr` and `rg_free(ptr, len)` for an input buffer;
//! - `rg_load(ptr, len) → status` loads a tape (its JSON text); the output is its handle (`u32`, little-endian) or
//!   the reason it was refused;
//! - `rg_release(handle) → status` releases a tape;
//! - `rg_evaluate(handle, ptr, len) → status` evaluates a tape on one batch of boxes; the output is the answer or
//!   the reason (the layouts are in [`store`]);
//! - `rg_out_ptr()` and `rg_out_len()` locate the last output;
//! - `rg_version()` gives the contracts' version ([`rezanova_graph::VERSION`]), and `rg_max_tapes()`,
//!   `rg_max_instructions()`, `rg_max_symbols()`, `rg_max_list_length()`, `rg_max_depth()` and
//!   `rg_max_exact_bits()` the limits, so a caller and a test never write one as a literal.
//!
//! One call does one batch and nothing more: the kernel holds no clock, no time limit and no state between calls
//! beyond the loaded tapes. A refusal leaves the module usable. Status codes are the constants of [`store`].
//!
//! Test builds only (cargo feature `harness`): `rg_round_digest(count) → u64` runs a fixed replay of the kernel's
//! rounding code and returns the digest of every result bit ([`replay`]; K1 specification G3), and
//! `rg_interval_digest(count) → u64` does the same for the interval operations and their decorations (G4), and
//! `rg_tape_digest(count) → u64` for tapes: loading, evaluation, lists and shortening (G5), `rg_x1a_digest(count)
//! → u64` for the exact tier's prime fields, transforms, chains and tiles (X1a), and `rg_x1b_digest(count) → u64` for its
//! polynomials over Z: the trees, chains, certified gcd and square-free split, and the fast per-prime algorithms (X1b),
//! and `rg_x1c_digest(count) → u64` for its polynomials in two variables: resultants, chains, truncation chains, the
//! certified gcd and square-free split (X1c). The native test pins the
//! digest and `tools/graph-kernel-parity.mjs` compares both WebAssembly builds with it. Nothing in the product module
//! refers to the replay, so the product module carries none of it.
//!
//! The same float rule as the kernel crate applies here (this crate's `clippy.toml`): the boundary moves bytes and
//! computes nothing of its own.

pub mod replay;
pub mod store;

use std::cell::RefCell;

use rezanova_graph::base::{exact, json, tape};
use store::{OK, Refusal, Store};

thread_local! {
    static STORE: RefCell<Store> = RefCell::new(Store::new());
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Keeps a result as the output and gives its status.
fn finish(result: Result<Vec<u8>, Refusal>) -> u32 {
    let (status, out) = match result {
        Ok(out) => (OK, out),
        Err(refusal) => (refusal.status, refusal.reason.into_bytes()),
    };
    OUT.with(|o| *o.borrow_mut() = out);
    status
}

/// The contracts' version, so a caller never writes it as a literal.
#[unsafe(no_mangle)]
pub extern "C" fn rg_version() -> u32 {
    rezanova_graph::VERSION
}

/// A buffer of `len` bytes for an input; free it with `rg_free`.
#[unsafe(no_mangle)]
pub extern "C" fn rg_alloc(len: usize) -> *mut u8 {
    let mut buffer = Vec::<u8>::with_capacity(len.max(1));
    let pointer = buffer.as_mut_ptr();
    std::mem::forget(buffer);
    pointer
}

/// Frees a buffer from `rg_alloc`.
///
/// # Safety
/// `ptr` and `len` must be exactly a pointer returned by `rg_alloc(len)`, not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rg_free(ptr: *mut u8, len: usize) {
    // SAFETY: the caller passes a buffer from `rg_alloc(len)`, whose capacity is `len.max(1)`; length 0 drops no
    // elements.
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len.max(1)) });
}

/// Loads the tape whose JSON text is in `ptr[..len]`; the output is its handle (`u32`, little-endian) or the reason.
///
/// # Safety
/// `ptr[..len]` must be readable bytes (a buffer from `rg_alloc` the caller filled).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rg_load(ptr: *const u8, len: usize) -> u32 {
    // SAFETY: the caller guarantees `len` readable bytes at `ptr`.
    let text = unsafe { std::slice::from_raw_parts(ptr, len) };
    finish(
        STORE
            .with(|store| store.borrow_mut().load(text))
            .map(|handle| handle.to_le_bytes().to_vec()),
    )
}

/// Releases the tape with this handle; the output is empty or the reason.
#[unsafe(no_mangle)]
pub extern "C" fn rg_release(handle: u32) -> u32 {
    finish(
        STORE
            .with(|store| store.borrow_mut().release(handle))
            .map(|()| Vec::new()),
    )
}

/// Evaluates the tape with this handle on the batch in `ptr[..len]`; the output is the answer or the reason.
///
/// # Safety
/// `ptr[..len]` must be readable bytes (a buffer from `rg_alloc` the caller filled).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rg_evaluate(handle: u32, ptr: *const u8, len: usize) -> u32 {
    // SAFETY: the caller guarantees `len` readable bytes at `ptr`.
    let batch = unsafe { std::slice::from_raw_parts(ptr, len) };
    finish(STORE.with(|store| store.borrow_mut().evaluate(handle, batch)))
}

/// Where the last output starts.
#[unsafe(no_mangle)]
pub extern "C" fn rg_out_ptr() -> *const u8 {
    OUT.with(|o| o.borrow().as_ptr())
}

/// The last output's length in bytes.
#[unsafe(no_mangle)]
pub extern "C" fn rg_out_len() -> usize {
    OUT.with(|o| o.borrow().len())
}

/// The most tapes one instance holds.
#[unsafe(no_mangle)]
pub extern "C" fn rg_max_tapes() -> u32 {
    store::MAX_TAPES as u32
}

/// The most instructions a tape may hold.
#[unsafe(no_mangle)]
pub extern "C" fn rg_max_instructions() -> u32 {
    tape::MAX_INSTRUCTIONS as u32
}

/// The most symbols a tape may name.
#[unsafe(no_mangle)]
pub extern "C" fn rg_max_symbols() -> u32 {
    tape::MAX_SYMBOLS as u32
}

/// The most elements a list may have.
#[unsafe(no_mangle)]
pub extern "C" fn rg_max_list_length() -> u32 {
    tape::MAX_LIST_LENGTH as u32
}

/// The deepest nesting of a tape's JSON text.
#[unsafe(no_mangle)]
pub extern "C" fn rg_max_depth() -> u32 {
    json::MAX_DEPTH as u32
}

/// The most bits an exact number is kept with, numerator and denominator together (K1 specification G8).
#[unsafe(no_mangle)]
pub extern "C" fn rg_max_exact_bits() -> u32 {
    exact::MAX_EXACT_BITS as u32
}

/// The digest of `count` rounds of the rounding replay (harness builds only).
#[cfg(feature = "harness")]
#[unsafe(no_mangle)]
pub extern "C" fn rg_round_digest(count: u32) -> u64 {
    replay::round_digest(count)
}

/// The digest of `count` rounds of the interval replay (harness builds only).
#[cfg(feature = "harness")]
#[unsafe(no_mangle)]
pub extern "C" fn rg_interval_digest(count: u32) -> u64 {
    replay::interval_digest(count)
}

/// The digest of `count` rounds of the tape replay (harness builds only).
#[cfg(feature = "harness")]
#[unsafe(no_mangle)]
pub extern "C" fn rg_tape_digest(count: u32) -> u64 {
    replay::tape_digest(count)
}

/// The digest of `count` rounds of the X1a replay of the exact tier's prime fields (harness builds only).
#[cfg(feature = "harness")]
#[unsafe(no_mangle)]
pub extern "C" fn rg_x1a_digest(count: u32) -> u64 {
    replay::x1a_digest(count)
}

/// The digest of `count` rounds of the X1b replay of the exact tier's polynomials over Z (harness builds only).
#[cfg(feature = "harness")]
#[unsafe(no_mangle)]
pub extern "C" fn rg_x1b_digest(count: u32) -> u64 {
    replay::x1b_digest(count)
}

/// The X1c replay's digest after `count` rounds (harness builds only).
#[cfg(feature = "harness")]
#[unsafe(no_mangle)]
pub extern "C" fn rg_x1c_digest(count: u32) -> u64 {
    replay::x1c_digest(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_boundary_reports_the_kernels_version() {
        assert_eq!(rg_version(), rezanova_graph::VERSION);
    }
}
