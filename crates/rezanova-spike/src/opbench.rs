// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Big-integer operation loops for the spike's digit-size breakdown (`tools/spike1/op-bench.mjs`): the same
//! operation (multiply, divide, GCD, long-by-short multiply, and from W0A-3 part 2b the extended GCD and decimal
//! conversion both ways) at fixed operand sizes, timed by the caller in WebAssembly, natively, and against
//! JavaScript's BigInt running the same loop. Operands come from a fixed xorshift stream; the checksum keeps the work
//! observable.

use rezanova_bigint::BigInt;

/// The measured operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    /// `a · b`, both `bits` long.
    Mul,
    /// `⌊a / b⌋` with `a` of `2·bits` and `b` of `bits`.
    Div,
    /// `gcd(a, b)`, both `bits` long.
    Gcd,
    /// `a · b` with `a` sixteen times as long as `b` (`bits`): the long-by-short shape of CAD's exact signs.
    MulLong,
    /// The extended GCD of `a` and `b`, both `bits` long (W0A-3 part 2b).
    ExtGcd,
    /// The decimal text of `a` (`bits` long).
    ToDecimal,
    /// The value of `a`'s decimal text.
    FromDecimal,
}

impl Op {
    /// The operation with wire code 0 to 6, in the order of the variants.
    pub fn from_code(code: u32) -> Option<Op> {
        match code {
            0 => Some(Op::Mul),
            1 => Some(Op::Div),
            2 => Some(Op::Gcd),
            3 => Some(Op::MulLong),
            4 => Some(Op::ExtGcd),
            5 => Some(Op::ToDecimal),
            6 => Some(Op::FromDecimal),
            _ => None,
        }
    }
}

/// The operands of one measured operation: two integers, and `a`'s decimal text for [`Op::FromDecimal`].
pub struct Operands {
    /// The first operand.
    pub a: BigInt,
    /// The second operand.
    pub b: BigInt,
    /// `a` in decimal, for reading back (empty for the other operations).
    pub text: String,
}

/// A `bits`-long positive integer (top bit set) from the xorshift state.
pub fn operand(state: &mut u64, bits: u64) -> BigInt {
    let mut v = BigInt::ONE;
    let mut have = 1;
    while have < bits {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        let take = (bits - have).min(32);
        v = &v.shl(take) + &BigInt::from(*state >> (64 - take));
        have += take;
    }
    v
}

/// Prepared operands for `reps` runs of `op` at `bits`.
pub fn operands(op: Op, bits: u64) -> Operands {
    let mut state = 0x9e37_79b9_7f4a_7c15u64 ^ bits;
    let a = operand(
        &mut state,
        match op {
            Op::Div => 2 * bits,
            Op::MulLong => 16 * bits,
            _ => bits,
        },
    );
    let b = operand(&mut state, bits);
    let text = if op == Op::FromDecimal {
        a.to_string()
    } else {
        String::new()
    };
    Operands { a, b, text }
}

/// Runs `op` on the operands `reps` times; returns a checksum of the results.
pub fn run(op: Op, o: &Operands, reps: u32) -> u64 {
    let (a, b) = (&o.a, &o.b);
    let mut sum = 0u64;
    for _ in 0..reps {
        let r = match op {
            Op::Mul | Op::MulLong => (a * b).bit_len(),
            Op::Div => a.div_rem_floor(b).0.bit_len(),
            Op::Gcd => a.gcd(b).bit_len(),
            Op::ExtGcd => a.ext_gcd(b).1.bit_len(),
            Op::ToDecimal => a.to_string().len() as u64,
            Op::FromDecimal => o.text.parse::<BigInt>().map_or(0, |v| v.bit_len()),
        };
        sum = sum.wrapping_add(r);
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operands_have_the_requested_sizes() {
        for bits in [1, 31, 64, 65, 1000] {
            let o = operands(Op::Div, bits);
            assert_eq!((o.a.bit_len(), o.b.bit_len()), (2 * bits, bits));
        }
        let o = operands(Op::Mul, 256);
        assert_eq!(run(Op::Mul, &o, 3), 3 * (&o.a * &o.b).bit_len());
        let o = operands(Op::FromDecimal, 1000);
        assert_eq!(o.text.parse::<BigInt>(), Ok(o.a.clone()));
        assert_eq!(run(Op::FromDecimal, &o, 2), 2000);
        assert!((0..7).all(|c| Op::from_code(c).is_some()) && Op::from_code(7).is_none());
    }
}
