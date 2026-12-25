// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! What the factoring cascade and its splitting methods share (`word/factor/`, `word/ecm.rs`, `word/pratt.rs`): how a
//! method ends, and the cost of modular products at a width.

use rezanova_bigint::cost::Cost;

use super::arith::Modular;
use crate::meter::{Stop, mulmod64_cost, mulmod128_cost};

/// The cost of `count` modular products at the width of `M`.
pub(super) fn products<M: Modular>(count: u64) -> Cost {
    if M::BITS == u64::BITS {
        mulmod64_cost(count)
    } else {
        mulmod128_cost(count)
    }
}

/// How a splitting method ended.
pub(super) enum Split {
    /// A factor of the part, possibly trivial (the cascade checks it).
    Found(u128),
    /// The method ran to its bounds without a factor.
    Failed,
    /// The meter refused a charge.
    Stopped(Stop),
}
