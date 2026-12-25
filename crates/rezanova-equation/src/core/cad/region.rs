// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The answer of a decomposition (port of `core/cad/region.ts`, W0C-1 PORT4): ∅, finitely many points, intervals of
//! one variable, or a cylindrical region in the form of Mathematica's Reduce.
//!
//! Each stack becomes cells of its variable whose ends are its sections: a constant when every outer coordinate is
//! fixed (the cell lies over sections only), else a function of the outer variables — −c₀/c₁ for degree 1,
//! (−c₁ ± √(c₁² − 4c₂c₀))/(2c₂) for degree 2 (the sign fixed by c₂'s sign on the cell, which is invariant there), and
//! the index-th real root of the section's polynomial otherwise. Fixed outer coordinates are substituted.
//!
//! Adjacent cells merge when one description holds on both: a section joins a neighbouring sector whose description,
//! evaluated exactly at the section's sample point, is the section's own; two sectors join across a section when their
//! descriptions are identical and hold at the section. Evaluation at one sample decides the whole section: the
//! descriptions are made of roots of basis polynomials (and closed forms of them, defined exactly where their leading
//! coefficients and discriminants — projection polynomials, sign-invariant on the section — allow), which are
//! delineable over the section, so both descriptions select the same sections of its stack at every point of it.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{igcd, isqrt};
use crate::core::algebra::rational::{Rational, r_multiply, rational};
use crate::core::cad::decompose::{CadCell, Decomposition};
use crate::core::cad::fiber::{fiber_roots_in, sign_at, sign_exact};
use crate::core::cad::recursive::{
    RPoly, coefficient, constant, degree, divide, multiply, negate, scale, subtract, terms, to_expression, true_level,
};
use crate::core::decision::radical_forms::attach_form;
use crate::core::execution::{Code, Ctx, Res, demand, measured};
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, ExactValue, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::solution_set::{
    Endpoint, Interval, PointValue, RegionCell, RootValue, SolutionSet, compare_values, finite_set, normalize_set,
    value_key,
};

/// A cell's end: a section of its level.
#[derive(Clone, Debug)]
pub struct Bound {
    /// The value: constant, closed form or indexed root.
    pub value: PointValue,
    /// The section's level.
    pub level: usize,
    /// The section's polynomial (for exact evaluation at other points).
    pub poly: RPoly,
    /// Its root index, from 1.
    pub index: usize,
    /// A closed form, evaluated by substitution.
    pub closed: Option<ExprId>,
    /// From a Lazard evaluation over a nullified cell: not delineable over neighbouring cells, so never merged.
    pub lazard: bool,
}

/// A cell of one variable with the description over it.
#[derive(Clone, Debug)]
pub struct Piece {
    /// The variable's level.
    pub level: usize,
    /// Lower end (`None`: −∞).
    pub lo: Option<Bound>,
    /// Upper end (`None`: +∞).
    pub hi: Option<Bound>,
    /// Whether `lo` belongs.
    pub lo_closed: bool,
    /// Whether `hi` belongs.
    pub hi_closed: bool,
    /// The description over it.
    pub desc: Desc,
    /// A single section: `lo` and `hi` are the same bound (TypeScript's `lo === hi`).
    pub point: bool,
    /// The first and last cell of its stack that it covers (W3a task 3: the cells under a merged description).
    pub cells: (usize, usize),
}

/// The description of the formula over a cell: all, none, or the cells of the next variable.
#[derive(Clone, Debug)]
pub enum Desc {
    /// Every point.
    All,
    /// No point.
    None,
    /// The cells of the next variable.
    Pieces(Vec<Piece>),
}

struct Builder<'a> {
    names: &'a [String],
    /// Levels up to this one keep their empty cells (parameter cases with no solution are cases too).
    keep_empty: usize,
}

type Fixed = BTreeMap<String, ExprId>;

/// A constant end or coordinate, with its radical form when one is proven (quadratics, binomials) (`exactValue`).
fn exact_value(store: &mut ExpressionStore, v: &ExactValue) -> Res<PointValue> {
    match v {
        ExactValue::Algebraic(_) => attach_form(store, &PointValue::from(v.clone())),
        ExactValue::Rational(_) => Ok(PointValue::from(v.clone())),
    }
}

/// The exact value of a constant end.
fn exact_of(v: &PointValue) -> Option<ExactValue> {
    match v {
        PointValue::Rational(q) => Some(ExactValue::Rational(q.clone())),
        PointValue::Algebraic { root, .. } => Some(ExactValue::Algebraic((**root).clone())),
        _ => None,
    }
}

fn value_expression(store: &mut ExpressionStore, v: &ExactValue) -> Res<ExprId> {
    match v {
        ExactValue::Rational(q) => store.number(q.clone()),
        ExactValue::Algebraic(root) => store.algebraic(root),
    }
}

/// Σ (c·scale)·x^e as an expression (`polyExpression`).
fn poly_expression(
    store: &mut ExpressionStore,
    a: &RPoly,
    n: usize,
    names: &[String],
    scale_by: &Rational,
) -> Res<ExprId> {
    let mut parts = Vec::new();
    for (exps, c) in terms(a, n) {
        let r = rational(&mut store.ctx, c, BigInt::ONE)?;
        let r = r_multiply(&mut store.ctx, &r, scale_by)?;
        let mut factors = vec![store.number(r)?];
        for (i, e) in exps.iter().enumerate() {
            if *e != 0 {
                let x = store.symbol(&names[i])?;
                let p = store.integer(BigInt::from(*e as u64))?;
                factors.push(store.pow(x, p)?);
            }
        }
        parts.push(store.mul(&factors)?);
    }
    if parts.is_empty() {
        store.integer(BigInt::ZERO)
    } else {
        store.add(&parts)
    }
}

/// `polyExpression` with its default scale of 1 (computed on entry, as TypeScript's default parameter is).
fn expr(store: &mut ExpressionStore, a: &RPoly, m: usize, names: &[String], scale_by: Option<Rational>) -> Res<ExprId> {
    let s = match scale_by {
        Some(s) => s,
        None => rational(&mut store.ctx, BigInt::ONE, BigInt::ONE)?,
    };
    poly_expression(store, a, m, names, &s)
}

/// a / d for polynomials, as a polynomial with rational coefficients when d is a constant.
fn quotient(store: &mut ExpressionStore, a: &RPoly, d: &RPoly, m: usize, names: &[String]) -> Res<ExprId> {
    let (level, t) = true_level(d, m);
    if level == 0 {
        let RPoly::Int(v) = t else { unreachable!("level 0") };
        let s = rational(&mut store.ctx, BigInt::ONE, v)?;
        return expr(store, a, m, names, Some(s));
    }
    let x = expr(store, a, m, names, None)?;
    let y = expr(store, d, m, names, None)?;
    store.div(x, y)
}

/// The integer content of a polynomial (positive).
fn integer_content(ctx: &mut Ctx, a: &RPoly, n: usize) -> Res<BigInt> {
    let mut g = BigInt::ZERO;
    for (_, c) in terms(a, n) {
        g = igcd(ctx, &g, &c)?;
    }
    Ok(g)
}

/// The largest s found with s² dividing g (small primes, then a square cofactor): √g = s·√(g/s²).
fn square_part(ctx: &mut Ctx, g: &BigInt) -> Res<BigInt> {
    let mut s = BigInt::ONE;
    let mut rest = g.clone();
    let mut p: u64 = 2;
    while p < 1000 && BigInt::from(p * p) <= rest {
        ctx.tick(1)?;
        let pp = BigInt::from(p * p);
        while (&rest % &pp).is_zero() {
            rest = &rest / &pp;
            s = &s * &BigInt::from(p);
        }
        p += if p == 2 { 1 } else { 2 };
    }
    let r = isqrt(ctx, &rest)?;
    Ok(if &r * &r == rest { &s * &r } else { s })
}

/// The section's end: constant over fixed outer coordinates, else a closed form or an indexed root (`sectionBound`).
fn section_bound(
    store: &mut ExpressionStore,
    b: &Builder,
    parent: &CadCell,
    cell: &CadCell,
    fixed: &Fixed,
    numeric: usize,
) -> Res<Bound> {
    let k = cell.level;
    let def = cell
        .sections
        .iter()
        .min_by_key(|s| degree(&s.poly))
        .expect("a section has a defining polynomial");
    let base = |value: PointValue, closed: Option<ExprId>| Bound {
        value,
        level: k,
        poly: def.poly.clone(),
        index: def.index,
        closed,
        lazard: def.lazard,
    };
    if numeric == k - 1 {
        return Ok(base(exact_value(store, &cell.sample[k - 1])?, None));
    }
    // The effective degree over the parent cell: the top coefficient that does not vanish there.
    let c: Vec<RPoly> = (0..=degree(&def.poly).max(0) as usize)
        .map(|i| coefficient(&def.poly, i, k))
        .collect();
    let mut top = c.len() - 1;
    while top > 0 && sign_exact(store, &c[top], k - 1, &parent.sample, None)? == 0 {
        top -= 1;
    }
    let m = k - 1;
    let names = b.names;
    let mut closed = None;
    if top == 1 {
        let a = negate(&mut store.ctx, &c[0], m)?;
        closed = Some(quotient(store, &a, &c[1], m, names)?);
    } else if top == 2 && def.count == 1 {
        let a = negate(&mut store.ctx, &c[1], m)?;
        let d = scale(&mut store.ctx, &c[2], &BigInt::from(2u64), m)?;
        closed = Some(quotient(store, &a, &d, m, names)?);
    } else if top == 2 {
        // (−c₁ ± s·√D′)/(2c₂) with D = c₁² − 4c₂c₀ = s²·D′, the sign from c₂'s sign on the cell.
        let sign = (if def.index == 1 { -1 } else { 1 }) * sign_at(&mut store.ctx, &c[2], m, &parent.sample)?;
        let ctx = &mut store.ctx;
        let c11 = multiply(ctx, &c[1], &c[1], m)?;
        let c20 = multiply(ctx, &c[2], &c[0], m)?;
        let c20 = scale(ctx, &c20, &BigInt::from(4u64), m)?;
        let dd = subtract(ctx, &c11, &c20, m)?;
        let content = integer_content(ctx, &dd, m)?;
        let s = square_part(ctx, &content)?;
        let reduced = divide(ctx, &dd, &constant(&s * &s, m), m)?;
        let inner = expr(store, &reduced, m, names, None)?;
        let root = store.sqrt(inner)?;
        let signed = match sign.cmp(&0) {
            Ordering::Less => -&s,
            Ordering::Equal => BigInt::ZERO,
            Ordering::Greater => s.clone(),
        };
        let (level, t) = true_level(&c[2], m);
        closed = Some(if level == 0 {
            let RPoly::Int(t) = t else { unreachable!("level 0") };
            let a = negate(&mut store.ctx, &c[1], m)?;
            let d = scale(&mut store.ctx, &c[2], &BigInt::from(2u64), m)?;
            let q = quotient(store, &a, &d, m, names)?;
            let r = rational(&mut store.ctx, signed, &BigInt::from(2u64) * &t)?;
            let coefficient = store.number(r)?;
            let term = store.mul(&[coefficient, root])?;
            store.add(&[q, term])?
        } else {
            let a = negate(&mut store.ctx, &c[1], m)?;
            let x = expr(store, &a, m, names, None)?;
            let si = store.integer(signed)?;
            let term = store.mul(&[si, root])?;
            let num = store.add(&[x, term])?;
            let d = scale(&mut store.ctx, &c[2], &BigInt::from(2u64), m)?;
            let den = expr(store, &d, m, names, None)?;
            store.div(num, den)?
        });
    }
    if let Some(closed) = closed {
        let id = store.substitute(closed, fixed)?;
        return Ok(base(PointValue::Expression(id), Some(id)));
    }
    let poly = to_expression(store, &def.poly, k, names)?;
    Ok(base(
        PointValue::Root(Box::new(RootValue {
            poly,
            variable: names[k - 1].clone(),
            index: def.index,
            lo: None,
            hi: None,
        })),
        None,
    ))
}

/// The description of the formula over a cell (`describe`). `fixed` maps outer variables fixed by a section to their
/// value (a constant, or a closed form in the variables before them), substituted into deeper bounds; `numeric` counts
/// the leading outer variables fixed to constants.
/// `tower`: the cell sample's tower (W2d §7.2.6), each coordinate's section polynomial of least degree, or `None`
/// for a rational one, as the decomposition lifted it.
fn describe(
    store: &mut ExpressionStore,
    b: &Builder,
    cell: &CadCell,
    fixed: &Fixed,
    numeric: usize,
    tower: &[Option<RPoly>],
) -> Res<Desc> {
    store.ctx.tick(1)?;
    if let Some(t) = cell.truth {
        return Ok(if t { Desc::All } else { Desc::None });
    }
    let stack = cell.children.as_deref().unwrap_or(&[]);
    let mut bounds: Vec<Option<Bound>> = Vec::with_capacity(stack.len());
    for (i, c) in stack.iter().enumerate() {
        bounds.push(if i % 2 == 1 {
            Some(measured!(
                "cad_region_bound",
                store.ctx,
                section_bound(store, b, cell, c, fixed, numeric)
            )?)
        } else {
            None
        });
    }
    let mut pieces = Vec::with_capacity(stack.len());
    for (i, c) in stack.iter().enumerate() {
        if i % 2 == 1 {
            let v = bounds[i].clone().expect("a section's bound");
            let x = &b.names[c.level - 1];
            let constant =
                numeric == c.level - 1 && !matches!(v.value, PointValue::Expression(_) | PointValue::Root(_));
            let at = if constant {
                Some(value_expression(store, &exact_of(&v.value).expect("a constant"))?)
            } else {
                match v.value {
                    PointValue::Expression(id) if !v.lazard => Some(id),
                    _ => None,
                }
            };
            let below = child_tower(tower, c);
            let desc = match at {
                None => describe(store, b, c, fixed, if constant { numeric + 1 } else { numeric }, &below)?,
                Some(at) => {
                    let mut inner = fixed.clone();
                    inner.insert(x.clone(), at);
                    describe(
                        store,
                        b,
                        c,
                        &inner,
                        if constant { numeric + 1 } else { numeric },
                        &below,
                    )?
                }
            };
            pieces.push(Piece {
                level: c.level,
                lo: Some(v.clone()),
                hi: Some(v),
                lo_closed: true,
                hi_closed: true,
                desc,
                point: true,
                cells: (i, i),
            });
        } else {
            let desc = describe(store, b, c, fixed, numeric, &child_tower(tower, c))?;
            pieces.push(Piece {
                level: c.level,
                lo: if i == 0 { None } else { bounds[i - 1].clone() },
                hi: bounds.get(i + 1).cloned().flatten(),
                lo_closed: false,
                hi_closed: false,
                desc,
                point: false,
                cells: (i, i),
            });
        }
    }
    merge(store, b, stack, &pieces, tower)
}

/// A child cell's tower: its parent's, and its own section polynomial of least degree (`None` for a sector).
fn child_tower(tower: &[Option<RPoly>], c: &CadCell) -> Vec<Option<RPoly>> {
    let mut t = tower.to_vec();
    t.push(
        c.sections
            .iter()
            .min_by_key(|s| degree(&s.poly))
            .map(|s| s.poly.clone()),
    );
    t
}

// ---- merging ----

struct At {
    exact: Option<ExactValue>,
    key: String,
}

/// A bound's exact value at a point (coordinates of the outer variables), or its symbolic key when some are free
/// (`boundAt`).
fn bound_at(
    store: &mut ExpressionStore,
    b: &Builder,
    bound: &Bound,
    point: &[Option<ExactValue>],
    tower: &[Option<RPoly>],
) -> Res<Option<At>> {
    let k = bound.level;
    let known = &point[..(k - 1).min(point.len())];
    let v = &bound.value;
    if let Some(exact) = exact_of(v) {
        let key = value_key(store, v)?;
        return Ok(Some(At {
            exact: Some(exact),
            key,
        }));
    }
    if known.iter().all(Option::is_some) {
        if let Some(closed) = bound.closed {
            let mut env = Fixed::new();
            for (i, c) in known.iter().enumerate() {
                let e = value_expression(store, c.as_ref().expect("known"))?;
                env.insert(b.names[i].clone(), e);
            }
            let id = store.substitute(closed, &env)?;
            let evaluated = measured!(
                "cad_region_closed",
                store.ctx,
                evaluate_exact(store, id, EvaluationDomain::Real)
            )?;
            return Ok(match evaluated {
                Evaluation::Exact(value) => {
                    let key = value_key(store, &PointValue::from(value.clone()))?;
                    Some(At {
                        exact: Some(value),
                        key,
                    })
                }
                _ => None,
            });
        }
        let coordinates: Vec<ExactValue> = known.iter().map(|c| c.clone().expect("known")).collect();
        let below = tower.get(..k - 1);
        let Some(roots) = fiber_roots_in(store, &bound.poly, k, &coordinates, below)? else {
            return Ok(None);
        };
        if bound.index > roots.len() {
            return Ok(None);
        }
        let r = roots[bound.index - 1].clone();
        let key = value_key(store, &PointValue::from(r.clone()))?;
        return Ok(Some(At { exact: Some(r), key }));
    }
    // Some outer coordinates are free: the bound with the known ones substituted, as a symbolic key.
    if let Some(closed) = bound.closed {
        let mut env = Fixed::new();
        for (i, c) in known.iter().enumerate() {
            if let Some(c) = c {
                let e = value_expression(store, c)?;
                env.insert(b.names[i].clone(), e);
            }
        }
        let id = store.substitute(closed, &env)?;
        return Ok(Some(At {
            exact: None,
            key: format!("e:{}", store.digest(id)),
        }));
    }
    let mut parts = Vec::with_capacity(known.len());
    for (i, c) in known.iter().enumerate() {
        parts.push(match c {
            Some(c) => format!("{i}={}", value_key(store, &PointValue::from(c.clone()))?),
            None => String::new(),
        });
    }
    let fixed = parts.join(",");
    Ok(Some(At {
        exact: None,
        key: format!("{}@{fixed}", value_key(store, v)?),
    }))
}

/// A canonical key of a description evaluated at a point (`None` when it is not defined there) (`descAt`).
/// `tower` runs parallel to `point` (W2d §7.2.6; `None` where no section polynomial is known).
fn desc_at(
    store: &mut ExpressionStore,
    b: &Builder,
    desc: &Desc,
    point: &[Option<ExactValue>],
    tower: &[Option<RPoly>],
) -> Res<Option<String>> {
    let pieces = match desc {
        Desc::All => return Ok(Some("all".to_string())),
        Desc::None => return Ok(Some("none".to_string())),
        Desc::Pieces(p) => p,
    };
    let mut parts: Vec<String> = Vec::new();
    for p in pieces {
        store.ctx.tick(1)?;
        if p.lo.as_ref().is_some_and(|x| x.lazard) || p.hi.as_ref().is_some_and(|x| x.lazard) {
            return Ok(None);
        }
        let lo = match &p.lo {
            Some(x) => bound_at(store, b, x, point, tower)?,
            None => Some(At {
                exact: None,
                key: "-inf".to_string(),
            }),
        };
        let hi = match &p.hi {
            Some(x) => bound_at(store, b, x, point, tower)?,
            None => Some(At {
                exact: None,
                key: "+inf".to_string(),
            }),
        };
        let (Some(lo), Some(hi)) = (lo, hi) else {
            return Ok(None);
        };
        // Deeper levels see this level's coordinate when the cell is a single point here.
        let head = &point[..(p.level - 1).min(point.len())];
        let mut deeper: Vec<Option<ExactValue>> = head.to_vec();
        deeper.push(None);
        if let (Some(x), Some(y)) = (&lo.exact, &hi.exact) {
            let c = compare_values(store, &PointValue::from(x.clone()), &PointValue::from(y.clone()))?;
            if c == Ordering::Greater {
                return Ok(None);
            }
            if c == Ordering::Equal && !(p.lo_closed && p.hi_closed) {
                continue; // an empty interval at this point
            }
            if c == Ordering::Equal {
                deeper = head.to_vec();
                deeper.push(Some(x.clone()));
            }
        }
        // A deeper coordinate's section polynomial is not tracked here: its tower entry is left out.
        let mut deeper_tower: Vec<Option<RPoly>> = tower[..head.len().min(tower.len())].to_vec();
        deeper_tower.resize(deeper.len(), None);
        let Some(inner) = desc_at(store, b, &p.desc, &deeper, &deeper_tower)? else {
            return Ok(None);
        };
        if inner == "none" {
            continue;
        }
        parts.push(format!(
            "{}{},{}{}{{{inner}}}",
            if p.lo_closed { '[' } else { '(' },
            lo.key,
            hi.key,
            if p.hi_closed { ']' } else { ')' }
        ));
    }
    Ok(Some(if parts.is_empty() {
        "none".to_string()
    } else {
        parts.join("|")
    }))
}

fn holds_at(
    store: &mut ExpressionStore,
    b: &Builder,
    stack: &[CadCell],
    pieces: &[Piece],
    desc: &Desc,
    (section, tower): (usize, &[Option<RPoly>]),
) -> Res<bool> {
    // A section without points stays a boundary: merging it would only widen the written interval.
    let point: Vec<Option<ExactValue>> = stack[section].sample.iter().cloned().map(Some).collect();
    let mut tower = child_tower(tower, &stack[section]);
    tower.resize(point.len(), None);
    let own = desc_at(store, b, &pieces[section].desc, &point, &tower)?;
    let keep = pieces[section].level <= b.keep_empty;
    let Some(own) = own else {
        return Ok(false);
    };
    if own == "none" && !keep {
        return Ok(false);
    }
    Ok(desc_at(store, b, desc, &point, &tower)?.as_deref() == Some(own.as_str()))
}

/// The piece of a description of `parent`'s stack that holds `child` (W3a task 3). A merged description keeps the
/// pieces of one of the cells it covers, so its cell ranges count that cell's stack; the child is found instead by
/// its coordinate against the pieces' ends at `parent`'s sample, where the description holds as written. `None` when
/// an end has no value there. `tower` runs parallel to `parent`'s sample.
pub(crate) fn piece_holding(
    store: &mut ExpressionStore,
    names: &[String],
    pieces: &[Piece],
    parent: &CadCell,
    child: &CadCell,
    tower: &[Option<RPoly>],
) -> Res<Option<usize>> {
    let b = Builder { names, keep_empty: 0 };
    let point: Vec<Option<ExactValue>> = parent.sample.iter().cloned().map(Some).collect();
    let Some(x) = child.sample.get(child.level - 1) else {
        return Ok(None);
    };
    let x = PointValue::from(x.clone());
    for (i, p) in pieces.iter().enumerate() {
        store.ctx.tick(1)?;
        let mut inside = true;
        for (end, closed, below) in [(&p.lo, p.lo_closed, true), (&p.hi, p.hi_closed, false)] {
            let Some(end) = end else { continue };
            if end.lazard {
                return Ok(None);
            }
            let Some(At { exact: Some(v), .. }) = bound_at(store, &b, end, &point, tower)? else {
                return Ok(None);
            };
            let c = compare_values(store, &x, &PointValue::from(v))?;
            let holds = match (below, closed) {
                (true, true) => c != Ordering::Less,
                (true, false) => c == Ordering::Greater,
                (false, true) => c != Ordering::Greater,
                (false, false) => c == Ordering::Less,
            };
            if !holds {
                inside = false;
                break;
            }
        }
        if inside {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

/// [`child_tower`] for the conditions' walk over the letters.
pub(crate) fn tower_below(tower: &[Option<RPoly>], c: &CadCell) -> Vec<Option<RPoly>> {
    child_tower(tower, c)
}

fn same(store: &mut ExpressionStore, x: &Desc, y: &Desc) -> Res<bool> {
    match (x, y) {
        (Desc::Pieces(a), Desc::Pieces(b)) => Ok(region_key_of(store, a)? == region_key_of(store, b)?),
        (Desc::All, Desc::All) | (Desc::None, Desc::None) => Ok(true),
        _ => Ok(false),
    }
}

struct Group {
    from: usize,
    to: usize,
    desc: Desc,
}

/// Merge the pieces of a stack whose descriptions agree (see the module comment), dropping empty ones (`merge`).
fn merge(
    store: &mut ExpressionStore,
    b: &Builder,
    stack: &[CadCell],
    pieces: &[Piece],
    tower: &[Option<RPoly>],
) -> Res<Desc> {
    let mut groups: Vec<Group> = vec![Group {
        from: 0,
        to: 0,
        desc: pieces[0].desc.clone(),
    }];
    let mut i = 1;
    while i < pieces.len() {
        let next = &pieces[i + 1].desc;
        let section = &pieces[i].desc;
        let last = groups.len() - 1;
        let left = groups[last].to == i - 1
            && measured!(
                "cad_region_merge",
                store.ctx,
                holds_at(store, b, stack, pieces, &groups[last].desc, (i, tower))
            )?;
        let right = measured!(
            "cad_region_merge",
            store.ctx,
            holds_at(store, b, stack, pieces, next, (i, tower))
        )?;
        if left && same(store, &groups[last].desc, next)? {
            groups[last].to = i + 1;
        } else if left {
            groups[last].to = i;
            groups.push(Group {
                from: i + 1,
                to: i + 1,
                desc: next.clone(),
            });
        } else if right {
            groups.push(Group {
                from: i,
                to: i + 1,
                desc: next.clone(),
            });
        } else {
            groups.push(Group {
                from: i,
                to: i,
                desc: section.clone(),
            });
            groups.push(Group {
                from: i + 1,
                to: i + 1,
                desc: next.clone(),
            });
        }
        i += 2;
    }
    let kept: Vec<Group> = if pieces[0].level <= b.keep_empty {
        groups
    } else {
        groups.into_iter().filter(|g| !matches!(g.desc, Desc::None)).collect()
    };
    if kept.is_empty() {
        return Ok(Desc::None);
    }
    let out: Vec<Piece> = kept
        .into_iter()
        .map(|g| Piece {
            level: pieces[g.from].level,
            lo: pieces[g.from].lo.clone(),
            hi: pieces[g.to].hi.clone(),
            lo_closed: pieces[g.from].lo_closed,
            hi_closed: pieces[g.to].hi_closed,
            point: g.from == g.to && pieces[g.from].point,
            cells: (pieces[g.from].cells.0, pieces[g.to].cells.1),
            desc: g.desc,
        })
        .collect();
    if out.len() == 1 && out[0].lo.is_none() && out[0].hi.is_none() && matches!(out[0].desc, Desc::All | Desc::None) {
        return Ok(out.into_iter().next().expect("one piece").desc);
    }
    Ok(Desc::Pieces(out))
}

fn region_key_of(store: &mut ExpressionStore, pieces: &[Piece]) -> Res<String> {
    fn end(store: &mut ExpressionStore, x: Option<&Bound>, inf: &str) -> Res<String> {
        Ok(match x {
            Some(x) => format!("{}{}", value_key(store, &x.value)?, if x.lazard { "!" } else { "" }),
            None => inf.to_string(),
        })
    }
    let mut parts = Vec::with_capacity(pieces.len());
    for p in pieces {
        let lo = end(store, p.lo.as_ref(), "-inf")?;
        let hi = end(store, p.hi.as_ref(), "+inf")?;
        let inner = match &p.desc {
            Desc::All => "all".to_string(),
            Desc::None => "none".to_string(),
            Desc::Pieces(q) => region_key_of(store, q)?,
        };
        parts.push(format!(
            "{}{lo},{hi}{}{{{inner}}}",
            if p.lo_closed { '[' } else { '(' },
            if p.hi_closed { ']' } else { ')' }
        ));
    }
    Ok(parts.join("|"))
}

// ---- the answer ----

fn endpoint(x: Option<&Bound>, sign: i8) -> Endpoint {
    match x {
        Some(x) => Endpoint::Value(x.value.clone()),
        None => Endpoint::Infinity(sign),
    }
}

/// The pieces as region cells (`cells`).
pub(crate) fn cells(pieces: &[Piece]) -> Vec<RegionCell> {
    pieces
        .iter()
        .map(|p| RegionCell {
            lo: endpoint(p.lo.as_ref(), -1),
            hi: endpoint(p.hi.as_ref(), 1),
            lo_closed: p.lo_closed,
            hi_closed: p.hi_closed,
            children: match &p.desc {
                Desc::Pieces(q) => Some(cells(q)),
                _ => None,
            },
        })
        .collect()
}

/// True leaves at full dimension reached through sections only: the region is finitely many points.
fn points(cell: &CadCell, n: usize, out: &mut Vec<Vec<ExactValue>>) -> bool {
    if let Some(t) = cell.truth {
        if !t {
            return true;
        }
        if cell.level != n {
            return false;
        }
        out.push(cell.sample.clone());
        return true;
    }
    cell.children
        .as_deref()
        .unwrap_or(&[])
        .iter()
        .enumerate()
        .all(|(i, c)| {
            if i % 2 == 0 {
                c.truth == Some(false) || (c.truth.is_none() && has_no_truth(c))
            } else {
                points(c, n, out)
            }
        })
}

fn has_no_truth(cell: &CadCell) -> bool {
    match cell.truth {
        Some(t) => !t,
        None => cell.children.as_deref().unwrap_or(&[]).iter().all(has_no_truth),
    }
}

/// The description of the whole decomposition over `names` (one per free level), for case trees over parameters
/// (`describeDecomposition`).
pub fn describe_decomposition(
    store: &mut ExpressionStore,
    d: &Decomposition,
    names: &[String],
    keep_empty: usize,
) -> Res<Desc> {
    demand(names.len() == d.free, Code::InvalidInput, "one variable per level")?;
    let b = Builder { names, keep_empty };
    describe(store, &b, &d.root, &Fixed::new(), 0, &[])
}

/// The decomposition's true region as a solution set over `variables` (x₁ … xₙ); `None` when it is empty
/// (`regionSet`).
pub fn region_set(store: &mut ExpressionStore, d: &Decomposition, variables: &[String]) -> Res<Option<SolutionSet>> {
    demand(variables.len() == d.free, Code::InvalidInput, "one variable per level")?;
    let mut found: Vec<Vec<ExactValue>> = Vec::new();
    if points(&d.root, d.free, &mut found) {
        if found.is_empty() {
            return Ok(None);
        }
        let mut list = Vec::with_capacity(found.len());
        for p in &found {
            let mut point = Vec::with_capacity(p.len());
            for v in p {
                point.push(exact_value(store, v)?);
            }
            list.push(point);
        }
        let set = finite_set(variables, list)?;
        return Ok(Some(normalize_set(store, &set, EvaluationDomain::Real)?));
    }
    let b = Builder {
        names: variables,
        keep_empty: 0,
    };
    let desc = describe(store, &b, &d.root, &Fixed::new(), 0, &[])?;
    let list = match &desc {
        Desc::None => return Ok(None),
        Desc::All => vec![RegionCell {
            lo: Endpoint::Infinity(-1),
            hi: Endpoint::Infinity(1),
            lo_closed: false,
            hi_closed: false,
            children: None,
        }],
        Desc::Pieces(p) => cells(p),
    };
    let set = if d.free == 1 {
        SolutionSet::Intervals {
            variables: variables.to_vec(),
            intervals: list
                .into_iter()
                .map(|c| Interval {
                    lo: c.lo,
                    hi: c.hi,
                    lo_closed: c.lo_closed,
                    hi_closed: c.hi_closed,
                })
                .collect(),
        }
    } else {
        SolutionSet::Cylindrical {
            variables: variables.to_vec(),
            cells: list,
        }
    };
    Ok(Some(normalize_set(store, &set, EvaluationDomain::Real)?))
}
