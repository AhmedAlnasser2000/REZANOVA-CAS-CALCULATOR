//! `rezanova-input`: the shared math input language (Wave 0, W0A-4 INPUT1; math input language spec).
//!
//! Part 4a reads MathLive LaTeX into a lossless surface tree and prints it back:
//! - [`parse_math`] reads a math row, and [`print`] gives canonical LaTeX;
//! - [`decl`] reads declaration rows (`let`, `var`, `param`, `function`, `sequence`, `index`, `matrix`, `field`);
//! - [`tokens`] holds the in-token markers for meanings, units and uncertainty;
//! - [`units`] fixes the unit-record and kind formats (units spec §5, §7, §13).
//!
//! Nothing here binds, evaluates or simplifies: binding is part 4b, and every unknown construct is a typed
//! [`ParseError`], never a dropped or guessed token.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod atoms;
pub mod decl;
pub mod error;
pub mod lex;
mod math;
pub mod print;
pub mod sexp;
pub mod tokens;
pub mod tree;
pub mod units;

pub use error::{ErrorKind, ParseError};
pub use math::{MAX_DEPTH, parse_math};
pub use print::print;
pub use tree::Node;
