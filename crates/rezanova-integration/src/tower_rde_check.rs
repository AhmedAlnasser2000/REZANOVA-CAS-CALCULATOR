// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L5 (PORT3 G5a): the independent verifier of the recursive Risch differential equation and recursive limited
//! integration (ports of `verifyRecursiveHomogeneousReductionFrames`, `verifyRecursiveParametricRdeFrames`,
//! `verifyRecursiveLimitedIntegrationFrames`, `verifyRecursiveDegreeBoundFrames`,
//! `verifyRecursivePolynomialSolutionFrames` and the compact wrappers' verifiers).
//!
//! It never runs a producer: each answer's evidence is checked by identities (the reductions by
//! [`crate::tower_rde::check`], SPDE and the coefficient equations replayed by [`crate::tower_spde`], memberships and
//! resonances by [`crate::tower_relations::check`], the Q(x) base by PORT3 G2a's verifiers, systems over Q by their
//! eliminations or rank blocks). The nested answers it relies on (the degree bound's limited integration one level down,
//! the level below's homogeneous family for a coefficient of t^k, a parametric family's homogeneous family) are checked
//! as separate work items on an explicit list, each answer object with its inputs once, so nothing recurses with the
//! tower's height.

use alloc::collections::BTreeSet;
use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::coefficients::verify_descent;
use crate::compact::verify_compact;
use crate::conditions::verify_conditions;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::linear::{LinearSystem, verify_linear_solution};
use crate::param_rde::verify_parametric_rde;
use crate::poly::Poly;
use crate::rational::Rational;
use crate::tower::{Element, Kind, Tower};
use crate::tower_field::{level_ring, value};
use crate::tower_poles::verify_constant;
use crate::tower_rde::{
    RdePair, native_combination, verify_denominator_bound, verify_normalization, verify_polynomial_equation,
    verify_rde_pair,
};
use crate::tower_rde_solve::{
    DegreeBound, Homogeneous, HomogeneousRoute, Limited, Parametric, QSolution, Solution, bound_of, checked_basis,
    combine_pair, degree_data, independence_system, limited_sources, parametric_sources, projection_system,
    read_compact, read_exact, slice_system,
};
use crate::tower_relations::{from_qx, qx, to_qx, verify_membership, verify_resonance};
use crate::tower_spde::{
    CoefficientStep, PolynomialSolution, apply_corrections, coefficient_at, initial, max_degree, monomial, remap,
    replay_finish, replay_spde, scalar_equation, verify_constraint, verify_corrections,
};

const FAIL: Code = Code::VerificationFailed;

/// A claim to check: an answer with the request it answers.
enum Item<'a> {
    Homogeneous(usize, Element, Vec<Element>, &'a Homogeneous),
    Parametric(usize, (Element, Element, Vec<Element>), &'a Parametric),
    Limited(usize, Element, Vec<Element>, &'a Limited),
    Degree(
        usize,
        (Poly<Element>, Poly<Element>, Vec<Poly<Element>>),
        &'a DegreeBound,
    ),
    Polynomial(
        usize,
        (Poly<Element>, Poly<Element>, Vec<Poly<Element>>, i64),
        &'a PolynomialSolution,
    ),
}

/// What an item is checked once by: its kind, the answer's address, the height and the inputs.
type Seen = BTreeSet<(u8, usize, usize, Vec<Element>)>;

fn key(item: &Item<'_>) -> (u8, usize, usize, Vec<Element>) {
    let address = |p: *const ()| p as usize;
    match item {
        Item::Homogeneous(h, a, f, e) => (
            0,
            address(*e as *const Homogeneous as *const ()),
            *h,
            core::iter::once(a).chain(f).cloned().collect(),
        ),
        Item::Parametric(h, (a, b, f), e) => (
            1,
            address(*e as *const Parametric as *const ()),
            *h,
            [a, b].into_iter().chain(f).cloned().collect(),
        ),
        Item::Limited(h, f, g, e) => (
            2,
            address(*e as *const Limited as *const ()),
            *h,
            core::iter::once(f).chain(g).cloned().collect(),
        ),
        Item::Degree(h, _, e) => (3, address(*e as *const DegreeBound as *const ()), *h, Vec::new()),
        Item::Polynomial(h, _, e) => (4, address(*e as *const PolynomialSolution as *const ()), *h, Vec::new()),
    }
}

/// Checks a claim and every claim it relies on.
fn run(ctx: &mut Ctx, tower: &Tower, root: Item<'_>) -> Res<()> {
    let mut pending = vec![root];
    let mut seen = Seen::new();
    while let Some(item) = pending.pop() {
        ctx.tick(1)?;
        if !seen.insert(key(&item)) {
            continue;
        }
        match item {
            Item::Homogeneous(h, a, f, e) => homogeneous(ctx, tower, (h, &a, &f), e, &mut pending)?,
            Item::Parametric(h, (a, b, f), e) => parametric(ctx, tower, (h, &a, &b, &f), e, &mut pending)?,
            Item::Limited(h, f, g, e) => limited(ctx, tower, (h, &f, &g), e, &mut pending)?,
            Item::Degree(h, (a, b, c), e) => degree(ctx, tower, (h, &a, &b, &c), e, &mut pending)?,
            Item::Polynomial(h, (a, b, c, n), e) => polynomial(ctx, tower, (h, &a, &b, &c, n), e, &mut pending)?,
        }
    }
    Ok(())
}

/// Checks a homogeneous family (`verifyRecursiveHomogeneousReduction` and the independence).
fn homogeneous<'a>(
    ctx: &mut Ctx,
    tower: &Tower,
    (h, a, forcing): (usize, &Element, &[Element]),
    e: &'a Homogeneous,
    pending: &mut Vec<Item<'a>>,
) -> Res<()> {
    let zero = tower.zero(h);
    let expected: Vec<(Vec<Rational>, Element)> = match (&e.route, h) {
        (HomogeneousRoute::Rational(p), 1) => {
            demand(e.degree.is_none(), FAIL, "homogeneous rational route")?;
            let q = qx()?;
            let qa = to_qx(ctx, &q, a)?;
            let mut qf = Vec::with_capacity(forcing.len());
            for f in forcing {
                qf.push(to_qx(ctx, &q, f)?);
            }
            verify_parametric_rde(ctx, &q, &qa, &q.zero(), &qf, p)?;
            let Some((particular, directions)) = &p.family else {
                return fail(FAIL, "homogeneous base equation consistency");
            };
            demand(
                particular.value == q.zero() && particular.coefficients.iter().all(Rational::is_zero),
                FAIL,
                "homogeneous base particular origin",
            )?;
            let mut out = Vec::with_capacity(directions.len());
            for d in directions {
                out.push((d.coefficients.clone(), from_qx(ctx, tower, &d.value)?));
            }
            out
        }
        (HomogeneousRoute::Recursive(red), 2..) => {
            verify_normalization(ctx, tower, h, a, forcing, &red.normalization)?;
            let n = &red.normalization;
            verify_denominator_bound(ctx, tower, h, &n.coefficient, &n.forcing, &red.denominator)?;
            let u = &red.denominator.denominator;
            verify_polynomial_equation(ctx, tower, h, &n.coefficient, &n.forcing, u, &red.equation)?;
            let Some(d) = &e.degree else {
                return fail(FAIL, "homogeneous recursive degree bound");
            };
            let eq = &red.equation;
            let polynomial = (eq.a.clone(), eq.b.clone(), eq.c.clone());
            pending.push(Item::Degree(h, polynomial.clone(), d));
            let (pa, pb, pc) = polynomial;
            pending.push(Item::Polynomial(h, (pa, pb, pc, d.bound as i64), &red.polynomial));
            let r = level_ring(tower, h)?;
            let uv = value(ctx, &r, h, u)?;
            let divisor = tower.mul(ctx, h, &n.gauge, &uv)?;
            let mut out = Vec::with_capacity(red.polynomial.basis.len());
            for p in &red.polynomial.basis {
                out.push((p.coefficients.clone(), tower.div(ctx, h, &p.value, &divisor)?));
            }
            out
        }
        _ => return fail(FAIL, "homogeneous route"),
    };
    demand(
        expected.len() == e.basis.len(),
        FAIL,
        "homogeneous complete paired basis",
    )?;
    for ((coefficients, v), p) in expected.iter().zip(&e.basis) {
        demand(
            p.value == *v && p.coefficients == *coefficients,
            FAIL,
            "homogeneous native family reconstruction",
        )?;
        verify_rde_pair(ctx, tower, h, a, &zero, forcing, p)?;
    }
    let system = independence_system(ctx, tower, h, forcing.len(), &e.basis)?;
    verify_descent(ctx, tower, h, &system, &e.independence)?;
    verify_linear_solution(ctx, &RationalField, &e.independence.system, &e.independent)?;
    demand(
        read_exact(&e.independent).0.is_some_and(|(_, n)| n.is_empty()),
        FAIL,
        "paired solution independence",
    )
}

/// Checks a solution over Q by its evidence, exact or compact as the claim says.
fn solution(
    ctx: &mut Ctx,
    system: &LinearSystem<Rational>,
    e: &QSolution,
    compact: bool,
) -> Res<(Option<Solution>, Vec<usize>)> {
    match (e, compact) {
        (QSolution::Exact(s), false) => {
            verify_linear_solution(ctx, &RationalField, system, s)?;
            Ok(read_exact(s))
        }
        (QSolution::Compact(s), true) => {
            verify_compact(ctx, system, s)?;
            Ok(read_compact(s))
        }
        _ => fail(FAIL, "solution evidence kind"),
    }
}

/// Checks a parametric family (`verifyRecursiveParametricRde`, `verifyCompactRecursiveParametricRde`).
fn parametric<'a>(
    ctx: &mut Ctx,
    tower: &Tower,
    (h, a, b, forcing): (usize, &Element, &Element, &[Element]),
    e: &'a Parametric,
    pending: &mut Vec<Item<'a>>,
) -> Res<()> {
    let all: Vec<Element> = core::iter::once(b).chain(forcing).cloned().collect();
    pending.push(Item::Homogeneous(h, a.clone(), all, &e.homogeneous));
    let hom = &e.homogeneous;
    let compact = e.independent.is_some();
    if let Some(independent) = &e.independent {
        verify_compact(ctx, &hom.independence.system, independent)?;
        demand(
            read_compact(independent).0.is_some_and(|(_, n)| n.is_empty()),
            FAIL,
            "compact paired differential/coefficient independence",
        )?;
    }
    let (slice, _) = solution(ctx, &slice_system(&hom.basis), &e.slice, compact)?;
    let zero = tower.zero(h);
    match (slice, &e.family) {
        (None, None) => {}
        (Some((particular, nullspace)), Some(family)) => {
            let p = combine_pair(ctx, tower, h, &hom.basis, &particular, forcing.len())?;
            demand(p == family.particular, FAIL, "recursive affine family mapping")?;
            verify_rde_pair(ctx, tower, h, a, b, forcing, &p)?;
            demand(
                nullspace.len() == family.directions.len(),
                FAIL,
                "recursive affine family coverage",
            )?;
            for (v, d) in nullspace.iter().zip(&family.directions) {
                let expected = combine_pair(ctx, tower, h, &hom.basis, v, forcing.len())?;
                demand(expected == *d, FAIL, "recursive affine direction mapping")?;
                verify_rde_pair(ctx, tower, h, a, &zero, forcing, d)?;
            }
        }
        _ => return fail(FAIL, "recursive parametric outcome"),
    }
    let sources = parametric_sources(ctx, tower, h, (a, b, forcing), e.family.as_ref())?;
    verify_conditions(ctx, tower, h, &sources, &e.conditions)
}

/// Checks limited integration (`verifyRecursiveLimitedIntegration`, `verifyRecursiveLimitedFamilyMapping`).
fn limited<'a>(
    ctx: &mut Ctx,
    tower: &Tower,
    (h, f, generators): (usize, &Element, &[Element]),
    e: &'a Limited,
    pending: &mut Vec<Item<'a>>,
) -> Res<()> {
    let zero = tower.zero(h);
    pending.push(Item::Parametric(
        h,
        (zero.clone(), f.clone(), generators.to_vec()),
        &e.rde,
    ));
    let compact = e.rde.independent.is_some();
    match (&e.rde.family, &e.family, &e.projection) {
        (None, None, None) => demand(e.normalized.is_empty(), FAIL, "recursive limited negative coverage")?,
        (Some(original), Some(family), Some(projection)) => {
            demand(
                e.normalized.len() == original.directions.len() + 1,
                FAIL,
                "complete limited representative coverage",
            )?;
            let originals = core::iter::once(&original.particular).chain(&original.directions);
            for (i, (o, (extraction, pair))) in originals.zip(&e.normalized).enumerate() {
                verify_constant(ctx, tower, h, &o.value, extraction)?;
                let c = tower.rational(ctx, h, &extraction.constant)?;
                demand(
                    pair.value == tower.sub(ctx, h, &o.value, &c)?
                        && pair.coefficients == o.coefficients
                        && pair.derivative == o.derivative,
                    FAIL,
                    "recursive limited representative map",
                )?;
                let initial = if i == 0 { f } else { &zero };
                verify_rde_pair(ctx, tower, h, &zero, initial, generators, pair)?;
            }
            let system = projection_system(generators.len(), &original.directions);
            let (found, pivots) = solution(ctx, &system, projection, compact)?;
            let Some((_, nullspace)) = found else {
                return fail(FAIL, "limited projected family completeness");
            };
            let values: Vec<Element> = e.normalized[1..].iter().map(|(_, p)| p.value.clone()).collect();
            for v in &nullspace {
                demand(
                    tower.is_zero(&native_combination(ctx, tower, h, &values, v)?),
                    FAIL,
                    "pure constant freedom after normalization",
                )?;
            }
            let selected: Vec<&RdePair> = core::iter::once(&e.normalized[0].1)
                .chain(pivots.iter().filter_map(|&i| e.normalized.get(i + 1).map(|(_, p)| p)))
                .collect();
            let actual: Vec<&RdePair> = core::iter::once(&family.particular).chain(&family.directions).collect();
            demand(
                selected.len() == pivots.len() + 1 && selected == actual,
                FAIL,
                "limited paired family selection",
            )?;
        }
        _ => return fail(FAIL, "recursive limited outcome"),
    }
    let sources = limited_sources(ctx, tower, h, (f, generators), e.family.as_ref())?;
    verify_conditions(ctx, tower, h, &sources, &e.conditions)
}

/// Checks a degree bound (`verifyRecursiveDegreeBound`).
fn degree<'a>(
    ctx: &mut Ctx,
    tower: &Tower,
    (h, a, b, c): (usize, &Poly<Element>, &Poly<Element>, &[Poly<Element>]),
    e: &'a DegreeBound,
    pending: &mut Vec<Item<'a>>,
) -> Res<()> {
    let d = degree_data(ctx, tower, h, (a, b, c))?;
    demand(e.baseline == d.baseline, FAIL, "complete infinity forcing bound")?;
    if d.dominant || (!d.hyp && d.db < d.da - 1) {
        demand(
            e.membership.is_none() && e.limited.is_none() && e.hyper.is_none(),
            FAIL,
            "dominant infinity certificate",
        )?;
    } else if d.hyp {
        let Some(hyper) = &e.hyper else {
            return fail(FAIL, "hyperexponential infinity coverage");
        };
        demand(
            e.membership.is_none() && e.limited.is_none(),
            FAIL,
            "hyperexponential infinity coverage",
        )?;
        verify_resonance(ctx, tower, h, &d.alpha, hyper)?;
    } else {
        demand(e.hyper.is_none(), FAIL, "primitive infinity type")?;
        let actual = if d.db == d.da {
            let Some(m) = &e.membership else {
                return fail(FAIL, "primitive homogeneous leading membership");
            };
            verify_membership(ctx, tower, h - 1, &d.alpha, m)?;
            m.actual
        } else {
            demand(e.membership.is_none(), FAIL, "primitive direct cancellation coverage")?;
            false
        };
        if d.db == d.da - 1 || actual {
            let Some(l) = &e.limited else {
                return fail(FAIL, "primitive next-coefficient completeness");
            };
            let rule = tower.levels[h - 2].rule.clone();
            pending.push(Item::Limited(h - 1, d.beta.clone(), vec![rule], l));
        } else {
            demand(e.limited.is_none(), FAIL, "primitive nonactual leading stop")?;
        }
    }
    demand(
        e.bound == bound_of(&d, e.limited.as_deref(), e.hyper.as_ref())?,
        FAIL,
        "complete recursive polynomial degree bound",
    )
}

/// Replays the polynomial solutions from their evidence (`verifyRecursivePolynomialSolution`).
fn polynomial<'a>(
    ctx: &mut Ctx,
    tower: &Tower,
    (h, a, b, c, n): (usize, &Poly<Element>, &Poly<Element>, &[Poly<Element>], i64),
    e: &'a PolynomialSolution,
    pending: &mut Vec<Item<'a>>,
) -> Res<()> {
    let r = level_ring(tower, h)?;
    let original = c.len();
    let hyp = tower.levels[h - 2].kind == Kind::Exponential;
    let mut s = initial(tower, h, a.clone(), b.clone(), c.to_vec(), n);
    let mut spde = e.spde.iter();
    while s.n >= 0 && s.a.degree() > 0 {
        ctx.tick(1)?;
        let Some(step) = spde.next() else {
            return fail(FAIL, "SPDE step coverage");
        };
        s = replay_spde(ctx, &r, h, s, step, original)?;
    }
    demand(spde.next().is_none(), FAIL, "extraneous SPDE step")?;
    if s.n >= 0 {
        s = scalar_equation(ctx, &r, s)?;
    }
    let mut steps = e.coefficients.iter();
    while s.n >= 0 {
        ctx.tick(1)?;
        let (db, dc) = (s.b.degree(), max_degree(&s.c));
        if db > 0 && dc < db {
            break;
        }
        let Some(step) = steps.next() else {
            return fail(FAIL, "polynomial coefficient step coverage");
        };
        match step {
            CoefficientStep::Truncate { degree, constraint } if db > 0 && (dc - db) as i64 > s.n => {
                demand(*degree == dc, FAIL, "polynomial degree constraint necessity")?;
                let mut top = Vec::with_capacity(s.c.len());
                for ci in &s.c {
                    top.push(r.make(ctx, vec![coefficient_at(&r, ci, dc as i64)])?);
                }
                let vectors = verify_constraint(ctx, &r, &top, constraint)?;
                s = remap(ctx, &r, h, s, &vectors, original)?;
                demand(max_degree(&s.c) < dc, FAIL, "strict constrained forcing degree drop")?;
            }
            CoefficientStep::Dominant {
                degree,
                corrections,
                derivatives,
            } if db > 0 && (dc - db) as i64 <= s.n => {
                demand(*degree == dc - db, FAIL, "dominant polynomial correction degree")?;
                let lead = r.leading(&s.b)?;
                let mut expected = Vec::with_capacity(s.c.len());
                for ci in &s.c {
                    let top = coefficient_at(&r, ci, dc as i64);
                    let q = tower.div(ctx, h - 1, &top, &lead)?;
                    expected.push(monomial(ctx, &r, h, &q, (dc - db) as u64)?);
                }
                demand(expected == *corrections, FAIL, "dominant polynomial corrections")?;
                verify_corrections(ctx, tower, h, corrections, derivatives)?;
                s = apply_corrections(ctx, &r, h, s, corrections, derivatives)?;
                demand(max_degree(&s.c) < dc, FAIL, "strict dominant forcing degree drop")?;
            }
            CoefficientStep::Parent {
                degree,
                parent,
                derivatives,
            } if db <= 0 => {
                let k = s.n;
                demand(
                    *degree == k && dc as i64 <= k,
                    FAIL,
                    "descending parent coefficient coverage",
                )?;
                let below = h - 1;
                let b0 = coefficient_at(&r, &s.b, 0);
                let a_k = if hyp {
                    let nk = tower.rational(ctx, below, &Rational::integer(BigInt::from(k)))?;
                    let shift = tower.mul(ctx, below, &nk, &tower.levels[h - 2].rule)?;
                    tower.add(ctx, below, &b0, &shift)?
                } else {
                    b0
                };
                let inputs = s.c.iter().map(|ci| coefficient_at(&r, ci, k)).collect();
                pending.push(Item::Homogeneous(below, a_k, inputs, parent));
                let vectors: Vec<Vec<Rational>> = parent.basis.iter().map(|p| p.coefficients.clone()).collect();
                let next = remap(ctx, &r, h, s, &vectors, original)?;
                let mut corrections = Vec::with_capacity(parent.basis.len());
                for p in &parent.basis {
                    corrections.push(monomial(ctx, &r, h, &p.value, k as u64)?);
                }
                verify_corrections(ctx, tower, h, &corrections, derivatives)?;
                let mut next = apply_corrections(ctx, &r, h, next, &corrections, derivatives)?;
                demand(
                    (max_degree(&next.c) as i64) < k,
                    FAIL,
                    "strict parent coefficient reduction",
                )?;
                next.n = k - 1;
                s = next;
            }
            _ => return fail(FAIL, "polynomial coefficient step kind"),
        }
    }
    demand(steps.next().is_none(), FAIL, "extraneous polynomial coefficient step")?;
    let basis = replay_finish(ctx, &r, h, s, original, &e.terminal)?;
    let basis = checked_basis(ctx, &r, h, n, basis)?;
    demand(basis == e.basis, FAIL, "polynomial basis reconstruction")
}

/// Checks the homogeneous family of y′ + a·y = Σ c_j·f_j over the field of height h.
pub fn verify_homogeneous(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    a: &Element,
    forcing: &[Element],
    e: &Homogeneous,
) -> Res<()> {
    run(ctx, tower, Item::Homogeneous(h, a.clone(), forcing.to_vec(), e))
}

/// Checks the family of y′ + a·y = b + Σ c_j·f_j over the field of height h (exact or compact).
pub fn verify_parametric(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    (a, b, forcing): (&Element, &Element, &[Element]),
    e: &Parametric,
) -> Res<()> {
    run(
        ctx,
        tower,
        Item::Parametric(h, (a.clone(), b.clone(), forcing.to_vec()), e),
    )
}

/// Checks limited integration of f with generators over the field of height h (exact or compact).
pub fn verify_limited(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    f: &Element,
    generators: &[Element],
    e: &Limited,
) -> Res<()> {
    run(ctx, tower, Item::Limited(h, f.clone(), generators.to_vec(), e))
}

/// Checks the degree bound of A·P′ + B·P = Σ c_j·C_j over the field of height h.
pub fn verify_degree(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    (a, b, c): (&Poly<Element>, &Poly<Element>, &[Poly<Element>]),
    e: &DegreeBound,
) -> Res<()> {
    run(ctx, tower, Item::Degree(h, (a.clone(), b.clone(), c.to_vec()), e))
}

/// Checks the polynomial solutions of degree at most n.
pub fn verify_polynomial(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    (a, b, c, n): (&Poly<Element>, &Poly<Element>, &[Poly<Element>], i64),
    e: &PolynomialSolution,
) -> Res<()> {
    run(
        ctx,
        tower,
        Item::Polynomial(h, (a.clone(), b.clone(), c.to_vec(), n), e),
    )
}

#[cfg(test)]
mod tests;
