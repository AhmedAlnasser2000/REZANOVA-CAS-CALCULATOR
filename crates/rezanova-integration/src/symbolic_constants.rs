// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (9A G1): the field Q(c₁, …, c_k) of symbolic constants, as a base for algebraic towers (the twin of Q(x),
//! [`crate::algebraic::RationalFunctions`]).
//!
//! The constants are independent indeterminates over Q, so Q(c₁, …, c_k) is the field of fractions of Z[c₁, …, c_k]:
//! an element is PORT3's flat [`Element`] at arity k, a reduced fraction over Z whose denominator has a positive
//! leading coefficient. The form is unique, so equality is structural, and a formal zero is a true zero: every
//! specialization of the constants is a ring homomorphism wherever it is defined. The arithmetic is the level-free
//! tower's ([`Tower::flat`]), which reads no levels.
//!
//! **Variable order.** Symbol i (0-based, in the order the symbols are made) is the variable at coordinate k − 1 − i
//! of the exponent vectors: the first symbol innermost, the newest outermost, as a tower's variables are (x innermost).
//! Adding a symbol is then prepending a zero exponent ([`Tower::embed`]), which keeps the canonical form, and a tower
//! over the constants takes them as its innermost variables by prepending its own.
//!
//! **The base traits.** Irreducibility over Q(c) is the flat certified factorization
//! ([`crate::tower_factor::factor_flat_polynomial`]), whose square-free step one image settles, and which skips it for
//! Trager's norms, already proved square-free ([`crate::tower_factor::factor_flat_square_free`], 9A G2a); resultants over
//! its algebraic extensions are the generic direct resultant, as over Q(x); GCDs are the sparse modular GCD
//! ([`crate::sc_gcd`]) certified by exact cofactors and a coprimality witness ([`crate::sc_coprime`], 9A G2a, decision
//! 20), with the Bézout GCD as the fallback when the modular route gives up within its caps; the derivative is zero; a presentation's reduction modulo p
//! substitutes a value modulo p for every constant, derived from the seeded point ([`SymbolicConstants::point`]), and
//! only a square-free image counts as proof ([`crate::nf_present::square_free`]); a condition's denominator is the
//! element's denominator made primitive in Z[c]. Q(c) has no ordering here ([`crate::quadratic::RealField`] is not
//! implemented). In proofs a value is a tower element node of arity k, read through [`Wire::read_value`], which
//! checks k.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_conditions::ConditionBase;
use crate::alg_derivative::DerivationBase;
use crate::alg_factor::{TragerBase, Witnessed, bezout_gcd, check_bezout_gcd};
use crate::algebraic::{Alg, AlgebraicBase, AlgebraicField};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, IntegralDomain, Ring};
use crate::nf_present::PresentBase;
use crate::nf_prime::Zp;
use crate::nf_proof::{GcdWitness, Resultant};
use crate::nf_resultant::{direct_resultant, schoolbook, verify_resultant};
use crate::poly::{Poly, PolyRing};
use crate::proof::alg_wire::Wire;
use crate::proof::decode::{self as d, BAD, items};
use crate::proof::encode::{self as e, N};
use crate::proof::tree::Node;
use crate::rational::Rational;
use crate::sc_coprime::{check_coprime_gcd, coprime_gcd};
use crate::tower::{Element, Tower};
use crate::tower_factor::{
    TowerFactorization, factor_flat_polynomial, factor_flat_square_free, verify_flat_factorization,
};
use crate::tower_field::TowerField;
use crate::zmv::ZPoly;

/// A polynomial over a field of a tower over the constants.
type P = Poly<Alg<Element>>;

/// Q(c₁, …, c_k), k ≥ 1 fixed per instance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SymbolicConstants {
    tower: Tower,
    symbols: usize,
}

impl SymbolicConstants {
    /// Q(c₁, …, c_k) for k = `symbols` ≥ 1.
    pub fn new(symbols: usize) -> Res<SymbolicConstants> {
        demand(symbols >= 1, Code::InvalidInput, "at least one symbolic constant")?;
        Ok(SymbolicConstants {
            tower: Tower::flat(),
            symbols,
        })
    }

    /// k, the number of constants (the elements' arity).
    pub fn symbols(&self) -> usize {
        self.symbols
    }

    /// The level-free tower whose arithmetic at arity k this field is.
    pub fn tower(&self) -> &Tower {
        &self.tower
    }

    fn field(&self) -> TowerField<'_> {
        TowerField {
            tower: &self.tower,
            h: self.symbols,
        }
    }

    /// Fails unless `a` has this field's arity (a constant-time guard on every operation; [`Self::check`] is the full
    /// check).
    fn owns(&self, a: &Element) -> Res<()> {
        let arity = |p: &ZPoly| p.terms().first().map(|t| t.powers.len());
        demand(
            arity(&a.den) == Some(self.symbols) && arity(&a.num).is_none_or(|n| n == self.symbols),
            Code::DomainMismatch,
            "symbolic constant arity",
        )
    }

    /// Fails unless `a` is a canonical element of this field.
    pub fn check(&self, ctx: &mut Ctx, a: &Element) -> Res<()> {
        self.tower.check_flat(ctx, self.symbols, a)
    }

    /// The constant c_{i+1} (symbol i, 0-based; coordinate k − 1 − i).
    pub fn symbol(&self, ctx: &mut Ctx, i: usize) -> Res<Element> {
        demand(i < self.symbols, Code::DomainMismatch, "symbolic constant index")?;
        let r = self.tower.ring(self.symbols);
        let mut powers = alloc::vec![0; self.symbols];
        powers[self.symbols - 1 - i] = 1;
        let term = crate::multivariate::Term {
            powers,
            coefficient: BigInt::ONE,
        };
        Ok(Element {
            num: r.make(ctx, alloc::vec![term])?,
            den: r.one(),
        })
    }

    /// The rational q.
    pub fn rational(&self, ctx: &mut Ctx, q: &Rational) -> Res<Element> {
        self.tower.rational(ctx, self.symbols, q)
    }

    /// The values modulo p that [`PresentBase::residue`] substitutes at `point`, symbol by symbol: SplitMix64's
    /// finalizer applied to the point and the symbol's index, reduced modulo p. Deterministic and spread over F_p,
    /// changing with the symbol and the point; any values are sound, since only a square-free image counts as proof.
    pub fn point(&self, zp: &Zp, point: u64) -> Vec<u64> {
        (0..self.symbols)
            .map(|i| {
                let seed = (i as u64).wrapping_add(1).wrapping_mul(0xD1B5_4A32_D192_ED03);
                let mut z = point.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ seed;
                z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                (z ^ (z >> 31)) % zp.prime()
            })
            .collect()
    }
}

impl Ring for SymbolicConstants {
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
        self.owns(a)?;
        self.owns(b)?;
        self.field().add(ctx, a, b)
    }
    fn sub(&self, ctx: &mut Ctx, a: &Element, b: &Element) -> Res<Element> {
        self.owns(a)?;
        self.owns(b)?;
        self.field().sub(ctx, a, b)
    }
    fn neg(&self, ctx: &mut Ctx, a: &Element) -> Res<Element> {
        self.owns(a)?;
        self.field().neg(ctx, a)
    }
    fn mul(&self, ctx: &mut Ctx, a: &Element, b: &Element) -> Res<Element> {
        self.owns(a)?;
        self.owns(b)?;
        self.field().mul(ctx, a, b)
    }
    fn is_zero(&self, a: &Element) -> bool {
        self.field().is_zero(a)
    }
}

impl IntegralDomain for SymbolicConstants {
    fn exact_divide(&self, ctx: &mut Ctx, a: &Element, b: &Element) -> Res<Element> {
        self.owns(a)?;
        self.owns(b)?;
        self.field().exact_divide(ctx, a, b)
    }
}

impl Field for SymbolicConstants {
    fn inverse(&self, ctx: &mut Ctx, a: &Element) -> Res<Element> {
        self.owns(a)?;
        self.field().inverse(ctx, a)
    }
}

/// Whether a factorization is the monic polynomial alone, with multiplicity one.
fn single(f: &TowerFactorization, monic: &Poly<Element>) -> bool {
    let f = &f.factors;
    f.len() == 1 && f[0].1 == 1 && f[0].0 == monic.coefficients()
}

impl AlgebraicBase for SymbolicConstants {
    type Evidence = TowerFactorization;
    /// `e` with every constant replaced by its value modulo p at `point` ([`SymbolicConstants::point`]).
    fn residue(&self, ctx: &mut Ctx, e: &Element, fp: &crate::finite::PrimeField, point: u64) -> Res<Option<u64>> {
        self.owns(e)?;
        let zp = &Zp::new(fp.prime())?;
        let values = self.point(zp, point);
        let k = self.symbols;
        let at = |ctx: &mut Ctx, p: &ZPoly| -> Res<u64> {
            let mut out = 0;
            for t in p.terms() {
                ctx.tick(k as u64)?;
                let mut term = zp.integer(ctx, &t.coefficient)?;
                for (j, &exponent) in t.powers.iter().enumerate() {
                    term = zp.mul(term, zp.pow(values[k - 1 - j], exponent));
                }
                out = zp.add(out, term);
            }
            Ok(out)
        };
        let Some(inverse) = zp.inv(at(ctx, &e.den)?) else {
            return Ok(None);
        };
        Ok(Some(zp.mul(at(ctx, &e.num)?, inverse)))
    }
    fn prove_irreducible(
        &self,
        ctx: &mut Ctx,
        _ring: &PolyRing<SymbolicConstants>,
        monic: &Poly<Element>,
    ) -> Res<Option<TowerFactorization>> {
        let Some(evidence) = factor_flat_polynomial(ctx, self.symbols, monic.coefficients())? else {
            return fail(Code::VerificationFailed, "nonzero algebraic relation");
        };
        Ok(single(&evidence, monic).then_some(evidence))
    }
    fn verify_irreducible(
        &self,
        ctx: &mut Ctx,
        _ring: &PolyRing<SymbolicConstants>,
        monic: &Poly<Element>,
        evidence: &TowerFactorization,
    ) -> Res<()> {
        verify_flat_factorization(ctx, self.symbols, monic.coefficients(), evidence)?;
        demand(
            single(evidence, monic),
            Code::VerificationFailed,
            "irreducible algebraic relation",
        )
    }
}

impl TragerBase for SymbolicConstants {
    fn base_factor(&self, ctx: &mut Ctx, _: &PolyRing<Self>, p: &Poly<Element>) -> Res<TowerFactorization> {
        match factor_flat_polynomial(ctx, self.symbols, p.coefficients())? {
            Some(e) => Ok(e),
            None => fail(Code::VerificationFailed, "nonzero base factorization"),
        }
    }
    fn base_factor_square_free(&self, ctx: &mut Ctx, _: &PolyRing<Self>, p: &Poly<Element>) -> Res<TowerFactorization> {
        match factor_flat_square_free(ctx, self.symbols, p.coefficients())? {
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
        verify_flat_factorization(ctx, self.symbols, p.coefficients(), e)
    }
    fn resultant<'t>(
        ctx: &mut Ctx,
        r: &PolyRing<AlgebraicField<'t, Self>>,
        a: &P,
        b: &P,
    ) -> Res<Resultant<Alg<Element>>> {
        direct_resultant(ctx, r, a, b)
    }
    fn check_resultant<'t>(
        ctx: &mut Ctx,
        r: &PolyRing<AlgebraicField<'t, Self>>,
        a: &P,
        b: &P,
        proof: &Resultant<Alg<Element>>,
    ) -> Res<()> {
        verify_resultant(ctx, r, a, b, proof, &mut schoolbook(r))
    }
    /// The sparse modular GCD with its coprimality certificate (9A G2a, decision 20); the Bézout GCD when the modular
    /// route gives up within its caps or finds no witness.
    fn gcd<'t>(ctx: &mut Ctx, r: &PolyRing<AlgebraicField<'t, Self>>, a: &P, b: &P) -> Res<Witnessed<Alg<Element>>> {
        if let Some(found) = coprime_gcd(ctx, r, a, b)? {
            return Ok(found);
        }
        bezout_gcd(ctx, r, a, b)
    }
    fn check_gcd<'t>(
        ctx: &mut Ctx,
        r: &PolyRing<AlgebraicField<'t, Self>>,
        a: &P,
        b: &P,
        g: &P,
        witness: &GcdWitness<Alg<Element>>,
    ) -> Res<()> {
        match witness {
            GcdWitness::Coprime { .. } => check_coprime_gcd(ctx, r, a, b, g, witness),
            _ => check_bezout_gcd(ctx, r, a, b, g, witness),
        }
    }
}

impl PresentBase for SymbolicConstants {
    const VARIABLE: &'static str = "theta";
    const FIRST_SEED: u64 = 0;
}

impl ConditionBase for SymbolicConstants {
    /// The constants are a tower's height 0, as Q is: the first algebraic level's conditions are at height 1.
    const HEIGHT: usize = 0;
    /// The element's denominator made primitive in Z[c] with a positive leading coefficient (Q(x)'s monic
    /// denominator, over Z[c]).
    fn denominator(&self, ctx: &mut Ctx, e: &Element) -> Res<Option<Element>> {
        self.check(ctx, e)?;
        let r = self.tower.ring(self.symbols);
        let (_, d) = r.primitive(ctx, &e.den)?;
        self.tower.make(ctx, self.symbols, d, r.one()).map(Some)
    }
}

impl DerivationBase for SymbolicConstants {
    fn base_derivative(&self, _: &mut Ctx, a: &Element) -> Res<Element> {
        self.owns(a)?;
        Ok(self.zero())
    }
}

impl Wire for SymbolicConstants {
    fn base_node(v: &Element) -> N {
        e::el(v)
    }
    /// Without the instance, a node of any arity k ≥ 1; [`Wire::read_value`] checks the field's k.
    fn read_base(n: &N) -> Res<Element> {
        match &**n {
            Node::Element(arity, v) if *arity >= 1 => Ok(v.clone()),
            _ => fail(BAD, "a value of Q(c)"),
        }
    }
    fn evidence_node(v: &TowerFactorization) -> N {
        e::tower_factorization(v)
    }
    /// Without the instance, at the arity of the factorization's unit; [`Wire::read_evidence_for`] fixes the field's k.
    fn read_evidence(ctx: &mut Ctx, n: &N) -> Res<TowerFactorization> {
        let x = items(n, 3, "a factorization over Q(c)")?;
        match &*x[0] {
            Node::Element(arity, _) if *arity >= 1 => d::tower_factorization(ctx, n, *arity),
            _ => fail(BAD, "a factorization over Q(c)"),
        }
    }
    fn read_value(&self, ctx: &mut Ctx, n: &N) -> Res<Element> {
        let v = d::el(n, self.symbols, "a value of Q(c)")?;
        self.check(ctx, &v)?;
        Ok(v)
    }
    fn read_evidence_for(&self, ctx: &mut Ctx, n: &N) -> Res<TowerFactorization> {
        d::tower_factorization(ctx, n, self.symbols)
    }
    const COPRIME_GCD: bool = true;
}

#[cfg(test)]
mod tests;
