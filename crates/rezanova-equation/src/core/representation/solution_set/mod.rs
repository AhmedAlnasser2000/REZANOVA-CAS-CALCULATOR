//! Outcomes and solution sets of the Equation core (port of `representation/solution-set.ts`).
//!
//! An outcome is all-or-nothing: `Solved` carries the complete set, `Empty` carries a proof, and every other kind
//! reports honestly why there is no answer. There is deliberately no partial-result kind. Normal forms are canonical:
//! finite sets deduplicated exactly and sorted, unions flattened and ordered, intervals merged, periodic sets reduced to
//! their minimal period and split into orbits. Comparators run in V8's call order (`js_sort`), since comparing values can
//! build expression nodes.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_compare, rational};
use crate::core::algebraic::root_of::{RootOf, compare_real};
use crate::core::execution::{Code, EqError, Res, Stop, demand};
use crate::core::insertion::InsertionMap;
use crate::core::js_sort::js_sort_by;
use crate::core::representation::angles::expand_constant;
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, ExactValue, as_root, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore, Node, PointBound, is_symbol_name, js_compare};
use crate::core::representation::real_order::{START_BITS, real_compare, real_sign};
use crate::core::representation::relation::{Condition, RelationProblem, canonical_condition, condition_key};
use crate::core::representation::transform::ProofLog;

mod intervals;
pub use intervals::*;

fn fail<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::InvalidInput,
        reason,
    })
}

/// The outcome of deciding a problem.
#[derive(Clone, Debug)]
pub enum EquationOutcome {
    /// The complete solution set, with its proof.
    Solved {
        /// The set.
        set: SolutionSet,
        /// The proof log.
        proof: Box<ProofLog>,
    },
    /// No solution, with its proof.
    Empty {
        /// The proof log.
        proof: Box<ProofLog>,
    },
    /// A decision the engine could not reach.
    Undecided(String),
    /// A method exists but is not implemented yet.
    IncompleteImplementation(String),
    /// Outside what the engine handles.
    Unsupported(String),
    /// A resource limit stopped the work.
    Resource(Stop),
}

impl EquationOutcome {
    /// The outcome kind, as TypeScript names it.
    pub fn kind(&self) -> &'static str {
        match self {
            EquationOutcome::Solved { .. } => "solved",
            EquationOutcome::Empty { .. } => "empty",
            EquationOutcome::Undecided(_) => "undecided",
            EquationOutcome::IncompleteImplementation(_) => "incomplete-implementation",
            EquationOutcome::Unsupported(_) => "unsupported",
            EquationOutcome::Resource(_) => "resource",
        }
    }
}

/// Runtime guard: a reason is never empty (the shapes are the enum's).
pub fn assert_outcome(o: &EquationOutcome) -> Res<()> {
    match o {
        EquationOutcome::Undecided(r)
        | EquationOutcome::IncompleteImplementation(r)
        | EquationOutcome::Unsupported(r) => demand(!r.is_empty(), Code::InvalidInput, "outcome reason required"),
        _ => Ok(()),
    }
}

/// A typed resource stop becomes the `Resource` outcome; anything else is passed on.
pub fn resource_outcome(error: EqError) -> Res<EquationOutcome> {
    match error.code {
        Code::Resource(stop) => Ok(EquationOutcome::Resource(stop)),
        _ => Err(error),
    }
}

/// The index-th real root (1 = smallest) of a polynomial in `variable` whose coefficients carry parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RootValue {
    /// The polynomial.
    pub poly: ExprId,
    /// Its variable.
    pub variable: String,
    /// 1-based index among the real roots.
    pub index: usize,
    /// For constant coefficients: rationals lo < root < hi isolating it.
    pub lo: Option<Rational>,
    /// See `lo`.
    pub hi: Option<Rational>,
}

/// A coordinate value.
#[derive(Clone, Debug)]
pub enum PointValue {
    /// An exact rational.
    Rational(Rational),
    /// An algebraic number, with an optional closed form proven equal to it (identity stays the root).
    Algebraic {
        /// The root.
        root: Box<RootOf>,
        /// A closed form (radicals).
        form: Option<ExprId>,
    },
    /// A closed-form expression.
    Expression(ExprId),
    /// A parametric root.
    Root(Box<RootValue>),
}

impl From<ExactValue> for PointValue {
    fn from(v: ExactValue) -> Self {
        match v {
            ExactValue::Rational(r) => PointValue::Rational(r),
            ExactValue::Algebraic(root) => PointValue::Algebraic {
                root: Box::new(root),
                form: None,
            },
        }
    }
}

/// A tuple of coordinates.
pub type Point = Vec<PointValue>;

/// An interval endpoint: ±∞ or a real value.
#[derive(Clone, Debug)]
pub enum Endpoint {
    /// −∞ (−1) or +∞ (1).
    Infinity(i8),
    /// A value.
    Value(PointValue),
}

impl Endpoint {
    fn value(&self) -> Option<&PointValue> {
        match self {
            Endpoint::Infinity(_) => None,
            Endpoint::Value(v) => Some(v),
        }
    }
    fn is_infinite(&self) -> bool {
        matches!(self, Endpoint::Infinity(_))
    }
}

/// A real interval; infinite ends are open, and [a, a] is a point.
#[derive(Clone, Debug)]
pub struct Interval {
    /// Lower end.
    pub lo: Endpoint,
    /// Upper end.
    pub hi: Endpoint,
    /// Whether `lo` belongs.
    pub lo_closed: bool,
    /// Whether `hi` belongs.
    pub hi_closed: bool,
}

/// A case of a case tree.
#[derive(Clone, Debug)]
pub struct Case {
    /// Its conditions.
    pub conditions: Vec<Condition>,
    /// Its set.
    pub set: SolutionSet,
}

/// A candidate whose verification could not be decided.
#[derive(Clone, Debug)]
pub struct Candidate {
    /// The point.
    pub point: Point,
    /// The derivations that produced it.
    pub derivations: Vec<String>,
}

/// A cell of a cylindrical region: an interval of its level's variable, and the cells of the next variable over it.
#[derive(Clone, Debug)]
pub struct RegionCell {
    /// Lower end.
    pub lo: Endpoint,
    /// Upper end.
    pub hi: Endpoint,
    /// Whether `lo` belongs.
    pub lo_closed: bool,
    /// Whether `hi` belongs.
    pub hi_closed: bool,
    /// The next variable's cells.
    pub children: Option<Vec<RegionCell>>,
}

/// One real variable: {x ∈ range : x − k·period ∈ some component}, each component stored once in the window.
#[derive(Clone, Debug)]
pub struct PeriodicSet {
    /// The variable.
    pub variables: Vec<String>,
    /// The period.
    pub period: PointValue,
    /// Components in the window (−period/2, period/2].
    pub components: Vec<Interval>,
    /// ℝ or a half-line.
    pub range: Interval,
}

/// A solution set.
#[derive(Clone, Debug)]
pub enum SolutionSet {
    /// Finitely many points.
    Finite {
        /// Variables.
        variables: Vec<String>,
        /// Points.
        points: Vec<Point>,
    },
    /// A union of disjoint real intervals (one variable), sorted and non-touching.
    Intervals {
        /// Variables.
        variables: Vec<String>,
        /// Intervals.
        intervals: Vec<Interval>,
    },
    /// Every value of the domain except finitely many points.
    Cofinite {
        /// Variables.
        variables: Vec<String>,
        /// The excluded points.
        except: Vec<Point>,
    },
    /// A union.
    Union(Vec<SolutionSet>),
    /// Cases on conditions.
    CaseTree(Vec<Case>),
    /// A periodic set.
    PeriodicSet(Box<PeriodicSet>),
    /// The union over integers from ≤ k ≤ to of the intervals between lo(k) and hi(k).
    IntervalFamily {
        /// Variables.
        variables: Vec<String>,
        /// The integer parameter.
        parameter: String,
        /// Lowest k.
        from: Option<BigInt>,
        /// Highest k.
        to: Option<BigInt>,
        /// Lower end in k.
        lo: ExprId,
        /// Upper end in k.
        hi: ExprId,
        /// Whether lower ends belong.
        lo_closed: bool,
        /// Whether upper ends belong.
        hi_closed: bool,
    },
    /// Every root of `poly` in its variable.
    RootSet {
        /// Variables.
        variables: Vec<String>,
        /// The polynomial.
        poly: ExprId,
    },
    /// values[i] gives variables[i] in terms of integer parameters, under constraints.
    Periodic {
        /// Variables.
        variables: Vec<String>,
        /// Values.
        values: Vec<ExprId>,
        /// The integer parameters.
        integer_parameters: Vec<String>,
        /// Constraints.
        constraints: Vec<Condition>,
    },
    /// values[i] gives variables[i] in terms of free continuous parameters, under constraints.
    Parametric {
        /// Variables.
        variables: Vec<String>,
        /// Values.
        values: Vec<ExprId>,
        /// The free parameters.
        free_parameters: Vec<String>,
        /// Constraints.
        constraints: Vec<Condition>,
    },
    /// A proven-equivalent relation problem left unsolved.
    ReducedForm(Box<RelationProblem>),
    /// Candidates whose verification could not be decided.
    Unconfirmed {
        /// Variables.
        variables: Vec<String>,
        /// Candidates.
        candidates: Vec<Candidate>,
    },
    /// A region of ℝⁿ as nested cells.
    Cylindrical {
        /// Variables.
        variables: Vec<String>,
        /// The first variable's cells.
        cells: Vec<RegionCell>,
    },
    /// A decided statement.
    Truth(bool),
}

impl SolutionSet {
    /// The set kind, as TypeScript names it.
    pub fn kind(&self) -> &'static str {
        match self {
            SolutionSet::Finite { .. } => "finite",
            SolutionSet::Intervals { .. } => "intervals",
            SolutionSet::Cofinite { .. } => "cofinite",
            SolutionSet::Union(_) => "union",
            SolutionSet::CaseTree(_) => "case-tree",
            SolutionSet::PeriodicSet(_) => "periodic-set",
            SolutionSet::IntervalFamily { .. } => "interval-family",
            SolutionSet::RootSet { .. } => "root-set",
            SolutionSet::Periodic { .. } => "periodic",
            SolutionSet::Parametric { .. } => "parametric",
            SolutionSet::ReducedForm(_) => "reduced-form",
            SolutionSet::Unconfirmed { .. } => "unconfirmed",
            SolutionSet::Cylindrical { .. } => "cylindrical",
            SolutionSet::Truth(_) => "truth",
        }
    }
}

// ---- values ----

/// The canonical key of a value.
pub fn value_key(store: &mut ExpressionStore, v: &PointValue) -> Res<String> {
    Ok(match v {
        PointValue::Rational(r) => format!("q:{}/{}", r.num, r.den),
        PointValue::Algebraic { root, .. } => format!("a:{}", store.roots.canonical(&mut store.ctx, root)?.key),
        PointValue::Root(r) => format!("r:{}:{}:{}", store.digest(r.poly), r.variable, r.index),
        PointValue::Expression(id) => format!("e:{}", store.digest(*id)),
    })
}

fn rank(v: &PointValue) -> i32 {
    match v {
        PointValue::Rational(_) => 0,
        PointValue::Algebraic { root, .. } if matches!(**root, RootOf::Real(_)) => 0,
        PointValue::Algebraic { .. } => 1,
        PointValue::Root(_) => 3,
        PointValue::Expression(_) => 2,
    }
}

/// A point value as an expression (a parametric root has none).
pub fn value_expression(store: &mut ExpressionStore, v: &PointValue) -> Res<ExprId> {
    match v {
        PointValue::Root(_) => fail("a parametric root has no closed form"),
        PointValue::Expression(id) => Ok(*id),
        PointValue::Rational(r) => store.number(r.clone()),
        PointValue::Algebraic { root, .. } => store.algebraic(root),
    }
}

fn exact_of(v: &PointValue) -> ExactValue {
    match v {
        PointValue::Rational(r) => ExactValue::Rational(r.clone()),
        PointValue::Algebraic { root, .. } => ExactValue::Algebraic((**root).clone()),
        _ => unreachable!("rank 0 values are exact"),
    }
}

fn free(store: &mut ExpressionStore, id: ExprId) -> Res<bool> {
    Ok(!store.free_symbols(&[id])?.is_empty())
}

/// Canonical order: real values by size (closed forms by certified enclosures), then non-real values by canonical
/// identity, then remaining expressions by digest.
pub fn compare_values(store: &mut ExpressionStore, a: &PointValue, b: &PointValue) -> Res<Ordering> {
    let bounded = |v: &PointValue| matches!(v, PointValue::Root(r) if r.lo.is_some());
    if (bounded(a) || bounded(b))
        && let Some(c) = bounded_compare(store, a, b)?
    {
        return Ok(c);
    }
    if matches!(a, PointValue::Expression(_)) || matches!(b, PointValue::Expression(_)) {
        if value_key(store, a)? == value_key(store, b)? {
            return Ok(Ordering::Equal);
        }
        fn real(store: &mut ExpressionStore, v: &PointValue) -> Res<bool> {
            Ok(match v {
                PointValue::Root(_) => false,
                PointValue::Algebraic { root, .. } => matches!(**root, RootOf::Real(_)),
                PointValue::Expression(id) => !free(store, *id)?,
                PointValue::Rational(_) => true,
            })
        }
        if real(store, a)? && real(store, b)? {
            let x = value_expression(store, a)?;
            let y = value_expression(store, b)?;
            match real_compare(store, x, y) {
                Ok(c) => return Ok(c.cmp(&0)),
                // Non-real or not enclosable closed forms keep the canonical identity order below.
                Err(e) if e.code == Code::InvalidInput => {}
                Err(e) => return Err(e),
            }
        }
    }
    let (ra, rb) = (rank(a), rank(b));
    if ra != rb {
        return Ok(ra.cmp(&rb));
    }
    if ra == 0 {
        if let (PointValue::Rational(x), PointValue::Rational(y)) = (a, b) {
            return r_compare(&mut store.ctx, x, y);
        }
        let x = as_root(&mut store.ctx, &exact_of(a))?;
        let y = as_root(&mut store.ctx, &exact_of(b))?;
        let (RootOf::Real(x), RootOf::Real(y)) = (x, y) else {
            return fail("a real root expected");
        };
        return compare_real(&mut store.ctx, &x, &y);
    }
    let ka = value_key(store, a)?;
    let kb = value_key(store, b)?;
    Ok(js_compare(&ka, &kb))
}

/// Order against a root carrying isolating bounds; None when the bounds do not separate the two values.
fn bounded_compare(store: &mut ExpressionStore, a: &PointValue, b: &PointValue) -> Res<Option<Ordering>> {
    if value_key(store, a)? == value_key(store, b)? {
        return Ok(Some(Ordering::Equal));
    }
    // v ≤ q (below) or v ≥ q (above), exactly; None when unknown.
    fn side(store: &mut ExpressionStore, v: &PointValue, q: &Rational, below: bool) -> Res<Option<bool>> {
        match v {
            PointValue::Root(r) => {
                let bound = if below { &r.hi } else { &r.lo };
                match bound {
                    None => Ok(None),
                    Some(x) => {
                        let c = r_compare(&mut store.ctx, x, q)?;
                        Ok(Some(if below {
                            c != Ordering::Greater
                        } else {
                            c != Ordering::Less
                        }))
                    }
                }
            }
            PointValue::Expression(id) if free(store, *id)? => Ok(None),
            _ => {
                let x = value_expression(store, v)?;
                let qn = store.number(q.clone())?;
                let c = real_compare(store, x, qn)?;
                Ok(Some(if below { c <= 0 } else { c >= 0 }))
            }
        }
    }
    if let PointValue::Root(r) = a
        && let (Some(lo), Some(hi)) = (&r.lo, &r.hi)
    {
        if side(store, b, lo, true)? == Some(true) {
            return Ok(Some(Ordering::Greater));
        }
        if side(store, b, hi, false)? == Some(true) {
            return Ok(Some(Ordering::Less));
        }
    }
    if let PointValue::Root(r) = b
        && let (Some(lo), Some(hi)) = (&r.lo, &r.hi)
    {
        if side(store, a, lo, true)? == Some(true) {
            return Ok(Some(Ordering::Less));
        }
        if side(store, a, hi, false)? == Some(true) {
            return Ok(Some(Ordering::Greater));
        }
    }
    Ok(None)
}

/// Exact numbers in canonical form; expressions that evaluate exactly become numbers.
fn normalize_value(store: &mut ExpressionStore, v: &PointValue, domain: EvaluationDomain) -> Res<PointValue> {
    match v {
        PointValue::Root(r) => {
            store.node(r.poly);
            Ok(v.clone())
        }
        PointValue::Expression(id) => {
            if free(store, *id)? {
                return Ok(v.clone());
            }
            match evaluate_exact(store, *id, domain)? {
                Evaluation::Undefined(_) => fail("solution value is undefined"),
                Evaluation::Exact(e) => normalize_value(store, &PointValue::from(e), domain),
                Evaluation::NotExact(..) => Ok(PointValue::Expression(*id)),
            }
        }
        PointValue::Rational(_) => Ok(v.clone()),
        PointValue::Algebraic { root, form } => {
            if domain == EvaluationDomain::Real && !matches!(**root, RootOf::Real(_)) {
                return fail("non-real value in a real solution set");
            }
            let c = store.roots.canonical(&mut store.ctx, root)?;
            if let Some(f) = form {
                store.node(*f);
            }
            Ok(PointValue::Algebraic {
                root: Box::new(c.root),
                form: *form,
            })
        }
    }
}

fn point_key(store: &mut ExpressionStore, p: &[PointValue]) -> Res<String> {
    let mut keys = Vec::with_capacity(p.len());
    for v in p {
        keys.push(value_key(store, v)?);
    }
    Ok(keys.join(";"))
}

/// The box of the certified isolated point a tuple's coordinates come from, or None.
fn point_source(store: &mut ExpressionStore, p: &[PointValue]) -> Res<Option<Vec<PointBound>>> {
    for v in p {
        let PointValue::Expression(id) = v else { continue };
        for n in store.postorder(&[*id])? {
            if let Node::IsolatedPoint { bounds, .. } = store.node(n) {
                return Ok(Some(bounds.clone()));
            }
        }
    }
    Ok(None)
}

fn compare_boxes(store: &mut ExpressionStore, a: &[PointBound], b: &[PointBound]) -> Res<Ordering> {
    for i in 0..a.len() {
        let mut c = r_compare(&mut store.ctx, &a[i].lo, &b[i].lo)?;
        if c == Ordering::Equal {
            c = r_compare(&mut store.ctx, &a[i].hi, &b[i].hi)?;
        }
        if c != Ordering::Equal {
            return Ok(c);
        }
    }
    Ok(Ordering::Equal)
}

/// The order of tuples when either comes from a certified isolated point: exact ones first, then by box.
pub fn compare_certified_points(
    store: &mut ExpressionStore,
    a: &[PointValue],
    b: &[PointValue],
) -> Res<Option<Ordering>> {
    let sa = point_source(store, a)?;
    let sb = point_source(store, b)?;
    let (sa, sb) = match (sa, sb) {
        (None, None) => return Ok(None),
        (Some(_), None) => return Ok(Some(Ordering::Greater)),
        (None, Some(_)) => return Ok(Some(Ordering::Less)),
        (Some(x), Some(y)) => (x, y),
    };
    let c = compare_boxes(store, &sa, &sb)?;
    if c != Ordering::Equal {
        return Ok(Some(c));
    }
    let ka = point_key(store, a)?;
    let kb = point_key(store, b)?;
    Ok(Some(js_compare(&ka, &kb)))
}

fn compare_points(store: &mut ExpressionStore, a: &[PointValue], b: &[PointValue]) -> Res<Ordering> {
    if let Some(c) = compare_certified_points(store, a, b)? {
        return Ok(c);
    }
    for i in 0..a.len() {
        let c = compare_values(store, &a[i], &b[i])?;
        if c != Ordering::Equal {
            return Ok(c);
        }
    }
    Ok(Ordering::Equal)
}

fn check_variables(variables: &[String]) -> Res<Vec<String>> {
    let mut seen = std::collections::BTreeSet::new();
    if !variables.iter().all(|v| is_symbol_name(v)) || !variables.iter().all(|v| seen.insert(v.clone())) {
        return fail("solution variables");
    }
    Ok(variables.to_vec())
}

// ---- construction ----

fn parametric_value(store: &mut ExpressionStore, v: &PointValue) -> Res<bool> {
    Ok(match v {
        PointValue::Root(_) => true,
        PointValue::Expression(id) => free(store, *id)?,
        _ => false,
    })
}

fn parametric_end(store: &mut ExpressionStore, e: &Endpoint) -> Res<bool> {
    match e {
        Endpoint::Infinity(_) => Ok(false),
        Endpoint::Value(v) => parametric_value(store, v),
    }
}

fn any_point(store: &mut ExpressionStore, points: &[Point]) -> Res<bool> {
    for p in points {
        for v in p {
            if parametric_value(store, v)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

fn any_interval(store: &mut ExpressionStore, list: &[Interval]) -> Res<bool> {
    for i in list {
        if parametric_end(store, &i.lo)? || parametric_end(store, &i.hi)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether a set mentions parameter symbols or parametric roots (then it has no numeric normal form).
pub fn parametric(store: &mut ExpressionStore, set: &SolutionSet) -> Res<bool> {
    match set {
        SolutionSet::Finite { points, .. } => any_point(store, points),
        SolutionSet::Cofinite { except, .. } => any_point(store, except),
        SolutionSet::Intervals { intervals, .. } => any_interval(store, intervals),
        SolutionSet::Union(sets) => {
            for s in sets {
                if parametric(store, s)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        SolutionSet::RootSet { .. } => Ok(true),
        SolutionSet::PeriodicSet(p) => Ok(parametric_value(store, &p.period)? || any_interval(store, &p.components)?),
        _ => Ok(false),
    }
}

/// A finite set (variables checked, points of the right arity).
pub fn finite_set(variables: &[String], points: Vec<Point>) -> Res<SolutionSet> {
    let vars = check_variables(variables)?;
    if points.iter().any(|p| p.len() != vars.len()) {
        return fail("point arity");
    }
    Ok(SolutionSet::Finite {
        variables: vars,
        points,
    })
}

/// A union of at least one set.
pub fn union_set(sets: Vec<SolutionSet>) -> Res<SolutionSet> {
    if sets.is_empty() {
        return fail("union of no sets");
    }
    Ok(SolutionSet::Union(sets))
}

/// The variables of a set.
pub fn set_variables(set: &SolutionSet) -> Vec<String> {
    match set {
        SolutionSet::Union(sets) => set_variables(&sets[0]),
        SolutionSet::CaseTree(cases) => cases.first().map(|c| set_variables(&c.set)).unwrap_or_default(),
        SolutionSet::ReducedForm(problem) => problem.targets.clone(),
        SolutionSet::Truth(_) => Vec::new(),
        SolutionSet::Finite { variables, .. }
        | SolutionSet::Intervals { variables, .. }
        | SolutionSet::Cofinite { variables, .. }
        | SolutionSet::IntervalFamily { variables, .. }
        | SolutionSet::RootSet { variables, .. }
        | SolutionSet::Periodic { variables, .. }
        | SolutionSet::Parametric { variables, .. }
        | SolutionSet::Unconfirmed { variables, .. }
        | SolutionSet::Cylindrical { variables, .. } => variables.clone(),
        SolutionSet::PeriodicSet(p) => p.variables.clone(),
    }
}

/// Sorts keyed entries by key (JavaScript string order) and returns the values.
fn by_sorted_key<T>(map: InsertionMap<String, T>) -> Vec<T> {
    let mut entries = map.into_entries();
    entries.sort_by(|a, b| js_compare(&a.0, &b.0));
    entries.into_iter().map(|(_, v)| v).collect()
}

// ---- normalization ----

/// The canonical form of a set (see the module comment).
pub fn normalize_set(store: &mut ExpressionStore, set: &SolutionSet, domain: EvaluationDomain) -> Res<SolutionSet> {
    store.ctx.tick(1)?;
    // Interval ends and family members in the parameters have no numeric order: kept as the parameters engine built them.
    if matches!(set, SolutionSet::Intervals { .. } | SolutionSet::PeriodicSet(_)) && parametric(store, set)? {
        let mut out = set.clone();
        match &mut out {
            SolutionSet::Intervals { variables, .. } => *variables = check_variables(variables)?,
            SolutionSet::PeriodicSet(p) => p.variables = check_variables(&p.variables)?,
            _ => {}
        }
        return Ok(out);
    }
    match set {
        SolutionSet::Finite { variables, points } => {
            store.ctx.allocate(points.len() as u64)?;
            let mut unique: InsertionMap<String, Point> = InsertionMap::new();
            for p in points {
                let mut q = Vec::with_capacity(p.len());
                for v in p {
                    q.push(normalize_value(store, v, domain)?);
                }
                let k = point_key(store, &q)?;
                unique.insert(k, q);
            }
            let mut sorted: Vec<Point> = unique.into_entries().into_iter().map(|(_, p)| p).collect();
            js_sort_by(&mut sorted, |a, b| compare_points(store, a, b))?;
            finite_set(variables, sorted)
        }
        SolutionSet::Intervals { variables, intervals } => normalize_intervals(store, variables, intervals, domain),
        SolutionSet::Cofinite { variables, except } => {
            let f = finite_set(variables, except.clone())?;
            match normalize_set(store, &f, domain)? {
                SolutionSet::Finite { variables, points } => Ok(SolutionSet::Cofinite {
                    variables,
                    except: points,
                }),
                _ => unreachable!("a finite set normalizes to a finite set"),
            }
        }
        SolutionSet::Union(sets) => normalize_union(store, set, sets, domain),
        SolutionSet::CaseTree(cases) => {
            let mut out = Vec::with_capacity(cases.len());
            for c in cases {
                let conditions = canonical_conditions(store, &c.conditions);
                let keep = parametric(store, &c.set)? && !matches!(c.set, SolutionSet::Finite { .. });
                let s = if keep {
                    c.set.clone()
                } else {
                    normalize_set(store, &c.set, domain)?
                };
                out.push(Case { conditions, set: s });
            }
            let mut by_key: InsertionMap<String, Case> = InsertionMap::new();
            for c in out {
                let k = case_key(store, &c)?;
                by_key.insert(k, c);
            }
            Ok(SolutionSet::CaseTree(by_sorted_key(by_key)))
        }
        SolutionSet::PeriodicSet(p) => normalize_periodic_set(store, p, domain),
        SolutionSet::Periodic {
            variables,
            values,
            integer_parameters,
            constraints,
        } => Ok(SolutionSet::Periodic {
            variables: variables.clone(),
            values: values.clone(),
            integer_parameters: integer_parameters.clone(),
            constraints: canonical_conditions(store, constraints),
        }),
        SolutionSet::Parametric {
            variables,
            values,
            free_parameters,
            constraints,
        } => Ok(SolutionSet::Parametric {
            variables: variables.clone(),
            values: values.clone(),
            free_parameters: free_parameters.clone(),
            constraints: canonical_conditions(store, constraints),
        }),
        SolutionSet::RootSet { variables, poly } => {
            check_variables(variables)?;
            store.node(*poly);
            Ok(set.clone())
        }
        SolutionSet::IntervalFamily {
            variables,
            parameter,
            from,
            to,
            lo,
            hi,
            ..
        } => {
            check_variables(variables)?;
            if !is_symbol_name(parameter) || variables.contains(parameter) {
                return fail("interval-family parameter");
            }
            if let (Some(f), Some(t)) = (from, to)
                && f > t
            {
                return fail("interval-family range");
            }
            store.node(*lo);
            store.node(*hi);
            Ok(set.clone())
        }
        SolutionSet::ReducedForm(_) | SolutionSet::Truth(_) => Ok(set.clone()),
        SolutionSet::Cylindrical { variables, cells } => normalize_region(store, variables, cells),
        SolutionSet::Unconfirmed { variables, candidates } => {
            let mut merged: InsertionMap<String, (Point, Vec<String>)> = InsertionMap::new();
            for c in candidates {
                let mut point = Vec::with_capacity(c.point.len());
                for v in &c.point {
                    point.push(normalize_value(store, v, domain)?);
                }
                let key = point_key(store, &point)?;
                let mut entry = merged.get(&key).cloned().unwrap_or((point, Vec::new()));
                for d in &c.derivations {
                    if !entry.1.contains(d) {
                        entry.1.push(d.clone());
                    }
                }
                merged.insert(key, entry);
            }
            let mut entries: Vec<(Point, Vec<String>)> = merged.into_entries().into_iter().map(|(_, e)| e).collect();
            js_sort_by(&mut entries, |a, b| compare_points(store, &a.0, &b.0))?;
            let candidates = entries
                .into_iter()
                .map(|(point, mut derivations)| {
                    derivations.sort_by(|a, b| js_compare(a, b));
                    Candidate { point, derivations }
                })
                .collect();
            Ok(SolutionSet::Unconfirmed {
                variables: check_variables(variables)?,
                candidates,
            })
        }
    }
}

fn normalize_union(
    store: &mut ExpressionStore,
    set: &SolutionSet,
    sets: &[SolutionSet],
    domain: EvaluationDomain,
) -> Res<SolutionSet> {
    let vars = set_variables(set).join(",");
    let mut flat: Vec<SolutionSet> = Vec::new();
    let mut pending: std::collections::VecDeque<SolutionSet> = sets.iter().cloned().collect();
    while let Some(s) = pending.pop_front() {
        if set_variables(&s).join(",") != vars {
            return fail("union of sets over different variables");
        }
        if let SolutionSet::Union(inner) = s {
            for x in inner.into_iter().rev() {
                pending.push_front(x);
            }
            continue;
        }
        match normalize_set(store, &s, domain)? {
            SolutionSet::Union(parts) => flat.extend(parts),
            n => flat.push(n),
        }
    }
    let periodic_in: Vec<PeriodicSet> = flat
        .iter()
        .filter_map(|s| match s {
            SolutionSet::PeriodicSet(p) => Some((**p).clone()),
            _ => None,
        })
        .collect();
    let merged_periodic = merge_periodic_sets(store, &periodic_in, domain)?;
    let periodic_sets: Vec<PeriodicSet> = merged_periodic
        .iter()
        .filter_map(|s| match s {
            SolutionSet::PeriodicSet(p) => Some((**p).clone()),
            _ => None,
        })
        .collect();
    let finite_points: Vec<Point> = flat
        .iter()
        .chain(merged_periodic.iter())
        .filter_map(|s| match s {
            SolutionSet::Finite { points, .. } => Some(points.clone()),
            _ => None,
        })
        .flatten()
        .collect();
    let mut others: Vec<SolutionSet> = flat
        .iter()
        .filter(|s| !matches!(s, SolutionSet::Finite { .. } | SolutionSet::PeriodicSet(_)))
        .cloned()
        .chain(
            merged_periodic
                .iter()
                .filter(|s| !matches!(s, SolutionSet::Finite { .. }))
                .cloned(),
        )
        .collect();
    // Points that a periodic set already contains are absorbed by it.
    let mut loose: Vec<Point> = Vec::new();
    for p in finite_points {
        let mut absorbed = false;
        if p.len() == 1 {
            for ps in &periodic_sets {
                if periodic_contains(store, ps, &p[0])? {
                    absorbed = true;
                    break;
                }
            }
        }
        if !absorbed {
            loose.push(p);
        }
    }
    // Intervals of one real variable are joined, with the points they contain; a point touching an open end closes it.
    let mut joinable: Vec<usize> = Vec::new();
    for (i, s) in others.iter().enumerate() {
        if matches!(s, SolutionSet::Intervals { .. }) && !parametric(store, s)? {
            joinable.push(i);
        }
    }
    if domain == EvaluationDomain::Real && !joinable.is_empty() && joinable.len() + loose.len() > 1 {
        let mut all: Vec<Interval> = Vec::new();
        for i in &joinable {
            if let SolutionSet::Intervals { intervals, .. } = &others[*i] {
                all.extend(intervals.iter().cloned());
            }
        }
        for p in &loose {
            let e = Endpoint::Value(p[0].clone());
            all.push(Interval {
                lo: e.clone(),
                hi: e,
                lo_closed: true,
                hi_closed: true,
            });
        }
        let first_vars = set_variables(&others[joinable[0]]);
        let joined = match normalize_intervals(store, &first_vars, &all, domain)? {
            SolutionSet::Intervals { intervals, .. } => intervals,
            _ => unreachable!("intervals normalize to intervals"),
        };
        let mut new_loose = Vec::new();
        for i in &joined {
            if compare_endpoints(store, &i.lo, &i.hi)? == Ordering::Equal {
                new_loose.push(vec![i.lo.value().expect("a finite end").clone()]);
            }
        }
        let mut proper = Vec::new();
        for i in &joined {
            if compare_endpoints(store, &i.lo, &i.hi)? != Ordering::Equal {
                proper.push(i.clone());
            }
        }
        loose = new_loose;
        let mut kept: Vec<SolutionSet> = others
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !joinable.contains(i))
            .map(|(_, s)| s)
            .collect();
        if !proper.is_empty() {
            kept.push(SolutionSet::Intervals {
                variables: first_vars,
                intervals: proper,
            });
        }
        others = kept;
    }
    let f = finite_set(&set_variables(set), loose)?;
    let merged = normalize_set(store, &f, domain)?;
    let mut parts = Vec::new();
    if !matches!(&merged, SolutionSet::Finite { points, .. } if points.is_empty()) {
        parts.push(merged.clone());
    }
    parts.extend(others);
    let mut by_key: InsertionMap<String, SolutionSet> = InsertionMap::new();
    for s in parts {
        let k = set_key(store, &s)?;
        by_key.insert(k, s);
    }
    let mut ordered = by_sorted_key(by_key);
    match ordered.len() {
        0 => Ok(merged),
        1 => Ok(ordered.remove(0)),
        _ => union_set(ordered),
    }
}

fn canonical_conditions(store: &mut ExpressionStore, list: &[Condition]) -> Vec<Condition> {
    let canonical: Vec<Condition> = list.iter().map(|c| canonical_condition(store, c)).collect();
    let mut by_key: InsertionMap<String, Condition> = InsertionMap::new();
    for c in canonical {
        by_key.insert(condition_key(store, &c), c);
    }
    by_sorted_key(by_key)
}

fn conditions_key(store: &ExpressionStore, list: &[Condition]) -> String {
    list.iter()
        .map(|c| condition_key(store, c))
        .collect::<Vec<_>>()
        .join("&")
}

fn case_key(store: &mut ExpressionStore, c: &Case) -> Res<String> {
    let conds = conditions_key(store, &c.conditions);
    Ok(format!("{conds}=>{}", set_key(store, &c.set)?))
}

fn interval_key(
    store: &mut ExpressionStore,
    lo: &Endpoint,
    hi: &Endpoint,
    lo_closed: bool,
    hi_closed: bool,
) -> Res<String> {
    Ok(format!(
        "{}{},{}{}",
        if lo_closed { '[' } else { '(' },
        endpoint_key(store, lo)?,
        endpoint_key(store, hi)?,
        if hi_closed { ']' } else { ')' }
    ))
}

fn points_key(store: &mut ExpressionStore, points: &[Point]) -> Res<String> {
    let mut keys = Vec::with_capacity(points.len());
    for p in points {
        keys.push(point_key(store, p)?);
    }
    Ok(keys.join("|"))
}

fn digests(store: &ExpressionStore, ids: &[ExprId]) -> String {
    ids.iter()
        .map(|v| store.digest(*v).to_string())
        .collect::<Vec<_>>()
        .join("|")
}

/// Canonical text of a (normalized) set; equal keys mean identical canonical sets.
pub fn set_key(store: &mut ExpressionStore, set: &SolutionSet) -> Res<String> {
    Ok(match set {
        SolutionSet::Finite { variables, points } => {
            format!("finite({}){{{}}}", variables.join(","), points_key(store, points)?)
        }
        SolutionSet::Intervals { variables, intervals } => {
            let mut parts = Vec::with_capacity(intervals.len());
            for i in intervals {
                parts.push(interval_key(store, &i.lo, &i.hi, i.lo_closed, i.hi_closed)?);
            }
            format!("intervals({}){{{}}}", variables.join(","), parts.join("|"))
        }
        SolutionSet::Cofinite { variables, except } => {
            format!("cofinite({}){{{}}}", variables.join(","), points_key(store, except)?)
        }
        SolutionSet::Union(sets) => {
            let mut parts = Vec::with_capacity(sets.len());
            for s in sets {
                parts.push(set_key(store, s)?);
            }
            format!("union{{{}}}", parts.join("|"))
        }
        SolutionSet::CaseTree(cases) => {
            let mut parts = Vec::with_capacity(cases.len());
            for c in cases {
                parts.push(case_key(store, c)?);
            }
            format!("cases{{{}}}", parts.join("|"))
        }
        SolutionSet::PeriodicSet(p) => {
            let period = value_key(store, &p.period)?;
            let mut parts = Vec::with_capacity(p.components.len());
            for i in &p.components {
                parts.push(interval_key(store, &i.lo, &i.hi, i.lo_closed, i.hi_closed)?);
            }
            let r = &p.range;
            let range = interval_key(store, &r.lo, &r.hi, r.lo_closed, r.hi_closed)?;
            format!(
                "periodic-set({}){{{period}}}{{{}}}{range}",
                p.variables.join(","),
                parts.join("|")
            )
        }
        SolutionSet::Periodic {
            variables,
            values,
            integer_parameters,
            constraints,
        } => format!(
            "periodic({};{}){{{}}}[{}]",
            variables.join(","),
            integer_parameters.join(","),
            digests(store, values),
            conditions_key(store, constraints)
        ),
        SolutionSet::RootSet { variables, poly } => {
            format!("root-set({}){{{}}}", variables.join(","), store.digest(*poly))
        }
        SolutionSet::IntervalFamily {
            variables,
            parameter,
            from,
            to,
            lo,
            hi,
            lo_closed,
            hi_closed,
        } => format!(
            "interval-family({};{}:{}..{}){}{},{}{}",
            variables.join(","),
            parameter,
            from.as_ref().map(|v| v.to_string()).unwrap_or_else(|| "-inf".into()),
            to.as_ref().map(|v| v.to_string()).unwrap_or_else(|| "inf".into()),
            if *lo_closed { '[' } else { '(' },
            store.digest(*lo),
            store.digest(*hi),
            if *hi_closed { ']' } else { ')' }
        ),
        SolutionSet::Parametric {
            variables,
            values,
            free_parameters,
            constraints,
        } => format!(
            "parametric({};{}){{{}}}[{}]",
            variables.join(","),
            free_parameters.join(","),
            digests(store, values),
            conditions_key(store, constraints)
        ),
        SolutionSet::ReducedForm(problem) => format!("reduced{{{}}}", problem.hash),
        SolutionSet::Unconfirmed { variables, candidates } => {
            let mut parts = Vec::with_capacity(candidates.len());
            for c in candidates {
                parts.push(format!("{}<{}>", point_key(store, &c.point)?, c.derivations.join(",")));
            }
            format!("unconfirmed({}){{{}}}", variables.join(","), parts.join("|"))
        }
        SolutionSet::Cylindrical { variables, cells } => {
            format!("cylindrical({}){{{}}}", variables.join(","), region_key(store, cells)?)
        }
        SolutionSet::Truth(v) => format!("truth{{{v}}}"),
    })
}

/// Canonical text of a list of region cells.
pub fn region_key(store: &mut ExpressionStore, cells: &[RegionCell]) -> Res<String> {
    let mut parts = Vec::with_capacity(cells.len());
    for c in cells {
        let mut k = interval_key(store, &c.lo, &c.hi, c.lo_closed, c.hi_closed)?;
        if let Some(children) = &c.children {
            k.push_str(&format!("{{{}}}", region_key(store, children)?));
        }
        parts.push(k);
    }
    Ok(parts.join("|"))
}

/// Validate a cylindrical region: one level per variable, non-empty cell lists, outward open infinite ends, constant
/// first-level ends in ascending order.
fn normalize_region(store: &mut ExpressionStore, variables: &[String], cells: &[RegionCell]) -> Res<SolutionSet> {
    let vars = check_variables(variables)?;
    if vars.len() < 2 {
        return fail("a cylindrical region has several variables");
    }
    fn end(store: &mut ExpressionStore, e: &Endpoint) -> Res<Endpoint> {
        match e {
            Endpoint::Value(v) if parametric_value(store, v)? => {
                Ok(Endpoint::Value(normalize_value(store, v, EvaluationDomain::Real)?))
            }
            _ => normalize_endpoint(store, e),
        }
    }
    fn cell(store: &mut ExpressionStore, c: &RegionCell, depth: usize, levels: usize) -> Res<RegionCell> {
        store.ctx.tick(1)?;
        let lo = end(store, &c.lo)?;
        let hi = end(store, &c.hi)?;
        let (lo_closed, hi_closed) = (c.lo_closed, c.hi_closed);
        if matches!(lo, Endpoint::Infinity(s) if s != -1 || lo_closed)
            || matches!(hi, Endpoint::Infinity(s) if s != 1 || hi_closed)
        {
            return fail("infinite cell ends are open and outward");
        }
        // First-level ends without parameters are ordered exactly; ends in parameters keep the decomposition's order.
        if depth == 1 && !parametric_end(store, &lo)? && !parametric_end(store, &hi)? {
            let order = compare_endpoints(store, &lo, &hi)?;
            if order == Ordering::Greater || (order == Ordering::Equal && !(lo_closed && hi_closed)) {
                return fail("empty or reversed cell");
            }
        }
        if let Some(children) = &c.children
            && (depth >= levels || children.is_empty())
        {
            return fail("cell children");
        }
        let children = match &c.children {
            None => None,
            Some(list) => {
                let mut out = Vec::with_capacity(list.len());
                for k in list {
                    out.push(cell(store, k, depth + 1, levels)?);
                }
                Some(out)
            }
        };
        Ok(RegionCell {
            lo,
            hi,
            lo_closed,
            hi_closed,
            children,
        })
    }
    if cells.is_empty() {
        return fail("an empty cylindrical region");
    }
    let mut out = Vec::with_capacity(cells.len());
    for c in cells {
        out.push(cell(store, c, 1, vars.len())?);
    }
    for i in 1..out.len() {
        if parametric_end(store, &out[i - 1].hi)? || parametric_end(store, &out[i].lo)? {
            continue;
        }
        let c = compare_endpoints(store, &out[i - 1].hi, &out[i].lo)?;
        if c == Ordering::Greater || (c == Ordering::Equal && out[i - 1].hi_closed && out[i].lo_closed) {
            return fail("overlapping cells");
        }
    }
    Ok(SolutionSet::Cylindrical {
        variables: vars,
        cells: out,
    })
}

// ---- membership ----

/// Exact membership of a point in a finite set: Some(true), Some(false), or None when a closed-form value cannot be
/// compared exactly.
pub fn finite_contains(
    store: &mut ExpressionStore,
    set: &SolutionSet,
    point: &[PointValue],
    domain: EvaluationDomain,
) -> Res<Option<bool>> {
    let SolutionSet::Finite { variables, points } = set else {
        return fail("membership needs a finite set");
    };
    if point.len() != variables.len() {
        return fail("point arity");
    }
    let mut p = Vec::with_capacity(point.len());
    for v in point {
        p.push(normalize_value(store, v, domain)?);
    }
    let mut unknown = false;
    for q in points {
        let mut n = Vec::with_capacity(q.len());
        for v in q {
            n.push(normalize_value(store, v, domain)?);
        }
        let mut same = Some(true);
        for i in 0..p.len() {
            if same == Some(false) {
                break;
            }
            let (a, b) = (&p[i], &n[i]);
            if matches!(a, PointValue::Expression(_)) || matches!(b, PointValue::Expression(_)) {
                if let (PointValue::Expression(x), PointValue::Expression(y)) = (a, b)
                    && x == y
                {
                    continue;
                }
                same = None;
            } else if value_key(store, a)? != value_key(store, b)? {
                same = Some(false);
            }
        }
        if same == Some(true) {
            return Ok(Some(true));
        }
        if same.is_none() {
            unknown = true;
        }
    }
    Ok(if unknown { None } else { Some(false) })
}

#[cfg(test)]
mod tests;
