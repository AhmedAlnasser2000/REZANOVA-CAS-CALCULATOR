// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Periodic inversion steps of the zero finder's goal worklist (port of `periodic/inversion.ts`).
//!
//! - One trig kernel f(u) = c: the residues of u modulo f's period, made canonical; an affine u gives affine
//!   families directly, any other u a parametric goal u = r + P·κ with a fresh integer parameter κ.
//! - Parametric goals h(v) = L(κ…): each inversion step restricts the parameter to where the step is defined (L > 0
//!   for exp, |L| ≤ 1 for sin and cos, …) by an exact one-dimensional decision; bounded ranges are enumerated,
//!   unbounded ones stay symbolic, and the goal ends as a family.
//! - Several trig kernels of commensurable affine arguments: Chebyshev expansion and the half-angle substitution
//!   t = tan(w/2), with the exceptional point w = π checked exactly.
//! - Sums of inverse trig kernels with rational coefficients: sin(F − C) = 0 as a radical equation (tower
//!   elimination), each candidate confirmed exactly.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{igcd, imul, iquot};
use crate::core::algebra::rational::{Rational, rational};
use crate::core::decision::rational_form::owners;
use crate::core::execution::{Ctx, Res};
use crate::core::insertion::InsertionMap;
use crate::core::representation::angles::{angle_linear_is_zero, canonical_angle};
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, ExactValue, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::real_order::real_sign;
use crate::core::representation::relation::Op;

use super::families::{FamilyZeros, Param, PeriodicZeros, affine_in, residue_groups, restrict_param, trig_residues};
use crate::core::constraints::elimination::{Eliminated, eliminate_radicals};
use crate::core::generators::inversion::{Thrown, Z, linear_form, refuse};
use crate::core::generators::lattice::{
    CERTIFIED_NUMERICS, bivariate_terms, polynomial_coefficients, replace_subexpressions, scan_kernels,
};

/// The gate of composition (slice 5).
pub const COMPOSITION: &str = "EQUATION-COMPOSITION1";

/// sin, cos, tan.
pub const TRIG: [Func; 3] = [Func::Sin, Func::Cos, Func::Tan];
/// asin, acos, atan.
pub const ARCS: [Func; 3] = [Func::Asin, Func::Acos, Func::Atan];

/// A goal h(variable) = level, with x = back(variable), and the integer parameters its level may carry.
#[derive(Clone, Debug)]
pub struct Goal {
    /// h.
    pub h: ExprId,
    /// The level.
    pub level: ExprId,
    /// The current variable.
    pub variable: String,
    /// x in terms of the variable.
    pub back: ExprId,
    /// The first goal.
    pub top: bool,
    /// Integer parameters.
    pub params: Vec<Param>,
}

/// Which degree-2 equations `solve_rational` takes with transcendental coefficients.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quadratic {
    /// None.
    No,
    /// With a transcendental constant term.
    Yes,
    /// Any coefficients (signs certified).
    Any,
}

/// The zeros of a rational equation.
#[derive(Clone, Debug)]
pub enum Rooted {
    /// Its zeros.
    Values(Vec<ExprId>),
    /// Zero everywhere.
    All,
}

/// Where the zero finder's steps put their results.
pub trait Sink {
    /// A new goal.
    fn push(&mut self, goal: Goal);
    /// A zero of the goal's variable (the sink maps it through `back`).
    fn value(&mut self, store: &mut ExpressionStore, goal: &Goal, v: ExprId) -> Res<()>;
    /// An affine family.
    fn periodic(&mut self, z: PeriodicZeros);
    /// A family in integer parameters.
    fn family(&mut self, f: FamilyZeros);
    /// A fresh name.
    fn fresh(&mut self, prefix: &str) -> String;
    /// The zero finder's rational step.
    fn solve_rational(
        &mut self,
        store: &mut ExpressionStore,
        h: ExprId,
        level: ExprId,
        v: &str,
        quadratic: Quadratic,
    ) -> Z<Rooted>;
}

fn half(store: &mut ExpressionStore) -> Res<ExprId> {
    let q = rational(&mut store.ctx, BigInt::ONE, BigInt::from(2))?;
    let q = store.number(q)?;
    let pi = store.constant("pi")?;
    store.mul(&[q, pi])
}

fn abs_of(store: &mut ExpressionStore, a: ExprId) -> Res<ExprId> {
    if real_sign(store, a)? < 0 { store.neg(a) } else { Ok(a) }
}

/// The goal f(u) = c for one trig kernel and a constant c.
pub fn invert_trig(
    store: &mut ExpressionStore,
    g: &Goal,
    func: Func,
    u: ExprId,
    c: ExprId,
    sink: &mut dyn Sink,
) -> Z<()> {
    let (period, residues) = trig_residues(store, func, c)?;
    let affine = if g.params.is_empty() && g.back == store.symbol(&g.variable)? {
        affine_in(store, u, &g.variable)?
    } else {
        None
    };
    for group in residue_groups(store, &residues, period)? {
        if let Some((a, b)) = affine {
            let abs = abs_of(store, a)?;
            let period = store.div(group.period, abs)?;
            let mut points = Vec::with_capacity(group.points.len());
            for r in &group.points {
                let d = store.sub(*r, b)?;
                points.push(store.div(d, a)?);
            }
            sink.periodic(PeriodicZeros {
                period,
                points,
                intervals: Vec::new(),
            });
            continue;
        }
        let k = sink.fresh("κ");
        for r in &group.points {
            let ks = store.symbol(&k)?;
            let m = store.mul(&[group.period, ks])?;
            let level = store.add(&[*r, m])?;
            let mut params = g.params.clone();
            params.push(Param::named(&k));
            sink.push(Goal {
                h: u,
                level,
                variable: g.variable.clone(),
                back: g.back,
                top: false,
                params,
            });
        }
    }
    Ok(())
}

/// Inverse trig of the target: asin(h) = c needs c ∈ [−π/2, π/2] (acos: [0, π]; atan: (−π/2, π/2)).
pub fn invert_arc(store: &mut ExpressionStore, func: Func, arg: ExprId, c: ExprId) -> Res<Vec<(ExprId, ExprId)>> {
    let h = half(store)?;
    let pi = store.constant("pi")?;
    let above = |store: &mut ExpressionStore, x: ExprId| -> Res<i8> {
        let d = store.sub(c, x)?;
        real_sign(store, d)
    };
    let below = |store: &mut ExpressionStore, x: ExprId| -> Res<i8> {
        let d = store.sub(x, c)?;
        real_sign(store, d)
    };
    Ok(match func {
        Func::Asin => {
            let nh = store.neg(h)?;
            if above(store, nh)? >= 0 && below(store, h)? >= 0 {
                vec![(arg, store.sin(c)?)]
            } else {
                Vec::new()
            }
        }
        Func::Acos => {
            let zero = store.integer(0)?;
            if above(store, zero)? >= 0 && below(store, pi)? >= 0 {
                vec![(arg, store.cos(c)?)]
            } else {
                Vec::new()
            }
        }
        _ => {
            let nh = store.neg(h)?;
            if above(store, nh)? > 0 && below(store, h)? > 0 {
                vec![(arg, store.tan(c)?)]
            } else {
                Vec::new()
            }
        }
    })
}

// ---- several trig kernels: half-angle algebraization ----

fn binomial(n: u64, k: u64) -> BigInt {
    let mut r = BigInt::ONE;
    for i in 0..k {
        r = &(&r * &BigInt::from(n - i)) / &BigInt::from(i + 1);
    }
    r
}

/// cos(n·w)·(1 + t²)^M and sin(n·w)·(1 + t²)^M as polynomials in t = tan(w/2) (M ≥ |n|):
/// (c + i·s)ⁿ = (1 + i·t)^{2n}/(1 + t²)ⁿ.
fn multiple_angle(store: &mut ExpressionStore, n: &BigInt, t: ExprId, big_m: u64) -> Res<(ExprId, ExprId)> {
    let m = n.abs().to_u64().unwrap_or(u64::MAX);
    store.ctx.allocate(2 * m + 1)?;
    let (mut re, mut im) = (Vec::new(), Vec::new());
    for k in 0..=2 * m {
        store.ctx.tick(1)?;
        let b = store.integer(binomial(2 * m, k))?;
        let ki = store.integer(k as i64)?;
        let p = store.pow(t, ki)?;
        let term = store.mul(&[b, p])?;
        // i^k: 1, i, −1, −i.
        match k % 4 {
            0 => re.push(term),
            2 => re.push(store.neg(term)?),
            1 => im.push(term),
            _ => im.push(store.neg(term)?),
        }
    }
    let one = store.integer(1)?;
    let two = store.integer(2)?;
    let t2 = store.pow(t, two)?;
    let s = store.add(&[one, t2])?;
    let e = store.integer(big_m as i64 - m as i64)?;
    let scale = store.pow(s, e)?;
    let re_sum = store.add(&re)?;
    let cos = store.mul(&[re_sum, scale])?;
    let im_sum = if im.is_empty() {
        store.integer(0)?
    } else {
        store.add(&im)?
    };
    let sin = store.mul(&[im_sum, scale])?;
    Ok((cos, if n.is_negative() { store.neg(sin)? } else { sin }))
}

fn rational_gcd(ctx: &mut Ctx, values: &[Rational]) -> Res<Rational> {
    let (mut num, mut den) = (BigInt::ZERO, BigInt::ONE);
    for v in values {
        num = igcd(ctx, &num, &v.num.abs())?;
        let p = imul(ctx, &den, &v.den)?;
        let g = igcd(ctx, &den, &v.den)?;
        den = iquot(ctx, &p, &g)?;
    }
    rational(ctx, num, den)
}

/// The result of the half-angle step.
#[derive(Clone, Debug)]
pub enum Halved {
    /// Residue groups in v.
    Groups(Vec<PeriodicZeros>),
    /// An identity.
    All,
}

#[derive(Clone, Copy, Debug)]
struct TrigKernel {
    kernel: ExprId,
    func: Func,
    a: ExprId,
    b: ExprId,
}

/// Zeros of h(v) − level when every occurrence of v is in sin/cos/tan of affine arguments with commensurable slopes.
pub fn half_angle(store: &mut ExpressionStore, g: &Goal, sink: &mut dyn Sink) -> Z<Halved> {
    let v = g.variable.as_str();
    let scan = scan_kernels(store, g.h, v)?;
    if scan.variable_outside {
        return refuse(CERTIFIED_NUMERICS, "the variable outside trig kernels");
    }
    let mut kernels = Vec::with_capacity(scan.kernels.len());
    for &k in &scan.kernels {
        let (func, arg) = match store.node(k) {
            Node::Apply { func, arg } if TRIG.contains(func) => (*func, *arg),
            _ => return refuse(CERTIFIED_NUMERICS, "trig kernels mixed with other kernels"),
        };
        let Some((a, b)) = affine_in(store, arg, v)? else {
            return refuse(COMPOSITION, "several trig kernels with a non-affine argument");
        };
        kernels.push(TrigKernel { kernel: k, func, a, b });
    }
    let mut ratios = Vec::with_capacity(kernels.len());
    for k in &kernels {
        let q = store.div(k.a, kernels[0].a)?;
        ratios.push(store.number_value(q).cloned());
    }
    if ratios.iter().any(|r| r.is_none()) {
        return refuse(CERTIFIED_NUMERICS, "incommensurable trig frequencies");
    }
    let ratios: Vec<Rational> = ratios.into_iter().flatten().collect();
    let gcd = rational_gcd(&mut store.ctx, &ratios)?;
    let gq = store.number(gcd.clone())?;
    let g_slope = store.mul(&[gq, kernels[0].a])?;
    let multiples: Vec<BigInt> = ratios
        .iter()
        .map(|r| &(&r.num * &gcd.den) / &(&r.den * &gcd.num))
        .collect();
    if let Some(harmonic) = harmonic_form(store, g, &kernels, &multiples, sink)? {
        // α·sin w + β·cos w + γ = R·sin(w + φ) + γ: w = r − φ for the residues r of sin(·) = −γ/R.
        let Harmonic::Phase { phase, level } = harmonic else {
            return refuse(COMPOSITION, "a constant trig combination");
        };
        let (period, residues) = trig_residues(store, Func::Sin, level)?;
        let abs = abs_of(store, g_slope)?;
        let mut shifted = Vec::with_capacity(residues.len());
        for r in residues {
            let d = store.sub(r, phase)?;
            shifted.push(store.div(d, g_slope)?);
        }
        let p = store.div(period, abs)?;
        return Ok(Halved::Groups(residue_groups(store, &shifted, p)?));
    }
    let t_name = sink.fresh("t");
    let t = store.symbol(&t_name)?;
    let big_m = multiples
        .iter()
        .fold(BigInt::ZERO, |a, b| if a > b.abs() { a } else { b.abs() })
        .to_u64()
        .unwrap_or(u64::MAX);
    // Every sin/cos kernel is Nᵢ(t)/D with D = (1 + t²)^M; for H polynomial of degree d in the kernels,
    // D^d·(H − level) = Σⱼ hⱼ(N)·D^{d−j} is a polynomial in t with the same real zeros (D > 0).
    let lambda_name = sink.fresh("λ");
    let lambda = store.symbol(&lambda_name)?;
    let one = store.integer(1)?;
    let two = store.integer(2)?;
    let t2 = store.pow(t, two)?;
    let s = store.add(&[one, t2])?;
    let mi = store.integer(big_m as i64)?;
    let big_d = store.pow(s, mi)?;
    let mut numerators: InsertionMap<ExprId, ExprId> = InsertionMap::new();
    for (i, k) in kernels.iter().enumerate() {
        let (mcos, msin) = multiple_angle(store, &multiples[i], t, big_m)?;
        let cb = store.cos(k.b)?;
        let sb = store.sin(k.b)?;
        let x1 = store.mul(&[msin, cb])?;
        let x2 = store.mul(&[mcos, sb])?;
        let sin = store.add(&[x1, x2])?;
        let y1 = store.mul(&[mcos, cb])?;
        let y2 = store.mul(&[msin, sb])?;
        let cos = store.sub(y1, y2)?;
        let n = match k.func {
            Func::Sin => sin,
            Func::Cos => cos,
            _ => store.div(sin, cos)?,
        };
        numerators.insert(k.kernel, n);
    }
    let terms = if kernels.iter().any(|k| k.func == Func::Tan) {
        None
    } else {
        let e = store.sub(g.h, g.level)?;
        let mut map = BTreeMap::new();
        for (k, n) in numerators.iter() {
            map.insert(*k, store.mul(&[lambda, *n])?);
        }
        let r = replace_subexpressions(store, e, &map)?;
        bivariate_terms(store, r, &t_name, &lambda_name)?
    };
    let cleared = match terms {
        Some(terms) if terms.keys().all(|&(_, j)| j >= 0) => {
            let d = terms.keys().map(|&(_, j)| j).max().unwrap_or(0).max(0);
            let mut parts = Vec::with_capacity(terms.len());
            for (&(i, j), &c) in terms.iter() {
                let ii = store.integer(i)?;
                let p = store.pow(t, ii)?;
                let dj = store.integer(d - j)?;
                let q = store.pow(big_d, dj)?;
                parts.push(store.mul(&[c, p, q])?);
            }
            store.add(&parts)?
        }
        _ => {
            let e = store.sub(g.h, g.level)?;
            let mut map = BTreeMap::new();
            for (k, n) in numerators.iter() {
                map.insert(*k, store.div(*n, big_d)?);
            }
            replace_subexpressions(store, e, &map)?
        }
    };
    let zero = store.integer(0)?;
    let values = match sink.solve_rational(store, cleared, zero, &t_name, Quadratic::Any)? {
        Rooted::All => return Ok(Halved::All),
        Rooted::Values(values) => values,
    };
    // w = g·v = 2·atan(t) + 2πk, and the exceptional w = π (t = ∞).
    let mut residues = Vec::with_capacity(values.len() + 1);
    for c in values {
        let two = store.integer(2)?;
        let a = store.apply(Func::Atan, c)?;
        let m = store.mul(&[two, a])?;
        let w = canonical_angle(store, m)?;
        residues.push(store.div(w, g_slope)?);
    }
    let pi = store.constant("pi")?;
    let exceptional = store.div(pi, g_slope)?;
    // Undefined at w = π (a tangent pole), or anything else that fails there: not a zero.
    let at_pi = (|| -> Res<i8> {
        let s = store.substitute(g.h, &BTreeMap::from([(v.to_string(), exceptional)]))?;
        let d = store.sub(s, g.level)?;
        real_sign(store, d)
    })();
    if let Ok(0) = at_pi {
        residues.push(exceptional);
    }
    let abs = abs_of(store, g_slope)?;
    let two = store.integer(2)?;
    let pi = store.constant("pi")?;
    let two_pi = store.mul(&[two, pi])?;
    let p = store.div(two_pi, abs)?;
    Ok(Halved::Groups(residue_groups(store, &residues, p)?))
}

enum Harmonic {
    Phase { phase: ExprId, level: ExprId },
    Constant,
}

fn real_sign_or_zero(store: &mut ExpressionStore, id: ExprId) -> Res<i8> {
    match store.number_value(id) {
        Some(v) => Ok(v.num.signum() as i8),
        None => real_sign(store, id),
    }
}

/// H − level = α·sin w + β·cos w + γ when every kernel is sin or cos of ±w + b and H is linear in them: the phase φ
/// (sin(w + φ) = (α·sin w + β·cos w)/R, R = √(α² + β²) > 0) and the level −γ/R; `Constant` when α = β = 0.
fn harmonic_form(
    store: &mut ExpressionStore,
    g: &Goal,
    kernels: &[TrigKernel],
    multiples: &[BigInt],
    sink: &mut dyn Sink,
) -> Z<Option<Harmonic>> {
    let one = BigInt::ONE;
    let minus_one = BigInt::from(-1);
    if kernels
        .iter()
        .enumerate()
        .any(|(i, k)| k.func == Func::Tan || (multiples[i] != one && multiples[i] != minus_one))
    {
        return Ok(None);
    }
    let mut symbols = Vec::with_capacity(kernels.len());
    for _ in kernels {
        let name = sink.fresh("μ");
        symbols.push(store.symbol(&name)?);
    }
    let e = store.sub(g.h, g.level)?;
    let map: BTreeMap<ExprId, ExprId> = kernels.iter().map(|k| k.kernel).zip(symbols.iter().copied()).collect();
    let r = replace_subexpressions(store, e, &map)?;
    let Some(lin) = linear_form(store, r, &symbols)? else {
        return Ok(None);
    };
    if !store.free_symbols(&[lin.constant])?.is_empty() {
        return Ok(None);
    }
    let mut alpha = store.integer(0)?;
    let mut beta = store.integer(0)?;
    for (i, k) in kernels.iter().enumerate() {
        let c = match lin.coefficients.get(&symbols[i]) {
            Some(&c) => c,
            None => store.integer(0)?,
        };
        let n = store.integer(multiples[i].clone())?;
        // sin(n·w + b) = n·sin w·cos b + cos w·sin b; cos(n·w + b) = cos w·cos b − n·sin w·sin b (n = ±1).
        let (sw, cw) = if k.func == Func::Sin {
            let cb = store.cos(k.b)?;
            let sw = store.mul(&[n, cb])?;
            (sw, store.sin(k.b)?)
        } else {
            let sb = store.sin(k.b)?;
            let m = store.mul(&[n, sb])?;
            let sw = store.neg(m)?;
            (sw, store.cos(k.b)?)
        };
        let a = store.mul(&[c, sw])?;
        alpha = store.add(&[alpha, a])?;
        let b = store.mul(&[c, cw])?;
        beta = store.add(&[beta, b])?;
    }
    let sa = real_sign_or_zero(store, alpha)?;
    let sb = real_sign_or_zero(store, beta)?;
    if sa == 0 && sb == 0 {
        return Ok(Some(Harmonic::Constant));
    }
    let two = store.integer(2)?;
    let a2 = store.pow(alpha, two)?;
    let two = store.integer(2)?;
    let b2 = store.pow(beta, two)?;
    let s = store.add(&[a2, b2])?;
    let r = store.sqrt(s)?;
    let pi = store.constant("pi")?;
    // φ = atan2(β, α).
    let phase = if sa == 0 {
        let q = rational(&mut store.ctx, BigInt::from(sb as i64), BigInt::from(2))?;
        let q = store.number(q)?;
        store.mul(&[q, pi])?
    } else if sa > 0 {
        let q = store.div(beta, alpha)?;
        store.apply(Func::Atan, q)?
    } else {
        let q = store.div(beta, alpha)?;
        let a = store.apply(Func::Atan, q)?;
        let shift = if sb >= 0 { pi } else { store.neg(pi)? };
        store.add(&[a, shift])?
    };
    let constant_zero = store.number_value(lin.constant).is_some_and(|v| v.num.is_zero());
    let phase = canonical_angle(store, phase)?;
    let level = if constant_zero {
        store.integer(0)?
    } else {
        let q = store.div(lin.constant, r)?;
        store.neg(q)?
    };
    Ok(Some(Harmonic::Phase { phase, level }))
}

// ---- sums of inverse trig kernels ----

fn unit_parts(store: &mut ExpressionStore, func: Func, h: ExprId) -> Res<(ExprId, ExprId)> {
    let one = store.integer(1)?;
    let two = store.integer(2)?;
    let h2 = store.pow(h, two)?;
    Ok(match func {
        Func::Asin => {
            let d = store.sub(one, h2)?;
            (store.sqrt(d)?, h)
        }
        Func::Acos => {
            let d = store.sub(one, h2)?;
            (h, store.sqrt(d)?)
        }
        _ => {
            let s = store.add(&[one, h2])?;
            let r = store.sqrt(s)?;
            let re = store.div(one, r)?;
            (re, store.div(h, r)?)
        }
    })
}

fn exact_constant(store: &mut ExpressionStore, id: ExprId) -> Res<ExprId> {
    match evaluate_exact(store, id, EvaluationDomain::Real)? {
        Evaluation::Exact(ExactValue::Rational(v)) => store.number(v),
        Evaluation::Exact(ExactValue::Algebraic(root)) => store.algebraic(&root),
        _ => Ok(id),
    }
}

/// Σ qᵢ·arcᵢ(hᵢ(v)) + d = level. With N the common denominator of the qᵢ, the equation forces
/// e^{i·Σ N·qᵢ·arcᵢ} = e^{i·N·(level − d)}; the imaginary part of the quotient is an algebraic equation in v whose
/// zeros contain every solution (tower elimination), and each is confirmed by the exact angle test.
pub fn arc_sum(store: &mut ExpressionStore, g: &Goal, kernels: &[ExprId], sink: &mut dyn Sink) -> Z<Vec<ExprId>> {
    let mut symbols = Vec::with_capacity(kernels.len());
    for _ in kernels {
        let name = sink.fresh("λ");
        symbols.push(store.symbol(&name)?);
    }
    let map: BTreeMap<ExprId, ExprId> = kernels.iter().copied().zip(symbols.iter().copied()).collect();
    let r = replace_subexpressions(store, g.h, &map)?;
    let linear = match linear_form(store, r, &symbols)? {
        Some(l) if store.free_symbols(&[l.constant])?.is_empty() => l,
        _ => return refuse(COMPOSITION, "inverse trig kernels combined non-linearly"),
    };
    let mut q = Vec::with_capacity(symbols.len());
    for sy in &symbols {
        let c = match linear.coefficients.get(sy) {
            Some(&c) => c,
            None => store.integer(0)?,
        };
        q.push(store.number_value(c).cloned());
    }
    if q.iter().any(|c| c.is_none()) {
        return refuse(owners::PARAMETERS, "non-rational multiples of inverse trig kernels");
    }
    let q: Vec<Rational> = q.into_iter().flatten().collect();
    let mut big_n = BigInt::ONE;
    for c in &q {
        let ctx = &mut store.ctx;
        let p = imul(ctx, &big_n, &c.den)?;
        let gg = igcd(ctx, &big_n, &c.den)?;
        big_n = iquot(ctx, &p, &gg)?;
    }
    let ni = store.integer(big_n.clone())?;
    let d = store.sub(g.level, linear.constant)?;
    let target = store.mul(&[ni, d])?;
    let pi = store.constant("pi")?;
    let tq = store.div(target, pi)?;
    let Some(turns) = store.number_value(tq).cloned() else {
        return refuse(
            CERTIFIED_NUMERICS,
            "inverse trig kernels equal to a constant that is not a rational multiple of π",
        );
    };
    let mut re = store.integer(1)?;
    let mut im = store.integer(0)?;
    let times = |store: &mut ExpressionStore, re: &mut ExprId, im: &mut ExprId, a: (ExprId, ExprId)| -> Res<()> {
        let x1 = store.mul(&[*re, a.0])?;
        let x2 = store.mul(&[*im, a.1])?;
        let r = store.sub(x1, x2)?;
        let y1 = store.mul(&[*re, a.1])?;
        let y2 = store.mul(&[*im, a.0])?;
        let i = store.add(&[y1, y2])?;
        *re = r;
        *im = i;
        Ok(())
    };
    for (j, &k) in kernels.iter().enumerate() {
        let (func, arg) = match store.node(k) {
            Node::Apply { func, arg } => (*func, *arg),
            _ => (Func::Atan, k),
        };
        let w = unit_parts(store, func, arg)?;
        let n = &(&q[j].num * &big_n) / &q[j].den;
        let step = if n.is_negative() { (w.0, store.neg(w.1)?) } else { w };
        let mut e = BigInt::ZERO;
        let count = n.abs();
        while e < count {
            store.ctx.tick(1)?;
            times(store, &mut re, &mut im, step)?;
            e = &e + &BigInt::ONE;
        }
    }
    let tn = store.number(turns)?;
    let pi = store.constant("pi")?;
    let angle = store.mul(&[tn, pi])?;
    let ca = store.cos(angle)?;
    let ca = exact_constant(store, ca)?;
    let sa = store.sin(angle)?;
    let nsa = store.neg(sa)?;
    let nsa = exact_constant(store, nsa)?;
    times(store, &mut re, &mut im, (ca, nsa))?;
    let values = match eliminate_radicals(store, im, &g.variable)? {
        Eliminated::Refused(r) => return Err(Thrown::Refused(r)),
        Eliminated::All => return refuse(COMPOSITION, "an inverse trig identity"),
        Eliminated::Values(values) => values,
    };
    let mut out = Vec::new();
    for c in values {
        let s = store.substitute(g.h, &BTreeMap::from([(g.variable.clone(), c)]))?;
        let d = store.sub(s, g.level)?;
        match angle_linear_is_zero(store, d)? {
            None => {
                return refuse(
                    COMPOSITION,
                    "an inverse trig candidate that cannot be confirmed exactly",
                );
            }
            Some(true) => out.push(c),
            Some(false) => {}
        }
    }
    Ok(out)
}

// ---- parametric goals ----

fn only_param(store: &mut ExpressionStore, level: ExprId, params: &[Param]) -> Z<Option<Param>> {
    let names = store.free_symbols(&[level])?;
    let used: Vec<&Param> = params.iter().filter(|p| names.contains(&p.name)).collect();
    if used.len() > 1 {
        return refuse(COMPOSITION, "a level in several integer parameters");
    }
    Ok(used.first().map(|p| (*p).clone()))
}

type Next<'a> = dyn FnMut(&mut ExpressionStore, &mut dyn Sink, Goal) -> Z<()> + 'a;

fn holds_sign(op: Op, s: i8) -> bool {
    match op {
        Op::Lt => s < 0,
        Op::Le => s <= 0,
        Op::Gt => s > 0,
        Op::Ge => s >= 0,
        Op::Eq => s == 0,
        Op::Ne => s != 0,
    }
}

/// Restrict the goal's level parameter by conditions on the level, then call `next` with each resulting goal:
/// enumerated for bounded integer ranges, symbolic (with the narrowed range) otherwise.
fn restricted(
    store: &mut ExpressionStore,
    g: Goal,
    conditions: &[(Op, ExprId)],
    sink: &mut dyn Sink,
    next: &mut Next<'_>,
) -> Z<()> {
    let Some(p) = only_param(store, g.level, &g.params)? else {
        // Constant level: check the conditions exactly.
        for &(op, against) in conditions {
            let d = store.sub(g.level, against)?;
            let s = real_sign(store, d)?;
            if !holds_sign(op, s) {
                return Ok(());
            }
        }
        return next(store, sink, g);
    };
    let ranges = match restrict_param(store, g.level, &p, conditions)? {
        Ok(r) => r,
        Err(r) => return Err(Thrown::Refused(r)),
    };
    let others: Vec<Param> = g.params.iter().filter(|x| x.name != p.name).cloned().collect();
    for r in ranges {
        if let (Some(from), Some(to)) = (&r.from, &r.to) {
            let mut k = from.clone();
            while &k <= to {
                store.ctx.tick(1)?;
                let ki = store.integer(k.clone())?;
                let at = BTreeMap::from([(p.name.clone(), ki)]);
                let level = store.substitute(g.level, &at)?;
                let back = store.substitute(g.back, &at)?;
                next(
                    store,
                    sink,
                    Goal {
                        level,
                        back,
                        params: others.clone(),
                        ..g.clone()
                    },
                )?;
                k = &k + &BigInt::ONE;
            }
            continue;
        }
        let mut params = others.clone();
        params.push(Param {
            name: p.name.clone(),
            from: r.from.clone(),
            to: r.to.clone(),
        });
        next(store, sink, Goal { params, ..g.clone() })?;
    }
    Ok(())
}

/// One step for a goal whose level contains integer parameters.
pub fn parametric_step(store: &mut ExpressionStore, g: &Goal, sink: &mut dyn Sink) -> Z<()> {
    let names = store.free_symbols(&[g.level, g.back])?;
    if g.params.iter().all(|p| !names.contains(&p.name)) {
        sink.push(Goal {
            params: Vec::new(),
            ..g.clone()
        });
        return Ok(());
    }
    let v = g.variable.clone();
    let scan = scan_kernels(store, g.h, &v)?;
    let big_l = g.level;
    if scan.kernels.is_empty() {
        let c = match polynomial_coefficients(store, g.h, &v)? {
            Some(c) if c.len() <= 3 && store.free_symbols(&c)?.is_empty() => c,
            _ => return refuse(COMPOSITION, "a family level for a non-quadratic inner equation"),
        };
        if c.len() == 2 {
            let d = store.sub(big_l, c[0])?;
            let value = store.div(d, c[1])?;
            return emit_family(store, g, value, sink);
        }
        if c.len() != 3 {
            return refuse(COMPOSITION, "a family level for a non-quadratic inner equation");
        }
        // a·v² + b·v + c0 = L: v = (−b ± √D)/(2a), D = b² − 4a(c0 − L).
        let (c0, b, a) = (c[0], c[1], c[2]);
        let two = store.integer(2)?;
        let b2 = store.pow(b, two)?;
        let four = store.integer(4)?;
        let cl = store.sub(c0, big_l)?;
        let m = store.mul(&[four, a, cl])?;
        let disc = store.sub(b2, m)?;
        let two = store.integer(2)?;
        let two_a = store.mul(&[two, a])?;
        let d_goal = Goal {
            level: disc,
            ..g.clone()
        };
        let zero = store.integer(0)?;
        restricted(
            store,
            d_goal.clone(),
            &[(Op::Gt, zero)],
            sink,
            &mut |store, sink, goal: Goal| {
                let r = store.sqrt(goal.level)?;
                let d = store.sub(r, b)?;
                let v1 = store.div(d, two_a)?;
                emit_family(store, &goal, v1, sink)?;
                let s = store.add(&[r, b])?;
                let ns = store.neg(s)?;
                let v2 = store.div(ns, two_a)?;
                emit_family(store, &goal, v2, sink)
            },
        )?;
        let zero = store.integer(0)?;
        return restricted(
            store,
            d_goal,
            &[(Op::Eq, zero)],
            sink,
            &mut |store, sink, goal: Goal| {
                let q = store.div(b, two_a)?;
                let value = store.neg(q)?;
                emit_family(store, &goal, value, sink)
            },
        );
    }
    if scan.kernels.len() != 1 || scan.variable_outside {
        return refuse(COMPOSITION, "a family level for several kernels");
    }
    let k = scan.kernels[0];
    let hole = sink.fresh("η");
    // The kernel must be the whole goal up to an affine map: h = α·κ + β.
    let hs = store.symbol(&hole)?;
    let r = replace_subexpressions(store, g.h, &BTreeMap::from([(k, hs)]))?;
    let Some((aa, ab)) = affine_in(store, r, &hole)? else {
        return refuse(COMPOSITION, "a family level for a non-affine use of a kernel");
    };
    let k_level = move |store: &mut ExpressionStore, level: ExprId| -> Res<ExprId> {
        let d = store.sub(level, ab)?;
        store.div(d, aa)
    };
    let goal_for = |store: &mut ExpressionStore, goal: &Goal| -> Res<Goal> {
        Ok(Goal {
            level: k_level(store, goal.level)?,
            ..goal.clone()
        })
    };
    let zero = store.integer(0)?;
    let one = store.integer(1)?;
    match store.node(k).clone() {
        Node::Apply { func, arg } => match func {
            Func::Exp => {
                let gf = goal_for(store, g)?;
                restricted(store, gf, &[(Op::Gt, zero)], sink, &mut |store, sink, goal: Goal| {
                    let level = store.log(goal.level)?;
                    sink.push(Goal { h: arg, level, ..goal });
                    Ok(())
                })
            }
            Func::Log => {
                let gf = goal_for(store, g)?;
                let kl = k_level(store, big_l)?;
                let level = store.exp(kl)?;
                sink.push(Goal { h: arg, level, ..gf });
                Ok(())
            }
            Func::Abs => {
                let gf = goal_for(store, g)?;
                restricted(store, gf, &[(Op::Gt, zero)], sink, &mut |store, sink, goal: Goal| {
                    sink.push(Goal { h: arg, ..goal.clone() });
                    let level = store.neg(goal.level)?;
                    sink.push(Goal { h: arg, level, ..goal });
                    Ok(())
                })?;
                let gf = goal_for(store, g)?;
                restricted(store, gf, &[(Op::Eq, zero)], sink, &mut |_store, sink, goal: Goal| {
                    sink.push(Goal {
                        h: arg,
                        level: zero,
                        ..goal
                    });
                    Ok(())
                })
            }
            Func::Sin | Func::Cos => {
                let gf = goal_for(store, g)?;
                let minus_one = store.integer(-1)?;
                restricted(
                    store,
                    gf,
                    &[(Op::Gt, minus_one), (Op::Lt, one)],
                    sink,
                    &mut |store, sink, goal: Goal| {
                        if only_param(store, goal.level, &goal.params)?.is_none() {
                            return invert_trig(store, &goal, func, arg, goal.level, sink);
                        }
                        let m = sink.fresh("κ");
                        let two = store.integer(2)?;
                        let pi = store.constant("pi")?;
                        let p = store.mul(&[two, pi])?;
                        let ms = store.symbol(&m)?;
                        let big_m = store.mul(&[p, ms])?;
                        let residues = if func == Func::Sin {
                            let a = store.apply(Func::Asin, goal.level)?;
                            let pi = store.constant("pi")?;
                            let a2 = store.apply(Func::Asin, goal.level)?;
                            vec![a, store.sub(pi, a2)?]
                        } else {
                            let a = store.apply(Func::Acos, goal.level)?;
                            let a2 = store.apply(Func::Acos, goal.level)?;
                            vec![a, store.neg(a2)?]
                        };
                        for r in residues {
                            let level = store.add(&[r, big_m])?;
                            let mut params = goal.params.clone();
                            params.push(Param::named(&m));
                            sink.push(Goal {
                                h: arg,
                                level,
                                params,
                                ..goal.clone()
                            });
                        }
                        Ok(())
                    },
                )?;
                // Levels ±1 (finitely many parameter values, by monotonicity).
                let minus_one = store.integer(-1)?;
                for end in [one, minus_one] {
                    let gf = goal_for(store, g)?;
                    restricted(store, gf, &[(Op::Eq, end)], sink, &mut |store, sink, goal: Goal| {
                        invert_trig(store, &goal, func, arg, goal.level, sink)
                    })?;
                }
                Ok(())
            }
            Func::Tan => {
                let m = sink.fresh("κ");
                let goal = goal_for(store, g)?;
                let a = store.apply(Func::Atan, goal.level)?;
                let pi = store.constant("pi")?;
                let ms = store.symbol(&m)?;
                let pm = store.mul(&[pi, ms])?;
                let level = store.add(&[a, pm])?;
                let mut params = goal.params.clone();
                params.push(Param::named(&m));
                sink.push(Goal {
                    h: arg,
                    level,
                    params,
                    ..goal
                });
                Ok(())
            }
            Func::Asin | Func::Acos | Func::Atan => {
                let h = half(store)?;
                let lo = if func == Func::Acos { zero } else { store.neg(h)? };
                let hi = if func == Func::Acos { store.constant("pi")? } else { h };
                let strict = func == Func::Atan;
                let inverse = match func {
                    Func::Asin => Func::Sin,
                    Func::Acos => Func::Cos,
                    _ => Func::Tan,
                };
                let gf = goal_for(store, g)?;
                let conditions = [
                    (if strict { Op::Gt } else { Op::Ge }, lo),
                    (if strict { Op::Lt } else { Op::Le }, hi),
                ];
                restricted(store, gf, &conditions, sink, &mut |store, sink, goal: Goal| {
                    let level = store.apply(inverse, goal.level)?;
                    sink.push(Goal { h: arg, level, ..goal });
                    Ok(())
                })
            }
            other => refuse(COMPOSITION, format!("a family level through {}", other.name())),
        },
        Node::Pow { base, exponent } => {
            let e = store.number_value(exponent).cloned();
            match e {
                Some(e) if e.num.is_one() => {
                    let q = e.den.clone();
                    if q.is_odd() {
                        let gf = goal_for(store, g)?;
                        let kl = k_level(store, big_l)?;
                        let qi = store.integer(q)?;
                        let level = store.pow(kl, qi)?;
                        sink.push(Goal { h: base, level, ..gf });
                        return Ok(());
                    }
                    let gf = goal_for(store, g)?;
                    restricted(store, gf, &[(Op::Ge, zero)], sink, &mut |store, sink, goal: Goal| {
                        let qi = store.integer(q.clone())?;
                        let level = store.pow(goal.level, qi)?;
                        sink.push(Goal { h: base, level, ..goal });
                        Ok(())
                    })
                }
                _ => refuse(COMPOSITION, "a family level through this kernel"),
            }
        }
        _ => refuse(COMPOSITION, "a family level through this kernel"),
    }
}

/// v = value(params): an affine family when the value is c₀ + c₁·κ over all of ℤ, else a parametric family.
fn emit_family(store: &mut ExpressionStore, g: &Goal, value: ExprId, sink: &mut dyn Sink) -> Z<()> {
    let x = if g.back == store.symbol(&g.variable)? {
        value
    } else {
        store.substitute(g.back, &BTreeMap::from([(g.variable.clone(), value)]))?
    };
    let names = store.free_symbols(&[x])?;
    let live: Vec<Param> = g.params.iter().filter(|p| names.contains(&p.name)).cloned().collect();
    if live.is_empty() {
        sink.value(store, g, value)?;
        return Ok(());
    }
    if live.len() == 1
        && live[0].from.is_none()
        && live[0].to.is_none()
        && let Some((a, b)) = affine_in(store, x, &live[0].name)?
    {
        let abs = abs_of(store, a)?;
        sink.periodic(PeriodicZeros {
            period: abs,
            points: vec![b],
            intervals: Vec::new(),
        });
        return Ok(());
    }
    sink.family(FamilyZeros { value: x, params: live });
    Ok(())
}
