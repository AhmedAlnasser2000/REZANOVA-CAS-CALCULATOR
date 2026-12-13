// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The evaluator (K1 specification G5): one walk over a tape, written once for any interval type.
//!
//! An evaluation takes one enclosure for each box symbol and one exact double for each parameter, and keeps the
//! value of every instruction: the result, and the trace that the shortening reads.
//!
//! While it walks, it also keeps what each value *is* on the cell where that is known, an exact number or a line of
//! an earlier value ([`super::cell`], K1 specification G9), and every operation reads that.

use alloc::borrow::Cow;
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

/// What one call fixes of an instruction, whatever the cell.
#[derive(Clone, Debug)]
enum Part<I> {
    /// A single value: an exact part (K1 specification G8), a list's length, a number that shortening wrote.
    One(Known<I>),
    /// A list of numbers: typed, or a range.
    Many(Vec<I>, Vec<Identity>),
    /// A position in a list: the element it names, or why it names none.
    Element(Result<usize, Note>),
}

/// What the values of the parameters fix of a tape, whatever the cell (K1 specification G8 for the exact parts; G10
/// for lists of numbers, ranges, lengths and positions): computed once, for every cell of a call, and good for every
/// later call with the same values ([`Fixed::of`]).
#[derive(Clone, Debug)]
pub struct Fixed<I> {
    /// For each instruction, what the parameter values fix of it.
    parts: Vec<Option<Part<I>>>,
    /// Each symbol's place among the symbols of its kind.
    places: Vec<usize>,
}

/// A tape with the values of one call's parameters.
#[derive(Clone, Debug)]
pub struct Prepared<'a, I: Clone> {
    tape: &'a Tape,
    fixed: Cow<'a, Fixed<I>>,
}

impl<I: Clone> Fixed<I> {
    /// The tape prepared with what was fixed of it before. `tape` must be the tape this was made of
    /// ([`fix`]); it holds for the parameter values it was made with.
    pub fn of<'a>(&'a self, tape: &'a Tape) -> Prepared<'a, I> {
        Prepared {
            tape,
            fixed: Cow::Borrowed(self),
        }
    }
}

/// A typed number, a range's element, a list's length: the number itself where it is within the length limit.
fn number<I: Enclosure>(value: &Rational) -> Known<I> {
    cell::settled(cell::outcome(exact::kept(value.clone()), &[]))
}

/// Prepares a tape for one call: `parameters` holds one value per parameter, in the order of the tape's symbols.
pub fn prepare<'a, I: Enclosure>(tape: &'a Tape, parameters: &[f64]) -> Result<Prepared<'a, I>, EvaluationError> {
    Ok(Prepared {
        tape,
        fixed: Cow::Owned(fix(tape, parameters)?),
    })
}

/// What the values of the parameters fix of a tape: `parameters` holds one value per parameter, in the order of the
/// tape's symbols.
pub fn fix<I: Enclosure>(tape: &Tape, parameters: &[f64]) -> Result<Fixed<I>, EvaluationError> {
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
    let mut parts: Vec<Option<Part<I>>> = Vec::with_capacity(tape.code().len());
    // How many elements each list has on this call: a list's length depends on no cell.
    let mut lengths: Vec<Option<usize>> = Vec::with_capacity(tape.code().len());
    for (at, instruction) in tape.code().iter().enumerate() {
        let known = |operand: &usize| match &parts[*operand] {
            Some(Part::One(known)) => known,
            _ => unreachable!("this operand is a single value that the call fixes"),
        };
        let part = |operand: &usize| Operand {
            place: Place {
                at: *operand,
                element: 0,
            },
            value: &known(operand).value,
            identity: &known(operand).identity,
        };
        // The value of an instruction that the loader has checked to be a typed number or a parameter.
        let exact = |operand: &usize| match &known(operand).identity {
            Identity::Number(number) => number,
            _ => unreachable!("a typed number or a parameter is an exact number"),
        };
        let fixed = if tape.exact()[at] {
            // The same operations as on a cell: what an exact part is does not depend on who computes it.
            let computed = match instruction {
                Instruction::Number(number) => cell::outcome(exact::kept(number.clone()), &[]),
                Instruction::Symbol(k) => cell::outcome(exact::kept(exact_parameters[places[*k]].clone()), &[]),
                Instruction::Unary(operation, a) => cell::unary(&nothing, *operation, part(a)),
                Instruction::Binary(operation, a, b) => cell::binary(&nothing, *operation, part(a), part(b)),
                Instruction::Pown(a, n) => cell::pown(part(a), *n),
                _ => unreachable!("only these instructions are exact parts"),
            };
            Some(Part::One(cell::settled(computed)))
        } else {
            let many = |numbers: &[Rational]| {
                let (values, identities) = numbers
                    .iter()
                    .map(|value| {
                        let known = number(value);
                        (known.value, known.identity)
                    })
                    .unzip();
                Part::Many(values, identities)
            };
            match instruction {
                Instruction::Numbers(numbers) => Some(many(numbers)),
                Instruction::Range { start, step, end } => {
                    Some(many(&range(at, exact(start), exact(step), exact(end))?))
                }
                Instruction::Length(list) => {
                    let length = lengths[*list].expect("the loader checks that this operand is a list");
                    Some(Part::One(number(&Rational::from(length as i64))))
                }
                Instruction::Index { list, index } => {
                    let length = lengths[*list].expect("the loader checks that this operand is a list");
                    let position = exact(index);
                    Some(Part::Element(if !position.is_integer() {
                        Err(Note::IndexNotWhole)
                    } else {
                        // Positions count from 1.
                        let place = position.floor().to_u64().and_then(|p| p.checked_sub(1));
                        place
                            .map(|p| p as usize)
                            .filter(|p| *p < length)
                            .ok_or(Note::IndexOutOfRange)
                    }))
                }
                Instruction::Decided {
                    number: decided,
                    cap,
                    differentiable,
                } => {
                    let known: Known<I> = number(decided);
                    Some(Part::One(cell::settled(Known {
                        value: known.value.capped(*cap, *differentiable),
                        identity: known.identity,
                    })))
                }
                _ => None,
            }
        };
        // Operations go element by element: two lists up to the shorter length.
        let shortest = |a: &usize, b: &usize| match (lengths[*a], lengths[*b]) {
            (Some(x), Some(y)) => Some(x.min(y)),
            (x, y) => x.or(y),
        };
        lengths.push(match (instruction, &fixed) {
            (_, Some(Part::Many(values, _))) => Some(values.len()),
            (Instruction::List(elements), _) => Some(elements.len()),
            (Instruction::Unary(_, a) | Instruction::Pown(a, _), _) => lengths[*a],
            (Instruction::Affine { value, .. } | Instruction::Keep { value, .. }, _) => lengths[*value],
            (Instruction::Binary(_, a, b), _) => shortest(a, b),
            _ => None,
        });
        parts.push(fixed);
    }
    Ok(Fixed { parts, places })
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
struct Walk<'a, I> {
    values: &'a mut Vec<Value<I>>,
    /// For each instruction, the identity of its value, or of each element of its list.
    what: &'a mut Vec<What>,
    /// What the call fixes, which is the same on every cell.
    parts: &'a [Option<Part<I>>],
}

/// What an instruction's value is: of a single number, or of each element of a list.
#[derive(Clone, Debug)]
enum What {
    /// What the call's preparation holds for this instruction.
    Part,
    One(Identity),
    Many(Vec<Identity>),
}

/// The memory of one evaluation, to be used again for the next cell (K1 specification G10): a call that evaluates
/// many cells asks the allocator once for all of them, not once per cell.
#[derive(Clone, Debug)]
pub struct Workspace<I> {
    evaluation: Evaluation<I>,
    what: Vec<What>,
}

impl<I> Workspace<I> {
    /// Drops what the last evaluation left (a list's elements can be many) and keeps the memory of the walk itself.
    pub fn clear(&mut self) {
        self.evaluation.values.clear();
        self.evaluation.notes.clear();
        self.what.clear();
    }
}

impl<I> Default for Workspace<I> {
    fn default() -> Self {
        Workspace {
            evaluation: Evaluation {
                values: Vec::new(),
                notes: Vec::new(),
            },
            what: Vec::new(),
        }
    }
}

impl<I: Enclosure> Walk<'_, I> {
    /// How many elements the list of an instruction has; `None` for a single number.
    fn length(&self, at: usize) -> Option<usize> {
        match &self.values[at] {
            Value::Scalar(_) => None,
            Value::List(elements) => Some(elements.len()),
        }
    }

    /// The value of an instruction as an operand: its element `k`, or the single number for every `k`.
    fn operand(&self, at: usize, k: usize) -> Operand<'_, I> {
        match (&self.values[at], &self.what[at]) {
            (Value::Scalar(x), What::Part) => match &self.parts[at] {
                Some(Part::One(known)) => Operand {
                    place: Place { at, element: 0 },
                    value: x,
                    identity: &known.identity,
                },
                _ => unreachable!("a single value that the call fixes"),
            },
            (Value::List(elements), What::Part) => match &self.parts[at] {
                Some(Part::Many(_, identities)) => Operand {
                    place: Place { at, element: k },
                    value: &elements[k],
                    identity: &identities[k],
                },
                _ => unreachable!("a list that the call fixes"),
            },
            (Value::Scalar(x), What::One(identity)) => Operand {
                place: Place { at, element: 0 },
                value: x,
                identity,
            },
            (Value::List(elements), What::Many(identities)) => Operand {
                place: Place { at, element: k },
                value: &elements[k],
                identity: &identities[k],
            },
            _ => unreachable!("a single number has one identity, and a list one for each element"),
        }
    }

    /// One result per element: of one operand, or of several, element by element (two lists up to the shorter
    /// length, and a single number with every element of a list).
    fn each(&self, operands: &[usize], f: impl Fn(&Cell<'_, I>, &dyn Fn(usize) -> usize) -> Known<I>) -> Made<I> {
        let cell = Cell { values: self.values };
        let lengths = operands.iter().filter_map(|at| self.length(*at));
        match lengths.min() {
            None => Made::One(f(&cell, &|_| 0)),
            Some(length) => Made::Many((0..length).map(|k| f(&cell, &|_| k)).collect()),
        }
    }

    fn push(&mut self, made: Made<I>) {
        match made {
            Made::One(mut known) => {
                cell::settle(&mut known);
                self.values.push(Value::Scalar(known.value));
                self.what.push(What::One(known.identity));
            }
            Made::Many(elements) => {
                let settled = elements.into_iter().map(cell::settled);
                let (values, identities) = settled.map(|known| (known.value, known.identity)).unzip();
                self.values.push(Value::List(values));
                self.what.push(What::Many(identities));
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

impl<I: Enclosure> Prepared<'_, I> {
    /// Evaluates the tape on one cell: `boxes` holds one enclosure per box symbol, in the order of the tape's
    /// symbols.
    pub fn evaluate(&self, boxes: &[I]) -> Result<Evaluation<I>, EvaluationError> {
        let mut workspace = Workspace::default();
        self.evaluate_in(boxes, &mut workspace)?;
        Ok(workspace.evaluation)
    }

    /// Evaluates the tape on one cell in a workspace, whose memory the next cell uses again. The evaluation is the
    /// same as [`Prepared::evaluate`] gives.
    pub fn evaluate_in<'w>(
        &self,
        boxes: &[I],
        workspace: &'w mut Workspace<I>,
    ) -> Result<&'w Evaluation<I>, EvaluationError> {
        let tape = self.tape;
        if boxes.len() != tape.count(SymbolKind::Box) {
            return Err(EvaluationError::Inputs);
        }
        let Workspace { evaluation, what } = workspace;
        let Evaluation { values, notes } = evaluation;
        values.clear();
        what.clear();
        notes.clear();
        values.reserve(tape.code().len());
        what.reserve(tape.code().len());
        let mut walk = Walk {
            values,
            what,
            parts: &self.fixed.parts,
        };
        for (at, instruction) in tape.code().iter().enumerate() {
            let made = match (&self.fixed.parts[at], instruction) {
                (Some(Part::One(known)), _) => {
                    walk.values.push(Value::Scalar(known.value.clone()));
                    walk.what.push(What::Part);
                    continue;
                }
                (Some(Part::Many(values, _)), _) => {
                    walk.values.push(Value::List(values.clone()));
                    walk.what.push(What::Part);
                    continue;
                }
                (Some(Part::Element(found)), Instruction::Index { list, .. }) => Made::One(match found {
                    Ok(k) => {
                        let element = walk.operand(*list, *k);
                        Known {
                            value: element.value.clone(),
                            identity: element.canonical(),
                        }
                    }
                    Err(note) => {
                        notes.push((at, *note));
                        plain(I::nowhere())
                    }
                }),
                (Some(Part::Element(_)), _) => unreachable!("only a position in a list is fixed so"),
                (None, instruction) => self.on_the_cell(&walk, boxes, instruction),
            };
            walk.push(made);
        }
        Ok(&workspace.evaluation)
    }

    /// An instruction whose value depends on the cell.
    fn on_the_cell(&self, walk: &Walk<'_, I>, boxes: &[I], instruction: &Instruction) -> Made<I> {
        let places = &self.fixed.places;
        match instruction {
            Instruction::Symbol(k) => Made::One(plain(boxes[places[*k]].clone())),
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
            Instruction::Number(_)
            | Instruction::Numbers(_)
            | Instruction::Range { .. }
            | Instruction::Index { .. }
            | Instruction::Length(_)
            | Instruction::Decided { .. } => unreachable!("the call fixes this instruction"),
        }
    }
}

impl<I> Evaluation<I> {
    /// The tape's result.
    pub fn result(&self, tape: &Tape) -> &Value<I> {
        &self.values[tape.result()]
    }
}
