//! L5 (PORT4 G3): lattices over F_q[x] inside F_q(x)ⁿ (port of `core/positive-lattice.ts`,
//! `core/positive-local-module.ts`, and the fraction helpers of `core/positive-fraction.ts` and
//! `core/positive-hess.ts`).
//!
//! A lattice is given by rows of fractions: their common denominator (an LCM chain with TypeScript's Bezout at
//! each step), the cleared rows' Hermite form ([`crate::poly_module`], TypeScript's elimination step for step), the
//! first n reduced rows over the common denominator as the basis, and the inverse of the transposed basis
//! ([`crate::alg_matrix`], unique), which gives a vector's coordinates. A preimage is the lattice of a matrix's rows
//! followed by the lattice of its inverse's rows. The local module is TypeScript's row Hermite form over the
//! discrete valuation ring F_q[u]_(u): unit scalings, additions with integral coefficients, pivots made powers of u
//! and the entries above them truncated, with the operations and their inverses as evidence.
//!
//! The fraction field is [`FractionField`] over [`Fq`]: coprime numerator and denominator, the denominator monic,
//! which is TypeScript's `PositiveFractionField` form.

use alloc::vec;
use alloc::vec::Vec;

use crate::alg_matrix::{Inversion, Matrix, invert, multiply, transpose};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, IntegralDomain, Ring};
use crate::fq::{Fq, FqE};
use crate::fq_poly::{positive_bezout, verify_positive_bezout};
use crate::poly::{Bezout, Poly, divide, exact_divide};
use crate::poly_module::{ModuleHermite, PolyMatrix, module_hermite, verify_module_hermite};
use crate::rational_function::{Fraction, FractionField};

/// The fraction field F_q(x) (TypeScript's `PositiveFractionField`).
pub type FqFrac = FractionField<Fq>;
/// An element of F_q(x).
pub type FqFraction = Fraction<FqE>;

fn order_of_poly(p: &Poly<FqE>, f: &Fq) -> i64 {
    p.coefficients().iter().position(|c| !f.is_zero(c)).unwrap_or(0) as i64
}

/// The order at x = 0 of a fraction, `None` for zero (TypeScript's `positiveFractionOrderAtZero`).
pub fn order_at_zero(f: &FqFrac, value: &FqFraction) -> Option<i64> {
    if value.numerator().is_zero() {
        return None;
    }
    let base = &f.ring.base;
    Some(order_of_poly(value.numerator(), base) - order_of_poly(value.denominator(), base))
}

/// a(1/x) in `target` (TypeScript's `reciprocalPositiveFraction`: both polynomials reversed, the lower one shifted).
pub fn reciprocal(ctx: &mut Ctx, target: &FqFrac, a: &FqFraction) -> Res<FqFraction> {
    let r = &target.ring;
    let n = a.numerator().degree();
    let d = a.denominator().degree();
    if n < 0 {
        return Ok(target.zero());
    }
    let reverse = |ctx: &mut Ctx, p: &Poly<FqE>, shift: usize| -> Res<Poly<FqE>> {
        let mut c = vec![r.base.zero(); shift];
        c.extend(p.coefficients().iter().rev().cloned());
        r.make(ctx, c)
    };
    let num = reverse(ctx, a.numerator(), (d - n).max(0) as usize)?;
    let den = reverse(ctx, a.denominator(), (n - d).max(0) as usize)?;
    target.make(ctx, &num, &den)
}

/// One step of the denominators' LCM chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DenominatorStep {
    /// TypeScript's Bezout of the running LCM and the next denominator.
    pub gcd: Bezout<FqE>,
    /// The running LCM over the GCD.
    pub left: Poly<FqE>,
    /// The denominator over the GCD.
    pub right: Poly<FqE>,
    /// The next LCM.
    pub next: Poly<FqE>,
}

/// The common denominator of a list of monic denominators (TypeScript's `PositiveDenominators`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Denominators {
    /// The denominators.
    pub input: Vec<Poly<FqE>>,
    /// One step per denominator.
    pub steps: Vec<DenominatorStep>,
    /// Their LCM.
    pub common: Poly<FqE>,
}

/// The LCM chain of monic denominators (TypeScript's `positiveDenominators`), checked.
pub fn denominators(ctx: &mut Ctx, f: &FqFrac, input: &[Poly<FqE>]) -> Res<Denominators> {
    let r = &f.ring;
    let mut common = r.one();
    let mut steps = Vec::with_capacity(input.len());
    ctx.allocate(input.len() as u64)?;
    for p in input {
        let gcd = positive_bezout(ctx, r, &common, p)?;
        let left = exact_divide(ctx, r, &common, &gcd.gcd)?;
        let right = exact_divide(ctx, r, p, &gcd.gcd)?;
        common = r.mul(ctx, &left, p)?;
        steps.push(DenominatorStep {
            gcd,
            left,
            right,
            next: common.clone(),
        });
    }
    let proof = Denominators {
        input: input.to_vec(),
        steps,
        common,
    };
    verify_denominators(ctx, f, input, &proof)?;
    Ok(proof)
}

/// TypeScript's `verifyPositiveDenominators`.
pub fn verify_denominators(ctx: &mut Ctx, f: &FqFrac, input: &[Poly<FqE>], proof: &Denominators) -> Res<()> {
    let r = &f.ring;
    demand(
        proof.input.len() == input.len() && proof.steps.len() == input.len(),
        Code::VerificationFailed,
        "positive denominator coverage",
    )?;
    let mut common = r.one();
    for ((p, s), given) in input.iter().zip(&proof.steps).zip(&proof.input) {
        demand(
            p == given && !p.is_zero() && r.leading(p)? == r.base.one(),
            Code::VerificationFailed,
            "positive monic denominator",
        )?;
        verify_positive_bezout(ctx, r, &common, p, &s.gcd)?;
        let a = r.mul(ctx, &s.gcd.gcd, &s.left)?;
        let b = r.mul(ctx, &s.gcd.gcd, &s.right)?;
        let c = r.mul(ctx, &s.left, p)?;
        demand(
            a == common && b == *p && c == s.next,
            Code::VerificationFailed,
            "positive LCM reconstruction",
        )?;
        common = s.next.clone();
    }
    demand(
        common == proof.common,
        Code::VerificationFailed,
        "positive complete denominator",
    )
}

/// A full-rank lattice of F_q(x)ⁿ (TypeScript's `PositiveLattice`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FqLattice {
    /// n.
    pub dimension: usize,
    /// The generating rows.
    pub input: Matrix<FqFraction>,
    /// Their common denominator.
    pub denominators: Denominators,
    /// The Hermite form of the cleared rows.
    pub hermite: ModuleHermite<FqE>,
    /// The basis: the first n reduced rows over the common denominator.
    pub basis: Matrix<FqFraction>,
    /// The inverse of the transposed basis.
    pub inverse: Matrix<FqFraction>,
}

fn entry_denominators(input: &Matrix<FqFraction>) -> Vec<Poly<FqE>> {
    input
        .iter()
        .flat_map(|row| row.iter().map(|v| v.denominator().clone()))
        .collect()
}

fn cleared(ctx: &mut Ctx, f: &FqFrac, rows: &Matrix<FqFraction>, n: usize, d: &Poly<FqE>) -> Res<PolyMatrix<FqE>> {
    demand(n > 0, Code::InvalidInput, "positive lattice dimensions")?;
    ctx.allocate((rows.len() * n) as u64)?;
    let r = &f.ring;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        demand(row.len() == n, Code::InvalidInput, "positive lattice row")?;
        let mut cleared = Vec::with_capacity(n);
        for v in row {
            let q = exact_divide(ctx, r, d, v.denominator())?;
            cleared.push(r.mul(ctx, v.numerator(), &q)?);
        }
        out.push(cleared);
    }
    Ok(out)
}

fn over(ctx: &mut Ctx, f: &FqFrac, rows: &[Vec<Poly<FqE>>], d: &Poly<FqE>) -> Res<Matrix<FqFraction>> {
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let mut fractions = Vec::with_capacity(row.len());
        for p in row {
            fractions.push(f.make(ctx, p, d)?);
        }
        out.push(fractions);
    }
    Ok(out)
}

/// The lattice spanned by `input`'s rows (TypeScript's `positiveLattice`), checked.
pub fn lattice(ctx: &mut Ctx, f: &FqFrac, input: &Matrix<FqFraction>, n: usize) -> Res<FqLattice> {
    let denominators = denominators(ctx, f, &entry_denominators(input))?;
    let rows = cleared(ctx, f, input, n, &denominators.common)?;
    let hermite = module_hermite(ctx, &f.ring, &rows, n, None)?;
    demand(
        hermite.pivots.len() == n,
        Code::InvalidInput,
        "positive full lattice rank",
    )?;
    let basis = over(ctx, f, &hermite.reduced[..n], &denominators.common)?;
    let transposed = transpose(ctx, &basis, n)?;
    let Inversion::Inverse { inverse, .. } = invert(ctx, f, &transposed)? else {
        return fail(Code::VerificationFailed, "positive lattice independence");
    };
    let proof = FqLattice {
        dimension: n,
        input: input.clone(),
        denominators,
        hermite,
        basis,
        inverse,
    };
    verify_lattice(ctx, f, input, n, &proof)?;
    Ok(proof)
}

/// TypeScript's `verifyPositiveLattice`: the denominators, the Hermite form, the basis and the inverse (A·A⁻¹ = I).
pub fn verify_lattice(ctx: &mut Ctx, f: &FqFrac, input: &Matrix<FqFraction>, n: usize, proof: &FqLattice) -> Res<()> {
    demand(
        proof.dimension == n && proof.input == *input,
        Code::DomainMismatch,
        "positive lattice expected coordinates",
    )?;
    verify_denominators(ctx, f, &entry_denominators(input), &proof.denominators)?;
    let rows = cleared(ctx, f, input, n, &proof.denominators.common)?;
    verify_module_hermite(ctx, &f.ring, &rows, n, &proof.hermite)?;
    let expected = over(
        ctx,
        f,
        proof.hermite.reduced.get(..n).unwrap_or(&[]),
        &proof.denominators.common,
    )?;
    demand(
        proof.hermite.pivots.len() == n && proof.basis.len() == n && proof.basis == expected,
        Code::VerificationFailed,
        "positive lattice complete basis",
    )?;
    let transposed = transpose(ctx, &proof.basis, n)?;
    let product = multiply(ctx, f, &transposed, &proof.inverse, n)?;
    let identity = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| if i == j { f.one() } else { f.zero() })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    demand(
        product == identity,
        Code::VerificationFailed,
        "positive lattice inverse",
    )
}

/// A vector's coordinates in the lattice basis (TypeScript's `positiveLatticeCoordinates`).
pub fn coordinates(ctx: &mut Ctx, f: &FqFrac, lattice: &FqLattice, vector: &[FqFraction]) -> Res<Vec<FqFraction>> {
    let n = lattice.dimension;
    demand(
        vector.len() == n,
        Code::InvalidInput,
        "positive lattice coordinate dimensions",
    )?;
    ctx.allocate(n as u64)?;
    let mut out = Vec::with_capacity(n);
    for row in &lattice.inverse {
        let mut acc = f.zero();
        for (a, b) in row.iter().zip(vector) {
            let t = f.mul(ctx, a, b)?;
            acc = f.add(ctx, &acc, &t)?;
        }
        out.push(acc);
    }
    Ok(out)
}

/// The lattice of a matrix's rows and the lattice of its inverse's rows (TypeScript's `PositivePreimage`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FqPreimage {
    /// The rows' lattice.
    pub rows: FqLattice,
    /// The lattice of the rows' inverse.
    pub result: FqLattice,
}

/// TypeScript's `positivePreimage`.
pub fn preimage(ctx: &mut Ctx, f: &FqFrac, matrix: &Matrix<FqFraction>, n: usize) -> Res<FqPreimage> {
    let rows = lattice(ctx, f, matrix, n)?;
    let result = lattice(ctx, f, &rows.inverse, n)?;
    Ok(FqPreimage { rows, result })
}

/// TypeScript's `verifyPositivePreimage`.
pub fn verify_preimage(
    ctx: &mut Ctx,
    f: &FqFrac,
    matrix: &Matrix<FqFraction>,
    n: usize,
    proof: &FqPreimage,
) -> Res<()> {
    verify_lattice(ctx, f, matrix, n, &proof.rows)?;
    verify_lattice(ctx, f, &proof.rows.inverse, n, &proof.result)
}

/// An elementary row operation over F_q[u]_(u).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocalOperation {
    /// Exchange two rows.
    Swap {
        /// One row.
        target: usize,
        /// The other.
        source: usize,
    },
    /// Multiply a row by a unit of the local ring.
    Scale {
        /// The row.
        target: usize,
        /// A fraction of order zero.
        factor: FqFraction,
    },
    /// Add an integral multiple of another row.
    Add {
        /// The row changed.
        target: usize,
        /// The row added.
        source: usize,
        /// A fraction of order at least zero.
        factor: FqFraction,
    },
}

/// The canonical local row Hermite form (TypeScript's `PositiveLocalModule`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalModule {
    /// The rows.
    pub input: Matrix<FqFraction>,
    /// The operations, in order.
    pub operations: Vec<LocalOperation>,
    /// The canonical form.
    pub basis: Matrix<FqFraction>,
    /// The operations applied to the identity.
    pub transformation: Matrix<FqFraction>,
    /// The inverse operations applied to the identity, last first.
    pub inverse: Matrix<FqFraction>,
}

fn identity_matrix(f: &FqFrac, n: usize) -> Matrix<FqFraction> {
    (0..n)
        .map(|i| (0..n).map(|j| if i == j { f.one() } else { f.zero() }).collect())
        .collect()
}

fn square(ctx: &mut Ctx, input: &Matrix<FqFraction>) -> Res<Matrix<FqFraction>> {
    let n = input.len();
    ctx.allocate((n * n + n) as u64)?;
    demand(
        input.iter().all(|row| row.len() == n),
        Code::InvalidInput,
        "full local module rows",
    )?;
    Ok(input.clone())
}

fn apply_local(ctx: &mut Ctx, f: &FqFrac, a: &mut Matrix<FqFraction>, op: &LocalOperation) -> Res<()> {
    let n = a.len();
    let (target, source) = match op {
        LocalOperation::Swap { target, source } | LocalOperation::Add { target, source, .. } => {
            (*target, Some(*source))
        }
        LocalOperation::Scale { target, .. } => (*target, None),
    };
    demand(target < n, Code::VerificationFailed, "local module target")?;
    if let Some(source) = source {
        demand(
            source < n && source != target,
            Code::VerificationFailed,
            "local module source",
        )?;
    }
    match op {
        LocalOperation::Swap { target, source } => a.swap(*target, *source),
        LocalOperation::Scale { target, factor } => {
            demand(
                order_at_zero(f, factor) == Some(0),
                Code::VerificationFailed,
                "local unimodular coefficient",
            )?;
            for x in a[*target].iter_mut() {
                *x = f.mul(ctx, x, factor)?;
            }
        }
        LocalOperation::Add { target, source, factor } => {
            demand(
                order_at_zero(f, factor).is_none_or(|o| o >= 0),
                Code::VerificationFailed,
                "local unimodular coefficient",
            )?;
            for j in 0..n {
                let t = f.mul(ctx, factor, &a[*source][j])?;
                a[*target][j] = f.add(ctx, &a[*target][j], &t)?;
            }
        }
    }
    Ok(())
}

fn inverted(ctx: &mut Ctx, f: &FqFrac, op: &LocalOperation) -> Res<LocalOperation> {
    Ok(match op {
        LocalOperation::Swap { .. } => op.clone(),
        LocalOperation::Scale { target, factor } => LocalOperation::Scale {
            target: *target,
            factor: f.inverse(ctx, factor)?,
        },
        LocalOperation::Add { target, source, factor } => LocalOperation::Add {
            target: *target,
            source: *source,
            factor: f.neg(ctx, factor)?,
        },
    })
}

fn monomial(ctx: &mut Ctx, f: &FqFrac, power: i64) -> Res<FqFraction> {
    let r = &f.ring;
    let p = r.monomial(ctx, r.base.one(), power.max(0) as usize)?;
    f.make(ctx, &p, &r.one())
}

/// The Taylor polynomial of a fraction with a unit denominator, modulo u^power.
fn truncated(ctx: &mut Ctx, f: &FqFrac, value: &FqFraction, power: i64) -> Res<FqFraction> {
    if power == 0 {
        return Ok(f.zero());
    }
    let r = &f.ring;
    let modulus = r.monomial(ctx, r.base.one(), power as usize)?;
    let bezout = positive_bezout(ctx, r, value.denominator(), &modulus)?;
    demand(
        bezout.gcd.degree() == 0,
        Code::VerificationFailed,
        "local Taylor unit denominator",
    )?;
    let t = r.mul(ctx, value.numerator(), &bezout.s)?;
    let rem = divide(ctx, r, &t, &modulus)?.remainder;
    f.make(ctx, &rem, &r.one())
}

/// TypeScript's `normalizePositiveLocalModule`, checked.
pub fn normalize_local(ctx: &mut Ctx, f: &FqFrac, input: &Matrix<FqFraction>) -> Res<LocalModule> {
    let mut a = square(ctx, input)?;
    let n = a.len();
    ctx.allocate((n * n) as u64)?;
    let mut u = identity_matrix(f, n);
    let mut operations = Vec::new();
    let mut perform =
        |ctx: &mut Ctx, a: &mut Matrix<FqFraction>, u: &mut Matrix<FqFraction>, op: LocalOperation| -> Res<()> {
            ctx.allocate(4)?;
            apply_local(ctx, f, a, &op)?;
            apply_local(ctx, f, u, &op)?;
            operations.push(op);
            Ok(())
        };
    for k in 0..n {
        let mut selected: Option<(usize, i64)> = None;
        for (i, row) in a.iter().enumerate().skip(k) {
            if let Some(order) = order_at_zero(f, &row[k])
                && selected.is_none_or(|(_, m)| order < m)
            {
                selected = Some((i, order));
            }
        }
        let Some((selected, minimum)) = selected.filter(|(_, m)| *m >= 0) else {
            return fail(Code::VerificationFailed, "integral independent local ideal");
        };
        if selected != k {
            perform(
                ctx,
                &mut a,
                &mut u,
                LocalOperation::Swap {
                    target: k,
                    source: selected,
                },
            )?;
        }
        let pivot = monomial(ctx, f, minimum)?;
        let factor = f.exact_divide(ctx, &pivot, &a[k][k])?;
        perform(ctx, &mut a, &mut u, LocalOperation::Scale { target: k, factor })?;
        for i in k + 1..n {
            if !f.is_zero(&a[i][k]) {
                let q = f.exact_divide(ctx, &a[i][k], &pivot)?;
                let factor = f.neg(ctx, &q)?;
                perform(
                    ctx,
                    &mut a,
                    &mut u,
                    LocalOperation::Add {
                        target: i,
                        source: k,
                        factor,
                    },
                )?;
            }
        }
    }
    for k in (0..n).rev() {
        let Some(power) = order_at_zero(f, &a[k][k]) else {
            return fail(Code::VerificationFailed, "canonical local pivot");
        };
        for i in 0..k {
            let remainder = truncated(ctx, f, &a[i][k], power)?;
            let difference = f.sub(ctx, &a[i][k], &remainder)?;
            let q = f.exact_divide(ctx, &difference, &a[k][k])?;
            let factor = f.neg(ctx, &q)?;
            if !f.is_zero(&factor) {
                perform(
                    ctx,
                    &mut a,
                    &mut u,
                    LocalOperation::Add {
                        target: i,
                        source: k,
                        factor,
                    },
                )?;
            }
        }
    }
    let mut inverse = identity_matrix(f, n);
    for op in operations.iter().rev() {
        let back = inverted(ctx, f, op)?;
        apply_local(ctx, f, &mut inverse, &back)?;
    }
    let proof = LocalModule {
        input: square(ctx, input)?,
        operations,
        basis: a,
        transformation: u,
        inverse,
    };
    verify_local(ctx, f, input, &proof)?;
    Ok(proof)
}

/// TypeScript's `verifyPositiveLocalModule`: the operations replayed both ways, then the canonical shape (pivots
/// powers of u, zeros below, polynomials of lower degree above).
pub fn verify_local(ctx: &mut Ctx, f: &FqFrac, input: &Matrix<FqFraction>, proof: &LocalModule) -> Res<()> {
    let mut a = square(ctx, input)?;
    let n = a.len();
    let mut u = identity_matrix(f, n);
    let mut inverse = identity_matrix(f, n);
    demand(
        proof.input == *input,
        Code::VerificationFailed,
        "local module exact input",
    )?;
    for op in &proof.operations {
        apply_local(ctx, f, &mut a, op)?;
        apply_local(ctx, f, &mut u, op)?;
    }
    for op in proof.operations.iter().rev() {
        let back = inverted(ctx, f, op)?;
        apply_local(ctx, f, &mut inverse, &back)?;
    }
    demand(
        a == proof.basis && u == proof.transformation && inverse == proof.inverse,
        Code::VerificationFailed,
        "complete local module bidirectional replay",
    )?;
    for k in 0..n {
        let power = order_at_zero(f, &a[k][k]);
        let canonical = match power {
            Some(p) if p >= 0 => a[k][k] == monomial(ctx, f, p)?,
            _ => false,
        };
        demand(canonical, Code::VerificationFailed, "canonical local pivot")?;
        let power = power.unwrap_or(0);
        for (i, row) in a.iter().enumerate() {
            let fine = if i > k {
                f.is_zero(&row[k])
            } else {
                i == k || (row[k].denominator().degree() == 0 && row[k].numerator().degree() < power as isize)
            };
            demand(fine, Code::VerificationFailed, "complete local pivot residue")?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
