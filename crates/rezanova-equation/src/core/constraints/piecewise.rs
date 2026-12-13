// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Absolute values by lazy branching (port of `constraints/piecewise.ts`).
//!
//! The outermost |vⱼ| of H change form only where some vⱼ changes sign or stops being defined: at the zeros of vⱼ and
//! of its domain boundaries (even-radical bases, log arguments, denominators, Lambert thresholds). Between consecutive
//! such points every |vⱼ| equals σⱼ·vⱼ for one sign σⱼ (read at one sample), so H equals an abs-free formula H_p
//! there; its zeros inside the piece are zeros of H. A piece where H_p is identically zero is a zero interval. At a
//! critical point H equals the adjacent piece formula, so it is a zero exactly when it is one of that formula's zeros
//! (or H evaluates to 0 there). Branches are created only where an argument changes sign.

use std::collections::{BTreeMap, BTreeSet};

use crate::core::decision::rational_form::Refusal;
use crate::core::execution::{Code, Res};
use crate::core::insertion::InsertionMap;
use crate::core::js_sort::js_sort_by;
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::real_order::{real_compare, real_sign};

use crate::core::generators::inversion::{ZeroInterval, ZeroResult, Zeros};
use crate::core::generators::lattice::replace_subexpressions;
use crate::core::generators::normal_form::depends_on;
use crate::core::periodic::families::{
    PeriodicZeros, common_period, in_families, kernel_periods, lifted, periodic_in, sorted_distinct,
};
use crate::core::periodic::inversion::COMPOSITION;

/// The zero finder used on each piece.
pub type PieceSolver<'a> = dyn FnMut(&mut ExpressionStore, ExprId) -> Res<ZeroResult> + 'a;
/// A sample strictly between two closed forms (an open end is ±∞).
pub type Sampler<'a> = dyn FnMut(&mut ExpressionStore, Option<ExprId>, Option<ExprId>) -> Res<ExprId> + 'a;

/// The zeros of an expression with absolute values.
#[derive(Clone, Debug)]
pub enum Piecewise {
    /// Points, zero intervals and periodic families.
    Zeros {
        /// Points.
        values: Vec<ExprId>,
        /// Zero intervals.
        intervals: Vec<ZeroInterval>,
        /// Periodic families.
        periodic: Vec<PeriodicZeros>,
    },
    /// Not decided here.
    Refused(Refusal),
}

fn outermost_abs(store: &mut ExpressionStore, h: ExprId, x: &str) -> Res<Vec<ExprId>> {
    let mut out = Vec::new();
    let mut stack = vec![h];
    let mut seen = BTreeSet::new();
    while let Some(n) = stack.pop() {
        if seen.contains(&n) || !depends_on(store, n, x)? {
            continue;
        }
        seen.insert(n);
        match store.node(n).clone() {
            Node::Apply { func: Func::Abs, .. } => out.push(n),
            Node::Add(args) | Node::Mul(args) => stack.extend(args),
            Node::Pow { base, exponent } => {
                stack.push(base);
                stack.push(exponent);
            }
            Node::Apply { arg, .. } => stack.push(arg),
            _ => {}
        }
    }
    Ok(out)
}

/// Whether h has an absolute value of x.
pub fn contains_abs(store: &mut ExpressionStore, h: ExprId, x: &str) -> Res<bool> {
    Ok(!outermost_abs(store, h, x)?.is_empty())
}

/// Expressions whose zeros bound the domain of v (where v may start or stop being defined).
fn domain_boundaries(store: &mut ExpressionStore, v: ExprId, x: &str) -> Res<Vec<ExprId>> {
    let mut out = Vec::new();
    for n in store.postorder(&[v])? {
        match store.node(n).clone() {
            Node::Pow { base, exponent } if depends_on(store, base, x)? => {
                if let Some(e) = store.number_value(exponent)
                    && (e.num.is_negative() || (e.den > rezanova_bigint::BigInt::ONE && e.den.is_even()))
                {
                    out.push(base);
                }
            }
            Node::Apply { func, arg } if depends_on(store, arg, x)? => {
                if func == Func::Log {
                    out.push(arg);
                }
                if matches!(func, Func::Lambertw | Func::Lambertwm1) {
                    let m = store.integer(-1)?;
                    let e = store.exp(m)?;
                    out.push(store.add(&[arg, e])?);
                }
                if func == Func::Lambertwm1 {
                    out.push(arg);
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

fn sign_or_undefined(store: &mut ExpressionStore, id: ExprId) -> Res<Option<i8>> {
    match real_sign(store, id) {
        Ok(s) => Ok(Some(s)),
        Err(e) if e.code == Code::InvalidInput => Ok(None),
        Err(e) => Err(e),
    }
}

fn substitute_at(store: &mut ExpressionStore, e: ExprId, x: &str, v: ExprId) -> Res<ExprId> {
    store.substitute(e, &BTreeMap::from([(x.to_string(), v)]))
}

fn has_families(z: &ZeroResult) -> bool {
    matches!(z, ZeroResult::Zeros(z) if !z.periodic.is_empty() || !z.families.is_empty())
}

/// The zeros of h by branching on the signs of its outermost absolute values.
pub fn abs_piecewise(
    store: &mut ExpressionStore,
    h: ExprId,
    x: &str,
    solve: &mut PieceSolver<'_>,
    samples_between: &mut Sampler<'_>,
) -> Res<Piecewise> {
    let abs = outermost_abs(store, h, x)?;
    let args: Vec<ExprId> = abs
        .iter()
        .map(|&a| match store.node(a) {
            Node::Apply { arg, .. } => *arg,
            _ => a,
        })
        .collect();
    let mut critical: InsertionMap<ExprId, ()> = InsertionMap::new();
    let mut arg_zeros: Vec<ZeroResult> = Vec::new();
    let mut boundary_zeros: Vec<ZeroResult> = Vec::new();
    let mut exprs = args.clone();
    for &v in &args {
        exprs.extend(domain_boundaries(store, v, x)?);
    }
    for e in exprs {
        let z = solve(store, e)?;
        if let ZeroResult::Refused(r) = z {
            return Ok(Piecewise::Refused(r));
        }
        let is_arg = arg_zeros.len() < args.len();
        if let ZeroResult::Zeros(zs) = &z {
            for &c in &zs.values {
                critical.insert(c, ());
            }
            for i in &zs.intervals {
                if let Some(lo) = i.lo {
                    critical.insert(lo, ());
                }
                if let Some(hi) = i.hi {
                    critical.insert(hi, ());
                }
            }
        }
        if is_arg {
            arg_zeros.push(z);
        } else {
            boundary_zeros.push(z);
        }
    }
    if arg_zeros.iter().chain(boundary_zeros.iter()).any(has_families) {
        let all: Vec<ZeroResult> = arg_zeros.iter().chain(boundary_zeros.iter()).cloned().collect();
        return abs_piecewise_periodic(store, h, x, &abs, &args, &all, &arg_zeros, solve, samples_between);
    }
    let mut points: Vec<ExprId> = critical.keys().copied().collect();
    js_sort_by(&mut points, |&a, &b| Ok(real_compare(store, a, b)?.cmp(&0)))?;
    let mut values: InsertionMap<ExprId, ()> = InsertionMap::new();
    let mut intervals: Vec<ZeroInterval> = Vec::new();
    let mut raw_zeros: BTreeMap<usize, (BTreeSet<ExprId>, bool)> = BTreeMap::new();
    for i in 0..=points.len() {
        store.ctx.tick(1)?;
        let lo = if i > 0 { Some(points[i - 1]) } else { None };
        let hi = if i < points.len() { Some(points[i]) } else { None };
        let sample = samples_between(store, lo, hi)?;
        // Sign of argument j at a sample (never a critical point): 0 where it vanishes identically (σ·v then keeps
        // v's domain, since 0·v is not folded for non-total v), else certified.
        let mut signs = Vec::with_capacity(args.len());
        for (j, &arg) in args.iter().enumerate() {
            let s = match &arg_zeros[j] {
                ZeroResult::All => Some(0),
                ZeroResult::Zeros(z) => {
                    let mut inside = false;
                    for iv in &z.intervals {
                        let above = match iv.lo {
                            None => true,
                            Some(l) => real_compare(store, sample, l)? > 0,
                        };
                        if above
                            && match iv.hi {
                                None => true,
                                Some(h) => real_compare(store, sample, h)? < 0,
                            }
                        {
                            inside = true;
                            break;
                        }
                    }
                    if inside {
                        Some(0)
                    } else {
                        let e = substitute_at(store, arg, x, sample)?;
                        sign_or_undefined(store, e)?
                    }
                }
                ZeroResult::Refused(_) => unreachable!("refusals return early"),
            };
            signs.push(s);
        }
        if signs.iter().any(|s| s.is_none()) {
            continue; // the expression is undefined on this whole piece
        }
        let mut map = BTreeMap::new();
        for (j, &a) in abs.iter().enumerate() {
            let s = store.integer(signs[j].expect("defined") as i64)?;
            map.insert(a, store.mul(&[s, args[j]])?);
        }
        let piece = replace_subexpressions(store, h, &map)?;
        let z = match solve(store, piece)? {
            ZeroResult::Refused(r) => return Ok(Piecewise::Refused(r)),
            ZeroResult::All => {
                raw_zeros.insert(i, (BTreeSet::new(), true));
                intervals.push(ZeroInterval {
                    lo,
                    hi,
                    lo_closed: false,
                    hi_closed: false,
                });
                continue;
            }
            ZeroResult::Zeros(z) => z,
        };
        raw_zeros.insert(i, (z.values.iter().copied().collect(), false));
        for &c in &z.values {
            if Some(c) == lo || Some(c) == hi {
                continue;
            }
            let above = match lo {
                None => true,
                Some(l) => real_compare(store, c, l)? > 0,
            };
            if above
                && match hi {
                    None => true,
                    Some(h) => real_compare(store, c, h)? < 0,
                }
            {
                values.insert(c, ());
            }
        }
        for iv in &z.intervals {
            // Clip the formula's zero interval to the open piece.
            let clip_lo = match (iv.lo, lo) {
                (None, _) => lo,
                (Some(a), Some(l)) if real_compare(store, a, l)? < 0 => lo,
                (Some(a), _) => Some(a),
            };
            let clip_hi = match (iv.hi, hi) {
                (None, _) => hi,
                (Some(b), Some(h)) if real_compare(store, b, h)? > 0 => hi,
                (Some(b), _) => Some(b),
            };
            if let (Some(a), Some(b)) = (clip_lo, clip_hi)
                && real_compare(store, a, b)? >= 0
            {
                continue;
            }
            intervals.push(ZeroInterval {
                lo: clip_lo,
                hi: clip_hi,
                lo_closed: clip_lo == iv.lo && iv.lo_closed,
                hi_closed: clip_hi == iv.hi && iv.hi_closed,
            });
        }
    }
    // Critical points: zero when an adjacent formula vanishes there, or when H evaluates to 0.
    for (k, &c) in points.iter().enumerate() {
        let near = [raw_zeros.get(&k), raw_zeros.get(&(k + 1))];
        if near.iter().flatten().any(|(set, all)| *all || set.contains(&c)) {
            values.insert(c, ());
            continue;
        }
        let e = substitute_at(store, h, x, c)?;
        if sign_or_undefined(store, e)? == Some(0) {
            values.insert(c, ());
        }
    }
    Ok(Piecewise::Zeros {
        values: values.keys().copied().collect(),
        intervals,
        periodic: Vec::new(),
    })
}

/// Absolute values of a periodic expression: the same branching over one period window [−P/2, P/2] (P a common period
/// of H and of the families of zeros of the arguments), giving zero points and zero intervals per period.
#[allow(clippy::too_many_arguments)]
fn abs_piecewise_periodic(
    store: &mut ExpressionStore,
    h: ExprId,
    x: &str,
    abs: &[ExprId],
    args: &[ExprId],
    all: &[ZeroResult],
    arg_zeros: &[ZeroResult],
    solve: &mut PieceSolver<'_>,
    samples_between: &mut Sampler<'_>,
) -> Res<Piecewise> {
    let refuse = |detail: &str| Ok(Piecewise::Refused(Refusal::new(COMPOSITION, detail)));
    if all.iter().any(|z| {
        matches!(z, ZeroResult::Zeros(z) if !z.families.is_empty() || !z.values.is_empty() || !z.intervals.is_empty())
    }) {
        return refuse("absolute values of arguments with mixed or parametric zero sets");
    }
    let families: Vec<PeriodicZeros> = all
        .iter()
        .flat_map(|z| match z {
            ZeroResult::Zeros(z) => z.periodic.clone(),
            _ => Vec::new(),
        })
        .collect();
    let mut periods = kernel_periods(store, h, x)?;
    periods.extend(families.iter().map(|f| f.period));
    let p = match common_period(store, &periods)? {
        Some(p) if periodic_in(store, h, x, p)? => p,
        _ => return refuse("absolute values of an expression that is not periodic"),
    };
    let two = store.integer(2)?;
    let half = store.div(p, two)?;
    let (lo, hi) = (store.neg(half)?, half);
    let lift = |store: &mut ExpressionStore, f: &PeriodicZeros| -> Res<Vec<ExprId>> {
        let mut residues = f.points.clone();
        for i in &f.intervals {
            residues.push(i.lo.expect("a finite end"));
            residues.push(i.hi.expect("a finite end"));
        }
        let mut out = Vec::new();
        for r in residues {
            out.extend(lifted(store, r, f.period, lo, hi)?);
        }
        Ok(out)
    };
    let mut all_points = vec![lo, hi];
    for f in &families {
        all_points.extend(lift(store, f)?);
    }
    let points = sorted_distinct(store, &all_points)?;
    let mut zero_points: InsertionMap<ExprId, ()> = InsertionMap::new();
    let mut zero_intervals: Vec<ZeroInterval> = Vec::new();
    let mut formulas: BTreeMap<usize, ZeroResult> = BTreeMap::new();
    let mut i = 0;
    while i + 1 < points.len() {
        store.ctx.tick(1)?;
        let (a, b) = (points[i], points[i + 1]);
        let sample = samples_between(store, Some(a), Some(b))?;
        let mut signs = Vec::with_capacity(args.len());
        for (j, &arg) in args.iter().enumerate() {
            signs.push(match &arg_zeros[j] {
                ZeroResult::All => Some(0),
                ZeroResult::Zeros(z) if in_families(store, &z.periodic, sample)? => Some(0),
                _ => {
                    let e = substitute_at(store, arg, x, sample)?;
                    sign_or_undefined(store, e)?
                }
            });
        }
        if signs.iter().any(|s| s.is_none()) {
            i += 1;
            continue;
        }
        let mut map = BTreeMap::new();
        for (j, &n) in abs.iter().enumerate() {
            let s = store.integer(signs[j].expect("defined") as i64)?;
            map.insert(n, store.mul(&[s, args[j]])?);
        }
        let piece = replace_subexpressions(store, h, &map)?;
        let z = solve(store, piece)?;
        if let ZeroResult::Refused(r) = z {
            return Ok(Piecewise::Refused(r));
        }
        formulas.insert(i, z.clone());
        let z = match z {
            ZeroResult::All => {
                zero_intervals.push(ZeroInterval {
                    lo: Some(a),
                    hi: Some(b),
                    lo_closed: false,
                    hi_closed: false,
                });
                i += 1;
                continue;
            }
            ZeroResult::Zeros(z) => z,
            ZeroResult::Refused(_) => unreachable!("returned above"),
        };
        if !z.families.is_empty() || !z.intervals.is_empty() {
            return refuse("a periodic branch with parametric or interval zeros");
        }
        for &c in &z.values {
            if real_compare(store, c, a)? > 0 && real_compare(store, c, b)? < 0 {
                zero_points.insert(c, ());
            }
        }
        for f in &z.periodic {
            for c in lift(store, f)? {
                if real_compare(store, c, a)? > 0 && real_compare(store, c, b)? < 0 {
                    zero_points.insert(c, ());
                }
            }
        }
        i += 1;
    }
    // Window points (the last one repeats the first): zero when an adjacent formula vanishes there, or H does.
    for (k, &c) in points[..points.len() - 1].iter().enumerate() {
        let mut near = Vec::new();
        if k >= 1
            && let Some(z) = formulas.get(&(k - 1))
        {
            near.push(z.clone());
        }
        if let Some(z) = formulas.get(&k) {
            near.push(z.clone());
        }
        let mut vanishes = false;
        for z in &near {
            match z {
                ZeroResult::All => vanishes = true,
                ZeroResult::Zeros(Zeros { values, periodic, .. }) => {
                    if values.contains(&c) || in_families(store, periodic, c)? {
                        vanishes = true;
                    }
                }
                ZeroResult::Refused(_) => {}
            }
            if vanishes {
                break;
            }
        }
        if !vanishes {
            let e = substitute_at(store, h, x, c)?;
            vanishes = sign_or_undefined(store, e)? == Some(0);
        }
        if vanishes {
            zero_points.insert(c, ());
        }
    }
    Ok(Piecewise::Zeros {
        values: Vec::new(),
        intervals: Vec::new(),
        periodic: vec![PeriodicZeros {
            period: p,
            points: zero_points.keys().copied().collect(),
            intervals: zero_intervals,
        }],
    })
}
