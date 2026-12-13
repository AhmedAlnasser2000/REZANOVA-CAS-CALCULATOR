// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L5 (PORT3 G3b2b): the recursive Risch differential equation and recursive limited integration, which call each
//! other level by level (ports of `core/recursive-rde-degree.ts`, `core/recursive-rde-polynomial.ts`,
//! `core/recursive-rde.ts`, `core/recursive-limited-integration.ts`, `core/compact-recursive-rde.ts`,
//! `core/compact-recursive-limited.ts`, `core/recursive-procedure-reuse.ts` and `core/recursive-execution.ts`).
//!
//! Over the field of height h:
//! - **The homogeneous family** of y′ + a·y = Σ c_j·f_j: over Q(x) PORT3 G2a's parametric RDE; above, the weak
//!   normalization, the universal denominator and the polynomial equation ([`crate::tower_rde`]), the degree bound, and
//!   the polynomial solutions, each solution divided by the gauge and U. Its independence (no nonzero combination of
//!   the basis has zero constants and zero value) is a system over Q.
//! - **The degree bound** of A·P′ + B·P = Σ c_j·C_j: the forcing's degree, raised by the hyperexponential resonance of
//!   the leading coefficients for an exponential level, or for a logarithmic level by limited integration one level
//!   down (the next coefficient's cancellation), when the leading coefficient is a logarithmic derivative.
//! - **The polynomial solutions**: SPDE's steps while A has positive degree, then the coefficients from the top: a
//!   constraint when a forcing degree is out of reach, a direct correction when B dominates, and otherwise the
//!   homogeneous family one level down for the coefficient of t^n. Every linear constraint is a system over Q whose
//!   reduced-echelon nullspace remaps the constants, so the family is unique for its solution set.
//! - **The parametric family** of y′ + a·y = b + Σ c_j·f_j: the homogeneous family of [b, f_1, …] sliced at the
//!   coefficient of b equal to 1; **limited integration** is a = 0, its members made constant-free
//!   ([`crate::tower_poles::extract_constant`]) and the directions chosen at the pivots of their constants.
//!
//! The procedures call each other through an explicit machine (TypeScript's generator frames, PORT-DESIGN1): no native
//! recursion grows with the tower's height. Within one call, homogeneous, parametric and limited problems already
//! solved are reused (`recursiveProcedureKey`). The compact variants solve the same systems by the rank-block solver
//! ([`crate::compact`]), whose nullspace and particular solution are the reduced-echelon ones.
//!
//! Since PORT3 G5a every answer keeps TypeScript's evidence: the homogeneous family its route (PORT3 G2a's parametric
//! RDE over Q(x), or the reductions with the polynomial solutions of [`crate::tower_spde`]) and its independence's
//! descent and elimination; the parametric family its slice's solution; limited integration its constant extractions
//! and projection. [`crate::tower_rde_check`] verifies them without producers.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::coefficients::{Descended, TowerSystem, descend_evidence};
use crate::compact::{CompactOutcome, CompactSolution, solve_compact};
use crate::conditions::{ConditionSource, Conditions, conditions, tower_sources};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::linear::{LinearSolution, LinearSystem, Outcome, solve_linear_system};
use crate::param_rde::{ParametricRde, solve_parametric_rde};
use crate::poly::Poly;
use crate::rational::Rational;
use crate::tower::{Element, Kind, Tower};
use crate::tower_field::{level_ring, polynomial, value};
use crate::tower_poles::{ConstantExtraction, extract_constant};
use crate::tower_rde::LevelRing;
use crate::tower_rde::{
    DenominatorBound, PolynomialEquation, RdePair, WeakNormalization, bound_denominator, check_rde_pair,
    native_combination, normalize_rde, polynomial_equation, rational_vector_combination,
};
use crate::tower_relations::{Membership, Resonance, from_qx, hyperexponential_resonance, qx, to_qx, tower_membership};
use crate::tower_spde::{
    CoefficientStep, PolynomialSolution, SpdeState, SpdeStep, apply_corrections, coefficient_at,
    correction_derivatives, finish, initial, max_degree, monomial, remap, scalar_equation, spde_step,
};

/// A member of the polynomial solutions: the constants and P (`RecursivePolynomialSolution.basis`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BasisMember {
    /// The constants c_j.
    pub coefficients: Vec<Rational>,
    /// P, as an element of the field of height h.
    pub value: Element,
}

/// The degree bound (`RecursiveDegreeBound`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DegreeBound {
    /// The forcing's bound.
    pub baseline: u64,
    /// The bound.
    pub bound: u64,
    /// For a logarithmic level with deg B = deg A: whether −lc(B)/lc(A) is a logarithmic derivative.
    pub membership: Option<Membership>,
    /// The next coefficient's limited integration one level down.
    pub limited: Option<Rc<Limited>>,
    /// For an exponential level: the resonance of the leading coefficients.
    pub hyper: Option<Resonance>,
}

/// The reductions of a homogeneous problem above Q(x) and its polynomial solutions (`RecursiveHomogeneousReduction`'s
/// recursive route).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reduction {
    /// The weak normalization.
    pub normalization: WeakNormalization,
    /// The universal denominator U.
    pub denominator: DenominatorBound,
    /// The polynomial equation for P = U·y.
    pub equation: PolynomialEquation,
    /// Its polynomial solutions.
    pub polynomial: Rc<PolynomialSolution>,
}

/// How a homogeneous family was found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HomogeneousRoute {
    /// Over Q(x): PORT3 G2a's parametric RDE with b = 0.
    Rational(Box<ParametricRde>),
    /// Above: the reductions.
    Recursive(Box<Reduction>),
}

/// The homogeneous family (`RecursiveHomogeneousRde`): a basis of the (c, y) with y′ + a·y = Σ c_j·f_j.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Homogeneous {
    /// How it was found.
    pub route: HomogeneousRoute,
    /// The degree bound, above Q(x).
    pub degree: Option<DegreeBound>,
    /// The basis.
    pub basis: Vec<RdePair>,
    /// The system over Q, with its descent, whose nullspace must be empty.
    pub independence: Descended,
    /// Its elimination.
    pub independent: LinearSolution<Rational>,
}

/// A solution over Q with its evidence: Gauss–Jordan's elimination or the rank-block solver's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QSolution {
    /// The reduced echelon form's elimination.
    Exact(LinearSolution<Rational>),
    /// The rank block's (`compact`).
    Compact(CompactSolution),
}

/// A particular member and the directions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Family {
    /// The particular member (constant term 1 for the parametric family).
    pub particular: RdePair,
    /// The directions.
    pub directions: Vec<RdePair>,
}

/// The parametric family (`RecursiveParametricRdeDecision`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parametric {
    /// The homogeneous family of [b, f_1, …].
    pub homogeneous: Rc<Homogeneous>,
    /// For the compact variant, the independence by the rank-block solver.
    pub independent: Option<CompactSolution>,
    /// The slice where b's constant is 1.
    pub slice: QSolution,
    /// The family; `None` when there is no solution in the field.
    pub family: Option<Family>,
    /// The conditions of the tower, the request and the family.
    pub conditions: Conditions,
}

/// Limited integration (`RecursiveLimitedIntegrationDecision`): the antiderivatives of f + Σ c_j·g_j in the field,
/// up to an arbitrary rational constant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limited {
    /// The parametric family with a = 0.
    pub rde: Rc<Parametric>,
    /// Each member of that family made constant-free, with its constant's extraction.
    pub normalized: Vec<(ConstantExtraction, RdePair)>,
    /// The projection of the directions to their constants.
    pub projection: Option<QSolution>,
    /// The constant-free members, the directions at the pivots of their constants.
    pub family: Option<Family>,
    /// The conditions of the tower, the request and the family.
    pub conditions: Conditions,
}

// ---------------------------------------------------------------------------------------------------------------
// Linear algebra over Q.

// ---------------------------------------------------------------------------------------------------------------
// The machine.

/// A problem the machine solves.
#[derive(Clone, Debug)]
enum Request {
    Homogeneous {
        h: usize,
        a: Element,
        forcing: Vec<Element>,
    },
    Parametric {
        h: usize,
        a: Element,
        b: Element,
        forcing: Vec<Element>,
    },
    Limited {
        h: usize,
        f: Element,
        generators: Vec<Element>,
    },
    Degree {
        h: usize,
        a: Poly<Element>,
        b: Poly<Element>,
        c: Vec<Poly<Element>>,
    },
    Polynomial {
        h: usize,
        a: Poly<Element>,
        b: Poly<Element>,
        c: Vec<Poly<Element>>,
        n: i64,
    },
}

/// A solved problem.
#[derive(Clone, Debug)]
enum Answer {
    Homogeneous(Rc<Homogeneous>),
    Parametric(Rc<Parametric>),
    Limited(Rc<Limited>),
    Degree(Rc<DegreeBound>),
    Polynomial(Rc<PolynomialSolution>),
}

/// What a problem is reused by (`recursiveProcedureKey`): the procedure, the height and the inputs.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Key {
    Homogeneous(usize, Vec<Element>),
    Parametric(usize, Vec<Element>),
    Limited(usize, Vec<Element>),
}

impl Request {
    fn key(&self) -> Option<Key> {
        match self {
            Request::Homogeneous { h, a, forcing } => Some(Key::Homogeneous(
                *h,
                core::iter::once(a).chain(forcing).cloned().collect(),
            )),
            Request::Parametric { h, a, b, forcing } => Some(Key::Parametric(
                *h,
                [a, b].into_iter().chain(forcing).cloned().collect(),
            )),
            Request::Limited { h, f, generators } => Some(Key::Limited(
                *h,
                core::iter::once(f).chain(generators).cloned().collect(),
            )),
            _ => None,
        }
    }
}

/// The reductions of a homogeneous problem above Q(x) waiting for the degree bound and the polynomial solutions.
#[derive(Clone, Debug)]
struct Reduced {
    normalization: WeakNormalization,
    denominator: DenominatorBound,
    equation: PolynomialEquation,
}

/// The polynomial solutions' evidence so far.
#[derive(Clone, Debug, Default)]
struct Progress {
    spde: Vec<SpdeStep>,
    coefficients: Vec<CoefficientStep>,
}

/// The degree bound's leading data (`data`).
#[derive(Clone, Debug)]
pub(crate) struct DegreeData {
    pub(crate) baseline: u64,
    pub(crate) alpha: Element,
    pub(crate) beta: Element,
    /// deg B > deg A.
    pub(crate) dominant: bool,
    /// The level is exponential.
    pub(crate) hyp: bool,
    pub(crate) da: isize,
    pub(crate) db: isize,
}

/// Where a suspended procedure stopped.
enum Stage {
    Start,
    /// A homogeneous problem waiting for its degree bound.
    HomogeneousDegree(Box<Reduced>),
    /// A homogeneous problem waiting for its polynomial solutions.
    HomogeneousPolynomial(Box<Reduced>, Rc<DegreeBound>),
    /// A parametric or limited problem waiting for the family it builds on.
    Waiting,
    /// A degree bound waiting for limited integration one level down.
    DegreeLimited(Box<DegreeData>, Option<Membership>),
    /// Polynomial solutions waiting for the level below's family for the coefficient of t^k.
    PolynomialParent(Box<(SpdeState, Progress)>, i64, usize),
}

/// A suspended procedure.
struct Frame {
    request: Request,
    key: Option<Key>,
    stage: Stage,
}

enum Step {
    Done(Answer),
    Call(Box<(Frame, Request)>),
}

/// Suspends a procedure at `stage` while `child` is solved.
fn wait(request: Request, key: Option<Key>, stage: Stage, child: Request) -> Res<Step> {
    Ok(Step::Call(Box::new((Frame { request, key, stage }, child))))
}

/// Solves a request, the procedures calling each other through an explicit stack.
fn run(ctx: &mut Ctx, tower: &Tower, request: Request) -> Res<Answer> {
    let mut memo: BTreeMap<Key, Answer> = BTreeMap::new();
    let mut stack: Vec<Frame> = Vec::new();
    let mut input: Option<Answer> = None;
    let key = request.key();
    stack.push(Frame {
        request,
        key,
        stage: Stage::Start,
    });
    while let Some(frame) = stack.pop() {
        ctx.tick(1)?;
        let key = frame.key.clone();
        match resume(ctx, tower, frame, input.take())? {
            Step::Done(answer) => {
                if let Some(key) = key {
                    ctx.allocate(4)?;
                    memo.insert(key, answer.clone());
                }
                input = Some(answer);
            }
            Step::Call(call) => {
                let (continuation, request) = *call;
                stack.push(continuation);
                let key = request.key();
                match key.as_ref().and_then(|k| memo.get(k)) {
                    Some(known) => input = Some(known.clone()),
                    None => stack.push(Frame {
                        request,
                        key,
                        stage: Stage::Start,
                    }),
                }
            }
        }
    }
    match input {
        Some(answer) => Ok(answer),
        None => fail(Code::VerificationFailed, "recursive RDE machine result"),
    }
}

fn resume(ctx: &mut Ctx, tower: &Tower, frame: Frame, input: Option<Answer>) -> Res<Step> {
    match frame.request {
        Request::Homogeneous { .. } => homogeneous(ctx, tower, frame, input),
        Request::Parametric { .. } => parametric(ctx, tower, frame, input),
        Request::Limited { .. } => limited(ctx, tower, frame, input),
        Request::Degree { .. } => degree(ctx, tower, frame, input),
        Request::Polynomial { .. } => polynomial_solutions(ctx, tower, frame, input),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The homogeneous family (`solveRecursiveHomogeneousRde`).

/// The pair of a basis member: its constants, y and y′.
fn pair(ctx: &mut Ctx, tower: &Tower, h: usize, coefficients: Vec<Rational>, value: Element) -> Res<RdePair> {
    let derivative = tower.derive(ctx, h, &value)?;
    ctx.allocate(3)?;
    Ok(RdePair {
        coefficients,
        value,
        derivative,
    })
}

/// The system over the field of height h saying that a combination of the basis has zero constants and zero value
/// (`independenceSystem`).
pub(crate) fn independence_system(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    forcing: usize,
    basis: &[RdePair],
) -> Res<TowerSystem> {
    let mut matrix = Vec::with_capacity(forcing + 1);
    for i in 0..=forcing {
        let mut row = Vec::with_capacity(basis.len());
        for p in basis {
            row.push(if i == forcing {
                p.value.clone()
            } else {
                tower.rational(ctx, h, &p.coefficients[i])?
            });
        }
        matrix.push(row);
    }
    Ok(TowerSystem {
        columns: basis.len(),
        matrix,
        rhs: vec![tower.zero(h); forcing + 1],
    })
}

fn homogeneous(ctx: &mut Ctx, tower: &Tower, frame: Frame, input: Option<Answer>) -> Res<Step> {
    let Frame { request, key, stage } = frame;
    let Request::Homogeneous { h, a, forcing } = &request else {
        return fail(Code::VerificationFailed, "homogeneous frame");
    };
    let (h, k) = (*h, forcing.len());
    match (stage, input) {
        (Stage::Start, _) if h == 1 => {
            // Q(x): PORT3 G2a's parametric RDE with b = 0.
            let q = qx()?;
            let qa = to_qx(ctx, &q, a)?;
            let mut qf = Vec::with_capacity(k);
            for f in forcing {
                qf.push(to_qx(ctx, &q, f)?);
            }
            let zero = q.zero();
            let rational = solve_parametric_rde(ctx, &q, &qa, &zero, &qf)?;
            let Some((_, directions)) = &rational.family else {
                return fail(Code::VerificationFailed, "homogeneous base equation consistency");
            };
            let mut basis = Vec::with_capacity(directions.len());
            for d in directions {
                let v = from_qx(ctx, tower, &d.value)?;
                basis.push(pair(ctx, tower, 1, d.coefficients.clone(), v)?);
            }
            let route = HomogeneousRoute::Rational(Box::new(rational));
            finish_homogeneous(ctx, tower, h, (a, forcing), route, None, basis)
        }
        (Stage::Start, _) => {
            let norm = normalize_rde(ctx, tower, h, a, forcing)?;
            let den = bound_denominator(ctx, tower, h, &norm.coefficient, &norm.forcing)?;
            let eq = polynomial_equation(ctx, tower, h, &norm.coefficient, &norm.forcing, &den.denominator)?;
            let child = Request::Degree {
                h,
                a: eq.a.clone(),
                b: eq.b.clone(),
                c: eq.c.clone(),
            };
            let reduced = Reduced {
                normalization: norm,
                denominator: den,
                equation: eq,
            };
            wait(request, key, Stage::HomogeneousDegree(Box::new(reduced)), child)
        }
        (Stage::HomogeneousDegree(reduced), Some(Answer::Degree(bound))) => {
            let child = Request::Polynomial {
                h,
                a: reduced.equation.a.clone(),
                b: reduced.equation.b.clone(),
                c: reduced.equation.c.clone(),
                n: bound.bound as i64,
            };
            wait(request, key, Stage::HomogeneousPolynomial(reduced, bound), child)
        }
        (Stage::HomogeneousPolynomial(reduced, bound), Some(Answer::Polynomial(solutions))) => {
            let r = level_ring(tower, h)?;
            let u = value(ctx, &r, h, &reduced.denominator.denominator)?;
            let divisor = tower.mul(ctx, h, &reduced.normalization.gauge, &u)?;
            let mut basis = Vec::with_capacity(solutions.basis.len());
            for p in solutions.basis.iter() {
                let v = tower.div(ctx, h, &p.value, &divisor)?;
                basis.push(pair(ctx, tower, h, p.coefficients.clone(), v)?);
            }
            let degree = Some((*bound).clone());
            let Reduced {
                normalization,
                denominator,
                equation,
            } = *reduced;
            let route = HomogeneousRoute::Recursive(Box::new(Reduction {
                normalization,
                denominator,
                equation,
                polynomial: solutions,
            }));
            finish_homogeneous(ctx, tower, h, (a, forcing), route, degree, basis)
        }
        _ => fail(Code::VerificationFailed, "homogeneous frame stage"),
    }
}

fn finish_homogeneous(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    (a, forcing): (&Element, &[Element]),
    route: HomogeneousRoute,
    degree: Option<DegreeBound>,
    basis: Vec<RdePair>,
) -> Res<Step> {
    let zero = tower.zero(h);
    for p in &basis {
        check_rde_pair(ctx, tower, h, a, &zero, forcing, p)?;
    }
    let system = independence_system(ctx, tower, h, forcing.len(), &basis)?;
    let independence = descend_evidence(ctx, tower, h, &system)?;
    let independent = solve_linear_system(ctx, &RationalField, &independence.system)?;
    demand(
        matches!(&independent.outcome, Outcome::Consistent { nullspace, .. } if nullspace.is_empty()),
        Code::VerificationFailed,
        "paired solution independence",
    )?;
    Ok(Step::Done(Answer::Homogeneous(Rc::new(Homogeneous {
        route,
        degree,
        basis,
        independence,
        independent,
    }))))
}

// ---------------------------------------------------------------------------------------------------------------
// The parametric family and limited integration (`solveRecursiveParametricRde`, `solveRecursiveLimitedIntegration`).

/// The family member of a vector of the homogeneous basis' constants (`recursiveRdeAffinePairWithin`).
fn affine_pair(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    basis: &[RdePair],
    vector: &[Rational],
    forcing: usize,
) -> Res<RdePair> {
    let pair = combine_pair(ctx, tower, h, basis, vector, forcing)?;
    demand(
        tower.derive(ctx, h, &pair.value)? == pair.derivative,
        Code::VerificationFailed,
        "affine pair derivative",
    )?;
    Ok(pair)
}

/// The combination of the basis by a vector: constants (b's dropped), value and derivative.
pub(crate) fn combine_pair(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    basis: &[RdePair],
    vector: &[Rational],
    forcing: usize,
) -> Res<RdePair> {
    let coefficients: Vec<Vec<Rational>> = basis.iter().map(|p| p.coefficients.clone()).collect();
    let values: Vec<Element> = basis.iter().map(|p| p.value.clone()).collect();
    let derivatives: Vec<Element> = basis.iter().map(|p| p.derivative.clone()).collect();
    let cs = rational_vector_combination(ctx, &coefficients, vector, forcing + 1)?;
    let value = native_combination(ctx, tower, h, &values, vector)?;
    let derivative = native_combination(ctx, tower, h, &derivatives, vector)?;
    Ok(RdePair {
        coefficients: cs[1..].to_vec(),
        value,
        derivative,
    })
}

/// The slice where the constant of b is 1 (`recursiveRdeSliceSystem`).
pub(crate) fn slice_system(basis: &[RdePair]) -> LinearSystem<Rational> {
    LinearSystem {
        columns: basis.len(),
        matrix: vec![basis.iter().map(|p| p.coefficients[0].clone()).collect()],
        rhs: vec![Rational::one()],
    }
}

/// A particular solution and a nullspace basis.
pub(crate) type Solution = (Vec<Rational>, Vec<Vec<Rational>>);

/// The solutions of a system over Q, by the reduced echelon form or the rank-block solver: the particular solution
/// and the nullspace, or `None` when inconsistent, with the pivots.
pub(crate) fn solve_q(
    ctx: &mut Ctx,
    system: &LinearSystem<Rational>,
    compact: bool,
) -> Res<(Option<Solution>, Vec<usize>, QSolution)> {
    if compact {
        let s = solve_compact(ctx, system)?;
        let (found, pivots) = read_compact(&s);
        return Ok((found, pivots, QSolution::Compact(s)));
    }
    let s = solve_linear_system(ctx, &RationalField, system)?;
    let (found, pivots) = read_exact(&s);
    Ok((found, pivots, QSolution::Exact(s)))
}

/// A rank-block solution's answer and pivots.
pub(crate) fn read_compact(s: &CompactSolution) -> (Option<Solution>, Vec<usize>) {
    match &s.outcome {
        CompactOutcome::Consistent(p) => (Some((p.clone(), s.nullspace.clone())), s.pivots.clone()),
        CompactOutcome::Inconsistent(_) => (None, s.pivots.clone()),
    }
}

/// An elimination's answer and pivots.
pub(crate) fn read_exact(s: &LinearSolution<Rational>) -> (Option<Solution>, Vec<usize>) {
    match &s.outcome {
        Outcome::Consistent { particular, nullspace } => {
            (Some((particular.clone(), nullspace.clone())), s.pivots.clone())
        }
        Outcome::Inconsistent { .. } => (None, s.pivots.clone()),
    }
}

fn source(h: usize, path: &str, value: &Element) -> ConditionSource {
    ConditionSource {
        path: path.into(),
        height: h,
        value: value.clone(),
        nonzero: false,
    }
}

/// The condition sources of a parametric family (`recursiveRdeConditionSources`).
pub(crate) fn parametric_sources(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    (a, b, forcing): (&Element, &Element, &[Element]),
    family: Option<&Family>,
) -> Res<Vec<ConditionSource>> {
    let mut sources = tower_sources(ctx, tower, h)?;
    sources.push(source(h, "request.a", a));
    sources.push(source(h, "request.b", b));
    for (i, f) in forcing.iter().enumerate() {
        sources.push(source(h, &format!("request.forcing.{i}"), f));
    }
    if let Some(family) = family {
        sources.push(source(h, "family.particular", &family.particular.value));
        for (i, d) in family.directions.iter().enumerate() {
            sources.push(source(h, &format!("family.direction.{i}"), &d.value));
        }
    }
    Ok(sources)
}

/// The condition sources of limited integration (`recursiveLimitedConditionSources`).
pub(crate) fn limited_sources(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    (f, generators): (&Element, &[Element]),
    family: Option<&Family>,
) -> Res<Vec<ConditionSource>> {
    let mut sources = tower_sources(ctx, tower, h)?;
    sources.push(source(h, "input", f));
    for (i, g) in generators.iter().enumerate() {
        sources.push(source(h, &format!("generator.{i}"), g));
    }
    if let Some(family) = family {
        sources.push(source(h, "primitive.particular", &family.particular.value));
        for (i, d) in family.directions.iter().enumerate() {
            sources.push(source(h, &format!("primitive.direction.{i}"), &d.value));
        }
    }
    Ok(sources)
}

/// The projection of the directions to their constants (`recursiveLimitedProjectionSystem`).
pub(crate) fn projection_system(generators: usize, directions: &[RdePair]) -> LinearSystem<Rational> {
    LinearSystem {
        columns: directions.len(),
        matrix: (0..generators)
            .map(|i| directions.iter().map(|d| d.coefficients[i].clone()).collect())
            .collect(),
        rhs: vec![Rational::zero(); generators],
    }
}

/// The parametric family from the homogeneous family of [b, f_1, …] (`completeCompactRecursiveParametricRde` for the
/// compact variant).
fn parametric_from(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    (a, b, forcing): (&Element, &Element, &[Element]),
    homogeneous: Rc<Homogeneous>,
    compact: bool,
) -> Res<Parametric> {
    let independent = if compact {
        let s = solve_compact(ctx, &homogeneous.independence.system)?;
        demand(
            read_compact(&s).0.is_some_and(|(_, n)| n.is_empty()),
            Code::VerificationFailed,
            "compact paired differential/coefficient independence",
        )?;
        Some(s)
    } else {
        None
    };
    let (slice, _, slice_evidence) = solve_q(ctx, &slice_system(&homogeneous.basis), compact)?;
    let family = match slice {
        None => None,
        Some((particular, nullspace)) => {
            let p = affine_pair(ctx, tower, h, &homogeneous.basis, &particular, forcing.len())?;
            check_rde_pair(ctx, tower, h, a, b, forcing, &p)?;
            let mut directions = Vec::with_capacity(nullspace.len());
            let zero = tower.zero(h);
            for v in &nullspace {
                let d = affine_pair(ctx, tower, h, &homogeneous.basis, v, forcing.len())?;
                check_rde_pair(ctx, tower, h, a, &zero, forcing, &d)?;
                directions.push(d);
            }
            Some(Family {
                particular: p,
                directions,
            })
        }
    };
    let sources = parametric_sources(ctx, tower, h, (a, b, forcing), family.as_ref())?;
    let conditions = conditions(ctx, tower, h, &sources)?;
    Ok(Parametric {
        homogeneous,
        independent,
        slice: slice_evidence,
        family,
        conditions,
    })
}

fn parametric(ctx: &mut Ctx, tower: &Tower, frame: Frame, input: Option<Answer>) -> Res<Step> {
    let Frame { request, key, stage } = frame;
    let Request::Parametric { h, a, b, forcing } = &request else {
        return fail(Code::VerificationFailed, "parametric frame");
    };
    match (stage, input) {
        (Stage::Start, _) => {
            let child = Request::Homogeneous {
                h: *h,
                a: a.clone(),
                forcing: core::iter::once(b).chain(forcing).cloned().collect(),
            };
            wait(request, key, Stage::Waiting, child)
        }
        (Stage::Waiting, Some(Answer::Homogeneous(hom))) => {
            let p = parametric_from(ctx, tower, *h, (a, b, forcing), hom, false)?;
            Ok(Step::Done(Answer::Parametric(Rc::new(p))))
        }
        _ => fail(Code::VerificationFailed, "parametric frame stage"),
    }
}

/// Limited integration from the parametric family with a = 0 (`completeCompactRecursiveLimitedIntegration` for the
/// compact variant).
fn limited_from(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    (f, generators): (&Element, &[Element]),
    rde: Rc<Parametric>,
    compact: bool,
) -> Res<Limited> {
    let mut extractions = Vec::new();
    let mut normalized_pairs: Vec<(ConstantExtraction, RdePair)> = Vec::new();
    let mut projection_evidence = None;
    let family = match &rde.family {
        None => None,
        Some(family) => {
            // Each member made constant-free (`normalizeRecursiveLimitedPair`).
            let mut normalized = Vec::with_capacity(family.directions.len() + 1);
            for p in core::iter::once(&family.particular).chain(&family.directions) {
                let constant = extract_constant(ctx, tower, h, &p.value)?;
                let c = tower.rational(ctx, h, &constant.constant)?;
                let value = tower.sub(ctx, h, &p.value, &c)?;
                normalized.push(RdePair {
                    coefficients: p.coefficients.clone(),
                    value,
                    derivative: p.derivative.clone(),
                });
                extractions.push(constant);
            }
            // The directions at the pivots of their constants (`recursiveLimitedProjectionSystem`).
            let projection = projection_system(generators.len(), &family.directions);
            let (solution, pivots, evidence) = solve_q(ctx, &projection, compact)?;
            projection_evidence = Some(evidence);
            let Some((_, nullspace)) = solution else {
                return fail(Code::VerificationFailed, "homogeneous coefficient projection");
            };
            // The remaining freedom is a pure constant.
            let values: Vec<Element> = normalized[1..].iter().map(|p| p.value.clone()).collect();
            for v in &nullspace {
                demand(
                    tower.is_zero(&native_combination(ctx, tower, h, &values, v)?),
                    Code::VerificationFailed,
                    "pure constant freedom after normalization",
                )?;
            }
            let directions = pivots.iter().map(|&i| normalized[i + 1].clone()).collect();
            let particular = normalized[0].clone();
            normalized_pairs = core::mem::take(&mut extractions).into_iter().zip(normalized).collect();
            Some(Family { particular, directions })
        }
    };
    let sources = limited_sources(ctx, tower, h, (f, generators), family.as_ref())?;
    let conditions = conditions(ctx, tower, h, &sources)?;
    Ok(Limited {
        rde,
        normalized: normalized_pairs,
        projection: projection_evidence,
        family,
        conditions,
    })
}

fn limited(ctx: &mut Ctx, tower: &Tower, frame: Frame, input: Option<Answer>) -> Res<Step> {
    let Frame { request, key, stage } = frame;
    let Request::Limited { h, f, generators } = &request else {
        return fail(Code::VerificationFailed, "limited frame");
    };
    match (stage, input) {
        (Stage::Start, _) => {
            let child = Request::Parametric {
                h: *h,
                a: tower.zero(*h),
                b: f.clone(),
                forcing: generators.clone(),
            };
            wait(request, key, Stage::Waiting, child)
        }
        (Stage::Waiting, Some(Answer::Parametric(rde))) => {
            let l = limited_from(ctx, tower, *h, (f, generators), rde, false)?;
            Ok(Step::Done(Answer::Limited(Rc::new(l))))
        }
        _ => fail(Code::VerificationFailed, "limited frame stage"),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The degree bound (`boundRecursiveDegree`).

/// The constant c of a limited family with one generator, as a degree when it is a nonpositive integer
/// (`limitedDegree`).
fn limited_degree(limited: &Limited) -> Res<Option<u64>> {
    let Some(family) = &limited.family else {
        return Ok(None);
    };
    demand(
        family.directions.is_empty() && family.particular.coefficients.len() == 1,
        Code::VerificationFailed,
        "primitive admission excludes coefficient freedom",
    )?;
    let c = &family.particular.coefficients[0];
    if !c.is_integer() || c.numerator().is_positive() {
        return Ok(None);
    }
    Ok(Some((-c.numerator()).to_u64().unwrap_or(u64::MAX)))
}

fn degree(ctx: &mut Ctx, tower: &Tower, frame: Frame, input: Option<Answer>) -> Res<Step> {
    let Frame { request, key, stage } = frame;
    let Request::Degree { h, a, b, c } = &request else {
        return fail(Code::VerificationFailed, "degree frame");
    };
    let h = *h;
    demand(
        h >= 2 && h <= tower.height(),
        Code::DomainMismatch,
        "recursive infinity level",
    )?;
    let level = &tower.levels[h - 2];
    match (stage, input) {
        (Stage::Start, _) => {
            let data = degree_data(ctx, tower, h, (a, b, c))?;
            let (dominant, hyp, da, db) = (data.dominant, data.hyp, data.da, data.db);
            let below = h - 1;
            let limited_request = |data: &DegreeData| Request::Limited {
                h: below,
                f: data.beta.clone(),
                generators: vec![level.rule.clone()],
            };
            if dominant {
                return done_degree(&data, None, None, None);
            }
            if hyp {
                let hyper = hyperexponential_resonance(ctx, tower, h, &data.alpha)?;
                return done_degree(&data, None, None, Some(hyper));
            }
            if db == da {
                let membership = tower_membership(ctx, tower, below, &data.alpha)?;
                if !membership.actual {
                    return done_degree(&data, Some(membership), None, None);
                }
                let child = limited_request(&data);
                return wait(
                    request,
                    key,
                    Stage::DegreeLimited(Box::new(data), Some(membership)),
                    child,
                );
            }
            if db == da - 1 {
                let child = limited_request(&data);
                return wait(request, key, Stage::DegreeLimited(Box::new(data), None), child);
            }
            done_degree(&data, None, None, None)
        }
        (Stage::DegreeLimited(data, membership), Some(Answer::Limited(l))) => {
            done_degree(&data, membership, Some(l), None)
        }
        _ => fail(Code::VerificationFailed, "degree frame stage"),
    }
}

/// The degree bound's leading data (`data`): the forcing's bound, α = −lc(B)/lc(A) when deg B = deg A, and β the next
/// coefficient's cancellation.
pub(crate) fn degree_data(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    (a, b, c): (&Poly<Element>, &Poly<Element>, &[Poly<Element>]),
) -> Res<DegreeData> {
    demand(
        h >= 2 && h <= tower.height(),
        Code::DomainMismatch,
        "recursive infinity level",
    )?;
    let level = &tower.levels[h - 2];
    let r = level_ring(tower, h)?;
    let (da, db, dc) = (a.degree(), b.degree(), max_degree(c));
    demand(
        da >= 0,
        Code::InvalidInput,
        "nonzero polynomial differential coefficient",
    )?;
    let dominant = db > da;
    let hyp = level.kind == Kind::Exponential;
    let baseline = if dominant {
        dc - db
    } else if hyp {
        dc - da
    } else {
        dc - da + 1
    }
    .max(0) as u64;
    let lead = r.leading(a)?;
    let below = h - 1;
    let top = if db == da { r.leading(b)? } else { tower.zero(below) };
    let ratio = tower.div(ctx, below, &top, &lead)?;
    let alpha = tower.neg(ctx, below, &ratio)?;
    let a1 = coefficient_at(&r, a, da as i64 - 1);
    let b1 = coefficient_at(&r, b, da as i64 - 1);
    let product = tower.mul(ctx, below, &a1, &alpha)?;
    let sum = tower.add(ctx, below, &product, &b1)?;
    let ratio = tower.div(ctx, below, &sum, &lead)?;
    let beta = tower.neg(ctx, below, &ratio)?;
    Ok(DegreeData {
        baseline,
        alpha,
        beta,
        dominant,
        hyp,
        da,
        db,
    })
}

/// The bound from the baseline, the limited family's constant and the resonance (`upper`).
pub(crate) fn bound_of(data: &DegreeData, limited: Option<&Limited>, hyper: Option<&Resonance>) -> Res<u64> {
    let mut extra = match limited {
        Some(l) => limited_degree(l)?,
        None => None,
    };
    if let Some(r) = hyper
        && r.actual
        && let Some(x) = &r.exponent
        && x.is_integer()
        && !x.numerator().is_negative()
    {
        extra = Some(x.numerator().to_u64().unwrap_or(u64::MAX));
    }
    Ok(extra.map_or(data.baseline, |e| e.max(data.baseline)))
}

fn done_degree(
    data: &DegreeData,
    membership: Option<Membership>,
    limited: Option<Rc<Limited>>,
    hyper: Option<Resonance>,
) -> Res<Step> {
    let bound = bound_of(data, limited.as_deref(), hyper.as_ref())?;
    Ok(Step::Done(Answer::Degree(Rc::new(DegreeBound {
        baseline: data.baseline,
        bound,
        membership,
        limited,
        hyper,
    }))))
}

// ---------------------------------------------------------------------------------------------------------------
// The polynomial solutions (`solveRecursivePolynomial`).

/// Runs the coefficient steps from the top until the level below is needed or no degree is left.
fn coefficient_steps(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    mut s: SpdeState,
    original: usize,
    progress: &mut Progress,
) -> Res<Result<SpdeState, (SpdeState, i64, Request)>> {
    let r = level_ring(tower, h)?;
    let hyp = tower.levels[h - 2].kind == Kind::Exponential;
    while s.n >= 0 {
        ctx.tick(1)?;
        let (db, dc) = (s.b.degree(), max_degree(&s.c));
        if db > 0 {
            if dc < db {
                break;
            }
            if (dc - db) as i64 > s.n {
                // A forcing degree out of reach: its top coefficients must cancel.
                let top: Vec<Poly<Element>> =
                    s.c.iter()
                        .map(|c| r.make(ctx, vec![coefficient_at(&r, c, dc as i64)]))
                        .collect::<Res<_>>()?;
                let (constraint, vectors) = crate::tower_spde::constrain(ctx, &r, &top)?;
                s = remap(ctx, &r, h, s, &vectors, original)?;
                progress
                    .coefficients
                    .push(CoefficientStep::Truncate { degree: dc, constraint });
                demand(
                    max_degree(&s.c) < dc,
                    Code::VerificationFailed,
                    "strict constrained forcing degree drop",
                )?;
            } else {
                // B dominates: correct by c/lc(B)·t^(dc − db).
                let lead = r.leading(&s.b)?;
                let mut corrections = Vec::with_capacity(s.c.len());
                for c in &s.c {
                    let top = coefficient_at(&r, c, dc as i64);
                    let q = tower.div(ctx, h - 1, &top, &lead)?;
                    corrections.push(monomial(ctx, &r, h, &q, (dc - db) as u64)?);
                }
                let derivatives = correction_derivatives(ctx, tower, h, &corrections)?;
                s = apply_corrections(ctx, &r, h, s, &corrections, &derivatives)?;
                progress.coefficients.push(CoefficientStep::Dominant {
                    degree: dc - db,
                    corrections,
                    derivatives,
                });
                demand(
                    max_degree(&s.c) < dc,
                    Code::VerificationFailed,
                    "strict dominant forcing degree drop",
                )?;
            }
        } else {
            // The coefficient of t^n: the homogeneous family one level down.
            let k = s.n;
            let below = h - 1;
            let b0 = coefficient_at(&r, &s.b, 0);
            let a = if hyp {
                let n = tower.rational(ctx, below, &Rational::integer(BigInt::from(k)))?;
                let shift = tower.mul(ctx, below, &n, &tower.levels[h - 2].rule)?;
                tower.add(ctx, below, &b0, &shift)?
            } else {
                b0
            };
            demand(
                dc as i64 <= k,
                Code::VerificationFailed,
                "descending parent coefficient coverage",
            )?;
            let inputs = s.c.iter().map(|c| coefficient_at(&r, c, k)).collect();
            return Ok(Err((
                s,
                k,
                Request::Homogeneous {
                    h: below,
                    a,
                    forcing: inputs,
                },
            )));
        }
    }
    Ok(Ok(s))
}

/// The polynomial solutions once no degree is left: the terminal constraint and the basis, checked within the bound.
fn solved(
    ctx: &mut Ctx,
    r: &LevelRing<'_>,
    h: usize,
    (s, original, n): (SpdeState, usize, i64),
    progress: Progress,
) -> Res<Step> {
    let (basis, terminal) = finish(ctx, r, h, s, original)?;
    let basis = checked_basis(ctx, r, h, n, basis)?;
    Ok(Step::Done(Answer::Polynomial(Rc::new(PolynomialSolution {
        spde: progress.spde,
        coefficients: progress.coefficients,
        terminal,
        basis,
    }))))
}

fn polynomial_solutions(ctx: &mut Ctx, tower: &Tower, frame: Frame, input: Option<Answer>) -> Res<Step> {
    let Frame { request, key, stage } = frame;
    let Request::Polynomial { h, a, b, c, n } = &request else {
        return fail(Code::VerificationFailed, "polynomial frame");
    };
    let h = *h;
    let r = level_ring(tower, h)?;
    let (state, original, mut progress) = match (stage, input) {
        (Stage::Start, _) => {
            let original = c.len();
            let mut progress = Progress::default();
            let mut s = initial(tower, h, a.clone(), b.clone(), c.clone(), *n);
            while s.n >= 0 && s.a.degree() > 0 {
                ctx.tick(1)?;
                let (next, step) = spde_step(ctx, &r, h, s, original)?;
                progress.spde.push(step);
                s = next;
            }
            if s.n >= 0 {
                s = scalar_equation(ctx, &r, s)?;
            }
            (s, original, progress)
        }
        (Stage::PolynomialParent(boxed, k, original), Some(Answer::Homogeneous(lower))) => {
            // The level below's family gives the coefficients of t^k.
            let (s, mut progress) = *boxed;
            let vectors: Vec<Vec<Rational>> = lower.basis.iter().map(|p| p.coefficients.clone()).collect();
            let next = remap(ctx, &r, h, s, &vectors, original)?;
            let mut corrections = Vec::with_capacity(lower.basis.len());
            for p in &lower.basis {
                corrections.push(monomial(ctx, &r, h, &p.value, k as u64)?);
            }
            let derivatives = correction_derivatives(ctx, tower, h, &corrections)?;
            let mut next = apply_corrections(ctx, &r, h, next, &corrections, &derivatives)?;
            demand(
                (max_degree(&next.c) as i64) < k,
                Code::VerificationFailed,
                "strict parent coefficient reduction",
            )?;
            next.n = k - 1;
            progress.coefficients.push(CoefficientStep::Parent {
                degree: k,
                parent: lower,
                derivatives,
            });
            (next, original, progress)
        }
        _ => return fail(Code::VerificationFailed, "polynomial frame stage"),
    };
    if state.n < 0 {
        return solved(ctx, &r, h, (state, original, *n), progress);
    }
    match coefficient_steps(ctx, tower, h, state, original, &mut progress)? {
        Ok(s) => solved(ctx, &r, h, (s, original, *n), progress),
        Err((s, k, child)) => wait(
            request,
            key,
            Stage::PolynomialParent(Box::new((s, progress)), k, original),
            child,
        ),
    }
}

/// Each member is a polynomial within the proved degree bound.
pub(crate) fn checked_basis(
    ctx: &mut Ctx,
    r: &LevelRing<'_>,
    h: usize,
    n: i64,
    basis: Vec<BasisMember>,
) -> Res<Vec<BasisMember>> {
    for m in &basis {
        let p = polynomial(ctx, r, h, &m.value)?;
        demand(
            if n < 0 { p.is_zero() } else { p.degree() as i64 <= n },
            Code::VerificationFailed,
            "polynomial representative within proved degree bound",
        )?;
    }
    Ok(basis)
}

// ---------------------------------------------------------------------------------------------------------------
// The entry points.

/// The homogeneous family of y′ + a·y = Σ c_j·f_j over the field of height h (`solveRecursiveHomogeneousRde`).
pub fn solve_homogeneous(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    a: &Element,
    forcing: &[Element],
) -> Res<Rc<Homogeneous>> {
    match run(
        ctx,
        tower,
        Request::Homogeneous {
            h,
            a: a.clone(),
            forcing: forcing.to_vec(),
        },
    )? {
        Answer::Homogeneous(x) => Ok(x),
        _ => fail(Code::VerificationFailed, "homogeneous answer"),
    }
}

/// The family of y′ + a·y = b + Σ c_j·f_j over the field of height h (`solveRecursiveParametricRde`).
pub fn solve_parametric(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    a: &Element,
    b: &Element,
    forcing: &[Element],
) -> Res<Rc<Parametric>> {
    let child = Request::Parametric {
        h,
        a: a.clone(),
        b: b.clone(),
        forcing: forcing.to_vec(),
    };
    match run(ctx, tower, child)? {
        Answer::Parametric(x) => Ok(x),
        _ => fail(Code::VerificationFailed, "parametric answer"),
    }
}

/// Limited integration of f with generators over the field of height h (`solveRecursiveLimitedIntegration`).
pub fn solve_limited(ctx: &mut Ctx, tower: &Tower, h: usize, f: &Element, generators: &[Element]) -> Res<Rc<Limited>> {
    let child = Request::Limited {
        h,
        f: f.clone(),
        generators: generators.to_vec(),
    };
    match run(ctx, tower, child)? {
        Answer::Limited(x) => Ok(x),
        _ => fail(Code::VerificationFailed, "limited answer"),
    }
}

/// The degree bound of A·P′ + B·P = Σ c_j·C_j over the field of height h (`boundRecursiveDegree`).
pub fn bound_degree(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    a: &Poly<Element>,
    b: &Poly<Element>,
    c: &[Poly<Element>],
) -> Res<Rc<DegreeBound>> {
    let child = Request::Degree {
        h,
        a: a.clone(),
        b: b.clone(),
        c: c.to_vec(),
    };
    match run(ctx, tower, child)? {
        Answer::Degree(x) => Ok(x),
        _ => fail(Code::VerificationFailed, "degree answer"),
    }
}

/// The polynomial solutions of degree at most n (`solveRecursivePolynomial`).
pub fn solve_polynomial(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    a: &Poly<Element>,
    b: &Poly<Element>,
    c: &[Poly<Element>],
    n: i64,
) -> Res<Rc<PolynomialSolution>> {
    let child = Request::Polynomial {
        h,
        a: a.clone(),
        b: b.clone(),
        c: c.to_vec(),
        n,
    };
    match run(ctx, tower, child)? {
        Answer::Polynomial(x) => Ok(x),
        _ => fail(Code::VerificationFailed, "polynomial answer"),
    }
}

/// The parametric family with the rank-block solver's evidence (`solveCompactRecursiveParametricRde`).
pub fn solve_compact_parametric(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    a: &Element,
    b: &Element,
    forcing: &[Element],
) -> Res<Parametric> {
    let mut all = vec![b.clone()];
    all.extend_from_slice(forcing);
    let homogeneous = solve_homogeneous(ctx, tower, h, a, &all)?;
    parametric_from(ctx, tower, h, (a, b, forcing), homogeneous, true)
}

/// Limited integration with the rank-block solver's evidence (`solveCompactRecursiveLimitedIntegration`).
pub fn solve_compact_limited(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    f: &Element,
    generators: &[Element],
) -> Res<Limited> {
    let zero = tower.zero(h);
    let rde = Rc::new(solve_compact_parametric(ctx, tower, h, &zero, f, generators)?);
    limited_from(ctx, tower, h, (f, generators), rde, true)
}

/// The compact parametric family from a retained homogeneous family (`completeCompactRecursiveParametricRde`): only
/// the rank-block evidence is built.
pub(crate) fn compact_parametric_from(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    request: (&Element, &Element, &[Element]),
    homogeneous: Rc<Homogeneous>,
) -> Res<Parametric> {
    parametric_from(ctx, tower, h, request, homogeneous, true)
}

/// Compact limited integration from a retained homogeneous family of [f, generators…] with a = 0
/// (`completeCompactRecursiveLimitedIntegration`).
pub(crate) fn compact_limited_from(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    (f, generators): (&Element, &[Element]),
    homogeneous: Rc<Homogeneous>,
) -> Res<Limited> {
    let zero = tower.zero(h);
    let rde = Rc::new(parametric_from(
        ctx,
        tower,
        h,
        (&zero, f, generators),
        homogeneous,
        true,
    )?);
    limited_from(ctx, tower, h, (f, generators), rde, true)
}

#[cfg(test)]
mod tests;
