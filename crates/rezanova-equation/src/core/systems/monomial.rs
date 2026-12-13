//! W2e step 3 (spec §8.6 step 3): monomials packed in one 128-bit word, for the signature basis modulo primes
//! (`signature.rs`) and its exact rebuild (`cover.rs`).
//!
//! Variable v holds bits [v·b, v·b + b) with b = min(16, ⌊128/n⌋). The field's top bit is a guard, so an exponent is
//! below 2^(b−1). Then:
//! - a product is the sum of the words, valid when no guard bit is set;
//! - a | c exactly when ((c | G) − a) keeps every guard bit (no field borrows), and c/a is c − a;
//! - grevlex compares the degree, then the word in reverse: at the last variable where they differ, the smaller
//!   exponent is the larger monomial, and that variable sits in the higher field.
//!
//! Widths whose exponents do not fit are refused (`None`), and the caller keeps the route over ℚ.

use std::cmp::Ordering;

/// A packing of n variables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Packing {
    /// Variables.
    pub n: usize,
    /// Bits per variable, guard included.
    pub bits: u32,
    /// The guard bits.
    pub guards: u128,
}

impl Packing {
    /// The packing of `n` variables, or `None` when no field of at least 4 bits fits.
    pub fn new(n: usize) -> Option<Packing> {
        if n == 0 {
            return None;
        }
        let bits = (128 / n as u32).min(16);
        if bits < 4 {
            return None;
        }
        let mut guards = 0u128;
        for v in 0..n {
            guards |= 1u128 << (v as u32 * bits + bits - 1);
        }
        Some(Packing { n, bits, guards })
    }

    /// The largest exponent a field holds.
    pub fn max_exponent(&self) -> u64 {
        (1u64 << (self.bits - 1)) - 1
    }

    /// The monomial of an exponent vector, or `None` when an exponent does not fit.
    pub fn pack(&self, e: &[u64]) -> Option<Mono> {
        if e.len() != self.n {
            return None;
        }
        let mut w = 0u128;
        let mut d = 0u32;
        for (v, &x) in e.iter().enumerate() {
            if x > self.max_exponent() {
                return None;
            }
            w |= u128::from(x) << (v as u32 * self.bits);
            d += x as u32;
        }
        Some(Mono { d, w })
    }

    /// The exponent vector of a monomial.
    pub fn unpack(&self, m: Mono) -> Vec<u64> {
        let mask = (1u128 << self.bits) - 1;
        (0..self.n)
            .map(|v| ((m.w >> (v as u32 * self.bits)) & mask) as u64)
            .collect()
    }

    /// The exponent of variable `v`.
    pub fn exponent(&self, m: Mono, v: usize) -> u64 {
        ((m.w >> (v as u32 * self.bits)) & ((1u128 << self.bits) - 1)) as u64
    }

    /// The variable `v` alone.
    pub fn variable(&self, v: usize) -> Mono {
        Mono {
            d: 1,
            w: 1u128 << (v as u32 * self.bits),
        }
    }

    /// Whether `m` is a well-formed monomial of this packing (no guard bit, no bits above the last field, and its
    /// degree the sum of its fields). The trace a verifier follows is checked with it.
    pub fn valid(&self, m: Mono) -> bool {
        let used = self.n as u32 * self.bits;
        if m.w & self.guards != 0 || (used < 128 && m.w >> used != 0) {
            return false;
        }
        let d: u64 = (0..self.n).map(|v| self.exponent(m, v)).sum();
        d == u64::from(m.d)
    }

    /// a·b, or `None` when an exponent overflows its field.
    pub fn mul(&self, a: Mono, b: Mono) -> Option<Mono> {
        let w = a.w + b.w;
        (w & self.guards == 0).then_some(Mono { d: a.d + b.d, w })
    }

    /// Whether a divides b.
    pub fn divides(&self, a: Mono, b: Mono) -> bool {
        a.d <= b.d && ((b.w | self.guards) - a.w) & self.guards == self.guards
    }

    /// b/a, for a dividing b.
    pub fn quotient(&self, b: Mono, a: Mono) -> Mono {
        Mono {
            d: b.d - a.d,
            w: b.w - a.w,
        }
    }

    /// lcm(a, b).
    pub fn lcm(&self, a: Mono, b: Mono) -> Mono {
        let mask = (1u128 << self.bits) - 1;
        let mut w = 0u128;
        let mut d = 0u32;
        for v in 0..self.n {
            let s = v as u32 * self.bits;
            let x = ((a.w >> s) & mask).max((b.w >> s) & mask);
            w |= x << s;
            d += x as u32;
        }
        Mono { d, w }
    }

    /// Whether a and b share no variable.
    pub fn coprime(&self, a: Mono, b: Mono) -> bool {
        let mask = (1u128 << self.bits) - 1;
        (0..self.n).all(|v| {
            let s = v as u32 * self.bits;
            (a.w >> s) & mask == 0 || (b.w >> s) & mask == 0
        })
    }
}

/// A monomial: its degree and packed exponents. `Ord` is grevlex.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub struct Mono {
    /// Total degree.
    pub d: u32,
    /// Packed exponents.
    pub w: u128,
}

impl Mono {
    /// The monomial 1.
    pub const ONE: Mono = Mono { d: 0, w: 0 };
}

impl Ord for Mono {
    fn cmp(&self, other: &Self) -> Ordering {
        self.d.cmp(&other.d).then_with(|| other.w.cmp(&self.w))
    }
}

impl PartialOrd for Mono {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// A deterministic hasher for packed monomials (Fx-style multiply-rotate), so that hash maps behave the same in every
/// build and run.
#[derive(Default, Clone, Copy)]
pub struct MonoHasher(u64);

impl std::hash::Hasher for MonoHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut b = [0u8; 8];
            b[..chunk.len()].copy_from_slice(chunk);
            self.write_u64(u64::from_le_bytes(b));
        }
    }

    fn write_u64(&mut self, x: u64) {
        self.0 = (self.0.rotate_left(5) ^ x).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }

    fn write_u32(&mut self, x: u32) {
        self.write_u64(u64::from(x));
    }

    fn write_u128(&mut self, x: u128) {
        self.write_u64(x as u64);
        self.write_u64((x >> 64) as u64);
    }
}

/// Hash maps keyed by monomials.
pub type MonoMap<V> = std::collections::HashMap<Mono, V, std::hash::BuildHasherDefault<MonoHasher>>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::systems::groebner::{Order, compare_monomials};

    #[test]
    fn packed_monomials_multiply_divide_and_order_as_grevlex() {
        let k = Packing::new(3).expect("fits");
        let all: Vec<Vec<u64>> = (0..4)
            .flat_map(|a| (0..4).flat_map(move |b| (0..4).map(move |c| vec![a, b, c])))
            .collect();
        for x in &all {
            for y in &all {
                let (a, b) = (k.pack(x).expect("fits"), k.pack(y).expect("fits"));
                assert_eq!(a.cmp(&b), compare_monomials(Order::Grevlex, x, y), "{x:?} {y:?}");
                let divides = x.iter().zip(y).all(|(p, q)| p <= q);
                assert_eq!(k.divides(a, b), divides, "{x:?} | {y:?}");
                let product: Vec<u64> = x.iter().zip(y).map(|(p, q)| p + q).collect();
                assert_eq!(k.unpack(k.mul(a, b).expect("fits")), product);
                if divides {
                    let q: Vec<u64> = y.iter().zip(x).map(|(p, q)| p - q).collect();
                    assert_eq!(k.unpack(k.quotient(b, a)), q);
                }
                let l: Vec<u64> = x.iter().zip(y).map(|(p, q)| *p.max(q)).collect();
                assert_eq!(k.unpack(k.lcm(a, b)), l);
                assert!(k.valid(a));
            }
        }
        let wide = Packing::new(8).expect("fits");
        let top = wide.pack(&[wide.max_exponent(), 0, 0, 0, 0, 0, 0, 0]).expect("fits");
        assert!(wide.mul(top, wide.variable(0)).is_none());
        assert!(wide.pack(&[wide.max_exponent() + 1, 0, 0, 0, 0, 0, 0, 0]).is_none());
        assert!(!wide.valid(Mono { d: 1, w: wide.guards }));
        assert!(!wide.valid(Mono { d: 2, w: 1 }));
    }
}
