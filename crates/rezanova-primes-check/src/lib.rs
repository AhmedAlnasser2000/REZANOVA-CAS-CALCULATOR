// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Raw WebAssembly exports used only to check `rezanova-primes` against its golden files
//! (`tools/primes-wasm-check.mjs`). Test-only, never shipped; our own thin interface, no binding generator.
//!
//! Wire format: the input is one UTF-8 case line and the output is one UTF-8 result line ([`run_case`]). `rp_run`
//! returns 0 with a result line and 2 for input that is not UTF-8 (with no output).

use rezanova_bigint::BigInt;
use rezanova_primes::{
    Certificate, Counting, FactorStatus, Factorization, Meter, Primality, ProbableTest, Stop, Stream, Witness, check,
    factor_u64, factor_u128, is_prime, is_prime_u64, is_prime_u128, mulmod64_cost, mulmod128_cost, next_prime_u64,
    prev_prime_u64, primes_in, prove, prove_bases_u64, prove_bases_u128, prove_u128,
};
use std::cell::RefCell;

/// The most values one `rng` case may ask for.
const MAX_RNG_VALUES: u64 = 1024;

/// The widest range one `count` case may ask for.
const MAX_COUNT_WIDTH: u64 = 1_000_000;

/// Runs one case line and returns its result line, `<result text>\t<work>\t<words>`.
///
/// A case is an operation name and decimal integers, separated by spaces:
/// - `rng <stage> <attempt> <count> <w1> [w2…]`: the first `count` values of [`Stream::new`] on the words `w1…`;
/// - `meter <n>`: `ok`, with the [`Counting`] totals after charging `mulmod64_cost(n)` and `mulmod128_cost(n)`;
/// - `isprime64 <n>` and `isprime128 <n>`: [`is_prime_u64`] and [`is_prime_u128`] on a [`Counting`] meter, as
///   `probable bpsw2021`, `composite factor <p>`, `composite base <b>`, `composite lucas`, `composite small` or
///   `undecided`;
/// - `next64 <n>` and `prev64 <n>`: [`next_prime_u64`] and [`prev_prime_u64`] on a [`Counting`] meter, as the prime,
///   `none`, or `stopped` if the meter refused;
/// - `count <lo> <hi>`: how many primes [`primes_in`] yields in `[lo, hi)` and their sum modulo 2^64;
/// - `factor64 <n>` and `factor128 <n>`: [`factor_u64`] and [`factor_u128`] on a [`Counting`] meter, as the factors
///   in ascending order joined by `*`, each `<value>` or `<value>^<exponent>` followed by `:` and its status, `P`
///   proved prime, `p` probable prime, `c` composite or `u` undecided (for example `3:P*5^2:P`); no factors give `1`;
/// - `prove <n>`: [`prove_u128`] on a [`Counting`] meter, as `prime <certificate>`, the certificate's text with each
///   newline written ` | ` (for example `prime rezanova-primes certificate v1 | pratt 65537 3 2^16`), a `composite`
///   answer as `isprime128` writes it, or `undecided`;
/// - `check <certificate>`: `valid` if the rest of the line, with each ` | ` read as a newline, is a certificate's
///   text ([`Certificate::from_text`]) that [`check`] accepts, else `invalid`. It never gives `error`;
/// - `isprime_big <n>` and `prove_big <n>`: [`is_prime`] and [`prove`] on a [`Counting`] meter, for a decimal integer
///   of any size, written as `isprime128` and `prove` write their answers;
/// - `prove_bases <n>`: [`prove_bases_u64`] below 2^64 and [`prove_bases_u128`] from there up, on a [`Counting`]
///   meter, written as `prove` writes its answer;
/// - `pari_in <text>`: `valid` if [`Certificate::from_pari`] imports the rest of the line on a [`Counting`] meter,
///   else `invalid`. It never gives `error`;
/// - `pari_out <certificate>`: [`Certificate::to_pari`] of the certificate, written as for `check`: PARI's text, or
///   `none`.
///
/// Work and words are 0 for a case that runs no meter. A line that does not parse gives `error: <reason>`.
pub fn run_case(line: &str) -> String {
    // The operation is split off first, so an operation may read the rest of the line in its own way.
    let (op, args) = line.split_once(' ').unwrap_or((line, ""));
    let result = match op {
        "rng" => rng_case(args),
        "meter" => meter_case(args),
        "isprime64" => isprime_case(args, is_prime_u64),
        "isprime128" => isprime_case(args, is_prime_u128),
        "next64" => step_case(args, next_prime_u64),
        "prev64" => step_case(args, prev_prime_u64),
        "count" => count_case(args),
        "factor64" => factor_case(args, factor_u64),
        "factor128" => factor_case(args, factor_u128),
        "prove" => isprime_case(args, prove_u128),
        "check" => Ok((check_text(args).into(), Counting::default())),
        "isprime_big" => isprime_case(args, |n: BigInt, m: &mut dyn Meter| is_prime(&n, m)),
        "prove_big" => isprime_case(args, |n: BigInt, m: &mut dyn Meter| prove(&n, m)),
        "prove_bases" => isprime_case(args, prove_bases),
        "pari_in" => Ok(pari_in_case(args)),
        "pari_out" => pari_out_case(args),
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

/// Runs a prime test on the one argument, with a counting meter.
fn isprime_case<T: std::str::FromStr>(args: &str, test: impl Fn(T, &mut dyn Meter) -> Primality) -> CaseResult {
    let mut args = args.split_ascii_whitespace();
    let n: T = number(&mut args)?;
    if args.next().is_some() {
        return Err("extra argument");
    }
    let mut meter = Counting::default();
    let text = primality_text(&test(n, &mut meter));
    Ok((text, meter))
}

/// Runs a prime search on the one argument, with a counting meter.
fn step_case(args: &str, step: impl Fn(u64, &mut dyn Meter) -> Result<Option<u64>, Stop>) -> CaseResult {
    let mut args = args.split_ascii_whitespace();
    let n: u64 = number(&mut args)?;
    if args.next().is_some() {
        return Err("extra argument");
    }
    let mut meter = Counting::default();
    let text = match step(n, &mut meter) {
        Ok(Some(p)) => p.to_string(),
        Ok(None) => "none".into(),
        Err(_) => "stopped".into(),
    };
    Ok((text, meter))
}

fn count_case(args: &str) -> CaseResult {
    let mut args = args.split_ascii_whitespace();
    let lo: u64 = number(&mut args)?;
    let hi: u64 = number(&mut args)?;
    if args.next().is_some() {
        return Err("extra argument");
    }
    if hi.saturating_sub(lo) > MAX_COUNT_WIDTH {
        return Err("range too wide");
    }
    let (count, sum) = primes_in(lo, hi).fold((0u64, 0u64), |(count, sum), p| (count + 1, sum.wrapping_add(p)));
    Ok((format!("{count} {sum}"), Counting::default()))
}

/// Factors the one argument, with a counting meter.
fn factor_case<T: std::str::FromStr>(args: &str, factor: impl Fn(T, &mut dyn Meter) -> Factorization) -> CaseResult {
    let mut args = args.split_ascii_whitespace();
    let n: T = number(&mut args)?;
    if args.next().is_some() {
        return Err("extra argument");
    }
    let mut meter = Counting::default();
    let text = factorization_text(&factor(n, &mut meter));
    Ok((text, meter))
}

/// A factorization as golden text (see [`run_case`]).
fn factorization_text(f: &Factorization) -> String {
    if f.factors.is_empty() {
        return "1".into();
    }
    let factors: Vec<String> = f
        .factors
        .iter()
        .map(|x| {
            let status = match x.status {
                FactorStatus::Prime(_) => 'P',
                FactorStatus::Probable(_) => 'p',
                FactorStatus::Composite(_) => 'c',
                FactorStatus::Undecided(_) => 'u',
            };
            match x.exponent {
                1 => format!("{}:{status}", x.value),
                e => format!("{}^{e}:{status}", x.value),
            }
        })
        .collect();
    factors.join("*")
}

/// [`prove_bases_u64`] for an n it takes, [`prove_bases_u128`] above, so that the cases pin both.
fn prove_bases(n: u128, m: &mut dyn Meter) -> Primality {
    match u64::try_from(n) {
        Ok(small) => prove_bases_u64(small, m),
        Err(_) => prove_bases_u128(n, m),
    }
}

/// A certificate's text on one line: each newline written ` | `.
const NEWLINE: &str = " | ";

/// The certificate written on one line with [`NEWLINE`] for each newline.
fn read_certificate(line: &str) -> Option<Certificate> {
    Certificate::from_text(&line.replace(NEWLINE, "\n"))
}

/// Imports the rest of the line as a PARI certificate, with a counting meter.
fn pari_in_case(args: &str) -> (String, Counting) {
    let mut meter = Counting::default();
    let valid = Certificate::from_pari(args, &mut meter).is_some();
    (if valid { "valid" } else { "invalid" }.into(), meter)
}

/// Exports the certificate. A line that is no certificate's text is an error, so that a mistyped case is not `none`.
fn pari_out_case(args: &str) -> CaseResult {
    let certificate = read_certificate(args).ok_or("bad certificate")?;
    let text = certificate.to_pari().unwrap_or_else(|| "none".into());
    Ok((text, Counting::default()))
}

/// Whether the certificate text, with [`NEWLINE`] for each newline, reads and checks.
fn check_text(args: &str) -> &'static str {
    let valid = read_certificate(args).is_some_and(|c| check(&c));
    if valid { "valid" } else { "invalid" }
}

/// A primality answer as golden text (see [`run_case`]).
fn primality_text(answer: &Primality) -> String {
    match answer {
        Primality::Prime(c) => format!("prime {}", c.to_text().replace('\n', NEWLINE)),
        Primality::Composite(Witness::Factor(p)) => format!("composite factor {p}"),
        Primality::Composite(Witness::Base(b)) => format!("composite base {b}"),
        Primality::Composite(Witness::Lucas) => "composite lucas".into(),
        Primality::Composite(Witness::Small) => "composite small".into(),
        Primality::Probable(ProbableTest::Bpsw2021) => "probable bpsw2021".into(),
        Primality::Probable(_) => "probable".into(),
        Primality::Undecided(_) => "undecided".into(),
    }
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
