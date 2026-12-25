// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Raw WebAssembly exports used only to check `rezanova-numerics` against its golden files
//! (`tools/numerics-wasm-check.mjs`). Test-only, never shipped; our own thin interface, no binding generator.
//!
//! The input is one UTF-8 case line and the output one UTF-8 result line ([`run_case`]). `rn_run` returns 0 with a
//! result line, and 2 with no output for input that is not UTF-8.

mod balls;
mod sums;

use rezanova_bigint::BigInt;
use rezanova_numerics::cost::{self, COST_MODEL_VERSION, Cost, words, words_of_bits};
use rezanova_numerics::{Budget, Counting, Dyadic, Meter, Refusal, Stop, Unmetered};
use std::cell::RefCell;
use std::cmp::Ordering;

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
/// - `new <integer> <exponent>`, `add`, `sub`, `mid`, `mul`, `cmp`, `eq` `<number> <number>`, `muli` and `mul2`
///   `<number> <machine integer>`, `ratio <integer> <integer>`, `frac <number>`, `log <number>`: the operations of
///   `Dyadic`. A refusal by the range is `range`, with nothing charged.
///
/// - `price pass|sum <bits>`, `price product|division <bits> <bits>`: the figures for plain integers, `<work>:<words>`;
/// - `facts <integer> <integer> <shift>`: every operation of `BigInt` our proofs assume something about (A1 to A6 of
///   `ASSUMPTIONS.md`), in one line ([`facts`]).
///
/// - `b…` and `r…`: the operations of `Ball` and `Rounded` (`balls.rs`), with the precision first where there is one.
///
/// A number is `<integer>@<exponent>`. An integer is written in decimal, or as `~<bits>:<seed>`, an odd number of that
/// many bits made from the seed ([`integer`]), with a `-` in front if it is negative. Results of more than 256 bits are
/// written as `#<hash>:<bits>`.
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
        "facts" => facts(&args[1..]),
        "price" => price(&args[1..]),
        op @ ("bsum" | "rsum" | "rparts" | "blow" | "bhigh") => sums::case(op, &args[1..]),
        op if op.starts_with(['b', 'r']) && op != "ratio" => balls::case(op, &args[1..]),
        op => dyadic_case(op, &args[1..]),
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

/// A decimal integer, or `~<bits>:<seed>`: 32 bits at a time from the lowest up, each the upper half of the next state
/// s · 6364136223846793005 + 1442695040888963407 (mod 2^64), cut to the length, with the first and last bit set.
fn integer(text: &str) -> Result<BigInt, &'static str> {
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let Some(made) = digits.strip_prefix('~') else {
        return BigInt::from_str_decimal(text).map_err(|_| "bad integer");
    };
    let (bits, seed) = made.split_once(':').ok_or("bad integer")?;
    let bits: usize = bits.parse().map_err(|_| "bad integer")?;
    let mut state = number(seed)?;
    if bits == 0 || bits > 1 << 20 {
        return Err("bad integer");
    }
    let mut bytes = Vec::new();
    for _ in 0..bits.div_ceil(32) {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        bytes.extend_from_slice(&state.to_le_bytes()[4..]);
    }
    bytes.truncate(bits.div_ceil(8));
    let top = (bits - 1) % 8;
    if let Some(last) = bytes.last_mut() {
        *last = *last & ((1 << top) - 1) | 1 << top;
    }
    bytes[0] |= 1;
    Ok(BigInt::from_le_bytes(negative, &bytes))
}

/// An integer in decimal up to 256 bits, longer ones as the FNV-1a hash of their bytes and their length.
fn written(x: &BigInt) -> String {
    let bits = x.bit_len();
    if bits <= 256 {
        return x.to_string();
    }
    let (negative, bytes) = x.to_le_bytes();
    let used = usize::try_from(bits.div_ceil(8)).expect("fits in memory");
    let hash = bytes[..used].iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    });
    format!("{}#{hash:016x}:{bits}", if negative { "-" } else { "" })
}

fn dyadic(text: &str) -> Result<Dyadic, &'static str> {
    let (mant, exp) = text.split_once('@').ok_or("bad number")?;
    let exp = exp.parse().map_err(|_| "bad exponent")?;
    Dyadic::new(integer(mant)?, exp, &mut Unmetered).map_err(|_| "number out of range")
}

fn shown(x: &Dyadic) -> String {
    format!("{}@{}", written(x.mantissa()), x.exponent())
}

/// Runs one operation on a counting meter; its answer, or the refusal's name.
fn metered(run: impl FnOnce(&mut Counting) -> Result<String, Refusal>) -> String {
    let mut meter = Counting::default();
    let answer = match run(&mut meter) {
        Ok(answer) => answer,
        Err(Refusal::Range) => "range".to_owned(),
        Err(Refusal::ZeroDivisor) => "zero divisor".to_owned(),
        Err(Refusal::Work | Refusal::Memory) => "refused by a counting meter".to_owned(),
    };
    format!("{answer}\t{}\t{}", meter.work, meter.words)
}

fn dyadic_case(op: &str, args: &[&str]) -> Result<String, &'static str> {
    let two = || match args {
        [a, b] => Ok((*a, *b)),
        _ => Err("two arguments expected"),
    };
    let word = |text: &str| text.parse::<i64>().map_err(|_| "bad machine integer");
    Ok(match op {
        "new" => {
            let (mant, exp) = (integer(two()?.0)?, word(two()?.1)?);
            metered(|m| Dyadic::new(mant, exp, m).map(|x| shown(&x)))
        }
        "add" | "sub" | "mid" | "mul" | "cmp" | "eq" => {
            let (a, b) = (dyadic(two()?.0)?, dyadic(two()?.1)?);
            match op {
                "add" => metered(|m| a.add(&b, m).map(|x| shown(&x))),
                "sub" => metered(|m| a.sub(&b, m).map(|x| shown(&x))),
                "mid" => metered(|m| a.midpoint(&b, m).map(|x| shown(&x))),
                "mul" => metered(|m| a.mul(&b, m).map(|x| shown(&x))),
                "eq" => plain(if a == b { "yes" } else { "no" }),
                _ => metered(|m| a.compare(&b, m).map(|answer| order(answer).to_owned())),
            }
        }
        "muli" | "mul2" => {
            let (a, k) = (dyadic(two()?.0)?, word(two()?.1)?);
            metered(|m| {
                if op == "muli" {
                    a.mul_int(k, m)
                } else {
                    a.mul_pow2(k, m)
                }
                .map(|x| shown(&x))
            })
        }
        "ratio" => {
            let (n, d) = (integer(two()?.0)?, integer(two()?.1)?);
            metered(|m| Dyadic::from_ratio(&n, &d, m).map(|x| x.map_or_else(|| "none".to_owned(), |x| shown(&x))))
        }
        "frac" => {
            let a = dyadic(one(args)?)?;
            metered(|m| a.to_ratio(m).map(|(n, d)| format!("{}/{}", written(&n), written(&d))))
        }
        "log" => {
            let log = dyadic(one(args)?)?.floor_log2_abs();
            plain(log.map_or_else(|| "none".to_owned(), |k| k.to_string()))
        }
        _ => return Err("unknown operation"),
    })
}

fn price(args: &[&str]) -> Result<String, &'static str> {
    let cost = match args {
        ["pass", bits] => cost::one_pass(number(bits)?),
        ["sum", bits] => cost::sum(number(bits)?),
        ["product", a, b] => cost::product(number(a)?, number(b)?),
        ["division", a, b] => cost::exact_division(number(a)?, number(b)?),
        _ => return Err("unknown figure"),
    };
    Ok(plain(format!("{}:{}", cost.work, cost.words)))
}

fn order(order: Ordering) -> &'static str {
    match order {
        Ordering::Less => "less",
        Ordering::Equal => "equal",
        Ordering::Greater => "greater",
    }
}

/// Zero, odd, the sign, the length, the trailing zeros, equality, the order, a copy, the shift as an integer, both
/// shifts, the negative, the sum, the difference, the product, and the quotient and remainder.
fn facts(args: &[&str]) -> Result<String, &'static str> {
    let [x, y, k] = args else {
        return Err("three arguments expected");
    };
    let (x, y, k) = (integer(x)?, integer(y)?, number(k)?);
    let yes = |answer: bool| if answer { "yes" } else { "no" };
    let machine = i64::try_from(k).map_err(|_| "bad shift")?;
    let answers = [
        x.clone(),
        BigInt::from(machine),
        x.shl(k),
        x.shr_floor(k),
        -&x,
        &x + &y,
        &x - &y,
        &x * &y,
    ];
    let division = x.checked_div_rem_trunc(&y).map_or_else(
        || "none".to_owned(),
        |(q, r)| format!("{} {}", written(&q), written(&r)),
    );
    Ok(plain(format!(
        "{} {} {} {} {} {} {} {} {division}",
        yes(x.is_zero()),
        yes(x.is_odd()),
        x.signum(),
        x.bit_len(),
        x.trailing_zeros()
            .map_or_else(|| "none".to_owned(), |zeros| zeros.to_string()),
        yes(x == y),
        order(x.cmp(&y)),
        answers.map(|z| written(&z)).join(" "),
    )))
}

fn amount(text: &str) -> Result<Cost, &'static str> {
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
        answers.push(match meter.charge(amount(text)?) {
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
    let start = amount(first)?;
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
