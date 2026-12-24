// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The Equation service (mirrors `src/lib/symbolic-engine/equation/service/`): reading the rows ([`input`]) and the
//! worker-owned entry that answers a request ([`service`]).

pub mod input;
#[allow(
    clippy::module_inception,
    reason = "one module per TypeScript file: `service/service.ts` is `service::service`"
)]
pub mod service;

#[cfg(test)]
mod large_answer_tests;
