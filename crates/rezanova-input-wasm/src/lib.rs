// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-input-wasm`: the input language's WebAssembly boundary (W0A-4 INPUT1 part 4c-1; spec §14). Raw exports
//! in W0A-1's thin-interface style (no binding generator), over [`rezanova_input::contract`]:
//!
//! - `ri_alloc(len) → ptr` and `ri_free(ptr, len)` for the input buffer;
//! - `ri_bind(ptr, len) → status` binds a rows document (`rezanova-input/rows`, version 2, UTF-8 JSON) and keeps the
//!   bound problem (`rezanova-input/bound-problem`, version 2) as the output, or the reason it was refused;
//! - `ri_meanings() → status` keeps the meaning registry (`rezanova-input/meanings`, W0A-8) as the output;
//! - `ri_rules() → status` keeps the rules document (`rezanova-input/rules`, W0B-1 1b) as the output;
//! - `ri_out_ptr()` and `ri_out_len()` locate the last output; `ri_version()` gives the contracts' version, and
//!   `ri_max_depth()` the nesting bound (`MAX_DEPTH`), so depth checks never use a literal.
//!
//! Status: 0 ok, 1 input not UTF-8, 2 refused by the contract (the reason is the output). Reading is bounded at
//! `MAX_DEPTH` levels, so no row overflows the stack, and a failed row leaves the module usable.

use std::cell::RefCell;

use rezanova_input::MAX_DEPTH;
use rezanova_input::contract::{VERSION, bind_json, meanings_json, rules_json};

thread_local! {
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Status: the bound problem is the output.
pub const OK: u32 = 0;
/// Status: the input is not UTF-8.
pub const NOT_UTF8: u32 = 1;
/// Status: the contract refused the input; the reason is the output.
pub const REFUSED: u32 = 2;

/// Binds a rows document's bytes: the status and the output (the bound problem, or why it was refused).
pub fn bind_bytes(input: &[u8]) -> (u32, Vec<u8>) {
    match std::str::from_utf8(input) {
        Err(_) => (NOT_UTF8, b"the input is not UTF-8".to_vec()),
        Ok(text) => match bind_json(text) {
            Ok(json) => (OK, json.into_bytes()),
            Err(e) => (REFUSED, e.message.into_bytes()),
        },
    }
}

/// A buffer of `len` bytes for the input; free it with `ri_free`.
#[unsafe(no_mangle)]
pub extern "C" fn ri_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// Frees a buffer from `ri_alloc`.
///
/// # Safety
/// `ptr` and `len` must be exactly a pointer returned by `ri_alloc(len)`, not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ri_free(ptr: *mut u8, len: usize) {
    // SAFETY: the caller passes a buffer from `ri_alloc(len)`, whose capacity is `len.max(1)`; length 0 drops no
    // elements.
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len.max(1)) });
}

/// Binds the rows document in `ptr[..len]`; the output is the bound problem or the reason.
///
/// # Safety
/// `ptr[..len]` must be readable bytes (a buffer from `ri_alloc` the caller filled).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ri_bind(ptr: *const u8, len: usize) -> u32 {
    // SAFETY: the caller guarantees `len` readable bytes at `ptr`.
    let input = unsafe { std::slice::from_raw_parts(ptr, len) };
    let (status, out) = bind_bytes(input);
    OUT.with(|o| *o.borrow_mut() = out);
    status
}

/// Keeps the meaning registry as the output (the page's suggestions for `constant` rows); always `OK`.
#[unsafe(no_mangle)]
pub extern "C" fn ri_meanings() -> u32 {
    OUT.with(|o| *o.borrow_mut() = meanings_json().into_bytes());
    OK
}

/// Keeps the rules document as the output (the page's Settings and Problems panel, W0B-1 WIRING1 part 1b); always
/// `OK`.
#[unsafe(no_mangle)]
pub extern "C" fn ri_rules() -> u32 {
    OUT.with(|o| *o.borrow_mut() = rules_json().into_bytes());
    OK
}

/// Where the last output starts.
#[unsafe(no_mangle)]
pub extern "C" fn ri_out_ptr() -> *const u8 {
    OUT.with(|o| o.borrow().as_ptr())
}

/// The last output's length in bytes.
#[unsafe(no_mangle)]
pub extern "C" fn ri_out_len() -> usize {
    OUT.with(|o| o.borrow().len())
}

/// The contracts' version.
#[unsafe(no_mangle)]
pub extern "C" fn ri_version() -> u32 {
    VERSION
}

/// The nesting bound: rows nested deeper read as the typed error `too-deep`.
#[unsafe(no_mangle)]
pub extern "C" fn ri_max_depth() -> u32 {
    MAX_DEPTH
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn binds_and_refuses_through_the_interface() {
        let input = br#"{"contract":"rezanova-input/rows","version":2,"rows":[{"math":"x+1=2"}]}"#;
        let (status, out) = bind_bytes(input);
        assert_eq!(status, OK);
        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with(r#"{"contract":"rezanova-input/bound-problem","version":2,"rows":[{"kind":"math""#));

        let (status, out) = bind_bytes(br#"{"contract":"rezanova-input/rows","version":1,"rows":[]}"#);
        assert_eq!((status, out.as_slice()), (REFUSED, b"the version is not 2".as_slice()));
        assert_eq!(bind_bytes(&[0xff, 0xfe]).0, NOT_UTF8);

        // The raw exports, natively: a buffer in, the status, the output read back.
        let p = ri_alloc(input.len());
        // SAFETY: `p` has room for `input.len()` bytes; it is freed once, with the same length.
        unsafe {
            std::ptr::copy_nonoverlapping(input.as_ptr(), p, input.len());
            assert_eq!(ri_bind(p, input.len()), OK);
            ri_free(p, input.len());
        }
        assert!(ri_out_len() > 0 && !ri_out_ptr().is_null());
        assert_eq!(ri_version(), 2);
        assert_eq!(ri_meanings(), OK);
        // SAFETY: the output buffer holds `ri_out_len()` bytes until the next call.
        let meanings = unsafe { std::slice::from_raw_parts(ri_out_ptr(), ri_out_len()) };
        let meanings = String::from_utf8(meanings.to_vec()).unwrap();
        assert!(
            meanings.starts_with(r#"{"contract":"rezanova-input/meanings","version":2,"meanings":[{"id":"euler-e""#)
        );
        assert!(meanings.contains(r#"{"id":"elementary-charge","kind":"exact-constant","name":"the elementary charge","symbol":"e","symbols":["e","q","q_e"],"constant":true}"#));
        assert!(meanings.contains(r#""id":"infinity","kind":"math-constant","name":"infinity","symbol":"\\infty","symbols":[],"constant":false}"#));
        assert_eq!(ri_rules(), OK);
        // SAFETY: as above.
        let rules = unsafe { std::slice::from_raw_parts(ri_out_ptr(), ri_out_len()) };
        let rules = String::from_utf8(rules.to_vec()).unwrap();
        assert!(rules.starts_with(
            r#"{"contract":"rezanova-input/rules","version":2,"rules":[{"id":"default-meaning","level":"reading","#
        ));
        assert!(rules.contains(r#"{"id":"case-only","level":"warning","title":"Names that differ only in case"}"#));
        assert_eq!(ri_max_depth(), MAX_DEPTH);
    }
}
