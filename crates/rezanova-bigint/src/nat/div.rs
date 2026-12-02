//! Magnitude division: one-digit divisors with a precomputed reciprocal, and Knuth's Algorithm D (TAOCP vol. 2,
//! §4.3.1) for longer divisors, with each quotient digit estimated by the Möller–Granlund 3-by-2 division.

use alloc::vec;
use alloc::vec::Vec;

use super::{shift, trim};
use crate::limb::{LIMB_BITS, Limb, div_2by1, div_3by2, mul_add2, reciprocal_3by2, reciprocal_word, sub_borrow};

/// How many times Algorithm D had to add the divisor back (a quotient digit estimate one too large). Test builds
/// only: the pitfall tests prove the rare path really runs.
#[cfg(test)]
pub static ADD_BACKS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// How many times the top two digits of the running remainder equalled the divisor's (the q̂ = B − 1 branch).
#[cfg(test)]
pub static TOP_EQUAL: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// A one-digit divisor prepared for repeated division: normalized with its reciprocal.
#[derive(Clone, Copy, Debug)]
pub struct LimbDivisor {
    d: Limb,
    shift: u32,
    v: Limb,
}

impl LimbDivisor {
    /// `d` must be nonzero.
    pub fn new(d: Limb) -> Self {
        assert!(d != 0, "division by zero");
        let shift = d.leading_zeros();
        let dn = d << shift;
        LimbDivisor {
            d,
            shift,
            v: reciprocal_word(dn),
        }
    }

    /// `(⌊a/d⌋, a mod d)`.
    pub fn div_rem(&self, a: &[Limb]) -> (Vec<Limb>, Limb) {
        let mut q = vec![0; a.len()];
        let r = self.walk(a, Some(&mut q));
        trim(&mut q);
        (q, r)
    }

    /// `a mod d`.
    pub fn rem(&self, a: &[Limb]) -> Limb {
        self.walk(a, None)
    }

    /// Divides `a·2^shift` by the normalized `d·2^shift` from the top digit down; the shifted digits are formed on
    /// the fly, and the quotient is unchanged by the common shift.
    fn walk(&self, a: &[Limb], mut q: Option<&mut Vec<Limb>>) -> Limb {
        let s = self.shift;
        let dn = self.d << s;
        let n = a.len();
        if n == 0 {
            return 0;
        }
        // The extra top digit of a·2^s is below 2^s ≤ dn.
        let mut r: Limb = if s == 0 { 0 } else { a[n - 1] >> (LIMB_BITS - s) };
        for i in (0..n).rev() {
            let low = if s == 0 || i == 0 {
                0
            } else {
                a[i - 1] >> (LIMB_BITS - s)
            };
            let digit = (a[i] << s) | low;
            let (qi, ri) = div_2by1(r, digit, dn, self.v);
            if let Some(q) = q.as_deref_mut() {
                q[i] = qi;
            }
            r = ri;
        }
        r >> s
    }
}

/// `(⌊a/b⌋, a mod b)` for normalized `a` and nonzero normalized `b`.
pub fn div_rem(a: &[Limb], b: &[Limb]) -> (Vec<Limb>, Vec<Limb>) {
    assert!(!b.is_empty(), "division by zero");
    if super::cmp(a, b) == core::cmp::Ordering::Less {
        return (Vec::new(), a.to_vec());
    }
    if b.len() == 1 {
        let (q, r) = LimbDivisor::new(b[0]).div_rem(a);
        return (q, if r == 0 { Vec::new() } else { vec![r] });
    }
    knuth(a, b)
}

/// Algorithm D for `b.len() ≥ 2` and `a ≥ b`.
fn knuth(a: &[Limb], b: &[Limb]) -> (Vec<Limb>, Vec<Limb>) {
    let n = b.len();
    let s = b[n - 1].leading_zeros();
    let d = shift::shl_small_into(b, s, 0);
    let mut u = shift::shl_small_into(a, s, 1);
    let m = a.len() - n;
    let (d1, d0) = (d[n - 1], d[n - 2]);
    let v = reciprocal_3by2(d1, d0);
    let mut q = vec![0; m + 1];
    for j in (0..=m).rev() {
        // Window u[j .. j+n] (n+1 digits); its top n digits are below d.
        let (u2, u1, u0) = (u[j + n], u[j + n - 1], u[j + n - 2]);
        let mut qhat = if u2 == d1 && u1 == d0 {
            #[cfg(test)]
            TOP_EQUAL.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
            Limb::MAX
        } else {
            div_3by2(u2, u1, u0, d1, d0, v).0
        };
        // u[j..=j+n] −= qhat · d.
        let mut borrow = submul(&mut u[j..=j + n], &d, qhat);
        while borrow != 0 {
            #[cfg(test)]
            ADD_BACKS.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
            qhat = qhat.wrapping_sub(1);
            let carry = super::add::add_in_place(&mut u[j..=j + n], &d);
            // The add-back wraps the window past zero exactly once.
            borrow = borrow.wrapping_sub(carry);
        }
        q[j] = qhat;
    }
    trim(&mut q);
    // The remainder is u[0..n] shifted back.
    let mut r = shift::shr(&u[..n], u64::from(s));
    trim(&mut r);
    (q, r)
}

/// `w −= d · m` over `w.len() = d.len() + 1` digits; returns the borrow out of the top (0 when no wrap).
fn submul(w: &mut [Limb], d: &[Limb], m: Limb) -> Limb {
    let mut carry: Limb = 0;
    let mut borrow: Limb = 0;
    for i in 0..d.len() {
        let (lo, hi) = mul_add2(d[i], m, carry, 0);
        carry = hi;
        let (diff, b) = sub_borrow(w[i], lo, borrow);
        w[i] = diff;
        borrow = b;
    }
    let top = d.len();
    let (diff, b1) = sub_borrow(w[top], carry, borrow);
    w[top] = diff;
    b1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nat::{add, mul};

    #[test]
    fn crafted_add_back_runs() {
        // D = (d2, d1, d0) with d0 = B − 1 and d2 normalized; U = q̂·(d2·B + d1)·B. The 3-by-2 estimate from the
        // top digits is q̂, but U/D = q̂ − 1, so the divisor must be added back.
        let top: Limb = 1 << (LIMB_BITS - 1);
        let before = ADD_BACKS.load(core::sync::atomic::Ordering::Relaxed);
        for (d2, d1, qhat) in [
            (top, 0, 7),
            (top | 5, Limb::MAX, 1 << 20),
            (Limb::MAX, 123, Limb::MAX - 1),
        ] {
            let d = [Limb::MAX, d1, d2];
            let head = mul::mul_limb(&[d1, d2], qhat);
            let mut u = vec![0];
            u.extend_from_slice(&head);
            let (q, r) = div_rem(&u, &d);
            // q·d + r = u and r < d.
            let back = add::add(&mul::mul(&q, &d), &r);
            assert_eq!(back, u);
            assert_eq!(crate::nat::cmp(&r, &d), core::cmp::Ordering::Less);
            assert_eq!(q, vec![qhat - 1]);
        }
        let after = ADD_BACKS.load(core::sync::atomic::Ordering::Relaxed);
        assert!(after >= before + 3, "the add-back path did not run");
    }

    #[test]
    fn crafted_top_equal_branch_runs() {
        let top: Limb = 1 << (LIMB_BITS - 1);
        let before = TOP_EQUAL.load(core::sync::atomic::Ordering::Relaxed);
        // U's top two digits equal D's: U = d2·B³ + d1·B², D = d2·B² + d1·B + d0.
        for (d2, d1, d0) in [(top, 0, 1), (Limb::MAX, Limb::MAX, Limb::MAX), (top | 1, 7, 9)] {
            let d = [d0, d1, d2];
            let u = [0, 0, d1, d2];
            let (q, r) = div_rem(&u, &d);
            let back = add::add(&mul::mul(&q, &d), &r);
            assert_eq!(back, u.to_vec());
            assert_eq!(crate::nat::cmp(&r, &d), core::cmp::Ordering::Less);
        }
        let after = TOP_EQUAL.load(core::sync::atomic::Ordering::Relaxed);
        assert!(after >= before + 3, "the q̂ = B − 1 branch did not run");
    }
}
