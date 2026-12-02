//! Raw WebAssembly exports used only to check `rezanova-bigint` against JavaScript's BigInt
//! (`tools/bigint-wasm-check.mjs`). Our own thin interface, no binding generator (user decision, 2026-12-02).
//!
//! Wire format, both directions: a sequence of values, each `[tag: u8][length: u32 LE][bytes]`, with tags
//! `0` integer (a sign byte, 0 or 1, then the little-endian magnitude), `1` u64 (8 bytes LE), `2` UTF-8 text and
//! `3` f64 (its 8 IEEE bytes LE). Comparison results are 0 (less), 1 (equal) or 2 (greater). `run` returns 0 with results, 1 when the operation has no result (`None`),
//! 2 for malformed input and 3 for an unknown operation.

use rezanova_bigint::{BigInt, MontgomeryCtx, tiers};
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
        (1..=30, _) => return Err(Status::BadInput),
        _ => return Err(Status::UnknownOp),
    })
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

/// Operands for tier timing: kind 0 multiplies, 1 squares.
struct TierCase {
    kind: u32,
    tier: tiers::Tier,
    a: BigInt,
    b: BigInt,
}

thread_local! {
    static TIER: RefCell<Option<TierCase>> = const { RefCell::new(None) };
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

/// Prepares a tier timing case (`kind` 0 multiply, 1 square; lengths in digits of this build): 0 ready, 1 the tier
/// cannot take this shape, 2 unknown tier or kind.
#[unsafe(no_mangle)]
pub extern "C" fn rb_tier_prepare(kind: u32, tier: u32, a_digits: u32, b_digits: u32) -> u32 {
    let Some(tier) = tiers::from_code(tier) else { return 2 };
    if kind > 1 {
        return 2;
    }
    let a = operand(a_digits as usize, 0x9e37_79b9 ^ u64::from(a_digits));
    let b = operand(b_digits as usize, 0x7f4a_7c15 ^ u64::from(b_digits));
    let ok = if kind == 0 {
        tiers::mul_with(tier, &a, &b).is_some()
    } else {
        tiers::sqr_with(tier, &a).is_some()
    };
    TIER.with(|t| *t.borrow_mut() = ok.then_some(TierCase { kind, tier, a, b }));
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
            let r = if c.kind == 0 {
                tiers::mul_with(c.tier, &c.a, &c.b)
            } else {
                tiers::sqr_with(c.tier, &c.a)
            };
            sum = sum.wrapping_add(r.map_or(0, |v| v.bit_len()));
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
        assert_eq!(dispatch(21, &[i(1), i(2)]), Ok(vec![Arg::U64(0)]));
        assert_eq!(dispatch(21, &[i(2), i(2)]), Ok(vec![Arg::U64(1)]));
    }
}
