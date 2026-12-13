// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G5's vectors (`tests/vectors/port4-g5.jsonl`, written by `tools/integration-port/vectors-port4-g5.mjs` from
//! G0's capture and the G5 referee): Cantor's arithmetic on ramified models y² = h (deg h = 2g + 1) and the balanced
//! divisor arithmetic on split models (deg h = 2g + 2), over Q and number fields. Each vector builds the curve's
//! registered domain, then its pairs or balanced divisors, then the call, in TypeScript's order, under the vector's
//! work and allocation limits.
//!
//! Rust's whole answer is written in the vector's shape (every proof object with its steps, and its function factors)
//! and compared exactly with TypeScript's; a failure must match TypeScript's code and reason. Rust's own verifier must
//! also accept each answer. Not replayed: TypeScript's closure table over a polynomial ring (`adapter`), which Rust's
//! generic arithmetic replaces.
//!
//! G5b's vectors (`tests/vectors/port4-g5b.jsonl`) replay the bounded Pell solver over Q and number fields the same
//! way: the whole decision, every step of the continued fraction included. Rust's producer checks its own answer (the
//! norm identity at the unit only, the others following from the checked steps); the standalone verifier, whose
//! per-step norm identities take seconds on the longest expansions, runs in the unit tests. Not replayed: TypeScript
//! refusing a polynomial ring it did not register (`ownership`), which Rust's types rule out.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::algebraic::{Alg, AlgebraicTower};
use crate::balanced::{self, BalancedDivisor};
use crate::cantor::{self, CantorPair};
use crate::contract::json::{self, Value};
use crate::execution::{Code, Ctx, Res, fail};
use crate::field::RationalField;
use crate::harness::R;
use crate::harness::hyper_shape::{Answer, Outcome, Shape, compare};
use crate::harness::port4_g2a::{BOUNDS, Decode, array_of, build, limits, polynomial, rational, text_of, value};
use crate::hyper_domain::{BalancedDomain, CantorDomain, Number, NumberRing, solve_pell};
use crate::integer::iparse;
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
    /// TypeScript's closure table over a polynomial ring (not replayed).
    pub adapter: usize,
    /// TypeScript refusing a ring it did not register (not replayed).
    pub ownership: usize,
}

impl Tally {
    /// `identical better both-stop`, the counts `records-digest.txt` pins.
    pub fn summary(&self) -> String {
        format!("{} {} {}", self.identical, self.better, self.both_stop)
    }
}

/// Replays every vector; the tally, or the first disagreement.
pub fn replay_port4_g5(text: &str) -> R<Tally> {
    let mut tally = Tally::default();
    for (number, line) in text.lines().enumerate() {
        let v = json::parse(line, BOUNDS).map_err(|e| format!("vector {}: {e}", number + 1))?;
        one(&v, &mut tally).map_err(|e| format!("vector {} ({}): {e}", number + 1, text_of(&v, "k").unwrap_or("?")))?;
    }
    Ok(tally)
}

fn one(v: &Value, tally: &mut Tally) -> R<()> {
    let kind = text_of(v, "k")?;
    if kind == "adapter" {
        tally.adapter += 1;
        return Ok(());
    }
    if kind == "ownership" {
        tally.ownership += 1;
        return Ok(());
    }
    let decode: Decode<'_, Rational> = &rational;
    let tower = build(RationalField, v.get("tower").ok_or("no tower")?, decode)?
        .ok_or_else(|| String::from("a tower Rust cannot build"))?;
    let inputs = Inputs::new(&tower, v)?;
    let operands = Operands::new(&inputs, kind, v)?;
    let op = &mut Ctx::new(limits(v)?);
    let got = if kind == "pell" {
        operands
            .e()
            .and_then(|e| solve_pell(op, &inputs.ring, &inputs.h, &e).map(Answer::Pell))
    } else if kind.starts_with("cantor") {
        cantor_call(op, &inputs, kind, &operands)
    } else {
        let root = inputs.value(v.get("root").ok_or("no root")?)?;
        balanced_call(op, &inputs, &root, kind, &operands)
    };
    let got = match got {
        Ok(a) => Outcome::Answer(inputs.answer(&a)?),
        Err(e) => Outcome::Failed(e),
    };
    compare(got, v.get("out").ok_or("no out")?, tally)
}

/// The vector's tower, ring and curve, and its value decoder.
struct Inputs<'t> {
    tower: &'t AlgebraicTower<RationalField>,
    ring: NumberRing<'t>,
    h: Poly<Number>,
}

impl<'t> Inputs<'t> {
    fn new(tower: &'t AlgebraicTower<RationalField>, v: &Value) -> R<Self> {
        let ring = tower
            .ring(tower.height(), text_of(v, "var")?)
            .map_err(|e| e.to_string())?;
        let h = polynomial(
            &mut super::ctx(),
            tower,
            tower.height(),
            v.get("h").ok_or("no h")?,
            &rational,
        )
        .map_err(|e| e.to_string())?;
        Ok(Inputs { tower, ring, h })
    }

    fn poly(&self, x: &Value) -> R<Poly<Number>> {
        polynomial(&mut super::ctx(), self.tower, self.tower.height(), x, &rational).map_err(|e| e.to_string())
    }

    fn value(&self, x: &Value) -> R<Number> {
        value(&mut super::ctx(), self.tower, self.tower.height(), x, &rational).map_err(|e| e.to_string())
    }

    /// A Cantor pair [u, v] or a balanced divisor [u, v, n].
    fn parts(&self, v: &Value, key: &str) -> R<(Poly<Number>, Poly<Number>, Option<BigInt>)> {
        let parts = array_of(v, key)?;
        let at = |i: usize| parts.get(i).ok_or_else(|| format!("{key}[{i}]"));
        let n = match parts.get(2) {
            Some(n) => Some(integer(n)?),
            None => None,
        };
        Ok((self.poly(at(0)?)?, self.poly(at(1)?)?, n))
    }

    // ---- The answer in the vector's shape. ----

    fn number(&self, a: &Number, h: usize) -> R<Value> {
        match (a, h) {
            (Alg::Base(q), 0) => Ok(Value::Str(super::q(q))),
            (Alg::Ext(p), h) if h > 0 => {
                let mut cs = Vec::with_capacity(p.coefficients().len());
                for c in p.coefficients() {
                    cs.push(self.number(c, h - 1)?);
                }
                Ok(Value::Array(cs))
            }
            _ => Err(String::from("a value off its height")),
        }
    }
}

fn integer(v: &Value) -> R<BigInt> {
    iparse(&mut super::ctx(), v.as_str().ok_or("an integer")?).map_err(|e| e.to_string())
}

/// A call's decoded operands: Cantor pairs [u, v] or balanced divisors [u, v, n], and a coefficient.
struct Operands {
    parts: Vec<(Poly<Number>, Poly<Number>, Option<BigInt>)>,
    coefficient: Option<BigInt>,
}

impl Operands {
    fn new(x: &Inputs<'_>, kind: &str, v: &Value) -> R<Self> {
        let mut parts = Vec::new();
        match kind {
            "cantorpair" => parts.push((
                x.poly(v.get("u").ok_or("no u")?)?,
                x.poly(v.get("v").ok_or("no v")?)?,
                None,
            )),
            "balanceddivisor" => parts.push((
                x.poly(v.get("u").ok_or("no u")?)?,
                x.poly(v.get("v").ok_or("no v")?)?,
                Some(integer(v.get("n").ok_or("no n")?)?),
            )),
            "cantoradd" | "balancedadd" => {
                parts.push(x.parts(v, "left")?);
                parts.push(x.parts(v, "right")?);
            }
            "cantormultiple" | "balancedmultiple" | "balancedinverse" => parts.push(x.parts(v, "p")?),
            _ => {}
        }
        let coefficient = match v.get("e") {
            Some(e) => Some(integer(e)?),
            None => None,
        };
        Ok(Operands { parts, coefficient })
    }

    fn pair(&self, i: usize) -> Res<(Poly<Number>, Poly<Number>)> {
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
fn cantor_call(op: &mut Ctx, x: &Inputs<'_>, kind: &str, o: &Operands) -> Res<Answer<Number>> {
    let d = CantorDomain::construct(op, x.ring.clone(), x.h.clone())?;
    let pair = |op: &mut Ctx, i: usize| -> Res<CantorPair<Number>> {
        let (u, v) = o.pair(i)?;
        d.pair(op, u, v)
    };
    Ok(match kind {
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
        _ => {
            let (input, e) = (pair(op, 0)?, o.e()?);
            let m = d.multiply(op, &input, &e)?;
            d.verify_multiple(op, &input, &e, &m)?;
            let fs = cantor::multiple_functions(op, &m)?;
            Answer::CantorMultiple(m, fs)
        }
    })
}

fn balanced_call(op: &mut Ctx, x: &Inputs<'_>, root: &Number, kind: &str, o: &Operands) -> Res<Answer<Number>> {
    let d = BalancedDomain::construct(op, x.ring.clone(), x.h.clone(), root)?;
    let divisor = |op: &mut Ctx, i: usize| -> Res<BalancedDivisor<Number>> {
        let (u, v) = o.pair(i)?;
        Ok(d.divisor(op, u, v, &o.n(i)?)?.result)
    };
    Ok(match kind {
        "balanceddomain" => Answer::BalancedDomain(
            d.model().clone(),
            d.infinity_remainder().clone(),
            d.square_free().clone(),
        ),
        "balanceddivisor" => {
            let ((u, v), n) = (o.pair(0)?, o.n(0)?);
            let proof = d.divisor(op, u.clone(), v.clone(), &n)?;
            d.verify_normalization(op, &u, &v, &n, &proof)?;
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
        _ => {
            let (input, e) = (divisor(op, 0)?, o.e()?);
            let m = d.multiply(op, &input, &e)?;
            d.verify_multiple(op, &input, &e, &m)?;
            let fs = balanced::multiple_functions(op, &m)?;
            Answer::BalancedMultiple(m, fs)
        }
    })
}

impl Inputs<'_> {
    fn answer(&self, a: &Answer<Number>) -> R<Value> {
        let h = self.tower.height();
        let value = |x: &Number| self.number(x, h);
        Shape { value: &value }.answer(a)
    }
}
