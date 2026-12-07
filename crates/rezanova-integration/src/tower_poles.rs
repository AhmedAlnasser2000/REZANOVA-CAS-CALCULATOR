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

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::coefficients::{TowerSystem, descend};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::integer_roots::positive_integer_roots;
use crate::poly::{Poly, PolyRing, divide, extended_gcd};
use crate::rational::Rational;
use crate::tower::{Element, Tower};
use crate::tower_field::{TowerField, fraction, level_ring, polynomial, scalar, value};

/// The order of a polynomial at a prime and the unit left after dividing it out (`PolynomialValuation`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Valuation {
    /// The order; `None` for zero.
    pub order: Option<u64>,
    /// The polynomial divided by prime^order.
    pub unit: Poly<Element>,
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

/// The integer roots of a polynomial in n over a tower field (`RecursiveIntegerRootEvidence`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TowerRoots {
    /// The GCD over Q of the monomial coefficients (monic; zero when the polynomial is zero).
    pub polynomial: Poly<Rational>,
    /// The roots, ascending; `None` when every integer is a root.
    pub roots: Option<Vec<BigInt>>,
}

/// The integer resonance of a simple normal pole (`NormalPoleResonance`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoleResonance {
    /// The coefficient's valuation (order −1).
    pub valuation: FractionValuation,
    /// The residue r (mod p).
    pub residue: Poly<Element>,
    /// Dp mod p.
    pub derivative: Poly<Element>,
    /// The indicial polynomial r − n·(Dp mod p), over the field of height h.
    pub indicial: Vec<Element>,
    /// Its integer roots.
    pub roots: TowerRoots,
    /// The positive root, at most one.
    pub positive: Option<BigInt>,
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
        });
    }
    let (mut unit, mut order) = (input.clone(), 0u64);
    loop {
        ctx.tick(1)?;
        let division = divide(ctx, r, &unit, prime)?;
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
    })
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
    // Orders are bounded by degrees, which the degree budget keeps far below 2^63.
    let order = numerator.order.map(|nv| nv as i64 - dv as i64);
    Ok(FractionValuation {
        numerator,
        denominator,
        order,
    })
}

/// p(−n).
fn reflected(ctx: &mut Ctx, r: &PolyRing<RationalField>, p: &Poly<Rational>) -> Res<Poly<Rational>> {
    let mut cs = Vec::with_capacity(p.coefficients().len());
    for (i, c) in p.coefficients().iter().enumerate() {
        cs.push(if i % 2 == 1 { c.neg(ctx)? } else { c.clone() });
    }
    r.make(ctx, cs)
}

/// The integer roots of Σ c_i n^i with the c_i in the field of height h (`integerRootsRecursive`).
pub fn tower_integer_roots(ctx: &mut Ctx, tower: &Tower, h: usize, input: &[Element]) -> Res<TowerRoots> {
    let system = TowerSystem {
        columns: input.len(),
        matrix: vec![input.to_vec()],
        rhs: vec![tower.zero(h)],
    };
    let comparison = descend(ctx, tower, h, &system)?;
    let qr = PolyRing::new(RationalField, "n")?;
    let mut polynomial = qr.zero();
    for row in &comparison.matrix {
        let p = qr.make(ctx, row.clone())?;
        polynomial = extended_gcd(ctx, &qr, &polynomial, &p)?.gcd;
    }
    if polynomial.is_zero() {
        demand(
            input.iter().all(|c| tower.is_zero(c)),
            Code::VerificationFailed,
            "zero indicial polynomial",
        )?;
        return Ok(TowerRoots {
            polynomial,
            roots: None,
        });
    }
    let positive = positive_integer_roots(ctx, &qr, &polynomial)?.roots;
    let mirror = reflected(ctx, &qr, &polynomial)?;
    let negative = positive_integer_roots(ctx, &qr, &mirror)?.roots;
    let zero = polynomial.coefficient(0).is_none_or(Rational::is_zero);
    ctx.allocate((positive.len() + negative.len() + 1) as u64)?;
    let mut roots: Vec<BigInt> = negative.iter().rev().map(|n| -n).collect();
    if zero {
        roots.push(BigInt::ZERO);
    }
    roots.extend(positive);
    Ok(TowerRoots {
        polynomial,
        roots: Some(roots),
    })
}

/// The integer resonance of a simple pole of a (of height h ≥ 2) at a normal prime (`normalPoleResonance`).
pub fn normal_pole_resonance(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    a: &Element,
    prime: &Poly<Element>,
) -> Res<PoleResonance> {
    let r = level_ring(tower, h)?;
    let valuation = fraction_valuation(ctx, &r, h, a, prime)?;
    demand(
        valuation.order == Some(-1),
        Code::InvalidInput,
        "simple coefficient pole required",
    )?;
    let p = value(ctx, &r, h, prime)?;
    let dp = tower.derive(ctx, h, &p)?;
    let dp = polynomial(ctx, &r, h, &dp)?;
    let normal = extended_gcd(ctx, &r, prime, &dp)?;
    let inverse = extended_gcd(ctx, &r, &valuation.denominator.unit, prime)?;
    demand(
        normal.gcd == r.one() && inverse.gcd == r.one(),
        Code::VerificationFailed,
        "normal pole quotient units",
    )?;
    let product = r.mul(ctx, &valuation.numerator.unit, &inverse.s)?;
    let residue = divide(ctx, &r, &product, prime)?.remainder;
    let derivative = divide(ctx, &r, &dp, prime)?.remainder;
    let rv = value(ctx, &r, h, &residue)?;
    let dv = value(ctx, &r, h, &derivative)?;
    let indicial = vec![rv, tower.neg(ctx, h, &dv)?];
    let roots = tower_integer_roots(ctx, tower, h, &indicial)?;
    let Some(all) = &roots.roots else {
        return fail(Code::VerificationFailed, "nonzero normal indicial polynomial");
    };
    let positive: Vec<&BigInt> = all.iter().filter(|n| n.is_positive()).collect();
    demand(
        positive.len() <= 1,
        Code::VerificationFailed,
        "unique integer normal residue",
    )?;
    let positive = positive.first().map(|n| (*n).clone());
    Ok(PoleResonance {
        valuation,
        residue,
        derivative,
        indicial,
        roots,
        positive,
    })
}

/// The rational constant of an element of height h: the constant term of its polynomial part, level by level
/// (`extractRecursiveConstant`).
pub fn extract_constant(ctx: &mut Ctx, tower: &Tower, h: usize, input: &Element) -> Res<Rational> {
    let (mut height, mut current) = (h, input.clone());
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
    }
    scalar(ctx, &current)
}

#[cfg(test)]
mod tests;
