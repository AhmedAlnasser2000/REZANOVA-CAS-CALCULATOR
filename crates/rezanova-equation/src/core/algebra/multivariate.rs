// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Helpers for factoring in several variables (W2c, `docs/architecture/equation/w2-spec.md` §6.2): evaluation,
//! shifts and truncation in one variable, symmetric residues, conversion to and from one variable, contents in any
//! variable, deflation, exact square roots and a coefficient bound for divisors. Every polynomial keeps its level n;
//! an evaluated variable is simply absent. Variables are numbered 1…n as in `recursive.rs` (xₙ is the main one).

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{iadd, igcd, imul, ipow, irem, isqrt, isub};
use crate::core::algebra::recursive::{
    RPoly, add, constant, content, degree, degrees, divide, is_zero, multiply, scale, subtract, terms, zero,
};
use crate::core::execution::{Code, Ctx, Res};

/// The polynomial of level n with the given terms, in O(T log T): one unit of work per term, one allocation unit per
/// coefficient slot (`recursive::from_terms` adds the terms one at a time, which CAD keeps; W2c's code uses this).
/// Equal exponents are summed; zero coefficients are dropped.
pub fn build(ctx: &mut Ctx, mut list: Vec<(Vec<usize>, BigInt)>, n: usize) -> Res<RPoly> {
    ctx.tick(list.len() as u64)?;
    if n == 0 {
        let mut s = BigInt::ZERO;
        for (_, c) in &list {
            s = iadd(ctx, &s, c)?;
        }
        return Ok(RPoly::Int(s));
    }
    // Main variable first, so that each level's groups are contiguous.
    list.sort_by(|a, b| a.0.iter().rev().cmp(b.0.iter().rev()));
    let mut merged: Vec<(Vec<usize>, BigInt)> = Vec::with_capacity(list.len());
    for (e, c) in list {
        match merged.last_mut() {
            Some((le, lc)) if *le == e => *lc = iadd(ctx, lc, &c)?,
            _ => merged.push((e, c)),
        }
    }
    merged.retain(|(_, c)| !c.is_zero());
    fn rec(ctx: &mut Ctx, items: &[(Vec<usize>, BigInt)], k: usize) -> Res<RPoly> {
        if k == 0 {
            return Ok(RPoly::Int(items[0].1.clone()));
        }
        let Some(last) = items.last() else {
            return Ok(zero(k));
        };
        let top = last.0[k - 1];
        ctx.allocate(top as u64 + 1)?;
        let mut out = vec![zero(k - 1); top + 1];
        let mut i = 0;
        while i < items.len() {
            let d = items[i].0[k - 1];
            let mut j = i + 1;
            while j < items.len() && items[j].0[k - 1] == d {
                j += 1;
            }
            out[d] = rec(ctx, &items[i..j], k - 1)?;
            i = j;
        }
        Ok(RPoly::List(out))
    }
    rec(ctx, &merged, n)
}

/// `recursive::permute` through `build`: xᵢ (level n) becomes x_{order[i − 1]} (level m; 0 drops an absent variable).
pub fn reorder(ctx: &mut Ctx, a: &RPoly, n: usize, order: &[usize], m: usize) -> Res<RPoly> {
    let mut list = Vec::new();
    for (e, c) in terms(a, n) {
        let mut out = vec![0; m];
        for (i, d) in e.iter().enumerate() {
            if *d > 0 {
                if order[i] == 0 {
                    return Err(crate::core::execution::EqError {
                        code: Code::InvalidInput,
                        reason: "a dropped variable occurs",
                    });
                }
                out[order[i] - 1] = *d;
            }
        }
        list.push((out, c));
    }
    build(ctx, list, m)
}

/// The number of nonzero integer coefficients of `a`.
pub fn term_count(a: &RPoly) -> usize {
    match a {
        RPoly::Int(v) => usize::from(!v.is_zero()),
        RPoly::List(l) => l.iter().map(term_count).sum(),
    }
}

/// The variables `a` depends on, ascending.
pub fn present(a: &RPoly, n: usize) -> Vec<usize> {
    degrees(a, n)
        .iter()
        .enumerate()
        .filter(|(_, d)| **d > 0)
        .map(|(i, _)| i + 1)
        .collect()
}

/// Whether `a` is a constant (possibly zero).
pub fn is_constant(a: &RPoly, n: usize) -> bool {
    present(a, n).is_empty()
}

/// `deg_{xⱼ} a` (−1 for zero).
pub fn degree_in(a: &RPoly, n: usize, j: usize) -> isize {
    if is_zero(a) {
        return -1;
    }
    degrees(a, n)[j - 1].max(0)
}

/// The integer value of a constant polynomial.
pub fn constant_value(a: &RPoly, n: usize) -> BigInt {
    terms(a, n).into_iter().next().map(|(_, c)| c).unwrap_or(BigInt::ZERO)
}

/// A list of level-(k − 1) coefficients as a level-k polynomial, trailing zeros removed.
fn trimmed(mut c: Vec<RPoly>) -> RPoly {
    while c.last().is_some_and(is_zero) {
        c.pop();
    }
    RPoly::List(c)
}

/// The level-k polynomial with `c` (level k − 1) as its only coefficient in xₖ.
fn lift_level(c: RPoly) -> RPoly {
    if is_zero(&c) {
        RPoly::List(Vec::new())
    } else {
        RPoly::List(vec![c])
    }
}

/// `a` (level k ≥ j) with each node at level j replaced by `f` of its coefficient list; the rest is copied, trimmed.
/// One allocation unit is charged per coefficient visited above level j.
fn at_level<F>(ctx: &mut Ctx, a: &RPoly, k: usize, j: usize, f: &mut F) -> Res<RPoly>
where
    F: FnMut(&mut Ctx, &[RPoly]) -> Res<RPoly>,
{
    if is_zero(a) {
        return Ok(a.clone());
    }
    if k == j {
        return f(ctx, a.list());
    }
    ctx.allocate(a.list().len() as u64)?;
    let mut out = Vec::with_capacity(a.list().len());
    for c in a.list() {
        out.push(at_level(ctx, c, k - 1, j, f)?);
    }
    Ok(trimmed(out))
}

/// `a` with xⱼ replaced by the integer `c` (the level is kept; xⱼ becomes absent).
pub fn eval_var(ctx: &mut Ctx, a: &RPoly, n: usize, j: usize, c: &BigInt) -> Res<RPoly> {
    at_level(ctx, a, n, j, &mut |ctx, list| {
        // Horner in xⱼ over the level-(j − 1) coefficients.
        let mut acc = zero(j - 1);
        for coef in list.iter().rev() {
            acc = scale(ctx, &acc, c, j - 1)?;
            acc = add(ctx, &acc, coef, j - 1)?;
        }
        Ok(lift_level(acc))
    })
}

/// `a` with every xⱼ in `point` (pairs `(j, c)`) replaced by `c`.
pub fn eval_point(ctx: &mut Ctx, a: &RPoly, n: usize, point: &[(usize, BigInt)]) -> Res<RPoly> {
    let mut out = a.clone();
    for (j, c) in point {
        out = eval_var(ctx, &out, n, *j, c)?;
    }
    Ok(out)
}

/// `a` with xⱼ replaced by xⱼ + c.
pub fn shift_var(ctx: &mut Ctx, a: &RPoly, n: usize, j: usize, c: &BigInt) -> Res<RPoly> {
    if c.is_zero() {
        return Ok(a.clone());
    }
    at_level(ctx, a, n, j, &mut |ctx, list| {
        // Taylor shift by repeated synthetic division: p(x + c).
        let mut p: Vec<RPoly> = list.to_vec();
        let d = p.len();
        for i in 0..d {
            for k in (i..d - 1).rev() {
                let t = scale(ctx, &p[k + 1], c, j - 1)?;
                p[k] = add(ctx, &p[k], &t, j - 1)?;
            }
        }
        Ok(trimmed(p))
    })
}

/// The coefficient of xⱼ^k in `a`, with xⱼ absent.
pub fn coeff_var(ctx: &mut Ctx, a: &RPoly, n: usize, j: usize, k: usize) -> Res<RPoly> {
    at_level(ctx, a, n, j, &mut |ctx, list| {
        ctx.tick(1)?;
        Ok(list.get(k).cloned().map_or_else(|| zero(j), lift_level))
    })
}

/// The coefficients of `a` in xⱼ of degrees 0 … `bound`, each with xⱼ absent (one walk).
pub fn split_var(ctx: &mut Ctx, a: &RPoly, n: usize, j: usize, bound: usize) -> Res<Vec<RPoly>> {
    fn walk(ctx: &mut Ctx, a: &RPoly, k: usize, j: usize, bound: usize) -> Res<Vec<RPoly>> {
        let mut out = vec![zero(k); bound + 1];
        if is_zero(a) {
            return Ok(out);
        }
        ctx.allocate(a.list().len() as u64)?;
        if k == j {
            for (i, c) in a.list().iter().enumerate().take(bound + 1) {
                out[i] = lift_level(c.clone());
            }
            return Ok(out);
        }
        let mut parts = Vec::with_capacity(a.list().len());
        for c in a.list() {
            parts.push(walk(ctx, c, k - 1, j, bound)?);
        }
        for (i, slot) in out.iter_mut().enumerate() {
            let col: Vec<RPoly> = parts
                .iter_mut()
                .map(|p| std::mem::replace(&mut p[i], zero(0)))
                .collect();
            *slot = trimmed(col);
        }
        Ok(out)
    }
    walk(ctx, a, n, j, bound)
}

/// `a·xⱼ^k`.
pub fn mul_var_pow(ctx: &mut Ctx, a: &RPoly, n: usize, j: usize, k: usize) -> Res<RPoly> {
    if k == 0 {
        return Ok(a.clone());
    }
    at_level(ctx, a, n, j, &mut |ctx, list| {
        ctx.allocate((list.len() + k) as u64)?;
        let mut out = vec![zero(j - 1); k];
        out.extend_from_slice(list);
        Ok(RPoly::List(out))
    })
}

/// `a` without its terms of degree ≥ k in xⱼ.
pub fn truncate_var(ctx: &mut Ctx, a: &RPoly, n: usize, j: usize, k: usize) -> Res<RPoly> {
    at_level(ctx, a, n, j, &mut |ctx, list| {
        ctx.tick(1)?;
        Ok(trimmed(list.iter().take(k).cloned().collect()))
    })
}

/// The symmetric residue of `c` modulo `m` (in (−m/2, m/2]).
pub fn symmetric_residue(ctx: &mut Ctx, c: &BigInt, m: &BigInt) -> Res<BigInt> {
    let r = irem(ctx, c, m)?;
    let r = if r.is_negative() { iadd(ctx, &r, m)? } else { r };
    Ok(if &r.shl(1) > m { isub(ctx, &r, m)? } else { r })
}

/// `a` with every coefficient replaced by its symmetric residue modulo `m`.
pub fn reduce_mod(ctx: &mut Ctx, a: &RPoly, n: usize, m: &BigInt) -> Res<RPoly> {
    if n == 0 {
        let RPoly::Int(v) = a else { unreachable!("level 0") };
        return Ok(RPoly::Int(symmetric_residue(ctx, v, m)?));
    }
    if is_zero(a) {
        return Ok(a.clone());
    }
    ctx.allocate(a.list().len() as u64)?;
    let mut out = Vec::with_capacity(a.list().len());
    for c in a.list() {
        out.push(reduce_mod(ctx, c, n - 1, m)?);
    }
    Ok(trimmed(out))
}

/// The coefficients of `a` in xⱼ (ascending, trimmed), for `a` depending on xⱼ only.
pub fn to_uni(a: &RPoly, n: usize, j: usize) -> Vec<BigInt> {
    let mut out: Vec<BigInt> = Vec::new();
    for (e, v) in terms(a, n) {
        let k = e[j - 1];
        if out.len() <= k {
            out.resize(k + 1, BigInt::ZERO);
        }
        out[k] = v;
    }
    while out.last().is_some_and(BigInt::is_zero) {
        out.pop();
    }
    out
}

/// The polynomial Σ uᵢ·xⱼ^i at level n.
pub fn from_uni(ctx: &mut Ctx, u: &[BigInt], n: usize, j: usize) -> Res<RPoly> {
    let mut list = Vec::new();
    for (i, c) in u.iter().enumerate() {
        if !c.is_zero() {
            let mut e = vec![0; n];
            e[j - 1] = i;
            list.push((e, c.clone()));
        }
    }
    build(ctx, list, n)
}

/// The permutation exchanging xⱼ and xₙ (an involution), as `permute` takes it.
pub fn swap_order(n: usize, j: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (1..=n).collect();
    order.swap(j - 1, n - 1);
    order
}

/// `a` with xⱼ and xₙ exchanged.
pub fn swap_main(ctx: &mut Ctx, a: &RPoly, n: usize, j: usize) -> Res<RPoly> {
    if j == n {
        return Ok(a.clone());
    }
    reorder(ctx, a, n, &swap_order(n, j), n)
}

/// The content of `a` with respect to xⱼ: the gcd in ℤ[the others] of its coefficients in xⱼ, positive.
pub fn content_in(ctx: &mut Ctx, a: &RPoly, n: usize, j: usize) -> Res<RPoly> {
    let s = swap_main(ctx, a, n, j)?;
    let c = content(ctx, &s, n)?;
    let c = RPoly::List(if is_zero(&c) { Vec::new() } else { vec![c] });
    swap_main(ctx, &c, n, j)
}

/// The exact quotient `a / b`, or `None` when `b` does not divide `a`.
pub fn divide_or_none(ctx: &mut Ctx, a: &RPoly, b: &RPoly, n: usize) -> Res<Option<RPoly>> {
    match divide(ctx, a, b, n) {
        Ok(q) => Ok(Some(q)),
        Err(e) if e.code == Code::NonexactDivision => Ok(None),
        Err(e) => Err(e),
    }
}

/// For each variable, the gcd of its exponents in `a` (0 where it is absent).
pub fn deflation_exponents(ctx: &mut Ctx, a: &RPoly, n: usize) -> Res<Vec<u64>> {
    let mut g = vec![BigInt::ZERO; n];
    for (e, _) in terms(a, n) {
        for j in 0..n {
            g[j] = igcd(ctx, &g[j], &BigInt::from(e[j] as u64))?;
        }
    }
    Ok(g.iter().map(|v| v.to_u64().unwrap_or(0)).collect())
}

/// `a` with every exponent of xⱼ divided by `q[j − 1]` (where q > 1), or multiplied when `inflate`.
pub fn deflate(ctx: &mut Ctx, a: &RPoly, n: usize, q: &[u64], inflate: bool) -> Res<RPoly> {
    let list: Vec<_> = terms(a, n)
        .into_iter()
        .map(|(mut e, v)| {
            for j in 0..n {
                if q[j] > 1 {
                    e[j] = if inflate {
                        e[j] * q[j] as usize
                    } else {
                        e[j] / q[j] as usize
                    };
                }
            }
            (e, v)
        })
        .collect();
    build(ctx, list, n)
}

/// The exact square root of `a` with a positive base leading coefficient, or `None` when `a` is not a square.
pub fn sqrt_exact(ctx: &mut Ctx, a: &RPoly, n: usize) -> Res<Option<RPoly>> {
    ctx.tick(1)?;
    if n == 0 {
        let RPoly::Int(v) = a else { unreachable!("level 0") };
        if v.is_negative() {
            return Ok(None);
        }
        let r = isqrt(ctx, v)?;
        return Ok(if &(&r * &r) == v { Some(RPoly::Int(r)) } else { None });
    }
    if is_zero(a) {
        return Ok(Some(zero(n)));
    }
    let d = degree(a) as usize;
    if d % 2 == 1 {
        return Ok(None);
    }
    let m = d / 2;
    let c = a.list();
    let Some(top) = sqrt_exact(ctx, &c[d], n - 1)? else {
        return Ok(None);
    };
    let two_top = scale(ctx, &top, &BigInt::from(2), n - 1)?;
    let mut s = vec![zero(n - 1); m + 1];
    s[m] = top;
    for k in (0..m).rev() {
        // c[m + k] = 2·s[m]·s[k] + Σ_{i = k+1}^{m−1} s[i]·s[m + k − i]
        let mut t = c[m + k].clone();
        for i in k + 1..m {
            let p = multiply(ctx, &s[i], &s[m + k - i], n - 1)?;
            t = subtract(ctx, &t, &p, n - 1)?;
        }
        match divide_or_none(ctx, &t, &two_top, n - 1)? {
            Some(q) => s[k] = q,
            None => return Ok(None),
        }
    }
    let mut v = s;
    while v.last().is_some_and(is_zero) {
        v.pop();
    }
    let root = RPoly::List(v);
    let sq = multiply(ctx, &root, &root, n)?;
    Ok(if &sq == a { Some(root) } else { None })
}

/// A bound B on every coefficient of every divisor of `a` in ℤ[x₁…xₙ]: 2^(Σⱼ deg_{xⱼ} a)·(⌊‖a‖₂⌋ + 1). It follows
/// from the Mahler measure: \|g_i\| ≤ ∏ⱼ C(dⱼ, iⱼ)·M(g), M(g) ≤ M(a) for an integer cofactor, M(a) ≤ ‖a‖₂
/// (`review-evaluation.md` Q5).
pub fn divisor_bound(ctx: &mut Ctx, a: &RPoly, n: usize) -> Res<BigInt> {
    let mut norm2 = BigInt::ZERO;
    for (_, c) in terms(a, n) {
        let sq = imul(ctx, &c, &c)?;
        norm2 = iadd(ctx, &norm2, &sq)?;
    }
    let total: u64 = degrees(a, n).iter().map(|d| (*d).max(0) as u64).sum();
    let p2 = ipow(ctx, &BigInt::from(2), total)?;
    let root = &isqrt(ctx, &norm2)? + &BigInt::ONE;
    imul(ctx, &p2, &root)
}

/// The constant 1 at level n.
pub fn one(n: usize) -> RPoly {
    constant(BigInt::ONE, n)
}

/// The product of `factors` at level n.
pub fn product(ctx: &mut Ctx, factors: &[RPoly], n: usize) -> Res<RPoly> {
    let mut out = one(n);
    for f in factors {
        out = multiply(ctx, &out, f, n)?;
    }
    Ok(out)
}

/// The total degree of `a`.
pub fn total_degree(a: &RPoly, n: usize) -> usize {
    terms(a, n)
        .iter()
        .map(|(e, _)| e.iter().sum::<usize>())
        .max()
        .unwrap_or(0)
}

/// A point: (variable, value) pairs.
pub type Point = Vec<(usize, BigInt)>;

/// Deterministic evaluation points for the given variables, zero coordinates first: all points of max-norm 0, then
/// 1, then 2, …, each shell in a fixed order. At most `count` points are returned.
pub fn points(vars: &[usize], count: usize) -> Vec<Point> {
    let mut out = Vec::new();
    if vars.is_empty() {
        out.push(Vec::new());
        return out;
    }
    let k = vars.len();
    let mut radius: i64 = 0;
    while out.len() < count && radius < 64 {
        // Every vector in [−radius, radius]^k with max norm exactly `radius`, in lexicographic order of the
        // sequence 0, 1, −1, 2, −2, … per coordinate.
        let seq: Vec<i64> = (0..=2 * radius)
            .map(|i| {
                if i == 0 {
                    0
                } else if i % 2 == 1 {
                    (i + 1) / 2
                } else {
                    -(i / 2)
                }
            })
            .collect();
        let base = seq.len();
        let total = base.checked_pow(k as u32).unwrap_or(usize::MAX);
        let mut idx = 0usize;
        while idx < total && out.len() < count {
            let mut t = idx;
            let mut coords = Vec::with_capacity(k);
            for _ in 0..k {
                coords.push(seq[t % base]);
                t /= base;
            }
            if coords.iter().map(|c| c.abs()).max().unwrap_or(0) == radius {
                out.push(vars.iter().zip(&coords).map(|(v, c)| (*v, BigInt::from(*c))).collect());
            }
            idx += 1;
        }
        radius += 1;
    }
    out
}

#[cfg(test)]
#[path = "multivariate_tests.rs"]
pub(crate) mod tests;
