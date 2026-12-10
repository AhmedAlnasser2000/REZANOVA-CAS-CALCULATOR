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
use crate::balanced::{self, BalancedDivisor, Flip, FlipMethod, Normalization};
use crate::cantor::{self, CantorPair, FactorKind, FunctionFactor};
use crate::contract::json::{self, Value};
use crate::execution::{Code, Ctx, Error, Res, fail};
use crate::field::RationalField;
use crate::harness::R;
use crate::harness::port4_g2a::{BOUNDS, Decode, array_of, build, limits, polynomial, rational, text_of, value};
use crate::hyper_domain::{BalancedDomain, CantorDomain, Number, NumberRing, solve_pell};
use crate::integer::iparse;
use crate::pell;
use crate::poly::{Bezout, Poly};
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

    fn p(&self, p: &Poly<Number>) -> R<Value> {
        let mut cs = Vec::with_capacity(p.coefficients().len());
        for c in p.coefficients() {
            cs.push(self.number(c, self.tower.height())?);
        }
        Ok(Value::Array(cs))
    }

    fn pair(&self, x: &CantorPair<Number>) -> R<Value> {
        Ok(object([
            ("u", self.p(&x.u)?),
            ("v", self.p(&x.v)?),
            ("q", self.p(&x.norm_quotient)?),
        ]))
    }

    fn bezout(&self, b: &Bezout<Number>) -> R<Value> {
        Ok(object([
            ("g", self.p(&b.gcd)?),
            ("s", self.p(&b.s)?),
            ("t", self.p(&b.t)?),
        ]))
    }

    fn composition(&self, x: &cantor::Composition<Number>) -> R<Value> {
        Ok(object([
            ("left", self.pair(&x.left)?),
            ("right", self.pair(&x.right)?),
            ("common", self.bezout(&x.common)?),
            ("opposite", self.bezout(&x.opposite)?),
            ("lq", self.p(&x.left_quotient)?),
            ("rq", self.p(&x.right_quotient)?),
            ("result", self.pair(&x.result)?),
        ]))
    }

    fn cantor_addition(&self, a: &cantor::Addition<Number>) -> R<Value> {
        let mut reductions = Vec::with_capacity(a.reductions.len());
        for r in &a.reductions {
            reductions.push(object([
                ("input", self.pair(&r.input)?),
                ("result", self.pair(&r.result)?),
            ]));
        }
        Ok(object([
            ("composition", self.composition(&a.composition)?),
            ("reductions", Value::Array(reductions)),
            ("result", self.pair(&a.result)?),
        ]))
    }

    fn cantor_multiple(&self, m: &cantor::Multiple<Number>) -> R<Value> {
        let mut steps = Vec::with_capacity(m.steps.len());
        for s in &m.steps {
            let add = match &s.add {
                Some(a) => self.cantor_addition(a)?,
                None => Value::Null,
            };
            steps.push(object([("double", self.cantor_addition(&s.double)?), ("add", add)]));
        }
        Ok(object([
            ("input", self.pair(&m.input)?),
            ("coefficient", Value::Str(m.coefficient.to_string_decimal())),
            ("base", self.pair(&m.base)?),
            ("steps", Value::Array(steps)),
            ("result", self.pair(&m.result)?),
        ]))
    }

    fn functions(&self, fs: &[FunctionFactor<Number>]) -> R<Value> {
        let mut out = Vec::with_capacity(fs.len());
        for f in fs {
            let kind = match f.kind {
                FactorKind::Polynomial => "p",
                FactorKind::YMinusPolynomial => "y",
            };
            out.push(Value::Array(Vec::from([
                Value::Str(kind.to_string()),
                self.p(&f.polynomial)?,
                Value::Str(f.exponent.to_string_decimal()),
            ])));
        }
        Ok(Value::Array(out))
    }

    fn divisor(&self, d: &BalancedDivisor<Number>) -> R<Value> {
        Ok(object([
            ("pair", self.pair(&d.pair)?),
            ("n", Value::Str(d.n.to_string_decimal())),
        ]))
    }

    fn flip(&self, f: &Flip<Number>) -> R<Value> {
        let method = match f.method {
            FlipMethod::Ordinary => "ordinary",
            FlipMethod::Plus => "plus",
            FlipMethod::Minus => "minus",
        };
        Ok(object([
            ("method", Value::Str(method.to_string())),
            ("input", self.pair(&f.input)?),
            ("interpolation", self.p(&f.interpolation)?),
            ("q", self.p(&f.norm_quotient)?),
            ("result", self.pair(&f.result)?),
            ("plus", Value::Str(f.plus.to_string_decimal())),
            ("minus", Value::Str(f.minus.to_string_decimal())),
        ]))
    }

    fn normalization(&self, n: &Normalization<Number>) -> R<Value> {
        let flips = |fs: &[Flip<Number>]| -> R<Value> {
            let mut out = Vec::with_capacity(fs.len());
            for f in fs {
                out.push(self.flip(f)?);
            }
            Ok(Value::Array(out))
        };
        Ok(object([
            ("input", self.pair(&n.input)?),
            ("n", Value::Str(n.n.to_string_decimal())),
            ("ordinary", flips(&n.ordinary)?),
            ("infinity", flips(&n.infinity)?),
            ("result", self.divisor(&n.result)?),
        ]))
    }

    fn balanced_addition(&self, a: &balanced::Addition<Number>) -> R<Value> {
        Ok(object([
            ("composition", self.composition(&a.composition)?),
            ("normalization", self.normalization(&a.normalization)?),
            ("result", self.divisor(&a.result)?),
        ]))
    }

    fn inverse(&self, x: &balanced::Inverse<Number>) -> R<Value> {
        Ok(object([
            ("input", self.divisor(&x.input)?),
            ("normalization", self.normalization(&x.normalization)?),
            ("result", self.divisor(&x.result)?),
        ]))
    }

    fn balanced_multiple(&self, m: &balanced::Multiple<Number>) -> R<Value> {
        let mut steps = Vec::with_capacity(m.steps.len());
        for s in &m.steps {
            let add = match &s.add {
                Some(a) => self.balanced_addition(a)?,
                None => Value::Null,
            };
            steps.push(object([("double", self.balanced_addition(&s.double)?), ("add", add)]));
        }
        let inverse = match &m.inverse {
            Some(x) => self.inverse(x)?,
            None => Value::Null,
        };
        Ok(object([
            ("input", self.divisor(&m.input)?),
            ("coefficient", Value::Str(m.coefficient.to_string_decimal())),
            ("inverse", inverse),
            ("steps", Value::Array(steps)),
            ("result", self.divisor(&m.result)?),
        ]))
    }
}

fn object<const N: usize>(entries: [(&str, Value); N]) -> Value {
    Value::Object(entries.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

fn integer(v: &Value) -> R<BigInt> {
    iparse(&mut super::ctx(), v.as_str().ok_or("an integer")?).map_err(|e| e.to_string())
}

/// Rust's outcome: its answer in the vector's shape, or its failure.
enum Outcome {
    Answer(Value),
    Failed(Error),
}

/// Rust's answer before it is written in the vector's shape.
enum Answer {
    CantorDomain(usize, Bezout<Number>),
    Pair(CantorPair<Number>),
    CantorAdd(cantor::Addition<Number>, Vec<FunctionFactor<Number>>),
    CantorMultiple(cantor::Multiple<Number>, Vec<FunctionFactor<Number>>),
    BalancedDomain(balanced::BalancedModel<Number>, Poly<Number>, Bezout<Number>),
    Normalization(Normalization<Number>, Vec<FunctionFactor<Number>>),
    BalancedAdd(balanced::Addition<Number>, Vec<FunctionFactor<Number>>),
    Inverse(balanced::Inverse<Number>),
    BalancedMultiple(balanced::Multiple<Number>, Vec<FunctionFactor<Number>>),
    Pell(pell::Decision<Number>),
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
fn cantor_call(op: &mut Ctx, x: &Inputs<'_>, kind: &str, o: &Operands) -> Res<Answer> {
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

fn balanced_call(op: &mut Ctx, x: &Inputs<'_>, root: &Number, kind: &str, o: &Operands) -> Res<Answer> {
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
    fn answer(&self, a: &Answer) -> R<Value> {
        Ok(match a {
            Answer::CantorDomain(genus, b) => {
                object([("genus", Value::Int(*genus as i64)), ("squareFree", self.bezout(b)?)])
            }
            Answer::Pair(p) => self.pair(p)?,
            Answer::CantorAdd(a, fs) => object([
                ("addition", self.cantor_addition(a)?),
                ("functions", self.functions(fs)?),
            ]),
            Answer::CantorMultiple(m, fs) => object([
                ("multiple", self.cantor_multiple(m)?),
                ("functions", self.functions(fs)?),
            ]),
            Answer::BalancedDomain(m, remainder, b) => object([
                ("genus", Value::Int(m.genus as i64)),
                ("plus", self.p(&m.plus)?),
                ("minus", self.p(&m.minus)?),
                ("infinityRemainder", self.p(remainder)?),
                ("squareFree", self.bezout(b)?),
            ]),
            Answer::Normalization(n, fs) => object([
                ("normalization", self.normalization(n)?),
                ("functions", self.functions(fs)?),
            ]),
            Answer::BalancedAdd(a, fs) => object([
                ("addition", self.balanced_addition(a)?),
                ("functions", self.functions(fs)?),
            ]),
            Answer::Inverse(x) => self.inverse(x)?,
            Answer::BalancedMultiple(m, fs) => object([
                ("multiple", self.balanced_multiple(m)?),
                ("functions", self.functions(fs)?),
            ]),
            Answer::Pell(x) => self.pell(x)?,
        })
    }

    fn pell(&self, x: &pell::Decision<Number>) -> R<Value> {
        let or = |p: &Option<Poly<Number>>| -> R<Value> {
            match p {
                Some(p) => self.p(p),
                None => Ok(Value::Null),
            }
        };
        let mut steps = Vec::with_capacity(x.steps.len());
        for s in &x.steps {
            steps.push(object([
                ("offset", self.p(&s.offset)?),
                ("denominator", self.p(&s.denominator)?),
                (
                    "division",
                    object([
                        ("q", self.p(&s.division.quotient)?),
                        ("r", self.p(&s.division.remainder)?),
                    ]),
                ),
                ("nextOffset", self.p(&s.next_offset)?),
                ("nextDenominator", self.p(&s.next_denominator)?),
                ("numerator", or(&s.numerator)?),
                ("convergentDenominator", or(&s.convergent_denominator)?),
                ("norm", or(&s.norm)?),
            ]));
        }
        let kind = match x.kind {
            pell::Kind::Unit => "unit",
            pell::Kind::BoundedEmpty => "bounded-empty",
        };
        let norm = match &x.norm {
            Some(n) => self.number(n, self.tower.height())?,
            None => Value::Null,
        };
        let least = match &x.least_degree {
            Some(d) => Value::Str(d.to_string_decimal()),
            None => Value::Null,
        };
        Ok(object([
            ("maximumDegree", Value::Str(x.maximum_degree.to_string_decimal())),
            ("squareFree", self.bezout(&x.square_free)?),
            ("polynomialPart", self.p(&x.polynomial_part)?),
            ("steps", Value::Array(steps)),
            ("kind", Value::Str(kind.to_string())),
            ("numerator", or(&x.numerator)?),
            ("denominator", or(&x.denominator)?),
            ("norm", norm),
            ("leastDegree", least),
        ]))
    }
}

/// Compares Rust's outcome with TypeScript's and counts it.
fn compare(got: Outcome, out: &Value, tally: &mut Tally) -> R<()> {
    let expected = out.get("err").and_then(Value::as_array).map(|e| {
        let text = |i: usize| e.get(i).and_then(Value::as_str).unwrap_or("").to_string();
        (text(0), text(1))
    });
    match (got, out.get("ok"), expected) {
        (Outcome::Answer(x), Some(ok), None) => {
            if x != *ok {
                return Err(String::from("Rust's answer differs from TypeScript's"));
            }
            tally.identical += 1;
        }
        (Outcome::Answer(_), None, Some((code, _))) if code == "resource-limit" => tally.better += 1,
        (Outcome::Answer(_), None, Some((code, reason))) => {
            return Err(format!("Rust answers where TypeScript fails with {code}: {reason}"));
        }
        (
            Outcome::Failed(Error {
                code: Code::Resource(_),
                ..
            }),
            _,
            Some((code, _)),
        ) if code == "resource-limit" => tally.both_stop += 1,
        (Outcome::Failed(e), _, Some((code, reason))) if e.code.name() == code && e.reason == reason => {
            tally.identical += 1
        }
        (Outcome::Failed(e), _, expected) => {
            return Err(format!("Rust fails ({e}) where TypeScript gives {expected:?}"));
        }
        (Outcome::Answer(_), _, _) => return Err(String::from("malformed outcome")),
    }
    Ok(())
}
