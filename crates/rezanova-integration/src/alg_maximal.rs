// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L37 (PORT4 G15a): a certificate that a chart order O over R = C\[x\] (or C\[u\] at u = 0) is maximal, checked by
//! matrix products modulo squarefree polynomials; nothing is factored or solved (owner decision 1 of 2026-12-13: fully
//! strict negatives).
//!
//! - **The primes to test:** disc(O) = \[O_max : O\]²·disc(O_max), so O is p-maximal wherever p² ∤ disc(O). The
//!   certificate gives disc = κ·Π sₘ^m with monic parts and one Bézout identity gcd(Q, Q′) = 1 for their product Q
//!   (so the parts are squarefree and pairwise coprime), and blocks πₖ whose product is Π_{m≥2} sₘ. At infinity only
//!   the prime u matters: one block π = u when u² | disc(O_∞), none otherwise.
//! - **A block π** is squarefree but need not be prime: R/π is a product of fields of characteristic 0, and every
//!   statement below holds factor by factor (Chinese remainders), so no factor of π is ever needed. With T the trace
//!   matrix Tr(eᵢeⱼ) and Mⱼ multiplication by eⱼ on O's coordinates:
//!   - H (columns: a basis of I_π in O's coordinates) and Z with H·Z = π·I, so πO ⊂ I_π ⊂ O;
//!   - T·H ≡ 0 (mod π): I_π/πO lies in the trace form's kernel;
//!   - S and U with H·S + U·T ≡ I (mod π): an a ∈ O with T·a ≡ 0 is ≡ H·(S·a), so the kernel lies in I_π/πO. In
//!     characteristic 0 the trace form's kernel on O/pO is its nilradical (Tr(aᵐ) = 0 for all m makes a nilpotent),
//!     so I_π is the radical of πO;
//!   - Z·Mⱼ·H ≡ 0 (mod π): I_π is an ideal, Qⱼ = Z·Mⱼ·H/π being multiplication by eⱼ on I_π's basis;
//!   - L with L·A ≡ I (mod π), A the n²×n matrix whose column j is Qⱼ: a ↦ (multiplication by a on I_π/πI_π) is
//!     injective on O/πO, so the multiplier ring of I_π is O (b/π multiplies I_π into itself iff b·I_π ⊂ π·I_π), and O is
//!     p-maximal for every p | π (Pohst–Zassenhaus; Trager 1984, Cor. 2; Baanen, Chavarri Villarello and Dahmen,
//!     CPP 2025, Thm 5.1, localized at each p).
//! - **The producer** eliminates over R/π: a pivot that is a nonzero non-unit modulo π exposes a proper factor
//!   gcd(pivot, π), and the block splits in two (dynamic evaluation); the factors are certified separately.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use crate::alg_curve::{CurveConstant, CurveOrder, CurveSetting};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, Ring};
use crate::poly::{Bezout, Poly, PolyRing, divide, exact_divide, extended_gcd, monic};
use crate::quotient::verify_bezout;
use crate::square_free::square_free;

const FAIL: Code = Code::VerificationFailed;

type P = Poly<CurveConstant>;
/// A matrix over R, by rows (R = C\[x\] by default; F_q\[x\] for a reduction, PORT4 G15c).
pub type PolyMatrix<E = CurveConstant> = Vec<Vec<Poly<E>>>;
type Chart<'a> = PolyRing<crate::alg_curve::Constants<'a>>;

/// One block's certificate (module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct Block<E = CurveConstant> {
    /// π, monic.
    pub modulus: Poly<E>,
    /// H.
    pub radical: PolyMatrix<E>,
    /// Z.
    pub cofactor: PolyMatrix<E>,
    /// S.
    pub section: PolyMatrix<E>,
    /// U.
    pub retraction: PolyMatrix<E>,
    /// L (n × n²).
    pub left_inverse: PolyMatrix<E>,
}

/// The primes to test (module docs).
#[derive(Clone, Debug, PartialEq)]
pub enum Primes<E = CurveConstant> {
    /// The finite chart: κ, the parts sₘ with their multiplicities, and gcd(Q, Q′) = 1.
    Finite {
        /// κ.
        unit: E,
        /// (sₘ, m).
        parts: Vec<(Poly<E>, u64)>,
        /// The Bézout identity of Q and Q′.
        coprime: Bezout<E>,
    },
    /// The infinity chart: only u.
    Infinity,
}

/// A maximality certificate.
#[derive(Clone, Debug, PartialEq)]
pub struct Maximality<E = CurveConstant> {
    /// The primes to test.
    pub primes: Primes<E>,
    /// The blocks.
    pub blocks: Vec<Block<E>>,
}

/// The order's trace matrix and multiplication matrices over R.
pub struct Tables<'o, E = CurveConstant> {
    /// T.
    pub trace: PolyMatrix<E>,
    /// Mⱼ (entry (i, k): the i-th coordinate of e_k·eⱼ).
    pub multiplication: &'o [PolyMatrix<E>],
    /// disc(O).
    pub discriminant: &'o Poly<E>,
}

/// An order's tables as polynomial matrices.
pub fn tables<'o>(s: &CurveSetting<'_>, order: &'o CurveOrder) -> Res<Tables<'o>> {
    let f = s.chart_of(order.infinity);
    let mut trace = Vec::with_capacity(order.gram.len());
    for row in &order.gram {
        let mut out = Vec::with_capacity(row.len());
        for v in row {
            demand(*v.denominator() == f.ring.one(), FAIL, "order trace form polynomial")?;
            out.push(v.numerator().clone());
        }
        trace.push(out);
    }
    Ok(Tables {
        trace,
        multiplication: &order.multiplication,
        discriminant: &order.discriminant,
    })
}

// ---- Matrices over R and modulo π. ----

fn product<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    a: &PolyMatrix<F::E>,
    b: &PolyMatrix<F::E>,
) -> Res<PolyMatrix<F::E>> {
    let columns = b.first().map_or(0, Vec::len);
    let mut out = Vec::with_capacity(a.len());
    for row in a {
        demand(row.len() == b.len(), FAIL, "maximality matrix dimensions")?;
        let mut line = Vec::with_capacity(columns);
        for j in 0..columns {
            let mut sum = r.zero();
            for (x, brow) in row.iter().zip(b) {
                if x.is_zero() || brow[j].is_zero() {
                    continue;
                }
                let t = r.mul(ctx, x, &brow[j])?;
                sum = r.add(ctx, &sum, &t)?;
            }
            line.push(sum);
        }
        out.push(line);
    }
    Ok(out)
}

fn reduce<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, a: &Poly<F::E>, pi: &Poly<F::E>) -> Res<Poly<F::E>> {
    Ok(divide(ctx, r, a, pi)?.remainder)
}

/// Whether a − c·I ≡ 0 (mod π) entrywise (c = 0 or 1).
fn congruent<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    a: &PolyMatrix<F::E>,
    identity: bool,
    pi: &Poly<F::E>,
) -> Res<bool> {
    for (i, row) in a.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            let mut v = reduce(ctx, r, v, pi)?;
            if identity && i == j {
                v = r.sub(ctx, &v, &r.one())?;
            }
            if !v.is_zero() {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

fn square<E>(m: &PolyMatrix<E>, n: usize) -> bool {
    m.len() == n && m.iter().all(|row| row.len() == n)
}

/// Qⱼ = Z·Mⱼ·H/π for every j, each entry divisible by π (I_π an ideal).
fn idealizer_matrix<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    t: &Tables<'_, F::E>,
    h: &PolyMatrix<F::E>,
    z: &PolyMatrix<F::E>,
    pi: &Poly<F::E>,
) -> Res<PolyMatrix<F::E>> {
    let n = h.len();
    let mut a = vec![Vec::with_capacity(n); n * n];
    for m in t.multiplication {
        let zm = product(ctx, r, z, m)?;
        let q = product(ctx, r, &zm, h)?;
        for (i, row) in q.iter().enumerate() {
            for (k, v) in row.iter().enumerate() {
                let d = divide(ctx, r, v, pi)?;
                demand(d.remainder.is_zero(), FAIL, "maximality: the radical is an ideal")?;
                a[i * n + k].push(d.quotient);
            }
        }
    }
    Ok(a)
}

/// Checks one block against the order's tables.
pub fn verify_block<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, t: &Tables<'_, F::E>, b: &Block<F::E>) -> Res<()> {
    let n = t.trace.len();
    let pi = &b.modulus;
    demand(
        pi.degree() >= 1 && r.leading(pi)? == r.base.one(),
        FAIL,
        "maximality block monic",
    )?;
    demand(
        [&b.radical, &b.cofactor, &b.section, &b.retraction]
            .iter()
            .all(|m| square(m, n))
            && b.left_inverse.len() == n
            && b.left_inverse.iter().all(|row| row.len() == n * n),
        FAIL,
        "maximality block dimensions",
    )?;
    let hz = product(ctx, r, &b.radical, &b.cofactor)?;
    for (i, row) in hz.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            let expected = if i == j { pi.clone() } else { r.zero() };
            demand(*v == expected, FAIL, "maximality: H·Z = π·I")?;
        }
    }
    let th = product(ctx, r, &t.trace, &b.radical)?;
    demand(congruent(ctx, r, &th, false, pi)?, FAIL, "maximality: T·H ≡ 0")?;
    let hs = product(ctx, r, &b.radical, &b.section)?;
    let ut = product(ctx, r, &b.retraction, &t.trace)?;
    let mut sum = hs;
    for (row, other) in sum.iter_mut().zip(&ut) {
        for (v, w) in row.iter_mut().zip(other) {
            *v = r.add(ctx, v, w)?;
        }
    }
    demand(congruent(ctx, r, &sum, true, pi)?, FAIL, "maximality: H·S + U·T ≡ I")?;
    let a = idealizer_matrix(ctx, r, t, &b.radical, &b.cofactor, pi)?;
    let la = product(ctx, r, &b.left_inverse, &a)?;
    demand(congruent(ctx, r, &la, true, pi)?, FAIL, "maximality: L·A ≡ I")
}

/// Checks a maximality certificate against the order's tables.
pub fn verify_maximality(ctx: &mut Ctx, s: &CurveSetting<'_>, order: &CurveOrder, proof: &Maximality) -> Res<()> {
    let r = &s.chart_of(order.infinity).ring;
    let t = tables(s, order)?;
    verify_tables(ctx, r, order.infinity, &t, proof)
}

/// Checks a maximality certificate against a chart order's tables over any field: C\[x\], or F_q\[x\] for a
/// reduction modulo a prime of characteristic p > n (PORT4 G15c), where Newton's identities still make the trace
/// form's kernel the nilradical.
pub fn verify_tables<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    infinity: bool,
    t: &Tables<'_, F::E>,
    proof: &Maximality<F::E>,
) -> Res<()> {
    let disc = t.discriminant;
    demand(!disc.is_zero(), FAIL, "maximality: nonzero discriminant")?;
    match (&proof.primes, infinity) {
        (Primes::Infinity, true) => {
            let low = disc.coefficients().iter().take_while(|c| r.base.is_zero(c)).count();
            let expected = if low >= 2 { 1 } else { 0 };
            demand(proof.blocks.len() == expected, FAIL, "maximality: the prime u")?;
            if let Some(b) = proof.blocks.first() {
                demand(b.modulus == r.x(ctx)?, FAIL, "maximality: the prime u")?;
            }
        }
        (Primes::Finite { unit, parts, coprime }, false) => {
            let mut all = r.one();
            let mut value = r.constant(ctx, unit.clone())?;
            let mut repeated = r.one();
            for (p, m) in parts {
                demand(
                    p.degree() >= 1 && r.leading(p)? == r.base.one() && *m >= 1,
                    FAIL,
                    "maximality: squarefree parts",
                )?;
                all = r.mul(ctx, &all, p)?;
                let power = r.power(ctx, p, *m)?;
                value = r.mul(ctx, &value, &power)?;
                if *m >= 2 {
                    repeated = r.mul(ctx, &repeated, p)?;
                }
            }
            demand(value == *disc, FAIL, "maximality: the discriminant's parts")?;
            let d = r.derivative(ctx, &all)?;
            verify_bezout(ctx, r, &all, &d, coprime)?;
            demand(coprime.gcd == r.one(), FAIL, "maximality: squarefree parts")?;
            let mut blocks = r.one();
            for b in &proof.blocks {
                blocks = r.mul(ctx, &blocks, &b.modulus)?;
            }
            demand(
                blocks == repeated,
                FAIL,
                "maximality: the blocks cover the repeated primes",
            )?;
        }
        _ => return fail(FAIL, "maximality chart"),
    }
    for b in &proof.blocks {
        verify_block(ctx, r, t, b)?;
    }
    Ok(())
}

// ---- The producer: elimination over R/π with dynamic splitting. ----

/// R̄, E and the pivots.
type Echelon = (PolyMatrix, PolyMatrix, Vec<usize>);

/// A block's certificate, or a proper factor of π.
enum Outcome {
    Done(Block),
    Split(P),
}

/// The inverse of a modulo π, None for zero, Err(split) for a nonzero non-unit.
fn invert(ctx: &mut Ctx, r: &Chart<'_>, a: &P, pi: &P) -> Res<Result<Option<P>, P>> {
    let a = reduce(ctx, r, a, pi)?;
    if a.is_zero() {
        return Ok(Ok(None));
    }
    let b = extended_gcd(ctx, r, &a, pi)?;
    if b.gcd == r.one() {
        return Ok(Ok(Some(reduce(ctx, r, &b.s, pi)?)));
    }
    Ok(Err(b.gcd))
}

/// Reduced row echelon form of `m` over R/π with the transformation E (E·m = R̄): (R̄, E, pivots), or a split.
fn echelon(ctx: &mut Ctx, r: &Chart<'_>, m: &PolyMatrix, pi: &P) -> Res<Result<Echelon, P>> {
    let rows = m.len();
    let columns = m.first().map_or(0, Vec::len);
    let mut a = Vec::with_capacity(rows);
    for row in m {
        let mut out = Vec::with_capacity(columns);
        for v in row {
            out.push(reduce(ctx, r, v, pi)?);
        }
        a.push(out);
    }
    let mut e: PolyMatrix = (0..rows)
        .map(|i| (0..rows).map(|j| if i == j { r.one() } else { r.zero() }).collect())
        .collect();
    let mut pivots = Vec::new();
    for col in 0..columns {
        let rank = pivots.len();
        if rank == rows {
            break;
        }
        let mut found = None;
        for (i, row) in a.iter().enumerate().skip(rank) {
            match invert(ctx, r, &row[col], pi)? {
                Ok(None) => continue,
                Ok(Some(inv)) => {
                    found = Some((i, inv));
                    break;
                }
                Err(g) => return Ok(Err(g)),
            }
        }
        let Some((i, inv)) = found else { continue };
        a.swap(rank, i);
        e.swap(rank, i);
        for v in a[rank].iter_mut().chain(e[rank].iter_mut()) {
            let t = r.mul(ctx, v, &inv)?;
            *v = reduce(ctx, r, &t, pi)?;
        }
        for k in 0..rows {
            if k == rank || a[k][col].is_zero() {
                continue;
            }
            let factor = a[k][col].clone();
            for j in 0..columns {
                let t = r.mul(ctx, &factor, &a[rank][j])?;
                let v = r.sub(ctx, &a[k][j], &t)?;
                a[k][j] = reduce(ctx, r, &v, pi)?;
            }
            for j in 0..rows {
                let t = r.mul(ctx, &factor, &e[rank][j])?;
                let v = r.sub(ctx, &e[k][j], &t)?;
                e[k][j] = reduce(ctx, r, &v, pi)?;
            }
        }
        pivots.push(col);
    }
    Ok(Ok((a, e, pivots)))
}

fn zeros(r: &Chart<'_>, rows: usize, columns: usize) -> PolyMatrix {
    vec![vec![r.zero(); columns]; rows]
}

fn certify_block(ctx: &mut Ctx, r: &Chart<'_>, t: &Tables<'_>, pi: &P) -> Res<Outcome> {
    let n = t.trace.len();
    let (reduced, e, pivots) = match echelon(ctx, r, &t.trace, pi)? {
        Ok(x) => x,
        Err(g) => return Ok(Outcome::Split(g)),
    };
    let rank = pivots.len();
    let free: Vec<usize> = (0..n).filter(|j| !pivots.contains(j)).collect();
    // H: column p (pivot) is π·e_p; column f (free) is the kernel vector v_f.
    let (mut h, mut z, mut section, mut u) = (zeros(r, n, n), zeros(r, n, n), zeros(r, n, n), zeros(r, n, n));
    for &p in &pivots {
        h[p][p] = pi.clone();
        z[p][p] = r.one();
    }
    for &f in &free {
        h[f][f] = r.one();
        z[f][f] = pi.clone();
        section[f][f] = r.one();
        for (i, &p) in pivots.iter().enumerate() {
            let v = r.neg(ctx, &reduced[i][f])?;
            h[p][f] = v.clone();
            z[p][f] = r.neg(ctx, &v)?;
        }
    }
    for (i, &p) in pivots.iter().enumerate().take(rank) {
        u[p] = e[i].clone();
    }
    let a = idealizer_matrix(ctx, r, t, &h, &z, pi)?;
    // L: n pivot rows of A (pivot columns of Aᵀ), the inverse of that block.
    let at: PolyMatrix = (0..n).map(|j| a.iter().map(|row| row[j].clone()).collect()).collect();
    let (_, _, rows) = match echelon(ctx, r, &at, pi)? {
        Ok(x) => x,
        Err(g) => return Ok(Outcome::Split(g)),
    };
    demand(rows.len() == n, FAIL, "maximality: the order is maximal")?;
    let b: PolyMatrix = rows.iter().map(|&k| a[k].clone()).collect();
    let (rb, inverse, full) = match echelon(ctx, r, &b, pi)? {
        Ok(x) => x,
        Err(g) => return Ok(Outcome::Split(g)),
    };
    demand(
        full.len() == n && rb.len() == n,
        FAIL,
        "maximality: the order is maximal",
    )?;
    let mut l = zeros(r, n, n * n);
    for (i, row) in l.iter_mut().enumerate() {
        for (j, &k) in rows.iter().enumerate() {
            row[k] = inverse[i][j].clone();
        }
    }
    Ok(Outcome::Done(Block {
        modulus: pi.clone(),
        radical: h,
        cofactor: z,
        section,
        retraction: u,
        left_inverse: l,
    }))
}

fn certify_blocks(ctx: &mut Ctx, r: &Chart<'_>, t: &Tables<'_>, repeated: P) -> Res<Vec<Block>> {
    let mut work = vec![repeated];
    let mut out = Vec::new();
    while let Some(pi) = work.pop() {
        if pi.degree() < 1 {
            continue;
        }
        match certify_block(ctx, r, t, &pi)? {
            Outcome::Done(b) => out.push(b),
            Outcome::Split(g) => {
                let g = monic(ctx, r, &g)?;
                let rest = exact_divide(ctx, r, &pi, &g)?;
                work.push(g);
                work.push(rest);
            }
        }
    }
    Ok(out)
}

/// The certificate that a chart order is maximal (producer).
pub fn certify_maximality(ctx: &mut Ctx, s: &CurveSetting<'_>, order: &CurveOrder) -> Res<Maximality> {
    let r = &s.chart_of(order.infinity).ring;
    let t = tables(s, order)?;
    if order.infinity {
        let low = t
            .discriminant
            .coefficients()
            .iter()
            .take_while(|c| s.c.is_zero(c))
            .count();
        let blocks = if low >= 2 {
            let u = r.x(ctx)?;
            certify_blocks(ctx, r, &t, u)?
        } else {
            Vec::new()
        };
        return Ok(Maximality {
            primes: Primes::Infinity,
            blocks,
        });
    }
    let decomposition = square_free(ctx, r, t.discriminant)?;
    let mut parts = Vec::with_capacity(decomposition.factors.len());
    let (mut all, mut repeated) = (r.one(), r.one());
    for f in &decomposition.factors {
        if f.factor.degree() < 1 {
            continue;
        }
        all = r.mul(ctx, &all, &f.factor)?;
        if f.multiplicity >= 2 {
            repeated = r.mul(ctx, &repeated, &f.factor)?;
        }
        parts.push((f.factor.clone(), f.multiplicity));
    }
    let d = r.derivative(ctx, &all)?;
    let coprime = extended_gcd(ctx, r, &all, &d)?;
    let blocks = certify_blocks(ctx, r, &t, repeated)?;
    Ok(Maximality {
        primes: Primes::Finite {
            unit: decomposition.scalar,
            parts,
            coprime,
        },
        blocks,
    })
}

#[cfg(test)]
mod tests;
