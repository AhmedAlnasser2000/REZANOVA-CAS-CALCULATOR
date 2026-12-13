// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G10's vectors (`tests/vectors/port4-g10.jsonl` and `port4-g10r.jsonl`, written by
//! `tools/integration-port/vectors-port4-g10.mjs` from G0's capture, the G10 referee and TypeScript's recorded solves of
//! G0's 47 saved problems): place decompositions, valuations, ideal powers, divisors, principal divisors, Riemann–Roch
//! spaces of divisors, constant projections, principality by Riemann–Roch, local parameters and expansions, canonical
//! divisors, curve geometry, good reduction, place integral models and the hyperelliptic class routes (Cantor,
//! balanced, Pell, infinity principality), each rebuilt in Rust, encoded in the tool's normalized form and compared with
//! TypeScript's answer (large answers by the FNV-1a 64 digest of their JSON text), or its failure.
//!
//! Curves are certified once per tower and scope (G9's cache). A vector names its places by `{infinity, prime, index}`:
//! the replay decomposes the prime once per vector and takes the index, outside the vector's limits (TypeScript built its
//! places before the call), as it builds the divisors, spaces and reductions a vector takes as inputs. TypeScript's
//! rational GCD evidence scope is a hidden input, so a vector whose answer holds a Hermite form is replayed outside the
//! scope and, when that differs, inside (G8's rule). The adopted checks (owner, 2026-12-12) run on the way: the norm
//! identity on every principal divisor, the genus from the two discriminants on every canonical divisor, Hess's weight
//! identity on every Riemann–Roch space.

pub(crate) mod codec;
mod hyper;

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::rc::Rc;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_basis::Scope;
use crate::alg_curve::{AlgebraicCurve, CurveSetting};
use crate::alg_divisor::{
    Divisor, DivisorEntry, add_divisors, check_norm_identity, construct_divisor, equal_divisors, principal_divisor,
    scale_divisor,
};
use crate::alg_geometry::{canonical_geometry, check_canonical_genus, curve_geometry};
use crate::alg_hyper_class::{
    balanced_curve_model, decide_balanced_principality, decide_cantor_principality, pell_unit, reduce_balanced_divisor,
    reduce_cantor_divisor, transport_balanced_place, transport_cantor_place, try_decide_infinity_principality,
};
use crate::alg_ideal::{self, Orders};
use crate::alg_local::{expand, local_parameter};
use crate::alg_models::{try_ramified, try_split};
use crate::alg_place::{Place, PlaceDecomposition, decompose_places, equal_places, evaluate_integral};
use crate::alg_reduction::{
    GoodReduction, construct_good_reduction, find_good_reduction, place_integral_model, reduce_scalar,
};
use crate::alg_rr::{
    check_weight_identity, constant_projection, decide_rr_principality, riemann_roch, riemann_roch_coordinates,
};
use crate::alg_valuation::{polynomial_order, valuation};
use crate::contract::json::{self, Value};
use crate::execution::{Code, Ctx, Error, Limits, Res, fail};
use crate::fq::FqE;
use crate::fq_lattice::{FqFrac, FqFraction};
use crate::harness::R;
use crate::harness::port4_g2a::{BOUNDS, text_of};
use crate::harness::port4_g8::{Tally, got, scoped, settle, text};
use crate::harness::port4_g9::codec::{chart, cpoly, enc_number, enc_numbers, native, number, rows, scalar};
use crate::harness::port4_g9::{Cache, field, flag, missing, nf_of, size, with_curve, work};
use crate::hyper_domain::solve_pell;
use crate::integer::iparse;
use crate::nf_reduce::{NumberReduction, number_reductions};
use crate::poly::{Poly, PolyRing};
use crate::reduced_curve::{self, chart_field};
use codec::*;
use hyper::*;

/// G9's curves, and the good reductions integral-model vectors take as inputs (by curve, scope, prime and index).
#[derive(Default)]
struct Caches {
    curves: Cache,
    rest: Rest,
}

/// What a vector on a curve uses besides the curve: the cached good reductions and the checks.
#[derive(Default)]
struct Rest {
    reductions: BTreeMap<String, Box<GoodReduction>>,
    checks: Checks,
}

/// The adopted independent checks (owner decision, 2026-12-12): run on every answer they apply to, except while
/// timing; the number that passed.
#[derive(Default)]
struct Checks {
    skip: bool,
    passed: usize,
}

impl Checks {
    fn run(&mut self, check: impl FnOnce() -> Res<()>) -> Res<()> {
        if !self.skip {
            check()?;
            self.passed += 1;
        }
        Ok(())
    }
}

/// Replays every vector; the tally, or the first disagreement.
pub fn replay_port4_g10(text: &str) -> R<Tally> {
    let mut tally = Tally::default();
    let mut caches = Caches::default();
    for (number, line) in text.lines().enumerate() {
        let v = json::parse(line, BOUNDS).map_err(|e| format!("vector {}: {e}", number + 1))?;
        one(&v, &mut tally, &mut caches)
            .map_err(|e| format!("vector {} ({}): {e}", number + 1, text_of(&v, "k").unwrap_or("?")))?;
    }
    Ok(tally)
}

/// Replays every vector, collecting each disagreement instead of stopping at the first (diagnosis).
pub fn replay_report(text: &str) -> (Tally, Vec<String>) {
    let mut tally = Tally::default();
    let mut caches = Caches::default();
    let mut errors = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let Ok(v) = json::parse(line, BOUNDS) else {
            errors.push(format!("vector {}: unreadable", number + 1));
            continue;
        };
        if let Err(e) = one(&v, &mut tally, &mut caches) {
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
    caches: Caches,
}

impl Replayer {
    /// Replays one vector.
    pub fn line(&mut self, line: &str) -> R<()> {
        let v = json::parse(line, BOUNDS).map_err(|e| e.to_string())?;
        one(&v, &mut self.tally, &mut self.caches)
    }

    /// The tally so far.
    pub fn tally(&self) -> &Tally {
        &self.tally
    }

    /// Rust's times for one vector outside the scope, by the caller's clock: the first run (its curve certified on the
    /// way when new) and the best of three more.
    pub fn time(&mut self, line: &str, now: &dyn Fn() -> f64) -> R<(f64, f64)> {
        let v = json::parse(line, BOUNDS).map_err(|e| e.to_string())?;
        self.caches.rest.checks.skip = true;
        let start = now();
        run(&v, Scope::Outside, &mut self.caches).map_err(|e| e.reason)?;
        let cold = now() - start;
        let mut best = f64::MAX;
        for _ in 0..3 {
            let start = now();
            run(&v, Scope::Outside, &mut self.caches).map_err(|e| e.reason)?;
            best = best.min(now() - start);
        }
        self.caches.rest.checks.skip = false;
        Ok((cold, best))
    }
}

/// Rust's normalized answer to one vector (diagnosis).
pub fn answer_text(line: &str, inside: bool) -> R<String> {
    let v = json::parse(line, BOUNDS).map_err(|e| e.to_string())?;
    let scope = if inside { Scope::Inside } else { Scope::Outside };
    let mut caches = Caches::default();
    match run(&v, scope, &mut caches) {
        Ok(a) => Ok(text(&a)),
        Err(e) => Ok(format!("failure {}: {}", e.code.name(), e.reason)),
    }
}

/// The number of vectors in a file.
pub fn vector_count(text: &str) -> usize {
    text.lines().count()
}

/// Kinds whose answer holds a Hermite form or a certification (replayed in both scopes).
fn scope_dependent(kind: &str) -> bool {
    !matches!(
        kind,
        "polynomial-order"
            | "equal-places"
            | "equal-divisors"
            | "divisor"
            | "scale"
            | "add"
            | "reduce-scalar"
            | "evaluate"
    )
}

fn one(v: &Value, tally: &mut Tally, caches: &mut Caches) -> R<()> {
    let kind = text_of(v, "k")?;
    if kind == "verifier" {
        tally.verifiers += 1;
        return Ok(());
    }
    let out = v.get("out").ok_or("no out")?;
    if out.get("rich").is_some() {
        return Err(String::from("a rich answer cannot be compared"));
    }
    let settled = if scope_dependent(kind) {
        scoped(out, tally, &mut |scope| got(run(v, scope, caches)))
    } else {
        settle(got(run(v, Scope::Outside, caches)), out, tally)
    };
    caches.curves.checked = 0;
    tally.checked += core::mem::take(&mut caches.rest.checks.passed);
    settled
}

/// The work a vector's inputs take (places, divisors, spaces, reductions): TypeScript's caller had them already.
fn setup() -> Ctx {
    Ctx::new(Limits {
        work: 20_000_000_000,
        allocation: 1_000_000_000_000,
    })
}

fn invalid(reason: &str) -> Error {
    Error {
        code: Code::InvalidInput,
        reason: reason.into(),
    }
}

fn str_of<'v>(v: &'v Value, key: &str) -> Res<&'v str> {
    v.get(key).and_then(Value::as_str).ok_or_else(|| missing(key))
}

fn integer(v: &Value, key: &str) -> Res<i64> {
    str_of(v, key)?.parse::<i64>().map_err(|_| invalid(key))
}

fn big(c: &mut Ctx, v: &Value, key: &str) -> Res<BigInt> {
    iparse(c, str_of(v, key)?)
}

/// Rust's answer to a vector, encoded.
fn run(v: &Value, scope: Scope, caches: &mut Caches) -> Res<Value> {
    let kind = v.get("k").and_then(Value::as_str).unwrap_or("");
    let c = &mut work(v)?;
    match kind {
        "polynomial-order" => {
            let nf = nf_of(v)?;
            let r = PolyRing::new(nf.top(), str_of(v, "var")?)?;
            let input = cpoly(c, &r, field(v, "input")?)?;
            let prime = cpoly(c, &r, field(v, "prime")?)?;
            let o = polynomial_order(c, &r, &input, &prime)?;
            enc_polynomial_order(c, &nf.top(), &o)
        }
        "reduce-scalar" => {
            let nf = nf_of(v)?;
            let k = nf.top();
            let s = &mut setup();
            let p = big(s, v, "p")?;
            let reductions = number_reductions(s, &k, &p)?;
            let number = reductions
                .get(size(v, "index")?)
                .ok_or_else(|| invalid("reduction index"))?;
            let target = chart_field(&number.residue, str_of(v, "var")?)?;
            let f = chart(&nf, "x").map_err(|e| invalid(&e))?;
            let x = scalar(c, &f, field(v, "value")?)?;
            let r = reduce_scalar(c, &k, number, &target, &x)?;
            enc_fq_fraction(c, number, &r)
        }
        _ => {
            let Caches { curves, rest } = caches;
            with_curve(v, scope, curves, &mut |s, curve, orders| {
                on_curve(v, kind, s, curve, orders, rest, c)
            })
        }
    }
}

/// The decompositions a vector's places come from, by chart and prime.
struct Places<'a, 's, 'o> {
    s: &'a CurveSetting<'s>,
    orders: Orders<'o>,
    decompositions: BTreeMap<(bool, String), PlaceDecomposition>,
}

impl Places<'_, '_, '_> {
    fn place(&mut self, spec: &Value) -> Res<Rc<Place>> {
        let infinity = flag(spec, "infinity")?;
        let prime = field(spec, "prime")?;
        let key = (infinity, text(prime));
        if !self.decompositions.contains_key(&key) {
            let c = &mut setup();
            let p = cpoly(c, &self.s.chart_of(infinity).ring, prime)?;
            let d = decompose_places(c, self.s, self.orders, &p, infinity)?;
            self.decompositions.insert(key.clone(), d);
        }
        let d = &self.decompositions[&key];
        d.places
            .get(size(spec, "index")?)
            .cloned()
            .ok_or_else(|| invalid("place index"))
    }

    fn entries(&mut self, v: &Value) -> Res<Vec<DivisorEntry>> {
        let list = v.as_array().ok_or_else(|| missing("entries"))?;
        let mut out = Vec::with_capacity(list.len());
        for e in list {
            out.push(DivisorEntry {
                place: self.place(field(e, "place")?)?,
                coefficient: integer(e, "coefficient")?,
            });
        }
        Ok(out)
    }

    /// The divisor of a vector part's entries (built outside the vector's limits).
    fn divisor(&mut self, v: &Value) -> Res<Divisor> {
        let input = self.entries(v)?;
        construct_divisor(&mut setup(), self.s, &input)
    }
}

/// A finite-field fraction from its normalized form, in a reduction's chart.
fn fq_fraction(c: &mut Ctx, number: &NumberReduction, f: &FqFrac, v: &Value) -> Res<FqFraction> {
    let parent = number.residue.parent_ring()?;
    let element = |c: &mut Ctx, x: &Value| -> Res<FqE> {
        let digits = x.as_array().ok_or_else(|| missing("field element"))?;
        let mut cs = Vec::with_capacity(digits.len());
        for d in digits {
            let n = iparse(c, d.as_str().ok_or_else(|| missing("digit"))?)?;
            cs.push(parent.base.element(c, &n)?);
        }
        let p = parent.make(c, cs)?;
        number.residue.from_parent_poly(c, &p)
    };
    let poly = |c: &mut Ctx, key: &str| -> Res<Poly<FqE>> {
        let cs = field(v, key)?.as_array().ok_or_else(|| missing(key))?;
        let mut out = Vec::with_capacity(cs.len());
        for x in cs {
            out.push(element(c, x)?);
        }
        f.ring.make(c, out)
    };
    let n = poly(c, "n")?;
    let d = poly(c, "d")?;
    f.make(c, &n, &d)
}

/// The good reduction at a vector's `{p, index}` (cached per curve and scope).
fn reduction<'r>(
    reductions: &'r mut BTreeMap<String, Box<GoodReduction>>,
    v: &Value,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
) -> Res<&'r GoodReduction> {
    let spec = field(v, "reduction")?;
    let tower = v
        .get("tower")
        .or_else(|| v.get("change"))
        .ok_or_else(|| missing("tower"))?;
    let key = format!("{}|{:?}|{}", text(tower), s.rules.scope == Scope::Inside, text(spec));
    if !reductions.contains_key(&key) {
        let c = &mut setup();
        let p = big(c, spec, "p")?;
        let geometry = curve_geometry(c, s, curve)?;
        let numbers = number_reductions(c, &s.c, &p)?;
        let number = numbers
            .get(size(spec, "index")?)
            .ok_or_else(|| invalid("reduction index"))?;
        let r = construct_good_reduction(c, s, curve, &geometry, number)?;
        reductions.insert(key.clone(), Box::new(r));
    }
    Ok(&reductions[&key])
}

fn on_curve(
    v: &Value,
    kind: &str,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    orders: Orders<'_>,
    rest: &mut Rest,
    c: &mut Ctx,
) -> Res<Value> {
    let k = &s.c;
    let Rest { reductions, checks } = rest;
    let mut places = Places {
        s,
        orders,
        decompositions: BTreeMap::new(),
    };
    match kind {
        "places" => {
            let infinity = flag(v, "infinity")?;
            let input = cpoly(c, &s.chart_of(infinity).ring, field(v, "input")?)?;
            let d = decompose_places(c, s, orders, &input, infinity)?;
            enc_decomposition(c, k, &d)
        }
        "equal-places" => {
            let a = places.place(field(v, "a")?)?;
            let b = places.place(field(v, "b")?)?;
            Ok(Value::Bool(equal_places(c, s, &a, &b)?))
        }
        "evaluate" | "valuation" | "local-parameter" | "expansion" => {
            let p = places.place(field(v, "place")?)?;
            match kind {
                "evaluate" => {
                    let x = native(c, &s.owner, field(v, "value")?)?;
                    let r = evaluate_integral(c, s, curve, &p, &x)?;
                    enc_number(c, &p.residue.top(), &r)
                }
                "valuation" => {
                    let x = native(c, &s.owner, field(v, "value")?)?;
                    let r = valuation(c, s, curve, &p, &x)?;
                    enc_valuation(c, s, &r)
                }
                "local-parameter" => {
                    let r = local_parameter(c, s, curve, &p)?;
                    enc_local_parameter(c, s, &r)
                }
                _ => {
                    let x = native(c, &s.owner, field(v, "value")?)?;
                    let precision = str_of(v, "precision")?
                        .parse::<u64>()
                        .map_err(|_| invalid("precision"))?;
                    let r = expand(c, s, curve, &p, &x, precision)?;
                    enc_expansion(c, s, &r)
                }
            }
        }
        "power" => {
            let infinity = flag(v, "infinity")?;
            let a = rows(c, s.chart_of(infinity), field(v, "a")?)?;
            let ideal = alg_ideal::construct_ideal(&mut setup(), s, orders, infinity, &a)?;
            let r = alg_ideal::power_ideal(c, s, orders, &ideal, integer(v, "exponent")?)?;
            enc_power(c, k, &r)
        }
        "divisor" => {
            let input = places.entries(field(v, "input")?)?;
            let d = construct_divisor(c, s, &input)?;
            enc_divisor(c, k, &d)
        }
        "scale" => {
            let d = places.divisor(field(v, "divisor")?)?;
            let r = scale_divisor(c, s, &d, integer(v, "coefficient")?)?;
            enc_divisor(c, k, &r)
        }
        "add" | "equal-divisors" => {
            let a = places.divisor(field(v, "a")?)?;
            let b = places.divisor(field(v, "b")?)?;
            if kind == "add" {
                let r = add_divisors(c, s, &a, &b)?;
                return enc_divisor(c, k, &r);
            }
            Ok(Value::Bool(equal_divisors(c, s, &a, &b)?))
        }
        "principal" => {
            let x = native(c, &s.owner, field(v, "value")?)?;
            let r = principal_divisor(c, s, curve, &x)?;
            checks.run(|| check_norm_identity(curve, &r))?;
            enc_principal(c, s, &r)
        }
        "rr" | "rr-principality" => {
            let d = places.divisor(field(v, "divisor")?)?;
            if kind == "rr" {
                let r = riemann_roch(c, s, curve, &d)?;
                checks.run(|| check_weight_identity(s, curve, &r))?;
                return enc_rr(c, s, &r);
            }
            let r = decide_rr_principality(c, s, curve, &d)?;
            checks.run(|| check_weight_identity(s, curve, &r.space))?;
            enc_rr_principality(c, s, &r)
        }
        "rr-coordinates" | "projection" => {
            let d = places.divisor(field(v, "divisor")?)?;
            let space = riemann_roch(&mut setup(), s, curve, &d)?;
            checks.run(|| check_weight_identity(s, curve, &space))?;
            if kind == "rr-coordinates" {
                let x = native(c, &s.owner, field(v, "value")?)?;
                let r = riemann_roch_coordinates(c, s, curve, &space, &x)?;
                return enc_numbers(c, k, &r);
            }
            let list = field(v, "particular")?
                .as_array()
                .ok_or_else(|| missing("particular"))?;
            let particular = list.iter().map(|x| number(c, k, x)).collect::<Res<Vec<_>>>()?;
            let r = constant_projection(c, s, curve, &space, &particular)?;
            enc_projection(c, s, &r)
        }
        "canonical" => {
            let g = canonical_geometry(c, s, curve)?;
            checks.run(|| check_canonical_genus(s, curve, &g))?;
            enc_canonical(c, k, &g)
        }
        "geometry" => {
            let g = curve_geometry(c, s, curve)?;
            checks.run(|| check_canonical_genus(s, curve, &g.canonical))?;
            checks.run(|| check_weight_identity(s, curve, &g.global_functions))?;
            enc_geometry(c, s, &g)
        }
        "good-reduction" => {
            let excluded = match v.get("excluded") {
                Some(Value::Str(t)) => Some(t.parse::<u64>().map_err(|_| invalid("excluded"))?),
                _ => None,
            };
            let list = field(v, "additional")?
                .as_array()
                .ok_or_else(|| missing("additional"))?;
            let additional = list
                .iter()
                .map(|x| {
                    x.as_str()
                        .and_then(|t| t.parse::<u64>().ok())
                        .ok_or_else(|| invalid("additional"))
                })
                .collect::<Res<Vec<_>>>()?;
            let r = find_good_reduction(c, s, curve, excluded, &additional, &mut |_, _| Ok(()))?;
            checks.run(|| check_canonical_genus(s, curve, &r.geometry.canonical))?;
            checks.run(|| check_weight_identity(s, curve, &r.geometry.global_functions))?;
            enc_good_reduction(c, s, &r)
        }
        "integral-model" => {
            let p = places.place(field(v, "place")?)?;
            let r = reduction(reductions, v, s, curve)?;
            let expected = field(v, "expected")?;
            let infinity = flag(expected, "infinity")?;
            let order = r.model.view.order(infinity);
            let list = field(expected, "input")?.as_array().ok_or_else(|| missing("input"))?;
            let mut input = Vec::with_capacity(list.len());
            for row in list {
                let cells = row.as_array().ok_or_else(|| missing("row"))?;
                let mut out = Vec::with_capacity(cells.len());
                for x in cells {
                    out.push(fq_fraction(c, &r.number, &order.field, x)?);
                }
                input.push(out);
            }
            let ideal = reduced_curve::construct_ideal(&mut setup(), &r.model.view.algebra, order, &input)?;
            let m = place_integral_model(c, s, r, &p, &ideal)?;
            enc_integral_model(c, k, &r.number, &m)
        }
        "cantor-transport" | "cantor-class" | "cantor-principality" => {
            let Some(model) = try_ramified(&mut setup(), s, &curve.coordinates)? else {
                return fail(Code::InvalidInput, "no ramified model");
            };
            match kind {
                "cantor-transport" => {
                    let p = places.place(field(v, "place")?)?;
                    let r = transport_cantor_place(c, s, curve, &model, &p)?;
                    enc_cantor_transport(c, s, &r)
                }
                "cantor-class" => {
                    let d = places.divisor(field(v, "divisor")?)?;
                    let r = reduce_cantor_divisor(c, s, curve, &model, &d)?;
                    enc_cantor_class(c, s, &r)
                }
                _ => {
                    let d = places.divisor(field(v, "divisor")?)?;
                    let r = decide_cantor_principality(c, s, curve, &model, &d)?;
                    enc_decision(c, &r, &|c, x| enc_cantor_class(c, s, x))
                }
            }
        }
        "balanced-model" | "balanced-transport" | "balanced-class" | "balanced-principality" | "pell-unit" => {
            let Some(split) = try_split(&mut setup(), s, &curve.coordinates)? else {
                return fail(Code::InvalidInput, "no split model");
            };
            if kind == "balanced-model" {
                let m = balanced_curve_model(c, s, &split)?;
                return enc_balanced_model(k, &m);
            }
            if kind == "pell-unit" {
                let bound = big(&mut setup(), v, "bound")?;
                let pell = solve_pell(&mut setup(), &s.scalar.ring, &split.model.polynomial, &bound)?;
                let r = pell_unit(c, s, &split, &pell)?;
                return enc_pell_unit(c, s, &r);
            }
            let source = balanced_curve_model(&mut setup(), s, &split)?;
            if kind == "balanced-transport" {
                let p = places.place(field(v, "place")?)?;
                let r = transport_balanced_place(c, s, curve, &source, &p)?;
                return enc_balanced_transport(c, s, &r);
            }
            let d = places.divisor(field(v, "divisor")?)?;
            if kind == "balanced-class" {
                let r = reduce_balanced_divisor(c, s, curve, &source, &d)?;
                return enc_balanced_class(c, s, &r);
            }
            let r = decide_balanced_principality(c, s, curve, &source, &d)?;
            enc_decision(c, &r, &|c, x| enc_balanced_class(c, s, x))
        }
        "infinity-principality" => {
            let d = places.divisor(field(v, "divisor")?)?;
            match try_decide_infinity_principality(c, s, curve, &d)? {
                Some(r) => enc_infinity_principality(c, s, &r),
                None => Ok(Value::Null),
            }
        }
        other => fail(Code::InvalidInput, &format!("unknown kind {other}")),
    }
}
