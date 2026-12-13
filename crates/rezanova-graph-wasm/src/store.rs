// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The tape store and the batch call (K1 specification G6): everything the boundary does, as plain functions over
//! bytes, so that it is tested natively and the WebAssembly exports only pass bytes through.
//!
//! - **Loading** a tape (its JSON text) gives a handle, or a refusal with its reason.
//! - **One call evaluates one tape on a whole batch of boxes** for one set of parameter values, and nothing more:
//!   there is no clock here, no time limit and no state between calls beyond the loaded tapes. What the tape
//!   computes from numbers and parameters alone (its exact parts, K1 specification G8) is computed once per call.
//! - **Shortened tapes** are made only when the call asks, are held in the same store, and are addressed by handle.
//!   A shortened tape is valid for the parameter values and the cell it was made for, and for every cell inside it;
//!   any other use is refused, never answered.
//! - **A new handle is the lowest free one,** so an instance that has released what it made answers a call with the
//!   same bytes as a fresh instance.
//!
//! **A batch** (little-endian): `u32` flags (bit 0: make shortened tapes), `u32` number of boxes, one `f64` per
//! parameter, then for each box one pair of `f64` bounds per box symbol.
//!
//! **The answer** (little-endian): `u32` number of boxes, `u32` kind (0: one number per box, 1: a list per box);
//! then for each box `u32` number of elements (1 for a single number), `u32` handle of its shortened tape (0: none),
//! `u32` note (0: none, 1: a list position that is not whole, 2: a list position outside the list), `u32` zero; and
//! for each element `f64` lower bound, `f64` upper bound, `u32` decoration (0 ill, 1 trv, 2 def, 3 dac, 4 com),
//! `u32` differentiable (0 or 1). An element with no value has the bounds `+∞`, `−∞`.

use std::collections::BTreeSet;

use rezanova_graph::base::Decoration;
use rezanova_graph::base::evaluate::{EvaluationError, Fixed, Note, Value, Workspace, fix};
use rezanova_graph::base::json::JsonErrorKind;
use rezanova_graph::base::shorten::shorten;
use rezanova_graph::base::tape::{Kind, Part, SymbolKind, Tape, TapeError};
use rezanova_graph::kernel::interval::{Decorated, Interval};

/// The most tapes one instance holds, loaded and shortened together. Reaching it is a refusal, never a silent
/// eviction. (A first value; the final one follows the long run of K6.)
pub const MAX_TAPES: usize = 16_384;

/// Status: done; the output is the answer.
pub const OK: u32 = 0;
/// Status: the tape's text is not UTF-8.
pub const NOT_UTF8: u32 = 1;
/// Status: the tape is refused; the output says why.
pub const TAPE_REFUSED: u32 = 2;
/// Status: no tape has this handle.
pub const NO_SUCH_TAPE: u32 = 3;
/// Status: the batch's bytes are not a batch for this tape; the output says why.
pub const BAD_BATCH: u32 = 4;
/// Status: the evaluation is refused; the output says why.
pub const EVALUATION_REFUSED: u32 = 5;
/// Status: the store is full.
pub const STORE_FULL: u32 = 6;
/// Status: a shortened tape was called with other parameter values, or on a cell outside the one it was made for.
pub const NOT_MADE_FOR: u32 = 7;

/// Bit 0 of a batch's flags: make a shortened tape for each box that has one.
pub const SHORTEN: u32 = 1;

/// A refusal: its status, and its reason as a small JSON document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// One of the status constants of this module, never [`OK`].
    pub status: u32,
    /// The reason.
    pub reason: String,
}

fn refuse<T>(status: u32, reason: String) -> Result<T, Refusal> {
    Err(Refusal { status, reason })
}

/// What a shortened tape was made for.
struct MadeFor {
    /// The parameter values, by their bits.
    parameters: Vec<u64>,
    /// The cell: one interval per box symbol.
    cell: Vec<Interval<f64>>,
}

/// What the parameter values of a call fixed of a tape (its exact parts, K1 specification G8), with those values
/// by their bits: the next call with the same values does not compute it again (G10).
type Kept = (Vec<u64>, Fixed<Decorated<f64>>);

struct Entry {
    tape: Tape,
    made_for: Option<MadeFor>,
    /// From the last call that evaluated a box of this tape.
    kept: Option<Kept>,
}

/// The working memory of a call, used again by the next one: it holds no value between calls.
#[derive(Default)]
struct Scratch {
    workspace: Workspace<Decorated<f64>>,
    cell: Vec<Interval<f64>>,
    boxes: Vec<Decorated<f64>>,
}

/// The tapes one instance holds.
#[derive(Default)]
pub struct Store {
    /// The tape with handle `h` is `entries[h − 1]`.
    entries: Vec<Option<Entry>>,
    /// The places of released tapes, lowest first.
    free: BTreeSet<usize>,
    scratch: Scratch,
}

fn tape_reason(error: &TapeError) -> String {
    let at = |detail: &str, instruction: &usize| {
        format!(r#"{{"reason":"tape","detail":"{detail}","instruction":{instruction}}}"#)
    };
    match error {
        TapeError::Json(error) => {
            let kind = match error.kind {
                JsonErrorKind::UnexpectedEnd => "unexpected-end",
                JsonErrorKind::UnexpectedByte => "unexpected-byte",
                JsonErrorKind::TooDeep => "too-deep",
                JsonErrorKind::BadNumber => "bad-number",
                JsonErrorKind::BadString => "bad-string",
                JsonErrorKind::RepeatedKey => "repeated-key",
                JsonErrorKind::TrailingText => "trailing-text",
            };
            format!(
                r#"{{"reason":"tape","detail":"json","kind":"{kind}","at":{}}}"#,
                error.at
            )
        }
        TapeError::Field(name) => format!(r#"{{"reason":"tape","detail":"field","field":"{name}"}}"#),
        TapeError::Contract => r#"{"reason":"tape","detail":"contract"}"#.into(),
        TapeError::InstructionCount => r#"{"reason":"tape","detail":"instruction-count"}"#.into(),
        TapeError::SymbolCount => r#"{"reason":"tape","detail":"symbol-count"}"#.into(),
        TapeError::Result => r#"{"reason":"tape","detail":"result"}"#.into(),
        TapeError::Shape(instruction) => at("shape", instruction),
        TapeError::UnknownOperator(instruction) => at("unknown-operator", instruction),
        TapeError::NotYet(instruction, part) => {
            let part = match part {
                Part::K2 => "K2",
                Part::K4 => "K4",
            };
            format!(r#"{{"reason":"tape","detail":"not-yet","instruction":{instruction},"part":"{part}"}}"#)
        }
        TapeError::Operand(instruction) => at("operand", instruction),
        TapeError::Kind(instruction) => at("kind", instruction),
        TapeError::NotExact(instruction) => at("not-exact", instruction),
        TapeError::Number(instruction, _) => at("number", instruction),
        TapeError::ListLength(instruction) => at("list-length", instruction),
    }
}

fn evaluation_reason(error: EvaluationError) -> String {
    match error {
        EvaluationError::Inputs => r#"{"reason":"evaluation","detail":"inputs"}"#.into(),
        EvaluationError::Parameter(k) => format!(r#"{{"reason":"evaluation","detail":"parameter","parameter":{k}}}"#),
        EvaluationError::RangeStep(at) => {
            format!(r#"{{"reason":"evaluation","detail":"range-step","instruction":{at}}}"#)
        }
        EvaluationError::ListLength(at) => {
            format!(r#"{{"reason":"evaluation","detail":"list-length","instruction":{at}}}"#)
        }
    }
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().expect("four bytes"))
}

fn f64_at(bytes: &[u8], at: usize) -> f64 {
    f64::from_le_bytes(bytes[at..at + 8].try_into().expect("eight bytes"))
}

fn write_element(out: &mut Vec<u8>, value: &Decorated<f64>) {
    let decoration: u32 = match value.decoration() {
        Decoration::Ill => 0,
        Decoration::Trv => 1,
        Decoration::Def => 2,
        Decoration::Dac => 3,
        Decoration::Com => 4,
    };
    out.extend_from_slice(&value.interval().lo().to_le_bytes());
    out.extend_from_slice(&value.interval().hi().to_le_bytes());
    out.extend_from_slice(&decoration.to_le_bytes());
    out.extend_from_slice(&u32::from(value.is_differentiable()).to_le_bytes());
}

impl Store {
    /// An empty store.
    pub fn new() -> Store {
        Store::default()
    }

    /// How many tapes the store holds.
    pub fn held(&self) -> usize {
        self.entries.len() - self.free.len()
    }

    fn room(&self) -> usize {
        MAX_TAPES - self.held()
    }

    /// Puts a tape at the lowest free place; the caller has checked that there is room.
    fn insert(&mut self, entry: Entry) -> u32 {
        let place = match self.free.pop_first() {
            Some(place) => {
                self.entries[place] = Some(entry);
                place
            }
            None => {
                self.entries.push(Some(entry));
                self.entries.len() - 1
            }
        };
        place as u32 + 1
    }

    fn entry(&self, handle: u32) -> Result<&Entry, Refusal> {
        let found = (handle as usize)
            .checked_sub(1)
            .and_then(|place| self.entries.get(place))
            .and_then(Option::as_ref);
        found.ok_or(Refusal {
            status: NO_SUCH_TAPE,
            reason: format!(r#"{{"reason":"no-such-tape","handle":{handle}}}"#),
        })
    }

    /// Loads a tape from its JSON text and gives its handle.
    pub fn load(&mut self, text: &[u8]) -> Result<u32, Refusal> {
        let Ok(text) = std::str::from_utf8(text) else {
            return refuse(NOT_UTF8, r#"{"reason":"not-utf8"}"#.into());
        };
        let tape = Tape::load(text).map_err(|error| Refusal {
            status: TAPE_REFUSED,
            reason: tape_reason(&error),
        })?;
        if self.room() == 0 {
            return refuse(STORE_FULL, format!(r#"{{"reason":"store-full","limit":{MAX_TAPES}}}"#));
        }
        Ok(self.insert(Entry {
            tape,
            made_for: None,
            kept: None,
        }))
    }

    /// Releases a tape. Shortened tapes made from it stay until they are released themselves.
    pub fn release(&mut self, handle: u32) -> Result<(), Refusal> {
        self.entry(handle)?;
        let place = handle as usize - 1;
        self.entries[place] = None;
        self.free.insert(place);
        // Free places at the end are given back, so that the store's size follows what it holds.
        while self.entries.last().is_some_and(Option::is_none) {
            self.entries.pop();
            self.free.remove(&self.entries.len());
        }
        Ok(())
    }

    /// Evaluates the tape with this handle on a batch (the layouts are in the module's documentation).
    pub fn evaluate(&mut self, handle: u32, batch: &[u8]) -> Result<Vec<u8>, Refusal> {
        self.entry(handle)?;
        let place = handle as usize - 1;
        // What the call before fixed of this tape and the working memory are taken out while the call runs, and put
        // back whatever it answers.
        let mut kept = self.entries[place].as_mut().and_then(|entry| entry.kept.take());
        let mut scratch = std::mem::take(&mut self.scratch);
        let answered = self.answer(handle, batch, &mut kept, &mut scratch);
        scratch.workspace.clear();
        self.scratch = scratch;
        if let Some(entry) = self.entries[place].as_mut() {
            entry.kept = kept;
        }
        let (mut out, shortened) = answered?;
        if shortened.len() > self.room() {
            return refuse(STORE_FULL, format!(r#"{{"reason":"store-full","limit":{MAX_TAPES}}}"#));
        }
        for (handle_at, entry) in shortened {
            let handle = self.insert(entry);
            out[handle_at..handle_at + 4].copy_from_slice(&handle.to_le_bytes());
        }
        Ok(out)
    }

    /// The answer to a batch, and the shortened tapes of the call, each with where its handle goes in the answer.
    #[allow(clippy::type_complexity)]
    fn answer(
        &self,
        handle: u32,
        batch: &[u8],
        kept: &mut Option<Kept>,
        scratch: &mut Scratch,
    ) -> Result<(Vec<u8>, Vec<(usize, Entry)>), Refusal> {
        let bad = |detail: String| Refusal {
            status: BAD_BATCH,
            reason: format!(r#"{{"reason":"batch",{detail}}}"#),
        };
        let entry = self.entry(handle)?;
        let tape = &entry.tape;
        let (box_symbols, parameter_count) = (tape.count(SymbolKind::Box), tape.count(SymbolKind::Parameter));
        if batch.len() < 8 {
            return Err(bad(r#""detail":"length""#.into()));
        }
        let (flags, count) = (u32_at(batch, 0), u32_at(batch, 4) as usize);
        if flags & !SHORTEN != 0 {
            return Err(bad(r#""detail":"flags""#.into()));
        }
        let expected = count
            .checked_mul(16 * box_symbols)
            .and_then(|boxes| boxes.checked_add(8 + 8 * parameter_count));
        if expected != Some(batch.len()) {
            return Err(bad(r#""detail":"length""#.into()));
        }
        let parameters: Vec<f64> = (0..parameter_count).map(|k| f64_at(batch, 8 + 8 * k)).collect();
        let parameter_bits: Vec<u64> = parameters.iter().map(|value| value.to_bits()).collect();
        if entry
            .made_for
            .as_ref()
            .is_some_and(|made_for| made_for.parameters != parameter_bits)
        {
            return refuse(
                NOT_MADE_FOR,
                r#"{"reason":"not-made-for","detail":"parameters"}"#.into(),
            );
        }

        let kind = tape.kinds()[tape.result()];
        let mut out = Vec::new();
        out.extend_from_slice(&(count as u32).to_le_bytes());
        out.extend_from_slice(&u32::from(kind == Kind::List).to_le_bytes());
        // The shortened tapes of this call, each with where its handle goes in the answer.
        let mut shortened: Vec<(usize, Entry)> = Vec::new();
        let mut at = 8 + 8 * parameter_count;
        // The tape's exact parts for this call's parameter values are those of the call before when the values are
        // the same, and are otherwise computed once, when the first box is evaluated (`kept`).
        // The memory of the evaluations, used again from box to box and from call to call.
        let Scratch { workspace, cell, boxes } = scratch;
        out.reserve(count * 40);
        for index in 0..count {
            cell.clear();
            for _ in 0..box_symbols {
                let interval = Interval::new(f64_at(batch, at), f64_at(batch, at + 8));
                cell.push(interval.ok_or_else(|| bad(format!(r#""detail":"box","box":{index}"#)))?);
                at += 16;
            }
            if let Some(made_for) = &entry.made_for {
                let inside = cell
                    .iter()
                    .zip(&made_for.cell)
                    .all(|(inner, outer)| inner.lo() >= outer.lo() && inner.hi() <= outer.hi());
                if !inside {
                    return refuse(
                        NOT_MADE_FOR,
                        format!(r#"{{"reason":"not-made-for","detail":"cell","box":{index}}}"#),
                    );
                }
            }
            boxes.clear();
            boxes.extend(cell.iter().map(|interval| Decorated::new(*interval)));
            let refused = |error| Refusal {
                status: EVALUATION_REFUSED,
                reason: evaluation_reason(error),
            };
            if index == 0 && !kept.as_ref().is_some_and(|(values, _)| *values == parameter_bits) {
                *kept = Some((parameter_bits.clone(), fix(tape, &parameters).map_err(refused)?));
            }
            let (_, fixed) = kept.as_ref().expect("fixed when the first box was evaluated");
            let evaluation = fixed.of(tape).evaluate_in(boxes, workspace).map_err(refused)?;
            let elements: &[Decorated<f64>] = match evaluation.result(tape) {
                Value::Scalar(value) => std::slice::from_ref(value),
                Value::List(values) => values,
            };
            let note: u32 = match evaluation.notes.first() {
                None => 0,
                Some((_, Note::IndexNotWhole)) => 1,
                Some((_, Note::IndexOutOfRange)) => 2,
            };
            out.extend_from_slice(&(elements.len() as u32).to_le_bytes());
            let handle_at = out.len();
            out.extend_from_slice(&0u32.to_le_bytes());
            out.extend_from_slice(&note.to_le_bytes());
            out.extend_from_slice(&0u32.to_le_bytes());
            elements.iter().for_each(|element| write_element(&mut out, element));
            if flags & SHORTEN != 0 {
                let short = shorten(tape, evaluation);
                if short.code().len() < tape.code().len() {
                    let made_for = MadeFor {
                        parameters: parameter_bits.clone(),
                        cell: cell.clone(),
                    };
                    shortened.push((
                        handle_at,
                        Entry {
                            tape: short,
                            made_for: Some(made_for),
                            kept: None,
                        },
                    ));
                }
            }
        }
        Ok((out, shortened))
    }
}
