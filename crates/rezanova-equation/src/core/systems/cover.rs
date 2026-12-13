//! W2e step 3 (spec §8.6 item 2b; decisions 72, 85): the cover certificate over ℚ.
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

use std::collections::BinaryHeap;

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{iexact, igcd, imul, isub};
use crate::core::algebra::modular::word_prime;
use crate::core::algebra::rational::{Rational, r_multiply, r_subtract, rational};
use crate::core::execution::{Ctx, Res};
use crate::core::systems::groebner::{Order, Term, compare_monomials};
use crate::core::systems::monomial::{Mono, MonoMap, Packing};
use crate::core::systems::signature::{
    Leads, Outcome, Sig, Source, Step, input_mod, normal_set, reduced_basis, signature_basis,
};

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
    Ok(Some((out, rational(ctx, den, content)?)))
}

/// The ratio lc(v)/lc(u).
fn ratio(ctx: &mut Ctx, v: &IntPoly, lcu: &Rational) -> Res<Rational> {
    let l = rational(ctx, v[0].1.clone(), BigInt::ONE)?;
    let inv = rational(ctx, lcu.den.clone(), lcu.num.clone())?;
    r_multiply(ctx, &l, &inv)
}

/// A regular reducer of the term c·m (see `signature::regular_reducer`): strict ones first, then at the top one of
/// equal signature whose use keeps lc(u) nonzero. Returns the pair, the multiplier, and the new lc(u) for an
/// equal-signature one.
fn regular_reducer(
    ctx: &mut Ctx,
    k: &Packing,
    pairs: &[Pair],
    m: Mono,
    sig: &Sig,
    top: bool,
    lcu: &Rational,
    c: &BigInt,
) -> Res<Result<Option<(usize, Mono, bool)>, Failure>> {
    let mut equal = None;
    for (j, e) in pairs.iter().enumerate() {
        let lm = e.v[0].0;
        if !k.divides(lm, m) {
            continue;
        }
        let t = k.quotient(m, lm);
        let Some(s) = e.sig.times(k, t) else {
            return Ok(Err("an exponent overflows"));
        };
        match s.order(sig) {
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

/// Full regular reduction over ℚ, fraction-free: v ← a·v − b·t·v_j. The result is primitive, with its lc(u).
fn reduce(
    ctx: &mut Ctx,
    k: &Packing,
    pairs: &[Pair],
    sig: &Sig,
    v: IntPoly,
    mut lcu: Rational,
) -> Res<Result<(IntPoly, Rational), Failure>> {
    let mut acc: MonoMap<BigInt> = MonoMap::default();
    let mut heap: BinaryHeap<Mono> = BinaryHeap::with_capacity(v.len());
    for (m, c) in v {
        acc.insert(m, c);
        heap.push(m);
    }
    let mut out: IntPoly = Vec::new();
    let mut top = true;
    while let Some(m) = heap.pop() {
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
        }
        lcu = if equal {
            next_lcu(ctx, &a, &b, &lcu, &r.lcu)?
        } else {
            r_multiply(ctx, &Rational::integer(a), &lcu)?
        };
        for (mr, x) in &r.v[1..] {
            let Some(mm) = k.mul(t, *mr) else {
                return Ok(Err("an exponent overflows"));
            };
            let sub = imul(ctx, &b, x)?;
            let entry = acc.entry(mm).or_insert_with(|| {
                heap.push(mm);
                BigInt::ZERO
            });
            *entry = isub(ctx, entry, &sub)?;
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
                    return Ok(Err("an exponent overflows"));
                };
                let mut v = Vec::with_capacity(e.v.len());
                for (m, a) in &e.v {
                    let Some(tm) = k.mul(t, *m) else {
                        return Ok(Err("an exponent overflows"));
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
                        Err(()) => return Ok(Err("an exponent overflows")),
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
                Err(()) => return Ok(Err("an exponent overflows")),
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
    let mut lms: Vec<Mono> = Vec::new();
    let mut all = leads.lms.clone();
    all.sort();
    for m in all {
        if !lms.iter().any(|&l| k.divides(l, m)) {
            lms.push(m);
        }
    }
    let count = normal_set(ctx, &k, &lms)?.map(|b| b.len());
    Ok(Ok(Certified { lms, count }))
}

/// Spec §8.6 item 2a: an upper bound on dim ℚ[x]/I from one homogeneous basis modulo a prime, or `None` when the check
/// does not apply. With h the homogenizing variable, last in grevlex, and J = ⟨fʰ⟩ ⊆ ℚ[x, h]:
/// - D = dim ℚ[x]/I is the limit of dim ℚ[x]_{≤d}/I_{≤d} = H_{Iʰ}(d), and Jᵈ ⊆ (Iʰ)ᵈ, so D ≤ H_J(d) for d large;
/// - H_J(d) = (monomials of degree d) − rank of J's Macaulay matrix in degree d, whose integer rank modulo p is at most
///   its rank over ℚ, so H_J(d) ≤ H_{J mod p}(d) (any p dividing no denominator);
/// - every element the run builds lies in J mod p, so H_{J mod p}(d) is at most the number of degree-d monomials
///   outside the ideal of the run's leading monomials;
/// - when none of those involves h, that number is the count of monomials of degree at most d in x outside the
///   dehomogenized ideal, which is the finite normal set's size N once d passes its largest degree.
///
/// So D ≤ N. Nothing is assumed of the prime, and an incomplete basis only makes N larger. Systems with solutions at
/// infinity have h in some leading monomial (or N above D) and are refused.
pub fn homogenized_bound(ctx: &mut Ctx, inputs: &[Vec<Term>], n: usize) -> Res<Option<usize>> {
    let (Some(kh), Some(k)) = (Packing::new(n + 1), Packing::new(n)) else {
        return Ok(None);
    };
    let mut index = 0;
    let (p, hom) = loop {
        let Some(p) = word_prime(ctx, index)? else {
            return Ok(None);
        };
        index += 1;
        let mut hom = Vec::with_capacity(inputs.len());
        for f in inputs {
            let degree = f.iter().map(|t| t.e.iter().sum::<u64>()).max().unwrap_or(0);
            let mut h: Vec<Term> = f
                .iter()
                .map(|t| {
                    let mut e = t.e.clone();
                    e.push(degree - t.e.iter().sum::<u64>());
                    Term { e, c: t.c.clone() }
                })
                .collect();
            h.sort_by(|a, b| compare_monomials(Order::Grevlex, &b.e, &a.e));
            match input_mod(ctx, &kh, &h, p)? {
                Some(m) => hom.push(m),
                None => break,
            }
        }
        if hom.len() == inputs.len() {
            break (p, hom);
        }
    };
    let Some(run) = signature_basis(ctx, kh, &hom, p)? else {
        return Ok(None);
    };
    let Some(reduced) = reduced_basis(ctx, &kh, &run)? else {
        return Ok(None);
    };
    let mut lms = Vec::with_capacity(reduced.len());
    for g in &reduced {
        let e = kh.unpack(g[0].0);
        if e[n] > 0 {
            return Ok(None);
        }
        let Some(m) = k.pack(&e[..n]) else {
            return Ok(None);
        };
        lms.push(m);
    }
    Ok(normal_set(ctx, &k, &lms)?.map(|b| b.len()))
}

#[cfg(test)]
#[path = "cover_tests.rs"]
mod tests;
