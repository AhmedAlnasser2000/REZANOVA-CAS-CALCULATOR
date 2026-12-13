// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L11 (PORT4 G3): divisor classes on a reduced curve and their orders (port of `core/reduced-class.ts`,
//! `core/reduced-class-equality.ts` and `core/reduced-divisor-order.ts`; owner decisions, 2026-12-09: TypeScript's
//! order search ported as it is, a unique class key and a hashed search decided at G7, numbered G6 then; G7 built
//! them in [`crate::class_key`], which gives TypeScript's proof).
//!
//! A degree-zero class [D] is represented against an anchor A of degree at least the genus by an effective E with
//! E ~ A + D: L(A + D)'s first basis vector f gives E = A + D + div f, kept as a pair of ideals (finite, and at
//! infinity in the local canonical form). Sums reduce E_left + E_right − A the same way. Two classes are equal iff
//! L(E_left − E_right) ≠ 0 (Hess's space of the ideal quotients). A class's order is found by a hashed baby-step
//! giant-step on unique class keys under the Hasse–Weil bound, which gives TypeScript's whole proof; on a curve
//! without a rational place, by TypeScript's search (every giant step compared with every baby step, then reduced
//! by each prime divisor with principality tests).

use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::fq_hess::{HessSpace, solve_hess};
use crate::fq_lattice::{LocalModule, lattice, normalize_local};
use crate::integer::{iadd, imul, iquot, irem, isub};
use crate::reduced_curve::{
    CurveIdeal, CurveValue, CurveView, construct_ideal, ideal_basis, invert_ideal, multiply_ideals, order_coordinates,
    vector_product,
};
use crate::reduced_divisor::{Divisor, DivisorEntry, add_divisors, construct_divisor, equal_divisors, scale_divisor};
use crate::reduced_place::decompose_places;
use crate::reduced_rr::riemann_roch;

/// A class representative (TypeScript's `ReducedClassRepresentative`, with what its answers use).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassRepresentative {
    /// D.
    pub input: Divisor,
    /// A.
    pub anchor: Divisor,
    /// E's finite ideal.
    pub finite: CurveIdeal,
    /// E's ideal at infinity before the local normalization.
    pub infinity_raw: CurveIdeal,
    /// The local normalization.
    pub infinity_local: LocalModule,
    /// E's ideal at infinity.
    pub infinity: CurveIdeal,
    /// deg E = deg A.
    pub degree: BigInt,
    /// The function of this reduction step.
    pub witness: CurveValue,
    /// The two parents of a sum.
    pub parents: Option<Rc<(ClassRepresentative, ClassRepresentative)>>,
}

pub(crate) fn shifted(
    ctx: &mut Ctx,
    curve: &CurveView,
    ideal: &CurveIdeal,
    witness: &CurveValue,
) -> Res<crate::alg_matrix::Matrix<crate::fq_lattice::FqFraction>> {
    let order = curve.order(ideal.infinity);
    let coordinates = order_coordinates(ctx, order, witness)?;
    let mut rows = Vec::with_capacity(ideal.lattice.basis.len());
    for row in &ideal.lattice.basis {
        rows.push(vector_product(ctx, order, row, &coordinates)?);
    }
    Ok(rows)
}

struct Output {
    finite: CurveIdeal,
    infinity_raw: CurveIdeal,
    infinity_local: LocalModule,
    infinity: CurveIdeal,
}

fn output(
    ctx: &mut Ctx,
    curve: &CurveView,
    finite: &CurveIdeal,
    infinity: &CurveIdeal,
    witness: &CurveValue,
) -> Res<Output> {
    let a = &curve.algebra;
    let rows = shifted(ctx, curve, finite, witness)?;
    let fin = construct_ideal(ctx, a, &curve.finite, &rows)?;
    let rows = shifted(ctx, curve, infinity, witness)?;
    let raw = construct_ideal(ctx, a, &curve.infinity, &rows)?;
    let local = normalize_local(ctx, &curve.infinity.field, &raw.lattice.basis)?;
    let inf = construct_ideal(ctx, a, &curve.infinity, &local.basis)?;
    demand(
        fin.lattice
            .basis
            .iter()
            .all(|row| row.iter().all(|v| v.denominator().degree() == 0)),
        Code::VerificationFailed,
        "effective bounded finite class ideal",
    )?;
    Ok(Output {
        finite: fin,
        infinity_raw: raw,
        infinity_local: local,
        infinity: inf,
    })
}

/// [D] against the anchor A (TypeScript's `reduceFiniteDivisorClass`).
pub fn reduce_class(ctx: &mut Ctx, curve: &CurveView, anchor: &Divisor, input: &Divisor) -> Res<ClassRepresentative> {
    demand(
        input.degree.is_zero() && anchor.degree >= BigInt::from(curve.genus),
        Code::InvalidInput,
        "complete finite class reduction degrees",
    )?;
    let request = add_divisors(ctx, curve, anchor, input)?;
    let space = riemann_roch(ctx, curve, &request)?;
    let Some(witness) = space.basis.first().cloned() else {
        return fail(Code::VerificationFailed, "Riemann-Roch class representative existence");
    };
    let a = &curve.algebra;
    let finite_inverse = invert_ideal(ctx, a, &curve.finite, &space.finite.ideal)?.result;
    let infinity_inverse = invert_ideal(ctx, a, &curve.infinity, &space.infinity.ideal)?.result;
    let out = output(ctx, curve, &finite_inverse, &infinity_inverse, &witness)?;
    Ok(ClassRepresentative {
        input: input.clone(),
        anchor: anchor.clone(),
        finite: out.finite,
        infinity_raw: out.infinity_raw,
        infinity_local: out.infinity_local,
        infinity: out.infinity,
        degree: anchor.degree.clone(),
        witness,
        parents: None,
    })
}

/// Hess's space of the two charts' ideals (their lattices in the algebra's coordinates).
pub(crate) fn bounded_space(
    ctx: &mut Ctx,
    curve: &CurveView,
    finite: &CurveIdeal,
    infinity: &CurveIdeal,
) -> Res<HessSpace> {
    let n = curve.algebra.dimension;
    let rows = ideal_basis(ctx, &curve.finite, finite)?;
    let fl = lattice(ctx, &curve.finite.field, &rows, n)?;
    let rows = ideal_basis(ctx, &curve.infinity, infinity)?;
    let il = lattice(ctx, &curve.infinity.field, &rows, n)?;
    solve_hess(ctx, &curve.finite.field, &fl, &curve.infinity.field, &il)
}

/// [D_left] + [D_right] (TypeScript's `addFiniteDivisorClasses`).
pub fn add_classes(
    ctx: &mut Ctx,
    curve: &CurveView,
    left: &ClassRepresentative,
    right: &ClassRepresentative,
) -> Res<ClassRepresentative> {
    demand(
        equal_divisors(ctx, curve, &left.anchor, &right.anchor)?,
        Code::DomainMismatch,
        "class addition common anchor",
    )?;
    let a = &curve.algebra;
    let input = add_divisors(ctx, curve, &left.input, &right.input)?;
    let anchor_space = riemann_roch(ctx, curve, &left.anchor)?;
    let anchor_finite_inverse = invert_ideal(ctx, a, &curve.finite, &anchor_space.finite.ideal)?.result;
    let anchor_infinity_inverse = invert_ideal(ctx, a, &curve.infinity, &anchor_space.infinity.ideal)?.result;
    let finite_sum = multiply_ideals(ctx, a, &curve.finite, &left.finite, &right.finite)?;
    let infinity_sum = multiply_ideals(ctx, a, &curve.infinity, &left.infinity, &right.infinity)?;
    let finite_inverse = invert_ideal(ctx, a, &curve.finite, &finite_sum)?.result;
    let infinity_inverse = invert_ideal(ctx, a, &curve.infinity, &infinity_sum)?.result;
    let finite_request = multiply_ideals(ctx, a, &curve.finite, &finite_inverse, &anchor_finite_inverse)?;
    let infinity_request = multiply_ideals(ctx, a, &curve.infinity, &infinity_inverse, &anchor_infinity_inverse)?;
    let space = bounded_space(ctx, curve, &finite_request, &infinity_request)?;
    let Some(first) = space.basis.first() else {
        return fail(Code::VerificationFailed, "complete bounded class addition space");
    };
    let witness = a.make(ctx, first.clone())?;
    let finite_base = multiply_ideals(ctx, a, &curve.finite, &finite_sum, &anchor_space.finite.ideal)?;
    let infinity_base = multiply_ideals(ctx, a, &curve.infinity, &infinity_sum, &anchor_space.infinity.ideal)?;
    let out = output(ctx, curve, &finite_base, &infinity_base, &witness)?;
    Ok(ClassRepresentative {
        input,
        anchor: left.anchor.clone(),
        finite: out.finite,
        infinity_raw: out.infinity_raw,
        infinity_local: out.infinity_local,
        infinity: out.infinity,
        degree: left.anchor.degree.clone(),
        witness,
        parents: Some(Rc::new((left.clone(), right.clone()))),
    })
}

/// A class as the effective ideal pair compared by [`class_equality`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdealPair {
    /// The finite ideal.
    pub finite: CurveIdeal,
    /// The ideal at infinity.
    pub infinity: CurveIdeal,
    /// The degree.
    pub degree: BigInt,
}

impl ClassRepresentative {
    /// The representative's ideal pair.
    pub fn pair(&self) -> IdealPair {
        IdealPair {
            finite: self.finite.clone(),
            infinity: self.infinity.clone(),
            degree: self.degree.clone(),
        }
    }
}

/// TypeScript's `ReducedClassEquality`: the space of L(E_left − E_right) and its first vector.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassEquality {
    /// Hess's space.
    pub space: HessSpace,
    /// Its first vector, when the classes are equal.
    pub witness: Option<CurveValue>,
}

/// Whether two classes are equal (TypeScript's `decideReducedClassEquality`).
pub fn class_equality(ctx: &mut Ctx, curve: &CurveView, left: &IdealPair, right: &IdealPair) -> Res<ClassEquality> {
    demand(
        left.degree == right.degree,
        Code::InvalidInput,
        "degree-zero class comparison",
    )?;
    let a = &curve.algebra;
    let finite_inverse = invert_ideal(ctx, a, &curve.finite, &right.finite)?.result;
    let infinity_inverse = invert_ideal(ctx, a, &curve.infinity, &right.infinity)?.result;
    let finite_product = multiply_ideals(ctx, a, &curve.finite, &left.finite, &finite_inverse)?;
    let infinity_product = multiply_ideals(ctx, a, &curve.infinity, &left.infinity, &infinity_inverse)?;
    let space = bounded_space(ctx, curve, &finite_product, &infinity_product)?;
    let witness = match space.basis.first() {
        Some(first) => Some(a.make(ctx, first.clone())?),
        None => None,
    };
    Ok(ClassEquality { space, witness })
}

/// One factor of a factored witness.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactoredValue {
    /// The function.
    pub value: CurveValue,
    /// Its exponent.
    pub exponent: BigInt,
}

fn factors(ctx: &mut Ctx, node: &ClassRepresentative) -> Res<Vec<FactoredValue>> {
    let mut out: Vec<FactoredValue> = Vec::new();
    let mut add = |ctx: &mut Ctx, v: &CurveValue, e: &BigInt| -> Res<()> {
        match out.iter_mut().find(|f| f.value == *v) {
            Some(f) => f.exponent = iadd(ctx, &f.exponent, e)?,
            None => out.push(FactoredValue {
                value: v.clone(),
                exponent: e.clone(),
            }),
        }
        Ok(())
    };
    add(ctx, &node.witness, &BigInt::from(1))?;
    if let Some(parents) = &node.parents {
        for parent in [&parents.0, &parents.1] {
            for f in factors(ctx, parent)? {
                add(ctx, &f.value, &f.exponent)?;
            }
        }
    }
    Ok(out)
}

/// TypeScript's `ReducedClassPrincipality`: the decision and, when principal, the factored witness.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClassPrincipality {
    /// Whether the class is trivial.
    pub principal: bool,
    /// The factored witness of a principal class.
    pub witness: Option<Vec<FactoredValue>>,
}

/// Whether a class representative is the zero class (TypeScript's `decideFiniteClassPrincipality`).
pub fn class_principality(
    ctx: &mut Ctx,
    curve: &CurveView,
    representative: &ClassRepresentative,
    zero: &ClassRepresentative,
) -> Res<ClassPrincipality> {
    let equality = class_equality(ctx, curve, &representative.pair(), &zero.pair())?;
    let Some(w) = equality.witness else {
        return Ok(ClassPrincipality {
            principal: false,
            witness: None,
        });
    };
    let mut witness = vec![FactoredValue {
        value: w,
        exponent: BigInt::from(1),
    }];
    witness.extend(factors(ctx, zero)?);
    for f in factors(ctx, representative)? {
        witness.push(FactoredValue {
            value: f.value,
            exponent: -f.exponent,
        });
    }
    Ok(ClassPrincipality {
        principal: true,
        witness: Some(witness),
    })
}

/// A positive integer's prime factorization by trial division (TypeScript's `factorPositiveInteger`).
pub fn factor_positive_integer(ctx: &mut Ctx, input: &BigInt) -> Res<Vec<(BigInt, BigInt)>> {
    demand(
        input > &BigInt::ZERO,
        Code::InvalidInput,
        "positive integer factorization",
    )?;
    let mut out = Vec::new();
    let mut value = input.clone();
    let mut d = BigInt::from(2u64);
    loop {
        let square = imul(ctx, &d, &d)?;
        if square > value {
            break;
        }
        let mut multiplicity = BigInt::ZERO;
        while irem(ctx, &value, &d)?.is_zero() {
            value = iquot(ctx, &value, &d)?;
            multiplicity = iadd(ctx, &multiplicity, &BigInt::from(1u64))?;
        }
        if !multiplicity.is_zero() {
            out.push((d.clone(), multiplicity));
        }
        d = iadd(ctx, &d, &BigInt::from(1u64))?;
    }
    if value > BigInt::from(1u64) {
        out.push((value, BigInt::from(1u64)));
    }
    verify_integer_factors(ctx, input, &out)?;
    Ok(out)
}

/// ⌈√value⌉ (TypeScript's `ceilIntegerSquareRoot`).
pub fn ceil_sqrt(ctx: &mut Ctx, value: &BigInt) -> Res<BigInt> {
    demand(!value.is_negative(), Code::InvalidInput, "integer square-root input")?;
    let Some(root) = value.isqrt() else {
        return fail(Code::InvalidInput, "integer square-root input");
    };
    let square = imul(ctx, &root, &root)?;
    if square == *value {
        Ok(root)
    } else {
        iadd(ctx, &root, &BigInt::from(1u64))
    }
}

/// The Hasse–Weil search range (TypeScript's `FiniteJacobianBound`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JacobianBound {
    /// q.
    pub size: BigInt,
    /// g.
    pub genus: BigInt,
    /// ⌈√q⌉.
    pub root: BigInt,
    /// (⌈√q⌉ + 1)^{2g}.
    pub upper: BigInt,
    /// ⌈√upper⌉.
    pub step: BigInt,
}

/// TypeScript's `finiteJacobianBound`.
pub fn jacobian_bound(ctx: &mut Ctx, size: &BigInt, genus: u64) -> Res<JacobianBound> {
    demand(
        size > &BigInt::from(1u64),
        Code::InvalidInput,
        "finite Jacobian dimensions",
    )?;
    let root = ceil_sqrt(ctx, size)?;
    let base = iadd(ctx, &root, &BigInt::from(1u64))?;
    let mut upper = BigInt::from(1u64);
    for _ in 0..2 * genus {
        upper = imul(ctx, &upper, &base)?;
    }
    let step = ceil_sqrt(ctx, &upper)?;
    let proof = JacobianBound {
        size: size.clone(),
        genus: BigInt::from(genus),
        root,
        upper,
        step,
    };
    verify_jacobian_bound(ctx, size, &BigInt::from(genus), &proof)?;
    Ok(proof)
}

/// TypeScript's `verifyFiniteJacobianBound`.
pub fn verify_jacobian_bound(ctx: &mut Ctx, size: &BigInt, genus: &BigInt, proof: &JacobianBound) -> Res<()> {
    demand(
        proof.size == *size && proof.genus == *genus,
        Code::VerificationFailed,
        "finite Jacobian exact bound request",
    )?;
    let one = BigInt::from(1u64);
    let root2 = imul(ctx, &proof.root, &proof.root)?;
    let less = isub(ctx, &proof.root, &one)?;
    let less2 = imul(ctx, &less, &less)?;
    demand(
        !proof.root.is_negative() && root2 >= *size && (proof.root.is_zero() || less2 < *size),
        Code::VerificationFailed,
        "integer Hasse-Weil root",
    )?;
    let base = iadd(ctx, &proof.root, &one)?;
    let mut expected = one.clone();
    let mut i = BigInt::ZERO;
    let twice = imul(ctx, &BigInt::from(2u64), genus)?;
    while i < twice {
        expected = imul(ctx, &expected, &base)?;
        i = iadd(ctx, &i, &one)?;
    }
    let step2 = imul(ctx, &proof.step, &proof.step)?;
    let below = isub(ctx, &proof.step, &one)?;
    let below2 = imul(ctx, &below, &below)?;
    demand(
        expected == proof.upper && proof.step > BigInt::ZERO && step2 >= proof.upper && below2 < proof.upper,
        Code::VerificationFailed,
        "integer complete Hasse-Weil search range",
    )
}

pub(crate) fn is_factor_prime(ctx: &mut Ctx, p: &BigInt) -> Res<bool> {
    if p < &BigInt::from(2u64) {
        return Ok(false);
    }
    let mut d = BigInt::from(2u64);
    loop {
        let square = imul(ctx, &d, &d)?;
        if square > *p {
            return Ok(true);
        }
        if irem(ctx, p, &d)?.is_zero() {
            return Ok(false);
        }
        d = iadd(ctx, &d, &BigInt::from(1u64))?;
    }
}

/// TypeScript's `verifyPositiveIntegerFactors`: primes in increasing order, positive multiplicities, the product.
pub fn verify_integer_factors(ctx: &mut Ctx, input: &BigInt, proof: &[(BigInt, BigInt)]) -> Res<()> {
    demand(
        input > &BigInt::ZERO,
        Code::VerificationFailed,
        "positive integer factor input",
    )?;
    let mut value = BigInt::from(1u64);
    let mut previous = BigInt::from(1u64);
    for (prime, multiplicity) in proof {
        demand(
            is_factor_prime(ctx, prime)?,
            Code::VerificationFailed,
            "factorization prime",
        )?;
        demand(
            prime > &previous && multiplicity > &BigInt::ZERO,
            Code::VerificationFailed,
            "complete ordered prime factorization",
        )?;
        let mut i = BigInt::ZERO;
        while &i < multiplicity {
            value = imul(ctx, &value, prime)?;
            i = iadd(ctx, &i, &BigInt::from(1u64))?;
        }
        previous = prime.clone();
    }
    demand(
        value == *input,
        Code::VerificationFailed,
        "complete integer prime reconstruction",
    )
}

/// A degree-zero divisor's order in the class group (TypeScript's `ReducedDivisorOrder`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DivisorOrder {
    /// The search range.
    pub bound: JacobianBound,
    /// The multiple the search found.
    pub search_multiple: BigInt,
    /// The order.
    pub order: BigInt,
    /// Its prime factorization.
    pub factors: Vec<(BigInt, BigInt)>,
}

/// TypeScript's `decideReducedDivisorOrder`: its proof, the search multiple included. With a rational place the
/// order comes from the hashed search on unique class keys ([`crate::class_key`]) and the search multiple from the
/// order; without one, TypeScript's search runs as it is.
pub fn divisor_order(ctx: &mut Ctx, curve: &CurveView, divisor: &Divisor) -> Res<DivisorOrder> {
    demand(
        divisor.degree.is_zero(),
        Code::InvalidInput,
        "finite degree-zero class order",
    )?;
    let bound = jacobian_bound(ctx, curve.algebra.constants.size(), curve.genus)?;
    if divisor.entries.is_empty() {
        return Ok(DivisorOrder {
            bound,
            search_multiple: BigInt::from(1u64),
            order: BigInt::from(1u64),
            factors: Vec::new(),
        });
    }
    let Some(order) = crate::class_key::key_order(ctx, curve, divisor, &bound)? else {
        return pairwise_order(ctx, curve, divisor, bound);
    };
    let search_multiple = crate::class_key::first_match(ctx, &order, &bound.step)?;
    let factors = factor_positive_integer(ctx, &order)?;
    Ok(DivisorOrder {
        bound,
        search_multiple,
        order,
        factors,
    })
}

/// TypeScript's search as it is: every giant step compared with every baby step by a full equality test, the
/// first match reduced by primes through principality tests (curves without a rational place, and the reference the
/// keyed search is tested against).
pub fn pairwise_order(ctx: &mut Ctx, curve: &CurveView, divisor: &Divisor, bound: JacobianBound) -> Res<DivisorOrder> {
    let u = curve.infinity.field.ring.x(ctx)?;
    let infinity = decompose_places(ctx, curve, &u, true)?;
    let n = curve.algebra.dimension as u64;
    let multiple = if curve.genus == 0 { 1 } else { curve.genus.div_ceil(n) };
    let mut anchor_input = Vec::with_capacity(infinity.places.len());
    for place in infinity.places {
        let coefficient = BigInt::from(multiple * place.ramification);
        anchor_input.push(DivisorEntry {
            place: Rc::new(place),
            coefficient,
        });
    }
    let anchor = construct_divisor(ctx, curve, &anchor_input)?;
    let empty = scale_divisor(ctx, curve, divisor, &BigInt::ZERO)?;
    let zero = reduce_class(ctx, curve, &anchor, &empty)?;
    let one = if divisor.entries.is_empty() {
        zero.clone()
    } else {
        reduce_class(ctx, curve, &anchor, divisor)?
    };
    let representative = |ctx: &mut Ctx, exponent: &BigInt| -> Res<ClassRepresentative> {
        let bits = crate::fq_poly::exponent_bits(ctx, exponent)?;
        let mut value = zero.clone();
        let mut power = one.clone();
        for (i, bit) in bits.iter().enumerate() {
            if *bit {
                value = add_classes(ctx, curve, &value, &power)?;
            }
            if i + 1 < bits.len() {
                power = add_classes(ctx, curve, &power, &power)?;
            }
        }
        Ok(value)
    };
    let mut candidate = BigInt::from(1u64);
    if !divisor.entries.is_empty() {
        let mut babies = vec![zero.clone()];
        let mut i = BigInt::from(1u64);
        while i < bound.step {
            let next = add_classes(ctx, curve, babies.last().unwrap_or(&zero), &one)?;
            babies.push(next);
            i = iadd(ctx, &i, &BigInt::from(1u64))?;
        }
        let step = add_classes(ctx, curve, babies.last().unwrap_or(&zero), &one)?;
        let mut giant = step.clone();
        let mut j = BigInt::from(1u64);
        let mut found = false;
        'outer: loop {
            let jm1 = isub(ctx, &j, &BigInt::from(1u64))?;
            if imul(ctx, &jm1, &bound.step)? >= bound.upper {
                break;
            }
            if j > BigInt::from(1u64) {
                giant = add_classes(ctx, curve, &giant, &step)?;
            }
            for (k, baby) in babies.iter().enumerate() {
                let js = imul(ctx, &j, &bound.step)?;
                let value = isub(ctx, &js, &BigInt::from(k as u64))?;
                if value <= BigInt::ZERO || value > bound.upper {
                    continue;
                }
                if class_equality(ctx, curve, &giant.pair(), &baby.pair())?
                    .witness
                    .is_some()
                {
                    candidate = value;
                    found = true;
                    break 'outer;
                }
            }
            j = iadd(ctx, &j, &BigInt::from(1u64))?;
        }
        demand(found, Code::VerificationFailed, "complete BSGS finite group coverage")?;
    }
    let mut order = candidate.clone();
    for (prime, _) in factor_positive_integer(ctx, &candidate)? {
        while irem(ctx, &order, &prime)?.is_zero() {
            let quotient = iquot(ctx, &order, &prime)?;
            let r = representative(ctx, &quotient)?;
            if !class_principality(ctx, curve, &r, &zero)?.principal {
                break;
            }
            order = quotient;
        }
    }
    let factors = factor_positive_integer(ctx, &order)?;
    Ok(DivisorOrder {
        bound,
        search_multiple: candidate,
        order,
        factors,
    })
}

#[cfg(test)]
mod tests;
