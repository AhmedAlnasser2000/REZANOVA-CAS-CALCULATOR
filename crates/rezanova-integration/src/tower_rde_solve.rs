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

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::coefficients::{TowerSystem, descend};
use crate::compact::{CompactOutcome, solve_compact};
use crate::conditions::{ConditionSource, Conditions, conditions, tower_sources};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, RationalField, Ring};
use crate::linear::{LinearSystem, Outcome, solve_linear_system};
use crate::param_rde::solve_parametric_rde;
use crate::poly::{Poly, divide, extended_gcd};
use crate::rational::Rational;
use crate::tower::{Element, Kind, Tower};
use crate::tower_field::{level_ring, polynomial, value};
use crate::tower_poles::extract_constant;
use crate::tower_rde::{
    LevelRing, RdePair, bound_denominator, check_rde_pair, homogeneous_constraints, native_combination, normalize_rde,
    polynomial_combination, polynomial_equation, rational_vector_combination,
};
use crate::tower_relations::{Membership, Resonance, from_qx, hyperexponential_resonance, qx, to_qx, tower_membership};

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

/// The homogeneous family (`RecursiveHomogeneousRde`): a basis of the (c, y) with y′ + a·y = Σ c_j·f_j.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Homogeneous {
    /// The degree bound, above Q(x).
    pub degree: Option<DegreeBound>,
    /// The basis.
    pub basis: Vec<RdePair>,
    /// The system over Q whose nullspace must be empty.
    pub independence: LinearSystem<Rational>,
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
    /// The constant-free members, the directions at the pivots of their constants.
    pub family: Option<Family>,
    /// The conditions of the tower, the request and the family.
    pub conditions: Conditions,
}

// ---------------------------------------------------------------------------------------------------------------
// Linear algebra over Q.

/// The reduced-echelon nullspace of a homogeneous system (it must be consistent).
fn kernel(ctx: &mut Ctx, system: &LinearSystem<Rational>, what: &str) -> Res<(Vec<usize>, Vec<Vec<Rational>>)> {
    let s = solve_linear_system(ctx, &RationalField, system)?;
    match s.outcome {
        Outcome::Consistent { nullspace, .. } => Ok((s.pivots, nullspace)),
        Outcome::Inconsistent { .. } => fail(Code::VerificationFailed, what),
    }
}

/// The constant solutions of Σ λ_i·polynomials[i] = 0 over the level below (`constrain`).
fn constrain(ctx: &mut Ctx, r: &LevelRing<'_>, polynomials: &[Poly<Element>]) -> Res<Vec<Vec<Rational>>> {
    let system = homogeneous_constraints(r, polynomials);
    let descended = descend(ctx, r.base.tower, r.base.h, &system)?;
    Ok(kernel(ctx, &descended, "homogeneous polynomial constraints")?.1)
}

// ---------------------------------------------------------------------------------------------------------------
// The polynomial solutions (`recursive-rde-polynomial.ts`).

/// SPDE's state: A·P′ + B·P = Σ c_j·C_j with P = scale·Q + Σ correction, the constants mapped to the original ones.
#[derive(Clone, Debug)]
struct SpdeState {
    a: Poly<Element>,
    b: Poly<Element>,
    c: Vec<Poly<Element>>,
    n: i64,
    map: Vec<Vec<Rational>>,
    correction: Vec<Element>,
    scale: Element,
}

fn initial(tower: &Tower, h: usize, a: Poly<Element>, b: Poly<Element>, c: Vec<Poly<Element>>, n: i64) -> SpdeState {
    let k = c.len();
    let map = (0..k)
        .map(|i| {
            (0..k)
                .map(|j| if i == j { Rational::one() } else { Rational::zero() })
                .collect()
        })
        .collect();
    SpdeState {
        a,
        b,
        c,
        n,
        map,
        correction: vec![tower.zero(h); k],
        scale: tower.one(h),
    }
}

fn max_degree(c: &[Poly<Element>]) -> isize {
    c.iter().map(Poly::degree).max().unwrap_or(-1)
}

/// The state restricted to the combinations `vectors` of its equations (`remap`).
fn remap(
    ctx: &mut Ctx,
    r: &LevelRing<'_>,
    h: usize,
    s: SpdeState,
    vectors: &[Vec<Rational>],
    original: usize,
) -> Res<SpdeState> {
    let tower = r.base.tower;
    let (mut map, mut correction, mut c) = (Vec::new(), Vec::new(), Vec::new());
    for v in vectors {
        map.push(rational_vector_combination(ctx, &s.map, v, original)?);
        correction.push(native_combination(ctx, tower, h, &s.correction, v)?);
        c.push(polynomial_combination(ctx, r, &s.c, v)?);
    }
    Ok(SpdeState {
        map,
        correction,
        c,
        ..s
    })
}

/// One SPDE step (`produceSpde`, `replaySpde`).
fn spde_step(ctx: &mut Ctx, r: &LevelRing<'_>, h: usize, s: SpdeState, original: usize) -> Res<SpdeState> {
    let tower = r.base.tower;
    let g = extended_gcd(ctx, r, &s.a, &s.b)?.gcd;
    let da = divide(ctx, r, &s.a, &g)?;
    let db = divide(ctx, r, &s.b, &g)?;
    demand(
        da.remainder.is_zero() && db.remainder.is_zero(),
        Code::VerificationFailed,
        "SPDE exact content extraction",
    )?;
    let mut forcing = Vec::with_capacity(s.c.len());
    for c in &s.c {
        forcing.push(divide(ctx, r, c, &g)?);
    }
    let remainders: Vec<Poly<Element>> = forcing.iter().map(|d| d.remainder.clone()).collect();
    let quotients: Vec<Poly<Element>> = forcing.into_iter().map(|d| d.quotient).collect();
    let vectors = constrain(ctx, r, &remainders)?;
    let next = remap(ctx, r, h, s, &vectors, original)?;
    let mut c = Vec::with_capacity(vectors.len());
    for (v, full) in vectors.iter().zip(&next.c) {
        let q = polynomial_combination(ctx, r, &quotients, v)?;
        demand(
            r.mul(ctx, &q, &g)? == *full,
            Code::VerificationFailed,
            "SPDE divisible forcing reconstruction",
        )?;
        c.push(q);
    }
    let (a, b) = (da.quotient, db.quotient);
    let degree = a.degree();
    if degree == 0 {
        return Ok(SpdeState { a, b, c, ..next });
    }
    let inverse = extended_gcd(ctx, r, &a, &b)?;
    demand(
        inverse.gcd == r.one(),
        Code::VerificationFailed,
        "SPDE invertible coefficient residue",
    )?;
    let av = value(ctx, r, h, &a)?;
    let dav = tower.derive(ctx, h, &av)?;
    let da = polynomial(ctx, r, h, &dav)?;
    let (mut new_c, mut corrections) = (Vec::with_capacity(c.len()), Vec::with_capacity(c.len()));
    for (ci, correction) in c.iter().zip(&next.correction) {
        let tc = r.mul(ctx, &inverse.t, ci)?;
        let residue = divide(ctx, r, &tc, &a)?.remainder;
        let rv = value(ctx, r, h, &residue)?;
        let br = r.mul(ctx, &b, &residue)?;
        let rest = r.sub(ctx, ci, &br)?;
        let q = divide(ctx, r, &rest, &a)?;
        demand(
            q.remainder.is_zero(),
            Code::VerificationFailed,
            "SPDE exact residue correction",
        )?;
        let drv = tower.derive(ctx, h, &rv)?;
        let dr = polynomial(ctx, r, h, &drv)?;
        new_c.push(r.sub(ctx, &q.quotient, &dr)?);
        let scaled = tower.mul(ctx, h, &next.scale, &rv)?;
        corrections.push(tower.add(ctx, h, correction, &scaled)?);
    }
    let b = r.add(ctx, &b, &da)?;
    let scale = tower.mul(ctx, h, &next.scale, &av)?;
    Ok(SpdeState {
        a,
        b,
        c: new_c,
        correction: corrections,
        scale,
        n: next.n - degree as i64,
        map: next.map,
    })
}

/// A = 1, dividing B and the C_j by A's constant (`scalarEquation`).
fn scalar_equation(ctx: &mut Ctx, r: &LevelRing<'_>, s: SpdeState) -> Res<SpdeState> {
    demand(
        s.a.degree() == 0,
        Code::VerificationFailed,
        "polynomial terminal differential coefficient",
    )?;
    let lead = r.leading(&s.a)?;
    let inverse = r.base.inverse(ctx, &lead)?;
    let b = r.scale(ctx, &s.b, &inverse)?;
    let mut c = Vec::with_capacity(s.c.len());
    for ci in &s.c {
        c.push(r.scale(ctx, ci, &inverse)?);
    }
    Ok(SpdeState { a: r.one(), b, c, ..s })
}

/// coefficient·t^degree as an element of height h (`monomial`).
fn monomial(ctx: &mut Ctx, r: &LevelRing<'_>, h: usize, coefficient: &Element, degree: u64) -> Res<Element> {
    let tower = r.base.tower;
    if tower.is_zero(coefficient) {
        return Ok(tower.zero(h));
    }
    ctx.allocate(degree.saturating_add(1))?;
    let mut cs = vec![tower.zero(h - 1); degree as usize + 1];
    cs[degree as usize] = coefficient.clone();
    let p = r.make(ctx, cs)?;
    value(ctx, r, h, &p)
}

/// Subtracts the corrections' images from the C_j (`removeCorrections`).
fn remove_corrections(
    ctx: &mut Ctx,
    r: &LevelRing<'_>,
    h: usize,
    s: SpdeState,
    corrections: &[Element],
) -> Res<SpdeState> {
    let tower = r.base.tower;
    demand(
        corrections.len() == s.c.len(),
        Code::VerificationFailed,
        "polynomial correction coverage",
    )?;
    let b = value(ctx, r, h, &s.b)?;
    let (mut c, mut correction) = (Vec::with_capacity(s.c.len()), Vec::with_capacity(s.c.len()));
    for ((ci, total), x) in s.c.iter().zip(&s.correction).zip(corrections) {
        let dx = tower.derive(ctx, h, x)?;
        let bx = tower.mul(ctx, h, &b, x)?;
        let image = tower.add(ctx, h, &dx, &bx)?;
        let p = polynomial(ctx, r, h, &image)?;
        c.push(r.sub(ctx, ci, &p)?);
        let scaled = tower.mul(ctx, h, &s.scale, x)?;
        correction.push(tower.add(ctx, h, total, &scaled)?);
    }
    Ok(SpdeState { c, correction, ..s })
}

/// The coefficient of t^k (zero beyond the degree).
fn coefficient_at(r: &LevelRing<'_>, p: &Poly<Element>, k: i64) -> Element {
    usize::try_from(k)
        .ok()
        .and_then(|k| p.coefficient(k).cloned())
        .unwrap_or_else(|| r.base.zero())
}

/// The basis once no degree is left (`finish`).
fn finish(ctx: &mut Ctx, r: &LevelRing<'_>, h: usize, s: SpdeState, original: usize) -> Res<Vec<BasisMember>> {
    let vectors = constrain(ctx, r, &s.c)?;
    let next = remap(ctx, r, h, s, &vectors, original)?;
    demand(
        next.c.iter().all(Poly::is_zero),
        Code::VerificationFailed,
        "complete polynomial terminal zero equation",
    )?;
    Ok(next
        .map
        .into_iter()
        .zip(next.correction)
        .map(|(coefficients, value)| BasisMember { coefficients, value })
        .collect())
}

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
    Polynomial(Rc<Vec<BasisMember>>),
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

/// The reductions of a homogeneous problem above Q(x): the gauge, U and the polynomial equation.
#[derive(Clone, Debug)]
struct Reduced {
    gauge: Element,
    denominator: Poly<Element>,
    a: Poly<Element>,
    b: Poly<Element>,
    c: Vec<Poly<Element>>,
}

/// The degree bound's leading data (`data`).
#[derive(Clone, Debug)]
struct DegreeData {
    baseline: u64,
    alpha: Element,
    beta: Element,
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
    PolynomialParent(Box<SpdeState>, i64, usize),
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

/// The system over Q saying that a combination of the basis has zero constants and zero value
/// (`independenceSystem`).
fn independence(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    forcing: usize,
    basis: &[RdePair],
) -> Res<LinearSystem<Rational>> {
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
    let system = TowerSystem {
        columns: basis.len(),
        matrix,
        rhs: vec![tower.zero(h); forcing + 1],
    };
    descend(ctx, tower, h, &system)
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
            let Some((_, directions)) = rational.family else {
                return fail(Code::VerificationFailed, "homogeneous base equation consistency");
            };
            let mut basis = Vec::with_capacity(directions.len());
            for d in directions {
                let v = from_qx(ctx, tower, &d.value)?;
                basis.push(pair(ctx, tower, 1, d.coefficients, v)?);
            }
            finish_homogeneous(ctx, tower, h, a, forcing, None, basis)
        }
        (Stage::Start, _) => {
            let norm = normalize_rde(ctx, tower, h, a, forcing)?;
            let den = bound_denominator(ctx, tower, h, &norm.coefficient, &norm.forcing)?;
            let eq = polynomial_equation(ctx, tower, h, &norm.coefficient, &norm.forcing, &den.denominator)?;
            let reduced = Reduced {
                gauge: norm.gauge,
                denominator: den.denominator,
                a: eq.a.clone(),
                b: eq.b.clone(),
                c: eq.c.clone(),
            };
            let child = Request::Degree {
                h,
                a: eq.a,
                b: eq.b,
                c: eq.c,
            };
            wait(request, key, Stage::HomogeneousDegree(Box::new(reduced)), child)
        }
        (Stage::HomogeneousDegree(reduced), Some(Answer::Degree(bound))) => {
            let child = Request::Polynomial {
                h,
                a: reduced.a.clone(),
                b: reduced.b.clone(),
                c: reduced.c.clone(),
                n: bound.bound as i64,
            };
            wait(request, key, Stage::HomogeneousPolynomial(reduced, bound), child)
        }
        (Stage::HomogeneousPolynomial(reduced, bound), Some(Answer::Polynomial(solutions))) => {
            let r = level_ring(tower, h)?;
            let u = value(ctx, &r, h, &reduced.denominator)?;
            let divisor = tower.mul(ctx, h, &reduced.gauge, &u)?;
            let mut basis = Vec::with_capacity(solutions.len());
            for p in solutions.iter() {
                let v = tower.div(ctx, h, &p.value, &divisor)?;
                basis.push(pair(ctx, tower, h, p.coefficients.clone(), v)?);
            }
            let degree = Some((*bound).clone());
            finish_homogeneous(ctx, tower, h, a, forcing, degree, basis)
        }
        _ => fail(Code::VerificationFailed, "homogeneous frame stage"),
    }
}

fn finish_homogeneous(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    a: &Element,
    forcing: &[Element],
    degree: Option<DegreeBound>,
    basis: Vec<RdePair>,
) -> Res<Step> {
    let zero = tower.zero(h);
    for p in &basis {
        check_rde_pair(ctx, tower, h, a, &zero, forcing, p)?;
    }
    let system = independence(ctx, tower, h, forcing.len(), &basis)?;
    let (_, nullspace) = kernel(ctx, &system, "paired solution independence")?;
    demand(
        nullspace.is_empty(),
        Code::VerificationFailed,
        "paired solution independence",
    )?;
    Ok(Step::Done(Answer::Homogeneous(Rc::new(Homogeneous {
        degree,
        basis,
        independence: system,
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
    let coefficients: Vec<Vec<Rational>> = basis.iter().map(|p| p.coefficients.clone()).collect();
    let values: Vec<Element> = basis.iter().map(|p| p.value.clone()).collect();
    let derivatives: Vec<Element> = basis.iter().map(|p| p.derivative.clone()).collect();
    let cs = rational_vector_combination(ctx, &coefficients, vector, forcing + 1)?;
    let value = native_combination(ctx, tower, h, &values, vector)?;
    let derivative = native_combination(ctx, tower, h, &derivatives, vector)?;
    demand(
        tower.derive(ctx, h, &value)? == derivative,
        Code::VerificationFailed,
        "affine pair derivative",
    )?;
    Ok(RdePair {
        coefficients: cs[1..].to_vec(),
        value,
        derivative,
    })
}

/// The slice where the constant of b is 1 (`recursiveRdeSliceSystem`).
fn slice_system(basis: &[RdePair]) -> LinearSystem<Rational> {
    LinearSystem {
        columns: basis.len(),
        matrix: vec![basis.iter().map(|p| p.coefficients[0].clone()).collect()],
        rhs: vec![Rational::one()],
    }
}

/// A particular solution and a nullspace basis.
type Solution = (Vec<Rational>, Vec<Vec<Rational>>);

/// The solutions of a system over Q, by the reduced echelon form or the rank-block solver: the particular solution
/// and the nullspace, or `None` when inconsistent, with the pivots.
fn solve_q(ctx: &mut Ctx, system: &LinearSystem<Rational>, compact: bool) -> Res<(Option<Solution>, Vec<usize>)> {
    if compact {
        let s = solve_compact(ctx, system)?;
        return Ok(match s.outcome {
            CompactOutcome::Consistent(p) => (Some((p, s.nullspace)), s.pivots),
            CompactOutcome::Inconsistent(_) => (None, s.pivots),
        });
    }
    let s = solve_linear_system(ctx, &RationalField, system)?;
    Ok(match s.outcome {
        Outcome::Consistent { particular, nullspace } => (Some((particular, nullspace)), s.pivots),
        Outcome::Inconsistent { .. } => (None, s.pivots),
    })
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
    if compact {
        let (independent, _) = solve_q(ctx, &homogeneous.independence, true)?;
        demand(
            independent.is_some_and(|(_, n)| n.is_empty()),
            Code::VerificationFailed,
            "compact paired differential/coefficient independence",
        )?;
    }
    let (slice, _) = solve_q(ctx, &slice_system(&homogeneous.basis), compact)?;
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
    let mut sources = tower_sources(ctx, tower, h)?;
    let request = |path: &str, value: &Element| ConditionSource {
        path: path.into(),
        height: h,
        value: value.clone(),
        nonzero: false,
    };
    sources.push(request("request.a", a));
    sources.push(request("request.b", b));
    for (i, f) in forcing.iter().enumerate() {
        sources.push(request(&format!("request.forcing.{i}"), f));
    }
    if let Some(family) = &family {
        sources.push(request("family.particular", &family.particular.value));
        for (i, d) in family.directions.iter().enumerate() {
            sources.push(request(&format!("family.direction.{i}"), &d.value));
        }
    }
    let conditions = conditions(ctx, tower, h, &sources)?;
    Ok(Parametric {
        homogeneous,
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
    let family = match &rde.family {
        None => None,
        Some(family) => {
            // Each member made constant-free (`normalizeRecursiveLimitedPair`).
            let mut normalized = Vec::with_capacity(family.directions.len() + 1);
            for p in core::iter::once(&family.particular).chain(&family.directions) {
                let constant = extract_constant(ctx, tower, h, &p.value)?;
                let c = tower.rational(ctx, h, &constant)?;
                let value = tower.sub(ctx, h, &p.value, &c)?;
                normalized.push(RdePair {
                    coefficients: p.coefficients.clone(),
                    value,
                    derivative: p.derivative.clone(),
                });
            }
            // The directions at the pivots of their constants (`recursiveLimitedProjectionSystem`).
            let n = generators.len();
            let projection = LinearSystem {
                columns: family.directions.len(),
                matrix: (0..n)
                    .map(|i| family.directions.iter().map(|d| d.coefficients[i].clone()).collect())
                    .collect(),
                rhs: vec![Rational::zero(); n],
            };
            let (solution, pivots) = solve_q(ctx, &projection, compact)?;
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
            Some(Family {
                particular: normalized[0].clone(),
                directions,
            })
        }
    };
    let mut sources = tower_sources(ctx, tower, h)?;
    let source = |path: &str, value: &Element| ConditionSource {
        path: path.into(),
        height: h,
        value: value.clone(),
        nonzero: false,
    };
    sources.push(source("input", f));
    for (i, g) in generators.iter().enumerate() {
        sources.push(source(&format!("generator.{i}"), g));
    }
    if let Some(family) = &family {
        sources.push(source("primitive.particular", &family.particular.value));
        for (i, d) in family.directions.iter().enumerate() {
            sources.push(source(&format!("primitive.direction.{i}"), &d.value));
        }
    }
    let conditions = conditions(ctx, tower, h, &sources)?;
    Ok(Limited {
        rde,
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
            let data = DegreeData { baseline, alpha, beta };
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

fn done_degree(
    data: &DegreeData,
    membership: Option<Membership>,
    limited: Option<Rc<Limited>>,
    hyper: Option<Resonance>,
) -> Res<Step> {
    let mut extra = match &limited {
        Some(l) => limited_degree(l)?,
        None => None,
    };
    if let Some(r) = &hyper
        && r.actual
        && let Some(x) = &r.exponent
        && x.is_integer()
        && !x.numerator().is_negative()
    {
        extra = Some(x.numerator().to_u64().unwrap_or(u64::MAX));
    }
    let bound = extra.map_or(data.baseline, |e| e.max(data.baseline));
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
) -> Res<Result<Vec<BasisMember>, (SpdeState, i64, Request)>> {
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
                let vectors = constrain(ctx, &r, &top)?;
                s = remap(ctx, &r, h, s, &vectors, original)?;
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
                s = remove_corrections(ctx, &r, h, s, &corrections)?;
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
    Ok(Ok(finish(ctx, &r, h, s, original)?))
}

fn polynomial_solutions(ctx: &mut Ctx, tower: &Tower, frame: Frame, input: Option<Answer>) -> Res<Step> {
    let Frame { request, key, stage } = frame;
    let Request::Polynomial { h, a, b, c, n } = &request else {
        return fail(Code::VerificationFailed, "polynomial frame");
    };
    let h = *h;
    let r = level_ring(tower, h)?;
    let state = match (stage, input) {
        (Stage::Start, _) => {
            let original = c.len();
            let mut s = initial(tower, h, a.clone(), b.clone(), c.clone(), *n);
            while s.n >= 0 && s.a.degree() > 0 {
                ctx.tick(1)?;
                s = spde_step(ctx, &r, h, s, original)?;
            }
            if s.n >= 0 {
                s = scalar_equation(ctx, &r, s)?;
            }
            (s, original)
        }
        (Stage::PolynomialParent(s, k, original), Some(Answer::Homogeneous(lower))) => {
            // The level below's family gives the coefficients of t^k.
            let vectors: Vec<Vec<Rational>> = lower.basis.iter().map(|p| p.coefficients.clone()).collect();
            let next = remap(ctx, &r, h, *s, &vectors, original)?;
            let mut corrections = Vec::with_capacity(lower.basis.len());
            for p in &lower.basis {
                corrections.push(monomial(ctx, &r, h, &p.value, k as u64)?);
            }
            let mut next = remove_corrections(ctx, &r, h, next, &corrections)?;
            demand(
                (max_degree(&next.c) as i64) < k,
                Code::VerificationFailed,
                "strict parent coefficient reduction",
            )?;
            next.n = k - 1;
            (next, original)
        }
        _ => return fail(Code::VerificationFailed, "polynomial frame stage"),
    };
    let (state, original) = state;
    if state.n < 0 {
        let basis = finish(ctx, &r, h, state, original)?;
        return Ok(Step::Done(Answer::Polynomial(Rc::new(checked_basis(
            ctx, &r, h, *n, basis,
        )?))));
    }
    match coefficient_steps(ctx, tower, h, state, original)? {
        Ok(basis) => Ok(Step::Done(Answer::Polynomial(Rc::new(checked_basis(
            ctx, &r, h, *n, basis,
        )?)))),
        Err((s, k, child)) => wait(request, key, Stage::PolynomialParent(Box::new(s), k, original), child),
    }
}

/// Each member is a polynomial within the proved degree bound.
fn checked_basis(ctx: &mut Ctx, r: &LevelRing<'_>, h: usize, n: i64, basis: Vec<BasisMember>) -> Res<Vec<BasisMember>> {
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
) -> Res<Rc<Vec<BasisMember>>> {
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

#[cfg(test)]
mod tests;
