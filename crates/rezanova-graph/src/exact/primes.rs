// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Word-size primes for the modular algorithms (X1 specification, X1a): a deterministic primality test, lists of
//! Fourier primes, primitive roots and roots of unity. Nothing here is random and nothing is global: the same call
//! returns the same primes on every machine.

use alloc::vec::Vec;

/// `a·b mod m` for `m < 2^64`.
#[inline]
pub fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 * b as u128) % m as u128) as u64
}

/// `a^e mod m` for `m ≥ 1`.
pub fn pow_mod(a: u64, mut e: u64, m: u64) -> u64 {
    let mut r = 1 % m;
    let mut b = a % m;
    while e > 0 {
        if e & 1 == 1 {
            r = mul_mod(r, b, m);
        }
        b = mul_mod(b, b, m);
        e >>= 1;
    }
    r
}

/// The bases of the Miller–Rabin test: the first twelve primes, which decide every number below 3.3·10^24
/// (Sorenson and Webster 2017), so every 64-bit number exactly.
const BASES: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];

/// Whether `n` is prime (exact for every 64-bit number).
pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    for q in BASES {
        if n.is_multiple_of(q) {
            return n == q;
        }
    }
    let s = (n - 1).trailing_zeros();
    let d = (n - 1) >> s;
    'bases: for a in BASES {
        let mut x = pow_mod(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..s {
            x = mul_mod(x, x, n);
            if x == n - 1 {
                continue 'bases;
            }
        }
        return false;
    }
    true
}

/// The `count` largest primes below `2^bits` with `2^k` dividing `p − 1`, largest first (fewer when the range has
/// fewer). `bits` is at most 63 and `k` at most `bits − 1`.
pub fn fourier_primes(bits: u32, k: u32, count: usize) -> Vec<u64> {
    debug_assert!(bits <= 63 && k < bits);
    let step = 1u64 << k;
    let top = (1u64 << bits) - 1;
    let mut out = Vec::new();
    // The largest c = j·2^k + 1 below 2^bits.
    let mut j = (top - 1) / step;
    while out.len() < count && j > 0 {
        let c = j * step + 1;
        if is_prime(c) {
            out.push(c);
        }
        j -= 1;
    }
    out
}

/// The distinct prime factors of `n ≥ 1`, by trial division (used on `p − 1` with its power of two removed first).
fn prime_factors(mut n: u64) -> Vec<u64> {
    let mut f = Vec::new();
    if n.is_multiple_of(2) {
        f.push(2);
        while n.is_multiple_of(2) {
            n /= 2;
        }
    }
    let mut q = 3u64;
    while q.saturating_mul(q) <= n {
        if n.is_multiple_of(q) {
            f.push(q);
            while n.is_multiple_of(q) {
                n /= q;
            }
        }
        q += 2;
    }
    if n > 1 {
        f.push(n);
    }
    f
}

/// The least primitive root modulo the prime `p`.
pub fn primitive_root(p: u64) -> u64 {
    if p == 2 {
        return 1;
    }
    let factors = prime_factors(p - 1);
    let mut g = 2u64;
    loop {
        if factors.iter().all(|&q| pow_mod(g, (p - 1) / q, p) != 1) {
            return g;
        }
        g += 1;
    }
}

/// A primitive root of unity of order `order` modulo the prime `p` (`order` divides `p − 1`): the least primitive root
/// raised to `(p − 1)/order`.
pub fn root_of_unity(p: u64, order: u64) -> u64 {
    debug_assert!((p - 1).is_multiple_of(order));
    pow_mod(primitive_root(p), (p - 1) / order, p)
}

/// One prime of a modular computation with what its transforms need: the least primitive root `g` (the coset grid
/// uses `g^t`, t ≥ 1) and the largest power of two dividing `p − 1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Prime {
    /// The prime.
    pub p: u64,
    /// Its least primitive root.
    pub g: u64,
    /// The exponent of the largest power of two dividing `p − 1`.
    pub two_adicity: u32,
}

impl Prime {
    /// The prime `p` with its primitive root.
    pub fn new(p: u64) -> Prime {
        Prime {
            p,
            g: primitive_root(p),
            two_adicity: (p - 1).trailing_zeros(),
        }
    }
}

/// A list of primes the caller owns and extends on demand: the largest primes below `2^bits` whose transforms reach
/// length `2^k`, largest first. Extending it never changes the primes already listed.
#[derive(Clone, Debug)]
pub struct PrimeTable {
    bits: u32,
    k: u32,
    primes: Vec<Prime>,
    next: u64, // the next candidate multiplier j of c = j·2^k + 1, searched downwards
}

impl PrimeTable {
    /// An empty table of primes below `2^bits` (31 or 62 in X1) with `2^k` dividing `p − 1`.
    pub fn new(bits: u32, k: u32) -> PrimeTable {
        PrimeTable {
            bits,
            k,
            primes: Vec::new(),
            next: ((1u64 << bits) - 2) >> k,
        }
    }

    /// The `i`-th prime of the list (from 0), or `None` when the range below `2^bits` has no more.
    pub fn get(&mut self, i: usize) -> Option<Prime> {
        let step = 1u64 << self.k;
        while self.primes.len() <= i && self.next > 0 {
            let c = self.next * step + 1;
            self.next -= 1;
            if is_prime(c) {
                self.primes.push(Prime::new(c));
            }
        }
        self.primes.get(i).copied()
    }

    /// The primes found so far.
    pub fn listed(&self) -> &[Prime] {
        &self.primes
    }

    /// The size bound and the 2-adicity of the table.
    pub fn shape(&self) -> (u32, u32) {
        (self.bits, self.k)
    }
}

/// The primes of a modular computation over Z (X1 specification, X1b): the 31-bit Fourier primes with `2^k | p − 1`,
/// largest first, then the 62-bit ones when the 31-bit list runs out (the user's decision of 2026-12-15), skipping every
/// prime that divides a given integer (the product of the leading coefficients, whose primes would lower a degree).
/// Deterministic: the same inputs see the same primes.
#[derive(Clone, Debug)]
pub struct PrimeStream {
    small: PrimeTable,
    large: PrimeTable,
    next_small: usize,
    next_large: usize,
}

impl PrimeStream {
    /// The stream for transforms of length up to `2^k` (`k ≤ 30`).
    pub fn new(k: u32) -> PrimeStream {
        PrimeStream {
            small: PrimeTable::new(31, k),
            large: PrimeTable::new(62, k.max(1)),
            next_small: 0,
            next_large: 0,
        }
    }

    /// The next prime not dividing `avoid` (whose residue is computed as needed: `avoid mod p ≠ 0`).
    pub fn next_avoiding(&mut self, avoid: &rezanova_bigint::BigInt) -> Prime {
        loop {
            let p = self.next_any();
            if avoid.rem_euclid_u64(p.p) != Some(0) {
                return p;
            }
        }
    }

    fn next_any(&mut self) -> Prime {
        if let Some(p) = self.small.get(self.next_small) {
            self.next_small += 1;
            return p;
        }
        let p = self
            .large
            .get(self.next_large)
            .expect("the 62-bit Fourier primes are not exhausted");
        self.next_large += 1;
        p
    }
}

/// The 2-adicity the transforms of a degree-`n` computation need: products of degree `< 2n + 1` (at least 1).
pub fn two_adicity_for(n: usize) -> u32 {
    (2 * n + 1).next_power_of_two().trailing_zeros().max(1)
}
