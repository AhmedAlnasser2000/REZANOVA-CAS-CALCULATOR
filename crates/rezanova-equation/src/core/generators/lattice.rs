// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Kernels and generator lattices (port of `generators/lattice.ts`).
//!
//! A kernel is a maximal target-dependent transcendental node: exp(u), log(v), W(v), abs, trig, a radical or a power
//! with the target in its exponent.
//!
//! Exponential lattice: kernels exp(uᵢ) with polynomial uᵢ = ρᵢ·(u₁ − β₁) + βᵢ for rational ρᵢ (decided exactly)
//! become exp(δᵢ)·t^{nᵢ} with integer nᵢ and one generator t = exp(G + γ), G = (u₁ − β₁)·g/L. The shift γ is chosen
//! so that every exp(δᵢ) is algebraic when possible.
//!
//! Log lattice: each argument factors over ℚ as c·∏ fₖ^{eₖ}, and on its domain (argument > 0)
//! log v = log|c| + Σ eₖ·log|fₖ|.

use std::collections::{BTreeMap, BTreeSet};

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::QQ;
use crate::core::algebra::factor::factor_q;
use crate::core::algebra::integer::{igcd, imul, iquot};
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::rational::{Rational, r_divide, rational};
use crate::core::decision::rational_form::{CPoly, Recognition, Refusal, rational_form};
use crate::core::execution::Res;
use crate::core::insertion::InsertionMap;
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, ExactValue, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};

use super::constants::{parse_log_linear, ratio as log_ratio};
use super::normal_form::depends_on;

/// The gate of certified numerics.
pub const CERTIFIED_NUMERICS: &str = "EQUATION-CERTIFIED-NUMERICS1";
const ONE: &str = "EQUATION-GENERATORS1";

/// The kernels of an expression, and whether the variable also occurs outside them.
#[derive(Clone, Debug)]
pub struct KernelScan {
    /// The kernels, in discovery order.
    pub kernels: Vec<ExprId>,
    /// The variable occurs outside every kernel.
    pub variable_outside: bool,
}

/// The kernels of `h` in `x`.
pub fn scan_kernels(store: &mut ExpressionStore, h: ExprId, x: &str) -> Res<KernelScan> {
    let mut kernels: Vec<ExprId> = Vec::new();
    let mut outside = false;
    let mut stack = vec![h];
    let mut seen: BTreeSet<ExprId> = BTreeSet::new();
    while let Some(n) = stack.pop() {
        store.ctx.tick(1)?;
        if seen.contains(&n) || !depends_on(store, n, x)? {
            continue;
        }
        seen.insert(n);
        match store.node(n).clone() {
            Node::Symbol(_) => outside = true,
            Node::Add(args) | Node::Mul(args) => stack.extend(args),
            Node::Pow { base, exponent } => {
                if store.number_value(exponent).is_some_and(|e| e.den.is_one()) {
                    stack.push(base);
                } else if !kernels.contains(&n) {
                    kernels.push(n);
                }
            }
            Node::Apply { .. } if !kernels.contains(&n) => kernels.push(n),
            _ => {}
        }
    }
    Ok(KernelScan {
        kernels,
        variable_outside: outside,
    })
}

/// Rebuild `h` with some subexpressions replaced (explicit stack).
pub fn replace_subexpressions(
    store: &mut ExpressionStore,
    h: ExprId,
    replacements: &BTreeMap<ExprId, ExprId>,
) -> Res<ExprId> {
    let mut mapped: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    for n in store.postorder(&[h])? {
        if let Some(&r) = replacements.get(&n) {
            mapped.insert(n, r);
            continue;
        }
        let m = |c: &ExprId| mapped[c];
        let out = match store.node(n).clone() {
            Node::Add(args) => {
                let a: Vec<ExprId> = args.iter().map(m).collect();
                store.add(&a)?
            }
            Node::Mul(args) => {
                let a: Vec<ExprId> = args.iter().map(m).collect();
                store.mul(&a)?
            }
            Node::Pow { base, exponent } => store.pow(m(&base), m(&exponent))?,
            Node::Apply { func, arg } => store.apply(func, m(&arg))?,
            _ => n,
        };
        mapped.insert(n, out);
    }
    Ok(mapped[&h])
}

/// Exact rational ratio a/b of two number-only expressions, when it is rational.
pub fn rational_ratio(store: &mut ExpressionStore, a: ExprId, b: ExprId) -> Res<Option<Rational>> {
    let q = store.div(a, b)?;
    if let Some(direct) = store.number_value(q) {
        return Ok(Some(direct.clone()));
    }
    let q = store.div(a, b)?;
    match evaluate_exact(store, q, EvaluationDomain::Real)? {
        Evaluation::Exact(ExactValue::Rational(v)) => return Ok(Some(v)),
        Evaluation::Exact(_) => return Ok(None),
        _ => {}
    }
    let la = parse_log_linear(store, a)?;
    let lb = parse_log_linear(store, b)?;
    match (la, lb) {
        (Some(la), Some(lb)) => log_ratio(&mut store.ctx, &la, &lb),
        _ => Ok(None),
    }
}

/// Polynomial coefficients (number-only expression ids) of u in x, or None.
pub fn polynomial_coefficients(store: &mut ExpressionStore, u: ExprId, x: &str) -> Res<Option<Vec<ExprId>>> {
    let Recognition::Form(f) = rational_form(store, u, x)? else {
        return Ok(None);
    };
    let one_den = matches!(&f.den, CPoly::Q(c) if c.len() == 1 && c[0].num == c[0].den);
    if !one_den {
        return Ok(None);
    }
    match f.num {
        CPoly::Q(c) => {
            let mut out = Vec::with_capacity(c.len());
            for v in c {
                out.push(store.number(v)?);
            }
            Ok(Some(out))
        }
        CPoly::E(c) => Ok(Some(c)),
    }
}

/// One kernel's part of an exponential lattice.
#[derive(Clone, Debug)]
pub struct LatticePart {
    /// nᵢ.
    pub power: BigInt,
    /// exp(βᵢ − nᵢ·γ).
    pub coefficient: ExprId,
}

/// An exponential lattice.
#[derive(Clone, Debug)]
pub struct ExponentialLattice {
    /// G(x) with every uᵢ = nᵢ·G + βᵢ.
    pub exponent: ExprId,
    /// γ.
    pub shift: ExprId,
    /// Per kernel, in the kernels' order.
    pub parts: InsertionMap<ExprId, LatticePart>,
}

/// A lattice or the refusal that names its owner.
pub type LatticeResult<T> = Result<T, Refusal>;

fn refuse<T>(owner: &str, detail: &str) -> Res<LatticeResult<T>> {
    Ok(Err(Refusal::new(owner, detail)))
}

/// The exponential lattice of exp kernels.
pub fn exponential_lattice(
    store: &mut ExpressionStore,
    kernels: &[ExprId],
    x: &str,
) -> Res<LatticeResult<ExponentialLattice>> {
    let args: Vec<ExprId> = kernels
        .iter()
        .map(|&k| match store.node(k) {
            Node::Apply { arg, .. } => *arg,
            _ => k,
        })
        .collect();
    let mut polys = Vec::with_capacity(args.len());
    for &u in &args {
        polys.push(polynomial_coefficients(store, u, x)?);
    }
    if polys.iter().any(|p| p.is_none()) {
        return refuse(ONE, "exponent that is not polynomial in the variable");
    }
    let ps: Vec<Vec<ExprId>> = polys.into_iter().map(|p| p.expect("checked")).collect();
    let reference = ps[0].clone();
    let pivot = reference
        .iter()
        .enumerate()
        .position(|(k, &c)| k > 0 && store.number_value(c).is_none_or(|v| !v.num.is_zero()));
    let mut rhos: Vec<Rational> = Vec::new();
    for p in &ps {
        let rho = match pivot {
            Some(pv) if p.len() == reference.len() && pv > 0 => rational_ratio(store, p[pv], reference[pv])?,
            _ => None,
        };
        let Some(rho) = rho else {
            return refuse(CERTIFIED_NUMERICS, "independent exponential generators");
        };
        for k in 1..p.len() {
            let r = store.number(rho.clone())?;
            let m = store.mul(&[r, reference[k]])?;
            let d = store.sub(p[k], m)?;
            if !is_exact_zero(store, d)? {
                return refuse(CERTIFIED_NUMERICS, "independent exponential generators");
            }
        }
        rhos.push(rho);
    }
    // nᵢ = ρᵢ·L/g with L = lcm of denominators and g = gcd of the scaled numerators.
    let ctx = &mut store.ctx;
    let mut l = BigInt::ONE;
    for r in &rhos {
        let p = imul(ctx, &l, &r.den)?;
        let g = igcd(ctx, &l, &r.den)?;
        l = iquot(ctx, &p, &g)?;
    }
    let mut scaled = Vec::with_capacity(rhos.len());
    for r in &rhos {
        let p = imul(ctx, &r.num, &l)?;
        scaled.push(iquot(ctx, &p, &r.den)?);
    }
    let mut g = scaled[0].clone();
    for s in &scaled[1..] {
        g = igcd(ctx, &g, s)?;
    }
    let mut powers = Vec::with_capacity(scaled.len());
    for a in &scaled {
        powers.push(iquot(ctx, a, &g)?);
    }
    let mut betas = Vec::with_capacity(ps.len());
    for p in &ps {
        betas.push(match p.first() {
            Some(&c) => c,
            None => store.integer(0)?,
        });
    }
    let gl = rational(&mut store.ctx, g, l)?;
    let gl = store.number(gl)?;
    let d = store.sub(args[0], betas[0])?;
    let exponent = store.mul(&[gl, d])?;
    // Shift: the first γ = βₖ/nₖ that makes every exp(βᵢ − nᵢγ) algebraic.
    let mut shift = store.integer(0)?;
    for k in 0..betas.len() {
        let nk = rational(&mut store.ctx, powers[k].clone(), BigInt::ONE)?;
        let nk = store.number(nk)?;
        let gamma = store.div(betas[k], nk)?;
        let mut all = true;
        for (i, &b) in betas.iter().enumerate() {
            let ni = rational(&mut store.ctx, powers[i].clone(), BigInt::ONE)?;
            let ni = store.number(ni)?;
            let m = store.mul(&[ni, gamma])?;
            let s = store.sub(b, m)?;
            let e = store.exp(s)?;
            if !matches!(evaluate_exact(store, e, EvaluationDomain::Real)?, Evaluation::Exact(_)) {
                all = false;
                break;
            }
        }
        if all {
            shift = gamma;
            break;
        }
    }
    let mut parts = InsertionMap::new();
    for (i, &k) in kernels.iter().enumerate() {
        let ni = rational(&mut store.ctx, powers[i].clone(), BigInt::ONE)?;
        let ni = store.number(ni)?;
        let m = store.mul(&[ni, shift])?;
        let s = store.sub(betas[i], m)?;
        let coefficient = store.exp(s)?;
        parts.insert(
            k,
            LatticePart {
                power: powers[i].clone(),
                coefficient,
            },
        );
    }
    Ok(Ok(ExponentialLattice { exponent, shift, parts }))
}

/// Whether a number-only expression is exactly zero.
pub fn is_exact_zero(store: &mut ExpressionStore, id: ExprId) -> Res<bool> {
    if store.number_value(id).is_some_and(|v| v.num.is_zero()) {
        return Ok(true);
    }
    Ok(matches!(
        evaluate_exact(store, id, EvaluationDomain::Real)?,
        Evaluation::Exact(ExactValue::Rational(v)) if v.num.is_zero()
    ))
}

/// A log argument factored over ℚ.
#[derive(Clone, Debug)]
pub struct LogArgument {
    /// |c| of the argument's unit (positive rational).
    pub unit: Rational,
    /// Irreducible factor keys with exponents (negative for the denominator), in insertion order.
    pub factors: InsertionMap<String, BigInt>,
}

/// The catalog key of an integer factor: its coefficients joined by commas.
pub fn factor_key(factor: &[BigInt]) -> String {
    factor.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(",")
}

/// Factor a log argument over ℚ (rational coefficients only).
pub fn factor_log_argument(
    store: &mut ExpressionStore,
    v: ExprId,
    x: &str,
    catalog: &mut InsertionMap<String, Vec<BigInt>>,
) -> Res<Option<LogArgument>> {
    let Recognition::Form(f) = rational_form(store, v, x)? else {
        return Ok(None);
    };
    let (CPoly::Q(num), CPoly::Q(den)) = (f.num, f.den) else {
        return Ok(None);
    };
    let mut factors: InsertionMap<String, BigInt> = InsertionMap::new();
    let mut units: Vec<Rational> = Vec::new();
    let ctx = &mut store.ctx;
    for (part, sign) in [(num, BigInt::ONE), (den, BigInt::from(-1))] {
        let p = poly::make::<QQ>(ctx, part)?;
        if poly::degree(&p) < 0 {
            return Ok(None);
        }
        let fz = factor_q(ctx, &p)?;
        units.push(if fz.unit.num.is_negative() {
            rational(ctx, -fz.unit.num.clone(), fz.unit.den.clone())?
        } else {
            fz.unit.clone()
        });
        for (factor, multiplicity) in fz.factors {
            let key = factor_key(&factor);
            catalog.insert(key.clone(), factor);
            let prior = factors.get(&key).cloned().unwrap_or(BigInt::ZERO);
            factors.insert(key, &prior + &(&sign * &BigInt::from(multiplicity)));
        }
    }
    let zeros: Vec<String> = factors
        .iter()
        .filter(|(_, e)| e.is_zero())
        .map(|(k, _)| k.clone())
        .collect();
    for k in zeros {
        factors.remove(&k);
    }
    Ok(Some(LogArgument {
        unit: r_divide(ctx, &units[0], &units[1])?,
        factors,
    }))
}

/// Polynomial expression of an integer factor in x.
pub fn factor_expression(store: &mut ExpressionStore, factor: &[BigInt], x: &str) -> Res<ExprId> {
    let v = store.symbol(x)?;
    let mut args = Vec::with_capacity(factor.len());
    for (i, c) in factor.iter().enumerate() {
        args.push(if i == 0 {
            store.integer(c.clone())?
        } else {
            let c = store.integer(c.clone())?;
            let k = store.integer(i as i64)?;
            let p = store.pow(v, k)?;
            store.mul(&[c, p])?
        });
    }
    store.add(&args)
}

/// Sparse terms (i, j) ↦ cᵢⱼ, in insertion order.
pub type Terms = InsertionMap<(i64, i64), ExprId>;

fn terms_add(store: &mut ExpressionStore, a: &Terms, b: &Terms) -> Res<Terms> {
    let mut out = a.clone();
    for (k, &c) in b.iter() {
        let v = match out.get(k) {
            Some(&prior) => store.add(&[prior, c])?,
            None => c,
        };
        out.insert(*k, v);
    }
    Ok(out)
}

fn terms_mul(store: &mut ExpressionStore, a: &Terms, b: &Terms) -> Res<Terms> {
    let mut out = Terms::new();
    for (&(ia, ja), &ca) in a.iter() {
        for (&(ib, jb), &cb) in b.iter() {
            store.ctx.tick(1)?;
            let k = (ia + ib, ja + jb);
            let c = store.mul(&[ca, cb])?;
            let v = match out.get(&k) {
                Some(&prior) => store.add(&[prior, c])?,
                None => c,
            };
            out.insert(k, v);
        }
    }
    Ok(out)
}

/// Sparse expansion Σ cᵢⱼ·xⁱ·tʲ (j may be negative) of an expression polynomial in x and Laurent in t with
/// number-only coefficients, or None.
pub fn bivariate_terms(store: &mut ExpressionStore, h: ExprId, x: &str, t: &str) -> Res<Option<Terms>> {
    let mut terms: BTreeMap<ExprId, Terms> = BTreeMap::new();
    for n in store.postorder(&[h])? {
        let vars = store.free_symbols(&[n])?;
        if !vars.iter().any(|v| v == x || v == t) {
            let mut m = Terms::new();
            m.insert((0, 0), n);
            terms.insert(n, m);
            continue;
        }
        let value = match store.node(n).clone() {
            Node::Symbol(name) => {
                let mut m = Terms::new();
                let one = store.integer(1)?;
                m.insert(if name == x { (1, 0) } else { (0, 1) }, one);
                m
            }
            Node::Add(args) => {
                let mut acc = terms[&args[0]].clone();
                for a in &args[1..] {
                    let b = terms[a].clone();
                    acc = terms_add(store, &acc, &b)?;
                }
                acc
            }
            Node::Mul(args) => {
                let mut acc = terms[&args[0]].clone();
                for a in &args[1..] {
                    let b = terms[a].clone();
                    acc = terms_mul(store, &acc, &b)?;
                }
                acc
            }
            Node::Pow { base, exponent } => {
                let Some(e) = store.number_value(exponent).cloned() else {
                    return Ok(None);
                };
                if !e.den.is_one() {
                    return Ok(None);
                }
                let base = terms[&base].clone();
                if e.num.is_negative() {
                    // Only a monomial c·tʲ may be inverted.
                    if base.len() != 1 {
                        return Ok(None);
                    }
                    let (&(i, j), &c) = base.iter().next().expect("one term");
                    if i != 0 {
                        return Ok(None);
                    }
                    let m = (-e.num.clone()).to_i64().unwrap_or(i64::MAX);
                    let minus = store.integer(-m)?;
                    let p = store.pow(c, minus)?;
                    let mut out = Terms::new();
                    out.insert((0, (-j).saturating_mul(m)), p);
                    out
                } else {
                    let mut acc = Terms::new();
                    let one = store.integer(1)?;
                    acc.insert((0, 0), one);
                    let mut i = BigInt::ZERO;
                    while i < e.num {
                        acc = terms_mul(store, &acc, &base)?;
                        i = &i + &BigInt::ONE;
                    }
                    acc
                }
            }
            _ => return Ok(None),
        };
        terms.insert(n, value);
    }
    let mut out = Terms::new();
    let all = terms.remove(&h).expect("the root's terms");
    for (k, &c) in all.iter() {
        if !is_exact_zero(store, c)? {
            out.insert(*k, c);
        }
    }
    Ok(Some(out))
}
