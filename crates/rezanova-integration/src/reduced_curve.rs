// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L6 (PORT4 G3): a curve reduced modulo a prime, its two chart orders and their ideals (port of
//! `core/reduced-curve.ts` and `core/reduced-ideal.ts`).
//!
//! The algebra is F_q(x)[y]/(m(y)) for a monic m of degree n over F_q(x); an element is its n coefficients in
//! 1, y, …, y^{n−1}. An order is a lattice of F_q(x)ⁿ (the finite chart, over F_q[x]) or of F_q(u)ⁿ with u = 1/x
//! (the infinity chart, its vectors read through x ↦ 1/u), with its multiplication tables, traces, Gram matrix of the
//! trace form and discriminant, all recomputed by the checker. An ideal of an order is a lattice stable under the
//! order's multiplication. Products, inverses (the preimage of the multiplication constraints) and powers follow
//! TypeScript's construction; every lattice comes from [`crate::fq_lattice`], so bases are TypeScript's.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_matrix::{Inversion, Matrix, determinant, invert, transpose};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::fq::{Fq, FqE};
use crate::fq_lattice::{
    FqFrac, FqFraction, FqLattice, FqPreimage, coordinates, lattice, preimage, reciprocal, verify_lattice,
    verify_preimage,
};
use crate::poly::{Poly, PolyRing, divide};
use crate::rational_function::FractionField;

/// An element of the curve algebra: its coefficients in 1, y, …, y^{n−1}.
pub type CurveValue = Vec<FqFraction>;

/// The algebra F_q(x)[y]/(m) of a reduced curve (TypeScript's `ReducedCurveAlgebra`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CurveAlgebra {
    /// The constant field F_q.
    pub constants: Fq,
    /// F_q(x).
    pub scalar: FqFrac,
    /// The ring F_q(x)[y].
    pub ring: PolyRing<FqFrac>,
    /// The monic relation m(y).
    pub relation: Poly<FqFraction>,
    /// n = deg m.
    pub dimension: usize,
}

impl CurveAlgebra {
    /// The algebra of a monic relation of positive degree.
    pub fn new(constants: Fq, scalar: FqFrac, ring: PolyRing<FqFrac>, relation: Poly<FqFraction>) -> Res<CurveAlgebra> {
        demand(
            scalar.ring.base == constants && ring.base == scalar,
            Code::DomainMismatch,
            "reduced curve coefficient owners",
        )?;
        let n = relation.degree();
        demand(
            n > 0 && ring.leading(&relation)? == scalar.one(),
            Code::InvalidInput,
            "reduced curve monic relation",
        )?;
        Ok(CurveAlgebra {
            constants,
            scalar,
            ring,
            relation,
            dimension: n as usize,
        })
    }

    /// The characteristic.
    pub fn characteristic(&self) -> u64 {
        self.constants.characteristic()
    }

    /// The value of a polynomial in y (reduced modulo m).
    pub fn make(&self, ctx: &mut Ctx, coefficients: Vec<FqFraction>) -> Res<CurveValue> {
        let p = self.ring.make(ctx, coefficients)?;
        let r = divide(ctx, &self.ring, &p, &self.relation)?.remainder;
        ctx.allocate(2 + self.dimension as u64)?;
        Ok((0..self.dimension)
            .map(|i| r.coefficient(i).cloned().unwrap_or_else(|| self.scalar.zero()))
            .collect())
    }

    /// A scalar as a value.
    pub fn from_scalar(&self, ctx: &mut Ctx, v: FqFraction) -> Res<CurveValue> {
        self.make(ctx, vec![v])
    }

    /// The integer n as a value.
    pub fn from_integer(&self, ctx: &mut Ctx, n: i64) -> Res<CurveValue> {
        let v = self.scalar.of_integer(ctx, &BigInt::from(n))?;
        self.from_scalar(ctx, v)
    }

    /// a + b.
    pub fn add(&self, ctx: &mut Ctx, a: &CurveValue, b: &CurveValue) -> Res<CurveValue> {
        let mut out = Vec::with_capacity(self.dimension);
        for (x, y) in a.iter().zip(b) {
            out.push(self.scalar.add(ctx, x, y)?);
        }
        self.make(ctx, out)
    }

    /// −a.
    pub fn neg(&self, ctx: &mut Ctx, a: &CurveValue) -> Res<CurveValue> {
        let mut out = Vec::with_capacity(self.dimension);
        for x in a {
            out.push(self.scalar.neg(ctx, x)?);
        }
        self.make(ctx, out)
    }

    /// a − b.
    pub fn sub(&self, ctx: &mut Ctx, a: &CurveValue, b: &CurveValue) -> Res<CurveValue> {
        let nb = self.neg(ctx, b)?;
        self.add(ctx, a, &nb)
    }

    /// a · b.
    pub fn mul(&self, ctx: &mut Ctx, a: &CurveValue, b: &CurveValue) -> Res<CurveValue> {
        let pa = self.ring.make(ctx, a.clone())?;
        let pb = self.ring.make(ctx, b.clone())?;
        let p = self.ring.mul(ctx, &pa, &pb)?;
        self.make(ctx, p.coefficients().to_vec())
    }

    /// Whether a value is zero.
    pub fn is_zero(&self, a: &CurveValue) -> bool {
        a.iter().all(|v| self.scalar.is_zero(v))
    }

    /// The trace of multiplication by a value.
    pub fn trace(&self, ctx: &mut Ctx, a: &CurveValue) -> Res<FqFraction> {
        let mut out = self.scalar.zero();
        for j in 0..self.dimension {
            let unit = self.unit(j);
            let product = self.mul(ctx, a, &unit)?;
            out = self.scalar.add(ctx, &out, &product[j])?;
        }
        Ok(out)
    }

    /// y^j.
    pub fn unit(&self, j: usize) -> CurveValue {
        (0..self.dimension)
            .map(|i| if i == j { self.scalar.one() } else { self.scalar.zero() })
            .collect()
    }

    /// The inverse of a nonzero value when the algebra is a field (TypeScript's `ReducedCurveField.inverse`, by the
    /// matrix of multiplication), checked.
    pub fn inverse(&self, ctx: &mut Ctx, a: &CurveValue) -> Res<CurveValue> {
        demand(!self.is_zero(a), Code::DivisionByZero, "reduced curve inverse")?;
        let n = self.dimension;
        let mut columns = Vec::with_capacity(n);
        for j in 0..n {
            let unit = self.unit(j);
            columns.push(self.mul(ctx, a, &unit)?);
        }
        let matrix = transpose(ctx, &columns, n)?;
        let Inversion::Inverse { inverse, .. } = invert(ctx, &self.scalar, &matrix)? else {
            return fail(Code::VerificationFailed, "verified reduced field inverse");
        };
        let value = self.make(ctx, inverse.iter().map(|row| row[0].clone()).collect())?;
        let check = self.mul(ctx, a, &value)?;
        let one = self.from_integer(ctx, 1)?;
        demand(check == one, Code::VerificationFailed, "reduced inverse identity")?;
        Ok(value)
    }
}

/// One chart's order of a reduced curve (TypeScript's `ReducedCurveOrder`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CurveOrder {
    /// The infinity chart (over F_q[u], u = 1/x) or the finite one.
    pub infinity: bool,
    /// The chart's fraction field (F_q(x) or F_q(u)).
    pub field: FqFrac,
    /// The order's lattice.
    pub lattice: FqLattice,
    /// multiplication[i][k][j]: coordinate k of basis_i · basis_j.
    pub multiplication: Vec<Matrix<Poly<FqE>>>,
    /// The traces of the basis.
    pub traces: Vec<Poly<FqE>>,
    /// The Gram matrix of the trace form.
    pub gram: Matrix<FqFraction>,
    /// Its inverse.
    pub trace_inverse: Matrix<FqFraction>,
    /// det(gram).
    pub discriminant: Poly<FqE>,
}

/// A reduced curve with both chart orders (TypeScript's `ReducedCurveView`; the field authority is the model in
/// [`crate::reduced_model`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CurveView {
    /// The algebra.
    pub algebra: CurveAlgebra,
    /// The finite chart's order.
    pub finite: CurveOrder,
    /// The infinity chart's order.
    pub infinity: CurveOrder,
    /// The genus.
    pub genus: u64,
}

impl CurveView {
    /// The order of a chart.
    pub fn order(&self, infinity: bool) -> &CurveOrder {
        if infinity { &self.infinity } else { &self.finite }
    }
}

/// A chart vector as a value of the algebra (TypeScript's `reducedOrderNative`).
pub fn native(ctx: &mut Ctx, algebra: &CurveAlgebra, infinity: bool, vector: &[FqFraction]) -> Res<CurveValue> {
    let mut out = Vec::with_capacity(vector.len());
    for v in vector {
        out.push(if infinity {
            reciprocal(ctx, &algebra.scalar, v)?
        } else {
            v.clone()
        });
    }
    algebra.make(ctx, out)
}

/// A value's coordinates in an order's basis (TypeScript's `reducedOrderCoordinates`).
pub fn order_coordinates(ctx: &mut Ctx, order: &CurveOrder, value: &CurveValue) -> Res<Vec<FqFraction>> {
    let mut vector = Vec::with_capacity(value.len());
    for v in value {
        vector.push(if order.infinity {
            reciprocal(ctx, &order.field, v)?
        } else {
            v.clone()
        });
    }
    coordinates(ctx, &order.field, &order.lattice, &vector)
}

fn polynomial(v: &FqFraction) -> Res<Poly<FqE>> {
    demand(
        v.denominator().degree() == 0,
        Code::VerificationFailed,
        "reduced order integrality",
    )?;
    Ok(v.numerator().clone())
}

struct Tables {
    multiplication: Vec<Matrix<Poly<FqE>>>,
    traces: Vec<Poly<FqE>>,
    gram: Matrix<FqFraction>,
}

fn tables(ctx: &mut Ctx, algebra: &CurveAlgebra, infinity: bool, field: &FqFrac, l: &FqLattice) -> Res<Tables> {
    let n = algebra.dimension;
    let partial = |ctx: &mut Ctx, value: &CurveValue| -> Res<Vec<FqFraction>> {
        let mut vector = Vec::with_capacity(n);
        for v in value {
            vector.push(if infinity {
                reciprocal(ctx, field, v)?
            } else {
                v.clone()
            });
        }
        coordinates(ctx, field, l, &vector)
    };
    let mut basis = Vec::with_capacity(n);
    for row in &l.basis {
        basis.push(native(ctx, algebra, infinity, row)?);
    }
    let mut multiplication = Vec::with_capacity(n);
    for a in &basis {
        let mut columns = Vec::with_capacity(n);
        for b in &basis {
            let product = algebra.mul(ctx, a, b)?;
            columns.push(partial(ctx, &product)?);
        }
        let mut matrix = Vec::with_capacity(n);
        for i in 0..n {
            let mut row = Vec::with_capacity(n);
            for column in &columns {
                row.push(polynomial(&column[i])?);
            }
            matrix.push(row);
        }
        multiplication.push(matrix);
    }
    let convert =
        |ctx: &mut Ctx, v: FqFraction| -> Res<FqFraction> { if infinity { reciprocal(ctx, field, &v) } else { Ok(v) } };
    let mut traces = Vec::with_capacity(n);
    for v in &basis {
        let t = algebra.trace(ctx, v)?;
        traces.push(polynomial(&convert(ctx, t)?)?);
    }
    let mut gram = Vec::with_capacity(n);
    for a in &basis {
        let mut row = Vec::with_capacity(n);
        for b in &basis {
            let product = algebra.mul(ctx, a, b)?;
            let t = algebra.trace(ctx, &product)?;
            row.push(convert(ctx, t)?);
        }
        gram.push(row);
    }
    Ok(Tables {
        multiplication,
        traces,
        gram,
    })
}

/// The order of a chart lattice (TypeScript's `constructReducedCurveOrder`): its tables, the Gram matrix's inverse
/// (a singular trace form rejects the reduction) and the discriminant, checked.
pub fn construct_order(
    ctx: &mut Ctx,
    algebra: &CurveAlgebra,
    infinity: bool,
    field: &FqFrac,
    l: &FqLattice,
) -> Res<CurveOrder> {
    let t = tables(ctx, algebra, infinity, field, l)?;
    let (trace_inverse, discriminant) = match invert(ctx, field, &t.gram)? {
        Inversion::Inverse { inverse, first } => {
            let det = determinant(ctx, field, algebra.dimension, &first)?;
            demand(
                det.denominator().degree() == 0,
                Code::VerificationFailed,
                "reduced order discriminant",
            )?;
            (inverse, det.numerator().clone())
        }
        Inversion::Singular { .. } => return fail(Code::Rejected, "reduced generic separability"),
    };
    let proof = CurveOrder {
        infinity,
        field: field.clone(),
        lattice: l.clone(),
        multiplication: t.multiplication,
        traces: t.traces,
        gram: t.gram,
        trace_inverse,
        discriminant,
    };
    verify_order(ctx, algebra, infinity, &l.input, &proof)?;
    Ok(proof)
}

/// TypeScript's `verifyReducedCurveOrder`: the lattice, one inside it, the tables recomputed, the Gram inverse and
/// the discriminant.
pub fn verify_order(
    ctx: &mut Ctx,
    algebra: &CurveAlgebra,
    infinity: bool,
    input: &Matrix<FqFraction>,
    proof: &CurveOrder,
) -> Res<()> {
    demand(
        proof.infinity == infinity
            && proof.field.ring.base == algebra.constants
            && (infinity || proof.field == algebra.scalar),
        Code::DomainMismatch,
        "reduced curve order chart",
    )?;
    let f = &proof.field;
    verify_lattice(ctx, f, input, algebra.dimension, &proof.lattice)?;
    let expected = tables(ctx, algebra, infinity, f, &proof.lattice)?;
    let one = algebra.from_integer(ctx, 1)?;
    let coordinates_of_one = order_coordinates(ctx, proof, &one)?;
    demand(
        coordinates_of_one.iter().all(|v| v.denominator().degree() == 0),
        Code::VerificationFailed,
        "reduced order contains one",
    )?;
    demand(
        proof.multiplication == expected.multiplication
            && proof.traces == expected.traces
            && proof.gram == expected.gram,
        Code::VerificationFailed,
        "complete reduced order tables",
    )?;
    let n = algebra.dimension;
    let product = crate::alg_matrix::multiply(ctx, f, &expected.gram, &proof.trace_inverse, n)?;
    let identity: Matrix<FqFraction> = (0..n)
        .map(|i| (0..n).map(|j| if i == j { f.one() } else { f.zero() }).collect())
        .collect();
    demand(product == identity, Code::VerificationFailed, "reduced trace inverse")?;
    let Inversion::Inverse { first, .. } = invert(ctx, f, &expected.gram)? else {
        return fail(Code::VerificationFailed, "reduced trace discriminant");
    };
    let det = determinant(ctx, f, n, &first)?;
    demand(
        det.denominator().degree() == 0 && *det.numerator() == proof.discriminant,
        Code::VerificationFailed,
        "reduced trace discriminant",
    )
}

/// a · b in an order's coordinates (TypeScript's `reducedOrderVectorProduct`).
#[allow(
    clippy::needless_range_loop,
    reason = "the sum over i and j at each k reads three index sets"
)]
pub fn vector_product(ctx: &mut Ctx, order: &CurveOrder, a: &[FqFraction], b: &[FqFraction]) -> Res<Vec<FqFraction>> {
    let f = &order.field;
    let n = order.lattice.dimension;
    demand(
        a.len() == n && b.len() == n,
        Code::InvalidInput,
        "reduced product coordinates",
    )?;
    ctx.allocate(n as u64)?;
    let one = f.ring.one();
    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        let mut acc = f.zero();
        for i in 0..n {
            if f.is_zero(&a[i]) {
                continue;
            }
            for j in 0..n {
                let m = &order.multiplication[i][k][j];
                if m.is_zero() || f.is_zero(&b[j]) {
                    continue;
                }
                let ab = f.mul(ctx, &a[i], &b[j])?;
                let mf = f.make(ctx, m, &one)?;
                let t = f.mul(ctx, &ab, &mf)?;
                acc = f.add(ctx, &acc, &t)?;
            }
        }
        out.push(acc);
    }
    Ok(out)
}

/// The j-th unit coordinate vector.
pub fn unit_vector(order: &CurveOrder, j: usize) -> Vec<FqFraction> {
    let f = &order.field;
    (0..order.lattice.dimension)
        .map(|i| if i == j { f.one() } else { f.zero() })
        .collect()
}

/// An ideal of a chart order (TypeScript's `ReducedIdeal`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CurveIdeal {
    /// The chart of its order.
    pub infinity: bool,
    /// Its lattice in the order's coordinates.
    pub lattice: FqLattice,
}

/// Whether a coordinate vector lies in an ideal (TypeScript's `reducedIdealContains`).
pub fn ideal_contains(ctx: &mut Ctx, order: &CurveOrder, ideal: &FqLattice, value: &[FqFraction]) -> Res<bool> {
    let c = coordinates(ctx, &order.field, ideal, value)?;
    Ok(c.iter().all(|v| v.denominator().degree() == 0))
}

/// The ideal of `input`'s rows given its lattice evidence, checked to be stable (TypeScript's
/// `reconstructReducedIdeal`).
pub fn reconstruct_ideal(
    ctx: &mut Ctx,
    algebra: &CurveAlgebra,
    order: &CurveOrder,
    input: &Matrix<FqFraction>,
    proof: &FqLattice,
) -> Res<CurveIdeal> {
    verify_lattice(ctx, &order.field, input, algebra.dimension, proof)?;
    for row in &proof.basis {
        for j in 0..algebra.dimension {
            let unit = unit_vector(order, j);
            let product = vector_product(ctx, order, row, &unit)?;
            demand(
                ideal_contains(ctx, order, proof, &product)?,
                Code::VerificationFailed,
                "reduced ideal complete stability",
            )?;
        }
    }
    ctx.allocate(3)?;
    Ok(CurveIdeal {
        infinity: order.infinity,
        lattice: proof.clone(),
    })
}

/// The ideal spanned by `input`'s rows (TypeScript's `constructReducedIdeal`).
pub fn construct_ideal(
    ctx: &mut Ctx,
    algebra: &CurveAlgebra,
    order: &CurveOrder,
    input: &Matrix<FqFraction>,
) -> Res<CurveIdeal> {
    let l = lattice(ctx, &order.field, input, algebra.dimension)?;
    reconstruct_ideal(ctx, algebra, order, input, &l)
}

fn unit_rows(order: &CurveOrder, n: usize) -> Matrix<FqFraction> {
    (0..n).map(|j| unit_vector(order, j)).collect()
}

/// The order itself as an ideal (TypeScript's `reducedUnitIdeal`).
pub fn unit_ideal(ctx: &mut Ctx, algebra: &CurveAlgebra, order: &CurveOrder) -> Res<CurveIdeal> {
    construct_ideal(ctx, algebra, order, &unit_rows(order, algebra.dimension))
}

/// TypeScript's `verifyReducedUnitIdeal`.
pub fn verify_unit_ideal(ctx: &mut Ctx, algebra: &CurveAlgebra, order: &CurveOrder, ideal: &CurveIdeal) -> Res<()> {
    reconstruct_ideal(
        ctx,
        algebra,
        order,
        &unit_rows(order, algebra.dimension),
        &ideal.lattice,
    )
    .map(|_| ())
}

/// Whether two ideals of the same order are equal (TypeScript's `equalReducedIdeals`).
pub fn equal_ideals(ctx: &mut Ctx, order: &CurveOrder, a: &CurveIdeal, b: &CurveIdeal) -> Res<bool> {
    demand(a.infinity == b.infinity, Code::DomainMismatch, "reduced ideal chart")?;
    for row in &a.lattice.basis {
        if !ideal_contains(ctx, order, &b.lattice, row)? {
            return Ok(false);
        }
    }
    for row in &b.lattice.basis {
        if !ideal_contains(ctx, order, &a.lattice, row)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn products(ctx: &mut Ctx, order: &CurveOrder, a: &CurveIdeal, b: &CurveIdeal) -> Res<Matrix<FqFraction>> {
    demand(
        a.infinity == b.infinity && a.infinity == order.infinity,
        Code::DomainMismatch,
        "reduced ideal product owners",
    )?;
    ctx.allocate((a.lattice.dimension * b.lattice.dimension) as u64)?;
    let mut out = Vec::new();
    for row in &a.lattice.basis {
        for other in &b.lattice.basis {
            out.push(vector_product(ctx, order, row, other)?);
        }
    }
    Ok(out)
}

/// a · b (TypeScript's `multiplyReducedIdeals`).
pub fn multiply_ideals(
    ctx: &mut Ctx,
    algebra: &CurveAlgebra,
    order: &CurveOrder,
    a: &CurveIdeal,
    b: &CurveIdeal,
) -> Res<CurveIdeal> {
    let rows = products(ctx, order, a, b)?;
    construct_ideal(ctx, algebra, order, &rows)
}

/// TypeScript's `verifyReducedIdealProduct`: the product's lattice is that of the products of the bases.
pub fn verify_product(
    ctx: &mut Ctx,
    algebra: &CurveAlgebra,
    order: &CurveOrder,
    a: &CurveIdeal,
    b: &CurveIdeal,
    result: &CurveIdeal,
) -> Res<()> {
    let rows = products(ctx, order, a, b)?;
    reconstruct_ideal(ctx, algebra, order, &rows, &result.lattice).map(|_| ())
}

fn inverse_constraints(ctx: &mut Ctx, order: &CurveOrder, ideal: &CurveIdeal) -> Res<Matrix<FqFraction>> {
    let n = ideal.lattice.dimension;
    ctx.allocate((n * n * n) as u64)?;
    let mut out = Vec::with_capacity(n * n);
    for row in &ideal.lattice.basis {
        let mut columns = Vec::with_capacity(n);
        for j in 0..n {
            let unit = unit_vector(order, j);
            columns.push(vector_product(ctx, order, row, &unit)?);
        }
        for i in 0..n {
            out.push(columns.iter().map(|c| c[i].clone()).collect());
        }
    }
    Ok(out)
}

/// The inverse ideal with its preimage evidence (TypeScript's `ReducedIdealInverse`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdealInverse {
    /// The preimage of the multiplication constraints.
    pub preimage: FqPreimage,
    /// The inverse.
    pub result: CurveIdeal,
    /// input · result, the unit ideal.
    pub product: CurveIdeal,
}

/// The inverse of an ideal (TypeScript's `invertReducedIdeal`), checked.
pub fn invert_ideal(
    ctx: &mut Ctx,
    algebra: &CurveAlgebra,
    order: &CurveOrder,
    input: &CurveIdeal,
) -> Res<IdealInverse> {
    let constraints = inverse_constraints(ctx, order, input)?;
    let pre = preimage(ctx, &order.field, &constraints, algebra.dimension)?;
    let result = reconstruct_ideal(ctx, algebra, order, &pre.result.input, &pre.result)?;
    let product = multiply_ideals(ctx, algebra, order, input, &result)?;
    let proof = IdealInverse {
        preimage: pre,
        result,
        product,
    };
    verify_inverse(ctx, algebra, order, input, &proof)?;
    Ok(proof)
}

/// TypeScript's `verifyReducedIdealInverse`: the preimage, the product, and the product the unit ideal.
pub fn verify_inverse(
    ctx: &mut Ctx,
    algebra: &CurveAlgebra,
    order: &CurveOrder,
    input: &CurveIdeal,
    proof: &IdealInverse,
) -> Res<()> {
    demand(
        proof.result.lattice == proof.preimage.result,
        Code::VerificationFailed,
        "reduced inverse mapping",
    )?;
    let constraints = inverse_constraints(ctx, order, input)?;
    verify_preimage(ctx, &order.field, &constraints, algebra.dimension, &proof.preimage)?;
    verify_product(ctx, algebra, order, input, &proof.result, &proof.product)?;
    let integral = proof
        .product
        .lattice
        .basis
        .iter()
        .all(|row| row.iter().all(|v| v.denominator().degree() == 0));
    let mut units = true;
    for j in 0..algebra.dimension {
        let unit = unit_vector(order, j);
        units &= ideal_contains(ctx, order, &proof.product.lattice, &unit)?;
    }
    demand(
        integral && units,
        Code::VerificationFailed,
        "reduced inverse complete unit product",
    )
}

/// input^exponent by square-and-multiply, through the inverse for a negative exponent (TypeScript's
/// `powerReducedIdeal`; the result is unique, so only the value is kept).
pub fn power_ideal(
    ctx: &mut Ctx,
    algebra: &CurveAlgebra,
    order: &CurveOrder,
    input: &CurveIdeal,
    exponent: &BigInt,
) -> Res<CurveIdeal> {
    let mut value = unit_ideal(ctx, algebra, order)?;
    let mut base = if exponent.is_negative() {
        invert_ideal(ctx, algebra, order, input)?.result
    } else {
        input.clone()
    };
    let bits = crate::fq_poly::exponent_bits(ctx, &exponent.abs())?;
    for (i, bit) in bits.iter().enumerate() {
        if *bit {
            value = multiply_ideals(ctx, algebra, order, &value, &base)?;
        }
        if i + 1 < bits.len() {
            base = multiply_ideals(ctx, algebra, order, &base, &base)?;
        }
    }
    Ok(value)
}

/// An ideal's basis in the algebra's coordinates (TypeScript's `reducedIdealPowerBasis`: rows times the order
/// basis).
#[allow(
    clippy::needless_range_loop,
    reason = "column j of the order basis, summed over the row's entries"
)]
pub fn ideal_basis(ctx: &mut Ctx, order: &CurveOrder, ideal: &CurveIdeal) -> Res<Matrix<FqFraction>> {
    let f = &order.field;
    let n = ideal.lattice.dimension;
    ctx.allocate((n * n) as u64)?;
    let mut out = Vec::with_capacity(n);
    for row in &ideal.lattice.basis {
        let mut converted = Vec::with_capacity(n);
        for j in 0..n {
            let mut acc = f.zero();
            for (i, x) in row.iter().enumerate() {
                let t = f.mul(ctx, x, &order.lattice.basis[i][j])?;
                acc = f.add(ctx, &acc, &t)?;
            }
            converted.push(acc);
        }
        out.push(converted);
    }
    Ok(out)
}

/// A chart's fraction field over the constants: F_q(x) for the finite chart, F_q(u) for infinity.
pub fn chart_field(constants: &Fq, variable: &str) -> Res<FqFrac> {
    Ok(FractionField::new(PolyRing::new(constants.clone(), variable)?))
}

#[cfg(test)]
pub(crate) mod fixture;
#[cfg(test)]
mod tests;
