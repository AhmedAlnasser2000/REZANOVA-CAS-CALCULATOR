// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The shared machinery of the modular computations over Z (X1 specification, X1b): reducing inputs modulo a batch of
//! primes down the remainder tree, running one computation at each prime in the right field (31-bit or 62-bit), and
//! choosing primes by a fixed-point bound.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use super::bounds::{FRAC, log2_lower};
use super::crt::Moduli;
use super::fastpoly::Fourier;
use super::fault::Fault;
use super::field::{Fp31, PrimeField};
use super::field62::Fp62;
use super::primes::{Prime, PrimeStream};

/// The work done at one prime: the images of the inputs in, standard residues out (`Option` of them where a prime can
/// decline, as the computations in two variables do when no coset avoids their guard).
pub(crate) trait Image {
    /// What one prime gives.
    type Out;
    /// Runs at the prime of `c` (its field, roots of unity and twiddles).
    fn run<F: PrimeField>(&self, c: &mut Fourier<F>, inputs: &[Vec<F::Elem>]) -> Self::Out;
}

/// The output of `work` at every prime of `primes` (`out[i]` at `primes[i]`), the inputs reduced down one remainder tree.
pub(crate) fn images<W: Image>(work: &W, inputs: &[&[BigInt]], primes: &[Prime]) -> Vec<W::Out> {
    let tree = Moduli::new(&moduli(primes));
    let reduced: Vec<Vec<Vec<u64>>> = inputs
        .iter()
        .map(|a| a.iter().map(|c| tree.reduce(c)).collect())
        .collect();
    primes
        .iter()
        .enumerate()
        .map(|(i, &prime)| {
            let p = prime.p;
            if p < 1 << 31 {
                let f = Fp31::new(p as u32);
                let polys: Vec<Vec<u32>> = reduced
                    .iter()
                    .map(|a| a.iter().map(|r| f.elem(r[i])).collect())
                    .collect();
                work.run(&mut Fourier::new(f, prime), &polys)
            } else {
                let f = Fp62::new(p);
                let polys: Vec<Vec<u64>> = reduced
                    .iter()
                    .map(|a| a.iter().map(|r| f.elem(r[i])).collect())
                    .collect();
                work.run(&mut Fourier::new(f, prime), &polys)
            }
        })
        .collect()
}

/// Primes from `stream`, none dividing `avoid`, until their product exceeds `2^{1 + bound}` (`bound` a fixed-point
/// logarithm).
pub(crate) fn primes_beyond(stream: &mut PrimeStream, bound: u64, avoid: &BigInt) -> Vec<Prime> {
    let need = bound + (1 << FRAC);
    let (mut primes, mut have) = (Vec::new(), 0u64);
    while have <= need {
        let p = stream.next_avoiding(avoid);
        have += log2_lower(&BigInt::from(p.p));
        primes.push(p);
    }
    primes
}

/// The primes as moduli.
pub(crate) fn moduli(primes: &[Prime]) -> Vec<u64> {
    primes.iter().map(|p| p.p).collect()
}

/// The values of a computation with `outputs` results, each below `2^{bound}` in absolute value (`bound` a fixed-point
/// logarithm), at primes of `stream` not dividing `avoid` whose run succeeds — a prime whose run declines is replaced by
/// the next — recombined in the symmetric range and checked at one more succeeding prime: a disagreement is
/// [`Fault::CheckPrime`], never an answer. A run declines only for a reason bound to the size of its prime (no coset
/// avoids the guard), so the 62-bit primes after the 31-bit ones always succeed and the loop ends.
pub(crate) fn recombined<W: Image<Out = Option<Vec<u64>>>>(
    work: &W,
    inputs: &[&[BigInt]],
    bound: u64,
    avoid: &BigInt,
    stream: &mut PrimeStream,
    outputs: usize,
) -> Result<Vec<BigInt>, Fault> {
    let need = bound + (1 << FRAC);
    let (mut good, mut values, mut have) = (Vec::new(), Vec::new(), 0u64);
    while have <= need {
        let (mut batch, mut est) = (Vec::new(), have);
        while est <= need {
            let p = stream.next_avoiding(avoid);
            est += log2_lower(&BigInt::from(p.p));
            batch.push(p);
        }
        for (p, v) in batch.iter().zip(images(work, inputs, &batch)) {
            if let Some(v) = v {
                have += log2_lower(&BigInt::from(p.p));
                good.push(*p);
                values.push(v);
            }
        }
    }
    let at_check = loop {
        let p = stream.next_avoiding(avoid);
        if let Some(v) = images(work, inputs, &[p]).pop().expect("one prime") {
            break (p, v);
        }
    };
    let tree = Moduli::new(&moduli(&good));
    let mut out = Vec::with_capacity(outputs);
    for o in 0..outputs {
        let r: Vec<u64> = values.iter().map(|v: &Vec<u64>| v[o]).collect();
        let value = tree.reconstruct(&r);
        if value.rem_euclid_u64(at_check.0.p) != Some(at_check.1[o]) {
            return Err(Fault::CheckPrime);
        }
        out.push(value);
    }
    Ok(out)
}
