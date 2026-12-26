// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! 9A G1: which theorem proves which independence of the symbols, or "assumed" (decision 11: proved theorems only;
//! Schanuel's conjecture is not assumed). Read from the table's current symbols, so a refinement updates it.
//!
//! - **e^β** (β ≠ 0 algebraic): transcendental (Hermite–Lindemann); the exponential symbols together are
//!   algebraically independent, their β being Q-linearly independent (Lindemann–Weierstrass; Baker 1975, Thm 1.4).
//! - **π:** transcendental (Lindemann 1882; Baker, Thm 1.3).
//! - **e^{π√g}:** transcendental (Gel'fond–Schneider: e^{π√g} = (−1)^{−i√g}, −i√g algebraic and not rational); with π
//!   as the only other symbol, algebraically independent of it (Nesterenko 1996, Cor. 6, p. 1322).
//! - **log b** over a coprime base: transcendental (Hermite–Lindemann); the base's logarithms are Q-linearly
//!   independent (Bernstein 2005, Thm 6.7), so 1 and they are linearly independent over Q̄ (Baker 1975, Thm 2.1).
//! - **log β** (β non-rational algebraic): transcendental (Hermite–Lindemann); when Zheng's branch proves the
//!   arguments multiplicatively independent, their logarithms are Q-linearly independent on any branches and Baker's
//!   Thm 2.1 applies.
//! - **Algebraic independence of all the symbols** is proved only when they are all exponentials, when there is one
//!   symbol, or when they are π and one e^{π√g}. Otherwise it is assumed (two logarithms, a logarithm with an
//!   exponential or π, e with π: all open, each a case of Schanuel's conjecture).

use alloc::vec;
use alloc::vec::Vec;

use super::{ConstantTable, Kind};
use crate::execution::{Code, Res, demand};

/// A theorem or exact argument behind a claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theorem {
    /// Lindemann–Weierstrass: e^{β₁}, …, e^{βₙ} with Q-linearly independent algebraic βᵢ are algebraically
    /// independent.
    LindemannWeierstrass,
    /// Hermite–Lindemann: e^α is transcendental for algebraic α ≠ 0 (so is every nonzero logarithm of an algebraic
    /// number).
    HermiteLindemann,
    /// Lindemann: π is transcendental.
    Lindemann,
    /// Gel'fond–Schneider: α^β is transcendental for algebraic α ≠ 0, 1 and algebraic irrational β.
    GelfondSchneider,
    /// Baker's Thm 2.1: Q-linearly independent logarithms of algebraic numbers are, with 1, linearly independent over
    /// the algebraic numbers.
    Baker,
    /// Nesterenko: π and e^{π√d} are algebraically independent.
    Nesterenko,
    /// Unique exponents over a coprime base (Bernstein 2005, Thm 6.7): the base's logarithms are Q-independent.
    CoprimeBase,
    /// Zheng's exact branch: the arguments are multiplicatively independent.
    Zheng,
}

/// What is proved about a group of symbols.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Claim {
    /// Each symbol of the group is transcendental.
    Transcendental,
    /// The group is algebraically independent.
    AlgebraicallyIndependent,
    /// The group (logarithms) is linearly independent over Q.
    RationallyIndependent,
    /// 1 and the group (logarithms) are linearly independent over the algebraic numbers.
    LinearlyIndependentOverAlgebraics,
}

/// One proved claim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proof {
    /// The claim.
    pub claim: Claim,
    /// Its theorem.
    pub theorem: Theorem,
    /// The symbols it is about.
    pub group: Vec<usize>,
}

/// A symbol's provenance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Provenance {
    /// What is proved about it.
    pub proofs: Vec<Proof>,
    /// Whether its algebraic independence from the other symbols is assumed (decision 5: an answer is still
    /// returned and verified; "not elementary" needs every nonzero step proved, decision 15).
    pub assumed: bool,
}

impl ConstantTable {
    /// The theorem proving all the symbols algebraically independent, or `None` when that is assumed (or there is no
    /// symbol).
    pub fn independence(&self) -> Option<Theorem> {
        let s = &self.symbols;
        let all = |f: fn(&Kind) -> bool| s.iter().all(f);
        match s.as_slice() {
            [] => None,
            [Kind::Exp(_)] => Some(Theorem::HermiteLindemann),
            [Kind::Pi] => Some(Theorem::Lindemann),
            [Kind::ExpPi(_)] => Some(Theorem::GelfondSchneider),
            [Kind::Log(_) | Kind::LogAlgebraic(_)] => Some(Theorem::HermiteLindemann),
            [Kind::Pi, Kind::ExpPi(_)] | [Kind::ExpPi(_), Kind::Pi] => Some(Theorem::Nesterenko),
            _ if all(|k| matches!(k, Kind::Exp(_))) => Some(Theorem::LindemannWeierstrass),
            _ => None,
        }
    }

    /// Symbol i's provenance.
    pub fn provenance(&self, i: usize) -> Res<Provenance> {
        demand(i < self.symbols.len(), Code::DomainMismatch, "symbol index")?;
        let group = |f: fn(&Kind) -> bool| -> Vec<usize> { self.indices(f) };
        let proof = |claim, theorem, group| Proof { claim, theorem, group };
        let mut proofs = Vec::new();
        match &self.symbols[i] {
            Kind::Exp(_) => {
                proofs.push(proof(Claim::Transcendental, Theorem::HermiteLindemann, vec![i]));
                let g = group(|k| matches!(k, Kind::Exp(_)));
                proofs.push(proof(Claim::AlgebraicallyIndependent, Theorem::LindemannWeierstrass, g));
            }
            Kind::Pi => proofs.push(proof(Claim::Transcendental, Theorem::Lindemann, vec![i])),
            Kind::ExpPi(_) => proofs.push(proof(Claim::Transcendental, Theorem::GelfondSchneider, vec![i])),
            Kind::Log(_) => {
                proofs.push(proof(Claim::Transcendental, Theorem::HermiteLindemann, vec![i]));
                let g = group(|k| matches!(k, Kind::Log(_)));
                proofs.push(proof(Claim::RationallyIndependent, Theorem::CoprimeBase, g.clone()));
                proofs.push(proof(Claim::LinearlyIndependentOverAlgebraics, Theorem::Baker, g));
            }
            Kind::LogAlgebraic(_) => {
                proofs.push(proof(Claim::Transcendental, Theorem::HermiteLindemann, vec![i]));
                if self.roots.is_some() {
                    let g = group(|k| matches!(k, Kind::LogAlgebraic(_)));
                    proofs.push(proof(Claim::RationallyIndependent, Theorem::Zheng, g.clone()));
                    proofs.push(proof(Claim::LinearlyIndependentOverAlgebraics, Theorem::Baker, g));
                }
            }
        }
        let nesterenko = self.independence() == Some(Theorem::Nesterenko);
        if nesterenko {
            proofs.push(proof(
                Claim::AlgebraicallyIndependent,
                Theorem::Nesterenko,
                (0..self.symbols.len()).collect(),
            ));
        }
        Ok(Provenance {
            proofs,
            assumed: self.independence().is_none(),
        })
    }
}
