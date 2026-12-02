//! Schoolbook multiplication and squaring (step 1; the fast tiers come in step 2).

use alloc::vec;
use alloc::vec::Vec;

use super::trim;
use crate::limb::{Limb, mul_add2};

/// `acc[0..] += a · m`, returning the carry digit out of `acc[a.len()]`'s position. `acc.len() ≥ a.len()`.
#[inline]
pub fn mul_limb_add_in_place(acc: &mut [Limb], a: &[Limb], m: Limb) -> Limb {
    let mut carry = 0;
    for i in 0..a.len() {
        let (lo, hi) = mul_add2(a[i], m, acc[i], carry);
        acc[i] = lo;
        carry = hi;
    }
    carry
}

/// `a · m` for a single digit.
pub fn mul_limb(a: &[Limb], m: Limb) -> Vec<Limb> {
    if m == 0 || a.is_empty() {
        return Vec::new();
    }
    let mut out = vec![0; a.len() + 1];
    let carry = mul_limb_add_in_place(&mut out[..a.len()], a, m);
    out[a.len()] = carry;
    trim(&mut out);
    out
}

/// `a · b` by the schoolbook method.
pub fn mul(a: &[Limb], b: &[Limb]) -> Vec<Limb> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    if core::ptr::eq(a, b) {
        return square(a);
    }
    let (long, short) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let mut out = vec![0; long.len() + short.len()];
    for (j, &m) in short.iter().enumerate() {
        if m == 0 {
            continue;
        }
        let carry = mul_limb_add_in_place(&mut out[j..j + long.len()], long, m);
        out[j + long.len()] = carry;
    }
    trim(&mut out);
    out
}

/// `a²`: each cross product once, doubled, plus the diagonal squares.
pub fn square(a: &[Limb]) -> Vec<Limb> {
    let n = a.len();
    if n == 0 {
        return Vec::new();
    }
    let mut out = vec![0; 2 * n];
    // Cross products a[i]·a[j] for i < j.
    for i in 0..n {
        if a[i] == 0 {
            continue;
        }
        let rest = &a[i + 1..];
        if rest.is_empty() {
            continue;
        }
        let carry = mul_limb_add_in_place(&mut out[2 * i + 1..2 * i + 1 + rest.len()], rest, a[i]);
        out[i + n] = carry;
    }
    // Double them.
    let mut top = 0;
    for d in out.iter_mut() {
        let next = *d >> (crate::limb::LIMB_BITS - 1);
        *d = (*d << 1) | top;
        top = next;
    }
    debug_assert_eq!(top, 0);
    // Add the squares on the diagonal.
    let mut carry = 0;
    for i in 0..n {
        let (lo, hi) = mul_add2(a[i], a[i], out[2 * i], carry);
        out[2 * i] = lo;
        let (s, c) = out[2 * i + 1].overflowing_add(hi);
        out[2 * i + 1] = s;
        carry = Limb::from(c);
    }
    debug_assert_eq!(carry, 0);
    trim(&mut out);
    out
}
