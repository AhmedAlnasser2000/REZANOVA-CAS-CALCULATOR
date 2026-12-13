// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT2 G2a, shared with logarithms in PORT3 G2b): Hermite reduction in t over a differential base (port of
//! `core/first-level-rational-hermite.ts`).
//!
//! For f = A/D in F(t) with t = e^a, the power of t dividing D is split off first: t is special (t′ = a′t is divisible
//! by t), so it is not part of the normal denominator. For t = log a nothing is special: the whole denominator is
//! normal, and the Laurent part below is a polynomial in t. For each square-free block v^m of the normal denominator:
//! - the numerator's share is h = (A·s) mod v^m, where s·u + ·v^m = 1 and u = D / v^m;
//! - v is normal (gcd(v, D(v)) = 1, D the total derivative), so each step from m down to 2 removes one power of v:
//!   t_j = −(h·σ)/(j−1) mod v with σ·D(v) + ·v = 1, and h ← (h + (j−1)·t_j·D(v) − D(t_j)·v) / v, adding t_j / v^{j−1} to
//!   the field part;
//! - what remains, h / v, joins the residual.
//!
//! Then f = D(field part) + Laurent part + residual, where the Laurent part is f minus the separated blocks and the
//! residual has a square-free normal denominator. Each output is uniquely determined (the Bézout cofactors of least
//! degree are unique), so it is the TypeScript kernel's.

use rezanova_bigint::BigInt;

use crate::differential::{Differential, Monomial};
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::Ring;
use crate::poly::{Poly, divide, exact_divide, extended_gcd};
use crate::rational_function::Fraction;
use crate::square_free::square_free;

/// The Hermite reduction of an element of F(t).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstHermite<E> {
    /// The power of t that divides the denominator (0 for a logarithm).
    pub power: usize,
    /// The field part g, with f = D(g) + laurent + residual.
    pub field_part: Fraction<E>,
    /// The part over powers of t alone (a polynomial in t for a logarithm).
    pub laurent: Fraction<E>,
    /// The part with a square-free normal denominator.
    pub residual: Fraction<E>,
}

/// The power of t dividing a nonzero denominator: its lowest nonzero coefficient's index.
pub fn special_power<E>(denominator: &Poly<E>, is_zero: impl Fn(&E) -> bool) -> usize {
    denominator.coefficients().iter().take_while(|c| is_zero(c)).count()
}

/// Hermite reduction of `input` in F(t).
pub fn first_hermite<F: Differential + Clone>(
    ctx: &mut Ctx,
    field: &Monomial<F>,
    input: &Fraction<F::E>,
) -> Res<FirstHermite<F::E>> {
    let (r, k) = (field.ring(), field.base());
    let denominator = input.denominator();
    demand(!denominator.is_zero(), Code::VerificationFailed, "zero denominator")?;
    let power = if field.is_exponential() {
        special_power(denominator, |c| k.is_zero(c))
    } else {
        0
    };
    ctx.allocate((denominator.coefficients().len() - power) as u64)?;
    let normal = r.make(ctx, denominator.coefficients()[power..].to_vec())?;
    let decomposition = square_free(ctx, r, &normal)?;
    let division = divide(ctx, r, input.numerator(), denominator)?;
    let (mut field_part, mut residual, mut separated) = (field.zero(), field.zero(), field.zero());
    ctx.allocate(decomposition.factors.len() as u64 + 9)?;
    for block in &decomposition.factors {
        let (v, m) = (&block.factor, block.multiplicity);
        let w = r.power(ctx, v, m)?;
        let u = exact_divide(ctx, r, denominator, &w)?;
        let separation = extended_gcd(ctx, r, &u, &w)?;
        let shared = r.mul(ctx, &division.remainder, &separation.s)?;
        let mut h = divide(ctx, r, &shared, &w)?.remainder;
        let part = field.make(ctx, &h, &w)?;
        separated = field.add(ctx, &separated, &part)?;
        let dv = field.total_derivative(ctx, v)?;
        let normal = extended_gcd(ctx, r, &dv, v)?;
        demand(normal.gcd == r.one(), Code::VerificationFailed, "non-normal factor")?;
        ctx.allocate(m.saturating_sub(1))?;
        for j in (2..=m).rev() {
            let scalar = k.of_integer(ctx, &BigInt::from(j - 1))?;
            let factor = k.inverse(ctx, &scalar)?;
            let factor = k.neg(ctx, &factor)?;
            let hs = r.mul(ctx, &h, &normal.s)?;
            let scaled = r.scale(ctx, &hs, &factor)?;
            let t = divide(ctx, r, &scaled, v)?.remainder;
            let dt = field.total_derivative(ctx, &t)?;
            let tdv = r.mul(ctx, &t, &dv)?;
            let lifted = r.scale(ctx, &tdv, &scalar)?;
            let sum = r.add(ctx, &h, &lifted)?;
            let dtv = r.mul(ctx, &dt, v)?;
            let top = r.sub(ctx, &sum, &dtv)?;
            let next = exact_divide(ctx, r, &top, v)?;
            let vj = r.power(ctx, v, j - 1)?;
            let piece = field.make(ctx, &t, &vj)?;
            field_part = field.add(ctx, &field_part, &piece)?;
            h = next;
        }
        let rest = field.make(ctx, &h, v)?;
        residual = field.add(ctx, &residual, &rest)?;
    }
    let laurent = field.sub(ctx, input, &separated)?;
    Ok(FirstHermite {
        power,
        field_part,
        laurent,
        residual,
    })
}

/// Checks the identity f = D(field part) + laurent + residual, with the Laurent part over powers of t alone (a
/// polynomial in t for a logarithm) and a proper residual.
pub fn check_first_hermite<F: Differential + Clone>(
    ctx: &mut Ctx,
    field: &Monomial<F>,
    input: &Fraction<F::E>,
    h: &FirstHermite<F::E>,
) -> Res<()> {
    let (k, den) = (field.base(), h.laurent.denominator());
    let laurent = if field.is_exponential() {
        special_power(den, |c| k.is_zero(c)) as isize == den.degree()
    } else {
        den.degree() == 0
    };
    demand(laurent, Code::VerificationFailed, "Hermite Laurent denominator")?;
    demand(
        h.residual.numerator().degree() < h.residual.denominator().degree(),
        Code::VerificationFailed,
        "proper normal residual",
    )?;
    let dg = field.derive(ctx, &h.field_part)?;
    hermite_identity(ctx, field, input, h, &dg)
}

/// Hermite's shape and identity with the field part's derivative given (PORT3 G5b: checked by the caller, so that
/// replay never differentiates).
pub fn check_first_hermite_with<F: Differential + Clone>(
    ctx: &mut Ctx,
    field: &Monomial<F>,
    input: &Fraction<F::E>,
    h: &FirstHermite<F::E>,
    dg: &Fraction<F::E>,
) -> Res<()> {
    let (k, den) = (field.base(), h.laurent.denominator());
    let laurent = if field.is_exponential() {
        special_power(den, |c| k.is_zero(c)) as isize == den.degree()
    } else {
        den.degree() == 0
    };
    demand(laurent, Code::VerificationFailed, "Hermite Laurent denominator")?;
    demand(
        h.residual.numerator().degree() < h.residual.denominator().degree(),
        Code::VerificationFailed,
        "proper normal residual",
    )?;
    hermite_identity(ctx, field, input, h, dg)
}

fn hermite_identity<F: Differential + Clone>(
    ctx: &mut Ctx,
    field: &Monomial<F>,
    input: &Fraction<F::E>,
    h: &FirstHermite<F::E>,
    dg: &Fraction<F::E>,
) -> Res<()> {
    let sum = field.add(ctx, dg, &h.laurent)?;
    let sum = field.add(ctx, &sum, &h.residual)?;
    demand(sum == *input, Code::VerificationFailed, "Hermite identity")
}

#[cfg(test)]
mod tests;
