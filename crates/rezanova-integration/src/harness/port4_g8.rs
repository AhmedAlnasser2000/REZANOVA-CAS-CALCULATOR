// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G8's vectors (`tests/vectors/port4-g8.jsonl` and `port4-g8r.jsonl`, written by
//! `tools/integration-port/vectors-port4-g8.mjs` from G0's capture, the G8 referee and TypeScript's recorded solves of
//! G0's 47 saved problems): Hermite forms, polynomial scalars, reciprocals, LCM chains, integral models, construction
//! sources, conditions, powers and constant-field certifications, each rebuilt in Rust, encoded in the tool's
//! normalized form and compared with TypeScript's answer (large answers by the FNV-1a 64 digest of their JSON text), or
//! its failure.
//!
//! TypeScript's rational GCD evidence scope is a hidden input of a Hermite form or a certification (it decides the
//! row unit), so both are replayed outside the scope and, when that differs, inside; matching under either is
//! TypeScript's answer to the same full input. Not replayed, by kind: TypeScript's verifiers and its `modelBase`
//! accessor.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_basis::{Attempt, Idealizer, IntegralBasis, Scope, rational_module_hermite};
use crate::alg_conditions::{
    Condition, ConditionKind, ConditionSource, conditions, construction_sources, function_power,
};
use crate::alg_constants::{ConstantField, Descent, certify_constant_field};
use crate::alg_derivative::DerivativeKind;
use crate::alg_factor::Factorization;
use crate::alg_matrix::Matrix;
use crate::alg_model::{
    Denominators, IntegralModel, denominators, integral_model, polynomial_scalar, qx_parts, reciprocal,
};
use crate::alg_order::Order;
use crate::alg_space::ConstantSpace;
use crate::algebraic::{Alg, AlgebraicTower, RationalFunctions};
use crate::contract::json::{self, Value};
use crate::execution::{Code, Ctx, Error, Res};
use crate::field::{RationalField, Ring};
use crate::harness::R;
use crate::harness::port4_g2a::{BOUNDS, array_of, build, function, limits, polynomial, rational, text_of, value};
use crate::linear::{LinearSolution, Outcome};
use crate::nf_proof::FactorRoute;
use crate::poly::Poly;
use crate::poly_module::{ModuleHermite, ModuleOperation, module_hermite};
use crate::rational::Rational;
use crate::tower::Element;

/// The replay's tally.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// The same answer or the same failure.
    pub identical: usize,
    /// TypeScript stopped on a limit; Rust answers.
    pub better: usize,
    /// Both stopped on a limit.
    pub both_stop: usize,
    /// Identical only inside TypeScript's rational GCD evidence scope.
    pub inside_scope: usize,
    /// TypeScript's verifiers and its `modelBase` accessor (not replayed).
    pub verifiers: usize,
    /// Certification levels that passed the independent checks ([`independent_checks`]).
    pub checked: usize,
}

impl Tally {
    /// `identical better both-stop`, the counts `records-digest.txt` pins.
    pub fn summary(&self) -> String {
        format!("{} {} {}", self.identical, self.better, self.both_stop)
    }
}

/// Replays every vector; the tally, or the first disagreement.
pub fn replay_port4_g8(text: &str) -> R<Tally> {
    let mut tally = Tally::default();
    for (number, line) in text.lines().enumerate() {
        let v = json::parse(line, BOUNDS).map_err(|e| format!("vector {}: {e}", number + 1))?;
        one(&v, &mut tally).map_err(|e| format!("vector {} ({}): {e}", number + 1, text_of(&v, "k").unwrap_or("?")))?;
    }
    Ok(tally)
}

/// Replays every vector, collecting each disagreement instead of stopping at the first (diagnosis).
pub fn replay_report(text: &str) -> (Tally, Vec<String>) {
    let mut tally = Tally::default();
    let mut errors = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let result = json::parse(line, BOUNDS)
            .map_err(|e| format!("{e}"))
            .and_then(|v| one(&v, &mut tally).map_err(|e| format!("({}) {e}", text_of(&v, "k").unwrap_or("?"))));
        if let Err(e) = result {
            errors.push(format!("vector {}: {e}", number + 1));
        }
    }
    (tally, errors)
}

/// Rust's normalized answer to one vector, as JSON text (diagnosis: the tool writes TypeScript's beside it).
pub fn answer_text(line: &str, inside: bool) -> R<String> {
    let v = json::parse(line, BOUNDS).map_err(|e| format!("{e}"))?;
    let scope = if inside { Scope::Inside } else { Scope::Outside };
    let op = &mut Ctx::new(limits(&v)?);
    let got = match text_of(&v, "k")? {
        "sources" if base_of(&v)? == "Q" => {
            let decode = |c: &mut Ctx, x: &Value| rational(c, x);
            let t = build(RationalField, v.get("tower").ok_or("no tower")?, &decode)?.ok_or("a later gate's tower")?;
            let h = t.height();
            construction_sources(op, &t, h).and_then(|s| sources(op, &t, &s))
        }
        "sources" => {
            let (_, t) = qx_tower(&v)?;
            let h = t.height();
            construction_sources(op, &t, h).and_then(|s| sources(op, &t, &s))
        }
        "certify" => {
            let (_, t) = qx_tower(&v)?;
            let h = t.height();
            certify_constant_field(op, &t, h, scope).and_then(|r| certification(op, &t, &r))
        }
        other => return Err(format!("no diagnosis for {other}")),
    };
    got.map(|x| text(&x)).map_err(|e| format!("{e}"))
}

/// Replays the vectors of one kind only (benchmarks).
pub fn replay_kind(text: &str, kind: &str) -> R<Tally> {
    let only: String = text
        .lines()
        .filter(|l| l.contains(&format!("\"k\":\"{kind}\"")))
        .map(|l| format!("{l}\n"))
        .collect();
    replay_port4_g8(&only)
}

// ---- The normalized form (the tool's), and its digest. ----

pub(crate) fn obj(fields: Vec<(&str, Value)>) -> Value {
    Value::Object(fields.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

pub(crate) fn int(n: usize) -> Value {
    Value::Int(n as i64)
}

pub(crate) fn ints(xs: &[usize]) -> Value {
    Value::Array(xs.iter().map(|&x| int(x)).collect())
}

pub(crate) fn big(n: &BigInt) -> Value {
    Value::Str(n.to_string())
}

pub(crate) fn q(r: &Rational) -> Value {
    if r.denominator() == &BigInt::from(1u64) {
        Value::Str(r.numerator().to_string())
    } else {
        Value::Str(format!("{}/{}", r.numerator(), r.denominator()))
    }
}

pub(crate) fn qpoly(p: &Poly<Rational>) -> Value {
    Value::Array(p.coefficients().iter().map(q).collect())
}

pub(crate) fn qmat(m: &[Vec<Poly<Rational>>]) -> Value {
    Value::Array(m.iter().map(|r| Value::Array(r.iter().map(qpoly).collect())).collect())
}

/// The base fields' values.
pub(crate) trait Enc: Ring {
    const NAME: &'static str;
    fn base(&self, c: &mut Ctx, e: &Self::E) -> Res<Value>;
}

impl Enc for RationalField {
    const NAME: &'static str = "Q";
    fn base(&self, _: &mut Ctx, e: &Rational) -> Res<Value> {
        Ok(q(e))
    }
}

impl Enc for RationalFunctions {
    const NAME: &'static str = "Qx";
    fn base(&self, c: &mut Ctx, e: &Element) -> Res<Value> {
        let (n, d) = qx_parts(c, self, e)?;
        Ok(obj(alloc::vec![("n", qpoly(&n)), ("d", qpoly(&d))]))
    }
}

pub(crate) fn alg<B: crate::algebraic::AlgebraicBase + Enc>(
    c: &mut Ctx,
    t: &AlgebraicTower<B>,
    h: usize,
    a: &Alg<B::E>,
) -> Res<Value> {
    match a {
        Alg::Base(e) if h == 0 => t.base().base(c, e),
        Alg::Ext(_) if h > 0 => {
            let rep = t.field(h)?.representative(a)?;
            let mut out = Vec::with_capacity(rep.coefficients().len());
            for x in rep.coefficients() {
                out.push(alg(c, t, h - 1, x)?);
            }
            Ok(Value::Array(out))
        }
        _ => crate::execution::fail(Code::DomainMismatch, "algebraic element owner"),
    }
}

pub(crate) fn algs<B: crate::algebraic::AlgebraicBase + Enc>(
    c: &mut Ctx,
    t: &AlgebraicTower<B>,
    h: usize,
    xs: &[Alg<B::E>],
) -> Res<Value> {
    Ok(Value::Array(
        xs.iter().map(|a| alg(c, t, h, a)).collect::<Res<Vec<_>>>()?,
    ))
}

pub(crate) fn tower<B: crate::algebraic::AlgebraicBase + Enc>(c: &mut Ctx, t: &AlgebraicTower<B>) -> Res<Value> {
    let mut levels = Vec::with_capacity(t.height());
    for (i, level) in t.levels().iter().enumerate() {
        let rel = algs(c, t, i, level.relation.coefficients())?;
        levels.push(obj(alloc::vec![
            ("v", Value::Str(level.variable.clone())),
            ("rel", rel)
        ]));
    }
    Ok(obj(alloc::vec![
        ("base", Value::Str(B::NAME.into())),
        ("levels", Value::Array(levels))
    ]))
}

fn qxv(c: &mut Ctx, f: &RationalFunctions, e: &Element) -> Res<Value> {
    f.base(c, e)
}

fn qxm(c: &mut Ctx, f: &RationalFunctions, m: &Matrix<Element>) -> Res<Value> {
    let mut rows = Vec::with_capacity(m.len());
    for r in m {
        rows.push(Value::Array(r.iter().map(|e| qxv(c, f, e)).collect::<Res<Vec<_>>>()?));
    }
    Ok(Value::Array(rows))
}

fn inverse(c: &mut Ctx, f: &RationalFunctions, matrix: &Matrix<Element>, inverse: &Matrix<Element>) -> Res<Value> {
    Ok(obj(alloc::vec![
        ("matrix", qxm(c, f, matrix)?),
        ("inverse", qxm(c, f, inverse)?)
    ]))
}

pub(crate) fn solution<E>(c: &mut Ctx, s: &LinearSolution<E>, enc: &dyn Fn(&mut Ctx, &E) -> Res<Value>) -> Res<Value> {
    let rows = |c: &mut Ctx, m: &[Vec<E>]| -> Res<Value> {
        let mut out = Vec::with_capacity(m.len());
        for r in m {
            out.push(Value::Array(r.iter().map(|e| enc(c, e)).collect::<Res<Vec<_>>>()?));
        }
        Ok(Value::Array(out))
    };
    let mut fields = alloc::vec![
        ("reduced", rows(c, &s.reduced)?),
        ("rank", int(s.pivots.len())),
        ("pivots", ints(&s.pivots)),
    ];
    match &s.outcome {
        Outcome::Consistent { particular, nullspace } => {
            fields.push(("kind", Value::Str("consistent".into())));
            fields.push((
                "particular",
                Value::Array(particular.iter().map(|e| enc(c, e)).collect::<Res<Vec<_>>>()?),
            ));
            fields.push(("nullspace", rows(c, nullspace)?));
        }
        Outcome::Inconsistent { .. } => fields.push(("kind", Value::Str("inconsistent".into()))),
    }
    Ok(obj(fields))
}

pub(crate) fn hermite<E>(c: &mut Ctx, h: &ModuleHermite<E>, enc: &dyn Fn(&mut Ctx, &E) -> Res<Value>) -> Res<Value> {
    let p = |c: &mut Ctx, x: &Poly<E>| -> Res<Value> {
        Ok(Value::Array(
            x.coefficients().iter().map(|e| enc(c, e)).collect::<Res<Vec<_>>>()?,
        ))
    };
    let m = |c: &mut Ctx, rows: &[Vec<Poly<E>>]| -> Res<Value> {
        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            out.push(Value::Array(r.iter().map(|x| p(c, x)).collect::<Res<Vec<_>>>()?));
        }
        Ok(Value::Array(out))
    };
    let mut ops = Vec::with_capacity(h.operations.len());
    for op in &h.operations {
        ops.push(match op {
            ModuleOperation::Swap { target, source } => obj(alloc::vec![
                ("kind", Value::Str("swap".into())),
                ("target", int(*target)),
                ("source", int(*source)),
            ]),
            ModuleOperation::Add { target, source, factor } => obj(alloc::vec![
                ("kind", Value::Str("add".into())),
                ("target", int(*target)),
                ("source", int(*source)),
                ("factor", p(c, factor)?),
            ]),
            ModuleOperation::Scale { target, factor } => obj(alloc::vec![
                ("kind", Value::Str("scale".into())),
                ("target", int(*target)),
                ("factor", enc(c, factor)?),
            ]),
        });
    }
    Ok(obj(alloc::vec![
        ("input", m(c, &h.input)?),
        ("columns", int(h.columns)),
        ("operations", Value::Array(ops)),
        ("reduced", m(c, &h.reduced)?),
        ("transformation", m(c, &h.transformation)?),
        ("pivots", ints(&h.pivots)),
    ]))
}

fn qh(c: &mut Ctx, h: &ModuleHermite<Rational>) -> Res<Value> {
    hermite(c, h, &|_, e| Ok(q(e)))
}

fn dens(d: &Denominators) -> Value {
    let steps = d
        .steps
        .iter()
        .map(|s| {
            obj(alloc::vec![
                (
                    "gcd",
                    obj(alloc::vec![
                        ("gcd", qpoly(&s.gcd.gcd)),
                        ("s", qpoly(&s.gcd.s)),
                        ("t", qpoly(&s.gcd.t))
                    ])
                ),
                ("previousQuotient", qpoly(&s.previous_quotient)),
                ("denominatorQuotient", qpoly(&s.denominator_quotient)),
                ("next", qpoly(&s.next)),
            ])
        })
        .collect();
    obj(alloc::vec![
        ("denominators", Value::Array(d.denominators.iter().map(qpoly).collect())),
        ("steps", Value::Array(steps)),
        ("common", qpoly(&d.common)),
    ])
}

fn model(c: &mut Ctx, m: &IntegralModel) -> Res<Value> {
    let f = m.base();
    Ok(obj(alloc::vec![
        ("infinity", Value::Bool(m.infinity)),
        ("field", tower(c, &m.field)?),
        (
            "transformed",
            Value::Array(m.transformed.iter().map(|e| qxv(c, f, e)).collect::<Res<Vec<_>>>()?)
        ),
        ("denominators", dens(&m.denominators)),
    ]))
}

fn gram(c: &mut Ctx, f: &RationalFunctions, m: &[Vec<Poly<Rational>>]) -> Res<Value> {
    let values = crate::alg_order::base_matrix(c, f, &m.to_vec())?;
    qxm(c, f, &values)
}

fn order(c: &mut Ctx, f: &RationalFunctions, o: &Order) -> Res<Value> {
    let trace_inverse = obj(alloc::vec![
        ("matrix", gram(c, f, &o.trace_matrix)?),
        ("inverse", qxm(c, f, &o.trace_inverse)?)
    ]);
    Ok(obj(alloc::vec![
        ("basis", qxm(c, f, &o.basis)?),
        ("inverse", inverse(c, f, &o.basis, &o.inverse)?),
        (
            "multiplication",
            Value::Array(o.multiplication.iter().map(|m| qmat(m)).collect())
        ),
        ("traces", Value::Array(o.traces.iter().map(qpoly).collect())),
        ("traceMatrix", qmat(&o.trace_matrix)),
        ("traceInverse", trace_inverse),
        ("discriminant", qpoly(&o.discriminant)),
    ]))
}

pub(crate) fn route(r: FactorRoute) -> &'static str {
    match r {
        FactorRoute::Linear => "linear",
        FactorRoute::Base => "base",
        FactorRoute::Algebraic | FactorRoute::Deflated => "algebraic",
    }
}

fn base_poly(c: &mut Ctx, p: &Poly<Alg<Rational>>) -> Res<Value> {
    let t = AlgebraicTower::new(RationalField);
    algs(c, &t, 0, p.coefficients())
}

fn factorization(c: &mut Ctx, f: &Factorization<RationalField>) -> Res<Value> {
    let Alg::Base(unit) = &f.unit else {
        return crate::execution::fail(Code::DomainMismatch, "rational factor owner");
    };
    let mut factors = Vec::with_capacity(f.factors.len());
    for (p, m) in &f.factors {
        factors.push(Value::Array(alloc::vec![base_poly(c, p)?, Value::Str(m.to_string())]));
    }
    Ok(obj(alloc::vec![
        ("kind", Value::Str("factorization".into())),
        ("route", Value::Str(route(f.route).into())),
        ("unit", q(unit)),
        ("factors", Value::Array(factors)),
    ]))
}

fn idealizer(c: &mut Ctx, f: &RationalFunctions, i: &Idealizer) -> Res<Value> {
    let residue = &i.residue;
    let kernel = solution(c, &i.trace_kernel, &|c, a| alg(c, residue, 1, a))?;
    Ok(obj(alloc::vec![
        ("prime", qpoly(&i.prime)),
        ("residue", tower(c, residue)?),
        ("traceKernel", kernel),
        ("radical", qh(c, &i.radical)?),
        ("radicalInverse", inverse(c, f, &i.radical_matrix, &i.radical_inverse)?),
        ("denominators", dens(&i.denominators)),
        ("constraints", qh(c, &i.constraints)?),
        (
            "constraintInverse",
            inverse(c, f, &i.constraint_matrix, &i.constraint_inverse)?
        ),
        ("basis", qxm(c, f, &i.basis)?),
    ]))
}

fn attempt(c: &mut Ctx, f: &RationalFunctions, a: &Attempt) -> Res<Value> {
    Ok(obj(alloc::vec![
        ("idealizer", idealizer(c, f, &a.idealizer)?),
        ("order", order(c, f, &a.order)?),
        ("inclusion", inverse(c, f, &a.inclusion, &a.inclusion_inverse)?),
    ]))
}

fn closure(c: &mut Ctx, m: &IntegralModel, b: &IntegralBasis) -> Res<Value> {
    let f = m.base();
    let mut rounds = Vec::with_capacity(b.rounds.len());
    for r in &b.rounds {
        let attempts = r.attempts.iter().map(|a| attempt(c, f, a)).collect::<Res<Vec<_>>>()?;
        rounds.push(obj(alloc::vec![
            ("factors", factorization(c, &r.factors)?),
            ("attempts", Value::Array(attempts))
        ]));
    }
    Ok(obj(alloc::vec![
        ("initial", order(c, f, &b.initial)?),
        ("rounds", Value::Array(rounds)),
        ("final", order(c, f, &b.maximal)?),
    ]))
}

fn space(c: &mut Ctx, aux: &AlgebraicTower<RationalFunctions>, s: &ConstantSpace) -> Res<Value> {
    let f = aux.base();
    let elimination = solution(c, &s.elimination, &|_, e| Ok(q(e)))?;
    Ok(obj(alloc::vec![
        ("finiteInverse", inverse(c, f, &s.finite_matrix, &s.finite_inverse)?),
        ("transition", inverse(c, f, &s.transition, &s.transition_inverse)?),
        (
            "degrees",
            Value::Array(s.degrees.iter().map(|&d| Value::Int(d)).collect())
        ),
        ("denominators", Value::Array(s.denominators.iter().map(dens).collect())),
        ("elimination", elimination),
        (
            "vectors",
            Value::Array(
                s.vectors
                    .iter()
                    .map(|v| Value::Array(v.iter().map(qpoly).collect()))
                    .collect()
            )
        ),
        ("basis", algs(c, aux, 1, &s.basis)?),
    ]))
}

fn descent(d: &Descent) -> Value {
    let rows = d
        .rows
        .iter()
        .map(|r| {
            let values = r
                .values
                .iter()
                .map(|(n, dd)| obj(alloc::vec![("n", qpoly(n)), ("d", qpoly(dd))]))
                .collect();
            obj(alloc::vec![
                ("values", Value::Array(values)),
                ("denominator", qpoly(&r.denominator)),
                ("quotients", Value::Array(r.quotients.iter().map(qpoly).collect())),
                ("cleared", Value::Array(r.cleared.iter().map(qpoly).collect())),
                ("support", ints(&r.support)),
            ])
        })
        .collect();
    let system = obj(alloc::vec![
        ("columns", int(d.system.columns)),
        (
            "matrix",
            Value::Array(
                d.system
                    .matrix
                    .iter()
                    .map(|r| Value::Array(r.iter().map(q).collect()))
                    .collect()
            )
        ),
        ("rhs", Value::Array(d.system.rhs.iter().map(q).collect())),
    ]);
    obj(alloc::vec![("rows", Value::Array(rows)), ("system", system)])
}

pub(crate) fn condition_list<B: crate::algebraic::AlgebraicBase + Enc>(
    c: &mut Ctx,
    t: &AlgebraicTower<B>,
    h: usize,
    cs: &[Condition<B::E>],
) -> Res<Value> {
    let mut out = Vec::with_capacity(cs.len());
    for x in cs {
        let kind = match x.kind {
            ConditionKind::Denominator => "denominator",
            ConditionKind::Nonzero => "nonzero",
        };
        out.push(obj(alloc::vec![
            ("kind", Value::Str(kind.into())),
            ("path", Value::Str(x.path.clone())),
            ("value", alg(c, t, h, &x.value)?),
        ]));
    }
    Ok(Value::Array(out))
}

pub(crate) fn derivative_kind(k: DerivativeKind) -> &'static str {
    match k {
        DerivativeKind::Base => "base",
        DerivativeKind::Embedded => "embedded",
        DerivativeKind::Algebraic => "algebraic",
    }
}

fn certification(c: &mut Ctx, t: &AlgebraicTower<RationalFunctions>, r: &ConstantField) -> Res<Value> {
    let h = r.height;
    let p = &r.presentation;
    let aux = &p.field;
    let f = aux.base();
    let parent = match &r.parent {
        Some(x) => certification(c, t, x)?,
        None => Value::Null,
    };
    let generator_coordinates = r
        .generator_coordinates
        .iter()
        .map(|g| Ok(Value::Array(g.iter().map(|e| qxv(c, f, e)).collect::<Res<Vec<_>>>()?)))
        .collect::<Res<Vec<_>>>()?;
    let presentation = obj(alloc::vec![
        ("auxiliary", tower(c, aux)?),
        ("combination", Value::Array(p.combination.iter().map(big).collect())),
        ("primitive", alg(c, t, h, &p.primitive)?),
        ("powers", algs(c, t, h, &p.powers)?),
        ("basis", inverse(c, f, &p.matrix, &p.inverse)?),
        ("generatorCoordinates", Value::Array(generator_coordinates)),
    ]);
    let mut derivatives = Vec::with_capacity(r.derivatives.len());
    for d in &r.derivatives {
        derivatives.push(obj(alloc::vec![
            ("kind", Value::Str(derivative_kind(d.kind).into())),
            ("derivative", alg(c, t, h, &d.value)?),
        ]));
    }
    let nf = &r.number_field;
    let rank = solution(c, &r.rank, &|c, e| qxv(c, f, e))?;
    let elimination = solution(c, &r.relation.elimination, &|_, e| Ok(q(e)))?;
    Ok(obj(alloc::vec![
        ("parent", parent),
        ("presentation", presentation),
        ("finite", model(c, &r.finite)?),
        ("infinity", model(c, &r.infinity)?),
        ("finiteClosure", closure(c, &r.finite, &r.finite_closure)?),
        ("infinityClosure", closure(c, &r.infinity, &r.infinity_closure)?),
        ("space", space(c, aux, &r.space)?),
        ("basis", algs(c, t, h, &r.basis)?),
        ("derivatives", Value::Array(derivatives)),
        ("combination", Value::Array(r.combination.iter().map(big).collect())),
        ("primitive", alg(c, t, h, &r.primitive)?),
        ("powers", algs(c, t, h, &r.powers)?),
        ("rank", rank),
        ("coordinates", inverse(c, f, &r.selected, &r.coordinates)?),
        (
            "relation",
            obj(alloc::vec![
                ("descent", descent(&r.relation.descent)),
                ("elimination", elimination)
            ])
        ),
        ("numberField", tower(c, nf)?),
        ("parentCoordinates", algs(c, nf, 1, &r.parent_coordinates)?),
        ("conditions", condition_list(c, t, h, &r.conditions)?),
    ]))
}

/// The JSON text of a value, as JavaScript's `JSON.stringify` writes the tool's objects.
pub fn text(v: &Value) -> String {
    let mut out = String::new();
    write(&mut out, v);
    out
}

fn write(out: &mut String, v: &Value) {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Int(n) => out.push_str(&n.to_string()),
        Value::Str(s) => json::write_str(out, s),
        Value::Array(xs) => {
            out.push('[');
            for (i, x) in xs.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write(out, x);
            }
            out.push(']');
        }
        Value::Object(fields) => {
            out.push('{');
            for (i, (k, x)) in fields.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                json::write_str(out, k);
                out.push(':');
                write(out, x);
            }
            out.push('}');
        }
    }
}

/// FNV-1a 64 of the UTF-8 text, in hexadecimal (the tool's digest).
pub fn fnv(text: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// Whether Rust's normalized answer is TypeScript's (by digest when the tool kept one).
pub(crate) fn same_answer(got: &Value, expected: &Value) -> bool {
    match expected.get("digest").and_then(Value::as_str) {
        Some(d) => fnv(&text(got)) == d,
        None => got == expected,
    }
}

// ---- The replay. ----

pub(crate) enum Got {
    Answer(Value),
    Failure(Error),
}

pub(crate) fn got(r: Res<Value>) -> Got {
    match r {
        Ok(v) => Got::Answer(v),
        Err(e) => Got::Failure(e),
    }
}

/// How Rust's outcome compares with TypeScript's.
pub(crate) enum Verdict {
    /// The same answer or the same failure.
    Same,
    /// TypeScript stopped on a limit; Rust answers.
    Better,
    /// Both stopped on a limit.
    BothStop,
    /// Different.
    Differ,
}

/// The verdict on `g` against TypeScript's outcome `out`; `Err` explains an outright disagreement.
pub(crate) fn judge(g: &Got, out: &Value) -> R<Verdict> {
    let err = out.get("err").and_then(Value::as_array).map(|e| {
        let text = |i: usize| e.get(i).and_then(Value::as_str).unwrap_or("").to_string();
        (text(0), text(1))
    });
    let same = |b: bool| if b { Verdict::Same } else { Verdict::Differ };
    match (g, out.get("ok"), err) {
        (Got::Answer(x), Some(ok), None) => Ok(same(same_answer(x, ok))),
        (Got::Answer(_), None, Some((code, _))) if code == "resource-limit" => Ok(Verdict::Better),
        (Got::Answer(_), _, Some((code, reason))) => {
            Err(format!("Rust answers where TypeScript fails with {code}: {reason}"))
        }
        (
            Got::Failure(Error {
                code: Code::Resource(_),
                ..
            }),
            _,
            Some((code, _)),
        ) if code == "resource-limit" => Ok(Verdict::BothStop),
        (Got::Failure(e), _, Some((code, reason))) => Ok(same(e.code.name() == code && e.reason == reason)),
        (Got::Failure(e), _, _) => Err(format!("Rust fails ({e}) where TypeScript answers")),
        (Got::Answer(_), None, None) => Err(String::from("malformed outcome")),
    }
}

/// Counts a verdict other than `Differ`; whether it was counted.
pub(crate) fn count(verdict: &Verdict, tally: &mut Tally) -> bool {
    match verdict {
        Verdict::Same => tally.identical += 1,
        Verdict::Better => tally.better += 1,
        Verdict::BothStop => tally.both_stop += 1,
        Verdict::Differ => return false,
    }
    true
}

pub(crate) fn settle(g: Got, out: &Value, tally: &mut Tally) -> R<()> {
    if count(&judge(&g, out)?, tally) {
        return Ok(());
    }
    Err(describe(&g))
}

pub(crate) fn describe(g: &Got) -> String {
    match g {
        Got::Answer(v) => {
            let t = text(v);
            format!(
                "Rust's answer differs from TypeScript's (Rust's digest {} of {} bytes)",
                fnv(&t),
                t.len()
            )
        }
        Got::Failure(e) => format!("Rust's failure differs from TypeScript's ({e})"),
    }
}

/// Outside the scope first, then inside.
pub(crate) fn scoped(out: &Value, tally: &mut Tally, run: &mut dyn FnMut(Scope) -> Got) -> R<()> {
    let outside = run(Scope::Outside);
    if count(&judge(&outside, out)?, tally) {
        return Ok(());
    }
    let inside = run(Scope::Inside);
    if count(&judge(&inside, out)?, tally) {
        tally.inside_scope += 1;
        return Ok(());
    }
    Err(format!(
        "{}; inside the scope: {}",
        describe(&outside),
        describe(&inside)
    ))
}

fn base_of(v: &Value) -> R<&str> {
    text_of(v.get("tower").ok_or("no tower")?, "base")
}

fn qx_tower(v: &Value) -> R<(RationalFunctions, AlgebraicTower<RationalFunctions>)> {
    let qx = RationalFunctions::new(&mut super::ctx()).map_err(|e| e.reason)?;
    let t = v.get("tower").ok_or("no tower")?;
    if text_of(t, "base")? != "Qx" {
        return Err(String::from("a tower over Q(x)"));
    }
    let decode = |c: &mut Ctx, v: &Value| function(c, &qx, v);
    let tower = build(qx.clone(), t, &decode)?.ok_or("a tower that needs a later gate")?;
    Ok((qx, tower))
}

fn qx_value(qx: &RationalFunctions, v: &Value) -> R<Element> {
    function(&mut super::ctx(), qx, v).map_err(|e| e.reason)
}

fn qpoly_of(v: &Value) -> R<Poly<Rational>> {
    let c = &mut super::ctx();
    let cs = v
        .as_array()
        .ok_or("polynomial")?
        .iter()
        .map(|x| rational(c, x))
        .collect::<Res<Vec<_>>>()
        .map_err(|e| e.reason)?;
    crate::alg_model::qx_ring()
        .and_then(|r| r.make(c, cs))
        .map_err(|e| e.reason)
}

fn one(v: &Value, tally: &mut Tally) -> R<()> {
    let kind = text_of(v, "k")?;
    if kind == "verifier" || kind == "accessor" {
        tally.verifiers += 1;
        return Ok(());
    }
    let out = v.get("out").ok_or("no out")?;
    let op = &mut Ctx::new(limits(v)?);
    match kind {
        "hermite" => hermite_kind(v, out, tally),
        "scalar" => {
            let qx = RationalFunctions::new(&mut super::ctx()).map_err(|e| e.reason)?;
            let x = qx_value(&qx, v.get("v").ok_or("no v")?)?;
            settle(got(polynomial_scalar(op, &qx, &x).map(|p| qpoly(&p))), out, tally)
        }
        "reciprocal" => {
            let qx = RationalFunctions::new(&mut super::ctx()).map_err(|e| e.reason)?;
            let x = qx_value(&qx, v.get("v").ok_or("no v")?)?;
            settle(got(reciprocal(op, &qx, &x).and_then(|r| qxv(op, &qx, &r))), out, tally)
        }
        "denominators" => {
            let input = array_of(v, "input")?.iter().map(qpoly_of).collect::<R<Vec<_>>>()?;
            settle(got(denominators(op, &input).map(|d| dens(&d))), out, tally)
        }
        "model" => {
            let (_, t) = qx_tower(v)?;
            let infinity = matches!(v.get("infinity"), Some(Value::Bool(true)));
            settle(
                got(integral_model(op, &t, infinity).and_then(|m| model(op, &m))),
                out,
                tally,
            )
        }
        "sources" if base_of(v)? == "Q" => {
            let decode = |c: &mut Ctx, x: &Value| rational(c, x);
            let t = build(RationalField, v.get("tower").ok_or("no tower")?, &decode)?.ok_or("a later gate's tower")?;
            let h = t.height();
            settle(
                got(construction_sources(op, &t, h).and_then(|s| sources(op, &t, &s))),
                out,
                tally,
            )
        }
        "sources" => {
            let (_, t) = qx_tower(v)?;
            let h = t.height();
            settle(
                got(construction_sources(op, &t, h).and_then(|s| sources(op, &t, &s))),
                out,
                tally,
            )
        }
        "conditions" => {
            let (qx, t) = qx_tower(v)?;
            let h = t.height();
            let list = decode_sources(&qx, &t, array_of(v, "sources")?)?;
            settle(
                got(conditions(op, &t, h, &list).and_then(|cs| condition_list(op, &t, h, &cs))),
                out,
                tally,
            )
        }
        "power" => {
            let (qx, t) = qx_tower(v)?;
            let h = t.height();
            let decode = |c: &mut Ctx, x: &Value| function(c, &qx, x);
            let x = value(&mut super::ctx(), &t, h, v.get("v").ok_or("no v")?, &decode).map_err(|e| e.reason)?;
            let e = crate::integer::iparse(&mut super::ctx(), text_of(v, "e")?).map_err(|e| e.reason)?;
            let k = t.field(h).map_err(|e| e.reason)?;
            settle(
                got(function_power(op, &k, &x, &e).and_then(|r| alg(op, &t, h, &r))),
                out,
                tally,
            )
        }
        "certify" => {
            let (_, t) = qx_tower(v)?;
            let h = t.height();
            let lim = limits(v)?;
            let mut levels = 0;
            let result = scoped(out, tally, &mut |scope| {
                let op = &mut Ctx::new(lim);
                let r = certify_constant_field(op, &t, h, scope);
                if let Ok(r) = &r {
                    match independent_checks(r) {
                        Ok(n) => levels = n,
                        Err(reason) => {
                            return Got::Failure(Error {
                                code: Code::VerificationFailed,
                                reason: format!("independent check: {reason}"),
                            });
                        }
                    }
                }
                got(r.and_then(|r| certification(op, &t, &r)))
            });
            tally.checked += levels;
            result
        }
        other => Err(format!("unknown kind {other}")),
    }
}

// ---- Independent checks (test-time; not in the answer path). ----

fn valuation(p: &Poly<Rational>) -> usize {
    p.coefficients().iter().take_while(|c| c.is_zero()).count()
}

fn monic_of(c: &mut Ctx, p: &[Rational]) -> R<Poly<Rational>> {
    let r = crate::alg_model::qx_ring().map_err(|e| e.reason)?;
    let p = r.make(c, p.to_vec()).map_err(|e| e.reason)?;
    crate::poly::monic(c, &r, &p).map_err(|e| e.reason)
}

/// Both charts' maximal discriminants agree at every prime other than x and u (the infinity chart is a full Round 2
/// over Q[u], whose local rings at p*(u) ≠ u are those of the finite chart at p).
fn cross_chart(c: &mut Ctx, finite: &Poly<Rational>, infinity: &Poly<Rational>) -> R<()> {
    let f = &finite.coefficients()[valuation(finite)..];
    let mut reversed: Vec<Rational> = f.to_vec();
    reversed.reverse();
    let i = &infinity.coefficients()[valuation(infinity)..];
    if monic_of(c, &reversed)? != monic_of(c, i)? {
        return Err(String::from("the charts' discriminants differ away from x and u"));
    }
    Ok(())
}

/// The genus 1 + (D_fin + v_u(D_∞) − 2n)/(2k) is a non-negative integer (Trager 1984, ch. 2 §4, over K°).
fn genus(finite: &Poly<Rational>, infinity: &Poly<Rational>, n: usize, k: usize) -> R<usize> {
    let d = finite.degree() as i64 + valuation(infinity) as i64 - 2 * n as i64;
    let k2 = 2 * k as i64;
    if d % k2 != 0 || 1 + d / k2 < 0 {
        return Err(format!("no genus: D − 2n = {d}, 2k = {k2}"));
    }
    Ok((1 + d / k2) as usize)
}

/// k divides n, deg_x of the finite model's relation, and the degree of every factor over Q of a square-free
/// specialization of it (Trager 1984, ch. 3, pp. 36–37).
fn trager_divisibility(c: &mut Ctx, m: &IntegralModel, k: usize) -> R<()> {
    let f = m.base();
    let r = crate::alg_model::qx_ring().map_err(|e| e.reason)?;
    let coefficients = m.modulus().map_err(|e| e.reason)?;
    let polys = coefficients
        .iter()
        .map(|e| polynomial_scalar(c, f, e))
        .collect::<Res<Vec<_>>>()
        .map_err(|e| e.reason)?;
    let n = polys.len() - 1;
    let dx = polys.iter().map(|p| p.degree().max(0) as usize).max().unwrap_or(0);
    if !n.is_multiple_of(k) || !dx.is_multiple_of(k) {
        return Err(format!("k = {k} divides neither n = {n} nor deg_x = {dx}"));
    }
    for step in 0i64..64 {
        let x0 = Rational::integer(BigInt::from(if step % 2 == 0 { step / 2 } else { -(step + 1) / 2 }));
        let values = polys
            .iter()
            .map(|p| r.evaluate(c, p, &x0))
            .collect::<Res<Vec<_>>>()
            .map_err(|e| e.reason)?;
        let tower = AlgebraicTower::new(RationalField);
        let ring = tower.ring(0, "x").map_err(|e| e.reason)?;
        let spec = ring
            .make(c, values.into_iter().map(Alg::Base).collect())
            .map_err(|e| e.reason)?;
        let Some(fact) = crate::alg_factor::factor(c, &tower, 0, &spec).map_err(|e| e.reason)? else {
            continue;
        };
        if fact.factors.iter().any(|(_, mult)| *mult > 1) {
            continue;
        }
        if fact
            .factors
            .iter()
            .any(|(p, _)| !(p.degree() as usize).is_multiple_of(k))
        {
            return Err(format!(
                "a factor of the specialization at {step} has degree prime to k = {k}"
            ));
        }
        return Ok(());
    }
    Err(String::from("no square-free specialization"))
}

/// A prime that did not enlarge in a round and does not divide that round's index does not enlarge in the next
/// (p-maximality survives an enlargement of index prime to p); every idealizer's denominator is 1 or p.
fn round_checks(c: &mut Ctx, b: &IntegralBasis) -> R<()> {
    let r = crate::alg_model::qx_ring().map_err(|e| e.reason)?;
    for (k, round) in b.rounds.iter().enumerate() {
        for a in &round.attempts {
            let d = &a.idealizer.denominators.common;
            if d.degree() != 0 && *d != a.idealizer.prime {
                return Err(String::from("an idealizer denominator other than 1 or p"));
            }
        }
        let Some(next) = b.rounds.get(k + 1) else { continue };
        let Some(last) = round.attempts.last() else { continue };
        if last.index.degree() == 0 {
            continue;
        }
        for a in &round.attempts[..round.attempts.len() - 1] {
            let p = &a.idealizer.prime;
            if crate::poly::divide(c, &r, &last.index, p)
                .map_err(|e| e.reason)?
                .remainder
                .is_zero()
            {
                continue;
            }
            if next
                .attempts
                .iter()
                .any(|x| x.idealizer.prime == *p && x.index.degree() > 0)
            {
                return Err(String::from("a p-maximal order enlarged at p"));
            }
        }
    }
    Ok(())
}

/// The independent checks on every level certified from scratch; the number of levels checked.
pub(crate) fn independent_checks(proof: &ConstantField) -> R<usize> {
    let c = &mut super::ctx();
    let mut levels = 0;
    let mut current = Some(proof);
    while let Some(p) = current {
        if !p.transported {
            let finite = &p.finite_closure.maximal.discriminant;
            let infinity = &p.infinity_closure.maximal.discriminant;
            cross_chart(c, finite, infinity)?;
            let n = p.presentation.field.top().degree().map_err(|e| e.reason)?;
            let k = p.number_field.top().degree().map_err(|e| e.reason)?;
            genus(finite, infinity, n, k)?;
            trager_divisibility(c, &p.finite, k)?;
            round_checks(c, &p.finite_closure)?;
            round_checks(c, &p.infinity_closure)?;
            levels += 1;
        }
        current = p.parent.as_deref();
    }
    Ok(levels)
}

fn sources<B: crate::algebraic::AlgebraicBase + Enc>(
    c: &mut Ctx,
    t: &AlgebraicTower<B>,
    s: &[ConditionSource<B::E>],
) -> Res<Value> {
    let mut out = Vec::with_capacity(s.len());
    for x in s {
        out.push(obj(alloc::vec![
            ("level", int(x.level)),
            ("value", alg(c, t, x.level, &x.value)?),
            ("path", Value::Str(x.path.clone())),
            ("nonzero", Value::Bool(x.nonzero)),
        ]));
    }
    Ok(Value::Array(out))
}

fn decode_sources(
    qx: &RationalFunctions,
    t: &AlgebraicTower<RationalFunctions>,
    s: &[Value],
) -> R<Vec<ConditionSource<Element>>> {
    let decode = |c: &mut Ctx, x: &Value| function(c, qx, x);
    let mut out = Vec::with_capacity(s.len());
    for x in s {
        let level = x
            .get("level")
            .and_then(Value::as_int)
            .and_then(|n| usize::try_from(n).ok())
            .ok_or("source level")?;
        let value = value(
            &mut super::ctx(),
            t,
            level,
            x.get("value").ok_or("source value")?,
            &decode,
        )
        .map_err(|e| e.reason)?;
        out.push(ConditionSource {
            level,
            value,
            path: text_of(x, "path")?.into(),
            nonzero: matches!(x.get("nonzero"), Some(Value::Bool(true))),
        });
    }
    Ok(out)
}

fn hermite_kind(v: &Value, out: &Value, tally: &mut Tally) -> R<()> {
    let t = v.get("tower").ok_or("no tower")?;
    let columns = v
        .get("columns")
        .and_then(Value::as_int)
        .and_then(|n| usize::try_from(n).ok())
        .ok_or("columns")?;
    let lim = limits(v)?;
    match text_of(t, "base")? {
        "Q" => {
            let decode = |c: &mut Ctx, x: &Value| rational(c, x);
            let tower = build(RationalField, t, &decode)?.ok_or("a tower that needs a later gate")?;
            match tower.height() {
                0 => {
                    let mut input = Vec::new();
                    for r in array_of(v, "input")? {
                        input.push(r.as_array().ok_or("row")?.iter().map(qpoly_of).collect::<R<Vec<_>>>()?);
                    }
                    scoped(out, tally, &mut |scope| {
                        let op = &mut Ctx::new(lim);
                        got(rational_module_hermite(op, &input, columns, scope).and_then(|h| qh(op, &h)))
                    })
                }
                1 => {
                    let k = tower.top();
                    let c = &mut super::ctx();
                    let mut input = Vec::new();
                    for r in array_of(v, "input")? {
                        let row = r.as_array().ok_or("row")?;
                        let mut polys = Vec::with_capacity(row.len());
                        for p in row {
                            polys.push(polynomial(c, &tower, 1, p, &decode).map_err(|e| e.reason)?);
                        }
                        input.push(polys);
                    }
                    let ring = tower.ring(1, "x").map_err(|e| e.reason)?;
                    scoped(out, tally, &mut |scope| {
                        let op = &mut Ctx::new(lim);
                        let mut unit =
                            |c: &mut Ctx, row: &[Poly<Alg<Rational>>]| crate::nf_reduce::row_unit(c, &k, row).map(Some);
                        let row_unit: Option<crate::poly_module::RowUnit<'_, Alg<Rational>>> = match scope {
                            Scope::Inside => Some(&mut unit),
                            Scope::Outside => None,
                        };
                        let r = module_hermite(op, &ring, &input, columns, row_unit);
                        got(r.and_then(|h| hermite(op, &h, &|c, a| alg(c, &tower, 1, a))))
                    })
                }
                h => Err(format!("a Hermite form over a number field of height {h}")),
            }
        }
        other => Err(format!("a Hermite form over {other}")),
    }
}
