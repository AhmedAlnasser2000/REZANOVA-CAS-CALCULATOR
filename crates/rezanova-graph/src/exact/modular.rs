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
use super::field::{Fp31, PrimeField};
use super::field62::Fp62;
use super::primes::{Prime, PrimeStream};

/// The work done at one prime: the images of the inputs in, standard residues out.
pub(crate) trait Image {
    /// Runs at the prime of `c` (its field, roots of unity and twiddles).
    fn run<F: PrimeField>(&self, c: &mut Fourier<F>, inputs: &[Vec<F::Elem>]) -> Vec<u64>;
}

/// The output of `work` at every prime of `primes` (`out[i]` at `primes[i]`), the inputs reduced down one remainder tree.
pub(crate) fn images<W: Image>(work: &W, inputs: &[&[BigInt]], primes: &[Prime]) -> Vec<Vec<u64>> {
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
