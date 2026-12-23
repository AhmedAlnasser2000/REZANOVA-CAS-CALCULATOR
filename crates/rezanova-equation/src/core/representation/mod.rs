// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The representation layer (port of `core/representation/`): the hash-consed expression store, relations and
//! problems, MathJSON, transforms and proof logs, solution sets, exact evaluation and enclosures.

pub mod angles;
pub mod arc_unit;
pub mod closed_zero;
pub mod defined_folds;
pub mod digest;
pub mod enclosure;
pub mod evaluate;
pub mod expression;
pub mod formula;
pub mod kernel_identity;
pub mod log_zero;
pub mod mathjson;
pub mod real_order;
pub mod relation;
pub mod root_identity;
pub mod solution_set;
pub mod transform;
pub mod unit_circle;
