// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Complete real zero sets of target-dependent expressions built from rational operations, exp, log, Lambert W,
//! absolute values and real radicals, as exact closed forms (port of `generators/inversion.ts`): points, and
//! intervals where the expression vanishes identically.
//!
//! A worklist of goals "H(v) = L" (L a closed-form constant; v the current variable, with x = back(v)) is processed
//! with an explicit stack, so chains of any depth are solved by the same code:
//! - H rational in v: exact polynomial roots (slice 1), or, with a transcendental level, degree 1 always and degree 2
//!   for inner equations (radicals; the discriminant sign is certified);
//! - one kernel κ: solve the rational equation in κ, then invert κ (exp, log, W₀, W₋₁, |·|, real radicals) with its
//!   range conditions;
//! - absolute values elsewhere: lazy branching on the signs of their arguments;
//! - radicals of one base: one generator t = v^{1/L}; of several bases, nested, or algebraic constants alongside: the
//!   tower norm, each candidate confirmed;
//! - trig kernels: families of zeros (periodic, or in integer parameters through further kernels), several kernels by
//!   the half-angle substitution, sums of inverse trig kernels by elimination (`periodic/inversion`);
//! - a product with several target-dependent factors at level 0: the factors' zeros;
//! - several exponential kernels: the exponent lattice gives one generator;
//! - logarithmic kernels: one factor class, or several combined linearly (then exponentiated);
//! - the variable also outside kernels: the Lambert class.
//!
//! Every step is an equivalence on the natural domain, so the list is complete. TypeScript throws its refusals and
//! catches them at this module's boundary; here they travel as [`Thrown`].

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::decision::rational_form::{
    CPoly, ExactPoly, Recognition, Refusal, exact_polynomial, owners, rational_form,
};
use crate::core::decision::univariate::zeros_of as polynomial_zeros;
use crate::core::execution::{Code, EqError, Res};
use crate::core::insertion::InsertionMap;
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, ExactValue, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::real_order::real_sign;

use super::constants::{is_zero as log_linear_is_zero, parse_log_linear};
use super::lambert::solve_lambert_form;
use super::lattice::{
    CERTIFIED_NUMERICS, bivariate_terms, exponential_lattice, factor_expression, factor_log_argument,
    polynomial_coefficients, rational_ratio, replace_subexpressions, scan_kernels,
};
use super::normal_form::depends_on;
use super::samples::sample_between;
use crate::core::composition::injective::cancel_injective;
use crate::core::composition::zeros::{SearchBox, range_zeros};
use crate::core::constraints::elimination::{Eliminated, eliminate_radicals};
use crate::core::constraints::piecewise::{Piecewise, abs_piecewise, contains_abs};
use crate::core::constraints::radical_chain::radical_chain_zeros;
use crate::core::constraints::radicals::{as_radical, invert_radical, same_base_substitution};
use crate::core::periodic::families::{FamilyZeros, PeriodicZeros, merge_affine_families};
use crate::core::periodic::inversion::{
    ARCS, COMPOSITION, Goal, Halved, Quadratic, Rooted, Sink, TRIG, arc_sum, half_angle, invert_arc, invert_trig,
    parametric_step,
};

/// A refusal on its way to the boundary that catches it, or an algebra error or stop passing through.
#[derive(Debug)]
pub enum Thrown {
    /// A refusal naming its owner.
    Refused(Refusal),
    /// An error that no refusal handler catches.
    Err(EqError),
}

impl From<EqError> for Thrown {
    fn from(e: EqError) -> Thrown {
        Thrown::Err(e)
    }
}

/// Results that may carry a thrown refusal.
pub type Z<T> = Result<T, Thrown>;

/// Throws a refusal.
pub fn refuse<T>(owner: &str, detail: impl Into<String>) -> Z<T> {
    Err(Thrown::Refused(Refusal::new(owner, detail)))
}

/// An interval (open end: ±∞, `None`) on which the expression is zero wherever defined.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZeroInterval {
    /// Lower end.
    pub lo: Option<ExprId>,
    /// Upper end.
    pub hi: Option<ExprId>,
    /// Whether `lo` belongs.
    pub lo_closed: bool,
    /// Whether `hi` belongs.
    pub hi_closed: bool,
}

/// A zero set (TypeScript's optional lists are empty here when absent).
#[derive(Clone, Debug, Default)]
pub struct Zeros {
    /// Zero points.
    pub values: Vec<ExprId>,
    /// Zero intervals.
    pub intervals: Vec<ZeroInterval>,
    /// Affine families r + P·ℤ.
    pub periodic: Vec<PeriodicZeros>,
    /// Families in integer parameters with ranges.
    pub families: Vec<FamilyZeros>,
}

/// The zeros of an expression.
#[derive(Clone, Debug)]
pub enum ZeroResult {
    /// Its zero set.
    Zeros(Zeros),
    /// Zero wherever defined.
    All,
    /// Not decided here.
    Refused(Refusal),
}

/// Fresh placeholder names per top-level call (shared with nested calls); they never appear in results.
#[derive(Debug, Default)]
pub struct Fresh(u64);

impl Fresh {
    /// A new counter.
    pub fn new() -> Fresh {
        Fresh(0)
    }

    /// The next name with `prefix`.
    pub fn name(&mut self, prefix: &str) -> String {
        self.0 += 1;
        format!("{prefix}{}", self.0)
    }
}

/// Exact zero test for closed forms we can decide; None when undecidable here.
pub fn provably_zero(store: &mut ExpressionStore, id: ExprId) -> Res<Option<bool>> {
    if let Some(v) = store.number_value(id) {
        return Ok(Some(v.num.is_zero()));
    }
    match evaluate_exact(store, id, EvaluationDomain::Real)? {
        Evaluation::Exact(ExactValue::Rational(v)) => return Ok(Some(v.num.is_zero())),
        Evaluation::Exact(_) => return Ok(Some(false)),
        _ => {}
    }
    match parse_log_linear(store, id)? {
        Some(ll) => Ok(Some(log_linear_is_zero(&mut store.ctx, &ll)?)),
        None => Ok(None),
    }
}

fn lift_coefficients(store: &mut ExpressionStore, p: &CPoly) -> Res<Vec<ExprId>> {
    match p {
        CPoly::Q(c) => {
            let mut out = Vec::with_capacity(c.len());
            for v in c {
                out.push(store.number(v.clone())?);
            }
            Ok(out)
        }
        CPoly::E(c) => Ok(c.clone()),
    }
}

fn is_true(z: Option<bool>) -> bool {
    z == Some(true)
}

fn plus_minus_root(store: &mut ExpressionStore, c0: ExprId, c2: ExprId) -> Res<Rooted> {
    // a·v² + c = 0: v = ±√(−c/a), with the sign of −c/a certified.
    let d = store.div(c0, c2)?;
    let q = store.neg(d)?;
    let sq = real_sign(store, q)?;
    if sq < 0 {
        return Ok(Rooted::Values(Vec::new()));
    }
    if sq == 0 {
        return Ok(Rooted::Values(vec![store.integer(0)?]));
    }
    let r = store.sqrt(q)?;
    Ok(Rooted::Values(vec![r, store.neg(r)?]))
}

/// Zeros of H(v) − L for H rational in v. `Quadratic::Yes` allows degree 2 with a transcendental constant term;
/// `Quadratic::Any` allows degree 2 with every coefficient transcendental (the half-angle polynomials of slice 4), the
/// signs of the leading coefficient and the discriminant certified.
pub fn solve_rational(
    store: &mut ExpressionStore,
    h: ExprId,
    level: ExprId,
    v: &str,
    quadratic: Quadratic,
) -> Z<Rooted> {
    let e = store.sub(h, level)?;
    let f = match rational_form(store, e, v)? {
        Recognition::Form(f) => f,
        Recognition::UndefinedEverywhere(_) => return Ok(Rooted::Values(Vec::new())),
        Recognition::Refused(r) => return Err(Thrown::Refused(Refusal::new(&r.owner, r.detail))),
    };
    match exact_polynomial(store, &f.num, EvaluationDomain::Real)? {
        ExactPoly::Undefined(_) => return Ok(Rooted::Values(Vec::new())),
        ExactPoly::Ok(p) => {
            if p.is_zero() {
                return Ok(Rooted::All);
            }
            let mut values = Vec::new();
            for z in polynomial_zeros(store, &p, EvaluationDomain::Real)? {
                values.push(match z {
                    ExactValue::Rational(q) => store.number(q)?,
                    ExactValue::Algebraic(root) => store.algebraic(&root)?,
                });
            }
            return Ok(Rooted::Values(values));
        }
        ExactPoly::Refused(_) => {}
    }
    // Transcendental coefficients: closed forms for low degree only.
    let mut c = lift_coefficients(store, &f.num)?;
    while let Some(&last) = c.last() {
        if is_true(provably_zero(store, last)?) {
            c.pop();
        } else {
            break;
        }
    }
    if c.is_empty() {
        return Ok(Rooted::All);
    }
    let d = c.len() - 1;
    if d == 0 {
        return Ok(Rooted::Values(Vec::new()));
    }
    if d == 1 {
        let q = store.div(c[0], c[1])?;
        return Ok(Rooted::Values(vec![store.neg(q)?]));
    }
    // a·vᵈ = 0 has the single zero 0 (a ≠ 0 after trimming).
    let mut all_zero = true;
    for &ci in &c[..d] {
        if !is_true(provably_zero(store, ci)?) {
            all_zero = false;
            break;
        }
    }
    if all_zero {
        return Ok(Rooted::Values(vec![store.integer(0)?]));
    }
    let quad = quadratic != Quadratic::No;
    if d == 2 && quad && is_true(provably_zero(store, c[1])?) {
        return Ok(plus_minus_root(store, c[0], c[2])?);
    }
    let exact_lead = matches!(
        evaluate_exact(store, c[2], EvaluationDomain::Real)?,
        Evaluation::Exact(_)
    ) && matches!(
        evaluate_exact(store, c[1], EvaluationDomain::Real)?,
        Evaluation::Exact(_)
    );
    if d == 2 && quad && (exact_lead || (quadratic == Quadratic::Any && real_sign(store, c[2])? != 0)) {
        if is_true(provably_zero(store, c[1])?) {
            return Ok(plus_minus_root(store, c[0], c[2])?);
        }
        let two = store.integer(2)?;
        let sq = store.pow(c[1], two)?;
        let four = store.integer(4)?;
        let m = store.mul(&[four, c[2], c[0]])?;
        let disc = store.sub(sq, m)?;
        let s = real_sign(store, disc)?;
        let two = store.integer(2)?;
        let two_a = store.mul(&[two, c[2]])?;
        if s < 0 {
            return Ok(Rooted::Values(Vec::new()));
        }
        if s == 0 {
            let q = store.div(c[1], two_a)?;
            return Ok(Rooted::Values(vec![store.neg(q)?]));
        }
        let r = store.sqrt(disc)?;
        let a = store.sub(r, c[1])?;
        let first = store.div(a, two_a)?;
        let b = store.add(&[r, c[1]])?;
        let nb = store.neg(b)?;
        let second = store.div(nb, two_a)?;
        return Ok(Rooted::Values(vec![first, second]));
    }
    refuse(
        owners::PARAMETERS,
        format!("degree-{d} equation with transcendental coefficients"),
    )
}

/// Goals that invert one kernel κ = c (range conditions applied exactly).
fn invert_kernel(store: &mut ExpressionStore, kernel: ExprId, c: ExprId) -> Z<Vec<(ExprId, ExprId)>> {
    let (func, arg) = match store.node(kernel).clone() {
        Node::Apply { func, arg } => (func, arg),
        _ => {
            return match as_radical(store, kernel) {
                Some(radical) => Ok(invert_radical(store, &radical, c)?
                    .into_iter()
                    .map(|g| (g.h, g.level))
                    .collect()),
                None => refuse(
                    owners::GENERATORS,
                    "power with a non-positive base and a variable exponent",
                ),
            };
        }
    };
    let plus_one = |store: &mut ExpressionStore| -> Res<i8> {
        let one = store.integer(1)?;
        let s = store.add(&[c, one])?;
        real_sign(store, s)
    };
    if ARCS.contains(&func) {
        return Ok(invert_arc(store, func, arg, c)?);
    }
    Ok(match func {
        Func::Abs => {
            let sc = real_sign(store, c)?;
            if sc < 0 {
                Vec::new()
            } else if sc == 0 {
                vec![(arg, c)]
            } else {
                vec![(arg, c), (arg, store.neg(c)?)]
            }
        }
        Func::Exp => {
            if real_sign(store, c)? <= 0 {
                Vec::new()
            } else {
                vec![(arg, store.log(c)?)]
            }
        }
        Func::Log => vec![(arg, store.exp(c)?)],
        Func::Lambertw | Func::Lambertwm1 => {
            let s = plus_one(store)?;
            if (func == Func::Lambertw && s < 0) || (func == Func::Lambertwm1 && s > 0) {
                Vec::new()
            } else {
                let e = store.exp(c)?;
                vec![(arg, store.mul(&[c, e])?)]
            }
        }
        _ => return refuse(owners::GENERATORS, format!("{} of the variable", func.name())),
    })
}

/// What a kernel is: a function, a radical, or a power with the target in its exponent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KernelKind {
    Func(Func),
    Radical,
    VariableExponent,
}

fn kernel_function(store: &ExpressionStore, k: ExprId) -> KernelKind {
    match store.node(k) {
        Node::Apply { func, .. } => KernelKind::Func(*func),
        Node::Pow { exponent, .. } => {
            if store.number_value(*exponent).is_some() {
                KernelKind::Radical
            } else {
                KernelKind::VariableExponent
            }
        }
        _ => KernelKind::VariableExponent,
    }
}

/// The worklist's state, which is also the periodic steps' sink.
struct State<'a> {
    values: InsertionMap<ExprId, ()>,
    intervals: Vec<ZeroInterval>,
    periodic: Vec<PeriodicZeros>,
    families: Vec<FamilyZeros>,
    stack: Vec<Goal>,
    fresh: &'a mut Fresh,
}

fn emit(store: &mut ExpressionStore, values: &mut InsertionMap<ExprId, ()>, goal: &Goal, v: ExprId) -> Res<()> {
    let sym = store.symbol(&goal.variable)?;
    let out = if goal.back == sym {
        v
    } else {
        store.substitute(goal.back, &BTreeMap::from([(goal.variable.clone(), v)]))?
    };
    values.insert(out, ());
    Ok(())
}

impl Sink for State<'_> {
    fn push(&mut self, goal: Goal) {
        self.stack.push(goal);
    }

    fn value(&mut self, store: &mut ExpressionStore, goal: &Goal, v: ExprId) -> Res<()> {
        emit(store, &mut self.values, goal, v)
    }

    fn periodic(&mut self, z: PeriodicZeros) {
        self.periodic.push(z);
    }

    fn family(&mut self, f: FamilyZeros) {
        self.families.push(f);
    }

    fn fresh(&mut self, prefix: &str) -> String {
        self.fresh.name(prefix)
    }

    fn solve_rational(
        &mut self,
        store: &mut ExpressionStore,
        h: ExprId,
        level: ExprId,
        v: &str,
        quadratic: Quadratic,
    ) -> Z<Rooted> {
        solve_rational(store, h, level, v, quadratic)
    }
}

/// `search`: constant bounds on x from range rows; certified numerics only looks for roots inside them.
pub fn zeros_of(
    store: &mut ExpressionStore,
    f: ExprId,
    x: &str,
    fresh: &mut Fresh,
    search: &SearchBox,
) -> Res<ZeroResult> {
    match zeros_inner(store, f, x, fresh, search) {
        Ok(z) => Ok(z),
        Err(Thrown::Refused(r)) => Ok(ZeroResult::Refused(r)),
        Err(Thrown::Err(e)) => Err(e),
    }
}

/// [`zeros_of`] with fresh names of its own and no search box.
pub fn zeros_of_alone(store: &mut ExpressionStore, f: ExprId, x: &str) -> Res<ZeroResult> {
    zeros_of(store, f, x, &mut Fresh::new(), &SearchBox::default())
}

enum Flow {
    Next,
    All,
}

fn zeros_inner(
    store: &mut ExpressionStore,
    f: ExprId,
    x: &str,
    fresh: &mut Fresh,
    search: &SearchBox,
) -> Z<ZeroResult> {
    let level = store.integer(0)?;
    let back = store.symbol(x)?;
    let mut st = State {
        values: InsertionMap::new(),
        intervals: Vec::new(),
        periodic: Vec::new(),
        families: Vec::new(),
        stack: vec![Goal {
            h: f,
            level,
            variable: x.to_string(),
            back,
            top: true,
            params: Vec::new(),
        }],
        fresh,
    };
    while let Some(g) = st.stack.pop() {
        store.ctx.tick(1)?;
        if !g.params.is_empty() {
            parametric_step(store, &g, &mut st)?;
            continue;
        }
        match goal_step(store, &g, &mut st) {
            Ok(Flow::Next) => {}
            Ok(Flow::All) => return Ok(ZeroResult::All),
            Err(Thrown::Refused(refusal))
                if refusal.owner != owners::PARAMETERS && refusal.owner != owners::SYSTEMS =>
            {
                // Composition (slice 5): the complete zero set by certified ranges, monotonicity and exact
                // candidates.
                let direct = g.variable == x && g.back == store.symbol(x)?;
                let e = store.sub(g.h, g.level)?;
                let variable = g.variable.clone();
                let fresh = &mut *st.fresh;
                let none = SearchBox::default();
                let r = range_zeros(
                    store,
                    e,
                    &variable,
                    &mut |store: &mut ExpressionStore, h: ExprId| zeros_of(store, h, &variable, fresh, &none),
                    if direct { search } else { &none },
                )?;
                match r {
                    Err(r) => return Err(Thrown::Refused(if r.specific { r } else { refusal })),
                    Ok(values) => {
                        for v in values {
                            emit(store, &mut st.values, &g, v)?;
                        }
                    }
                }
            }
            Err(e) => return Err(e),
        }
    }
    let values: Vec<ExprId> = st.values.keys().copied().collect();
    let merged = merge_affine_families(store, &values, &st.families)?;
    let mut periodic = st.periodic;
    periodic.extend(merged.periodic);
    Ok(ZeroResult::Zeros(Zeros {
        values: merged.values,
        intervals: st.intervals,
        periodic,
        families: merged.families,
    }))
}

fn push_goal(st: &mut State<'_>, g: &Goal, h: ExprId, level: ExprId) {
    st.stack.push(Goal {
        h,
        level,
        variable: g.variable.clone(),
        back: g.back,
        top: false,
        params: Vec::new(),
    });
}

fn all_or<T>(g: &Goal, owner: &str, detail: &str) -> Z<Option<T>> {
    if g.top {
        return Ok(None);
    }
    refuse(owner, detail)
}

/// One goal without integer parameters.
fn goal_step(store: &mut ExpressionStore, g: &Goal, st: &mut State<'_>) -> Z<Flow> {
    let v = g.variable.as_str();
    let level_zero = store.number_value(g.level).is_some_and(|q| q.num.is_zero());
    // A product of target-dependent factors vanishes where a factor does (domains are conditions of the decision).
    if level_zero && let Node::Mul(args) = store.node(g.h).clone() {
        let mut dependent = Vec::new();
        for &a in &args {
            if depends_on(store, a, v)? {
                dependent.push(a);
            }
        }
        if dependent.len() > 1 {
            for a in args {
                if depends_on(store, a, v)? {
                    push_goal(st, g, a, g.level);
                }
            }
            return Ok(Flow::Next);
        }
    }
    let injective = if level_zero {
        cancel_injective(store, g.h, v)?
    } else {
        None
    };
    if let Some(hs) = injective {
        for h in hs {
            push_goal(st, g, h, g.level);
        }
        return Ok(Flow::Next);
    }
    let scan = scan_kernels(store, g.h, v)?;
    if scan.kernels.is_empty() {
        match solve_rational(store, g.h, g.level, v, Quadratic::Yes)? {
            Rooted::All => {
                all_or::<()>(g, owners::GENERATORS, "an inner identity")?;
                return Ok(Flow::All);
            }
            Rooted::Values(values) => {
                for c in values {
                    emit(store, &mut st.values, g, c)?;
                }
            }
        }
        return Ok(Flow::Next);
    }
    let kinds: Vec<KernelKind> = scan.kernels.iter().map(|&k| kernel_function(store, k)).collect();
    if kinds.contains(&KernelKind::VariableExponent) {
        return refuse(
            owners::GENERATORS,
            "power with a non-positive base and a variable exponent",
        );
    }
    let tau = st.fresh.name("τ");
    let t = store.symbol(&tau)?;
    if !scan.variable_outside && scan.kernels.len() == 1 {
        let kernel = scan.kernels[0];
        let replaced = replace_subexpressions(store, g.h, &BTreeMap::from([(kernel, t)]))?;
        let values = match solve_rational(store, replaced, g.level, &tau, Quadratic::No)? {
            Rooted::All => {
                all_or::<()>(g, owners::GENERATORS, "an identity in a kernel")?;
                return Ok(Flow::All);
            }
            Rooted::Values(values) => values,
        };
        for c in values {
            match store.node(kernel).clone() {
                Node::Apply { func, arg } if TRIG.contains(&func) => invert_trig(store, g, func, arg, c, st)?,
                _ => {
                    for (h, level) in invert_kernel(store, kernel, c)? {
                        push_goal(st, g, h, level);
                    }
                }
            }
        }
        return Ok(Flow::Next);
    }
    if contains_abs(store, g.h, v)? {
        let e = store.sub(g.h, g.level)?;
        let variable = g.variable.clone();
        let fresh = &mut *st.fresh;
        let none = SearchBox::default();
        let split = abs_piecewise(
            store,
            e,
            v,
            &mut |store: &mut ExpressionStore, e: ExprId| zeros_of(store, e, &variable, fresh, &none),
            &mut |store: &mut ExpressionStore, a, b| sample_between(store, a, b),
        )?;
        let (values, intervals, periodic) = match split {
            Piecewise::Refused(r) => return Err(Thrown::Refused(r)),
            Piecewise::Zeros {
                values,
                intervals,
                periodic,
            } => (values, intervals, periodic),
        };
        for c in values {
            emit(store, &mut st.values, g, c)?;
        }
        if !periodic.is_empty() {
            if g.back != store.symbol(v)? {
                return refuse(COMPOSITION, "periodic zeros behind a substitution");
            }
            st.periodic.extend(periodic);
        }
        if !intervals.is_empty() {
            if g.back != store.symbol(v)? {
                return refuse(owners::CONSTRAINTS, "a zero interval behind a substitution");
            }
            st.intervals.extend(intervals);
        }
        return Ok(Flow::Next);
    }
    if kinds.iter().all(|k| *k == KernelKind::Radical) {
        let radicals: Vec<_> = scan
            .kernels
            .iter()
            .map(|&k| as_radical(store, k).expect("a radical kernel"))
            .collect();
        if let Some(same) = same_base_substitution(store, g.h, &radicals, v, scan.variable_outside, t)? {
            // v = τ^L with τ ≥ 0 for even L: each admissible root c gives the goal v = c^L.
            let values = match solve_rational(store, same.expression, g.level, &tau, Quadratic::Yes)? {
                Rooted::All => {
                    all_or::<()>(g, owners::CONSTRAINTS, "an inner identity in a radical")?;
                    return Ok(Flow::All);
                }
                Rooted::Values(values) => values,
            };
            for c in values {
                if same.order.is_odd() || real_sign(store, c)? >= 0 {
                    let l = store.integer(same.order.clone())?;
                    let level = store.pow(c, l)?;
                    push_goal(st, g, same.base, level);
                }
            }
            return Ok(Flow::Next);
        }
        // A chain of square roots: isolate and square with polynomial sign conditions (no nested algebraic
        // arithmetic).
        let e = store.sub(g.h, g.level)?;
        if let Some(chain) = radical_chain_zeros(store, e, v)? {
            for c in chain {
                emit(store, &mut st.values, g, c)?;
            }
            return Ok(Flow::Next);
        }
        let e = store.sub(g.h, g.level)?;
        match eliminate_radicals(store, e, v)? {
            Eliminated::Refused(r) => return Err(Thrown::Refused(r)),
            Eliminated::All => {
                all_or::<()>(g, owners::CONSTRAINTS, "an inner identity among radicals")?;
                return Ok(Flow::All);
            }
            Eliminated::Values(values) => {
                for c in values {
                    emit(store, &mut st.values, g, c)?;
                }
            }
        }
        return Ok(Flow::Next);
    }
    if kinds.iter().all(|k| *k == KernelKind::Func(Func::Exp)) {
        let lattice = match exponential_lattice(store, &scan.kernels, v)? {
            Ok(l) => l,
            Err(r) => return Err(Thrown::Refused(r)),
        };
        let mut map = BTreeMap::new();
        for (k, p) in lattice.parts.iter() {
            let n = store.integer(p.power.clone())?;
            let pw = store.pow(t, n)?;
            map.insert(*k, store.mul(&[p.coefficient, pw])?);
        }
        let substituted = replace_subexpressions(store, g.h, &map)?;
        if !scan.variable_outside {
            let values = match solve_rational(store, substituted, g.level, &tau, Quadratic::No)? {
                Rooted::All => {
                    all_or::<()>(g, owners::GENERATORS, "an identity in the generator")?;
                    return Ok(Flow::All);
                }
                Rooted::Values(values) => values,
            };
            for c in values {
                if real_sign(store, c)? > 0 {
                    let l = store.log(c)?;
                    let level = store.sub(l, lattice.shift)?;
                    push_goal(st, g, lattice.exponent, level);
                }
            }
            return Ok(Flow::Next);
        }
        for c in lambert_exponential(store, substituted, g, &tau, lattice.exponent, lattice.shift)? {
            emit(store, &mut st.values, g, c)?;
        }
        return Ok(Flow::Next);
    }
    if kinds.iter().all(|k| *k == KernelKind::Func(Func::Log)) {
        log_goals(store, g, &scan.kernels, scan.variable_outside, st)?;
        return Ok(Flow::Next);
    }
    if kinds
        .iter()
        .all(|k| matches!(k, KernelKind::Func(f) if TRIG.contains(f)))
    {
        let groups = match half_angle(store, g, st)? {
            Halved::All => {
                all_or::<()>(g, owners::PERIODIC, "an inner trig identity")?;
                return Ok(Flow::All);
            }
            Halved::Groups(groups) => groups,
        };
        if g.back != store.symbol(v)? {
            return refuse(COMPOSITION, "trig families behind a substitution");
        }
        st.periodic.extend(groups);
        return Ok(Flow::Next);
    }
    if kinds
        .iter()
        .all(|k| matches!(k, KernelKind::Func(f) if ARCS.contains(f)))
        && !scan.variable_outside
    {
        for c in arc_sum(store, g, &scan.kernels, st)? {
            emit(store, &mut st.values, g, c)?;
        }
        return Ok(Flow::Next);
    }
    refuse(CERTIFIED_NUMERICS, "mixed transcendental kernels")
}

/// (v + s)ⁿ·τ^{j₁}·c + d·τ^{j₂} = 0 with τ = exp(μ·v + γ): the Lambert class in v.
fn lambert_exponential(
    store: &mut ExpressionStore,
    substituted: ExprId,
    g: &Goal,
    tau: &str,
    exponent: ExprId,
    shift: ExprId,
) -> Z<Vec<ExprId>> {
    let v = g.variable.as_str();
    let mu = match polynomial_coefficients(store, exponent, v)? {
        Some(mu) if mu.len() == 2 => mu,
        _ => return refuse(CERTIFIED_NUMERICS, "variable outside a non-affine exponential"),
    };
    let e = store.sub(substituted, g.level)?;
    let Some(terms) = bivariate_terms(store, e, v, tau)? else {
        return refuse(
            CERTIFIED_NUMERICS,
            "variable outside the exponential generator in a non-polynomial way",
        );
    };
    let mut by_j: InsertionMap<i64, InsertionMap<i64, ExprId>> = InsertionMap::new();
    for (&(i, j), &c) in terms.iter() {
        if !by_j.contains_key(&j) {
            by_j.insert(j, InsertionMap::new());
        }
        by_j.get_mut(&j).expect("inserted").insert(i, c);
    }
    let groups: Vec<(i64, InsertionMap<i64, ExprId>)> = by_j.into_entries();
    let poly_of = |store: &mut ExpressionStore, m: &InsertionMap<i64, ExprId>| -> Res<Vec<ExprId>> {
        let n = m.keys().copied().max().unwrap_or(0);
        let mut out = Vec::new();
        for i in 0..=n {
            out.push(match m.get(&i) {
                Some(&c) => c,
                None => store.integer(0)?,
            });
        }
        Ok(out)
    };
    if groups.len() == 1 {
        // A(v)·τ^j = 0 with τ > 0: A(v) = 0.
        let a = poly_of(store, &groups[0].1)?;
        let sv = store.symbol(v)?;
        let mut terms = Vec::with_capacity(a.len());
        for (i, &c) in a.iter().enumerate() {
            let k = store.integer(i as i64)?;
            let p = store.pow(sv, k)?;
            terms.push(store.mul(&[c, p])?);
        }
        let h = store.add(&terms)?;
        let zero = store.integer(0)?;
        return match solve_rational(store, h, zero, v, Quadratic::Yes)? {
            Rooted::All => refuse(owners::GENERATORS, "an identity"),
            Rooted::Values(values) => Ok(values),
        };
    }
    if groups.len() != 2 {
        return refuse(
            CERTIFIED_NUMERICS,
            "more than two exponential terms with the variable outside",
        );
    }
    let constant_group = groups.iter().position(|(_, m)| m.len() == 1 && m.contains_key(&0));
    let poly_group = (0..groups.len()).find(|&i| Some(i) != constant_group);
    let (Some(cg), Some(pg)) = (constant_group, poly_group) else {
        return refuse(CERTIFIED_NUMERICS, "variable in two exponential terms");
    };
    let (j1, a_map) = (&groups[pg].0, &groups[pg].1);
    let (j2, d_map) = (&groups[cg].0, &groups[cg].1);
    let a = poly_of(store, a_map)?;
    let n = a.len() as i64 - 1;
    let d = *d_map.get(&0).expect("the constant term");
    if n < 1 {
        return refuse(CERTIFIED_NUMERICS, "unexpected support");
    }
    let n = n as usize;
    // A must be cₙ·(v + s)ⁿ with s = c_{n−1}/(n·cₙ).
    let cn = a[n];
    let ni = store.integer(n as i64)?;
    let m = store.mul(&[ni, cn])?;
    let s = store.div(a[n - 1], m)?;
    let mut binom = BigInt::ONE;
    for i in (0..=n).rev() {
        let b = store.integer(binom.clone())?;
        let mut factors = vec![b, cn];
        if n - i > 0 {
            let k = store.integer((n - i) as i64)?;
            factors.push(store.pow(s, k)?);
        }
        let expected = store.mul(&factors)?;
        let diff = store.sub(a[i], expected)?;
        if !is_true(provably_zero(store, diff)?) {
            return refuse(CERTIFIED_NUMERICS, "polynomial factor is not a power of a linear form");
        }
        binom = &(&binom * &BigInt::from(i as i64)) / &BigInt::from((n - i + 1) as i64);
    }
    // (v + s)ⁿ·τ^{m} = k with τ^m = exp(m·μ·v + m·γ).
    let m = store.integer(j1 - j2)?;
    let q = store.div(d, cn)?;
    let k = store.neg(q)?;
    let p = store.mul(&[m, mu[1]])?;
    let qq = store.mul(&[m, shift])?;
    Ok(solve_lambert_form(store, s, n as u64, p, qq, k)?)
}

/// Logarithmic kernels: one factor class (polynomial in log|f|), several combined linearly, or the Lambert class via
/// f = ±e^ξ.
fn log_goals(store: &mut ExpressionStore, g: &Goal, kernels: &[ExprId], outside: bool, st: &mut State<'_>) -> Z<()> {
    let v = g.variable.as_str();
    let mut catalog: InsertionMap<String, Vec<BigInt>> = InsertionMap::new();
    let mut args = Vec::with_capacity(kernels.len());
    for &k in kernels {
        let arg = match store.node(k) {
            Node::Apply { arg, .. } => *arg,
            _ => k,
        };
        args.push(factor_log_argument(store, arg, v, &mut catalog)?);
    }
    if args.iter().any(|a| a.is_none()) {
        return refuse(owners::GENERATORS, "log of an argument with irrational coefficients");
    }
    let parsed: Vec<_> = args.into_iter().map(|a| a.expect("checked")).collect();
    let mut keys: Vec<String> = Vec::new();
    for a in &parsed {
        for k in a.factors.keys() {
            if !keys.contains(k) {
                keys.push(k.clone());
            }
        }
    }
    let push = |st: &mut State<'_>, h: ExprId, level: ExprId, variable: &str, back: ExprId| {
        st.stack.push(Goal {
            h,
            level,
            variable: variable.to_string(),
            back,
            top: false,
            params: Vec::new(),
        });
    };
    if keys.len() == 1 {
        let f = factor_expression(store, &catalog.get(&keys[0]).expect("catalogued").clone(), v)?;
        let xi = st.fresh.name("ξ");
        let y = store.symbol(&xi)?;
        let mut map = BTreeMap::new();
        for (i, &k) in kernels.iter().enumerate() {
            let u = store.number(parsed[i].unit.clone())?;
            let l = store.log(u)?;
            let e = parsed[i].factors.get(&keys[0]).cloned().unwrap_or(BigInt::ZERO);
            let e = store.integer(e)?;
            let m = store.mul(&[e, y])?;
            map.insert(k, store.add(&[l, m])?);
        }
        let replaced = replace_subexpressions(store, g.h, &map)?;
        if !outside {
            // Polynomial in y = log|f|: then |f| = e^y, f = ±e^y.
            let values = match solve_rational(store, replaced, g.level, &xi, Quadratic::No)? {
                Rooted::All => return refuse(owners::GENERATORS, "an identity in the logarithm"),
                Rooted::Values(values) => values,
            };
            for c in values {
                let e = store.exp(c)?;
                push(st, f, e, v, g.back);
                let e = store.exp(c)?;
                let ne = store.neg(e)?;
                push(st, f, ne, v, g.back);
            }
            return Ok(());
        }
        // Lambert class: f linear, f = σ·e^ξ for σ = ±1.
        let (b0, a0) = match polynomial_coefficients(store, f, v)? {
            Some(fc) if fc.len() == 2 => (fc[0], fc[1]),
            _ => {
                return refuse(
                    CERTIFIED_NUMERICS,
                    "variable outside a logarithm of a non-linear factor",
                );
            }
        };
        for sigma in [1i64, -1] {
            let sg = store.integer(sigma)?;
            let ey = store.exp(y)?;
            let m = store.mul(&[sg, ey])?;
            let d = store.sub(m, b0)?;
            let x_of = store.div(d, a0)?;
            let at = BTreeMap::from([(v.to_string(), x_of)]);
            let h = store.substitute(replaced, &at)?;
            let back = store.substitute(g.back, &at)?;
            push(st, h, g.level, &xi, back);
        }
        return Ok(());
    }
    if outside {
        return refuse(CERTIFIED_NUMERICS, "variable outside several logarithms");
    }
    // Several factors: H − L must be affine in the logarithms with rational coefficients.
    let mut symbols = Vec::with_capacity(kernels.len());
    for _ in kernels {
        let name = st.fresh.name("λ");
        symbols.push(store.symbol(&name)?);
    }
    let e = store.sub(g.h, g.level)?;
    let map: BTreeMap<ExprId, ExprId> = kernels.iter().copied().zip(symbols.iter().copied()).collect();
    let affine = replace_subexpressions(store, e, &map)?;
    let Some(lin) = linear_form(store, affine, &symbols)? else {
        return refuse(CERTIFIED_NUMERICS, "logarithms combined non-linearly");
    };
    // Σⱼ aⱼ·log vⱼ = −rest; log vⱼ = log uⱼ + Σₖ eⱼₖ log|fₖ|.
    let mut a = Vec::with_capacity(symbols.len());
    for sy in &symbols {
        a.push(match lin.coefficients.get(sy) {
            Some(&c) => c,
            None => store.integer(0)?,
        });
    }
    let mut ra = Vec::with_capacity(a.len());
    for &c in &a {
        ra.push(match store.number_value(c) {
            Some(q) => Some(q.clone()),
            None => {
                let one = store.integer(1)?;
                rational_ratio(store, c, one)?
            }
        });
    }
    if ra.iter().any(|r| r.is_none()) {
        return refuse(owners::PARAMETERS, "non-rational multiple of a logarithm");
    }
    let mut constant = store.neg(lin.constant)?;
    for (j, p) in parsed.iter().enumerate() {
        let u = store.number(p.unit.clone())?;
        let l = store.log(u)?;
        let m = store.mul(&[a[j], l])?;
        constant = store.sub(constant, m)?;
    }
    let mut rational_exp = Vec::with_capacity(keys.len());
    for key in &keys {
        let mut acc = store.integer(0)?;
        for (j, p) in parsed.iter().enumerate() {
            let e = p.factors.get(key).cloned().unwrap_or(BigInt::ZERO);
            let e = store.integer(e)?;
            let m = store.mul(&[a[j], e])?;
            acc = store.add(&[acc, m])?;
        }
        rational_exp.push(store.number_value(acc).cloned());
    }
    if rational_exp.iter().all(|e| e.as_ref().is_some_and(|q| q.num.is_zero())) {
        return match provably_zero(store, constant)? {
            None => refuse(owners::PARAMETERS, "undecidable constant"),
            Some(true) => refuse(owners::GENERATORS, "an identity among logarithms"),
            Some(false) => Ok(()),
        };
    }
    let mut lcm = BigInt::ONE;
    for q in rational_exp.iter().flatten() {
        lcm = &(&lcm * &q.den) / &gcd_big(&lcm, &q.den);
    }
    let mut factors = Vec::with_capacity(keys.len());
    for (i, key) in keys.iter().enumerate() {
        let Some(q) = &rational_exp[i] else {
            return Err(Thrown::Err(EqError {
                code: Code::InvalidInput,
                reason: "a logarithm exponent that is not rational",
            }));
        };
        let fe = factor_expression(store, &catalog.get(key).expect("catalogued").clone(), v)?;
        let e = store.integer(&q.num * &(&lcm / &q.den))?;
        factors.push(store.pow(fe, e)?);
    }
    let product = store.mul(&factors)?;
    let l = store.integer(lcm)?;
    let m = store.mul(&[l, constant])?;
    let k = store.exp(m)?;
    push(st, product, k, v, g.back);
    let nk = store.neg(k)?;
    push(st, product, nk, v, g.back);
    Ok(())
}

fn gcd_big(a: &BigInt, b: &BigInt) -> BigInt {
    let (mut a, mut b) = (a.clone(), b.clone());
    while !b.is_zero() {
        let r = &a % &b;
        a = b;
        b = r;
    }
    a.abs()
}

/// e = c₀ + Σ cᵢ·σᵢ with number-only cᵢ.
#[derive(Clone, Debug)]
pub struct LinearForm {
    /// c₀.
    pub constant: ExprId,
    /// σᵢ ↦ cᵢ, in insertion order.
    pub coefficients: InsertionMap<ExprId, ExprId>,
}

/// e = c₀ + Σ cᵢ·σᵢ with number-only cᵢ, for the given symbols σᵢ (explicit stack), distributing numeric and constant
/// factors over sums; None when not linear.
pub fn linear_form(store: &mut ExpressionStore, e: ExprId, symbols: &[ExprId]) -> Res<Option<LinearForm>> {
    let mut forms: BTreeMap<ExprId, Option<LinearForm>> = BTreeMap::new();
    for n in store.postorder(&[e])? {
        store.ctx.tick(1)?;
        if symbols.contains(&n) {
            let constant = store.integer(0)?;
            let mut coefficients = InsertionMap::new();
            coefficients.insert(n, store.integer(1)?);
            forms.insert(n, Some(LinearForm { constant, coefficients }));
            continue;
        }
        let names = store.free_symbols(&[n])?;
        let mut mentions = false;
        for name in &names {
            if symbols.contains(&store.symbol(name)?) {
                mentions = true;
                break;
            }
        }
        if !mentions {
            let form = names.is_empty().then(|| LinearForm {
                constant: n,
                coefficients: InsertionMap::new(),
            });
            forms.insert(n, form);
            continue;
        }
        let out = match store.node(n).clone() {
            Node::Add(args) => {
                let parts: Vec<Option<LinearForm>> = args.iter().map(|c| forms[c].clone()).collect();
                if parts.iter().any(|p| p.is_none()) {
                    None
                } else {
                    let mut constant = store.integer(0)?;
                    let mut coefficients: InsertionMap<ExprId, ExprId> = InsertionMap::new();
                    for p in parts.into_iter().flatten() {
                        constant = store.add(&[constant, p.constant])?;
                        for (k, v) in p.coefficients.iter() {
                            let prior = match coefficients.get(k) {
                                Some(&c) => c,
                                None => store.integer(0)?,
                            };
                            coefficients.insert(*k, store.add(&[prior, *v])?);
                        }
                    }
                    Some(LinearForm { constant, coefficients })
                }
            }
            Node::Mul(args) => {
                let parts: Vec<Option<LinearForm>> = args.iter().map(|c| forms[c].clone()).collect();
                let linear: Vec<usize> = (0..parts.len())
                    .filter(|&i| parts[i].as_ref().is_some_and(|p| !p.coefficients.is_empty()))
                    .collect();
                if parts.iter().any(|p| p.is_none()) || linear.len() != 1 {
                    None
                } else {
                    let li = linear[0];
                    let rest: Vec<ExprId> = args
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| *i != li)
                        .map(|(_, a)| *a)
                        .collect();
                    let factor = store.mul(&rest)?;
                    let f = parts[li].clone().expect("linear part");
                    let constant = store.mul(&[factor, f.constant])?;
                    let mut coefficients = InsertionMap::new();
                    for (k, v) in f.coefficients.iter() {
                        coefficients.insert(*k, store.mul(&[factor, *v])?);
                    }
                    Some(LinearForm { constant, coefficients })
                }
            }
            _ => None,
        };
        forms.insert(n, out);
    }
    Ok(forms.remove(&e).flatten())
}
