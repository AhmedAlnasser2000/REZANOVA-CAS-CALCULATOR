// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-equation`: Equation's exact core in Rust (Wave 0).
//!
//! W0A-2 SPIKE1 seeds this crate with faithful ports of the TypeScript engine's three timed kernels: univariate
//! factorization over ℚ (square-free decomposition, Cantor–Zassenhaus modulo a word prime, multifactor Hensel
//! lifting, Zassenhaus recombination), CAD projection and exact signs at real algebraic points (subresultant
//! resultants, real root isolation, interval evaluation with the Liouville bound), and reduced Gröbner bases
//! (Buchberger with the Gebauer–Möller criteria). Same algorithms, prime choices and seeded generator as
//! TypeScript, so outputs are identical; every operation is metered through [`execution::Ctx`] as in production.
//! W0C keeps and extends this crate (W0C-1, `docs/architecture/equation/w0c1-port-spec.md`): each module mirrors one
//! TypeScript file at the same path under `core/` (`core/algebra/factor.rs` for `core/algebra/factor.ts`).

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod core;
pub mod harness;
pub mod new_equation;
pub mod presentation;
pub mod result;
pub mod result_read;
pub mod service;
pub mod stored_polynomials;
