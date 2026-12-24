// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Graphing's exact tier: the operations a deep curve needs, at the sizes its X2 benchmark met. The app's Graphing
//! module does not export this tier yet. The inputs come from a fixed SplitMix64 stream, so every build gets the same
//! numbers.

use rezanova_bigint::BigInt;
use rezanova_graph::exact::crt::Moduli;
use rezanova_graph::exact::fault::Fault;
use rezanova_graph::exact::primes::is_prime;
use rezanova_graph::exact::zbipoly::ZBiPoly;
use rezanova_graph::exact::zpoly::{ZPoly, mul};
use rezanova_graph::exact::{zbichain, zchain, zsqfree};

use crate::{BenchError, bad};

/// A Graphing case with its input built.
pub enum GraphCase {
    /// The resultant of two integer polynomials.
    Resultant(ZPoly, ZPoly),
    /// The resultant in `y` of two curves.
    Curves(ZBiPoly, ZBiPoly),
    /// The square-free split of `f·g²·h³`.
    SquareFree(ZPoly),
    /// One integer reduced modulo many primes and rebuilt.
    Crt(Moduli, BigInt),
}

struct Mix(u64);

impl Mix {
    fn word(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A nonzero integer of about `64·words` bits, with a random sign.
    fn integer(&mut self, words: usize) -> BigInt {
        let bytes: Vec<u8> = (0..words).flat_map(|_| (self.word() | 1).to_le_bytes()).collect();
        BigInt::from_le_bytes(self.word() & 1 == 1, &bytes)
    }

    fn polynomial(&mut self, degree: usize, words: usize) -> ZPoly {
        (0..=degree).map(|_| self.integer(words)).collect()
    }

    /// A curve of total degree `degree`: the coefficient of `yⁱ` has degree `degree − i` in `x`.
    fn curve(&mut self, degree: usize, words: usize) -> ZBiPoly {
        (0..=degree).map(|i| self.polynomial(degree - i, words)).collect()
    }
}

impl From<Fault> for BenchError {
    fn from(f: Fault) -> BenchError {
        BenchError::Engine(format!("{f:?}"))
    }
}

fn list(v: &[BigInt]) -> String {
    let items: Vec<String> = v.iter().map(BigInt::to_string).collect();
    items.join(",")
}

impl GraphCase {
    /// Builds the input of `kernel` (untimed).
    pub fn new(kernel: &str) -> Result<GraphCase, BenchError> {
        Ok(match kernel {
            "graph-resultant" => {
                let mut g = Mix(1);
                GraphCase::Resultant(g.polynomial(100, 4), g.polynomial(99, 4))
            }
            "graph-curves" => {
                let mut g = Mix(2);
                GraphCase::Curves(g.curve(16, 1), g.curve(15, 1))
            }
            "graph-squarefree" => {
                let mut g = Mix(3);
                let (f, s, c) = (g.polynomial(40, 2), g.polynomial(30, 2), g.polynomial(20, 2));
                let (s2, c3) = (mul(&s, &s), mul(&c, &mul(&c, &c)));
                GraphCase::SquareFree(mul(&f, &mul(&s2, &c3)))
            }
            "graph-crt" => {
                let primes: Vec<u64> = (1..1u64 << 31)
                    .rev()
                    .step_by(2)
                    .filter(|&p| is_prime(p))
                    .take(2048)
                    .collect();
                // Below half the primes' product (about 63,000 bits), so that rebuilding gives the integer back.
                GraphCase::Crt(Moduli::new(&primes), Mix(4).integer(960))
            }
            _ => return Err(bad("an unknown kernel")),
        })
    }

    /// Runs the case and returns its answer as text.
    pub fn run(&self) -> Result<String, BenchError> {
        Ok(match self {
            GraphCase::Resultant(a, b) => zchain::resultant(a, b)?.to_string(),
            GraphCase::Curves(a, b) => list(&zbichain::resultant_y(a, b)?),
            GraphCase::SquareFree(p) => {
                let split = zsqfree::square_free(p)?;
                let factors: Vec<String> = split.factors.iter().map(|f| list(f)).collect();
                format!("{};{}", split.unit, factors.join(";"))
            }
            GraphCase::Crt(moduli, x) => {
                let residues = moduli.reduce(x);
                format!("{};{:?}", moduli.reconstruct(&residues), &residues[..4])
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rebuilding_from_the_residues_gives_the_integer_back() {
        let GraphCase::Crt(moduli, x) = GraphCase::new("graph-crt").expect("a case") else {
            panic!("another kind of case")
        };
        assert!(x.bit_len() > 61_000);
        assert_eq!(moduli.reconstruct(&moduli.reduce(&x)), x);
    }

    #[test]
    fn the_square_free_split_multiplies_back_to_its_input() {
        let GraphCase::SquareFree(p) = GraphCase::new("graph-squarefree").expect("a case") else {
            panic!("another kind of case")
        };
        let split = zsqfree::square_free(&p).expect("a split");
        let degrees: Vec<usize> = split.factors.iter().map(|f| f.len() - 1).collect();
        assert_eq!(degrees, [40, 30, 20], "the simple, double and triple factor");
        let mut product = vec![split.unit.clone()];
        for (i, f) in split.factors.iter().enumerate() {
            for _ in 0..=i {
                product = mul(&product, f);
            }
        }
        assert_eq!(product, p);
    }
}
