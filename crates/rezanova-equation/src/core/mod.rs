//! The solver's core, mirroring `src/lib/symbolic-engine/equation/core/`.

pub mod algebra;
pub mod algebraic;
pub mod cad;
pub mod composition;
pub mod constraints;
pub mod decide;
pub mod decision;
pub mod execution;
pub mod float;
pub mod generators;
pub mod insertion;
pub mod js_sort;
#[cfg(test)]
mod leaf_cases;
pub mod numeric;
pub mod parameters;
pub mod periodic;
pub mod representation;
pub mod systems;
#[cfg(test)]
pub(crate) mod test_support;
