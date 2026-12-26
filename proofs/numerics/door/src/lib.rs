// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! One function for each method of `rezanova-bigint` that our proofs are about. See `Cargo.toml`.

/// The work meters, which `rezanova-numerics` offers as its own. They do not depend on the digit size.
pub mod meters {
    use rezanova_bigint::cost::{Budget, Cost, Counting, Meter, Stop, Unmetered};

    pub fn unmetered(meter: &mut Unmetered, amount: Cost) -> Result<(), Stop> {
        meter.charge(amount)
    }
    pub fn counting(meter: &mut Counting, amount: Cost) -> Result<(), Stop> {
        meter.charge(amount)
    }
    pub fn budget(meter: &mut Budget, amount: Cost) -> Result<(), Stop> {
        meter.charge(amount)
    }
}

/// `BigInt`'s small functions (step B1), with either digit size.
pub mod integers {
    use core::cmp::Ordering;
    use rezanova_bigint::BigInt;

    pub fn zero() -> BigInt {
        BigInt::ZERO
    }
    pub fn one() -> BigInt {
        BigInt::ONE
    }
    pub fn from_i64(v: i64) -> BigInt {
        BigInt::from(v)
    }
    pub fn copy(a: &BigInt) -> BigInt {
        a.clone()
    }
    pub fn is_zero(a: &BigInt) -> bool {
        a.is_zero()
    }
    pub fn is_odd(a: &BigInt) -> bool {
        a.is_odd()
    }
    pub fn signum(a: &BigInt) -> i32 {
        a.signum()
    }
    pub fn top_bits(a: &BigInt) -> (u64, bool) {
        a.top_bits()
    }
    pub fn bit_len(a: &BigInt) -> u64 {
        a.bit_len()
    }
    pub fn trailing_zeros(a: &BigInt) -> Option<u64> {
        a.trailing_zeros()
    }
    pub fn equal(a: &BigInt, b: &BigInt) -> bool {
        a == b
    }
    pub fn compare(a: &BigInt, b: &BigInt) -> Ordering {
        a.cmp(b)
    }
    pub fn shl(a: &BigInt, k: u64) -> BigInt {
        a.shl(k)
    }
    pub fn shr_floor(a: &BigInt, k: u64) -> BigInt {
        a.shr_floor(k)
    }
    pub fn negative(a: &BigInt) -> BigInt {
        -a
    }
    pub fn sum(a: &BigInt, b: &BigInt) -> BigInt {
        a + b
    }
    pub fn difference(a: &BigInt, b: &BigInt) -> BigInt {
        a - b
    }
    pub fn quotient(a: &BigInt, b: &BigInt) -> Option<(BigInt, Ordering)> {
        a.checked_div_trunc_cmp(b)
    }
    pub fn quotient_and_remainder(a: &BigInt, b: &BigInt) -> Option<(BigInt, BigInt)> {
        a.checked_div_rem_trunc(b)
    }
}

/// `Fixed`, the memory of a long sum (gate N2). Its digits have 32 bits in every build.
pub mod windows {
    use rezanova_bigint::BigInt;
    use rezanova_bigint::fixed::Fixed;

    pub fn zero<const D: usize>() -> Fixed<D> {
        Fixed::ZERO
    }
    pub fn from_abs<const D: usize>(x: &BigInt) -> Option<Fixed<D>> {
        Fixed::from_abs(x)
    }
    pub fn set_mul<const D: usize, const A: usize, const B: usize>(x: &mut Fixed<D>, a: &Fixed<A>, b: &Fixed<B>) {
        x.set_mul(a, b)
    }
    pub fn shr<const D: usize>(x: &mut Fixed<D>, bits: u32) -> bool {
        x.shr(bits)
    }
    pub fn add_shl<const D: usize, const A: usize>(x: &mut Fixed<D>, a: &Fixed<A>, shift: u32) {
        x.add_shl(a, shift)
    }
    pub fn sub_shl<const D: usize, const A: usize>(x: &mut Fixed<D>, a: &Fixed<A>, shift: u32) {
        x.sub_shl(a, shift)
    }
    pub fn to_bigint_signed<const D: usize>(x: &Fixed<D>) -> BigInt {
        x.to_bigint_signed()
    }
}
