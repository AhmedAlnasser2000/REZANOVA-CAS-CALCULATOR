// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2e step 5 (`docs/architecture/equation/w2-spec.md` decision 101): the certificate of a Descartes subdivision of
//! (0, 1), checked independently of the subdivision that made it.
//!
//! Real isolation (`real_roots.rs`) subdivides (0, 1) for a polynomial p and records every final interval with the
//! count of sign variations it was decided on: 0 (no root) or 1 (exactly one root). It also records the midpoints that
//! were found to be roots. The check here is computed afresh from p. It replaces the Sturm count that used to
//! cross-check every isolation.
//!
//! Each interval's count comes from its own transform. That transform is the homogeneous form (x + 1)ⁿ·p(u/v), with
//! u = A·x + (A + 1) and v = 2ᵏ·(x + 1) for the interval (A/2ᵏ, (A + 1)/2ᵏ). It is Sagraloff–Mehlhorn's P_I
//! (their equation (8); Lemma 14), built by Horner's scheme, not by the subdivision's halvings and Taylor shifts.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{iadd, imul};
use crate::core::execution::{Code, Ctx, Res, demand};

/// One final interval of a subdivision of (0, 1), (a/2ᵏ, (a + 1)/2ᵏ), with the count of sign variations it was
/// decided on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leaf {
    /// The interval's left end times 2ᵏ.
    pub a: BigInt,
    /// The interval's depth: its width is 2⁻ᵏ.
    pub k: u64,
    /// Its count of sign variations, 0 or 1.
    pub count: usize,
}

/// What a subdivision of (0, 1) claims: its final intervals, and the midpoints a/2ᵏ it found to be roots.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Certificate {
    /// Every final interval, in the order the subdivision decided them.
    pub leaves: Vec<Leaf>,
    /// The midpoints a/2ᵏ found to be roots, as (a, k).
    pub exact: Vec<(BigInt, u64)>,
}

fn refuse(why: &'static str) -> Res<()> {
    demand(false, Code::VerificationFailed, why)
}

/// The number of sign changes in a sequence, zeros skipped.
fn sign_changes(ctx: &mut Ctx, c: &[BigInt]) -> Res<usize> {
    let (mut count, mut last) = (0, 0);
    for v in c {
        ctx.tick(1)?;
        let s = v.signum();
        if s == 0 {
            continue;
        }
        if last != 0 && s != last {
            count += 1;
        }
        last = s;
    }
    Ok(count)
}

/// p(x + 1) by Horner's scheme: S ← S·(x + 1) + pᵢ from the leading coefficient down.
fn at_one_plus(ctx: &mut Ctx, p: &[BigInt]) -> Res<Vec<BigInt>> {
    let n = p.len() - 1;
    ctx.allocate(p.len() as u64)?;
    let mut s = vec![p[n].clone()];
    for i in (0..n).rev() {
        let mut next = Vec::with_capacity(s.len() + 1);
        next.push(BigInt::ZERO);
        next.extend(s.iter().cloned());
        for j in 0..s.len() {
            next[j] = iadd(ctx, &next[j], &s[j])?;
        }
        next[0] = iadd(ctx, &next[0], &p[i])?;
        s = next;
    }
    Ok(s)
}

/// Binomial rows C(j, ·) for j = 0…n.
fn binomials(ctx: &mut Ctx, n: usize) -> Res<Vec<Vec<BigInt>>> {
    let mut rows = vec![vec![BigInt::ONE]];
    for j in 1..=n {
        let prev = &rows[j - 1];
        let mut row = Vec::with_capacity(j + 1);
        row.push(BigInt::ONE);
        for i in 1..j {
            row.push(iadd(ctx, &prev[i - 1], &prev[i])?);
        }
        row.push(BigInt::ONE);
        rows.push(row);
    }
    Ok(rows)
}

/// The transform of p for the interval (a/2ᵏ, (a + 1)/2ᵏ): S = Σ pᵢ·uⁱ·v^(n−i) with u = a·x + (a + 1) and
/// v = 2ᵏ·(x + 1). Its sign changes are the interval's Descartes count. Its constant term is 2^(kn)·p((a + 1)/2ᵏ)
/// and its leading term 2^(kn)·p(a/2ᵏ).
fn transform(ctx: &mut Ctx, p: &[BigInt], binom: &[Vec<BigInt>], a: &BigInt, k: u64) -> Res<Vec<BigInt>> {
    let n = p.len() - 1;
    let a1 = a + &BigInt::ONE;
    ctx.allocate(p.len() as u64)?;
    let mut s = vec![p[n].clone()];
    for i in (0..n).rev() {
        // S·u
        let mut next = vec![BigInt::ZERO; s.len() + 1];
        for (j, c) in s.iter().enumerate() {
            let low = imul(ctx, c, &a1)?;
            next[j] = iadd(ctx, &next[j], &low)?;
            let high = imul(ctx, c, a)?;
            next[j + 1] = iadd(ctx, &next[j + 1], &high)?;
        }
        // + pᵢ·2^(k(n−i))·(x + 1)^(n−i)
        if !p[i].is_zero() {
            let m = n - i;
            let scaled = p[i].shl(k * m as u64);
            for (j, c) in binom[m].iter().enumerate() {
                let term = imul(ctx, &scaled, c)?;
                next[j] = iadd(ctx, &next[j], &term)?;
            }
        }
        s = next;
    }
    Ok(s)
}

/// Checks a subdivision's certificate for a square-free `p` on (0, 1), and returns the number of roots of `p` in
/// (0, 1) that it proves:
/// - p(0) ≠ 0, and no root lies in [1, ∞): p(1) ≠ 0 and p(x + 1) has no sign change. That holds whenever every
///   complex root has modulus below 1, as a valid root bound gives.
/// - The final intervals tile (0, 1), in order and without overlap.
/// - Each interval's count, recomputed from p by its own transform, is the claimed 0 or 1.
/// - p vanishes at an inner endpoint exactly where the certificate lists a root.
///
/// By Descartes' rule (no sign change: no root; one: exactly one), the roots in (0, 1) are then the intervals counted
/// 1 and the listed endpoints.
pub fn check_certificate(ctx: &mut Ctx, p: &[BigInt], certificate: &Certificate) -> Res<usize> {
    demand(
        p.len() >= 2,
        Code::InvalidInput,
        "a certificate needs degree at least one",
    )?;
    let n = p.len() - 1;
    if p[0].is_zero() {
        refuse("the polynomial vanishes at 0")?;
    }
    let beyond = at_one_plus(ctx, p)?;
    if beyond[0].is_zero() || sign_changes(ctx, &beyond)? != 0 {
        refuse("the root bound does not hold")?;
    }
    if certificate.leaves.is_empty() {
        refuse("the certificate has no interval")?;
    }
    // Every interval over the common denominator 2^depth, keyed by its left end.
    let depth = certificate.leaves.iter().map(|l| l.k).max().unwrap_or(0);
    let mut spans: BTreeMap<BigInt, (BigInt, usize)> = BTreeMap::new();
    for (i, leaf) in certificate.leaves.iter().enumerate() {
        ctx.tick(1)?;
        if leaf.a.is_negative() || leaf.a.bit_len() > leaf.k || leaf.count > 1 {
            refuse("a certificate interval is out of range")?;
        }
        let left = leaf.a.shl(depth - leaf.k);
        if spans.insert(left, (BigInt::ONE.shl(depth - leaf.k), i)).is_some() {
            refuse("two certificate intervals start at the same point")?;
        }
    }
    let mut roots: BTreeMap<BigInt, bool> = BTreeMap::new();
    for (a, k) in &certificate.exact {
        ctx.tick(1)?;
        if *k > depth || a.is_negative() {
            refuse("a listed root is not an endpoint")?;
        }
        roots.insert(a.shl(depth - k), false);
    }
    if roots.len() != certificate.exact.len() {
        refuse("a listed root is repeated")?;
    }
    let binom = binomials(ctx, n)?;
    let mut reach = BigInt::ZERO;
    let mut found = 0;
    for (left, (width, i)) in &spans {
        if *left != reach {
            refuse("the certificate intervals do not tile (0, 1)")?;
        }
        let leaf = &certificate.leaves[*i];
        let s = transform(ctx, p, &binom, &leaf.a, leaf.k)?;
        if sign_changes(ctx, &s)? != leaf.count {
            refuse("a certificate interval's count is wrong")?;
        }
        found += leaf.count;
        // The left end: 0 is not a root; an inner end is one exactly when listed.
        let at_left = s[n].is_zero();
        if left.is_zero() {
            if at_left {
                refuse("the polynomial vanishes at 0")?;
            }
        } else if at_left != roots.contains_key(left) {
            refuse("a root at an endpoint is missing or wrong")?;
        }
        reach = left + width;
        let at_right = s[0].is_zero();
        if let Some(seen) = roots.get_mut(&reach) {
            if !at_right {
                refuse("a listed root is not a root")?;
            }
            *seen = true;
        } else if at_right {
            refuse("a root at an endpoint is missing")?;
        }
    }
    if reach != BigInt::ONE.shl(depth) {
        refuse("the certificate intervals do not reach 1")?;
    }
    if roots.values().any(|seen| !seen) {
        refuse("a listed root is not an inner endpoint")?;
    }
    Ok(found + roots.len())
}
