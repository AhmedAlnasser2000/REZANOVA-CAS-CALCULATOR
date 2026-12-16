// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Chinese remaindering over many word primes (X1 specification, X1b).
//!
//! **The trees** (Borodin and Moenck; MCA §10.3): the product tree of the primes; reduction of an integer modulo every
//! prime down the remainder tree; reconstruction bottom-up as `Σ v_i·M/m_i` with `v_i = r_i·(M/m_i)⁻¹ mod m_i`, whose
//! inverses come once per set of primes from the same tree (`(Σ M/m_i) mod m_i = (M/m_i) mod m_i`). The benchmark measured
//! these against one prime at a time (8–11× faster) and Garner's method (25–40× faster). Values come back in the
//! symmetric range `(−M/2, M/2]`.
//!
//! **Blocks** (Doliskani, Giorgi, Lebreton and Schost, TOMS 2018, §3 and the hybrid of §6): below the tree levels whose
//! nodes hold [`REDUCE_BLOCK`] and [`RECONSTRUCT_BLOCK`] primes, the conversions are matrix products of 16-bit digits — `x mod p_i = Σ_j d_j·
//! (2^{16j} mod p_i)` and `Σ_{i∈B} v_i·(B/p_i)` from the digits of `B/p_i` — summed exactly in 64 bits (`d_j < 2^16`,
//! residues below `2^31`), with no float and no division. Measured in Chrome 158 against the plain tree and Bernstein's
//! scaled remainder tree (2004), which lost at every size; for 31-bit primes only (62-bit ones keep the tree).
//!
//! **Batches:** [`Combine`] joins values known modulo `m` with values known modulo a coprime `n`, its constants found
//! once per batch, so an early stop adds primes batch by batch without recomputing what it has.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use super::primes::pow_mod;

/// Reduction turns into matrix products at the tree level whose nodes hold this many primes (the X1b measurement in
/// Chrome 158: 64 to 1,024 tried, 512 the fastest).
pub const REDUCE_BLOCK: usize = 512;

/// Reconstruction starts with matrix products at the tree level whose nodes hold this many primes (the same
/// measurement: 64 the fastest).
pub const RECONSTRUCT_BLOCK: usize = 64;

/// A fixed set of distinct primes with its product tree and reconstruction constants.
#[derive(Clone, Debug)]
pub struct Moduli {
    primes: Vec<u64>,
    /// `levels[0]` holds the primes, each next level the products of pairs (an odd last node is carried up), the last
    /// level the product `M`.
    levels: Vec<Vec<BigInt>>,
    /// `(M/m_i)⁻¹ mod m_i`.
    inv: Vec<u64>,
    /// The reduction's blocks, one per node of `levels[reduce_level]`, when every prime has 31 bits (else empty).
    reduce_blocks: Vec<Block>,
    reduce_level: usize,
    /// The reconstruction's blocks, one per node of `levels[rebuild_level]`, likewise.
    rebuild_blocks: Vec<Block>,
    rebuild_level: usize,
}

/// One block of primes `p_i` (node `B`): for reduction `rows[i][j] = 2^{16j} mod p_i`, for reconstruction the digits of
/// `B/p_i`.
#[derive(Clone, Debug)]
struct Block {
    start: usize,
    digits: usize,
    rows: Vec<Vec<u32>>,
}

/// The blocks of the nodes of `level` (`powers`: reduction rows, else reconstruction rows).
fn blocks(primes: &[u64], level: usize, nodes: &[BigInt], powers: bool) -> Vec<Block> {
    let size = 1usize << level;
    nodes
        .iter()
        .enumerate()
        .map(|(j, node)| {
            let start = j * size;
            let ps = &primes[start..(start + size).min(primes.len())];
            let digits = (node.bit_len() as usize).div_ceil(16);
            let rows = ps
                .iter()
                .map(|&p| {
                    if powers {
                        let mut x = 1u64;
                        (0..digits)
                            .map(|_| {
                                let v = x as u32;
                                x = (x << 16) % p;
                                v
                            })
                            .collect()
                    } else {
                        digits16(&node.div_exact(&BigInt::from(p)).expect("p divides B"), digits)
                    }
                })
                .collect();
            Block { start, digits, rows }
        })
        .collect()
}

/// The 16-bit digits of `x ≥ 0`, little end first, at least `len` of them.
fn digits16(x: &BigInt, len: usize) -> Vec<u32> {
    let (_, bytes) = x.to_le_bytes();
    let mut d: Vec<u32> = bytes
        .chunks(2)
        .map(|c| u32::from(c[0]) | u32::from(c.get(1).copied().unwrap_or(0)) << 8)
        .collect();
    if d.len() < len {
        d.resize(len, 0);
    }
    d
}

/// The integer with 64-bit column sums `acc` in base `2^16` (carried).
fn from_columns(acc: &[u64]) -> BigInt {
    let mut bytes = Vec::with_capacity(2 * acc.len() + 8);
    let mut carry: u128 = 0;
    for &a in acc {
        let v = carry + u128::from(a);
        bytes.push(v as u8);
        bytes.push((v >> 8) as u8);
        carry = v >> 16;
    }
    while carry > 0 {
        bytes.push(carry as u8);
        carry >>= 8;
    }
    BigInt::from_le_bytes(false, &bytes)
}

impl Moduli {
    /// The tree of `primes` (distinct primes, at least one).
    pub fn new(primes: &[u64]) -> Moduli {
        assert!(!primes.is_empty(), "at least one prime");
        let mut levels = vec![primes.iter().map(|&p| BigInt::from(p)).collect::<Vec<_>>()];
        while levels.last().expect("a level").len() > 1 {
            let below = levels.last().expect("a level");
            let up = below
                .chunks(2)
                .map(|c| if c.len() == 2 { &c[0] * &c[1] } else { c[0].clone() })
                .collect();
            levels.push(up);
        }
        let top = levels.len() - 1;
        let reduce_level = (REDUCE_BLOCK.trailing_zeros() as usize).min(top);
        let rebuild_level = (RECONSTRUCT_BLOCK.trailing_zeros() as usize).min(top);
        let small = primes.iter().all(|&p| p < 1 << 31);
        let (reduce_blocks, rebuild_blocks) = if small {
            (
                blocks(primes, reduce_level, &levels[reduce_level], true),
                blocks(primes, rebuild_level, &levels[rebuild_level], false),
            )
        } else {
            (Vec::new(), Vec::new())
        };
        let mut m = Moduli {
            primes: primes.to_vec(),
            levels,
            inv: Vec::new(),
            reduce_blocks,
            reduce_level,
            rebuild_blocks,
            rebuild_level,
        };
        let ones = vec![BigInt::ONE; primes.len()];
        let s = m.combination(ones);
        m.inv = m
            .reduce(&s)
            .iter()
            .zip(primes)
            .map(|(&r, &p)| {
                assert!(r != 0, "the primes are distinct");
                pow_mod(r, p - 2, p)
            })
            .collect();
        m
    }

    /// The primes.
    pub fn primes(&self) -> &[u64] {
        &self.primes
    }

    /// Their product `M`.
    pub fn product(&self) -> &BigInt {
        &self.levels.last().expect("a level")[0]
    }

    /// `x mod m_i` for every prime, down the remainder tree and then by blocks. A negative `x` is reduced as `|x|`
    /// (its residues negated), so that a small input stays small down the tree.
    pub fn reduce(&self, x: &BigInt) -> Vec<u64> {
        if x.is_negative() {
            let r = self.reduce(&x.abs());
            return r
                .iter()
                .zip(&self.primes)
                .map(|(&ri, &p)| if ri == 0 { 0 } else { p - ri })
                .collect();
        }
        let top = self.levels.len() - 1;
        let rem = |v: &BigInt, node: &BigInt| -> BigInt {
            if v < node {
                v.clone()
            } else {
                v.checked_div_rem_euclid(node).expect("a node is positive").1
            }
        };
        let mut rems = vec![rem(x, self.product())];
        if !self.reduce_blocks.is_empty() {
            for l in (self.reduce_level..top).rev() {
                rems = self.levels[l]
                    .iter()
                    .enumerate()
                    .map(|(j, node)| rem(&rems[j / 2], node))
                    .collect();
            }
            let mut out = Vec::with_capacity(self.primes.len());
            for (b, r) in self.reduce_blocks.iter().zip(&rems) {
                // only r's own digits (r < B): a small input costs little whatever the block
                let d = digits16(r, 0);
                for (row, &p) in b.rows.iter().zip(&self.primes[b.start..]) {
                    let acc: u64 = row.iter().zip(&d).map(|(&w, &c)| u64::from(w) * u64::from(c)).sum();
                    out.push(acc % p);
                }
            }
            return out;
        }
        for l in (1..top).rev() {
            rems = self.levels[l]
                .iter()
                .enumerate()
                .map(|(j, node)| rem(&rems[j / 2], node))
                .collect();
        }
        if top == 0 {
            return vec![rems[0].to_u64().expect("a residue fits a word")];
        }
        self.primes
            .iter()
            .enumerate()
            .map(|(j, &p)| rems[j / 2].rem_euclid_u64(p).expect("p > 0"))
            .collect()
    }

    /// The `x` in `(−M/2, M/2]` with `x ≡ r_i (mod m_i)` for every prime.
    pub fn reconstruct(&self, r: &[u64]) -> BigInt {
        assert_eq!(r.len(), self.primes.len(), "one residue per prime");
        let v: Vec<BigInt> = r
            .iter()
            .zip(&self.primes)
            .zip(&self.inv)
            .map(|((&ri, &p), &u)| BigInt::from(mul_mod(ri % p, u, p)))
            .collect();
        let s = if self.rebuild_blocks.is_empty() {
            self.combination(v)
        } else {
            // Σ_{i∈B} v_i·(B/p_i) per block, then the tree from the blocks' level up
            let sums = self
                .rebuild_blocks
                .iter()
                .map(|b| {
                    let mut acc = vec![0u64; b.digits];
                    for (row, vi) in b.rows.iter().zip(&v[b.start..]) {
                        let vi = vi.to_u64().expect("a residue");
                        for (a, &c) in acc.iter_mut().zip(row) {
                            *a += vi * u64::from(c);
                        }
                    }
                    from_columns(&acc)
                })
                .collect();
            self.combination_from(self.rebuild_level, sums)
        };
        let m = self.product();
        let (_, x) = s.checked_div_rem_euclid(m).expect("M > 0");
        symmetric(x, m)
    }

    /// `Σ v_i·M/m_i`, bottom-up: a node's value is `left·M_right + right·M_left`.
    fn combination(&self, vals: Vec<BigInt>) -> BigInt {
        self.combination_from(0, vals)
    }

    /// The same from the values `Σ_{i∈N} v_i·N/m_i` of the nodes `N` of `levels[from]`.
    fn combination_from(&self, from: usize, mut vals: Vec<BigInt>) -> BigInt {
        for nodes in &self.levels[from..self.levels.len() - 1] {
            vals = vals
                .chunks(2)
                .enumerate()
                .map(|(j, c)| {
                    if c.len() == 2 {
                        &c[0] * &nodes[2 * j + 1] + &c[1] * &nodes[2 * j]
                    } else {
                        c[0].clone()
                    }
                })
                .collect();
        }
        vals.pop().expect("one value")
    }
}

fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 * b as u128) % m as u128) as u64
}

/// The representative of `x` (in `[0, m)`) in `(−m/2, m/2]`.
pub fn symmetric(x: BigInt, m: &BigInt) -> BigInt {
    if x.shl(1) > *m { x - m } else { x }
}

/// The Chinese remainder step for coprime moduli `m, n > 0` (Garner's step, MCA §5.4): its constants `m·n` and
/// `m⁻¹ mod n` are found once, then applied to every value of a batch.
#[derive(Clone, Debug)]
pub struct Combine {
    m: BigInt,
    n: BigInt,
    mn: BigInt,
    inv: BigInt,
}

impl Combine {
    /// The step from `m` to `m·n`.
    pub fn new(m: &BigInt, n: &BigInt) -> Combine {
        Combine {
            m: m.clone(),
            n: n.clone(),
            mn: m * n,
            inv: m.mod_inverse(n).expect("m and n are coprime"),
        }
    }

    /// `m·n`.
    pub fn product(&self) -> &BigInt {
        &self.mn
    }

    /// The `z` in `(−mn/2, mn/2]` with `z ≡ x (mod m)` and `z ≡ y (mod n)`, for `x` in `(−m/2, m/2]` and any `y`.
    pub fn apply(&self, x: &BigInt, y: &BigInt) -> BigInt {
        debug_assert!(x.abs().shl(1) <= self.m, "x in the symmetric range of m");
        let (_, d) = (y - x).checked_div_rem_euclid(&self.n).expect("n > 0");
        let (_, t) = (d * &self.inv).checked_div_rem_euclid(&self.n).expect("n > 0");
        // z = x + m·t lies in (−m/2, mn − m/2], so one subtraction brings it into the symmetric range
        let z = x + &(&self.m * &t);
        if z.shl(1) > self.mn { z - &self.mn } else { z }
    }
}
