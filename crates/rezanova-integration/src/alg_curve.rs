// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L15 (PORT4 G9): an algebraic curve over its exact constant field (port of `core/algebraic-curve-coordinates.ts` and
//! `core/algebraic-curve.ts`).
//!
//! G8 certifies the exact constant field C of a tower K over Q(x) (a number field Q\[γ\]/(μ), γ ↦ c ∈ K) and a primitive
//! element θ of K over Q(x). θ generates K over C(x) too, of degree n = \[K : Q(x)\]/\[C : Q\], so 1, θ, …, θⁿ⁻¹ is a basis of
//! K over C(x): the N×N matrix of the expanded basis θⁱ·cʲ in the tower's coordinates over Q(x) is inverted once, and a
//! value's C(x) coordinates are read from it (Σⱼ γʲ times the Q(x) coefficient of θⁱ·cʲ). θ's monic relation over C(x)
//! comes from θⁿ's coordinates.
//!
//! The curve's two chart orders are G8's maximal orders (over Q\[x\] and Q\[u\], x = 1/u) rewritten in these coordinates:
//! their elements' coordinates span C\[x\]- and C\[u\]-lattices ([`crate::alg_lattice`] with the curve's rules), whose
//! bases carry multiplication tables, traces checked by Newton's identities on θ's relation, the trace form, its
//! inverse and the discriminant. Each step is checked once (TypeScript's producer reconstructs and verifies the whole
//! curve again, and checks every coordinate conversion by converting back); [`verify_curve`] is the separate verifier.

use alloc::vec::Vec;

use crate::alg_basis::Scope;
use crate::alg_constants::ConstantField;
use crate::alg_lattice::{self, Lattice, Reasons, Rules};
use crate::alg_matrix::{Matrix, invert_determinant, multiply, transpose};
use crate::alg_model::{IntegralModel, qx_parts, qx_ring, qx_value};
use crate::alg_order::Order;
use crate::algebraic::{Alg, AlgebraicBase, AlgebraicField, AlgebraicTower, RationalFunctions};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{IntegralDomain, RationalField, Ring};
use crate::integer::{igcd, imul, iquot};
use crate::nf_prime;
use crate::poly::{Bezout, Poly, PolyRing, extended_gcd};
use crate::poly_module::PolyMatrix;
use crate::quotient::verify_bezout;
use crate::rational::Rational;
use crate::rational_function::{Fraction, FractionField};
use crate::tower::Element;
use rezanova_bigint::BigInt;

/// The exact constants C as a field.
pub type Constants<'a> = AlgebraicField<'a, RationalField>;
/// An element of C (TypeScript's `CurveConstant`).
pub type CurveConstant = Alg<Rational>;
/// An element of C(x) or C(u) (TypeScript's `CurveScalar`).
pub type CurveScalar = Fraction<CurveConstant>;
/// C(x) or C(u).
pub type CurveField<'a> = FractionField<Constants<'a>>;

/// C(`variable`), its fractions reduced by G2a's modular GCD over the number field C (Brown's dense modular GCD as
/// Monagan and van Hoeij carry it to number fields, with MQRR) where TypeScript uses Euclid's. The monic GCD is unique,
/// so every value is TypeScript's; the owner's decision after measuring, since Euclid's GCD over C was 99% of G9's
/// slow cases (PORT4 G9).
pub fn curve_field<'a>(c: &Constants<'a>, variable: &str) -> Res<CurveField<'a>> {
    Ok(FractionField::with_gcd(PolyRing::new(*c, variable)?, modular_gcd))
}

fn modular_gcd(
    ctx: &mut Ctx,
    r: &PolyRing<Constants<'_>>,
    a: &Poly<CurveConstant>,
    b: &Poly<CurveConstant>,
) -> Res<(Poly<CurveConstant>, Poly<CurveConstant>)> {
    let g = crate::nf_gcd::modular_gcd(ctx, r, a, b)?;
    Ok((g.quotient_a, g.quotient_b))
}

// ---- The lattice rules over C (TypeScript's `algebraic-curve-lattice`). ----

/// The curve copy of TypeScript's lattice algorithm: `extendedGcd`, the number-field row unit inside TypeScript's
/// rational GCD scope (an input of the call, as at G8), and its reasons.
#[derive(Clone, Copy, Debug)]
pub struct CurveRules {
    /// TypeScript's rational GCD evidence scope.
    pub scope: Scope,
}

static CURVE: Reasons = Reasons {
    denominator_coverage: (Code::VerificationFailed, "curve denominator coverage"),
    monic_denominator: (Code::VerificationFailed, "curve monic denominator"),
    lcm: (Code::VerificationFailed, "curve LCM identities"),
    common: (Code::VerificationFailed, "curve denominator reconstruction"),
    dimensions: (Code::InvalidInput, "curve lattice dimensions"),
    row: (Code::InvalidInput, "curve lattice row coverage"),
    rank: (Code::InvalidInput, "full rank fractional lattice required"),
    independence: (Code::VerificationFailed, "curve lattice independence"),
    owner: (Code::DomainMismatch, "curve lattice owner"),
    input: (Code::VerificationFailed, "curve lattice exact input"),
    complete: (Code::VerificationFailed, "curve lattice complete rank"),
    basis: (Code::VerificationFailed, "curve lattice basis reconstruction"),
    inverse: (Code::VerificationFailed, "matrix inverse coverage"),
    coordinates: (Code::InvalidInput, "curve lattice coordinate size"),
    chart: (Code::DomainMismatch, "curve intersection chart"),
};

/// TypeScript's `numberFieldRowUnit` for a number field over Q: the LCM of the row's rational coordinates'
/// denominators over the GCD of the cleared numerators (1 for a zero row).
pub fn number_field_row_unit(ctx: &mut Ctx, k: &Constants<'_>, row: &[Poly<CurveConstant>]) -> Res<CurveConstant> {
    let mut coordinates = Vec::new();
    for p in row {
        for c in p.coefficients() {
            coordinates.extend(nf_prime::coordinates(k, c)?);
        }
    }
    let mut denominator = BigInt::from(1u64);
    for c in &coordinates {
        let g = igcd(ctx, &denominator, c.denominator())?;
        let q = iquot(ctx, &denominator, &g)?;
        denominator = imul(ctx, &q, c.denominator())?;
    }
    let mut content = BigInt::from(0u64);
    for c in &coordinates {
        let q = iquot(ctx, &denominator, c.denominator())?;
        let v = imul(ctx, c.numerator(), &q)?;
        content = igcd(ctx, &content, &v)?;
    }
    if content == BigInt::from(0u64) {
        return Ok(k.one());
    }
    let unit = Rational::new(ctx, &denominator, &content)?;
    k.rational(ctx, &unit)
}

impl<'a> Rules<Constants<'a>> for CurveRules {
    fn reasons(&self) -> &'static Reasons {
        &CURVE
    }

    fn bezout(
        &self,
        ctx: &mut Ctx,
        r: &PolyRing<Constants<'a>>,
        a: &Poly<CurveConstant>,
        b: &Poly<CurveConstant>,
    ) -> Res<Bezout<CurveConstant>> {
        extended_gcd(ctx, r, a, b)
    }

    fn verify_bezout(
        &self,
        ctx: &mut Ctx,
        r: &PolyRing<Constants<'a>>,
        a: &Poly<CurveConstant>,
        b: &Poly<CurveConstant>,
        proof: &Bezout<CurveConstant>,
    ) -> Res<()> {
        verify_bezout(ctx, r, a, b, proof)
    }

    fn row_unit(
        &self,
        ctx: &mut Ctx,
        r: &PolyRing<Constants<'a>>,
        row: &[Poly<CurveConstant>],
    ) -> Res<Option<CurveConstant>> {
        match self.scope {
            Scope::Outside => Ok(None),
            Scope::Inside => number_field_row_unit(ctx, &r.base, row).map(Some),
        }
    }
}

// ---- The C(x) coordinates (TypeScript's `AlgebraicCurveCoordinates`). ----

/// The curve's coordinates over its exact constants (TypeScript's `AlgebraicCurveCoordinateEvidence`).
#[derive(Clone, Debug)]
pub struct CurveCoordinates {
    /// n = \[K : C(x)\].
    pub degree: usize,
    /// 1, θ, …, θⁿ⁻¹.
    pub basis: Vec<Alg<Element>>,
    /// θⁱ·cʲ, index i·d + j.
    pub expanded: Vec<Alg<Element>>,
    /// The inverse of the expanded basis's coordinate matrix over Q(x) (columns: the expanded elements).
    pub inverse: Matrix<Element>,
    /// θ's monic relation over C(x), coefficients lowest first.
    pub relation: Vec<CurveScalar>,
}

/// Where a curve's constants come from.
#[derive(Clone, Copy, Debug)]
pub enum Source<'a> {
    /// A native curve: G8's certification of K's exact constants (coordinates through the expanded basis).
    Native(&'a ConstantField),
    /// A base-changed curve K′ = Q(x)(γ)(θ) over C′ (coordinates through the lift Q(x)(γ); TypeScript's base change).
    Changed(&'a AlgebraicTower<RationalField>),
    /// A native curve as a proof holds it (PORT4 G15a): C, the powers of c in K and θ, checked by the proof.
    Proof(&'a ProofSource),
}

/// C and θ as a proof holds them (PORT4 G15a): C's tower (μ with its admission), 1, c, …, c^(d−1) in K and θ ∈ K.
#[derive(Clone, Debug)]
pub struct ProofSource {
    /// C = Q\[γ\]/(μ).
    pub number_field: AlgebraicTower<RationalField>,
    /// cʲ.
    pub powers: Vec<Alg<Element>>,
    /// θ.
    pub primitive: Alg<Element>,
}

/// The fields a curve works in, borrowed from its tower and its constant field.
pub struct CurveSetting<'a> {
    /// K.
    pub owner: AlgebraicField<'a, RationalFunctions>,
    /// Where the constants come from.
    pub source: Source<'a>,
    /// C.
    pub c: Constants<'a>,
    /// C(x).
    pub scalar: CurveField<'a>,
    /// C(u), the infinity chart.
    pub chart: CurveField<'a>,
    /// The lattice rules.
    pub rules: CurveRules,
}

impl<'a> CurveSetting<'a> {
    /// The setting of the field of height `constants.height` of `tower`.
    pub fn new(
        tower: &'a AlgebraicTower<RationalFunctions>,
        constants: &'a ConstantField,
        scope: Scope,
    ) -> Res<CurveSetting<'a>> {
        let owner = tower.field(constants.height)?;
        let c = constants.number_field.top();
        demand(c.h == 1, Code::DomainMismatch, "curve scalar ownership")?;
        let scalar = curve_field(&c, "x")?;
        let chart = curve_field(&c, "u")?;
        Ok(CurveSetting {
            owner,
            source: Source::Native(constants),
            c,
            scalar,
            chart,
            rules: CurveRules { scope },
        })
    }

    /// The setting of a base-changed curve: `tower` is Q(x)(γ)(θ), `constants` is C′ = Q\[γ\]/(m).
    pub fn changed(
        tower: &'a AlgebraicTower<RationalFunctions>,
        constants: &'a AlgebraicTower<RationalField>,
        scope: Scope,
    ) -> Res<CurveSetting<'a>> {
        demand(
            tower.height() == 2 && constants.height() == 1,
            Code::DomainMismatch,
            "base-change auxiliary coefficient owners",
        )?;
        let c = constants.top();
        let scalar = curve_field(&c, "x")?;
        let chart = curve_field(&c, "u")?;
        Ok(CurveSetting {
            owner: tower.top(),
            source: Source::Changed(constants),
            c,
            scalar,
            chart,
            rules: CurveRules { scope },
        })
    }

    /// The setting of a native curve held by a proof (PORT4 G15a).
    pub fn proof(
        tower: &'a AlgebraicTower<RationalFunctions>,
        source: &'a ProofSource,
        scope: Scope,
    ) -> Res<CurveSetting<'a>> {
        let owner = tower.top();
        let c = source.number_field.top();
        demand(c.h == 1, Code::DomainMismatch, "curve scalar ownership")?;
        let scalar = curve_field(&c, "x")?;
        let chart = curve_field(&c, "u")?;
        Ok(CurveSetting {
            owner,
            source: Source::Proof(source),
            c,
            scalar,
            chart,
            rules: CurveRules { scope },
        })
    }

    /// C's tower (height one over Q).
    pub fn constants_tower(&self) -> &'a AlgebraicTower<RationalField> {
        match self.source {
            Source::Native(k) => &k.number_field,
            Source::Changed(t) => t,
            Source::Proof(p) => &p.number_field,
        }
    }

    /// 1, c, …, c^(d−1) in K, for a native curve.
    pub fn constant_powers(&self) -> Res<&'a [Alg<Element>]> {
        match self.source {
            Source::Native(k) => Ok(&k.powers),
            Source::Proof(p) => Ok(&p.powers),
            Source::Changed(_) => fail(Code::DomainMismatch, "native curve constants"),
        }
    }

    /// θ, for a native curve.
    pub fn primitive(&self) -> Res<&'a Alg<Element>> {
        match self.source {
            Source::Native(k) => Ok(&k.presentation.primitive),
            Source::Proof(p) => Ok(&p.primitive),
            Source::Changed(_) => fail(Code::DomainMismatch, "native curve constants"),
        }
    }

    /// G8's certification, for a native curve.
    pub fn native_constants(&self) -> Res<&'a ConstantField> {
        match self.source {
            Source::Native(k) => Ok(k),
            _ => fail(Code::DomainMismatch, "native curve constants"),
        }
    }

    /// The lift Q(x)(γ) of a base-changed curve.
    fn lift(&self) -> Option<AlgebraicField<'a, RationalFunctions>> {
        match self.source {
            Source::Native(_) | Source::Proof(_) => None,
            Source::Changed(_) => self.owner.tower.field(1).ok(),
        }
    }

    fn qx(&self) -> &RationalFunctions {
        self.owner.tower.base()
    }

    /// A Q(x) value in C(x) (TypeScript's `scalarRational`).
    pub fn scalar_rational(&self, ctx: &mut Ctx, target: &CurveField<'a>, v: &Element) -> Res<CurveScalar> {
        let (n, d) = qx_parts(ctx, self.qx(), v)?;
        let convert = |ctx: &mut Ctx, p: &Poly<Rational>| -> Res<Poly<CurveConstant>> {
            let mut cs = Vec::with_capacity(p.coefficients().len());
            for q in p.coefficients() {
                cs.push(self.c.rational(ctx, q)?);
            }
            target.ring.make(ctx, cs)
        };
        let (n, d) = (convert(ctx, &n)?, convert(ctx, &d)?);
        target.make(ctx, &n, &d)
    }

    /// A value of Q(x) as an element of K.
    fn rational_native(&self, ctx: &mut Ctx, v: Element) -> Res<Alg<Element>> {
        self.owner.base(ctx, v)
    }

    /// A constant of C as an element of K (TypeScript's `constantNative`): Σ qⱼ·cʲ.
    pub fn constant_native(&self, ctx: &mut Ctx, value: &CurveConstant) -> Res<Alg<Element>> {
        if self.lift().is_some() {
            let v = self.scalar.from_coefficient(ctx, value.clone())?;
            return self.scalar_native(ctx, &v);
        }
        let qs = nf_prime::coordinates(&self.c, value)?;
        let mut out = self.owner.zero();
        for (q, power) in qs.iter().zip(self.constant_powers()?) {
            if q.is_zero() {
                continue;
            }
            let qr = qx_ring()?;
            let numerator = qr.constant(ctx, q.clone())?;
            let e = qx_value(ctx, self.qx(), &numerator, &qr.one())?;
            let v = self.rational_native(ctx, e)?;
            let t = self.owner.mul(ctx, &v, power)?;
            out = self.owner.add(ctx, &out, &t)?;
        }
        Ok(out)
    }

    /// x as an element of K.
    fn native_x(&self, ctx: &mut Ctx) -> Res<Alg<Element>> {
        let qr = qx_ring()?;
        let numerator = qr.x(ctx)?;
        let x = qx_value(ctx, self.qx(), &numerator, &qr.one())?;
        self.rational_native(ctx, x)
    }

    /// A C(x) value as an element of K (TypeScript's `scalarNative`).
    pub fn scalar_native(&self, ctx: &mut Ctx, value: &CurveScalar) -> Res<Alg<Element>> {
        if let Some(lift) = self.lift() {
            let v = to_lift(ctx, &lift, &self.c, value)?;
            return self.owner.embed(ctx, v);
        }
        let x = self.native_x(ctx)?;
        let evaluate = |ctx: &mut Ctx, p: &Poly<CurveConstant>| -> Res<Alg<Element>> {
            let mut out = self.owner.zero();
            for c in p.coefficients().iter().rev() {
                let t = self.owner.mul(ctx, &out, &x)?;
                let k = self.constant_native(ctx, c)?;
                out = self.owner.add(ctx, &t, &k)?;
            }
            Ok(out)
        };
        let n = evaluate(ctx, value.numerator())?;
        let d = evaluate(ctx, value.denominator())?;
        self.owner.exact_divide(ctx, &n, &d)
    }

    /// Σ valuesᵢ·θⁱ (TypeScript's `native`).
    pub fn native(&self, ctx: &mut Ctx, curve: &CurveCoordinates, values: &[CurveScalar]) -> Res<Alg<Element>> {
        demand(
            values.len() == curve.basis.len(),
            Code::InvalidInput,
            "curve coordinate coverage",
        )?;
        let mut out = self.owner.zero();
        for (v, b) in values.iter().zip(&curve.basis) {
            let s = self.scalar_native(ctx, v)?;
            let t = self.owner.mul(ctx, &s, b)?;
            out = self.owner.add(ctx, &out, &t)?;
        }
        Ok(out)
    }

    /// A value's coordinates over C(x) (TypeScript's `coordinates`, without its per-call reconstruction: the inverse is
    /// checked once, by the construction or the verifier).
    pub fn coordinates(&self, ctx: &mut Ctx, curve: &CurveCoordinates, value: &Alg<Element>) -> Res<Vec<CurveScalar>> {
        if let Some(lift) = self.lift() {
            self.owner.check(value)?;
            let rep = self.owner.representative(value)?;
            let zero = lift.zero();
            let mut out = Vec::with_capacity(curve.degree);
            for i in 0..curve.degree {
                out.push(self.from_lift(ctx, &lift, rep.coefficient(i).unwrap_or(&zero))?);
            }
            return Ok(out);
        }
        let vector = self.owner.coordinates(ctx, value)?;
        let qx = self.qx();
        let d = self.constant_powers()?.len();
        ctx.allocate((vector.len() + curve.basis.len()) as u64)?;
        let mut expanded = Vec::with_capacity(curve.inverse.len());
        for row in &curve.inverse {
            let mut out = qx.zero();
            for (a, b) in row.iter().zip(&vector) {
                let t = qx.mul(ctx, a, b)?;
                out = qx.add(ctx, &out, &t)?;
            }
            expanded.push(out);
        }
        let mut powers = Vec::with_capacity(d);
        let mut power = self.c.one();
        let generator = self.c.generator(ctx)?;
        for _ in 0..d {
            powers.push(power.clone());
            power = self.c.mul(ctx, &power, &generator)?;
        }
        let f = &self.scalar;
        let mut out = Vec::with_capacity(curve.basis.len());
        for i in 0..curve.basis.len() {
            let mut acc = f.zero();
            for (j, p) in powers.iter().enumerate() {
                let r = self.scalar_rational(ctx, f, &expanded[i * d + j])?;
                if f.is_zero(&r) {
                    continue;
                }
                let k = f.from_coefficient(ctx, p.clone())?;
                let t = f.mul(ctx, &k, &r)?;
                acc = f.add(ctx, &acc, &t)?;
            }
            out.push(acc);
        }
        Ok(out)
    }
}

impl<'a> CurveSetting<'a> {
    /// A lift value Σ eᵢ(x)·γⁱ in C′(x) (TypeScript's `fromLift`).
    pub fn from_lift(
        &self,
        ctx: &mut Ctx,
        lift: &AlgebraicField<'a, RationalFunctions>,
        value: &Alg<Element>,
    ) -> Res<CurveScalar> {
        lift.check(value)?;
        let f = &self.scalar;
        let rep = lift.representative(value)?;
        let generator = self.c.generator(ctx)?;
        let mut power = self.c.one();
        let mut out = f.zero();
        for i in 0..self.c.degree()? {
            if let Some(Alg::Base(e)) = rep.coefficient(i) {
                let r = self.scalar_rational(ctx, f, e)?;
                if !f.is_zero(&r) {
                    let k = f.from_coefficient(ctx, power.clone())?;
                    let t = f.mul(ctx, &k, &r)?;
                    out = f.add(ctx, &out, &t)?;
                }
            }
            power = self.c.mul(ctx, &power, &generator)?;
        }
        Ok(out)
    }
}

/// A C′(x) value in the lift Q(x)(γ) (TypeScript's `toLift`): each polynomial transposed into Σᵢ Pᵢ(x)·γⁱ, Pᵢ ∈ Q\[x\]
/// the i-th rational coordinates of its coefficients, then the quotient.
pub fn to_lift(
    ctx: &mut Ctx,
    lift: &AlgebraicField<'_, RationalFunctions>,
    c: &Constants<'_>,
    value: &CurveScalar,
) -> Res<Alg<Element>> {
    let d = c.degree()?;
    let qr = qx_ring()?;
    let qx = lift.tower.base();
    let transpose = |ctx: &mut Ctx, p: &Poly<CurveConstant>| -> Res<Alg<Element>> {
        let mut columns = Vec::with_capacity(p.coefficients().len());
        for coefficient in p.coefficients() {
            columns.push(nf_prime::coordinates(c, coefficient)?);
        }
        ctx.allocate((d * columns.len() + d) as u64)?;
        let mut coefficients = Vec::with_capacity(d);
        for i in 0..d {
            let poly = qr.make(ctx, columns.iter().map(|q| q[i].clone()).collect())?;
            coefficients.push(Alg::Base(qx_value(ctx, qx, &poly, &qr.one())?));
        }
        let poly = lift.tower.ring(0, "gamma")?.make(ctx, coefficients)?;
        lift.make(ctx, poly)
    };
    let n = transpose(ctx, value.numerator())?;
    let d = transpose(ctx, value.denominator())?;
    lift.exact_divide(ctx, &n, &d)
}

fn expanded_basis(ctx: &mut Ctx, s: &CurveSetting<'_>, basis: &[Alg<Element>]) -> Res<Vec<Alg<Element>>> {
    let powers = s.constant_powers()?;
    ctx.allocate((basis.len() * powers.len()) as u64)?;
    let mut out = Vec::with_capacity(basis.len() * powers.len());
    for b in basis {
        for p in powers {
            out.push(s.owner.mul(ctx, b, p)?);
        }
    }
    Ok(out)
}

/// The expanded basis's coordinate matrix over Q(x) (columns: the expanded elements).
pub fn coordinate_matrix(ctx: &mut Ctx, s: &CurveSetting<'_>, expanded: &[Alg<Element>]) -> Res<Matrix<Element>> {
    let mut columns = Vec::with_capacity(expanded.len());
    for v in expanded {
        columns.push(s.owner.coordinates(ctx, v)?);
    }
    transpose(ctx, &columns, expanded.len())
}

/// 1, …, θⁿ⁻¹; θⁿ; the expanded basis θⁱcʲ; its coordinate matrix over Q(x).
type PowerBasis = (Vec<Alg<Element>>, Alg<Element>, Vec<Alg<Element>>, Matrix<Element>);

/// θ's power basis, θⁿ, the expanded basis and its coordinate matrix.
fn power_basis(ctx: &mut Ctx, s: &CurveSetting<'_>) -> Res<PowerBasis> {
    let big = s.owner.dimension()?;
    let d = s.constant_powers()?.len();
    demand(
        d > 0 && big % d == 0 && big / d > 0,
        Code::VerificationFailed,
        "curve constant-degree quotient",
    )?;
    let n = big / d;
    let theta = s.primitive()?;
    ctx.allocate(n as u64)?;
    let mut basis = Vec::with_capacity(n);
    let mut power = s.owner.one();
    for _ in 0..n {
        basis.push(power.clone());
        power = s.owner.mul(ctx, &power, theta)?;
    }
    let expanded = expanded_basis(ctx, s, &basis)?;
    let matrix = coordinate_matrix(ctx, s, &expanded)?;
    Ok((basis, power, expanded, matrix))
}

/// The coordinates for a given inverse of the expanded basis's matrix: θ's relation read from θⁿ's coordinates, then
/// every check of [`verify_coordinates`] but the native basis's round trip (the inverse is checked, so it is implied).
fn assemble_coordinates(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    parts: PowerBasis,
    inverse: Matrix<Element>,
) -> Res<CurveCoordinates> {
    let (basis, power, expanded, matrix) = parts;
    let mut curve = CurveCoordinates {
        degree: basis.len(),
        basis,
        expanded,
        inverse,
        relation: Vec::new(),
    };
    let big = s.owner.dimension()?;
    demand(
        curve.inverse.len() == big && curve.inverse.iter().all(|row| row.len() == big),
        Code::VerificationFailed,
        "curve coordinate inverse dimensions",
    )?;
    let coordinates = s.coordinates(ctx, &curve, &power)?;
    let f = &s.scalar;
    let mut relation = Vec::with_capacity(curve.degree + 1);
    for v in &coordinates {
        relation.push(f.neg(ctx, v)?);
    }
    relation.push(f.one());
    curve.relation = relation;
    check_coordinates(ctx, s, &curve, &matrix)?;
    Ok(curve)
}

/// The curve's coordinates (TypeScript's `constructAlgebraicCurveCoordinatesWithin`), checked once.
pub fn construct_coordinates(ctx: &mut Ctx, s: &CurveSetting<'_>) -> Res<CurveCoordinates> {
    let parts = power_basis(ctx, s)?;
    let Some((inverse, _)) = invert_determinant(ctx, s.qx(), &parts.3)? else {
        return fail(Code::VerificationFailed, "curve full basis over actual constants");
    };
    assemble_coordinates(ctx, s, parts, inverse)
}

/// A proof's coordinates (PORT4 G15a): the stored inverse checked against the expanded basis's matrix, θ's relation
/// recomputed and checked; nothing is inverted.
pub fn proof_coordinates(ctx: &mut Ctx, s: &CurveSetting<'_>, inverse: Matrix<Element>) -> Res<CurveCoordinates> {
    let parts = power_basis(ctx, s)?;
    assemble_coordinates(ctx, s, parts, inverse)
}

/// The checks of TypeScript's `verifyAlgebraicCurveCoordinatesWithin`, given the coordinate matrix.
fn check_coordinates(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &CurveCoordinates,
    matrix: &Matrix<Element>,
) -> Res<()> {
    let big = s.owner.dimension()?;
    let d = s.constant_powers()?.len();
    let n = curve.degree;
    demand(
        n > 0 && n * d == big && curve.basis.len() == n && curve.expanded.len() == big,
        Code::VerificationFailed,
        "curve degree over complete constants",
    )?;
    let qx = s.qx();
    let product = multiply(ctx, qx, matrix, &curve.inverse, big)?;
    for (i, row) in product.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            let expected = if i == j { qx.one() } else { qx.zero() };
            demand(*v == expected, Code::VerificationFailed, "matrix inverse coverage")?;
        }
    }
    let theta = s.primitive()?;
    let mut power = s.owner.one();
    for b in &curve.basis {
        demand(*b == power, Code::VerificationFailed, "curve primitive basis")?;
        power = s.owner.mul(ctx, &power, theta)?;
    }
    let f = &s.scalar;
    demand(
        curve.relation.len() == n + 1 && curve.relation[n] == f.one(),
        Code::VerificationFailed,
        "curve monic defining relation",
    )?;
    let mut residual = power;
    for (c, b) in curve.relation.iter().zip(&curve.basis) {
        let v = s.scalar_native(ctx, c)?;
        let t = s.owner.mul(ctx, &v, b)?;
        residual = s.owner.add(ctx, &residual, &t)?;
    }
    demand(
        s.owner.is_zero(&residual),
        Code::VerificationFailed,
        "curve exact defining relation",
    )
}

/// TypeScript's `verifyAlgebraicCurveCoordinatesWithin`: the expanded basis, the inverse, the power basis, the monic
/// relation and the native basis's coverage (each tower basis element converted there and back).
pub fn verify_coordinates(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &CurveCoordinates) -> Res<()> {
    let expanded = expanded_basis(ctx, s, &curve.basis)?;
    demand(
        expanded == curve.expanded,
        Code::VerificationFailed,
        "curve expanded basis coverage",
    )?;
    let matrix = coordinate_matrix(ctx, s, &expanded)?;
    check_coordinates(ctx, s, curve, &matrix)?;
    for b in s.owner.basis(ctx)? {
        let values = s.coordinates(ctx, curve, &b)?;
        let back = s.native(ctx, curve, &values)?;
        demand(back == b, Code::VerificationFailed, "curve native basis coverage")?;
    }
    Ok(())
}

// ---- The chart orders (TypeScript's `AlgebraicCurveOrder`). ----

/// One chart's order over C\[x\] or C\[u\] (TypeScript's `AlgebraicCurveOrder`).
#[derive(Clone, Debug)]
pub struct CurveOrder {
    /// Whether this is the infinity chart (C\[u\], x = 1/u).
    pub infinity: bool,
    /// The order's lattice in the chart's coordinates.
    pub lattice: Lattice<CurveConstant>,
    /// For each basis element e_a, entry (i, b) is the i-th coordinate of e_a·e_b.
    pub multiplication: Vec<PolyMatrix<CurveConstant>>,
    /// Tr(e_j).
    pub traces: Vec<Poly<CurveConstant>>,
    /// Tr(e_i·e_j).
    pub gram: Matrix<CurveScalar>,
    /// The trace form's inverse.
    pub trace_inverse: Matrix<CurveScalar>,
    /// The discriminant det(Tr(e_i·e_j)).
    pub discriminant: Poly<CurveConstant>,
}

/// An algebraic curve over its exact constants (TypeScript's native `AlgebraicCurveView` evidence).
#[derive(Clone, Debug)]
pub struct AlgebraicCurve {
    /// The C(x) coordinates.
    pub coordinates: CurveCoordinates,
    /// The finite chart's order.
    pub finite: CurveOrder,
    /// The infinity chart's order.
    pub infinity: CurveOrder,
}

impl<'a> CurveSetting<'a> {
    /// The chart field of an order.
    pub fn chart_of(&self, infinity: bool) -> &CurveField<'a> {
        if infinity { &self.chart } else { &self.scalar }
    }

    /// x ↔ 1/u between C(x) and C(u) (TypeScript's `reciprocalCurveScalar`).
    pub fn reciprocal(&self, ctx: &mut Ctx, target: &CurveField<'a>, v: &CurveScalar) -> Res<CurveScalar> {
        alg_lattice::reciprocal(ctx, target, v)
    }

    /// The element of K with these order-chart coordinates (TypeScript's `curveOrderNative`).
    pub fn order_native(
        &self,
        ctx: &mut Ctx,
        curve: &CurveCoordinates,
        infinity: bool,
        vector: &[CurveScalar],
    ) -> Res<Alg<Element>> {
        let mut values = Vec::with_capacity(vector.len());
        for v in vector {
            values.push(if infinity {
                self.reciprocal(ctx, &self.scalar, v)?
            } else {
                v.clone()
            });
        }
        self.native(ctx, curve, &values)
    }

    /// A value's coordinates in an order's lattice basis (TypeScript's `curveOrderCoordinates`).
    pub fn order_coordinates(
        &self,
        ctx: &mut Ctx,
        curve: &CurveCoordinates,
        order: &CurveOrder,
        value: &Alg<Element>,
    ) -> Res<Vec<CurveScalar>> {
        self.lattice_coordinates(ctx, curve, order.infinity, &order.lattice, value)
    }

    fn lattice_coordinates(
        &self,
        ctx: &mut Ctx,
        curve: &CurveCoordinates,
        infinity: bool,
        lattice: &Lattice<CurveConstant>,
        value: &Alg<Element>,
    ) -> Res<Vec<CurveScalar>> {
        let mut vector = self.coordinates(ctx, curve, value)?;
        if infinity {
            for v in vector.iter_mut() {
                *v = self.reciprocal(ctx, &self.chart, v)?;
            }
        }
        alg_lattice::coordinates(ctx, &self.rules, self.chart_of(infinity), lattice, &vector)
    }

    /// θ's trace over C(x) of a value, from Newton's identities on θ's relation (TypeScript's `newtonTrace`).
    fn newton_trace(&self, ctx: &mut Ctx, curve: &CurveCoordinates, value: &Alg<Element>) -> Res<CurveScalar> {
        let f = &self.scalar;
        let n = curve.degree;
        let relation = &curve.relation;
        let vector = self.coordinates(ctx, curve, value)?;
        ctx.allocate(n as u64)?;
        let mut sums = Vec::with_capacity(n);
        sums.push(f.of_integer(ctx, &BigInt::from(n as u64))?);
        for k in 1..n {
            let kk = f.of_integer(ctx, &BigInt::from(k as u64))?;
            let mut sum = f.mul(ctx, &kk, &relation[n - k])?;
            for j in 1..k {
                let t = f.mul(ctx, &relation[n - j], &sums[k - j])?;
                sum = f.add(ctx, &sum, &t)?;
            }
            sums.push(f.neg(ctx, &sum)?);
        }
        let mut out = f.zero();
        for (v, s) in vector.iter().zip(&sums) {
            let t = f.mul(ctx, v, s)?;
            out = f.add(ctx, &out, &t)?;
        }
        Ok(out)
    }
}

fn polynomial_coordinate(f: &CurveField<'_>, v: &CurveScalar) -> Res<Poly<CurveConstant>> {
    demand(
        v.denominator().degree() == 0,
        Code::VerificationFailed,
        "curve order polynomial coordinate",
    )?;
    let _ = f;
    Ok(v.numerator().clone())
}

/// The rows spanning an order in the chart's coordinates (TypeScript's `orderSources`).
fn order_sources(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &CurveCoordinates,
    model: &IntegralModel,
    order: &Order,
) -> Res<Matrix<CurveScalar>> {
    let qx = s.qx();
    let base = model.base();
    let convert = |ctx: &mut Ctx, v: &Element| -> Res<Element> {
        if model.infinity {
            base.reciprocal(ctx, v)
        } else {
            Ok(v.clone())
        }
    };
    let qr = qx_ring()?;
    let common = qx_value(ctx, base, &model.denominators.common, &qr.one())?;
    let scale = convert(ctx, &common)?;
    let scale = s.rational_native(ctx, scale)?;
    let beta = s
        .owner
        .mul(ctx, &scale, &s.native_constants()?.presentation.primitive)?;
    let n = order.basis.len();
    ctx.allocate((n * curve.basis.len()) as u64)?;
    let chart = s.chart_of(model.infinity);
    let mut rows = Vec::with_capacity(n);
    for j in 0..n {
        let mut value = s.owner.zero();
        let mut power = s.owner.one();
        for row in &order.basis {
            let coefficient = convert(ctx, &row[j])?;
            let v = s.rational_native(ctx, coefficient)?;
            let t = s.owner.mul(ctx, &v, &power)?;
            value = s.owner.add(ctx, &value, &t)?;
            power = s.owner.mul(ctx, &power, &beta)?;
        }
        let mut vector = s.coordinates(ctx, curve, &value)?;
        if model.infinity {
            for v in vector.iter_mut() {
                *v = s.reciprocal(ctx, chart, v)?;
            }
        }
        rows.push(vector);
    }
    let _ = qx;
    Ok(rows)
}

/// The tables of an order lattice (TypeScript's `tables`).
type Tables = (
    Vec<PolyMatrix<CurveConstant>>,
    Vec<Poly<CurveConstant>>,
    Matrix<CurveScalar>,
);

fn tables(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &CurveCoordinates,
    infinity: bool,
    lattice: &Lattice<CurveConstant>,
) -> Res<Tables> {
    let f = s.chart_of(infinity);
    let r = &f.ring;
    let n = curve.degree;
    ctx.allocate((n * n * n + n * n + n) as u64)?;
    let mut native = Vec::with_capacity(n);
    for row in &lattice.basis {
        native.push(s.order_native(ctx, curve, infinity, row)?);
    }
    let mut multiplication = Vec::with_capacity(n);
    for a in &native {
        let mut columns = Vec::with_capacity(n);
        for b in &native {
            let product = s.owner.mul(ctx, a, b)?;
            columns.push(s.lattice_coordinates(ctx, curve, infinity, lattice, &product)?);
        }
        let mut matrix = Vec::with_capacity(n);
        for i in 0..n {
            let mut row = Vec::with_capacity(n);
            for column in &columns {
                row.push(polynomial_coordinate(f, &column[i])?);
            }
            matrix.push(row);
        }
        multiplication.push(matrix);
    }
    let mut traces = Vec::with_capacity(n);
    for (j, v) in native.iter().enumerate() {
        let mut trace = r.zero();
        for (i, row) in multiplication[j].iter().enumerate() {
            trace = r.add(ctx, &trace, &row[i])?;
        }
        let independent = s.newton_trace(ctx, curve, v)?;
        let expected = if infinity {
            s.reciprocal(ctx, f, &independent)?
        } else {
            independent
        };
        demand(
            f.from_poly(trace.clone()) == expected,
            Code::VerificationFailed,
            "curve independent trace",
        )?;
        traces.push(trace);
    }
    let mut gram = Vec::with_capacity(n);
    for i in 0..n {
        let mut row = Vec::with_capacity(n);
        for m in &multiplication {
            let mut sum = r.zero();
            for (k, t) in traces.iter().enumerate() {
                let p = r.mul(ctx, &m[k][i], t)?;
                sum = r.add(ctx, &sum, &p)?;
            }
            row.push(f.from_poly(sum));
        }
        gram.push(row);
    }
    Ok((multiplication, traces, gram))
}

/// An order's tables, trace form, inverse and discriminant from its lattice (TypeScript's
/// `constructCurveOrderFromLatticeWithin`).
pub fn order_from_lattice(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &CurveCoordinates,
    infinity: bool,
    lattice: Lattice<CurveConstant>,
) -> Res<CurveOrder> {
    let f = s.chart_of(infinity);
    let (multiplication, traces, gram) = tables(ctx, s, curve, infinity, &lattice)?;
    let Some((trace_inverse, determinant)) = invert_determinant(ctx, f, &gram)? else {
        return fail(Code::VerificationFailed, "curve separable trace form");
    };
    let discriminant = polynomial_coordinate(f, &determinant)?;
    Ok(CurveOrder {
        infinity,
        lattice,
        multiplication,
        traces,
        gram,
        trace_inverse,
        discriminant,
    })
}

fn chart_order(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &CurveCoordinates, infinity: bool) -> Res<CurveOrder> {
    let k = s.native_constants()?;
    let (model, closure) = if infinity {
        (&k.infinity, &k.infinity_closure)
    } else {
        (&k.finite, &k.finite_closure)
    };
    let sources = order_sources(ctx, s, curve, model, &closure.maximal)?;
    let lattice = alg_lattice::lattice(ctx, &s.rules, s.chart_of(infinity), &sources, curve.degree)?;
    order_from_lattice(ctx, s, curve, infinity, lattice)
}

/// The curve of a certified constant field (TypeScript's `certifyAlgebraicCurveWithin`), each step checked once.
pub fn certify_curve(ctx: &mut Ctx, s: &CurveSetting<'_>) -> Res<AlgebraicCurve> {
    ctx.producer("certify_curve")?;
    let coordinates = construct_coordinates(ctx, s)?;
    let finite = chart_order(ctx, s, &coordinates, false)?;
    let infinity = chart_order(ctx, s, &coordinates, true)?;
    Ok(AlgebraicCurve {
        coordinates,
        finite,
        infinity,
    })
}

/// TypeScript's `verifyCurveOrderTablesWithin`: the tables, the trace form, its inverse and the discriminant recomputed.
pub fn verify_order_tables(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &CurveCoordinates,
    infinity: bool,
    order: &CurveOrder,
) -> Res<()> {
    demand(
        order.infinity == infinity,
        Code::DomainMismatch,
        "curve order constant/chart binding",
    )?;
    let f = s.chart_of(infinity);
    let (multiplication, traces, gram) = tables(ctx, s, curve, infinity, &order.lattice)?;
    demand(
        order.multiplication.len() == curve.degree && order.traces.len() == curve.degree,
        Code::VerificationFailed,
        "curve order table coverage",
    )?;
    demand(
        order.multiplication == multiplication && order.traces == traces,
        Code::VerificationFailed,
        "curve order multiplication/trace",
    )?;
    demand(order.gram == gram, Code::VerificationFailed, "curve trace pairing")?;
    let n = gram.len();
    let product = multiply(ctx, f, &gram, &order.trace_inverse, n)?;
    for (i, row) in product.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            let expected = if i == j { f.one() } else { f.zero() };
            demand(*v == expected, Code::VerificationFailed, "matrix inverse coverage")?;
        }
    }
    let Some((_, determinant)) = invert_determinant(ctx, f, &gram)? else {
        return fail(Code::VerificationFailed, "curve separable trace form");
    };
    demand(
        polynomial_coordinate(f, &determinant)? == order.discriminant,
        Code::VerificationFailed,
        "curve discriminant",
    )
}

/// TypeScript's `verifyAlgebraicCurveWithin` for a native curve: the coordinates, both orders' lattices against their
/// sources, and their tables. G8's certification is checked by its own verifier.
pub fn verify_curve(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve) -> Res<()> {
    verify_coordinates(ctx, s, &curve.coordinates)?;
    for (infinity, order) in [(false, &curve.finite), (true, &curve.infinity)] {
        demand(
            order.infinity == infinity && order.lattice.dimension == curve.coordinates.degree,
            Code::DomainMismatch,
            "curve order chart",
        )?;
        let k = s.native_constants()?;
        let (model, closure) = if infinity {
            (&k.infinity, &k.infinity_closure)
        } else {
            (&k.finite, &k.finite_closure)
        };
        let sources = order_sources(ctx, s, &curve.coordinates, model, &closure.maximal)?;
        alg_lattice::verify_lattice(
            ctx,
            &s.rules,
            s.chart_of(infinity),
            &sources,
            curve.coordinates.degree,
            &order.lattice,
        )?;
        verify_order_tables(ctx, s, &curve.coordinates, infinity, order)?;
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests;
