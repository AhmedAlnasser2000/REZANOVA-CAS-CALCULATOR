//! Real and complex algebraic numbers (mirrors `core/algebraic/`). `refine.rs` has no TypeScript twin: it holds
//! bisection (the recording mode, the method the recorded vectors use) and W0A-6's quadratic interval refinement.

pub mod arithmetic;
pub mod certificate;
#[cfg(test)]
mod certificate_tests;
pub mod complex;
pub mod complex_roots;
pub mod cyclotomic;
pub mod real_roots;
pub mod refine;
pub mod root_of;
pub mod shift;
