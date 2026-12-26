// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L8 (PORT4 G2b): factorization over a tower's field by Trager's norms, and the levels over algebraic fields that
//! need it (ports of `core/algebraic-factorization.ts` and of `constructAlgebraicExtension` above height zero).
//!
//! TypeScript's route, kept (owner decision, 2026-12-09), which fixes its factors and their order: the square-free
//! components of the input; for each, the first shift s = 0, 1, 2, … for which the norm N of c(x − sα) is
//! square-free; N's factors one height below (recursively, down to the base field's own ordered factorization); and
//! for each factor F_j the monic GCD of c(x − sα) and F_j, shifted back. Every step runs on the stronger machinery:
//! norms by proven points ([`crate::nf_norm`]), GCDs over number fields by the modular GCD ([`crate::nf_gcd`]), over
//! extensions of Q(x) by the extended Euclidean algorithm, over extensions of the symbolic constants by the sparse
//! modular GCD ([`crate::sc_gcd`], 9A G2a). The norm's square-freeness is that same GCD of N and N′
//! (PORT4 G4b1): over number fields one prime's Bézout identity certifies GCD one, where the exact Euclidean identity
//! over Q took minutes at degree 96. The shift 0 is skipped when c lies over the field below and the top degree d is
//! at least two: its norm is then c^d, so TypeScript rejects it too.
//!
//! The evidence is Rust's own and the checker needs no factoring: each factor is irreducible by Trager's lemma (N
//! square-free and F_j irreducible make gcd(c(x − sα), F_j) irreducible), the factors are distinct, and the unit
//! times their powers is the input; by unique factorization that is the factorization.

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::algebraic::{
    Alg, AlgebraicBase, AlgebraicField, AlgebraicTower, Deferred, Irreducibility, RationalFunctions,
};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, RationalField, Ring};
use crate::mv_factor::{RationalFactorEvidence, factor_rational_evidence, verify_rational_factorization};
use crate::nf_gcd::{GcdBound, GcdKind, NumberFieldGcd, number_field_gcd, verify_number_field_gcd};
use crate::nf_norm::{produce_norm, verify_norm};
use crate::nf_proof::{AlgebraicFactorization, FactorRoute, GcdWitness, Resultant, TragerComponent};
use crate::nf_resultant::{
    direct_resultant, number_field_resultant, schoolbook, verify_number_field_resultant, verify_resultant,
};
use crate::poly::{Poly, PolyRing, divide, extended_gcd, monic};
use crate::quotient::verify_bezout;
use crate::rational::Rational;
use crate::square_free::square_free;
use crate::tower::Element;
use crate::tower_factor::{TowerFactorization, factor_tower_polynomial, verify_tower_factorization};

/// A tower element's polynomial.
type P<E> = Poly<Alg<E>>;

/// A monic GCD with its witness.
pub type Witnessed<E> = (Poly<E>, GcdWitness<E>);

/// The factorization over a tower's field, with the base's evidence type.
pub type Factorization<B> = AlgebraicFactorization<Alg<<B as Ring>::E>, <B as AlgebraicBase>::Evidence>;

/// What Trager's factorization needs from the base field: its own ordered factorization, scalar resultants one
/// height below, and GCDs at a height.
pub trait TragerBase: AlgebraicBase {
    /// TypeScript's base factorization (`factorRecursivePolynomial`) of a nonzero polynomial, as evidence.
    fn base_factor(&self, ctx: &mut Ctx, ring: &PolyRing<Self>, p: &Poly<Self::E>) -> Res<Self::Evidence>;
    /// [`Self::base_factor`] of a polynomial Trager's factorization has proved square-free (a norm whose GCD with its
    /// derivative is one, checked with the factorization): a base may skip its own square-free step, with the same
    /// evidence (9A G2a: the symbolic constants do). By default, [`Self::base_factor`].
    fn base_factor_square_free(&self, ctx: &mut Ctx, ring: &PolyRing<Self>, p: &Poly<Self::E>) -> Res<Self::Evidence> {
        self.base_factor(ctx, ring, p)
    }
    /// The unit and the factors the evidence records.
    #[allow(clippy::type_complexity)]
    fn base_factors(
        &self,
        ctx: &mut Ctx,
        ring: &PolyRing<Self>,
        e: &Self::Evidence,
    ) -> Res<(Self::E, Vec<(Poly<Self::E>, u64)>)>;
    /// Checks base evidence for `p`.
    fn verify_base(&self, ctx: &mut Ctx, ring: &PolyRing<Self>, p: &Poly<Self::E>, e: &Self::Evidence) -> Res<()>;
    /// A scalar resultant over a field of the tower.
    fn resultant<'t>(
        ctx: &mut Ctx,
        r: &PolyRing<AlgebraicField<'t, Self>>,
        a: &P<Self::E>,
        b: &P<Self::E>,
    ) -> Res<Resultant<Alg<Self::E>>>;
    /// Checks a scalar resultant.
    fn check_resultant<'t>(
        ctx: &mut Ctx,
        r: &PolyRing<AlgebraicField<'t, Self>>,
        a: &P<Self::E>,
        b: &P<Self::E>,
        proof: &Resultant<Alg<Self::E>>,
    ) -> Res<()>;
    /// The monic GCD of two nonzero polynomials over a field of the tower, with its witness.
    fn gcd<'t>(
        ctx: &mut Ctx,
        r: &PolyRing<AlgebraicField<'t, Self>>,
        a: &P<Self::E>,
        b: &P<Self::E>,
    ) -> Res<Witnessed<Alg<Self::E>>>;
    /// Checks a GCD witness.
    fn check_gcd<'t>(
        ctx: &mut Ctx,
        r: &PolyRing<AlgebraicField<'t, Self>>,
        a: &P<Self::E>,
        b: &P<Self::E>,
        g: &P<Self::E>,
        witness: &GcdWitness<Alg<Self::E>>,
    ) -> Res<()>;
}

/// The extended Euclidean GCD with its Bézout witness (TypeScript's `extendedGcd`).
pub(crate) fn bezout_gcd<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    a: &Poly<F::E>,
    b: &Poly<F::E>,
) -> Res<Witnessed<F::E>> {
    let e = extended_gcd(ctx, r, a, b)?;
    Ok((e.gcd.clone(), GcdWitness::Bezout(e)))
}

/// s·a + t·b = g, g monic and dividing both: g is the GCD.
pub(crate) fn check_bezout_gcd<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    a: &Poly<F::E>,
    b: &Poly<F::E>,
    g: &Poly<F::E>,
    witness: &GcdWitness<F::E>,
) -> Res<()> {
    let GcdWitness::Bezout(e) = witness else {
        return fail(Code::VerificationFailed, "Bezout GCD witness");
    };
    demand(
        e.gcd == *g && r.leading(g)? == r.base.one(),
        Code::VerificationFailed,
        "monic GCD witness",
    )?;
    verify_bezout(ctx, r, a, b, e)?;
    for p in [a, b] {
        demand(
            divide(ctx, r, p, g)?.remainder.is_zero(),
            Code::VerificationFailed,
            "GCD divides its inputs",
        )?;
    }
    Ok(())
}

impl TragerBase for RationalField {
    fn base_factor(&self, ctx: &mut Ctx, ring: &PolyRing<Self>, p: &Poly<Rational>) -> Res<RationalFactorEvidence> {
        match factor_rational_evidence(ctx, ring, p)? {
            Some(e) => Ok(e),
            None => fail(Code::VerificationFailed, "nonzero base factorization"),
        }
    }
    fn base_factors(
        &self,
        _: &mut Ctx,
        _: &PolyRing<Self>,
        e: &RationalFactorEvidence,
    ) -> Res<(Rational, Vec<(Poly<Rational>, u64)>)> {
        Ok((e.factorization.unit.clone(), e.factorization.factors.clone()))
    }
    fn verify_base(
        &self,
        ctx: &mut Ctx,
        ring: &PolyRing<Self>,
        p: &Poly<Rational>,
        e: &RationalFactorEvidence,
    ) -> Res<()> {
        verify_rational_factorization(ctx, ring, p, e)
    }
    fn resultant<'t>(
        ctx: &mut Ctx,
        r: &PolyRing<AlgebraicField<'t, Self>>,
        a: &P<Rational>,
        b: &P<Rational>,
    ) -> Res<Resultant<Alg<Rational>>> {
        number_field_resultant(ctx, r, a, b)
    }
    fn check_resultant<'t>(
        ctx: &mut Ctx,
        r: &PolyRing<AlgebraicField<'t, Self>>,
        a: &P<Rational>,
        b: &P<Rational>,
        proof: &Resultant<Alg<Rational>>,
    ) -> Res<()> {
        verify_number_field_resultant(ctx, r, a, b, proof)
    }
    fn gcd<'t>(
        ctx: &mut Ctx,
        r: &PolyRing<AlgebraicField<'t, Self>>,
        a: &P<Rational>,
        b: &P<Rational>,
    ) -> Res<Witnessed<Alg<Rational>>> {
        let g = number_field_gcd(ctx, r, a, b)?;
        let Some(bound) = g.bound else {
            return bezout_gcd(ctx, r, a, b);
        };
        Ok((
            g.gcd,
            GcdWitness::Modular {
                quotient_a: g.quotient_a,
                quotient_b: g.quotient_b,
                prime: bound.prime,
                trial: bound.trial,
                images: [bound.gcd, bound.s, bound.t],
            },
        ))
    }
    fn check_gcd<'t>(
        ctx: &mut Ctx,
        r: &PolyRing<AlgebraicField<'t, Self>>,
        a: &P<Rational>,
        b: &P<Rational>,
        g: &P<Rational>,
        witness: &GcdWitness<Alg<Rational>>,
    ) -> Res<()> {
        let GcdWitness::Modular {
            quotient_a,
            quotient_b,
            prime,
            trial,
            images,
        } = witness
        else {
            return check_bezout_gcd(ctx, r, a, b, g, witness);
        };
        let [gcd, s, t] = images.clone();
        let proof = NumberFieldGcd {
            kind: GcdKind::Modular,
            input_a: a.clone(),
            input_b: b.clone(),
            gcd: g.clone(),
            quotient_a: quotient_a.clone(),
            quotient_b: quotient_b.clone(),
            bound: Some(GcdBound {
                prime: *prime,
                trial: *trial,
                gcd,
                s,
                t,
            }),
        };
        verify_number_field_gcd(ctx, r, a, b, &proof)
    }
}

impl TragerBase for RationalFunctions {
    fn base_factor(&self, ctx: &mut Ctx, _: &PolyRing<Self>, p: &Poly<Element>) -> Res<TowerFactorization> {
        match factor_tower_polynomial(ctx, self.tower(), 1, p.coefficients())? {
            Some(e) => Ok(e),
            None => fail(Code::VerificationFailed, "nonzero base factorization"),
        }
    }
    fn base_factors(
        &self,
        ctx: &mut Ctx,
        ring: &PolyRing<Self>,
        e: &TowerFactorization,
    ) -> Res<(Element, Vec<(Poly<Element>, u64)>)> {
        let mut factors = Vec::with_capacity(e.factors.len());
        for (f, m) in &e.factors {
            factors.push((ring.make(ctx, f.clone())?, *m));
        }
        Ok((e.unit.clone(), factors))
    }
    fn verify_base(&self, ctx: &mut Ctx, _: &PolyRing<Self>, p: &Poly<Element>, e: &TowerFactorization) -> Res<()> {
        verify_tower_factorization(ctx, self.tower(), 1, p.coefficients(), e)
    }
    fn resultant<'t>(
        ctx: &mut Ctx,
        r: &PolyRing<AlgebraicField<'t, Self>>,
        a: &P<Element>,
        b: &P<Element>,
    ) -> Res<Resultant<Alg<Element>>> {
        direct_resultant(ctx, r, a, b)
    }
    fn check_resultant<'t>(
        ctx: &mut Ctx,
        r: &PolyRing<AlgebraicField<'t, Self>>,
        a: &P<Element>,
        b: &P<Element>,
        proof: &Resultant<Alg<Element>>,
    ) -> Res<()> {
        verify_resultant(ctx, r, a, b, proof, &mut schoolbook(r))
    }
    fn gcd<'t>(
        ctx: &mut Ctx,
        r: &PolyRing<AlgebraicField<'t, Self>>,
        a: &P<Element>,
        b: &P<Element>,
    ) -> Res<Witnessed<Alg<Element>>> {
        bezout_gcd(ctx, r, a, b)
    }
    fn check_gcd<'t>(
        ctx: &mut Ctx,
        r: &PolyRing<AlgebraicField<'t, Self>>,
        a: &P<Element>,
        b: &P<Element>,
        g: &P<Element>,
        witness: &GcdWitness<Alg<Element>>,
    ) -> Res<()> {
        check_bezout_gcd(ctx, r, a, b, g, witness)
    }
}

/// Whether every coefficient lies in the field one height below (its element is constant in the top generator).
pub fn over_the_field_below<E>(p: &P<E>) -> bool {
    p.coefficients().iter().all(|c| match c {
        Alg::Base(_) => true,
        Alg::Ext(q) => q.degree() <= 0,
    })
}

/// p(x + shift) (TypeScript's `translatePolynomial`).
pub fn translate<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, p: &Poly<F::E>, shift: &F::E) -> Res<Poly<F::E>> {
    let z = r.make(ctx, vec![shift.clone(), r.base.one()])?;
    let mut out = r.zero();
    for c in p.coefficients().iter().rev() {
        ctx.tick(1)?;
        out = r.mul(ctx, &out, &z)?;
        let constant = r.constant(ctx, c.clone())?;
        out = r.add(ctx, &out, &constant)?;
    }
    Ok(out)
}

/// s·α_h for an integer s (negative for the forward shift).
pub fn shift_element<B: AlgebraicBase>(ctx: &mut Ctx, k: &AlgebraicField<'_, B>, s: i64) -> Res<Alg<B::E>> {
    let alpha = k.generator(ctx)?;
    let n = k.of_integer(ctx, &BigInt::from(s))?;
    k.mul(ctx, &n, &alpha)
}

/// A polynomial over height h − 1 as one over height h.
fn lift<B: AlgebraicBase>(ctx: &mut Ctx, tower: &AlgebraicTower<B>, h: usize, f: &P<B::E>) -> Res<P<B::E>> {
    let k = tower.field(h)?;
    let mut cs = Vec::with_capacity(f.coefficients().len());
    for c in f.coefficients() {
        cs.push(k.embed(ctx, c.clone())?);
    }
    tower.ring(h, "x")?.make(ctx, cs)
}

/// The base values of a polynomial over height 0, and back.
fn to_base<E: Clone>(p: &P<E>) -> Res<Vec<E>> {
    p.coefficients()
        .iter()
        .map(|c| match c {
            Alg::Base(v) => Ok(v.clone()),
            Alg::Ext(_) => fail(Code::DomainMismatch, "algebraic element owner"),
        })
        .collect()
}

/// The factorization of a nonzero polynomial over the field of height h; `None` for zero (TypeScript's
/// `factorAlgebraicPolynomial`, route and order included).
pub fn factor<B: TragerBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    input: &P<B::E>,
) -> Res<Option<Factorization<B>>> {
    factor_with(ctx, tower, h, input, false)
}

/// [`factor`], told whether the input is a norm proved square-free (then the base factorization at height 0 may skip
/// its square-free step).
fn factor_with<B: TragerBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    input: &P<B::E>,
    proved_square_free: bool,
) -> Res<Option<Factorization<B>>> {
    ctx.producer("factor_algebraic")?;
    let k = tower.field(h)?;
    let r = tower.ring(h, "x")?;
    for c in input.coefficients() {
        k.check(c)?;
    }
    if input.is_zero() {
        return Ok(None);
    }
    let unit = r.leading(input)?;
    let empty = |route, unit, factors| AlgebraicFactorization {
        route,
        unit,
        factors,
        base: None,
        components: Vec::new(),
        rest: None,
    };
    if input.degree() <= 1 {
        let factors = if input.degree() == 0 {
            Vec::new()
        } else {
            vec![(monic(ctx, &r, input)?, 1)]
        };
        return Ok(Some(empty(FactorRoute::Linear, unit, factors)));
    }
    if h == 0 {
        let base = PolyRing::new(tower.base().clone(), "x")?;
        let p = base.make(ctx, to_base(input)?)?;
        let evidence = if proved_square_free {
            tower.base().base_factor_square_free(ctx, &base, &p)?
        } else {
            tower.base().base_factor(ctx, &base, &p)?
        };
        let (unit, factors) = tower.base().base_factors(ctx, &base, &evidence)?;
        let mut lifted = Vec::with_capacity(factors.len());
        for (f, m) in factors {
            let cs = f.coefficients().iter().cloned().map(Alg::Base).collect();
            lifted.push((r.make(ctx, cs)?, m));
        }
        let mut out = empty(FactorRoute::Base, Alg::Base(unit), lifted);
        out.base = Some(evidence);
        return Ok(Some(out));
    }
    let below = tower.ring(h - 1, "x")?;
    let decomposition = square_free(ctx, &r, input)?;
    let (mut factors, mut components) = (Vec::new(), Vec::new());
    for part in &decomposition.factors {
        let mut s = u64::from(k.degree()? >= 2 && over_the_field_below(&part.factor));
        loop {
            ctx.tick(1)?;
            let back = shift_element(ctx, &k, s as i64)?;
            let forward = k.neg(ctx, &back)?;
            let shifted = translate(ctx, &r, &part.factor, &forward)?;
            let norm = produce_norm(ctx, tower, h, &shifted, &mut |c, ring, a, b| {
                B::resultant(c, ring, a, b)
            })?;
            let derivative = below.derivative(ctx, &norm.value)?;
            let (common, separable) = B::gcd(ctx, &below, &norm.value, &derivative)?;
            if common != below.one() {
                s += 1;
                continue;
            }
            let Some(parent) = factor_with(ctx, tower, h - 1, &norm.value, true)? else {
                return fail(Code::VerificationFailed, "nonzero square-free norm");
            };
            let mut gcds = Vec::with_capacity(parent.factors.len());
            for (f, _) in &parent.factors {
                let lifted = lift(ctx, tower, h, f)?;
                let (g, witness) = B::gcd(ctx, &r, &shifted, &lifted)?;
                factors.push((translate(ctx, &r, &g, &back)?, part.multiplicity));
                gcds.push((g, witness));
            }
            components.push(TragerComponent {
                polynomial: part.factor.clone(),
                multiplicity: part.multiplicity,
                shift: s,
                norm,
                separable,
                parent: Box::new(parent),
                gcds,
            });
            break;
        }
    }
    let mut out = empty(FactorRoute::Algebraic, decomposition.scalar, factors);
    out.components = components;
    Ok(Some(out))
}

/// Checks a factorization without factoring.
pub fn verify_factorization<B: TragerBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    input: &P<B::E>,
    f: &Factorization<B>,
) -> Res<()> {
    let k = tower.field(h)?;
    let r = tower.ring(h, "x")?;
    demand(
        !input.is_zero() && r.leading(input)? == f.unit,
        Code::VerificationFailed,
        "factorization unit",
    )?;
    // The unit times the factors' powers is the input; the factors are monic, nonconstant and distinct.
    let mut product = r.constant(ctx, f.unit.clone())?;
    for (i, (p, m)) in f.factors.iter().enumerate() {
        demand(
            p.degree() > 0 && r.leading(p)? == k.one() && *m > 0 && !f.factors[..i].iter().any(|(q, _)| q == p),
            Code::VerificationFailed,
            "distinct monic factors",
        )?;
        let power = r.power(ctx, p, *m)?;
        product = r.mul(ctx, &product, &power)?;
    }
    demand(product == *input, Code::VerificationFailed, "factorization product")?;
    match f.route {
        FactorRoute::Linear => demand(
            input.degree() <= 1,
            Code::VerificationFailed,
            "linear factorization route",
        ),
        FactorRoute::Base => {
            demand(h == 0, Code::VerificationFailed, "base factorization route")?;
            let Some(evidence) = &f.base else {
                return fail(Code::VerificationFailed, "base factorization evidence");
            };
            let base = PolyRing::new(tower.base().clone(), "x")?;
            let p = base.make(ctx, to_base(input)?)?;
            tower.base().verify_base(ctx, &base, &p, evidence)?;
            let (_, factors) = tower.base().base_factors(ctx, &base, evidence)?;
            let same = factors.len() == f.factors.len()
                && factors
                    .iter()
                    .zip(&f.factors)
                    .all(|((a, m), (b, n))| m == n && to_base(b).ok().as_deref() == Some(a.coefficients()));
            demand(same, Code::VerificationFailed, "base factors")
        }
        FactorRoute::Algebraic => verify_components(ctx, tower, h, f),
        FactorRoute::Deflated => verify_deflated(ctx, tower, h, f),
    }
}

/// The deflated route: every listed factor is linear (irreducible) or one of the rest's factors with its
/// multiplicity, every rest factor is listed, and the rest's evidence checks for its own input (its unit times its
/// factors' powers). With the listed factors distinct and multiplying to the input, that is the factorization.
fn verify_deflated<B: TragerBase>(ctx: &mut Ctx, tower: &AlgebraicTower<B>, h: usize, f: &Factorization<B>) -> Res<()> {
    let listed = |p: &P<B::E>, m: u64, rest: Option<&Factorization<B>>| {
        p.degree() == 1 || rest.is_some_and(|e| e.factors.iter().any(|(q, n)| q == p && *n == m))
    };
    let rest = f.rest.as_deref();
    for (p, m) in &f.factors {
        demand(
            listed(p, *m, rest),
            Code::VerificationFailed,
            "deflated factor coverage",
        )?;
    }
    let Some(rest) = rest else {
        return Ok(());
    };
    for pair in &rest.factors {
        demand(
            f.factors.contains(pair),
            Code::VerificationFailed,
            "deflated rest coverage",
        )?;
    }
    let r = tower.ring(h, "x")?;
    let mut input = r.constant(ctx, rest.unit.clone())?;
    for (p, m) in &rest.factors {
        let power = r.power(ctx, p, *m)?;
        input = r.mul(ctx, &input, &power)?;
    }
    verify_factorization(ctx, tower, h, &input, rest)
}

fn verify_components<B: TragerBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    f: &Factorization<B>,
) -> Res<()> {
    demand(h >= 1, Code::VerificationFailed, "Trager factorization above the base")?;
    let (k, r, below) = (tower.field(h)?, tower.ring(h, "x")?, tower.ring(h - 1, "x")?);
    let mut listed = f.factors.iter();
    for c in &f.components {
        let back = shift_element(ctx, &k, c.shift as i64)?;
        let forward = k.neg(ctx, &back)?;
        let shifted = translate(ctx, &r, &c.polynomial, &forward)?;
        verify_norm(ctx, tower, h, &shifted, &c.norm, &mut |ctx, ring, a, b, p| {
            B::check_resultant(ctx, ring, a, b, p)
        })?;
        let derivative = below.derivative(ctx, &c.norm.value)?;
        B::check_gcd(ctx, &below, &c.norm.value, &derivative, &below.one(), &c.separable)?;
        verify_factorization(ctx, tower, h - 1, &c.norm.value, &c.parent)?;
        demand(
            c.parent.factors.len() == c.gcds.len() && c.parent.factors.iter().all(|(_, m)| *m == 1),
            Code::VerificationFailed,
            "norm factor coverage",
        )?;
        for ((parent, _), (g, witness)) in c.parent.factors.iter().zip(&c.gcds) {
            let lifted = lift(ctx, tower, h, parent)?;
            B::check_gcd(ctx, &r, &shifted, &lifted, g, witness)?;
            let factor = translate(ctx, &r, g, &back)?;
            demand(
                listed.next() == Some(&(factor, c.multiplicity)),
                Code::VerificationFailed,
                "norm factor GCD reconstruction",
            )?;
        }
    }
    demand(
        listed.next().is_none(),
        Code::VerificationFailed,
        "complete algebraic factor coverage",
    )
}

/// Extends the tower by `relation` over its top field (TypeScript's `constructAlgebraicExtension` at any height):
/// over an algebraic field the relation's irreducibility is Trager's factorization, checked with the level.
pub fn extend<B: TragerBase>(
    ctx: &mut Ctx,
    tower: &mut AlgebraicTower<B>,
    variable: &str,
    relation: P<B::E>,
) -> Res<()> {
    let h = tower.height();
    if h == 0 || relation.degree() <= 1 {
        return tower.extend(ctx, variable, relation);
    }
    let r = tower.ring(h, variable)?;
    for c in relation.coefficients() {
        tower.field(h)?.check(c)?;
    }
    demand(
        relation.degree() > 0,
        Code::InvalidInput,
        "nonconstant algebraic defining relation required",
    )?;
    let m = monic(ctx, &r, &relation)?;
    let Some(f) = factor(ctx, tower, h, &m)? else {
        return fail(Code::VerificationFailed, "nonzero algebraic relation");
    };
    let single = f.factors.len() == 1 && f.factors[0].1 == 1 && f.factors[0].0 == m;
    demand(single, Code::InvalidInput, "irreducible algebraic relation required")?;
    tower.extend_proven(
        ctx,
        variable,
        relation,
        Irreducibility::Trager(Box::new(f)),
        &mut check_level,
    )
}

/// The check a level's Trager evidence gets (see [`AlgebraicTower::verify_with`]).
pub fn check_level<B: TragerBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    modulus: &P<B::E>,
    evidence: Deferred<'_, B::E, B::Evidence>,
) -> Res<()> {
    let Deferred::Trager(f) = evidence else {
        return fail(Code::Unsupported, "regular extension needs its base change's check");
    };
    verify_factorization(ctx, tower, h - 1, modulus, f)?;
    demand(
        f.factors.len() == 1 && f.factors[0].1 == 1 && f.factors[0].0 == *modulus,
        Code::InvalidInput,
        "irreducible algebraic relation required",
    )
}

#[cfg(test)]
mod tests;
