// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! One function for each method of `rezanova-bigint` that our proofs are about. See `Cargo.toml`.

/// The work meters, which `rezanova-numerics` offers as its own. They do not depend on the digit size.
pub mod meters {
    use rezanova_bigint::cost::{Budget, Cost, Counting, Meter, Stop, Unmetered};

    pub fn unmetered(meter: &mut Unmetered, amount: Cost) -> Result<(), Stop> {
        meter.charge(amount)
    }
    pub fn counting(meter: &mut Counting, amount: Cost) -> Result<(), Stop> {
        meter.charge(amount)
    }
    pub fn budget(meter: &mut Budget, amount: Cost) -> Result<(), Stop> {
        meter.charge(amount)
    }
}
