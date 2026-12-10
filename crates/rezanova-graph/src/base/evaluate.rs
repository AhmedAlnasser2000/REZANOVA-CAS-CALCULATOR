// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The evaluator (K1 specification G5): one walk over a tape, written once for any interval type.
//!
//! An evaluation takes one enclosure for each box symbol and one exact double for each parameter, and keeps the
//! value of every instruction: the result, and the trace that the shortening reads.

use alloc::vec::Vec;

use super::exact::{self, Outcome};
use super::interval::{Decoration, Enclosure};
use super::rational::Rational;
use super::tape::{Binary, Instruction, MAX_LIST_LENGTH, SymbolKind, Tape, Unary};

/// The value of one instruction.
#[derive(Clone, Debug, PartialEq)]
pub enum Value<I> {
    /// One number.
    Scalar(I),
    /// A list of numbers.
    List(Vec<I>),
}

/// Why a value is nowhere defined although the tape is well formed. The evaluation goes on; the caller decides
/// whether and when to tell the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Note {
    /// A position in a list that is not a whole number.
    IndexNotWhole,
    /// A position before the first element or after the last.
    IndexOutOfRange,
}

/// Why an evaluation is refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvaluationError {
    /// Not one enclosure per box symbol and one value per parameter.
    Inputs,
    /// A parameter that is not a finite number; its place among the parameters.
    Parameter(usize),
    /// A range whose step is zero; the instruction.
    RangeStep(usize),
    /// A range of more than [`MAX_LIST_LENGTH`] elements; the instruction.
    ListLength(usize),
}

/// The values of every instruction of a tape for one box and one set of parameter values.
#[derive(Clone, Debug, PartialEq)]
pub struct Evaluation<I> {
    /// The value of each instruction.
    pub values: Vec<Value<I>>,
    /// The instructions whose value is nowhere defined for a reason worth telling, in order.
    pub notes: Vec<(usize, Note)>,
}

fn unary<I: Enclosure>(operation: Unary, x: &I) -> I {
    match operation {
        Unary::Neg => x.neg(),
        Unary::Sqrt => x.sqrt(),
        Unary::Abs => x.abs(),
        Unary::Floor => x.floor(),
        Unary::Ceil => x.ceil(),
        Unary::Round => x.round(),
        Unary::Sign => x.sign(),
    }
}

fn binary<I: Enclosure>(operation: Binary, x: &I, y: &I) -> I {
    match operation {
        Binary::Add => x.add(y),
        Binary::Sub => x.sub(y),
        Binary::Mul => x.mul(y),
        Binary::Div => x.div(y),
        Binary::Min => x.min(y),
        Binary::Max => x.max(y),
        Binary::Mod => x.modulo(y),
    }
}

fn each<I: Enclosure>(value: &Value<I>, f: impl Fn(&I) -> I) -> Value<I> {
    match value {
        Value::Scalar(x) => Value::Scalar(f(x)),
        Value::List(elements) => Value::List(elements.iter().map(f).collect()),
    }
}

/// Element by element: two lists up to the shorter length, and a single number with every element of a list.
fn pairwise<I: Enclosure>(x: &Value<I>, y: &Value<I>, f: impl Fn(&I, &I) -> I) -> Value<I> {
    match (x, y) {
        (Value::Scalar(x), Value::Scalar(y)) => Value::Scalar(f(x, y)),
        (Value::List(xs), Value::List(ys)) => Value::List(xs.iter().zip(ys).map(|(x, y)| f(x, y)).collect()),
        (Value::List(xs), Value::Scalar(y)) => Value::List(xs.iter().map(|x| f(x, y)).collect()),
        (Value::Scalar(x), Value::List(ys)) => Value::List(ys.iter().map(|y| f(x, y)).collect()),
    }
}

/// The elements `start + k·step` for `k = 0, 1, …` that are not beyond `end`: none when `end` lies the other way.
fn range<I: Enclosure>(
    at: usize,
    start: &Rational,
    step: &Rational,
    end: &Rational,
) -> Result<Vec<I>, EvaluationError> {
    let steps = (end - start)
        .checked_div(step)
        .ok_or(EvaluationError::RangeStep(at))?
        .floor();
    if steps.is_negative() {
        return Ok(Vec::new());
    }
    let last = steps
        .to_u64()
        .filter(|&k| k < MAX_LIST_LENGTH as u64)
        .ok_or(EvaluationError::ListLength(at))?;
    Ok((0..=last)
        .map(|k| I::number(&(start + &(step * &Rational::from(k as i64)))))
        .collect())
}

/// A value that is defined on the whole cell and is one number there belongs to a function that is constant on the
/// cell: every value it takes lies in the enclosure, and it has a value at every point. A constant is continuous and
/// differentiable on the cell, whatever steps or corners the operations behind it have elsewhere: `floor(a)·x` for a
/// slider at a whole number, or `0·floor(x)` across a jump of the floor. The decoration is raised to `dac` (not to
/// `com`, which IEEE 1788 keeps for continuity at each point without the restriction to the cell).
fn constant_where_one_value<I: Enclosure>(x: I) -> I {
    if x.decoration() >= Decoration::Def && x.is_one_value() {
        x.as_constant()
    } else {
        x
    }
}

/// What an operation that read an exact number may claim: no more than the number's enclosure does, as for every
/// operand of every operation (K1 specification G4). A typed number beyond the largest double has an unbounded
/// enclosure, which is at most `dac`; `min(x, 10^400)` is `x` and claims `dac`, as the interval minimum would. (The
/// claim of the other operand, the form, is taken inside the exact operations.)
fn no_more_than<I: Enclosure>(result: I, number: &I) -> I {
    result.capped(number.decoration(), number.is_differentiable())
}

/// The value of an exact part on one call: the enclosure every cell sees, and the number itself when it is kept
/// exactly (K1 specification G8).
#[derive(Clone, Debug, PartialEq)]
struct Part<I> {
    exact: Option<Rational>,
    value: I,
}

impl<I: Enclosure> Part<I> {
    fn of(outcome: Outcome) -> Part<I> {
        match outcome {
            Outcome::Number(number) => Part {
                value: I::number(&number),
                exact: Some(number),
            },
            Outcome::Nowhere => Part {
                exact: None,
                value: I::nowhere(),
            },
            // Too long to keep, or not a fraction: its tightest enclosure, once.
            Outcome::Long(number) => Part {
                exact: None,
                value: I::number(&number),
            },
            Outcome::Root(number) => Part {
                exact: None,
                value: I::number_sqrt(&number),
            },
            Outcome::Power(number, n) => Part {
                exact: None,
                value: I::number_pown(&number, n),
            },
        }
    }

    /// An exact part whose operand is no longer exact: the operation on the enclosures. It depends on no cell, so
    /// where it is defined it is a constant.
    fn enclosed(value: I) -> Part<I> {
        Part {
            exact: None,
            value: if value.decoration() >= Decoration::Def {
                value.as_constant()
            } else {
                value
            },
        }
    }
}

/// A tape with the values of one call's parameters: its exact parts are computed, once for every cell of the call.
#[derive(Clone, Debug)]
pub struct Prepared<'a, I> {
    tape: &'a Tape,
    /// For each instruction that is an exact part, its value on this call.
    parts: Vec<Option<Part<I>>>,
}

/// Prepares a tape for one call: `parameters` holds one value per parameter, in the order of the tape's symbols.
pub fn prepare<'a, I: Enclosure>(tape: &'a Tape, parameters: &[f64]) -> Result<Prepared<'a, I>, EvaluationError> {
    if parameters.len() != tape.count(SymbolKind::Parameter) {
        return Err(EvaluationError::Inputs);
    }
    let mut exact_parameters = Vec::with_capacity(parameters.len());
    for (k, parameter) in parameters.iter().enumerate() {
        exact_parameters.push(Rational::from_f64(*parameter).ok_or(EvaluationError::Parameter(k))?);
    }
    let places = places(tape);
    let mut parts: Vec<Option<Part<I>>> = Vec::with_capacity(tape.code().len());
    for (at, instruction) in tape.code().iter().enumerate() {
        if !tape.exact()[at] {
            parts.push(None);
            continue;
        }
        let part = |operand: &usize| parts[*operand].as_ref().expect("an operand of an exact part is one");
        let computed = match instruction {
            Instruction::Number(number) => Part::of(exact::kept(number.clone())),
            Instruction::Symbol(k) => Part::of(Outcome::Number(exact_parameters[places[*k]].clone())),
            Instruction::Unary(operation, a) => match &part(a).exact {
                Some(x) => Part::of(exact::unary(*operation, x)),
                None => Part::enclosed(unary(*operation, &part(a).value)),
            },
            Instruction::Binary(operation, a, b) => match (&part(a).exact, &part(b).exact) {
                (Some(x), Some(y)) => Part::of(exact::binary(*operation, x, y)),
                _ => Part::enclosed(binary(*operation, &part(a).value, &part(b).value)),
            },
            Instruction::Pown(a, n) => match &part(a).exact {
                Some(x) => Part::of(exact::pown(x, *n)),
                None => Part::enclosed(part(a).value.pown(*n)),
            },
            _ => unreachable!("only these instructions are exact parts"),
        };
        parts.push(Some(computed));
    }
    Ok(Prepared { tape, parts })
}

/// Each symbol's place among the symbols of its kind.
fn places(tape: &Tape) -> Vec<usize> {
    (0..tape.symbols().len())
        .map(|k| {
            tape.symbols()[..k]
                .iter()
                .filter(|symbol| symbol.kind == tape.symbols()[k].kind)
                .count()
        })
        .collect()
}

/// Evaluates a tape: `boxes` holds one enclosure per box symbol and `parameters` one value per parameter, each in
/// the order of the tape's symbols.
pub fn evaluate<I: Enclosure>(tape: &Tape, boxes: &[I], parameters: &[f64]) -> Result<Evaluation<I>, EvaluationError> {
    if boxes.len() != tape.count(SymbolKind::Box) || parameters.len() != tape.count(SymbolKind::Parameter) {
        return Err(EvaluationError::Inputs);
    }
    prepare(tape, parameters)?.evaluate(boxes)
}

impl<I: Enclosure> Prepared<'_, I> {
    /// The exact number of an instruction on this call, when it is an exact part kept exactly.
    fn exact(&self, at: usize) -> Option<&Rational> {
        self.parts[at].as_ref().and_then(|part| part.exact.as_ref())
    }

    /// The form `p·x + q` behind a value, with `p` and `q` exact on this call: the value's own number for
    /// `1·x + 0`, and otherwise the base of an [`Instruction::Affine`] whose factor and addend are kept exactly.
    fn form(&self, at: usize) -> Option<(usize, &Rational, &Rational)> {
        match &self.tape.code()[at] {
            Instruction::Affine { value, scale, shift } => Some((*value, self.exact(*scale)?, self.exact(*shift)?)),
            _ => None,
        }
    }

    /// Evaluates the tape on one cell: `boxes` holds one enclosure per box symbol, in the order of the tape's
    /// symbols.
    pub fn evaluate(&self, boxes: &[I]) -> Result<Evaluation<I>, EvaluationError> {
        let tape = self.tape;
        if boxes.len() != tape.count(SymbolKind::Box) {
            return Err(EvaluationError::Inputs);
        }
        let places = places(tape);
        let (one, zero) = (Rational::one(), Rational::zero());
        // The value of an instruction that the loader has checked to be a typed number or a parameter.
        let exact = |at: usize| match &tape.code()[at] {
            Instruction::Number(number) => number.clone(),
            _ => self.exact(at).expect("a parameter is an exact number").clone(),
        };
        // The form behind an operand: its own, or the operand as 1·x + 0.
        let form_of = |at: usize| self.form(at).unwrap_or((at, &one, &zero));

        let mut values: Vec<Value<I>> = Vec::with_capacity(tape.code().len());
        let mut notes = Vec::new();
        for (at, instruction) in tape.code().iter().enumerate() {
            if let Some(part) = &self.parts[at] {
                values.push(Value::Scalar(part.value.clone()));
                continue;
            }
            let scalar = |value: &usize| match &values[*value] {
                Value::Scalar(x) => x.clone(),
                Value::List(_) => unreachable!("the loader checks that this operand is a single number"),
            };
            let value = match instruction {
                Instruction::Symbol(k) => Value::Scalar(boxes[places[*k]].clone()),
                Instruction::Number(_) => unreachable!("a number is an exact part"),
                Instruction::Constant(constant) => Value::Scalar(I::constant(*constant)),
                Instruction::Affine { value, scale, shift } => match (self.exact(*scale), self.exact(*shift)) {
                    (Some(p), Some(q)) => each(&values[*value], |x| exact::affine(x, p, q)),
                    // A factor or an addend that is not kept exactly: the same form with their enclosures.
                    _ => {
                        let (p, q) = (scalar(scale), scalar(shift));
                        each(&values[*value], |x| x.mul(&p).add(&q))
                    }
                },
                Instruction::Unary(operation, a) => match (operation, self.form(*a)) {
                    // A step, a sign or an absolute value of a form is decided from the form's exact ends.
                    (Unary::Floor | Unary::Ceil | Unary::Round | Unary::Sign, Some((base, p, q))) => {
                        pairwise(&values[base], &values[*a], |x, formed| {
                            exact::step(*operation, x, p, q, formed).unwrap_or_else(|| unary(*operation, formed))
                        })
                    }
                    (Unary::Abs, Some((base, p, q))) => pairwise(&values[base], &values[*a], |x, formed| {
                        exact::absolute(x, p, q, formed).unwrap_or_else(|| formed.abs())
                    }),
                    _ => each(&values[*a], |x| unary(*operation, x)),
                },
                Instruction::Pown(a, n) => each(&values[*a], |x| x.pown(*n)),
                Instruction::Binary(operation, a, b) => match (operation, self.exact(*a), self.exact(*b)) {
                    // One operand is an exact number c: the operation takes c itself and the other operand's form.
                    (Binary::Mod, None, Some(c)) => {
                        let ((base, p, q), number) = (form_of(*a), scalar(b));
                        pairwise(&values[base], &values[*a], |x, formed| {
                            no_more_than(exact::remainder_by(x, p, q, c, formed), &number)
                        })
                    }
                    (Binary::Mod, Some(c), None) => {
                        let ((base, p, q), number) = (form_of(*b), scalar(a));
                        pairwise(&values[base], &values[*b], |y, formed| {
                            let remainder = exact::remainder_of(c, y, p, q, formed);
                            no_more_than(remainder.unwrap_or_else(|| number.modulo(formed)), &number)
                        })
                    }
                    (Binary::Div, Some(c), None) => {
                        let ((base, p, q), number) = (form_of(*b), scalar(a));
                        pairwise(&values[base], &values[*b], |y, formed| {
                            let quotient = exact::quotient_of(c, y, p, q, formed);
                            no_more_than(quotient.unwrap_or_else(|| number.div(formed)), &number)
                        })
                    }
                    (Binary::Min | Binary::Max, exact_a, exact_b) if exact_a.is_some() != exact_b.is_some() => {
                        let (c, number, other) = match (exact_a, exact_b) {
                            (Some(c), _) => (c, scalar(a), *b),
                            (_, Some(c)) => (c, scalar(b), *a),
                            _ => unreachable!("one of the two is exact"),
                        };
                        let (base, p, q) = form_of(other);
                        pairwise(&values[base], &values[other], |x, formed| {
                            no_more_than(exact::extreme(*operation, x, p, q, c, formed), &number)
                        })
                    }
                    _ => pairwise(&values[*a], &values[*b], |x, y| binary(*operation, x, y)),
                },
                Instruction::List(elements) => Value::List(elements.iter().map(scalar).collect()),
                Instruction::Numbers(numbers) => Value::List(numbers.iter().map(I::number).collect()),
                Instruction::Range { start, step, end } => {
                    Value::List(range(at, &exact(*start), &exact(*step), &exact(*end))?)
                }
                Instruction::Index { list, index } => {
                    let Value::List(elements) = &values[*list] else {
                        unreachable!("the loader checks that this operand is a list")
                    };
                    let position = exact(*index);
                    let found = if !position.is_integer() {
                        Err(Note::IndexNotWhole)
                    } else {
                        // Positions count from 1.
                        let place = position.floor().to_u64().and_then(|p| p.checked_sub(1));
                        place
                            .and_then(|p| elements.get(p as usize))
                            .cloned()
                            .ok_or(Note::IndexOutOfRange)
                    };
                    Value::Scalar(found.unwrap_or_else(|note| {
                        notes.push((at, note));
                        I::nowhere()
                    }))
                }
                Instruction::Length(list) => {
                    let Value::List(elements) = &values[*list] else {
                        unreachable!("the loader checks that this operand is a list")
                    };
                    Value::Scalar(I::number(&Rational::from(elements.len() as i64)))
                }
                Instruction::Keep {
                    value,
                    cap,
                    differentiable,
                } => each(&values[*value], |x| x.capped(*cap, *differentiable)),
                Instruction::Decided {
                    number,
                    cap,
                    differentiable,
                } => Value::Scalar(I::number(number).capped(*cap, *differentiable)),
            };
            values.push(match value {
                Value::Scalar(x) => Value::Scalar(constant_where_one_value(x)),
                Value::List(elements) => Value::List(elements.into_iter().map(constant_where_one_value).collect()),
            });
        }
        Ok(Evaluation { values, notes })
    }
}

impl<I> Evaluation<I> {
    /// The tape's result.
    pub fn result(&self, tape: &Tape) -> &Value<I> {
        &self.values[tape.result()]
    }
}
