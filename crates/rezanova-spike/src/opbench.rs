//! Big-integer operation loops for the spike's digit-size breakdown (`tools/spike1/op-bench.mjs`): the same
//! operation at fixed operand sizes, timed by the caller in WebAssembly, natively, and against JavaScript's BigInt
//! running the same loop. Operands come from a fixed xorshift stream; the checksum keeps the work observable.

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
}

impl Op {
    /// The operation with wire code 0, 1 or 2.
    pub fn from_code(code: u32) -> Option<Op> {
        match code {
            0 => Some(Op::Mul),
            1 => Some(Op::Div),
            2 => Some(Op::Gcd),
            3 => Some(Op::MulLong),
            _ => None,
        }
    }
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
pub fn operands(op: Op, bits: u64) -> (BigInt, BigInt) {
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
    (a, b)
}

/// Runs `op` on the operands `reps` times; returns a checksum of the results.
pub fn run(op: Op, a: &BigInt, b: &BigInt, reps: u32) -> u64 {
    let mut sum = 0u64;
    for _ in 0..reps {
        let r = match op {
            Op::Mul | Op::MulLong => a * b,
            Op::Div => a.div_rem_floor(b).0,
            Op::Gcd => a.gcd(b),
        };
        sum = sum.wrapping_add(r.bit_len());
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operands_have_the_requested_sizes() {
        for bits in [1, 31, 64, 65, 1000] {
            let (a, b) = operands(Op::Div, bits);
            assert_eq!((a.bit_len(), b.bit_len()), (2 * bits, bits));
        }
        let (a, b) = operands(Op::Mul, 256);
        assert_eq!(run(Op::Mul, &a, &b, 3), 3 * (&a * &b).bit_len());
    }
}
