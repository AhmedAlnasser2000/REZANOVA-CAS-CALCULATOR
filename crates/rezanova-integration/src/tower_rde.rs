// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L5 (PORT3 G3b2a): the parts of the recursive Risch differential equation that do not recurse (ports of
//! `core/recursive-rde-normalization.ts`, `core/recursive-rde-denominator.ts`, `core/recursive-rde-equation.ts` and
//! `core/recursive-rde-family.ts`), for y′ + a·y = Σ c_j·f_j over the field of height h ≥ 2.
//!
//! The field is seen one level at a time: fractions of polynomials in t over the field of height h − 1.
//! - **Weak normalization:** at each normal prime p of a's denominator where a has a simple pole whose residue
//!   resonates at a positive integer n, the gauge g = Π p^n removes it: y = z/g turns the equation into
//!   z′ + (a − g′/g)·z = Σ c_j·g·f_j (for an exponential level the generator t is not a normal prime).
//! - **The denominator bound:** at every prime of the denominators (and t for an exponential level), the order of
//!   any solution's pole is bounded by the valuations of a and the f_j, by a positive normal resonance, and at t by the
//!   hyperexponential resonance of the special pole; their product is the universal denominator U.
//! - **The polynomial equation:** y = P/U, the denominators cleared by their product (as TypeScript, whose A, B and C
//!   these are), gives A·P′ + B·P = Σ c_j·C_j with A = common·U, B = n_0·U − common·U′, C_j = n_j·U².
//! - **The family maps:** combinations of constant vectors, of elements and of polynomials, the constraint that a
//!   combination of polynomials vanishes, and the paired identity y′ + a·y = initial + Σ c_j·f_j.
//!
//! Since PORT3 G5a each result keeps TypeScript's evidence (the factorizations, each normal prime's derivative and
//! Bezout identity, the clearing divisions and the derivatives of the gauge and of U), and a verifier per result checks
//! it without factoring, differentiating or solving.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::coefficients::TowerSystem;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::poly::{Bezout, Division, Poly, PolyRing, divide, extended_gcd};
use crate::rational::Rational;
use crate::tower::{Element, Kind, Tower};
use crate::tower_derivative::{Derivative, differentiate};
use crate::tower_factor::{TowerFactorization, factor_tower_polynomial};
use crate::tower_field::{TowerField, fraction, level_ring, polynomial, value};
use crate::tower_poles::{FractionValuation, PoleResonance, fraction_valuation, normal_pole_resonance};
use crate::tower_relations::{Resonance, hyperexponential_resonance};

pub mod check;

pub use check::{verify_denominator_bound, verify_normalization, verify_polynomial_equation, verify_rde_pair};

/// The polynomial ring of a level: polynomials in t over the field below.
pub type LevelRing<'a> = PolyRing<TowerField<'a>>;

/// A prime of a's denominator, with a's valuation and, at a simple pole, its resonance (`NormalizationPole`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NormalizationPole {
    /// The monic irreducible prime.
    pub factor: Poly<Element>,
    /// a's valuation there.
    pub valuation: FractionValuation,
    /// The resonance of a simple pole.
    pub resonance: Option<PoleResonance>,
}

/// The weakly normalized equation (`RecursiveWeakNormalization`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeakNormalization {
    /// The factorization of a's denominator over the level below.
    pub factorization: TowerFactorization,
    /// The primes of a's denominator, in TypeScript's factor order.
    pub poles: Vec<NormalizationPole>,
    /// g = Π p^n over the positive resonances.
    pub gauge: Element,
    /// D(g).
    pub derivative: Derivative,
    /// a − g′/g.
    pub coefficient: Element,
    /// g·f_j.
    pub forcing: Vec<Element>,
}

/// Whether a pole is at a normal prime or at the generator of an exponential level.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoleKind {
    /// A normal prime: gcd(p, Dp) = 1.
    Normal,
    /// t, for t = e^a.
    Special,
}

/// One prime of the denominator bound (`RecursiveDenominatorPole`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DenominatorPole {
    /// The prime.
    pub factor: Poly<Element>,
    /// Normal or special.
    pub kind: PoleKind,
    /// a's valuation.
    pub coefficient: FractionValuation,
    /// The f_j's valuations.
    pub forcing: Vec<FractionValuation>,
    /// For a normal prime: D(p) and gcd(p, Dp) = 1.
    pub normal: Option<(Derivative, Bezout<Element>)>,
    /// The resonance of a simple normal pole of a.
    pub residue: Option<PoleResonance>,
    /// The resonance of the special pole when a has no pole there.
    pub special: Option<Resonance>,
    /// The bound on a solution's pole order.
    pub bound: u64,
}

/// The universal denominator (`RecursiveDenominatorBound`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DenominatorBound {
    /// The factorizations of the denominators of a and the f_j over the level below.
    pub factorizations: Vec<TowerFactorization>,
    /// Every prime, in order.
    pub poles: Vec<DenominatorPole>,
    /// U = Π p^bound.
    pub denominator: Poly<Element>,
}

/// The polynomial equation A·P′ + B·P = Σ c_j·C_j (`RecursivePolynomialEquation`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolynomialEquation {
    /// The product of the denominators of a and the f_j.
    pub common: Poly<Element>,
    /// That product divided by each denominator (exact).
    pub quotients: Vec<Division<Element>>,
    /// D(U).
    pub derivative: Derivative,
    /// A.
    pub a: Poly<Element>,
    /// B.
    pub b: Poly<Element>,
    /// The C_j.
    pub c: Vec<Poly<Element>>,
}

/// A member of a family: the constants c_j, y and y′ (`RecursiveRdePair`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RdePair {
    /// The constants.
    pub coefficients: Vec<Rational>,
    /// y.
    pub value: Element,
    /// y′.
    pub derivative: Element,
}

pub(crate) fn checked_level(tower: &Tower, h: usize) -> Res<()> {
    demand(
        h >= 2 && h <= tower.height(),
        Code::DomainMismatch,
        "recursive RDE level",
    )
}

/// t, as a polynomial over the level below.
pub(crate) fn generator(ctx: &mut Ctx, r: &LevelRing<'_>) -> Res<Poly<Element>> {
    let below = r.base;
    r.make(ctx, vec![below.zero(), below.one()])
}

/// The monic prime factors of a denominator over the level below, in TypeScript's order.
fn prime_factors(ctx: &mut Ctx, r: &LevelRing<'_>, d: &Poly<Element>) -> Res<(Vec<Poly<Element>>, TowerFactorization)> {
    let tower = r.base.tower;
    let Some(f) = factor_tower_polynomial(ctx, tower, r.base.h, d.coefficients())? else {
        return fail(Code::VerificationFailed, "nonzero RDE denominator factorization");
    };
    Ok((factors_of(ctx, r, &f)?, f))
}

/// A factorization's monic primes as polynomials over the level below.
pub(crate) fn factors_of(ctx: &mut Ctx, r: &LevelRing<'_>, f: &TowerFactorization) -> Res<Vec<Poly<Element>>> {
    let mut out = Vec::with_capacity(f.factors.len());
    for (cs, _) in &f.factors {
        out.push(r.make(ctx, cs.clone())?);
    }
    Ok(out)
}

/// p^e for a prime of positive degree (`actualPolynomialPower`).
pub(crate) fn prime_power(ctx: &mut Ctx, r: &LevelRing<'_>, p: &Poly<Element>, e: u64) -> Res<Poly<Element>> {
    demand(p.degree() > 0, Code::InvalidInput, "normal polynomial power")?;
    ctx.allocate((p.degree() as u64).saturating_mul(e))?;
    r.power(ctx, p, e)
}

/// The exponent of a positive resonance, as a power.
pub(crate) fn exponent(ctx: &mut Ctx, n: &BigInt) -> Res<u64> {
    match n.to_u64() {
        Some(e) => Ok(e),
        None => {
            // Beyond any degree budget: a resource stop, as TypeScript's degree limit.
            ctx.allocate(u64::MAX)?;
            fail(Code::VerificationFailed, "resonance exponent")
        }
    }
}

/// The weak normalization of y′ + a·y = Σ c_j·f_j over the field of height h ≥ 2 (`normalizeRecursiveRde`).
pub fn normalize_rde(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    a: &Element,
    forcing: &[Element],
) -> Res<WeakNormalization> {
    checked_level(tower, h)?;
    let r = level_ring(tower, h)?;
    let hyper = tower.levels[h - 2].kind == Kind::Exponential;
    let t = generator(ctx, &r)?;
    let (_, d) = fraction(ctx, &r, h, a)?;
    let mut poles = Vec::new();
    let (primes, factorization) = prime_factors(ctx, &r, &d)?;
    for factor in primes {
        if hyper && factor == t {
            continue;
        }
        let valuation = fraction_valuation(ctx, &r, h, a, &factor)?;
        let resonance = if valuation.order == Some(-1) {
            Some(normal_pole_resonance(ctx, tower, h, a, &factor)?)
        } else {
            None
        };
        ctx.allocate(3)?;
        poles.push(NormalizationPole {
            factor,
            valuation,
            resonance,
        });
    }
    let gauge = gauge(ctx, &r, h, &poles)?;
    let derivative = differentiate(ctx, tower, h, &gauge)?;
    let log = tower.div(ctx, h, &derivative.derivative, &gauge)?;
    let coefficient = tower.sub(ctx, h, a, &log)?;
    let mut scaled = Vec::with_capacity(forcing.len());
    for f in forcing {
        scaled.push(tower.mul(ctx, h, &gauge, f)?);
    }
    Ok(WeakNormalization {
        factorization,
        poles,
        gauge,
        derivative,
        coefficient,
        forcing: scaled,
    })
}

/// g = Π p^n over the positive resonances (`gauge`).
pub(crate) fn gauge(ctx: &mut Ctx, r: &LevelRing<'_>, h: usize, poles: &[NormalizationPole]) -> Res<Element> {
    let mut g = r.one();
    for p in poles {
        if let Some(n) = p.resonance.as_ref().and_then(|e| e.positive.as_ref()) {
            let e = exponent(ctx, n)?;
            let power = prime_power(ctx, r, &p.factor, e)?;
            g = r.mul(ctx, &g, &power)?;
        }
    }
    value(ctx, r, h, &g)
}

/// −(n(0)/d(0)) for a's units at t when a has order 0 there (`specialAlpha`), in the field of height h − 1.
pub(crate) fn special_alpha(ctx: &mut Ctx, tower: &Tower, h: usize, v: &FractionValuation) -> Res<Element> {
    demand(
        v.order == Some(0),
        Code::VerificationFailed,
        "special coefficient constant term",
    )?;
    let (Some(n), Some(d)) = (v.numerator.unit.coefficient(0), v.denominator.unit.coefficient(0)) else {
        return fail(Code::VerificationFailed, "special unit evaluation");
    };
    demand(!tower.is_zero(d), Code::VerificationFailed, "special unit evaluation")?;
    let q = tower.div(ctx, h - 1, n, d)?;
    tower.neg(ctx, h - 1, &q)
}

/// The bound on a solution's pole order at one prime (`poleBound`).
pub(crate) fn pole_bound(ctx: &mut Ctx, e: &DenominatorPole) -> Res<u64> {
    let minimum = e.forcing.iter().filter_map(|f| f.order).min();
    let mut bound: i64 = 0;
    if let Some(minimum) = minimum {
        let shift = if e.kind == PoleKind::Normal { -1 } else { 0 };
        let va = match e.coefficient.order {
            Some(v) if v < shift => v,
            _ => shift,
        };
        bound = (-minimum).saturating_add(va).max(0);
    }
    let mut bound = bound as u64;
    if e.kind == PoleKind::Normal
        && let Some(n) = e.residue.as_ref().and_then(|r| r.positive.as_ref())
    {
        bound = bound.max(exponent(ctx, n)?);
    }
    if e.kind == PoleKind::Special
        && let Some(s) = &e.special
        && s.actual
        && let Some(x) = &s.exponent
        && x.is_integer()
        && x.numerator().is_negative()
    {
        let n = -x.numerator();
        bound = bound.max(exponent(ctx, &n)?);
    }
    Ok(bound)
}

/// The universal denominator of y′ + a·y = Σ c_j·f_j over the field of height h ≥ 2 (`boundRecursiveDenominator`).
pub fn bound_denominator(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    a: &Element,
    forcing: &[Element],
) -> Res<DenominatorBound> {
    checked_level(tower, h)?;
    let r = level_ring(tower, h)?;
    let hyper = tower.levels[h - 2].kind == Kind::Exponential;
    let t = generator(ctx, &r)?;
    let mut primes: Vec<Poly<Element>> = Vec::new();
    let mut factorizations = Vec::with_capacity(forcing.len() + 1);
    for v in core::iter::once(a).chain(forcing) {
        let (_, d) = fraction(ctx, &r, h, v)?;
        let (found, f) = prime_factors(ctx, &r, &d)?;
        for p in found {
            if !primes.contains(&p) {
                ctx.allocate(1)?;
                primes.push(p);
            }
        }
        factorizations.push(f);
    }
    // Special homogeneous poles may occur even when no input has a denominator.
    if hyper && !primes.contains(&t) {
        primes.push(t.clone());
    }
    let mut poles = Vec::with_capacity(primes.len());
    for factor in primes {
        ctx.tick(1)?;
        let coefficient = fraction_valuation(ctx, &r, h, a, &factor)?;
        let mut fs = Vec::with_capacity(forcing.len());
        for f in forcing {
            fs.push(fraction_valuation(ctx, &r, h, f, &factor)?);
        }
        let special = hyper && factor == t;
        let kind = if special { PoleKind::Special } else { PoleKind::Normal };
        let normal = if special {
            None
        } else {
            let pv = value(ctx, &r, h, &factor)?;
            let derivative = differentiate(ctx, tower, h, &pv)?;
            let dp = polynomial(ctx, &r, h, &derivative.derivative)?;
            let normal = extended_gcd(ctx, &r, &factor, &dp)?;
            demand(
                normal.gcd == r.one(),
                Code::VerificationFailed,
                "complete normal factor classification",
            )?;
            Some((derivative, normal))
        };
        let residue = if !special && coefficient.order == Some(-1) {
            Some(normal_pole_resonance(ctx, tower, h, a, &factor)?)
        } else {
            None
        };
        let resonance = if special && coefficient.order == Some(0) {
            let alpha = special_alpha(ctx, tower, h, &coefficient)?;
            Some(hyperexponential_resonance(ctx, tower, h, &alpha)?)
        } else {
            None
        };
        let mut pole = DenominatorPole {
            factor,
            kind,
            coefficient,
            forcing: fs,
            normal,
            residue,
            special: resonance,
            bound: 0,
        };
        pole.bound = pole_bound(ctx, &pole)?;
        ctx.allocate(forcing.len() as u64 + 9)?;
        poles.push(pole);
    }
    let mut denominator = r.one();
    for p in &poles {
        if p.bound > 0 {
            let power = prime_power(ctx, &r, &p.factor, p.bound)?;
            denominator = r.mul(ctx, &denominator, &power)?;
        }
    }
    Ok(DenominatorBound {
        factorizations,
        poles,
        denominator,
    })
}

/// The polynomial equation for P = U·y (`recursivePolynomialEquation`).
pub fn polynomial_equation(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    a: &Element,
    forcing: &[Element],
    u: &Poly<Element>,
) -> Res<PolynomialEquation> {
    checked_level(tower, h)?;
    let r = level_ring(tower, h)?;
    let mut fractions = Vec::with_capacity(forcing.len() + 1);
    for v in core::iter::once(a).chain(forcing) {
        fractions.push(fraction(ctx, &r, h, v)?);
    }
    let mut common = r.one();
    for (_, d) in &fractions {
        common = r.mul(ctx, &common, d)?;
    }
    let (mut ns, mut quotients) = (Vec::with_capacity(fractions.len()), Vec::with_capacity(fractions.len()));
    for (n, d) in &fractions {
        let q = divide(ctx, &r, &common, d)?;
        demand(
            q.remainder.is_zero(),
            Code::VerificationFailed,
            "exact equation clearing quotient",
        )?;
        ns.push(r.mul(ctx, n, &q.quotient)?);
        quotients.push(q);
    }
    let uv = value(ctx, &r, h, u)?;
    let derivative = differentiate(ctx, tower, h, &uv)?;
    let du = polynomial(ctx, &r, h, &derivative.derivative)?;
    let u2 = r.mul(ctx, u, u)?;
    let big_a = r.mul(ctx, &common, u)?;
    let left = r.mul(ctx, &ns[0], u)?;
    let right = r.mul(ctx, &common, &du)?;
    let big_b = r.sub(ctx, &left, &right)?;
    let mut c = Vec::with_capacity(forcing.len());
    for n in &ns[1..] {
        c.push(r.mul(ctx, n, &u2)?);
    }
    ctx.allocate(forcing.len() as u64 + 6)?;
    Ok(PolynomialEquation {
        common,
        quotients,
        derivative,
        a: big_a,
        b: big_b,
        c,
    })
}

/// Σ_j coefficients[j]·values[j] for vectors of length `count` (`rationalVectorCombination`).
pub fn rational_vector_combination(
    ctx: &mut Ctx,
    values: &[Vec<Rational>],
    coefficients: &[Rational],
    count: usize,
) -> Res<Vec<Rational>> {
    demand(
        values.len() == coefficients.len(),
        Code::VerificationFailed,
        "rational family map dimensions",
    )?;
    ctx.allocate(count as u64)?;
    let mut out = vec![Rational::zero(); count];
    for (v, c) in values.iter().zip(coefficients) {
        demand(
            v.len() == count,
            Code::VerificationFailed,
            "rational family target dimensions",
        )?;
        if c.is_zero() {
            continue;
        }
        for (o, x) in out.iter_mut().zip(v) {
            let p = c.mul(ctx, x)?;
            *o = o.add(ctx, &p)?;
        }
    }
    Ok(out)
}

/// Σ coefficients[i]·values[i] in the field of height h (`nativeCombination`).
pub fn native_combination(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    values: &[Element],
    coefficients: &[Rational],
) -> Res<Element> {
    demand(
        values.len() == coefficients.len(),
        Code::VerificationFailed,
        "native family map dimensions",
    )?;
    let mut out = tower.zero(h);
    for (v, c) in values.iter().zip(coefficients) {
        if c.is_zero() {
            continue;
        }
        let s = tower.rational(ctx, h, c)?;
        let term = tower.mul(ctx, h, &s, v)?;
        out = tower.add(ctx, h, &out, &term)?;
    }
    Ok(out)
}

/// Σ coefficients[i]·values[i] for polynomials over the level below (`polynomialCombination`).
pub fn polynomial_combination(
    ctx: &mut Ctx,
    r: &LevelRing<'_>,
    values: &[Poly<Element>],
    coefficients: &[Rational],
) -> Res<Poly<Element>> {
    demand(
        values.len() == coefficients.len(),
        Code::VerificationFailed,
        "polynomial family map dimensions",
    )?;
    let (tower, below) = (r.base.tower, r.base.h);
    let mut out = r.zero();
    for (v, c) in values.iter().zip(coefficients) {
        if c.is_zero() {
            continue;
        }
        let s = tower.rational(ctx, below, c)?;
        let term = r.scale(ctx, v, &s)?;
        out = r.add(ctx, &out, &term)?;
    }
    Ok(out)
}

/// The system over the level below saying that Σ λ_i·polynomials[i] = 0, one row per power of t
/// (`homogeneousPolynomialConstraints`).
pub fn homogeneous_constraints(r: &LevelRing<'_>, polynomials: &[Poly<Element>]) -> TowerSystem {
    let rows = polynomials.iter().map(|p| p.coefficients().len()).max().unwrap_or(0);
    let zero = r.base.zero();
    let matrix = (0..rows)
        .map(|i| {
            polynomials
                .iter()
                .map(|p| p.coefficient(i).cloned().unwrap_or_else(|| zero.clone()))
                .collect()
        })
        .collect();
    TowerSystem {
        columns: polynomials.len(),
        matrix,
        rhs: vec![zero; rows],
    }
}

/// Checks y′ = derivative and y′ + a·y = initial + Σ c_j·f_j (`verifyRecursiveRdePair`).
pub fn check_rde_pair(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    a: &Element,
    initial: &Element,
    forcing: &[Element],
    pair: &RdePair,
) -> Res<()> {
    demand(
        pair.coefficients.len() == forcing.len(),
        Code::VerificationFailed,
        "paired recursive RDE parameter coverage",
    )?;
    demand(
        tower.derive(ctx, h, &pair.value)? == pair.derivative,
        Code::VerificationFailed,
        "paired derivative",
    )?;
    let ay = tower.mul(ctx, h, a, &pair.value)?;
    let left = tower.add(ctx, h, &pair.derivative, &ay)?;
    let combination = native_combination(ctx, tower, h, forcing, &pair.coefficients)?;
    let right = tower.add(ctx, h, initial, &combination)?;
    demand(
        left == right,
        Code::VerificationFailed,
        "independent paired recursive RDE identity",
    )
}

#[cfg(test)]
mod tests;
