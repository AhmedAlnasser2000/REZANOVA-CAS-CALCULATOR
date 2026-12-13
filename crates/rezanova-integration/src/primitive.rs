// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (G2): the formal root-log primitive (port of `core/formal-primitive.ts`).
//!
//! An antiderivative is a rational part plus root-log terms Σ_{q(a)=0} a·log(S(a, x)). Each term keeps:
//! - its modulus q (monic, square-free, over Q);
//! - its weight a, reduced mod q;
//! - its argument S, a polynomial in x with coefficients reduced mod q;
//! - its norm, the resultant in a of q(a) and S(a, x).
//!
//! The norm never vanishes where the logarithms are defined, so it is a condition of the answer. It is the Brown
//! resultant over Q[x][a] of the lifted modulus and the transposed argument, exactly as the TypeScript kernel
//! computes it.

use alloc::string::String;
use alloc::vec::Vec;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::RationalField;
use crate::poly::{Poly, PolyRing, divide};
use crate::quotient::Quotient;
use crate::rational::Rational;
use crate::rational_function::FractionField;
use crate::subresultant::subresultants;

/// A polynomial over Q.
pub type QPoly = Poly<Rational>;
/// A polynomial over Q[a].
pub type QPolyPoly = Poly<QPoly>;

/// One root-log term: Σ over the roots a of `modulus` of `weight(a) · log(argument(a, x))`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RootLogTerm {
    /// q(a): monic and square-free.
    pub modulus: QPoly,
    /// The weight, reduced mod q.
    pub weight: QPoly,
    /// The argument: a polynomial in x whose coefficients are polynomials in a, reduced mod q.
    pub argument: QPolyPoly,
    /// The resultant in a of q and the argument: a polynomial in x that must not vanish.
    pub norm: QPoly,
}

/// The rings a formal primitive lives in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormalDomain {
    /// Q[x].
    pub x: PolyRing<RationalField>,
    /// Q[a], the residues' ring.
    pub z: PolyRing<RationalField>,
    /// (Q[a])[x], for arguments.
    pub arguments: PolyRing<PolyRing<RationalField>>,
    /// (Q[x])[a], for norms.
    pub elimination: PolyRing<PolyRing<RationalField>>,
    /// Q(x).
    pub fractions: FractionField<RationalField>,
}

impl FormalDomain {
    /// The domain for integration variable `variable`; the residue variable is `z`, or `r` when `variable` is `z`.
    pub fn new(variable: &str) -> Res<FormalDomain> {
        let residue = if variable == "z" { "r" } else { "z" };
        let x = PolyRing::new(RationalField, variable)?;
        let z = PolyRing::new(RationalField, residue)?;
        Ok(FormalDomain {
            arguments: PolyRing::new(z.clone(), variable)?,
            elimination: PolyRing::new(x.clone(), residue)?,
            fractions: FractionField::new(x.clone()),
            x,
            z,
        })
    }

    /// The integration variable's name.
    pub fn variable(&self) -> &String {
        &self.x.variable
    }

    /// The argument with the roles of x and a exchanged.
    pub fn transpose(&self, ctx: &mut Ctx, argument: &QPolyPoly) -> Res<QPolyPoly> {
        let length = argument
            .coefficients()
            .iter()
            .map(|c| c.coefficients().len())
            .max()
            .unwrap_or(0);
        ctx.allocate((length * argument.coefficients().len() + length) as u64)?;
        let mut out = Vec::with_capacity(length);
        for i in 0..length {
            ctx.tick(1)?;
            let row = argument
                .coefficients()
                .iter()
                .map(|c| c.coefficient(i).cloned().unwrap_or_else(Rational::zero));
            out.push(self.x.make(ctx, row.collect())?);
        }
        self.elimination.make(ctx, out)
    }

    /// The root-log term for `modulus`, `weight` and `argument`, reduced and with its norm.
    pub fn term(&self, ctx: &mut Ctx, modulus: &QPoly, weight: &QPoly, argument: &QPolyPoly) -> Res<RootLogTerm> {
        Quotient::new(ctx, self.z.clone(), modulus.clone())?;
        let weight = divide(ctx, &self.z, weight, modulus)?.remainder;
        ctx.allocate(argument.coefficients().len() as u64 + 6)?;
        let mut reduced = Vec::with_capacity(argument.coefficients().len());
        for c in argument.coefficients() {
            reduced.push(divide(ctx, &self.z, c, modulus)?.remainder);
        }
        let argument = self.arguments.make(ctx, reduced)?;
        ctx.allocate(modulus.coefficients().len() as u64)?;
        let mut lifted = Vec::with_capacity(modulus.coefficients().len());
        for c in modulus.coefficients() {
            lifted.push(self.x.constant(ctx, c.clone())?);
        }
        let lifted = self.elimination.make(ctx, lifted)?;
        let transposed = self.transpose(ctx, &argument)?;
        let norm = subresultants(ctx, &self.elimination, &lifted, &transposed)?.resultant;
        demand(
            !norm.is_zero(),
            Code::InvalidInput,
            "log argument identically zero on a component",
        )?;
        Ok(RootLogTerm {
            modulus: modulus.clone(),
            weight,
            argument,
            norm,
        })
    }
}
