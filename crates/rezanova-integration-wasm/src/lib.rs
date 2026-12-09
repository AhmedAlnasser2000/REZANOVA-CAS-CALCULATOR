// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-integration-wasm`: Integration's WebAssembly boundary (PORT1 G5; `integration-port1-spec.md`). Raw
//! exports in W0A-1's thin-interface style and INPUT1's shape (`rezanova-input-wasm`), over
//! [`rezanova_integration::contract`]:
//!
//! - `rint_alloc(len) → ptr` and `rint_free(ptr, len)` for the input buffer;
//! - `rint_solve(ptr, len) → status` solves a problem document (`rezanova-integration/problem`, version 1, UTF-8
//!   JSON) and keeps the result document (`rezanova-integration/result`, version 1) as the output: an
//!   antiderivative (rational, or exponential since PORT2) or a non-elementarity proof, with its readable form and
//!   proof, `unsupported`, or a typed error;
//! - `rint_out_ptr()` and `rint_out_len()` locate the last output; `rint_version()` gives the contracts' version.
//!
//! Test builds only (cargo feature `harness`): `rint_vectors(kind, ptr, len) → status` replays the G1 (`kind` 1) or
//! G2 (`kind` 2) differential vectors, PORT2 G1's exponential vectors (`kind` 3) and field laws (`kind` 4), PORT2
//! G2's decision vectors (`kind` 5), PORT3 G1's factorization vectors (`kind` 6), PORT3 G2a's Q(x) building blocks
//! (`kind` 7), PORT3 G2b's logarithmic decision (`kind` 8), PORT3 G3a's tower arithmetic (`kind` 9), PORT3 G3b1's
//! recursive building blocks (`kind` 10), PORT3 G3b2a's RDE reductions (`kind` 11), PORT3 G3b2b's recursive RDE and
//! limited integration (`kind` 12), PORT3 G3c's tower admission (`kind` 13), PORT3 G4a's decision pieces (`kind`
//! 14), PORT3 G4b's transcendental decision (`kind` 15), PORT3 G5a's evidence (`kind` 16), PORT3 G5b's decision evidence (`kind` 17) or its certificate verdicts on g2b.tsv and g4a.tsv concatenated (`kind` 18), PORT3 G5c's tampered-copy comparison (`kind` 19), PORT3 G6's tower records (`kind` 20), passed in, through the kernel's shared harness module; the output is
//! the number of vectors checked, or the first mismatch. Without the feature nothing refers to the harness, so the
//! product module carries none of it.
//!
//! Status: 0 ok, 1 input not UTF-8, 2 a vector mismatch (harness only), 3 an unknown vector kind (harness only).
//! Every walk of the integrand is a loop over flat arrays, so no input depth overflows the stack, and a failed
//! problem leaves the module usable.

use std::cell::RefCell;

use rezanova_integration::contract::{VERSION, solve_json};

thread_local! {
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Status: the output is a result document (or, in the harness, the number of vectors checked).
pub const OK: u32 = 0;
/// Status: the input is not UTF-8.
pub const NOT_UTF8: u32 = 1;
/// Status (harness): a vector does not match; the output says which.
pub const MISMATCH: u32 = 2;
/// Status (harness): the vector kind is not 1 (G1), 2 (G2), 3 (PORT2 G1), 4 (PORT2 G1's laws), 5 (PORT2 G2), 6
/// (PORT3 G1), 7 (PORT3 G2a), 8 (PORT3 G2b), 9 (PORT3 G3a), 10 (PORT3 G3b1), 11 (PORT3 G3b2a), 12 (PORT3 G3b2b), 13 (PORT3 G3c), 14 (PORT3 G4a), 15 (PORT3 G4b), 16 (PORT3 G5a), 17 or 18 (PORT3 G5b), 19 (PORT3 G5c), 20 (PORT3 G6).
pub const UNKNOWN_KIND: u32 = 3;

/// Solves a problem document's bytes: the status and the output (the result document).
pub fn solve_bytes(input: &[u8]) -> (u32, Vec<u8>) {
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
        _ => return (UNKNOWN_KIND, b"the vector kind is not 1 to 20".to_vec()),
    };
    match replayed {
        Ok(n) => (OK, n.to_string().into_bytes()),
        Err(e) => (MISMATCH, e.into_bytes()),
    }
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

/// Solves the problem document in `ptr[..len]`; the output is its result document.
///
/// # Safety
/// `ptr[..len]` must be readable bytes (a buffer from `rint_alloc` the caller filled).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rint_solve(ptr: *const u8, len: usize) -> u32 {
    // SAFETY: the caller guarantees `len` readable bytes at `ptr`.
    let input = unsafe { std::slice::from_raw_parts(ptr, len) };
    let (status, out) = solve_bytes(input);
    OUT.with(|o| *o.borrow_mut() = out);
    status
}

/// Replays the vector text in `ptr[..len]` of `kind` 1 (G1), 2 (G2), 3 (PORT2 G1), 4 (PORT2 G1's laws), 5 (PORT2
/// G2), 6 (PORT3 G1), 7 (PORT3 G2a), 8 (PORT3 G2b), 9 (PORT3 G3a), 10 (PORT3 G3b1), 11 (PORT3 G3b2a), 12
/// (PORT3 G3b2b), 13 (PORT3 G3c), 14 (PORT3 G4a), 15 (PORT3 G4b), 16 (PORT3 G5a), 17 or 18 (PORT3 G5b), 19 (PORT3 G5c), 20 (PORT3 G6) (harness builds only).
///
/// # Safety
/// `ptr[..len]` must be readable bytes (a buffer from `rint_alloc` the caller filled).
#[cfg(feature = "harness")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rint_vectors(kind: u32, ptr: *const u8, len: usize) -> u32 {
    // SAFETY: the caller guarantees `len` readable bytes at `ptr`.
    let input = unsafe { std::slice::from_raw_parts(ptr, len) };
    let (status, out) = vectors_bytes(kind, input);
    OUT.with(|o| *o.borrow_mut() = out);
    status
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solves_through_the_interface() {
        let input = br#"{"contract":"rezanova-integration/problem","version":1,"variable":"x","nodes":[{"q":{"n":["1"],"d":["1","0","1"]}}],"root":0,"supplied":[]}"#;
        let (status, out) = solve_bytes(input);
        assert_eq!(status, OK);
        let text = String::from_utf8(out).unwrap();
        assert!(text.starts_with(
            r#"{"contract":"rezanova-integration/result","version":1,"outcome":"antiderivative","answer":"#
        ));

        let (status, out) = solve_bytes(br#"{"contract":"rezanova-integration/problem","version":2}"#);
        assert_eq!(status, OK);
        assert!(
            String::from_utf8(out)
                .unwrap()
                .contains(r#""outcome":"error","error":{"code":"invalid-input"}"#)
        );
        assert_eq!(solve_bytes(&[0xff, 0xfe]).0, NOT_UTF8);

        // The raw exports, natively: a buffer in, the status, the output read back.
        let p = rint_alloc(input.len());
        // SAFETY: `p` has room for `input.len()` bytes; it is freed once, with the same length.
        unsafe {
            std::ptr::copy_nonoverlapping(input.as_ptr(), p, input.len());
            assert_eq!(rint_solve(p, input.len()), OK);
            rint_free(p, input.len());
        }
        assert!(rint_out_len() > 0 && !rint_out_ptr().is_null());
        assert_eq!(rint_version(), 1);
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
        assert_eq!(vectors_bytes(21, b"").0, UNKNOWN_KIND);
    }
}
