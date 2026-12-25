// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Raw WebAssembly exports used only to check `rezanova-bigint` against JavaScript's BigInt
//! (`tools/bigint-wasm-check.mjs`). Our own thin interface, no binding generator (user decision, 2026-12-02).
//!
//! Wire format, both directions: a sequence of values, each `[tag: u8][length: u32 LE][bytes]`, with tags
//! `0` integer (a sign byte, 0 or 1, then the little-endian magnitude), `1` u64 (8 bytes LE), `2` UTF-8 text and
//! `3` f64 (its 8 IEEE bytes LE). Comparison results are 0 (less), 1 (equal) or 2 (greater). `run` returns 0 with results, 1 when the operation has no result (`None`),
//! 2 for malformed input and 3 for an unknown operation.

mod fixed;
mod standard;

use rezanova_bigint::{BigInt, EuclidStop, MontScratch, MontgomeryCtx, Residue, Round, tiers};
use std::cell::RefCell;

/// One value on the wire.
#[derive(Clone, Debug, PartialEq)]
pub enum Arg {
    /// An integer.
    Int(BigInt),
    /// A word.
    U64(u64),
    /// Text.
    Text(String),
    /// A double.
    F64(f64),
}

/// Why an operation produced no results.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// The operation is undefined for these inputs (`None`).
    NoResult = 1,
    /// The input could not be decoded or had the wrong shape.
    BadInput = 2,
    /// No operation has this code.
    UnknownOp = 3,
}

/// Decodes a wire buffer.
pub fn decode(mut bytes: &[u8]) -> Option<Vec<Arg>> {
    let mut out = Vec::new();
    while !bytes.is_empty() {
        let tag = bytes[0];
        let len = u32::from_le_bytes(bytes.get(1..5)?.try_into().ok()?) as usize;
        let body = bytes.get(5..5 + len)?;
        out.push(match tag {
            0 => Arg::Int(BigInt::from_le_bytes(*body.first()? == 1, &body[1..])),
            1 => Arg::U64(u64::from_le_bytes(body.try_into().ok()?)),
            2 => Arg::Text(String::from_utf8(body.to_vec()).ok()?),
            3 => Arg::F64(f64::from_le_bytes(body.try_into().ok()?)),
            _ => return None,
        });
        bytes = &bytes[5 + len..];
    }
    Some(out)
}

/// Encodes values for the wire.
pub fn encode(values: &[Arg]) -> Vec<u8> {
    let mut out = Vec::new();
    for v in values {
        let (tag, body) = match v {
            Arg::Int(x) => {
                let (neg, mag) = x.to_le_bytes();
                let mut b = vec![u8::from(neg)];
                b.extend_from_slice(&mag);
                (0u8, b)
            }
            Arg::U64(x) => (1, x.to_le_bytes().to_vec()),
            Arg::Text(s) => (2, s.as_bytes().to_vec()),
            Arg::F64(x) => (3, x.to_le_bytes().to_vec()),
        };
        out.push(tag);
        out.extend_from_slice(&(body.len() as u32).to_le_bytes());
        out.extend_from_slice(&body);
    }
    out
}

fn ints(v: Vec<BigInt>) -> Vec<Arg> {
    v.into_iter().map(Arg::Int).collect()
}

/// The tier with wire code `code` from `all`.
fn direction(code: u64) -> Result<Round, Status> {
    [Round::Down, Round::Up, Round::TowardZero, Round::Nearest]
        .get(usize::try_from(code).map_err(|_| Status::BadInput)?)
        .copied()
        .ok_or(Status::BadInput)
}

fn stop(s: EuclidStop) -> Vec<Arg> {
    ints(vec![s.r_prev, s.r, s.s, s.t])
}

fn pick<T>(all: &[T], code: u64) -> Result<&T, Status> {
    usize::try_from(code)
        .ok()
        .and_then(|i| all.get(i))
        .ok_or(Status::BadInput)
}

/// Runs one operation on decoded arguments.
pub fn dispatch(op: u32, args: &[Arg]) -> Result<Vec<Arg>, Status> {
    use Arg::{F64, Int, Text, U64};
    let none = || Status::NoResult;
    let pair = |o: Option<(BigInt, BigInt)>| o.map(|(q, r)| ints(vec![q, r])).ok_or(Status::NoResult);
    Ok(match (op, args) {
        (1, [Int(a), Int(b)]) => ints(vec![a + b]),
        (2, [Int(a), Int(b)]) => ints(vec![a - b]),
        (3, [Int(a), Int(b)]) => ints(vec![a * b]),
        (4, [Int(a), Int(b)]) => return pair(a.checked_div_rem_trunc(b)),
        (5, [Int(a), Int(b)]) => return pair(a.checked_div_rem_floor(b)),
        (6, [Int(a), Int(b)]) => return pair(a.checked_div_rem_euclid(b)),
        (7, [Int(a), Int(b)]) => ints(vec![a.gcd(b)]),
        (8, [Int(a), Int(b)]) => {
            let (g, s, t) = a.ext_gcd(b);
            ints(vec![g, s, t])
        }
        (9, [Int(a), Int(m)]) => ints(vec![a.mod_inverse(m).ok_or_else(none)?]),
        (10, [Int(a), U64(e)]) => ints(vec![a.pow(*e)]),
        (11, [Int(a)]) => ints(vec![a.isqrt().ok_or_else(none)?]),
        (12, [Int(a), U64(k)]) => ints(vec![a.nth_root(*k).ok_or_else(none)?]),
        (13, [Int(a)]) => {
            let (r, e) = a.perfect_power().ok_or_else(none)?;
            vec![Int(r), U64(e)]
        }
        (14, [Int(a), Int(e), Int(m)]) => ints(vec![a.mod_pow(e, m).ok_or_else(none)?]),
        (15, [Int(a)]) => vec![Text(a.to_string())],
        (16, [Text(s)]) => ints(vec![s.parse::<BigInt>().map_err(|_| Status::NoResult)?]),
        (17, [Int(a)]) => vec![F64(a.to_f64())],
        (18, [F64(x)]) => ints(vec![BigInt::from_f64(*x).ok_or_else(none)?]),
        (19, [Int(a), U64(k)]) => ints(vec![a.shl(*k)]),
        (20, [Int(a), U64(k)]) => ints(vec![a.shr_floor(*k)]),
        (21, [Int(a), Int(b)]) => vec![U64(match a.cmp(b) {
            std::cmp::Ordering::Less => 0,
            std::cmp::Ordering::Equal => 1,
            std::cmp::Ordering::Greater => 2,
        })],
        (22, [Int(a)]) => vec![U64(a.bit_len())],
        (23, [Int(a), U64(m)]) => vec![U64(a.rem_euclid_u64(*m).ok_or_else(none)?)],
        (24, [Int(a), Int(b)]) => ints(vec![a.div_exact(b).ok_or_else(none)?]),
        (25, [Int(a)]) => ints(vec![a.square()]),
        (26, [Int(a), Int(b), Int(m)]) => ints(vec![MontgomeryCtx::new(m).ok_or_else(none)?.mod_mul(a, b)]),
        (27, []) => vec![U64(u64::from(rezanova_bigint::DIGIT_BITS))],
        // A product or square with a chosen tier at the top (W0A-3): checks every tier against BigInt.
        (28, [U64(t), Int(a), Int(b)]) => {
            let tier = tiers::from_code(u32::try_from(*t).map_err(|_| Status::BadInput)?).ok_or(Status::BadInput)?;
            ints(vec![tiers::mul_with(tier, a, b).ok_or_else(none)?])
        }
        (29, [U64(t), Int(a)]) => {
            let tier = tiers::from_code(u32::try_from(*t).map_err(|_| Status::BadInput)?).ok_or(Status::BadInput)?;
            ints(vec![tiers::sqr_with(tier, a).ok_or_else(none)?])
        }
        (30, []) => tiers::THRESHOLDS.iter().map(|(_, v)| U64(*v as u64)).collect(),
        // Division, GCD and decimal conversion with a chosen tier at the top (W0A-3 part 2b).
        (31, [U64(t), Int(a), Int(b)]) => return pair(tiers::div_with(*pick(&tiers::DIV_ALL, *t)?, a, b)),
        (32, [U64(t), Int(a), Int(b)]) => ints(vec![tiers::gcd_with(*pick(&tiers::GCD_ALL, *t)?, a, b)]),
        (33, [U64(t), Int(a), Int(b)]) => {
            let (g, s, t) = tiers::ext_gcd_with(*pick(&tiers::GCD_ALL, *t)?, a, b);
            ints(vec![g, s, t])
        }
        (34, [U64(t), Int(a)]) => vec![Text(tiers::to_decimal_with(*pick(&tiers::CONV_ALL, *t)?, a))],
        (35, [U64(t), Text(s)]) => ints(vec![
            tiers::from_decimal_with(*pick(&tiers::CONV_ALL, *t)?, s).map_err(|_| Status::NoResult)?,
        ]),
        // Which build this is (1 for the SIMD WebAssembly build, W0A-3 part 2c) and how many multiplication tiers it
        // names (codes 0 to n − 1; the SIMD build's transform, the last code, is refused elsewhere).
        (36, []) => vec![U64(u64::from(tiers::SIMD_BUILD)), U64(tiers::ALL.len() as u64)],
        // Directed rounding and the early-stopping extended GCD (W0A-9 BIGINT4). Directions: 0 Down, 1 Up,
        // 2 TowardZero, 3 Nearest.
        (37, [Int(a), U64(k), U64(d)]) => {
            let (q, inexact) = a.shr_round(*k, direction(*d)?);
            vec![Int(q), U64(u64::from(inexact))]
        }
        (38, [Int(m), Int(e), U64(sticky), U64(d)]) => {
            let e = e.to_i64().ok_or(Status::BadInput)?;
            vec![F64(m
                .to_f64_scaled(e, *sticky != 0, direction(*d)?)
                .ok_or_else(none)?)]
        }
        (39, [Int(a), Int(b), Int(bound)]) => stop(a.ext_gcd_until(b, bound).ok_or_else(none)?),
        (40, [U64(t), Int(a), Int(b), Int(bound)]) => {
            stop(tiers::ext_gcd_until_with(*pick(&tiers::GCD_ALL, *t)?, a, b, bound).ok_or_else(none)?)
        }
        // Numbers of a fixed size (BIGINT8); sizes in words.
        (41, [U64(wa), U64(wb), U64(shift), Int(acc), Int(a), Int(b)]) => {
            return fixed::run_sums((*wa, *wb), *shift, acc, a, b);
        }
        (42, [U64(words), U64(shift), Int(a), Int(b)]) => return fixed::run_single(*words, *shift, a, b),
        (55, [U64(words), Int(a)]) => return fixed::run_abs(*words, a),
        // Residues modulo an odd m (BIGINT11 part A): every operation, then out of the form.
        (56, [Int(m), Int(a), Int(b), Int(k), Int(e)]) => return residues(m, a, b, k, e),
        (57, [Int(a), Int(b)]) => {
            let (q, order) = a.checked_div_trunc_cmp(b).ok_or_else(none)?;
            ints(vec![q, BigInt::from(order as i8)])
        }
        // The standard functions (BIGINT9 part B).
        (43..=54, _) => return standard::run(op, args),
        (1..=42 | 55..=57, _) => return Err(Status::BadInput),
        _ => return Err(Status::UnknownOp),
    })
}

/// Operation 56: `a` and `b` in the form modulo `m`, through every operation; `k` is a word, `e` an exponent.
fn residues(m: &BigInt, a: &BigInt, b: &BigInt, k: &BigInt, e: &BigInt) -> Result<Vec<Arg>, Status> {
    let ctx = MontgomeryCtx::new(m).ok_or(Status::NoResult)?;
    let k = k.to_i64().ok_or(Status::BadInput)?;
    let s = &mut MontScratch::default();
    let (x, y) = (ctx.enter(a), ctx.enter(b));
    let mut out = ctx.minus_one();
    let mut each = |f: &dyn Fn(&mut Residue, &mut MontScratch)| {
        f(&mut out, s);
        Arg::Int(ctx.leave(&out))
    };
    let mut results = vec![
        each(&|o, _| o.clone_from(&x)),
        each(&|o, s| ctx.mul_into(o, &x, &y, s)),
        each(&|o, s| ctx.square_into(o, &x, s)),
        each(&|o, _| ctx.add_into(o, &x, &y)),
        each(&|o, _| ctx.sub_into(o, &x, &y)),
        each(&|o, _| ctx.neg_into(o, &x)),
        each(&|o, _| ctx.double_into(o, &x)),
        each(&|o, _| ctx.halve_into(o, &x)),
        each(&|o, s| ctx.mul_small_into(o, &x, k, s)),
        // A negative exponent leaves the result as it was: here −1.
        each(&|o, s| {
            o.clone_from(&ctx.minus_one());
            ctx.pow_into(o, &x, e, s);
        }),
    ];
    results.push(match ctx.pow2(e) {
        Some(p) => Arg::Int(ctx.leave(&p)),
        None => Arg::Text("negative".into()),
    });
    results.push(match ctx.invert(&x) {
        Ok(i) => Arg::Int(ctx.leave(&i)),
        Err(g) => Arg::Text(alloc_text(&g)),
    });
    results.push(Arg::U64(
        u64::from(ctx.is_zero(&x))
            | u64::from(ctx.is_one(&x)) << 1
            | u64::from(ctx.is_minus_one(&x)) << 2
            | u64::from(x == y) << 3,
    ));
    results.push(Arg::Int(ctx.mod_mul(a, b)));
    Ok(results)
}

fn alloc_text(g: &BigInt) -> String {
    format!("gcd {g}")
}

thread_local! {
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Reserves `len` bytes in WebAssembly memory for the caller to fill.
#[unsafe(no_mangle)]
pub extern "C" fn rb_alloc(len: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(len.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// Releases a buffer from [`rb_alloc`].
///
/// # Safety
/// `ptr` and `len` must come from one earlier `rb_alloc(len)` call, released once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rb_free(ptr: *mut u8, len: usize) {
    // SAFETY: per the contract above, the allocation was made by `rb_alloc` with this capacity.
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len.max(1)) });
}

/// Runs operation `op` on the wire-encoded input at `ptr..ptr+len`; results are read with [`rb_out_ptr`] and
/// [`rb_out_len`].
///
/// # Safety
/// `ptr..ptr+len` must be readable memory filled by the caller.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rb_run(op: u32, ptr: *const u8, len: usize) -> u32 {
    // SAFETY: per the contract above, the caller provides `len` readable bytes.
    let input = unsafe { std::slice::from_raw_parts(ptr, len) };
    let (status, bytes) = match decode(input) {
        None => (Status::BadInput as u32, Vec::new()),
        Some(args) => match dispatch(op, &args) {
            Ok(values) => (0, encode(&values)),
            Err(s) => (s as u32, Vec::new()),
        },
    };
    OUT.with(|o| *o.borrow_mut() = bytes);
    status
}

/// Where the last results start.
#[unsafe(no_mangle)]
pub extern "C" fn rb_out_ptr() -> *const u8 {
    OUT.with(|o| o.borrow().as_ptr())
}

/// How many bytes the last results take.
#[unsafe(no_mangle)]
pub extern "C" fn rb_out_len() -> usize {
    OUT.with(|o| o.borrow().len())
}

/// A tier timing case (W0A-3): kind 0 multiplies and 1 squares (tier codes as `tiers::ALL`), 2 divides
/// (`tiers::DIV_ALL`), 3 and 4 take the GCD and the extended GCD (`tiers::GCD_ALL`), 5 writes and 6 reads decimal
/// text (`tiers::CONV_ALL`), 7 and 8 multiply and square by a transform variant (`tiers::TRANSFORM_ALL`, W0A-7
/// BIGINT3), 9 adds up products of numbers of `a_digits` 64-bit words with `BigInt` (code 0) or `Fixed` (code 1,
/// BIGINT8). Operand lengths are otherwise in digits of this build (the dividend and the divisor for kind 2),
/// except kind 6, which reads text of `a_digits` chunks (one digit's worth of decimal digits each: 19 for 64-bit
/// digits, 9 for 32-bit), so its crossover is in the unit `CONV_DC_IN` counts.
pub struct TierCase {
    kind: u32,
    code: usize,
    a: BigInt,
    b: BigInt,
    text: String,
    sums: Option<fixed::Sums>,
}

/// A positive integer of exactly `digits` digits of this build, from a fixed xorshift stream.
pub fn operand(digits: usize, seed: u64) -> BigInt {
    let bytes_len = digits * rezanova_bigint::DIGIT_BITS as usize / 8;
    let mut state = seed | 1;
    let mut bytes = Vec::with_capacity(bytes_len);
    for _ in 0..bytes_len {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        bytes.push((state >> 56) as u8);
    }
    if let Some(top) = bytes.last_mut() {
        *top |= 0x80;
    }
    BigInt::from_le_bytes(false, &bytes)
}

/// `len` decimal digits (the first nonzero) from a fixed xorshift stream.
fn decimal_text(len: usize, seed: u64) -> String {
    let mut state = (0x2545_f491 ^ seed) | 1;
    (0..len)
        .map(|i| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let d = (state >> 32) % if i == 0 { 9 } else { 10 };
            char::from(b'0' + d as u8 + u8::from(i == 0))
        })
        .collect()
}

impl TierCase {
    /// The case, or `None` for an unknown kind or tier.
    pub fn new(kind: u32, code: u32, a_digits: u32, b_digits: u32) -> Option<TierCase> {
        let tiers = match kind {
            0 | 1 => tiers::ALL.len(),
            2 => tiers::DIV_ALL.len(),
            3 | 4 => tiers::GCD_ALL.len(),
            5 | 6 => tiers::CONV_ALL.len(),
            7 | 8 => tiers::TRANSFORM_ALL.len(),
            9 => 2,
            _ => return None,
        };
        let code = code as usize;
        if code >= tiers {
            return None;
        }
        let sums = if kind == 9 {
            Some(fixed::Sums::new(a_digits)?)
        } else {
            None
        };
        let a = operand(a_digits as usize, 0x9e37_79b9 ^ u64::from(a_digits));
        let b = operand(b_digits as usize, 0x7f4a_7c15 ^ u64::from(b_digits));
        let chunk = if rezanova_bigint::DIGIT_BITS == 64 { 19 } else { 9 };
        let text = if kind == 6 {
            decimal_text(a_digits as usize * chunk, u64::from(a_digits))
        } else {
            String::new()
        };
        Some(TierCase {
            kind,
            code,
            a,
            b,
            text,
            sums,
        })
    }

    /// Runs the case once: a checksum of the result, or `None` when the tier cannot take this shape.
    pub fn run(&self) -> Option<u64> {
        let (a, b, c) = (&self.a, &self.b, self.code);
        Some(match self.kind {
            0 => tiers::mul_with(tiers::ALL[c], a, b)?.bit_len(),
            1 => tiers::sqr_with(tiers::ALL[c], a)?.bit_len(),
            2 => {
                let (q, r) = tiers::div_with(tiers::DIV_ALL[c], a, b)?;
                q.bit_len() ^ r.bit_len()
            }
            3 => tiers::gcd_with(tiers::GCD_ALL[c], a, b).bit_len(),
            4 => {
                let (g, s, t) = tiers::ext_gcd_with(tiers::GCD_ALL[c], a, b);
                g.bit_len() ^ s.bit_len() ^ t.bit_len()
            }
            5 => tiers::to_decimal_with(tiers::CONV_ALL[c], a).len() as u64,
            6 => tiers::from_decimal_with(tiers::CONV_ALL[c], &self.text).ok()?.bit_len(),
            7 => tiers::transform_with(c, a, Some(b))?.bit_len(),
            9 => {
                let sums = self.sums.as_ref()?;
                if c == 0 { sums.with_bigint() } else { sums.with_fixed() }.bit_len()
            }
            _ => tiers::transform_with(c, a, None)?.bit_len(),
        })
    }
}

thread_local! {
    static TIER: RefCell<Option<TierCase>> = const { RefCell::new(None) };
}

/// Prepares a tier timing case ([`TierCase`]): 0 ready, 1 the tier cannot take this shape, 2 unknown tier or kind.
#[unsafe(no_mangle)]
pub extern "C" fn rb_tier_prepare(kind: u32, tier: u32, a_digits: u32, b_digits: u32) -> u32 {
    let Some(case) = TierCase::new(kind, tier, a_digits, b_digits) else {
        return 2;
    };
    let ok = case.run().is_some();
    TIER.with(|t| *t.borrow_mut() = ok.then_some(case));
    if ok { 0 } else { 1 }
}

/// Runs the prepared tier case `reps` times; returns a checksum (0 when nothing is prepared).
#[unsafe(no_mangle)]
pub extern "C" fn rb_tier_run(reps: u32) -> u32 {
    TIER.with(|t| {
        let t = t.borrow();
        let Some(c) = t.as_ref() else { return 0 };
        let mut sum = 0u64;
        for _ in 0..reps {
            sum = sum.wrapping_add(c.run().unwrap_or(0));
        }
        sum as u32
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_round_trip() {
        let values = vec![
            Arg::Int(BigInt::from(-12345)),
            Arg::Int(BigInt::ONE.shl(200)),
            Arg::U64(u64::MAX),
            Arg::Text("12".into()),
            Arg::F64(-0.5),
        ];
        assert_eq!(decode(&encode(&values)), Some(values));
        assert_eq!(decode(&[9, 0, 0, 0, 0]), None);
        assert_eq!(decode(&[1, 3, 0, 0, 0, 1, 2, 3]), None);
    }

    #[test]
    fn dispatch_shapes() {
        let i = |v: i64| Arg::Int(BigInt::from(v));
        assert_eq!(dispatch(1, &[i(2), i(3)]), Ok(vec![i(5)]));
        assert_eq!(dispatch(4, &[i(7), i(0)]), Err(Status::NoResult));
        assert_eq!(dispatch(1, &[i(2)]), Err(Status::BadInput));
        assert_eq!(dispatch(99, &[]), Err(Status::UnknownOp));
        assert_eq!(
            dispatch(37, &[i(-5), Arg::U64(1), Arg::U64(0)]),
            Ok(vec![i(-3), Arg::U64(1)])
        );
        assert_eq!(dispatch(37, &[i(5), Arg::U64(1), Arg::U64(4)]), Err(Status::BadInput));
        assert_eq!(
            dispatch(38, &[i(0), i(0), Arg::U64(1), Arg::U64(0)]),
            Err(Status::NoResult)
        );
        assert_eq!(
            dispatch(39, &[i(240), i(46), i(10)]),
            Ok(vec![i(10), i(6), i(-4), i(21)])
        );
        assert_eq!(dispatch(39, &[i(240), i(46), i(0)]), Err(Status::NoResult));
        assert_eq!(dispatch(21, &[i(1), i(2)]), Ok(vec![Arg::U64(0)]));
        assert_eq!(dispatch(21, &[i(2), i(2)]), Ok(vec![Arg::U64(1)]));
        assert_eq!(dispatch(31, &[Arg::U64(1), i(17), i(5)]), Ok(vec![i(3), i(2)]));
        assert_eq!(dispatch(31, &[Arg::U64(9), i(17), i(5)]), Err(Status::BadInput));
        assert_eq!(
            dispatch(33, &[Arg::U64(2), i(240), i(46)]),
            Ok(vec![i(2), i(-9), i(47)])
        );
        assert_eq!(dispatch(34, &[Arg::U64(1), i(-120)]), Ok(vec![Arg::Text("120".into())]));
        assert_eq!(
            dispatch(35, &[Arg::U64(0), Arg::Text("x".into())]),
            Err(Status::NoResult)
        );
        assert_eq!(dispatch(36, &[]), Ok(vec![Arg::U64(0), Arg::U64(9)]));
        assert_eq!(dispatch(36, &[i(1)]), Err(Status::BadInput));
        let w = Arg::U64;
        assert_eq!(
            dispatch(41, &[w(1), w(1), w(1), i(100), i(7), i(9)]),
            Ok(vec![
                i(63),
                i(226),
                Arg::Int(BigInt::ONE.shl(192) - BigInt::from(26)),
                i(-26),
                i(114),
                i(86)
            ])
        );
        assert_eq!(
            dispatch(41, &[w(9), w(1), w(1), i(1), i(1), i(1)]),
            Err(Status::BadInput)
        );
        assert_eq!(dispatch(42, &[w(1), w(0), i(-1), i(0)]), Err(Status::BadInput));
    }

    #[test]
    fn every_timing_case_runs() {
        for (kind, tiers) in [(0, 9), (1, 9), (2, 3), (3, 3), (4, 3), (5, 2), (6, 2), (7, 4), (8, 4)] {
            for code in 0..tiers {
                let case = TierCase::new(kind, code, 40, 20).expect("a known case");
                if (2..=6).contains(&kind) || (kind >= 7 && code < 2) {
                    assert!(case.run().is_some(), "kind {kind} tier {code}");
                }
            }
            assert!(TierCase::new(kind, tiers, 40, 20).is_none());
        }
        for code in 0..2 {
            assert!(TierCase::new(9, code, 8, 8).expect("a known case").run().is_some());
        }
        assert!(TierCase::new(9, 0, 9, 9).is_none() && TierCase::new(9, 2, 8, 8).is_none());
    }
}
