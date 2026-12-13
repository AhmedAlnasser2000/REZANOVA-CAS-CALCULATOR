// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-spike`: the W0A-2 SPIKE1 harness (not shipped). It reads the spike cases, runs the
//! `rezanova-equation` kernels, and exposes them as raw WebAssembly exports for the Node and browser runners, in
//! W0A-1's thin-interface style (no binding generator). A counting global allocator measures the exact peak heap
//! of a run.
//!
//! Exports (all sizes in bytes): `sp_alloc(len) → ptr` and `sp_free(ptr, len)` for input buffers;
//! `sp_load(ptr, len) → status` parses one case (JSON text, as in `benchmarks/spike1/cases.json`) and keeps it
//! prepared; `sp_run() → status` runs the prepared case with a fresh metered context; `sp_out_ptr()` and
//! `sp_out_len()` locate the last output (the canonical result text, or the failure reason); `sp_reset_peak()`
//! and `sp_peak_bytes()` bracket a run's peak heap above what was live at the reset. Status: 0 ok, 1 nothing
//! loaded, 2 malformed case, 3 engine failure. For the digit-size breakdown, `sp_op_prepare(op, bits)` and
//! `sp_op_run(reps)` run one big-integer operation in a loop (see [`opbench`]).

pub mod json;
pub mod kernels;
pub mod opbench;
pub mod protocol;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::RefCell;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use kernels::{Prepared, SpikeError, prepare};

// ---------- the counting allocator ----------

static CURRENT: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
static BASE: AtomicUsize = AtomicUsize::new(0);

/// The system allocator plus live and peak byte counts. The harness measures on one thread, so the counters use
/// plain loads and stores (a race on another thread can only blur the statistics, never memory safety).
pub struct Counting;

fn grew(by: usize) {
    let now = CURRENT.load(Relaxed).wrapping_add(by);
    CURRENT.store(now, Relaxed);
    if now > PEAK.load(Relaxed) {
        PEAK.store(now, Relaxed);
    }
}

fn shrank(by: usize) {
    CURRENT.store(CURRENT.load(Relaxed).wrapping_sub(by), Relaxed);
}

// SAFETY: every method forwards to `System` with the caller's arguments unchanged, so `System`'s guarantees hold;
// the counters only observe sizes.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: forwarded under the caller's contract.
        let p = unsafe { System.alloc(layout) };
        if !p.is_null() {
            grew(layout.size());
        }
        p
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: forwarded under the caller's contract.
        let p = unsafe { System.alloc_zeroed(layout) };
        if !p.is_null() {
            grew(layout.size());
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: forwarded under the caller's contract.
        unsafe { System.dealloc(ptr, layout) };
        shrank(layout.size());
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: forwarded under the caller's contract.
        let p = unsafe { System.realloc(ptr, layout, new_size) };
        if !p.is_null() {
            if new_size >= layout.size() {
                grew(new_size - layout.size());
            } else {
                shrank(layout.size() - new_size);
            }
        }
        p
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// Starts a peak measurement from the bytes live now.
pub fn reset_peak() {
    let now = CURRENT.load(Relaxed);
    BASE.store(now, Relaxed);
    PEAK.store(now, Relaxed);
}

/// The peak heap since [`reset_peak`], above what was live then.
pub fn peak_bytes() -> usize {
    PEAK.load(Relaxed).saturating_sub(BASE.load(Relaxed))
}

// ---------- the raw WebAssembly interface ----------

thread_local! {
    static OPERANDS: RefCell<Option<(opbench::Op, opbench::Operands)>> = const { RefCell::new(None) };
    static LOADED: RefCell<Option<Prepared>> = const { RefCell::new(None) };
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

fn set_out(bytes: Vec<u8>) {
    OUT.with(|o| *o.borrow_mut() = bytes);
}

fn failure(e: &SpikeError) -> Vec<u8> {
    match e {
        SpikeError::Case(s) => s.clone().into_bytes(),
        SpikeError::Engine(e) => format!("{:?}: {}", e.code, e.reason).into_bytes(),
    }
}

/// Parses and prepares one case from its JSON text; status 0 or 2.
pub fn load_case(text: &[u8]) -> u32 {
    let prepared = std::str::from_utf8(text)
        .map_err(|_| SpikeError::Case("case text is not UTF-8".into()))
        .and_then(|t| json::parse(t).map_err(SpikeError::Case))
        .and_then(|j| prepare(&j));
    match prepared {
        Ok(p) => {
            LOADED.with(|l| *l.borrow_mut() = Some(p));
            set_out(Vec::new());
            0
        }
        Err(e) => {
            LOADED.with(|l| *l.borrow_mut() = None);
            set_out(failure(&e));
            2
        }
    }
}

/// Runs the loaded case; status 0, 1 or 3.
pub fn run_loaded() -> u32 {
    let result = LOADED.with(|l| l.borrow().as_ref().map(Prepared::run));
    match result {
        None => {
            set_out(b"no case loaded".to_vec());
            1
        }
        Some(Ok(text)) => {
            set_out(text.into_bytes());
            0
        }
        Some(Err(e)) => {
            set_out(failure(&e));
            3
        }
    }
}

/// Reserves `len` bytes for the caller to fill.
#[unsafe(no_mangle)]
pub extern "C" fn sp_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// Releases a buffer from [`sp_alloc`].
///
/// # Safety
/// `ptr` and `len` must come from one earlier `sp_alloc(len)` call, released once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_free(ptr: *mut u8, len: usize) {
    // SAFETY: per the contract above, the allocation was made by `sp_alloc` with this capacity.
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len.max(1)) });
}

/// Loads the case whose JSON text is at `ptr..ptr+len`.
///
/// # Safety
/// `ptr..ptr+len` must be readable memory filled by the caller.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sp_load(ptr: *const u8, len: usize) -> u32 {
    // SAFETY: per the contract above, the caller provides `len` readable bytes.
    let text = unsafe { std::slice::from_raw_parts(ptr, len) };
    load_case(text)
}

/// Runs the loaded case.
#[unsafe(no_mangle)]
pub extern "C" fn sp_run() -> u32 {
    run_loaded()
}

/// Where the last output starts.
#[unsafe(no_mangle)]
pub extern "C" fn sp_out_ptr() -> *const u8 {
    OUT.with(|o| o.borrow().as_ptr())
}

/// How many bytes the last output takes.
#[unsafe(no_mangle)]
pub extern "C" fn sp_out_len() -> usize {
    OUT.with(|o| o.borrow().len())
}

/// Starts a peak-heap measurement.
#[unsafe(no_mangle)]
pub extern "C" fn sp_reset_peak() {
    reset_peak();
}

/// The peak heap in bytes since the last [`sp_reset_peak`].
#[unsafe(no_mangle)]
pub extern "C" fn sp_peak_bytes() -> usize {
    peak_bytes()
}

/// Prepares operands for an operation loop (op 0 multiply, 1 divide, 2 gcd); returns 0, or 2 for an unknown op.
#[unsafe(no_mangle)]
pub extern "C" fn sp_op_prepare(op: u32, bits: u32) -> u32 {
    match opbench::Op::from_code(op) {
        Some(op) => {
            let operands = opbench::operands(op, u64::from(bits.max(1)));
            OPERANDS.with(|o| *o.borrow_mut() = Some((op, operands)));
            0
        }
        None => 2,
    }
}

/// Runs the prepared operation `reps` times; returns the low bits of a checksum (0 when nothing is prepared).
#[unsafe(no_mangle)]
pub extern "C" fn sp_op_run(reps: u32) -> u32 {
    OPERANDS.with(|o| {
        o.borrow()
            .as_ref()
            .map_or(0, |(op, operands)| opbench::run(*op, operands, reps) as u32)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interface_round_trip() {
        let case = br#"{"id":"t","kernel":"factor","size":"small","coefficients":["-1","0","1"]}"#;
        assert_eq!(load_case(case), 0);
        assert_eq!(run_loaded(), 0);
        let out = OUT.with(|o| String::from_utf8(o.borrow().clone()).expect("UTF-8"));
        assert_eq!(
            out,
            r#"{"unit":"1/1","factors":[{"c":["-1","1"],"m":1},{"c":["1","1"],"m":1}]}"#
        );
        assert_eq!(load_case(b"{"), 2);
        assert_eq!(run_loaded(), 1);
        assert_eq!(load_case(br#"{"id":"t","kernel":"nope"}"#), 2);
    }
}
