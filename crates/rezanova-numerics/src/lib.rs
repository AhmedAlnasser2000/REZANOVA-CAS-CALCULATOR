// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-numerics`: certified arbitrary-precision numerics, shared by REZANOVA's workspaces
//! (`docs/architecture/numerics/numerics-roadmap.md`).
//!
//! Every ball has a proved error bound, and every result and every work count is the same natively and in
//! WebAssembly, with 32- or 64-bit digits, in any call order.
//!
//! **Today the crate holds**
//! - exact numbers m·2^e ([`Dyadic`], gate N1), never rounded;
//! - balls ([`Ball`], gate N2): a middle and a radius, and the exact value always lies inside;
//! - rounded numbers without an error bound ([`Rounded`], gate N2), for methods that check their result in another way;
//! - long sums of products of both kinds, rounded once at the end ([`Ball::sum_of_products`]).
//!
//! Every operation tells a [`Meter`] its cost before it runs, and the meter may refuse it ([`cost`]).

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod ball;
pub mod cost;
mod dyadic;
mod log2;
mod meter;
mod radius;
mod round;
mod rounded;
mod sum;
mod window;

pub use ball::Ball;
pub use dyadic::{Dyadic, EXP_LIMIT, MAX_BITS};
pub use meter::{Budget, Counting, Meter, Refusal, Stop, Unmetered};
pub use radius::Radius;
pub use round::MAX_PRECISION;
pub use rounded::Rounded;
pub use sum::{MAX_PRODUCTS, Strided};
