// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2e step 3 (spec §8.6 item 2b; decisions 72, 85, 86): the cover certificate over ℚ, and the certified basis.
//!
//! The recipe of a signature run modulo p (`signature.rs`) is followed over ℚ: each step's candidate (an input
//! (Eᵢ, gᵢ), or t times an element already rebuilt) is reduced regularly with exact integer arithmetic. So every
//! rebuilt pair lies in M = {(u, v) : u·g = v} with the signature it claims, by construction:
//! - a strict reducer t·(u_j, v_j) has t·lm(u_j) below the signature, so lm(u) does not move;
//! - an equal-signature reducer is used only at the top and only when lc(u) stays nonzero (tracked exactly);
//! - a step the recipe calls a syzygy must reduce to zero here too.
//!
//! The principal syzygies v_k·u_j − v_j·u_k are added from exact leading data. Then Theorem 2.3(c) of Gao–Volny–Wang
//! is checked on every J-pair of the rebuilt elements, with their exact leading data. When it holds, the rebuilt pairs
//! are a strong Gröbner basis of M, so their v's are a Gröbner basis of the ideal (Proposition 2.2), whatever the
//! prime and whatever the recipe. A recipe that does not lead there fails here; it never passes a wrong basis.
//!
//! Decision 86: the certified basis, reduced, is the ideal's reduced Gröbner basis over ℚ, the one Buchberger's
//! algorithm returns. It replaces that algorithm in the solver, and the tracked cofactors in the verifier, which
//! follows the solver's recipe (decision 85).

use std::collections::BinaryHeap;

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{iexact, igcd, imul, isub};
use crate::core::algebra::modular::word_prime;
use crate::core::algebra::rational::{Rational, r_multiply, r_subtract, rational};
use crate::core::execution::{Ctx, Res, measured};
use crate::core::systems::groebner::Term;
use crate::core::systems::monomial::{Key, Mono, MonoMap, Packing, TermOrder};
use crate::core::systems::signature::{
    Leads, Outcome, Overflow, Sig, Source, Step, input_mod, normal_set, signature_basis,
};

/// Fraction-free scalings of a reduction between two divisions by its common content.
const CONTENT_EVERY: usize = 4;

/// Primes tried before the caller keeps Buchberger's algorithm (a prime whose run is not certified over ℚ is set
/// aside).
const PRIMES: usize = 3;

/// An integer polynomial, primitive, terms decreasing.
type IntPoly = Vec<(Mono, BigInt)>;

/// A rebuilt pair: signature, v (primitive) and lc(u) for that scaling of v.
struct Pair {
    sig: Sig,
    v: IntPoly,
    lcu: Rational,
    /// lc(v)/lc(u), normalized, for the equal-signature cases.
    ratio: Rational,
}

/// The certified basis's leading data.
#[derive(Clone, Debug)]
pub struct Certified {
    /// The minimal leading monomials of the Gröbner basis.
    pub lms: Vec<Mono>,
    /// The dimension of the quotient, when finite.
    pub count: Option<usize>,
    /// One rebuilt v for each minimal leading monomial (primitive integer polynomials, increasing leading monomial):
    /// a minimal Gröbner basis of the ideal.
    pub minimal: Vec<Vec<(Mono, BigInt)>>,
}

/// Why a recipe failed.
pub type Failure = &'static str;

/// An input over ℚ as a primitive integer polynomial and the scale λ with λ·f = that polynomial.
fn integer_input(ctx: &mut Ctx, k: &Packing, f: &[Term]) -> Res<Option<(IntPoly, Rational)>> {
    let mut den = BigInt::ONE;
    for t in f {
        let g = igcd(ctx, &den, &t.c.den)?;
        let q = iexact(ctx, &den, &g)?;
        den = imul(ctx, &q, &t.c.den)?;
    }
    let mut out = Vec::with_capacity(f.len());
    let mut content = BigInt::ZERO;
    for t in f {
        let Some(m) = k.pack(&t.e) else {
            return Ok(None);
        };
        let q = iexact(ctx, &den, &t.c.den)?;
        let a = imul(ctx, &t.c.num, &q)?;
        content = igcd(ctx, &content, &a)?;
        out.push((m, a));
    }
    if content.is_zero() {
        return Ok(None);
    }
    for (_, a) in &mut out {
        *a = iexact(ctx, a, &content)?;
    }
    out.retain(|(_, a)| !a.is_zero());
    out.sort_by(|a, b| k.cmp(b.0, a.0));
    Ok(Some((out, rational(ctx, den, content)?)))
}

/// The ratio lc(v)/lc(u).
fn ratio(ctx: &mut Ctx, v: &IntPoly, lcu: &Rational) -> Res<Rational> {
    let l = rational(ctx, v[0].1.clone(), BigInt::ONE)?;
    let inv = rational(ctx, lcu.den.clone(), lcu.num.clone())?;
    r_multiply(ctx, &l, &inv)
}

/// A reducer: the pair, the multiplier, and whether its signature equals the candidate's.
type Reducer = Option<(usize, Mono, bool)>;

/// A regular reducer of the term c·m (see `signature::regular_reducer`): strict ones first, then at the top one of
/// equal signature whose use keeps lc(u) nonzero. Returns the pair, the multiplier, and the new lc(u) for an
/// equal-signature one.
#[allow(clippy::too_many_arguments)]
fn regular_reducer(
    ctx: &mut Ctx,
    k: &Packing,
    pairs: &[Pair],
    m: Mono,
    sig: &Sig,
    top: bool,
    lcu: &Rational,
    c: &BigInt,
) -> Res<Result<Reducer, Failure>> {
    let mut equal = None;
    for (j, e) in pairs.iter().enumerate() {
        let lm = e.v[0].0;
        if !k.divides(lm, m) {
            continue;
        }
        let t = k.quotient(m, lm);
        let Some(s) = e.sig.times(k, t) else {
            return Ok(Err("an exponent is too large for this check"));
        };
        match s.order(k, sig) {
            std::cmp::Ordering::Less => return Ok(Ok(Some((j, t, false)))),
            std::cmp::Ordering::Equal if top && equal.is_none() => {
                // lc(u) after the step: a·lcu − b·lcu_j with a = ℓ/g, b = c/g; zero exactly when c/ℓ = lcu/lcu_j.
                let (a, b) = scalars(ctx, c, &e.v[0].1)?;
                if !next_lcu(ctx, &a, &b, lcu, &e.lcu)?.num.is_zero() {
                    equal = Some((j, t, true));
                }
            }
            _ => {}
        }
    }
    Ok(Ok(equal))
}

/// a = ℓ/g and b = c/g with g = gcd(c, ℓ), so that a·c − b·ℓ = 0.
fn scalars(ctx: &mut Ctx, c: &BigInt, l: &BigInt) -> Res<(BigInt, BigInt)> {
    let g = igcd(ctx, c, l)?;
    Ok((iexact(ctx, l, &g)?, iexact(ctx, c, &g)?))
}

/// a·lcu − b·lcu_j.
fn next_lcu(ctx: &mut Ctx, a: &BigInt, b: &BigInt, lcu: &Rational, lcu_j: &Rational) -> Res<Rational> {
    let x = r_multiply(ctx, &Rational::integer(a.clone()), lcu)?;
    let y = r_multiply(ctx, &Rational::integer(b.clone()), lcu_j)?;
    r_subtract(ctx, &x, &y)
}

/// Full regular reduction over ℚ, fraction-free: v ← a·v − b·t·v_j, with the common content divided out every
/// `CONTENT_EVERY` scalings (and lc(u) with it). The result is primitive, with its lc(u).
fn reduce(
    ctx: &mut Ctx,
    k: &Packing,
    pairs: &[Pair],
    sig: &Sig,
    v: IntPoly,
    mut lcu: Rational,
) -> Res<Result<(IntPoly, Rational), Failure>> {
    let mut acc: MonoMap<BigInt> = MonoMap::default();
    let mut heap: BinaryHeap<(Key, Mono)> = BinaryHeap::with_capacity(v.len());
    for (m, c) in v {
        acc.insert(m, c);
        heap.push((k.key(m), m));
    }
    let mut out: IntPoly = Vec::new();
    let mut top = true;
    let mut scaled = 0usize;
    while let Some((_, m)) = heap.pop() {
        let Some(c) = acc.remove(&m) else { continue };
        if c.is_zero() {
            continue;
        }
        ctx.tick(pairs.len() as u64 / 8 + 1)?;
        let found = match regular_reducer(ctx, k, pairs, m, sig, top, &lcu, &c)? {
            Ok(x) => x,
            Err(e) => return Ok(Err(e)),
        };
        let Some((j, t, equal)) = found else {
            out.push((m, c));
            top = false;
            continue;
        };
        let r = &pairs[j];
        let (a, b) = scalars(ctx, &c, &r.v[0].1)?;
        if a != BigInt::ONE {
            for x in acc.values_mut() {
                *x = imul(ctx, x, &a)?;
            }
            for (_, x) in &mut out {
                *x = imul(ctx, x, &a)?;
            }
            scaled += 1;
        }
        lcu = if equal {
            next_lcu(ctx, &a, &b, &lcu, &r.lcu)?
        } else {
            r_multiply(ctx, &Rational::integer(a), &lcu)?
        };
        for (mr, x) in &r.v[1..] {
            let Some(mm) = k.mul(t, *mr) else {
                return Ok(Err("an exponent is too large for this check"));
            };
            let sub = imul(ctx, &b, x)?;
            let entry = acc.entry(mm).or_insert_with(|| {
                heap.push((k.key(mm), mm));
                BigInt::ZERO
            });
            *entry = isub(ctx, entry, &sub)?;
        }
        // The common content, divided out every few scalings, keeps the coefficients from growing by lc(v_j) at
        // every step (measured: a third of the work on Katsura-8 and Cyclic-7).
        if scaled >= CONTENT_EVERY {
            scaled = 0;
            let mut g = BigInt::ZERO;
            for x in acc.values().chain(out.iter().map(|(_, x)| x)) {
                if !x.is_zero() {
                    g = igcd(ctx, &g, x)?;
                    if g == BigInt::ONE {
                        break;
                    }
                }
            }
            if g != BigInt::ONE && !g.is_zero() {
                for x in acc.values_mut() {
                    if !x.is_zero() {
                        *x = iexact(ctx, x, &g)?;
                    }
                }
                for (_, x) in &mut out {
                    *x = iexact(ctx, x, &g)?;
                }
                let inv = rational(ctx, BigInt::ONE, g)?;
                lcu = r_multiply(ctx, &lcu, &inv)?;
            }
        }
    }
    if out.is_empty() {
        return Ok(Ok((out, lcu)));
    }
    let mut content = BigInt::ZERO;
    for (_, x) in &out {
        content = igcd(ctx, &content, x)?;
        if content == BigInt::ONE {
            break;
        }
    }
    if content != BigInt::ONE {
        for (_, x) in &mut out {
            *x = iexact(ctx, x, &content)?;
        }
        let inv = rational(ctx, BigInt::ONE, content)?;
        lcu = r_multiply(ctx, &lcu, &inv)?;
    }
    Ok(Ok((out, lcu)))
}

/// Follows `steps` over ℚ from `inputs` (nonzero, terms decreasing), then checks the cover criterion. `Err` names the
/// first thing that failed.
pub fn rebuild(ctx: &mut Ctx, k: Packing, inputs: &[Vec<Term>], steps: &[Step]) -> Res<Result<Certified, Failure>> {
    let mut ints = Vec::with_capacity(inputs.len());
    for f in inputs {
        let Some(x) = integer_input(ctx, &k, f)? else {
            return Ok(Err("an input does not fit the packing"));
        };
        ints.push(x);
    }
    let mut leads = Leads::new(k, inputs.len());
    let mut pairs: Vec<Pair> = Vec::new();
    for step in steps {
        ctx.tick(1)?;
        let (sig, v, lcu) = match step.source {
            Source::Input(i) => {
                let Some((g, lambda)) = ints.get(i as usize) else {
                    return Ok(Err("the recipe names an input that does not exist"));
                };
                (Sig::unit(i, g[0].0), g.clone(), lambda.clone())
            }
            Source::Multiple { of, t } => {
                let Some(e) = pairs.get(of as usize) else {
                    return Ok(Err("the recipe names an element not yet built"));
                };
                if !k.valid(t) {
                    return Ok(Err("the recipe holds a malformed monomial"));
                }
                let Some(sig) = e.sig.times(&k, t) else {
                    return Ok(Err("an exponent is too large for this check"));
                };
                let mut v = Vec::with_capacity(e.v.len());
                for (m, a) in &e.v {
                    let Some(tm) = k.mul(t, *m) else {
                        return Ok(Err("an exponent is too large for this check"));
                    };
                    v.push((tm, a.clone()));
                }
                (sig, v, e.lcu.clone())
            }
        };
        ctx.tick(v.len() as u64)?;
        let (v, lcu) = match reduce(ctx, &k, &pairs, &sig, v, lcu)? {
            Ok(x) => x,
            Err(e) => return Ok(Err(e)),
        };
        match (step.outcome, v.is_empty()) {
            (Outcome::Syzygy, true) => {
                let work = leads.add_syzygy(sig);
                ctx.tick(work)?;
            }
            (Outcome::Element, false) => {
                let r = ratio(ctx, &v, &lcu)?;
                let idx = pairs.len();
                leads.add_element(sig, v[0].0);
                pairs.push(Pair { sig, v, lcu, ratio: r });
                for j in 0..idx {
                    ctx.tick(1)?;
                    let same = pairs[j].ratio == pairs[idx].ratio;
                    match leads.principal(j, idx, same) {
                        Ok(Some(s)) => ctx.tick(leads.add_syzygy(s))?,
                        Ok(None) => {}
                        Err(Overflow) => return Ok(Err("an exponent is too large for this check")),
                    }
                }
            }
            (Outcome::Syzygy, false) => return Ok(Err("a step the recipe calls a syzygy does not reduce to zero")),
            (Outcome::Element, true) => return Ok(Err("a step the recipe calls an element reduces to zero")),
        }
    }
    if !leads.spans_inputs() {
        return Ok(Err("an input's signature is missing"));
    }
    let n = pairs.len();
    for j in 0..n {
        for i in j + 1..n {
            ctx.tick(1)?;
            let same = pairs[j].ratio == pairs[i].ratio;
            let jp = match leads.jpair(j, i, same) {
                Ok(x) => x,
                Err(Overflow) => return Ok(Err("an exponent is too large for this check")),
            };
            if let Some(jp) = jp {
                let (covered, work) = leads.covered(&jp.sig, jp.lmv);
                ctx.tick(work)?;
                if !covered {
                    return Ok(Err("a J-pair is not covered"));
                }
            }
        }
    }
    let mut order: Vec<usize> = (0..pairs.len()).collect();
    order.sort_by(|&a, &b| k.cmp(pairs[a].v[0].0, pairs[b].v[0].0).then(a.cmp(&b)));
    let mut lms: Vec<Mono> = Vec::new();
    let mut minimal = Vec::new();
    for i in order {
        let m = pairs[i].v[0].0;
        if !lms.iter().any(|&l| k.divides(l, m)) {
            lms.push(m);
            minimal.push(std::mem::take(&mut pairs[i].v));
        }
    }
    let count = normal_set(ctx, &k, &lms)?.map(|b| b.len());
    Ok(Ok(Certified { lms, count, minimal }))
}

/// The reduced Gröbner basis over ℚ from a certified minimal one: each element's tail fully reduced by the elements
/// already reduced, in increasing leading monomial (a tail's terms are below its leading monomial, so their reducers
/// come earlier), then made monic. Returned by decreasing leading monomial, as `groebner::groebner` returns it.
pub fn reduced_over_q(ctx: &mut Ctx, k: &Packing, minimal: &[Vec<(Mono, BigInt)>]) -> Res<Option<Vec<Vec<Term>>>> {
    let mut done: Vec<IntPoly> = Vec::with_capacity(minimal.len());
    for g in minimal {
        let Some(tail) = reduce_plain(ctx, k, &done, &g[1..])? else {
            return Ok(None);
        };
        let lead = g[0].1.clone();
        // Tail and lead share the factor the fraction-free reduction applied: tail = a·(true tail) with lead·a.
        let (a, tail) = tail;
        let lead = imul(ctx, &lead, &a)?;
        let mut r = vec![(g[0].0, lead)];
        r.extend(tail);
        let mut content = BigInt::ZERO;
        for (_, x) in &r {
            content = igcd(ctx, &content, x)?;
        }
        if content != BigInt::ONE && !content.is_zero() {
            for (_, x) in &mut r {
                *x = iexact(ctx, x, &content)?;
            }
        }
        done.push(r);
    }
    let mut out = Vec::with_capacity(done.len());
    for g in done.iter().rev() {
        let mut terms = Vec::with_capacity(g.len());
        for (m, c) in g {
            terms.push(Term {
                e: k.unpack(*m),
                c: rational(ctx, c.clone(), g[0].1.clone())?,
            });
        }
        out.push(terms);
    }
    out.sort_by(|a, b| {
        let (x, y) = (k.pack(&a[0].e).expect("packed"), k.pack(&b[0].e).expect("packed"));
        k.cmp(y, x)
    });
    Ok(Some(out))
}

/// Full reduction of `v` by `reducers` (no signatures), fraction-free: the result is a·v's normal form for the integer
/// a returned with it. `None` when an exponent overflows.
fn reduce_plain(
    ctx: &mut Ctx,
    k: &Packing,
    reducers: &[IntPoly],
    v: &[(Mono, BigInt)],
) -> Res<Option<(BigInt, IntPoly)>> {
    let mut acc: MonoMap<BigInt> = MonoMap::default();
    let mut heap: BinaryHeap<(Key, Mono)> = BinaryHeap::with_capacity(v.len());
    for (m, c) in v {
        acc.insert(*m, c.clone());
        heap.push((k.key(*m), *m));
    }
    let mut out: IntPoly = Vec::new();
    let mut scale = BigInt::ONE;
    while let Some((_, m)) = heap.pop() {
        let Some(c) = acc.remove(&m) else { continue };
        if c.is_zero() {
            continue;
        }
        ctx.tick(reducers.len() as u64 / 8 + 1)?;
        let Some(r) = reducers.iter().find(|r| k.divides(r[0].0, m)) else {
            out.push((m, c));
            continue;
        };
        let t = k.quotient(m, r[0].0);
        let (a, b) = scalars(ctx, &c, &r[0].1)?;
        if a != BigInt::ONE {
            for x in acc.values_mut() {
                *x = imul(ctx, x, &a)?;
            }
            for (_, x) in &mut out {
                *x = imul(ctx, x, &a)?;
            }
            scale = imul(ctx, &scale, &a)?;
        }
        for (mr, x) in &r[1..] {
            let Some(mm) = k.mul(t, *mr) else {
                return Ok(None);
            };
            let sub = imul(ctx, &b, x)?;
            let entry = acc.entry(mm).or_insert_with(|| {
                heap.push((k.key(mm), mm));
                BigInt::ZERO
            });
            *entry = isub(ctx, entry, &sub)?;
        }
    }
    Ok(Some((scale, out)))
}

/// A certified reduced basis over ℚ and the recipe that certified it.
pub type CertifiedBasis = (Vec<Vec<Term>>, Vec<Step>);

/// W2e step 3 (decision 86): the reduced Gröbner basis of `inputs` over ℚ in grevlex (`width` variables), certified,
/// with the recipe that certified it. Modulo each of the first few primes for which every input is permissible:
/// the signature run (`signature.rs`), its recipe followed over ℚ with the cover criterion checked (`rebuild`), and the
/// certified basis reduced. The reduced basis of an ideal is unique, so this is exactly what Buchberger's algorithm
/// (`groebner::groebner`) returns. `None` when no prime certifies (the caller keeps Buchberger's algorithm).
pub fn certified_basis(ctx: &mut Ctx, inputs: &[Vec<Term>], width: usize) -> Res<Option<CertifiedBasis>> {
    certified_basis_in(ctx, inputs, width, TermOrder::Grevlex)
}

/// `certified_basis` in another term order (decision 89): the reduced basis in `order`, its terms and elements sorted
/// in that order.
pub fn certified_basis_in(
    ctx: &mut Ctx,
    inputs: &[Vec<Term>],
    width: usize,
    order: TermOrder,
) -> Res<Option<CertifiedBasis>> {
    let Some(k) = Packing::with_order(width, order) else {
        return Ok(None);
    };
    if inputs.is_empty() || inputs.iter().flatten().any(|t| k.pack(&t.e).is_none()) {
        return Ok(None);
    }
    let mut index = 0;
    let mut tried = 0;
    while tried < PRIMES {
        let Some(p) = word_prime(ctx, index)? else {
            return Ok(None);
        };
        index += 1;
        let mut modular = Vec::with_capacity(inputs.len());
        for f in inputs {
            match input_mod(ctx, &k, f, p)? {
                Some(m) => modular.push(m),
                None => break,
            }
        }
        if modular.len() < inputs.len() {
            continue;
        }
        tried += 1;
        // W2e step 3 sections (feature `profile` only).
        let Some(run) = measured!("sig_basis", ctx, signature_basis(ctx, k, &modular, p))? else {
            return Ok(None);
        };
        let Ok(certified) = measured!("sig_rebuild", ctx, rebuild(ctx, k, inputs, &run.steps))? else {
            continue;
        };
        let Some(basis) = measured!("sig_reduce", ctx, reduced_over_q(ctx, &k, &certified.minimal))? else {
            return Ok(None);
        };
        return Ok(Some((basis, run.steps)));
    }
    Ok(None)
}

/// W2e step 4d (decision 95): the reduced basis of `inputs` in `order`, rebuilt over ℚ from a recipe and certified by
/// the cover check, as the verifier does in grevlex (decision 85). `Err` names why the recipe does not certify.
pub fn certify_recipe(
    ctx: &mut Ctx,
    inputs: &[Vec<Term>],
    width: usize,
    order: TermOrder,
    steps: &[Step],
) -> Res<Result<Vec<Vec<Term>>, Failure>> {
    let Some(k) = Packing::with_order(width, order) else {
        return Ok(Err("the system has too many unknowns for this check"));
    };
    if inputs.iter().flatten().any(|t| k.pack(&t.e).is_none()) {
        return Ok(Err("an exponent is too large for this check"));
    }
    let certified = match rebuild(ctx, k, inputs, steps)? {
        Ok(c) => c,
        Err(reason) => return Ok(Err(reason)),
    };
    Ok(match reduced_over_q(ctx, &k, &certified.minimal)? {
        Some(b) => Ok(b),
        None => Err("an exponent is too large for this check"),
    })
}

#[cfg(test)]
#[path = "cover_tests.rs"]
mod tests;
