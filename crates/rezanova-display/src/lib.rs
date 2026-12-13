// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-display`: what the app shows, with no maths (W0C-1 PORT2b, `docs/architecture/equation/w0c1-port-spec.md`
//! §12). It mirrors `src/lib/display/` and the LaTeX helpers of `src/lib/result-contract/`, byte for byte, so another
//! workspace's Rust engine can use it later without copying:
//!
//! - [`printer::equation`]: Equation math as visible LaTeX and plain text, and relations laid out for reading
//!   (`display/printer/equation.ts`);
//! - [`equation_math_latex`]: the canonical LaTeX every Equation math value carries in a document
//!   (`result-contract/equation-math-latex.ts`, with `exactSymbolLatex`).
//!
//! Values are MathJSON as `rezanova_contract::json::Json`; integers past 2⁵³ are `{ "num": "…" }` records, read with
//! `rezanova-bigint`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod equation_math_latex;
pub mod js;
pub mod printer;
