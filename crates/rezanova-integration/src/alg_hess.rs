// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L5 (PORT4 G9): Riemann–Roch spaces by Hess's lattice reduction over any field (port of
//! `core/algebraic-hess-lattice.ts`; G3's `core/positive-hess.ts` is the same algorithm with the same reasons, so
//! [`crate::fq_hess`] is this module over F_q).
//!
//! Hess ("Computing Riemann–Roch spaces in algebraic function fields and related topics", J. Symbolic Comput. 33,
//! 2002): the finite lattice's basis is reduced at infinity by elementary row operations until the leading vectors of
//! its rows at u = 0 (coordinates in the infinity lattice) are independent; then the space is spanned by x^j·row_i for
//! 0 ≤ j ≤ −w_i, w_i the rows' weights. The reduced basis is not canonical, so the producer repeats TypeScript's step
//! choice (the first nullspace vector of the leading matrix, the active row of largest weight) and records the steps;
//! only the changed row's profile is recomputed after a step, which gives the same steps (owner decisions, 2026-12-09
//! and 2026-12-11: TypeScript's steps repeated exactly, a certificate checker without replay).
//!
//! The checker does not replay the steps: it verifies reduced = T·B with T and T⁻¹ polynomial and T·T⁻¹ = I (the same
//! K\[x\]-module), recomputes every row's weight and leading vector against the infinity lattice and checks the leading
//! matrix's inverse (the basis is reduced), and checks the listed space.

use alloc::vec;
use alloc::vec::Vec;

use crate::alg_lattice::{Lattice, Rules, coordinates, order_at_zero, reciprocal};
use crate::alg_matrix::{Inversion, Matrix, invert, multiply};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, Ring};
use crate::linear::{LinearSystem, Outcome, solve_linear_system};
use crate::poly::Poly;
use crate::rational_function::{Fraction, FractionField};

/// One reduction step (TypeScript's `HessLatticeStep`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step<E> {
    /// The row changed.
    pub target: usize,
    /// The leading matrix's first nullspace vector.
    pub relation: Vec<E>,
    /// The polynomial multiples of the other rows added to the target.
    pub factors: Vec<Poly<E>>,
}

/// A Riemann–Roch space with its reduced basis (TypeScript's `HessLatticeSpace`, with Rust's T⁻¹).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HessSpace<E> {
    /// TypeScript's steps, in order.
    pub steps: Vec<Step<E>>,
    /// The reduced basis of the finite lattice.
    pub reduced: Matrix<Fraction<E>>,
    /// T with reduced = T·B, B the finite lattice's basis.
    pub transformation: Matrix<Poly<E>>,
    /// T⁻¹.
    pub inverse: Matrix<Poly<E>>,
    /// The rows' weights at infinity.
    pub weights: Vec<i64>,
    /// The leading matrix (columns the rows' leading vectors).
    pub leading: Matrix<E>,
    /// Its inverse.
    pub leading_inverse: Matrix<E>,
    /// (row, power) for each basis element.
    pub indices: Vec<(usize, usize)>,
    /// The space's basis: x^power · row.
    pub basis: Matrix<Fraction<E>>,
}

/// A space's (row, power) slots and its basis.
type Space<E> = (Vec<(usize, usize)>, Matrix<Fraction<E>>);

struct Profile<E> {
    weight: i64,
    leading: Vec<E>,
}

fn order_of<F: Field>(c: &F, p: &Poly<F::E>) -> usize {
    p.coefficients().iter().position(|v| !c.is_zero(v)).unwrap_or(0)
}

fn profile<F: Field, R: Rules<F> + ?Sized>(
    ctx: &mut Ctx,
    rules: &R,
    infinity: &FractionField<F>,
    l_inf: &Lattice<F::E>,
    row: &[Fraction<F::E>],
) -> Res<Profile<F::E>> {
    let c = &infinity.ring.base;
    let mut vector = Vec::with_capacity(row.len());
    for v in row {
        vector.push(reciprocal(ctx, infinity, v)?);
    }
    let coords = coordinates(ctx, rules, infinity, l_inf, &vector)?;
    ctx.allocate(2 * coords.len() as u64)?;
    let orders: Vec<Option<i64>> = coords.iter().map(|v| order_at_zero(infinity, v)).collect();
    let Some(minimum) = orders.iter().flatten().copied().min() else {
        return fail(Code::VerificationFailed, "Hess nonzero basis row");
    };
    let mut leading = Vec::with_capacity(coords.len());
    for (v, o) in coords.iter().zip(&orders) {
        if *o == Some(minimum) {
            let n = &v.numerator().coefficients()[order_of(c, v.numerator())];
            let d = &v.denominator().coefficients()[order_of(c, v.denominator())];
            leading.push(c.exact_divide(ctx, n, d)?);
        } else {
            leading.push(c.zero());
        }
    }
    Ok(Profile {
        weight: -minimum,
        leading,
    })
}

fn shift<F: Field>(ctx: &mut Ctx, f: &FractionField<F>, coefficient: F::E, degree: i64) -> Res<Poly<F::E>> {
    demand(degree >= 0, Code::VerificationFailed, "Hess polynomial shift")?;
    if f.ring.base.is_zero(&coefficient) {
        return Ok(f.ring.zero());
    }
    f.ring.monomial(ctx, coefficient, degree as usize)
}

fn leading_matrix<E: Clone>(profiles: &[Profile<E>], n: usize) -> Matrix<E> {
    (0..n)
        .map(|k| profiles.iter().map(|p| p.leading[k].clone()).collect())
        .collect()
}

fn identity_poly<F: Field>(f: &FractionField<F>, n: usize) -> Matrix<Poly<F::E>> {
    (0..n)
        .map(|i| {
            (0..n)
                .map(|j| if i == j { f.ring.one() } else { f.ring.zero() })
                .collect()
        })
        .collect()
}

fn space<F: Field>(
    ctx: &mut Ctx,
    f: &FractionField<F>,
    reduced: &Matrix<Fraction<F::E>>,
    weights: &[i64],
) -> Res<Space<F::E>> {
    let mut indices = Vec::new();
    for (i, w) in weights.iter().enumerate() {
        if *w <= 0 {
            for j in 0..=(-w) as usize {
                ctx.tick(1)?;
                indices.push((i, j));
            }
        }
    }
    let mut basis = Vec::with_capacity(indices.len());
    for (row, power) in &indices {
        let monomial = f.ring.monomial(ctx, f.ring.base.one(), *power)?;
        let x = f.make(ctx, &monomial, &f.ring.one())?;
        let mut out = Vec::with_capacity(reduced[*row].len());
        for v in &reduced[*row] {
            out.push(f.mul(ctx, &x, v)?);
        }
        basis.push(out);
    }
    Ok((indices, basis))
}

/// The Riemann–Roch space of a finite and an infinity lattice (TypeScript's `solveHessLatticeSpace`), checked.
pub fn solve_hess<F: Field, R: Rules<F> + ?Sized>(
    ctx: &mut Ctx,
    rules: &R,
    f: &FractionField<F>,
    finite: &Lattice<F::E>,
    g: &FractionField<F>,
    infinity: &Lattice<F::E>,
) -> Res<HessSpace<F::E>> {
    ctx.producer("solve_hess")?;
    let c = &f.ring.base;
    let n = finite.dimension;
    demand(
        infinity.dimension == n,
        Code::DomainMismatch,
        "Hess chart constants/dimension",
    )?;
    ctx.allocate((n * n) as u64)?;
    let mut basis = finite.basis.clone();
    let mut transformation = identity_poly(f, n);
    let mut inverse = identity_poly(f, n);
    let mut steps = Vec::new();
    let mut profiles = Vec::with_capacity(n);
    for row in &basis {
        profiles.push(profile(ctx, rules, g, infinity, row)?);
    }
    loop {
        let matrix = leading_matrix(&profiles, n);
        let system = LinearSystem {
            columns: n,
            matrix: matrix.clone(),
            rhs: vec![c.zero(); n],
        };
        let Outcome::Consistent { nullspace, .. } = solve_linear_system(ctx, c, &system)?.outcome else {
            return fail(Code::VerificationFailed, "Hess homogeneous system");
        };
        let Some(relation) = nullspace.first() else {
            let Inversion::Inverse {
                inverse: leading_inverse,
                ..
            } = invert(ctx, c, &matrix)?
            else {
                return fail(Code::VerificationFailed, "Hess complete leading basis");
            };
            let weights: Vec<i64> = profiles.iter().map(|p| p.weight).collect();
            let (indices, space_basis) = space(ctx, f, &basis, &weights)?;
            let proof = HessSpace {
                steps,
                reduced: basis,
                transformation,
                inverse,
                weights,
                leading: matrix,
                leading_inverse,
                indices,
                basis: space_basis,
            };
            verify_hess(ctx, rules, f, finite, g, infinity, &proof)?;
            return Ok(proof);
        };
        let mut target: Option<usize> = None;
        for (i, r) in relation.iter().enumerate() {
            if !c.is_zero(r) && target.is_none_or(|t| profiles[i].weight > profiles[t].weight) {
                target = Some(i);
            }
        }
        let Some(target) = target else {
            return fail(Code::VerificationFailed, "Hess relation target");
        };
        let old = profiles[target].weight;
        let pivot = relation[target].clone();
        let mut factors = Vec::with_capacity(n);
        for (j, r) in relation.iter().enumerate() {
            if j == target || c.is_zero(r) {
                factors.push(f.ring.zero());
                continue;
            }
            demand(
                old >= profiles[j].weight,
                Code::VerificationFailed,
                "Hess maximum active weight",
            )?;
            let q = c.exact_divide(ctx, r, &pivot)?;
            factors.push(shift(ctx, f, q, old - profiles[j].weight)?);
        }
        for (j, factor) in factors.iter().enumerate() {
            if factor.is_zero() {
                continue;
            }
            let ff = f.make(ctx, factor, &f.ring.one())?;
            for k in 0..n {
                let t = f.mul(ctx, &ff, &basis[j][k])?;
                basis[target][k] = f.add(ctx, &basis[target][k], &t)?;
                let u = f.ring.mul(ctx, factor, &transformation[j][k])?;
                transformation[target][k] = f.ring.add(ctx, &transformation[target][k], &u)?;
            }
            // T⁻¹ ← T⁻¹ · (I − factor·e_target e_jᵀ): column j minus factor times column target.
            for row in inverse.iter_mut() {
                let u = f.ring.mul(ctx, factor, &row[target])?;
                row[j] = f.ring.sub(ctx, &row[j], &u)?;
            }
        }
        profiles[target] = profile(ctx, rules, g, infinity, &basis[target])?;
        demand(
            profiles[target].weight < old,
            Code::VerificationFailed,
            "Hess strict infinity progress",
        )?;
        ctx.allocate(4)?;
        steps.push(Step {
            target,
            relation: relation.clone(),
            factors,
        });
    }
}

/// The certificate check: reduced = T·B with T·T⁻¹ = I over K\[x\], the weights and leading vectors recomputed
/// against the infinity lattice with an invertible leading matrix, and the space listed from them.
pub fn verify_hess<F: Field, R: Rules<F> + ?Sized>(
    ctx: &mut Ctx,
    rules: &R,
    f: &FractionField<F>,
    finite: &Lattice<F::E>,
    g: &FractionField<F>,
    infinity: &Lattice<F::E>,
    proof: &HessSpace<F::E>,
) -> Res<()> {
    let n = finite.dimension;
    let c = &f.ring.base;
    demand(
        proof.transformation.len() == n && proof.inverse.len() == n && proof.reduced.len() == n,
        Code::VerificationFailed,
        "Hess complete transformation",
    )?;
    let to_fractions = |ctx: &mut Ctx, m: &Matrix<Poly<F::E>>| -> Res<Matrix<Fraction<F::E>>> {
        let one = f.ring.one();
        let mut out = Vec::with_capacity(m.len());
        for row in m {
            let mut r = Vec::with_capacity(row.len());
            for p in row {
                r.push(f.make(ctx, p, &one)?);
            }
            out.push(r);
        }
        Ok(out)
    };
    let t = to_fractions(ctx, &proof.transformation)?;
    let ti = to_fractions(ctx, &proof.inverse)?;
    let product = multiply(ctx, f, &t, &ti, n)?;
    let identity: Matrix<Fraction<F::E>> = (0..n)
        .map(|i| (0..n).map(|j| if i == j { f.one() } else { f.zero() }).collect())
        .collect();
    demand(
        product == identity,
        Code::VerificationFailed,
        "Hess unimodular transformation",
    )?;
    let image = multiply(ctx, f, &t, &finite.basis, n)?;
    demand(
        image == proof.reduced,
        Code::VerificationFailed,
        "Hess complete transformation",
    )?;
    let mut profiles = Vec::with_capacity(n);
    for row in &proof.reduced {
        profiles.push(profile(ctx, rules, g, infinity, row)?);
    }
    demand(
        proof.weights.len() == n && proof.weights.iter().zip(&profiles).all(|(w, p)| *w == p.weight),
        Code::VerificationFailed,
        "Hess exact infinity weights",
    )?;
    let leading = leading_matrix(&profiles, n);
    demand(
        leading == proof.leading,
        Code::VerificationFailed,
        "Hess complete leading basis",
    )?;
    let check = multiply(ctx, c, &leading, &proof.leading_inverse, n)?;
    let unit: Matrix<F::E> = (0..n)
        .map(|i| (0..n).map(|j| if i == j { c.one() } else { c.zero() }).collect())
        .collect();
    demand(check == unit, Code::VerificationFailed, "Hess complete leading basis")?;
    let (indices, basis) = space(ctx, f, &proof.reduced, &proof.weights)?;
    demand(
        indices == proof.indices,
        Code::VerificationFailed,
        "Riemann–Roch full coefficient coverage",
    )?;
    demand(
        basis == proof.basis,
        Code::VerificationFailed,
        "Riemann–Roch basis mapping",
    )?;
    // For any polynomial combination the largest weight plus coefficient degree cannot cancel, because the leading
    // vectors are independent over K; so the listed slots are necessary and sufficient, the zero space included.
    Ok(())
}
