// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3: van Hoeij's knapsack recombination fed gradually (PORT4 G4b1), for univariate factorization over Q with more
//! than 10 modular factors.
//!
//! The lattice starts as Z^r (one row per modular factor) and grows one column at a time. A column holds a window of
//! p-adic digits, low..high, of one coefficient k of the logarithmic derivatives Φ(f_j) = lc·f_j′·Π_{i≠j} f_i of the
//! lifted factors (Belabas, van Hoeij, Klüners and Steel, J. Théor. Nombres Bordeaux 21, 2009, Sec. 5): each entry is
//! the nearest integer to Φ(f_j)_k / p^low, the coefficient taken in symmetric residues modulo p^high, and the row
//! (0, …, 0, p^{high − low}) joins with it. Any window with p^low above the coefficient bound X_k of every true
//! factor's Φ(g)_k is valid, so the digits of a coefficient can be fed a few at a time, in disjoint windows (van
//! Hoeij, J. Number Theory 95, 2002, Sec. 2.3, item 3; Belabas, J. Symbolic Comput. 37, 2004, Sec. 2.4).
//!
//! For every true factor g with 0-1 vector w, the lattice holds (w, e₁, …, e_t) with |e_c| < 1 + r/2 (the rounding
//! errors of r entries and |Φ(g)_k| / p^low < 1), so its squared norm is at most B′² = r + t(r + 2)²/4. After each
//! column the lattice is reduced (integral LLL) and every trailing row whose Gram–Schmidt norm exceeds B′ is cut
//! (Lemma 5.3 of Belabas et al.; Fact 1 of Novocin's thesis, 2008): the true vectors stay in the span of the kept
//! rows, so W ⊆ π(L) for the projection π on the first r coordinates, at every precision.
//!
//! The recombination is solved when the first r columns of the kept rows fall into classes of equal columns whose
//! products are true factors, all but at most one recovered from their lifted factors and the last by division
//! (Hart, van Hoeij and Novocin, ISSAC 2011, Alg. 6; Novocin, Lemma 9): π(L) lies in the span of the classes, every
//! class vector lies in W, so W is that span and the class products are the irreducible factors. No precision bound
//! is needed for irreducibility, so Hensel lifting starts low and doubles only when the digits run out (early
//! termination). Every entry is an exact integer, and the lattice's entries stay near r bits.
//!
//! The evidence is the chain of steps: each step's window, its transformation V (unimodular, reduced = V·rows) and
//! the number of rows kept. The verifier rebuilds every step's lattice from the previous kept rows and the checked
//! lifts, checks V's determinant, recomputes the Gram–Schmidt cut, and checks that the final rows are constant on
//! each factor's set of modular factors.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::factor::{divide_integral, hensel, mul_mod, primitive};
use crate::finite::PrimeField;
use crate::integer::{iadd, iexact, imul, ipow, iquot, isub};
use crate::lattice::{Matrix, gram_schmidt, lll, multiply, round_div};
use crate::poly::{Poly, PolyRing};
use crate::univariate::{Certificate, Certified, candidate};

/// Information fed per step, in bits per modular factor.
const BITS_PER_FACTOR: u64 = 1;
/// The first precision's information beyond the smallest digit bound, in tenths of a bit per modular factor (3.5 bits,
/// Hart, van Hoeij and Novocin's Alg. 5).
const FIRST_TENTHS_PER_FACTOR: u64 = 35;

/// One step: digits `low..high` of coefficient `coefficient` joined the lattice as a column, with the row
/// (0, …, 0, p^{high − low}) first; `transform` (V) reduced the step's rows, and the rows from `kept` on were cut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// The coefficient k of the logarithmic derivatives.
    pub coefficient: usize,
    /// The lowest digit used: p^low exceeds the coefficient bound.
    pub low: u64,
    /// One past the highest digit used.
    pub high: u64,
    /// V, unimodular: the reduced rows are V times the step's rows.
    pub transform: Matrix,
    /// The rows before the cut.
    pub kept: usize,
}

/// The lattice evidence of a recombination: its steps, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chain {
    /// The steps.
    pub steps: Vec<Step>,
}

/// N·C(N − 1, k)·(⌊‖f‖₂⌋ + 1) for k < N: bounds on the coefficients of Φ(g) = f·g′/g for every factor g of f (BHKS
/// Lemma 5.1, with the Mahler measure at most ‖f‖₂).
fn cld_bounds(ctx: &mut Ctx, f: &[BigInt]) -> Res<Vec<BigInt>> {
    let n = f.len() - 1;
    let mut square = BigInt::ZERO;
    for c in f {
        let t = imul(ctx, c, c)?;
        square = iadd(ctx, &square, &t)?;
    }
    ctx.charge(rezanova_bigint::cost::nth_root(&square, 2))?;
    let root = square.isqrt().unwrap_or(BigInt::ZERO);
    let norm = iadd(ctx, &root, &BigInt::ONE)?;
    let scale = imul(ctx, &norm, &BigInt::from(n as u64))?;
    let (mut binomial, mut out) = (BigInt::ONE, Vec::with_capacity(n));
    for k in 0..n {
        out.push(imul(ctx, &binomial, &scale)?);
        let next = imul(ctx, &binomial, &BigInt::from((n - 1 - k) as u64))?;
        binomial = iquot(ctx, &next, &BigInt::from((k + 1) as u64))?;
    }
    Ok(out)
}

/// The smallest b with p^b > bound.
pub(crate) fn digits(ctx: &mut Ctx, p: &BigInt, bound: &BigInt) -> Res<u64> {
    let (mut b, mut power) = (0u64, BigInt::ONE);
    while power <= *bound {
        power = imul(ctx, &power, p)?;
        b += 1;
    }
    Ok(b)
}

/// 4B′² = 4r + t(r + 2)² for r modular factors and t columns.
pub(crate) fn cut(r: usize, t: usize) -> BigInt {
    BigInt::from((4 * r + t * (r + 2) * (r + 2)) as u64)
}

/// The number of leading rows to keep: every later row has ‖b*_i‖² > B′², i.e. 4·d_{i+1} > 4B′²·d_i.
pub(crate) fn kept_rows(ctx: &mut Ctx, d: &[BigInt], cut: &BigInt) -> Res<usize> {
    let mut kept = d.len() - 1;
    while kept > 0 {
        let left = imul(ctx, &d[kept], &BigInt::from(4))?;
        let right = imul(ctx, cut, &d[kept - 1])?;
        if left > right {
            kept -= 1;
        } else {
            break;
        }
    }
    Ok(kept)
}

pub(crate) fn identity(n: usize) -> Matrix {
    (0..n)
        .map(|i| {
            (0..n)
                .map(|j| if i == j { BigInt::ONE } else { BigInt::ZERO })
                .collect()
        })
        .collect()
}

/// Φ(f_j) = lc·f_j′·Π_{i≠j} f_i modulo m (canonical residues) for every lifted factor, by prefix and suffix products.
pub(crate) fn derivatives(ctx: &mut Ctx, f: &[BigInt], lifted: &[Vec<BigInt>], m: &BigInt) -> Res<Vec<Vec<BigInt>>> {
    let r = lifted.len();
    let lc = f.last().cloned().unwrap_or(BigInt::ONE);
    let mut prefix = vec![vec![BigInt::ONE]];
    for g in lifted {
        let next = mul_mod(ctx, prefix.last().map_or(&[][..], Vec::as_slice), g, m)?;
        prefix.push(next);
    }
    let mut suffix = vec![vec![BigInt::ONE]; r + 1];
    for j in (0..r).rev() {
        suffix[j] = mul_mod(ctx, &lifted[j], &suffix[j + 1], m)?;
    }
    let mut out = Vec::with_capacity(r);
    for j in 0..r {
        let mut derivative = Vec::with_capacity(lifted[j].len());
        for (k, c) in lifted[j].iter().enumerate().skip(1) {
            derivative.push(imul(ctx, c, &BigInt::from(k as u64))?);
        }
        let t = mul_mod(ctx, core::slice::from_ref(&lc), &derivative, m)?;
        let t = mul_mod(ctx, &t, &prefix[j], m)?;
        out.push(mul_mod(ctx, &t, &suffix[j + 1], m)?);
    }
    Ok(out)
}

/// The column of digits low..high of coefficient k: for each factor, the nearest integer to x / p^low, x being
/// Φ(f_j)_k in symmetric residues modulo p^high.
pub(crate) fn window(
    ctx: &mut Ctx,
    phi: &[Vec<BigInt>],
    k: usize,
    p: &BigInt,
    low: u64,
    high: u64,
) -> Res<Vec<BigInt>> {
    let top = ipow(ctx, p, high)?;
    let half = top.shr_floor(1);
    let unit = ipow(ctx, p, low)?;
    let mut out = Vec::with_capacity(phi.len());
    for d in phi {
        let x = d.get(k).cloned().unwrap_or(BigInt::ZERO);
        let x = crate::factor::residue(ctx, &x, &top)?;
        let x = if x > half { isub(ctx, &x, &top)? } else { x };
        out.push(round_div(ctx, &x, &unit)?);
    }
    Ok(out)
}

/// The step's rows: (0, …, 0, p^{high − low}) first, then each kept row extended by its combination of the column.
pub(crate) fn extend(ctx: &mut Ctx, rows: &[Vec<BigInt>], column: &[BigInt], modulus: BigInt) -> Res<Matrix> {
    let width = rows.first().map_or(column.len(), Vec::len) + 1;
    ctx.allocate(((rows.len() + 1) * width) as u64)?;
    let mut first = vec![BigInt::ZERO; width];
    first[width - 1] = modulus;
    let mut out = Vec::with_capacity(rows.len() + 1);
    out.push(first);
    for row in rows {
        let mut entry = BigInt::ZERO;
        for (x, y) in row.iter().zip(column) {
            if !x.is_zero() {
                let t = imul(ctx, x, y)?;
                entry = iadd(ctx, &entry, &t)?;
            }
        }
        let mut next = row.clone();
        next.push(entry);
        out.push(next);
    }
    Ok(out)
}

/// The classes of equal columns among the first r, each by increasing index, ordered by their first index.
pub(crate) fn classes(rows: &[Vec<BigInt>], r: usize) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    for j in 0..r {
        match out.iter_mut().find(|c| rows.iter().all(|row| row[c[0]] == row[j])) {
            Some(class) => class.push(j),
            None => out.push(vec![j]),
        }
    }
    out
}

/// The factors of the classes, when all but at most one are recovered from their lifted factors (each with its own
/// leading coefficient, the verifier's convention) and divide f; the remaining one is the quotient.
fn recovered(ctx: &mut Ctx, f: &[BigInt], z: &Certificate, subsets: &[Vec<usize>]) -> Res<Option<Vec<Vec<BigInt>>>> {
    let (mut rest, mut factors, mut pending) = (f.to_vec(), vec![Vec::new(); subsets.len()], None);
    for (i, subset) in subsets.iter().enumerate() {
        let lc = rest.last().cloned().unwrap_or(BigInt::ONE);
        let c = candidate(ctx, &z.lifted, subset, &lc, &z.modulus)?;
        let quotient = match c.len() >= 2 {
            true => divide_integral(ctx, &rest, &c)?,
            false => None,
        };
        let own = c.last().cloned().unwrap_or(BigInt::ONE);
        match quotient {
            Some(q) if candidate(ctx, &z.lifted, subset, &own, &z.modulus)? == c => {
                rest = q;
                factors[i] = c;
            }
            _ if pending.is_none() => pending = Some(i),
            _ => return Ok(None),
        }
    }
    match pending {
        Some(i) => factors[i] = primitive(ctx, rest)?,
        None if rest != [BigInt::ONE] => return Ok(None),
        None => {}
    }
    Ok(Some(factors))
}

/// The next window: the coefficient with the most digits left (ties by index), its highest `width` digits. A remnant
/// narrower than `width` is dropped: its row would carry too little information to be cut again.
pub(crate) fn next_window(free: &mut [Vec<(u64, u64)>], width: u64) -> Option<(usize, u64, u64)> {
    for intervals in free.iter_mut() {
        intervals.retain(|(lo, hi)| hi - lo >= width);
    }
    let left = |intervals: &Vec<(u64, u64)>| intervals.iter().map(|(lo, hi)| hi - lo).sum::<u64>();
    let k = (0..free.len())
        .filter(|&k| left(&free[k]) > 0)
        .max_by(|&a, &b| left(&free[a]).cmp(&left(&free[b])).then(b.cmp(&a)))?;
    let (lo, hi) = free[k].pop()?;
    let low = hi - width;
    if low > lo {
        free[k].push((lo, low));
    }
    Some((k, low, hi))
}

/// van Hoeij's recombination, fed gradually: lift to a low precision, feed windows of digits one column at a time,
/// reduce and cut after each, and stop as soon as the classes of the kept rows give the factorization; when every
/// window is used, double the precision and feed the new digits.
pub(crate) fn recombine(
    ctx: &mut Ctx,
    f: &[BigInt],
    ring: &PolyRing<PrimeField>,
    modular: Vec<Poly<u64>>,
) -> Res<Certified> {
    let (r, n) = (modular.len(), f.len() - 1);
    let p = BigInt::from(ring.base.prime());
    let bounds = cld_bounds(ctx, f)?;
    let lows = bounds.iter().map(|b| digits(ctx, &p, b)).collect::<Res<Vec<u64>>>()?;
    let width = digits(ctx, &p, &BigInt::ONE.shl(BITS_PER_FACTOR * r as u64 - 1))?;
    let first = digits(ctx, &p, &BigInt::ONE.shl(FIRST_TENTHS_PER_FACTOR * r as u64 / 10))?;
    let mut a = lows.iter().copied().min().unwrap_or(0) + first;
    let mut free: Vec<Vec<(u64, u64)>> = lows
        .iter()
        .map(|&l| if l < a { vec![(l, a)] } else { vec![] })
        .collect();
    let (mut rows, mut steps) = (identity(r), Vec::new());
    loop {
        ctx.tick(1)?;
        let target = ipow(ctx, &p, a)?;
        let below = isub(ctx, &target, &BigInt::ONE)?;
        let (modulus, lifted) = hensel(ctx, ring, f, &modular, &below)?;
        let mut z = Certificate {
            prime: ring.base.prime(),
            modular: modular.clone(),
            modulus,
            lifted,
            subsets: Vec::new(),
            lattice: None,
        };
        let phi = derivatives(ctx, f, &z.lifted, &z.modulus)?;
        loop {
            let subsets = classes(&rows, r);
            if subsets.len() <= rows.len()
                && let Some(factors) = recovered(ctx, f, &z, &subsets)?
            {
                z.subsets = subsets;
                z.lattice = Some(Chain { steps });
                return Ok(Certified {
                    factors,
                    certificate: Some(z),
                    shortcut: None,
                });
            }
            let Some((k, low, high)) = next_window(&mut free, width) else {
                break;
            };
            let column = window(ctx, &phi, k, &p, low, high)?;
            let modulus = ipow(ctx, &p, high - low)?;
            let input = extend(ctx, &rows, &column, modulus)?;
            let reduction = lll(ctx, &input)?;
            let (d, _) = gram_schmidt(ctx, &reduction.reduced)?;
            let kept = kept_rows(ctx, &d, &cut(r, steps.len() + 1))?;
            demand(kept >= 1, Code::VerificationFailed, "a true factor's vector cut")?;
            rows = reduction.reduced[..kept].to_vec();
            steps.push(Step {
                coefficient: k,
                low,
                high,
                transform: reduction.forward,
                kept,
            });
        }
        // Every window at this precision is used: double it, and feed the new top digits of each coefficient.
        let next = 2 * a;
        for (k, &l) in lows.iter().enumerate().take(n) {
            if l < next {
                free[k].push((l.max(a), next));
            }
        }
        a = next;
    }
}

/// |det m| = 1 for a square integer matrix, by Bareiss's fraction-free elimination.
fn unimodular(ctx: &mut Ctx, m: &[Vec<BigInt>]) -> Res<bool> {
    let n = m.len();
    if m.iter().any(|row| row.len() != n) {
        return Ok(false);
    }
    let (mut a, mut previous) = (m.to_vec(), BigInt::ONE);
    for k in 0..n {
        let Some(pivot) = (k..n).find(|&i| !a[i][k].is_zero()) else {
            return Ok(false);
        };
        a.swap(k, pivot);
        for i in k + 1..n {
            for j in k + 1..n {
                ctx.tick(1)?;
                let x = imul(ctx, &a[i][j], &a[k][k])?;
                let y = imul(ctx, &a[i][k], &a[k][j])?;
                let t = isub(ctx, &x, &y)?;
                a[i][j] = iexact(ctx, &t, &previous)?;
            }
        }
        previous = a[k][k].clone();
    }
    Ok(previous.abs() == BigInt::ONE)
}

/// Checks the chain: every step's lattice rebuilt from the previous kept rows and the checked lifts (the window valid
/// for its coefficient's bound and within the lifts' precision), V unimodular, every cut row's Gram–Schmidt norm above
/// B′, and the final rows constant on every factor's set of modular factors, so W ⊆ π(L) ⊆ the span of the sets.
pub(crate) fn verify_chain(ctx: &mut Ctx, f: &[BigInt], z: &Certificate, chain: &Chain) -> Res<()> {
    let (r, n) = (z.lifted.len(), f.len() - 1);
    let p = BigInt::from(z.prime);
    let bounds = cld_bounds(ctx, f)?;
    let phi = derivatives(ctx, f, &z.lifted, &z.modulus)?;
    let mut rows = identity(r);
    for (t, step) in chain.steps.iter().enumerate() {
        let k = step.coefficient;
        demand(k < n, Code::VerificationFailed, "window coefficient")?;
        demand(step.low < step.high, Code::VerificationFailed, "window digits")?;
        let unit = ipow(ctx, &p, step.low)?;
        demand(unit > bounds[k], Code::VerificationFailed, "window above the bound")?;
        let top = ipow(ctx, &p, step.high)?;
        demand(
            top <= z.modulus,
            Code::VerificationFailed,
            "window within the precision",
        )?;
        let column = window(ctx, &phi, k, &p, step.low, step.high)?;
        let modulus = ipow(ctx, &p, step.high - step.low)?;
        let input = extend(ctx, &rows, &column, modulus)?;
        demand(
            step.transform.len() == input.len() && unimodular(ctx, &step.transform)?,
            Code::VerificationFailed,
            "step transformation unimodular",
        )?;
        let reduced = multiply(ctx, &step.transform, &input)?;
        let (d, _) = gram_schmidt(ctx, &reduced)?;
        demand(
            step.kept >= 1 && step.kept <= reduced.len(),
            Code::VerificationFailed,
            "kept rows",
        )?;
        let bound = cut(r, t + 1);
        for i in step.kept..reduced.len() {
            let left = imul(ctx, &d[i + 1], &BigInt::from(4))?;
            let right = imul(ctx, &bound, &d[i])?;
            demand(left > right, Code::VerificationFailed, "Gram-Schmidt cut")?;
        }
        rows = reduced[..step.kept].to_vec();
    }
    for row in &rows {
        for subset in &z.subsets {
            demand(
                subset.iter().all(|&j| j < r && row[j] == row[subset[0]]),
                Code::VerificationFailed,
                "final rows constant on each factor",
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
