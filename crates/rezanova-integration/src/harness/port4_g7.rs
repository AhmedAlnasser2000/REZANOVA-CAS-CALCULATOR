// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G7's vectors (`tests/vectors/port4-g7.jsonl`, written by `tools/integration-port/vectors-port4-g7.mjs` from
//! G0's capture and the G7 referee): Cantor's arithmetic, the balanced arithmetic, the bounded Pell solver and the
//! class orders over finite fields. Each vector builds its field (Rabin's evidence for each extension), the curve's
//! registered domain, then its pairs or balanced divisors, then the call, in TypeScript's order, under the vector's
//! work and allocation limits; Rust's whole answer is written in the vector's shape (the shapes G5 uses, values as
//! TypeScript's element indices) and compared exactly, a failure by its code and reason. Not replayed: TypeScript's
//! closure table over a polynomial ring (`adapter`), which Rust's generic arithmetic replaces.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::ToString;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::contract::json::{self, Value};
use crate::execution::{Code, Ctx, Res, fail};
use crate::fq::{Fq, FqE};
use crate::fq_hyper::{FiniteBalancedDomain, FiniteCantorDomain, FqRing, solve_finite_pell};
use crate::fq_order::{BalancedOrder, CantorOrder, balanced_order, cantor_order};
use crate::harness::R;
use crate::harness::hyper_shape::{Answer, Outcome, Shape, compare, object};
use crate::harness::port4_g2a::{BOUNDS, array_of, limits, text_of};
use crate::harness::port4_g3::{Codec, big, tower};
use crate::harness::port4_g5::Tally;
use crate::poly::{Poly, PolyRing};
use crate::reduced_class::JacobianBound;
use crate::{balanced, cantor};

/// Replays every vector; the tally, or the first disagreement.
pub fn replay_port4_g7(text: &str) -> R<Tally> {
    let mut tally = Tally::default();
    for (number, line) in text.lines().enumerate() {
        let v = json::parse(line, BOUNDS).map_err(|e| format!("vector {}: {e}", number + 1))?;
        one(&v, &mut tally).map_err(|e| format!("vector {} ({}): {e}", number + 1, text_of(&v, "k").unwrap_or("?")))?;
    }
    Ok(tally)
}

/// Rust's answer: one of G5's shapes, or an order.
enum G7Answer {
    Common(Box<Answer<FqE>>),
    CantorOrder(Box<CantorOrder>),
    BalancedOrder(Box<BalancedOrder>),
}

fn one(v: &Value, tally: &mut Tally) -> R<()> {
    let kind = text_of(v, "k")?;
    if kind == "adapter" {
        tally.adapter += 1;
        return Ok(());
    }
    let out = v.get("out").ok_or("no out")?;
    let field = match tower(v) {
        Ok(f) => f,
        Err(e) => return Err(format!("a field Rust cannot build: {e}")),
    };
    if kind == "pellfield" {
        return compare(Outcome::Answer(Value::Null), out, tally);
    }
    let ring = PolyRing::new(field.clone(), text_of(v, "var")?).map_err(|e| e.to_string())?;
    let h = field.poly(&mut super::ctx(), &ring, v.get("h").ok_or("no h")?)?;
    let operands = Operands::new(&field, &ring, kind, v)?;
    let op = &mut Ctx::new(limits(v)?);
    let got = if kind == "pell" {
        operands
            .e()
            .and_then(|e| solve_finite_pell(op, &ring, &h, &e).map(|x| G7Answer::Common(Box::new(Answer::Pell(x)))))
    } else if kind.starts_with("cantor") {
        cantor_call(op, &ring, &h, kind, &operands)
    } else {
        let root = field.decode(&mut super::ctx(), v.get("root").ok_or("no root")?)?;
        balanced_call(op, &ring, &h, &root, kind, &operands)
    };
    let got = match got {
        Ok(a) => Outcome::Answer(write(&field, &a)?),
        Err(e) => Outcome::Failed(e),
    };
    compare(got, out, tally)
}

/// A call's decoded operands: Cantor pairs [u, v] or balanced divisors [u, v, n], and a coefficient or bound.
struct Operands {
    parts: Vec<(Poly<FqE>, Poly<FqE>, Option<BigInt>)>,
    coefficient: Option<BigInt>,
}

impl Operands {
    fn new(field: &Fq, ring: &FqRing, kind: &str, v: &Value) -> R<Self> {
        let c = &mut super::ctx();
        let mut poly = |x: &Value| field.poly(c, ring, x);
        let mut parts = Vec::new();
        let mut triple = |key: &str, parts: &mut Vec<_>| -> R<()> {
            let items = array_of(v, key)?;
            let at = |i: usize| items.get(i).ok_or_else(|| format!("{key}[{i}]"));
            let n = match items.get(2) {
                Some(n) => Some(big(n.as_str().ok_or("weight")?)?),
                None => None,
            };
            parts.push((poly(at(0)?)?, poly(at(1)?)?, n));
            Ok(())
        };
        match kind {
            "cantorpair" | "balanceddivisor" => {
                let n = match v.get("n") {
                    Some(n) => Some(big(n.as_str().ok_or("weight")?)?),
                    None => None,
                };
                let c2 = &mut super::ctx();
                let u = field.poly(c2, ring, v.get("u").ok_or("no u")?)?;
                let w = field.poly(c2, ring, v.get("v").ok_or("no v")?)?;
                parts.push((u, w, n));
            }
            "cantoradd" | "balancedadd" => {
                triple("left", &mut parts)?;
                triple("right", &mut parts)?;
            }
            "cantormultiple" | "balancedmultiple" | "balancedinverse" | "cantororder" | "balancedorder" => {
                triple("p", &mut parts)?
            }
            _ => {}
        }
        let coefficient = match v.get("e") {
            Some(e) => Some(big(e.as_str().ok_or("coefficient")?)?),
            None => None,
        };
        Ok(Operands { parts, coefficient })
    }

    fn pair(&self, i: usize) -> Res<(Poly<FqE>, Poly<FqE>)> {
        match self.parts.get(i) {
            Some((u, v, _)) => Ok((u.clone(), v.clone())),
            None => fail(Code::InvalidInput, "missing operand"),
        }
    }

    fn n(&self, i: usize) -> Res<BigInt> {
        match self.parts.get(i) {
            Some((_, _, Some(n))) => Ok(n.clone()),
            _ => fail(Code::InvalidInput, "missing weight"),
        }
    }

    fn e(&self) -> Res<BigInt> {
        match &self.coefficient {
            Some(e) => Ok(e.clone()),
            None => fail(Code::InvalidInput, "missing coefficient"),
        }
    }
}

/// Rust's step order is TypeScript's: the domain, the operands, the call, Rust's own check, the function factors.
fn cantor_call(op: &mut Ctx, ring: &FqRing, h: &Poly<FqE>, kind: &str, o: &Operands) -> Res<G7Answer> {
    let d = FiniteCantorDomain::construct(op, ring.clone(), h.clone())?;
    let pair = |op: &mut Ctx, i: usize| -> Res<cantor::CantorPair<FqE>> {
        let (u, v) = o.pair(i)?;
        d.pair(op, u, v)
    };
    Ok(G7Answer::Common(Box::new(match kind {
        "cantordomain" => Answer::CantorDomain(d.genus(), d.square_free().clone()),
        "cantorpair" => {
            let p = pair(op, 0)?;
            d.verify_pair(op, &p)?;
            Answer::Pair(p)
        }
        "cantoradd" => {
            let (left, right) = (pair(op, 0)?, pair(op, 1)?);
            let a = d.add(op, &left, &right)?;
            d.verify_addition(op, &left, &right, &a)?;
            let fs = cantor::addition_functions(op, &a)?;
            Answer::CantorAdd(a, fs)
        }
        "cantororder" => {
            let input = pair(op, 0)?;
            return Ok(G7Answer::CantorOrder(Box::new(cantor_order(op, &d, &input)?)));
        }
        _ => {
            let (input, e) = (pair(op, 0)?, o.e()?);
            let m = d.multiply(op, &input, &e)?;
            d.verify_multiple(op, &input, &e, &m)?;
            let fs = cantor::multiple_functions(op, &m)?;
            Answer::CantorMultiple(m, fs)
        }
    })))
}

fn balanced_call(op: &mut Ctx, ring: &FqRing, h: &Poly<FqE>, root: &FqE, kind: &str, o: &Operands) -> Res<G7Answer> {
    let d = FiniteBalancedDomain::construct(op, ring.clone(), h.clone(), root)?;
    let divisor = |op: &mut Ctx, i: usize| -> Res<balanced::BalancedDivisor<FqE>> {
        let (u, v) = o.pair(i)?;
        d.divisor(op, u, v, &o.n(i)?)
    };
    Ok(G7Answer::Common(Box::new(match kind {
        "balanceddomain" => Answer::BalancedDomain(
            d.model().clone(),
            d.infinity_remainder().clone(),
            d.square_free().clone(),
        ),
        "balanceddivisor" => {
            let ((u, v), n) = (o.pair(0)?, o.n(0)?);
            let proof = d.normalization(op, u, v, &n)?;
            d.verify_normalization(op, &n, &proof)?;
            let fs = balanced::normalization_functions(op, &proof)?;
            Answer::Normalization(proof, fs)
        }
        "balancedadd" => {
            let (left, right) = (divisor(op, 0)?, divisor(op, 1)?);
            let a = d.add(op, &left, &right)?;
            d.verify_addition(op, &left, &right, &a)?;
            let fs = balanced::addition_functions(op, &a)?;
            Answer::BalancedAdd(a, fs)
        }
        "balancedinverse" => {
            let input = divisor(op, 0)?;
            let inverse = d.inverse(op, &input)?;
            balanced::verify_inverse(op, d.ring(), d.model(), &input, &inverse)?;
            Answer::Inverse(inverse)
        }
        "balancedorder" => {
            let input = divisor(op, 0)?;
            return Ok(G7Answer::BalancedOrder(Box::new(balanced_order(op, &d, &input)?)));
        }
        _ => {
            let (input, e) = (divisor(op, 0)?, o.e()?);
            let m = d.multiply(op, &input, &e)?;
            d.verify_multiple(op, &input, &e, &m)?;
            let fs = balanced::multiple_functions(op, &m)?;
            Answer::BalancedMultiple(m, fs)
        }
    })))
}

fn text(n: &BigInt) -> Value {
    Value::Str(n.to_string_decimal())
}

fn bound(b: &JacobianBound) -> Value {
    object([
        ("size", text(&b.size)),
        ("genus", text(&b.genus)),
        ("root", text(&b.root)),
        ("upper", text(&b.upper)),
        ("step", text(&b.step)),
    ])
}

fn factors(fs: &[(BigInt, BigInt)]) -> Value {
    Value::Array(
        fs.iter()
            .map(|(p, m)| Value::Array(Vec::from([text(p), text(m)])))
            .collect(),
    )
}

/// Rust's answer in the vector's shape, values as TypeScript's element indices.
fn write(field: &Fq, a: &G7Answer) -> R<Value> {
    let value = |x: &FqE| -> R<Value> {
        let index = field.index(&mut super::ctx(), x).map_err(|e| e.to_string())?;
        Ok(Value::Str(index.to_string_decimal()))
    };
    let shape = Shape { value: &value };
    match a {
        G7Answer::Common(a) => shape.answer(a),
        G7Answer::CantorOrder(o) => {
            let mut exclusions = Vec::with_capacity(o.exclusions.len());
            for (p, m) in &o.exclusions {
                exclusions.push(object([("prime", text(p)), ("multiple", shape.cantor_multiple(m)?)]));
            }
            Ok(object([
                ("bound", bound(&o.bound)),
                ("order", text(&o.order)),
                ("multiple", shape.cantor_multiple(&o.multiple)?),
                ("functions", shape.functions(&o.functions)?),
                ("factors", factors(&o.factors)),
                ("exclusions", Value::Array(exclusions)),
            ]))
        }
        G7Answer::BalancedOrder(o) => {
            let mut exclusions = Vec::with_capacity(o.exclusions.len());
            for (p, m) in &o.exclusions {
                exclusions.push(object([("prime", text(p)), ("multiple", shape.balanced_multiple(m)?)]));
            }
            Ok(object([
                ("bound", bound(&o.bound)),
                ("order", text(&o.order)),
                ("multiple", shape.balanced_multiple(&o.multiple)?),
                ("functions", shape.functions(&o.functions)?),
                ("factors", factors(&o.factors)),
                ("exclusions", Value::Array(exclusions)),
            ]))
        }
    }
}
