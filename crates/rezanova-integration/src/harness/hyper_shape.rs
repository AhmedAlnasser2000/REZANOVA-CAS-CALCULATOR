// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The answer shapes PORT4's Cantor, balanced and Pell vectors share (G5 over Q and number fields, G7 over finite
//! fields): Rust's whole answer written in the vector's shape (every proof object with its steps, and its function
//! factors), each coefficient by the caller's value writer, and the comparison with TypeScript's answer or failure.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use crate::balanced::{self, BalancedDivisor, Flip, FlipMethod, Normalization};
use crate::cantor::{self, CantorPair, FactorKind, FunctionFactor};
use crate::contract::json::Value;
use crate::execution::{Code, Error};
use crate::harness::R;
use crate::harness::port4_g5::Tally;
use crate::pell;
use crate::poly::{Bezout, Poly};

/// Writes answers with coefficients over E.
pub(crate) struct Shape<'a, E> {
    /// A coefficient in the vector's shape.
    pub(crate) value: &'a dyn Fn(&E) -> R<Value>,
}

/// An object with the given entries, in order.
pub(crate) fn object<const N: usize>(entries: [(&str, Value); N]) -> Value {
    Value::Object(entries.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}

/// Rust's outcome: its answer in the vector's shape, or its failure.
pub(crate) enum Outcome {
    /// The answer.
    Answer(Value),
    /// The failure.
    Failed(Error),
}

/// Rust's answer before it is written in the vector's shape.
pub(crate) enum Answer<E> {
    CantorDomain(usize, Bezout<E>),
    Pair(CantorPair<E>),
    CantorAdd(cantor::Addition<E>, Vec<FunctionFactor<E>>),
    CantorMultiple(cantor::Multiple<E>, Vec<FunctionFactor<E>>),
    BalancedDomain(balanced::BalancedModel<E>, Poly<E>, Bezout<E>),
    Normalization(Normalization<E>, Vec<FunctionFactor<E>>),
    BalancedAdd(balanced::Addition<E>, Vec<FunctionFactor<E>>),
    Inverse(balanced::Inverse<E>),
    BalancedMultiple(balanced::Multiple<E>, Vec<FunctionFactor<E>>),
    Pell(pell::Decision<E>),
}

impl<E> Shape<'_, E> {
    /// Rust's answer in the vector's shape.
    pub(crate) fn answer(&self, a: &Answer<E>) -> R<Value> {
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

    pub(crate) fn pell(&self, x: &pell::Decision<E>) -> R<Value> {
        let or = |p: &Option<Poly<E>>| -> R<Value> {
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
            Some(n) => (self.value)(n)?,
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

    pub(crate) fn p(&self, p: &Poly<E>) -> R<Value> {
        let mut cs = Vec::with_capacity(p.coefficients().len());
        for c in p.coefficients() {
            cs.push((self.value)(c)?);
        }
        Ok(Value::Array(cs))
    }

    pub(crate) fn pair(&self, x: &CantorPair<E>) -> R<Value> {
        Ok(object([
            ("u", self.p(&x.u)?),
            ("v", self.p(&x.v)?),
            ("q", self.p(&x.norm_quotient)?),
        ]))
    }

    pub(crate) fn bezout(&self, b: &Bezout<E>) -> R<Value> {
        Ok(object([
            ("g", self.p(&b.gcd)?),
            ("s", self.p(&b.s)?),
            ("t", self.p(&b.t)?),
        ]))
    }

    fn composition(&self, x: &cantor::Composition<E>) -> R<Value> {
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

    pub(crate) fn cantor_addition(&self, a: &cantor::Addition<E>) -> R<Value> {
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

    pub(crate) fn cantor_multiple(&self, m: &cantor::Multiple<E>) -> R<Value> {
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

    pub(crate) fn functions(&self, fs: &[FunctionFactor<E>]) -> R<Value> {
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

    pub(crate) fn divisor(&self, d: &BalancedDivisor<E>) -> R<Value> {
        Ok(object([
            ("pair", self.pair(&d.pair)?),
            ("n", Value::Str(d.n.to_string_decimal())),
        ]))
    }

    fn flip(&self, f: &Flip<E>) -> R<Value> {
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

    pub(crate) fn normalization(&self, n: &Normalization<E>) -> R<Value> {
        let flips = |fs: &[Flip<E>]| -> R<Value> {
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

    pub(crate) fn balanced_addition(&self, a: &balanced::Addition<E>) -> R<Value> {
        Ok(object([
            ("composition", self.composition(&a.composition)?),
            ("normalization", self.normalization(&a.normalization)?),
            ("result", self.divisor(&a.result)?),
        ]))
    }

    fn inverse(&self, x: &balanced::Inverse<E>) -> R<Value> {
        Ok(object([
            ("input", self.divisor(&x.input)?),
            ("normalization", self.normalization(&x.normalization)?),
            ("result", self.divisor(&x.result)?),
        ]))
    }

    pub(crate) fn balanced_multiple(&self, m: &balanced::Multiple<E>) -> R<Value> {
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

/// Compares Rust's outcome with TypeScript's and counts it.
pub(crate) fn compare(got: Outcome, out: &Value, tally: &mut Tally) -> R<()> {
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
