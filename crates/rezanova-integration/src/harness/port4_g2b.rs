// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G2b's vectors (`tests/vectors/port4-g2b.jsonl`, written by `tools/integration-port/vectors-port4-g2b.mjs`
//! from G0's capture of the frozen TypeScript kernel's tests): factorization over towers, translation, norms, scalar
//! and polynomial resultants, evaluation and specialization, small matrices, derivatives and tower checks, each
//! replayed under the captured limits and compared with TypeScript's answer, with the outcomes of
//! [`super::port4_g2a`]; vectors marked `skip` are counted by kind only.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::alg_derivative::{DerivationBase, DerivativeKind, differentiate};
use crate::alg_factor::{TragerBase, check_level, factor, translate, verify_factorization};
use crate::alg_matrix::{Inversion, invert, multiply, transpose};
use crate::algebraic::{Alg, AlgebraicTower, RationalFunctions};
use crate::contract::json::{self, Value};
use crate::execution::{Ctx, Res};
use crate::field::{RationalField, Ring};
use crate::harness::R;
use crate::harness::port4_g2a::{
    BOUNDS, Decode, Tally, array_of, build, compare, function, limits, polynomial, rational, text_of, value,
};
use crate::nf_norm::{
    produce_norm, produce_polynomial_resultant, specialize, verify_norm, verify_polynomial_resultant,
};
use crate::nf_proof::{FactorRoute, ResultantProof};
use crate::nf_resultant::number_field_resultant;
use crate::poly::{Poly, PolyRing};
use crate::rational::Rational;

/// The replay's tally: [`Tally`] plus the vectors counted by kind only.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct G2bTally {
    /// The compared outcomes.
    pub compared: Tally,
    /// Vectors counted by kind only (`skip`).
    pub skipped: usize,
}

impl G2bTally {
    /// `identical better both-stop skipped`, the counts `records-digest.txt` pins.
    pub fn summary(&self) -> String {
        format!(
            "{} {} {} {}",
            self.compared.identical, self.compared.better, self.compared.both_stop, self.skipped
        )
    }
}

/// Replays every vector; the tally, or the first disagreement.
pub fn replay_port4_g2b(text: &str) -> R<G2bTally> {
    let mut tally = G2bTally::default();
    for (number, line) in text.lines().enumerate() {
        let v = json::parse(line, BOUNDS).map_err(|e| format!("vector {}: {e}", number + 1))?;
        one(&v, &mut tally).map_err(|e| format!("vector {} ({}): {e}", number + 1, text_of(&v, "k").unwrap_or("?")))?;
    }
    Ok(tally)
}

fn one(v: &Value, tally: &mut G2bTally) -> R<()> {
    if v.get("skip").is_some() {
        tally.skipped += 1;
        return Ok(());
    }
    let kind = text_of(v, "k")?;
    match text_of(v, "base")? {
        "Q" if kind == "sres" => scalar_resultant(v, &mut tally.compared),
        "Q" => replay(RationalField, v, kind, &mut tally.compared, &rational, true),
        "Qx" => {
            let qx = RationalFunctions::new(&mut super::ctx()).map_err(|e| e.reason)?;
            let decode = |c: &mut Ctx, v: &Value| function(c, &qx, v);
            replay(qx.clone(), v, kind, &mut tally.compared, &decode, false)
        }
        other => Err(format!("unknown base {other}")),
    }
}

fn get<'a>(v: &'a Value, key: &str) -> R<&'a Value> {
    v.get(key).ok_or_else(|| format!("no {key}"))
}

/// A matrix of values of height h.
fn matrix<B: TragerBase>(
    c: &mut Ctx,
    t: &AlgebraicTower<B>,
    h: usize,
    v: &Value,
    d: Decode<'_, B::E>,
) -> R<Vec<Vec<Alg<B::E>>>> {
    let rows = v.as_array().ok_or("matrix")?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let mut r = Vec::new();
        for x in row.as_array().ok_or("matrix row")? {
            r.push(value(c, t, h, x, d).map_err(|e| e.reason)?);
        }
        out.push(r);
    }
    Ok(out)
}

/// A polynomial in t whose coefficients are polynomials in y over the field of height h.
fn bivariate<B: TragerBase>(
    c: &mut Ctx,
    t: &AlgebraicTower<B>,
    h: usize,
    v: &Value,
    d: Decode<'_, B::E>,
) -> R<Poly<Poly<Alg<B::E>>>> {
    let inner = t.ring(h, "y").map_err(|e| e.reason)?;
    let outer = PolyRing::new(inner, "t").map_err(|e| e.reason)?;
    let mut cs = Vec::new();
    for x in v.as_array().ok_or("bivariate")? {
        cs.push(polynomial(c, t, h, x, d).map_err(|e| e.reason)?);
    }
    outer.make(c, cs).map_err(|e| e.reason)
}

/// A scalar resultant over Q or a number field, with TypeScript's method class: boundary, a common factor (zero), or
/// a nonzero resultant (TypeScript's Sylvester LU).
fn scalar_resultant(v: &Value, tally: &mut Tally) -> R<()> {
    let d: Decode<'_, Rational> = &rational;
    let Some(tower) = build(RationalField, v, d)? else {
        return Err(String::from("a tower that needs a later gate"));
    };
    let h = tower.height();
    let c = &mut super::ctx();
    let ring = tower.ring(h, "x").map_err(|e| e.reason)?;
    let a = polynomial(c, &tower, h, get(v, "a")?, d).map_err(|e| e.reason)?;
    let b = polynomial(c, &tower, h, get(v, "b")?, d).map_err(|e| e.reason)?;
    let op = &mut Ctx::new(limits(v)?);
    let got = number_field_resultant(op, &ring, &a, &b);
    let k = tower.top();
    compare(got, get(v, "out")?, tally, |res, ok| {
        let expected = value(&mut super::ctx(), &tower, h, get(ok, "resultant")?, d).map_err(|e| e.reason)?;
        let boundary = matches!(res.proof, ResultantProof::Boundary);
        let class = match text_of(ok, "method")? {
            "boundary" => boundary,
            "common-factor" => !boundary && k.is_zero(&res.resultant),
            _ => !boundary && !k.is_zero(&res.resultant),
        };
        Ok(res.resultant == expected && class)
    })
}

fn route_name(route: FactorRoute) -> &'static str {
    match route {
        FactorRoute::Linear => "linear",
        FactorRoute::Base => "base",
        // TypeScript reaches the deflated route's answer by Trager's norms.
        FactorRoute::Algebraic | FactorRoute::Deflated => "algebraic",
    }
}

#[allow(clippy::too_many_lines)]
fn replay<B: TragerBase + DerivationBase>(
    base: B,
    v: &Value,
    kind: &str,
    tally: &mut Tally,
    d: Decode<'_, B::E>,
    number_field: bool,
) -> R<()> {
    let Some(tower) = build(base, v, d)? else {
        return Err(String::from("a tower that needs a later gate"));
    };
    let h = tower.height();
    let op = &mut Ctx::new(limits(v)?);
    let out = get(v, "out")?;
    let c = &mut super::ctx();
    let r = tower.ring(h, "x").map_err(|e| e.reason)?;
    let poly = |c: &mut Ctx, x: &Value| polynomial(c, &tower, h, x, d).map_err(|e| e.reason);
    let below = |c: &mut Ctx, x: &Value| polynomial(c, &tower, h.saturating_sub(1), x, d).map_err(|e| e.reason);
    let element = |c: &mut Ctx, x: &Value| value(c, &tower, h, x, d).map_err(|e| e.reason);
    match kind {
        "factor" => {
            let a = poly(c, get(v, "a")?)?;
            let got = factor(op, &tower, h, &a).and_then(|f| {
                if let Some(f) = &f {
                    verify_factorization(op, &tower, h, &a, f)?;
                }
                Ok(f)
            });
            compare(got, out, tally, |f, ok| match (f, ok) {
                (None, Value::Null) => Ok(true),
                (Some(f), Value::Object(_)) => {
                    let c = &mut super::ctx();
                    let factors = array_of(ok, "factors")?;
                    let mut same = text_of(ok, "route")? == route_name(f.route)
                        && f.unit == element(c, get(ok, "unit")?)?
                        && factors.len() == f.factors.len();
                    for (expected, (p, m)) in factors.iter().zip(&f.factors) {
                        let pair = expected.as_array().ok_or("factor pair")?;
                        same = same && *p == poly(c, &pair[0])? && pair[1].as_str() == Some(m.to_string().as_str());
                    }
                    Ok(same)
                }
                _ => Ok(false),
            })
        }
        "translate" => {
            let a = poly(c, get(v, "a")?)?;
            let shift = element(c, get(v, "shift")?)?;
            let got = translate(op, &r, &a, &shift);
            compare(got, out, tally, |p, ok| Ok(*p == poly(&mut super::ctx(), ok)?))
        }
        "norm" => {
            let a = poly(c, get(v, "a")?)?;
            let got = produce_norm(op, &tower, h, &a, &mut |c, ring, a, b| B::resultant(c, ring, a, b)).and_then(|n| {
                verify_norm(op, &tower, h, &a, &n, &mut |c, ring, a, b, p| {
                    B::check_resultant(c, ring, a, b, p)
                })?;
                Ok(n)
            });
            compare(got, out, tally, |n, ok| Ok(n.value == below(&mut super::ctx(), ok)?))
        }
        "pres" => {
            let (a, b) = (
                bivariate(c, &tower, h, get(v, "a")?, d)?,
                bivariate(c, &tower, h, get(v, "b")?, d)?,
            );
            let inner = tower.ring(h, "y").map_err(|e| e.reason)?;
            let scalar = tower.ring(h, "t").map_err(|e| e.reason)?;
            let got = produce_polynomial_resultant(op, &inner, &scalar, &a, &b, &mut |c, ring, a, b| {
                B::resultant(c, ring, a, b)
            })
            .and_then(|p| {
                verify_polynomial_resultant(op, &inner, &scalar, &a, &b, &p, &mut |c, ring, a, b, x| {
                    B::check_resultant(c, ring, a, b, x)
                })?;
                Ok(p)
            });
            compare(got, out, tally, |p, ok| Ok(p.resultant == poly(&mut super::ctx(), ok)?))
        }
        "eval" => {
            let a = poly(c, get(v, "a")?)?;
            let point = element(c, get(v, "point")?)?;
            let got = r.evaluate(op, &a, &point);
            compare(got, out, tally, |x, ok| Ok(*x == element(&mut super::ctx(), ok)?))
        }
        "spec" => {
            let a = bivariate(c, &tower, h, get(v, "a")?, d)?;
            let inner = tower.ring(h, "y").map_err(|e| e.reason)?;
            let scalar = tower.ring(h, "t").map_err(|e| e.reason)?;
            let point = crate::integer::iparse(c, get(v, "point")?.as_str().ok_or("point")?).map_err(|e| e.reason)?;
            let got = tower
                .top()
                .of_integer(op, &point)
                .and_then(|y| specialize(op, &inner, &scalar, &a, &y));
            compare(got, out, tally, |p, ok| Ok(*p == poly(&mut super::ctx(), ok)?))
        }
        "inv" => {
            let m = matrix(c, &tower, h, get(v, "m")?, d)?;
            let got = invert(op, &tower.top(), &m);
            compare(got, out, tally, |inv, ok| match (inv, ok) {
                (Inversion::Singular { .. }, Value::Null) => Ok(true),
                (Inversion::Inverse { inverse, .. }, Value::Array(_)) => {
                    Ok(*inverse == matrix(&mut super::ctx(), &tower, h, ok, d)?)
                }
                _ => Ok(false),
            })
        }
        "mul" => {
            let (m, n) = (
                matrix(c, &tower, h, get(v, "m")?, d)?,
                matrix(c, &tower, h, get(v, "n")?, d)?,
            );
            let columns = get(v, "columns")?.as_int().ok_or("columns")? as usize;
            let got = multiply(op, &tower.top(), &m, &n, columns);
            compare(got, out, tally, |p, ok| {
                Ok(*p == matrix(&mut super::ctx(), &tower, h, ok, d)?)
            })
        }
        "transpose" => {
            let m = matrix(c, &tower, h, get(v, "m")?, d)?;
            let columns = get(v, "columns")?.as_int().ok_or("columns")? as usize;
            let got = transpose(op, &m, columns);
            compare(got, out, tally, |p, ok| {
                Ok(*p == matrix(&mut super::ctx(), &tower, h, ok, d)?)
            })
        }
        "equal" => {
            let (m, n) = (
                matrix(c, &tower, h, get(v, "m")?, d)?,
                matrix(c, &tower, h, get(v, "n")?, d)?,
            );
            let got: Res<bool> = Ok(m == n);
            compare(got, out, tally, |x, ok| Ok(Some(*x) == bool_of(ok)))
        }
        "deriv" => {
            let a = element(c, get(v, "a")?)?;
            let got = differentiate(op, &tower, h, &a);
            compare(got, out, tally, |x, ok| {
                let kind = match x.kind {
                    DerivativeKind::Base => "base",
                    DerivativeKind::Embedded => "embedded",
                    DerivativeKind::Algebraic => "algebraic",
                };
                Ok(text_of(ok, "kind")? == kind && x.value == element(&mut super::ctx(), get(ok, "derivative")?)?)
            })
        }
        "chain" => {
            let got = tower.verify_with(op, &mut check_level);
            compare(got, out, tally, |_, _| Ok(true))
        }
        "height" => {
            let offset = if number_field { 0 } else { 1 };
            let got: Res<usize> = Ok(h + offset);
            compare(got, out, tally, |x, ok| Ok(ok.as_int() == Some(*x as i64)))
        }
        other => Err(format!("unknown kind {other} over this base")),
    }
}

fn bool_of(v: &Value) -> Option<bool> {
    match v {
        Value::Bool(b) => Some(*b),
        _ => None,
    }
}
