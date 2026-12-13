// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-contract`: result-contract data with no maths (W0C-1, `docs/architecture/equation/w0c1-port-spec.md`
//! §3). [`json`] reads and writes JSON exactly as JavaScript's `JSON.parse` and `JSON.stringify` do for the values
//! the app exchanges, so a Rust document can be compared with TypeScript's byte for byte.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod binder_text;
pub mod document;
pub mod equation_problem_schema;
pub mod input_language;
pub mod json;
pub mod limits;
pub mod structured_value;
