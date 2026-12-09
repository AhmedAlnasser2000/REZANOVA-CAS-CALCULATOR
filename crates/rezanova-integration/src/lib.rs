// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-integration`: Integration's kernel in Rust (PORT1 onward; design in
//! `docs/architecture/calculus/integration-port-design1-spec.md`, plan in `integration-port1-spec.md`).
//!
//! Native ports of the TypeScript reconstruction kernel (`src/lib/symbolic-engine/integration/core/`), which stays
//! frozen as the parity referee. The mathematics and its results are ported exactly (normalizations, signs, order);
//! the TypeScript-specific plumbing (owner registries, forged-prototype checks, frames that emulate explicit stacks)
//! is replaced by Rust ownership. Only work and allocation budgets limit a computation (no size or degree caps).
//!
//! Layers (a module imports only lower layers):
//! - L0 [`execution`]: the metered context and typed errors;
//! - L1 [`integer`], [`rational`]: metered big integers and canonical rationals;
//! - L1 [`field`]: the exact ring and field traits every higher algorithm is generic over;
//! - L1 [`finite`]: small primes, prime fields F_p and Berlekamp's factorization over them;
//! - L1 [`modular`] (PORT3 G1a): the integers modulo m, for p-adic lifting, and rational reconstruction;
//! - L1 [`quadratic`]: real quadratic fields Q(√d) and the exact real-field operations of the readability algebra;
//! - L2 [`poly`]: dense univariate polynomials, division, GCD, pseudo- and monic division;
//! - L2 [`multivariate`]: sparse multivariate polynomials, their GCD and content;
//! - L2 [`sparse`] (PORT3 G1a): the sparse helpers of multivariate factorization: division by leading terms, shifts,
//!   specialization points, the square-free decomposition in the outer variable and integral normalization;
//! - L2 [`sturm`]: exact real-root counting by Sturm sequences;
//! - L2 [`subresultant`], [`square_free`], [`linear`]: Brown's subresultant PRS, square-free decomposition and exact
//!   linear systems;
//! - L3 [`rational_function`], [`quotient`]: rational function fields K(x), square-free quotients K[z]/(m);
//! - L3 [`factor`]: complete factorization over Q;
//! - L3 [`subresultant_specialization`] (PORT4 G2b): subresultant chains evaluated at a point;
//! - L3 [`poly_module`] (PORT4 G2b): the row Hermite form of polynomial matrices, TypeScript's elimination step for
//!   step, with its operations as evidence;
//! - L3 [`alg_matrix`] (PORT4 G2b): small exact matrices, inverted by TypeScript's elimination and checked exactly
//!   (a kernel vector certifies singularity);
//! - L3 [`univariate`], [`lattice`] (PORT3 G1b): certified factorization over Q of univariate images (Zassenhaus up
//!   to 10 modular factors; van Hoeij's knapsack lattice with an integral LLL above);
//! - L3 [`series`], [`lecerf`], [`line`] (PORT3 G1b): truncated series and Hensel lifting over Q and F_p, Lecerf's
//!   bivariate (2010) and multivariate (2007) recombinations, and his line reduction with word-size modular lifting;
//! - L3 [`mv_factor`] (PORT3 G1): multivariate factorization over Q, certified, in TypeScript's order (its choice of a
//!   point, a prime and the modular factors replayed node by node);
//! - L3 [`differential`], [`admission`]: differential fields (PORT2 G1): the [`differential::Differential`] trait, Q(x)
//!   with d/dx, one exponential t = e^{a(x)} over any differential base, and the admission of Q(x)(t);
//! - L4 [`execution_input`] (PORT2 G1): the integrand as the decision receives it, in Q(x) or Q(x)(t);
//! - L4 [`first_hermite`], [`first_residue`] (PORT2 G2a): Hermite reduction in t, and the residues and log terms of the
//!   residual (a nonconstant residue proves the integral non-elementary);
//! - L4 [`rde`], [`exp_sum`], [`exp_decision`] (PORT2 G2b): the rational Risch equation, the Laurent part integrated
//!   term by term (a Risch equation without a rational solution proves the integral non-elementary), and the
//!   exponential decision's candidate; [`first_primitive`]: an exponential answer's parts, log-term derivative
//!   certificates and conditions;
//! - L4 [`normalize`] (generalized to the exponential basis and classification in PORT2 G1), [`hermite`], [`primitive`], [`lrt`], [`decision`]: the rational decision (PORT1 G2): the
//!   integrand's normalization with its restrictions, Hermite reduction, Lazard–Rioboo–Trager and the candidate.
//! - L5 [`realform`], [`readable`]: the readability algebra (PORT1 G4): familiar ln and arctan forms (Rioboo), merged
//!   and scaled logs, and always-true conditions, proved by differentiation;
//! - L5 [`readable_exp`] (PORT2 G4): the same for exponential answers, with t = e^g as the variable of the logs in t;
//! - L7 [`contract`]: the versioned JSON boundary (problem in, result out) that the WebAssembly crate exports;
//! - test support: [`harness`], the G1 and G2 vector replay shared by the native tests and the WebAssembly harness
//!   build (nothing in the product module refers to it, so the linker leaves it out);
//! - L7 [`verify`], [`proof`]: independent verification by exact differentiation (PORT1 G3), and Rust's proof format
//!   v1 (canonical binary, bounded decoding, replay without producers);
//! - L7 [`exp_verify`] (PORT2 G3a): the same for exponential antiderivatives in Q(x)(t), with proof kind 2;
//! - L7 [`exp_certificate`] (PORT2 G3b): certificates that an exponential integrand has no elementary antiderivative
//!   (a nonconstant residue, or a Laurent coefficient's Risch equation without a rational solution), with proof kinds
//!   3 and 4.
//! - L4 [`nf_proof`] (PORT4 G2b): the number-field routines' proof records as plain data (remainder sequences,
//!   proven points, norms, Trager's factorization evidence);
//! - L5 [`algebraic`] (PORT4 G2a): algebraic extensions of Q and Q(x) and towers of them, one height seen as a field;
//! - L6 [`nf_prime`] (PORT4 G2a): a tower of number fields modulo a word-size prime as one simple extension
//!   (Ansari–Monagan's primitive element), with deterministic primes and tensor coordinates over Q;
//! - L6 [`nf_kron`] (PORT4 G2b): exact products over Q and its simple extensions by Kronecker substitution;
//! - L6 [`nf_modular`] (PORT4 G2a/G2b): polynomials over one prime's image, Chinese remaindering and MQRR in tensor
//!   coordinates, shared by the modular number-field routines;
//! - L6 [`alg_derivative`] (PORT4 G2b): d/dx on towers of algebraic extensions of Q(x), checked by dual numbers;
//! - L8 [`alg_factor`] (PORT4 G2b): factorization over a tower's field by Trager's norms, in TypeScript's order, and
//!   levels over algebraic fields;
//! - L7 [`nf_norm`] (PORT4 G2b): resultants with polynomial coefficients by proven points, and Trager's norms;
//! - L7 [`nf_resultant`] (PORT4 G2b): resultants over number fields, proven by the monic remainder sequence;
//! - L6 [`nf_gcd`] (PORT4 G2a, over `nf_prime`): the monic GCD over a number field by modular images, MQRR and exact division, with
//!   one prime's degree evidence;
//! - L4 [`tower_derivative`] (PORT3 G5a): a tower derivative's evidence and its check by dual numbers; every producer
//!   refuses to run once the context forbids producers ([`execution::Ctx::forbid_producers`]), for replay.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

pub mod admission;
pub mod alg_derivative;
pub mod alg_factor;
pub mod alg_matrix;
pub mod algebraic;
pub mod coefficients;
pub mod compact;
pub mod conditions;
pub mod contract;
pub mod decision;
pub mod differential;
pub mod execution;
pub mod execution_input;
pub mod exp_certificate;
pub mod exp_decision;
pub mod exp_sum;
pub mod exp_verify;
pub mod factor;
pub mod field;
pub mod finite;
pub mod first_hermite;
pub mod first_primitive;
pub mod first_residue;
pub mod harness;
pub mod hermite;
pub mod hyper_decision;
pub mod integer;
pub mod integer_roots;
pub mod lattice;
pub mod lecerf;
pub mod limited;
pub mod line;
pub mod linear;
pub mod log_admission;
pub mod log_decision;
pub mod log_polynomial;
pub mod log_relations;
pub mod lrt;
pub mod modular;
pub mod multivariate;
pub mod mv_factor;
pub mod nf_gcd;
pub mod nf_kron;
pub mod nf_modular;
pub mod nf_norm;
pub mod nf_prime;
pub mod nf_proof;
pub mod nf_resultant;
pub mod normalize;
pub mod param_rde;
pub mod poly;
pub mod poly_module;
pub mod primitive;
pub mod proof;
pub mod quadratic;
pub mod quotient;
pub mod rational;
pub mod rational_function;
pub mod rde;
pub mod readable;
pub mod readable_exp;
pub mod realform;
pub mod restrictions;
pub mod series;
pub mod sparse;
pub mod square_free;
pub mod sturm;
pub mod subresultant;
pub mod subresultant_specialization;
pub mod tower;
pub mod tower_admission;
pub mod tower_conditions;
pub mod tower_decision;
pub mod tower_decision_check;
pub mod tower_derivative;
pub mod tower_factor;
pub mod tower_field;
pub mod tower_level;
pub mod tower_poles;
pub mod tower_rde;
pub mod tower_rde_check;
pub mod tower_rde_solve;
pub mod tower_relations;
pub mod tower_spde;
pub mod univariate;
pub mod verify;
pub mod zmv;
