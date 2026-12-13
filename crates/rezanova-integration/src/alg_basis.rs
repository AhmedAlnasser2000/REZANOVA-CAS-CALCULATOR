// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (PORT4 G8): integral closures of an integral model by Round 2 (ports of `core/algebraic-integral-basis.ts` and,
//! for Q\[x\], `core/polynomial-module.ts`).
//!
//! TypeScript's route, step for step (owner decision, 2026-12-11; Trager 1984, ch. 2): start from the power basis; each
//! round factors the current order's discriminant over Q and tries its repeated primes p in the factorization's order.
//! An attempt builds the residue field Q\[ρ\]/(p), the trace kernel (the trace matrix reduced modulo p, solved over that
//! field), the p-radical p·O + kernel (its Hermite form over Q\[x\]), the idealizer's constraints (the coordinates of
//! eᵢ·r_j in the radical's basis, cleared by their LCM d, their Hermite form H), and the new basis B·d·H⁻¹. An attempt
//! whose inclusion index is not constant (disc_old = index²·disc_new, the degree strictly lower) enlarges the order and
//! ends the round; a round where no prime enlarges is the last, and the order is maximal (Trager's Corollary 2: the
//! idealizer of every repeated prime's radical is the order). The trace radical is the radical in characteristic 0
//! (Trager's Theorem 2).
//!
//! Records follow G8's parity conventions: Hermite forms step for step; linear solves by their unique results; inverses
//! by value. Each step is checked once (TypeScript's producer checks every attempt twice). The row unit of TypeScript's
//! module wrapper applies only inside its rational GCD evidence scope, an input of the call ([`Scope`]).

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_factor::{Factorization, factor, verify_factorization};
use crate::alg_matrix::{Matrix, multiply, transpose};
use crate::alg_model::{
    Denominators, IntegralModel, denominators, polynomial_scalar, qx_parts, qx_poly, qx_ring, verify_denominators,
};
use crate::alg_order::{
    Order, check_inverse, checked_inverse, construct_order, order_column, order_coordinates, verify_order,
};
use crate::algebraic::{Alg, AlgebraicTower};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::integer::{igcd, imul, iquot};
use crate::linear::{LinearSolution, LinearSystem, Outcome, solve_linear_system, verify_linear_solution};
use crate::poly::Poly;
use crate::poly_module::{ModuleHermite, PolyMatrix, module_hermite, verify_module_hermite};
use crate::rational::Rational;
use crate::tower::Element;

/// Whether the call runs inside TypeScript's rational GCD evidence scope, where the module wrapper normalizes rows by
/// their rational content (`numberFieldRowUnit`); outside it the pivot's leading coefficient is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// Outside the scope.
    Outside,
    /// Inside the scope.
    Inside,
}

/// The constant clearing a row's rational denominators and content (TypeScript's `numberFieldRowUnit` over Q): the
/// LCM of the denominators over the GCD of the cleared numerators, 1 for a zero row.
pub fn rational_row_unit(ctx: &mut Ctx, row: &[Poly<Rational>]) -> Res<Rational> {
    let mut denominator = BigInt::from(1u64);
    for p in row {
        for c in p.coefficients() {
            let g = igcd(ctx, &denominator, c.denominator())?;
            let q = iquot(ctx, &denominator, &g)?;
            denominator = imul(ctx, &q, c.denominator())?;
        }
    }
    let mut content = BigInt::from(0u64);
    for p in row {
        for c in p.coefficients() {
            let q = iquot(ctx, &denominator, c.denominator())?;
            let v = imul(ctx, c.numerator(), &q)?;
            content = igcd(ctx, &content, &v)?;
        }
    }
    if content.is_zero() {
        return Ok(Rational::one());
    }
    Rational::new(ctx, &denominator, &content)
}

/// TypeScript's `polynomialModuleHermite` over Q\[x\], checked.
pub fn rational_module_hermite(
    ctx: &mut Ctx,
    input: &PolyMatrix<Rational>,
    columns: usize,
    scope: Scope,
) -> Res<ModuleHermite<Rational>> {
    let r = qx_ring()?;
    let mut unit =
        |ctx: &mut Ctx, row: &[Poly<Rational>]| -> Res<Option<Rational>> { rational_row_unit(ctx, row).map(Some) };
    let row_unit: Option<crate::poly_module::RowUnit<'_, Rational>> = match scope {
        Scope::Inside => Some(&mut unit),
        Scope::Outside => None,
    };
    module_hermite(ctx, &r, input, columns, row_unit)
}

/// One idealizer step at a prime (TypeScript's `AlgebraicIdealizer`).
#[derive(Clone, Debug)]
pub struct Idealizer {
    /// The prime p (monic, irreducible over Q).
    pub prime: Poly<Rational>,
    /// Q\[ρ\]/(p).
    pub residue: AlgebraicTower<RationalField>,
    /// The trace matrix modulo p, solved over the residue field.
    pub trace_kernel: LinearSolution<Alg<Rational>>,
    /// The Hermite form of p·I stacked on the kernel's lifts.
    pub radical: ModuleHermite<Rational>,
    /// C, the radical's basis in the order's coordinates (the transpose of the Hermite rows).
    pub radical_matrix: Matrix<Element>,
    /// C⁻¹.
    pub radical_inverse: Matrix<Element>,
    /// The LCM d of the constraint matrix's denominators.
    pub denominators: Denominators,
    /// The Hermite form of the cleared constraints.
    pub constraints: ModuleHermite<Rational>,
    /// H, the constraints' first n rows.
    pub constraint_matrix: Matrix<Element>,
    /// H⁻¹.
    pub constraint_inverse: Matrix<Element>,
    /// The idealizer's basis B·d·H⁻¹.
    pub basis: Matrix<Element>,
}

fn residue_field(ctx: &mut Ctx, prime: &Poly<Rational>) -> Res<AlgebraicTower<RationalField>> {
    let mut t = AlgebraicTower::new(RationalField);
    let ring = t.ring(0, "rho")?;
    let relation = ring.make(ctx, prime.coefficients().iter().cloned().map(Alg::Base).collect())?;
    t.extend(ctx, "rho", relation)?;
    Ok(t)
}

fn residue_system(
    ctx: &mut Ctx,
    order: &Order,
    residue: &AlgebraicTower<RationalField>,
) -> Res<LinearSystem<Alg<Rational>>> {
    let k = residue.top();
    let ring = residue.ring(0, "rho")?;
    let n = order.basis.len();
    ctx.allocate((n * n + n) as u64)?;
    let mut matrix = Vec::with_capacity(n);
    for row in &order.trace_matrix {
        let mut out = Vec::with_capacity(n);
        for p in row {
            let lifted = ring.make(ctx, p.coefficients().iter().cloned().map(Alg::Base).collect())?;
            out.push(k.make(ctx, lifted)?);
        }
        matrix.push(out);
    }
    Ok(LinearSystem {
        columns: n,
        matrix,
        rhs: alloc::vec![k.zero(); n],
    })
}

fn kernel_vectors(kernel: &LinearSolution<Alg<Rational>>) -> Res<&[Vec<Alg<Rational>>]> {
    match &kernel.outcome {
        Outcome::Consistent { nullspace, .. } => Ok(nullspace),
        Outcome::Inconsistent { .. } => fail(Code::VerificationFailed, "homogeneous trace radical"),
    }
}

fn radical_input(
    ctx: &mut Ctx,
    residue: &AlgebraicTower<RationalField>,
    prime: &Poly<Rational>,
    kernel: &LinearSolution<Alg<Rational>>,
    n: usize,
) -> Res<PolyMatrix<Rational>> {
    let nullspace = kernel_vectors(kernel)?;
    let r = qx_ring()?;
    let k = residue.top();
    ctx.allocate((n * n + nullspace.len() * n) as u64)?;
    let mut rows: PolyMatrix<Rational> = (0..n)
        .map(|i| (0..n).map(|j| if i == j { prime.clone() } else { r.zero() }).collect())
        .collect();
    for vector in nullspace {
        let mut row = Vec::with_capacity(n);
        for v in vector {
            let coefficients = k
                .representative(v)?
                .coefficients()
                .iter()
                .map(|c| match c {
                    Alg::Base(q) => Ok(q.clone()),
                    Alg::Ext(_) => fail(Code::DomainMismatch, "residue coefficient owner"),
                })
                .collect::<Res<Vec<_>>>()?;
            row.push(r.make(ctx, coefficients)?);
        }
        rows.push(row);
    }
    Ok(rows)
}

fn leading_matrix(
    ctx: &mut Ctx,
    model: &IntegralModel,
    proof: &ModuleHermite<Rational>,
    reason: &'static str,
) -> Res<Matrix<Element>> {
    let n = proof.columns;
    demand(proof.pivots.len() == n, Code::VerificationFailed, reason)?;
    let f = model.base();
    proof.reduced[..n]
        .iter()
        .map(|row| row.iter().map(|p| qx_poly(ctx, f, p)).collect::<Res<Vec<_>>>())
        .collect()
}

fn idealizer_matrix(
    ctx: &mut Ctx,
    model: &IntegralModel,
    order: &Order,
    radical: &Matrix<Element>,
    radical_inverse: &Matrix<Element>,
) -> Res<Matrix<Element>> {
    let f = model.base();
    let k = model.field.top();
    let n = order.basis.len();
    let ideal = multiply(ctx, f, &order.basis, radical, n)?;
    ctx.allocate((n * n * n) as u64)?;
    let elements = (0..n)
        .map(|i| order_column(ctx, model, &order.basis, i))
        .collect::<Res<Vec<_>>>()?;
    let mut rows = Vec::with_capacity(n * n);
    for j in 0..n {
        let factor = order_column(ctx, model, &ideal, j)?;
        let mut columns = Vec::with_capacity(n);
        for e in &elements {
            let product = k.mul(ctx, e, &factor)?;
            let old = order_coordinates(ctx, model, &order.inverse, &product)?;
            let mut column = Vec::with_capacity(n);
            for row in radical_inverse {
                let mut sum = f.zero();
                for (a, b) in row.iter().zip(&old) {
                    if f.is_zero(a) || f.is_zero(b) {
                        continue;
                    }
                    let t = f.mul(ctx, a, b)?;
                    sum = f.add(ctx, &sum, &t)?;
                }
                column.push(sum);
            }
            columns.push(column);
        }
        for kk in 0..n {
            rows.push(columns.iter().map(|c| c[kk].clone()).collect());
        }
    }
    Ok(rows)
}

fn matrix_denominators(ctx: &mut Ctx, model: &IntegralModel, matrix: &Matrix<Element>) -> Res<Vec<Poly<Rational>>> {
    let f = model.base();
    let mut out = Vec::new();
    for row in matrix {
        for v in row {
            out.push(qx_parts(ctx, f, v)?.1);
        }
    }
    Ok(out)
}

fn cleared_matrix(
    ctx: &mut Ctx,
    model: &IntegralModel,
    matrix: &Matrix<Element>,
    common: &Poly<Rational>,
) -> Res<PolyMatrix<Rational>> {
    let f = model.base();
    let d = qx_poly(ctx, f, common)?;
    matrix
        .iter()
        .map(|row| {
            row.iter()
                .map(|v| {
                    let p = f.mul(ctx, &d, v)?;
                    polynomial_scalar(ctx, f, &p)
                })
                .collect::<Res<Vec<_>>>()
        })
        .collect()
}

fn idealizer_basis(
    ctx: &mut Ctx,
    model: &IntegralModel,
    order: &Order,
    common: &Poly<Rational>,
    inverse: &Matrix<Element>,
) -> Res<Matrix<Element>> {
    let f = model.base();
    let n = order.basis.len();
    let d = qx_poly(ctx, f, common)?;
    let scaled = inverse
        .iter()
        .map(|row| row.iter().map(|v| f.mul(ctx, &d, v)).collect::<Res<Vec<_>>>())
        .collect::<Res<Vec<_>>>()?;
    multiply(ctx, f, &order.basis, &scaled, n)
}

/// The idealizer of the p-radical of `order` (TypeScript's `algebraicIdealizerWithin`).
pub fn idealizer(
    ctx: &mut Ctx,
    model: &IntegralModel,
    order: &Order,
    prime: &Poly<Rational>,
    scope: Scope,
) -> Res<Idealizer> {
    let f = model.base();
    let n = order.basis.len();
    let residue = residue_field(ctx, prime)?;
    let system = residue_system(ctx, order, &residue)?;
    let trace_kernel = solve_linear_system(ctx, &residue.top(), &system)?;
    let input = radical_input(ctx, &residue, prime, &trace_kernel, n)?;
    let radical = rational_module_hermite(ctx, &input, n, scope)?;
    let rows = leading_matrix(ctx, model, &radical, "full trace-radical lattice")?;
    let radical_matrix = transpose(ctx, &rows, n)?;
    let (radical_inverse, _) = checked_inverse(ctx, f, &radical_matrix, "radical basis inverse")?;
    let matrix = idealizer_matrix(ctx, model, order, &radical_matrix, &radical_inverse)?;
    let dens = matrix_denominators(ctx, model, &matrix)?;
    let denominators = denominators(ctx, &dens)?;
    let cleared = cleared_matrix(ctx, model, &matrix, &denominators.common)?;
    let constraints = rational_module_hermite(ctx, &cleared, n, scope)?;
    let constraint_matrix = leading_matrix(ctx, model, &constraints, "idealizer constraint full rank")?;
    let (constraint_inverse, _) = checked_inverse(ctx, f, &constraint_matrix, "idealizer inverse")?;
    let basis = idealizer_basis(ctx, model, order, &denominators.common, &constraint_inverse)?;
    Ok(Idealizer {
        prime: prime.clone(),
        residue,
        trace_kernel,
        radical,
        radical_matrix,
        radical_inverse,
        denominators,
        constraints,
        constraint_matrix,
        constraint_inverse,
        basis,
    })
}

/// Checks an idealizer (TypeScript's `verifyAlgebraicIdealizerWithin`): every input rebuilt from the order and the
/// prime, every solve and Hermite form checked, the basis recomputed.
pub fn verify_idealizer(
    ctx: &mut Ctx,
    model: &IntegralModel,
    order: &Order,
    prime: &Poly<Rational>,
    proof: &Idealizer,
) -> Res<()> {
    let f = model.base();
    let r = qx_ring()?;
    let n = order.basis.len();
    let residue = residue_field(ctx, prime)?;
    demand(
        proof.prime == *prime && proof.residue.levels() == residue.levels(),
        Code::VerificationFailed,
        "certified residue field",
    )?;
    let system = residue_system(ctx, order, &residue)?;
    verify_linear_solution(ctx, &residue.top(), &system, &proof.trace_kernel)?;
    let input = radical_input(ctx, &residue, prime, &proof.trace_kernel, n)?;
    verify_module_hermite(ctx, &r, &input, n, &proof.radical)?;
    let rows = leading_matrix(ctx, model, &proof.radical, "full trace-radical lattice")?;
    let radical_matrix = transpose(ctx, &rows, n)?;
    demand(
        proof.radical_matrix == radical_matrix,
        Code::VerificationFailed,
        "radical basis",
    )?;
    check_inverse(ctx, f, &radical_matrix, &proof.radical_inverse)?;
    let matrix = idealizer_matrix(ctx, model, order, &radical_matrix, &proof.radical_inverse)?;
    let dens = matrix_denominators(ctx, model, &matrix)?;
    verify_denominators(ctx, &dens, &proof.denominators)?;
    let cleared = cleared_matrix(ctx, model, &matrix, &proof.denominators.common)?;
    verify_module_hermite(ctx, &r, &cleared, n, &proof.constraints)?;
    let constraint_matrix = leading_matrix(ctx, model, &proof.constraints, "idealizer constraint full rank")?;
    demand(
        proof.constraint_matrix == constraint_matrix,
        Code::VerificationFailed,
        "idealizer constraints",
    )?;
    check_inverse(ctx, f, &constraint_matrix, &proof.constraint_inverse)?;
    let basis = idealizer_basis(ctx, model, order, &proof.denominators.common, &proof.constraint_inverse)?;
    demand(
        proof.basis == basis,
        Code::VerificationFailed,
        "complete idealizer basis",
    )
}

/// One attempt: the idealizer, the order it spans, and the inclusion of the old order in it.
#[derive(Clone, Debug)]
pub struct Attempt {
    /// The idealizer.
    pub idealizer: Idealizer,
    /// The idealizer's order.
    pub order: Order,
    /// The old basis in the new order's coordinates (polynomial).
    pub inclusion: Matrix<Element>,
    /// Its inverse.
    pub inclusion_inverse: Matrix<Element>,
    /// det(inclusion): disc_old = index²·disc_new.
    pub index: Poly<Rational>,
}

/// One round: the discriminant's factorization and the attempts made, the last one enlarging unless the round is the
/// last.
#[derive(Clone, Debug)]
pub struct Round {
    /// The current order's discriminant, factored over Q.
    pub factors: Factorization<RationalField>,
    /// The attempts, in the factorization's order of the repeated primes.
    pub attempts: Vec<Attempt>,
}

/// The integral closure of an integral model (TypeScript's `AlgebraicIntegralBasis`).
#[derive(Clone, Debug)]
pub struct IntegralBasis {
    /// The power basis's order.
    pub initial: Order,
    /// The rounds.
    pub rounds: Vec<Round>,
    /// The maximal order (TypeScript's `final`).
    pub maximal: Order,
}

fn identity(model: &IntegralModel, n: usize) -> Matrix<Element> {
    let f = model.base();
    (0..n)
        .map(|i| (0..n).map(|j| if i == j { f.one() } else { f.zero() }).collect())
        .collect()
}

fn inclusion_matrix(ctx: &mut Ctx, model: &IntegralModel, old: &Order, next: &Order) -> Res<Matrix<Element>> {
    let f = model.base();
    let matrix = multiply(ctx, f, &next.inverse, &old.basis, old.basis.len())?;
    for row in &matrix {
        for v in row {
            polynomial_scalar(ctx, f, v)?;
        }
    }
    Ok(matrix)
}

/// The discriminant identity and the progress of an attempt; whether it enlarges.
fn progress(ctx: &mut Ctx, old: &Order, attempt: &Attempt) -> Res<bool> {
    let r = qx_ring()?;
    let square = r.mul(ctx, &attempt.index, &attempt.index)?;
    let product = r.mul(ctx, &square, &attempt.order.discriminant)?;
    demand(
        product == old.discriminant,
        Code::VerificationFailed,
        "discriminant-index identity",
    )?;
    let strict = attempt.index.degree() > 0;
    demand(
        !strict || attempt.order.discriminant.degree() < old.discriminant.degree(),
        Code::VerificationFailed,
        "normalization strict progress",
    )?;
    Ok(strict)
}

fn attempt(ctx: &mut Ctx, model: &IntegralModel, order: &Order, prime: &Poly<Rational>, scope: Scope) -> Res<Attempt> {
    let f = model.base();
    let idealizer = idealizer(ctx, model, order, prime, scope)?;
    let next = construct_order(ctx, model, idealizer.basis.clone())?;
    let inclusion = inclusion_matrix(ctx, model, order, &next)?;
    let (inclusion_inverse, determinant) = checked_inverse(ctx, f, &inclusion, "normalization inclusion")?;
    let index = polynomial_scalar(ctx, f, &determinant)?;
    Ok(Attempt {
        idealizer,
        order: next,
        inclusion,
        inclusion_inverse,
        index,
    })
}

fn discriminant_factors(ctx: &mut Ctx, discriminant: &Poly<Rational>) -> Res<Factorization<RationalField>> {
    let tower = AlgebraicTower::new(RationalField);
    let r = tower.ring(0, "x")?;
    let input = r.make(
        ctx,
        discriminant.coefficients().iter().cloned().map(Alg::Base).collect(),
    )?;
    match factor(ctx, &tower, 0, &input)? {
        Some(f) => Ok(f),
        None => fail(Code::VerificationFailed, "nonzero order discriminant"),
    }
}

/// The repeated primes of a factorization, in its order.
pub fn repeated_primes(ctx: &mut Ctx, f: &Factorization<RationalField>) -> Res<Vec<Poly<Rational>>> {
    let r = qx_ring()?;
    let mut out = Vec::new();
    for (p, m) in &f.factors {
        if *m < 2 {
            continue;
        }
        let coefficients = p
            .coefficients()
            .iter()
            .map(|c| match c {
                Alg::Base(q) => Ok(q.clone()),
                Alg::Ext(_) => fail(Code::DomainMismatch, "rational factor owner"),
            })
            .collect::<Res<Vec<_>>>()?;
        out.push(r.make(ctx, coefficients)?);
    }
    Ok(out)
}

/// The integral closure of an integral model by Round 2 (TypeScript's `algebraicIntegralBasisWithin`).
pub fn integral_basis(ctx: &mut Ctx, model: &IntegralModel, scope: Scope) -> Res<IntegralBasis> {
    let n = model.degree()?;
    let initial = construct_order(ctx, model, identity(model, n))?;
    let mut order = initial.clone();
    let mut rounds = Vec::new();
    loop {
        let factors = discriminant_factors(ctx, &order.discriminant)?;
        let mut attempts = Vec::new();
        let mut enlarged = None;
        for p in repeated_primes(ctx, &factors)? {
            let a = attempt(ctx, model, &order, &p, scope)?;
            let strict = progress(ctx, &order, &a)?;
            ctx.allocate(4)?;
            if strict {
                enlarged = Some(a.order.clone());
                attempts.push(a);
                break;
            }
            attempts.push(a);
        }
        rounds.push(Round { factors, attempts });
        match enlarged {
            Some(next) => order = next,
            None => break,
        }
    }
    Ok(IntegralBasis {
        initial,
        rounds,
        maximal: order,
    })
}

fn verify_attempt(
    ctx: &mut Ctx,
    model: &IntegralModel,
    old: &Order,
    prime: &Poly<Rational>,
    attempt: &Attempt,
) -> Res<bool> {
    let f = model.base();
    verify_idealizer(ctx, model, old, prime, &attempt.idealizer)?;
    verify_order(ctx, model, &attempt.order)?;
    demand(
        attempt.idealizer.basis == attempt.order.basis,
        Code::VerificationFailed,
        "normalization order mapping",
    )?;
    let inclusion = inclusion_matrix(ctx, model, old, &attempt.order)?;
    demand(
        attempt.inclusion == inclusion,
        Code::VerificationFailed,
        "normalization inclusion",
    )?;
    check_inverse(ctx, f, &inclusion, &attempt.inclusion_inverse)?;
    let Some((_, determinant)) = crate::alg_matrix::invert_determinant(ctx, f, &inclusion)? else {
        return fail(Code::VerificationFailed, "normalization inclusion");
    };
    demand(
        polynomial_scalar(ctx, f, &determinant)? == attempt.index,
        Code::VerificationFailed,
        "discriminant-index identity",
    )?;
    progress(ctx, old, attempt)
}

/// Checks an integral closure (TypeScript's `verifyAlgebraicIntegralBasisWithin`): the initial power basis, every
/// round's factorization and attempts in order, exactly one enlargement per round but the last, and a last round that
/// tried every repeated prime.
pub fn verify_integral_basis(ctx: &mut Ctx, model: &IntegralModel, proof: &IntegralBasis) -> Res<()> {
    let n = model.degree()?;
    verify_order(ctx, model, &proof.initial)?;
    demand(
        proof.initial.basis == identity(model, n) && !proof.rounds.is_empty(),
        Code::VerificationFailed,
        "initial integral order",
    )?;
    let tower = AlgebraicTower::new(RationalField);
    let r = tower.ring(0, "x")?;
    let mut order = &proof.initial;
    let mut terminal = false;
    for (k, round) in proof.rounds.iter().enumerate() {
        demand(!terminal, Code::VerificationFailed, "extra normalization rounds")?;
        let input = r.make(
            ctx,
            order
                .discriminant
                .coefficients()
                .iter()
                .cloned()
                .map(Alg::Base)
                .collect(),
        )?;
        verify_factorization(ctx, &tower, 0, &input, &round.factors)?;
        let primes = repeated_primes(ctx, &round.factors)?;
        demand(
            round.attempts.len() <= primes.len(),
            Code::VerificationFailed,
            "normalization prime coverage",
        )?;
        let mut enlarged = false;
        for (attempt, prime) in round.attempts.iter().zip(&primes) {
            demand(!enlarged, Code::VerificationFailed, "normalization prefix coverage")?;
            if verify_attempt(ctx, model, order, prime, attempt)? {
                order = &attempt.order;
                enlarged = true;
            }
        }
        if !enlarged {
            demand(
                round.attempts.len() == primes.len() && k + 1 == proof.rounds.len(),
                Code::VerificationFailed,
                "incomplete terminal maximality",
            )?;
            terminal = true;
        }
    }
    demand(
        terminal && order.basis == proof.maximal.basis,
        Code::VerificationFailed,
        "integral closure terminal coverage",
    )?;
    verify_order(ctx, model, &proof.maximal)
}

#[cfg(test)]
mod tests;
