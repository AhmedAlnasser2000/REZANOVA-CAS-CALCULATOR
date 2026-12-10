// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Per-cell shortening of a tape (K1 specification G5), written once for any interval type.
//!
//! After an evaluation on a cell, an instruction that the evaluation has decided for the whole cell is replaced, and
//! everything that only it needed is dropped (Keeter 2020, Algorithms 1 and 2: decided minima and maxima, and one
//! walk backwards over what is still needed). The shortened tape gives, on that cell and on every cell inside it,
//! for the same parameter values, the same enclosures as the full tape, with claims that are never stronger.
//!
//! What a proof kernel adds to the published method:
//!
//! - **The dropped side must be defined on the whole cell** (`def` or better). `min(a, b)` with `a` below `b`
//!   everywhere is `a` only where `b` has a value; where `b` is undefined, so is the minimum.
//! - **The claim of what was dropped is kept.** The kept value carries the dropped side's decoration and flag as a
//!   cap, so the shortened tape never claims more than the full one did on the cell.
//! - **More than minima and maxima:** an absolute value of a one-signed operand becomes the operand or its
//!   opposite; a floor, ceiling, rounding or sign that takes one value on the cell becomes that number, with the
//!   decoration recorded there (again only when `def` or better).
//!
//! - **An exact part or a form that is kept stays behind a cap** (G8). The instructions after an exact part or a
//!   form read the number or the form's exact ends; after a minimum they read an enclosure. Replacing a decided
//!   minimum by its kept side without a cap would let the shortened tape compute a last digit more tightly than the
//!   full one.
//!
//! The floored remainder is not shortened: `x − q·y` in two rounded operations can be one place wider than the
//! remainder's own bounds. Lists are not shortened.

use alloc::vec::Vec;

use super::evaluate::{Evaluation, Value};
use super::interval::{Decoration, Enclosure};
use super::tape::{self, Binary, Instruction, Kind, Tape, Unary};

/// The tape shortened by what `evaluation` (of this tape, on one cell) has decided.
pub fn shorten<I: Enclosure>(tape: &Tape, evaluation: &Evaluation<I>) -> Tape {
    let scalar = |at: usize| match &evaluation.values[at] {
        Value::Scalar(x) => Some(x),
        Value::List(_) => None,
    };
    let mut code: Vec<Instruction> = Vec::with_capacity(tape.code().len());
    let mut kinds: Vec<Kind> = Vec::with_capacity(tape.code().len());
    // to[at]: the number, in the shortened tape, of the value of the full tape's instruction `at`.
    let mut to: Vec<usize> = Vec::with_capacity(tape.code().len());
    for (at, instruction) in tape.code().iter().enumerate() {
        let mut push = |instruction: Instruction| {
            code.push(instruction);
            kinds.push(tape.kinds()[at]);
            code.len() - 1
        };
        if tape.exact()[at] {
            // An exact part is computed once per call and other instructions read its exact number: it stays.
            to.push(push(tape::renumbered(instruction, &to)));
            continue;
        }
        // An exact part and a form are read through by the instructions after them: those take the exact number, or
        // the form's exact ends, in place of the enclosure (G8). What read a minimum, a maximum or an absolute value
        // in the full tape read an enclosure. So where the kept side is an exact part or a form it stays behind a
        // `Keep`, always: the shortened tape then computes what the full tape computes, to the last digit.
        let read_through = |a: usize| tape.exact()[a] || matches!(tape.code()[a], Instruction::Affine { .. });
        // A value kept in place of a minimum or maximum whose other side, `dropped`, is defined on the cell.
        let keep = |kept: usize, dropped: &I, behind_a_cap: bool| {
            if dropped.decoration() == Decoration::Com && dropped.is_differentiable() && !behind_a_cap {
                None
            } else {
                Some(Instruction::Keep {
                    value: kept,
                    cap: dropped.decoration(),
                    differentiable: dropped.is_differentiable(),
                })
            }
        };
        let decided = match instruction {
            Instruction::Unary(Unary::Abs, a) => match scalar(*a) {
                Some(x) if x.is_not_negative() && read_through(*a) => Some(push(Instruction::Keep {
                    value: to[*a],
                    cap: Decoration::Com,
                    differentiable: true,
                })),
                Some(x) if x.is_not_negative() => Some(to[*a]),
                Some(x) if x.is_not_positive() => Some(push(Instruction::Unary(Unary::Neg, to[*a]))),
                _ => None,
            },
            Instruction::Binary(operation @ (Binary::Min | Binary::Max), a, b) => match (scalar(*a), scalar(*b)) {
                (Some(x), Some(y)) => {
                    // For a minimum the kept side is the one never above the other; for a maximum the reverse.
                    let (x_wins, y_wins) = match operation {
                        Binary::Min => (x.is_never_above(y), y.is_never_above(x)),
                        _ => (y.is_never_above(x), x.is_never_above(y)),
                    };
                    let chosen = if x_wins && y.decoration() >= Decoration::Def {
                        Some((to[*a], y, read_through(*a)))
                    } else if y_wins && x.decoration() >= Decoration::Def {
                        Some((to[*b], x, read_through(*b)))
                    } else {
                        None
                    };
                    chosen.map(|(kept, dropped, capped)| match keep(kept, dropped, capped) {
                        Some(capped) => push(capped),
                        None => kept,
                    })
                }
                _ => None,
            },
            Instruction::Unary(Unary::Floor | Unary::Ceil | Unary::Round | Unary::Sign, _) => scalar(at)
                .filter(|result| result.decoration() >= Decoration::Def)
                .and_then(|result| {
                    result.single_value().map(|number| {
                        push(Instruction::Decided {
                            number,
                            cap: result.decoration(),
                            differentiable: result.is_differentiable(),
                        })
                    })
                }),
            _ => None,
        };
        to.push(decided.unwrap_or_else(|| push(tape::renumbered(instruction, &to))));
    }
    tape::compact(tape.symbols().to_vec(), code, kinds, to[tape.result()])
}
