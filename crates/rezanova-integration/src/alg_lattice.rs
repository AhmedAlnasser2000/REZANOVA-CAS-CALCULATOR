// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT4 G9): lattices over K\[x\] inside K(x)ⁿ, for any field K (port of `core/algebraic-curve-lattice.ts`).
//!
//! TypeScript keeps two copies of this algorithm: `positive-lattice` over F_q (G3) and `algebraic-curve-lattice` over a
//! curve's exact constants (G9). They differ only in the Bézout routine, the Hermite form's row unit and the failure
//! reasons, so Rust keeps one implementation and each copy is a [`Rules`] value ([`crate::fq_lattice`] for G3, the
//! curve's rules in [`crate::alg_curve`]).
//!
//! A lattice is given by rows of fractions: their common denominator (an LCM chain with TypeScript's Bézout at each
//! step), the cleared rows' Hermite form ([`crate::poly_module`], TypeScript's elimination step for step), the first n
//! reduced rows over the common denominator as the basis, and the inverse of the transposed basis
//! ([`crate::alg_matrix`], unique), which gives a vector's coordinates. A preimage {v : M·v integral} is the lattice of
//! M's rows followed by the lattice of that lattice's inverse rows; an intersection A ∩ B is the lattice of the kernel
//! rows of \[A; −B\]'s unimodular transform applied to A's basis (all zero rows of the transform span the kernel).

use alloc::vec;
use alloc::vec::Vec;

use crate::alg_matrix::{Inversion, Matrix, invert, multiply, transpose};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, Ring};
use crate::poly::{Bezout, Poly, PolyRing, exact_divide};
use crate::poly_module::{ModuleHermite, PolyMatrix, module_hermite, verify_module_hermite};
use crate::rational_function::{Fraction, FractionField};

/// A failure's code and reason.
pub type Reason = (Code, &'static str);

/// The failure reasons of one of TypeScript's lattice copies.
#[derive(Debug)]
pub struct Reasons {
    /// The chain's steps do not cover the denominators.
    pub denominator_coverage: Reason,
    /// A denominator is zero, not monic, or not the recorded one.
    pub monic_denominator: Reason,
    /// A step's LCM identities fail.
    pub lcm: Reason,
    /// The chain does not end at the recorded LCM.
    pub common: Reason,
    /// The dimension is not positive.
    pub dimensions: Reason,
    /// A row has the wrong length.
    pub row: Reason,
    /// The rows do not have full rank.
    pub rank: Reason,
    /// The basis is singular.
    pub independence: Reason,
    /// The recorded dimension differs.
    pub owner: Reason,
    /// The recorded input differs.
    pub input: Reason,
    /// The Hermite form or the basis does not have n rows.
    pub complete: Reason,
    /// The basis is not the reduced rows over the LCM.
    pub basis: Reason,
    /// The recorded inverse is not the transposed basis's inverse.
    pub inverse: Reason,
    /// A vector has the wrong length.
    pub coordinates: Reason,
    /// Two lattices of an intersection differ in dimension.
    pub chart: Reason,
}

/// What one of TypeScript's lattice copies chooses.
pub trait Rules<F: Field> {
    /// Its failure reasons.
    fn reasons(&self) -> &'static Reasons;
    /// Its Bézout routine.
    fn bezout(&self, ctx: &mut Ctx, r: &PolyRing<F>, a: &Poly<F::E>, b: &Poly<F::E>) -> Res<Bezout<F::E>>;
    /// Its Bézout check.
    fn verify_bezout(
        &self,
        ctx: &mut Ctx,
        r: &PolyRing<F>,
        a: &Poly<F::E>,
        b: &Poly<F::E>,
        proof: &Bezout<F::E>,
    ) -> Res<()>;
    /// The Hermite form's row unit for a row over `r` (`None`: the leading coefficient's inverse, TypeScript's
    /// default).
    fn row_unit(&self, ctx: &mut Ctx, r: &PolyRing<F>, row: &[Poly<F::E>]) -> Res<Option<F::E>>;
}

fn check(condition: bool, reason: Reason) -> Res<()> {
    demand(condition, reason.0, reason.1)
}

fn order_of_poly<F: Field>(f: &F, p: &Poly<F::E>) -> i64 {
    p.coefficients().iter().position(|c| !f.is_zero(c)).unwrap_or(0) as i64
}

/// The order at x = 0 of a fraction, `None` for zero (TypeScript's `curveScalarOrderAtZero`; the infinity chart is
/// localized at u = 0).
pub fn order_at_zero<F: Field>(f: &FractionField<F>, value: &Fraction<F::E>) -> Option<i64> {
    if value.numerator().is_zero() {
        return None;
    }
    let base = &f.ring.base;
    Some(order_of_poly(base, value.numerator()) - order_of_poly(base, value.denominator()))
}

/// a(1/x) in `target` (TypeScript's `reciprocalCurveScalar`: both polynomials reversed, the lower one shifted).
pub fn reciprocal<F: Field>(ctx: &mut Ctx, target: &FractionField<F>, a: &Fraction<F::E>) -> Res<Fraction<F::E>> {
    let r = &target.ring;
    let n = a.numerator().degree();
    let d = a.denominator().degree();
    if n < 0 {
        return Ok(target.zero());
    }
    ctx.allocate((n + d + 2) as u64)?;
    let reverse = |ctx: &mut Ctx, p: &Poly<F::E>, shift: usize| -> Res<Poly<F::E>> {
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
pub struct DenominatorStep<E> {
    /// TypeScript's Bézout of the running LCM and the next denominator.
    pub gcd: Bezout<E>,
    /// The running LCM over the GCD.
    pub left: Poly<E>,
    /// The denominator over the GCD.
    pub right: Poly<E>,
    /// The next LCM.
    pub next: Poly<E>,
}

/// The common denominator of a list of monic denominators (TypeScript's `CurveDenominators`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Denominators<E> {
    /// The denominators.
    pub input: Vec<Poly<E>>,
    /// One step per denominator.
    pub steps: Vec<DenominatorStep<E>>,
    /// Their LCM.
    pub common: Poly<E>,
}

/// The LCM chain of monic denominators (TypeScript's `curveDenominators`), checked.
pub fn denominators<F: Field, R: Rules<F> + ?Sized>(
    ctx: &mut Ctx,
    rules: &R,
    r: &PolyRing<F>,
    input: &[Poly<F::E>],
) -> Res<Denominators<F::E>> {
    ctx.allocate(input.len() as u64 * 2)?;
    let mut common = r.one();
    let mut steps = Vec::with_capacity(input.len());
    for p in input {
        let gcd = rules.bezout(ctx, r, &common, p)?;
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
    verify_denominators(ctx, rules, r, input, &proof)?;
    Ok(proof)
}

/// TypeScript's `verifyCurveDenominators`.
pub fn verify_denominators<F: Field, R: Rules<F> + ?Sized>(
    ctx: &mut Ctx,
    rules: &R,
    r: &PolyRing<F>,
    input: &[Poly<F::E>],
    proof: &Denominators<F::E>,
) -> Res<()> {
    let why = rules.reasons();
    check(
        proof.input.len() == input.len() && proof.steps.len() == input.len(),
        why.denominator_coverage,
    )?;
    let mut common = r.one();
    for ((p, s), given) in input.iter().zip(&proof.steps).zip(&proof.input) {
        check(
            !p.is_zero() && r.leading(p)? == r.base.one() && p == given,
            why.monic_denominator,
        )?;
        rules.verify_bezout(ctx, r, &common, p, &s.gcd)?;
        let a = r.mul(ctx, &s.gcd.gcd, &s.left)?;
        let b = r.mul(ctx, &s.gcd.gcd, &s.right)?;
        let c = r.mul(ctx, &s.left, p)?;
        check(a == common && b == *p && c == s.next, why.lcm)?;
        common = s.next.clone();
    }
    check(common == proof.common, why.common)
}

/// A full-rank lattice of K(x)ⁿ (TypeScript's `CurveLattice`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lattice<E> {
    /// n.
    pub dimension: usize,
    /// The generating rows.
    pub input: Matrix<Fraction<E>>,
    /// Their common denominator.
    pub denominators: Denominators<E>,
    /// The Hermite form of the cleared rows.
    pub hermite: ModuleHermite<E>,
    /// The basis: the first n reduced rows over the common denominator.
    pub basis: Matrix<Fraction<E>>,
    /// The inverse of the transposed basis.
    pub inverse: Matrix<Fraction<E>>,
}

impl<E: Clone> Lattice<E> {
    /// A lattice known by its basis and the inverse of the transposed basis alone (a proof's chart order, PORT4
    /// G15a): the rows are the basis, with no generating evidence; the caller checks the inverse.
    pub fn from_basis(basis: Matrix<Fraction<E>>, inverse: Matrix<Fraction<E>>, one: Poly<E>) -> Lattice<E> {
        let dimension = basis.len();
        Lattice {
            dimension,
            input: basis.clone(),
            denominators: Denominators {
                input: Vec::new(),
                steps: Vec::new(),
                common: one,
            },
            hermite: ModuleHermite {
                input: Vec::new(),
                columns: dimension,
                operations: Vec::new(),
                reduced: Vec::new(),
                transformation: Vec::new(),
                pivots: Vec::new(),
            },
            basis,
            inverse,
        }
    }
}

fn entry_denominators<E: Clone>(input: &Matrix<Fraction<E>>) -> Vec<Poly<E>> {
    input
        .iter()
        .flat_map(|row| row.iter().map(|v| v.denominator().clone()))
        .collect()
}

/// The rows over the common denominator d, as polynomials (TypeScript's `latticeInput`).
fn cleared<F: Field>(
    ctx: &mut Ctx,
    why: &Reasons,
    f: &FractionField<F>,
    rows: &Matrix<Fraction<F::E>>,
    n: usize,
    d: &Poly<F::E>,
) -> Res<PolyMatrix<F::E>> {
    check(n > 0 && rows.len().checked_mul(n).is_some(), why.dimensions)?;
    ctx.allocate((rows.len() * n) as u64)?;
    let r = &f.ring;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        check(row.len() == n, why.row)?;
        let mut cleared = Vec::with_capacity(n);
        for v in row {
            let q = exact_divide(ctx, r, d, v.denominator())?;
            cleared.push(r.mul(ctx, v.numerator(), &q)?);
        }
        out.push(cleared);
    }
    Ok(out)
}

fn over<F: Field>(
    ctx: &mut Ctx,
    f: &FractionField<F>,
    rows: &[Vec<Poly<F::E>>],
    d: &Poly<F::E>,
) -> Res<Matrix<Fraction<F::E>>> {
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

fn hermite<F: Field, R: Rules<F> + ?Sized>(
    ctx: &mut Ctx,
    rules: &R,
    r: &PolyRing<F>,
    rows: &PolyMatrix<F::E>,
    n: usize,
) -> Res<ModuleHermite<F::E>> {
    let mut unit = |ctx: &mut Ctx, row: &[Poly<F::E>]| rules.row_unit(ctx, r, row);
    module_hermite(ctx, r, rows, n, Some(&mut unit))
}

/// The lattice spanned by `input`'s rows (TypeScript's `constructCurveLattice`), checked.
pub fn lattice<F: Field, R: Rules<F> + ?Sized>(
    ctx: &mut Ctx,
    rules: &R,
    f: &FractionField<F>,
    input: &Matrix<Fraction<F::E>>,
    n: usize,
) -> Res<Lattice<F::E>> {
    let why = rules.reasons();
    let denominators = denominators(ctx, rules, &f.ring, &entry_denominators(input))?;
    let rows = cleared(ctx, why, f, input, n, &denominators.common)?;
    let hermite = hermite(ctx, rules, &f.ring, &rows, n)?;
    check(hermite.pivots.len() == n, why.rank)?;
    let basis = over(ctx, f, &hermite.reduced[..n], &denominators.common)?;
    let transposed = transpose(ctx, &basis, n)?;
    let Inversion::Inverse { inverse, .. } = invert(ctx, f, &transposed)? else {
        return fail(why.independence.0, why.independence.1);
    };
    let proof = Lattice {
        dimension: n,
        input: input.clone(),
        denominators,
        hermite,
        basis,
        inverse,
    };
    verify_lattice(ctx, rules, f, input, n, &proof)?;
    Ok(proof)
}

/// TypeScript's `verifyCurveLattice`: the denominators, the Hermite form, the basis and the inverse (A·A⁻¹ = I).
pub fn verify_lattice<F: Field, R: Rules<F> + ?Sized>(
    ctx: &mut Ctx,
    rules: &R,
    f: &FractionField<F>,
    input: &Matrix<Fraction<F::E>>,
    n: usize,
    proof: &Lattice<F::E>,
) -> Res<()> {
    let why = rules.reasons();
    check(proof.dimension == n, why.owner)?;
    check(proof.input == *input, why.input)?;
    verify_denominators(ctx, rules, &f.ring, &entry_denominators(input), &proof.denominators)?;
    let rows = cleared(ctx, why, f, input, n, &proof.denominators.common)?;
    verify_module_hermite(ctx, &f.ring, &rows, n, &proof.hermite)?;
    check(proof.hermite.pivots.len() == n && proof.basis.len() == n, why.complete)?;
    let expected = over(ctx, f, &proof.hermite.reduced[..n], &proof.denominators.common)?;
    check(proof.basis == expected, why.basis)?;
    let transposed = transpose(ctx, &proof.basis, n)?;
    check_inverse(ctx, f, &transposed, &proof.inverse, why.inverse)
}

/// A vector's coordinates in the lattice basis (TypeScript's `curveLatticeCoordinates`).
pub fn coordinates<F: Field, R: Rules<F> + ?Sized>(
    ctx: &mut Ctx,
    rules: &R,
    f: &FractionField<F>,
    lattice: &Lattice<F::E>,
    vector: &[Fraction<F::E>],
) -> Res<Vec<Fraction<F::E>>> {
    let n = lattice.dimension;
    check(vector.len() == n, rules.reasons().coordinates)?;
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

/// The lattice of a matrix's rows and the lattice of its inverse's rows (TypeScript's `CurveLatticePreimage`): the
/// second is {v : M·v ∈ K\[x\]ʳ}.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preimage<E> {
    /// The rows' lattice.
    pub rows: Lattice<E>,
    /// The lattice of the rows' inverse.
    pub result: Lattice<E>,
}

/// TypeScript's `preimageCurveLattice`.
pub fn preimage<F: Field, R: Rules<F> + ?Sized>(
    ctx: &mut Ctx,
    rules: &R,
    f: &FractionField<F>,
    matrix: &Matrix<Fraction<F::E>>,
    n: usize,
) -> Res<Preimage<F::E>> {
    let rows = lattice(ctx, rules, f, matrix, n)?;
    let result = lattice(ctx, rules, f, &rows.inverse, n)?;
    Ok(Preimage { rows, result })
}

/// TypeScript's `verifyCurveLatticePreimage`.
pub fn verify_preimage<F: Field, R: Rules<F> + ?Sized>(
    ctx: &mut Ctx,
    rules: &R,
    f: &FractionField<F>,
    matrix: &Matrix<Fraction<F::E>>,
    n: usize,
    proof: &Preimage<F::E>,
) -> Res<()> {
    verify_lattice(ctx, rules, f, matrix, n, &proof.rows)?;
    verify_lattice(ctx, rules, f, &proof.rows.inverse, n, &proof.result)
}

/// A ∩ B (TypeScript's `CurveLatticeIntersection`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Intersection<E> {
    /// The LCM of both bases' denominators.
    pub denominators: Denominators<E>,
    /// The Hermite form of \[A; −B\] over that LCM, with its unimodular transform.
    pub kernel: ModuleHermite<E>,
    /// The lattice of the kernel rows applied to A.
    pub result: Lattice<E>,
}

fn basis_denominators<E: Clone>(a: &Lattice<E>, b: &Lattice<E>) -> Vec<Poly<E>> {
    a.basis
        .iter()
        .chain(&b.basis)
        .flat_map(|row| row.iter().map(|v| v.denominator().clone()))
        .collect()
}

fn stacked<F: Field>(
    ctx: &mut Ctx,
    why: &Reasons,
    f: &FractionField<F>,
    a: &Lattice<F::E>,
    b: &Lattice<F::E>,
    d: &Poly<F::E>,
) -> Res<PolyMatrix<F::E>> {
    check(a.dimension == b.dimension, why.chart)?;
    let mut rows = a.basis.clone();
    for row in &b.basis {
        let mut negated = Vec::with_capacity(row.len());
        for v in row {
            negated.push(f.neg(ctx, v)?);
        }
        rows.push(negated);
    }
    cleared(ctx, why, f, &rows, a.dimension, d)
}

fn kernel_generators<F: Field>(
    ctx: &mut Ctx,
    f: &FractionField<F>,
    a: &Lattice<F::E>,
    kernel: &ModuleHermite<F::E>,
) -> Res<Matrix<Fraction<F::E>>> {
    let n = a.dimension;
    let rows = kernel.transformation.get(kernel.pivots.len()..).unwrap_or(&[]);
    ctx.allocate((rows.len() * n) as u64)?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let mut generator = alloc::vec![f.zero(); n];
        for (p, basis_row) in row.iter().take(n).zip(&a.basis) {
            let factor = f.from_poly(p.clone());
            for (acc, b) in generator.iter_mut().zip(basis_row) {
                let t = f.mul(ctx, &factor, b)?;
                *acc = f.add(ctx, acc, &t)?;
            }
        }
        out.push(generator);
    }
    Ok(out)
}

/// A ∩ B (TypeScript's `intersectCurveLattices`), checked.
pub fn intersect<F: Field, R: Rules<F> + ?Sized>(
    ctx: &mut Ctx,
    rules: &R,
    f: &FractionField<F>,
    a: &Lattice<F::E>,
    b: &Lattice<F::E>,
) -> Res<Intersection<F::E>> {
    let denominators = denominators(ctx, rules, &f.ring, &basis_denominators(a, b))?;
    let rows = stacked(ctx, rules.reasons(), f, a, b, &denominators.common)?;
    let kernel = hermite(ctx, rules, &f.ring, &rows, a.dimension)?;
    let generators = kernel_generators(ctx, f, a, &kernel)?;
    let result = lattice(ctx, rules, f, &generators, a.dimension)?;
    Ok(Intersection {
        denominators,
        kernel,
        result,
    })
}

/// TypeScript's `verifyCurveLatticeIntersection`: all zero rows of the unimodular transform span the kernel of
/// \[A; −B\], and their first blocks map onto exactly A ∩ B.
pub fn verify_intersection<F: Field, R: Rules<F> + ?Sized>(
    ctx: &mut Ctx,
    rules: &R,
    f: &FractionField<F>,
    a: &Lattice<F::E>,
    b: &Lattice<F::E>,
    proof: &Intersection<F::E>,
) -> Res<()> {
    verify_denominators(ctx, rules, &f.ring, &basis_denominators(a, b), &proof.denominators)?;
    let rows = stacked(ctx, rules.reasons(), f, a, b, &proof.denominators.common)?;
    verify_module_hermite(ctx, &f.ring, &rows, a.dimension, &proof.kernel)?;
    let generators = kernel_generators(ctx, f, a, &proof.kernel)?;
    verify_lattice(ctx, rules, f, &generators, a.dimension, &proof.result)
}

/// The identity check A·A⁻¹ = I (inverses are compared by value, so this is Rust's own check).
pub fn check_inverse<F: Field>(
    ctx: &mut Ctx,
    f: &FractionField<F>,
    transposed: &Matrix<Fraction<F::E>>,
    inverse: &Matrix<Fraction<F::E>>,
    reason: Reason,
) -> Res<()> {
    let n = transposed.len();
    check(inverse.len() == n, reason)?;
    let product = multiply(ctx, f, transposed, inverse, n)?;
    for (i, row) in product.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            let expected = if i == j { f.one() } else { f.zero() };
            check(*v == expected, reason)?;
        }
    }
    Ok(())
}
