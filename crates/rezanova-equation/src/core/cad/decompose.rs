// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Cylindrical algebraic decomposition (port of `core/cad/decompose.ts`, W0C-1 PORT4): projection (`projection.rs`),
//! then lifting from the line upwards. Over each cell of ℝ^(k−1), with sample α, the fibres of the level-k basis at α
//! (`fiber.rs`) split the cylinder into sections (the roots, exact algebraic samples) and sectors (simple rational
//! samples between them). Partial CAD (Collins and Hong, J. Symbolic Comput. 12, 1991): a cell whose truth is already
//! fixed by the atoms of its level and below is not lifted further — the formula is constant on the whole cylinder over
//! it.
//!
//! Every atom is sign-invariant on the cells of its level and above (its primitive part's factors are basis elements,
//! its content lies below), so its sign is computed once, at the first cell of its level.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, rational};
use crate::core::algebraic::real_roots::compare_rational;
use crate::core::algebraic::root_of::{RootOf, bisect_real, compare_real};
use crate::core::cad::fiber::{fiber_roots_in, lazard_polynomial, sign_exact};
use crate::core::cad::field_roots::sector_samples_over;
use crate::core::cad::projection::{Projection, project};
use crate::core::cad::recursive::{RPoly, content, degree, is_zero, pseudo_remainder, true_level};
use crate::core::execution::{Code, Ctx, EqError, Res, demand, measured};
use crate::core::generators::samples::simplest_between;
use crate::core::js_sort::js_sort_by;
use crate::core::representation::evaluate::{ExactValue, as_root};
use crate::core::representation::expression::ExpressionStore;

/// A relation of an atom, `poly op 0` (the relation's own operator).
pub use crate::core::representation::relation::Op;

/// `poly op 0`, poly of level ≤ n.
#[derive(Clone, Debug)]
pub struct CadAtom {
    /// The polynomial.
    pub poly: RPoly,
    /// The relation.
    pub op: Op,
}

/// A quantifier-free formula over the atoms.
#[derive(Clone, Debug)]
pub enum CadFormula {
    /// An atom by index.
    Atom(usize),
    /// A conjunction.
    And(Vec<CadFormula>),
    /// A disjunction.
    Or(Vec<CadFormula>),
}

/// A quantifier binding a level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quantifier {
    /// ∀.
    Forall,
    /// ∃.
    Exists,
}

/// A decision problem over ℝⁿ.
#[derive(Clone, Debug)]
pub struct CadProblem {
    /// The number of variables.
    pub n: usize,
    /// The atoms.
    pub atoms: Vec<CadAtom>,
    /// The formula (the prenex matrix with quantifiers).
    pub formula: CadFormula,
    /// Atoms (op `Eq`) that are conjuncts of the whole formula: equational constraint candidates.
    pub constraints: Option<Vec<usize>>,
    /// Quantifier elimination: the last `quantifiers.len()` levels are bound, outermost first; the first
    /// n − `quantifiers.len()` levels are free.
    pub quantifiers: Option<Vec<Quantifier>>,
}

/// A section's defining polynomial (level k) and the index (1-based) of its root among the fibre's distinct real roots.
#[derive(Clone, Debug)]
pub struct Section {
    /// The polynomial.
    pub poly: RPoly,
    /// The root's index, from 1.
    pub index: usize,
    /// The fibre's number of distinct real roots.
    pub count: usize,
    /// The polynomial is the Lazard evaluation of a basis element nullified over the parent cell.
    pub lazard: bool,
}

/// A cell of the decomposition.
#[derive(Clone, Debug)]
pub struct CadCell {
    /// The cell's level.
    pub level: usize,
    /// Coordinates x₁ … x_level of the sample point.
    pub sample: Vec<ExactValue>,
    /// The polynomials whose fibre roots this cell is (empty for a sector, and for the root cell).
    pub sections: Vec<Section>,
    /// Fixed truth (a leaf); `None` when the cell is lifted.
    pub truth: Option<bool>,
    /// The stack over the cell, ascending in x_{level+1}: sector, section, sector, …, sector.
    pub children: Option<Vec<CadCell>>,
}

/// A decomposition; cells of level `free` carry the truth of the quantified formula.
#[derive(Clone, Debug)]
pub struct Decomposition {
    /// The number of variables.
    pub n: usize,
    /// The number of free levels.
    pub free: usize,
    /// The projection.
    pub projection: Projection,
    /// The root cell (level 0).
    pub root: CadCell,
}

/// Lifting's failures: an engine error, or the equational constraint vanishing identically over a cell.
enum Lift {
    Error(EqError),
    Nullified,
}

impl From<EqError> for Lift {
    fn from(e: EqError) -> Lift {
        Lift::Error(e)
    }
}

fn holds(op: Op, s: i32) -> bool {
    match op {
        Op::Eq => s == 0,
        Op::Ne => s != 0,
        Op::Lt => s < 0,
        Op::Le => s <= 0,
        Op::Gt => s > 0,
        Op::Ge => s >= 0,
    }
}

/// Three-valued truth: `None` while an atom it needs has no known sign.
pub fn evaluate(f: &CadFormula, atoms: &[CadAtom], signs: &[Option<i32>]) -> Option<bool> {
    let (args, or) = match f {
        CadFormula::Atom(i) => return signs[*i].map(|s| holds(atoms[*i].op, s)),
        CadFormula::And(args) => (args, false),
        CadFormula::Or(args) => (args, true),
    };
    let mut unknown = false;
    for g in args {
        match evaluate(g, atoms, signs) {
            None => unknown = true,
            Some(v) if v == or => return Some(v),
            Some(_) => {}
        }
    }
    if unknown { None } else { Some(!or) }
}

// ---- samples ----

fn lower(v: &ExactValue) -> &Rational {
    match v {
        ExactValue::Rational(q) => q,
        ExactValue::Algebraic(RootOf::Real(r)) => &r.lo,
        ExactValue::Algebraic(RootOf::Complex(_)) => unreachable!("a real sample"),
    }
}

fn upper(v: &ExactValue) -> &Rational {
    match v {
        ExactValue::Rational(q) => q,
        ExactValue::Algebraic(RootOf::Real(r)) => &r.hi,
        ExactValue::Algebraic(RootOf::Complex(_)) => unreachable!("a real sample"),
    }
}

fn refine(ctx: &mut Ctx, v: &ExactValue) -> Res<ExactValue> {
    Ok(match v {
        ExactValue::Rational(_) => v.clone(),
        ExactValue::Algebraic(RootOf::Real(r)) => ExactValue::Algebraic(RootOf::Real(bisect_real(ctx, r)?)),
        ExactValue::Algebraic(RootOf::Complex(_)) => unreachable!("a real sample"),
    })
}

/// ⌊n/d⌋ for d > 0, as TypeScript's `floor` computes it.
fn floor(num: &BigInt, den: &BigInt) -> BigInt {
    if !num.is_negative() {
        num / den
    } else {
        -(&(&(&(-num) + den) - &BigInt::ONE) / den)
    }
}

/// A simple rational in the open interval between two values (an absent end is infinite) (`sectorSample`).
pub fn sector_sample(ctx: &mut Ctx, a: Option<&ExactValue>, b: Option<&ExactValue>) -> Res<Rational> {
    match (a, b) {
        (None, None) => rational(ctx, BigInt::ZERO, BigInt::ONE),
        (None, Some(b)) => {
            let l = lower(b);
            let v = if l.num.is_positive() {
                BigInt::ZERO
            } else {
                &(-&floor(&-&l.num, &l.den)) - &BigInt::ONE
            };
            rational(ctx, v, BigInt::ONE)
        }
        (Some(a), None) => {
            let u = upper(a);
            let v = if u.num.is_negative() {
                BigInt::ZERO
            } else {
                &floor(&u.num, &u.den) + &BigInt::ONE
            };
            rational(ctx, v, BigInt::ONE)
        }
        (Some(a), Some(b)) => {
            let mut x = a.clone();
            let mut y = b.clone();
            while compare_rational(ctx, upper(&x), lower(&y))? != Ordering::Less {
                ctx.tick(1)?;
                x = refine(ctx, &x)?;
                y = refine(ctx, &y)?;
            }
            simplest_between(ctx, upper(&x), Some(lower(&y)))
        }
    }
}

/// Compares two real exact values (`compareExact`).
pub fn compare_exact(ctx: &mut Ctx, a: &ExactValue, b: &ExactValue) -> Res<Ordering> {
    let ra = as_root(ctx, a)?;
    let rb = as_root(ctx, b)?;
    match (ra, rb) {
        (RootOf::Real(x), RootOf::Real(y)) => compare_real(ctx, &x, &y),
        _ => unreachable!("real values"),
    }
}

// ---- lifting ----

/// What a decomposition keeps constant on its cells beside the rows (EQUATION-CHECK1 part 4).
pub struct Beside<'a> {
    /// Further polynomials, of level n, that the projection takes.
    pub polys: &'a [RPoly],
    /// Whether nothing more is asked over a point of the first variables, where the rows are decided: a cell is split
    /// further until this says yes.
    #[allow(clippy::type_complexity)]
    pub settled: &'a dyn Fn(&mut ExpressionStore, &[ExactValue]) -> Res<bool>,
}

struct Lifter<'a> {
    beside: Option<&'a Beside<'a>>,
    problem: &'a CadProblem,
    projection: &'a Projection,
    levels: &'a [(usize, RPoly)],
    /// W2d known zeros: for each atom, the indices of the basis elements of its level that divide it.
    divisors: &'a [Vec<usize>],
    free: usize,
    full: bool,
    /// W2d (spec §7.2.3): bound levels lift their sectors only.
    sectors_only: bool,
}

/// W2d (spec §7.2.3): whether the full-dimensional cells decide the bound variables' formula: they form one block,
/// and every atom with a bound variable is non-strict (≤, ≥, =) under ∀ or strict (<, >, ≠) under ∃. Over a free
/// sample the formula's set in the bound variables is then closed (∀) or open (∃): an open set that is not empty
/// meets a cell that is a sector at every bound level, and the cells are sign-invariant there, so its sample decides.
fn sectors_decide(problem: &CadProblem, levels: &[(usize, RPoly)], free: usize) -> bool {
    let Some(first) = problem.quantifiers.as_deref().and_then(<[Quantifier]>::first).copied() else {
        return false;
    };
    if problem
        .quantifiers
        .as_deref()
        .is_some_and(|q| q.iter().any(|x| *x != first))
    {
        return false;
    }
    problem
        .atoms
        .iter()
        .zip(levels)
        .filter(|(_, (k, _))| *k > free)
        .all(|(a, _)| match first {
            Quantifier::Forall => matches!(a.op, Op::Le | Op::Ge | Op::Eq),
            Quantifier::Exists => matches!(a.op, Op::Lt | Op::Gt | Op::Ne),
        })
}

/// W2d known zeros (spec §7.2.2): for each atom of level k ≥ 1, the level-k basis elements that divide it. The basis
/// elements are primitive and irreducible with positive degree in xₖ, so b divides a exactly when b's
/// pseudo-remainder of a vanishes. Empty without the setting.
fn known_divisors(ctx: &mut Ctx, levels: &[(usize, RPoly)], projection: &Projection) -> Res<Vec<Vec<usize>>> {
    let mut out = Vec::with_capacity(levels.len());
    for (k, a) in levels {
        let mut list = Vec::new();
        if *k >= 1 && ctx.cad().known_zeros {
            for (j, b) in projection.basis[k - 1].iter().enumerate() {
                ctx.tick(1)?;
                if degree(b) <= degree(a) && is_zero(&pseudo_remainder(ctx, a, b, *k)?) {
                    list.push(j);
                }
            }
        }
        out.push(list);
    }
    Ok(out)
}

/// The signs of the atoms of exactly this level at a sample (others copied from the parent) (`signsAt`). `sections`
/// are the sample's own (none at a sector; the profile alone reads them). `zero` holds the indices of the level's
/// basis elements known to vanish at the sample (W2d): those whose root the sample is, and those nullified over the
/// parent cell. An atom one of them divides is zero there, with no sign evaluation.
fn signs_at(
    store: &mut ExpressionStore,
    l: &Lifter,
    level: usize,
    (sample, tower): (&[ExactValue], &[Option<RPoly>]),
    parent: &[Option<i32>],
    sections: &[Section],
    zero: &[usize],
) -> Res<Vec<Option<i32>>> {
    let _ = sections;
    let mut out = Vec::with_capacity(parent.len());
    for (i, s) in parent.iter().enumerate() {
        if l.levels[i].0 == level && l.divisors[i].iter().any(|j| zero.contains(j)) {
            #[cfg(feature = "profile")]
            crate::core::profile::count("signs_known_zero", 0, true);
            out.push(Some(0));
            continue;
        }
        out.push(if l.levels[i].0 == level {
            #[cfg(feature = "profile")]
            let start = store.ctx.usage().0;
            let v = sign_exact(store, &l.levels[i].1, level, sample, Some(tower))?;
            #[cfg(feature = "profile")]
            crate::core::profile::count(
                sign_kind(l, level, sections, &l.levels[i].1),
                store.ctx.usage().0 - start,
                v == 0,
            );
            Some(v)
        } else {
            *s
        });
    }
    Ok(out)
}

/// W2d Gate 0: what the planned sign rules would make of an atom's sign at a sample: a sector's sign (the stack
/// sweep's), a zero known from the section's own polynomials, a section's sign the sweep gives, or one that stays a
/// query (at a top level reduced by an equational constraint, whose other polynomials are not lifted).
#[cfg(feature = "profile")]
fn sign_kind(l: &Lifter, level: usize, sections: &[Section], a: &RPoly) -> &'static str {
    if sections.is_empty() {
        return "signs_sector";
    }
    let known = crate::core::profile::observing_in(|| {
        let mut ctx = Ctx::new(1_000_000_000, u64::MAX / 4);
        sections.iter().any(|s| {
            !s.lazard && crate::core::cad::recursive::gcd(&mut ctx, a, &s.poly, level).is_ok_and(|g| degree(&g) > 0)
        })
    });
    let constrained = level == l.problem.n && l.projection.equational.is_some();
    match (known, constrained) {
        (true, _) => "signs_section_known",
        (false, true) => "signs_section_query",
        (false, false) => "signs_section_sweep",
    }
}

struct Root {
    value: ExactValue,
    sections: Vec<Section>,
    /// The basis elements (indices into the level's basis) whose root this is (Lazard evaluations left out).
    zeros: Vec<usize>,
}

/// What a stack's cells inherit from the cell below: its sample, its atoms' signs, and the level's basis elements
/// nullified over it.
struct Parent<'a> {
    sample: &'a [ExactValue],
    signs: &'a [Option<i32>],
    nullified: &'a [usize],
    /// For each coordinate, the section polynomial whose root it is, or `None` for a rational one (W2d §7.2.6).
    tower: &'a [Option<RPoly>],
}

/// The parent's tower with one more coordinate.
fn extended(tower: &[Option<RPoly>], next: Option<RPoly>) -> Vec<Option<RPoly>> {
    let mut t = tower.to_vec();
    t.push(next);
    t
}

fn sector(
    store: &mut ExpressionStore,
    l: &Lifter,
    k: usize,
    parent: &Parent,
    constrained: bool,
    (a, b): (Option<&ExactValue>, Option<&ExactValue>),
) -> Result<CadCell, Lift> {
    let (sample, signs, nullified) = (parent.sample, parent.signs, parent.nullified);
    let mut point = sample.to_vec();
    point.push(ExactValue::Rational(sector_sample(&mut store.ctx, a, b)?));
    // Off the sections of an equational constraint the formula is false.
    if constrained {
        return Ok(CadCell {
            level: k,
            sample: point,
            sections: Vec::new(),
            truth: Some(false),
            children: None,
        });
    }
    let tower = extended(parent.tower, None);
    let s = signs_at(store, l, k, (&point, &tower), signs, &[], nullified)?;
    lift_cell(store, l, k, point, Vec::new(), &s, tower)
}

/// W2d (spec §7.2.1): a bound level decided by its sectors alone, given their rational samples: ∀ (every sector
/// true) or ∃ (some sector true), stopping once decided.
fn bound_over(
    store: &mut ExpressionStore,
    l: &Lifter,
    k: usize,
    parent: &Parent,
    points: Vec<Rational>,
) -> Result<bool, Lift> {
    let quantifiers = l.problem.quantifiers.as_deref().unwrap_or(&[]);
    let stop = quantifiers[k - l.free - 1] == Quantifier::Exists;
    for x in points {
        let mut point = parent.sample.to_vec();
        point.push(ExactValue::Rational(x));
        let tower = extended(parent.tower, None);
        let s = signs_at(store, l, k, (&point, &tower), parent.signs, &[], parent.nullified)?;
        if lift_cell(store, l, k, point, Vec::new(), &s, tower)?.truth == Some(stop) {
            return Ok(stop);
        }
    }
    Ok(!stop)
}

fn section(store: &mut ExpressionStore, l: &Lifter, k: usize, parent: &Parent, r: &Root) -> Result<CadCell, Lift> {
    let (sample, signs, nullified) = (parent.sample, parent.signs, parent.nullified);
    let mut point = sample.to_vec();
    point.push(r.value.clone());
    let mut zero = r.zeros.clone();
    zero.extend_from_slice(nullified);
    // The coordinate's tower polynomial: a section polynomial of least degree.
    let least = r
        .sections
        .iter()
        .min_by_key(|s| degree(&s.poly))
        .map(|s| s.poly.clone());
    let tower = extended(parent.tower, least);
    let s = signs_at(store, l, k, (&point, &tower), signs, &r.sections, &zero)?;
    lift_cell(store, l, k, point, r.sections.clone(), &s, tower)
}

fn lift_cell(
    store: &mut ExpressionStore,
    l: &Lifter,
    level: usize,
    sample: Vec<ExactValue>,
    sections: Vec<Section>,
    signs: &[Option<i32>],
    tower: Vec<Option<RPoly>>,
) -> Result<CadCell, Lift> {
    let problem = l.problem;
    let projection = l.projection;
    store.ctx.tick(1)?;
    let truth = if l.full && level < problem.n {
        None
    } else {
        evaluate(&problem.formula, &problem.atoms, signs)
    };
    let done = truth.is_some()
        && match l.beside {
            Some(b) if level < l.free => (b.settled)(store, &sample)?,
            _ => true,
        };
    if done {
        return Ok(CadCell {
            level,
            sample,
            sections,
            truth,
            children: None,
        });
    }
    let k = level + 1;
    demand(
        k <= problem.n,
        Code::VerificationFailed,
        "a formula undecided at full dimension",
    )?;
    let constrained = k == problem.n && projection.equational.is_some();
    let basis: Vec<(usize, &RPoly)> = projection.basis[k - 1]
        .iter()
        .enumerate()
        .filter(|(i, _)| !constrained || projection.equational.as_ref().is_some_and(|e| e.contains(i)))
        .collect();
    if k > l.free && l.sectors_only && !constrained && store.ctx.cad().field_sectors {
        let polys: Vec<&RPoly> = basis.iter().map(|(_, f)| *f).collect();
        if let Some(points) = measured!(
            "field_sectors",
            store.ctx,
            sector_samples_over(&mut store.ctx, k, &sample, &polys)
        )? {
            let parent = Parent {
                sample: &sample,
                signs,
                nullified: &[],
                tower: &tower,
            };
            let truth = bound_over(store, l, k, &parent, points)?;
            return Ok(CadCell {
                level,
                sample: sample.clone(),
                sections,
                truth: Some(truth),
                children: None,
            });
        }
    }
    // The fibres, merged into one ascending list of roots, each with the polynomials it is a root of.
    let mut roots: Vec<Root> = Vec::new();
    // The basis elements nullified over this cell: zero on the whole stack.
    let mut nullified: Vec<usize> = Vec::new();
    for (index, f) in basis {
        let mut poly = f.clone();
        let mut lazard = false;
        let mut fibre = fiber_roots_in(store, f, k, &sample, Some(&tower))?;
        if fibre.is_none() {
            if constrained {
                return Err(Lift::Nullified);
            }
            poly = lazard_polynomial(store, f, k, &sample)?.0;
            lazard = true;
            nullified.push(index);
            fibre = fiber_roots_in(store, &poly, k, &sample, Some(&tower))?;
            demand(
                fibre.is_some(),
                Code::VerificationFailed,
                "a Lazard evaluation vanished identically",
            )?;
        }
        let fibre = fibre.unwrap_or_default();
        let count = fibre.len();
        for (i, value) in fibre.into_iter().enumerate() {
            let s = Section {
                poly: poly.clone(),
                index: i + 1,
                count,
                lazard,
            };
            let mut at = None;
            for (j, r) in roots.iter().enumerate() {
                if compare_exact(&mut store.ctx, &r.value, &value)? == Ordering::Equal {
                    at = Some(j);
                    break;
                }
            }
            match at {
                Some(j) => {
                    roots[j].sections.push(s);
                    if !lazard {
                        roots[j].zeros.push(index);
                    }
                }
                None => roots.push(Root {
                    value,
                    sections: vec![s],
                    zeros: if lazard { Vec::new() } else { vec![index] },
                }),
            }
        }
    }
    {
        let ctx = &mut store.ctx;
        js_sort_by(&mut roots, |a, b| compare_exact(ctx, &a.value, &b.value))?;
    }
    store.ctx.allocate(2 * roots.len() as u64 + 1)?;
    // The stack, in order: sector, section, …, sector (lifted on demand, so a bound level can stop early).
    let count = 2 * roots.len() + 1;
    let parent = Parent {
        sample: &sample,
        signs,
        nullified: &nullified,
        tower: &tower,
    };
    let lift = |store: &mut ExpressionStore, i: usize| -> Result<CadCell, Lift> {
        if i.is_multiple_of(2) {
            let a = if i == 0 { None } else { Some(&roots[i / 2 - 1].value) };
            let b = roots.get(i / 2).map(|r| &r.value);
            sector(store, l, k, &parent, constrained, (a, b))
        } else {
            section(store, l, k, &parent, &roots[i / 2])
        }
    };
    if k > l.free {
        // A bound level: the cell's truth is ∀ (every cell of the stack) or ∃ (some cell), stopping once it is decided.
        let quantifiers = problem.quantifiers.as_deref().unwrap_or(&[]);
        let stop = quantifiers[k - l.free - 1] == Quantifier::Exists;
        let mut value = !stop;
        // W2d (spec §7.2.3): sectors (rational samples) before sections, or sectors only; the verifier's full lifting
        // keeps every cell in order.
        let order: Vec<usize> = if l.sectors_only {
            (0..count).step_by(2).collect()
        } else if l.full {
            (0..count).collect()
        } else if store.ctx.cad().sectors_first {
            (0..count).step_by(2).chain((1..count).step_by(2)).collect()
        } else {
            (0..count).collect()
        };
        for i in order {
            if lift(store, i)?.truth == Some(stop) {
                value = stop;
                if !l.full || l.sectors_only {
                    break;
                }
            }
        }
        return Ok(CadCell {
            level,
            sample: sample.clone(),
            sections,
            truth: Some(value),
            children: None,
        });
    }
    let mut children = Vec::with_capacity(count);
    for i in 0..count {
        children.push(lift(store, i)?);
    }
    Ok(CadCell {
        level,
        sample: sample.clone(),
        sections,
        truth: None,
        children: Some(children),
    })
}

/// The projection a decomposition of `problem` starts from (`full` as in [`decompose`]): with the equational
/// constraint's reduction where [`decompose`] would first try it. Used to rank variable orders.
pub fn first_projection(store: &mut ExpressionStore, problem: &CadProblem, full: bool) -> Res<Projection> {
    let n = problem.n;
    let free = n - problem.quantifiers.as_ref().map_or(0, Vec::len);
    let inputs: Vec<(RPoly, usize)> = problem.atoms.iter().map(|a| (a.poly.clone(), n)).collect();
    let constraint = if n >= 2 && free == n && !full {
        choose_constraint(&mut store.ctx, problem)?
    } else {
        None
    };
    project(
        &mut store.ctx,
        &inputs,
        n,
        constraint.as_ref().map(std::slice::from_ref),
    )
}

/// Dolzmann, Seidl and Sturm's sotd of a projection: the sum of the total degrees of every monomial of every
/// polynomial in every level's set (ISSAC 2004).
pub fn sotd(projection: &Projection) -> u64 {
    let mut total = 0u64;
    for (k, set) in projection.basis.iter().enumerate() {
        for p in set {
            for (e, _) in crate::core::cad::recursive::terms(p, k + 1) {
                total += e.iter().sum::<usize>() as u64;
            }
        }
    }
    total
}

/// The constraint to use: the equation of lowest degree in xₙ among the candidates of level n, primitive in xₙ
/// (`chooseConstraint`).
fn choose_constraint(ctx: &mut Ctx, problem: &CadProblem) -> Res<Option<RPoly>> {
    let mut best: Option<&RPoly> = None;
    for &i in problem.constraints.as_deref().unwrap_or(&[]) {
        let a = &problem.atoms[i];
        if a.op != Op::Eq || true_level(&a.poly, problem.n).0 != problem.n {
            continue;
        }
        let c = content(ctx, &a.poly, problem.n)?;
        if true_level(&c, problem.n - 1).0 > 0 {
            continue;
        }
        if best.is_none_or(|b| degree(&a.poly) < degree(b)) {
            best = Some(&a.poly);
        }
    }
    Ok(best.cloned())
}

/// The cylindrical decomposition of ℝⁿ, partial where the truth is fixed early. With quantifiers, the cells of the
/// free levels carry the quantified formula's truth. `full` lifts every cell to full dimension, without early truth
/// or an equational constraint (a second derivation) (`decompose`); its bound levels lift sectors only where the
/// solver's would (W2d decision 51, `CadSettings::verifier_sectors`). Without `full`, a problem homogeneous in bound
/// variables is first split on them when `CadSettings::homogeneity` is on (`homogeneous::split`, W2d decisions 42
/// and 52; off by default).
/// W2d profile section (feature `profile` only): the work of `decompose`.
pub fn decompose(store: &mut ExpressionStore, problem: &CadProblem, full: bool) -> Res<Decomposition> {
    // W2d (spec §7.2.4): one variable fewer where the bound variables' homogeneity allows; not in the second
    // derivation, which re-checks it.
    if !full
        && store.ctx.cad().homogeneity
        && let Some(p) = crate::core::cad::homogeneous::split(&mut store.ctx, problem)?
    {
        return decompose(store, &p, full);
    }
    #[cfg(feature = "profile")]
    crate::core::profile::open();
    let start = store.ctx.usage().0;
    let r = decompose_profiled(store, problem, full, None);
    #[cfg(feature = "profile")]
    crate::core::profile::close("cad_decompose", store.ctx.usage().0 - start);
    let _ = start;
    r
}

/// The decomposition of the rows on whose cells the polynomials beside them have constant signs too.
pub fn decompose_beside(store: &mut ExpressionStore, problem: &CadProblem, beside: &Beside) -> Res<Decomposition> {
    decompose_profiled(store, problem, false, Some(beside))
}

/// [`decompose_beside`] lifted in full: every cell, no early truth (W3a task 3, the root-counting polynomials).
pub fn decompose_beside_in_full(
    store: &mut ExpressionStore,
    problem: &CadProblem,
    beside: &Beside,
) -> Res<Decomposition> {
    decompose_profiled(store, problem, true, Some(beside))
}

fn decompose_profiled(
    store: &mut ExpressionStore,
    problem: &CadProblem,
    full: bool,
    beside: Option<&Beside>,
) -> Res<Decomposition> {
    let n = problem.n;
    let bound = problem.quantifiers.as_ref().map_or(0, Vec::len);
    demand(
        n >= 1 && bound <= n,
        Code::InvalidInput,
        "a decomposition needs a variable",
    )?;
    let free = n - bound;
    let levels: Vec<(usize, RPoly)> = problem.atoms.iter().map(|a| true_level(&a.poly, n)).collect();
    #[cfg(feature = "profile")]
    crate::core::profile::homogeneity(&problem.atoms.iter().map(|a| &a.poly).collect::<Vec<_>>(), n, free);
    let mut inputs: Vec<(RPoly, usize)> = problem.atoms.iter().map(|a| (a.poly.clone(), n)).collect();
    let polys = beside.map_or(&[][..], |b| b.polys);
    inputs.extend(polys.iter().map(|p| (p.clone(), n)));
    let attempt = |store: &mut ExpressionStore, constraint: Option<&[RPoly]>| -> Result<Decomposition, Lift> {
        let projection = project(&mut store.ctx, &inputs, n, constraint)?;
        let divisors = known_divisors(&mut store.ctx, &levels, &projection)?;
        let l = Lifter {
            beside,
            problem,
            projection: &projection,
            levels: &levels,
            divisors: &divisors,
            free,
            full,
            sectors_only: (!full || store.ctx.cad().verifier_sectors)
                && store.ctx.cad().sectors_only
                && sectors_decide(problem, &levels, free),
        };
        let signs: Vec<Option<i32>> = levels
            .iter()
            .map(|(level, p)| match (level, p) {
                (0, RPoly::Int(v)) => Some(v.signum()),
                _ => None,
            })
            .collect();
        let root = lift_cell(store, &l, 0, Vec::new(), Vec::new(), &signs, Vec::new())?;
        Ok(Decomposition {
            n,
            free,
            projection,
            root,
        })
    };
    let unwrap = |r: Result<Decomposition, Lift>| match r {
        Ok(d) => Ok(d),
        Err(Lift::Error(e)) => Err(e),
        Err(Lift::Nullified) => unreachable!("no equational constraint"),
    };
    // The equational-constraint reduction is for quantifier-free problems (a bound level needs every cell's truth).
    let constraint = if n >= 2 && free == n && !full {
        choose_constraint(&mut store.ctx, problem)?
    } else {
        None
    };
    let Some(constraint) = constraint else {
        return unwrap(attempt(store, None));
    };
    // The answer's ends in the last variable stay among the sections.
    let mut constraints = vec![constraint];
    constraints.extend(polys.iter().filter(|p| degree(p) > 0).cloned());
    match attempt(store, Some(&constraints)) {
        Ok(d) => Ok(d),
        Err(Lift::Error(e)) => Err(e),
        // A curtain: the constraint vanishes identically over a cell, where the reduced projection is not valid.
        Err(Lift::Nullified) => {
            #[cfg(feature = "profile")]
            crate::core::profile::count("constraint_curtain_fallback", 0, true);
            unwrap(attempt(store, None))
        }
    }
}
