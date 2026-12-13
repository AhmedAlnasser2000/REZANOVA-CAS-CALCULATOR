// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact arithmetic over ℤ and ℚ, dense polynomials, gcds, resultants, factorization and linear algebra (mirrors
//! `core/algebra/`).

pub mod bigfloat;
pub mod bivariate_series;
pub mod domain;
pub mod factor;
pub mod factor_multivariate;
pub mod finite_field;
pub mod hensel;
pub mod hybrid;
pub mod integer;
pub mod lattice_cut;
pub mod lecerf;
pub mod lecerf2007;
pub mod linear;
pub mod lll;
pub mod lll_float;
pub mod modular;
pub mod multivariate;
#[cfg(any(test, feature = "profile"))]
pub mod multivariate_text;
pub mod mv_hensel;
pub mod mv_recombine;
pub mod number_field;
pub mod number_field_factor;
pub mod polynomial;
pub mod polynomial_division;
pub mod polynomial_gcd;
pub mod rational;
pub mod recursive;
pub mod relative_van_hoeij;
pub mod square_free;
pub mod subresultant;
pub mod trager;
pub mod van_hoeij;
pub mod wang_eez;
