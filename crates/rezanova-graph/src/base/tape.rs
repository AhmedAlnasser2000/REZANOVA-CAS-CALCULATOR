// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The tape (K1 specification G5): a formula as a list of instructions in register form, the contract
//! `rezanova-graph/tape` version 1.
//!
//! Every instruction produces one value, numbered by the instruction's place in the list, and reads values of
//! earlier instructions by their numbers. A value may be read any number of times, so a part of a formula that
//! appears twice is computed once (Keeter 2020, §2). The JSON form:
//!
//! ```json
//! { "contract": "rezanova-graph/tape", "version": 1,
//!   "symbols": [{ "name": "x", "kind": "box" }, { "name": "a", "kind": "parameter" }],
//!   "code": [["symbol", 0], ["symbol", 1], ["mul", 0, 1], ["number", "0.1"], ["add", 2, 3]],
//!   "result": 4 }
//! ```
//!
//! Loading checks everything that can be checked before any evaluation, refuses with a typed reason, and merges
//! instructions that compute the same thing from the same values, so that sharing does not depend on who wrote the
//! tape. An unknown field or operator is refused, never ignored.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::interval::{Constant, Decoration};
use super::json::{self, Json, JsonError};
use super::rational::{DecimalError, Rational};

/// The contract's name.
pub const CONTRACT: &str = "rezanova-graph/tape";
/// The contract's version.
pub const VERSION: u32 = 1;
/// The most instructions a tape may hold: a limit on the document, as today's engine has.
pub const MAX_INSTRUCTIONS: usize = 512;
/// The most symbols a tape may name.
pub const MAX_SYMBOLS: usize = 64;
/// The most elements a list may have (the user's limit of 2026-12-09, final after G7).
pub const MAX_LIST_LENGTH: usize = 10_000;

/// What a symbol stands for in one evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolKind {
    /// A variable of the box: an interval.
    Box,
    /// A parameter, such as a slider's value: one exact double.
    Parameter,
}

/// A symbol of a tape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Symbol {
    /// Its name, for messages; the kernel does not read it.
    pub name: String,
    /// What it stands for.
    pub kind: SymbolKind,
}

/// Whether a value is one number or a list of numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// One number.
    Scalar,
    /// A list of numbers.
    List,
}

/// An operation of one operand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Unary {
    /// The opposite.
    Neg,
    /// The square root.
    Sqrt,
    /// The absolute value.
    Abs,
    /// The floor.
    Floor,
    /// The ceiling.
    Ceil,
    /// The nearest whole number, a tie going to the even one.
    Round,
    /// The sign.
    Sign,
}

/// An operation of two operands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Binary {
    /// The sum.
    Add,
    /// The difference.
    Sub,
    /// The product.
    Mul,
    /// The quotient.
    Div,
    /// The smaller.
    Min,
    /// The larger.
    Max,
    /// The floored remainder.
    Mod,
}

/// One instruction. Its operands are the numbers of earlier instructions.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Instruction {
    /// The value of a symbol, by its place among the tape's symbols.
    Symbol(usize),
    /// An exact number.
    Number(Rational),
    /// A named constant.
    Constant(Constant),
    /// An operation of one operand; on a list, element by element.
    Unary(Unary, usize),
    /// An operation of two operands; on lists, element by element up to the shorter length, and a single number
    /// with every element.
    Binary(Binary, usize, usize),
    /// A whole power.
    Pown(usize, i64),
    /// A list of single values.
    List(Vec<usize>),
    /// A list of exact numbers.
    Numbers(Vec<Rational>),
    /// The exact numbers `start + k·step` for `k = 0, 1, …` up to `end`. All three are exact values.
    Range {
        /// The first element.
        start: usize,
        /// The distance between elements; not zero.
        step: usize,
        /// The last element is the last one not beyond this.
        end: usize,
    },
    /// The element of a list at an exact whole position, counted from 1.
    Index {
        /// The list.
        list: usize,
        /// The position.
        index: usize,
    },
    /// The number of elements of a list.
    Length(usize),
    /// Made by shortening only: an earlier value, with a claim no stronger than recorded.
    Keep {
        /// The value kept.
        value: usize,
        /// The decoration recorded for what was dropped.
        cap: Decoration,
        /// The flag recorded for what was dropped.
        differentiable: bool,
    },
    /// Made by shortening only: a whole number that an operation was decided to give on the whole cell, with the
    /// claim recorded there.
    Decided {
        /// The value.
        number: Rational,
        /// The decoration recorded on the cell.
        cap: Decoration,
        /// The flag recorded on the cell.
        differentiable: bool,
    },
}

/// The part of the kernel that will bring an operator this part refuses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The elementary functions and powers with an exponent that is not whole.
    K2,
    /// Complex operators.
    K4,
}

/// Why a text is not loaded as a tape. An instruction is named by its place in the `code` list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TapeError {
    /// The text is not JSON.
    Json(JsonError),
    /// A member that the contract does not have, a missing one, or one of the wrong shape; the member's name.
    Field(&'static str),
    /// Not this contract, or not this version.
    Contract,
    /// More than [`MAX_INSTRUCTIONS`] instructions, or none.
    InstructionCount,
    /// More than [`MAX_SYMBOLS`] symbols.
    SymbolCount,
    /// An instruction that is not a list starting with an operator's name, or has the wrong number of operands.
    Shape(usize),
    /// An operator that no part of the kernel has.
    UnknownOperator(usize),
    /// An operator that a later part of the kernel brings.
    NotYet(usize, Part),
    /// An operand that is not the number of an earlier instruction, or a symbol that the tape does not have.
    Operand(usize),
    /// A list where a single number is needed, or the reverse.
    Kind(usize),
    /// An operand that must be an exact number (a number or a parameter) and is not.
    NotExact(usize),
    /// A number that is not decimal text.
    Number(usize, DecimalError),
    /// A list longer than [`MAX_LIST_LENGTH`].
    ListLength(usize),
    /// `result` is not the number of an instruction.
    Result,
}

/// A loaded tape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tape {
    symbols: Vec<Symbol>,
    code: Vec<Instruction>,
    kinds: Vec<Kind>,
    result: usize,
}

const UNARY: [(&str, Unary); 7] = [
    ("neg", Unary::Neg),
    ("sqrt", Unary::Sqrt),
    ("abs", Unary::Abs),
    ("floor", Unary::Floor),
    ("ceil", Unary::Ceil),
    ("round", Unary::Round),
    ("sign", Unary::Sign),
];

const BINARY: [(&str, Binary); 7] = [
    ("add", Binary::Add),
    ("sub", Binary::Sub),
    ("mul", Binary::Mul),
    ("div", Binary::Div),
    ("min", Binary::Min),
    ("max", Binary::Max),
    ("mod", Binary::Mod),
];

const LATER: [(&str, Part); 23] = [
    ("sin", Part::K2),
    ("cos", Part::K2),
    ("tan", Part::K2),
    ("asin", Part::K2),
    ("acos", Part::K2),
    ("atan", Part::K2),
    ("sinh", Part::K2),
    ("cosh", Part::K2),
    ("tanh", Part::K2),
    ("asinh", Part::K2),
    ("acosh", Part::K2),
    ("atanh", Part::K2),
    ("exp", Part::K2),
    ("ln", Part::K2),
    ("log", Part::K2),
    ("pow", Part::K2),
    ("root", Part::K2),
    ("cbrt", Part::K2),
    ("re", Part::K4),
    ("im", Part::K4),
    ("arg", Part::K4),
    ("conj", Part::K4),
    ("complex", Part::K4),
];

impl Tape {
    /// The symbols, in the tape's order.
    pub fn symbols(&self) -> &[Symbol] {
        &self.symbols
    }

    /// The instructions.
    pub fn code(&self) -> &[Instruction] {
        &self.code
    }

    /// Whether each instruction's value is one number or a list.
    pub fn kinds(&self) -> &[Kind] {
        &self.kinds
    }

    /// The number of the instruction whose value is the tape's result.
    pub fn result(&self) -> usize {
        self.result
    }

    /// How many of the symbols are of this kind.
    pub fn count(&self, kind: SymbolKind) -> usize {
        self.symbols.iter().filter(|symbol| symbol.kind == kind).count()
    }

    /// Reads a tape from its JSON text.
    pub fn load(text: &str) -> Result<Tape, TapeError> {
        let document = json::read(text).map_err(TapeError::Json)?;
        let Json::Object(members) = &document else {
            return Err(TapeError::Field("tape"));
        };
        for (name, _) in members {
            if !["contract", "version", "symbols", "code", "result"].contains(&name.as_str()) {
                return Err(TapeError::Field("unknown"));
            }
        }
        let member = |name: &'static str| document.get(name).ok_or(TapeError::Field(name));
        if member("contract")?.as_str() != Some(CONTRACT) || member("version")?.as_index() != Some(VERSION as usize) {
            return Err(TapeError::Contract);
        }
        let symbols = read_symbols(member("symbols")?)?;
        let written = member("code")?.as_array().ok_or(TapeError::Field("code"))?;
        if written.is_empty() || written.len() > MAX_INSTRUCTIONS {
            return Err(TapeError::InstructionCount);
        }
        let result = member("result")?
            .as_index()
            .filter(|&r| r < written.len())
            .ok_or(TapeError::Result)?;

        // Read, check and merge in one pass: `place[i]` is where written instruction i ended up.
        let mut merged = Merged::default();
        let mut place = Vec::with_capacity(written.len());
        for (at, item) in written.iter().enumerate() {
            let instruction = read_instruction(at, item, &place, &symbols)?;
            let kind = kind_of(at, &instruction, &merged, &symbols)?;
            place.push(merged.add(instruction, kind));
        }
        Ok(merged.finish(symbols, place[result]))
    }
}

fn read_symbols(value: &Json) -> Result<Vec<Symbol>, TapeError> {
    let written = value.as_array().ok_or(TapeError::Field("symbols"))?;
    if written.len() > MAX_SYMBOLS {
        return Err(TapeError::SymbolCount);
    }
    let mut symbols = Vec::with_capacity(written.len());
    for item in written {
        let Json::Object(members) = item else {
            return Err(TapeError::Field("symbols"));
        };
        if members.len() != 2 {
            return Err(TapeError::Field("symbols"));
        }
        let name = item
            .get("name")
            .and_then(Json::as_str)
            .ok_or(TapeError::Field("symbols"))?;
        let kind = match item.get("kind").and_then(Json::as_str) {
            Some("box") => SymbolKind::Box,
            Some("parameter") => SymbolKind::Parameter,
            _ => return Err(TapeError::Field("symbols")),
        };
        symbols.push(Symbol {
            name: String::from(name),
            kind,
        });
    }
    Ok(symbols)
}

/// The elements of a written list, when it is not too long.
fn list_elements(at: usize, operand: &Json) -> Result<&[Json], TapeError> {
    let elements = operand.as_array().ok_or(TapeError::Shape(at))?;
    if elements.len() > MAX_LIST_LENGTH {
        Err(TapeError::ListLength(at))
    } else {
        Ok(elements)
    }
}

/// One written instruction, with its operands already renumbered to where those instructions ended up.
fn read_instruction(at: usize, item: &Json, place: &[usize], symbols: &[Symbol]) -> Result<Instruction, TapeError> {
    let shape = TapeError::Shape(at);
    let parts = item.as_array().ok_or(shape.clone())?;
    let (name, operands) = match parts.split_first() {
        Some((Json::String(name), operands)) => (name.as_str(), operands),
        _ => return Err(shape),
    };
    let arity = |n: usize| {
        if operands.len() == n {
            Ok(())
        } else {
            Err(shape.clone())
        }
    };
    let value = |operand: &Json| {
        operand
            .as_index()
            .and_then(|i| place.get(i).copied())
            .ok_or(TapeError::Operand(at))
    };
    let number = |operand: &Json| {
        let text = operand.as_str().ok_or(shape.clone())?;
        Rational::from_decimal(text).map_err(|error| TapeError::Number(at, error))
    };
    let list = |operand| list_elements(at, operand);
    if let Some((_, operation)) = UNARY.iter().find(|(known, _)| *known == name) {
        arity(1)?;
        return Ok(Instruction::Unary(*operation, value(&operands[0])?));
    }
    if let Some((_, operation)) = BINARY.iter().find(|(known, _)| *known == name) {
        arity(2)?;
        return Ok(Instruction::Binary(
            *operation,
            value(&operands[0])?,
            value(&operands[1])?,
        ));
    }
    Ok(match name {
        "symbol" => {
            arity(1)?;
            Instruction::Symbol(
                operands[0]
                    .as_index()
                    .filter(|&k| k < symbols.len())
                    .ok_or(TapeError::Operand(at))?,
            )
        }
        "number" => {
            arity(1)?;
            Instruction::Number(number(&operands[0])?)
        }
        "constant" => {
            arity(1)?;
            Instruction::Constant(match operands[0].as_str() {
                Some("pi") => Constant::Pi,
                Some("e") => Constant::E,
                _ => return Err(shape),
            })
        }
        "pown" => {
            arity(2)?;
            Instruction::Pown(value(&operands[0])?, operands[1].as_whole().ok_or(shape)?)
        }
        "list" => {
            arity(1)?;
            Instruction::List(list(&operands[0])?.iter().map(value).collect::<Result<_, _>>()?)
        }
        "numbers" => {
            arity(1)?;
            Instruction::Numbers(list(&operands[0])?.iter().map(number).collect::<Result<_, _>>()?)
        }
        "range" => {
            arity(3)?;
            Instruction::Range {
                start: value(&operands[0])?,
                step: value(&operands[1])?,
                end: value(&operands[2])?,
            }
        }
        "index" => {
            arity(2)?;
            Instruction::Index {
                list: value(&operands[0])?,
                index: value(&operands[1])?,
            }
        }
        "length" => {
            arity(1)?;
            Instruction::Length(value(&operands[0])?)
        }
        _ => match LATER.iter().find(|(later, _)| *later == name) {
            Some((_, part)) => return Err(TapeError::NotYet(at, *part)),
            None => return Err(TapeError::UnknownOperator(at)),
        },
    })
}

/// Whether an instruction's value is a number or a list, or why its operands do not fit it.
fn kind_of(at: usize, instruction: &Instruction, merged: &Merged, symbols: &[Symbol]) -> Result<Kind, TapeError> {
    let kind = |value: &usize| merged.kinds[*value];
    let scalar = |value: &usize| {
        if kind(value) == Kind::Scalar {
            Ok(())
        } else {
            Err(TapeError::Kind(at))
        }
    };
    let list = |value: &usize| {
        if kind(value) == Kind::List {
            Ok(())
        } else {
            Err(TapeError::Kind(at))
        }
    };
    // An exact value is a number or a parameter, read as written.
    let exact = |value: &usize| match &merged.code[*value] {
        Instruction::Number(_) => Ok(()),
        Instruction::Symbol(k) if symbols[*k].kind == SymbolKind::Parameter => Ok(()),
        _ => Err(TapeError::NotExact(at)),
    };
    Ok(match instruction {
        Instruction::Symbol(_) | Instruction::Number(_) | Instruction::Constant(_) => Kind::Scalar,
        Instruction::Unary(_, a) | Instruction::Pown(a, _) => kind(a),
        Instruction::Binary(_, a, b) => {
            if kind(a) == Kind::List || kind(b) == Kind::List {
                Kind::List
            } else {
                Kind::Scalar
            }
        }
        Instruction::List(elements) => {
            elements.iter().try_for_each(scalar)?;
            Kind::List
        }
        Instruction::Numbers(_) => Kind::List,
        Instruction::Range { start, step, end } => {
            [start, step, end].into_iter().try_for_each(exact)?;
            Kind::List
        }
        Instruction::Index { list: from, index } => {
            list(from)?;
            exact(index)?;
            Kind::Scalar
        }
        Instruction::Length(from) => {
            list(from)?;
            Kind::Scalar
        }
        Instruction::Keep { value, .. } => kind(value),
        Instruction::Decided { .. } => Kind::Scalar,
    })
}

/// Instructions without repeats: an instruction equal to an earlier one is that earlier one.
#[derive(Default)]
struct Merged {
    code: Vec<Instruction>,
    kinds: Vec<Kind>,
    seen: BTreeMap<Instruction, usize>,
}

impl Merged {
    /// The number of this instruction: an earlier equal one's, or a new one. A sum, a product, a minimum and a
    /// maximum do not depend on the order of their operands, so the operands are put in one order first.
    fn add(&mut self, instruction: Instruction, kind: Kind) -> usize {
        let instruction = match instruction {
            Instruction::Binary(operation, a, b)
                if a > b && matches!(operation, Binary::Add | Binary::Mul | Binary::Min | Binary::Max) =>
            {
                Instruction::Binary(operation, b, a)
            }
            other => other,
        };
        if let Some(&earlier) = self.seen.get(&instruction) {
            return earlier;
        }
        self.code.push(instruction.clone());
        self.kinds.push(kind);
        self.seen.insert(instruction, self.code.len() - 1);
        self.code.len() - 1
    }

    /// The tape of the instructions that the result needs, in their order.
    fn finish(self, symbols: Vec<Symbol>, result: usize) -> Tape {
        compact(symbols, self.code, self.kinds, result)
    }
}

/// The values an instruction reads.
pub(super) fn operands(instruction: &Instruction) -> Vec<usize> {
    match instruction {
        Instruction::Symbol(_)
        | Instruction::Number(_)
        | Instruction::Constant(_)
        | Instruction::Numbers(_)
        | Instruction::Decided { .. } => Vec::new(),
        Instruction::Unary(_, a) | Instruction::Pown(a, _) | Instruction::Length(a) => vec![*a],
        Instruction::Keep { value, .. } => vec![*value],
        Instruction::Binary(_, a, b) => vec![*a, *b],
        Instruction::Index { list, index } => vec![*list, *index],
        Instruction::List(elements) => elements.clone(),
        Instruction::Range { start, step, end } => vec![*start, *step, *end],
    }
}

/// The same instruction reading renumbered values.
pub(super) fn renumbered(instruction: &Instruction, to: &[usize]) -> Instruction {
    match instruction {
        Instruction::Unary(operation, a) => Instruction::Unary(*operation, to[*a]),
        Instruction::Pown(a, n) => Instruction::Pown(to[*a], *n),
        Instruction::Length(a) => Instruction::Length(to[*a]),
        Instruction::Keep {
            value,
            cap,
            differentiable,
        } => Instruction::Keep {
            value: to[*value],
            cap: *cap,
            differentiable: *differentiable,
        },
        Instruction::Binary(operation, a, b) => Instruction::Binary(*operation, to[*a], to[*b]),
        Instruction::Index { list, index } => Instruction::Index {
            list: to[*list],
            index: to[*index],
        },
        Instruction::List(elements) => Instruction::List(elements.iter().map(|element| to[*element]).collect()),
        Instruction::Range { start, step, end } => Instruction::Range {
            start: to[*start],
            step: to[*step],
            end: to[*end],
        },
        leaf => leaf.clone(),
    }
}

/// Drops every instruction that the result does not need (one walk backwards over the needed values, as in Keeter
/// 2020, Algorithm 2) and renumbers the rest.
pub(super) fn compact(symbols: Vec<Symbol>, code: Vec<Instruction>, kinds: Vec<Kind>, result: usize) -> Tape {
    let mut needed = vec![false; code.len()];
    needed[result] = true;
    for at in (0..code.len()).rev() {
        if needed[at] {
            for operand in operands(&code[at]) {
                needed[operand] = true;
            }
        }
    }
    let mut to = vec![usize::MAX; code.len()];
    let (mut kept_code, mut kept_kinds) = (Vec::new(), Vec::new());
    for at in 0..code.len() {
        if needed[at] {
            to[at] = kept_code.len();
            kept_code.push(renumbered(&code[at], &to));
            kept_kinds.push(kinds[at]);
        }
    }
    Tape {
        symbols,
        code: kept_code,
        kinds: kept_kinds,
        result: to[result],
    }
}
