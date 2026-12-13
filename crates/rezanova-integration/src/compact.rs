// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L2 (PORT3 G3b1): exact rank-block solutions of linear systems over Q (port of `core/compact-rational-linear.ts`
//! and `core/rational-padic-matrix.ts`), the owner's choice of method (2026-12-07).
//!
//! Fraction-free Bareiss elimination over the rows cleared of denominators selects the independent rows and the
//! pivot columns (the first nonzero entry at or below the current row, as TypeScript). The rank block (those rows and
//! columns) is inverted by Dixon's p-adic lifting: its inverse modulo a prime where it is invertible (2^31 − 1 first,
//! the owner's choice; then 2, 3, 5, … as TypeScript), then one p-adic digit matrix per step, the residual divided
//! exactly by p, until rational reconstruction of every entry gives the exact inverse (checked by multiplication). From the inverse come the nullspace (one vector per free column),
//! the particular solution (free coordinates zero), or the inconsistency witness of the first violated row. All of
//! these are unique for the rank selection, so they are TypeScript's; the result is checked exactly before return.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::Field;
use crate::finite::{PrimeField, is_small_prime};
use crate::integer::{iadd, igcd, imul, iquot, irem, isub};
use crate::linear::LinearSystem;
use crate::modular::rational_reconstruction;
use crate::rational::Rational;

/// The prime Dixon's lifting tries first: 2^31 − 1, so residues and their products fit in 64 and 128 bits.
pub const DIXON_PRIME: u64 = 2_147_483_647;

/// Consistent with a particular solution, or inconsistent with a witness.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompactOutcome {
    /// The solution with every free coordinate zero.
    Consistent(Vec<Rational>),
    /// A row combination with `witness · matrix = 0` and `witness · rhs ≠ 0`.
    Inconsistent(Vec<Rational>),
}

/// A rank-block solution (`CompactRationalLinearSolution`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompactSolution {
    /// The independent rows, in pivot order.
    pub rows: Vec<usize>,
    /// The pivot columns, increasing.
    pub pivots: Vec<usize>,
    /// The inverse of the rank block (rows × pivots).
    pub inverse: Vec<Vec<Rational>>,
    /// One nullspace vector per free column, 1 at that column and 0 at the other free ones.
    pub nullspace: Vec<Vec<Rational>>,
    /// The particular solution or the witness.
    pub outcome: CompactOutcome,
}

impl CompactSolution {
    /// The rank.
    pub fn rank(&self) -> usize {
        self.pivots.len()
    }
}

fn dot(ctx: &mut Ctx, a: &[Rational], b: &[Rational]) -> Res<Rational> {
    demand(
        a.len() == b.len(),
        Code::VerificationFailed,
        "compact exact dot coverage",
    )?;
    let mut sum = Rational::zero();
    for (x, y) in a.iter().zip(b) {
        if x.is_zero() || y.is_zero() {
            ctx.tick(1)?;
            continue;
        }
        let p = x.mul(ctx, y)?;
        sum = sum.add(ctx, &p)?;
    }
    Ok(sum)
}

fn validate(ctx: &mut Ctx, input: &LinearSystem<Rational>) -> Res<()> {
    let n = input.columns;
    demand(
        input.matrix.len() == input.rhs.len() && input.matrix.iter().all(|row| row.len() == n),
        Code::InvalidInput,
        "compact linear coverage",
    )?;
    // Saturating: a huge count of unknowns is a resource stop, never an overflow.
    ctx.allocate((input.matrix.len() as u64).saturating_mul((n as u64).saturating_add(1)))
}

/// The free columns: those that are not pivots.
fn free_columns(ctx: &mut Ctx, columns: usize, pivots: &[usize]) -> Res<Vec<usize>> {
    ctx.allocate(columns as u64)?;
    let mut free = Vec::new();
    let mut index = 0;
    for j in 0..columns {
        ctx.tick(1)?;
        if pivots.get(index) == Some(&j) {
            index += 1;
        } else {
            free.push(j);
        }
    }
    Ok(free)
}

/// A row cleared of denominators by their lcm.
fn integer_row(ctx: &mut Ctx, row: &[Rational]) -> Res<(Vec<BigInt>, BigInt)> {
    let mut scale = BigInt::ONE;
    for q in row {
        let g = igcd(ctx, &scale, q.denominator())?;
        let reduced = iquot(ctx, &scale, &g)?;
        scale = imul(ctx, &reduced, q.denominator())?;
    }
    let mut out = Vec::with_capacity(row.len());
    for q in row {
        let factor = iquot(ctx, &scale, q.denominator())?;
        out.push(imul(ctx, q.numerator(), &factor)?);
    }
    Ok((out, scale))
}

/// Bareiss rank selection: the independent rows (in pivot order) and the pivot columns.
fn rank_selection(ctx: &mut Ctx, input: &LinearSystem<Rational>) -> Res<(Vec<usize>, Vec<usize>)> {
    let (m, n) = (input.matrix.len(), input.columns);
    let mut a = Vec::with_capacity(m);
    for row in &input.matrix {
        a.push(integer_row(ctx, row)?.0);
    }
    let mut rows: Vec<usize> = (0..m).collect();
    let mut pivots = Vec::new();
    let mut previous = BigInt::ONE;
    for j in 0..n {
        if pivots.len() >= m {
            break;
        }
        let rank = pivots.len();
        let mut row = rank;
        while row < m && a[row][j].is_zero() {
            ctx.tick(1)?;
            row += 1;
        }
        if row == m {
            continue;
        }
        a.swap(row, rank);
        rows.swap(row, rank);
        let pivot = a[rank][j].clone();
        for i in rank + 1..m {
            let factor = a[i][j].clone();
            for k in j + 1..n {
                let left = imul(ctx, &pivot, &a[i][k])?;
                let right = imul(ctx, &factor, &a[rank][k])?;
                let value = isub(ctx, &left, &right)?;
                demand(
                    irem(ctx, &value, &previous)?.is_zero(),
                    Code::VerificationFailed,
                    "Bareiss exact division",
                )?;
                a[i][k] = iquot(ctx, &value, &previous)?;
            }
            a[i][j] = BigInt::ZERO;
        }
        ctx.allocate(1)?;
        pivots.push(j);
        previous = pivot;
    }
    rows.truncate(pivots.len());
    Ok((rows, pivots))
}

/// The inverse of an integer matrix modulo p, checked; `None` when it is singular modulo p.
fn modular_inverse(ctx: &mut Ctx, field: &PrimeField, input: &[Vec<BigInt>]) -> Res<Option<Vec<Vec<u64>>>> {
    let n = input.len();
    let p = field.prime() as u128;
    ctx.allocate((n * 2 * n) as u64)?;
    let mut a: Vec<Vec<u64>> = Vec::with_capacity(n);
    for (i, row) in input.iter().enumerate() {
        let mut r = Vec::with_capacity(2 * n);
        for v in row {
            r.push(field.reduce(ctx, v)?);
        }
        r.extend((0..n).map(|j| u64::from(i == j)));
        a.push(r);
    }
    for j in 0..n {
        let mut pivot = j;
        while pivot < n && a[pivot][j] == 0 {
            ctx.tick(1)?;
            pivot += 1;
        }
        if pivot == n {
            return Ok(None);
        }
        a.swap(j, pivot);
        let inv = Field::inverse(field, ctx, &a[j][j])? as u128;
        ctx.tick(2 * n as u64)?;
        for v in a[j].iter_mut() {
            *v = ((*v as u128 * inv) % p) as u64;
        }
        for i in 0..n {
            if i == j {
                continue;
            }
            let factor = a[i][j] as u128;
            ctx.tick(2 * n as u64)?;
            for k in 0..2 * n {
                let sub = (factor * a[j][k] as u128) % p;
                a[i][k] = ((a[i][k] as u128 + p - sub) % p) as u64;
            }
        }
    }
    let inverse: Vec<Vec<u64>> = a.into_iter().map(|row| row[n..].to_vec()).collect();
    // The independent modular identity.
    for (i, row) in input.iter().enumerate() {
        let reduced: Vec<u64> = row.iter().map(|v| field.reduce(ctx, v)).collect::<Res<_>>()?;
        for j in 0..n {
            ctx.tick(n as u64)?;
            let mut sum = 0u128;
            for (r, inv) in reduced.iter().zip(&inverse) {
                sum = (sum + *r as u128 * inv[j] as u128) % p;
            }
            demand(
                sum == u128::from(i == j),
                Code::VerificationFailed,
                "independent modular block inverse identity",
            )?;
        }
    }
    Ok(Some(inverse))
}

/// Whether `inverse` is the inverse of the integer matrix `a`.
fn is_inverse(ctx: &mut Ctx, a: &[Vec<BigInt>], inverse: &[Vec<Rational>]) -> Res<bool> {
    let n = a.len();
    for (i, row) in a.iter().enumerate() {
        for j in 0..n {
            let mut sum = Rational::zero();
            for (v, inv) in row.iter().zip(inverse) {
                if v.is_zero() || inv[j].is_zero() {
                    ctx.tick(1)?;
                    continue;
                }
                let term = Rational::integer(v.clone()).mul(ctx, &inv[j])?;
                sum = sum.add(ctx, &term)?;
            }
            let expected = if i == j { Rational::one() } else { Rational::zero() };
            if sum != expected {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// The exact inverse of a nonsingular square rational matrix by Dixon's p-adic lifting (`invertRationalBlockPadic`).
pub fn invert_padic(ctx: &mut Ctx, block: &[Vec<Rational>]) -> Res<Vec<Vec<Rational>>> {
    ctx.producer("invert_padic")?;
    let n = block.len();
    let (mut a, mut scales) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for row in block {
        demand(row.len() == n, Code::InvalidInput, "p-adic square block")?;
        let (ints, scale) = integer_row(ctx, row)?;
        a.push(ints);
        scales.push(scale);
    }
    if n == 0 {
        return Ok(Vec::new());
    }
    // The prime 2^31 − 1 first (owner's choice, 2026-12-07: 31 bits per lifting step instead of TypeScript's 1 from
    // the prime 2; the inverse is unique, so the answer is the same), then 2, 3, 5, … as TypeScript, until the block is
    // invertible.
    let first = PrimeField::new(ctx, DIXON_PRIME)?;
    let (field, inverse) = match modular_inverse(ctx, &first, &a)? {
        Some(inverse) => (first, inverse),
        None => {
            let mut candidate = 1u64;
            loop {
                candidate += 1;
                if !is_small_prime(ctx, candidate)? {
                    continue;
                }
                let field = PrimeField::new(ctx, candidate)?;
                if let Some(inverse) = modular_inverse(ctx, &field, &a)? {
                    break (field, inverse);
                }
            }
        }
    };
    let p = BigInt::from(field.prime());
    let mut residual: Vec<Vec<BigInt>> = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| if i == j { BigInt::ONE } else { BigInt::ZERO })
                .collect()
        })
        .collect();
    let mut image = vec![vec![BigInt::ZERO; n]; n];
    let mut modulus = BigInt::ONE;
    loop {
        ctx.allocate((2 * n * n) as u64)?;
        // digits = inverse · residual (mod p).
        let mut reduced = vec![vec![0u64; n]; n];
        for (k, row) in residual.iter().enumerate() {
            for (j, v) in row.iter().enumerate() {
                reduced[k][j] = field.reduce(ctx, v)?;
            }
        }
        let pp = field.prime() as u128;
        let mut digits = vec![vec![BigInt::ZERO; n]; n];
        for i in 0..n {
            for j in 0..n {
                ctx.tick(n as u64)?;
                let mut sum = 0u128;
                for k in 0..n {
                    sum = (sum + inverse[i][k] as u128 * reduced[k][j] as u128) % pp;
                }
                digits[i][j] = BigInt::from(sum as u64);
            }
        }
        // residual ← (residual − a · digits) / p, exactly.
        let mut next = vec![vec![BigInt::ZERO; n]; n];
        for i in 0..n {
            for j in 0..n {
                let mut error = residual[i][j].clone();
                for k in 0..n {
                    let product = imul(ctx, &a[i][k], &digits[k][j])?;
                    error = isub(ctx, &error, &product)?;
                }
                demand(
                    irem(ctx, &error, &p)?.is_zero(),
                    Code::VerificationFailed,
                    "exact p-adic residual division",
                )?;
                next[i][j] = iquot(ctx, &error, &p)?;
            }
        }
        for i in 0..n {
            for j in 0..n {
                let term = imul(ctx, &modulus, &digits[i][j])?;
                image[i][j] = iadd(ctx, &image[i][j], &term)?;
            }
        }
        modulus = imul(ctx, &modulus, &p)?;
        residual = next;
        let mut reconstructed: Vec<Vec<Rational>> = Vec::with_capacity(n);
        'rows: for row in &image {
            let mut out = Vec::with_capacity(n);
            for v in row {
                match rational_reconstruction(ctx, v, &modulus)? {
                    Some(q) => out.push(q),
                    None => break 'rows,
                }
            }
            reconstructed.push(out);
        }
        if reconstructed.len() < n || reconstructed.iter().any(|r| r.len() < n) || !is_inverse(ctx, &a, &reconstructed)?
        {
            continue;
        }
        // A_integer = S·A, so A⁻¹ = A_integer⁻¹·S.
        let mut out = Vec::with_capacity(n);
        for row in reconstructed {
            let mut scaled = Vec::with_capacity(n);
            for (j, q) in row.iter().enumerate() {
                scaled.push(q.mul(ctx, &Rational::integer(scales[j].clone()))?);
            }
            out.push(scaled);
        }
        return Ok(out);
    }
}

/// The rank-block solution of a system over Q (`solveCompactRationalLinearSystem`), checked.
pub fn solve_compact(ctx: &mut Ctx, input: &LinearSystem<Rational>) -> Res<CompactSolution> {
    ctx.producer("solve_compact")?;
    validate(ctx, input)?;
    let (rows, pivots) = rank_selection(ctx, input)?;
    let (n, r) = (input.columns, pivots.len());
    let block: Vec<Vec<Rational>> = rows
        .iter()
        .map(|&i| pivots.iter().map(|&j| input.matrix[i][j].clone()).collect())
        .collect();
    let inverse = invert_padic(ctx, &block)?;
    let free = free_columns(ctx, n, &pivots)?;
    ctx.allocate((free.len() * n + n + r) as u64)?;
    let mut nullspace = Vec::with_capacity(free.len());
    for &j in &free {
        let mut vector = vec![Rational::zero(); n];
        vector[j] = Rational::one();
        let column: Vec<Rational> = rows.iter().map(|&i| input.matrix[i][j].clone()).collect();
        for i in 0..r {
            vector[pivots[i]] = dot(ctx, &inverse[i], &column)?.neg(ctx)?;
        }
        nullspace.push(vector);
    }
    let mut particular = vec![Rational::zero(); n];
    let rhs: Vec<Rational> = rows.iter().map(|&i| input.rhs[i].clone()).collect();
    for i in 0..r {
        particular[pivots[i]] = dot(ctx, &inverse[i], &rhs)?;
    }
    let mut bad = None;
    for (i, row) in input.matrix.iter().enumerate() {
        if dot(ctx, row, &particular)? != input.rhs[i] {
            bad = Some(i);
            break;
        }
    }
    let outcome = match bad {
        None => CompactOutcome::Consistent(particular),
        Some(bad) => {
            let mut witness = vec![Rational::zero(); input.matrix.len()];
            witness[bad] = Rational::one();
            for j in 0..r {
                let mut coefficient = Rational::zero();
                for k in 0..r {
                    let term = input.matrix[bad][pivots[k]].mul(ctx, &inverse[k][j])?;
                    coefficient = coefficient.add(ctx, &term)?;
                }
                witness[rows[j]] = witness[rows[j]].sub(ctx, &coefficient)?;
            }
            CompactOutcome::Inconsistent(witness)
        }
    };
    let proof = CompactSolution {
        rows,
        pivots,
        inverse,
        nullspace,
        outcome,
    };
    verify_compact(ctx, input, &proof)?;
    Ok(proof)
}

/// Checks a rank-block solution (`verifyCompactRationalLinearSystem`): distinct rows and increasing pivots, the
/// block's inverse, a complete annihilating nullspace in canonical form, and the particular solution or the witness.
pub fn verify_compact(ctx: &mut Ctx, input: &LinearSystem<Rational>, proof: &CompactSolution) -> Res<()> {
    validate(ctx, input)?;
    let (m, n, r) = (input.matrix.len(), input.columns, proof.pivots.len());
    demand(
        r <= m.min(n) && proof.rows.len() == r && proof.inverse.len() == r,
        Code::VerificationFailed,
        "compact rank block dimensions",
    )?;
    let mut seen = vec![false; m];
    for i in 0..r {
        let (row, column) = (proof.rows[i], proof.pivots[i]);
        demand(
            row < m && !seen[row] && column < n && (i == 0 || column > proof.pivots[i - 1]),
            Code::VerificationFailed,
            "compact exact distinct rank indices",
        )?;
        seen[row] = true;
        demand(
            proof.inverse[i].len() == r,
            Code::VerificationFailed,
            "compact square inverse coverage",
        )?;
    }
    for i in 0..r {
        for j in 0..r {
            let mut sum = Rational::zero();
            for k in 0..r {
                let term = input.matrix[proof.rows[i]][proof.pivots[k]].mul(ctx, &proof.inverse[k][j])?;
                sum = sum.add(ctx, &term)?;
            }
            let expected = if i == j { Rational::one() } else { Rational::zero() };
            demand(
                sum == expected,
                Code::VerificationFailed,
                "compact nonsingular rank block",
            )?;
        }
    }
    let free = free_columns(ctx, n, &proof.pivots)?;
    demand(
        proof.nullspace.len() == n - r,
        Code::VerificationFailed,
        "compact complete nullspace count",
    )?;
    for (i, vector) in proof.nullspace.iter().enumerate() {
        demand(
            vector.len() == n,
            Code::VerificationFailed,
            "compact kernel vector dimensions",
        )?;
        for (k, &j) in free.iter().enumerate() {
            let expected = if i == k { Rational::one() } else { Rational::zero() };
            demand(
                vector[j] == expected,
                Code::VerificationFailed,
                "compact kernel independence",
            )?;
        }
        for row in &input.matrix {
            demand(
                dot(ctx, row, vector)?.is_zero(),
                Code::VerificationFailed,
                "compact complete kernel annihilation",
            )?;
        }
    }
    match &proof.outcome {
        CompactOutcome::Consistent(particular) => {
            demand(
                particular.len() == n,
                Code::VerificationFailed,
                "compact particular coverage",
            )?;
            for &j in &free {
                demand(
                    particular[j].is_zero(),
                    Code::VerificationFailed,
                    "compact canonical representative",
                )?;
            }
            for (row, b) in input.matrix.iter().zip(&input.rhs) {
                demand(
                    dot(ctx, row, particular)? == *b,
                    Code::VerificationFailed,
                    "compact exact particular identity",
                )?;
            }
        }
        CompactOutcome::Inconsistent(witness) => {
            demand(
                witness.len() == m,
                Code::VerificationFailed,
                "compact inconsistency coverage",
            )?;
            for j in 0..n {
                let column: Vec<Rational> = input.matrix.iter().map(|row| row[j].clone()).collect();
                demand(
                    dot(ctx, witness, &column)?.is_zero(),
                    Code::VerificationFailed,
                    "compact inconsistency annihilation",
                )?;
            }
            demand(
                !dot(ctx, witness, &input.rhs)?.is_zero(),
                Code::VerificationFailed,
                "compact terminal rational inconsistency",
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
