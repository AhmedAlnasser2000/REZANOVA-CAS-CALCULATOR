// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Sparse multivariate polynomials over ℚ and reduced Gröbner bases by Buchberger's algorithm with the
//! Gebauer–Möller criteria and the normal selection strategy (port of `systems/groebner.ts`; cofactor tracking, the
//! cofactor check and Buchberger's criterion in W0C-1 PORT4, beside the untracked path). Terms are kept in decreasing
//! monomial order, leading term first; zero is empty.

use std::cmp::Ordering;
use std::collections::{BTreeMap, VecDeque};

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_add, r_divide, r_is_zero, r_multiply, r_negate, rational};
use crate::core::execution::{Code, Ctx, EqError, Res};

/// A term: exponent vector and nonzero rational coefficient.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Term {
    /// Exponents, one per variable.
    pub e: Vec<u64>,
    /// Coefficient.
    pub c: Rational,
}

/// Terms in decreasing order.
pub type Poly = Vec<Term>;

/// A monomial order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    /// Graded reverse lexicographic.
    Grevlex,
    /// Lexicographic.
    Lex,
}

/// Compares monomials in the order.
pub fn compare_monomials(order: Order, a: &[u64], b: &[u64]) -> Ordering {
    if order == Order::Grevlex {
        let da: u128 = a.iter().map(|&v| u128::from(v)).sum();
        let db: u128 = b.iter().map(|&v| u128::from(v)).sum();
        if da != db {
            return da.cmp(&db);
        }
        for i in (0..a.len()).rev() {
            if a[i] != b[i] {
                return b[i].cmp(&a[i]);
            }
        }
        return Ordering::Equal;
    }
    for i in 0..a.len() {
        if a[i] != b[i] {
            return a[i].cmp(&b[i]);
        }
    }
    Ordering::Equal
}

/// Combines like terms, drops zeros and sorts.
pub fn normalize(ctx: &mut Ctx, order: Order, terms: &[Term]) -> Res<Poly> {
    let mut by_key: BTreeMap<Vec<u64>, Rational> = BTreeMap::new();
    for t in terms {
        ctx.tick(1)?;
        let next = match by_key.get(&t.e) {
            Some(old) => r_add(ctx, old, &t.c)?,
            None => t.c.clone(),
        };
        by_key.insert(t.e.clone(), next);
    }
    let mut out = Vec::with_capacity(by_key.len());
    for (e, c) in by_key {
        if !r_is_zero(ctx, &c)? {
            out.push(Term { e, c });
        }
    }
    out.sort_by(|x, y| compare_monomials(order, &y.e, &x.e));
    Ok(out)
}

fn shift(e: &[u64], m: &[u64]) -> Res<Vec<u64>> {
    let mut out = Vec::with_capacity(e.len());
    for (a, b) in e.iter().zip(m) {
        out.push(a.checked_add(*b).ok_or(EqError {
            code: Code::InvalidInput,
            reason: "exponent overflow",
        })?);
    }
    Ok(out)
}

/// `a + s·m·b` for a term `m` (exponents and coefficient `s`), by a sorted merge.
fn add_multiple<I>(ctx: &mut Ctx, order: Order, a: I, b: &[Term], me: &[u64], s: &Rational) -> Res<Poly>
where
    I: ExactSizeIterator<Item = Term>,
{
    if b.is_empty() || r_is_zero(ctx, s)? {
        return Ok(a.collect());
    }
    ctx.allocate((a.len() + b.len()) as u64)?;
    let mut shifted = Vec::with_capacity(b.len());
    for t in b {
        shifted.push(Term {
            e: shift(&t.e, me)?,
            c: r_multiply(ctx, &t.c, s)?,
        });
    }
    let mut out = Vec::with_capacity(a.len() + shifted.len());
    let mut a = a.peekable();
    let mut b = shifted.into_iter().peekable();
    loop {
        let ordering = match (a.peek(), b.peek()) {
            (None, None) => break,
            (Some(_), None) => Ordering::Greater,
            (None, Some(_)) => Ordering::Less,
            (Some(x), Some(y)) => compare_monomials(order, &x.e, &y.e),
        };
        ctx.tick(1)?;
        match ordering {
            Ordering::Greater => out.extend(a.next()),
            Ordering::Less => out.extend(b.next()),
            Ordering::Equal => {
                let (x, y) = (a.next(), b.next());
                if let (Some(x), Some(y)) = (x, y) {
                    let sum = r_add(ctx, &x.c, &y.c)?;
                    if !r_is_zero(ctx, &sum)? {
                        out.push(Term { e: x.e, c: sum });
                    }
                }
            }
        }
    }
    Ok(out)
}

fn divides(a: &[u64], b: &[u64]) -> bool {
    a.iter().zip(b).all(|(x, y)| x <= y)
}

fn lcm(a: &[u64], b: &[u64]) -> Vec<u64> {
    a.iter().zip(b).map(|(x, y)| *x.max(y)).collect()
}

fn diff(a: &[u64], b: &[u64]) -> Vec<u64> {
    a.iter().zip(b).map(|(x, y)| x - y).collect()
}

fn lead(p: &[Term]) -> &[u64] {
    &p[0].e
}

/// Full reduction of `f` by `g`.
pub fn reduce(ctx: &mut Ctx, order: Order, f: &[Term], g: &[Poly]) -> Res<Poly> {
    let mut p: VecDeque<Term> = f.iter().cloned().collect();
    let mut r = Vec::new();
    while let Some(t) = p.front() {
        ctx.tick(1)?;
        let Some(h) = g.iter().find(|h| !h.is_empty() && divides(lead(h), &t.e)) else {
            r.extend(p.pop_front());
            continue;
        };
        let m = diff(&t.e, lead(h));
        let q = r_divide(ctx, &t.c, &h[0].c)?;
        let s = r_negate(ctx, &q)?;
        p = VecDeque::from(add_multiple(ctx, order, p.into_iter(), h, &m, &s)?);
    }
    Ok(r)
}

fn scale_poly(ctx: &mut Ctx, a: &[Term], s: &Rational) -> Res<Poly> {
    if r_is_zero(ctx, s)? {
        return Ok(Vec::new());
    }
    let mut out = Vec::with_capacity(a.len());
    for t in a {
        out.push(Term {
            e: t.e.clone(),
            c: r_multiply(ctx, &t.c, s)?,
        });
    }
    Ok(out)
}

fn monic(ctx: &mut Ctx, f: Poly) -> Res<Poly> {
    if f.is_empty() {
        return Ok(f);
    }
    let one = rational(ctx, BigInt::ONE, BigInt::ONE)?;
    let s = r_divide(ctx, &one, &f[0].c)?;
    scale_poly(ctx, &f, &s)
}

fn s_polynomial(ctx: &mut Ctx, order: Order, f: &[Term], g: &[Term]) -> Res<Poly> {
    let l = lcm(lead(f), lead(g));
    let (mf, mg) = (diff(&l, lead(f)), diff(&l, lead(g)));
    let one = rational(ctx, BigInt::ONE, BigInt::ONE)?;
    let sf = r_divide(ctx, &one, &f[0].c)?;
    let ig = r_divide(ctx, &one, &g[0].c)?;
    let sg = r_negate(ctx, &ig)?;
    let first = add_multiple(ctx, order, Vec::new().into_iter(), f, &mf, &sf)?;
    add_multiple(ctx, order, first.into_iter(), g, &mg, &sg)
}

type Pair = (usize, usize, Vec<u64>);

fn insert(g: &mut Vec<Poly>, pairs: &mut Vec<Pair>, h: Poly) {
    let lt = lead(&h).to_vec();
    let k = g.len();
    g.push(h);
    // Gebauer–Möller: drop new pairs whose lcm is a proper multiple of another new pair's lcm, or coprime pairs.
    let all: Vec<Pair> = (0..k)
        .filter(|&i| !g[i].is_empty())
        .map(|i| (i, k, lcm(lead(&g[i]), &lt)))
        .collect();
    let mut fresh: Vec<Pair> = all
        .iter()
        .filter(|(i, _, l)| !all.iter().any(|(j, _, m)| j != i && divides(m, l) && m != l))
        .cloned()
        .collect();
    let mut seen: Vec<Vec<u64>> = Vec::new();
    fresh.retain(|(_, _, l)| {
        if seen.contains(l) {
            return false;
        }
        seen.push(l.clone());
        true
    });
    fresh.retain(|(i, _, l)| {
        let product: Option<Vec<u64>> = lead(&g[*i]).iter().zip(&lt).map(|(a, b)| a.checked_add(*b)).collect();
        product.as_ref() != Some(l)
    });
    // Old pairs whose lcm is divisible by lt and differs from both new lcms are redundant.
    pairs.retain(|(i, j, l)| !(divides(&lt, l) && lcm(lead(&g[*i]), &lt) != *l && lcm(lead(&g[*j]), &lt) != *l));
    pairs.extend(fresh);
}

/// A reduced Gröbner basis of the inputs (monic, sorted by decreasing leading monomial).
/// W2d profile section (feature `profile` only): the work of `groebner`.
pub fn groebner(ctx: &mut Ctx, order: Order, inputs: &[Poly]) -> Res<Vec<Poly>> {
    #[cfg(feature = "profile")]
    crate::core::profile::open();
    let start = ctx.usage().0;
    let r = groebner_profiled(ctx, order, inputs);
    #[cfg(feature = "profile")]
    crate::core::profile::close("groebner", ctx.usage().0 - start);
    let _ = start;
    r
}

fn groebner_profiled(ctx: &mut Ctx, order: Order, inputs: &[Poly]) -> Res<Vec<Poly>> {
    let mut g: Vec<Poly> = Vec::new();
    let mut pairs: Vec<Pair> = Vec::new();
    for input in inputs {
        let f = reduce(ctx, order, input, &g)?;
        if !f.is_empty() {
            let m = monic(ctx, f)?;
            insert(&mut g, &mut pairs, m);
        }
    }
    while !pairs.is_empty() {
        ctx.tick(1)?;
        // Stable, as JavaScript's sort: equal lcms keep their order, and the last one is taken.
        pairs.sort_by(|a, b| compare_monomials(order, &b.2, &a.2));
        let Some((i, j, _)) = pairs.pop() else { break };
        let s = s_polynomial(ctx, order, &g[i], &g[j])?;
        let h = reduce(ctx, order, &s, &g)?;
        if !h.is_empty() {
            let m = monic(ctx, h)?;
            insert(&mut g, &mut pairs, m);
        }
    }
    // Interreduce to the reduced basis.
    let minimal: Vec<Poly> = g
        .iter()
        .enumerate()
        .filter(|(i, p)| {
            !g.iter()
                .enumerate()
                .any(|(j, h)| j != *i && divides(lead(h), lead(p)) && (lead(h) != lead(p) || j < *i))
        })
        .map(|(_, p)| p.clone())
        .collect();
    let mut reduced = Vec::with_capacity(minimal.len());
    for (i, p) in minimal.iter().enumerate() {
        let others: Vec<Poly> = minimal
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, q)| q.clone())
            .collect();
        let r = reduce(ctx, order, p, &others)?;
        reduced.push(monic(ctx, r)?);
    }
    reduced.sort_by(|a, b| compare_monomials(order, lead(b), lead(a)));
    Ok(reduced)
}

/// A basis element with optional cofactors over the inputs (`Tracked`).
#[derive(Clone, Debug)]
pub struct Tracked {
    /// The element.
    pub p: Poly,
    /// Its cofactors, one per input.
    pub cof: Option<Vec<Poly>>,
}

/// Full reduction of `f` by `g`; cofactors (when tracked) follow every step.
fn reduce_tracked(ctx: &mut Ctx, order: Order, f: &Tracked, g: &[Tracked]) -> Res<Tracked> {
    let mut p: VecDeque<Term> = f.p.iter().cloned().collect();
    let mut cof = f.cof.clone();
    let mut r = Vec::new();
    while let Some(t) = p.front() {
        ctx.tick(1)?;
        let Some(h) = g.iter().find(|h| !h.p.is_empty() && divides(lead(&h.p), &t.e)) else {
            r.extend(p.pop_front());
            continue;
        };
        let m = diff(&t.e, lead(&h.p));
        let q = r_divide(ctx, &t.c, &h.p[0].c)?;
        let s = r_negate(ctx, &q)?;
        p = VecDeque::from(add_multiple(ctx, order, p.into_iter(), &h.p, &m, &s)?);
        if let (Some(c), Some(hc)) = (&cof, &h.cof) {
            let mut next = Vec::with_capacity(c.len());
            for (i, ci) in c.iter().enumerate() {
                next.push(add_multiple(ctx, order, ci.clone().into_iter(), &hc[i], &m, &s)?);
            }
            cof = Some(next);
        }
    }
    Ok(Tracked { p: r, cof })
}

fn monic_tracked(ctx: &mut Ctx, f: Tracked) -> Res<Tracked> {
    if f.p.is_empty() {
        return Ok(f);
    }
    let one = rational(ctx, BigInt::ONE, BigInt::ONE)?;
    let s = r_divide(ctx, &one, &f.p[0].c)?;
    let p = scale_poly(ctx, &f.p, &s)?;
    let cof = match f.cof {
        Some(c) => {
            let mut out = Vec::with_capacity(c.len());
            for ci in &c {
                out.push(scale_poly(ctx, ci, &s)?);
            }
            Some(out)
        }
        None => None,
    };
    Ok(Tracked { p, cof })
}

fn s_polynomial_tracked(ctx: &mut Ctx, order: Order, f: &Tracked, g: &Tracked) -> Res<Tracked> {
    let l = lcm(lead(&f.p), lead(&g.p));
    let (mf, mg) = (diff(&l, lead(&f.p)), diff(&l, lead(&g.p)));
    let one = rational(ctx, BigInt::ONE, BigInt::ONE)?;
    let sf = r_divide(ctx, &one, &f.p[0].c)?;
    let one = rational(ctx, BigInt::ONE, BigInt::ONE)?;
    let ig = r_divide(ctx, &one, &g.p[0].c)?;
    let sg = r_negate(ctx, &ig)?;
    let first = add_multiple(ctx, order, Vec::new().into_iter(), &f.p, &mf, &sf)?;
    let p = add_multiple(ctx, order, first.into_iter(), &g.p, &mg, &sg)?;
    let (Some(fc), Some(gc)) = (&f.cof, &g.cof) else {
        return Ok(Tracked { p, cof: None });
    };
    let mut cof = Vec::with_capacity(fc.len());
    for (i, c) in fc.iter().enumerate() {
        let first = add_multiple(ctx, order, Vec::new().into_iter(), c, &mf, &sf)?;
        cof.push(add_multiple(ctx, order, first.into_iter(), &gc[i], &mg, &sg)?);
    }
    Ok(Tracked { p, cof: Some(cof) })
}

/// A reduced Gröbner basis of the inputs with cofactors when `track` is set (`groebner(…, track)`).
/// W2d profile section (feature `profile` only): the work of `groebner_tracked`.
pub fn groebner_tracked(ctx: &mut Ctx, order: Order, inputs: &[Poly], track: bool) -> Res<Vec<Tracked>> {
    #[cfg(feature = "profile")]
    crate::core::profile::open();
    let start = ctx.usage().0;
    let r = groebner_tracked_profiled(ctx, order, inputs, track);
    #[cfg(feature = "profile")]
    crate::core::profile::close("groebner_tracked", ctx.usage().0 - start);
    let _ = start;
    r
}

fn groebner_tracked_profiled(ctx: &mut Ctx, order: Order, inputs: &[Poly], track: bool) -> Res<Vec<Tracked>> {
    let mut g: Vec<Tracked> = Vec::new();
    let mut leads: Vec<Poly> = Vec::new();
    let mut pairs: Vec<Pair> = Vec::new();
    let push = |g: &mut Vec<Tracked>, leads: &mut Vec<Poly>, pairs: &mut Vec<Pair>, h: Tracked| {
        insert(leads, pairs, h.p.clone());
        g.push(h);
    };
    for (i, input) in inputs.iter().enumerate() {
        let cof = if track {
            let mut unit = Vec::with_capacity(inputs.len());
            for (j, f) in inputs.iter().enumerate() {
                unit.push(if j == i {
                    let width = f.first().map_or(0, |t| t.e.len());
                    vec![Term {
                        e: vec![0; width],
                        c: rational(ctx, BigInt::ONE, BigInt::ONE)?,
                    }]
                } else {
                    Vec::new()
                });
            }
            Some(unit)
        } else {
            None
        };
        let f = reduce_tracked(ctx, order, &Tracked { p: input.clone(), cof }, &g)?;
        if !f.p.is_empty() {
            let m = monic_tracked(ctx, f)?;
            push(&mut g, &mut leads, &mut pairs, m);
        }
    }
    while !pairs.is_empty() {
        ctx.tick(1)?;
        pairs.sort_by(|a, b| compare_monomials(order, &b.2, &a.2));
        let Some((i, j, _)) = pairs.pop() else { break };
        let s = s_polynomial_tracked(ctx, order, &g[i], &g[j])?;
        let h = reduce_tracked(ctx, order, &s, &g)?;
        if !h.p.is_empty() {
            let m = monic_tracked(ctx, h)?;
            push(&mut g, &mut leads, &mut pairs, m);
        }
    }
    // Interreduce to the reduced basis.
    let minimal: Vec<Tracked> = g
        .iter()
        .enumerate()
        .filter(|(i, p)| {
            !g.iter()
                .enumerate()
                .any(|(j, h)| j != *i && divides(lead(&h.p), lead(&p.p)) && (lead(&h.p) != lead(&p.p) || j < *i))
        })
        .map(|(_, p)| p.clone())
        .collect();
    let mut reduced = Vec::with_capacity(minimal.len());
    for (i, p) in minimal.iter().enumerate() {
        let others: Vec<Tracked> = minimal
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, q)| q.clone())
            .collect();
        let r = reduce_tracked(ctx, order, p, &others)?;
        reduced.push(monic_tracked(ctx, r)?);
    }
    reduced.sort_by(|a, b| compare_monomials(order, lead(&b.p), lead(&a.p)));
    Ok(reduced)
}

/// Buchberger's criterion: every S-polynomial reduces to zero (an independent check that G is a Gröbner basis)
/// (`isGroebner`).
pub fn is_groebner(ctx: &mut Ctx, order: Order, g: &[Poly]) -> Res<bool> {
    let t: Vec<Tracked> = g
        .iter()
        .map(|p| Tracked {
            p: p.clone(),
            cof: None,
        })
        .collect();
    for i in 0..t.len() {
        for j in i + 1..t.len() {
            ctx.tick(1)?;
            let (a, b) = (lead(&t[i].p), lead(&t[j].p));
            if a.iter().zip(b).all(|(v, w)| *v == 0 || *w == 0) {
                continue;
            }
            let s = s_polynomial_tracked(ctx, order, &t[i], &t[j])?;
            if !reduce_tracked(ctx, order, &s, &t)?.p.is_empty() {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// `a + b`.
fn add_polys(ctx: &mut Ctx, order: Order, a: Poly, b: &[Term]) -> Res<Poly> {
    let width = a.first().or(b.first()).map_or(0, |t| t.e.len());
    let one = rational(ctx, BigInt::ONE, BigInt::ONE)?;
    add_multiple(ctx, order, a.into_iter(), b, &vec![0; width], &one)
}

fn multiply_poly(ctx: &mut Ctx, order: Order, a: &[Term], b: &[Term]) -> Res<Poly> {
    let mut out: Poly = Vec::new();
    for t in a {
        out = add_multiple(ctx, order, out.into_iter(), b, &t.e, &t.c)?;
    }
    Ok(out)
}

/// Every basis element must equal its cofactor combination of the inputs (`checkCofactors`).
pub fn check_cofactors(ctx: &mut Ctx, order: Order, inputs: &[Poly], g: &Tracked) -> Res<()> {
    let ok = g.cof.as_ref().is_some_and(|c| c.len() == inputs.len());
    if !ok {
        return Err(EqError {
            code: Code::VerificationFailed,
            reason: "missing cofactors",
        });
    }
    let mut sum: Poly = Vec::new();
    for (i, c) in g.cof.as_ref().expect("checked").iter().enumerate() {
        let m = multiply_poly(ctx, order, c, &inputs[i])?;
        sum = add_polys(ctx, order, sum, &m)?;
    }
    for t in &g.p {
        sum.push(Term {
            e: t.e.clone(),
            c: r_negate(ctx, &t.c)?,
        });
    }
    if !normalize(ctx, order, &sum)?.is_empty() {
        return Err(EqError {
            code: Code::VerificationFailed,
            reason: "a basis element is not the combination its cofactors claim",
        });
    }
    Ok(())
}

/// Canonical JSON of a basis, as TypeScript's spike output: `[[{"e":[…],"c":"n/d"}…]…]`.
pub fn basis_json(basis: &[Poly]) -> String {
    let poly = |p: &Poly| {
        let terms: Vec<String> = p
            .iter()
            .map(|t| {
                let e: Vec<String> = t.e.iter().map(u64::to_string).collect();
                format!("{{\"e\":[{}],\"c\":\"{}\"}}", e.join(","), t.c.text())
            })
            .collect();
        format!("[{}]", terms.join(","))
    };
    format!("[{}]", basis.iter().map(poly).collect::<Vec<_>>().join(","))
}
