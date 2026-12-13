// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Shared test helpers over the crate's `harness` module (the canonical vector text).
#![allow(dead_code)]

use rezanova_integration::execution::Ctx;
use rezanova_integration::harness;
use rezanova_integration::normalize::NormalizationInput;
use rezanova_integration::primitive::FormalDomain;

/// A generous context for replaying vectors.
pub fn ctx() -> Ctx {
    harness::ctx()
}

/// A lowered integrand from a G2 vector's node, root and supplied-restriction fields.
pub fn input(c: &mut Ctx, o: &FormalDomain, nodes: &str, root: &str, supplied: &str) -> NormalizationInput {
    harness::input(c, o, nodes, root, supplied).unwrap_or_else(|e| panic!("{e}"))
}
