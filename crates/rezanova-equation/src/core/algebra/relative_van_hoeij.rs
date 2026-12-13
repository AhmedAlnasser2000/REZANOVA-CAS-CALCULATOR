// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2b: a relative van Hoeij algorithm over a number field K = ℚ(θ), after Belabas (J. Symbolic Comput. 37, 2004)
//! with the coefficients of the logarithmic derivative of Belabas–van Hoeij–Klüners–Steel (JTNB 21, 2009), on W2a's
//! lattice, cut and recombiner (`docs/architecture/equation/w2-spec.md` §5.2).
//!
//! **Integrality.** θ′ = ℓθ, with ℓ the leading coefficient of θ's primitive minimal polynomial, is a root of the
//! monic integer polynomial M. f (monic over K) is scaled to F = D·f with coefficients in ℤ[θ′] and lc(F) = D ∈ ℤ.
//! For every monic K-factor g of f, F·g′/g has coefficients in O_K (BHKS Lemma 3.1), and M′(θ′)·O_K ⊆ ℤ[θ′] (Euler's
//! lemma: the trace dual of ℤ[θ′] is M′(θ′)⁻¹ℤ[θ′]), so M′(θ′)·F·g′/g has coefficients in ℤ[θ′]. Likewise
//! D·g ∈ O_K[y] (Gauss's lemma for content ideals), so M′(θ′)·D·g ∈ ℤ[θ′][y]. These two multipliers are the review's
//! correction C1: without them a true factor's vector need not be short and the cut could drop it.
//!
//! **The prime.** 𝔭 = (p, θ′ − r) of degree one: M square-free mod p, r a root of M mod p, D ≢ 0 and F mod 𝔭
//! square-free. Several are sampled; the one with the fewest modular factors is kept, and Musser's degree sets are
//! intersected, which proves irreducibility when only degrees 0 and n remain.
//!
//! **Lifting.** r is lifted to r_a mod p^a by Newton's method; F's image under θ′ ↦ r_a in (ℤ/p^aℤ)[y] is lifted with
//! W2a's `hensel_lift_exponent`.
//!
//! **The bounds.** With R a root bound of M and B₁ = Σ |F_{i,j}|·R^j ≥ ‖F^σ‖₁ for every embedding σ:
//! - by Lagrange interpolation over the embeddings, β = M′(θ′)·α ∈ ℤ[θ′] has power-basis polynomial
//!   Σ_s σ_s(α)·M(z)/(z − σ_s θ′), and every coefficient of M(z)/(z − ρ) is at most ‖M‖₁ (W2a's argument), so each
//!   coordinate of β is at most ‖M‖₁·Σ_s |σ_s(α)|;
//! - a CLD coefficient α of F satisfies |σ(α)| ≤ n·‖F^σ‖₁ (W2a's bound), so its coordinates are at most
//!   B_coord = d·n·‖M‖₁·B₁;
//! - a coefficient of D·g satisfies |σ(D·g_k)| ≤ 2ⁿ·‖F^σ‖₁ (Mignotte), so the rebuilt coordinates are at most
//!   B_rebuild = d·2ⁿ·‖M‖₁·B₁.
//!
//! **The lattice.** B is an LLL-reduced basis of 𝔭^a ∩ ℤ[θ′] (rows p^a·e₀ and θ′^k − r_a^k), and A = p^a·B⁻¹ is an
//! integer matrix. A residue w mod p^a stands for the class of w·e₀; for a true factor, the CLD classes sum to
//! β mod 𝔭^a, so Σ_{i∈S} w_i·A₀ᵤ ≡ (β·A)ᵤ (mod p^a) with |(β·A)ᵤ| ≤ Gᵤ = B_coord·Σ_k |A_{k,u}|. Each pair (CLD
//! coefficient j, coordinate u) is then one of W2a's columns, with modulus p^a and bound Gᵤ, scaled and cut as there.
//!
//! **The rebuild.** A part's product times M′(r_a)·D gives residues of M′(θ′)·D·g; each is rounded against B
//! (Belabas's Lemma 3.7), which recovers it exactly once p^a > 2·B_rebuild·maxᵤ Σ_k |A_{k,u}|. Every candidate is
//! proved by exact division in K[y]; a failed rebuild only means more columns or precision.

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::QQ;
use crate::core::algebra::finite_field::{
    Fp, fp_distinct_degree, fp_equal_degree, fp_factor_square_free, fp_from_big, fp_is_square_free, fp_monic,
};
use crate::core::algebra::hensel::{Zm, hensel_lift_exponent, mul};
use crate::core::algebra::integer::{iadd, iextgcd, imul, ipow, irem, isub};
use crate::core::algebra::lattice_cut::{Bound, cut_certified, cut_exact};
use crate::core::algebra::lll::lll_integral;
use crate::core::algebra::lll_float::{lll_float, precision_for};
use crate::core::algebra::modular::{mul_mod, residue, word_prime};
use crate::core::algebra::number_field::{K, KPoly, NumberField};
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::polynomial_division::rational_to_primitive;
use crate::core::algebra::rational::{Rational, r_from_integer, r_multiply, rational};
use crate::core::algebra::van_hoeij::{KEEP, LllKind, SLACK, clds, partition, scale_down, symmetric};
use crate::core::execution::{Code, Ctx, EqError, Res, demand};

/// Degree-one primes compared when choosing the one with the fewest modular factors (affects only speed).
const PRIME_SAMPLES: usize = 3;

/// The integral generator θ′ = ℓθ and its monic integer minimal polynomial M.
struct Integral {
    ell: BigInt,
    big_m: Vec<BigInt>,
    norm1: BigInt,
    root_bound: BigInt,
    /// M′(θ′) as an element of K.
    derivative: K,
}

fn integral(ctx: &mut Ctx, k: &NumberField) -> Res<Integral> {
    let (_, mut m) = rational_to_primitive(ctx, &k.m)?;
    if poly::leading(&m)?.is_negative() {
        m = poly::neg::<crate::core::algebra::domain::ZZ>(ctx, &m)?;
    }
    let d = m.len() - 1;
    let ell = m[d].clone();
    let mut big_m = Vec::with_capacity(d + 1);
    for (i, c) in m.iter().enumerate() {
        if i == d {
            big_m.push(BigInt::ONE);
        } else {
            let power = ipow(ctx, &ell, (d - 1 - i) as u64)?;
            big_m.push(imul(ctx, c, &power)?);
        }
    }
    let mut norm1 = BigInt::ZERO;
    let mut largest = BigInt::ZERO;
    for (i, c) in big_m.iter().enumerate() {
        norm1 = iadd(ctx, &norm1, &c.abs())?;
        if i < d && c.abs() > largest {
            largest = c.abs();
        }
    }
    let root_bound = iadd(ctx, &largest, &BigInt::ONE)?;
    // M′(θ′) = Σ i·Mᵢ·θ′^(i−1) = Σ i·Mᵢ·ℓ^(i−1)·θ^(i−1).
    let mut derivative = Vec::with_capacity(d);
    for (i, c) in big_m.iter().enumerate().skip(1) {
        let power = ipow(ctx, &ell, (i - 1) as u64)?;
        let t = imul(ctx, c, &power)?;
        let t = imul(ctx, &t, &BigInt::from(i as u64))?;
        derivative.push(r_from_integer(ctx, &t)?);
    }
    let derivative = poly::make::<QQ>(ctx, derivative)?;
    let derivative = k.reduce(ctx, &derivative)?;
    Ok(Integral {
        ell,
        big_m,
        norm1,
        root_bound,
        derivative,
    })
}

/// F = D·f in θ′ coordinates: coefficient i is the integer vector of F_i in the basis 1, θ′, …, θ′^(d−1).
struct Scaled {
    lc: BigInt,
    coefficients: Vec<Vec<BigInt>>,
    /// B₁ = Σ |F_{i,j}|·R^j.
    b1: BigInt,
}

fn scaled(ctx: &mut Ctx, k: &NumberField, it: &Integral, f: &[K]) -> Res<Scaled> {
    let d = k.degree();
    // θ^j = θ′^j / ℓ^j: coordinate j of an element is its j-th coefficient divided by ℓ^j.
    let mut rows: Vec<Vec<Rational>> = Vec::with_capacity(f.len());
    let mut lcm = BigInt::ONE;
    for c in f {
        let mut row = Vec::with_capacity(d);
        for j in 0..d {
            let a = c.get(j).cloned().unwrap_or(Rational::integer(BigInt::ZERO));
            let power = ipow(ctx, &it.ell, j as u64)?;
            let den = imul(ctx, &a.den, &power)?;
            let q = rational(ctx, a.num.clone(), den)?;
            if !q.den.is_one() {
                let g = crate::core::algebra::integer::igcd(ctx, &lcm, &q.den)?;
                let t = imul(ctx, &lcm, &q.den)?;
                lcm = crate::core::algebra::integer::iexact(ctx, &t, &g)?;
            }
            row.push(q);
        }
        rows.push(row);
    }
    let mut coefficients = Vec::with_capacity(rows.len());
    let mut b1 = BigInt::ZERO;
    for row in &rows {
        let mut ints = Vec::with_capacity(d);
        let mut power = BigInt::ONE;
        for q in row {
            let t = imul(ctx, &q.num, &lcm)?;
            let v = crate::core::algebra::integer::iexact(ctx, &t, &q.den)?;
            let term = imul(ctx, &v.abs(), &power)?;
            b1 = iadd(ctx, &b1, &term)?;
            power = imul(ctx, &power, &it.root_bound)?;
            ints.push(v);
        }
        coefficients.push(ints);
    }
    Ok(Scaled {
        lc: lcm,
        coefficients,
        b1,
    })
}

/// F's image under θ′ ↦ r in F_p[y].
fn image_mod_p(ctx: &mut Ctx, sc: &Scaled, r: u64, p: u64) -> Res<Fp> {
    let mut out = Vec::with_capacity(sc.coefficients.len());
    for c in &sc.coefficients {
        let mut acc = 0u64;
        let mut power = 1u64;
        for x in c {
            let v = residue(ctx, x, p)?;
            acc = (acc + mul_mod(v, power, p)) % p;
            power = mul_mod(power, r, p);
        }
        out.push(acc);
    }
    Ok(crate::core::algebra::finite_field::fp_trim(out))
}

/// F's image under θ′ ↦ r_a in (ℤ/p^aℤ)[y], residues in [0, p^a).
fn image_mod(ctx: &mut Ctx, sc: &Scaled, ra: &BigInt, pa: &BigInt) -> Res<Vec<BigInt>> {
    let mut out = Vec::with_capacity(sc.coefficients.len());
    for c in &sc.coefficients {
        let mut acc = BigInt::ZERO;
        let mut power = BigInt::ONE;
        for x in c {
            let t = imul(ctx, x, &power)?;
            acc = iadd(ctx, &acc, &t)?;
            power = imul(ctx, &power, ra)?;
            power = irem(ctx, &power, pa)?;
        }
        let mut v = irem(ctx, &acc, pa)?;
        if v.is_negative() {
            v = iadd(ctx, &v, pa)?;
        }
        out.push(v);
    }
    Ok(out)
}

/// A degree-one prime and the modular factorization of F there.
struct Choice {
    p: u64,
    r: u64,
    factors: Vec<Fp>,
}

/// The roots of M modulo p, when M is square-free there.
fn roots_mod_p(ctx: &mut Ctx, big_m: &[BigInt], p: u64) -> Res<Vec<u64>> {
    let mp = fp_from_big(ctx, big_m, p)?;
    if mp.len() != big_m.len() || !fp_is_square_free(ctx, &mp, p)? {
        return Ok(Vec::new());
    }
    let mut roots = Vec::new();
    for (g, degree) in fp_distinct_degree(ctx, &mp, p)? {
        if degree != 1 {
            continue;
        }
        let linear = if g.len() == 2 {
            vec![g]
        } else {
            fp_equal_degree(ctx, &g, 1, p)?
        };
        for l in linear {
            let l = fp_monic(ctx, &l, p)?;
            roots.push((p - l[0] % p) % p);
        }
    }
    roots.sort_unstable();
    Ok(roots)
}

/// Samples degree-one primes; `None` when irreducibility is proved (one modular factor, or degree sets).
fn choose(ctx: &mut Ctx, it: &Integral, sc: &Scaled, n: usize) -> Res<Option<Choice>> {
    let mut possible = vec![true; n + 1];
    let mut best: Option<Choice> = None;
    let mut sampled = 0;
    let mut index = 0;
    while sampled < PRIME_SAMPLES {
        ctx.tick(1)?;
        let Some(p) = word_prime(ctx, index)? else { break };
        index += 1;
        if irem(ctx, &sc.lc, &BigInt::from(p))?.is_zero() {
            continue;
        }
        for r in roots_mod_p(ctx, &it.big_m, p)? {
            let image = image_mod_p(ctx, sc, r, p)?;
            if image.len() != n + 1 {
                continue;
            }
            let monic = fp_monic(ctx, &image, p)?;
            if !fp_is_square_free(ctx, &monic, p)? {
                continue;
            }
            let factors = fp_factor_square_free(ctx, &monic, p)?;
            if factors.len() == 1 {
                return Ok(None);
            }
            let mut sums = vec![false; n + 1];
            sums[0] = true;
            for g in &factors {
                let dg = g.len() - 1;
                for s in (dg..=n).rev() {
                    sums[s] = sums[s] || sums[s - dg];
                }
            }
            for (k, ok) in possible.iter_mut().enumerate() {
                *ok = *ok && sums[k];
            }
            if best.as_ref().is_none_or(|b| factors.len() < b.factors.len()) {
                best = Some(Choice { p, r, factors });
            }
            sampled += 1;
            break;
        }
    }
    if possible.iter().filter(|&&b| b).count() == 2 {
        return Ok(None);
    }
    best.map(Some).ok_or(EqError {
        code: Code::VerificationFailed,
        reason: "no degree-one prime for the relative van Hoeij",
    })
}

/// r lifted to the root of M modulo p^a congruent to it, by Newton's method.
fn lift_root(ctx: &mut Ctx, big_m: &[BigInt], r: u64, p: u64, a: u64) -> Res<BigInt> {
    let base = BigInt::from(p);
    let mut ra = BigInt::from(r);
    let mut e = 1u64;
    while e < a {
        e = (2 * e).min(a);
        let modulus = ipow(ctx, &base, e)?;
        let mut value = BigInt::ZERO;
        let mut slope = BigInt::ZERO;
        for (i, c) in big_m.iter().enumerate().rev() {
            // Horner for M and M′ together.
            slope = imul(ctx, &slope, &ra)?;
            slope = iadd(ctx, &slope, &value)?;
            value = imul(ctx, &value, &ra)?;
            value = iadd(ctx, &value, c)?;
            let _ = i;
        }
        let value = irem(ctx, &value, &modulus)?;
        let slope = irem(ctx, &slope, &modulus)?;
        let (g, s, _) = iextgcd(ctx, &slope, &modulus)?;
        demand(g.is_one(), Code::VerificationFailed, "a simple root modulo p")?;
        let step = imul(ctx, &value, &s)?;
        ra = isub(ctx, &ra, &step)?;
        ra = irem(ctx, &ra, &modulus)?;
        if ra.is_negative() {
            ra = iadd(ctx, &ra, &modulus)?;
        }
    }
    Ok(ra)
}

/// The lattice 𝔭^a ∩ ℤ[θ′]: an LLL-reduced basis B (rows), A = p^a·B⁻¹, and the column sums Σ_k |A_{k,u}|.
struct Ideal {
    pa: BigInt,
    ra: BigInt,
    basis: Vec<Vec<BigInt>>,
    a: Vec<Vec<BigInt>>,
    column_l1: Vec<BigInt>,
}

fn ideal(ctx: &mut Ctx, it: &Integral, p: u64, r: u64, a: u64) -> Res<Ideal> {
    let d = it.big_m.len() - 1;
    let pa = ipow(ctx, &BigInt::from(p), a)?;
    let ra = lift_root(ctx, &it.big_m, r, p, a)?;
    let mut rows = Vec::with_capacity(d);
    let mut first = vec![BigInt::ZERO; d];
    first[0] = pa.clone();
    rows.push(first);
    let mut power = BigInt::ONE;
    for kk in 1..d {
        power = imul(ctx, &power, &ra)?;
        power = irem(ctx, &power, &pa)?;
        let mut row = vec![BigInt::ZERO; d];
        row[0] = -&power;
        row[kk] = BigInt::ONE;
        rows.push(row);
    }
    let basis = if d == 1 {
        rows
    } else {
        lll_integral(ctx, rows, (99, 100), false)?.basis
    };
    // B⁻¹ by Gauss–Jordan over ℚ, then A = p^a·B⁻¹ in integers.
    let mut m: Vec<Vec<Rational>> = Vec::with_capacity(d);
    for (i, row) in basis.iter().enumerate() {
        let mut out = Vec::with_capacity(2 * d);
        for x in row {
            out.push(r_from_integer(ctx, x)?);
        }
        for j in 0..d {
            out.push(r_from_integer(ctx, &BigInt::from(u64::from(i == j)))?);
        }
        m.push(out);
    }
    for col in 0..d {
        ctx.tick(1)?;
        let pivot = (col..d).find(|&i| !m[i][col].num.is_zero()).ok_or(EqError {
            code: Code::VerificationFailed,
            reason: "a basis of the ideal is invertible",
        })?;
        m.swap(col, pivot);
        let inv = crate::core::algebra::rational::r_inverse(ctx, &m[col][col])?;
        for x in m[col].iter_mut() {
            *x = r_multiply(ctx, x, &inv)?;
        }
        for i in 0..d {
            if i == col || m[i][col].num.is_zero() {
                continue;
            }
            let factor = m[i][col].clone();
            for j in 0..2 * d {
                let t = r_multiply(ctx, &factor, &m[col][j])?;
                m[i][j] = crate::core::algebra::rational::r_subtract(ctx, &m[i][j], &t)?;
            }
        }
    }
    let pa_q = r_from_integer(ctx, &pa)?;
    let mut a_matrix = Vec::with_capacity(d);
    for row in &m {
        let mut out = Vec::with_capacity(d);
        for x in &row[d..] {
            let v = r_multiply(ctx, x, &pa_q)?;
            demand(v.den.is_one(), Code::VerificationFailed, "p^a·B⁻¹ is integral")?;
            out.push(v.num);
        }
        a_matrix.push(out);
    }
    let mut column_l1 = vec![BigInt::ZERO; d];
    for row in &a_matrix {
        for (u, x) in row.iter().enumerate() {
            column_l1[u] = iadd(ctx, &column_l1[u], &x.abs())?;
        }
    }
    Ok(Ideal {
        pa,
        ra,
        basis,
        a: a_matrix,
        column_l1,
    })
}

/// The smallest ideal lattice, from exponent `a` up, with p^a > target·maxᵤ Σ_k |A_{k,u}|.
fn ideal_above(ctx: &mut Ctx, it: &Integral, choice: &Choice, mut a: u64, target: &BigInt) -> Res<Ideal> {
    loop {
        ctx.tick(1)?;
        let lattice = ideal(ctx, it, choice.p, choice.r, a)?;
        let largest = lattice.column_l1.iter().max().cloned().unwrap_or(BigInt::ONE);
        let need = imul(ctx, target, &largest)?;
        if lattice.pa > need {
            return Ok(lattice);
        }
        a += (a / 2).max(1);
    }
}

/// The element of ℤ[θ′] congruent to w·e₀ in the fundamental domain of B (Belabas's Lemma 3.7), as an element of K.
fn rebuild(ctx: &mut Ctx, k: &NumberField, it: &Integral, lattice: &Ideal, w: &BigInt) -> Res<K> {
    let d = lattice.basis.len();
    let mut v = vec![BigInt::ZERO; d];
    v[0] = w.clone();
    for u in 0..d {
        let x = imul(ctx, w, &lattice.a[0][u])?;
        let q = scale_round(ctx, &x, &lattice.pa)?;
        if q.is_zero() {
            continue;
        }
        for (j, b) in lattice.basis[u].iter().enumerate() {
            let t = imul(ctx, &q, b)?;
            v[j] = isub(ctx, &v[j], &t)?;
        }
    }
    let mut out = Vec::with_capacity(d);
    for (j, x) in v.iter().enumerate() {
        let power = ipow(ctx, &it.ell, j as u64)?;
        let t = imul(ctx, x, &power)?;
        out.push(r_from_integer(ctx, &t)?);
    }
    let e = poly::make::<QQ>(ctx, out)?;
    k.reduce(ctx, &e)
}

/// round(x / m) for m > 0, halves away from zero.
fn scale_round(ctx: &mut Ctx, x: &BigInt, m: &BigInt) -> Res<BigInt> {
    let magnitude = x.abs();
    let twice = iadd(ctx, &magnitude, &magnitude)?;
    let shifted = iadd(ctx, &twice, m)?;
    let two_m = iadd(ctx, m, m)?;
    let q = crate::core::algebra::integer::iquot(ctx, &shifted, &two_m)?;
    Ok(if x.is_negative() { -&q } else { q })
}

/// The monic candidate factor of a part, rebuilt from its lifted factors; `None` when it is not one.
#[allow(clippy::too_many_arguments)]
fn candidate(
    ctx: &mut Ctx,
    k: &NumberField,
    it: &Integral,
    sc: &Scaled,
    lattice: &Ideal,
    lifted: &[Zm],
    part: &[usize],
    multiplier_inverse: &K,
) -> Res<Option<KPoly>> {
    let pa = &lattice.pa;
    // M′(r_a)·D mod p^a.
    let mut mu = BigInt::ZERO;
    for (i, c) in it.big_m.iter().enumerate().rev().take(it.big_m.len() - 1) {
        mu = imul(ctx, &mu, &lattice.ra)?;
        let t = imul(ctx, c, &BigInt::from(i as u64))?;
        mu = iadd(ctx, &mu, &t)?;
        mu = irem(ctx, &mu, pa)?;
    }
    mu = imul(ctx, &mu, &sc.lc)?;
    mu = irem(ctx, &mu, pa)?;
    let mut product: Zm = vec![BigInt::ONE];
    for &i in part {
        product = mul(ctx, &product, &lifted[i], pa)?;
    }
    let mut g: KPoly = Vec::with_capacity(product.len());
    for c in &product {
        let w = imul(ctx, c, &mu)?;
        let w = symmetric(ctx, &w, pa)?;
        let e = rebuild(ctx, k, it, lattice, &w)?;
        g.push(k.mul(ctx, &e, multiplier_inverse)?);
    }
    let g = k.trim(&g);
    if g.len() < 2 {
        return Ok(None);
    }
    let one = poly::one::<QQ>(ctx)?;
    if g[g.len() - 1] != one {
        return Ok(None);
    }
    Ok(Some(g))
}

/// Proves a partition: every part rebuilt and dividing the rest exactly; the factors, or `None`.
#[allow(clippy::too_many_arguments)]
fn prove_parts(
    ctx: &mut Ctx,
    k: &NumberField,
    it: &Integral,
    sc: &Scaled,
    lattice: &Ideal,
    lifted: &[Zm],
    parts: &[Vec<usize>],
    rest: &[K],
    multiplier_inverse: &K,
) -> Res<Option<Vec<KPoly>>> {
    let mut remaining = rest.to_vec();
    let mut out = Vec::with_capacity(parts.len());
    for part in parts {
        ctx.tick(1)?;
        let Some(g) = candidate(ctx, k, it, sc, lattice, lifted, part, multiplier_inverse)? else {
            return Ok(None);
        };
        let (q, r) = k.divide(ctx, &remaining, &g)?;
        if !r.is_empty() {
            return Ok(None);
        }
        remaining = q;
        out.push(g);
    }
    if remaining.len() != 1 {
        return Ok(None);
    }
    Ok(Some(out))
}

/// The context of one polynomial's recombination.
struct Problem<'a> {
    k: &'a NumberField,
    it: &'a Integral,
    choice: &'a Choice,
    kind: LllKind,
}

enum Attempt {
    Factors(Vec<KPoly>),
    Lift,
}

/// One attempt: columns (CLD coefficient j, coordinate u) fed until a partition is proved.
fn attempt(ctx: &mut Ctx, pr: &Problem, rest: &[K], modular: &[Fp], a: u64) -> Res<Attempt> {
    let (k, it) = (pr.k, pr.it);
    let d = k.degree();
    let n = rest.len() - 1;
    let r = modular.len();
    let sc = scaled(ctx, k, it, rest)?;
    let b_coord = {
        let t = imul(ctx, &BigInt::from((d * n) as u64), &it.norm1)?;
        imul(ctx, &t, &sc.b1)?
    };
    let target = b_coord.shl(2 * r as u64 + SLACK);
    let lattice = ideal_above(ctx, it, pr.choice, a, &target)?;
    let image = image_mod(ctx, &sc, &lattice.ra, &lattice.pa)?;
    let exponent = {
        let mut e = 0u64;
        let mut x = BigInt::ONE;
        let base = BigInt::from(pr.choice.p);
        while x < lattice.pa {
            x = imul(ctx, &x, &base)?;
            e += 1;
        }
        e
    };
    let (lifted, pa) = hensel_lift_exponent(ctx, &image, modular, pr.choice.p, exponent)?;
    demand(pa == lattice.pa, Code::VerificationFailed, "the lifting modulus")?;
    let multiplier = {
        let lc = r_from_integer(ctx, &sc.lc)?;
        let dk = k.rational(ctx, &lc)?;
        k.mul(ctx, &it.derivative, &dk)?
    };
    let multiplier_inverse = k.inverse(ctx, &multiplier)?;
    let c = clds(ctx, &image, &lifted, &pa)?;
    // M′(r_a) mod p^a.
    let mut mu = BigInt::ZERO;
    for (i, coefficient) in it.big_m.iter().enumerate().rev().take(it.big_m.len() - 1) {
        mu = imul(ctx, &mu, &lattice.ra)?;
        let t = imul(ctx, coefficient, &BigInt::from(i as u64))?;
        mu = iadd(ctx, &mu, &t)?;
        mu = irem(ctx, &mu, &pa)?;
    }
    let mut basis: Vec<Vec<BigInt>> = (0..r)
        .map(|i| (0..r).map(|j| BigInt::from(u64::from(i == j))).collect())
        .collect();
    let mut bound = BigInt::from(r as u64);
    let order = (0..n).map(|j| if j % 2 == 0 { j / 2 } else { n - 1 - j / 2 });
    let mut high: Option<(Ideal, Vec<Zm>, Scaled)> = None;
    for j in order {
        ctx.tick(1)?;
        for u in 0..d {
            let g_u = imul(ctx, &b_coord, &lattice.column_l1[u])?;
            let t = g_u.bit_len().saturating_sub(KEEP);
            let beta = &(&g_u.shr_floor(t) + &BigInt::ONE) + &BigInt::from((3 * r as u64 + 1).div_ceil(4));
            let beta2 = imul(ctx, &beta, &beta)?;
            let mut column = Vec::with_capacity(r);
            for row in &c {
                let w = imul(ctx, &row[j], &mu)?;
                let w = imul(ctx, &w, &lattice.a[0][u])?;
                let w = symmetric(ctx, &w, &pa)?;
                column.push(scale_down(&w, t));
            }
            for v in basis.iter_mut() {
                let mut s = BigInt::ZERO;
                for (vi, ci) in v[..r].iter().zip(&column) {
                    let p = imul(ctx, vi, ci)?;
                    s = iadd(ctx, &s, &p)?;
                }
                v.push(s);
            }
            let width = basis[0].len();
            let mut modulus = vec![BigInt::ZERO; width];
            modulus[width - 1] = scale_down(&pa, t);
            basis.push(modulus);
            bound = iadd(ctx, &bound, &beta2)?;
        }
        let cut_bound = Bound {
            num: bound.clone(),
            den: BigInt::ONE,
        };
        let keep = match pr.kind {
            LllKind::Integral => {
                let red = lll_integral(ctx, basis, (99, 100), false)?;
                let keep = cut_exact(ctx, &red.d, &cut_bound)?;
                basis = red.basis;
                keep
            }
            LllKind::Float => {
                let red = lll_float(ctx, basis, false)?;
                let prec = precision_for(red.basis.len());
                let keep = cut_certified(ctx, &red.basis, &cut_bound, prec)?;
                basis = red.basis;
                keep
            }
        };
        demand(keep >= 1, Code::VerificationFailed, "the cut left no vector")?;
        basis.truncate(keep);
        let Some(parts) = partition(ctx, &basis, r)? else {
            continue;
        };
        if let Some(found) = prove_parts(ctx, k, it, &sc, &lattice, &lifted, &parts, rest, &multiplier_inverse)? {
            return Ok(Attempt::Factors(found));
        }
        // Once at the rebuild precision, where every true factor rebuilds exactly.
        if high.is_none() {
            let rebuild_bound = {
                let t = imul(ctx, &BigInt::from(d as u64), &it.norm1)?;
                let t = imul(ctx, &t, &sc.b1)?;
                t.shl(n as u64 + 1)
            };
            let largest = lattice.column_l1.iter().max().cloned().unwrap_or(BigInt::ONE);
            if lattice.pa > imul(ctx, &rebuild_bound, &largest)? {
                continue;
            }
            let lat_high = ideal_above(ctx, it, pr.choice, exponent + 1, &rebuild_bound)?;
            let image_high = image_mod(ctx, &sc, &lat_high.ra, &lat_high.pa)?;
            let mut e = 0u64;
            let mut x = BigInt::ONE;
            while x < lat_high.pa {
                x = imul(ctx, &x, &BigInt::from(pr.choice.p))?;
                e += 1;
            }
            let (lifted_high, _) = hensel_lift_exponent(ctx, &image_high, modular, pr.choice.p, e)?;
            high = Some((lat_high, lifted_high, scaled(ctx, k, it, rest)?));
        }
        let (lat_high, lifted_high, sc_high) = high.as_ref().expect("lifted above");
        if let Some(found) = prove_parts(
            ctx,
            k,
            it,
            sc_high,
            lat_high,
            lifted_high,
            &parts,
            rest,
            &multiplier_inverse,
        )? {
            return Ok(Attempt::Factors(found));
        }
    }
    Ok(Attempt::Lift)
}

/// The monic irreducible factors of a square-free f ∈ K[y] of degree ≥ 1, by the relative van Hoeij algorithm.
pub fn relative_van_hoeij(ctx: &mut Ctx, k: &NumberField, f: &[K]) -> Res<Vec<KPoly>> {
    let f = k.monic_poly(ctx, f)?;
    let n = f.len() - 1;
    if n == 1 {
        return Ok(vec![f]);
    }
    let it = integral(ctx, k)?;
    let sc = scaled(ctx, k, &it, &f)?;
    let Some(choice) = choose(ctx, &it, &sc, n)? else {
        return Ok(vec![f]);
    };
    let problem = Problem {
        k,
        it: &it,
        choice: &choice,
        kind: ctx.factoring().lll,
    };
    // Singletons first: each modular factor that is a true factor on its own, at a first precision.
    let mut found: Vec<KPoly> = Vec::new();
    let mut rest = f;
    let mut modular = choice.factors.clone();
    let mut a = 1u64;
    loop {
        ctx.tick(1)?;
        if modular.len() == 1 {
            found.push(rest);
            return Ok(found);
        }
        // The singleton sweep at the rebuild precision of the current rest.
        let sc = scaled(ctx, k, &it, &rest)?;
        let d = k.degree() as u64;
        let rebuild_bound = {
            let t = imul(ctx, &BigInt::from(d), &it.norm1)?;
            let t = imul(ctx, &t, &sc.b1)?;
            t.shl((rest.len() - 1) as u64 + 1)
        };
        let lattice = ideal_above(ctx, &it, &choice, a, &rebuild_bound)?;
        let image = image_mod(ctx, &sc, &lattice.ra, &lattice.pa)?;
        let mut e = 0u64;
        let mut x = BigInt::ONE;
        while x < lattice.pa {
            x = imul(ctx, &x, &BigInt::from(choice.p))?;
            e += 1;
        }
        let (lifted, _) = hensel_lift_exponent(ctx, &image, &modular, choice.p, e)?;
        let multiplier = {
            let lc = r_from_integer(ctx, &sc.lc)?;
            let dk = k.rational(ctx, &lc)?;
            k.mul(ctx, &it.derivative, &dk)?
        };
        let multiplier_inverse = k.inverse(ctx, &multiplier)?;
        let mut left = Vec::new();
        for (i, _) in lifted.iter().enumerate() {
            let g = candidate(ctx, k, &it, &sc, &lattice, &lifted, &[i], &multiplier_inverse)?;
            let divides = match &g {
                Some(g) => {
                    let (q, r) = k.divide(ctx, &rest, g)?;
                    if r.is_empty() { Some(q) } else { None }
                }
                None => None,
            };
            match (g, divides) {
                (Some(g), Some(q)) => {
                    found.push(g);
                    rest = q;
                }
                _ => left.push(i),
            }
        }
        modular = left.iter().map(|&i| modular[i].clone()).collect();
        match modular.len() {
            0 => return Ok(found),
            1 => {
                found.push(rest);
                return Ok(found);
            }
            _ => {}
        }
        match attempt(ctx, &problem, &rest, &modular, e)? {
            Attempt::Factors(mut factors) => {
                found.append(&mut factors);
                return Ok(found);
            }
            Attempt::Lift => a = 2 * e,
        }
    }
}

#[cfg(test)]
#[path = "relative_van_hoeij_tests.rs"]
mod tests;
