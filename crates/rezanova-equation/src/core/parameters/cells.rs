// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! One parameter p: exact cells (port of `core/parameters/cells.ts`, W0C-1 PORT4).
//!
//! Over ℝ the projection — contents in p, leading coefficients, discriminants and pairwise resultants of a coprime
//! square-free basis in x — vanishes only at finitely many real p. On each open cell between them every basis
//! polynomial keeps its degree and its number of distinct real roots, and roots of different polynomials never meet,
//! so the answer is decided at one rational sample and every root in it is named by its place: the j-th real root of
//! the basis polynomial B(x, p), as −c₀/c₁ for degree 1, (−b ∓ √D)/(2a) (sign fixed by sign(a) on the cell) for
//! degree 2, and a parametric root from degree 3. Each critical point is decided exactly (algebraic coefficients).
//! Adjacent pieces whose answers agree merge, so the cases are exact parameter intervals and points with no redundant
//! splits.
//!
//! Over ℂ the projection's complex zeros are the exceptional points; every other p shares one generic answer, decided
//! at a rational sample.
//!
//! A lone root set of the generic complex answer is that set itself, not a union of one member (fixed in both engines
//! in PORT4: the document rejects a one-member union).

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::QQ;
use crate::core::algebra::factor::factor_q;
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::polynomial_division::integer_to_rational;
use crate::core::algebra::rational::{Rational, rational};
use crate::core::decision::rational_form::LeafPoly;
use crate::core::decision::real_set::{Piece, pieces, sorted_distinct};
use crate::core::decision::univariate::{vanishes, zeros_of};
use crate::core::execution::{Code, Ctx, EqError, Res, demand};
use crate::core::insertion::InsertionMap;
use crate::core::parameters::bivariate::{
    BPoly, P, b_expression, content, coprime_basis, deg_x, deriv_x, from_mpoly, lc_x, p_expression, primitive,
    resultant_x, specialize,
};
use crate::core::parameters::specialize::{ParamAtom, Specialized, decide_at, instantiate};
use crate::core::representation::evaluate::{ExactValue, normalize_value};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Condition, ConditionKind, Domain, RelationProblem};
use crate::core::representation::solution_set::{
    Case, Endpoint, Point, PointValue, RootValue, SolutionSet, compare_values, finite_set, normalize_set, set_key,
    union_set, value_expression,
};

/// A case: conditions on the parameters and the set under them.
pub type ParamCase = Case;

/// The cases, or why there are none.
#[derive(Clone, Debug)]
pub enum CellsResult {
    /// The cases.
    Cases(Vec<ParamCase>),
    /// The refusal's reason.
    Refused(String),
}

fn fail<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::VerificationFailed,
        reason,
    })
}

fn leaf(p: &P) -> LeafPoly {
    LeafPoly::Rational(p.clone())
}

/// `QX.isZero`.
fn zero_p(ctx: &mut Ctx, p: &P) -> Res<bool> {
    ctx.tick(1)?;
    Ok(p.is_empty())
}

/// The coprime basis in x and the projection polynomials in p (`projection`).
pub struct Projection {
    /// The basis.
    pub basis: Vec<BPoly>,
    /// The projection polynomials of positive degree.
    pub polys: Vec<P>,
}

/// W2c: the irreducible factors over ℚ of a primitive part (integer coefficients, positive degree in x), each in
/// `bivariate::primitive`'s canonical form; past the cap, the part itself as before.
fn irreducible_x(ctx: &mut Ctx, pp: &[P]) -> Res<Vec<BPoly>> {
    // As a level-2 polynomial over ℤ: x₁ = p, x₂ = x.
    let mut list = Vec::new();
    for (i, c) in pp.iter().enumerate() {
        for (j, q) in c.iter().enumerate() {
            if !q.num.is_zero() {
                demand(
                    q.den.is_one(),
                    Code::VerificationFailed,
                    "a primitive part with a denominator",
                )?;
                list.push((vec![j, i], q.num.clone()));
            }
        }
    }
    let r = crate::core::algebra::multivariate::build(ctx, list, 2)?;
    let Some(f) = crate::core::algebra::factor_multivariate::factor_capped(ctx, &r, 2)? else {
        return Ok(vec![pp.to_vec()]);
    };
    if f.factors.len() < 2 {
        return Ok(vec![pp.to_vec()]);
    }
    let mut out = Vec::with_capacity(f.factors.len());
    for (g, _) in f.factors {
        let mut b: BPoly = Vec::new();
        for (e, c) in crate::core::algebra::recursive::terms(&g, 2) {
            let (j, i) = (e[0], e[1]);
            if b.len() <= i {
                b.resize(i + 1, Vec::new());
            }
            if b[i].len() <= j {
                b[i].resize(j + 1, Rational::integer(BigInt::ZERO));
            }
            b[i][j] = rational(ctx, c, BigInt::ONE)?;
        }
        demand(
            deg_x(&b) > 0,
            Code::VerificationFailed,
            "a factor of a primitive part free of x",
        )?;
        out.push(primitive(ctx, &b)?);
    }
    Ok(out)
}

/// The projection of the atoms (`projection`).
pub fn projection(ctx: &mut Ctx, atoms: &[ParamAtom]) -> Res<Projection> {
    let mut polys: Vec<P> = Vec::new();
    let mut prims: Vec<BPoly> = Vec::new();
    for a in atoms {
        let b = from_mpoly(ctx, &a.poly, 0, 1)?;
        if b.is_empty() {
            continue;
        }
        polys.push(content(ctx, &b)?);
        let pp = primitive(ctx, &b)?;
        if deg_x(&pp) > 0 {
            #[cfg(feature = "profile")]
            {
                let mut terms = Vec::new();
                for (i, c) in pp.iter().enumerate() {
                    for (j, q) in c.iter().enumerate() {
                        if !q.num.is_zero() {
                            terms.push((vec![i, j], q.clone()));
                        }
                    }
                }
                crate::core::profile::shape("cells", 0, &terms);
            }
            prims.extend(irreducible_x(ctx, &pp)?);
        }
    }
    let basis = coprime_basis(ctx, &prims)?;
    for (i, b) in basis.iter().enumerate() {
        polys.push(lc_x(b).clone());
        if deg_x(b) >= 2 {
            let d = deriv_x(ctx, b)?;
            polys.push(resultant_x(ctx, b, &d)?);
        }
        for prior in &basis[..i] {
            polys.push(resultant_x(ctx, prior, b)?);
        }
    }
    for f in &polys {
        demand(
            !zero_p(ctx, f)?,
            Code::VerificationFailed,
            "a vanishing projection polynomial",
        )?;
    }
    let mut kept = Vec::with_capacity(polys.len());
    for f in polys {
        ctx.tick(1)?;
        if poly::degree(&f) > 0 {
            kept.push(f);
        }
    }
    Ok(Projection { basis, polys: kept })
}

struct Factor {
    q: P,
    z: Vec<BigInt>,
}

/// Distinct irreducible factors over ℚ of the projection polynomials (`factorsOf`).
fn factors_of(ctx: &mut Ctx, polys: &[P]) -> Res<Vec<Factor>> {
    let mut by_key: InsertionMap<String, Factor> = InsertionMap::new();
    for f in polys {
        for (factor, _) in factor_q(ctx, f)?.factors {
            let key = factor.iter().map(BigInt::to_string).collect::<Vec<_>>().join(",");
            let q = integer_to_rational(ctx, &factor)?;
            by_key.insert(key, Factor { q, z: factor });
        }
    }
    Ok(by_key.into_entries().into_iter().map(|(_, v)| v).collect())
}

// ---- naming roots ----

fn coefficients(store: &mut ExpressionStore, b: &BPoly, p: &str) -> Res<Vec<ExprId>> {
    let mut c = Vec::with_capacity(b.len());
    for v in b {
        c.push(p_expression(store, v, p)?);
    }
    Ok(c)
}

/// (−c₁ ± √(c₁² − 4c₂c₀))/(2c₂) with the given sign.
fn quadratic(store: &mut ExpressionStore, c: &[ExprId], sign: i64) -> Res<ExprId> {
    let b2 = store.mul(&[c[1], c[1]])?;
    let four = store.integer(4u64)?;
    let ac = store.mul(&[four, c[2], c[0]])?;
    let d = store.sub(b2, ac)?;
    let n = store.neg(c[1])?;
    let k = store.integer(BigInt::from(sign))?;
    let sq = store.sqrt(d)?;
    let m = store.mul(&[k, sq])?;
    let num = store.add(&[n, m])?;
    let two = store.integer(2u64)?;
    let den = store.mul(&[two, c[2]])?;
    store.div(num, den)
}

fn linear(store: &mut ExpressionStore, c: &[ExprId]) -> Res<ExprId> {
    let n = store.neg(c[0])?;
    store.div(n, c[1])
}

fn root_form(
    store: &mut ExpressionStore,
    b: &BPoly,
    x: &str,
    p: &str,
    index: usize,
    count: usize,
    lc_sign: i32,
) -> Res<PointValue> {
    let c = coefficients(store, b, p)?;
    if deg_x(b) == 1 {
        return Ok(PointValue::Expression(linear(store, &c)?));
    }
    if deg_x(b) == 2 && count == 2 {
        let sign = (if index == 1 { -1 } else { 1 }) * i64::from(lc_sign);
        return Ok(PointValue::Expression(quadratic(store, &c, sign)?));
    }
    // A binomial cₙ·xⁿ + c₀ (n ≥ 3): its real roots are ±r with r = (−c₀/cₙ)^{1/n} (the real odd root for odd n: one
    // root; for even n, −r < r when there are two, and r = 0 when there is one).
    let n = deg_x(b) as usize;
    let mut binomial = n >= 3;
    if binomial {
        for v in &b[1..n] {
            if !zero_p(&mut store.ctx, v)? {
                binomial = false;
                break;
            }
        }
    }
    if binomial {
        let nc = store.neg(c[0])?;
        let q = store.div(nc, c[n])?;
        let e = rational(&mut store.ctx, BigInt::ONE, BigInt::from(n as u64))?;
        let en = store.number(e)?;
        let r = store.pow(q, en)?;
        let id = if n.is_multiple_of(2) && count == 2 && index == 1 {
            store.neg(r)?
        } else {
            r
        };
        return Ok(PointValue::Expression(id));
    }
    Ok(PointValue::Root(Box::new(RootValue {
        poly: b_expression(store, b, x, p)?,
        variable: x.to_string(),
        index,
        lo: None,
        hi: None,
    })))
}

struct Spec {
    roots: Vec<ExactValue>,
    lc_sign: i32,
}

/// Name every value of a set decided at p = t by its place among the basis roots (real cells) (`nameReal`).
fn name_real(
    store: &mut ExpressionStore,
    set: &SolutionSet,
    basis: &[BPoly],
    t: &Rational,
    x: &str,
    p: &str,
) -> Res<SolutionSet> {
    let mut spec = Vec::with_capacity(basis.len());
    for b in basis {
        let poly = specialize(&mut store.ctx, b, t)?;
        let zs = zeros_of(store, &leaf(&poly), Domain::Real)?;
        let roots = sorted_distinct(store, &zs)?;
        store.ctx.tick(1)?;
        let lc = poly::leading(&poly)?;
        spec.push(Spec {
            roots,
            lc_sign: lc.num.signum(),
        });
    }
    let name = |store: &mut ExpressionStore, v: &PointValue| -> Res<PointValue> {
        for (k, s) in spec.iter().enumerate() {
            for (i, r) in s.roots.iter().enumerate() {
                if compare_values(store, &PointValue::from(r.clone()), v)? == Ordering::Equal {
                    return root_form(store, &basis[k], x, p, i + 1, s.roots.len(), s.lc_sign);
                }
            }
        }
        fail("a solution value is not a root of the basis")
    };
    let end = |store: &mut ExpressionStore, e: &Endpoint| -> Res<Endpoint> {
        Ok(match e {
            Endpoint::Infinity(_) => e.clone(),
            Endpoint::Value(v) => Endpoint::Value(name(store, v)?),
        })
    };
    match set {
        SolutionSet::Finite { variables, points } => {
            let mut named = Vec::with_capacity(points.len());
            for pt in points {
                let mut q = Vec::with_capacity(pt.len());
                for v in pt {
                    q.push(end(store, &Endpoint::Value(v.clone())).map(|e| match e {
                        Endpoint::Value(v) => v,
                        Endpoint::Infinity(_) => unreachable!("a value"),
                    })?);
                }
                named.push(q);
            }
            let f = finite_set(variables, named)?;
            normalize_set(store, &f, Domain::Real)
        }
        SolutionSet::Intervals { variables, intervals } => {
            let mut out = Vec::with_capacity(intervals.len());
            for i in intervals {
                let mut j = i.clone();
                j.lo = end(store, &i.lo)?;
                j.hi = end(store, &i.hi)?;
                out.push(j);
            }
            Ok(SolutionSet::Intervals {
                variables: variables.clone(),
                intervals: out,
            })
        }
        _ => fail("unexpected set over ℝ"),
    }
}

fn exact(v: &PointValue) -> Res<ExactValue> {
    match v {
        PointValue::Rational(q) => Ok(ExactValue::Rational(q.clone())),
        PointValue::Algebraic { root, .. } => Ok(ExactValue::Algebraic((**root).clone())),
        _ => fail("a solution value is not a root of the basis"),
    }
}

/// Over ℂ: a generic set is a union of whole root sets of basis polynomials (`nameComplex`).
fn name_complex(
    store: &mut ExpressionStore,
    set: &SolutionSet,
    basis: &[BPoly],
    t: &Rational,
    x: &str,
    p: &str,
) -> Res<Result<SolutionSet, String>> {
    let pts: &[Point] = match set {
        SolutionSet::Finite { points, .. } => points,
        SolutionSet::Cofinite { except, .. } => except,
        _ => &[],
    };
    let mut hits: InsertionMap<usize, usize> = InsertionMap::new();
    for pt in pts {
        let v = exact(&pt[0])?;
        let mut k = None;
        for (i, b) in basis.iter().enumerate() {
            let s = specialize(&mut store.ctx, b, t)?;
            if vanishes(store, &leaf(&s), &v)? {
                k = Some(i);
                break;
            }
        }
        demand(
            k.is_some(),
            Code::VerificationFailed,
            "a solution value is not a root of the basis",
        )?;
        let k = k.unwrap_or(0);
        let n = hits.get(&k).copied().unwrap_or(0);
        hits.insert(k, n + 1);
    }
    let mut sorted = hits.into_entries();
    sorted.sort_by_key(|(k, _)| *k);
    let mut points: Vec<Point> = Vec::new();
    let mut root_sets: Vec<SolutionSet> = Vec::new();
    let cofinite = matches!(set, SolutionSet::Cofinite { .. });
    for (k, n) in sorted {
        let b = &basis[k];
        demand(
            n as isize == deg_x(b),
            Code::VerificationFailed,
            "a basis polynomial contributes only some of its roots",
        )?;
        if deg_x(b) <= 2 {
            for j in 1..=deg_x(b) as usize {
                points.push(vec![complex_form(store, b, p, j)?]);
            }
        } else if cofinite {
            return Ok(Err(
                "excluding the roots of a parametric polynomial of degree ≥ 3 over ℂ".to_string(),
            ));
        } else {
            root_sets.push(SolutionSet::RootSet {
                variables: vec![x.to_string()],
                poly: b_expression(store, b, x, p)?,
            });
        }
    }
    let xs = vec![x.to_string()];
    if cofinite {
        let c = SolutionSet::Cofinite {
            variables: xs,
            except: points,
        };
        return Ok(Ok(normalize_set(store, &c, Domain::Complex)?));
    }
    if root_sets.is_empty() {
        let f = finite_set(&xs, points)?;
        return Ok(Ok(normalize_set(store, &f, Domain::Complex)?));
    }
    let mut parts = Vec::with_capacity(root_sets.len() + 1);
    if !points.is_empty() {
        parts.push(finite_set(&xs, points)?);
    }
    parts.extend(root_sets);
    Ok(Ok(if parts.len() == 1 {
        parts.remove(0)
    } else {
        union_set(parts)?
    }))
}

fn complex_form(store: &mut ExpressionStore, b: &BPoly, p: &str, j: usize) -> Res<PointValue> {
    let c = coefficients(store, b, p)?;
    if deg_x(b) == 1 {
        return Ok(PointValue::Expression(linear(store, &c)?));
    }
    Ok(PointValue::Expression(quadratic(
        store,
        &c,
        if j == 1 { -1 } else { 1 },
    )?))
}

// ---- decisions ----

fn same(store: &mut ExpressionStore, a: Option<&SolutionSet>, b: &SolutionSet) -> Res<bool> {
    let Some(a) = a else {
        return Ok(false);
    };
    Ok(set_key(store, a)? == set_key(store, b)?)
}

fn values_of(p: &str, e: ExprId) -> BTreeMap<String, ExprId> {
    BTreeMap::from([(p.to_string(), e)])
}

struct Group {
    from: usize,
    to: usize,
    set: SolutionSet,
    holes: Vec<usize>,
}

/// One parameter by exact cells (`decideCells`).
pub fn decide_cells(store: &mut ExpressionStore, problem: &RelationProblem, atoms: &[ParamAtom]) -> Res<CellsResult> {
    let x = problem.targets[0].clone();
    let p = problem.parameters[0].clone();
    let ps = store.symbol(&p)?;
    let Projection { basis, polys } = projection(&mut store.ctx, atoms)?;
    let at = |store: &mut ExpressionStore, e: ExprId| decide_at(store, problem, &values_of(&p, e));
    let check = |store: &mut ExpressionStore, symbolic: &SolutionSet, e: ExprId, decided: &SolutionSet| -> Res<()> {
        let inst = instantiate(store, symbolic, &values_of(&p, e), problem.domain)?;
        demand(
            same(store, inst.as_ref(), decided)?,
            Code::VerificationFailed,
            "a named answer differs from its sample",
        )
    };

    if problem.domain == Domain::Complex {
        let factors = factors_of(&mut store.ctx, &polys)?;
        let mut n: i64 = 0;
        let mut t = rational(&mut store.ctx, BigInt::ZERO, BigInt::ONE)?;
        loop {
            let mut any = false;
            for f in &factors {
                if poly::evaluate::<QQ>(&mut store.ctx, &f.q, &t)?.num.is_zero() {
                    any = true;
                    break;
                }
            }
            if !any {
                break;
            }
            let v = if n % 2 == 1 { (n + 1) / 2 } else { -n / 2 };
            t = rational(&mut store.ctx, BigInt::from(v), BigInt::ONE)?;
            n += 1;
        }
        let te = store.number(t.clone())?;
        let generic = match at(store, te)? {
            Specialized::Refused(r) => return Ok(CellsResult::Refused(r)),
            Specialized::Set(s) => s,
        };
        let named = match name_complex(store, &generic, &basis, &t, &x, &p)? {
            Err(r) => return Ok(CellsResult::Refused(r)),
            Ok(s) => s,
        };
        let te = store.number(t.clone())?;
        check(store, &named, te, &generic)?;
        let mut cases: Vec<ParamCase> = Vec::new();
        let mut kept: Vec<Condition> = Vec::new();
        for f in &factors {
            let mut points: Vec<ParamCase> = Vec::new();
            for root in store.roots.roots(&mut store.ctx, &f.z)? {
                let c = value_expression(store, &PointValue::from(normalize_value(root)))?;
                let d = match at(store, c)? {
                    Specialized::Refused(r) => return Ok(CellsResult::Refused(r)),
                    Specialized::Set(s) => s,
                };
                points.push(ParamCase {
                    conditions: vec![Condition::binary(ConditionKind::Equal, ps, c)],
                    set: d,
                });
            }
            let mut all_same = true;
            for pc in &points {
                let other = pc.conditions[0].other.expect("an equality");
                let inst = instantiate(store, &named, &values_of(&p, other), Domain::Complex)?;
                if !same(store, inst.as_ref(), &pc.set)? {
                    all_same = false;
                    break;
                }
            }
            if all_same {
                continue;
            }
            kept.push(Condition::unary(ConditionKind::Nonzero, p_expression(store, &f.q, &p)?));
            cases.extend(points);
        }
        let mut out = vec![ParamCase {
            conditions: kept,
            set: named,
        }];
        out.extend(cases);
        return Ok(CellsResult::Cases(out));
    }

    let mut zs = Vec::new();
    for f in &polys {
        zs.extend(zeros_of(store, &leaf(f), Domain::Real)?);
    }
    let critical = sorted_distinct(store, &zs)?;
    let parts = pieces(store, &critical)?;
    let mut sets: Vec<SolutionSet> = Vec::with_capacity(parts.len());
    for piece in &parts {
        let e = match piece {
            Piece::Open(sample) => store.number(sample.clone())?,
            Piece::Point(v) => value_expression(store, &PointValue::from(v.clone()))?,
        };
        let d = match at(store, e)? {
            Specialized::Refused(r) => return Ok(CellsResult::Refused(r)),
            Specialized::Set(s) => s,
        };
        let Piece::Open(sample) = piece else {
            sets.push(d);
            continue;
        };
        let named = name_real(store, &d, &basis, sample, &x, &p)?;
        check(store, &named, e, &d)?;
        sets.push(named);
    }
    // Merge: a point joins a neighbouring cell whose named answer, instantiated there, is its answer.
    let mut groups: Vec<Group> = vec![Group {
        from: 0,
        to: 0,
        set: sets[0].clone(),
        holes: Vec::new(),
    }];
    let mut i = 1;
    while i < parts.len() {
        let c = value_expression(store, &PointValue::from(critical[(i - 1) >> 1].clone()))?;
        let values = values_of(&p, c);
        let last = groups.len() - 1;
        let next = sets[i + 1].clone();
        let li = instantiate(store, &groups[last].set, &values, Domain::Real)?;
        let left = same(store, li.as_ref(), &sets[i])?;
        let ri = instantiate(store, &next, &values, Domain::Real)?;
        let right = same(store, ri.as_ref(), &sets[i])?;
        if left && set_key(store, &groups[last].set)? == set_key(store, &next)? {
            groups[last].to = i + 1;
        } else if left {
            groups[last].to = i;
            groups.push(Group {
                from: i + 1,
                to: i + 1,
                set: next,
                holes: Vec::new(),
            });
        } else if right {
            groups.push(Group {
                from: i,
                to: i + 1,
                set: next,
                holes: Vec::new(),
            });
        } else if groups[last].to == i - 1 && set_key(store, &groups[last].set)? == set_key(store, &next)? {
            // The same answer on both sides of an exceptional point: one case with p ≠ c, and the point its own case.
            groups.push(Group {
                from: i,
                to: i,
                set: sets[i].clone(),
                holes: Vec::new(),
            });
            groups[last].to = i + 1;
            groups[last].holes.push((i - 1) >> 1);
            let g = groups.remove(last);
            groups.push(g);
        } else {
            groups.push(Group {
                from: i,
                to: i,
                set: sets[i].clone(),
                holes: Vec::new(),
            });
            groups.push(Group {
                from: i + 1,
                to: i + 1,
                set: next,
                holes: Vec::new(),
            });
        }
        i += 2;
    }
    let cut = |store: &mut ExpressionStore, k: usize| value_expression(store, &PointValue::from(critical[k].clone()));
    let mut cases = Vec::with_capacity(groups.len());
    for g in groups {
        if g.from == g.to && g.from % 2 == 1 {
            let c = cut(store, (g.from - 1) >> 1)?;
            cases.push(ParamCase {
                conditions: vec![Condition::binary(ConditionKind::Equal, ps, c)],
                set: g.set,
            });
            continue;
        }
        let mut conditions = Vec::new();
        if g.from > 0 {
            conditions.push(if g.from % 2 == 1 {
                let c = cut(store, (g.from - 1) >> 1)?;
                Condition::unary(ConditionKind::Nonnegative, store.sub(ps, c)?)
            } else {
                let c = cut(store, (g.from >> 1) - 1)?;
                Condition::unary(ConditionKind::Positive, store.sub(ps, c)?)
            });
        }
        if g.to < parts.len() - 1 {
            conditions.push(if g.to % 2 == 1 {
                let c = cut(store, (g.to - 1) >> 1)?;
                Condition::unary(ConditionKind::Nonnegative, store.sub(c, ps)?)
            } else {
                let c = cut(store, g.to >> 1)?;
                Condition::unary(ConditionKind::Positive, store.sub(c, ps)?)
            });
        }
        for h in g.holes {
            let c = cut(store, h)?;
            conditions.push(Condition::binary(ConditionKind::NotEqual, ps, c));
        }
        cases.push(ParamCase { conditions, set: g.set });
    }
    Ok(CellsResult::Cases(cases))
}
