// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The greatest common divisor over Z[x], certified (X1 specification, X1b): Brown's modular algorithm with its
//! deterministic stop (Brown 1971; Monagan and Wittkopf 2000; Kaltofen and Monagan 1999; Mikaelian 2014 — notes X1-at,
//! X1-az, X1-ba, X1-ao).
//!
//! The contents go apart; for the primitive parts `a`, `b` and `γ = gcd(lc a, lc b)`, each prime `p ∤ lc(a)·lc(b)` gives
//! the monic `g_p = gcd(a mod p, b mod p)`, whose degree is at least that of the true gcd `g` (equal except at the
//! finitely many unlucky primes, which divide the resultant of the cofactors). A degree-0 image proves `gcd(a, b) = 1`.
//! Otherwise the images of the lowest degree seen give, by the Chinese remainder theorem, `G ≡ γ·g_p`, `Ā ≡ a/g_p` and
//! `B̄ ≡ b/g_p`, with `G·Ā ≡ γ·a` and `G·B̄ ≡ γ·b` modulo the product `M` of their primes. **The stop is a proof:** when
//! `‖G‖₁·‖Ā‖∞ < M/2` and `γ·‖a‖∞ < M/2`, both sides of `G·Ā ≡ γ·a` are below `M/2` in every coefficient, so they are
//! equal over Z — likewise for `b` — and `pp(G)` is a common divisor of degree at least `deg g`: it is the gcd. No trial
//! division and no product is formed. **A second candidate** each round, when that proof does not yet hold: the monic
//! gcd by rational reconstruction (Kaltofen and Monagan 1999, §4: "a modulus of minimal size"), `G` the primitive part of
//! its numerators over their common denominator, `Ā ≡ (a/g_p)·lc(G)⁻¹`, and the same proof with `γ` replaced by 1.
//! The first candidate needs about `log γ + log‖a‖` bits of primes, the second about `max(2 log‖g‖, log‖a‖)`: the X1b
//! measurement (Chrome 158, degree 870) found the second twice as fast on `(R, R′)` and on equal leading coefficients,
//! the first slightly faster when `γ` is small, and trying both the fastest on every input. Primes come in batches of doubling size; the number spent has a proven worst
//! case (unlucky primes divide a resultant Hadamard and Mignotte bound), and passing it is [`Fault::PrimesExhausted`].

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use super::bounds::{FRAC, bits, hadamard, log2_upper};
use super::crt::{Combine, Moduli, symmetric};
use super::fastpoly::Fourier;
use super::fault::Fault;
use super::field::PrimeField;
use super::modular::{Image, images, moduli};
use super::primes::{Prime, PrimeStream, two_adicity_for};
use super::route;
use super::zpoly::{self, ZPoly};

/// The image at one prime: `[deg g_p, G (deg + 1), Ā (m − deg + 1), B̄ (n − deg + 1)]` as standard residues.
struct GcdImage {
    gamma: BigInt,
}

impl Image for GcdImage {
    type Out = Vec<u64>;
    fn run<F: PrimeField>(&self, c: &mut Fourier<F>, x: &[Vec<F::Elem>]) -> Vec<u64> {
        let (g, ca, cb) = route::gcd_cofactors(c, &x[0], &x[1]);
        let f = c.field;
        let d = g.len() - 1;
        let gamma = f.elem(self.gamma.rem_euclid_u64(f.modulus()).expect("p > 0"));
        let mut out = vec![d as u64];
        out.extend(g.iter().map(|&e| f.value(f.mul(e, gamma))));
        for q in [ca, cb] {
            out.extend(q.iter().map(|&e| f.value(e)));
        }
        out
    }
}

/// The candidate so far: its degree, the modulus and `G`, `Ā`, `B̄` in the symmetric range.
struct Candidate {
    degree: usize,
    modulus: BigInt,
    parts: [ZPoly; 3],
}

/// Which candidates a round proposes: both in [`gcd`] and [`super::zsqfree::square_free`]; one alone only in the
/// tests, which check that each is closed by its own proof (a fault in one would otherwise be hidden by the other).
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proposals {
    /// The `γ`-scaled (or `b`-scaled) candidate only.
    Scaled,
    /// The rationally reconstructed candidate only.
    Reconstructed,
    /// Both, in that order.
    Both,
}

/// `gcd(A, B)` over Z[x]: the gcd of the contents times the gcd of the primitive parts, with a positive leading
/// coefficient (zero when both are zero).
pub fn gcd(a: &[BigInt], b: &[BigInt]) -> Result<ZPoly, Fault> {
    gcd_proposing(a, b, Proposals::Both)
}

/// [`gcd`] with the given candidates (for the tests).
#[doc(hidden)]
pub fn gcd_proposing(a: &[BigInt], b: &[BigInt], which: Proposals) -> Result<ZPoly, Fault> {
    let (ua, a) = zpoly::primitive(a);
    let (ub, b) = zpoly::primitive(b);
    if a.is_empty() || b.is_empty() {
        // gcd(0, b) = b with a positive leading coefficient
        let (u, p) = if a.is_empty() { (ub, b) } else { (ua, a) };
        return Ok(zpoly::scale(&p, &u.abs()));
    }
    let c = ua.gcd(&ub);
    let (m, n) = (a.len() - 1, b.len() - 1);
    if m == 0 || n == 0 {
        return Ok(vec![c]);
    }
    let gamma = a[m].gcd(&b[n]);
    let avoid = &a[m] * &b[n];
    let (na, nb) = (zpoly::norm2_squared(&a), zpoly::norm2_squared(&b));
    // The proven worst case, in primes of at least 30 bits: the stop needs M > 2·γ·2^{max(m, n)}·max(‖a‖₂², ‖b‖₂²) (Mignotte:
    // ‖G‖₁·‖Ā‖∞ ≤ γ·2^m·‖a‖₂²); the unlucky primes divide Res(a/g, b/g), at most 2^{2mn}·‖a‖₂^n·‖b‖₂^m.
    let need = log2_upper(&gamma) + ((m.max(n) as u64 + 2) << FRAC) + log2_upper(&na).max(log2_upper(&nb));
    let unlucky = (((2 * m * n) as u64) << FRAC) + hadamard(&na, n as u64, &nb, m as u64);
    let guard = (bits(need) + bits(unlucky)) / 30 + 4;
    let work = GcdImage { gamma: gamma.clone() };
    let mut stream = PrimeStream::new(two_adicity_for(m.max(n)));
    let mut best: Option<Candidate> = None;
    let (mut spent, mut batch) = (0u64, 1usize);
    loop {
        // the batch never reaches past the proven worst case
        if spent >= guard {
            return Err(Fault::PrimesExhausted);
        }
        let take = batch.min((guard - spent) as usize);
        let primes: Vec<Prime> = (0..take).map(|_| stream.next_avoiding(&avoid)).collect();
        spent += take as u64;
        batch *= 2;
        let imgs = images(&work, &[&a, &b], &primes);
        let low = imgs.iter().map(|v| v[0] as usize).min().expect("a batch");
        if low == 0 {
            return Ok(vec![c]); // one image of degree 0 proves gcd(a, b) = 1
        }
        if best.as_ref().is_some_and(|x| low > x.degree) {
            continue; // every image of this batch is unlucky
        }
        if best.as_ref().is_some_and(|x| low < x.degree) {
            best = None; // every image before was unlucky
        }
        let keep: Vec<usize> = (0..primes.len()).filter(|&i| imgs[i][0] as usize == low).collect();
        let kept: Vec<u64> = moduli(&keep.iter().map(|&i| primes[i]).collect::<Vec<Prime>>());
        let tree = Moduli::new(&kept);
        let lens = [low + 1, m - low + 1, n - low + 1];
        let mut offset = 1;
        let parts: [ZPoly; 3] = core::array::from_fn(|k| {
            let part = (0..lens[k])
                .map(|j| tree.reconstruct(&keep.iter().map(|&i| imgs[i][offset + j]).collect::<Vec<u64>>()))
                .collect();
            offset += lens[k];
            part
        });
        let cand = match best.take() {
            None => Candidate {
                degree: low,
                modulus: tree.product().clone(),
                parts,
            },
            Some(old) => {
                let step = Combine::new(&old.modulus, tree.product());
                let joined: [ZPoly; 3] = core::array::from_fn(|k| {
                    old.parts[k]
                        .iter()
                        .zip(&parts[k])
                        .map(|(x, y)| step.apply(x, y))
                        .collect()
                });
                Candidate {
                    degree: low,
                    modulus: step.product().clone(),
                    parts: joined,
                }
            }
        };
        if which != Proposals::Reconstructed && proved(&cand, &gamma, &a, &b) {
            let (_, g) = zpoly::primitive(&cand.parts[0]);
            return Ok(zpoly::scale(&g, &c));
        }
        if which != Proposals::Scaled
            && let Some(g) = reconstructed(&cand, &gamma, &a, &b)
        {
            return Ok(zpoly::scale(&g, &c));
        }
        best = Some(cand);
    }
}

/// Whether `G·Ā = γ·a` and `G·B̄ = γ·b` follow from the congruences modulo `M`: `2‖G‖₁‖Ā‖∞ < M`, `2γ‖a‖∞ < M`, and the
/// same for `b`.
fn proved(cand: &Candidate, gamma: &BigInt, a: &[BigInt], b: &[BigInt]) -> bool {
    let g1 = zpoly::norm1(&cand.parts[0]);
    let fits = |v: BigInt| v.shl(1) < cand.modulus;
    fits(&g1 * &zpoly::norm_inf(&cand.parts[1]))
        && fits(&g1 * &zpoly::norm_inf(&cand.parts[2]))
        && fits(gamma * &zpoly::norm_inf(a))
        && fits(gamma * &zpoly::norm_inf(b))
}

/// The second candidate: the monic gcd `γ⁻¹·G mod M` by [`reconstruct`], and `Ā ≡ Ā_M·lc(G)⁻¹`, `B̄ ≡ B̄_M·lc(G)⁻¹`,
/// proved as in [`proved`] with `γ = 1`. `None` when a coefficient does not reconstruct or the proof does not hold yet.
fn reconstructed(cand: &Candidate, gamma: &BigInt, a: &[BigInt], b: &[BigInt]) -> Option<ZPoly> {
    let m = &cand.modulus;
    let g = reconstruct(&cand.parts[0], &gamma.mod_inverse(m)?, m)?;
    let inv_lc = g.last()?.mod_inverse(m)?;
    let cofactor = |p: &ZPoly| -> ZPoly {
        p.iter()
            .map(|x| symmetric((x * &inv_lc).checked_div_rem_euclid(m).expect("M > 0").1, m))
            .collect()
    };
    let scaled = Candidate {
        degree: cand.degree,
        modulus: m.clone(),
        parts: [g, cofactor(&cand.parts[1]), cofactor(&cand.parts[2])],
    };
    proved(&scaled, &BigInt::ONE, a, b).then(|| scaled.parts[0].clone())
}

/// The primitive polynomial (positive leading coefficient) whose monic form is `u·v mod m` coefficientwise, by rational
/// reconstruction: numerators and denominators below `N = 2^k` with `2N² < m` (unique when they exist), from Lehmer's
/// extended Euclid stopped at `N` (`rezanova-bigint`'s `ext_gcd_until`); `None` when a coefficient has no such fraction.
pub(crate) fn reconstruct(v: &[BigInt], u: &BigInt, m: &BigInt) -> Option<ZPoly> {
    Some(zpoly::primitive(&numerators(v, u, m)?).1)
}

/// The numerators over their common denominator of the fractions `n/d ≡ u·v_i mod m` (rational reconstruction as in
/// [`reconstruct`]), one per entry of `v` and in its order, neither trimmed nor made primitive; `None` when an entry has
/// no such fraction or its denominator shares a factor with `m`. With every denominator a unit, `D·u·v ≡ N (mod m)` for
/// the common denominator `D` and the numerators `N`, which the proofs of [`gcd`] and [`super::zbigcd`] need.
pub(crate) fn numerators(v: &[BigInt], u: &BigInt, m: &BigInt) -> Option<Vec<BigInt>> {
    let bound = BigInt::ONE.shl(m.bit_len().saturating_sub(2) / 2);
    let limit = &bound + &BigInt::ONE;
    let mut fractions = Vec::with_capacity(v.len());
    for x in v {
        let (_, monic) = (x * u).checked_div_rem_euclid(m)?;
        let stop = m.ext_gcd_until(&monic, &limit)?;
        let (n, d) = if stop.t.is_negative() {
            (-stop.r, -stop.t)
        } else {
            (stop.r, stop.t)
        };
        // a fraction stands for its residue only when its denominator is a unit modulo m (MCA Thm 5.26); otherwise the
        // congruences the proofs rest on hold only modulo part of m (found by the X1c planted faults)
        if d.is_zero() || d > bound || !n.gcd(&d).is_one() || !d.gcd(m).is_one() {
            return None;
        }
        fractions.push((n, d));
    }
    let mut den = BigInt::ONE;
    for (_, d) in &fractions {
        den = &den * &d.div_exact(&den.gcd(d)).expect("the gcd divides");
    }
    Some(
        fractions
            .iter()
            .map(|(n, d)| n * &den.div_exact(d).expect("a common multiple"))
            .collect(),
    )
}
