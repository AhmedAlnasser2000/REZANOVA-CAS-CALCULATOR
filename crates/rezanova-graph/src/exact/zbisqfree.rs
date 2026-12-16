// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The square-free split over Z[x, y], certified (X1 specification, X1c): the route through the content in `y` (route A
//! of the X1c plan; Monagan and Paluck 2025, Lemma 2.1, read in the X1c notes, for the split of the two parts).
//!
//! `F = c(x)·f` with `f` primitive in `y`: the content `c ∈ Z[x]` is split by X1b's [`super::zsqfree`]; `f` by Yun's
//! algorithm at the points of a coset of each prime `p > deg_y f` (`p ∤ cont(lc_y f)`), on which `lc_y f` does not vanish.
//! At a good point the pattern of degrees is the true one and at a bad point (a root of `lc_y f·disc_y(S)`, `S` the
//! square-free part) the square-free degree is lower (Gerhard, RWCA 2000, Lemma 4.8; Lecerf, AAECC 2008, Lemma 7), so
//! the largest pattern is kept. As for the gcd, a coset is taken only when every point gives the same pattern: with
//! `l > D²` points (`D` the total degree; at most `deg_x lc_y f + deg_x disc_y S ≤ D + D(D − 1)` bad points, the bound the
//! round-4 review agreed), a good prime has a good point in every coset, so a coset of one pattern has the true one.
//! **One square-free image proves `f` square-free.** Otherwise interpolation in `x` of `lc_y f(x₀)·h_i` gives
//! `W_i ≡ (lc_y f / lc_y G_i)·G_i`; `G_i = pp_y(W_i)`, and **the stop is a proof**: `Π G_i^i = f` over Z (screened
//! modulo `2^31 − 1` first). Then each `G_i` is square-free and the `G_i` are pairwise coprime: at a kept point
//! `lc_y W_i(x₀) = lc_y f(x₀) ≠ 0`, so `cont_y(W_i)` does not vanish there and `G_i(x₀, y)` is a unit times `h_i`, and the
//! `h_i` are square-free and pairwise coprime; a square factor of `G_i` (primitive in `y`, so of positive `y`-degree,
//! its leading coefficient dividing `lc_y f`) would survive at `x₀`. **A second candidate** when `lc_y f` is an integer:
//! the monic `h_i` by rational reconstruction, closed by the same product. The number of primes has a proven worst case;
//! passing it is [`Fault::PrimesExhausted`].

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use super::bigrid::{self, CosetPoints};
use super::bounds::{FRAC, bits, log2_upper};
use super::crt::{Combine, Moduli};
use super::fastpoly::Fourier;
use super::fault::Fault;
use super::field::{Fp31, PrimeField};
use super::modular::{Image, images, moduli};
use super::poly;
use super::primes::{Prime, PrimeStream};
use super::route;
use super::zbipoly::{self, ZBiPoly};
use super::zgcd::{Proposals, numerators};
use super::zpoly::{self, ZPoly};
use super::zsqfree;

/// `F = unit·Π factors[i]^{i+1}`: each factor of content 1 with the leading coefficient of its `lc_y` positive,
/// square-free, the factors pairwise coprime, the last of positive degree (some before it may be 1); no factors for a
/// constant `F`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BiSquareFree {
    /// `±cont_Z(F)`.
    pub unit: BigInt,
    /// `G_1, G_2, …`.
    pub factors: Vec<ZBiPoly>,
}

impl BiSquareFree {
    /// The square-free part `Π G_i` (`1` for a constant).
    pub fn part(&self) -> ZBiPoly {
        self.factors
            .iter()
            .fold(vec![vec![BigInt::ONE]], |acc, g| zbipoly::mul(&acc, g))
    }
}

/// The work at one prime. Inputs: the `d + 1` coefficients of `f`. Output: `[1]` when a point proves `f` square-free;
/// otherwise `[k, deg h_1 … deg h_k, then each W_i: deg h_i + 1 rows of l coefficients]`; `None` when no coset of one
/// pattern was found within the proven count.
struct YunImage {
    d: usize,
    points: usize,
    cosets: u64,
}

impl Image for YunImage {
    type Out = Option<Vec<u64>>;

    fn run<F: PrimeField>(&self, c: &mut Fourier<F>, x: &[Vec<F::Elem>]) -> Option<Vec<u64>> {
        let f = c.field;
        let (d, l) = (self.d, self.points);
        let available = (c.prime.p - 1) / l.next_power_of_two() as u64;
        for t in 1..available.min(self.cosets + 1) {
            let pts = CosetPoints::with_t(f, c.prime, l, t);
            let lead = pts.evaluate(&x[d]);
            if lead.iter().any(|&v| f.is_zero(v)) {
                continue;
            }
            let rows = bigrid::rows(&pts, x);
            let mut images: Vec<Vec<Vec<F::Elem>>> = Vec::with_capacity(l);
            let pattern = |hs: &Vec<Vec<F::Elem>>| -> Vec<usize> { hs.iter().map(|h| h.len() - 1).collect() };
            let mut uniform = true;
            for s in 0..l {
                let hs = route::square_free(c, &bigrid::at_point(&rows, s));
                if hs.len() == 1 && hs[0].len() == d + 1 {
                    return Some(vec![1, d as u64]); // a square-free image proves f square-free
                }
                if images.first().is_some_and(|first| pattern(first) != pattern(&hs)) {
                    uniform = false;
                    break;
                }
                images.push(hs);
            }
            if !uniform {
                continue;
            }
            let pat = pattern(&images[0]);
            let mut out = vec![pat.len() as u64];
            out.extend(pat.iter().map(|&e| e as u64));
            for (i, &e) in pat.iter().enumerate() {
                for k in 0..=e {
                    let mut v: Vec<F::Elem> = (0..l).map(|s| f.mul(lead[s], coefficient(&images, s, i, k))).collect();
                    pts.interpolate(&mut v);
                    out.extend(v.iter().map(|&e| f.value(e)));
                }
            }
            return Some(out);
        }
        None
    }
}

/// The coefficient of `y^k` of the `i`-th factor at point `s`.
fn coefficient<E: Copy>(images: &[Vec<Vec<E>>], s: usize, i: usize, k: usize) -> E {
    images[s][i][k]
}

/// The candidate so far: the pattern, the modulus and the `W_i` (rows of `l` coefficients) in the symmetric range.
struct Candidate {
    pattern: Vec<u64>,
    modulus: BigInt,
    w: Vec<ZBiPoly>,
}

/// The square-free split of `F` (nonzero), certified.
pub fn square_free(g: &[ZPoly]) -> Result<BiSquareFree, Fault> {
    square_free_proposing(g, Proposals::Both, true)
}

/// [`square_free`] with the given candidates and with or without the screen before the exact product (for the tests).
#[doc(hidden)]
pub fn square_free_proposing(g: &[ZPoly], which: Proposals, screen: bool) -> Result<BiSquareFree, Fault> {
    let g = zbipoly::trimmed(g);
    assert!(!g.is_empty(), "a nonzero polynomial");
    let (content, f) = zbipoly::primitive_y(&g)?;
    let split_c = zsqfree::square_free(&content)?;
    let split_f = split_primitive(&f, which, screen)?;
    // F = unit·Π C_i^i · Π G_i^i, the C_i in x alone and the G_i primitive in y: coprime, so the i-th factor is C_i·G_i
    let n = split_c.factors.len().max(split_f.len());
    let mut factors: Vec<ZBiPoly> = (0..n)
        .map(|i| {
            let c = split_c.factors.get(i).cloned().unwrap_or_else(|| vec![BigInt::ONE]);
            let g = split_f.get(i).cloned().unwrap_or_else(|| vec![vec![BigInt::ONE]]);
            zbipoly::mul_x(&g, &c)
        })
        .collect();
    while factors.last().is_some_and(|p| p.len() == 1 && p[0].len() == 1) {
        factors.pop();
    }
    Ok(BiSquareFree {
        unit: split_c.unit,
        factors,
    })
}

/// The split `G_1, G_2, …` of `f`, primitive in `y` with a positive leading coefficient (no factors when `f = 1`).
fn split_primitive(f: &ZBiPoly, which: Proposals, screen: bool) -> Result<Vec<ZBiPoly>, Fault> {
    let d = f.len() - 1;
    if d == 0 {
        return Ok(Vec::new());
    }
    assert!(d < 1 << 30, "the primes exceed the degree");
    let tot = zbipoly::total_degree(f).expect("nonzero");
    let lead = &f[d];
    let dx = zbipoly::degree_x(f).expect("nonzero");
    let points = (zpoly::degree(lead).unwrap_or(0) + dx + 1).max(tot * tot + 1);
    let cosets = (zpoly::degree(lead).unwrap_or(0) + tot * tot + 1) as u64;
    let work = YunImage { d, points, cosets };
    let guard = prime_guard(f);
    let avoid = zpoly::content(lead);
    let inputs: Vec<&[BigInt]> = f.iter().map(Vec::as_slice).collect();
    let mut stream = PrimeStream::new(points.next_power_of_two().trailing_zeros().max(1));
    let mut best: Option<Candidate> = None;
    let (mut spent, mut batch) = (0u64, 1usize);
    loop {
        if spent >= guard {
            return Err(Fault::PrimesExhausted);
        }
        let take = batch.min((guard - spent) as usize);
        let primes: Vec<Prime> = (0..take).map(|_| stream.next_avoiding(&avoid)).collect();
        spent += take as u64;
        batch *= 2;
        let imgs: Vec<(Prime, Vec<u64>)> = primes
            .iter()
            .zip(images(&work, &inputs, &primes))
            .filter_map(|(p, v)| v.map(|v| (*p, v)))
            .collect();
        if imgs.iter().any(|(_, v)| v[0] == 1 && v[1] == d as u64) {
            return Ok(vec![f.clone()]); // one square-free image certifies f
        }
        let pattern_of = |v: &Vec<u64>| v[1..=v[0] as usize].to_vec();
        let degree_of = |p: &[u64]| p.iter().sum::<u64>();
        let Some(top) = imgs.iter().map(|(_, v)| degree_of(&pattern_of(v))).max() else {
            continue;
        };
        let current = best.as_ref().map(|c| degree_of(&c.pattern));
        if current.is_some_and(|c| top < c) {
            continue;
        }
        if current.is_some_and(|c| top > c) {
            best = None;
        }
        let pattern = match &best {
            Some(c) => c.pattern.clone(),
            None => pattern_of(
                &imgs
                    .iter()
                    .find(|(_, v)| degree_of(&pattern_of(v)) == top)
                    .expect("one has it")
                    .1,
            ),
        };
        let keep: Vec<&(Prime, Vec<u64>)> = imgs.iter().filter(|(_, v)| pattern_of(v) == pattern).collect();
        if keep.is_empty() {
            continue;
        }
        let tree = Moduli::new(&moduli(&keep.iter().map(|(p, _)| *p).collect::<Vec<Prime>>()));
        let mut offset = 1 + pattern.len();
        let w: Vec<ZBiPoly> = pattern
            .iter()
            .map(|&e| {
                (0..=e as usize)
                    .map(|_| {
                        let row: ZPoly = (0..points)
                            .map(|i| tree.reconstruct(&keep.iter().map(|(_, v)| v[offset + i]).collect::<Vec<u64>>()))
                            .collect();
                        offset += points;
                        row
                    })
                    .collect()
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
                    .map(|(x, y)| {
                        x.iter()
                            .zip(y)
                            .map(|(r, s)| r.iter().zip(s).map(|(u, v)| step.apply(u, v)).collect())
                            .collect()
                    })
                    .collect();
                Candidate {
                    pattern: old.pattern,
                    modulus: step.product().clone(),
                    w: joined,
                }
            }
        };
        if which != Proposals::Reconstructed {
            let mut factors = Vec::with_capacity(cand.w.len());
            for w in &cand.w {
                factors.push(zbipoly::primitive_y(&zbipoly::trimmed(w))?.1);
            }
            if proved(&factors, f, screen) {
                return Ok(factors);
            }
        }
        if which != Proposals::Scaled
            && lead.len() == 1
            && let Some(factors) = reconstructed(&cand, &lead[0], f, screen)
        {
            return Ok(factors);
        }
        best = Some(cand);
    }
}

/// `Π G_i^i = f` over Z, tried modulo `2^31 − 1` first when `screen` (the polynomials packed by `y = x^K`).
fn proved(factors: &[ZBiPoly], f: &ZBiPoly, screen: bool) -> bool {
    if factors.iter().any(Vec::is_empty) {
        return false;
    }
    if screen {
        const Q: u32 = 0x7fff_ffff;
        let field = Fp31::new(Q);
        let k = zbipoly::degree_x(f).expect("nonzero") + 1;
        if factors.iter().any(|g| zbipoly::degree_x(g).is_some_and(|dx| dx >= k)) {
            return false;
        }
        let image = |a: &ZBiPoly| -> Vec<u32> {
            let mut v = vec![field.zero(); a.len() * k];
            for (j, c) in a.iter().enumerate() {
                for (i, x) in c.iter().enumerate() {
                    v[j * k + i] = field.elem(x.rem_euclid_u64(u64::from(Q)).expect("q > 0"));
                }
            }
            poly::trim(&field, &mut v);
            v
        };
        // with every x-degree below K the packing is a ring map on the products that matter: deg_x Π ≤ deg_x f < K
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
    let mut prod: ZBiPoly = vec![vec![BigInt::ONE]];
    for (i, g) in factors.iter().enumerate() {
        for _ in 0..=i {
            prod = zbipoly::mul(&prod, g);
        }
    }
    prod == *f
}

/// The second candidate (`lc_y f = b` an integer): each monic `h_i ≡ b⁻¹·W_i` by rational reconstruction, `G_i` its
/// primitive part, proved as in [`proved`]; `None` when a coefficient does not reconstruct or the product differs.
fn reconstructed(cand: &Candidate, b: &BigInt, f: &ZBiPoly, screen: bool) -> Option<Vec<ZBiPoly>> {
    let m = &cand.modulus;
    let inv_b = b.mod_inverse(m)?;
    let mut factors = Vec::with_capacity(cand.w.len());
    for w in &cand.w {
        let width = w[0].len();
        let flat: Vec<BigInt> = w.iter().flatten().cloned().collect();
        let nums = numerators(&flat, &inv_b, m)?;
        let g = zbipoly::trimmed(&nums.chunks(width).map(<[BigInt]>::to_vec).collect::<ZBiPoly>());
        factors.push(zbipoly::primitive_z(&g).1);
    }
    proved(&factors, f, screen).then_some(factors)
}

/// The proven worst case, in primes of at least 30 bits (fixed-point logarithms). Factors as for the gcd
/// ([`super::zbigcd`]): every factor `h` of `f` has `‖h‖∞ ≤ 2^φ` (Mignotte after `y = z^K`) and at most `2^t` terms. The
/// stop needs `M > 2·max ‖W_i‖∞`, `‖W_i‖∞ ≤ ‖lc_y f/lc_y G_i‖₁·‖G_i‖∞ ≤ 2^{t+φ}·2^φ`. Bad primes divide `p ≤ d` (none in
/// the stream) or a coefficient of `Res_y(S, S_y)`, `S` the square-free part: Goldstein and Graham with `d − 1` rows of `S`
/// and `d` rows of `S_y`, each of at most `d + 1` entries of one-norm at most `d·2^{t+φ}`.
fn prime_guard(f: &ZBiPoly) -> u64 {
    let one = 1u64 << FRAC;
    let lg = |v: u64| log2_upper(&BigInt::from(v.max(1)));
    let d = f.len() as u64 - 1;
    let dx = zbipoly::degree_x(f).unwrap_or(0) as u64;
    let n2 = f.iter().fold(BigInt::ZERO, |s, c| s + zpoly::norm2_squared(c));
    let phi = (((dx + 1) * d + dx) << FRAC) + log2_upper(&n2).div_ceil(2);
    let t = lg((dx + 1) * (d + 1));
    let need = one + (t + phi) + phi;
    let entry = lg(d) + t + phi;
    let row = lg(d + 1) + 2 * entry;
    let bad = ((2 * d).saturating_sub(1) * row).div_ceil(2);
    (bits(need) + bits(bad)) / 30 + 4
}
