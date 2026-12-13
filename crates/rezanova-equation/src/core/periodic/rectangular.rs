// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Complex closed forms through their rectangular parts re + i·im (port of `core/periodic/rectangular.ts`; W0C-1
//! PORT2b ports the whole file for the display's `complexIsZero`), both real closed forms, so that every decision
//! about a complex constant reduces to exact real signs (exact evaluation, the angle and log zero tests, then
//! certified refinement under the budget).
//!
//! - [`rect`]: the parts, following the principal-value semantics of the graph (Log w = ln|w| + i·Arg w with
//!   Arg ∈ (−π, π]; w^r = exp(r·Log w));
//! - [`principal_log`]: the canonical closed form of Log c;
//! - [`complex_is_zero`]: an exact zero test (no division by π-multiples, so exact cancellation stays visible);
//! - [`floor_turns`]: ⌊θ/2π⌋ of a real angle with an exact boundary test.
//!
//! Store calls keep TypeScript's argument order, so nodes are built in the same order.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_compare, r_multiply, r_negate, rational};
use crate::core::decision::radical_forms::attach_form;
use crate::core::execution::Res;
use crate::core::representation::angles::{canonical_angle, expand_constant};
use crate::core::representation::enclosure::{Bounds, Enclosed, enclose};
use crate::core::representation::evaluate::{
    Evaluation, EvaluationDomain, ExactValue, evaluate_exact, imaginary_part, real_part,
};
use crate::core::representation::expression::{Constant, ExprId, ExpressionStore, Func, Node};
use crate::core::representation::kernel_identity::{Oracle, kernel_identity_holds, kernel_normal_form};
use crate::core::representation::real_order::{START_BITS, real_sign};
use crate::core::representation::solution_set::PointValue;

/// Rectangular parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    /// The real part.
    pub re: ExprId,
    /// The imaginary part.
    pub im: ExprId,
}

fn is_zero_id(store: &ExpressionStore, id: ExprId) -> bool {
    store.number_value(id).is_some_and(|v| v.num.is_zero())
}

fn int(store: &mut ExpressionStore, n: i64) -> Res<ExprId> {
    store.integer(n)
}

fn half(store: &mut ExpressionStore) -> Res<ExprId> {
    let q = rational(&mut store.ctx, BigInt::ONE, BigInt::from(2i64))?;
    store.number(q)
}

/// An exact value as an expression (a proven radical form for quadratic irrationals).
pub fn value_expression(store: &mut ExpressionStore, v: &ExactValue) -> Res<ExprId> {
    match v {
        ExactValue::Rational(q) => store.number(q.clone()),
        ExactValue::Algebraic(root) => {
            let with_form = attach_form(
                store,
                &PointValue::Algebraic {
                    root: Box::new(root.clone()),
                    form: None,
                },
            )?;
            match with_form {
                PointValue::Algebraic { form: Some(f), .. } => Ok(f),
                _ => store.algebraic(root),
            }
        }
    }
}

/// a/b for a number-only b, with b's constant factors inverted one by one (so π·π⁻¹ and i·i⁻¹ cancel).
pub fn quotient(store: &mut ExpressionStore, a: ExprId, b: ExprId) -> Res<ExprId> {
    let inverse = match store.node(b).clone() {
        Node::Mul(args) => {
            let mut inverted = Vec::with_capacity(args.len());
            for f in args {
                let m = int(store, -1)?;
                inverted.push(store.pow(f, m)?);
            }
            store.mul(&inverted)?
        }
        _ => {
            let m = int(store, -1)?;
            store.pow(b, m)?
        }
    };
    let product = store.mul(&[a, inverse])?;
    expand_constant(store, product)
}

/// A real closed form replaced by its exact value's expression when it evaluates exactly.
fn simplified(store: &mut ExpressionStore, x: ExprId) -> Res<ExprId> {
    match evaluate_exact(store, x, EvaluationDomain::Real)? {
        Evaluation::Exact(v) => value_expression(store, &v),
        _ => Ok(x),
    }
}

/// ln x for a positive real closed form, split over positive factors and powers (ln eᵃ = a for real a).
pub fn real_log(store: &mut ExpressionStore, x: ExprId) -> Res<ExprId> {
    if let Evaluation::Exact(v) = evaluate_exact(store, x, EvaluationDomain::Real)? {
        let e = value_expression(store, &v)?;
        return store.log(e);
    }
    match store.node(x).clone() {
        Node::Apply { func: Func::Exp, arg } if store.is_real_constant(arg) => return Ok(arg),
        Node::Mul(args) => {
            let mut positive = true;
            for a in &args {
                if real_sign(store, *a)? <= 0 {
                    positive = false;
                    break;
                }
            }
            if positive {
                let mut logs = Vec::with_capacity(args.len());
                for a in args {
                    logs.push(real_log(store, a)?);
                }
                return store.add(&logs);
            }
        }
        Node::Pow { base, exponent } if store.number_value(exponent).is_some() && real_sign(store, base)? > 0 => {
            let l = real_log(store, base)?;
            return store.mul(&[exponent, l]);
        }
        _ => {}
    }
    store.log(x)
}

fn sign(store: &mut ExpressionStore, id: ExprId) -> Res<i8> {
    if is_zero_id(store, id) {
        Ok(0)
    } else {
        real_sign(store, id)
    }
}

fn atan(store: &mut ExpressionStore, x: ExprId) -> Res<ExprId> {
    store.apply(Func::Atan, x)
}

/// The parts of Log w, or `None` for w = 0.
pub fn log_parts(store: &mut ExpressionStore, w: Rect) -> Res<Option<Rect>> {
    let pi = store.constant("pi")?;
    let zero = int(store, 0)?;
    let sa = sign(store, w.re)?;
    let sb = sign(store, w.im)?;
    if sa == 0 && sb == 0 {
        return Ok(None);
    }
    if sb == 0 {
        return Ok(Some(if sa > 0 {
            Rect {
                re: real_log(store, w.re)?,
                im: zero,
            }
        } else {
            let m = store.neg(w.re)?;
            Rect {
                re: real_log(store, m)?,
                im: pi,
            }
        }));
    }
    if sa == 0 {
        let part = if sb > 0 { w.im } else { store.neg(w.im)? };
        let re = real_log(store, part)?;
        let q = rational(&mut store.ctx, BigInt::from(i64::from(sb)), BigInt::from(2i64))?;
        let c = store.number(q)?;
        let im = store.mul(&[c, pi])?;
        return Ok(Some(Rect { re, im }));
    }
    let turn = if sa > 0 {
        zero
    } else if sb > 0 {
        pi
    } else {
        store.neg(pi)?
    };
    let two = int(store, 2)?;
    let a2 = store.pow(w.re, two)?;
    let two = int(store, 2)?;
    let b2 = store.pow(w.im, two)?;
    let sum = store.add(&[a2, b2])?;
    let modulus2 = expand_constant(store, sum)?;
    let h = half(store)?;
    let l = real_log(store, modulus2)?;
    let re = store.mul(&[h, l])?;
    let q = quotient(store, w.im, w.re)?;
    let s = simplified(store, q)?;
    let t = atan(store, s)?;
    let angle = store.add(&[t, turn])?;
    let im = canonical_angle(store, angle)?;
    Ok(Some(Rect { re, im }))
}

/// re + i·im, without a 0·i term (i is undefined over ℝ, so the store keeps 0·i).
pub fn complex_form(store: &mut ExpressionStore, r: Rect) -> Res<ExprId> {
    if is_zero_id(store, r.im) {
        return Ok(r.re);
    }
    let i = store.constant("i")?;
    let im = store.mul(&[i, r.im])?;
    store.add(&[r.re, im])
}

/// A real angle reduced into (−π, π] by whole turns (exact boundary decisions).
pub fn principal_angle(store: &mut ExpressionStore, b: ExprId) -> Res<ExprId> {
    if is_zero_id(store, b) {
        return Ok(b);
    }
    let pi = store.constant("pi")?;
    let d = store.sub(pi, b)?;
    let d = expand_constant(store, d)?;
    let n = floor_turns(store, d)?;
    if n.is_zero() {
        return Ok(b);
    }
    let k = store.integer(BigInt::from(2i64) * n)?;
    let pi = store.constant("pi")?;
    let shift = store.mul(&[k, pi])?;
    let sum = store.add(&[b, shift])?;
    expand_constant(store, sum)
}

/// The canonical closed form ln|c| + i·Arg c of the principal logarithm; `None` for c = 0 or a form without parts.
pub fn principal_log(store: &mut ExpressionStore, c: ExprId) -> Res<Option<ExprId>> {
    let Some(r) = rect(store, c)? else {
        return Ok(None);
    };
    match log_parts(store, r)? {
        Some(parts) => Ok(Some(complex_form(store, parts)?)),
        None => Ok(None),
    }
}

/// The builders `rect` closes over.
struct Parts {
    zero: ExprId,
    one: ExprId,
    half: ExprId,
}

impl Parts {
    fn real(&self, x: ExprId) -> Rect {
        Rect { re: x, im: self.zero }
    }

    fn times(&self, store: &mut ExpressionStore, x: Rect, y: Rect) -> Res<Rect> {
        let (zx, zy) = (is_zero_id(store, x.im), is_zero_id(store, y.im));
        if zx && zy {
            let re = store.mul(&[x.re, y.re])?;
            return Ok(self.real(re));
        }
        if zx {
            let re = store.mul(&[x.re, y.re])?;
            let im = store.mul(&[x.re, y.im])?;
            return Ok(Rect { re, im });
        }
        if zy {
            let re = store.mul(&[x.re, y.re])?;
            let im = store.mul(&[x.im, y.re])?;
            return Ok(Rect { re, im });
        }
        let a = store.mul(&[x.re, y.re])?;
        let b = store.mul(&[x.im, y.im])?;
        let re = store.sub(a, b)?;
        let c = store.mul(&[x.re, y.im])?;
        let d = store.mul(&[x.im, y.re])?;
        let im = store.add(&[c, d])?;
        Ok(Rect { re, im })
    }

    fn inverse(&self, store: &mut ExpressionStore, x: Rect) -> Res<Rect> {
        if is_zero_id(store, x.im) {
            let m = int(store, -1)?;
            let re = store.pow(x.re, m)?;
            return Ok(self.real(re));
        }
        let m = modulus2(store, x)?;
        let re = store.div(x.re, m)?;
        let q = store.div(x.im, m)?;
        let im = store.neg(q)?;
        Ok(Rect { re, im })
    }

    fn power(&self, store: &mut ExpressionStore, x: Rect, n: &BigInt) -> Res<Rect> {
        let mut base = if n.is_negative() { self.inverse(store, x)? } else { x };
        let mut e = n.abs();
        let mut out = self.real(self.one);
        let two = BigInt::from(2i64);
        while !e.is_zero() {
            store.ctx.tick(1)?;
            if !(&e % &two).is_zero() {
                out = self.times(store, out, base)?;
            }
            e = &e / &two;
            if !e.is_zero() {
                base = self.times(store, base, base)?;
            }
        }
        Ok(out)
    }

    fn exp_of(&self, store: &mut ExpressionStore, u: Rect) -> Res<Rect> {
        if is_zero_id(store, u.im) {
            let re = store.exp(u.re)?;
            return Ok(self.real(re));
        }
        let m = if is_zero_id(store, u.re) {
            self.one
        } else {
            store.exp(u.re)?
        };
        let c = store.cos(u.im)?;
        let re = store.mul(&[m, c])?;
        let s = store.sin(u.im)?;
        let im = store.mul(&[m, s])?;
        Ok(Rect { re, im })
    }

    fn hyperbolic(&self, store: &mut ExpressionStore, b: ExprId) -> Res<(ExprId, ExprId)> {
        let e = store.exp(b)?;
        let nb = store.neg(b)?;
        let en = store.exp(nb)?;
        let s = store.add(&[e, en])?;
        let cosh = store.mul(&[self.half, s])?;
        let e = store.exp(b)?;
        let nb = store.neg(b)?;
        let en = store.exp(nb)?;
        let d = store.sub(e, en)?;
        let sinh = store.mul(&[self.half, d])?;
        Ok((cosh, sinh))
    }
}

/// re² + im².
fn modulus2(store: &mut ExpressionStore, x: Rect) -> Res<ExprId> {
    let two = int(store, 2)?;
    let a = store.pow(x.re, two)?;
    let two = int(store, 2)?;
    let b = store.pow(x.im, two)?;
    store.add(&[a, b])
}

/// Rectangular parts of a number-only expression; `None` when a part is not available here.
pub fn rect(store: &mut ExpressionStore, id: ExprId) -> Res<Option<Rect>> {
    let zero = int(store, 0)?;
    let one = int(store, 1)?;
    let h = half(store)?;
    let p = Parts { zero, one, half: h };
    let mut done: BTreeMap<ExprId, Option<Rect>> = BTreeMap::new();
    for n in store.postorder(&[id])? {
        store.ctx.tick(1)?;
        if !store.free_symbols(&[n])?.is_empty() {
            done.insert(n, None);
            continue;
        }
        if store.is_real_constant(n) {
            done.insert(n, Some(p.real(n)));
            continue;
        }
        let get = |done: &BTreeMap<ExprId, Option<Rect>>, c: ExprId| done.get(&c).copied().flatten();
        let out: Option<Rect> = match store.node(n).clone() {
            Node::Constant(Constant::I) => Some(Rect { re: zero, im: one }),
            Node::Constant(_) => None,
            Node::Algebraic { .. } => match evaluate_exact(store, n, EvaluationDomain::Complex)? {
                Evaluation::Exact(v) => {
                    let r = real_part(&mut store.ctx, &v)?;
                    let re = value_expression(store, &r)?;
                    let i = imaginary_part(&mut store.ctx, &v)?;
                    let im = value_expression(store, &i)?;
                    Some(Rect { re, im })
                }
                _ => None,
            },
            Node::Add(args) => {
                let parts: Option<Vec<Rect>> = args.iter().map(|a| get(&done, *a)).collect();
                match parts {
                    Some(parts) => {
                        let res: Vec<ExprId> = parts.iter().map(|x| x.re).collect();
                        let ims: Vec<ExprId> = parts.iter().map(|x| x.im).collect();
                        let re = store.add(&res)?;
                        let im = store.add(&ims)?;
                        Some(Rect { re, im })
                    }
                    None => None,
                }
            }
            Node::Mul(args) => {
                let parts: Option<Vec<Rect>> = args.iter().map(|a| get(&done, *a)).collect();
                match parts {
                    Some(parts) if !parts.is_empty() => {
                        let mut acc = parts[0];
                        for x in &parts[1..] {
                            acc = p.times(store, acc, *x)?;
                        }
                        Some(acc)
                    }
                    _ => None,
                }
            }
            Node::Pow { base, exponent } => rect_pow(store, &p, &done, n, base, exponent)?,
            Node::Apply { func, arg } => match get(&done, arg) {
                None => None,
                Some(u) => match func {
                    Func::Exp => Some(p.exp_of(store, u)?),
                    Func::Log => {
                        // Log(e^v) = Re v + i·(Im v reduced into (−π, π]): structural, so no identity is refined.
                        let v = match store.node(arg).clone() {
                            Node::Apply {
                                func: Func::Exp,
                                arg: inner,
                            } => get(&done, inner),
                            _ => None,
                        };
                        match v {
                            None => log_parts(store, u)?,
                            Some(v) => Some(Rect {
                                re: v.re,
                                im: principal_angle(store, v.im)?,
                            }),
                        }
                    }
                    Func::Sin | Func::Cos | Func::Tan => {
                        if is_zero_id(store, u.im) {
                            let re = store.apply(func, u.re)?;
                            Some(p.real(re))
                        } else {
                            let (cosh, sinh) = p.hyperbolic(store, u.im)?;
                            let sr = store.sin(u.re)?;
                            let s_re = store.mul(&[sr, cosh])?;
                            let cr = store.cos(u.re)?;
                            let s_im = store.mul(&[cr, sinh])?;
                            let s = Rect { re: s_re, im: s_im };
                            let cr = store.cos(u.re)?;
                            let c_re = store.mul(&[cr, cosh])?;
                            let sr = store.sin(u.re)?;
                            let t = store.mul(&[sr, sinh])?;
                            let c_im = store.neg(t)?;
                            let c = Rect { re: c_re, im: c_im };
                            Some(match func {
                                Func::Sin => s,
                                Func::Cos => c,
                                _ => {
                                    let inv = p.inverse(store, c)?;
                                    p.times(store, s, inv)?
                                }
                            })
                        }
                    }
                    Func::Abs => {
                        let re = if is_zero_id(store, u.im) {
                            store.abs(u.re)?
                        } else {
                            let m = modulus2(store, u)?;
                            store.sqrt(m)?
                        };
                        Some(p.real(re))
                    }
                    _ => None,
                },
            },
            _ => None,
        };
        done.insert(n, out);
    }
    match done.get(&id).copied().flatten() {
        Some(r) => {
            let re = expand_constant(store, r.re)?;
            let im = expand_constant(store, r.im)?;
            Ok(Some(Rect { re, im }))
        }
        None => Ok(None),
    }
}

fn rect_pow(
    store: &mut ExpressionStore,
    p: &Parts,
    done: &BTreeMap<ExprId, Option<Rect>>,
    n: ExprId,
    base: ExprId,
    exponent: ExprId,
) -> Res<Option<Rect>> {
    // (B^r)^n = B^(r·n) for an integer n under the principal value ((e^w)ⁿ = e^{n·w}).
    let en = store.number_value(exponent).cloned();
    if let Node::Pow {
        base: inner_base,
        exponent: inner_exponent,
    } = store.node(base).clone()
        && let (Some(r), Some(en)) = (store.number_value(inner_exponent).cloned(), en.clone())
        && en.den.is_one()
    {
        let product = r_multiply(&mut store.ctx, &r, &en)?;
        let e = store.number(product)?;
        let folded = store.pow(inner_base, e)?;
        if (!matches!(store.node(folded), Node::Pow { .. }) || folded != n)
            && let Some(sub) = rect(store, folded)?
        {
            return Ok(Some(sub));
        }
    }
    let Some(b) = done.get(&base).copied().flatten() else {
        return Ok(None);
    };
    if let Some(e) = en {
        if e.den.is_one() {
            return Ok(Some(p.power(store, b, &e.num)?));
        }
        if is_zero_id(store, b.im) {
            let s = sign(store, b.re)?;
            if s > 0 {
                let re = store.pow(b.re, exponent)?;
                return Ok(Some(p.real(re)));
            }
            if s == 0 {
                return Ok(if e.num > BigInt::ZERO {
                    Some(p.real(p.zero))
                } else {
                    None
                });
            }
            let nb = store.neg(b.re)?;
            let m = store.pow(nb, exponent)?;
            let pi = store.constant("pi")?;
            let angle = store.mul(&[exponent, pi])?;
            let c = store.cos(angle)?;
            let re = store.mul(&[m, c])?;
            let s = store.sin(angle)?;
            let im = store.mul(&[m, s])?;
            return Ok(Some(Rect { re, im }));
        }
        let m2 = modulus2(store, b)?;
        if e.num.is_one() && e.den == BigInt::from(2i64) {
            // Principal square root: √((|w| + a)/2) + i·sgn(b)·√((|w| − a)/2).
            let m = store.sqrt(m2)?;
            let sb = sign(store, b.im)?;
            let s = store.add(&[m, b.re])?;
            let s = store.mul(&[p.half, s])?;
            let re = store.sqrt(s)?;
            let k = store.integer(i64::from(sb))?;
            let d = store.sub(m, b.re)?;
            let d = store.mul(&[p.half, d])?;
            let d = store.sqrt(d)?;
            let im = store.mul(&[k, d])?;
            return Ok(Some(Rect { re, im }));
        }
        let Some(l) = log_parts(store, b)? else {
            return Ok(None);
        };
        let he = store.mul(&[p.half, exponent])?;
        let m = store.pow(m2, he)?;
        let angle = store.mul(&[exponent, l.im])?;
        let c = store.cos(angle)?;
        let re = store.mul(&[m, c])?;
        let s = store.sin(angle)?;
        let im = store.mul(&[m, s])?;
        return Ok(Some(Rect { re, im }));
    }
    let u = done.get(&exponent).copied().flatten();
    let l = log_parts(store, b)?;
    match (u, l) {
        (Some(u), Some(l)) => {
            let t = p.times(store, u, l)?;
            Ok(Some(p.exp_of(store, t)?))
        }
        _ => Ok(None),
    }
}

/// The answer of [`complex_is_zero`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZeroTest {
    /// Exactly zero.
    Zero,
    /// Not zero.
    Nonzero,
    /// Undefined.
    Undefined,
    /// A form without parts.
    Unknown,
}

/// Whether a number-only expression is exactly 0: exact evaluation first, then the exact signs of its rectangular
/// parts.
pub fn complex_is_zero(store: &mut ExpressionStore, id: ExprId) -> Res<ZeroTest> {
    match evaluate_exact(store, id, EvaluationDomain::Complex)? {
        Evaluation::Exact(ExactValue::Rational(q)) => {
            return Ok(if q.num.is_zero() {
                ZeroTest::Zero
            } else {
                ZeroTest::Nonzero
            });
        }
        Evaluation::Exact(_) => return Ok(ZeroTest::Nonzero),
        Evaluation::Undefined(_) => return Ok(ZeroTest::Undefined),
        Evaluation::NotExact(..) => {}
    }
    let Some(r) = rect(store, id)? else {
        return Ok(ZeroTest::Unknown);
    };
    let quick = complex_bounds(store, id, START_BITS * 2)?;
    if quick.as_ref().is_some_and(excludes_zero) {
        return Ok(ZeroTest::Nonzero);
    }
    if quick.is_some() && identity_is_zero(store, id)? {
        return Ok(ZeroTest::Zero);
    }
    let zero = sign(store, r.re)? == 0 && sign(store, r.im)? == 0;
    Ok(if zero { ZeroTest::Zero } else { ZeroTest::Nonzero })
}

fn excludes_zero(b: &(Bounds, Bounds)) -> bool {
    let (re, im) = b;
    re.lo.num.is_positive() || re.hi.num.is_negative() || im.lo.num.is_positive() || im.hi.num.is_negative()
}

/// log(exp a) = a on the principal branch: Im a certified inside (−π, π) by an enclosure of a/π.
fn principal_log_exp(store: &mut ExpressionStore, func: Func, arg: ExprId) -> Res<ExprId> {
    if func == Func::Log
        && let Node::Apply {
            func: Func::Exp,
            arg: a,
        } = store.node(arg).clone()
        && store.free_symbols(&[a])?.is_empty()
    {
        let pi = store.constant("pi")?;
        let q = store.div(a, pi)?;
        let b = complex_bounds(store, q, START_BITS * 2)?;
        let one = rational(&mut store.ctx, BigInt::ONE, BigInt::ONE)?;
        if let Some((_, im)) = b {
            let minus = r_negate(&mut store.ctx, &one)?;
            if r_compare(&mut store.ctx, &im.lo, &minus)? == std::cmp::Ordering::Greater
                && r_compare(&mut store.ctx, &im.hi, &one)? == std::cmp::Ordering::Less
            {
                return Ok(a);
            }
        }
    }
    store.apply(func, arg)
}

/// Exact zero test of a defined complex value by field arithmetic in its kernels: every function argument is
/// rebuilt in its rationalized kernel normal form, so the builders' folds apply to what it exposes; then the result
/// is tested as a kernel identity. True is exact; false means only "not shown".
fn identity_is_zero(store: &mut ExpressionStore, id: ExprId) -> Res<bool> {
    let mut nonzero = |s: &mut ExpressionStore, x: ExprId| -> Res<bool> {
        Ok(complex_bounds(s, x, START_BITS * 2)?
            .as_ref()
            .is_some_and(excludes_zero))
    };
    let mut done: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    for n in store.postorder(&[id])? {
        store.ctx.tick(1)?;
        let get = |done: &BTreeMap<ExprId, ExprId>, c: ExprId| done.get(&c).copied().unwrap_or(c);
        let rebuilt = match store.node(n).clone() {
            Node::Add(args) => {
                let a: Vec<ExprId> = args.iter().map(|c| get(&done, *c)).collect();
                store.add(&a)?
            }
            Node::Mul(args) => {
                let a: Vec<ExprId> = args.iter().map(|c| get(&done, *c)).collect();
                store.mul(&a)?
            }
            Node::Pow { base, exponent } => store.pow(get(&done, base), get(&done, exponent))?,
            Node::Apply { func, arg } => {
                let arg = get(&done, arg);
                let normal = if store.number_value(arg).is_some() {
                    arg
                } else {
                    let oracle: &mut Oracle<'_> = &mut nonzero;
                    match kernel_normal_form(store, arg, Some(oracle))? {
                        Some(form) => {
                            let simpler = store.number_value(form).is_some()
                                || store.postorder(&[form])?.len() < store.postorder(&[arg])?.len();
                            if simpler { form } else { arg }
                        }
                        None => arg,
                    }
                };
                principal_log_exp(store, func, normal)?
            }
            _ => n,
        };
        done.insert(n, rebuilt);
    }
    let folded = done.get(&id).copied().unwrap_or(id);
    if store.number_value(folded).is_some_and(|v| v.num.is_zero()) {
        return Ok(true);
    }
    let zero = int(store, 0)?;
    Ok(kernel_identity_holds(store, folded, zero)? == Some(true))
}

/// Certified enclosures of both parts at the given precision (`None` when a part cannot be enclosed).
pub fn complex_bounds(store: &mut ExpressionStore, id: ExprId, bits: u64) -> Res<Option<(Bounds, Bounds)>> {
    let Some(r) = rect(store, id)? else {
        return Ok(None);
    };
    let re = enclose(store, r.re, bits)?;
    let im = enclose(store, r.im, bits)?;
    Ok(match (re, im) {
        (Enclosed::Bounds(re), Enclosed::Bounds(im)) => Some((re, im)),
        _ => None,
    })
}

fn floor_of(r: &Rational) -> BigInt {
    if !r.num.is_negative() {
        &r.num / &r.den
    } else {
        -((-r.num.clone() + &r.den - BigInt::ONE) / &r.den)
    }
}

/// ⌊θ/2π⌋ for a real angle θ, with an exact test of θ − 2πm at the candidate boundary (no division by π).
pub fn floor_turns(store: &mut ExpressionStore, theta: ExprId) -> Res<BigInt> {
    let two = int(store, 2)?;
    let pi = store.constant("pi")?;
    let two_pi = store.mul(&[two, pi])?;
    let m = int(store, -1)?;
    let inv = store.pow(two_pi, m)?;
    let ratio = store.mul(&[theta, inv])?;
    let mut bits = START_BITS;
    loop {
        store.ctx.tick(1)?;
        let Enclosed::Bounds(e) = enclose(store, ratio, bits)? else {
            bits *= 2;
            continue;
        };
        let (a, b) = (floor_of(&e.lo), floor_of(&e.hi));
        if &b - &a > BigInt::ONE {
            bits *= 2;
            continue;
        }
        if a == b && e.lo.num != &a * &e.lo.den {
            return Ok(a);
        }
        let k = store.integer(b.clone())?;
        let shift = store.mul(&[k, two_pi])?;
        let d = store.sub(theta, shift)?;
        let d = expand_constant(store, d)?;
        let s = real_sign(store, d)?;
        return Ok(if s >= 0 { b } else { b - BigInt::ONE });
    }
}

/// The integer m with p = a + m·ω exactly, if any: a candidate from enclosures of (p − a)/ω, confirmed by the exact
/// zero test of p − a − m·ω.
pub fn lattice_index(store: &mut ExpressionStore, p: ExprId, a: ExprId, omega: ExprId) -> Res<Option<BigInt>> {
    let d = store.sub(p, a)?;
    let d = expand_constant(store, d)?;
    let q = quotient(store, d, omega)?;
    let Some(parts) = rect(store, q)? else {
        return Ok(None);
    };
    let mut bits = START_BITS;
    loop {
        store.ctx.tick(1)?;
        let re = enclose(store, parts.re, bits)?;
        let im = enclose(store, parts.im, bits)?;
        if matches!(re, Enclosed::Unknown) || matches!(im, Enclosed::Unknown) {
            bits *= 2;
            continue;
        }
        let (Enclosed::Bounds(re), Enclosed::Bounds(im)) = (re, im) else {
            return Ok(None);
        };
        let (lo, hi) = (floor_of(&re.lo), floor_of(&re.hi));
        let im_zero_possible = !im.lo.num.is_positive() && !im.hi.num.is_negative();
        if !im_zero_possible {
            return Ok(None);
        }
        if &hi - &lo > BigInt::ONE {
            bits *= 2;
            continue;
        }
        // Candidates: the integers in [lo, hi + 1]; each decided exactly.
        let mut candidates: Vec<BigInt> = Vec::new();
        for m in [lo.clone(), &lo + BigInt::ONE, hi.clone(), &hi + BigInt::ONE] {
            if !candidates.contains(&m) && re.lo.num <= &m * &re.lo.den && &m * &re.hi.den <= re.hi.num {
                candidates.push(m);
            }
        }
        if candidates.len() > 1 {
            bits *= 2;
            continue;
        }
        let Some(m) = candidates.pop() else {
            return Ok(None);
        };
        let k = store.integer(m.clone())?;
        let shift = store.mul(&[k, omega])?;
        let rest = store.sub(d, shift)?;
        return Ok(if complex_is_zero(store, rest)? == ZeroTest::Zero {
            Some(m)
        } else {
            None
        });
    }
}
