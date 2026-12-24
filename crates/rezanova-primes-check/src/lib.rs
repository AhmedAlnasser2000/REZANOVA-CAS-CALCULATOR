// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Raw WebAssembly exports used only to check `rezanova-primes` against its golden files
//! (`tools/primes-wasm-check.mjs`). Test-only, never shipped; our own thin interface, no binding generator.
//!
//! Wire format: the input is one UTF-8 case line and the output is one UTF-8 result line ([`run_case`]). `rp_run`
//! returns 0 with a result line and 2 for input that is not UTF-8 (with no output).

use rezanova_primes::{Counting, Meter, Stream, mulmod64_cost, mulmod128_cost};
use std::cell::RefCell;

/// The most values one `rng` case may ask for.
const MAX_RNG_VALUES: u64 = 1024;

/// Runs one case line and returns its result line, `<result text>\t<work>\t<words>`.
///
/// A case is an operation name and decimal integers, separated by spaces:
/// - `rng <stage> <attempt> <count> <w1> [w2…]`: the first `count` values of [`Stream::new`] on the words `w1…`;
/// - `meter <n>`: `ok`, with the [`Counting`] totals after charging `mulmod64_cost(n)` and `mulmod128_cost(n)`.
///
/// Work and words are 0 for a case that runs no meter. A line that does not parse gives `error: <reason>`.
pub fn run_case(line: &str) -> String {
    // The operation is split off first, so an operation may read the rest of the line in its own way.
    let (op, args) = line.split_once(' ').unwrap_or((line, ""));
    let result = match op {
        "rng" => rng_case(args),
        "meter" => meter_case(args),
        _ => Err("unknown op"),
    };
    match result {
        Ok((text, meter)) => format!("{text}\t{}\t{}", meter.work, meter.words),
        Err(reason) => format!("error: {reason}\t0\t0"),
    }
}

/// A case's result text and what its meter counted, or why the line does not parse.
type CaseResult = Result<(String, Counting), &'static str>;

/// The next argument as a decimal integer of type `T`.
fn number<'a, T: std::str::FromStr>(args: &mut impl Iterator<Item = &'a str>) -> Result<T, &'static str> {
    let word = args.next().ok_or("missing number")?;
    word.parse().map_err(|_| "bad number")
}

fn rng_case(args: &str) -> CaseResult {
    let mut args = args.split_ascii_whitespace();
    let stage: u32 = number(&mut args)?;
    let attempt: u64 = number(&mut args)?;
    let count: u64 = number(&mut args)?;
    if count > MAX_RNG_VALUES {
        return Err("count too large");
    }
    let input = args
        .map(|word| word.parse::<u64>().map_err(|_| "bad number"))
        .collect::<Result<Vec<_>, _>>()?;
    if input.is_empty() {
        return Err("missing number");
    }
    let mut stream = Stream::new(&input, stage, attempt);
    let values: Vec<String> = (0..count).map(|_| stream.next_u64().to_string()).collect();
    Ok((values.join(" "), Counting::default()))
}

fn meter_case(args: &str) -> CaseResult {
    let mut args = args.split_ascii_whitespace();
    let n: u64 = number(&mut args)?;
    if args.next().is_some() {
        return Err("extra argument");
    }
    let mut meter = Counting::default();
    for cost in [mulmod64_cost(n), mulmod128_cost(n)] {
        meter.charge(cost).map_err(|_| "charge refused")?;
    }
    Ok(("ok".into(), meter))
}

thread_local! {
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Reserves `len` bytes in WebAssembly memory for the caller to fill.
#[unsafe(no_mangle)]
pub extern "C" fn rp_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// Releases a buffer from [`rp_alloc`].
///
/// # Safety
/// `ptr` and `len` must come from one earlier `rp_alloc(len)` call, released once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rp_free(ptr: *mut u8, len: usize) {
    // SAFETY: per the contract above, the allocation was made by `rp_alloc` with this capacity.
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len.max(1)) });
}

/// Runs the case line at `ptr..ptr+len`; the result line is read with [`rp_out_ptr`] and [`rp_out_len`].
///
/// # Safety
/// `ptr..ptr+len` must be readable memory filled by the caller.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rp_run(ptr: *const u8, len: usize) -> u32 {
    // SAFETY: per the contract above, the caller provides `len` readable bytes.
    let input = unsafe { std::slice::from_raw_parts(ptr, len) };
    let (status, bytes) = match std::str::from_utf8(input) {
        Ok(line) => (0, run_case(line).into_bytes()),
        Err(_) => (2, Vec::new()),
    };
    OUT.with(|o| *o.borrow_mut() = bytes);
    status
}

/// Where the last result line starts.
#[unsafe(no_mangle)]
pub extern "C" fn rp_out_ptr() -> *const u8 {
    OUT.with(|o| o.borrow().as_ptr())
}

/// How many bytes the last result line takes.
#[unsafe(no_mangle)]
pub extern "C" fn rp_out_len() -> usize {
    OUT.with(|o| o.borrow().len())
}
