// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The greatest common divisor over Z[x, y], certified (X1 specification, X1c): Brown's dense modular algorithm (Brown
//! 1971, Algorithm M) with primes outside and points inside, closed by X1b's proof.
//!
//! **Contents.** `A = c_A(x)·a`, `B = c_B(x)·b` with `a`, `b` primitive in `y` (X1b's gcd on the contents);
//! `gcd(A, B) = gcd(c_A, c_B)·gcd(a, b)`, and `γ = gcd(lc_y a, lc_y b) ∈ Z[x]`.
//!
//! **One prime.** The `l` points of a coset ([`super::bigrid`]) on which neither `lc_y a` nor `lc_y b` vanishes; at
//! each, the monic gcd `ĝ` of the images with its cofactors (X1b's [`super::route::gcd_cofactors`]). The true gcd `g`
//! divides the images and keeps its degree there (`lc_y g | lc_y b`), so `deg ĝ ≥ deg_y g`, with equality unless the
//! point is a root of `R = Res_y(a/g, b/g)`. **One image of degree 0 proves `gcd(a, b) = 1`.** A coset is taken only when
//! every point gives the same degree; with `l > deg_x R` (Bézout's bound in total degrees, `tot a·tot b`), a prime not
//! dividing `cont(R)` always has a good point in a coset, so a coset of one degree has the true one, and at most
//! `deg_x R` cosets (and those meeting the guard) are passed over. Interpolation in `x` of `γ(x₀)·ĝ`, `ā/ĝ` and `b̄/ĝ`
//! gives `G̃ ≡ (γ/lc_y g)·g`, `Ā`, `B̄` with `G̃·Ā ≡ γ·a` and `G̃·B̄ ≡ γ·b` at the points.
//!
//! **The stop is a proof** (the round-4 review's corrections, checked in the notes): the congruences hold as
//! polynomials modulo each prime when `deg_x G̃ + deg_x Ā < l` (both sides of each coefficient agree at `l` points), and
//! over Z when `2‖G̃‖₁‖Ā‖∞ < M` and `2‖γ‖₁‖a‖∞ < M` (likewise for `b`). Then `pp_y(G̃)` divides `a` and `b` (Gauss's
//! lemma over Z[x]) with the `y`-degree of every image, at least `deg_y g`: it is the gcd. **A second candidate** when
//! `γ` is an integer (always for curves whose `y^d` coefficient is a constant, the dense ones): the monic gcd has
//! rational coefficients, found by X1b's rational reconstruction of `γ⁻¹·G̃`, and the same proof closes it with `γ = 1`.
//! The number of primes has a proven worst case (unlucky primes divide `cont(R)`); passing it is
//! [`Fault::PrimesExhausted`].

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use super::bigrid::{self, CosetPoints};
use super::bounds::{FRAC, bits, log2_upper};
use super::crt::{Combine, Moduli, symmetric};
use super::fastpoly::Fourier;
use super::fault::Fault;
use super::field::PrimeField;
use super::modular::{Image, images, moduli};
use super::poly::GcdCofactors;
use super::primes::{Prime, PrimeStream};
use super::route;
use super::zbipoly::{self, ZBiPoly};
use super::zgcd::{self, numerators};
use super::zpoly::{self, ZPoly};

/// The work at one prime. Inputs: the `ma + 1` coefficients of `a`, the `mb + 1` of `b`, then `γ`. Output: `[0]` when
/// a point proves coprimality; otherwise `[d, G̃ (d + 1 rows), Ā (ma − d + 1), B̄ (mb − d + 1)]`, each row `l` coefficients
/// in `x`; `None` when no coset of one degree was found within the proven count.
struct GcdImage {
    ma: usize,
    mb: usize,
    points: usize,
    cosets: u64,
}

impl Image for GcdImage {
    type Out = Option<Vec<u64>>;

    fn run<F: PrimeField>(&self, c: &mut Fourier<F>, x: &[Vec<F::Elem>]) -> Option<Vec<u64>> {
        let f = c.field;
        let (ma, mb, l) = (self.ma, self.mb, self.points);
        let (a, b, gamma) = (&x[..=ma], &x[ma + 1..=ma + 1 + mb], &x[ma + mb + 2]);
        let available = (c.prime.p - 1) / l.next_power_of_two() as u64;
        for t in 1..available.min(self.cosets + 1) {
            let pts = CosetPoints::with_t(f, c.prime, l, t);
            let (la, lb) = (pts.evaluate(&a[ma]), pts.evaluate(&b[mb]));
            if la.iter().chain(&lb).any(|&v| f.is_zero(v)) {
                continue; // the coset meets a root of a leading coefficient
            }
            let (ra, rb, rg) = (bigrid::rows(&pts, a), bigrid::rows(&pts, b), pts.evaluate(gamma));
            let mut images: Vec<GcdCofactors<F::Elem>> = Vec::with_capacity(l);
            let mut uniform = true;
            for s in 0..l {
                let img = route::gcd_cofactors(c, &bigrid::at_point(&ra, s), &bigrid::at_point(&rb, s));
                if img.0.len() == 1 {
                    return Some(vec![0]); // a point of degree 0 proves gcd(a, b) = 1
                }
                if images.first().is_some_and(|i| i.0.len() != img.0.len()) {
                    uniform = false;
                    break;
                }
                images.push(img);
            }
            if !uniform {
                continue;
            }
            let d = images[0].0.len() - 1;
            let mut out = vec![d as u64];
            let mut column = |at: &dyn Fn(usize) -> F::Elem| {
                let mut v: Vec<F::Elem> = (0..l).map(at).collect();
                pts.interpolate(&mut v);
                out.extend(v.iter().map(|&e| f.value(e)));
            };
            // G̃ = γ(x₀)·ĝ, then Ā = ā/ĝ, then B̄ = b̄/ĝ, coefficient by coefficient
            for (part, rows) in [d + 1, ma - d + 1, mb - d + 1].into_iter().enumerate() {
                for k in 0..rows {
                    column(&|s| {
                        let (g, ca, cb) = &images[s];
                        match part {
                            0 => f.mul(rg[s], g[k]),
                            1 => ca[k],
                            _ => cb[k],
                        }
                    });
                }
            }
            return Some(out);
        }
        None
    }
}

/// The candidate so far: its degree in `y`, the modulus and `G̃`, `Ā`, `B̄` (rows of `l` coefficients in `x`) in the
/// symmetric range.
struct Candidate {
    degree: usize,
    modulus: BigInt,
    parts: [ZBiPoly; 3],
}

/// `gcd(A, B)` over Z[x, y] with the leading coefficient (in `x`) of its leading coefficient in `y` positive; zero when
/// both are zero.
pub fn gcd(a: &[ZPoly], b: &[ZPoly]) -> Result<ZBiPoly, Fault> {
    gcd_proposing(a, b, zgcd::Proposals::Both)
}

/// [`gcd`] with the given candidates (for the tests: each is closed by its own proof).
#[doc(hidden)]
pub fn gcd_proposing(a: &[ZPoly], b: &[ZPoly], which: zgcd::Proposals) -> Result<ZBiPoly, Fault> {
    let (a, b) = (zbipoly::trimmed(a), zbipoly::trimmed(b));
    if a.is_empty() || b.is_empty() {
        let other = if a.is_empty() { b } else { a };
        let (u, pp) = zbipoly::primitive_y(&other)?;
        let sign = if u.last().is_some_and(BigInt::is_negative) {
            -1i64
        } else {
            1
        };
        return Ok(zbipoly::mul_x(&pp, &zpoly::scale(&u, &BigInt::from(sign))));
    }
    let (ca, a) = zbipoly::primitive_y(&a)?;
    let (cb, b) = zbipoly::primitive_y(&b)?;
    let c = zgcd::gcd(&ca, &cb)?;
    let (ma, mb) = (a.len() - 1, b.len() - 1);
    if ma == 0 || mb == 0 {
        return Ok(vec![c]);
    }
    let gamma = zgcd::gcd(&a[ma], &b[mb])?;
    let dx = zbipoly::degree_x(&a).max(zbipoly::degree_x(&b)).unwrap_or(0);
    let dg = gamma.len() - 1;
    // l > deg_x γ + deg_x a (the congruences become identities) and l > deg_x R (a good point in every coset)
    let (ta, tb) = (
        zbipoly::total_degree(&a).expect("nonzero"),
        zbipoly::total_degree(&b).expect("nonzero"),
    );
    let points = (dg + dx + 1).max(ta * tb + 1);
    let cosets =
        (zbipoly::degree_x(&a[ma..]).unwrap_or(0) + zbipoly::degree_x(&b[mb..]).unwrap_or(0) + ta * tb + 1) as u64;
    let guard = prime_guard(&a, &b, &gamma);
    let work = GcdImage { ma, mb, points, cosets };
    let avoid = &zpoly::content(&a[ma]) * &zpoly::content(&b[mb]);
    let inputs: Vec<&[BigInt]> = a
        .iter()
        .chain(&b)
        .map(Vec::as_slice)
        .chain([gamma.as_slice()])
        .collect();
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
        let Some(low) = imgs.iter().map(|(_, v)| v[0] as usize).min() else {
            continue;
        };
        if low == 0 {
            return Ok(vec![c]);
        }
        if best.as_ref().is_some_and(|x| low > x.degree) {
            continue;
        }
        if best.as_ref().is_some_and(|x| low < x.degree) {
            best = None;
        }
        let keep: Vec<&(Prime, Vec<u64>)> = imgs.iter().filter(|(_, v)| v[0] as usize == low).collect();
        let tree = Moduli::new(&moduli(&keep.iter().map(|(p, _)| *p).collect::<Vec<Prime>>()));
        let rows = [low + 1, ma - low + 1, mb - low + 1];
        let mut offset = 1;
        let parts: [ZBiPoly; 3] = core::array::from_fn(|k| {
            (0..rows[k])
                .map(|_| {
                    let row: ZPoly = (0..points)
                        .map(|i| tree.reconstruct(&keep.iter().map(|(_, v)| v[offset + i]).collect::<Vec<u64>>()))
                        .collect();
                    offset += points;
                    row
                })
                .collect()
        });
        let cand = match best.take() {
            None => Candidate {
                degree: low,
                modulus: tree.product().clone(),
                parts,
            },
            Some(old) => {
                let step = Combine::new(&old.modulus, tree.product());
                let joined: [ZBiPoly; 3] = core::array::from_fn(|k| {
                    old.parts[k]
                        .iter()
                        .zip(&parts[k])
                        .map(|(x, y)| x.iter().zip(y).map(|(u, v)| step.apply(u, v)).collect())
                        .collect()
                });
                Candidate {
                    degree: low,
                    modulus: step.product().clone(),
                    parts: joined,
                }
            }
        };
        if identities(&cand, points)
            && let Some(g) = closed(&cand, &gamma, &a, &b, which)?
        {
            return Ok(zbipoly::mul_x(&g, &c));
        }
        best = Some(cand);
    }
}

/// The parts trimmed (the rows have `l` coefficients, most of them zero at the top).
fn trimmed_parts(cand: &Candidate) -> [ZBiPoly; 3] {
    core::array::from_fn(|k| zbipoly::trimmed(&cand.parts[k]))
}

/// Whether the congruences at the points are identities modulo each prime: `deg_x G̃ + deg_x Ā < l`, likewise `B̄`.
fn identities(cand: &Candidate, points: usize) -> bool {
    let [g, ca, cb] = trimmed_parts(cand);
    let d = |p: &ZBiPoly| zbipoly::degree_x(p).unwrap_or(0);
    d(&g) + d(&ca) < points && d(&g) + d(&cb) < points
}

/// The proven gcd from the candidate, or `None` while the proofs do not hold yet.
fn closed(
    cand: &Candidate,
    gamma: &[BigInt],
    a: &ZBiPoly,
    b: &ZBiPoly,
    which: zgcd::Proposals,
) -> Result<Option<ZBiPoly>, Fault> {
    let m = &cand.modulus;
    let [g, ca, cb] = trimmed_parts(cand);
    let fits = |v: BigInt| v.shl(1) < *m;
    let g1 = zbipoly::norm1(&g);
    let gamma1 = zpoly::norm1(gamma);
    if which != zgcd::Proposals::Reconstructed
        && fits(&g1 * &zbipoly::norm_inf(&ca))
        && fits(&g1 * &zbipoly::norm_inf(&cb))
        && fits(&gamma1 * &zbipoly::norm_inf(a))
        && fits(&gamma1 * &zbipoly::norm_inf(b))
    {
        return Ok(Some(zbipoly::primitive_y(&g)?.1));
    }
    if which == zgcd::Proposals::Scaled || gamma.len() != 1 {
        return Ok(None);
    }
    // the monic gcd by rational reconstruction of γ⁻¹·G̃ (γ an integer), then the same proof with γ = 1
    let Some(u) = gamma[0].mod_inverse(m) else {
        return Ok(None);
    };
    let flat: Vec<BigInt> = cand.parts[0].iter().flatten().cloned().collect();
    let Some(nums) = numerators(&flat, &u, m) else {
        return Ok(None);
    };
    let w = cand.parts[0][0].len();
    let (_, gr) = zbipoly::primitive_z(&zbipoly::trimmed(
        &nums.chunks(w).map(<[BigInt]>::to_vec).collect::<ZBiPoly>(),
    ));
    let Some(lead) = gr.last().and_then(|c| c.last()).cloned() else {
        return Ok(None);
    };
    if gr.last().map(Vec::len) != Some(1) {
        return Ok(None); // the monic gcd's y-leading coefficient is 1: its multiple must be a constant
    }
    let Some(inv) = lead.mod_inverse(m) else {
        return Ok(None);
    };
    let cofactor = |p: &ZBiPoly| -> ZBiPoly {
        zbipoly::trimmed(
            &p.iter()
                .map(|row| {
                    row.iter()
                        .map(|x| symmetric((x * &inv).checked_div_rem_euclid(m).expect("M > 0").1, m))
                        .collect()
                })
                .collect::<ZBiPoly>(),
        )
    };
    let (ra, rb) = (cofactor(&ca), cofactor(&cb));
    let g1 = zbipoly::norm1(&gr);
    let proved = fits(&g1 * &zbipoly::norm_inf(&ra))
        && fits(&g1 * &zbipoly::norm_inf(&rb))
        && fits(zbipoly::norm_inf(a))
        && fits(zbipoly::norm_inf(b));
    Ok(proved.then_some(gr))
}

/// The proven worst case, in primes of at least 30 bits (fixed-point logarithms throughout).
/// - **Factors.** A factor `h` of `a` maps by `y = z^K` (`K = deg_x a + 1`, above the `x`-degree of any factor) to a
///   factor of a polynomial of degree at most `K·deg_y a + deg_x a`, so Mignotte gives `‖h‖∞ ≤ 2^{that}·‖a‖₂ = 2^f`; with
///   at most `2^t` terms (`t = log₂((deg_x a + 1)(deg_y a + 1))`), `‖h‖₁ ≤ 2^{t+f}`, and every coefficient of `y^k` in it
///   has one-norm at most `2^{t+f}`. The factor `γ/lc_y g` of `γ` has `‖·‖₁ ≤ 2^{c}`, `c = log₂(deg γ + 1) + deg γ +
///   log₂‖γ‖₂`.
/// - **The stop** holds once `M > 2‖G̃‖₁‖Ā‖∞` with `‖G̃‖₁ ≤ 2^{c + t + f}` and `‖Ā‖∞ = ‖lc_y g·(a/g)‖∞ ≤ 2^{t + f + f}`,
///   and `M > 2‖γ‖₁‖a‖∞`.
/// - **Unlucky primes** divide a coefficient of `R = Res_y(a/g, b/g)`: Goldstein and Graham with at most `deg_y b` rows of
///   `a/g` (each of `deg_y a + 1` entries of one-norm at most `2^{t+f}`) and `deg_y a` rows of `b/g`.
fn prime_guard(a: &ZBiPoly, b: &ZBiPoly, gamma: &[BigInt]) -> u64 {
    let one = 1u64 << FRAC;
    let lg = |v: u64| log2_upper(&BigInt::from(v.max(1)));
    let (ma, mb) = (a.len() as u64 - 1, b.len() as u64 - 1);
    let factor_bits = |p: &ZBiPoly| -> u64 {
        let dx = zbipoly::degree_x(p).unwrap_or(0) as u64;
        let deg = (dx + 1) * (p.len() as u64 - 1) + dx;
        let n2 = p.iter().fold(BigInt::ZERO, |s, c| s + zpoly::norm2_squared(c));
        (deg << FRAC) + log2_upper(&n2).div_ceil(2)
    };
    let terms = |p: &ZBiPoly| lg((zbipoly::degree_x(p).unwrap_or(0) as u64 + 1) * p.len() as u64);
    let f = factor_bits(a).max(factor_bits(b));
    let t = terms(a).max(terms(b));
    let dg = gamma.len() as u64 - 1;
    let c = lg(dg + 1) + (dg << FRAC) + log2_upper(&zpoly::norm2_squared(gamma)).div_ceil(2);
    let stop = one + c + (t + f) + (t + f + f);
    let direct = one + log2_upper(&zpoly::norm1(gamma)) + log2_upper(&zbipoly::norm_inf(a).max(zbipoly::norm_inf(b)));
    let need = stop.max(direct);
    let unlucky = (mb * (lg(ma + 1) + 2 * (t + f)) + ma * (lg(mb + 1) + 2 * (t + f))).div_ceil(2);
    (bits(need) + bits(unlucky)) / 30 + 4
}
