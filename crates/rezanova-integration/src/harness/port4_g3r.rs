// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G3's recorded vectors (`tests/vectors/port4-g3r.jsonl`, written by
//! `tools/integration-port/vectors-port4-g3r.mjs` from TypeScript solving G0's 47 saved problems once each with G3's
//! entry points recorded): orders, maximality, models, Hess's spaces, ideals, places, divisors, valuations,
//! Riemann–Roch spaces, classes and divisor orders, each rebuilt from plain inputs and compared with TypeScript's
//! answer, or its failure, with the outcomes of [`super::port4_g2a`].

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::contract::json::{self, Value};
use crate::execution::{Ctx, Limits, Res};
use crate::fq::{Fq, FqE};
use crate::fq_factor::FqFactorization;
use crate::fq_hess::{HessSpace, solve_hess};
use crate::fq_lattice::normalize_local;
use crate::fq_lattice::{FqFrac, FqLattice, lattice};
use crate::harness::R;
use crate::harness::port4_g2a::{BOUNDS, Tally, array_of, compare, text_of};
use crate::harness::port4_g3::{Codec, big, fraction_matrix, same_rows, setup, tower};
use crate::poly::{Poly, PolyRing};
use crate::reduced_class::{ClassRepresentative, IdealPair, add_classes, class_equality, divisor_order, reduce_class};
use crate::reduced_curve::{
    CurveAlgebra, CurveIdeal, CurveOrder, CurveView, chart_field, construct_ideal, construct_order, invert_ideal,
    multiply_ideals, power_ideal,
};
use crate::reduced_divisor::{Divisor, DivisorEntry, construct_divisor, valuation};
use crate::reduced_model::construct_model;
use crate::reduced_normality::certify_maximality;
use crate::reduced_place::{Place, PlaceDecomposition, decompose_places};
use crate::reduced_rr::riemann_roch;
use alloc::rc::Rc;

/// Replays every vector; the tally, or the first disagreement.
pub fn replay_port4_g3r(text: &str) -> R<Tally> {
    let mut tally = Tally::default();
    for (number, line) in text.lines().enumerate() {
        let v = json::parse(line, BOUNDS).map_err(|e| format!("vector {}: {e}", number + 1))?;
        one(&v, &mut tally).map_err(|e| format!("vector {} ({}): {e}", number + 1, text_of(&v, "k").unwrap_or("?")))?;
    }
    Ok(tally)
}

/// The curve's fields and the decoders built on them.
pub(crate) struct Setting {
    pub(crate) constants: Fq,
    pub(crate) x: FqFrac,
    pub(crate) u: FqFrac,
}

impl Setting {
    pub(crate) fn of(v: &Value) -> R<Setting> {
        let constants = tower(v)?;
        Ok(Setting {
            x: chart_field(&constants, "x").map_err(|e| e.to_string())?,
            u: chart_field(&constants, "u").map_err(|e| e.to_string())?,
            constants,
        })
    }

    pub(crate) fn chart(&self, infinity: bool) -> &FqFrac {
        if infinity { &self.u } else { &self.x }
    }

    pub(crate) fn algebra(&self, c: &mut Ctx, v: &Value) -> R<CurveAlgebra> {
        let curve = v.get("curve").ok_or("curve")?;
        let ring = PolyRing::new(self.x.clone(), "y").map_err(|e| e.to_string())?;
        let rel = self.x.poly(c, &ring, curve.get("rel").ok_or("relation")?)?;
        CurveAlgebra::new(self.constants.clone(), self.x.clone(), ring, rel).map_err(|e| e.to_string())
    }

    pub(crate) fn lattice(&self, c: &mut Ctx, infinity: bool, input: &Value) -> R<FqLattice> {
        let f = self.chart(infinity);
        let rows = fraction_matrix(c, f, input)?;
        let n = rows.first().map(Vec::len).unwrap_or(0);
        lattice(c, f, &rows, n).map_err(|e| e.to_string())
    }

    pub(crate) fn order(&self, c: &mut Ctx, algebra: &CurveAlgebra, infinity: bool, input: &Value) -> R<CurveOrder> {
        let l = self.lattice(c, infinity, input)?;
        construct_order(c, algebra, infinity, self.chart(infinity), &l).map_err(|e| e.to_string())
    }

    pub(crate) fn view(&self, c: &mut Ctx, v: &Value) -> R<CurveView> {
        let algebra = self.algebra(c, v)?;
        let curve = v.get("curve").ok_or("curve")?;
        let finite = self.order(c, &algebra, false, curve.get("finite").ok_or("finite order")?)?;
        let infinity = self.order(c, &algebra, true, curve.get("infinity").ok_or("infinity order")?)?;
        let genus = big(text_of(curve, "genus")?)?.to_u64().ok_or("genus")?;
        Ok(CurveView {
            algebra,
            finite,
            infinity,
            genus,
        })
    }

    /// An ideal with its own order (the order's lattice rows travel with it).
    pub(crate) fn ideal(&self, c: &mut Ctx, algebra: &CurveAlgebra, v: &Value) -> R<(CurveOrder, CurveIdeal)> {
        let infinity = v.get("inf").and_then(as_bool).ok_or("ideal chart")?;
        let order = self.order(c, algebra, infinity, v.get("order").ok_or("ideal order")?)?;
        let rows = fraction_matrix(c, self.chart(infinity), v.get("input").ok_or("ideal rows")?)?;
        let ideal = construct_ideal(c, algebra, &order, &rows).map_err(|e| e.to_string())?;
        Ok((order, ideal))
    }
}

pub(crate) fn as_bool(v: &Value) -> Option<bool> {
    match v {
        Value::Bool(b) => Some(*b),
        _ => None,
    }
}

fn run() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 50,
        allocation: 1 << 50,
    })
}

fn same_poly_matrix(c: &mut Ctx, f: &Fq, m: &[Vec<Poly<FqE>>], v: &Value) -> R<bool> {
    same_rows(v, m, |p, cell| f.same_poly(c, p, cell))
}

fn same_hess(c: &mut Ctx, f: &FqFrac, h: &HessSpace, v: &Value) -> R<bool> {
    let weights = array_of(v, "weights")?;
    Ok(weights.len() == h.weights.len()
        && weights.iter().zip(&h.weights).all(|(a, b)| a.as_int() == Some(*b))
        && same_rows(v.get("reduced").ok_or("reduced")?, &h.reduced, |e, cell| {
            f.same(c, e, cell)
        })?
        && same_poly_matrix(
            c,
            &f.ring.base,
            &h.transformation,
            v.get("transformation").ok_or("transformation")?,
        )?
        && same_rows(v.get("basis").ok_or("basis")?, &h.basis, |e, cell| f.same(c, e, cell))?)
}

fn same_basis(c: &mut Ctx, f: &FqFrac, ideal: &CurveIdeal, v: &Value) -> R<bool> {
    same_rows(v.get("basis").ok_or("basis")?, &ideal.lattice.basis, |e, cell| {
        f.same(c, e, cell)
    })
}

fn same_places(c: &mut Ctx, s: &Setting, d: &PlaceDecomposition, v: &Value) -> R<bool> {
    let Some(first) = d.places.first() else {
        return Ok(false);
    };
    let base = &first.algebra.base;
    let FqFactorization::Factors { factors, .. } = &first.algebra.factors else {
        return Ok(false);
    };
    let expected = array_of(v, "factors")?;
    let places = array_of(v, "places")?;
    if text_of(v, "seed")? != first.algebra.seed.to_string_decimal()
        || !base.same_poly(c, &first.algebra.relation, v.get("relation").ok_or("relation")?)?
        || expected.len() != factors.len()
        || places.len() != d.places.len()
    {
        return Ok(false);
    }
    for (g, item) in factors.iter().zip(expected) {
        if text_of(item, "m")? != g.multiplicity.to_string()
            || !base.same_poly(c, &g.polynomial, item.get("p").ok_or("factor")?)?
        {
            return Ok(false);
        }
    }
    let f = s.chart(d.infinity);
    for (p, item) in d.places.iter().zip(places) {
        if text_of(item, "ramification")? != p.ramification.to_string()
            || text_of(item, "residueDegree")? != p.residue_degree.to_string()
            || text_of(item, "degree")? != p.degree.to_string()
            || !same_rows(item.get("ideal").ok_or("ideal")?, &p.ideal.lattice.basis, |e, cell| {
                f.same(c, e, cell)
            })?
        {
            return Ok(false);
        }
    }
    Ok(true)
}

fn one(v: &Value, tally: &mut Tally) -> R<()> {
    let kind = text_of(v, "k")?;
    let s = Setting::of(v)?;
    let mut c = setup();
    let out = v.get("out").ok_or("out")?;
    let arg = |k: &str| v.get(k).ok_or_else(|| format!("argument {k}"));
    let mut r = run();
    match kind {
        "order" => {
            let algebra = s.algebra(&mut c, v)?;
            let infinity = as_bool(arg("a")?).ok_or("chart")?;
            let l = s.lattice(&mut c, infinity, arg("b")?.get("input").ok_or("lattice")?)?;
            let got = construct_order(&mut r, &algebra, infinity, s.chart(infinity), &l);
            compare(got, out, tally, |o, ok| {
                let f = s.chart(infinity);
                let tables = array_of(ok, "multiplication")?;
                let mut fine = tables.len() == o.multiplication.len();
                for (m, item) in o.multiplication.iter().zip(tables) {
                    fine = fine && same_poly_matrix(&mut c, &s.constants, m, item)?;
                }
                let traces = array_of(ok, "traces")?;
                fine = fine && traces.len() == o.traces.len();
                for (t, item) in o.traces.iter().zip(traces) {
                    fine = fine && s.constants.same_poly(&mut c, t, item)?;
                }
                Ok(fine
                    && same_rows(ok.get("gram").ok_or("gram")?, &o.gram, |e, cell| {
                        f.same(&mut c, e, cell)
                    })?
                    && s.constants
                        .same_poly(&mut c, &o.discriminant, ok.get("discriminant").ok_or("discriminant")?)?)
            })
        }
        "maximality" => {
            let algebra = s.algebra(&mut c, v)?;
            let a = arg("a")?;
            let infinity = a.get("inf").and_then(as_bool).ok_or("chart")?;
            let order = s.order(
                &mut c,
                &algebra,
                infinity,
                a.get("lat").and_then(|l| l.get("input")).ok_or("order lattice")?,
            )?;
            let got = certify_maximality(&mut r, &algebra, &order);
            compare(got, out, tally, |_, ok| Ok(ok.as_str() == Some("maximal")))
        }
        "hess" => {
            let (a, b) = (arg("a")?, arg("b")?);
            let finite = s.lattice(&mut c, false, a.get("input").ok_or("finite lattice")?)?;
            let infinity = s.lattice(&mut c, true, b.get("input").ok_or("infinity lattice")?)?;
            let got = solve_hess(&mut r, &s.x, &finite, &s.u, &infinity);
            compare(got, out, tally, |h, ok| same_hess(&mut c, &s.x, h, ok))
        }
        "ideal" => {
            let algebra = s.algebra(&mut c, v)?;
            let a = arg("a")?;
            let infinity = a.get("inf").and_then(as_bool).ok_or("chart")?;
            let order = s.order(
                &mut c,
                &algebra,
                infinity,
                a.get("lat").and_then(|l| l.get("input")).ok_or("order lattice")?,
            )?;
            let rows = fraction_matrix(&mut c, s.chart(infinity), arg("b")?)?;
            let got = construct_ideal(&mut r, &algebra, &order, &rows);
            compare(got, out, tally, |i, ok| same_basis(&mut c, s.chart(infinity), i, ok))
        }
        "multiply" | "invert" | "power" => {
            let algebra = s.algebra(&mut c, v)?;
            let (order, a) = s.ideal(&mut c, &algebra, arg("a")?)?;
            let got: Res<CurveIdeal> = match kind {
                "multiply" => {
                    let (_, b) = s.ideal(&mut c, &algebra, arg("b")?)?;
                    multiply_ideals(&mut r, &algebra, &order, &a, &b)
                }
                "invert" => invert_ideal(&mut r, &algebra, &order, &a).map(|i| i.result),
                _ => {
                    let e = big(arg("b")?.as_str().ok_or("exponent")?)?;
                    power_ideal(&mut r, &algebra, &order, &a, &e)
                }
            };
            compare(got, out, tally, |i, ok| {
                same_basis(&mut c, s.chart(order.infinity), i, ok)
            })
        }
        "model" => {
            let algebra = s.algebra(&mut c, v)?;
            let finite = s.order(
                &mut c,
                &algebra,
                false,
                arg("a")?
                    .get("lat")
                    .and_then(|l| l.get("input"))
                    .ok_or("finite order")?,
            )?;
            let infinity = s.order(
                &mut c,
                &algebra,
                true,
                arg("b")?
                    .get("lat")
                    .and_then(|l| l.get("input"))
                    .ok_or("infinity order")?,
            )?;
            let got = (|| {
                let fm = certify_maximality(&mut r, &algebra, &finite)?;
                let im = certify_maximality(&mut r, &algebra, &infinity)?;
                construct_model(&mut r, &algebra, &finite, &infinity, fm, im)
            })();
            compare(got, out, tally, |m, ok| {
                Ok(text_of(ok, "genus")? == m.view.genus.to_string()
                    && same_rows(ok.get("toFinite").ok_or("toFinite")?, &m.to_finite, |e, cell| {
                        s.x.same(&mut c, e, cell)
                    })?
                    && same_rows(ok.get("toInfinity").ok_or("toInfinity")?, &m.to_infinity, |e, cell| {
                        s.u.same(&mut c, e, cell)
                    })?
                    && same_hess(&mut c, &s.x, &m.global_functions, ok.get("global").ok_or("global")?)?)
            })
        }
        "places" => {
            let view = s.view(&mut c, v)?;
            let infinity = as_bool(arg("b")?).ok_or("chart")?;
            let prime = s.constants.poly(&mut c, &s.chart(infinity).ring, arg("a")?)?;
            let got = decompose_places(&mut r, &view, &prime, infinity);
            compare(got, out, tally, |d, ok| same_places(&mut c, &s, d, ok))
        }
        _ => curve_kind(kind, &s, v, out, tally, &mut c, &mut r),
    }
}

/// Places, divisors, values and classes of one curve, decoded once.
struct Curve<'a> {
    s: &'a Setting,
    view: CurveView,
    places: Vec<(bool, Poly<FqE>, PlaceDecomposition)>,
}

impl Curve<'_> {
    fn place(&mut self, c: &mut Ctx, v: &Value) -> R<Rc<Place>> {
        let infinity = v.get("inf").and_then(as_bool).ok_or("place chart")?;
        let prime = self
            .s
            .constants
            .poly(c, &self.s.chart(infinity).ring, v.get("prime").ok_or("place prime")?)?;
        let index = v.get("index").and_then(Value::as_int).ok_or("place index")? as usize;
        let at = match self.places.iter().position(|(i, p, _)| *i == infinity && *p == prime) {
            Some(at) => at,
            None => {
                let d = decompose_places(c, &self.view, &prime, infinity).map_err(|e| e.to_string())?;
                self.places.push((infinity, prime, d));
                self.places.len() - 1
            }
        };
        let place = self.places[at].2.places.get(index).ok_or("place index")?;
        Ok(Rc::new(place.clone()))
    }

    fn entries(&mut self, c: &mut Ctx, v: &Value) -> R<Vec<DivisorEntry>> {
        let items = v.as_array().ok_or("divisor")?;
        let mut out = Vec::with_capacity(items.len());
        for item in items {
            let place = self.place(c, item.get("place").ok_or("entry place")?)?;
            let coefficient = big(item.get("coefficient").and_then(Value::as_str).ok_or("coefficient")?)?;
            out.push(DivisorEntry { place, coefficient });
        }
        Ok(out)
    }

    fn divisor(&mut self, c: &mut Ctx, v: &Value) -> R<Divisor> {
        let entries = self.entries(c, v)?;
        construct_divisor(c, &self.view, &entries).map_err(|e| e.to_string())
    }

    fn value(&self, c: &mut Ctx, v: &Value) -> R<Vec<crate::fq_lattice::FqFraction>> {
        let items = v.as_array().ok_or("value")?;
        let mut out = Vec::with_capacity(items.len());
        for item in items {
            out.push(self.s.x.decode(c, item)?);
        }
        self.view.algebra.make(c, out).map_err(|e| e.to_string())
    }

    fn ideal(&self, c: &mut Ctx, v: &Value) -> R<CurveIdeal> {
        let infinity = v.get("inf").and_then(as_bool).ok_or("ideal chart")?;
        let rows = fraction_matrix(c, self.s.chart(infinity), v.get("input").ok_or("ideal rows")?)?;
        construct_ideal(c, &self.view.algebra, self.view.order(infinity), &rows).map_err(|e| e.to_string())
    }

    fn pair(&self, c: &mut Ctx, v: &Value) -> R<IdealPair> {
        Ok(IdealPair {
            finite: self.ideal(c, v.get("finite").ok_or("finite ideal")?)?,
            infinity: self.ideal(c, v.get("infinity").ok_or("infinity ideal")?)?,
            degree: big(v.get("degree").and_then(Value::as_str).ok_or("degree")?)?,
        })
    }

    fn class(&mut self, c: &mut Ctx, v: &Value) -> R<ClassRepresentative> {
        let pair = self.pair(c, v)?;
        let local =
            normalize_local(c, &self.view.infinity.field, &pair.infinity.lattice.basis).map_err(|e| e.to_string())?;
        Ok(ClassRepresentative {
            input: self.divisor(c, v.get("input").ok_or("class input")?)?,
            anchor: self.divisor(c, v.get("anchor").ok_or("class anchor")?)?,
            infinity_raw: pair.infinity.clone(),
            infinity_local: local,
            finite: pair.finite,
            infinity: pair.infinity,
            degree: pair.degree,
            witness: self.value(c, v.get("witness").ok_or("class witness")?)?,
            parents: None,
        })
    }
}

fn same_place(p: &Place, v: &Value, c: &mut Ctx, s: &Setting) -> R<bool> {
    Ok(v.get("inf").and_then(as_bool) == Some(p.infinity)
        && v.get("index").and_then(Value::as_int) == Some(p.index as i64)
        && s.constants.same_poly(c, &p.prime, v.get("prime").ok_or("prime")?)?)
}

fn same_value(c: &mut Ctx, s: &Setting, x: &[crate::fq_lattice::FqFraction], v: &Value) -> R<bool> {
    let items = v.as_array().ok_or("value")?;
    if items.len() != x.len() {
        return Ok(false);
    }
    for (e, item) in x.iter().zip(items) {
        if !s.x.same(c, e, item)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn same_class(c: &mut Ctx, s: &Setting, x: &ClassRepresentative, v: &Value) -> R<bool> {
    Ok(text_of(v, "degree")? == x.degree.to_string_decimal()
        && same_value(c, s, &x.witness, v.get("witness").ok_or("witness")?)?
        && same_rows(v.get("finite").ok_or("finite")?, &x.finite.lattice.basis, |e, cell| {
            s.x.same(c, e, cell)
        })?
        && same_rows(
            v.get("infinity").ok_or("infinity")?,
            &x.infinity.lattice.basis,
            |e, cell| s.u.same(c, e, cell),
        )?)
}

fn curve_kind(kind: &str, s: &Setting, v: &Value, out: &Value, tally: &mut Tally, c: &mut Ctx, r: &mut Ctx) -> R<()> {
    let view = s.view(c, v)?;
    let mut k = Curve {
        s,
        view,
        places: Vec::new(),
    };
    let arg = |key: &str| v.get(key).ok_or_else(|| format!("argument {key}"));
    match kind {
        "divisor" => {
            let entries = k.entries(c, arg("a")?)?;
            let got = construct_divisor(r, &k.view, &entries);
            compare(got, out, tally, |d, ok| {
                let expected = array_of(ok, "entries")?;
                let mut fine =
                    text_of(ok, "degree")? == d.degree.to_string_decimal() && expected.len() == d.entries.len();
                for (e, item) in d.entries.iter().zip(expected) {
                    fine = fine
                        && text_of(item, "coefficient")? == e.coefficient.to_string_decimal()
                        && same_place(&e.place, item.get("place").ok_or("place")?, c, s)?;
                }
                Ok(fine)
            })
        }
        "valuation" => {
            let place = k.place(c, arg("a")?)?;
            let value = k.value(c, arg("b")?)?;
            let got = valuation(r, &k.view, &place, &value);
            compare(got, out, tally, |x, ok| {
                Ok(text_of(ok, "value")? == x.value.to_string_decimal()
                    && text_of(ok, "integralOrder")? == x.integral_order.to_string_decimal())
            })
        }
        "rr" => {
            let d = k.divisor(c, arg("a")?)?;
            let got = riemann_roch(r, &k.view, &d);
            compare(got, out, tally, |x, ok| {
                let basis = array_of(ok, "basis")?;
                let mut fine = ok.get("dimension").and_then(Value::as_int) == Some(x.basis.len() as i64)
                    && basis.len() == x.basis.len();
                for (b, item) in x.basis.iter().zip(basis) {
                    fine = fine && same_value(c, s, b, item)?;
                }
                Ok(fine && same_hess(c, &s.x, &x.hess, ok.get("hess").ok_or("hess")?)?)
            })
        }
        "reduce" => {
            let anchor = k.divisor(c, arg("a")?)?;
            let input = k.divisor(c, arg("b")?)?;
            let got = reduce_class(r, &k.view, &anchor, &input);
            compare(got, out, tally, |x, ok| same_class(c, s, x, ok))
        }
        "add" => {
            let left = k.class(c, arg("a")?)?;
            let right = k.class(c, arg("b")?)?;
            let got = add_classes(r, &k.view, &left, &right);
            compare(got, out, tally, |x, ok| same_class(c, s, x, ok))
        }
        "equality" => {
            let left = k.pair(c, arg("a")?)?;
            let right = k.pair(c, arg("b")?)?;
            let got = class_equality(r, &k.view, &left, &right);
            compare(got, out, tally, |x, ok| {
                let kind = if x.witness.is_some() { "equivalent" } else { "distinct" };
                Ok(text_of(ok, "kind")? == kind
                    && match (&x.witness, ok.get("witness")) {
                        (Some(w), Some(item)) if item.as_array().is_some() => same_value(c, s, w, item)?,
                        (None, Some(Value::Null)) | (None, None) => true,
                        _ => false,
                    })
            })
        }
        "divorder" => {
            let d = k.divisor(c, arg("a")?)?;
            let got = divisor_order(r, &k.view, &d);
            compare(got, out, tally, |x, ok| {
                let factors = array_of(ok, "factors")?;
                let mut fine = text_of(ok, "order")? == x.order.to_string_decimal()
                    && text_of(ok, "searchMultiple")? == x.search_multiple.to_string_decimal()
                    && factors.len() == x.factors.len();
                for ((p, m), item) in x.factors.iter().zip(factors) {
                    fine = fine
                        && text_of(item, "prime")? == p.to_string_decimal()
                        && text_of(item, "multiplicity")? == m.to_string_decimal();
                }
                Ok(fine)
            })
        }
        other => Err(format!("unknown kind {other}")),
    }
}

/// The vectors of one kind, for focused tests.
pub fn only(text: &str, kind: &str) -> String {
    let marker = format!("\"k\":\"{kind}\"");
    text.lines()
        .filter(|l| l.contains(&marker))
        .map(|l| format!("{l}\n"))
        .collect()
}
