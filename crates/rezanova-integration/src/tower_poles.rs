// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT3 G3b1): exact valuations at a prime of a tower level, the integer resonance of a simple normal pole, and
//! the rational constant of an element (ports of `core/recursive-rde-poles.ts`, `core/recursive-integer-roots.ts`
//! and `core/recursive-constant-extraction.ts`).
//!
//! The field of height h ≥ 2 is seen one level at a time: fractions of polynomials in t over the field of height
//! h − 1 ([`crate::tower_field`]). A valuation divides by the prime until a remainder appears. At a simple pole of a
//! with a normal prime p (gcd(p, Dp) = 1), the residue r = (a's numerator unit)·(its denominator unit)⁻¹ mod p and
//! Dp mod p give the indicial polynomial r − n·(Dp mod p) in n, whose integer roots are its zeros when every
//! coefficient of the tower's monomials vanishes: the monomial coefficients form polynomials in n over Q, and the
//! roots are those of their GCD (signed, by PORT3 G2a's positive roots of p(n) and of p(−n)). The constant of an
//! element is the constant term of its polynomial part, taken level by level down to Q; no point is evaluated.
//!
//! Since PORT3 G5a each result keeps TypeScript's evidence (every division, Bezout identity, derivative and root
//! certificate), and a verifier per result checks it without dividing, factoring, differentiating or searching for
//! roots again: the integer roots' certificates are PORT3 G2a's, and the coefficient comparison is Rust's own clearing
//! (owner decision, 2026-12-08).

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::coefficients::{Descended, TowerSystem, descend_evidence, verify_descent};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::integer_roots::{IntegerRoots, positive_integer_roots, verify_integer_roots};
use crate::poly::{Bezout, Division, Poly, PolyRing, divide, extended_gcd, verify_division};
use crate::quotient::verify_bezout;
use crate::rational::Rational;
use crate::tower::{Element, Tower};
use crate::tower_derivative::{Derivative, differentiate, verify_derivative};
use crate::tower_field::{TowerField, fraction, level_ring, polynomial, scalar, value};

/// The order of a polynomial at a prime and the unit left after dividing it out (`PolynomialValuation`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Valuation {
    /// The order; `None` for zero.
    pub order: Option<u64>,
    /// The polynomial divided by prime^order.
    pub unit: Poly<Element>,
    /// Every division by the prime, the last one not exact (none for zero).
    pub divisions: Vec<Division<Element>>,
}

/// The valuation of a fraction: of its numerator and denominator (`FractionValuation`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FractionValuation {
    /// The numerator's valuation.
    pub numerator: Valuation,
    /// The denominator's valuation.
    pub denominator: Valuation,
    /// The order: numerator's minus denominator's; `None` for zero.
    pub order: Option<i64>,
}

/// The positive roots of p(n) and of p(−n), with their certificates, and whether 0 is a root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedRoots {
    /// The positive roots of p(n).
    pub positive: IntegerRoots,
    /// The positive roots of p(−n).
    pub negative: IntegerRoots,
    /// Whether p(0) = 0.
    pub zero: bool,
}

/// The integer roots of a polynomial in n over a tower field (`RecursiveIntegerRootEvidence`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TowerRoots {
    /// The comparison of the tower's monomial coefficients: one polynomial in n over Q per monomial.
    pub comparison: Descended,
    /// The running GCD's Bezout identities, one per row.
    pub gcds: Vec<Bezout<Rational>>,
    /// The GCD over Q of the monomial coefficients (monic; zero when the polynomial is zero).
    pub polynomial: Poly<Rational>,
    /// The roots, ascending; `None` when every integer is a root.
    pub roots: Option<Vec<BigInt>>,
    /// The signed roots' certificates, unless every integer is a root.
    pub signed: Option<SignedRoots>,
}

/// The integer resonance of a simple normal pole (`NormalPoleResonance`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoleResonance {
    /// The coefficient's valuation (order −1).
    pub valuation: FractionValuation,
    /// D(p).
    pub derivative: Derivative,
    /// gcd(p, Dp) = 1: p is normal.
    pub normal: Bezout<Element>,
    /// gcd(the denominator's unit, p) = 1, its cofactor the unit's inverse mod p.
    pub inverse: Bezout<Element>,
    /// (the numerator's unit · that inverse) mod p: the residue r.
    pub residue: Division<Element>,
    /// Dp mod p.
    pub derivative_remainder: Division<Element>,
    /// The indicial polynomial r − n·(Dp mod p), over the field of height h.
    pub indicial: Vec<Element>,
    /// Its integer roots.
    pub roots: TowerRoots,
    /// The positive root, at most one.
    pub positive: Option<BigInt>,
}

/// The rational constant of an element, level by level (`RecursiveConstantExtraction`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstantExtraction {
    /// Each level's division of the numerator by the denominator, top level first.
    pub divisions: Vec<Division<Element>>,
    /// The constant.
    pub constant: Rational,
}

/// The valuation of a polynomial at a prime of positive degree (`polynomialValuation`).
pub fn polynomial_valuation(
    ctx: &mut Ctx,
    r: &PolyRing<TowerField<'_>>,
    input: &Poly<Element>,
    prime: &Poly<Element>,
) -> Res<Valuation> {
    demand(
        prime.degree() > 0,
        Code::InvalidInput,
        "positive-degree valuation prime",
    )?;
    if input.is_zero() {
        return Ok(Valuation {
            order: None,
            unit: input.clone(),
            divisions: Vec::new(),
        });
    }
    let (mut unit, mut order, mut divisions) = (input.clone(), 0u64, Vec::new());
    loop {
        ctx.tick(1)?;
        let division = divide(ctx, r, &unit, prime)?;
        ctx.allocate(1)?;
        divisions.push(division.clone());
        if !division.remainder.is_zero() {
            break;
        }
        demand(
            division.quotient.degree() < unit.degree(),
            Code::VerificationFailed,
            "valuation decreasing degree",
        )?;
        unit = division.quotient;
        order += 1;
    }
    Ok(Valuation {
        order: Some(order),
        unit,
        divisions,
    })
}

/// Checks a polynomial's valuation by its divisions (`verifyPolynomialValuation`).
pub fn verify_polynomial_valuation(
    ctx: &mut Ctx,
    r: &PolyRing<TowerField<'_>>,
    input: &Poly<Element>,
    prime: &Poly<Element>,
    e: &Valuation,
) -> Res<()> {
    demand(prime.degree() > 0, Code::VerificationFailed, "valuation expected input")?;
    if input.is_zero() {
        return demand(
            e.order.is_none() && e.divisions.is_empty() && e.unit.is_zero(),
            Code::VerificationFailed,
            "zero valuation",
        );
    }
    demand(
        e.order.is_some_and(|o| o as usize + 1 == e.divisions.len()),
        Code::VerificationFailed,
        "valuation complete division coverage",
    )?;
    let mut unit = input.clone();
    for (i, d) in e.divisions.iter().enumerate() {
        ctx.tick(1)?;
        verify_division(ctx, r, &unit, prime, d)?;
        if i + 1 == e.divisions.len() {
            demand(
                !d.remainder.is_zero(),
                Code::VerificationFailed,
                "valuation nondivisible terminal unit",
            )?;
        } else {
            demand(
                d.remainder.is_zero() && d.quotient.degree() < unit.degree(),
                Code::VerificationFailed,
                "valuation exact decreasing step",
            )?;
            unit = d.quotient.clone();
        }
    }
    demand(e.unit == unit, Code::VerificationFailed, "valuation unit mapping")
}

/// The order of a fraction from its parts' orders.
fn fraction_order(numerator: Option<u64>, denominator: u64) -> Option<i64> {
    // Orders are bounded by degrees, which the degree budget keeps far below 2^63.
    numerator.map(|nv| nv as i64 - denominator as i64)
}

/// The valuation of an element of height h at a prime over height h − 1 (`fractionValuation`).
pub fn fraction_valuation(
    ctx: &mut Ctx,
    r: &PolyRing<TowerField<'_>>,
    h: usize,
    a: &Element,
    prime: &Poly<Element>,
) -> Res<FractionValuation> {
    let (n, d) = fraction(ctx, r, h, a)?;
    let numerator = polynomial_valuation(ctx, r, &n, prime)?;
    let denominator = polynomial_valuation(ctx, r, &d, prime)?;
    let Some(dv) = denominator.order else {
        return fail(Code::VerificationFailed, "nonzero denominator valuation");
    };
    let order = fraction_order(numerator.order, dv);
    Ok(FractionValuation {
        numerator,
        denominator,
        order,
    })
}

/// Checks a fraction's valuation (`verifyFractionValuation`).
pub fn verify_fraction_valuation(
    ctx: &mut Ctx,
    r: &PolyRing<TowerField<'_>>,
    h: usize,
    a: &Element,
    prime: &Poly<Element>,
    e: &FractionValuation,
) -> Res<()> {
    let (n, d) = fraction(ctx, r, h, a)?;
    verify_polynomial_valuation(ctx, r, &n, prime, &e.numerator)?;
    verify_polynomial_valuation(ctx, r, &d, prime, &e.denominator)?;
    let Some(dv) = e.denominator.order else {
        return fail(Code::VerificationFailed, "fraction valuation mapping");
    };
    demand(
        e.order == fraction_order(e.numerator.order, dv),
        Code::VerificationFailed,
        "fraction valuation mapping",
    )
}

/// p(−n).
fn reflected(ctx: &mut Ctx, r: &PolyRing<RationalField>, p: &Poly<Rational>) -> Res<Poly<Rational>> {
    let mut cs = Vec::with_capacity(p.coefficients().len());
    for (i, c) in p.coefficients().iter().enumerate() {
        cs.push(if i % 2 == 1 { c.neg(ctx)? } else { c.clone() });
    }
    r.make(ctx, cs)
}

/// The single-row system whose descent compares the monomial coefficients of Σ c_i n^i.
fn comparison_input(tower: &Tower, h: usize, input: &[Element]) -> TowerSystem {
    TowerSystem {
        columns: input.len(),
        matrix: vec![input.to_vec()],
        rhs: vec![tower.zero(h)],
    }
}

/// The signed roots −(roots of p(−n)) descending, 0, then the roots of p(n).
fn signed_roots(ctx: &mut Ctx, signed: &SignedRoots) -> Res<Vec<BigInt>> {
    ctx.allocate((signed.positive.roots.len() + signed.negative.roots.len() + 1) as u64)?;
    let mut roots: Vec<BigInt> = signed.negative.roots.iter().rev().map(|n| -n).collect();
    if signed.zero {
        roots.push(BigInt::ZERO);
    }
    roots.extend(signed.positive.roots.iter().cloned());
    Ok(roots)
}

/// The integer roots of Σ c_i n^i with the c_i in the field of height h (`integerRootsRecursive`).
pub fn tower_integer_roots(ctx: &mut Ctx, tower: &Tower, h: usize, input: &[Element]) -> Res<TowerRoots> {
    ctx.producer("tower_integer_roots")?;
    let comparison = descend_evidence(ctx, tower, h, &comparison_input(tower, h, input))?;
    let qr = PolyRing::new(RationalField, "n")?;
    let mut polynomial = qr.zero();
    let mut gcds = Vec::with_capacity(comparison.system.matrix.len());
    for row in &comparison.system.matrix {
        let p = qr.make(ctx, row.clone())?;
        let gcd = extended_gcd(ctx, &qr, &polynomial, &p)?;
        polynomial = gcd.gcd.clone();
        gcds.push(gcd);
    }
    if polynomial.is_zero() {
        demand(
            input.iter().all(|c| tower.is_zero(c)),
            Code::VerificationFailed,
            "zero indicial polynomial",
        )?;
        return Ok(TowerRoots {
            comparison,
            gcds,
            polynomial,
            roots: None,
            signed: None,
        });
    }
    let positive = positive_integer_roots(ctx, &qr, &polynomial)?;
    let mirror = reflected(ctx, &qr, &polynomial)?;
    let negative = positive_integer_roots(ctx, &qr, &mirror)?;
    let zero = polynomial.coefficient(0).is_none_or(Rational::is_zero);
    let signed = SignedRoots {
        positive,
        negative,
        zero,
    };
    let roots = signed_roots(ctx, &signed)?;
    Ok(TowerRoots {
        comparison,
        gcds,
        polynomial,
        roots: Some(roots),
        signed: Some(signed),
    })
}

/// Checks integer roots by their comparison, Bezout identities and root certificates (`verifyRecursiveIntegerRoots`).
pub fn verify_tower_roots(ctx: &mut Ctx, tower: &Tower, h: usize, input: &[Element], e: &TowerRoots) -> Res<()> {
    verify_descent(ctx, tower, h, &comparison_input(tower, h, input), &e.comparison)?;
    demand(
        e.gcds.len() == e.comparison.system.matrix.len(),
        Code::VerificationFailed,
        "integer roots coefficient GCD coverage",
    )?;
    let qr = PolyRing::new(RationalField, "n")?;
    let mut previous = qr.zero();
    for (row, gcd) in e.comparison.system.matrix.iter().zip(&e.gcds) {
        let p = qr.make(ctx, row.clone())?;
        verify_bezout(ctx, &qr, &previous, &p, gcd)?;
        previous = gcd.gcd.clone();
    }
    demand(
        e.polynomial == previous,
        Code::VerificationFailed,
        "integer roots rational polynomial",
    )?;
    let Some(signed) = &e.signed else {
        return demand(
            previous.is_zero() && e.roots.is_none() && input.iter().all(|c| tower.is_zero(c)),
            Code::VerificationFailed,
            "zero indicial polynomial",
        );
    };
    demand(
        !previous.is_zero(),
        Code::VerificationFailed,
        "integer roots finite auxiliary",
    )?;
    verify_integer_roots(ctx, &qr, &previous, &signed.positive)?;
    let mirror = reflected(ctx, &qr, &previous)?;
    verify_integer_roots(ctx, &qr, &mirror, &signed.negative)?;
    demand(
        signed.zero == previous.coefficient(0).is_none_or(Rational::is_zero),
        Code::VerificationFailed,
        "zero integer resonance",
    )?;
    let roots = signed_roots(ctx, signed)?;
    demand(
        e.roots.as_ref() == Some(&roots),
        Code::VerificationFailed,
        "integer roots complete signed coverage",
    )
}

/// The indicial polynomial r − n·(Dp mod p) from the two remainders.
fn indicial(
    ctx: &mut Ctx,
    r: &PolyRing<TowerField<'_>>,
    h: usize,
    residue: &Poly<Element>,
    derivative: &Poly<Element>,
) -> Res<Vec<Element>> {
    let rv = value(ctx, r, h, residue)?;
    let dv = value(ctx, r, h, derivative)?;
    Ok(vec![rv, r.base.tower.neg(ctx, h, &dv)?])
}

/// The unique positive root (`positiveRoot`).
fn positive_root(roots: &TowerRoots) -> Res<Option<BigInt>> {
    let Some(all) = &roots.roots else {
        return fail(Code::VerificationFailed, "nonzero normal indicial polynomial");
    };
    let positive: Vec<&BigInt> = all.iter().filter(|n| n.is_positive()).collect();
    demand(
        positive.len() <= 1,
        Code::VerificationFailed,
        "unique integer normal residue",
    )?;
    Ok(positive.first().map(|n| (*n).clone()))
}

/// The integer resonance of a simple pole of a (of height h ≥ 2) at a normal prime (`normalPoleResonance`).
pub fn normal_pole_resonance(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    a: &Element,
    prime: &Poly<Element>,
) -> Res<PoleResonance> {
    ctx.producer("normal_pole_resonance")?;
    let r = level_ring(tower, h)?;
    let valuation = fraction_valuation(ctx, &r, h, a, prime)?;
    demand(
        valuation.order == Some(-1),
        Code::InvalidInput,
        "simple coefficient pole required",
    )?;
    let p = value(ctx, &r, h, prime)?;
    let derivative = differentiate(ctx, tower, h, &p)?;
    let dp = polynomial(ctx, &r, h, &derivative.derivative)?;
    let normal = extended_gcd(ctx, &r, prime, &dp)?;
    let inverse = extended_gcd(ctx, &r, &valuation.denominator.unit, prime)?;
    demand(
        normal.gcd == r.one() && inverse.gcd == r.one(),
        Code::VerificationFailed,
        "normal pole quotient units",
    )?;
    let product = r.mul(ctx, &valuation.numerator.unit, &inverse.s)?;
    let residue = divide(ctx, &r, &product, prime)?;
    let derivative_remainder = divide(ctx, &r, &dp, prime)?;
    let indicial = indicial(ctx, &r, h, &residue.remainder, &derivative_remainder.remainder)?;
    let roots = tower_integer_roots(ctx, tower, h, &indicial)?;
    let positive = positive_root(&roots)?;
    ctx.allocate(10)?;
    Ok(PoleResonance {
        valuation,
        derivative,
        normal,
        inverse,
        residue,
        derivative_remainder,
        indicial,
        roots,
        positive,
    })
}

/// Checks a normal pole's resonance (`verifyNormalPoleResonance`).
pub fn verify_normal_pole_resonance(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    a: &Element,
    prime: &Poly<Element>,
    e: &PoleResonance,
) -> Res<()> {
    let r = level_ring(tower, h)?;
    verify_fraction_valuation(ctx, &r, h, a, prime, &e.valuation)?;
    demand(
        e.valuation.order == Some(-1),
        Code::VerificationFailed,
        "normal resonance expected domain",
    )?;
    let p = value(ctx, &r, h, prime)?;
    verify_derivative(ctx, tower, h, &p, &e.derivative)?;
    let dp = polynomial(ctx, &r, h, &e.derivative.derivative)?;
    verify_bezout(ctx, &r, prime, &dp, &e.normal)?;
    verify_bezout(ctx, &r, &e.valuation.denominator.unit, prime, &e.inverse)?;
    demand(
        e.normal.gcd == r.one() && e.inverse.gcd == r.one(),
        Code::VerificationFailed,
        "normal resonance unit identities",
    )?;
    let product = r.mul(ctx, &e.valuation.numerator.unit, &e.inverse.s)?;
    verify_division(ctx, &r, &product, prime, &e.residue)?;
    verify_division(ctx, &r, &dp, prime, &e.derivative_remainder)?;
    let expected = indicial(ctx, &r, h, &e.residue.remainder, &e.derivative_remainder.remainder)?;
    demand(
        e.indicial == expected,
        Code::VerificationFailed,
        "normal indicial sign and coverage",
    )?;
    verify_tower_roots(ctx, tower, h, &e.indicial, &e.roots)?;
    demand(
        e.positive == positive_root(&e.roots)?,
        Code::VerificationFailed,
        "complete positive pole resonance",
    )
}

/// The rational constant of an element of height h: the constant term of its polynomial part, level by level
/// (`extractRecursiveConstant`).
pub fn extract_constant(ctx: &mut Ctx, tower: &Tower, h: usize, input: &Element) -> Res<ConstantExtraction> {
    let (mut height, mut current, mut divisions) = (h, input.clone(), Vec::with_capacity(h));
    while height > 0 {
        ctx.tick(1)?;
        let r = level_ring(tower, height)?;
        let (n, d) = fraction(ctx, &r, height, &current)?;
        let division = divide(ctx, &r, &n, &d)?;
        height -= 1;
        current = division
            .quotient
            .coefficient(0)
            .cloned()
            .unwrap_or_else(|| tower.zero(height));
        divisions.push(division);
    }
    let constant = scalar(ctx, &current)?;
    ctx.allocate(4)?;
    Ok(ConstantExtraction { divisions, constant })
}

/// Checks a constant extraction by its divisions (`verifyRecursiveConstantExtraction`).
pub fn verify_constant(ctx: &mut Ctx, tower: &Tower, h: usize, input: &Element, e: &ConstantExtraction) -> Res<()> {
    demand(
        e.divisions.len() == h,
        Code::VerificationFailed,
        "complete recursive constant coverage",
    )?;
    let (mut height, mut current) = (h, input.clone());
    for d in &e.divisions {
        ctx.tick(1)?;
        let r = level_ring(tower, height)?;
        let (n, den) = fraction(ctx, &r, height, &current)?;
        verify_division(ctx, &r, &n, &den, d)?;
        height -= 1;
        current = d.quotient.coefficient(0).cloned().unwrap_or_else(|| tower.zero(height));
    }
    demand(
        scalar(ctx, &current)? == e.constant,
        Code::VerificationFailed,
        "recursive scalar extraction",
    )
}

#[cfg(test)]
mod tests;
