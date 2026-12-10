// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The evaluator (K1 specification G5): one walk over a tape, written once for any interval type.
//!
//! An evaluation takes one enclosure for each box symbol and one exact double for each parameter, and keeps the
//! value of every instruction: the result, and the trace that the shortening reads.
//!
//! While it walks, it also keeps what each value *is* on the cell where that is known, an exact number or a line of
//! an earlier value ([`super::cell`], K1 specification G9), and every operation reads that.

use alloc::vec::Vec;

use super::cell::{self, Cell, Identity, Known, Operand, Place};
use super::exact;
use super::interval::Enclosure;
use super::rational::Rational;
use super::tape::{Instruction, MAX_LIST_LENGTH, SymbolKind, Tape};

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

/// The elements `start + k·step` for `k = 0, 1, …` that are not beyond `end`: none when `end` lies the other way.
fn range(at: usize, start: &Rational, step: &Rational, end: &Rational) -> Result<Vec<Rational>, EvaluationError> {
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
        .map(|k| start + &(step * &Rational::from(k as i64)))
        .collect())
}

/// A tape with the values of one call's parameters: its exact parts are computed, once for every cell of the call.
#[derive(Clone, Debug)]
pub struct Prepared<'a, I> {
    tape: &'a Tape,
    /// For each instruction that is an exact part, its value on this call: the enclosure every cell sees, and the
    /// number itself when it is kept exactly (K1 specification G8).
    parts: Vec<Option<Known<I>>>,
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
    // An exact part is made of numbers alone, so it reads no value of a cell.
    let nothing = Cell { values: &[] };
    let mut parts: Vec<Option<Known<I>>> = Vec::with_capacity(tape.code().len());
    for (at, instruction) in tape.code().iter().enumerate() {
        if !tape.exact()[at] {
            parts.push(None);
            continue;
        }
        let part = |operand: &usize| {
            let known = parts[*operand].as_ref().expect("an operand of an exact part is one");
            Operand {
                place: Place {
                    at: *operand,
                    element: 0,
                },
                value: &known.value,
                identity: &known.identity,
            }
        };
        // The same operations as on a cell: what an exact part is does not depend on who computes it.
        let computed = match instruction {
            Instruction::Number(number) => cell::outcome(exact::kept(number.clone()), &[]),
            Instruction::Symbol(k) => cell::outcome(exact::kept(exact_parameters[places[*k]].clone()), &[]),
            Instruction::Unary(operation, a) => cell::unary(&nothing, *operation, part(a)),
            Instruction::Binary(operation, a, b) => cell::binary(&nothing, *operation, part(a), part(b)),
            Instruction::Pown(a, n) => cell::pown(part(a), *n),
            _ => unreachable!("only these instructions are exact parts"),
        };
        parts.push(Some(cell::settled(computed)));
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

/// What has been computed on the cell so far: the value of each instruction, and what each single value is.
struct Walk<I> {
    values: Vec<Value<I>>,
    /// For each instruction, the identity of its value, or of each element of its list.
    what: Vec<Vec<Identity>>,
}

impl<I: Enclosure> Walk<I> {
    /// How many elements the list of an instruction has; `None` for a single number.
    fn length(&self, at: usize) -> Option<usize> {
        match &self.values[at] {
            Value::Scalar(_) => None,
            Value::List(elements) => Some(elements.len()),
        }
    }

    /// The value of an instruction as an operand: its element `k`, or the single number for every `k`.
    fn operand(&self, at: usize, k: usize) -> Operand<'_, I> {
        match &self.values[at] {
            Value::Scalar(x) => Operand {
                place: Place { at, element: 0 },
                value: x,
                identity: &self.what[at][0],
            },
            Value::List(elements) => Operand {
                place: Place { at, element: k },
                value: &elements[k],
                identity: &self.what[at][k],
            },
        }
    }

    /// One result per element: of one operand, or of several, element by element (two lists up to the shorter
    /// length, and a single number with every element of a list).
    fn each(&self, operands: &[usize], f: impl Fn(&Cell<'_, I>, &dyn Fn(usize) -> usize) -> Known<I>) -> Made<I> {
        let cell = Cell { values: &self.values };
        let lengths = operands.iter().filter_map(|at| self.length(*at));
        match lengths.min() {
            None => Made::One(f(&cell, &|_| 0)),
            Some(length) => Made::Many((0..length).map(|k| f(&cell, &|_| k)).collect()),
        }
    }

    fn push(&mut self, made: Made<I>) {
        let settle = |known: Known<I>| {
            let known = cell::settled(known);
            (known.value, known.identity)
        };
        match made {
            Made::One(known) => {
                let (value, identity) = settle(known);
                self.values.push(Value::Scalar(value));
                self.what.push(alloc::vec![identity]);
            }
            Made::Many(elements) => {
                let (values, identities) = elements.into_iter().map(settle).unzip();
                self.values.push(Value::List(values));
                self.what.push(identities);
            }
        }
    }
}

/// The result of one instruction on the cell: a single value, or a list of them.
enum Made<I> {
    One(Known<I>),
    Many(Vec<Known<I>>),
}

fn plain<I>(value: I) -> Known<I> {
    Known {
        value,
        identity: Identity::Plain,
    }
}

/// A typed number, a range's element, a list's length: the number itself where it is within the length limit.
fn number<I: Enclosure>(value: &Rational) -> Known<I> {
    cell::outcome(exact::kept(value.clone()), &[])
}

impl<I: Enclosure> Prepared<'_, I> {
    /// Evaluates the tape on one cell: `boxes` holds one enclosure per box symbol, in the order of the tape's
    /// symbols.
    pub fn evaluate(&self, boxes: &[I]) -> Result<Evaluation<I>, EvaluationError> {
        let tape = self.tape;
        if boxes.len() != tape.count(SymbolKind::Box) {
            return Err(EvaluationError::Inputs);
        }
        let places = places(tape);
        // The value of an instruction that the loader has checked to be a typed number or a parameter.
        let exact = |at: usize| match (&tape.code()[at], &self.parts[at]) {
            (Instruction::Number(number), _) => number.clone(),
            (
                _,
                Some(Known {
                    identity: Identity::Number(number),
                    ..
                }),
            ) => number.clone(),
            _ => unreachable!("a parameter is an exact number"),
        };

        let mut walk = Walk {
            values: Vec::with_capacity(tape.code().len()),
            what: Vec::with_capacity(tape.code().len()),
        };
        let mut notes = Vec::new();
        for (at, instruction) in tape.code().iter().enumerate() {
            if let Some(part) = &self.parts[at] {
                walk.values.push(Value::Scalar(part.value.clone()));
                walk.what.push(alloc::vec![part.identity.clone()]);
                continue;
            }
            let made = match instruction {
                Instruction::Symbol(k) => Made::One(plain(boxes[places[*k]].clone())),
                Instruction::Number(_) => unreachable!("a number is an exact part"),
                Instruction::Constant(constant) => Made::One(plain(I::constant(*constant))),
                Instruction::Affine { value, scale, shift } => walk.each(&[*value], |cell, element| {
                    let k = element(*value);
                    cell::affine(
                        cell,
                        walk.operand(*value, k),
                        walk.operand(*scale, 0),
                        walk.operand(*shift, 0),
                    )
                }),
                Instruction::Unary(operation, a) => walk.each(&[*a], |cell, element| {
                    cell::unary(cell, *operation, walk.operand(*a, element(*a)))
                }),
                Instruction::Pown(a, n) => walk.each(&[*a], |_, element| cell::pown(walk.operand(*a, element(*a)), *n)),
                Instruction::Binary(operation, a, b) => walk.each(&[*a, *b], |cell, element| {
                    cell::binary(
                        cell,
                        *operation,
                        walk.operand(*a, element(*a)),
                        walk.operand(*b, element(*b)),
                    )
                }),
                Instruction::List(elements) => Made::Many(
                    elements
                        .iter()
                        .map(|at| {
                            let element = walk.operand(*at, 0);
                            Known {
                                value: element.value.clone(),
                                identity: element.canonical(),
                            }
                        })
                        .collect(),
                ),
                Instruction::Numbers(numbers) => Made::Many(numbers.iter().map(number).collect()),
                Instruction::Range { start, step, end } => Made::Many(
                    range(at, &exact(*start), &exact(*step), &exact(*end))?
                        .iter()
                        .map(number)
                        .collect(),
                ),
                Instruction::Index { list, index } => {
                    let length = walk
                        .length(*list)
                        .expect("the loader checks that this operand is a list");
                    let position = exact(*index);
                    let found = if !position.is_integer() {
                        Err(Note::IndexNotWhole)
                    } else {
                        // Positions count from 1.
                        let place = position.floor().to_u64().and_then(|p| p.checked_sub(1));
                        place
                            .map(|p| p as usize)
                            .filter(|p| *p < length)
                            .ok_or(Note::IndexOutOfRange)
                    };
                    Made::One(match found {
                        Ok(k) => {
                            let element = walk.operand(*list, k);
                            Known {
                                value: element.value.clone(),
                                identity: element.canonical(),
                            }
                        }
                        Err(note) => {
                            notes.push((at, note));
                            plain(I::nowhere())
                        }
                    })
                }
                Instruction::Length(list) => {
                    let length = walk
                        .length(*list)
                        .expect("the loader checks that this operand is a list");
                    Made::One(number(&Rational::from(length as i64)))
                }
                // A cap on the claim; what the value is passes through it (K1 specification G9).
                Instruction::Keep {
                    value,
                    cap,
                    differentiable,
                } => walk.each(&[*value], |_, element| {
                    let kept = walk.operand(*value, element(*value));
                    Known {
                        value: kept.value.capped(*cap, *differentiable),
                        identity: kept.canonical(),
                    }
                }),
                Instruction::Decided {
                    number: decided,
                    cap,
                    differentiable,
                } => {
                    let known: Known<I> = number(decided);
                    Made::One(Known {
                        value: known.value.capped(*cap, *differentiable),
                        identity: known.identity,
                    })
                }
            };
            walk.push(made);
        }
        Ok(Evaluation {
            values: walk.values,
            notes,
        })
    }
}

impl<I> Evaluation<I> {
    /// The tape's result.
    pub fn result(&self, tape: &Tape) -> &Value<I> {
        &self.values[tape.result()]
    }
}
