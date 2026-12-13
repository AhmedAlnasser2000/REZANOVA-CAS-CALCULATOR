// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Certified solutions of square systems (port of `core/numeric/systems.ts`, W0C-1 PORT4): n equations in n
//! unknowns with no exact route, solved by branch and prune over a bounded search box.
//!
//! The search box comes from range rows (constant bounds on single unknowns), then HC4 contraction over the rest of
//! the space bounds what it can (eˣ + sin y = 1 forces x ≤ ln 2); unknowns still unbounded are refused by name, with
//! the range row that would fix it. Each box is then
//! 1. dropped when some kernel is undefined throughout it, or some equation's certified range (natural ∩
//!    mean-value) excludes 0;
//! 2. contracted by HC4 (an empty result proves no solution);
//! 3. tested by Krawczyk: none proves no solution, unique proves exactly one (the box becomes a root box);
//! 4. otherwise searched by floating-point Newton from its centre (within the search box): a converged guess
//!    becomes a root box by ε-inflation and the exact Krawczyk test (a simple rational point that satisfies every
//!    equation exactly is kept exact), the box grown while the test still holds;
//! 5. otherwise split across its widest side at a point slightly off the middle.
//!
//! Boxes inside a root box are covered. Every box is either excluded or covered when the work list empties, so the
//! roots found are all the solutions in the search box (the verifier re-proves this independently). A box that
//! shrinks to 2^−40 of its scale without being decided holds a tangent (singular) solution, which the Krawczyk test
//! can never prove: refused honestly (user decision 2026-10-07). No other limit applies; the budget is the only stop.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_abs, r_add, r_compare, r_multiply, r_subtract, rational};
use crate::core::composition::range::{XRange, excludes_zero, whole};
use crate::core::decision::rational_form::Refusal;
use crate::core::execution::{EqError, Res};
use crate::core::generators::samples::simplest_between;
use crate::core::numeric::contract::{BoxMap, contract_system, mean_value_range};
use crate::core::numeric::floats::newton_guess;
use crate::core::numeric::interval::{Iv, from_double, from_range, iv_hull, iv_intersect, iv_mid, to_double};
use crate::core::numeric::isolated::range_bound;
use crate::core::numeric::krawczyk::{
    KrawczykResult, SquareSystem, bits_for, box_map, defined_on, krawczyk, square_system,
};
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, ExactValue, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore, Node, PointBound};
use crate::core::representation::real_order::real_sign;
use crate::core::representation::relation::{Op, Relation};

const OWNER: &str = "EQUATION-CERTIFIED-NUMERICS1";

/// A refusal raised inside the search, or an error of the core.
pub(crate) enum Stop {
    /// TypeScript's `Stop`: the answer is refused with this reason.
    Refused(Refusal),
    /// A typed failure (a budget stop, a failed check).
    Err(EqError),
}

impl From<EqError> for Stop {
    fn from(e: EqError) -> Stop {
        Stop::Err(e)
    }
}

fn stop<T>(detail: impl Into<String>) -> Result<T, Stop> {
    let mut r = Refusal::new(OWNER, detail);
    r.specific = true;
    Err(Stop::Refused(r))
}

/// A range row's bound on one unknown: the constant and whether the inequality is strict.
#[derive(Clone, Debug)]
pub struct SearchBound {
    /// The bound.
    pub at: ExprId,
    /// Whether the inequality is strict.
    pub strict: bool,
}

/// The range rows' bounds on one unknown.
#[derive(Clone, Debug, Default)]
pub struct SearchRange {
    /// The lower bound.
    pub lo: Option<SearchBound>,
    /// The upper bound.
    pub hi: Option<SearchBound>,
}

/// The certified solutions, or a refusal.
#[derive(Clone, Debug)]
pub enum SystemRoots {
    /// The solutions, one tuple per point.
    Points(Vec<Vec<ExprId>>),
    /// Refused.
    Refused(Refusal),
}

#[derive(Clone, Debug)]
struct Root {
    bx: Vec<Iv>,
    exact: Option<Vec<Rational>>,
}

fn int(store: &mut ExpressionStore, n: i64) -> Res<Rational> {
    rational(&mut store.ctx, BigInt::from(n), BigInt::ONE)
}

fn pow2_inverse(store: &mut ExpressionStore, k: u64) -> Res<Rational> {
    rational(&mut store.ctx, BigInt::ONE, BigInt::ONE.shl(k))
}

/// The closed rational range enclosing a range row's bounds, open where there is none (`initialRange`).
pub fn initial_range(store: &mut ExpressionStore, r: Option<&SearchRange>) -> Res<XRange> {
    let Some(r) = r else {
        return Ok(whole());
    };
    let lo = match &r.lo {
        Some(b) => Some(enclose(store, b.at, 64)?),
        None => None,
    };
    let hi = match &r.hi {
        Some(b) => Some(enclose(store, b.at, 64)?),
        None => None,
    };
    let lo = match lo {
        Some(Enclosed::Bounds(e)) => Some(e.lo),
        _ => None,
    };
    let hi = match hi {
        Some(Enclosed::Bounds(e)) => Some(e.hi),
        _ => None,
    };
    Ok(XRange {
        lo_open: lo.is_none(),
        hi_open: hi.is_none(),
        lo,
        hi,
    })
}

/// Whether two boxes meet (`overlaps`).
pub fn overlaps(store: &mut ExpressionStore, a: &[Iv], b: &[Iv]) -> Res<bool> {
    for (i, x) in a.iter().enumerate() {
        if iv_intersect(&mut store.ctx, x, &b[i])?.is_none() {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether `a` lies inside `b` (`inside`).
pub fn inside(store: &mut ExpressionStore, a: &[Iv], b: &[Iv]) -> Res<bool> {
    for (i, x) in a.iter().enumerate() {
        if r_compare(&mut store.ctx, &b[i].lo, &x.lo)? == Ordering::Greater
            || r_compare(&mut store.ctx, &x.hi, &b[i].hi)? == Ordering::Greater
        {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether some equation's certified range on the box excludes 0 (`excluded`).
pub fn excluded(store: &mut ExpressionStore, sys: &SquareSystem, x: &[Iv], bits: u64) -> Res<bool> {
    let map = box_map(&sys.vars, x);
    for (i, &f) in sys.fs.iter().enumerate() {
        if excludes_zero(&mean_value_range(store, f, &sys.jacobian[i], &sys.vars, &map, bits)?) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The box with centre c and half-width r in every coordinate, r relative to 1 + |cᵢ| (`around`).
pub fn around(store: &mut ExpressionStore, c: &[Rational], r: &Rational) -> Res<Vec<Iv>> {
    let mut out = Vec::with_capacity(c.len());
    for x in c {
        let one = int(store, 1)?;
        let ctx = &mut store.ctx;
        let ax = r_abs(ctx, x)?;
        let s = r_add(ctx, &one, &ax)?;
        let w = r_multiply(ctx, r, &s)?;
        let lo = r_subtract(ctx, x, &w)?;
        out.push(Iv {
            lo,
            hi: r_add(ctx, x, &w)?,
        });
    }
    Ok(out)
}

fn is_unique(store: &mut ExpressionStore, sys: &SquareSystem, b: &[Iv]) -> Res<bool> {
    let bits = bits_for(b);
    Ok(matches!(krawczyk(store, sys, b, bits)?, KrawczykResult::Unique(_)))
}

/// A root box around a converged guess: exact when a simple rational point solves the system exactly
/// (`rootAround`).
fn root_around(
    store: &mut ExpressionStore,
    sys: &SquareSystem,
    guess: &[f64],
    limit: &Rational,
) -> Result<Option<Root>, Stop> {
    let mut q = Vec::with_capacity(guess.len());
    for &v in guess {
        q.push(from_double(&mut store.ctx, v)?);
    }
    // A simple rational point near the guess that satisfies every equation exactly is an exact solution.
    let delta = pow2_inverse(store, 30)?;
    let mut simple = Vec::with_capacity(q.len());
    for x in &q {
        let one = int(store, 1)?;
        let ctx = &mut store.ctx;
        let ax = r_abs(ctx, x)?;
        let s = r_add(ctx, &one, &ax)?;
        let w = r_multiply(ctx, &delta, &s)?;
        let lo = r_subtract(ctx, x, &w)?;
        let hi = r_add(ctx, x, &w)?;
        simple.push(simplest_between(ctx, &lo, Some(&hi))?);
    }
    let mut at = BTreeMap::new();
    for (i, v) in sys.vars.iter().enumerate() {
        let c = store.number(simple[i].clone())?;
        at.insert(v.clone(), c);
    }
    let mut exact = true;
    for &f in &sys.fs {
        let s = store.substitute(f, &at)?;
        let e = evaluate_exact(store, s, EvaluationDomain::Real)?;
        if !matches!(e, Evaluation::Exact(ExactValue::Rational(v)) if v.num.is_zero()) {
            exact = false;
            break;
        }
    }
    let centre = if exact { simple.clone() } else { q };
    // ε-inflation: the smallest proven box, then grown while the test still proves exactly one solution.
    let mut best = None;
    for e in [40u64, 60] {
        let r = pow2_inverse(store, e)?;
        let b = around(store, &centre, &r)?;
        if is_unique(store, sys, &b)? {
            best = Some(b);
            break;
        }
    }
    let Some(mut best) = best else {
        return Ok(None);
    };
    let mut r = pow2_inverse(store, 36)?;
    while r_compare(&mut store.ctx, &r, limit)? != Ordering::Greater {
        store.ctx.tick(1)?;
        let b = around(store, &centre, &r)?;
        if !is_unique(store, sys, &b)? {
            break;
        }
        best = b;
        let sixteen = int(store, 16)?;
        r = r_multiply(&mut store.ctx, &r, &sixteen)?;
    }
    Ok(Some(Root {
        bx: nice_box(store, sys, best)?,
        exact: exact.then_some(simple),
    }))
}

/// A box with simple rational ends between the proven box and a contracted core, when it still proves itself
/// (`niceBox`).
fn nice_box(store: &mut ExpressionStore, sys: &SquareSystem, b: Vec<Iv>) -> Res<Vec<Iv>> {
    let mut core = b.clone();
    for _ in 0..2 {
        let bits = bits_for(&core);
        match krawczyk(store, sys, &core, bits)? {
            KrawczykResult::Unique(k) => core = k,
            _ => return Ok(b),
        }
    }
    let mut nice = Vec::with_capacity(b.len());
    for (i, x) in b.iter().enumerate() {
        let lo = simplest_between(&mut store.ctx, &x.lo, Some(&core[i].lo))?;
        let hi = simplest_between(&mut store.ctx, &core[i].hi, Some(&x.hi))?;
        nice.push(Iv { lo, hi });
    }
    Ok(if is_unique(store, sys, &nice)? { nice } else { b })
}

/// Adds a root, merging it with an overlapping root box of the same solution and separating distinct ones
/// (`addRoot`).
fn add_root(
    store: &mut ExpressionStore,
    sys: &SquareSystem,
    roots: &mut Vec<Root>,
    mut root: Root,
) -> Result<(), Stop> {
    loop {
        store.ctx.tick(1)?;
        let mut found = None;
        for (i, r) in roots.iter().enumerate() {
            if overlaps(store, &r.bx, &root.bx)? {
                found = Some(i);
                break;
            }
        }
        let Some(oi) = found else {
            roots.push(root);
            return Ok(());
        };
        let mut hull = Vec::with_capacity(root.bx.len());
        for (i, b) in roots[oi].bx.iter().enumerate() {
            hull.push(iv_hull(&mut store.ctx, b, &root.bx[i])?);
        }
        if is_unique(store, sys, &hull)? {
            // One solution: keep one root (an exact one when either is), with the larger proven box.
            let other = roots.remove(oi);
            root = Root {
                bx: hull,
                exact: other.exact.or(root.exact),
            };
            continue;
        }
        // Two solutions with overlapping boxes: contract both until they separate.
        for which in 0..2 {
            let b = if which == 0 {
                roots[oi].bx.clone()
            } else {
                root.bx.clone()
            };
            let bits = bits_for(&b);
            let KrawczykResult::Unique(k) = krawczyk(store, sys, &b, bits)? else {
                return stop("two nearby solutions could not be separated");
            };
            if which == 0 {
                roots[oi].bx = k;
            } else {
                root.bx = k;
            }
        }
    }
}

/// Whether a box has shrunk to 2^−40 of its scale in every coordinate: only a tangent solution keeps it open
/// (`tiny`).
pub fn tiny(store: &mut ExpressionStore, x: &[Iv]) -> Res<bool> {
    let scale = rational(&mut store.ctx, BigInt::ONE.shl(40), BigInt::ONE)?;
    for b in x {
        let ctx = &mut store.ctx;
        let w = r_subtract(ctx, &b.hi, &b.lo)?;
        let ws = r_multiply(ctx, &w, &scale)?;
        let one = rational(ctx, BigInt::ONE, BigInt::ONE)?;
        let m = iv_mid(ctx, b)?;
        let am = r_abs(ctx, &m)?;
        let s = r_add(ctx, &one, &am)?;
        if r_compare(ctx, &ws, &s)? != Ordering::Less {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Splits across the widest side, slightly off the middle so no split face lands on a simple root (`split`).
pub fn split(store: &mut ExpressionStore, x: &[Iv]) -> Res<(Vec<Iv>, Vec<Iv>)> {
    let ctx = &mut store.ctx;
    let mut best = 0;
    let mut best_width = rational(ctx, BigInt::from(-1), BigInt::ONE)?;
    for (i, b) in x.iter().enumerate() {
        let w = r_subtract(ctx, &b.hi, &b.lo)?;
        if r_compare(ctx, &w, &best_width)? == Ordering::Greater {
            best = i;
            best_width = w;
        }
    }
    let b = &x[best];
    let w = r_subtract(ctx, &b.hi, &b.lo)?;
    let f = rational(ctx, BigInt::from(33), BigInt::from(64))?;
    let p = r_multiply(ctx, &w, &f)?;
    let cut = r_add(ctx, &b.lo, &p)?;
    let mut left = x.to_vec();
    left[best] = Iv {
        lo: b.lo.clone(),
        hi: cut.clone(),
    };
    let mut right = x.to_vec();
    right[best] = Iv {
        lo: cut,
        hi: b.hi.clone(),
    };
    Ok((left, right))
}

/// Whether a coordinate satisfies its range rows (`satisfiesRange`): decided exactly for exact values; for values
/// built from a certified point by certified enclosures (64 to 256 bits); `None` when such a value may sit on a
/// range boundary (callers refuse honestly).
pub fn satisfies_range(store: &mut ExpressionStore, coordinate: ExprId, r: Option<&SearchRange>) -> Res<Option<bool>> {
    let Some(r) = r else {
        return Ok(Some(true));
    };
    let numeric = store
        .postorder(&[coordinate])?
        .into_iter()
        .any(|n| matches!(store.node(n), Node::IsolatedPoint { .. } | Node::Isolated { .. }));
    let side = |store: &mut ExpressionStore, b: Option<&SearchBound>, below: bool| -> Res<Option<bool>> {
        let Some(b) = b else {
            return Ok(Some(true));
        };
        let d = store.sub(coordinate, b.at)?;
        let s = if !numeric {
            real_sign(store, d)?
        } else {
            let mut s = None;
            for bits in [64, 128, 256] {
                if let Enclosed::Bounds(e) = enclose(store, d, bits)? {
                    if e.lo.num.is_positive() {
                        s = Some(1);
                        break;
                    }
                    if e.hi.num.is_negative() {
                        s = Some(-1);
                        break;
                    }
                }
            }
            match s {
                Some(s) => s,
                None => return Ok(None),
            }
        };
        Ok(Some(if below {
            s > 0 || (s == 0 && !b.strict)
        } else {
            s < 0 || (s == 0 && !b.strict)
        }))
    };
    let lo = side(store, r.lo.as_ref(), true)?;
    let hi = side(store, r.hi.as_ref(), false)?;
    Ok(if lo == Some(false) || hi == Some(false) {
        Some(false)
    } else if lo.is_none() || hi.is_none() {
        None
    } else {
        Some(true)
    })
}

/// A system's range rows (`systemRanges`): order relations a·t + b < 0 or ≤ 0 on one target t with constant b, the
/// tighter bound kept per side; with the range rows and the other relations.
pub struct SystemRanges {
    /// The bounds, by target.
    pub ranges: BTreeMap<String, SearchRange>,
    /// The range rows.
    pub rows: Vec<Relation>,
    /// The other order relations.
    pub other: Vec<Relation>,
}

/// See [`SystemRanges`].
pub fn system_ranges(store: &mut ExpressionStore, relations: &[Relation], targets: &[String]) -> Res<SystemRanges> {
    let mut out = SystemRanges {
        ranges: BTreeMap::new(),
        rows: Vec::new(),
        other: Vec::new(),
    };
    for r in relations {
        if r.op == Op::Eq {
            continue;
        }
        let d = store.sub(r.lhs, r.rhs)?;
        let free: Vec<String> = store
            .free_symbols(&[d])?
            .into_iter()
            .filter(|s| targets.contains(s))
            .collect();
        let b = if free.len() == 1 {
            range_bound(store, r.lhs, r.rhs, r.op, &free[0])?
        } else {
            None
        };
        let Some((side, at)) = b else {
            out.other.push(*r);
            continue;
        };
        out.rows.push(*r);
        let t = free[0].clone();
        let cur = out.ranges.get(&t).cloned().unwrap_or_default();
        let bound = SearchBound {
            at,
            strict: r.op == Op::Lt,
        };
        let prior = if side == 1 { cur.hi.clone() } else { cur.lo.clone() };
        let c = match &prior {
            Some(p) => {
                let d = store.sub(bound.at, p.at)?;
                real_sign(store, d)?
            }
            None => 0,
        };
        let keep = match prior {
            None => bound,
            Some(p) => {
                if c == 0 {
                    if bound.strict { bound } else { p }
                } else if (side == 1 && c < 0) || (side != 1 && c > 0) {
                    bound
                } else {
                    p
                }
            }
        };
        let next = if side == 1 {
            SearchRange { hi: Some(keep), ..cur }
        } else {
            SearchRange { lo: Some(keep), ..cur }
        };
        out.ranges.insert(t, next);
    }
    Ok(out)
}

/// The certified solutions of a square system in its search box (`solveSquareSystem`).
pub fn solve_square_system(
    store: &mut ExpressionStore,
    fs: &[ExprId],
    vars: &[String],
    ranges: &BTreeMap<String, SearchRange>,
) -> Res<SystemRoots> {
    match solve(store, fs, vars, ranges) {
        Ok(points) => Ok(SystemRoots::Points(points)),
        Err(Stop::Refused(r)) => Ok(SystemRoots::Refused(r)),
        Err(Stop::Err(e)) => Err(e),
    }
}

/// A box as the bounds an isolated point stores.
pub fn point_bounds(bx: &[Iv]) -> Vec<PointBound> {
    bx.iter()
        .map(|b| PointBound {
            lo: b.lo.clone(),
            hi: b.hi.clone(),
        })
        .collect()
}

fn pad_if_flat(store: &mut ExpressionStore, b: Iv, pad: &Rational) -> Res<Iv> {
    if r_compare(&mut store.ctx, &b.lo, &b.hi)? == Ordering::Less {
        return Ok(b);
    }
    let lo = r_subtract(&mut store.ctx, &b.lo, pad)?;
    Ok(Iv {
        lo,
        hi: r_add(&mut store.ctx, &b.hi, pad)?,
    })
}

fn solve(
    store: &mut ExpressionStore,
    fs: &[ExprId],
    vars: &[String],
    ranges: &BTreeMap<String, SearchRange>,
) -> Result<Vec<Vec<ExprId>>, Stop> {
    let Some(sys) = square_system(store, fs, vars)? else {
        return stop("a derivative outside the supported functions");
    };
    // 1. The search box.
    let mut start: BoxMap = BTreeMap::new();
    for v in vars {
        let r = initial_range(store, ranges.get(v))?;
        start.insert(v.clone(), r);
    }
    let Some(contracted) = contract_system(store, fs, &start, vars, 64)? else {
        return Ok(Vec::new());
    };
    let unbounded: Vec<&String> = vars.iter().filter(|v| from_range(&contracted[*v]).is_none()).collect();
    if !unbounded.is_empty() {
        let names = unbounded.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(" and ");
        return stop(format!(
            "the solutions are not bounded in {names}; add range rows for {names}, such as −10 ≤ {} ≤ 10",
            unbounded[0]
        ));
    }
    let pad = pow2_inverse(store, 60)?;
    let mut x0 = Vec::with_capacity(vars.len());
    for v in vars {
        let b = from_range(&contracted[v]).expect("bounded");
        x0.push(pad_if_flat(store, b, &pad)?);
    }
    let lo_margin: Vec<f64> = x0
        .iter()
        .map(|b| to_double(&b.lo) - (to_double(&b.hi) - to_double(&b.lo)) / 16.0 - 1e-9)
        .collect();
    let hi_margin: Vec<f64> = x0
        .iter()
        .map(|b| to_double(&b.hi) + (to_double(&b.hi) - to_double(&b.lo)) / 16.0 + 1e-9)
        .collect();
    let mut limit = int(store, 0)?;
    for b in &x0 {
        let w = r_subtract(&mut store.ctx, &b.hi, &b.lo)?;
        if r_compare(&mut store.ctx, &w, &limit)? == Ordering::Greater {
            limit = w;
        }
    }
    // 2. Branch and prune.
    let mut roots: Vec<Root> = Vec::new();
    let mut work: Vec<Vec<Iv>> = vec![x0];
    while let Some(mut x) = work.pop() {
        store.ctx.tick(1)?;
        let mut covered = false;
        for r in &roots {
            if inside(store, &x, &r.bx)? {
                covered = true;
                break;
            }
        }
        if covered {
            continue;
        }
        let bits = bits_for(&x);
        if defined_on(store, &sys, &x, bits)? == Some(false) || excluded(store, &sys, &x, bits)? {
            continue;
        }
        let Some(c) = contract_system(store, fs, &box_map(vars, &x), vars, bits)? else {
            continue;
        };
        x = vars
            .iter()
            .enumerate()
            .map(|(i, v)| from_range(&c[v]).unwrap_or_else(|| x[i].clone()))
            .collect();
        let mut flat = false;
        for b in &x {
            if r_compare(&mut store.ctx, &b.lo, &b.hi)? != Ordering::Less {
                flat = true;
                break;
            }
        }
        if flat {
            let mut padded = Vec::with_capacity(x.len());
            for b in x {
                padded.push(pad_if_flat(store, b, &pad)?);
            }
            x = padded;
        }
        match krawczyk(store, &sys, &x, bits)? {
            KrawczykResult::None => continue,
            KrawczykResult::Unique(_) => {
                let bx = nice_box(store, &sys, x)?;
                add_root(store, &sys, &mut roots, Root { bx, exact: None })?;
                continue;
            }
            KrawczykResult::Unknown(k) => {
                // Every zero of X lies in K(X) ∩ X.
                let mut proper = true;
                for b in &k {
                    if r_compare(&mut store.ctx, &b.lo, &b.hi)? != Ordering::Less {
                        proper = false;
                        break;
                    }
                }
                if proper {
                    x = k;
                }
            }
        }
        // The guess may settle anywhere in (a margin around) the search box: the proof box is built around it,
        // not inside this piece.
        let mut start = Vec::with_capacity(x.len());
        for b in &x {
            start.push(to_double(&iv_mid(&mut store.ctx, b)?));
        }
        let guess = newton_guess(store, fs, &sys.jacobian, vars, &start, &lo_margin, &hi_margin)?;
        if let Some(g) = guess
            && !roots.iter().any(|r| {
                r.bx.iter()
                    .enumerate()
                    .all(|(i, b)| to_double(&b.lo) <= g[i] && g[i] <= to_double(&b.hi))
            })
            && let Some(root) = root_around(store, &sys, &g, &limit)?
        {
            add_root(store, &sys, &mut roots, root)?;
            work.push(x);
            continue;
        }
        if tiny(store, &x)? {
            return stop("a tangent (singular) solution, where the equations touch, cannot be certified");
        }
        let (a, b) = split(store, &x)?;
        work.push(a);
        work.push(b);
    }
    // 3. Points, kept when they satisfy the range rows, in the order of their boxes.
    let mut points = Vec::with_capacity(roots.len());
    for r in &roots {
        let mut p = Vec::with_capacity(vars.len());
        match &r.exact {
            Some(qs) => {
                for q in qs {
                    p.push(store.number(q.clone())?);
                }
            }
            None => {
                let bounds = point_bounds(&r.bx);
                for i in 0..vars.len() {
                    p.push(store.isolated_point(fs, vars, &bounds, i)?);
                }
            }
        }
        points.push(p);
    }
    let mut kept = Vec::new();
    for p in points {
        let mut ok = true;
        for (i, &c) in p.iter().enumerate() {
            match satisfies_range(store, c, ranges.get(&vars[i]))? {
                Some(true) => {}
                Some(false) => {
                    ok = false;
                    break;
                }
                None => return stop("a solution on the boundary of a range row"),
            }
        }
        if ok {
            kept.push(p);
        }
    }
    Ok(kept)
}
