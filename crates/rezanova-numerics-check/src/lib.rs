// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Raw WebAssembly exports used only to check `rezanova-numerics` against its golden files
//! (`tools/numerics-wasm-check.mjs`). Test-only, never shipped; our own thin interface, no binding generator.
//!
//! The input is one UTF-8 case line and the output one UTF-8 result line ([`run_case`]). `rn_run` returns 0 with a
//! result line, and 2 with no output for input that is not UTF-8.

use rezanova_bigint::BigInt;
use rezanova_numerics::cost::{COST_MODEL_VERSION, Cost, words, words_of_bits};
use rezanova_numerics::{Budget, Counting, Meter, Stop};
use std::cell::RefCell;

/// Runs one case line and returns `<result>\t<work>\t<words>`.
///
/// - `version`: the cost model's version;
/// - `words <bits>`: the size in words of a number of that many bits;
/// - `size <integer>`: the size in words of a decimal integer of any length;
/// - `bits <integer>`: the bit length of a decimal integer, straight from `rezanova-bigint` (assumption A1 of
///   our proofs, n0-spec.md §4);
/// - `count <work>:<words> …`: charges a counting meter, one `ok` per charge, then its totals;
/// - `budget <work>:<words> <work>:<words> …`: a budget, then the charges on it, each `ok`, `work` or `memory`, then
///   what is left.
///
/// Work and words are 0 for a case without a meter. A line that does not parse gives `error: <reason>`.
pub fn run_case(line: &str) -> String {
    let args: Vec<&str> = line.split(' ').collect();
    let result = match args[0] {
        "version" => no_more(&args[1..]).map(|()| plain(COST_MODEL_VERSION)),
        "words" => one(&args[1..]).and_then(number).map(|bits| plain(words_of_bits(bits))),
        "size" => one(&args[1..]).and_then(integer).map(|x| plain(words(&x))),
        "bits" => one(&args[1..]).and_then(integer).map(|x| plain(x.bit_len())),
        "count" => count_case(&args[1..]),
        "budget" => budget_case(&args[1..]),
        _ => Err("unknown operation"),
    };
    result.unwrap_or_else(|reason| format!("error: {reason}\t0\t0"))
}

fn plain(value: impl std::fmt::Display) -> String {
    format!("{value}\t0\t0")
}

fn no_more(args: &[&str]) -> Result<(), &'static str> {
    if args.is_empty() {
        Ok(())
    } else {
        Err("too many arguments")
    }
}

fn one<'a>(args: &[&'a str]) -> Result<&'a str, &'static str> {
    match args {
        [x] => Ok(x),
        _ => Err("one argument expected"),
    }
}

fn number(text: &str) -> Result<u64, &'static str> {
    text.parse().map_err(|_| "bad number")
}

fn integer(text: &str) -> Result<BigInt, &'static str> {
    BigInt::from_str_decimal(text).map_err(|_| "bad integer")
}

fn cost(text: &str) -> Result<Cost, &'static str> {
    let (work, words) = text.split_once(':').ok_or("bad cost")?;
    Ok(Cost {
        work: number(work)?,
        words: number(words)?,
    })
}

/// Charges each cost in turn and names every answer.
fn charge_all(meter: &mut dyn Meter, args: &[&str]) -> Result<String, &'static str> {
    let mut answers = Vec::new();
    for text in args {
        answers.push(match meter.charge(cost(text)?) {
            Ok(()) => "ok",
            Err(Stop::Work) => "work",
            Err(Stop::Memory) => "memory",
        });
    }
    Ok(answers.join(" "))
}

fn count_case(args: &[&str]) -> Result<String, &'static str> {
    let mut meter = Counting::default();
    let answers = charge_all(&mut meter, args)?;
    Ok(format!("{answers}\t{}\t{}", meter.work, meter.words))
}

fn budget_case(args: &[&str]) -> Result<String, &'static str> {
    let (first, charges) = args.split_first().ok_or("missing budget")?;
    let start = cost(first)?;
    let mut meter = Budget {
        work_left: start.work,
        words_left: start.words,
    };
    let answers = charge_all(&mut meter, charges)?;
    Ok(format!("{answers}\t{}\t{}", meter.work_left, meter.words_left))
}

thread_local! {
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Reserves `len` bytes for the caller to fill.
#[unsafe(no_mangle)]
pub extern "C" fn rn_alloc(len: usize) -> *mut u8 {
    let mut buffer = Vec::<u8>::with_capacity(len.max(1));
    let start = buffer.as_mut_ptr();
    std::mem::forget(buffer);
    start
}

/// Releases a buffer from [`rn_alloc`].
///
/// # Safety
/// `ptr` and `len` come from one earlier `rn_alloc(len)`, released once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rn_free(ptr: *mut u8, len: usize) {
    // SAFETY: by the contract above, `rn_alloc` made this allocation with this capacity.
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len.max(1)) });
}

/// Runs the case line at `ptr..ptr+len`. The result line is read with [`rn_out_ptr`] and [`rn_out_len`].
///
/// # Safety
/// `ptr..ptr+len` is readable memory that the caller has filled.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rn_run(ptr: *const u8, len: usize) -> u32 {
    // SAFETY: by the contract above, these `len` bytes are readable.
    let input = unsafe { std::slice::from_raw_parts(ptr, len) };
    let (status, output) = match std::str::from_utf8(input) {
        Ok(line) => (0, run_case(line).into_bytes()),
        Err(_) => (2, Vec::new()),
    };
    OUT.with(|out| *out.borrow_mut() = output);
    status
}

/// Where the last result line starts.
#[unsafe(no_mangle)]
pub extern "C" fn rn_out_ptr() -> *const u8 {
    OUT.with(|out| out.borrow().as_ptr())
}

/// How many bytes the last result line takes.
#[unsafe(no_mangle)]
pub extern "C" fn rn_out_len() -> usize {
    OUT.with(|out| out.borrow().len())
}
