// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The evaluator (K1 specification G5): one walk over a tape, written once for any interval type.
//!
//! An evaluation takes one enclosure for each box symbol and one exact double for each parameter, and keeps the
//! value of every instruction: the result, and the trace that the shortening reads.

use alloc::vec::Vec;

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

/// Evaluates a tape: `boxes` holds one enclosure per box symbol and `parameters` one value per parameter, each in
/// the order of the tape's symbols.
pub fn evaluate<I: Enclosure>(tape: &Tape, boxes: &[I], parameters: &[f64]) -> Result<Evaluation<I>, EvaluationError> {
    if boxes.len() != tape.count(SymbolKind::Box) || parameters.len() != tape.count(SymbolKind::Parameter) {
        return Err(EvaluationError::Inputs);
    }
    let mut exact_parameters = Vec::with_capacity(parameters.len());
    for (k, parameter) in parameters.iter().enumerate() {
        exact_parameters.push(Rational::from_f64(*parameter).ok_or(EvaluationError::Parameter(k))?);
    }
    // Each symbol's place among the symbols of its kind.
    let places: Vec<usize> = (0..tape.symbols().len())
        .map(|k| {
            tape.symbols()[..k]
                .iter()
                .filter(|symbol| symbol.kind == tape.symbols()[k].kind)
                .count()
        })
        .collect();
    // The exact value of an instruction that the loader has checked to be a number or a parameter.
    let exact = |at: usize| match &tape.code()[at] {
        Instruction::Number(value) => value.clone(),
        Instruction::Symbol(k) => exact_parameters[places[*k]].clone(),
        _ => unreachable!("the loader checks that this operand is exact"),
    };

    let mut values: Vec<Value<I>> = Vec::with_capacity(tape.code().len());
    let mut notes = Vec::new();
    for (at, instruction) in tape.code().iter().enumerate() {
        let scalar = |value: &usize| match &values[*value] {
            Value::Scalar(x) => x.clone(),
            Value::List(_) => unreachable!("the loader checks that this operand is a single number"),
        };
        let value = match instruction {
            Instruction::Symbol(k) => Value::Scalar(match tape.symbols()[*k].kind {
                SymbolKind::Box => boxes[places[*k]].clone(),
                SymbolKind::Parameter => I::number(&exact_parameters[places[*k]]),
            }),
            Instruction::Number(number) => Value::Scalar(I::number(number)),
            Instruction::Constant(constant) => Value::Scalar(I::constant(*constant)),
            Instruction::Unary(operation, a) => each(&values[*a], |x| unary(*operation, x)),
            Instruction::Pown(a, n) => each(&values[*a], |x| x.pown(*n)),
            Instruction::Binary(operation, a, b) => pairwise(&values[*a], &values[*b], |x, y| binary(*operation, x, y)),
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

impl<I> Evaluation<I> {
    /// The tape's result.
    pub fn result(&self, tape: &Tape) -> &Value<I> {
        &self.values[tape.result()]
    }
}
