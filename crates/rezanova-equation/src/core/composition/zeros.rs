// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact zeros of a real expression in one variable whose kernels the closed forms of slices 1–4 cannot invert
//! together (mixed kernels, the variable inside and outside kernels): the complete zero set, or a refusal (port of
//! `composition/zeros.ts`).
//!
//! Method (`EQUATION-COMPOSITION1`):
//! - the line is cut at the exact domain breakpoints (zeros of denominators, log, radical, abs and arc arguments), so
//!   the expression is continuous and differentiable on every open piece, and its definedness is constant there;
//! - on each piece, a worklist of sub-intervals with exact signs at their ends: a certified range that excludes 0
//!   proves no zero; a derivative range that excludes 0 proves strict monotonicity, so end signs decide, and a sign
//!   change has exactly one zero, accepted only when an exact candidate is confirmed (`real_sign` = 0); otherwise the
//!   sub-interval is split at a simple rational in its middle third (internal only, never part of an answer);
//! - candidates come from structure: zeros of the additive terms and preimages of the special values of each kernel
//!   (sin/cos/tan at multiples of π/12, exp at 0, log at 1, atan/asin/acos at their special values, radicals at 0 and
//!   1, W at 0, e and −1/e);
//! - a trig kernel whose argument is unbounded on a bounded sub-interval (sin(1/x) near 0) oscillates infinitely often
//!   there: refused at once; unbounded tails are cut outward, so an oscillating tail such as eˣ + sin x as x → −∞ is
//!   refused at its first root that is not a closed form.
//!
//! Termination: every step splits a bounded sub-interval by at least a third or moves a tail cut outward; a zero that
//! is not exact and not simple could only exhaust the budget (a typed resource stop), as in gate 6.

use std::cmp::Ordering;
use std::collections::{BTreeMap, VecDeque};

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_add, r_compare, r_divide, r_multiply, r_subtract, rational};
use crate::core::decision::rational_form::{Refusal, owners};
use crate::core::execution::{Code, Ctx, EqError, Res};
use crate::core::insertion::InsertionMap;
use crate::core::numeric::isolated::isolate_zero;
use crate::core::representation::enclosure::{Bounds, Enclosed, enclose, pi_bounds};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::real_order::{START_BITS, real_compare, real_sign};

use super::derivative::derivative;
use super::limits::{End as LimitEnd, Lim, limit};
use super::range::{XRange, excludes_zero, range_of};
use crate::core::generators::inversion::ZeroResult;
use crate::core::generators::lattice::CERTIFIED_NUMERICS;
use crate::core::generators::samples::simplest_between;
use crate::core::periodic::families::sorted_distinct;
use crate::core::periodic::inversion::TRIG;

/// The zero finder of the closed forms.
pub type ZeroFinder<'a> = dyn FnMut(&mut ExpressionStore, ExprId) -> Res<ZeroResult> + 'a;

/// Constant bounds on the variable from range rows (EQUATION-CERTIFIED-NUMERICS1): the search stays inside.
#[derive(Clone, Copy, Debug, Default)]
pub struct SearchBox {
    /// Lower bound.
    pub lo: Option<ExprId>,
    /// Upper bound.
    pub hi: Option<ExprId>,
}

enum Thrown {
    Refused(Refusal),
    Err(EqError),
}

impl From<EqError> for Thrown {
    fn from(e: EqError) -> Thrown {
        Thrown::Err(e)
    }
}

type Z<T> = Result<T, Thrown>;

fn refuse<T>(detail: &str) -> Z<T> {
    Err(Thrown::Refused(Refusal::new(CERTIFIED_NUMERICS, detail)))
}

#[derive(Clone, Copy, Debug)]
enum End {
    Inf(i8),
    Pt { id: ExprId, sign: Option<i8> },
}

impl End {
    fn is_inf(&self) -> bool {
        matches!(self, End::Inf(_))
    }
}

/// Sign of a number-only expression, or None where it is not defined.
fn sign_of(store: &mut ExpressionStore, id: ExprId) -> Res<Option<i8>> {
    match real_sign(store, id) {
        Ok(s) => Ok(Some(s)),
        Err(e) if e.code == Code::InvalidInput => Ok(None),
        Err(e) => Err(e),
    }
}

fn bounds_of(store: &mut ExpressionStore, id: ExprId) -> Z<Bounds> {
    let mut bits = START_BITS;
    loop {
        store.ctx.tick(1)?;
        match enclose(store, id, bits)? {
            Enclosed::Bounds(b) => return Ok(b),
            Enclosed::Unknown => {}
            _ => return refuse("a cut point that cannot be enclosed"),
        }
        bits = bits.saturating_mul(2);
    }
}

fn finite_values(z: ZeroResult, label: &str) -> Z<Vec<ExprId>> {
    match z {
        ZeroResult::Refused(r) => Err(Thrown::Refused(r)),
        ZeroResult::All => refuse(&format!("{label} vanishing identically")),
        ZeroResult::Zeros(z) => {
            if !z.intervals.is_empty() || !z.periodic.is_empty() || !z.families.is_empty() {
                return refuse(&format!("infinitely many {label}s"));
            }
            Ok(z.values)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KernelFn {
    Func(Func),
    Radical,
}

fn special_values(store: &mut ExpressionStore, k: KernelFn) -> Res<Vec<ExprId>> {
    let q = |store: &mut ExpressionStore, n: i64, d: i64| store.fraction(n, d);
    let s = |store: &mut ExpressionStore, k: i64| {
        let n = store.integer(k)?;
        store.sqrt(n)
    };
    let div_neg = |store: &mut ExpressionStore, k: i64, d: i64| -> Res<(ExprId, ExprId)> {
        let r = s(store, k)?;
        let dd = store.integer(d)?;
        let a = store.div(r, dd)?;
        let r = s(store, k)?;
        let dd = store.integer(d)?;
        let b = store.div(r, dd)?;
        Ok((a, store.neg(b)?))
    };
    Ok(match k {
        KernelFn::Func(Func::Exp) => vec![q(store, 0, 1)?],
        KernelFn::Func(Func::Log) => vec![q(store, 1, 1)?],
        KernelFn::Func(Func::Atan) => {
            let mut out = vec![q(store, 0, 1)?, q(store, 1, 1)?, q(store, -1, 1)?, s(store, 3)?];
            let r = s(store, 3)?;
            out.push(store.neg(r)?);
            let (a, b) = div_neg(store, 3, 3)?;
            out.extend([a, b]);
            out
        }
        KernelFn::Func(Func::Asin | Func::Acos) => {
            let mut out = vec![
                q(store, 0, 1)?,
                q(store, 1, 2)?,
                q(store, -1, 2)?,
                q(store, 1, 1)?,
                q(store, -1, 1)?,
            ];
            let (a, b) = div_neg(store, 2, 2)?;
            out.extend([a, b]);
            let (a, b) = div_neg(store, 3, 2)?;
            out.extend([a, b]);
            out
        }
        KernelFn::Func(Func::Abs) => vec![q(store, 0, 1)?],
        KernelFn::Func(Func::Lambertw | Func::Lambertwm1) => {
            let z = q(store, 0, 1)?;
            let one = store.integer(1)?;
            let e = store.exp(one)?;
            let m = store.integer(-1)?;
            let ei = store.exp(m)?;
            vec![z, e, store.neg(ei)?]
        }
        KernelFn::Radical => vec![q(store, 0, 1)?, q(store, 1, 1)?],
        KernelFn::Func(_) => Vec::new(),
    })
}

fn floor(r: &Rational) -> BigInt {
    if !r.num.is_negative() {
        &r.num / &r.den
    } else {
        -((&(-&r.num) + &r.den - BigInt::ONE) / &r.den)
    }
}

fn int(ctx: &mut Ctx, n: i64) -> Res<Rational> {
    rational(ctx, BigInt::from(n), BigInt::ONE)
}

fn abs_r(ctx: &mut Ctx, r: &Rational) -> Res<Rational> {
    if r.num.is_negative() {
        rational(ctx, -r.num.clone(), r.den.clone())
    } else {
        Ok(r.clone())
    }
}

/// The complete zero set of f in x, or a refusal (a `specific` one is more precise than the caller's own).
pub fn range_zeros(
    store: &mut ExpressionStore,
    f: ExprId,
    x: &str,
    zeros: &mut ZeroFinder<'_>,
    search: &SearchBox,
) -> Res<Result<Vec<ExprId>, Refusal>> {
    match range_zeros_inner(store, f, x, zeros, search) {
        Ok(v) => Ok(Ok(v)),
        Err(Thrown::Refused(r)) => Ok(Err(r)),
        Err(Thrown::Err(e)) => Err(e),
    }
}

struct Run<'s> {
    f: ExprId,
    x: &'s str,
    search: SearchBox,
    kernels: Vec<(KernelFn, ExprId)>,
    found: InsertionMap<ExprId, ()>,
    structural: Option<Vec<ExprId>>,
    limits: BTreeMap<i8, bool>,
}

impl Run<'_> {
    fn depends(&self, store: &mut ExpressionStore, id: ExprId) -> Res<bool> {
        Ok(store.free_symbols(&[id])?.iter().any(|s| s == self.x))
    }

    fn at(&self, store: &mut ExpressionStore, id: ExprId, p: ExprId) -> Res<ExprId> {
        store.substitute(id, &BTreeMap::from([(self.x.to_string(), p)]))
    }

    fn outside(&self, store: &mut ExpressionStore, lo: &End, hi: &End) -> Res<bool> {
        if let Some(sh) = self.search.hi {
            let out = match lo {
                End::Inf(side) => *side > 0,
                End::Pt { id, .. } => real_compare(store, *id, sh)? >= 0,
            };
            if out {
                return Ok(true);
            }
        }
        if let Some(sl) = self.search.lo {
            return Ok(match hi {
                End::Inf(side) => *side < 0,
                End::Pt { id, .. } => real_compare(store, *id, sl)? <= 0,
            });
        }
        Ok(false)
    }

    fn inside(&self, store: &mut ExpressionStore, c: ExprId, lo: &End, hi: &End) -> Res<bool> {
        if let End::Pt { id, .. } = lo
            && real_compare(store, *id, c)? >= 0
        {
            return Ok(false);
        }
        if let End::Pt { id, .. } = hi {
            return Ok(real_compare(store, c, *id)? < 0);
        }
        Ok(true)
    }

    fn point(&mut self, store: &mut ExpressionStore, r: Rational) -> Res<End> {
        let id = store.number(r)?;
        let e = self.at(store, self.f, id)?;
        let s = sign_of(store, e)?;
        if s == Some(0) {
            self.found.insert(id, ());
        }
        Ok(End::Pt { id, sign: s })
    }

    fn box_of(&self, store: &mut ExpressionStore, lo: &End, hi: &End) -> Z<XRange> {
        let (l, lo_open) = match lo {
            End::Inf(_) => (None, true),
            End::Pt { id, .. } => match store.number_value(*id).cloned() {
                Some(v) => (Some(v), true),
                None => (Some(bounds_of(store, *id)?.lo), false),
            },
        };
        let (h, hi_open) = match hi {
            End::Inf(_) => (None, true),
            End::Pt { id, .. } => match store.number_value(*id).cloned() {
                Some(v) => (Some(v), true),
                None => (Some(bounds_of(store, *id)?.hi), false),
            },
        };
        Ok(XRange {
            lo: l,
            hi: h,
            lo_open,
            hi_open,
        })
    }

    fn middle(&self, store: &mut ExpressionStore, lo: &End, hi: &End) -> Z<Rational> {
        if lo.is_inf() || hi.is_inf() {
            let base = match (lo, hi) {
                (End::Pt { id, .. }, _) => bounds_of(store, *id)?.hi,
                (_, End::Pt { id, .. }) => bounds_of(store, *id)?.lo,
                _ => int(&mut store.ctx, 0)?,
            };
            let ctx = &mut store.ctx;
            let a = abs_r(ctx, &base)?;
            let one = int(ctx, 1)?;
            let w = if r_compare(ctx, &a, &one)? == Ordering::Greater {
                abs_r(ctx, &base)?
            } else {
                int(ctx, 1)?
            };
            let t = match (lo, hi) {
                (End::Inf(_), End::Inf(_)) => int(ctx, 0)?,
                (End::Pt { .. }, _) => r_add(ctx, &base, &w)?,
                _ => r_subtract(ctx, &base, &w)?,
            };
            let h = rational(ctx, BigInt::ONE, BigInt::from(2))?;
            let a = r_subtract(ctx, &t, &h)?;
            let h = rational(ctx, BigInt::ONE, BigInt::from(2))?;
            let b = r_add(ctx, &t, &h)?;
            return Ok(simplest_between(ctx, &a, Some(&b))?);
        }
        let (End::Pt { id: lid, .. }, End::Pt { id: hid, .. }) = (lo, hi) else {
            unreachable!("both finite")
        };
        let a = bounds_of(store, *lid)?.hi;
        let b = bounds_of(store, *hid)?.lo;
        let ctx = &mut store.ctx;
        let d = r_subtract(ctx, &b, &a)?;
        let three = int(ctx, 3)?;
        let third = r_divide(ctx, &d, &three)?;
        let p = r_add(ctx, &a, &third)?;
        let q = r_subtract(ctx, &b, &third)?;
        Ok(simplest_between(ctx, &p, Some(&q))?)
    }

    fn candidates(
        &mut self,
        store: &mut ExpressionStore,
        zeros: &mut ZeroFinder<'_>,
        lo: &End,
        hi: &End,
        b: &XRange,
    ) -> Z<Vec<ExprId>> {
        if self.structural.is_none() {
            let mut structural = Vec::new();
            // Additive terms of f, through a constant factor (never f itself: that is the problem being solved).
            let mut core = self.f;
            if let Node::Mul(args) = store.node(self.f).clone() {
                let mut dep = Vec::new();
                for a in args {
                    if self.depends(store, a)? {
                        dep.push(a);
                    }
                }
                if dep.len() == 1 {
                    core = dep[0];
                }
            }
            if let Node::Add(args) = store.node(core).clone() {
                for t in args {
                    if self.depends(store, t)?
                        && t != self.f
                        && let ZeroResult::Zeros(z) = zeros(store, t)?
                    {
                        structural.extend(z.values);
                    }
                }
            }
            for (k, u) in self.kernels.clone() {
                for s in special_values(store, k)? {
                    let d = store.sub(u, s)?;
                    if let ZeroResult::Zeros(z) = zeros(store, d)? {
                        structural.extend(z.values);
                    }
                }
            }
            self.structural = Some(structural);
        }
        let mut list = self.structural.clone().expect("built");
        for (k, u) in self.kernels.clone() {
            if !matches!(k, KernelFn::Func(f) if TRIG.contains(&f)) {
                continue;
            }
            let r = range_of(store, u, self.x, b, 64)?;
            let (Some(rlo), Some(rhi)) = (&r.lo, &r.hi) else {
                continue;
            };
            // Multiples of π/12 inside the argument range.
            let ctx = &mut store.ctx;
            let pi = pi_bounds(ctx, 64)?;
            let twelve = int(ctx, 12)?;
            let mut ratios = Vec::new();
            for v in [rlo, rhi] {
                let m = r_multiply(ctx, v, &twelve)?;
                ratios.push(r_divide(ctx, &m, &pi.lo)?);
                let m = r_multiply(ctx, v, &twelve)?;
                ratios.push(r_divide(ctx, &m, &pi.hi)?);
            }
            let floors: Vec<BigInt> = ratios.iter().map(floor).collect();
            let from = floors.iter().min().expect("four").clone() - BigInt::ONE;
            let to = floors.iter().max().expect("four").clone() + BigInt::ONE;
            let count = (&to - &from + BigInt::ONE).to_u64().unwrap_or(u64::MAX);
            ctx.allocate(count)?;
            let mut m = from;
            while m <= to {
                let fr = store.fraction(m.clone(), 12)?;
                let pi = store.constant("pi")?;
                let p = store.mul(&[fr, pi])?;
                let d = store.sub(u, p)?;
                if let ZeroResult::Zeros(z) = zeros(store, d)? {
                    list.extend(z.values);
                }
                m = &m + &BigInt::ONE;
            }
        }
        let mut out = Vec::new();
        for c in list {
            if self.inside(store, c, lo, hi)? {
                out.push(c);
            }
        }
        Ok(out)
    }

    fn settles(&mut self, store: &mut ExpressionStore, side: i8) -> Res<bool> {
        if let Some(&s) = self.limits.get(&side) {
            return Ok(s);
        }
        // Oscillation needs a sin/cos whose argument is unbounded toward that side (the only periodic kernels here).
        // A far tail whose range excludes 0 holds no root, so roots cannot repeat forever toward that side.
        let far = |ctx: &mut Ctx, r: i64| -> Res<XRange> {
            Ok(if side < 0 {
                XRange {
                    lo: None,
                    hi: Some(int(ctx, -r)?),
                    lo_open: true,
                    hi_open: false,
                }
            } else {
                XRange {
                    lo: Some(int(ctx, r)?),
                    hi: None,
                    lo_open: false,
                    hi_open: true,
                }
            })
        };
        let mut oscillating = false;
        for (k, u) in self.kernels.clone() {
            if !matches!(k, KernelFn::Func(f) if TRIG.contains(&f)) {
                continue;
            }
            let b = far(&mut store.ctx, 1000)?;
            let r = range_of(store, u, self.x, &b, 64)?;
            if r.lo.is_none() || r.hi.is_none() {
                oscillating = true;
                break;
            }
        }
        let mut settles = !oscillating;
        if !settles {
            for r in [1000i64, 1_000_000] {
                let b = far(&mut store.ctx, r)?;
                if excludes_zero(&range_of(store, self.f, self.x, &b, 64)?) {
                    settles = true;
                    break;
                }
            }
        }
        if !settles {
            let sample = store.integer(side as i64 * 1000)?;
            settles = limit(store, self.f, self.x, LimitEnd::Inf(side), sample)?.is_some();
        }
        self.limits.insert(side, settles);
        Ok(settles)
    }
}

fn skip_monotone(dir: i8, sl: Option<i8>, sh: Option<i8>) -> bool {
    (dir > 0 && (sl.is_some_and(|s| s >= 0) || sh.is_some_and(|s| s <= 0)))
        || (dir < 0 && (sl.is_some_and(|s| s <= 0) || sh.is_some_and(|s| s >= 0)))
}

fn range_zeros_inner(
    store: &mut ExpressionStore,
    f: ExprId,
    x: &str,
    zeros: &mut ZeroFinder<'_>,
    search: &SearchBox,
) -> Z<Vec<ExprId>> {
    if store.free_symbols(&[f])?.iter().any(|s| s != x) {
        return Err(Thrown::Refused(Refusal::new(
            owners::PARAMETERS,
            "symbols besides the variable",
        )));
    }
    let mut run = Run {
        f,
        x,
        search: *search,
        kernels: Vec::new(),
        found: InsertionMap::new(),
        structural: None,
        limits: BTreeMap::new(),
    };
    // Domain breakpoints and kernels.
    let mut cuts: Vec<ExprId> = Vec::new();
    for n in store.postorder(&[f])? {
        if !run.depends(store, n)? {
            continue;
        }
        match store.node(n).clone() {
            Node::Pow { base, exponent } => {
                let Some(e) = store.number_value(exponent).cloned() else {
                    return refuse("a power with a variable exponent");
                };
                if e.num.is_negative() || e.den > BigInt::ONE {
                    let z = zeros(store, base)?;
                    cuts.extend(finite_values(z, "domain breakpoint")?);
                }
                if e.den > BigInt::ONE {
                    run.kernels.push((KernelFn::Radical, base));
                }
            }
            Node::Apply { func, arg: u } => {
                run.kernels.push((KernelFn::Func(func), u));
                match func {
                    Func::Tan => return refuse("tan inside a mixed expression"),
                    Func::Log | Func::Abs => {
                        let z = zeros(store, u)?;
                        cuts.extend(finite_values(z, "domain breakpoint")?);
                    }
                    Func::Asin | Func::Acos => {
                        let one = store.integer(1)?;
                        let d = store.sub(u, one)?;
                        let z = zeros(store, d)?;
                        let a = finite_values(z, "domain breakpoint")?;
                        let one = store.integer(1)?;
                        let s = store.add(&[u, one])?;
                        let z = zeros(store, s)?;
                        let b = finite_values(z, "domain breakpoint")?;
                        cuts.extend(a);
                        cuts.extend(b);
                    }
                    Func::Lambertw | Func::Lambertwm1 => {
                        let m = store.integer(-1)?;
                        let e = store.exp(m)?;
                        let s = store.add(&[u, e])?;
                        let z = zeros(store, s)?;
                        cuts.extend(finite_values(z, "domain breakpoint")?);
                        if func == Func::Lambertwm1 {
                            let z = zeros(store, u)?;
                            cuts.extend(finite_values(z, "domain breakpoint")?);
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    let df = derivative(store, f, x)?;
    // Range rows bound the search: their constants are breakpoints, and pieces outside them are skipped.
    let mut all = cuts.clone();
    all.extend(search.lo);
    all.extend(search.hi);
    let breakpoints = sorted_distinct(store, &all)?;
    let mut ends = Vec::with_capacity(breakpoints.len());
    for p in breakpoints {
        let e = run.at(store, f, p)?;
        ends.push(End::Pt {
            id: p,
            sign: sign_of(store, e)?,
        });
    }
    for e in &ends {
        if let End::Pt { id, sign: Some(0) } = e {
            run.found.insert(*id, ());
        }
    }
    // Pieces between breakpoints (open), each analysed only where the expression is defined.
    let mut bounds = vec![End::Inf(-1)];
    bounds.extend(ends);
    bounds.push(End::Inf(1));
    // Bounded sub-intervals are processed before tails (tails sit at the bottom of the stack), so a tail is cut
    // outward only when everything bounded is decided. Each piece remembers the tail it was cut from (−1, +1), or 0.
    let mut work: VecDeque<(End, End, i8)> = VecDeque::new();
    let push = |store: &mut ExpressionStore,
                run: &Run<'_>,
                work: &mut VecDeque<(End, End, i8)>,
                lo: End,
                hi: End,
                from: i8|
     -> Res<()> {
        if run.outside(store, &lo, &hi)? {
            return Ok(());
        }
        let tail = if lo.is_inf() {
            -1
        } else if hi.is_inf() {
            1
        } else {
            from
        };
        if lo.is_inf() || hi.is_inf() {
            work.push_front((lo, hi, tail));
        } else {
            work.push_back((lo, hi, tail));
        }
        Ok(())
    };
    for i in 0..bounds.len() - 1 {
        let (lo, hi) = (bounds[i], bounds[i + 1]);
        if run.outside(store, &lo, &hi)? {
            continue;
        }
        let mid = run.middle(store, &lo, &hi)?;
        let m = run.point(store, mid)?;
        if let End::Pt { sign: None, .. } = m {
            continue; // undefined on the whole piece
        }
        // Not identically zero on the piece (then its zeros are isolated): a second sample when the first is a zero.
        if let End::Pt { sign: Some(0), .. } = m {
            let mid = run.middle(store, &lo, &m)?;
            if let End::Pt { sign: Some(0), .. } = run.point(store, mid)? {
                return refuse("an expression that may vanish on an interval");
            }
        }
        push(store, &run, &mut work, lo, m, 0)?;
        push(store, &run, &mut work, m, hi, 0)?;
    }
    while let Some((lo, hi, from)) = work.pop_back() {
        store.ctx.tick(1)?;
        let b = run.box_of(store, &lo, &hi)?;
        let r = range_of(store, f, x, &b, 64)?;
        if excludes_zero(&r) {
            continue;
        }
        // A trig kernel whose argument is unbounded on a bounded sub-interval oscillates infinitely often there.
        if !lo.is_inf() && !hi.is_inf() {
            for (k, u) in run.kernels.clone() {
                if !matches!(k, KernelFn::Func(f) if TRIG.contains(&f)) {
                    continue;
                }
                let ur = range_of(store, u, x, &b, 64)?;
                if ur.lo.is_none() || ur.hi.is_none() {
                    return refuse("a trig kernel oscillating infinitely often near a point");
                }
            }
        }
        // Monotone sub-intervals. On an open piece the expression is real-analytic and not identically zero (checked
        // per piece), so its zeros are isolated: a derivative range ≥ 0 (or ≤ 0) already makes it strictly monotone
        // there, and f lies strictly between its end values (or limits).
        let d = match df {
            Some(df) => Some(range_of(store, df, x, &b, 64)?),
            None => None,
        };
        let dir: i8 = match &d {
            None => 0,
            Some(d) if d.lo.as_ref().is_some_and(|l| !l.num.is_negative()) => 1,
            Some(d) if d.hi.as_ref().is_some_and(|h| !h.num.is_positive()) => -1,
            _ => 0,
        };
        if dir != 0 && lo.is_inf() != hi.is_inf() {
            // A tail: the limit at infinity plays the part of the missing end value.
            let fin_sign = match (lo, hi) {
                (End::Pt { sign, .. }, _) | (_, End::Pt { sign, .. }) => sign,
                _ => None,
            };
            let mid = run.middle(store, &lo, &hi)?;
            let sample = store.number(mid)?;
            let side = if lo.is_inf() { -1 } else { 1 };
            let lim = limit(store, f, x, LimitEnd::Inf(side), sample)?;
            let lim_sign = match lim {
                None => None,
                Some(Lim::Inf(s)) => Some(s),
                Some(Lim::V(v)) => Some(real_sign(store, v)?),
            };
            let sl = if lo.is_inf() { lim_sign } else { fin_sign };
            let sh = if hi.is_inf() { lim_sign } else { fin_sign };
            if skip_monotone(dir, sl, sh) {
                continue;
            }
        }
        if dir != 0
            && let (End::Pt { id: lid, sign: sl }, End::Pt { id: hid, sign: sh }) = (lo, hi)
        {
            if skip_monotone(dir, sl, sh) {
                continue;
            }
            if let (Some(sl), Some(_)) = (sl, sh) {
                // Opposite signs: exactly one zero inside. An exact candidate wins; otherwise the zero is kept as a
                // certified isolated zero (EQUATION-CERTIFIED-NUMERICS1) on rational ends inside the sub-interval.
                let mut root = None;
                for c in run.candidates(store, zeros, &lo, &hi, &b)? {
                    let e = run.at(store, f, c)?;
                    if sign_of(store, e)? == Some(0) {
                        root = Some(c);
                        break;
                    }
                }
                let root = match root {
                    Some(r) => r,
                    None => {
                        if from != 0 && !run.settles(store, from)? {
                            let mut r = Refusal::new(
                                CERTIFIED_NUMERICS,
                                if from < 0 {
                                    "infinitely many roots without a closed form as x → −∞; add a range row such as −10 ≤ x ≤ 0"
                                } else {
                                    "infinitely many roots without a closed form as x → +∞; add a range row such as 0 ≤ x ≤ 10"
                                },
                            );
                            r.specific = true;
                            return Err(Thrown::Refused(r));
                        }
                        isolate_zero(store, f, x, lid, hid, sl)?
                    }
                };
                run.found.insert(root, ());
                continue;
            }
        }
        let mid = run.middle(store, &lo, &hi)?;
        let m = run.point(store, mid)?;
        // Exact zeros at both ends and in the middle: the expression may vanish on an interval (not decided here).
        if let (End::Pt { sign: Some(0), .. }, End::Pt { sign: Some(0), .. }, End::Pt { sign: Some(0), .. }) =
            (lo, hi, m)
        {
            return refuse("an expression that may vanish on an interval");
        }
        push(store, &run, &mut work, lo, m, from)?;
        push(store, &run, &mut work, m, hi, from)?;
    }
    let found: Vec<ExprId> = run.found.keys().copied().collect();
    Ok(sorted_distinct(store, &found)?)
}
