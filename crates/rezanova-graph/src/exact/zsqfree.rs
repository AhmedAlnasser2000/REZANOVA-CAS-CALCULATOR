// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The square-free split over Z[x], certified (X1 specification, X1b): Gerhard's modular algorithm (TR 1999 = AAECC 2001,
//! Algorithm 8 with Remark 12's adaptive loop; notes X1-ag) with Yun's split at each prime and Lecerf's one-prime
//! certificate (AAECC 2008, Lemma 6 and Prop. 6; notes X1-ac) — the user's decision of 2026-12-12.
//!
//! For the primitive `f` (degree `n`, leading coefficient `b > 0`), each prime `p > n` with `p ∤ b` gives Yun's monic
//! factors `h_{p,i}`; the degree of the square-free part `Σ deg h_{p,i}` is at most the true one, with equality exactly at
//! the good primes (Gerhard, Lemma 7), so the images of the largest such degree are kept. **One prime can certify:** if
//! `f mod p` is square-free, `Res(f, f′) ≢ 0 mod p`, so `f` is square-free over Z. Otherwise the Chinese remainder
//! theorem gives `w_i ≡ b·h_{p,i}` and `G_i = pp(w_i)`, and **the stop is a proof**: `Π G_i^i = f` over Z, formed by
//! Kronecker products once it holds modulo a fixed prime outside the list (a necessary condition that turns a wrong
//! candidate away cheaply). The `G_i` are then square-free and pairwise coprime: at a kept prime `p ∤ b`, `w_i ≢ 0`, so
//! `p ∤ cont(w_i)` and `G_i mod p` is a unit times `h_{p,i}`, of the same degree. **A second candidate** each round,
//! as for the gcd: the monic `h_i` by rational reconstruction, `G_i` the primitive part over the common denominator,
//! closed by the same product — the `b`-scaled `w_i` need about `Σ i·log‖G_i‖` bits of primes, the reconstruction
//! about `2·max log‖G_i‖`. (The X1b measurement chose this close
//! over Gerhard's norm condition, Thm 9, which needs about twice the primes: Chrome 158 at degree 870 with 120,000-bit
//! coefficients, 15.0 s against 25.4 s.) The number of primes has a proven worst case (bad primes divide
//! `b·Res(f̄, f̄′)`, Gerhard's Thm 10); passing it is [`Fault::PrimesExhausted`].

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use super::bounds::{FRAC, bits, log2_upper};
use super::crt::{Combine, Moduli};
use super::fastpoly::Fourier;
use super::fault::Fault;
use super::field::{Fp31, PrimeField};
use super::modular::{Image, images, moduli};
use super::poly;
use super::primes::{Prime, PrimeStream, two_adicity_for};
use super::route;
use super::zgcd::{Proposals, reconstruct};
use super::zpoly::{self, ZPoly};

/// `g = unit·Π factors[i]^{i+1}`: the factors primitive with positive leading coefficients, square-free and pairwise
/// coprime, the last of positive degree (some before it may be 1); no factors for a constant `g`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SquareFree {
    /// `±cont(g)` (the sign of `g`'s leading coefficient).
    pub unit: BigInt,
    /// `G_1, G_2, …`.
    pub factors: Vec<ZPoly>,
}

/// The image at one prime: `[k, deg h_1 … deg h_k, b·h_1 …, b·h_k …]` as standard residues.
struct YunImage {
    lead: BigInt,
}

impl Image for YunImage {
    type Out = Vec<u64>;
    fn run<F: PrimeField>(&self, c: &mut Fourier<F>, x: &[Vec<F::Elem>]) -> Vec<u64> {
        let hs = route::square_free(c, &x[0]);
        let f = c.field;
        let b = f.elem(self.lead.rem_euclid_u64(f.modulus()).expect("p > 0"));
        let mut out = vec![hs.len() as u64];
        out.extend(hs.iter().map(|h| (h.len() - 1) as u64));
        for h in &hs {
            out.extend(h.iter().map(|&e| f.value(f.mul(e, b))));
        }
        out
    }
}

/// The candidate so far: the degree pattern, the modulus and the `w_i` in the symmetric range.
struct Candidate {
    pattern: Vec<u64>,
    modulus: BigInt,
    w: Vec<ZPoly>,
}

/// The square-free split of `g` (nonzero), certified.
pub fn square_free(g: &[BigInt]) -> Result<SquareFree, Fault> {
    square_free_proposing(g, Proposals::Both, true)
}

/// [`square_free`] with the given candidates and with or without the screen modulo `2^31 − 1` before the exact product
/// (for the tests: without the screen the product is the only guard, and they check that it is one).
#[doc(hidden)]
pub fn square_free_proposing(g: &[BigInt], which: Proposals, screen: bool) -> Result<SquareFree, Fault> {
    let (unit, f) = zpoly::primitive(g);
    let n = zpoly::degree(&f).expect("a nonzero polynomial");
    if n == 0 {
        return Ok(SquareFree {
            unit,
            factors: Vec::new(),
        });
    }
    assert!(n < 1 << 30, "the primes exceed the degree");
    let b = f[n].clone();
    // The proven worst case in primes of at least 30 bits: the candidate is right once M > 2·max ‖w_i‖∞, and
    // ‖w_i‖∞ ≤ b·‖G_i‖∞ ≤ b·√(n+1)·2^n·‖f‖∞ (Mignotte), so M > 2·√(n+1)·2^n·‖f‖∞·max(b, ‖f‖∞) suffices;
    // the bad primes divide b·Res(f̄, f̄′), |Res| ≤ (n·B)^{2n} with B = √(n+1)·2^{n+d}, d = log₂‖f‖∞ (Gerhard, Thm 10).
    let inf = zpoly::norm_inf(&f);
    let (lf, lb) = (log2_upper(&inf), log2_upper(&b));
    let n64 = n as u64;
    let log_n = log2_upper(&BigInt::from(n64 + 1));
    let need = (2 << FRAC) + log_n / 2 + (n64 << FRAC) + lf + lf.max(lb);
    let log_big_b = log_n / 2 + (n64 << FRAC) + lf;
    let bad = lb + 2 * n64 * (log_n + log_big_b);
    let guard = (bits(need) + bits(bad)) / 30 + 4;
    let work = YunImage { lead: b.clone() };
    let mut stream = PrimeStream::new(two_adicity_for(n));
    let mut best: Option<Candidate> = None;
    let (mut spent, mut batch) = (0u64, 1usize);
    loop {
        if spent >= guard {
            return Err(Fault::PrimesExhausted);
        }
        let take = batch.min((guard - spent) as usize);
        let primes: Vec<Prime> = (0..take).map(|_| stream.next_avoiding(&b)).collect();
        spent += take as u64;
        batch *= 2;
        let imgs = images(&work, &[&f], &primes);
        let pattern_of = |v: &Vec<u64>| v[1..=v[0] as usize].to_vec();
        // one square-free image certifies f
        if imgs.iter().any(|v| v[0] == 1 && v[1] == n64) {
            return Ok(SquareFree { unit, factors: vec![f] });
        }
        let degree_of = |p: &Vec<u64>| p.iter().sum::<u64>();
        let top = imgs.iter().map(|v| degree_of(&pattern_of(v))).max().expect("a batch");
        let current = best.as_ref().map(|c| degree_of(&c.pattern));
        if current.is_some_and(|d| top < d) {
            continue; // every image of the batch is bad
        }
        if current.is_some_and(|d| top > d) {
            best = None; // every image before was bad
        }
        let pattern = match &best {
            Some(c) => c.pattern.clone(),
            None => pattern_of(
                imgs.iter()
                    .find(|v| degree_of(&pattern_of(v)) == top)
                    .expect("one has it"),
            ),
        };
        let keep: Vec<usize> = (0..primes.len()).filter(|&i| pattern_of(&imgs[i]) == pattern).collect();
        if keep.is_empty() {
            continue;
        }
        let kept: Vec<u64> = moduli(&keep.iter().map(|&i| primes[i]).collect::<Vec<Prime>>());
        let tree = Moduli::new(&kept);
        let mut offset = 1 + pattern.len();
        let w: Vec<ZPoly> = pattern
            .iter()
            .map(|&d| {
                let part = (0..=d as usize)
                    .map(|j| tree.reconstruct(&keep.iter().map(|&i| imgs[i][offset + j]).collect::<Vec<u64>>()))
                    .collect();
                offset += d as usize + 1;
                part
            })
            .collect();
        let cand = match best.take() {
            None => Candidate {
                pattern,
                modulus: tree.product().clone(),
                w,
            },
            Some(old) => {
                let step = Combine::new(&old.modulus, tree.product());
                let joined = old
                    .w
                    .iter()
                    .zip(&w)
                    .map(|(x, y)| x.iter().zip(y).map(|(u, v)| step.apply(u, v)).collect())
                    .collect();
                Candidate {
                    pattern: old.pattern,
                    modulus: step.product().clone(),
                    w: joined,
                }
            }
        };
        let factors: Vec<ZPoly> = cand.w.iter().map(|w| zpoly::primitive(w).1).collect();
        if which != Proposals::Reconstructed && proved(&factors, &f, screen) {
            return Ok(SquareFree { unit, factors });
        }
        if which != Proposals::Scaled
            && let Some(factors) = reconstructed(&cand, &b, &f, screen)
        {
            return Ok(SquareFree { unit, factors });
        }
        best = Some(cand);
    }
}

/// `Π G_i^i = f` over Z, tried modulo `2^31 − 1` first when `screen` (no Fourier prime of the list: its 2-adicity is 1).
fn proved(factors: &[ZPoly], f: &[BigInt], screen: bool) -> bool {
    const Q: u32 = 0x7fff_ffff;
    let field = Fp31::new(Q);
    let image = |a: &[BigInt]| -> Vec<u32> {
        let mut v: Vec<u32> = a
            .iter()
            .map(|c| field.elem(c.rem_euclid_u64(u64::from(Q)).expect("q > 0")))
            .collect();
        poly::trim(&field, &mut v);
        v
    };
    if screen {
        let mut at_q = vec![field.one()];
        for (i, g) in factors.iter().enumerate() {
            let gq = image(g);
            for _ in 0..=i {
                at_q = poly::mul(&field, &at_q, &gq);
            }
        }
        if at_q != image(f) {
            return false;
        }
    }
    let mut prod = vec![BigInt::ONE];
    for (i, g) in factors.iter().enumerate() {
        for _ in 0..=i {
            prod = zpoly::mul(&prod, g);
        }
    }
    prod == f
}

/// The second candidate: each monic `h_i ≡ b⁻¹·w_i` by rational reconstruction, `G_i` its primitive part, proved as in
/// [`proved`]. `None` when a coefficient does not reconstruct or the product differs.
fn reconstructed(cand: &Candidate, b: &BigInt, f: &[BigInt], screen: bool) -> Option<Vec<ZPoly>> {
    let m = &cand.modulus;
    let inv_b = b.mod_inverse(m)?;
    let mut factors = Vec::with_capacity(cand.w.len());
    for w in &cand.w {
        factors.push(reconstruct(w, &inv_b, m)?);
    }
    proved(&factors, f, screen).then_some(factors)
}
