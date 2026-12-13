// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Radical towers (port of `constraints/tower.ts`).
//!
//! An expression in x built from rational operations, real radicals and real algebraic constants becomes a fraction
//! N/D of polynomials over ℚ in x and generators w₁, …, wₖ with a triangular monic tower
//! wᵢ^{dᵢ} = Rᵢ(x, w₁, …, wᵢ), deg_{wᵢ} Rᵢ < dᵢ.
//! A base B = a/b of radicals B^{p/q} (L = lcm of the q over that base) gets w^L = a·b^{L−1} and B^{1/L} = w/b: w is a
//! real L-th root of a·b^{L−1}, so the real branch is one assignment of the tower. An algebraic constant gets its
//! (monic) minimal polynomial. Every polynomial in the ideal of the tower vanishes at the real branch, so N ≡ 0 modulo
//! the tower means the expression is zero wherever it is defined, and D ≡ 0 means it is defined nowhere.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{igcd, imul, iquot};
use crate::core::algebra::rational::{Rational, r_add, r_multiply, r_negate, rational};
use crate::core::algebraic::root_of::RootOf;
use crate::core::decision::rational_form::{Refusal, owners};
use crate::core::execution::{Ctx, EqError, Res};
use crate::core::insertion::InsertionMap;
use crate::core::representation::expression::{ExprId, ExpressionStore, Node, safe_count};

use crate::core::generators::lattice::CERTIFIED_NUMERICS;
use crate::core::generators::normal_form::depends_on;

/// A term: exponents (variable 0 is x, variable i ≥ 1 is wᵢ) and a rational coefficient.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Term {
    /// Exponents, trailing zeros trimmed.
    pub mono: Vec<u64>,
    /// The coefficient.
    pub c: Rational,
}

/// A sparse polynomial, keyed by trimmed exponents, in insertion order.
pub type SPoly = InsertionMap<Vec<u64>, Term>;

/// One level of the tower: wᵢ^degree = relation.
#[derive(Clone, Debug)]
pub struct TowerLevel {
    /// dᵢ.
    pub degree: u64,
    /// Rᵢ.
    pub relation: SPoly,
}

fn trim(m: &[u64]) -> Vec<u64> {
    let mut n = m.len();
    while n > 0 && m[n - 1] == 0 {
        n -= 1;
    }
    m[..n].to_vec()
}

fn add_term(ctx: &mut Ctx, out: &mut SPoly, mono: &[u64], c: &Rational) -> Res<()> {
    ctx.tick(1)?;
    let k = trim(mono);
    let (v, kept) = match out.get(&k) {
        Some(t) => (r_add(ctx, &t.c, c)?, Some(t.mono.clone())),
        None => (c.clone(), None),
    };
    if v.num.is_zero() {
        out.remove(&k);
    } else {
        let mono = kept.unwrap_or_else(|| k.clone());
        out.insert(k, Term { mono, c: v });
    }
    Ok(())
}

const MAX_SAFE_INTEGER: u64 = (1 << 53) - 1;

/// Exponent sum; a degree beyond safe integers is charged to the allocation budget (dense matrices follow).
fn mono_add(ctx: &mut Ctx, a: &[u64], b: &[u64]) -> Res<Vec<u64>> {
    let n = a.len().max(b.len());
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let (x, y) = (a.get(i).copied().unwrap_or(0), b.get(i).copied().unwrap_or(0));
        let e = x.checked_add(y).filter(|&e| e <= MAX_SAFE_INTEGER);
        out.push(match e {
            Some(e) => e,
            None => safe_count(ctx, &(&BigInt::from(x) + &BigInt::from(y)))?,
        });
    }
    Ok(out)
}

/// The constant c.
pub fn constant(ctx: &mut Ctx, c: &Rational) -> Res<SPoly> {
    let mut out = SPoly::new();
    add_term(ctx, &mut out, &[], c)?;
    Ok(out)
}

/// The monomial with exponents `mono`.
pub fn monomial(ctx: &mut Ctx, mono: &[u64]) -> Res<SPoly> {
    let mut out = SPoly::new();
    let one = rational(ctx, BigInt::ONE, BigInt::ONE)?;
    add_term(ctx, &mut out, mono, &one)?;
    Ok(out)
}

/// Variable `index` (0 is x).
pub fn variable(ctx: &mut Ctx, index: usize) -> Res<SPoly> {
    let mut m = vec![0u64; index + 1];
    m[index] = 1;
    monomial(ctx, &m)
}

/// a + sign·b.
pub fn add(ctx: &mut Ctx, a: &SPoly, b: &SPoly, negative: bool) -> Res<SPoly> {
    let mut out = a.clone();
    for t in b.values() {
        let c = if negative { r_negate(ctx, &t.c)? } else { t.c.clone() };
        add_term(ctx, &mut out, &t.mono, &c)?;
    }
    Ok(out)
}

/// a·b.
pub fn multiply(ctx: &mut Ctx, a: &SPoly, b: &SPoly) -> Res<SPoly> {
    ctx.allocate((a.len() * b.len() + 1) as u64)?;
    let mut out = SPoly::new();
    for s in a.values() {
        for t in b.values() {
            let m = mono_add(ctx, &s.mono, &t.mono)?;
            let c = r_multiply(ctx, &s.c, &t.c)?;
            add_term(ctx, &mut out, &m, &c)?;
        }
    }
    Ok(out)
}

/// Normal form modulo the tower: every wᵢ-degree below dᵢ (highest generator first; lower relations never mention
/// higher generators).
pub fn reduce(ctx: &mut Ctx, p: &SPoly, tower: &[TowerLevel]) -> Res<SPoly> {
    let mut current = p.clone();
    for i in (0..tower.len()).rev() {
        let v = i + 1;
        let TowerLevel { degree, relation } = &tower[i];
        let mut changed = true;
        while changed {
            changed = false;
            let mut next = SPoly::new();
            for t in current.values() {
                let e = t.mono.get(v).copied().unwrap_or(0);
                if e < *degree {
                    add_term(ctx, &mut next, &t.mono, &t.c)?;
                    continue;
                }
                changed = true;
                let mut m = t.mono.clone();
                m[v] -= degree;
                ctx.allocate(relation.len() as u64)?;
                for r in relation.values() {
                    let mm = mono_add(ctx, &m, &r.mono)?;
                    let c = r_multiply(ctx, &t.c, &r.c)?;
                    add_term(ctx, &mut next, &mm, &c)?;
                }
            }
            current = next;
        }
    }
    Ok(current)
}

/// aⁿ modulo the tower.
pub fn power(ctx: &mut Ctx, a: &SPoly, n: &BigInt, tower: &[TowerLevel]) -> Res<SPoly> {
    let one = rational(ctx, BigInt::ONE, BigInt::ONE)?;
    let mut result = constant(ctx, &one)?;
    let mut base = a.clone();
    let mut e = n.clone();
    while e.is_positive() {
        ctx.tick(1)?;
        if e.is_odd() {
            let m = multiply(ctx, &result, &base)?;
            result = reduce(ctx, &m, tower)?;
        }
        e = e.shr_floor(1);
        if e.is_positive() {
            let m = multiply(ctx, &base, &base)?;
            base = reduce(ctx, &m, tower)?;
        }
    }
    Ok(result)
}

/// The tower form of an expression.
#[derive(Clone, Debug)]
pub enum TowerForm {
    /// num/den modulo the tower.
    Form {
        /// N.
        num: SPoly,
        /// D.
        den: SPoly,
        /// The tower.
        tower: Vec<TowerLevel>,
    },
    /// The denominator vanishes identically.
    UndefinedEverywhere,
    /// Not this module's.
    Refused(Refusal),
}

enum Exit {
    Refused(Refusal),
    Nowhere,
    Err(EqError),
}

impl From<EqError> for Exit {
    fn from(e: EqError) -> Exit {
        Exit::Err(e)
    }
}

fn refuse<T>(owner: &str, detail: impl Into<String>) -> Result<T, Exit> {
    Err(Exit::Refused(Refusal::new(owner, detail)))
}

#[derive(Clone, Debug)]
struct Frac {
    num: SPoly,
    den: SPoly,
}

fn one(ctx: &mut Ctx) -> Res<SPoly> {
    let r = rational(ctx, BigInt::ONE, BigInt::ONE)?;
    constant(ctx, &r)
}

fn normalize(ctx: &mut Ctx, tower: &[TowerLevel], num: &SPoly, den: &SPoly) -> Result<Frac, Exit> {
    let d = reduce(ctx, den, tower)?;
    if d.is_empty() {
        return Err(Exit::Nowhere);
    }
    Ok(Frac {
        num: reduce(ctx, num, tower)?,
        den: d,
    })
}

/// The tower form of f in x (radicals of any base, nested at any depth; algebraic constants).
pub fn tower_form(store: &mut ExpressionStore, f: ExprId, x: &str) -> Res<TowerForm> {
    match tower_form_inner(store, f, x) {
        Ok((num, den, tower)) => Ok(TowerForm::Form { num, den, tower }),
        Err(Exit::Refused(r)) => Ok(TowerForm::Refused(r)),
        Err(Exit::Nowhere) => Ok(TowerForm::UndefinedEverywhere),
        Err(Exit::Err(e)) => Err(e),
    }
}

fn tower_form_inner(store: &mut ExpressionStore, f: ExprId, x: &str) -> Result<(SPoly, SPoly, Vec<TowerLevel>), Exit> {
    let mut tower: Vec<TowerLevel> = Vec::new();
    // L per radical base: one generator serves every radical of that base.
    let mut order: BTreeMap<ExprId, BigInt> = BTreeMap::new();
    for n in store.postorder(&[f])? {
        let Node::Pow { base, exponent } = store.node(n).clone() else {
            continue;
        };
        let Some(e) = store.number_value(exponent).cloned() else {
            continue;
        };
        if e.den.is_one() {
            continue;
        }
        let l = order.get(&base).cloned().unwrap_or(BigInt::ONE);
        let ctx = &mut store.ctx;
        let p = imul(ctx, &l, &e.den)?;
        let g = igcd(ctx, &l, &e.den)?;
        order.insert(base, iquot(ctx, &p, &g)?);
    }
    let mut root_of: BTreeMap<ExprId, Frac> = BTreeMap::new(); // base → B^{1/L} = w/b
    let mut forms: BTreeMap<ExprId, Frac> = BTreeMap::new();
    for n in store.postorder(&[f])? {
        store.ctx.tick(1)?;
        let node = store.node(n).clone();
        let value = match node {
            Node::Number(v) => {
                let num = constant(&mut store.ctx, &v)?;
                Frac {
                    num,
                    den: one(&mut store.ctx)?,
                }
            }
            Node::Symbol(name) => {
                if name != x {
                    return refuse(owners::PARAMETERS, format!("symbol {name} is a parameter"));
                }
                let num = variable(&mut store.ctx, 0)?;
                Frac {
                    num,
                    den: one(&mut store.ctx)?,
                }
            }
            Node::Constant(c) => {
                return refuse(
                    CERTIFIED_NUMERICS,
                    format!("radical elimination with the transcendental constant {}", c.name()),
                );
            }
            Node::Isolated { .. } | Node::IsolatedPoint { .. } => {
                return refuse(CERTIFIED_NUMERICS, "radical elimination with a numeric root");
            }
            Node::Algebraic { root, poly, .. } => {
                if !matches!(root, RootOf::Real(_)) {
                    return refuse(owners::CONSTRAINTS, "a non-real algebraic constant");
                }
                let ctx = &mut store.ctx;
                let d = poly.len() - 1;
                let index = tower.len() + 1;
                let lead = poly[d].clone();
                let mut relation = SPoly::new();
                for (i, c) in poly.iter().enumerate().take(d) {
                    let mut m = vec![0u64; index + 1];
                    m[index] = i as u64;
                    let r = rational(ctx, -c.clone(), lead.clone())?;
                    add_term(ctx, &mut relation, &m, &r)?;
                }
                tower.push(TowerLevel {
                    degree: d as u64,
                    relation,
                });
                let num = variable(ctx, index)?;
                Frac { num, den: one(ctx)? }
            }
            Node::Add(args) => {
                let ctx = &mut store.ctx;
                let mut acc = forms[&args[0]].clone();
                for a in &args[1..] {
                    let b = &forms[a];
                    let l = multiply(ctx, &acc.num, &b.den)?;
                    let r = multiply(ctx, &b.num, &acc.den)?;
                    let s = add(ctx, &l, &r, false)?;
                    let d = multiply(ctx, &acc.den, &b.den)?;
                    acc = normalize(ctx, &tower, &s, &d)?;
                }
                acc
            }
            Node::Mul(args) => {
                let ctx = &mut store.ctx;
                let mut acc = forms[&args[0]].clone();
                for a in &args[1..] {
                    let b = &forms[a];
                    let p = multiply(ctx, &acc.num, &b.num)?;
                    let d = multiply(ctx, &acc.den, &b.den)?;
                    acc = normalize(ctx, &tower, &p, &d)?;
                }
                acc
            }
            Node::Pow { base: b, exponent } => {
                let Some(e) = store.number_value(exponent).cloned() else {
                    let owner = if depends_on(store, exponent, x)? {
                        owners::GENERATORS
                    } else {
                        CERTIFIED_NUMERICS
                    };
                    return refuse(owner, "a power with a non-rational exponent");
                };
                let ctx = &mut store.ctx;
                let (p, q) = (e.num.clone(), e.den.clone());
                let mut base = forms[&b].clone();
                let mut k = p.clone();
                if q > BigInt::ONE {
                    let r = match root_of.get(&b) {
                        Some(r) => r.clone(),
                        None => {
                            let l = order[&b].clone();
                            let index = tower.len() + 1;
                            let degree = safe_count(ctx, &l)?;
                            let lm1 = &l - &BigInt::ONE;
                            let pw = power(ctx, &base.den, &lm1, &tower)?;
                            let m = multiply(ctx, &base.num, &pw)?;
                            let relation = reduce(ctx, &m, &tower)?;
                            tower.push(TowerLevel { degree, relation });
                            let r = Frac {
                                num: variable(ctx, index)?,
                                den: base.den.clone(),
                            };
                            root_of.insert(b, r.clone());
                            r
                        }
                    };
                    base = r;
                    k = &p * &(&order[&b] / &q);
                }
                if k.is_negative() {
                    if base.num.is_empty() {
                        return Err(Exit::Nowhere);
                    }
                    base = Frac {
                        num: base.den,
                        den: base.num,
                    };
                    k = -k;
                }
                let pn = power(ctx, &base.num, &k, &tower)?;
                let pd = power(ctx, &base.den, &k, &tower)?;
                normalize(ctx, &tower, &pn, &pd)?
            }
            Node::Apply { func, .. } => {
                return refuse(CERTIFIED_NUMERICS, format!("radical elimination with {}", func.name()));
            }
        };
        forms.insert(n, value);
    }
    let result = forms.remove(&f).expect("the root's form");
    Ok((result.num, result.den, tower))
}
