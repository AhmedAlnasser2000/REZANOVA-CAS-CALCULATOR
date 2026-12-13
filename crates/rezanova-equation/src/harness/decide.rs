// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The polynomial decision's vectors (W0C-1 PORT2a, `docs/architecture/equation/w0c1-port-spec.md` §11): a corpus run's
//! rows read as `lowerEquation` reads them, decided by `decide_polynomial_problem` with the app's default limits, then
//! verified; the outcome is written in full as `tools/equation-port/decisions.ts` writes it.

use rezanova_bigint::BigInt;
use rezanova_contract::json::Json;

use crate::core::algebra::rational::Rational;
use crate::core::algebraic::root_of::{ComplexRoot, RealRoot, RootOf};
use crate::core::decision::solve::decide_polynomial_problem;
use crate::core::decision::verify::verify_outcome;
use crate::core::execution::{Ctx, Refinement, Stop};
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::mathjson::{read_relations, write_expression, write_relation};
use crate::core::representation::relation::{Condition, Domain, ProblemInput, RelationProblem, relation_problem};
use crate::core::representation::solution_set::{Endpoint, EquationOutcome, Interval, PointValue, SolutionSet};
use crate::core::representation::transform::ProofLog;

use super::{Out, eq, int_of, rat_of, root};

/// The app's default limits (`DEFAULT_EQUATION_LIMITS`).
const WORK: u64 = 20_000_000_000;
const ALLOCATION: u64 = 1_000_000_000_000;

/// A context with the app's default limits and the given refinement.
pub(super) fn context(refinement: Refinement) -> Ctx {
    let mut ctx = Ctx::new(WORK, ALLOCATION);
    ctx.set_refinement(refinement);
    ctx
}

type W = Result<Json, String>;

fn r(v: &Rational) -> Json {
    Json::str(format!("{}/{}", v.num, v.den))
}

fn mathjson(store: &mut ExpressionStore, id: crate::core::representation::expression::ExprId) -> W {
    write_expression(store, id).map_err(eq)
}

fn value(store: &mut ExpressionStore, v: &PointValue) -> W {
    Ok(match v {
        PointValue::Rational(q) => Json::object(vec![("kind", Json::str("rational")), ("value", r(q))]),
        PointValue::Algebraic { root: x, form } => {
            let mut fields = vec![("kind", Json::str("algebraic")), ("root", root(x))];
            if let Some(f) = form {
                fields.push(("form", mathjson(store, *f)?));
            }
            Json::object(fields)
        }
        PointValue::Expression(id) => {
            Json::object(vec![("kind", Json::str("expression")), ("expr", mathjson(store, *id)?)])
        }
        PointValue::Root(x) => {
            let mut fields = vec![
                ("kind", Json::str("root")),
                ("poly", mathjson(store, x.poly)?),
                ("variable", Json::str(x.variable.clone())),
                ("index", Json::int(x.index as i64)),
            ];
            if let Some(lo) = &x.lo {
                fields.push(("lo", r(lo)));
            }
            if let Some(hi) = &x.hi {
                fields.push(("hi", r(hi)));
            }
            Json::object(fields)
        }
    })
}

fn end(store: &mut ExpressionStore, e: &Endpoint) -> W {
    match e {
        Endpoint::Infinity(sign) => Ok(Json::object(vec![
            ("kind", Json::str("infinity")),
            ("sign", Json::int(i64::from(*sign))),
        ])),
        Endpoint::Value(v) => value(store, v),
    }
}

fn interval(store: &mut ExpressionStore, i: &Interval) -> W {
    Ok(Json::object(vec![
        ("lo", end(store, &i.lo)?),
        ("hi", end(store, &i.hi)?),
        ("loClosed", Json::Bool(i.lo_closed)),
        ("hiClosed", Json::Bool(i.hi_closed)),
    ]))
}

fn points(store: &mut ExpressionStore, list: &[Vec<PointValue>]) -> W {
    let mut out = Vec::with_capacity(list.len());
    for p in list {
        let mut values = Vec::with_capacity(p.len());
        for v in p {
            values.push(value(store, v)?);
        }
        out.push(Json::Array(values));
    }
    Ok(Json::Array(out))
}

fn names(list: &[String]) -> Json {
    Json::Array(list.iter().map(|v| Json::str(v.clone())).collect())
}

fn set(store: &mut ExpressionStore, s: &SolutionSet) -> W {
    let kind = Json::str(s.kind());
    Ok(match s {
        SolutionSet::Finite { variables, points: p } => Json::object(vec![
            ("kind", kind),
            ("variables", names(variables)),
            ("points", points(store, p)?),
        ]),
        SolutionSet::Cofinite { variables, except } => Json::object(vec![
            ("kind", kind),
            ("variables", names(variables)),
            ("except", points(store, except)?),
        ]),
        SolutionSet::Intervals { variables, intervals } => {
            let mut list = Vec::with_capacity(intervals.len());
            for i in intervals {
                list.push(interval(store, i)?);
            }
            Json::object(vec![
                ("kind", kind),
                ("variables", names(variables)),
                ("intervals", Json::Array(list)),
            ])
        }
        SolutionSet::Union(sets) => {
            let mut list = Vec::with_capacity(sets.len());
            for x in sets {
                list.push(set(store, x)?);
            }
            Json::object(vec![("kind", kind), ("sets", Json::Array(list))])
        }
        _ => Json::object(vec![("kind", kind)]),
    })
}

fn condition(store: &mut ExpressionStore, c: &Condition) -> W {
    let mut fields = vec![("kind", Json::str(c.kind.name())), ("expr", mathjson(store, c.expr)?)];
    if let Some(o) = c.other {
        fields.push(("other", mathjson(store, o)?));
    }
    Ok(Json::object(fields))
}

fn conditions(store: &mut ExpressionStore, list: &[Condition]) -> W {
    let mut out = Vec::with_capacity(list.len());
    for c in list {
        out.push(condition(store, c)?);
    }
    Ok(Json::Array(out))
}

fn problem(store: &mut ExpressionStore, p: &RelationProblem) -> W {
    let mut relations = Vec::with_capacity(p.relations.len());
    for x in &p.relations {
        relations.push(write_relation(store, x).map_err(eq)?);
    }
    Ok(Json::object(vec![
        ("domain", Json::str(p.domain.name())),
        ("targets", names(&p.targets)),
        ("parameters", names(&p.parameters)),
        ("relations", Json::Array(relations)),
        ("conditions", conditions(store, &p.conditions)?),
        ("hash", Json::str(p.hash.clone())),
    ]))
}

fn bigs(list: &[BigInt]) -> Json {
    Json::Array(list.iter().map(|v| Json::str(v.to_string())).collect())
}

fn proof(store: &mut ExpressionStore, log: &ProofLog) -> W {
    let mut records = Vec::with_capacity(log.records.len());
    for rec in &log.records {
        let mut to = Vec::with_capacity(rec.to.len());
        for t in &rec.to {
            to.push(Json::object(vec![
                ("state", Json::str(t.state.clone())),
                ("added", conditions(store, &t.added)?),
                ("removed", conditions(store, &t.removed)?),
            ]));
        }
        records.push(Json::object(vec![
            ("rule", Json::str(rec.rule.clone())),
            ("from", Json::str(rec.from.clone())),
            ("to", Json::Array(to)),
            ("kind", Json::str(rec.kind.name())),
            ("progress", Json::str(rec.progress.name())),
            (
                "measure",
                Json::object(vec![
                    ("name", Json::str(rec.measure.name.clone())),
                    ("before", bigs(&rec.measure.before)),
                    ("after", bigs(&rec.measure.after)),
                ]),
            ),
            (
                "obligations",
                Json::Array(rec.obligations.iter().map(|o| Json::str(o.name())).collect()),
            ),
        ]));
    }
    let mut states = Vec::with_capacity(log.states.len());
    for (hash, p) in log.states.iter() {
        states.push(Json::Array(vec![Json::str(hash.clone()), problem(store, p)?]));
    }
    Ok(Json::object(vec![
        ("root", Json::str(log.root.clone())),
        ("records", Json::Array(records)),
        ("states", Json::Array(states)),
    ]))
}

fn outcome(store: &mut ExpressionStore, o: &EquationOutcome) -> W {
    let kind = Json::str(o.kind());
    Ok(match o {
        EquationOutcome::Solved { set: s, proof: p } => Json::object(vec![
            ("kind", kind),
            ("set", set(store, s)?),
            ("proof", proof(store, p)?),
        ]),
        EquationOutcome::Empty { proof: p } => Json::object(vec![("kind", kind), ("proof", proof(store, p)?)]),
        EquationOutcome::Resource(stop) => Json::object(vec![
            ("kind", kind),
            (
                "stop",
                Json::str(if *stop == Stop::Work { "work" } else { "allocation" }),
            ),
        ]),
        EquationOutcome::Undecided(reason)
        | EquationOutcome::IncompleteImplementation(reason)
        | EquationOutcome::Unsupported(reason) => {
            Json::object(vec![("kind", kind), ("reason", Json::str(reason.clone()))])
        }
    })
}

/// One run (`{ rows, targets, domain }`): decided, then verified, in `ctx`.
pub(super) fn decision(ctx: Ctx, input: &Json) -> (Out, Ctx) {
    let mut store = ExpressionStore::new(ctx);
    let out = run(&mut store, input);
    (out, store.ctx)
}

fn run(store: &mut ExpressionStore, input: &Json) -> Out {
    let rows = input.get("rows").and_then(Json::as_array).ok_or("rows")?;
    let targets: Vec<String> = input
        .get("targets")
        .and_then(Json::as_array)
        .ok_or("targets")?
        .iter()
        .map(|t| t.as_str().map(String::from).ok_or("a target"))
        .collect::<Result<_, _>>()?;
    let domain = match input.get("domain").and_then(Json::as_str) {
        Some("real") => Domain::Real,
        Some("complex") => Domain::Complex,
        _ => return Err("domain".into()),
    };
    for row in rows {
        let size = row.to_text().encode_utf16().count() as u64;
        store.ctx.allocate(size).map_err(eq)?;
        store.ctx.tick(size).map_err(eq)?;
    }
    let mut relations = Vec::new();
    for row in rows {
        match read_relations(store, row).map_err(eq)? {
            Ok(list) => relations.extend(list),
            Err(failure) => return Err(format!("a row is not read: {failure:?}")),
        }
    }
    let p = relation_problem(store, ProblemInput::new(domain, relations, targets)).map_err(eq)?;
    let o = decide_polynomial_problem(store, &p).map_err(eq)?;
    let written = outcome(store, &o)?;
    let verified = match verify_outcome(store, &p, &o) {
        Ok(()) => "ok".to_string(),
        Err(e) => eq(e),
    };
    Ok(Json::object(vec![
        ("outcome", written),
        ("verified", Json::str(verified)),
    ]))
}

/// A root written as PORT1's vectors write it, read back.
fn root_of(ctx: &mut Ctx, v: &Json) -> Result<RootOf, String> {
    let poly: Vec<BigInt> = v
        .get("poly")
        .and_then(Json::as_array)
        .ok_or("poly")?
        .iter()
        .map(int_of)
        .collect::<Result<_, _>>()?;
    let field = |ctx: &mut Ctx, k: &str| rat_of(ctx, v.get(k).ok_or_else(|| format!("a root's {k}"))?);
    Ok(match v.get("kind").and_then(Json::as_str) {
        Some("real") => RootOf::Real(RealRoot {
            id: ctx.root_id(),
            poly,
            lo: field(ctx, "lo")?,
            hi: field(ctx, "hi")?,
        }),
        Some("complex") => RootOf::Complex(ComplexRoot {
            poly,
            re: field(ctx, "re")?,
            im: field(ctx, "im")?,
            radius: field(ctx, "radius")?,
        }),
        _ => return Err("a root's kind".into()),
    })
}

fn is_root(v: &Json) -> bool {
    matches!(v.get("kind").and_then(Json::as_str), Some("real" | "complex")) && v.get("poly").is_some()
}

/// Walks two written outcomes together: equal everywhere except inside roots, whose pairs are collected.
fn pair_roots(a: &Json, b: &Json, pairs: &mut Vec<(Json, Json)>) -> bool {
    match (a, b) {
        (Json::Object(x), Json::Object(y)) if is_root(a) && is_root(b) => {
            pairs.push((a.clone(), b.clone()));
            x.iter().find(|(k, _)| k == "poly") == y.iter().find(|(k, _)| k == "poly")
        }
        (Json::Object(x), Json::Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .zip(y)
                    .all(|((k, u), (l, w))| k == l && pair_roots(u, w, pairs))
        }
        (Json::Array(x), Json::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(u, w)| pair_roots(u, w, pairs)),
        _ => a == b,
    }
}

/// The product mode's check: the same outcome, with every root the same algebraic number (its isolating region may
/// differ, as quadratic refinement narrows it differently).
pub(super) fn same_by_meaning(expected: &Json, got: &Json) -> Result<bool, String> {
    let mut pairs = Vec::new();
    if !pair_roots(expected, got, &mut pairs) {
        return Ok(false);
    }
    let mut store = ExpressionStore::new(Ctx::unbounded());
    for (a, b) in pairs {
        let x = root_of(&mut store.ctx, &a)?;
        let y = root_of(&mut store.ctx, &b)?;
        if !store.roots.same(&mut store.ctx, &x, &y).map_err(eq)? {
            return Ok(false);
        }
    }
    Ok(true)
}
