// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! New Equation's request, rows and stored problem (mirrors `src/lib/new-equation/`, the parts the service uses,
//! W0C-1 PORT2b): the request and its check ([`types`]), the checks before solving ([`rows`]), whether a stored
//! problem holds the request's rows ([`problem_record`]) and the controlled error document ([`error`]).

pub mod error;
pub mod problem_record;
pub mod rows;
pub mod types;
