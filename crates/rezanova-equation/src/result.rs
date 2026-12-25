// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The Equation adapter (port of `src/lib/symbolic-engine/equation/result.ts`): projects a core outcome to the current
//! canonical result.
//!
//! 1. The outcome is verified independently by the core first.
//! 2. Values become restricted standard MathJSON; algebraic numbers become root binders referenced by symbol.
//! 3. The document is built within the shared size bounds (TypeScript's builder throws past them, before its own
//!    `result-size` stop can be reached: spec §9).
//! 4. The document is replayed: read back into core values and compared with the outcome by value.
//!
//! A typed resource stop during verification or replay becomes the matching `stopped` outcome; a failed verification
//! or replay is an error, never projected. The shape is not checked here: Rust builds the document's shape, and
//! TypeScript's schema-7 validator checks every Rust document (spec §1).

use std::collections::{BTreeMap, BTreeSet};

use rezanova_contract::document::{authority_message, check_document, too_large_message, unchecked_document};
use rezanova_contract::json::Json;
use rezanova_contract::limits::Failure;
use rezanova_display::equation_math_latex::equation_math_latex;

use crate::core::algebraic::root_of::RootOf;
use crate::core::decide::verify_equation_outcome;
use crate::core::evidence::Evidence;
use crate::core::execution::{Code, EqError, Res, Stop};
use crate::core::parameters::assume::verify_assumed_outcome;
use crate::core::representation::expression::{Constant, ExprId, ExpressionStore, Func, Node};
use crate::core::representation::mathjson::rational_json;
use crate::core::representation::relation::{Condition, ConditionKind, Relation, RelationProblem};
use crate::core::representation::solution_set::{
    Endpoint, EquationOutcome, Interval, PointValue, RegionCell, RootValue, SolutionSet,
};
use crate::result_read::replay_equation_document;
use crate::stored_polynomials::PolynomialList;

/// The warning an answer carries when its problem was too large to store with it (W0B-2 CONTRACT1).
pub const PROBLEM_NOT_STORED: &str = "The problem was too large to store with its answer.";

/// Why a document was not produced, as TypeScript throws it.
#[derive(Debug)]
pub enum ResultError {
    /// A typed failure of the core (a stop outside projection, a failed verification, a route not ported yet).
    Core(EqError),
    /// The document builder refused it (`CanonicalResultAuthorityError`): the message.
    Authority(String),
    /// An answer over a size bound: what the page says about it, true once the answer has passed its check.
    TooLarge(String),
    /// Any other thrown error: the message.
    Other(String),
}

impl From<EqError> for ResultError {
    fn from(e: EqError) -> Self {
        ResultError::Core(e)
    }
}

/// A projected document and its outcome kind (`EquationResult`).
#[derive(Clone, Debug)]
pub struct EquationResult {
    /// `success` or `error`.
    pub kind: &'static str,
    /// The schema-7 document.
    pub document: Json,
}

/// A math value: MathJSON with its canonical LaTeX.
pub fn math(json: Json) -> Json {
    let latex = equation_math_latex(&json);
    Json::object(vec![("mathJson", json), ("canonicalLatex", Json::str(latex))])
}

fn function_name(f: Func) -> &'static str {
    match f {
        Func::Exp => "Exp",
        Func::Log => "Ln",
        Func::Sin => "Sin",
        Func::Cos => "Cos",
        Func::Tan => "Tan",
        Func::Asin => "Arcsin",
        Func::Acos => "Arccos",
        Func::Atan => "Arctan",
        Func::Abs => "Abs",
        Func::Lambertw | Func::Lambertwm1 => "LambertW",
    }
}

fn call(name: &str, rest: impl IntoIterator<Item = Json>) -> Json {
    let mut items = vec![Json::str(name)];
    items.extend(rest);
    Json::Array(items)
}

fn strings(v: &[String]) -> Json {
    Json::Array(v.iter().map(|s| Json::str(s.clone())).collect())
}

/// Projects core values for one document: root binders are numbered `r_1`, `r_2`, … avoiding the problem's names.
pub struct Projector {
    /// The root binders, in the order they were completed.
    pub binders: Vec<Json>,
    /// The minimal polynomials that the algebraic binders name, each once.
    polynomials: PolynomialList,
    by_key: BTreeMap<String, String>,
    points: BTreeMap<String, Vec<String>>,
    taken: BTreeSet<String>,
}

impl Projector {
    /// A projector for `problem`.
    pub fn new(problem: &RelationProblem) -> Projector {
        Projector {
            binders: Vec::new(),
            polynomials: PolynomialList::default(),
            by_key: BTreeMap::new(),
            points: BTreeMap::new(),
            taken: problem.targets.iter().chain(&problem.parameters).cloned().collect(),
        }
    }

    fn fresh(&mut self) -> String {
        let mut i = self.binders.len() + 1;
        while self.taken.contains(&format!("r_{i}")) {
            i += 1;
        }
        let s = format!("r_{i}");
        self.taken.insert(s.clone());
        s
    }

    fn algebraic(&mut self, store: &mut ExpressionStore, root: &RootOf, form: Option<ExprId>) -> Res<String> {
        let c = store.roots.canonical(&mut store.ctx, root)?;
        let digest = form.map(|f| store.digest(f).to_string()).unwrap_or_default();
        let key = format!("a:{}:{digest}", c.key);
        if let Some(known) = self.by_key.get(&key) {
            return Ok(known.clone());
        }
        let symbol = self.fresh();
        let extra = match form {
            Some(f) => Some(math(self.expr(store, f)?)),
            None => None,
        };
        // After the roots inside the closed form: the list is in the order of the binders.
        let polynomial = Json::int(self.polynomials.place(&c.poly) as i64);
        let mut fields = vec![];
        match &c.root {
            RootOf::Real(r) => {
                fields.push(("kind", Json::str("real-algebraic")));
                fields.push(("symbol", Json::str(symbol.clone())));
                fields.push(("polynomial", polynomial));
                fields.push(("lo", math(rational_json(&r.lo))));
                fields.push(("hi", math(rational_json(&r.hi))));
            }
            RootOf::Complex(r) => {
                fields.push(("kind", Json::str("complex-algebraic")));
                fields.push(("symbol", Json::str(symbol.clone())));
                fields.push(("polynomial", polynomial));
                fields.push(("re", math(rational_json(&r.re))));
                fields.push(("im", math(rational_json(&r.im))));
                fields.push(("radius", math(rational_json(&r.radius))));
            }
        }
        if let Some(form) = extra {
            fields.push(("form", form));
        }
        self.binders.push(Json::object(fields));
        self.by_key.insert(key, symbol.clone());
        Ok(symbol)
    }

    /// The k-th real root of a polynomial with letters as a binder. The coordinates of a point share one binder per
    /// root, whichever unknown takes it: Vieta's system in three unknowns has three roots, not nine. A region's ends
    /// keep one per unknown, since each is described in its own cell's unknown.
    fn indexed(&mut self, store: &mut ExpressionStore, v: &RootValue, shared: bool) -> Res<String> {
        let bound = |r: &Option<crate::core::algebra::rational::Rational>| {
            r.as_ref().map(|q| format!("{}/{}", q.num, q.den)).unwrap_or_default()
        };
        let (poly, variable) = if shared {
            let mut any = "r_0".to_string();
            while self.taken.contains(&any) {
                any.push('0');
            }
            let own = store.symbol(&any)?;
            (
                store.substitute(v.poly, &BTreeMap::from([(v.variable.clone(), own)]))?,
                any,
            )
        } else {
            (v.poly, v.variable.clone())
        };
        let key = format!(
            "i:{}:{}:{}:{}:{}",
            store.digest(poly),
            variable,
            v.index,
            bound(&v.lo),
            bound(&v.hi)
        );
        if let Some(known) = self.by_key.get(&key) {
            return Ok(known.clone());
        }
        let symbol = self.fresh();
        let named = store.symbol(&symbol)?;
        let poly = store.substitute(v.poly, &BTreeMap::from([(v.variable.clone(), named)]))?;
        let polynomial = math(self.expr(store, poly)?);
        let mut fields = vec![
            ("kind", Json::str("indexed-real-root")),
            ("symbol", Json::str(symbol.clone())),
            ("polynomial", polynomial),
            ("index", Json::int(v.index as i64)),
        ];
        if let (Some(lo), Some(hi)) = (&v.lo, &v.hi) {
            fields.push(("lo", math(rational_json(lo))));
            fields.push(("hi", math(rational_json(hi))));
        }
        self.binders.push(Json::object(fields));
        self.by_key.insert(key, symbol.clone());
        Ok(symbol)
    }

    /// An isolated real zero (certified numerics) as a binder: its expression in the binder's own symbol.
    fn isolated(&mut self, store: &mut ExpressionStore, id: ExprId) -> Res<String> {
        let key = format!("n:{}", store.digest(id));
        if let Some(known) = self.by_key.get(&key) {
            return Ok(known.clone());
        }
        let Node::Isolated { lo, hi, .. } = store.node(id).clone() else {
            return Err(EqError {
                code: Code::InvalidInput,
                reason: "not an isolated zero",
            });
        };
        let symbol = self.fresh();
        let own = store.isolated_in(id, &symbol)?;
        let expression = math(self.expr(store, own)?);
        self.binders.push(Json::object(vec![
            ("kind", Json::str("isolated-real-root")),
            ("symbol", Json::str(symbol.clone())),
            ("expression", expression),
            ("lo", math(rational_json(&lo))),
            ("hi", math(rational_json(&hi))),
        ]));
        self.by_key.insert(key, symbol.clone());
        Ok(symbol)
    }

    /// A coordinate of an isolated point (certified system solution) as the symbol of that coordinate in one binder
    /// per point: the system in the binder's own symbols and the rational box (`point`).
    fn point(&mut self, store: &mut ExpressionStore, id: ExprId) -> Res<String> {
        let Node::IsolatedPoint { system, bounds, index } = store.node(id).clone() else {
            return Err(EqError {
                code: Code::InvalidInput,
                reason: "not an isolated point",
            });
        };
        let digests: Vec<String> = system.iter().map(|e| store.digest(*e).to_string()).collect();
        let boxes: Vec<String> = bounds
            .iter()
            .map(|b| format!("{}/{}:{}/{}", b.lo.num, b.lo.den, b.hi.num, b.hi.den))
            .collect();
        let key = format!("p:{}|{}", digests.join(","), boxes.join(","));
        let symbols = match self.points.get(&key) {
            Some(known) => known.clone(),
            None => {
                let symbols: Vec<String> = system.iter().map(|_| self.fresh()).collect();
                let own = store.isolated_point_system(id, &symbols)?;
                let mut equations = Vec::with_capacity(own.len());
                for e in own {
                    equations.push(math(self.expr(store, e)?));
                }
                let bounds: Vec<Json> = bounds
                    .iter()
                    .map(|b| {
                        Json::object(vec![
                            ("lo", math(rational_json(&b.lo))),
                            ("hi", math(rational_json(&b.hi))),
                        ])
                    })
                    .collect();
                self.binders.push(Json::object(vec![
                    ("kind", Json::str("isolated-real-point")),
                    (
                        "symbols",
                        Json::Array(symbols.iter().map(|s| Json::str(s.clone())).collect()),
                    ),
                    ("equations", Json::Array(equations)),
                    ("box", Json::Array(bounds)),
                ]));
                self.points.insert(key, symbols.clone());
                symbols
            }
        };
        Ok(symbols[index].clone())
    }

    /// An expression as restricted standard MathJSON (post-order over the shared graph).
    pub fn expr(&mut self, store: &mut ExpressionStore, id: ExprId) -> Res<Json> {
        let mut out: BTreeMap<ExprId, Json> = BTreeMap::new();
        for n in store.postorder(&[id])? {
            let get = |out: &BTreeMap<ExprId, Json>, c: &ExprId| out.get(c).cloned().unwrap_or(Json::Null);
            let json = match store.node(n).clone() {
                Node::Number(v) => rational_json(&v),
                Node::Symbol(name) => Json::str(name),
                Node::Constant(Constant::Pi) => Json::str("Pi"),
                Node::Constant(Constant::I) => Json::str("ImaginaryUnit"),
                Node::Algebraic { root, .. } => Json::str(self.algebraic(store, &root, None)?),
                Node::Isolated { .. } => Json::str(self.isolated(store, n)?),
                Node::IsolatedPoint { .. } => Json::str(self.point(store, n)?),
                Node::Add(args) if args.len() == 1 => get(&out, &args[0]),
                Node::Add(args) => call("Add", args.iter().map(|a| get(&out, a))),
                Node::Mul(args) if args.len() == 1 => get(&out, &args[0]),
                Node::Mul(args) => call("Multiply", args.iter().map(|a| get(&out, a))),
                Node::Pow { base, exponent } => call("Power", [get(&out, &base), get(&out, &exponent)]),
                Node::Apply {
                    func: Func::Lambertwm1,
                    arg,
                } => call("LambertW", [get(&out, &arg), Json::int(-1)]),
                Node::Apply { func, arg } => call(function_name(func), [get(&out, &arg)]),
            };
            out.insert(n, json);
        }
        Ok(out.remove(&id).unwrap_or(Json::Null))
    }

    fn value(&mut self, store: &mut ExpressionStore, v: &PointValue) -> Res<Json> {
        self.coordinate(store, v, false)
    }

    /// A value; `shared` for a coordinate of a point in two or more unknowns.
    fn coordinate(&mut self, store: &mut ExpressionStore, v: &PointValue, shared: bool) -> Res<Json> {
        Ok(math(match v {
            PointValue::Rational(q) => rational_json(q),
            PointValue::Algebraic { root, form } => Json::str(self.algebraic(store, root, *form)?),
            PointValue::Root(r) => Json::str(self.indexed(store, r, shared)?),
            PointValue::Expression(id) => self.expr(store, *id)?,
        }))
    }

    /// A condition in the Equation grammar.
    pub fn condition(&mut self, store: &mut ExpressionStore, c: &Condition) -> Res<Json> {
        let expr = math(self.expr(store, c.expr)?);
        let mut fields = vec![("kind", Json::str(c.kind.name())), ("expr", expr)];
        if matches!(c.kind, ConditionKind::Equal | ConditionKind::NotEqual) {
            let other = c.other.ok_or(EqError {
                code: Code::InvalidInput,
                reason: "a binary condition without its other side",
            })?;
            fields.push(("other", math(self.expr(store, other)?)));
        }
        Ok(Json::object(fields))
    }

    /// A relation in the Equation grammar.
    pub fn relation(&mut self, store: &mut ExpressionStore, r: &Relation) -> Res<Json> {
        let lhs = math(self.expr(store, r.lhs)?);
        let rhs = math(self.expr(store, r.rhs)?);
        Ok(Json::object(vec![
            ("op", Json::str(r.op.name())),
            ("lhs", lhs),
            ("rhs", rhs),
        ]))
    }

    fn endpoint(&mut self, store: &mut ExpressionStore, e: &Endpoint) -> Res<Json> {
        Ok(match e {
            Endpoint::Infinity(sign) => Json::object(vec![
                ("kind", Json::str("infinity")),
                ("sign", Json::int(i64::from(*sign))),
            ]),
            Endpoint::Value(v) => Json::object(vec![("kind", Json::str("value")), ("value", self.value(store, v)?)]),
        })
    }

    fn interval(&mut self, store: &mut ExpressionStore, i: &Interval) -> Res<Json> {
        let lo = self.endpoint(store, &i.lo)?;
        let hi = self.endpoint(store, &i.hi)?;
        Ok(Json::object(vec![
            ("lo", lo),
            ("hi", hi),
            ("loClosed", Json::Bool(i.lo_closed)),
            ("hiClosed", Json::Bool(i.hi_closed)),
        ]))
    }

    fn cell(&mut self, store: &mut ExpressionStore, c: &RegionCell) -> Res<Json> {
        let lo = self.endpoint(store, &c.lo)?;
        let hi = self.endpoint(store, &c.hi)?;
        let mut fields = vec![
            ("lo", lo),
            ("hi", hi),
            ("loClosed", Json::Bool(c.lo_closed)),
            ("hiClosed", Json::Bool(c.hi_closed)),
        ];
        if let Some(children) = &c.children {
            let mut out = Vec::with_capacity(children.len());
            for k in children {
                out.push(self.cell(store, k)?);
            }
            fields.push(("children", Json::Array(out)));
        }
        Ok(Json::object(fields))
    }

    fn points(&mut self, store: &mut ExpressionStore, points: &[Vec<PointValue>]) -> Res<Json> {
        let mut out = Vec::with_capacity(points.len());
        for p in points {
            let mut values = Vec::with_capacity(p.len());
            for v in p {
                values.push(self.coordinate(store, v, p.len() > 1)?);
            }
            out.push(Json::Array(values));
        }
        Ok(Json::Array(out))
    }

    fn exprs(&mut self, store: &mut ExpressionStore, ids: &[ExprId]) -> Res<Json> {
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            out.push(math(self.expr(store, *id)?));
        }
        Ok(Json::Array(out))
    }

    fn conditions(&mut self, store: &mut ExpressionStore, cs: &[Condition]) -> Res<Json> {
        let mut out = Vec::with_capacity(cs.len());
        for c in cs {
            out.push(self.condition(store, c)?);
        }
        Ok(Json::Array(out))
    }

    fn intervals(&mut self, store: &mut ExpressionStore, is: &[Interval]) -> Res<Json> {
        let mut out = Vec::with_capacity(is.len());
        for i in is {
            out.push(self.interval(store, i)?);
        }
        Ok(Json::Array(out))
    }

    /// A solution set in the Equation grammar.
    pub fn set(&mut self, store: &mut ExpressionStore, s: &SolutionSet) -> Res<Json> {
        let kind = ("kind", Json::str(s.kind()));
        Ok(match s {
            SolutionSet::Finite { variables, points } => Json::object(vec![
                kind,
                ("variables", strings(variables)),
                ("points", self.points(store, points)?),
            ]),
            SolutionSet::Cofinite { variables, except } => Json::object(vec![
                kind,
                ("variables", strings(variables)),
                ("except", self.points(store, except)?),
            ]),
            SolutionSet::Intervals { variables, intervals } => Json::object(vec![
                kind,
                ("variables", strings(variables)),
                ("intervals", self.intervals(store, intervals)?),
            ]),
            SolutionSet::Union(sets) => {
                let mut out = Vec::with_capacity(sets.len());
                for x in sets {
                    out.push(self.set(store, x)?);
                }
                Json::object(vec![kind, ("sets", Json::Array(out))])
            }
            SolutionSet::CaseTree(cases) => {
                let mut out = Vec::with_capacity(cases.len());
                for c in cases {
                    let conditions = self.conditions(store, &c.conditions)?;
                    let set = self.set(store, &c.set)?;
                    out.push(Json::object(vec![("conditions", conditions), ("set", set)]));
                }
                Json::object(vec![kind, ("cases", Json::Array(out))])
            }
            SolutionSet::PeriodicSet(p) => {
                let period = self.value(store, &p.period)?;
                let components = self.intervals(store, &p.components)?;
                let range = self.interval(store, &p.range)?;
                Json::object(vec![
                    kind,
                    ("variables", strings(&p.variables)),
                    ("period", period),
                    ("components", components),
                    ("range", range),
                ])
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
            } => {
                let mut fields = vec![
                    kind,
                    ("variables", strings(variables)),
                    ("parameter", Json::str(parameter.clone())),
                ];
                if let Some(f) = from {
                    fields.push(("from", Json::str(f.to_string())));
                }
                if let Some(t) = to {
                    fields.push(("to", Json::str(t.to_string())));
                }
                fields.push(("lo", math(self.expr(store, *lo)?)));
                fields.push(("hi", math(self.expr(store, *hi)?)));
                fields.push(("loClosed", Json::Bool(*lo_closed)));
                fields.push(("hiClosed", Json::Bool(*hi_closed)));
                Json::object(fields)
            }
            SolutionSet::RootSet { variables, poly } => Json::object(vec![
                kind,
                ("variables", strings(variables)),
                ("polynomial", math(self.expr(store, *poly)?)),
            ]),
            SolutionSet::Periodic {
                variables,
                values,
                integer_parameters,
                constraints,
            } => {
                let values = self.exprs(store, values)?;
                let constraints = self.conditions(store, constraints)?;
                Json::object(vec![
                    kind,
                    ("variables", strings(variables)),
                    ("values", values),
                    ("integerParameters", strings(integer_parameters)),
                    ("constraints", constraints),
                ])
            }
            SolutionSet::Parametric {
                variables,
                values,
                free_parameters,
                constraints,
            } => {
                let values = self.exprs(store, values)?;
                let constraints = self.conditions(store, constraints)?;
                Json::object(vec![
                    kind,
                    ("variables", strings(variables)),
                    ("values", values),
                    ("freeParameters", strings(free_parameters)),
                    ("constraints", constraints),
                ])
            }
            SolutionSet::ReducedForm(problem) => {
                let mut relations = Vec::with_capacity(problem.relations.len());
                for r in &problem.relations {
                    relations.push(self.relation(store, r)?);
                }
                let conditions = self.conditions(store, &problem.conditions)?;
                Json::object(vec![
                    kind,
                    ("targets", strings(&problem.targets)),
                    ("relations", Json::Array(relations)),
                    ("conditions", conditions),
                ])
            }
            SolutionSet::Cylindrical { variables, cells } => {
                let mut out = Vec::with_capacity(cells.len());
                for c in cells {
                    out.push(self.cell(store, c)?);
                }
                Json::object(vec![
                    kind,
                    ("variables", strings(variables)),
                    ("cells", Json::Array(out)),
                ])
            }
            SolutionSet::Truth(value) => Json::object(vec![kind, ("value", Json::Bool(*value))]),
        })
    }
}

/// `incomplete-implementation` reasons name their owner as `EQUATION-…: reason`.
fn owner_of(reason: &str) -> Option<(&str, &str)> {
    let (owner, rest) = reason.split_once(": ")?;
    let tail = owner.strip_prefix("EQUATION-")?;
    let ok = !tail.is_empty()
        && tail
            .split('-')
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()));
    (ok && !rest.is_empty()).then_some((owner, rest))
}

fn stop_name(stop: Stop) -> &'static str {
    match stop {
        Stop::Work => "work",
        Stop::Allocation => "allocation",
    }
}

/// The outcome in the document (`v6Outcome`).
fn document_outcome(store: &mut ExpressionStore, p: &mut Projector, outcome: &EquationOutcome) -> Res<Json> {
    Ok(match outcome {
        EquationOutcome::Solved { set, .. } => {
            Json::object(vec![("kind", Json::str("solved")), ("set", p.set(store, set)?)])
        }
        EquationOutcome::Empty { .. } => Json::object(vec![("kind", Json::str("empty"))]),
        EquationOutcome::Undecided(r) => {
            Json::object(vec![("kind", Json::str("undecided")), ("reason", Json::str(r.clone()))])
        }
        EquationOutcome::Unsupported(r) => Json::object(vec![
            ("kind", Json::str("unsupported")),
            ("reason", Json::str(r.clone())),
        ]),
        EquationOutcome::Resource(stop) => Json::object(vec![
            ("kind", Json::str("stopped")),
            ("stop", Json::str(stop_name(*stop))),
        ]),
        EquationOutcome::IncompleteImplementation(r) => {
            let (owner, reason) = owner_of(r).unwrap_or(("unassigned", r));
            Json::object(vec![
                ("kind", Json::str("incomplete")),
                ("owner", Json::str(owner)),
                ("reason", Json::str(reason)),
            ])
        }
    })
}

fn is_answer(outcome: &Json) -> bool {
    matches!(outcome.get("kind").and_then(Json::as_str), Some("solved" | "empty"))
}

/// How far an answer was verified, as the document says it (EQUATION-CHECK1): `independent` when it is proven, `tested`
/// when it passed every exact test and part of it has no proof.
fn verification_name(evidence: Evidence) -> &'static str {
    match evidence {
        Evidence::Proven => "independent",
        Evidence::Tested => "tested",
    }
}

/// The document (`document`): built within the shared bounds, or the builder's refusal.
fn document(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    p: &mut Projector,
    outcome: Json,
    rules: &[String],
    assumptions: &[Relation],
    evidence: Evidence,
) -> Result<Json, ResultError> {
    let answer = is_answer(&outcome);
    let kind = outcome.get("kind").and_then(Json::as_str).unwrap_or("").to_string();
    let mut assumed = Vec::with_capacity(assumptions.len());
    for r in assumptions {
        assumed.push(p.relation(store, r)?);
    }
    let mut primary = vec![
        ("kind", Json::str("equation-outcome")),
        ("domain", Json::str(problem.domain.name())),
        ("targets", strings(&problem.targets)),
        ("parameters", strings(&problem.parameters)),
    ];
    if let Some(polynomials) = p.polynomials.to_json() {
        primary.push(("polynomials", polynomials));
    }
    primary.push(("roots", Json::Array(p.binders.clone())));
    if !assumed.is_empty() {
        primary.push(("assumptions", Json::Array(assumed)));
    }
    primary.push(("outcome", outcome));
    primary.push((
        "provenance",
        if answer {
            Json::object(vec![
                ("verification", Json::str(verification_name(evidence))),
                ("rules", strings(rules)),
            ])
        } else {
            Json::object(vec![
                ("verification", Json::str("not-applicable")),
                ("rules", Json::Array(Vec::new())),
            ])
        },
    ));
    let mut draft = vec![
        ("outcomeKind", Json::str(if answer { "success" } else { "error" })),
        ("title", Json::str("Equation")),
    ];
    if !answer {
        draft.push(("error", Json::str(format!("No answer ({kind})."))));
    }
    draft.push(("warnings", Json::Array(Vec::new())));
    draft.push(("primary", Json::object(primary)));
    let document = unchecked_document(draft);
    match check_document(&document) {
        Ok(()) => Ok(document),
        Err(failure) => Err(oversized(&document, &failure)),
    }
}

/// Why a document is refused: an answer that is too large, or the builder's own message.
fn oversized(document: &Json, failure: &Failure) -> ResultError {
    let answer = document.get("outcomeKind").and_then(Json::as_str) == Some("success");
    match too_large_message(document, failure) {
        Some(message) if answer => ResultError::TooLarge(message),
        _ => ResultError::Authority(authority_message(failure)),
    }
}

fn finish(document: Json) -> EquationResult {
    let kind = if document.get("outcomeKind").and_then(Json::as_str) == Some("success") {
        "success"
    } else {
        "error"
    };
    EquationResult { kind, document }
}

/// The decided outcome laid into the document shape before it is verified, for the page's "not checked yet" preview
/// only (`previewEquationDocument`).
pub fn preview_equation_document(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
    assumptions: &[Relation],
) -> Result<Json, ResultError> {
    let mut p = Projector::new(problem);
    let o = document_outcome(store, &mut p, outcome)?;
    // Not verified yet: only its presentation is shown, never the document. It claims the least.
    document(store, problem, &mut p, o, &[], assumptions, Evidence::Tested)
}

/// Assumptions (relations on the parameters only) and the full outcome they were applied to: the full outcome is
/// verified independently, then the assumed outcome against it (`EquationAssumed`, `core/parameters/assume.rs`).
#[derive(Clone, Copy)]
pub struct EquationAssumed<'a> {
    /// The assumptions.
    pub assumptions: &'a [Relation],
    /// The outcome without them.
    pub full: &'a EquationOutcome,
}

/// `projectEquationOutcome`: verified, projected, replayed; a typed stop is the `stopped` document. `outcome` is what
/// is verified, and `shown` what is written: the same, or its shorter form that `core/tidy` proved to say the same.
pub fn project_equation_outcome(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
    shown: &EquationOutcome,
    assumed: Option<EquationAssumed>,
) -> Result<EquationResult, ResultError> {
    let assumptions = assumed.map_or(&[][..], |a| a.assumptions);
    match project(store, problem, outcome, shown, assumed) {
        Err(ResultError::Core(EqError {
            code: Code::Resource(stop),
            ..
        })) => {
            let mut p = Projector::new(problem);
            let o = Json::object(vec![
                ("kind", Json::str("stopped")),
                ("stop", Json::str(stop_name(stop))),
            ]);
            let evidence = Evidence::Tested;
            Ok(finish(document(store, problem, &mut p, o, &[], assumptions, evidence)?))
        }
        other => other,
    }
}

fn project(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
    shown: &EquationOutcome,
    assumed: Option<EquationAssumed>,
) -> Result<EquationResult, ResultError> {
    let assumptions = assumed.map_or(&[][..], |a| a.assumptions);
    let evidence = match assumed {
        Some(a) if !a.assumptions.is_empty() => {
            let full = verify_equation_outcome(store, problem, a.full)?;
            full.and(verify_assumed_outcome(store, problem, a.assumptions, a.full, outcome)?)
        }
        _ => verify_equation_outcome(store, problem, outcome)?,
    };
    let mut p = Projector::new(problem);
    let rules: Vec<String> = match outcome {
        EquationOutcome::Solved { proof, .. } | EquationOutcome::Empty { proof } => {
            let set: BTreeSet<&str> = proof.records.iter().map(|r| r.rule.as_str()).collect();
            let mut rules: Vec<String> = set.into_iter().map(str::to_string).collect();
            rules.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
            rules
        }
        _ => Vec::new(),
    };
    let o = document_outcome(store, &mut p, shown)?;
    let d = document(store, problem, &mut p, o, &rules, assumptions, evidence)?;
    replay_equation_document(store, problem, shown, &d, assumptions)?;
    Ok(finish(d))
}

/// `withStoredProblem`: the answer with the problem it answered stored in it, unchanged; when that would take the
/// document over the bounds, the answer is kept without it and says so.
pub fn with_stored_problem(document: Json, problem: Option<&Json>) -> Result<Json, ResultError> {
    let Some(problem) = problem else {
        return Ok(document);
    };
    let mut stored = document.clone();
    if let Json::Object(pairs) = &mut stored
        && let Some((_, Json::Object(primary))) = pairs.iter_mut().find(|(k, _)| k == "primary")
    {
        match primary.iter_mut().find(|(k, _)| k == "problem") {
            Some(slot) => slot.1 = problem.clone(),
            None => primary.push(("problem".to_string(), problem.clone())),
        }
    }
    match check_document(&stored) {
        Ok(()) => Ok(stored),
        Err(f) if f.reason.is_size() => {
            let mut warned = document;
            if let Json::Object(pairs) = &mut warned
                && let Some((_, Json::Array(warnings))) = pairs.iter_mut().find(|(k, _)| k == "warnings")
            {
                warnings.push(Json::str(PROBLEM_NOT_STORED));
            }
            check_document(&warned).map_err(|f| oversized(&warned, &f))?;
            Ok(warned)
        }
        Err(f) => Err(ResultError::Other(format!(
            "The stored problem is invalid: {} at $",
            f.message
        ))),
    }
}

/// Conditions on the problem's own expressions (no algebraic numbers), in the Equation grammar, for display.
pub fn project_conditions(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    conditions: &[Condition],
) -> Result<Vec<Json>, ResultError> {
    let mut p = Projector::new(problem);
    let mut out = Vec::with_capacity(conditions.len());
    for c in conditions {
        out.push(p.condition(store, c)?);
    }
    if !p.binders.is_empty() {
        return Err(ResultError::Other(
            "Displayed conditions carry no algebraic numbers.".to_string(),
        ));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owners_as_typescript_reads_them() {
        assert_eq!(owner_of("EQUATION-CAD1: not yet"), Some(("EQUATION-CAD1", "not yet")));
        assert_eq!(
            owner_of("EQUATION-SEMI-ALGEBRAIC1: a: b"),
            Some(("EQUATION-SEMI-ALGEBRAIC1", "a: b"))
        );
        assert_eq!(owner_of("EQUATION-: x"), None);
        assert_eq!(owner_of("EQUATION-a: x"), None);
        assert_eq!(owner_of("OTHER: x"), None);
        assert_eq!(owner_of("EQUATION-X1:"), None);
    }
}
