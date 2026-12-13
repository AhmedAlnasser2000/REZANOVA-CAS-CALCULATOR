// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G4's vectors (`tests/vectors/port4-g4.jsonl` and `port4-g4r.jsonl`, written by
//! `tools/integration-port/vectors-port4-g4.mjs` from G0's capture, the G4 referee and TypeScript solving G0's 47 saved
//! problems once with every gate boundary of G4–G12 recorded): coordinates, primitive presentations over Q and Q(x),
//! their conversions, splitting fields, relative fields, minimal polynomials over a subfield, reductions modulo a
//! prime, row units and invariants, each rebuilt in Rust and compared with TypeScript's answer, or its failure.
//!
//! TypeScript's expected values are decoded into Rust's canonical values and compared exactly. Not replayed, by kind:
//! TypeScript's verifiers and owner assertions (Rust's checks are its own, G14), its saved-evidence codec (G14), and a
//! row unit asked outside the rational GCD's evidence scope (TypeScript answers no unit there).

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_embed::{Embedding, EmbeddingKind};
use crate::alg_factor::TragerBase;
use crate::algebraic::{Alg, AlgebraicTower, RationalFunctions};
use crate::contract::json::{self, Value};
use crate::execution::{Code, Ctx, Error, Limits, Res};
use crate::field::{RationalField, Ring};
use crate::fq::{Fq, FqE};
use crate::fq_factor::FqFactorization;
use crate::harness::R;
use crate::harness::port4_g2a::{BOUNDS, Decode, array_of, build, function, polynomial, rational, text_of, value};
use crate::integer::iparse;
use crate::nf_present::{PresentBase, generator_coordinates, power_coordinates, present, presentation_embedding};
use crate::nf_reduce::{
    integral_presentation, invariants, number_reductions, reduce_constant, reduce_rational, row_unit,
};
use crate::nf_relative::{constant_minimal_polynomial, relative_coordinates, relative_field};
use crate::nf_split::split;
use crate::poly::Poly;
use crate::rational::Rational;

/// The replay's tally.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// The same answer or the same failure.
    pub identical: usize,
    /// TypeScript stopped on a limit; Rust answers.
    pub better: usize,
    /// Both stopped on a limit.
    pub both_stop: usize,
    /// TypeScript's verifiers and owner assertions (not replayed).
    pub verifiers: usize,
    /// TypeScript's saved-evidence codec (G14).
    pub codec: usize,
    /// A row unit outside the rational GCD's evidence scope.
    pub outside_scope: usize,
}

impl Tally {
    /// `identical better both-stop`, the counts `records-digest.txt` pins.
    pub fn summary(&self) -> String {
        format!("{} {} {}", self.identical, self.better, self.both_stop)
    }
}

/// Replays every vector; the tally, or the first disagreement.
pub fn replay_port4_g4(text: &str) -> R<Tally> {
    let mut tally = Tally::default();
    for (number, line) in text.lines().enumerate() {
        let v = json::parse(line, BOUNDS).map_err(|e| format!("vector {}: {e}", number + 1))?;
        one(&v, &mut tally).map_err(|e| format!("vector {} ({}): {e}", number + 1, text_of(&v, "k").unwrap_or("?")))?;
    }
    Ok(tally)
}

/// Replays the vectors of one kind only (benchmarks).
pub fn replay_kind(text: &str, kind: &str) -> R<Tally> {
    let only: String = text
        .lines()
        .filter(|l| l.contains(&format!("\"k\":\"{kind}\"")))
        .map(|l| format!("{l}\n"))
        .collect();
    replay_port4_g4(&only)
}

fn op(v: &Value) -> Ctx {
    let l = v.get("limits").and_then(Value::as_array);
    let get = |i: usize| {
        l.and_then(|l| l.get(i))
            .and_then(Value::as_int)
            .and_then(|n| u64::try_from(n).ok())
    };
    match (get(0), get(1)) {
        (Some(work), Some(allocation)) => Ctx::new(Limits { work, allocation }),
        _ => super::ctx(),
    }
}

fn one(v: &Value, tally: &mut Tally) -> R<()> {
    let kind = text_of(v, "k")?;
    match kind {
        "verifier" => tally.verifiers += 1,
        "codec" => tally.codec += 1,
        "coords" | "qxpresent" | "presvalue" | "primcoords" | "invariants" => match base_of(v)? {
            "Q" => generic(RationalField, v, kind, tally, &rational)?,
            _ => {
                let qx = RationalFunctions::new(&mut super::ctx()).map_err(|e| e.to_string())?;
                let decode: Decode<'_, crate::tower::Element> = &|c, x| function(c, &qx, x);
                generic(qx.clone(), v, kind, tally, decode)?
            }
        },
        "rowunit" if v.get("out").and_then(|o| o.get("ok")) == Some(&Value::Null) => tally.outside_scope += 1,
        _ => number_field(v, kind, tally)?,
    }
    Ok(())
}

fn base_of(v: &Value) -> R<&str> {
    text_of(v.get("tower").ok_or("tower")?, "base")
}

fn tower<B: TragerBase>(base: B, v: &Value, decode: Decode<'_, B::E>) -> R<AlgebraicTower<B>> {
    build(base, v, decode)?.ok_or_else(|| String::from("a tower Rust cannot build"))
}

/// Compares Rust's outcome with TypeScript's and counts it.
fn compare<T>(got: Res<T>, out: &Value, tally: &mut Tally, same: impl FnOnce(&T, &Value) -> R<bool>) -> R<()> {
    let err = out.get("err").and_then(Value::as_array).map(|e| {
        let text = |i: usize| e.get(i).and_then(Value::as_str).unwrap_or("").to_string();
        let code = text(0);
        (
            if code == "Error" {
                String::from("rejected-reduction")
            } else {
                code
            },
            text(1),
        )
    });
    match (got, out.get("ok"), err) {
        (Ok(x), Some(ok), None) => {
            if !same(&x, ok)? {
                return Err(String::from("Rust's answer differs from TypeScript's"));
            }
            tally.identical += 1;
        }
        (Ok(_), None, Some((code, _))) if code == "resource-limit" => tally.better += 1,
        (Ok(_), _, Some((code, reason))) => {
            return Err(format!("Rust answers where TypeScript fails with {code}: {reason}"));
        }
        (
            Err(Error {
                code: Code::Resource(_),
                ..
            }),
            _,
            Some((code, _)),
        ) if code == "resource-limit" => tally.both_stop += 1,
        (Err(e), _, Some((code, reason))) if e.code.name() == code && e.reason == reason => tally.identical += 1,
        (Err(e), _, _) => return Err(format!("Rust fails ({e}) where TypeScript answers")),
        (Ok(_), None, None) => return Err(String::from("malformed outcome")),
    }
    Ok(())
}

fn values<B: TragerBase>(
    c: &mut Ctx,
    t: &AlgebraicTower<B>,
    h: usize,
    v: &Value,
    decode: Decode<'_, B::E>,
) -> R<Vec<Alg<B::E>>> {
    array_of_value(v)?
        .iter()
        .map(|x| value(c, t, h, x, decode).map_err(|e| e.to_string()))
        .collect()
}

fn array_of_value(v: &Value) -> R<&[Value]> {
    v.as_array().ok_or_else(|| String::from("array"))
}

fn base_matrix<B: TragerBase>(c: &mut Ctx, v: &Value, decode: Decode<'_, B::E>) -> R<Vec<Vec<B::E>>> {
    let mut out = Vec::new();
    for row in array_of_value(v)? {
        let mut r = Vec::new();
        for x in array_of_value(row)? {
            r.push(decode(c, x).map_err(|e| e.to_string())?);
        }
        out.push(r);
    }
    Ok(out)
}

fn integers(c: &mut Ctx, v: &Value) -> R<Vec<BigInt>> {
    array_of_value(v)?
        .iter()
        .map(|x| iparse(c, x.as_str().ok_or("integer text")?).map_err(|e| e.to_string()))
        .collect()
}

/// TypeScript's embedding as a Rust chain whose top link maps height `source` into height `target`.
fn embedding<B: TragerBase>(
    c: &mut Ctx,
    t: &AlgebraicTower<B>,
    v: &Value,
    source: usize,
    target: usize,
    decode: Decode<'_, B::E>,
) -> R<Embedding<B::E>> {
    let kind = text_of(v, "kind")?;
    let parent = v.get("parent").filter(|p| **p != Value::Null);
    Ok(match kind {
        "identity" => Embedding::identity(target),
        "rational" => Embedding::rationals(c, 0).map_err(|e| e.to_string())?,
        "lift" => Embedding {
            kind: EmbeddingKind::Lift,
            source,
            target,
            parent: Some(alloc::boxed::Box::new(embedding(
                c,
                t,
                parent.ok_or("parent")?,
                source,
                target - 1,
                decode,
            )?)),
            basis: Vec::new(),
        },
        "extension" => Embedding {
            kind: EmbeddingKind::Extension,
            source,
            target,
            parent: Some(alloc::boxed::Box::new(embedding(
                c,
                t,
                parent.ok_or("parent")?,
                source - 1,
                target,
                decode,
            )?)),
            basis: values(c, t, target, v.get("basis").ok_or("basis")?, decode)?,
        },
        _ => return Err(format!("embedding kind {kind}")),
    })
}

fn same_presentation<B: PresentBase>(
    c: &mut Ctx,
    owner: &AlgebraicTower<B>,
    h: usize,
    p: &crate::nf_present::Presentation<B>,
    ok: &Value,
    decode: Decode<'_, B::E>,
) -> R<bool> {
    let relation =
        polynomial(c, &p.field, 0, ok.get("relation").ok_or("relation")?, decode).map_err(|e| e.to_string())?;
    Ok(
        p.combination == integers(c, ok.get("combination").ok_or("combination")?)?
            && p.primitive
                == value(c, owner, h, ok.get("primitive").ok_or("primitive")?, decode).map_err(|e| e.to_string())?
            && p.powers == values(c, owner, h, ok.get("powers").ok_or("powers")?, decode)?
            && p.inverse == base_matrix::<B>(c, ok.get("inverse").ok_or("inverse")?, decode)?
            && p.field.level(1).map_err(|e| e.to_string())?.relation == relation,
    )
}

/// A presentation as TypeScript gives it to a conversion (its own, or G7's transport to a linear level).
fn given_presentation<B: PresentBase>(
    d: &mut Ctx,
    owner: &AlgebraicTower<B>,
    h: usize,
    proof: &Value,
    decode: Decode<'_, B::E>,
) -> R<crate::nf_present::Presentation<B>> {
    let base = owner.base().clone();
    let mut field = AlgebraicTower::new(base);
    let relation =
        polynomial(d, &field, 0, proof.get("relation").ok_or("relation")?, decode).map_err(|e| e.to_string())?;
    crate::alg_factor::extend(d, &mut field, B::VARIABLE, relation).map_err(|e| format!("presentation field: {e}"))?;
    Ok(crate::nf_present::Presentation {
        combination: integers(d, proof.get("combination").ok_or("combination")?)?,
        primitive: value(d, owner, h, proof.get("primitive").ok_or("primitive")?, decode).map_err(|e| e.to_string())?,
        powers: values(d, owner, h, proof.get("powers").ok_or("powers")?, decode)?,
        matrix: Vec::new(),
        inverse: base_matrix::<B>(d, proof.get("inverse").ok_or("inverse")?, decode)?,
        field,
        seeds: 0,
    })
}

/// The kinds over Q and over Q(x).
fn generic<B: PresentBase>(base: B, v: &Value, kind: &str, tally: &mut Tally, decode: Decode<'_, B::E>) -> R<()> {
    let t = tower(base, v.get("tower").ok_or("tower")?, decode)?;
    let h = t.height();
    let k = t.top();
    let out = v.get("out").ok_or("no out")?;
    let c = &mut op(v);
    let d = &mut super::ctx();
    match kind {
        "coords" => {
            let got = k.basis(c).and_then(|b| Ok((b, k.generators(c)?)));
            compare(got, out, tally, |(basis, generators), ok| {
                Ok(*basis == values(d, &t, h, ok.get("basis").ok_or("basis")?, decode)?
                    && *generators == values(d, &t, h, ok.get("generators").ok_or("generators")?, decode)?)
            })
        }
        "qxpresent" => {
            let got = present(c, &t, h).and_then(|p| Ok((generator_coordinates(c, &k, &p)?, p)));
            compare(got, out, tally, |(g, p), ok| {
                let mut expected = Vec::new();
                for row in array_of_value(ok.get("generators").ok_or("generators")?)? {
                    let mut r = Vec::new();
                    for x in array_of_value(row)? {
                        r.push(decode(d, x).map_err(|e| e.to_string())?);
                    }
                    expected.push(r);
                }
                Ok(*g == expected && same_presentation(d, &t, h, p, ok, decode)?)
            })
        }
        "presvalue" | "primcoords" => {
            let p = given_presentation(d, &t, h, v.get("proof").ok_or("proof")?, decode)?;
            if kind == "presvalue" {
                let x = value(d, &p.field, 1, v.get("v").ok_or("v")?, decode).map_err(|e| e.to_string())?;
                let got = (|| {
                    let mut out = k.zero();
                    let rep = p.field.top().representative(&x)?.clone();
                    for (coefficient, power) in rep.coefficients().iter().zip(&p.powers) {
                        let Alg::Base(b) = coefficient else {
                            return crate::execution::fail(Code::DomainMismatch, "presentation value");
                        };
                        let e = k.base(c, b.clone())?;
                        let term = k.mul(c, &e, power)?;
                        out = k.add(c, &out, &term)?;
                    }
                    Ok(out)
                })();
                compare(got, out, tally, |got, ok| {
                    Ok(*got == value(d, &t, h, ok, decode).map_err(|e| e.to_string())?)
                })
            } else {
                let x = value(d, &t, h, v.get("v").ok_or("v")?, decode).map_err(|e| e.to_string())?;
                let got = power_coordinates(c, &k, &p, &x);
                compare(got, out, tally, |got, ok| {
                    let mut expected = Vec::new();
                    for e in array_of_value(ok)? {
                        expected.push(decode(d, e).map_err(|e| e.to_string())?);
                    }
                    Ok(*got == expected)
                })
            }
        }
        "invariants" => {
            let x = value(d, &t, h, v.get("v").ok_or("v")?, decode).map_err(|e| e.to_string())?;
            let got = invariants(c, &t, h, &x);
            compare(got, out, tally, |r, ok| {
                Ok(r.trace
                    == value(d, &t, h - 1, ok.get("trace").ok_or("trace")?, decode).map_err(|e| e.to_string())?
                    && r.norm
                        == value(d, &t, h - 1, ok.get("norm").ok_or("norm")?, decode).map_err(|e| e.to_string())?)
            })
        }
        _ => Err(format!("{kind} over this base")),
    }
}

pub(crate) fn fp_index(c: &mut Ctx, f: &Fq, e: &FqE) -> R<String> {
    let i = f.index(c, e).map_err(|e| e.to_string())?;
    crate::integer::itext(c, &i).map_err(|e| e.to_string())
}

pub(crate) fn fp_poly(c: &mut Ctx, f: &Fq, p: &Poly<FqE>) -> R<Vec<String>> {
    p.coefficients().iter().map(|e| fp_index(c, f, e)).collect()
}

fn strings(v: &Value) -> R<Vec<String>> {
    array_of_value(v)?
        .iter()
        .map(|x| x.as_str().map(String::from).ok_or_else(|| String::from("text")))
        .collect()
}

/// The kinds over number fields only.
fn number_field(v: &Value, kind: &str, tally: &mut Tally) -> R<()> {
    let decode: Decode<'_, Rational> = &rational;
    let out = v.get("out").ok_or("no out")?;
    let c = &mut op(v);
    let d = &mut super::ctx();
    let q = |key: &str| tower(RationalField, v.get(key).ok_or("tower")?, decode);
    match kind {
        "present" => {
            let t = q("tower")?;
            let h = t.height();
            let k = t.top();
            let got = present(c, &t, h).and_then(|p| Ok((presentation_embedding(c, &k, &p)?, p)));
            compare(got, out, tally, |(e, p), ok| {
                let expected = embedding(d, &t, ok.get("embedding").ok_or("embedding")?, 1, h, decode)?;
                Ok(*e == expected && same_presentation(d, &t, h, p, ok, decode)?)
            })
        }
        "split" => {
            let t = q("tower")?;
            let input = polynomial(d, &t, 1, v.get("input").ok_or("input")?, decode).map_err(|e| e.to_string())?;
            let got = split(c, &t, text_of(v, "var")?, &input);
            compare(got, out, tally, |s, ok| {
                let steps = array_of_value(ok.get("steps").ok_or("steps")?)?;
                if steps.len() != s.steps.len() {
                    return Ok(false);
                }
                let mut field = t.clone();
                for (step, expected) in s.steps.iter().zip(steps) {
                    let x = polynomial(d, &field, 1, expected.get("input").ok_or("input")?, decode)
                        .map_err(|e| e.to_string())?;
                    let unit =
                        value(d, &field, 1, expected.get("unit").ok_or("unit")?, decode).map_err(|e| e.to_string())?;
                    let mut factors = Vec::new();
                    for f in array_of_value(expected.get("factors").ok_or("factors")?)? {
                        let pair = array_of_value(f)?;
                        let p = polynomial(d, &field, 1, &pair[0], decode).map_err(|e| e.to_string())?;
                        let m: u64 = pair[1].as_str().and_then(|s| s.parse().ok()).ok_or("multiplicity")?;
                        factors.push((p, m));
                    }
                    let selected = expected.get("selected").and_then(Value::as_int).ok_or("selected")?;
                    let same = step.input == x
                        && step.factorization.unit == unit
                        && step.factorization.factors == factors
                        && step.selected.map(|i| i as i64).unwrap_or(-1) == selected;
                    if !same {
                        return Ok(false);
                    }
                    if let (Some(e), Some(p)) = (&step.extension, &step.presentation) {
                        let rel = polynomial(d, &field, 1, expected.get("extension").ok_or("extension")?, decode)
                            .map_err(|e| e.to_string())?;
                        let pres = expected.get("presentation").ok_or("presentation")?;
                        if e.level(2).map_err(|e| e.to_string())?.relation != rel
                            || !same_presentation(d, e, 2, p, pres, decode)?
                        {
                            return Ok(false);
                        }
                        field = p.field.clone();
                    }
                }
                let target = polynomial(d, &s.target, 0, ok.get("target").ok_or("target")?, decode)
                    .map_err(|e| e.to_string())?;
                let e = embedding(d, &s.target, ok.get("embedding").ok_or("embedding")?, 1, 1, decode)?;
                Ok(s.target.level(1).map_err(|e| e.to_string())?.relation == target
                    && s.embedding == e
                    && s.roots == values(d, &s.target, 1, ok.get("roots").ok_or("roots")?, decode)?)
            })
        }
        "relative" | "relcoords" => {
            let (s, t) = (q("s")?, q("t")?);
            let e = embedding(d, &t, v.get("e").ok_or("e")?, 1, 1, decode)?;
            let got = relative_field(c, &s.top(), &t.top(), &e);
            if kind == "relative" {
                return compare(got, out, tally, |r, ok| {
                    Ok(
                        r.degree as i64 == ok.get("degree").and_then(Value::as_int).ok_or("degree")?
                            && r.powers == values(d, &t, 1, ok.get("powers").ok_or("powers")?, decode)?
                            && r.inverse
                                == base_matrix::<RationalField>(d, ok.get("inverse").ok_or("inverse")?, decode)?
                            && r.relation
                                == polynomial(d, &s, 1, ok.get("relation").ok_or("relation")?, decode)
                                    .map_err(|e| e.to_string())?,
                    )
                });
            }
            let r = got.map_err(|e| format!("relative field: {e}"))?;
            let x = value(d, &t, 1, v.get("v").ok_or("v")?, decode).map_err(|e| e.to_string())?;
            let got = relative_coordinates(c, &r, &s.top(), &t.top(), &x);
            compare(got, out, tally, |got, ok| Ok(*got == values(d, &s, 1, ok, decode)?))
        }
        "minpoly" => {
            let t = q("tower")?;
            let h = t.height();
            let hs = v
                .get("hs")
                .and_then(Value::as_int)
                .and_then(|n| usize::try_from(n).ok())
                .ok_or("hs")?;
            let input = value(d, &t, h, v.get("input").ok_or("input")?, decode).map_err(|e| e.to_string())?;
            let got = constant_minimal_polynomial(c, &t, hs, h, &input);
            compare(got, out, tally, |m, ok| {
                Ok(m.powers == values(d, &t, h, ok.get("powers").ok_or("powers")?, decode)?
                    && m.polynomial
                        == polynomial(d, &t, hs, ok.get("polynomial").ok_or("polynomial")?, decode)
                            .map_err(|e| e.to_string())?)
            })
        }
        "reductions" | "reduceconst" => {
            let t = q("tower")?;
            let p = iparse(d, text_of(v, "p")?).map_err(|e| e.to_string())?;
            let got = number_reductions(c, &t.top(), &p);
            if kind == "reductions" {
                return compare(got, out, tally, |rs, ok| {
                    let expected = array_of_value(ok)?;
                    if expected.len() != rs.len() {
                        return Ok(false);
                    }
                    for (r, e) in rs.iter().zip(expected) {
                        let FqFactorization::Factors { factors, .. } = &r.factors else {
                            return Ok(false);
                        };
                        let mut got = Vec::new();
                        for f in factors {
                            got.push((fp_poly(d, &r.prime, &f.polynomial)?, f.multiplicity.to_string()));
                        }
                        let mut want = Vec::new();
                        for f in array_of_value(e.get("factors").ok_or("factors")?)? {
                            let pair = array_of_value(f)?;
                            want.push((strings(&pair[0])?, pair[1].as_str().unwrap_or("").to_string()));
                        }
                        let modulus = r.residue.modulus().ok_or("residue modulus")?.clone();
                        let same = r.integral.scale.to_string() == text_of(e, "scale")?
                            && r.integral.integral.iter().map(|x| x.to_string()).collect::<Vec<_>>()
                                == strings(e.get("integral").ok_or("integral")?)?
                            && got == want
                            && r.index as i64 == e.get("index").and_then(Value::as_int).ok_or("index")?
                            && fp_poly(d, &r.prime, &modulus)? == strings(e.get("residue").ok_or("residue")?)?;
                        if !same {
                            return Ok(false);
                        }
                    }
                    Ok(true)
                });
            }
            let rs = got.map_err(|e| format!("reductions: {e}"))?;
            let index = v
                .get("index")
                .and_then(Value::as_int)
                .and_then(|n| usize::try_from(n).ok())
                .ok_or("index")?;
            let r = rs.get(index).ok_or("reduction index")?;
            let x = value(d, &t, 1, v.get("v").ok_or("v")?, decode).map_err(|e| e.to_string())?;
            let got = reduce_constant(c, r, &t.top(), &x).and_then(|e| r.residue.to_parent_poly(c, &e));
            compare(got, out, tally, |p, ok| Ok(fp_poly(d, &r.prime, p)? == strings(ok)?))
        }
        "reducerational" => {
            let p = iparse(d, text_of(v, "p")?).map_err(|e| e.to_string())?;
            let fp = Fq::prime(d, &p).map_err(|e| e.to_string())?;
            let x = rational(d, v.get("q").ok_or("q")?).map_err(|e| e.to_string())?;
            let got = reduce_rational(c, &fp, &x);
            compare(got, out, tally, |e, ok| {
                Ok(fp_index(d, &fp, e)? == ok.as_str().unwrap_or(""))
            })
        }
        "integral" => {
            let t = q("tower")?;
            let got = integral_presentation(c, &t.top());
            compare(got, out, tally, |r, ok| {
                Ok(r.scale.to_string() == text_of(ok, "scale")?
                    && r.integral.iter().map(|x| x.to_string()).collect::<Vec<_>>()
                        == strings(ok.get("integral").ok_or("integral")?)?)
            })
        }
        "rowunit" => {
            let t = q("tower")?;
            let h = t.height();
            let mut row = Vec::new();
            for p in array_of(v, "row")? {
                row.push(polynomial(d, &t, h, p, decode).map_err(|e| e.to_string())?);
            }
            let got = row_unit(c, &t.top(), &row);
            compare(got, out, tally, |u, ok| {
                Ok(*u == value(d, &t, h, ok, decode).map_err(|e| e.to_string())?)
            })
        }
        _ => Err(format!("unknown kind {kind}")),
    }
}
