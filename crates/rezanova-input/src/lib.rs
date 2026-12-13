// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-input`: the shared math input language (Wave 0, W0A-4 INPUT1; math input language spec).
//!
//! Part 4a reads MathLive LaTeX into a lossless surface tree and prints it back:
//! - [`parse_math`] reads a math row, and [`print`] gives canonical LaTeX;
//! - [`decl`] reads declaration rows (`let`, `var`, `param`, `function`, `sequence`, `index`, `matrix`, `field`);
//! - [`tokens`] holds the in-token markers for meanings, units and uncertainty;
//! - [`units`] fixes the unit-record and kind formats (units spec §5, §7, §13).
//!
//! Every unknown construct is a typed [`ParseError`], never a dropped or guessed token.
//!
//! Part 4b-1 binds rows ([`bind::bind`]): names to symbols with kinds, guards, origins and solve-for targets; built-in
//! functions and meanings; local variables; the visible defaults as readings with their switches; and diagnostics
//! with one-click fixes. Part 4b-2a adds inference across rows (functions from primes and dots, sequences from
//! subscripts, differential forms), Leibniz and partial derivatives, superscripts on function heads, and the rules for
//! notation that reads two ways. Part 4b-2b adds angles and the rest of the problem checker's binder rules. Nothing
//! here evaluates or simplifies.
//!
//! Part 4c-1's [`contract`] takes rows and gives the bound problem as versioned JSON, for the WebAssembly boundary
//! (`rezanova-input-wasm`) and every later consumer.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod atoms;
pub mod bind;
pub mod contract;
pub mod decl;
pub mod error;
pub mod lex;
mod math;
pub mod print;
pub mod sexp;
pub mod text;
pub mod tokens;
pub mod tree;
pub mod units;

pub use error::{ErrorKind, ParseError};
pub use math::{MAX_DEPTH, parse_math};
pub use print::print;
pub use tree::Node;
