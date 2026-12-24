// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Printers (`src/lib/display/printer/`). Only the Equation printer's functions are ported: the response uses them
//! directly, never through the printer adapter (`equationPrinter`), so the adapter is not ported.

pub mod equation;
pub mod order;
