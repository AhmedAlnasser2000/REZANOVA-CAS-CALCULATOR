// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT2 G2b): the rational Risch differential equation y′ + a·y = b over Q(x) (port of `core/rational-rde.ts`
//! with `rde-algebra.ts`, `rde-denominator.ts` and `rde-polynomial.ts`).
//!
//! The solver follows the TypeScript kernel step for step:
//! - **Clearing:** with L the lcm of the denominators, A·y′ + B·y = C where A = L, B = (L/den a)·num a and
//!   C = (L/den b)·num b, divided by gcd(A, B, C).
//! - **The denominator bound U:** for each square-free block p^s of A, the parts of p where the Hasse derivatives
//!   B, B′, B″/2, … stop vanishing set how far a pole of y can reach. The last step is the resonance branch (PORT3
//!   G2a; unreachable on PORT2's exponential path): where B's (s−1)-th Hasse derivative does not vanish, the indicial
//!   resultant res_x(p, H_{s−1}(B) − m·H_s(A)) in Q[m] has positive integer roots m, which split p and raise the
//!   power of each part to max(s − 1, m) ([`crate::integer_roots`]).
//! - **The polynomial equation:** y = P/U gives (A·U)·P′ + (B·U − A·U′)·P = C·U², again made primitive.
//! - **The degree bound n:** the larger of the forcing degree deg C − δ and the nonnegative integer root of the
//!   leading terms, where δ = max(deg A − 1, deg B); −1 when neither exists (only P = 0).
//! - **The linear system:** the coefficients of P up to degree n, solved by PORT1's Gauss–Jordan elimination. Its
//!   particular solution (free coordinates zero) and nullspace basis are unique, so y is the TypeScript kernel's.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::admission::{Qx, QxElement};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::integer_roots::{IntegerRoots, positive_integer_roots};
use crate::linear::{LinearSystem, Outcome, solve_linear_system};
use crate::poly::{Bezout, Poly, PolyRing, exact_divide, extended_gcd, gcd};
use crate::rational::Rational;
use crate::square_free::{SquareFree, square_free};
use crate::subresultant::resultant;

type QPoly = Poly<Rational>;

/// A·y′ + B·y = C over Q[x], with gcd(A, B, C) = 1 (`PrimitiveTriple`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Triple {
    /// The derivative's coefficient (nonzero).
    pub a: QPoly,
    /// y's coefficient.
    pub b: QPoly,
    /// The forcing term.
    pub c: QPoly,
}

/// The solution of y′ + a·y = b in Q(x), or its absence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rde {
    /// The cleared equation.
    pub cleared: Triple,
    /// The square-free decomposition of the cleared A.
    pub decomposition: SquareFree<Rational>,
    /// Per square-free block p^s, the valuation splits: for j < s, gcd(remaining, B's j-th Hasse derivative) with its
    /// Bezout cofactors.
    pub splits: Vec<Vec<Bezout<Rational>>>,
    /// Per square-free block, the resonance at its last step, when that step's component has positive degree.
    pub resonance: Vec<Option<Resonance>>,
    /// The universal denominator U of every rational solution.
    pub denominator: QPoly,
    /// The polynomial equation for P = U·y.
    pub polynomial: Triple,
    /// The bound on deg P; −1 when only P = 0 can solve it.
    pub bound: BigInt,
    /// The particular solution (free coordinates zero), or `None` when no rational solution exists.
    pub particular: Option<QxElement>,
    /// A basis of the homogeneous solutions.
    pub homogeneous: Vec<QxElement>,
    /// When there is no rational solution, the row combination that proves the linear system inconsistent,
    /// normalized so that its combination of the right-hand side is 1.
    pub witness: Option<Vec<Rational>>,
}

/// The resonance at a simple pole of a (`ResonanceEvidence`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resonance {
    /// gcd(p, H_s(A)) = 1: the indicial leading term is nonsingular.
    pub leading_unit: Bezout<Rational>,
    /// The indicial resultant res_x(p, H_{s−1}(B) − m·H_s(A)) in Q[m].
    pub resultant: QPoly,
    /// Its positive integer roots.
    pub integers: IntegerRoots,
    /// For each root m, gcd(remaining, H_{s−1}(B) − m·H_s(A)).
    pub splits: Vec<Bezout<Rational>>,
}

/// The universal denominator with the evidence it comes from.
pub(crate) struct Denominator {
    pub(crate) decomposition: SquareFree<Rational>,
    pub(crate) splits: Vec<Vec<Bezout<Rational>>>,
    pub(crate) resonance: Vec<Option<Resonance>>,
    pub(crate) product: QPoly,
}

/// The resonance of a component p of a block of multiplicity s (`resonance`), with ah = H_s(A) and bh = H_{s−1}(B).
fn resonance(ctx: &mut Ctx, r: &PolyRing<RationalField>, factor: &QPoly, ah: &QPoly, bh: &QPoly) -> Res<Resonance> {
    let leading_unit = extended_gcd(ctx, r, factor, ah)?;
    demand(
        leading_unit.gcd == r.one(),
        Code::VerificationFailed,
        "singular indicial leading term",
    )?;
    let indicial = indicial_resultant(ctx, r, factor, ah, bh)?;
    demand(!indicial.is_zero(), Code::VerificationFailed, "zero indicial resultant")?;
    let orders = PolyRing::new(RationalField, "m")?;
    let integers = positive_integer_roots(ctx, &orders, &indicial)?;
    let mut splits = Vec::with_capacity(integers.roots.len());
    let mut remaining = factor.clone();
    for m in &integers.roots {
        let scale = r.base.of_integer(ctx, m)?;
        let am = r.scale(ctx, ah, &scale)?;
        let target = r.sub(ctx, bh, &am)?;
        let split = extended_gcd(ctx, r, &remaining, &target)?;
        ctx.allocate(1)?;
        remaining = exact_divide(ctx, r, &remaining, &split.gcd)?;
        splits.push(split);
    }
    ctx.allocate(4)?;
    Ok(Resonance {
        leading_unit,
        resultant: indicial,
        integers,
        splits,
    })
}

/// The indicial resultant res_x(p, H_{s−1}(B) − m·H_s(A)) in Q[m] (deterministic arithmetic, no search).
pub(crate) fn indicial_resultant(
    ctx: &mut Ctx,
    r: &PolyRing<RationalField>,
    factor: &QPoly,
    ah: &QPoly,
    bh: &QPoly,
) -> Res<QPoly> {
    let orders = PolyRing::new(RationalField, "m")?;
    let nested = PolyRing::new(orders.clone(), r.variable.as_str())?;
    let mut first = Vec::with_capacity(factor.coefficients().len());
    for c in factor.coefficients() {
        first.push(orders.constant(ctx, c.clone())?);
    }
    let count = ah.coefficients().len().max(bh.coefficients().len());
    let zero = Rational::zero();
    let mut second = Vec::with_capacity(count);
    for i in 0..count {
        let b = bh.coefficient(i).cloned().unwrap_or(zero.clone());
        let a = ah.coefficient(i).cloned().unwrap_or(zero.clone());
        let minus = a.neg(ctx)?;
        second.push(orders.make(ctx, alloc::vec![b, minus])?);
    }
    let (f, g) = (nested.make(ctx, first)?, nested.make(ctx, second)?);
    resultant(ctx, &nested, &f, &g)
}

/// max(s − 1, m) as an exponent; a resource stop when it cannot be a degree.
pub(crate) fn resonance_exponent(ctx: &mut Ctx, s: usize, m: &BigInt) -> Res<u64> {
    match m.to_u64() {
        Some(n) if n < u64::MAX / 4 => Ok(n.max(s as u64 - 1)),
        _ => {
            ctx.allocate(u64::MAX)?;
            fail(Code::VerificationFailed, "RDE degree")
        }
    }
}

/// A, B, C divided by their common monic GCD (A must be nonzero).
pub(crate) fn primitive_triple(
    ctx: &mut Ctx,
    r: &PolyRing<RationalField>,
    a: &QPoly,
    b: &QPoly,
    c: &QPoly,
) -> Res<Triple> {
    demand(
        !a.is_zero(),
        Code::VerificationFailed,
        "zero differential leading coefficient",
    )?;
    let pair = gcd(ctx, r, a, b)?;
    let common = gcd(ctx, r, &pair, c)?;
    ctx.allocate(5)?;
    Ok(Triple {
        a: exact_divide(ctx, r, a, &common)?,
        b: exact_divide(ctx, r, b, &common)?,
        c: exact_divide(ctx, r, c, &common)?,
    })
}

/// The equation y′ + a·y = b with its denominators cleared (`clearRde`).
fn clear(ctx: &mut Ctx, k: &Qx, a: &QxElement, b: &QxElement) -> Res<Triple> {
    let r = &k.ring;
    let g = gcd(ctx, r, a.denominator(), b.denominator())?;
    let reduced = exact_divide(ctx, r, a.denominator(), &g)?;
    let lcm = r.mul(ctx, &reduced, b.denominator())?;
    let qa = exact_divide(ctx, r, &lcm, a.denominator())?;
    let qb = exact_divide(ctx, r, &lcm, b.denominator())?;
    let ba = r.mul(ctx, &qa, a.numerator())?;
    let cb = r.mul(ctx, &qb, b.numerator())?;
    primitive_triple(ctx, r, &lcm, &ba, &cb)
}

/// The Hasse derivatives p, p′, p″/2, …, p^(count)/count!.
pub(crate) fn hasse(ctx: &mut Ctx, r: &PolyRing<RationalField>, p: &QPoly, count: usize) -> Res<Vec<QPoly>> {
    ctx.allocate(count as u64 + 1)?;
    let mut out = Vec::with_capacity(count + 1);
    out.push(p.clone());
    for i in 1..=count {
        let d = r.derivative(ctx, &out[i - 1])?;
        let inverse = Rational::new(ctx, &BigInt::from(1u64), &BigInt::from(i as u64))?;
        out.push(r.scale(ctx, &d, &inverse)?);
    }
    Ok(out)
}

/// `product · factor^exponent` (a constant factor counts as one).
pub(crate) fn multiply_factor(
    ctx: &mut Ctx,
    r: &PolyRing<RationalField>,
    product: &QPoly,
    factor: &QPoly,
    exponent: u64,
) -> Res<QPoly> {
    if factor.degree() == 0 || exponent == 0 {
        return Ok(product.clone());
    }
    let p = r.power(ctx, factor, exponent)?;
    r.mul(ctx, product, &p)
}

/// The universal denominator of A·y′ + B·y = C (`boundDenominator`).
pub(crate) fn bound_denominator(ctx: &mut Ctx, r: &PolyRing<RationalField>, a: &QPoly, b: &QPoly) -> Res<Denominator> {
    let sf = square_free(ctx, r, a)?;
    let largest = sf.factors.last().map_or(0, |f| f.multiplicity) as usize;
    let hb = hasse(ctx, r, b, largest)?;
    // A's Hasse derivatives only when a resonance occurs, so the exponential path is metered as in PORT2.
    let mut ha: Option<Vec<QPoly>> = None;
    let mut product = r.one();
    let mut splits = Vec::with_capacity(sf.factors.len());
    let mut resonances = Vec::with_capacity(sf.factors.len());
    ctx.allocate(sf.factors.len() as u64 + 5)?;
    for block in &sf.factors {
        let s = block.multiplicity as usize;
        let mut remaining = block.factor.clone();
        let mut evidence = Vec::with_capacity(s);
        let mut found = None;
        for (j, h) in hb.iter().enumerate().take(s) {
            let split = extended_gcd(ctx, r, &remaining, h)?;
            let component = exact_divide(ctx, r, &remaining, &split.gcd)?;
            ctx.allocate(1)?;
            remaining = split.gcd.clone();
            evidence.push(split);
            if j + 1 < s {
                product = multiply_factor(ctx, r, &product, &component, j as u64)?;
            } else if component.degree() > 0 {
                if ha.is_none() {
                    ha = Some(hasse(ctx, r, a, largest)?);
                }
                let ah = &ha.as_ref().expect("computed above")[s];
                let e = resonance(ctx, r, &component, ah, &hb[s - 1])?;
                let mut rest = component;
                for (m, split) in e.integers.roots.iter().zip(&e.splits) {
                    let power = resonance_exponent(ctx, s, m)?;
                    product = multiply_factor(ctx, r, &product, &split.gcd, power)?;
                    rest = exact_divide(ctx, r, &rest, &split.gcd)?;
                }
                product = multiply_factor(ctx, r, &product, &rest, s as u64 - 1)?;
                found = Some(e);
            }
        }
        product = multiply_factor(ctx, r, &product, &remaining, s as u64 - 1)?;
        splits.push(evidence);
        resonances.push(found);
    }
    Ok(Denominator {
        decomposition: sf,
        splits,
        resonance: resonances,
        product,
    })
}

/// The equation for P = U·y: (A·U)·P′ + (B·U − A·U′)·P = C·U², made primitive (`polynomialEquation`).
fn polynomial_equation(ctx: &mut Ctx, r: &PolyRing<RationalField>, t: &Triple, u: &QPoly) -> Res<Triple> {
    let a = r.mul(ctx, &t.a, u)?;
    let bu = r.mul(ctx, &t.b, u)?;
    let du = r.derivative(ctx, u)?;
    let adu = r.mul(ctx, &t.a, &du)?;
    let b = r.sub(ctx, &bu, &adu)?;
    let uu = r.mul(ctx, u, u)?;
    let c = r.mul(ctx, &t.c, &uu)?;
    primitive_triple(ctx, r, &a, &b, &c)
}

/// The bound on deg P (`degreeBound`): −1 when only P = 0 is possible.
pub(crate) fn degree_bound(ctx: &mut Ctx, r: &PolyRing<RationalField>, p: &Triple) -> Res<BigInt> {
    let q = &r.base;
    let (fd, gd) = (p.a.degree(), p.b.degree());
    let delta = if gd == -1 { fd - 1 } else { (fd - 1).max(gd) };
    let slope = if fd - 1 == delta { r.leading(&p.a)? } else { q.zero() };
    let intercept = if gd != -1 && gd == delta {
        r.leading(&p.b)?
    } else {
        q.zero()
    };
    ctx.allocate(6)?;
    let forcing = (!p.c.is_zero() && p.c.degree() >= delta).then(|| BigInt::from((p.c.degree() - delta) as u64));
    let mut resonance = None;
    if !slope.is_zero() {
        let minus = intercept.neg(ctx)?;
        let root = minus.div(ctx, &slope)?;
        if root.is_integer() && !root.numerator().is_negative() {
            resonance = Some(root.numerator().clone());
        }
    }
    Ok(match (forcing, resonance) {
        (None, None) => BigInt::from(-1i64),
        (None, Some(n)) | (Some(n), None) => n,
        (Some(f), Some(n)) => {
            if f > n {
                f
            } else {
                n
            }
        }
    })
}

/// A·D(x^j) + B·x^j, the image of the j-th unknown coefficient.
fn column(ctx: &mut Ctx, r: &PolyRing<RationalField>, p: &Triple, j: usize) -> Res<QPoly> {
    ctx.allocate(j as u64 + 1)?;
    let monomial = r.monomial(ctx, Rational::one(), j)?;
    let d = r.derivative(ctx, &monomial)?;
    let ad = r.mul(ctx, &p.a, &d)?;
    let bm = r.mul(ctx, &p.b, &monomial)?;
    r.add(ctx, &ad, &bm)
}

/// The linear system for P's coefficients up to degree `columns − 1` (`rdeMatrix`).
pub(crate) fn rde_matrix(
    ctx: &mut Ctx,
    r: &PolyRing<RationalField>,
    p: &Triple,
    columns: usize,
) -> Res<LinearSystem<Rational>> {
    ctx.allocate(columns as u64)?;
    let mut images = Vec::with_capacity(columns);
    let mut rows = p.c.coefficients().len();
    for j in 0..columns {
        let image = column(ctx, r, p, j)?;
        rows = rows.max(image.coefficients().len());
        images.push(image);
    }
    let size = (rows as u64).saturating_mul(columns as u64 + 2);
    ctx.allocate(size.saturating_add(4))?;
    let mut matrix = Vec::with_capacity(rows);
    let mut rhs = Vec::with_capacity(rows);
    for i in 0..rows {
        ctx.tick(columns as u64 + 1)?;
        let row = images
            .iter()
            .map(|m| m.coefficient(i).cloned().unwrap_or_else(Rational::zero));
        matrix.push(row.collect());
        rhs.push(p.c.coefficient(i).cloned().unwrap_or_else(Rational::zero));
    }
    Ok(LinearSystem { columns, matrix, rhs })
}

/// The number of unknown coefficients for a degree bound (none for −1); a bound beyond any allocation stops.
pub(crate) fn columns(ctx: &mut Ctx, bound: &BigInt) -> Res<usize> {
    if bound.is_negative() {
        return Ok(0);
    }
    match bound.to_u64() {
        Some(n) if n < u64::MAX / 4 => Ok(n as usize + 1),
        _ => {
            ctx.allocate(u64::MAX)?;
            fail(Code::VerificationFailed, "RDE degree")
        }
    }
}

/// Solves y′ + a·y = b in Q(x) (`solveRationalRde`).
pub fn solve_rde(ctx: &mut Ctx, k: &Qx, a: &QxElement, b: &QxElement) -> Res<Rde> {
    ctx.producer("solve_rde")?;
    let r = &k.ring;
    let cleared = clear(ctx, k, a, b)?;
    let Denominator {
        decomposition,
        splits,
        resonance,
        product: denominator,
    } = bound_denominator(ctx, r, &cleared.a, &cleared.b)?;
    let polynomial = polynomial_equation(ctx, r, &cleared, &denominator)?;
    let bound = degree_bound(ctx, r, &polynomial)?;
    let columns = columns(ctx, &bound)?;
    let system = rde_matrix(ctx, r, &polynomial, columns)?;
    let linear = solve_linear_system(ctx, &RationalField, &system)?;
    let (particular, homogeneous, witness) = match linear.outcome {
        Outcome::Inconsistent { witness } => {
            // Normalized so that witness · rhs = 1: a certificate then has one witness, not every multiple of it.
            let q = &r.base;
            let mut sum = q.zero();
            for (w, v) in witness.iter().zip(&system.rhs) {
                let term = q.mul(ctx, w, v)?;
                sum = q.add(ctx, &sum, &term)?;
            }
            let inverse = sum.inverse(ctx)?;
            let mut scaled = Vec::with_capacity(witness.len());
            for w in &witness {
                scaled.push(q.mul(ctx, w, &inverse)?);
            }
            (None, Vec::new(), Some(scaled))
        }
        Outcome::Consistent { particular, nullspace } => {
            ctx.allocate(2 * (nullspace.len() as u64 + 1) + 3)?;
            let mut values = Vec::with_capacity(nullspace.len() + 1);
            for v in core::iter::once(particular).chain(nullspace) {
                let p = r.make(ctx, v)?;
                values.push(k.make(ctx, &p, &denominator)?);
            }
            let particular = values.remove(0);
            (Some(particular), values, None)
        }
    };
    ctx.allocate(18)?;
    Ok(Rde {
        cleared,
        decomposition,
        splits,
        resonance,
        denominator,
        polynomial,
        bound,
        particular,
        homogeneous,
        witness,
    })
}

/// Checks that `y` solves y′ + a·y = b.
pub fn check_rde_solution(ctx: &mut Ctx, k: &Qx, a: &QxElement, b: &QxElement, y: &QxElement) -> Res<()> {
    let dy = k.derivative(ctx, y)?;
    let ay = k.mul(ctx, a, y)?;
    let lhs = k.add(ctx, &dy, &ay)?;
    demand(lhs == *b, Code::VerificationFailed, "RDE differential residual")
}

#[cfg(test)]
mod tests;
