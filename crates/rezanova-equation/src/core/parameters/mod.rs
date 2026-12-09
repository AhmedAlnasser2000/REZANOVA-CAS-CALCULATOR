//! The parameters layer (port of `core/parameters/`): the sparse multivariate polynomials that the representation's
//! kernel identities use, and the parts of assumptions and constants the router and the row reading reach (PORT2b).
//! The parameters gate itself is PORT4's, the constants slice PORT3's.

pub mod assume;
pub mod bivariate;
pub mod constants;
pub mod mpoly;
pub mod shift;
pub mod specialize;
pub mod tidy;

#[cfg(test)]
mod constants_tests;
