// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The resultant and the subresultant chain over Z (X1 specification, X1b).
//!
//! Each value is a minor of the Sylvester matrix, so Hadamard's inequality bounds it ([`super::bounds`]); the primes are
//! taken until their product exceeds twice the bound, skipping those that divide the leading coefficients (they would
//! lower a degree and change the minor), the inputs are reduced modulo all of them down the remainder tree, the
//! images come from the per-prime chain (X1a's, or the half-gcd's above its crossover, [`super::route`]), and the value is recombined in the symmetric range. One extra prime is
//! computed on its own and must agree with the recombined value (the user's decision of 2026-12-15): a disagreement
//! can only be a bug, and is returned as [`Fault::CheckPrime`], never as an answer.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use super::bounds::{FRAC, hadamard};
use super::chain;
use super::crt::Moduli;
use super::fastpoly::Fourier;
use super::fault::Fault;
use super::field::PrimeField;
use super::modular::{Image, images, moduli, primes_beyond};
use super::primes::{Prime, PrimeStream, two_adicity_for};
use super::route;
use super::zpoly::{self, ZPoly};

/// The primes whose product exceeds `2^{1 + bound}`, none dividing `avoid`, and the check prime after them.
fn primes_for(bound: u64, avoid: &BigInt, k: u32) -> (Vec<Prime>, Prime) {
    let mut stream = PrimeStream::new(k);
    let primes = primes_beyond(&mut stream, bound, avoid);
    (primes, stream.next_avoiding(avoid))
}

/// The values of a computation with `outputs` results, each bounded by `2^{bound}` in absolute value, recombined and
/// checked at the check prime.
fn modular<W: Image<Out = Vec<u64>>>(
    work: &W,
    inputs: &[&[BigInt]],
    bound: u64,
    avoid: &BigInt,
    k: u32,
    outputs: usize,
) -> Result<Vec<BigInt>, Fault> {
    let (primes, check) = primes_for(bound, avoid, k);
    let per_prime = images(work, inputs, &primes);
    let at_check = images(work, inputs, &[check]).pop().expect("one prime");
    let tree = Moduli::new(&moduli(&primes));
    let mut out = Vec::with_capacity(outputs);
    for o in 0..outputs {
        let r: Vec<u64> = per_prime.iter().map(|v| v[o]).collect();
        let value = tree.reconstruct(&r);
        if value.rem_euclid_u64(check.p) != Some(at_check[o]) {
            return Err(Fault::CheckPrime);
        }
        out.push(value);
    }
    Ok(out)
}

fn trimmed(a: &[BigInt]) -> ZPoly {
    let mut v = a.to_vec();
    zpoly::trim(&mut v);
    v
}

struct Res;
impl Image for Res {
    type Out = Vec<u64>;
    fn run<F: PrimeField>(&self, c: &mut Fourier<F>, x: &[Vec<F::Elem>]) -> Vec<u64> {
        let r = route::resultant(c, &x[0], &x[1]);
        vec![c.field.value(r)]
    }
}

/// `Res(A, B)` (Sylvester's definition, any degrees; zero when either is zero).
pub fn resultant(a: &[BigInt], b: &[BigInt]) -> Result<BigInt, Fault> {
    let (a, b) = (trimmed(a), trimmed(b));
    let (Some(m), Some(n)) = (zpoly::degree(&a), zpoly::degree(&b)) else {
        return Ok(BigInt::ZERO);
    };
    let bound = hadamard(&zpoly::norm2_squared(&a), n as u64, &zpoly::norm2_squared(&b), m as u64);
    let avoid = &a[m] * &b[n];
    Ok(modular(&Res, &[&a, &b], bound, &avoid, two_adicity_for(m.max(n)), 1)?
        .pop()
        .expect("one value"))
}

struct Principal;
impl Image for Principal {
    type Out = Vec<u64>;
    fn run<F: PrimeField>(&self, c: &mut Fourier<F>, x: &[Vec<F::Elem>]) -> Vec<u64> {
        let f = &c.field;
        chain::signed_principal_coefficients(f, &x[0], &x[1])
            .into_iter()
            .map(|e| f.value(e))
            .collect()
    }
}

/// The checked shape of a chain's inputs: trimmed `P`, `Q` with `deg P = p > deg Q = q ≥ 1`.
fn chain_inputs(a: &[BigInt], b: &[BigInt]) -> (ZPoly, ZPoly, usize, usize) {
    let (a, b) = (trimmed(a), trimmed(b));
    let (p, q) = (
        zpoly::degree(&a).expect("P is not zero"),
        zpoly::degree(&b).expect("Q is not zero"),
    );
    assert!(1 <= q && q < p, "1 ≤ deg Q < deg P");
    (a, b, p, q)
}

/// BPR's signed principal subresultant coefficients `sRes_j(P, Q)`, `j = 0 ..= q`, for `deg P = p > deg Q = q ≥ 1`.
pub fn signed_principal_coefficients(a: &[BigInt], b: &[BigInt]) -> Result<Vec<BigInt>, Fault> {
    let (a, b, p, q) = chain_inputs(a, b);
    // the largest minor is j = 0: q rows of P and p rows of Q
    let bound = hadamard(&zpoly::norm2_squared(&a), q as u64, &zpoly::norm2_squared(&b), p as u64);
    modular(
        &Principal,
        &[&a, &b],
        bound,
        &(&a[p] * &b[q]),
        two_adicity_for(p),
        q + 1,
    )
}

struct Subresultant(usize);
impl Image for Subresultant {
    type Out = Vec<u64>;
    fn run<F: PrimeField>(&self, c: &mut Fourier<F>, x: &[Vec<F::Elem>]) -> Vec<u64> {
        let f = &c.field;
        let s = &chain::signed_subresultants(f, &x[0], &x[1])[self.0];
        (0..=self.0).map(|i| s.get(i).map_or(0, |&e| f.value(e))).collect()
    }
}

/// BPR's signed subresultant polynomial `sResP_j(P, Q)` for `0 ≤ j ≤ q`, `deg P = p > deg Q = q ≥ 1`.
pub fn signed_subresultant(a: &[BigInt], b: &[BigInt], j: usize) -> Result<ZPoly, Fault> {
    let (a, b, p, q) = chain_inputs(a, b);
    assert!(j <= q, "j ≤ deg Q");
    let bound = hadamard(
        &zpoly::norm2_squared(&a),
        (q - j) as u64,
        &zpoly::norm2_squared(&b),
        (p - j) as u64,
    );
    let mut s = modular(
        &Subresultant(j),
        &[&a, &b],
        bound,
        &(&a[p] * &b[q]),
        two_adicity_for(p),
        j + 1,
    )?;
    zpoly::trim(&mut s);
    Ok(s)
}

/// `Res(A, B)` computed as if `|Res| < 2^bits` instead of Hadamard's bound: for the tests of the check prime, which must
/// catch the wrong value a bound too small gives.
pub fn resultant_assuming_bits(a: &[BigInt], b: &[BigInt], bits: u64) -> Result<BigInt, Fault> {
    let (a, b) = (trimmed(a), trimmed(b));
    let (Some(m), Some(n)) = (zpoly::degree(&a), zpoly::degree(&b)) else {
        return Ok(BigInt::ZERO);
    };
    let avoid = &a[m] * &b[n];
    Ok(
        modular(&Res, &[&a, &b], bits << FRAC, &avoid, two_adicity_for(m.max(n)), 1)?
            .pop()
            .expect("one value"),
    )
}
