// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G9's vectors (`tests/vectors/port4-g9.jsonl` and `port4-g9r.jsonl`, written by
//! `tools/integration-port/vectors-port4-g9.mjs` from G0's capture, the G9 referee and TypeScript's recorded solves of
//! G0's 47 saved problems): lattices over C\[x\], ideals, Riemann–Roch spaces, residue algebras, coefficient systems,
//! models, curves, base changes and constant quotients, each rebuilt in Rust, encoded in the tool's normalized form and
//! compared with TypeScript's answer (curves and base changes by the FNV-1a 64 digest of their JSON text), or its
//! failure.
//!
//! A curve is certified once per tower and scope (G8's constant field, then [`certify_curve`]) and reused across
//! vectors. TypeScript's rational GCD evidence scope is a hidden input (it decides the Hermite row unit), so every
//! vector whose answer holds a Hermite form is replayed outside the scope and, when that differs, inside (G8's rule).
//! The adopted checks run on the way: ideal products' and inverses' norms multiply (monic determinants), and every
//! certified curve's discriminants agree with G8's by transitivity (the norm from C\[x\] to Q\[x\], monic).

pub(crate) mod codec;

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::alg_base_change::{BaseChange, base_change};
use crate::alg_basis::Scope;
use crate::alg_constants::{ConstantField, certify_constant_field};
use crate::alg_curve::{AlgebraicCurve, CurveRules, CurveSetting, certify_curve};
use crate::alg_hess::solve_hess;
use crate::alg_ideal::{self, CurveIdeal, Orders};
use crate::alg_lattice;
use crate::alg_matrix::{Matrix, invert_determinant};
use crate::alg_models;
use crate::alg_quotient::{QuotientParts, constant_quotient, convert_value, map_value, weight};
use crate::alg_residue::{self, residue_algebra_of};
use crate::algebraic::{Alg, AlgebraicTower, RationalFunctions};
use crate::contract::json::{self, Value};
use crate::execution::{Code, Ctx, Error, Res, fail};
use crate::field::{IntegralDomain, RationalField, Ring};
use crate::harness::R;
use crate::harness::port4_g2a::{BOUNDS, limits, text_of};
use crate::harness::port4_g8::{Tally, condition_list, got, scoped, settle, text};
use crate::nf_relative::relative_field;
use crate::poly::{Poly, PolyRing};
use crate::rational_function::FractionField;
use codec::*;

/// A certified curve, owned (its setting borrows it).
pub(crate) struct Certified {
    tower: AlgebraicTower<RationalFunctions>,
    constants: ConstantField,
    curve: AlgebraicCurve,
}

impl Certified {
    fn setting(&self, scope: Scope) -> Res<CurveSetting<'_>> {
        CurveSetting::new(&self.tower, &self.constants, scope)
    }

    fn orders(&self) -> Orders<'_> {
        Orders {
            finite: &self.curve.finite,
            infinity: &self.curve.infinity,
        }
    }
}

/// Certified curves and base changes by tower text and scope, and the transitivity checks their certifications passed.
#[derive(Default)]
pub(crate) struct Cache {
    curves: BTreeMap<(String, bool), Box<Certified>>,
    changes: BTreeMap<(String, bool), Box<BaseChange>>,
    pub(crate) checked: usize,
}

fn certify(tower_value: &Value, scope: Scope) -> Res<Certified> {
    let tower = qx_tower(tower_value).map_err(|e| Error {
        code: Code::InvalidInput,
        reason: e,
    })?;
    let c = &mut Ctx::new(crate::execution::Limits {
        work: 20_000_000_000,
        allocation: 1_000_000_000_000,
    });
    let h = tower.height();
    let constants = certify_constant_field(c, &tower, h, scope)?;
    let curve = {
        let s = CurveSetting::new(&tower, &constants, scope)?;
        certify_curve(c, &s)?
    };
    Ok(Certified {
        tower,
        constants,
        curve,
    })
}

impl Cache {
    fn curve(&mut self, tower_value: &Value, scope: Scope) -> Res<&Certified> {
        let key = (text(tower_value), scope == Scope::Inside);
        if !self.curves.contains_key(&key) {
            let certified = certify(tower_value, scope)?;
            self.checked += transitivity(&certified).map_err(|reason| Error {
                code: Code::VerificationFailed,
                reason,
            })?;
            self.curves.insert(key.clone(), Box::new(certified));
        }
        self.curves.get(&key).map(|b| &**b).ok_or_else(|| Error {
            code: Code::InvalidInput,
            reason: "curve cache".into(),
        })
    }
}

/// The image of C's generator under a recorded embedding: the identity's is C′'s generator; an extension's is the
/// image of α¹, or of the root of a degree-one relation.
pub(crate) fn image(
    c: &mut Ctx,
    source: &CurveSetting<'_>,
    target: &AlgebraicTower<RationalField>,
    e: &Value,
) -> Res<Alg<crate::rational::Rational>> {
    let k = target.top();
    match e.get("kind").and_then(Value::as_str) {
        Some("identity") => k.generator(c),
        _ => {
            let basis = e.get("basis").and_then(Value::as_array).ok_or_else(|| Error {
                code: Code::InvalidInput,
                reason: "embedding basis".into(),
            })?;
            if let Some(b) = basis.get(1) {
                return number(c, &k, b);
            }
            let m = source.c.modulus()?;
            let Some(Alg::Base(q)) = m.coefficient(0).cloned() else {
                return k.rational(c, &crate::rational::Rational::zero());
            };
            let minus = crate::field::RationalField.neg(c, &q)?;
            k.rational(c, &minus)
        }
    }
}

pub(crate) fn changed<'c>(cache: &'c mut Cache, spec: &Value, scope: Scope) -> Res<(&'c Certified, &'c BaseChange)> {
    let key = (text(spec), scope == Scope::Inside);
    let tower = spec.get("tower").ok_or_else(|| Error {
        code: Code::InvalidInput,
        reason: "no tower".into(),
    })?;
    if !cache.changes.contains_key(&key) {
        let constants = q_tower(spec.get("constants").unwrap_or(&Value::Null)).map_err(|e| Error {
            code: Code::InvalidInput,
            reason: e,
        })?;
        let source = cache.curve(tower, scope)?;
        let c = &mut Ctx::new(crate::execution::Limits {
            work: 20_000_000_000,
            allocation: 1_000_000_000_000,
        });
        let s = source.setting(scope)?;
        let img = image(c, &s, &constants, spec.get("embedding").unwrap_or(&Value::Null))?;
        let change = base_change(c, &s, &source.curve, &constants, &img)?;
        cache.changes.insert(key.clone(), Box::new(change));
    }
    let source = cache.curves.get(&(text(tower), scope == Scope::Inside)).map(|b| &**b);
    let change = cache.changes.get(&key).map(|b| &**b);
    match (source, change) {
        (Some(s), Some(ch)) => Ok((s, ch)),
        _ => fail(Code::InvalidInput, "change cache"),
    }
}

/// Replays every vector; the tally, or the first disagreement.
pub fn replay_port4_g9(text: &str) -> R<Tally> {
    let mut tally = Tally::default();
    let mut cache = Cache::default();
    for (number, line) in text.lines().enumerate() {
        let v = json::parse(line, BOUNDS).map_err(|e| format!("vector {}: {e}", number + 1))?;
        one(&v, &mut tally, &mut cache)
            .map_err(|e| format!("vector {} ({}): {e}", number + 1, text_of(&v, "k").unwrap_or("?")))?;
    }
    Ok(tally)
}

/// Replays every vector, collecting each disagreement instead of stopping at the first (diagnosis).
pub fn replay_report(text: &str) -> (Tally, Vec<String>) {
    let mut tally = Tally::default();
    let mut cache = Cache::default();
    let mut errors = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let Ok(v) = json::parse(line, BOUNDS) else {
            errors.push(format!("vector {}: unreadable", number + 1));
            continue;
        };
        if let Err(e) = one(&v, &mut tally, &mut cache) {
            errors.push(format!(
                "vector {} ({}): {e}",
                number + 1,
                text_of(&v, "k").unwrap_or("?")
            ));
        }
    }
    (tally, errors)
}

/// A replay one vector at a time, keeping its certified curves (diagnosis and timing).
#[derive(Default)]
pub struct Replayer {
    tally: Tally,
    cache: Cache,
}

impl Replayer {
    /// Replays one vector.
    pub fn line(&mut self, line: &str) -> R<()> {
        let v = json::parse(line, BOUNDS).map_err(|e| e.to_string())?;
        one(&v, &mut self.tally, &mut self.cache)
    }

    /// The tally so far.
    pub fn tally(&self) -> &Tally {
        &self.tally
    }

    /// Rust's times for the call TypeScript's referee timed, outside the scope, by the caller's clock: the first run
    /// (the curve and its constants certified on the way) and the best of three more, the curve already certified.
    /// For a curve, the three time its G9 certification alone (TypeScript's referee certified the constants untimed).
    pub fn time(&mut self, line: &str, now: &dyn Fn() -> f64) -> R<(f64, f64)> {
        let v = json::parse(line, BOUNDS).map_err(|e| e.to_string())?;
        let kind = text_of(&v, "k")?;
        let scope = Scope::Outside;
        let start = now();
        run(&v, scope, &mut self.cache).map_err(|e| e.reason)?;
        let cold = now() - start;
        let mut best = f64::MAX;
        for _ in 0..3 {
            let start = now();
            if kind == "curve" {
                let certified = self
                    .cache
                    .curve(field(&v, "tower").map_err(|e| e.reason)?, scope)
                    .map_err(|e| e.reason)?;
                let s = certified.setting(scope).map_err(|e| e.reason)?;
                certify_curve(&mut work(&v).map_err(|e| e.reason)?, &s).map_err(|e| e.reason)?;
            } else {
                run(&v, scope, &mut self.cache).map_err(|e| e.reason)?;
            }
            best = best.min(now() - start);
        }
        Ok((cold, best))
    }
}

/// Rust's normalized answer to one vector (diagnosis).
pub fn answer_text(line: &str, inside: bool) -> R<String> {
    let v = json::parse(line, BOUNDS).map_err(|e| e.to_string())?;
    let scope = if inside { Scope::Inside } else { Scope::Outside };
    let mut cache = Cache::default();
    match run(&v, scope, &mut cache) {
        Ok(a) => Ok(text(&a)),
        Err(e) => Ok(format!("failure {}: {}", e.code.name(), e.reason)),
    }
}

/// Kinds whose answer holds a Hermite form or a certification (replayed in both scopes).
fn scope_dependent(kind: &str) -> bool {
    !matches!(
        kind,
        "denominators"
            | "reciprocal"
            | "order-at-zero"
            | "residue"
            | "evaluate"
            | "native-constant"
            | "combine"
            | "quadratic"
            | "quadratic-basis"
            | "split"
            | "ramified"
            | "elliptic"
            | "parametrization"
    )
}

fn one(v: &Value, tally: &mut Tally, cache: &mut Cache) -> R<()> {
    let kind = text_of(v, "k")?;
    if kind == "verifier" {
        tally.verifiers += 1;
        return Ok(());
    }
    let out = v.get("out").ok_or("no out")?;
    if out.get("rich").is_some() {
        return Err(String::from("a rich answer cannot be compared"));
    }
    if !scope_dependent(kind) {
        let settled = settle(got(run(v, Scope::Outside, cache)), out, tally);
        tally.checked += core::mem::take(&mut cache.checked);
        return settled;
    }
    let replayed = scoped(out, tally, &mut |scope| got(run(v, scope, cache)));
    tally.checked += core::mem::take(&mut cache.checked);
    replayed?;
    if matches!(kind, "product" | "inverse") {
        norms(v, cache)?;
        tally.checked += 1;
    }
    Ok(())
}

pub(crate) fn work(v: &Value) -> Res<Ctx> {
    let l = limits(v).map_err(|e| Error {
        code: Code::InvalidInput,
        reason: e,
    })?;
    Ok(Ctx::new(l))
}

pub(crate) fn missing(key: &str) -> Error {
    Error {
        code: Code::InvalidInput,
        reason: format!("no {key}"),
    }
}

pub(crate) fn field<'v>(v: &'v Value, key: &str) -> Res<&'v Value> {
    v.get(key).ok_or_else(|| missing(key))
}

pub(crate) fn flag(v: &Value, key: &str) -> Res<bool> {
    match v.get(key) {
        Some(Value::Bool(b)) => Ok(*b),
        _ => Err(missing(key)),
    }
}

pub(crate) fn size(v: &Value, key: &str) -> Res<usize> {
    v.get(key)
        .and_then(Value::as_int)
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| missing(key))
}

/// A lattice from a `{nf, var, input, n}` vector part, in a given scope.
fn lattice_of(
    c: &mut Ctx,
    nf: &AlgebraicTower<RationalField>,
    part: &Value,
    scope: Scope,
) -> Res<(String, alg_lattice::Lattice<crate::alg_curve::CurveConstant>)> {
    let var = part
        .get("var")
        .and_then(Value::as_str)
        .ok_or_else(|| missing("var"))?
        .to_string();
    let f = chart(nf, &var).map_err(|e| Error {
        code: Code::InvalidInput,
        reason: e,
    })?;
    let input = rows(c, &f, field(part, "input")?)?;
    let l = alg_lattice::lattice(c, &CurveRules { scope }, &f, &input, size(part, "n")?)?;
    Ok((var, l))
}

pub(crate) fn nf_of(part: &Value) -> Res<AlgebraicTower<RationalField>> {
    q_tower(field(part, "nf")?).map_err(|e| Error {
        code: Code::InvalidInput,
        reason: e,
    })
}

/// Rust's answer to a vector, encoded.
fn run(v: &Value, scope: Scope, cache: &mut Cache) -> Res<Value> {
    let kind = v.get("k").and_then(Value::as_str).unwrap_or("");
    let c = &mut work(v)?;
    let rules = CurveRules { scope };
    match kind {
        "lattice" | "preimage" => {
            let nf = nf_of(v)?;
            let var = v.get("var").and_then(Value::as_str).ok_or_else(|| missing("var"))?;
            let f = chart(&nf, var).map_err(|e| Error {
                code: Code::InvalidInput,
                reason: e,
            })?;
            let k = nf.top();
            let input = rows(c, &f, field(v, "input")?)?;
            let n = size(v, "n")?;
            if kind == "lattice" {
                let l = alg_lattice::lattice(c, &rules, &f, &input, n)?;
                return enc_lattice(c, &k, &l);
            }
            let p = alg_lattice::preimage(c, &rules, &f, &input, n)?;
            Ok(crate::harness::port4_g8::obj(alloc::vec![
                ("rows", enc_lattice(c, &k, &p.rows)?),
                ("result", enc_lattice(c, &k, &p.result)?),
            ]))
        }
        "denominators" => {
            let nf = nf_of(v)?;
            let var = v.get("var").and_then(Value::as_str).ok_or_else(|| missing("var"))?;
            let r = PolyRing::new(nf.top(), var)?;
            let input = field(v, "input")?.as_array().ok_or_else(|| missing("input"))?;
            let polys = input.iter().map(|x| cpoly(c, &r, x)).collect::<Res<Vec<_>>>()?;
            let d = alg_lattice::denominators(c, &rules, &r, &polys)?;
            enc_denominators(c, &nf.top(), &d)
        }
        "reciprocal" => {
            let nf = nf_of(v)?;
            let var = v.get("var").and_then(Value::as_str).ok_or_else(|| missing("var"))?;
            let source = v
                .get("source")
                .and_then(Value::as_str)
                .ok_or_else(|| missing("source"))?;
            let target = chart(&nf, var).map_err(|e| Error {
                code: Code::InvalidInput,
                reason: e,
            })?;
            let from = chart(&nf, source).map_err(|e| Error {
                code: Code::InvalidInput,
                reason: e,
            })?;
            let x = scalar(c, &from, field(v, "v")?)?;
            let r = alg_lattice::reciprocal(c, &target, &x)?;
            enc_scalar(c, &nf.top(), &r)
        }
        "order-at-zero" => {
            let nf = nf_of(v)?;
            let var = v.get("var").and_then(Value::as_str).ok_or_else(|| missing("var"))?;
            let f = chart(&nf, var).map_err(|e| Error {
                code: Code::InvalidInput,
                reason: e,
            })?;
            let x = scalar(c, &f, field(v, "v")?)?;
            Ok(match alg_lattice::order_at_zero(&f, &x) {
                Some(n) => Value::Int(n),
                None => Value::Null,
            })
        }
        "residue" => {
            let base = q_tower(field(v, "base")?).map_err(|e| Error {
                code: Code::InvalidInput,
                reason: e,
            })?;
            let r = PolyRing::new(base.field(1)?, "x")?;
            let p = cpoly(c, &r, field(v, "p")?)?;
            let x = alg_residue::residue(c, &base, &p)?;
            enc_number(c, &base.field(2)?, &x)
        }
        "evaluate" => {
            let nf = nf_of(v)?;
            let k = nf.top();
            let r = PolyRing::new(k, "x")?;
            let p = cpoly(c, &r, field(v, "p")?)?;
            let x = number(c, &k, field(v, "x")?)?;
            let y = alg_models::evaluate(c, &k, &p, &x)?;
            enc_number(c, &k, &y)
        }
        "contains" => {
            let part = field(v, "lattice")?;
            let nf = nf_of(part)?;
            let (var, l) = lattice_of(c, &nf, part, scope)?;
            let f = chart(&nf, &var).map_err(|e| Error {
                code: Code::InvalidInput,
                reason: e,
            })?;
            let x = scalars(c, &f, field(v, "vector")?)?;
            Ok(Value::Bool(alg_ideal::lattice_contains(c, &rules, &f, &l, &x)?))
        }
        "equal" => {
            let (a, b) = (field(v, "a")?, field(v, "b")?);
            let nf = nf_of(a)?;
            let (var, la) = lattice_of(c, &nf, a, scope)?;
            let (_, lb) = lattice_of(c, &nf, b, scope)?;
            let f = chart(&nf, &var).map_err(|e| Error {
                code: Code::InvalidInput,
                reason: e,
            })?;
            Ok(Value::Bool(alg_ideal::lattices_equal(c, &rules, &f, &la, &lb)?))
        }
        "hess" => {
            let (a, b) = (field(v, "finite")?, field(v, "infinity")?);
            let nf = nf_of(a)?;
            let (va, la) = lattice_of(c, &nf, a, scope)?;
            let (vb, lb) = lattice_of(c, &nf, b, scope)?;
            let fa = chart(&nf, &va).map_err(|e| Error {
                code: Code::InvalidInput,
                reason: e,
            })?;
            let fb = chart(&nf, &vb).map_err(|e| Error {
                code: Code::InvalidInput,
                reason: e,
            })?;
            let h = solve_hess(c, &rules, &fa, &la, &fb, &lb)?;
            enc_space(c, &nf.top(), &h)
        }
        "residue-algebra" => {
            let nf = nf_of(v)?;
            let var = v.get("var").and_then(Value::as_str).ok_or_else(|| missing("var"))?;
            let f = chart(&nf, var).map_err(|e| Error {
                code: Code::InvalidInput,
                reason: e,
            })?;
            let tables_value = field(v, "multiplication")?
                .as_array()
                .ok_or_else(|| missing("multiplication"))?;
            let mut tables = Vec::with_capacity(tables_value.len());
            for m in tables_value {
                tables.push(poly_rows(c, &f.ring, m)?);
            }
            let one = scalars(c, &f, field(v, "one")?)?;
            let prime = cpoly(c, &f.ring, field(v, "prime")?)?;
            let r = residue_algebra_of(c, &nf, &tables, &one, &prime)?;
            enc_residue_algebra(c, &r)
        }
        _ => curve_kind(v, kind, scope, cache, c),
    }
}

/// The kinds that need a certified curve (or a base change).
fn curve_kind(v: &Value, kind: &str, scope: Scope, cache: &mut Cache, c: &mut Ctx) -> Res<Value> {
    if kind == "curve" {
        let certified = cache.curve(field(v, "tower")?, scope)?;
        let s = certified.setting(scope)?;
        return enc_curve(c, &s, &certified.curve);
    }
    if kind == "base-change" {
        let source = cache.curve(field(v, "tower")?, scope)?;
        let s = source.setting(scope)?;
        let constants = q_tower(field(v, "constants")?).map_err(|e| Error {
            code: Code::InvalidInput,
            reason: e,
        })?;
        let img = image(c, &s, &constants, field(v, "embedding")?)?;
        let change = base_change(c, &s, &source.curve, &constants, &img)?;
        let target = change.setting(scope)?;
        return enc_change(c, &change, &target);
    }
    if kind.starts_with("quotient") {
        let spec = field(v, "change")?;
        let (source, change) = changed(cache, spec, scope)?;
        let s = source.setting(scope)?;
        let target = change.setting(scope)?;
        let relative = relative_field(c, &s.c, &change.constants.top(), &change.embedding)?;
        let parts = QuotientParts {
            source: &s,
            curve: &source.curve,
            change,
            target: &target,
            embedding: &change.embedding,
        };
        let q = constant_quotient(c, &parts, &relative)?;
        return match kind {
            "quotient-convert" => {
                let x = native(c, &target.owner, field(v, "v")?)?;
                let r = convert_value(c, &parts, &q, &x)?;
                enc_conversion(c, &s, &r)
            }
            "quotient-weight" => {
                let x = number(c, &change.constants.top(), field(v, "v")?)?;
                let p = weight(c, &parts, &q, &x)?;
                enc_natives(c, &s.owner, p.coefficients())
            }
            _ => {
                let x = native(c, &s.owner, field(v, "v")?)?;
                let y = map_value(c, &parts, &x)?;
                enc_native(c, &target.owner, &y)
            }
        };
    }
    with_curve(v, scope, cache, &mut |s, curve, orders| {
        on_curve(v, kind, s, curve, orders, c)
    })
}

/// A vector's curve: a native one by its tower, or a base-changed one by its change.
pub(crate) fn with_curve<T>(
    v: &Value,
    scope: Scope,
    cache: &mut Cache,
    f: &mut dyn FnMut(&CurveSetting<'_>, &AlgebraicCurve, Orders<'_>) -> Res<T>,
) -> Res<T> {
    if let Some(spec) = v.get("change") {
        let (_, change) = changed(cache, spec, scope)?;
        let curve = change.curve();
        let s = change.setting(scope)?;
        let orders = Orders {
            finite: &curve.finite,
            infinity: &curve.infinity,
        };
        return f(&s, &curve, orders);
    }
    let certified = cache.curve(field(v, "tower")?, scope)?;
    let s = certified.setting(scope)?;
    f(&s, &certified.curve, certified.orders())
}

fn on_curve(
    v: &Value,
    kind: &str,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    orders: Orders<'_>,
    c: &mut Ctx,
) -> Res<Value> {
    let k = &s.c;
    let infinity = || flag(v, "infinity");
    match kind {
        "ideal" | "unit-ideal" => {
            let inf = infinity()?;
            let i = if kind == "ideal" {
                let input = rows(c, s.chart_of(inf), field(v, "input")?)?;
                alg_ideal::construct_ideal(c, s, orders, inf, &input)?
            } else {
                alg_ideal::unit_ideal(c, s, orders, inf)?
            };
            enc_ideal(c, k, &i)
        }
        "product" | "inverse" | "power-basis" => {
            let inf = infinity()?;
            let f = s.chart_of(inf);
            let a = rows(c, f, field(v, "a")?)?;
            let a = alg_ideal::construct_ideal(c, s, orders, inf, &a)?;
            match kind {
                "product" => {
                    let b = rows(c, f, field(v, "b")?)?;
                    let b = alg_ideal::construct_ideal(c, s, orders, inf, &b)?;
                    let p = alg_ideal::multiply_ideals(c, s, orders, &a, &b)?;
                    enc_ideal(c, k, &p.result)
                }
                "inverse" => {
                    let i = alg_ideal::invert_ideal(c, s, orders, &a)?;
                    Ok(crate::harness::port4_g8::obj(alloc::vec![
                        (
                            "preimage",
                            crate::harness::port4_g8::obj(alloc::vec![
                                ("rows", enc_lattice(c, k, &i.preimage.rows)?),
                                ("result", enc_lattice(c, k, &i.preimage.result)?),
                            ])
                        ),
                        ("result", enc_ideal(c, k, &i.result)?),
                        ("product", enc_ideal(c, k, &i.product.result)?),
                    ]))
                }
                _ => {
                    let m = alg_ideal::power_basis(c, s, orders, &a)?;
                    enc_rows(c, k, &m)
                }
            }
        }
        "order-coordinates" | "order-native" => {
            let inf = infinity()?;
            let order = orders.of(inf);
            if kind == "order-coordinates" {
                let x = native(c, &s.owner, field(v, "value")?)?;
                let r = s.order_coordinates(c, &curve.coordinates, order, &x)?;
                enc_scalars(c, k, &r)
            } else {
                let x = scalars(c, s.chart_of(inf), field(v, "vector")?)?;
                let r = s.order_native(c, &curve.coordinates, inf, &x)?;
                enc_native(c, &s.owner, &r)
            }
        }
        "coefficient-system" => {
            let target = native(c, &s.owner, field(v, "target")?)?;
            let columns = natives(c, &s.owner, field(v, "columns")?)?;
            let r = alg_residue::coefficient_system(c, s, &curve.coordinates, &target, &columns)?;
            enc_system(c, k, &r)
        }
        "combine" => {
            let cs = field(v, "coefficients")?
                .as_array()
                .ok_or_else(|| missing("coefficients"))?;
            let coefficients = cs.iter().map(|x| number(c, k, x)).collect::<Res<Vec<_>>>()?;
            let columns = natives(c, &s.owner, field(v, "columns")?)?;
            let r = alg_residue::combine_columns(c, s, &coefficients, &columns)?;
            enc_native(c, &s.owner, &r)
        }
        "native-constant" => {
            let x = number(c, k, field(v, "v")?)?;
            let r = alg_models::native_constant(c, s, &x)?;
            enc_native(c, &s.owner, &r)
        }
        "quadratic" => match alg_models::quadratic_equation(c, s, &curve.coordinates)? {
            Some(e) => enc_quadratic(c, s, &e),
            None => Ok(Value::Null),
        },
        "quadratic-basis" => {
            let b = scalar(c, &s.scalar, field(v, "b")?)?;
            let r = alg_models::quadratic_basis(c, s, &curve.coordinates, &b)?;
            enc_basis(c, s, &r)
        }
        "split" => match alg_models::try_split(c, s, &curve.coordinates)? {
            Some(m) => {
                let mut fields = enc_model(c, s, &m.model)?;
                fields.push(("halfDegree", Value::Int(m.half_degree as i64)));
                Ok(crate::harness::port4_g8::obj(fields))
            }
            None => Ok(Value::Null),
        },
        "ramified" => match alg_models::try_ramified(c, s, &curve.coordinates)? {
            Some(m) => Ok(crate::harness::port4_g8::obj(enc_model(c, s, &m.model)?)),
            None => Ok(Value::Null),
        },
        "elliptic" => match alg_models::try_elliptic(c, s, &curve.coordinates)? {
            Some(m) => enc_elliptic(c, s, &m),
            None => Ok(Value::Null),
        },
        "parametrization" => match alg_models::try_parametrization(c, s, &curve.coordinates)? {
            Some(p) => enc_parametrization(c, s, &p),
            None => Ok(Value::Null),
        },
        "global" => {
            let g = alg_residue::global_functions(c, s)?;
            Ok(crate::harness::port4_g8::obj(alloc::vec![
                ("rule", Value::Str(alg_residue::GLOBAL_FUNCTION_RULE.into())),
                ("dimension", Value::Int(1)),
                ("basis", enc_natives(c, &s.owner, &g.basis)?),
                (
                    "conditions",
                    condition_list(c, s.owner.tower, s.owner.h, &g.conditions)?
                ),
            ]))
        }
        "global-reconstruct" => {
            let basis = natives(c, &s.owner, field(v, "basis")?)?;
            let g = alg_residue::reconstruct_global(c, s, &basis)?;
            Ok(crate::harness::port4_g8::obj(alloc::vec![(
                "basis",
                enc_natives(c, &s.owner, &g)?
            )]))
        }
        other => fail(Code::InvalidInput, &format!("unknown kind {other}")),
    }
}

// ---- The adopted checks. ----

/// The monic determinant of a lattice basis in an order's coordinates (its norm up to a constant).
fn norm(
    c: &mut Ctx,
    f: &FractionField<crate::alg_curve::Constants<'_>>,
    basis: &Matrix<crate::alg_curve::CurveScalar>,
) -> Res<crate::alg_curve::CurveScalar> {
    let Some((_, d)) = invert_determinant(c, f, basis)? else {
        return fail(Code::VerificationFailed, "singular ideal basis");
    };
    if f.is_zero(&d) {
        return Ok(d);
    }
    let lead = f.ring.leading(d.numerator())?;
    let k = f.from_coefficient(c, lead)?;
    f.exact_divide(c, &d, &k)
}

/// Norms multiply: N(a·b) = N(a)·N(b) and N(a)·N(a⁻¹) = 1, as monic rational functions.
fn norms(v: &Value, cache: &mut Cache) -> R<()> {
    let c = &mut Ctx::new(limits(v)?);
    let inf = flag(v, "infinity").map_err(|e| e.reason)?;
    let mut check = |s: &CurveSetting<'_>, _: &AlgebraicCurve, orders: Orders<'_>| -> Res<bool> {
        let f = s.chart_of(inf);
        let ideal = |c: &mut Ctx, key: &str| -> Res<CurveIdeal> {
            let r = rows(c, f, field(v, key)?)?;
            alg_ideal::construct_ideal(c, s, orders, inf, &r)
        };
        let a = ideal(c, "a")?;
        let na = norm(c, f, &a.lattice.basis)?;
        if v.get("b").is_some() {
            let b = ideal(c, "b")?;
            let p = alg_ideal::multiply_ideals(c, s, orders, &a, &b)?;
            let nb = norm(c, f, &b.lattice.basis)?;
            let np = norm(c, f, &p.result.lattice.basis)?;
            Ok(np == f.mul(c, &na, &nb)?)
        } else {
            let i = alg_ideal::invert_ideal(c, s, orders, &a)?;
            let ni = norm(c, f, &i.result.lattice.basis)?;
            Ok(f.mul(c, &na, &ni)? == f.one())
        }
    };
    match with_curve(v, Scope::Outside, cache, &mut check) {
        Ok(true) => Ok(()),
        Ok(false) => Err(String::from("ideal norms do not multiply")),
        Err(e) => Err(format!("norm check: {e}")),
    }
}

/// N_{C(x)/Q(x)}(p) for p over C: the determinant of multiplication by p on C(x) = Q(x)·1 ⊕ … ⊕ Q(x)·γ^(d−1).
fn norm_to_q(
    c: &mut Ctx,
    k: &crate::alg_curve::Constants<'_>,
    p: &Poly<crate::alg_curve::CurveConstant>,
) -> Res<Poly<crate::rational::Rational>> {
    let d = k.degree()?;
    let qr = crate::alg_model::qx_ring()?;
    let f = FractionField::new(qr.clone());
    let gamma = k.generator(c)?;
    let mut power = k.one();
    let mut columns = Vec::with_capacity(d);
    for _ in 0..d {
        let mut coordinates = Vec::with_capacity(p.coefficients().len());
        for a in p.coefficients() {
            let t = k.mul(c, a, &power)?;
            coordinates.push(crate::nf_prime::coordinates(k, &t)?);
        }
        let mut column = Vec::with_capacity(d);
        for i in 0..d {
            let poly = qr.make(c, coordinates.iter().map(|v| v[i].clone()).collect())?;
            column.push(f.from_poly(poly));
        }
        columns.push(column);
        power = k.mul(c, &power, &gamma)?;
    }
    let m = crate::alg_matrix::transpose(c, &columns, d)?;
    let Some((_, det)) = invert_determinant(c, &f, &m)? else {
        return Ok(qr.zero());
    };
    Ok(det.numerator().clone())
}

/// Discriminant transitivity: G8's Q\[x\] discriminant and the norm of G9's C\[x\] discriminant agree when made monic,
/// on both charts; run on every curve the replay certifies. The number of charts checked.
fn transitivity(certified: &Certified) -> R<usize> {
    let c = &mut crate::harness::ctx();
    let k = &certified.constants;
    let mut checked = 0;
    for (g8, g9) in [
        (
            &k.finite_closure.maximal.discriminant,
            &certified.curve.finite.discriminant,
        ),
        (
            &k.infinity_closure.maximal.discriminant,
            &certified.curve.infinity.discriminant,
        ),
    ] {
        let norm = norm_to_q(c, &k.number_field.top(), g9).map_err(|e| e.reason)?;
        let monic = |c: &mut Ctx, p: &Poly<crate::rational::Rational>| -> Res<Poly<crate::rational::Rational>> {
            crate::poly::monic(c, &crate::alg_model::qx_ring()?, p)
        };
        let (a, b) = (
            monic(c, g8).map_err(|e| e.reason)?,
            monic(c, &norm).map_err(|e| e.reason)?,
        );
        if a != b {
            return Err(String::from("discriminant transitivity fails"));
        }
        checked += 1;
    }
    Ok(checked)
}

/// The number of vectors a text holds.
pub fn vector_count(text: &str) -> usize {
    text.lines().count()
}
