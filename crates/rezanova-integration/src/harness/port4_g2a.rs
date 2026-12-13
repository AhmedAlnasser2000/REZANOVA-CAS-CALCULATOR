// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G2a's vectors (`tests/vectors/port4-g2a.jsonl`, written by `tools/integration-port/vectors-port4-g2a.mjs`
//! from G0's capture of the frozen TypeScript kernel's tests): the number-field GCD, the rational modular GCD and the
//! construction of algebraic extensions over Q and Q(x), each replayed under the captured work and allocation limits
//! and compared with TypeScript's outcome.
//!
//! A vector's outcome is one of:
//! - identical: the same answer (the GCD, both quotients and the certificate's kind; the construction's success), or
//!   the same failure (code and reason);
//! - better: TypeScript stopped on a limit and Rust answers (Rust keeps only the work and allocation budgets, G1);
//! - both stop on a limit;
//! - deferred: the tower under the call has a level of degree two or more over an algebraic level, whose irreducibility
//!   is Trager's factorization (G2b, which replays these vectors);
//! - not replayed, by kind: TypeScript's owner registry refusing a foreign value (Rust's types rule it out), a
//!   certificate in TypeScript's own evidence format (Rust's is its own), or a base the number-field routines decline in
//!   both kernels.
//!
//! Any other outcome, a Rust failure where TypeScript answers above all, is an error.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::alg_factor::{TragerBase, check_level, extend};
use crate::algebraic::{Alg, AlgebraicTower, RationalFunctions};
use crate::contract::json::{self, JsonBounds, Value};
use crate::execution::{Code, Ctx, Error, Limits, Res, fail};
use crate::field::{IntegralDomain, RationalField};
use crate::harness::R;
use crate::integer::iparse;
use crate::nf_gcd::{GcdKind, NumberFieldGcd, number_field_gcd, rational_modular_gcd};
use crate::poly::Poly;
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
    /// The tower needs Trager's factorization (G2b).
    pub deferred: usize,
    /// TypeScript's owner registry refused a foreign value.
    pub ownership: usize,
    /// A certificate in TypeScript's evidence format.
    pub evidence: usize,
    /// A base both kernels' number-field routines decline.
    pub declined: usize,
}

impl Tally {
    /// `identical better both-stop deferred`, the counts `records-digest.txt` pins.
    pub fn summary(&self) -> String {
        format!(
            "{} {} {} {}",
            self.identical, self.better, self.both_stop, self.deferred
        )
    }
}

pub(crate) const BOUNDS: JsonBounds = JsonBounds {
    bytes: 16 << 20,
    values: 1 << 20,
    depth: 64,
};

/// Replays every vector; the tally, or the first disagreement.
pub fn replay_port4_g2a(text: &str) -> R<Tally> {
    let mut tally = Tally::default();
    for (number, line) in text.lines().enumerate() {
        let v = json::parse(line, BOUNDS).map_err(|e| format!("vector {}: {e}", number + 1))?;
        one(&v, &mut tally).map_err(|e| format!("vector {} ({}): {e}", number + 1, text_of(&v, "k").unwrap_or("?")))?;
    }
    Ok(tally)
}

pub(crate) fn text_of<'a>(v: &'a Value, key: &str) -> R<&'a str> {
    v.get(key).and_then(Value::as_str).ok_or_else(|| format!("no {key}"))
}

pub(crate) fn array_of<'a>(v: &'a Value, key: &str) -> R<&'a [Value]> {
    v.get(key).and_then(Value::as_array).ok_or_else(|| format!("no {key}"))
}

fn one(v: &Value, tally: &mut Tally) -> R<()> {
    let kind = text_of(v, "k")?;
    match kind {
        "ownership" => {
            tally.ownership += 1;
            return Ok(());
        }
        "evidence" => {
            tally.evidence += 1;
            return Ok(());
        }
        _ => {}
    }
    match text_of(v, "base")? {
        "other" => declined(v, kind, tally),
        "Q" if kind == "gcd" || kind == "rgcd" => replay_number_field(v, kind, tally),
        "Q" => replay(RationalField, v, kind, tally, &rational),
        "Qx" => {
            let qx = RationalFunctions::new(&mut super::ctx()).map_err(|e| e.reason)?;
            if kind == "rgcd" {
                return declined(v, kind, tally);
            }
            let decode = |c: &mut Ctx, v: &Value| function(c, &qx, v);
            replay(qx.clone(), v, kind, tally, &decode)
        }
        other => Err(format!("unknown base {other}")),
    }
}

/// TypeScript's rational modular GCD returns nothing for a field other than Q and its degree-one extensions; Rust's
/// takes number fields only.
fn declined(v: &Value, kind: &str, tally: &mut Tally) -> R<()> {
    let ok = v.get("out").and_then(|o| o.get("ok"));
    if kind != "rgcd" || ok != Some(&Value::Null) {
        return Err(String::from("a declined base must give no rational modular GCD"));
    }
    tally.declined += 1;
    Ok(())
}

pub(crate) fn rational(c: &mut Ctx, v: &Value) -> Res<Rational> {
    let Some(text) = v.as_str() else {
        return fail(Code::InvalidInput, "rational text");
    };
    match text.split_once('/') {
        Some((n, d)) => {
            let (n, d) = (iparse(c, n)?, iparse(c, d)?);
            Rational::new(c, &n, &d)
        }
        None => Ok(Rational::integer(iparse(c, text)?)),
    }
}

/// A value of Q(x) from its numerator's and denominator's rational coefficients.
pub(crate) fn function(c: &mut Ctx, qx: &RationalFunctions, v: &Value) -> Res<Element> {
    let t = qx.tower();
    let x = t.generator(c, 1)?;
    let mut parts = Vec::with_capacity(2);
    for key in ["n", "d"] {
        let Some(cs) = v.get(key).and_then(Value::as_array) else {
            return fail(Code::InvalidInput, "rational function part");
        };
        let mut acc = t.zero(1);
        for q in cs.iter().rev() {
            let q = rational(c, q)?;
            let term = t.rational(c, 1, &q)?;
            acc = t.mul(c, 1, &acc, &x)?;
            acc = t.add(c, 1, &acc, &term)?;
        }
        parts.push(acc);
    }
    qx.exact_divide(c, &parts[0], &parts[1])
}

pub(crate) type Decode<'d, E> = &'d dyn Fn(&mut Ctx, &Value) -> Res<E>;

/// A value of height h: a base value, or the representative's coefficients one height below.
pub(crate) fn value<B: TragerBase>(
    c: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    v: &Value,
    decode: Decode<'_, B::E>,
) -> Res<Alg<B::E>> {
    if h == 0 {
        return Ok(Alg::Base(decode(c, v)?));
    }
    let Some(cs) = v.as_array() else {
        return fail(Code::InvalidInput, "algebraic representative");
    };
    let mut coefficients = Vec::with_capacity(cs.len());
    for x in cs {
        coefficients.push(value(c, tower, h - 1, x, decode)?);
    }
    let p = tower.ring(h - 1, "z")?.make(c, coefficients)?;
    tower.field(h)?.make(c, p)
}

/// A polynomial over the field of height h.
pub(crate) fn polynomial<B: TragerBase>(
    c: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    v: &Value,
    decode: Decode<'_, B::E>,
) -> Res<Poly<Alg<B::E>>> {
    let Some(cs) = v.as_array() else {
        return fail(Code::InvalidInput, "polynomial");
    };
    let mut values = Vec::with_capacity(cs.len());
    for x in cs {
        values.push(value(c, tower, h, x, decode)?);
    }
    tower.ring(h, "z")?.make(c, values)
}

/// The tower under the call; `None` when a level needs G2b.
pub(crate) fn build<B: TragerBase>(base: B, v: &Value, decode: Decode<'_, B::E>) -> R<Option<AlgebraicTower<B>>> {
    let c = &mut super::ctx();
    let mut tower = AlgebraicTower::new(base);
    for level in array_of(v, "levels")? {
        let rel = level.get("rel").ok_or("no rel")?;
        let relation = polynomial(c, &tower, tower.height(), rel, decode).map_err(|e| format!("level: {e}"))?;
        match extend(c, &mut tower, text_of(level, "v")?, relation) {
            Ok(()) => {}
            Err(e) if e.code == Code::Unsupported => return Ok(None),
            Err(e) => return Err(format!("TypeScript's level {} fails in Rust: {e}", tower.height() + 1)),
        }
    }
    Ok(Some(tower))
}

pub(crate) fn limits(v: &Value) -> R<Limits> {
    let l = array_of(v, "limits")?;
    let get = |i: usize| l.get(i).and_then(Value::as_int).and_then(|n| u64::try_from(n).ok());
    match (get(0), get(1)) {
        (Some(work), Some(allocation)) => Ok(Limits { work, allocation }),
        _ => Err(String::from("limits")),
    }
}

fn replay<B: TragerBase>(base: B, v: &Value, kind: &str, tally: &mut Tally, decode: Decode<'_, B::E>) -> R<()> {
    let Some(mut tower) = build(base, v, decode)? else {
        tally.deferred += 1;
        return Ok(());
    };
    let op = &mut Ctx::new(limits(v)?);
    let out = v.get("out").ok_or("no out")?;
    match kind {
        "construct" | "reverify" => {
            let rel = v.get("rel").ok_or("no rel")?;
            let relation = polynomial(&mut super::ctx(), &tower, tower.height(), rel, decode).map_err(|e| e.reason)?;
            let got = extend(op, &mut tower, text_of(v, "var")?, relation);
            let got = match got {
                Ok(()) if kind == "reverify" => tower.verify_with(op, &mut check_level),
                other => other,
            };
            if got.as_ref().is_err_and(|e| e.code == Code::Unsupported) {
                tally.deferred += 1;
                return Ok(());
            }
            compare(got, out, tally, |_, ok| Ok(*ok == Value::Bool(true)))
        }
        _ => Err(format!("{kind} over a base other than Q")),
    }
}

/// The GCD vectors, over Q and number fields only.
fn replay_number_field(v: &Value, kind: &str, tally: &mut Tally) -> R<()> {
    let decode: Decode<'_, Rational> = &rational;
    let Some(tower) = build(RationalField, v, decode)? else {
        tally.deferred += 1;
        return Ok(());
    };
    let h = tower.height();
    let ring = tower.ring(h, text_of(v, "var")?).map_err(|e| e.reason)?;
    let c = &mut super::ctx();
    let a = polynomial(c, &tower, h, v.get("a").ok_or("no a")?, decode).map_err(|e| e.reason)?;
    let b = polynomial(c, &tower, h, v.get("b").ok_or("no b")?, decode).map_err(|e| e.reason)?;
    let op = &mut Ctx::new(limits(v)?);
    let out = v.get("out").ok_or("no out")?;
    let poly = |c: &mut Ctx, x: &Value| polynomial(c, &tower, h, x, decode).map_err(|e| e.reason);
    match kind {
        "gcd" => {
            let got = number_field_gcd(op, &ring, &a, &b);
            compare(got, out, tally, |g: &NumberFieldGcd, ok| {
                let c = &mut super::ctx();
                let kind = match text_of(ok, "kind")? {
                    "trivial" => GcdKind::Trivial,
                    _ => GcdKind::Modular,
                };
                Ok(g.gcd == poly(c, ok.get("gcd").ok_or("no gcd")?)?
                    && g.quotient_a == poly(c, ok.get("qa").ok_or("no qa")?)?
                    && g.quotient_b == poly(c, ok.get("qb").ok_or("no qb")?)?
                    && g.kind == kind)
            })
        }
        "rgcd" => {
            let got = rational_modular_gcd(op, &ring, &a, &b);
            compare(got, out, tally, |g: &Option<Poly<Alg<Rational>>>, ok| match (g, ok) {
                (None, Value::Null) => Ok(true),
                (Some(g), Value::Array(_)) => Ok(*g == poly(&mut super::ctx(), ok)?),
                _ => Ok(false),
            })
        }
        _ => Err(format!("{kind} is not a GCD")),
    }
}

/// Compares Rust's outcome with TypeScript's and counts it.
pub(crate) fn compare<T>(
    got: Res<T>,
    out: &Value,
    tally: &mut Tally,
    mut same: impl FnMut(&T, &Value) -> R<bool>,
) -> R<()> {
    let err = out.get("err").and_then(Value::as_array);
    let expected = err.map(|e| {
        let text = |i: usize| e.get(i).and_then(Value::as_str).unwrap_or("");
        (text(0), text(1))
    });
    match (got, out.get("ok"), expected) {
        (Ok(x), Some(ok), None) => {
            if !same(&x, ok)? {
                return Err(String::from("Rust's answer differs from TypeScript's"));
            }
            tally.identical += 1;
        }
        (Ok(_), None, Some(("resource-limit", _))) => tally.better += 1,
        (Ok(_), None, Some((code, reason))) => {
            return Err(format!("Rust answers where TypeScript fails with {code}: {reason}"));
        }
        (
            Err(Error {
                code: Code::Resource(_),
                ..
            }),
            _,
            Some(("resource-limit", _)),
        ) => tally.both_stop += 1,
        (Err(e), _, Some((code, reason))) if e.code.name() == code && e.reason == reason => tally.identical += 1,
        (Err(e), _, _) => return Err(format!("Rust fails ({e}) where TypeScript gives {}", out_text(out))),
        (Ok(_), _, _) => return Err(String::from("malformed outcome")),
    }
    Ok(())
}

fn out_text(out: &Value) -> String {
    match out.get("err").and_then(Value::as_array) {
        Some(e) => format!("{e:?}"),
        None => String::from("an answer"),
    }
}
