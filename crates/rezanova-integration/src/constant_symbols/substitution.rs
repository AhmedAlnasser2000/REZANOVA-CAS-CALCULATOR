// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! 9A G1: the substitution a refinement returns, as the ring homomorphism Q(c_old) → Q(c_new), and its check.
//!
//! Each old symbol's image is a normal form in the new symbols: a Laurent monomial for an exponential (e^β_old =
//! Π (e^{βⱼ})^{mⱼ} when β_old = Σ mⱼβⱼ; e^{π√g_old} = (e^{π√g})^s when g_old = s²·g), an integer linear form for a
//! logarithm (log b_old = Σ eⱼ·log bⱼ when b_old = Π bⱼ^{eⱼ}), the same symbol for one that did not change.
//! [`verify_substitution`] checks each image on the symbols, exactly, and that the images of each shape are
//! independent (full row rank), so the homomorphism is injective: a nonzero denominator never maps to zero.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use super::{Kind, NormalForm, tidy};
use crate::coprime_base::{exponents, verify_exponents};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, Ring};
use crate::integer::imul;
use crate::integer_hnf::solve;
use crate::multivariate::Term;
use crate::rational::Rational;
use crate::symbolic_constants::SymbolicConstants;
use crate::tower::Element;
use crate::zmv::ZRing;

/// Old symbols in new ones: `images[i]` is old symbol i's normal form over the `to` new symbols.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Substitution {
    /// The old number of symbols.
    pub from: usize,
    /// The new number of symbols.
    pub to: usize,
    /// One image per old symbol.
    pub images: Vec<NormalForm>,
}

/// A normal form's value in `field` (its indices below the field's k).
pub fn form_value(ctx: &mut Ctx, field: &SymbolicConstants, form: &NormalForm) -> Res<Element> {
    let k = field.symbols();
    let ring = ZRing::new(k);
    demand(
        form.entries().iter().all(|(j, _)| *j < k),
        Code::DomainMismatch,
        "normal form symbol index",
    )?;
    match form {
        NormalForm::Monomial(e) => {
            let (mut up, mut down) = (vec![0u64; k], vec![0u64; k]);
            for (j, v) in e {
                let Some(p) = v.abs().to_u64() else {
                    return fail(Code::InvalidInput, "monomial exponent size");
                };
                if v.is_positive() {
                    up[k - 1 - j] = p;
                } else {
                    down[k - 1 - j] = p;
                }
            }
            let term = |powers| Term {
                powers,
                coefficient: BigInt::ONE,
            };
            let num = ring.make(ctx, vec![term(up)])?;
            let den = ring.make(ctx, vec![term(down)])?;
            field.tower().make(ctx, k, num, den)
        }
        NormalForm::Linear(e) => {
            let mut terms = Vec::with_capacity(e.len());
            for (j, v) in e {
                let mut powers = vec![0u64; k];
                powers[k - 1 - j] = 1;
                terms.push(Term {
                    powers,
                    coefficient: v.clone(),
                });
            }
            let num = ring.make(ctx, terms)?;
            field.tower().make(ctx, k, num, ring.one())
        }
    }
}

/// x^e by squaring.
fn power(ctx: &mut Ctx, f: &SymbolicConstants, x: &Element, mut e: u64) -> Res<Element> {
    let (mut out, mut base) = (f.one(), x.clone());
    while e > 0 {
        if e & 1 == 1 {
            out = f.mul(ctx, &out, &base)?;
        }
        e >>= 1;
        if e > 0 {
            base = f.mul(ctx, &base, &base)?;
        }
    }
    Ok(out)
}

/// A polynomial of Z[c_old] at the images.
fn evaluate(ctx: &mut Ctx, f: &SymbolicConstants, p: &crate::zmv::ZPoly, images: &[Element]) -> Res<Element> {
    let from = images.len();
    let mut sum = f.zero();
    for t in p.terms() {
        let mut term = f.of_integer(ctx, &t.coefficient)?;
        for (i, image) in images.iter().enumerate() {
            let e = t.powers[from - 1 - i];
            if e > 0 {
                let x = power(ctx, f, image, e)?;
                term = f.mul(ctx, &term, &x)?;
            }
        }
        sum = f.add(ctx, &sum, &term)?;
    }
    Ok(sum)
}

impl Substitution {
    /// The image of an element of Q(c_old) in Q(c_new).
    pub fn apply(&self, ctx: &mut Ctx, e: &Element) -> Res<Element> {
        demand(
            self.images.len() == self.from,
            Code::DomainMismatch,
            "substitution images",
        )?;
        let old = SymbolicConstants::new(self.from)?;
        old.check(ctx, e)?;
        let new = SymbolicConstants::new(self.to)?;
        let images = self
            .images
            .iter()
            .map(|f| form_value(ctx, &new, f))
            .collect::<Res<Vec<_>>>()?;
        let num = evaluate(ctx, &new, &e.num, &images)?;
        let den = evaluate(ctx, &new, &e.den, &images)?;
        let inverse = new.inverse(ctx, &den)?;
        new.mul(ctx, &num, &inverse)
    }
}

/// The identity image of a symbol now at `j`.
fn same(kind: &Kind, j: usize) -> NormalForm {
    let e = vec![(j, BigInt::ONE)];
    if kind.exponential() {
        NormalForm::Monomial(e)
    } else {
        NormalForm::Linear(e)
    }
}

/// The common denominator of rational vectors and their scaled integer rows.
fn integer_rows(ctx: &mut Ctx, rows: &[&[Rational]]) -> Res<Vec<Vec<BigInt>>> {
    let d = super::common_denominator(ctx, rows)?;
    rows.iter().map(|r| super::scaled(ctx, &d, r)).collect()
}

/// The old symbol `kind`'s image over the `new` symbols. Producer side.
fn image(ctx: &mut Ctx, kind: &Kind, new: &[Kind]) -> Res<NormalForm> {
    if let Some(j) = new.iter().position(|n| n == kind) {
        return Ok(same(kind, j));
    }
    match kind {
        Kind::Exp(beta) => {
            let symbols: Vec<usize> = (0..new.len()).filter(|&j| matches!(new[j], Kind::Exp(_))).collect();
            let mut rows: Vec<&[Rational]> = symbols
                .iter()
                .filter_map(|&j| match &new[j] {
                    Kind::Exp(b) => Some(b.as_slice()),
                    _ => None,
                })
                .collect();
            rows.push(beta);
            let mut scaled = integer_rows(ctx, &rows)?;
            let target = scaled.pop().unwrap_or_default();
            // Solve over the basis sorted by pivot (Hermite order), then map back.
            let mut order: Vec<usize> = (0..scaled.len()).collect();
            order.sort_by_key(|&p| scaled[p].iter().position(|v| !v.is_zero()));
            let sorted: Vec<Vec<BigInt>> = order.iter().map(|&p| scaled[p].clone()).collect();
            let Some(m) = solve(ctx, &sorted, &target)? else {
                return fail(Code::VerificationFailed, "old exponential in the new lattice");
            };
            let e = order.iter().zip(m).map(|(&p, x)| (symbols[p], x)).collect();
            Ok(NormalForm::Monomial(tidy(e)))
        }
        Kind::ExpPi(g_old) => {
            for (j, n) in new.iter().enumerate() {
                let Kind::ExpPi(g) = n else { continue };
                ctx.charge(rezanova_bigint::cost::div_rem(g_old, g))?;
                let (q, r) = g_old.div_rem_trunc(g);
                if !r.is_zero() {
                    continue;
                }
                if let Some(s) = super::square_root(ctx, &q)? {
                    return Ok(NormalForm::Monomial(vec![(j, s)]));
                }
            }
            fail(Code::VerificationFailed, "old e^(pi*sqrt(g)) in a new class")
        }
        Kind::Log(b) => {
            let symbols: Vec<usize> = (0..new.len()).filter(|&j| matches!(new[j], Kind::Log(_))).collect();
            let base: Vec<BigInt> = symbols
                .iter()
                .filter_map(|&j| match &new[j] {
                    Kind::Log(x) => Some(x.clone()),
                    _ => None,
                })
                .collect();
            let Some(e) = exponents(ctx, &base, b)? else {
                return fail(Code::VerificationFailed, "old logarithm over the new base");
            };
            let e = symbols.iter().zip(e).map(|(&j, x)| (j, BigInt::from(x))).collect();
            Ok(NormalForm::Linear(tidy(e)))
        }
        Kind::LogAlgebraic(_) | Kind::Pi => fail(Code::VerificationFailed, "a kept symbol"),
    }
}

/// The substitution from the `old` symbols to the `new` ones. Producer side.
pub(super) fn between(ctx: &mut Ctx, old: &[Kind], new: &[Kind]) -> Res<Substitution> {
    ctx.producer("constant_substitution")?;
    let images = old.iter().map(|k| image(ctx, k, new)).collect::<Res<Vec<_>>>()?;
    Ok(Substitution {
        from: old.len(),
        to: new.len(),
        images,
    })
}

/// The rank over Q of integer rows, by exact elimination.
fn rank(ctx: &mut Ctx, rows: &[Vec<BigInt>]) -> Res<usize> {
    let mut m: Vec<Vec<Rational>> = rows
        .iter()
        .map(|r| r.iter().cloned().map(Rational::integer).collect())
        .collect();
    let width = m.first().map_or(0, Vec::len);
    let mut r = 0;
    for c in 0..width {
        let Some(p) = (r..m.len()).find(|&i| !m[i][c].is_zero()) else {
            continue;
        };
        m.swap(r, p);
        for i in r + 1..m.len() {
            if m[i][c].is_zero() {
                continue;
            }
            let factor = m[i][c].div(ctx, &m[r][c])?;
            for j in c..width {
                let t = factor.mul(ctx, &m[r][j])?;
                m[i][j] = m[i][j].sub(ctx, &t)?;
            }
        }
        r += 1;
    }
    Ok(r)
}

/// A dense row of an image over the new symbols.
fn dense(f: &NormalForm, to: usize) -> Vec<BigInt> {
    let mut row = vec![BigInt::ZERO; to];
    for (j, v) in f.entries() {
        if *j < to {
            row[*j] = v.clone();
        }
    }
    row
}

/// Checks a substitution on the symbols, without producers: each image of the right shape over new symbols of the
/// same kind and equal to the old symbol exactly, and the images of each shape of full rank.
pub fn verify_substitution(ctx: &mut Ctx, old: &[Kind], new: &[Kind], s: &Substitution) -> Res<()> {
    demand(
        s.from == old.len() && s.to == new.len() && s.images.len() == old.len(),
        Code::VerificationFailed,
        "substitution shape",
    )?;
    let (mut monomials, mut linear) = (Vec::new(), Vec::new());
    for (kind, f) in old.iter().zip(&s.images) {
        let entries = f.entries();
        demand(
            entries.iter().all(|(j, v)| *j < new.len() && !v.is_zero())
                && entries.windows(2).all(|w| w[0].0 < w[1].0)
                && matches!(f, NormalForm::Monomial(_)) == kind.exponential(),
            Code::VerificationFailed,
            "substitution image shape",
        )?;
        let kinds_match = entries
            .iter()
            .all(|(j, _)| core::mem::discriminant(&new[*j]) == core::mem::discriminant(kind));
        demand(kinds_match, Code::VerificationFailed, "substitution image kind")?;
        check_image(ctx, kind, new, entries)?;
        if kind.exponential() {
            monomials.push(dense(f, new.len()));
        } else {
            linear.push(dense(f, new.len()));
        }
    }
    demand(
        rank(ctx, &monomials)? == monomials.len() && rank(ctx, &linear)? == linear.len(),
        Code::VerificationFailed,
        "substitution injective",
    )
}

/// One image equals its old symbol exactly.
fn check_image(ctx: &mut Ctx, kind: &Kind, new: &[Kind], entries: &[(usize, BigInt)]) -> Res<()> {
    match kind {
        Kind::Exp(beta) => {
            let mut rows: Vec<&[Rational]> = entries
                .iter()
                .filter_map(|(j, _)| match &new[*j] {
                    Kind::Exp(b) => Some(b.as_slice()),
                    _ => None,
                })
                .collect();
            rows.push(beta);
            demand(
                rows.iter().all(|r| r.len() == beta.len()),
                Code::VerificationFailed,
                "exponent width",
            )?;
            let mut scaled = integer_rows(ctx, &rows)?;
            let target = scaled.pop().unwrap_or_default();
            let m: Vec<BigInt> = entries.iter().map(|(_, v)| v.clone()).collect();
            let back = crate::integer_hnf::combination(ctx, &m, &scaled, beta.len())?;
            demand(
                back == target,
                Code::VerificationFailed,
                "old exponential from its image",
            )
        }
        Kind::ExpPi(g_old) => {
            let [(j, s)] = entries else {
                return fail(Code::VerificationFailed, "e^(pi*sqrt(g)) image one power");
            };
            let Kind::ExpPi(g) = &new[*j] else {
                return fail(Code::VerificationFailed, "e^(pi*sqrt(g)) image kind");
            };
            let square = imul(ctx, s, s)?;
            let back = imul(ctx, &square, g)?;
            demand(
                s.is_positive() && back == *g_old,
                Code::VerificationFailed,
                "g_old = s^2 * g",
            )
        }
        Kind::Log(b) => {
            let base: Vec<BigInt> = entries
                .iter()
                .filter_map(|(j, _)| match &new[*j] {
                    Kind::Log(x) => Some(x.clone()),
                    _ => None,
                })
                .collect();
            let e: Vec<BigInt> = entries.iter().map(|(_, v)| v.clone()).collect();
            verify_exponents(ctx, &base, b, &BigInt::ONE, &e)
        }
        Kind::LogAlgebraic(_) | Kind::Pi => {
            let same = matches!(entries, [(j, v)] if new[*j] == *kind && v.is_one());
            demand(same, Code::VerificationFailed, "kept symbol image")
        }
    }
}
