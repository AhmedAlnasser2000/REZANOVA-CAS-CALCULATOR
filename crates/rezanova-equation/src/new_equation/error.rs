// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The controlled error document (port of `src/lib/new-equation/error.ts`).

use rezanova_contract::document::{DEFAULT_ERROR_TITLE, error_document};
use rezanova_contract::json::Json;

/// `equationError(message, title)`: an ordinary controlled error; no completed Equation decision is asserted.
pub fn equation_error(message: &str, title: Option<&str>) -> Json {
    error_document(message, title.unwrap_or(DEFAULT_ERROR_TITLE))
}
