// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L5 (PORT4 G2a): algebraic extensions of Q and Q(x), and towers of them (port of `core/algebraic-field.ts`).
//!
//! A tower over a base field K is K ⊂ K(α₁) ⊂ … ⊂ K(α₁, …, α_n). Level h is K_{h−1}[α_h]/(m_h) for a monic m_h over
//! the field of height h − 1, admitted only when it is proven irreducible (TypeScript's factorization: one factor of
//! multiplicity one) and separable (one place where its image and its derivative's image are coprime,
//! [`crate::alg_separable`]). An element of height h > 0 is its reduced representative, a polynomial in α_h of degree
//! below deg m_h over the field of height h − 1; height 0 is the base. Representatives are unique, so values and
//! equality are TypeScript's.
//!
//! [`AlgebraicField`] is one height of a tower seen as a field, so PORT1's polynomial algorithms (division, the
//! extended Euclidean algorithm) run over it, as PORT3's `TowerField` does for exponential and logarithmic towers. The
//! height is the problem's, known only at run time, so a tower is one type of any height rather than nested generic
//! fields.
//!
//! Irreducibility over a base field is proven by the base ([`AlgebraicBase`]); over an algebraic level it is Trager's
//! factorization, which PORT4's G2b adds. The construction evidence is Rust's own (G1's decision for factorizations):
//! the base factorization's certificate and the separability witness, both checked by [`AlgebraicTower::verify`].

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::Debug;

use rezanova_bigint::BigInt;

use crate::alg_separable::{SeparableWitness, check_separable, find_separable};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, IntegralDomain, RationalField, Ring};
use crate::finite::PrimeField;
use crate::mv_factor::{RationalFactorEvidence, factor_rational_evidence, verify_rational_factorization};
use crate::nf_proof::AlgebraicFactorization;
use crate::poly::{Poly, PolyRing, divide, extended_gcd, valid_variable};
use crate::rational::Rational;
use crate::tower::{Element, Tower};
use crate::tower_factor::{TowerFactorization, factor_tower_polynomial, verify_tower_factorization};
use crate::tower_field::TowerField;

/// A base field that algebraic extensions sit on, with its proof of irreducibility (TypeScript's `algebraicHeight`
/// admission and the base route of `factorAlgebraicPolynomial`).
pub trait AlgebraicBase: Field + Clone + Debug {
    /// The evidence that a monic polynomial over the base is irreducible.
    type Evidence: Clone + Debug + PartialEq;
    /// The evidence that `monic` (monic, of degree at least two) is irreducible, or `None` when it factors.
    fn prove_irreducible(
        &self,
        ctx: &mut Ctx,
        ring: &PolyRing<Self>,
        monic: &Poly<Self::E>,
    ) -> Res<Option<Self::Evidence>>;
    /// Checks evidence from [`AlgebraicBase::prove_irreducible`] without factoring.
    fn verify_irreducible(
        &self,
        ctx: &mut Ctx,
        ring: &PolyRing<Self>,
        monic: &Poly<Self::E>,
        evidence: &Self::Evidence,
    ) -> Res<()>;
    /// The image of `a` under the base's reciprocal automorphism x → 1/x (PORT4 G8's infinity chart); only Q(x) has
    /// one.
    fn reciprocal(&self, _ctx: &mut Ctx, _a: &Self::E) -> Res<Self::E> {
        fail(Code::DomainMismatch, "reciprocal substitution of the base")
    }
    /// `e` modulo p at the base's point number `point` (Q has none; Q(x) takes x = point; Q(c) the constants' values
    /// [`crate::symbolic_constants::SymbolicConstants::point`]), or `None` where its denominator vanishes there: a ring
    /// homomorphism on the elements whose denominators survive (primitive presentations' square-free images, decision
    /// 29's separability witnesses).
    fn residue(&self, ctx: &mut Ctx, e: &Self::E, fp: &PrimeField, point: u64) -> Res<Option<u64>>;
}

impl AlgebraicBase for RationalField {
    type Evidence = RationalFactorEvidence;
    fn residue(&self, ctx: &mut Ctx, e: &Rational, fp: &PrimeField, _: u64) -> Res<Option<u64>> {
        let den = fp.reduce(ctx, e.denominator())?;
        if den == 0 {
            return Ok(None);
        }
        let num = fp.reduce(ctx, e.numerator())?;
        let inverse = fp.inverse(ctx, &den)?;
        Ok(Some(fp.mul(ctx, &num, &inverse)?))
    }
    fn prove_irreducible(
        &self,
        ctx: &mut Ctx,
        ring: &PolyRing<RationalField>,
        monic: &Poly<Rational>,
    ) -> Res<Option<RationalFactorEvidence>> {
        let Some(evidence) = factor_rational_evidence(ctx, ring, monic)? else {
            return fail(Code::VerificationFailed, "nonzero algebraic relation");
        };
        let f = &evidence.factorization.factors;
        let single = f.len() == 1 && f[0].1 == 1 && f[0].0 == *monic;
        Ok(single.then_some(evidence))
    }
    fn verify_irreducible(
        &self,
        ctx: &mut Ctx,
        ring: &PolyRing<RationalField>,
        monic: &Poly<Rational>,
        evidence: &RationalFactorEvidence,
    ) -> Res<()> {
        verify_rational_factorization(ctx, ring, monic, evidence)?;
        let f = &evidence.factorization.factors;
        demand(
            f.len() == 1 && f[0].1 == 1 && f[0].0 == *monic,
            Code::VerificationFailed,
            "irreducible algebraic relation",
        )
    }
}

/// Q(x) as a base field: PORT3's tower with no monomials, whose field of height one is Q(x) (TypeScript admits Q and
/// Q(x) under algebraic extensions).
#[derive(Clone, Debug)]
pub struct RationalFunctions {
    tower: Tower,
}

impl RationalFunctions {
    /// Q(x).
    pub fn new(ctx: &mut Ctx) -> Res<RationalFunctions> {
        Ok(RationalFunctions {
            tower: Tower::new(ctx, Vec::new())?,
        })
    }

    /// The tower whose height-one field this is.
    pub fn tower(&self) -> &Tower {
        &self.tower
    }

    fn field(&self) -> TowerField<'_> {
        TowerField {
            tower: &self.tower,
            h: 1,
        }
    }
}

impl Ring for RationalFunctions {
    type E = Element;
    fn zero(&self) -> Element {
        self.field().zero()
    }
    fn one(&self) -> Element {
        self.field().one()
    }
    fn of_integer(&self, ctx: &mut Ctx, n: &BigInt) -> Res<Element> {
        self.field().of_integer(ctx, n)
    }
    fn add(&self, ctx: &mut Ctx, a: &Element, b: &Element) -> Res<Element> {
        self.field().add(ctx, a, b)
    }
    fn sub(&self, ctx: &mut Ctx, a: &Element, b: &Element) -> Res<Element> {
        self.field().sub(ctx, a, b)
    }
    fn neg(&self, ctx: &mut Ctx, a: &Element) -> Res<Element> {
        self.field().neg(ctx, a)
    }
    fn mul(&self, ctx: &mut Ctx, a: &Element, b: &Element) -> Res<Element> {
        self.field().mul(ctx, a, b)
    }
    fn is_zero(&self, a: &Element) -> bool {
        self.field().is_zero(a)
    }
}

impl IntegralDomain for RationalFunctions {
    fn exact_divide(&self, ctx: &mut Ctx, a: &Element, b: &Element) -> Res<Element> {
        self.field().exact_divide(ctx, a, b)
    }
}

impl Field for RationalFunctions {
    fn inverse(&self, ctx: &mut Ctx, a: &Element) -> Res<Element> {
        self.field().inverse(ctx, a)
    }
}

impl AlgebraicBase for RationalFunctions {
    type Evidence = TowerFactorization;
    fn residue(&self, ctx: &mut Ctx, e: &Element, fp: &PrimeField, point: u64) -> Res<Option<u64>> {
        let x = point % fp.prime();
        let at = |ctx: &mut Ctx, p: &crate::zmv::ZPoly| -> Res<u64> {
            let mut out = 0;
            for t in p.terms() {
                let mut v = fp.reduce(ctx, &t.coefficient)?;
                for _ in 0..t.powers.first().copied().unwrap_or(0) {
                    v = fp.mul(ctx, &v, &x)?;
                }
                out = fp.add(ctx, &out, &v)?;
            }
            Ok(out)
        };
        let d = at(ctx, &e.den)?;
        if d == 0 {
            return Ok(None);
        }
        let inverse = fp.inverse(ctx, &d)?;
        let n = at(ctx, &e.num)?;
        Ok(Some(fp.mul(ctx, &n, &inverse)?))
    }
    fn prove_irreducible(
        &self,
        ctx: &mut Ctx,
        _ring: &PolyRing<RationalFunctions>,
        monic: &Poly<Element>,
    ) -> Res<Option<TowerFactorization>> {
        let Some(evidence) = factor_tower_polynomial(ctx, &self.tower, 1, monic.coefficients())? else {
            return fail(Code::VerificationFailed, "nonzero algebraic relation");
        };
        let f = &evidence.factors;
        let single = f.len() == 1 && f[0].1 == 1 && f[0].0 == monic.coefficients();
        Ok(single.then_some(evidence))
    }
    fn verify_irreducible(
        &self,
        ctx: &mut Ctx,
        _ring: &PolyRing<RationalFunctions>,
        monic: &Poly<Element>,
        evidence: &TowerFactorization,
    ) -> Res<()> {
        verify_tower_factorization(ctx, &self.tower, 1, monic.coefficients(), evidence)?;
        let f = &evidence.factors;
        demand(
            f.len() == 1 && f[0].1 == 1 && f[0].0 == monic.coefficients(),
            Code::VerificationFailed,
            "irreducible algebraic relation",
        )
    }
    /// n(1/x)/d(1/x) = x^(deg d − deg n)·rev(n)/rev(d), each side reversed against its own degree.
    fn reciprocal(&self, ctx: &mut Ctx, a: &Element) -> Res<Element> {
        self.tower.check(ctx, 1, a)?;
        if a.num.is_zero() {
            return Ok(a.clone());
        }
        let r = self.tower.ring(1);
        let degree = |p: &crate::zmv::ZPoly| p.terms().first().map_or(0, |t| t.powers[0]);
        let (nd, dd) = (degree(&a.num), degree(&a.den));
        let reverse = |ctx: &mut Ctx, p: &crate::zmv::ZPoly, top: u64, shift: u64| -> Res<crate::zmv::ZPoly> {
            ctx.allocate(p.terms().len() as u64)?;
            let terms = p
                .terms()
                .iter()
                .map(|t| crate::multivariate::Term {
                    powers: vec![top - t.powers[0] + shift],
                    coefficient: t.coefficient.clone(),
                })
                .collect();
            r.make(ctx, terms)
        };
        let n = reverse(ctx, &a.num, nd, dd.saturating_sub(nd))?;
        let d = reverse(ctx, &a.den, dd, nd.saturating_sub(dd))?;
        self.tower.make(ctx, 1, n, d)
    }
}

/// An element of a tower: a base value at height 0, a reduced representative above.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Alg<E> {
    /// A value of the base field (height 0).
    Base(E),
    /// A polynomial in the level's generator over the field below, of degree below the level's degree.
    Ext(Poly<Alg<E>>),
}

/// Why a level's relation is irreducible.
#[derive(Clone, Debug, PartialEq)]
pub enum Irreducibility<E, V> {
    /// A relation of degree one (TypeScript's linear route).
    Linear,
    /// The base field's certificate (level 1).
    Base(V),
    /// Trager's factorization over the level below: one factor, the monic relation, of multiplicity one (levels two
    /// and up; produced and checked by `alg_factor`).
    Trager(Box<AlgebraicFactorization<Alg<E>, V>>),
    /// Admitted by construction (PORT4 G4, owner decision 2026-12-10): the relation is the characteristic polynomial
    /// of a primitive element of a certified field (level one only).
    Presented(Box<Presented<E, V>>),
    /// Admitted by transport (PORT4 G8, owner decision 2026-12-11): the relation is a certified level-one relation moved
    /// by an automorphism of the base and scaled (level one only).
    Transported(Box<Transported<E, V>>),
    /// Admitted by regularity (PORT4 G9, owner decision 2026-12-11), a base change's two levels: at height one a
    /// number field's relation over Q as constants of Q(x), irreducible over Q(x) because Q is algebraically closed in
    /// Q(x) (Gauss); above it a curve's relation over C(x) moved along an embedding of its certified exact constant
    /// field C into C′, irreducible over C′(x) because the function field is regular over C (Trager 1984, ch. 3,
    /// Thm 1). The check needs the sources, so it is the caller's, as Trager's evidence is ([`Deferred::Regular`]).
    Regular,
    /// Unit tests only, until G2b brings Trager's factorization: a relation over an algebraic level that the test
    /// builds irreducible.
    #[cfg(test)]
    Assumed,
}

/// A level admitted by construction (PORT4 G4): K is a certified tower over the same base, θ = Σ cᵢ·gᵢ over its
/// generators (bottom first), and the monic relation χ of degree n = [K : base] satisfies χ(θ) = 0 while the matrix A
/// whose column i holds θⁱ's coordinates (i < n) has the inverse B (A·B = I). The powers are independent, so θ's
/// minimal polynomial has degree n and divides χ: it is χ, which is therefore irreducible. Nothing is factored.
#[derive(Clone, Debug, PartialEq)]
pub struct Presented<E, V> {
    /// K's levels over the base (checked with the level, Trager's evidence included).
    pub source: Vec<Level<E, V>>,
    /// The combination c, one integer per generator of K, bottom first.
    pub combination: Vec<BigInt>,
    /// B, the inverse of A, as rows.
    pub inverse: Vec<Vec<E>>,
}

/// A level admitted by transport (PORT4 G8, an integral model's field): m is a certified relation of a level one over
/// the same base, σ the base's identity or its reciprocal automorphism x → 1/x, s a nonzero base value, and the relation
/// is m̃(T) = sⁿ·σ(m)(T/s), coefficient by coefficient m̃ᵢ = σ(mᵢ)·sⁿ⁻ⁱ. σ is a field automorphism and T → T/s an
/// isomorphism of polynomial rings, so m̃ is irreducible exactly when m is. Nothing is factored.
#[derive(Clone, Debug, PartialEq)]
pub struct Transported<E, V> {
    /// The certified level (checked with this one, its own evidence included).
    pub source: Level<E, V>,
    /// Whether σ is x → 1/x (else the identity).
    pub reciprocal: bool,
    /// s.
    pub scale: E,
}

/// One level of a tower: K_h = K_{h−1}\[α_h\]/(m_h).
#[derive(Clone, Debug, PartialEq)]
pub struct Level<E, V> {
    /// The generator's name.
    pub variable: String,
    /// The defining relation as given.
    pub relation: Poly<Alg<E>>,
    /// The relation's leading coefficient.
    pub normalization: Alg<E>,
    /// m_h, the monic relation.
    pub modulus: Poly<Alg<E>>,
    /// Why m_h is irreducible.
    pub irreducible: Irreducibility<E, V>,
    /// The place where m_h and its derivative have coprime images (separable; 9A decision 29).
    pub separable: SeparableWitness,
}

/// Irreducibility evidence that only a module above this one can check.
#[derive(Clone, Copy, Debug)]
pub enum Deferred<'e, E, V> {
    /// Trager's factorization over the level below (checked by `alg_factor`).
    Trager(&'e AlgebraicFactorization<Alg<E>, V>),
    /// A level admitted by regularity (checked by `alg_base_change`, which holds the source curve).
    Regular,
}

/// A check of deferred irreducibility evidence for level h over the tower's field of height h − 1 (supplied by
/// `alg_factor` for Trager's evidence, and by `alg_base_change` for a base change's regular level).
pub type TragerCheck<'a, B> = &'a mut dyn FnMut(
    &mut Ctx,
    &AlgebraicTower<B>,
    usize,
    &Poly<Alg<<B as Ring>::E>>,
    Deferred<'_, <B as Ring>::E, <B as AlgebraicBase>::Evidence>,
) -> Res<()>;

/// A tower of algebraic extensions over a base field.
#[derive(Clone, Debug)]
pub struct AlgebraicTower<B: AlgebraicBase> {
    base: B,
    levels: Vec<Level<B::E, B::Evidence>>,
}

/// One height of a tower, as a field.
#[derive(Debug)]
pub struct AlgebraicField<'a, B: AlgebraicBase> {
    /// The tower.
    pub tower: &'a AlgebraicTower<B>,
    /// The height (0 is the base).
    pub h: usize,
}

impl<B: AlgebraicBase> Clone for AlgebraicField<'_, B> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<B: AlgebraicBase> Copy for AlgebraicField<'_, B> {}

impl<B: AlgebraicBase> AlgebraicTower<B> {
    /// The tower of height 0 over `base`.
    pub fn new(base: B) -> AlgebraicTower<B> {
        AlgebraicTower {
            base,
            levels: Vec::new(),
        }
    }

    /// The base field.
    pub fn base(&self) -> &B {
        &self.base
    }

    /// The number of algebraic levels.
    pub fn height(&self) -> usize {
        self.levels.len()
    }

    /// Level h (1-based, as heights are).
    pub fn level(&self, h: usize) -> Res<&Level<B::E, B::Evidence>> {
        match h.checked_sub(1).and_then(|i| self.levels.get(i)) {
            Some(level) => Ok(level),
            None => fail(Code::DomainMismatch, "algebraic construction height/parent"),
        }
    }

    /// The field of height h.
    pub fn field(&self, h: usize) -> Res<AlgebraicField<'_, B>> {
        demand(h <= self.levels.len(), Code::DomainMismatch, "algebraic field owner")?;
        Ok(AlgebraicField { tower: self, h })
    }

    /// The levels, bottom first.
    pub fn levels(&self) -> &[Level<B::E, B::Evidence>] {
        &self.levels
    }

    /// A tower over `base` with `levels`, checked with `check` (a tower carried inside evidence).
    pub fn with_levels(
        ctx: &mut Ctx,
        base: B,
        levels: Vec<Level<B::E, B::Evidence>>,
        check: TragerCheck<'_, B>,
    ) -> Res<AlgebraicTower<B>> {
        let tower = AlgebraicTower { base, levels };
        tower.verify_with(ctx, check)?;
        Ok(tower)
    }

    /// The tower's top field.
    pub fn top(&self) -> AlgebraicField<'_, B> {
        AlgebraicField {
            tower: self,
            h: self.levels.len(),
        }
    }

    /// Polynomials in `variable` over the field of height h.
    pub fn ring(&self, h: usize, variable: &str) -> Res<PolyRing<AlgebraicField<'_, B>>> {
        PolyRing::new(self.field(h)?, variable)
    }

    /// Extends the tower by `relation` over its top field (TypeScript's `constructAlgebraicExtension`): nonconstant,
    /// made monic, proven irreducible and separable. A relation over an algebraic level needs Trager's factorization
    /// (G2b) and is unsupported until then.
    pub fn extend(&mut self, ctx: &mut Ctx, variable: &str, relation: Poly<Alg<B::E>>) -> Res<()> {
        let level = {
            let ring = self.ring(self.levels.len(), variable)?;
            let (normalization, monic) = normalize(ctx, &ring, &relation)?;
            let irreducible = if monic.degree() == 1 {
                Irreducibility::Linear
            } else if self.levels.is_empty() {
                let base = PolyRing::new(self.base.clone(), variable)?;
                let values = base_values(&monic)?;
                let as_base = base.make(ctx, values)?;
                match self.base.prove_irreducible(ctx, &base, &as_base)? {
                    Some(evidence) => Irreducibility::Base(evidence),
                    None => return fail(Code::InvalidInput, "irreducible algebraic relation required"),
                }
            } else {
                return fail(
                    Code::Unsupported,
                    "algebraic factorization over an algebraic parent (alg_factor::extend)",
                );
            };
            let separable = find_separable(ctx, self, &monic)?;
            Level {
                variable: variable.into(),
                relation,
                normalization,
                modulus: monic,
                irreducible,
                separable,
            }
        };
        self.check_level(ctx, self.levels.len() + 1, &level, &mut no_trager)?;
        self.levels.push(level);
        Ok(())
    }

    /// Extends the tower by `relation` with irreducibility evidence produced above this module (Trager's, by
    /// `alg_factor::extend`), checked with `check` along with the rest of the level.
    pub fn extend_proven(
        &mut self,
        ctx: &mut Ctx,
        variable: &str,
        relation: Poly<Alg<B::E>>,
        irreducible: Irreducibility<B::E, B::Evidence>,
        check: TragerCheck<'_, B>,
    ) -> Res<()> {
        let level = {
            let ring = self.ring(self.levels.len(), variable)?;
            let (normalization, monic) = normalize(ctx, &ring, &relation)?;
            let separable = find_separable(ctx, self, &monic)?;
            Level {
                variable: variable.into(),
                relation,
                normalization,
                modulus: monic,
                irreducible,
                separable,
            }
        };
        self.check_level(ctx, self.levels.len() + 1, &level, check)?;
        self.levels.push(level);
        Ok(())
    }

    /// Extends the tower of height 0 by `relation`, admitted by construction (see [`Presented`]) and checked with
    /// `check` along with the rest of the level.
    pub fn extend_presented(
        &mut self,
        ctx: &mut Ctx,
        variable: &str,
        relation: Poly<Alg<B::E>>,
        presented: Presented<B::E, B::Evidence>,
        check: TragerCheck<'_, B>,
    ) -> Res<()> {
        demand(
            self.levels.is_empty(),
            Code::DomainMismatch,
            "presented level at height one",
        )?;
        self.extend_proven(
            ctx,
            variable,
            relation,
            Irreducibility::Presented(Box::new(presented)),
            check,
        )
    }

    /// Extends the tower of height 0 by `relation`, admitted by transport (see [`Transported`]) and checked with
    /// `check` along with the rest of the level (the source's own evidence included).
    pub fn extend_transported(
        &mut self,
        ctx: &mut Ctx,
        variable: &str,
        relation: Poly<Alg<B::E>>,
        transported: Transported<B::E, B::Evidence>,
        check: TragerCheck<'_, B>,
    ) -> Res<()> {
        demand(
            self.levels.is_empty(),
            Code::DomainMismatch,
            "transported level at height one",
        )?;
        self.extend_proven(
            ctx,
            variable,
            relation,
            Irreducibility::Transported(Box::new(transported)),
            check,
        )
    }

    /// Extends the tower by `relation`, admitted by regularity (see [`Irreducibility::Regular`]) and checked with
    /// `check`, which must accept the regular level (the base change's own check).
    pub fn extend_regular(
        &mut self,
        ctx: &mut Ctx,
        variable: &str,
        relation: Poly<Alg<B::E>>,
        check: TragerCheck<'_, B>,
    ) -> Res<()> {
        self.extend_proven(ctx, variable, relation, Irreducibility::Regular, check)
    }

    /// Checks every level's construction evidence (TypeScript's `verifyAlgebraicConstructionWithin`), without
    /// factoring; Trager's evidence is refused here and checked by [`AlgebraicTower::verify_with`].
    pub fn verify(&self, ctx: &mut Ctx) -> Res<()> {
        self.verify_with(ctx, &mut no_trager)
    }

    /// [`AlgebraicTower::verify`] with `check` for Trager's evidence.
    pub fn verify_with(&self, ctx: &mut Ctx, check: TragerCheck<'_, B>) -> Res<()> {
        // A level's check reads only the fields below it.
        for (i, level) in self.levels.iter().enumerate() {
            self.check_level(ctx, i + 1, level, check)?;
        }
        Ok(())
    }

    fn check_level(
        &self,
        ctx: &mut Ctx,
        h: usize,
        level: &Level<B::E, B::Evidence>,
        check: TragerCheck<'_, B>,
    ) -> Res<()> {
        demand(
            valid_variable(&level.variable),
            Code::InvalidInput,
            "algebraic generator name",
        )?;
        let ring = PolyRing::new(self.field(h - 1)?, &level.variable)?;
        let below = ring.base;
        for c in level.relation.coefficients() {
            below.check(c)?;
        }
        demand(
            level.relation.degree() > 0,
            Code::InvalidInput,
            "nonconstant algebraic defining relation required",
        )?;
        let scaled = ring.scale(ctx, &level.modulus, &level.normalization)?;
        demand(
            ring.leading(&level.relation)? == level.normalization
                && scaled == level.relation
                && ring.leading(&level.modulus)? == below.one(),
            Code::VerificationFailed,
            "algebraic monic normalization",
        )?;
        match &level.irreducible {
            Irreducibility::Linear => demand(
                level.modulus.degree() == 1,
                Code::InvalidInput,
                "irreducible algebraic relation required",
            )?,
            Irreducibility::Base(evidence) => {
                demand(h == 1, Code::VerificationFailed, "base irreducibility at height one")?;
                let base = PolyRing::new(self.base.clone(), &level.variable)?;
                let values = base_values(&level.modulus)?;
                let as_base = base.make(ctx, values)?;
                self.base.verify_irreducible(ctx, &base, &as_base, evidence)?;
            }
            Irreducibility::Trager(evidence) => {
                demand(h > 1, Code::VerificationFailed, "Trager irreducibility above the base")?;
                check(ctx, self, h, &level.modulus, Deferred::Trager(evidence))?;
            }
            Irreducibility::Regular => check(ctx, self, h, &level.modulus, Deferred::Regular)?,
            Irreducibility::Presented(evidence) => self.check_presented(ctx, h, &level.modulus, evidence, check)?,
            Irreducibility::Transported(evidence) => self.check_transported(ctx, h, &level.modulus, evidence, check)?,
            #[cfg(test)]
            Irreducibility::Assumed => demand(h > 1, Code::VerificationFailed, "assumed irreducibility above Q")?,
        }
        check_separable(ctx, self, h - 1, &level.modulus, &level.separable)
    }
}

impl<B: AlgebraicBase> AlgebraicTower<B> {
    /// Checks a [`Transported`] level: the source certified as a level one, s nonzero, m̃ᵢ = σ(mᵢ)·sⁿ⁻ⁱ.
    fn check_transported(
        &self,
        ctx: &mut Ctx,
        h: usize,
        modulus: &Poly<Alg<B::E>>,
        evidence: &Transported<B::E, B::Evidence>,
        check: TragerCheck<'_, B>,
    ) -> Res<()> {
        demand(h == 1, Code::VerificationFailed, "transported level at height one")?;
        self.check_level(ctx, 1, &evidence.source, check)?;
        let source = &evidence.source.modulus;
        demand(
            !self.base.is_zero(&evidence.scale) && source.degree() == modulus.degree(),
            Code::VerificationFailed,
            "transported relation degree",
        )?;
        let n = source.coefficients().len();
        let mut power = self.base.one();
        for i in (0..n).rev() {
            let (Alg::Base(m), Alg::Base(target)) = (&source.coefficients()[i], &modulus.coefficients()[i]) else {
                return fail(Code::VerificationFailed, "transported relation coefficient");
            };
            let moved = if evidence.reciprocal {
                self.base.reciprocal(ctx, m)?
            } else {
                m.clone()
            };
            let expected = self.base.mul(ctx, &moved, &power)?;
            demand(
                self.base.sub(ctx, &expected, target).map(|d| self.base.is_zero(&d))?,
                Code::VerificationFailed,
                "transported relation coefficient",
            )?;
            if i > 0 {
                power = self.base.mul(ctx, &power, &evidence.scale)?;
            }
        }
        Ok(())
    }

    /// Checks a [`Presented`] level: K certified, θ from the combination, A·B = I, χ(θ) = 0.
    fn check_presented(
        &self,
        ctx: &mut Ctx,
        h: usize,
        modulus: &Poly<Alg<B::E>>,
        p: &Presented<B::E, B::Evidence>,
        check: TragerCheck<'_, B>,
    ) -> Res<()> {
        demand(h == 1, Code::VerificationFailed, "presented level at height one")?;
        let source = AlgebraicTower::with_levels(ctx, self.base.clone(), p.source.clone(), check)?;
        let k = source.top();
        let n = k.dimension()?;
        demand(
            usize::try_from(modulus.degree()).ok() == Some(n) && p.inverse.len() == n,
            Code::VerificationFailed,
            "presented relation degree",
        )?;
        let generators = k.generators(ctx)?;
        demand(
            p.combination.len() == generators.len(),
            Code::VerificationFailed,
            "presented combination coverage",
        )?;
        let mut theta = k.zero();
        for (c, g) in p.combination.iter().zip(&generators) {
            let c = k.of_integer(ctx, c)?;
            let term = k.mul(ctx, &c, g)?;
            theta = k.add(ctx, &theta, &term)?;
        }
        ctx.allocate((n * n) as u64)?;
        let mut columns = Vec::with_capacity(n);
        let (mut power, mut relation) = (k.one(), k.zero());
        let chi = base_values(modulus)?;
        for (i, coefficient) in chi.iter().enumerate().take(n + 1) {
            let c = k.base(ctx, coefficient.clone())?;
            let term = k.mul(ctx, &c, &power)?;
            relation = k.add(ctx, &relation, &term)?;
            if i < n {
                columns.push(k.coordinates(ctx, &power)?);
                power = k.mul(ctx, &power, &theta)?;
            }
        }
        demand(
            k.is_zero(&relation),
            Code::VerificationFailed,
            "presented relation at the primitive",
        )?;
        let b = &self.base;
        demand(
            p.inverse.iter().all(|row| row.len() == n),
            Code::VerificationFailed,
            "presented inverse shape",
        )?;
        // A[j][i] is entry j of column i; (A·B)[j][c] = Σᵢ A[j][i]·B[i][c].
        for j in 0..n {
            for c in 0..n {
                let mut sum = b.zero();
                for (column, row) in columns.iter().zip(&p.inverse) {
                    let term = b.mul(ctx, &column[j], &row[c])?;
                    sum = b.add(ctx, &sum, &term)?;
                }
                let expected = if j == c { b.one() } else { b.zero() };
                demand(
                    sum == expected,
                    Code::VerificationFailed,
                    "presented power matrix inverse",
                )?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
impl<B: AlgebraicBase> AlgebraicTower<B> {
    /// Unit tests only, until G2b: extends the tower by a relation the test builds irreducible, checking everything
    /// else.
    pub(crate) fn extend_assumed(&mut self, ctx: &mut Ctx, variable: &str, relation: Poly<Alg<B::E>>) -> Res<()> {
        let level = {
            let ring = self.ring(self.levels.len(), variable)?;
            let (normalization, monic) = normalize(ctx, &ring, &relation)?;
            let separable = find_separable(ctx, self, &monic)?;
            Level {
                variable: variable.into(),
                relation,
                normalization,
                modulus: monic,
                irreducible: Irreducibility::Assumed,
                separable,
            }
        };
        self.check_level(ctx, self.levels.len() + 1, &level, &mut no_trager)?;
        self.levels.push(level);
        Ok(())
    }
}

/// A polynomial over a tower's field.
pub type AlgPoly<E> = Poly<Alg<E>>;

/// The check used where no Trager evidence may appear.
fn no_trager<B: AlgebraicBase>(
    _: &mut Ctx,
    _: &AlgebraicTower<B>,
    _: usize,
    _: &Poly<Alg<B::E>>,
    evidence: Deferred<'_, B::E, B::Evidence>,
) -> Res<()> {
    match evidence {
        Deferred::Trager(_) => fail(Code::Unsupported, "Trager evidence needs alg_factor's check"),
        Deferred::Regular => fail(Code::Unsupported, "regular extension needs its base change's check"),
    }
}

/// A relation's leading coefficient and its monic form.
type Normalized<E> = (Alg<E>, AlgPoly<E>);

/// The relation's leading coefficient and the monic relation.
fn normalize<B: AlgebraicBase>(
    ctx: &mut Ctx,
    ring: &PolyRing<AlgebraicField<'_, B>>,
    relation: &AlgPoly<B::E>,
) -> Res<Normalized<B::E>> {
    for c in relation.coefficients() {
        ring.base.check(c)?;
    }
    demand(
        relation.degree() > 0,
        Code::InvalidInput,
        "nonconstant algebraic defining relation required",
    )?;
    let normalization = ring.leading(relation)?;
    let inverse = ring.base.inverse(ctx, &normalization)?;
    let monic = ring.scale(ctx, relation, &inverse)?;
    Ok((normalization, monic))
}

/// The base values of a polynomial over height 0.
fn base_values<E: Clone>(p: &Poly<Alg<E>>) -> Res<Vec<E>> {
    p.coefficients()
        .iter()
        .map(|c| match c {
            Alg::Base(v) => Ok(v.clone()),
            Alg::Ext(_) => fail(Code::DomainMismatch, "algebraic element owner"),
        })
        .collect()
}

impl<'a, B: AlgebraicBase> AlgebraicField<'a, B> {
    /// The field of height h − 1 (h > 0).
    fn below(&self) -> AlgebraicField<'a, B> {
        AlgebraicField {
            tower: self.tower,
            h: self.h - 1,
        }
    }

    /// Polynomials over the field below, for the arithmetic of representatives.
    fn reps(&self) -> PolyRing<AlgebraicField<'a, B>> {
        PolyRing {
            base: self.below(),
            variable: String::new(),
        }
    }

    /// m_h (h > 0).
    pub fn modulus(&self) -> Res<&'a Poly<Alg<B::E>>> {
        Ok(&self.tower.level(self.h)?.modulus)
    }

    /// The degree of this field over the one below (1 at height 0).
    pub fn degree(&self) -> Res<usize> {
        if self.h == 0 {
            return Ok(1);
        }
        Ok(self.modulus()?.degree() as usize)
    }

    /// Fails unless `a` is a canonical element of this field.
    pub fn check(&self, a: &Alg<B::E>) -> Res<()> {
        match a {
            Alg::Base(_) if self.h == 0 => Ok(()),
            Alg::Ext(p) if self.h > 0 => {
                demand(
                    p.degree() < self.modulus()?.degree(),
                    Code::DomainMismatch,
                    "algebraic element owner",
                )?;
                let below = self.below();
                for c in p.coefficients() {
                    below.check(c)?;
                }
                demand(
                    p.leading().is_none_or(|c| !below.is_zero(c)),
                    Code::DomainMismatch,
                    "algebraic element owner",
                )
            }
            _ => fail(Code::DomainMismatch, "algebraic element owner"),
        }
    }

    /// The base value of an element of height 0.
    pub fn base_value(&self, a: &'a Alg<B::E>) -> Res<&'a B::E> {
        match a {
            Alg::Base(v) if self.h == 0 => Ok(v),
            _ => fail(Code::DomainMismatch, "algebraic element owner"),
        }
    }

    /// The representative of an element of height h > 0.
    pub fn representative<'b>(&self, a: &'b Alg<B::E>) -> Res<&'b Poly<Alg<B::E>>> {
        match a {
            Alg::Ext(p) if self.h > 0 => Ok(p),
            _ => fail(Code::DomainMismatch, "algebraic element owner"),
        }
    }

    /// The element a polynomial over the field below denotes, reduced modulo m_h (TypeScript's `make`).
    pub fn make(&self, ctx: &mut Ctx, p: Poly<Alg<B::E>>) -> Res<Alg<B::E>> {
        demand(self.h > 0, Code::DomainMismatch, "algebraic field owner")?;
        let m = self.modulus()?;
        if p.degree() < m.degree() {
            return Ok(Alg::Ext(p));
        }
        Ok(Alg::Ext(divide(ctx, &self.reps(), &p, m)?.remainder))
    }

    /// A value of the field below, as an element of this one (TypeScript's `embed`).
    pub fn embed(&self, ctx: &mut Ctx, v: Alg<B::E>) -> Res<Alg<B::E>> {
        demand(self.h > 0, Code::DomainMismatch, "algebraic field owner")?;
        let p = self.reps().constant(ctx, v)?;
        Ok(Alg::Ext(p))
    }

    /// α_h (TypeScript's `generator`).
    pub fn generator(&self, ctx: &mut Ctx) -> Res<Alg<B::E>> {
        demand(self.h > 0, Code::DomainMismatch, "algebraic field owner")?;
        let below = self.below();
        let p = self.reps().make(ctx, vec![below.zero(), below.one()])?;
        self.make(ctx, p)
    }

    /// [K_h : base], the product of the levels' degrees.
    pub fn dimension(&self) -> Res<usize> {
        let mut n = 1usize;
        for h in 1..=self.h {
            let d = usize::try_from(self.tower.level(h)?.modulus.degree()).unwrap_or(0);
            let Some(m) = n.checked_mul(d) else {
                return fail(Code::InvalidInput, "number-field coordinate dimension");
            };
            n = m;
        }
        Ok(n)
    }

    /// A base value as an element of this field.
    pub fn base(&self, ctx: &mut Ctx, v: B::E) -> Res<Alg<B::E>> {
        if self.h == 0 {
            return Ok(Alg::Base(v));
        }
        let below = self.below().base(ctx, v)?;
        self.embed(ctx, below)
    }

    /// The tensor power basis (TypeScript's coordinate basis: αₕⁱ times each basis element below, i outer).
    pub fn basis(&self, ctx: &mut Ctx) -> Res<Vec<Alg<B::E>>> {
        if self.h == 0 {
            return Ok(vec![self.one()]);
        }
        let below = self.below().basis(ctx)?;
        let generator = self.generator(ctx)?;
        let (mut out, mut power) = (Vec::with_capacity(below.len() * self.degree()?), self.one());
        for _ in 0..self.degree()? {
            for b in &below {
                let e = self.embed(ctx, b.clone())?;
                out.push(self.mul(ctx, &power, &e)?);
            }
            power = self.mul(ctx, &power, &generator)?;
        }
        Ok(out)
    }

    /// The generators α₁, …, α_h as elements of this field, bottom first (TypeScript's coordinate generators).
    pub fn generators(&self, ctx: &mut Ctx) -> Res<Vec<Alg<B::E>>> {
        if self.h == 0 {
            return Ok(Vec::new());
        }
        let mut out = Vec::with_capacity(self.h);
        for g in self.below().generators(ctx)? {
            out.push(self.embed(ctx, g)?);
        }
        out.push(self.generator(ctx)?);
        Ok(out)
    }

    /// The tensor power coordinates over the base (TypeScript's `numberFieldCoordinates`/`algebraicCoordinates`
    /// order: index i·n + j for αₕⁱ times the j-th basis element below); unique, so TypeScript's.
    pub fn coordinates(&self, ctx: &mut Ctx, a: &Alg<B::E>) -> Res<Vec<B::E>> {
        match a {
            Alg::Base(v) if self.h == 0 => Ok(vec![v.clone()]),
            Alg::Ext(p) if self.h > 0 => {
                let below = self.below();
                let zero = below.zero();
                let d = self.degree()?;
                let mut out = Vec::with_capacity(d * below.dimension()?);
                for i in 0..d {
                    ctx.tick(1)?;
                    out.extend(below.coordinates(ctx, p.coefficient(i).unwrap_or(&zero))?);
                }
                Ok(out)
            }
            _ => fail(Code::DomainMismatch, "algebraic element owner"),
        }
    }

    /// The element with these tensor coordinates (TypeScript's `native`).
    pub fn native(&self, ctx: &mut Ctx, values: &[B::E]) -> Res<Alg<B::E>> {
        demand(
            values.len() == self.dimension()?,
            Code::InvalidInput,
            "number-field complete coordinate coverage",
        )?;
        if self.h == 0 {
            return Ok(Alg::Base(values[0].clone()));
        }
        let below = self.below();
        let n = below.dimension()?;
        let mut coefficients = Vec::with_capacity(self.degree()?);
        for chunk in values.chunks(n) {
            coefficients.push(below.native(ctx, chunk)?);
        }
        Ok(Alg::Ext(self.reps().make(ctx, coefficients)?))
    }

    /// The value of a rational number.
    pub fn rational(&self, ctx: &mut Ctx, q: &Rational) -> Res<Alg<B::E>> {
        let n = self.of_integer(ctx, q.numerator())?;
        let d = self.of_integer(ctx, q.denominator())?;
        self.exact_divide(ctx, &n, &d)
    }

    /// Applies a binary operation of the field below to two constants (TypeScript's `coefficientBinary` shortcut).
    fn constants(&self, a: &AlgPoly<B::E>, b: &AlgPoly<B::E>) -> Option<[Alg<B::E>; 2]> {
        if a.degree() > 0 || b.degree() > 0 {
            return None;
        }
        let zero = self.below().zero();
        let x = a.coefficient(0).cloned().unwrap_or_else(|| zero.clone());
        let y = b.coefficient(0).cloned().unwrap_or(zero);
        Some([x, y])
    }
}

impl<B: AlgebraicBase> Ring for AlgebraicField<'_, B> {
    type E = Alg<B::E>;
    fn zero(&self) -> Alg<B::E> {
        if self.h == 0 {
            Alg::Base(self.tower.base.zero())
        } else {
            Alg::Ext(self.reps().zero())
        }
    }
    fn one(&self) -> Alg<B::E> {
        if self.h == 0 {
            Alg::Base(self.tower.base.one())
        } else {
            Alg::Ext(self.reps().one())
        }
    }
    fn of_integer(&self, ctx: &mut Ctx, n: &BigInt) -> Res<Alg<B::E>> {
        if self.h == 0 {
            return Ok(Alg::Base(self.tower.base.of_integer(ctx, n)?));
        }
        let v = self.below().of_integer(ctx, n)?;
        self.embed(ctx, v)
    }
    fn add(&self, ctx: &mut Ctx, a: &Alg<B::E>, b: &Alg<B::E>) -> Res<Alg<B::E>> {
        if self.h == 0 {
            let v = self.tower.base.add(ctx, self.base_value(a)?, self.base_value(b)?)?;
            return Ok(Alg::Base(v));
        }
        let p = self.reps().add(ctx, self.representative(a)?, self.representative(b)?)?;
        Ok(Alg::Ext(p))
    }
    fn sub(&self, ctx: &mut Ctx, a: &Alg<B::E>, b: &Alg<B::E>) -> Res<Alg<B::E>> {
        if self.h == 0 {
            let v = self.tower.base.sub(ctx, self.base_value(a)?, self.base_value(b)?)?;
            return Ok(Alg::Base(v));
        }
        let p = self.reps().sub(ctx, self.representative(a)?, self.representative(b)?)?;
        Ok(Alg::Ext(p))
    }
    fn neg(&self, ctx: &mut Ctx, a: &Alg<B::E>) -> Res<Alg<B::E>> {
        if self.h == 0 {
            return Ok(Alg::Base(self.tower.base.neg(ctx, self.base_value(a)?)?));
        }
        Ok(Alg::Ext(self.reps().neg(ctx, self.representative(a)?)?))
    }
    fn mul(&self, ctx: &mut Ctx, a: &Alg<B::E>, b: &Alg<B::E>) -> Res<Alg<B::E>> {
        if self.h == 0 {
            let v = self.tower.base.mul(ctx, self.base_value(a)?, self.base_value(b)?)?;
            return Ok(Alg::Base(v));
        }
        let (pa, pb) = (self.representative(a)?, self.representative(b)?);
        if let Some([x, y]) = self.constants(pa, pb) {
            let v = self.below().mul(ctx, &x, &y)?;
            return self.embed(ctx, v);
        }
        let p = self.reps().mul(ctx, pa, pb)?;
        self.make(ctx, p)
    }
    fn is_zero(&self, a: &Alg<B::E>) -> bool {
        match a {
            Alg::Base(v) => self.tower.base.is_zero(v),
            Alg::Ext(p) => p.is_zero(),
        }
    }
}

impl<B: AlgebraicBase> IntegralDomain for AlgebraicField<'_, B> {
    fn exact_divide(&self, ctx: &mut Ctx, a: &Alg<B::E>, b: &Alg<B::E>) -> Res<Alg<B::E>> {
        let inverse = self.inverse(ctx, b)?;
        self.mul(ctx, a, &inverse)
    }
}

impl<B: AlgebraicBase> Field for AlgebraicField<'_, B> {
    fn inverse(&self, ctx: &mut Ctx, a: &Alg<B::E>) -> Res<Alg<B::E>> {
        if self.h == 0 {
            return Ok(Alg::Base(self.tower.base.inverse(ctx, self.base_value(a)?)?));
        }
        let p = self.representative(a)?;
        demand(!p.is_zero(), Code::DivisionByZero, "algebraic inverse")?;
        if p.degree() == 0 {
            let v = self.below().inverse(ctx, &p.coefficients()[0])?;
            return self.embed(ctx, v);
        }
        let reps = self.reps();
        let bezout = extended_gcd(ctx, &reps, p, self.modulus()?)?;
        demand(
            bezout.gcd == reps.one(),
            Code::VerificationFailed,
            "algebraic inverse identity",
        )?;
        self.make(ctx, bezout.s)
    }
}

#[cfg(test)]
mod tests;
