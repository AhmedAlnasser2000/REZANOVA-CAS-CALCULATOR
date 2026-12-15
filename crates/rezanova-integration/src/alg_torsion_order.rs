// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L32 (PORT4 G12): the only order a degree-zero divisor of the curve over C can have, from its reductions at good
//! primes (owner decision 1, 2026-12-12: Katz's primes; Rust only, TypeScript takes lcm(m₁, m₂) instead).
//!
//! At a prime 𝔭 of C over p where the curve has good reduction and 𝔭's ramification index e satisfies e < p − 1,
//! reduction is injective on the whole torsion of the Jacobian (Katz, *Galois properties of torsion points on abelian
//! varieties*, Invent. Math. 62 (1981), appendix, pp. 501–502). Every prime the search accepts qualifies, and it is
//! demanded here: C's integral relation is square-free modulo p (G4 rejects the rest), so 𝔭 is unramified (e = 1),
//! and p > n ≥ 2. Hence a divisor D of finite order N reduces to a class of order exactly N at every accepted prime.
//!
//! - The first prime: the reduced class's order m (G3/G7's search; no point count).
//! - Two more primes, of new characteristics: [m]D̄ = 0, and [m/ℓ]D̄ ≠ 0 for each prime ℓ | m; that is, the reduced
//!   order is m again. A failure proves D is not torsion.
//! - Otherwise m is the only order D can have; the test of m·D over C decides ([`crate::alg_torsion`]).
//!
//! Multiples of a reduced class are taken by double-and-add: on unique class keys along a rational place of the
//! reduced curve when one exists (G7), else on G3's class representatives against an anchor at infinity.

extern crate alloc;

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_curve::{AlgebraicCurve, CurveSetting};
use crate::alg_divisor::Divisor as SourceDivisor;
use crate::alg_reduction::{GoodReduction, find_good_reduction, verify_good_reduction};
use crate::alg_specialize::{DivisorSpecialization, specialize_divisor, verify_divisor_specialization};
use crate::class_key::{ClassKey, KeyGroup, rational_place};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::fq_factor::FqFactorization;
use crate::fq_poly::exponent_bits;
use crate::integer::{iquot, irem};
use crate::reduced_class::{
    ClassRepresentative, DivisorOrder, add_classes, class_principality, divisor_order, reduce_class,
};
use crate::reduced_curve::CurveView;
use crate::reduced_divisor::{Divisor, DivisorEntry, construct_divisor, scale_divisor};
use crate::reduced_place::decompose_places;

/// Further primes after the first (owner decision 1: three primes in all).
pub const SCREENS: usize = 2;

/// The first prime: the reduced class and its order.
#[derive(Clone, Debug)]
pub struct FirstPrime {
    /// The good reduction.
    pub reduction: GoodReduction,
    /// D̄.
    pub specialization: DivisorSpecialization,
    /// Its order m with m's factorization.
    pub order: DivisorOrder,
}

/// A further prime's check that D̄ has order m there too.
#[derive(Clone, Debug)]
pub struct Screen {
    /// The good reduction.
    pub reduction: GoodReduction,
    /// D̄.
    pub specialization: DivisorSpecialization,
    /// Whether [m]D̄ = 0.
    pub annihilated: bool,
    /// For each prime ℓ | m in order, whether [m/ℓ]D̄ = 0 (empty when [m]D̄ ≠ 0).
    pub smaller: Vec<(BigInt, bool)>,
}

impl Screen {
    /// Whether D̄'s order at this prime is m.
    pub fn agrees(&self) -> bool {
        self.annihilated && self.smaller.iter().all(|(_, zero)| !zero)
    }
}

/// The first prime and the screens, up to the first that refutes.
#[derive(Clone, Debug)]
pub struct TorsionOrder {
    /// The first prime.
    pub first: FirstPrime,
    /// The further primes, in order; a refuting screen is the last.
    pub screens: Vec<Screen>,
}

impl TorsionOrder {
    /// The only order D can have.
    pub fn candidate(&self) -> &BigInt {
        &self.first.order.order
    }

    /// Whether a screen proved D is not torsion.
    pub fn refuted(&self) -> bool {
        self.screens.iter().any(|s| !s.agrees())
    }

    /// The curve's genus (the first reduction's certified geometry).
    pub fn genus(&self) -> Res<u64> {
        u64::try_from(self.first.reduction.geometry.canonical.genus).map_err(|_| crate::execution::Error {
            code: Code::VerificationFailed,
            reason: "curve genus".into(),
        })
    }

    /// Genus one over Q with the candidate outside Mazur's list: D is not torsion (the Jacobian is an elliptic curve
    /// over Q; Mazur, *Modular curves and the Eisenstein ideal*, Publ. Math. IHÉS 47 (1977)).
    pub fn outside_mazur(&self, s: &CurveSetting<'_>) -> Res<bool> {
        if self.genus()? != 1 || s.c.dimension()? != 1 {
            return Ok(false);
        }
        Ok(!MAZUR.iter().any(|&n| *self.candidate() == BigInt::from(n)))
    }
}

/// Mazur's orders of rational torsion points on elliptic curves over Q.
pub const MAZUR: [u64; 11] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12];

/// e(𝔭/p) < p − 1 for the reduction's prime: C's integral relation square-free modulo p (so e = 1) and p ≥ 3.
pub fn katz_admissible(reduction: &GoodReduction) -> Res<()> {
    let FqFactorization::Factors { factors, .. } = &reduction.number.factors else {
        return fail(Code::VerificationFailed, "Katz admissible prime");
    };
    demand(
        reduction.number.prime.characteristic() >= 3 && factors.iter().all(|f| f.multiplicity == 1),
        Code::VerificationFailed,
        "Katz admissible prime",
    )
}

fn reduce_at(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    divisor: &SourceDivisor,
    excluded: &[u64],
) -> Res<(GoodReduction, DivisorSpecialization)> {
    let mut specialization = None;
    let reduction = find_good_reduction(ctx, s, curve, None, excluded, &mut |ctx, r| {
        specialization = Some(specialize_divisor(ctx, s, r, divisor)?);
        Ok(())
    })?;
    let Some(specialization) = specialization else {
        return fail(Code::VerificationFailed, "complete good divisor specialization");
    };
    katz_admissible(&reduction)?;
    Ok((reduction, specialization))
}

/// The reduced class group as far as multiples need it.
enum Group<'a> {
    Keys(alloc::boxed::Box<(KeyGroup<'a>, ClassKey)>),
    Classes(alloc::boxed::Box<(ClassRepresentative, ClassRepresentative)>),
}

/// G3's anchor: ⌈g/n⌉ (1 in genus zero) times the places at infinity, each to its ramification.
fn infinity_anchor(ctx: &mut Ctx, curve: &CurveView) -> Res<Divisor> {
    let u = curve.infinity.field.ring.x(ctx)?;
    let places = decompose_places(ctx, curve, &u, true)?.places;
    let n = curve.algebra.dimension as u64;
    let multiple = if curve.genus == 0 { 1 } else { curve.genus.div_ceil(n) };
    let mut input = Vec::with_capacity(places.len());
    for place in places {
        let coefficient = BigInt::from(multiple * place.ramification);
        input.push(DivisorEntry {
            place: Rc::new(place),
            coefficient,
        });
    }
    construct_divisor(ctx, curve, &input)
}

fn group<'a>(ctx: &mut Ctx, curve: &'a CurveView, divisor: &Divisor) -> Res<Group<'a>> {
    if let Some(place) = rational_place(ctx, curve)? {
        let keys = KeyGroup::new(ctx, curve, place)?;
        let one = keys.of_divisor(ctx, divisor)?;
        return Ok(Group::Keys(alloc::boxed::Box::new((keys, one))));
    }
    let anchor = infinity_anchor(ctx, curve)?;
    let empty = scale_divisor(ctx, curve, divisor, &BigInt::ZERO)?;
    let zero = reduce_class(ctx, curve, &anchor, &empty)?;
    let one = reduce_class(ctx, curve, &anchor, divisor)?;
    Ok(Group::Classes(alloc::boxed::Box::new((zero, one))))
}

/// Whether [k]D̄ = 0, by double-and-add.
fn multiple_vanishes(ctx: &mut Ctx, curve: &CurveView, group: &Group<'_>, k: &BigInt) -> Res<bool> {
    let bits = exponent_bits(ctx, k)?;
    match group {
        Group::Keys(pair) => {
            let (keys, one) = &**pair;
            let mut value = keys.zero().clone();
            let mut power = one.clone();
            for (i, bit) in bits.iter().enumerate() {
                if *bit {
                    value = keys.add(ctx, &value, &power)?;
                }
                if i + 1 < bits.len() {
                    power = keys.add(ctx, &power, &power)?;
                }
            }
            Ok(value.bytes == keys.zero().bytes)
        }
        Group::Classes(pair) => {
            let (zero, one) = &**pair;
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
            Ok(class_principality(ctx, curve, &value, zero)?.principal)
        }
    }
}

fn screen_checks(
    ctx: &mut Ctx,
    curve: &CurveView,
    divisor: &Divisor,
    order: &DivisorOrder,
) -> Res<(bool, Vec<(BigInt, bool)>)> {
    let g = group(ctx, curve, divisor)?;
    let m = &order.order;
    if !multiple_vanishes(ctx, curve, &g, m)? {
        return Ok((false, Vec::new()));
    }
    let mut smaller = Vec::with_capacity(order.factors.len());
    for (prime, _) in &order.factors {
        let quotient = iquot(ctx, m, prime)?;
        demand(
            irem(ctx, m, prime)?.is_zero(),
            Code::VerificationFailed,
            "order prime factor",
        )?;
        let zero = multiple_vanishes(ctx, curve, &g, &quotient)?;
        smaller.push((prime.clone(), zero));
        if zero {
            break;
        }
    }
    Ok((true, smaller))
}

/// The first prime's order and the screens (module docs). `divisor` has degree zero and is not empty.
pub fn torsion_order(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    divisor: &SourceDivisor,
) -> Res<TorsionOrder> {
    demand(divisor.degree == 0, Code::InvalidInput, "degree-zero torsion order")?;
    let (reduction, specialization) = reduce_at(ctx, s, curve, divisor, &[])?;
    let order = divisor_order(ctx, &reduction.model.view, &specialization.divisor)?;
    let mut excluded = alloc::vec![reduction.number.prime.characteristic()];
    let first = FirstPrime {
        reduction,
        specialization,
        order,
    };
    let mut screens = Vec::with_capacity(SCREENS);
    for _ in 0..SCREENS {
        let (reduction, specialization) = reduce_at(ctx, s, curve, divisor, &excluded)?;
        excluded.push(reduction.number.prime.characteristic());
        let (annihilated, smaller) = screen_checks(ctx, &reduction.model.view, &specialization.divisor, &first.order)?;
        let screen = Screen {
            reduction,
            specialization,
            annihilated,
            smaller,
        };
        let agrees = screen.agrees();
        screens.push(screen);
        if !agrees {
            break;
        }
    }
    Ok(TorsionOrder { first, screens })
}

/// Several divisors screened on shared primes (G13, owner decision 4 of 2026-12-12).
#[derive(Clone, Debug)]
pub enum SharedScreening {
    /// Every divisor's screens agree: each one's order and screens, in order.
    Candidates(Vec<TorsionOrder>),
    /// The first divisor a screen refutes (screen by screen, divisors in order): its index and its evidence.
    Refuted(usize, Box<TorsionOrder>),
}

/// A good, Katz-admissible reduction at which every divisor specializes, and the specializations; with `degree_one`,
/// only primes of residue degree one (PORT4 G16: over a rupture field the first good primes may be inert, and the
/// reduced divisors then live over F_(p^(f·d)); primes of degree one are a positive proportion, Chebotarev).
fn reduce_all(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    divisors: &[SourceDivisor],
    excluded: &[u64],
    degree_one: bool,
) -> Res<(GoodReduction, Vec<DivisorSpecialization>)> {
    let mut specializations = Vec::new();
    let reduction = find_good_reduction(ctx, s, curve, None, excluded, &mut |ctx, r| {
        if degree_one && r.number.residue.degree() != 1 {
            return Err(crate::execution::Error {
                code: Code::Rejected,
                reason: "a prime of residue degree one".into(),
            });
        }
        let mut out = Vec::with_capacity(divisors.len());
        for d in divisors {
            out.push(specialize_divisor(ctx, s, r, d)?);
        }
        specializations = out;
        Ok(())
    })?;
    demand(
        specializations.len() == divisors.len(),
        Code::VerificationFailed,
        "complete good divisor specialization",
    )?;
    katz_admissible(&reduction)?;
    Ok((reduction, specializations))
}

/// [`torsion_order`] for several degree-zero divisors on the same primes: the first prime's orders, then each further
/// prime screening every divisor in order, stopping at the first refuted divisor.
pub fn shared_torsion_orders(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    divisors: &[SourceDivisor],
) -> Res<SharedScreening> {
    shared_torsion_orders_by(ctx, s, curve, divisors, false)
}

/// [`shared_torsion_orders`], with `degree_one` on primes of residue degree one only (PORT4 G16's rupture fields).
pub fn shared_torsion_orders_by(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    divisors: &[SourceDivisor],
    degree_one: bool,
) -> Res<SharedScreening> {
    demand(
        divisors.iter().all(|d| d.degree == 0 && !d.entries.is_empty()),
        Code::InvalidInput,
        "nonzero degree-zero torsion orders",
    )?;
    let (reduction, specializations) = reduce_all(ctx, s, curve, divisors, &[], degree_one)?;
    let mut excluded = alloc::vec![reduction.number.prime.characteristic()];
    let mut orders = Vec::with_capacity(divisors.len());
    for specialization in specializations {
        let order = divisor_order(ctx, &reduction.model.view, &specialization.divisor)?;
        orders.push(TorsionOrder {
            first: FirstPrime {
                reduction: reduction.clone(),
                specialization,
                order,
            },
            screens: Vec::with_capacity(SCREENS),
        });
    }
    for _ in 0..SCREENS {
        let (reduction, specializations) = reduce_all(ctx, s, curve, divisors, &excluded, degree_one)?;
        excluded.push(reduction.number.prime.characteristic());
        for (i, (order, specialization)) in orders.iter_mut().zip(specializations).enumerate() {
            let view = &reduction.model.view;
            let (annihilated, smaller) = screen_checks(ctx, view, &specialization.divisor, &order.first.order)?;
            order.screens.push(Screen {
                reduction: reduction.clone(),
                specialization,
                annihilated,
                smaller,
            });
            if order.refuted() {
                return Ok(SharedScreening::Refuted(i, Box::new(order.clone())));
            }
        }
    }
    Ok(SharedScreening::Candidates(orders))
}

/// Checks a [`TorsionOrder`]: each reduction good and Katz admissible, of distinct characteristics, each
/// specialization, the first order recomputed, and each screen's checks recomputed.
pub fn verify_torsion_order(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    divisor: &SourceDivisor,
    proof: &TorsionOrder,
) -> Res<()> {
    let first = &proof.first;
    let mut characteristics = alloc::vec![first.reduction.number.prime.characteristic()];
    verify_good_reduction(ctx, s, curve, &first.reduction)?;
    katz_admissible(&first.reduction)?;
    verify_divisor_specialization(ctx, s, &first.reduction, divisor, &first.specialization)?;
    let order = divisor_order(ctx, &first.reduction.model.view, &first.specialization.divisor)?;
    demand(order == first.order, Code::VerificationFailed, "first reduced order")?;
    let refuting = proof.screens.iter().position(|screen| !screen.agrees());
    demand(
        match refuting {
            Some(i) => i + 1 == proof.screens.len(),
            None => proof.screens.len() == SCREENS,
        },
        Code::VerificationFailed,
        "complete torsion order screens",
    )?;
    for screen in &proof.screens {
        let p = screen.reduction.number.prime.characteristic();
        demand(
            !characteristics.contains(&p),
            Code::VerificationFailed,
            "screens of distinct characteristics",
        )?;
        characteristics.push(p);
        verify_good_reduction(ctx, s, curve, &screen.reduction)?;
        katz_admissible(&screen.reduction)?;
        verify_divisor_specialization(ctx, s, &screen.reduction, divisor, &screen.specialization)?;
        let (annihilated, smaller) = screen_checks(
            ctx,
            &screen.reduction.model.view,
            &screen.specialization.divisor,
            &first.order,
        )?;
        demand(
            annihilated == screen.annihilated && smaller == screen.smaller,
            Code::VerificationFailed,
            "torsion order screen",
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
