// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L7 (PORT4 G2b): the resultant of two polynomials over a number field, proven by its monic Euclidean remainder
//! sequence (owner decision, 2026-12-09; port of `core/number-field-modular-resultant.ts`'s answers).
//!
//! With s₀ = a/lc(a), s₁ = b/lc(b), the monic remainder sequence is s_{i−1} = q_i·s_i + c_i·s_{i+1} (s_{i+1} monic,
//! c_i ≠ 0), until a remainder vanishes. Division with remainder is unique, so identities that hold exactly over K
//! with strictly decreasing degrees *are* that sequence, whoever produced them; no modular argument is part of the
//! proof. From it (Ansari and Monagan's URES formula, MRES, CASC 2024):
//! res(a, b) = lc(a)^deg b · lc(b)^deg a · res(s₀, s₁), res(s_{i−1}, s_i) = (−1)^(d_{i−1}·d_i) · c_i^(d_i) · res(s_i,
//! s_{i+1}), ending at res(s_{k−1}, 1) = 1, or at 0 when the last remainder s_k is not constant (then s_k is the monic
//! GCD, TypeScript's common-factor case).
//!
//! The producer computes the sequence's images modulo primes in the one-extension ring ([`crate::nf_prime`]): a prime
//! is skipped when a denominator vanishes, a degree drops, or a leading coefficient is a zero divisor; of the degree
//! sequences seen, the lexicographically largest is the true one (a bad prime drops a degree first), so a larger one
//! restarts the reconstruction. Quotients, scalars and remainders are combined in tensor coordinates and reconstructed
//! by MQRR; a candidate is compared with the next prime's images, then checked exactly (Kronecker products over Q and
//! simple extensions). The resultant is unique, so the answer is TypeScript's; the evidence is Rust's own (TypeScript
//! proves it with the Sylvester matrix's exact LU factorization).

use alloc::vec;
use alloc::vec::Vec;

use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, Ring, ring_power};
use crate::nf_kron;
use crate::nf_modular::{Accumulator, ImageRing, NumberFieldRing, check_inputs, polynomial_coordinates};
use crate::nf_prime::{PrimeImage, Primes, from_coordinates};
use crate::nf_proof::{Resultant, ResultantProof, Step};
use crate::poly::{Poly, PolyRing, divide};
use crate::rational::Rational;

/// A resultant over a number field with its proof.
pub type NumberFieldResultant = Resultant<Alg<Rational>>;

/// An exact product check `q·b = target` (Kronecker products over number fields, schoolbook otherwise).
pub type ProductCheck<'a, E> = &'a mut dyn FnMut(&mut Ctx, &Poly<E>, &Poly<E>, &Poly<E>) -> Res<bool>;

/// TypeScript's boundary value: 0 for a zero input, lc^deg for a constant one, `None` otherwise.
fn boundary<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, a: &Poly<F::E>, b: &Poly<F::E>) -> Res<Option<F::E>> {
    let k = &r.base;
    if a.is_zero() || b.is_zero() {
        return Ok(Some(k.zero()));
    }
    if a.degree() == 0 {
        return Ok(Some(ring_power(ctx, k, &r.leading(a)?, b.degree() as u64)?));
    }
    if b.degree() == 0 {
        return Ok(Some(ring_power(ctx, k, &r.leading(b)?, a.degree() as u64)?));
    }
    Ok(None)
}

/// One prime's sequence images: the degrees d₀, d₁, … (−1 appended for a vanishing remainder) and the values in
/// layout order (q₁, c₁, s₂, q₂, c₂, s₃, …), each a vector of tensor coordinates modulo p.
struct Images {
    degrees: Vec<isize>,
    values: Vec<Vec<u64>>,
    /// The same values in R's basis, for the next prime's comparison.
    native: Vec<Vec<u64>>,
}

fn images(ctx: &mut Ctx, image: &PrimeImage, ac: &[Vec<Rational>], bc: &[Vec<Rational>]) -> Res<Option<Images>> {
    let ring = ImageRing { image };
    let (Some(aa), Some(bb)) = (
        crate::nf_modular::image_of(ctx, image, ac)?,
        crate::nf_modular::image_of(ctx, image, bc)?,
    ) else {
        return Ok(None);
    };
    let (Some((mut previous, _)), Some((mut current, _))) = (ring.monic(ctx, &aa)?, ring.monic(ctx, &bb)?) else {
        return Ok(None);
    };
    let mut degrees = vec![previous.len() as isize - 1, current.len() as isize - 1];
    let mut native: Vec<Vec<u64>> = Vec::new();
    while current.len() > 1 {
        let (q, rem) = ring.divide_monic(ctx, &previous, &current)?;
        native.extend(q);
        if rem.is_empty() {
            degrees.push(-1);
            break;
        }
        let c = rem.last().cloned().unwrap_or_default();
        let Some((monic, _)) = ring.monic(ctx, &rem)? else {
            return Ok(None);
        };
        native.push(c);
        native.extend(monic.iter().cloned());
        degrees.push(monic.len() as isize - 1);
        previous = core::mem::replace(&mut current, monic);
    }
    let values = native.iter().map(|v| image.to_tensor(v)).collect();
    Ok(Some(Images {
        degrees,
        values,
        native,
    }))
}

/// The steps a reconstruction denotes, in the layout of `degrees`.
fn steps_of(
    ctx: &mut Ctx,
    r: &NumberFieldRing<'_>,
    degrees: &[isize],
    cs: &[Vec<Rational>],
) -> Res<Option<Vec<Step<Alg<Rational>>>>> {
    let k = r.base;
    let mut at = 0;
    let mut take = |ctx: &mut Ctx, n: usize| -> Res<Option<Poly<Alg<Rational>>>> {
        if at + n > cs.len() {
            return Ok(None);
        }
        let mut coefficients = Vec::with_capacity(n);
        for c in &cs[at..at + n] {
            coefficients.push(from_coordinates(ctx, &k, c)?);
        }
        at += n;
        Ok(Some(r.make(ctx, coefficients)?))
    };
    let mut steps = Vec::new();
    for i in 2..degrees.len() {
        let (before, here) = (degrees[i - 2], degrees[i - 1]);
        let Some(quotient) = take(ctx, (before - here + 1) as usize)? else {
            return Ok(None);
        };
        if degrees[i] < 0 {
            steps.push(Step {
                quotient,
                remainder: None,
            });
            break;
        }
        let Some(c) = take(ctx, 1)? else {
            return Ok(None);
        };
        let c = c.coefficients().first().cloned().unwrap_or_else(|| k.zero());
        let Some(s) = take(ctx, degrees[i] as usize + 1)? else {
            return Ok(None);
        };
        steps.push(Step {
            quotient,
            remainder: Some((c, s)),
        });
    }
    Ok(Some(steps))
}

/// Whether `a = q·b + c·s` exactly.
fn identity<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    a: &Poly<F::E>,
    q: &Poly<F::E>,
    b: &Poly<F::E>,
    rest: Option<&(F::E, Poly<F::E>)>,
    product: ProductCheck<'_, F::E>,
) -> Res<bool> {
    let target = match rest {
        Some((c, s)) => {
            let cs = r.scale(ctx, s, c)?;
            r.sub(ctx, a, &cs)?
        }
        None => a.clone(),
    };
    product(ctx, q, b, &target)
}

/// Kronecker products over Q and simple extensions, schoolbook over towers.
#[allow(clippy::type_complexity)]
fn number_field_products<'a>(
    r: &'a NumberFieldRing<'a>,
) -> impl FnMut(&mut Ctx, &Poly<Alg<Rational>>, &Poly<Alg<Rational>>, &Poly<Alg<Rational>>) -> Res<bool> + 'a {
    move |ctx, q, b, target| {
        if nf_kron::applies(&r.base) {
            nf_kron::is_product(ctx, &r.base, q, b, target)
        } else {
            Ok(r.mul(ctx, q, b)? == *target)
        }
    }
}

/// Schoolbook product checks over any field.
#[allow(clippy::type_complexity)]
pub fn schoolbook<F: Field>(
    r: &PolyRing<F>,
) -> impl FnMut(&mut Ctx, &Poly<F::E>, &Poly<F::E>, &Poly<F::E>) -> Res<bool> + '_ {
    move |ctx, q, b, target| Ok(r.mul(ctx, q, b)? == *target)
}

/// Checks a sequence against monic s₀ and s₁ and computes res(s₀, s₁) from it; `None` when an identity, a degree or
/// a normalization fails.
fn sequence_value<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    s0: &Poly<F::E>,
    s1: &Poly<F::E>,
    steps: &[Step<F::E>],
    product: ProductCheck<'_, F::E>,
) -> Res<Option<F::E>> {
    let k = &r.base;
    let (mut previous, mut current) = (s0.clone(), s1.clone());
    let mut value = k.one();
    for (i, step) in steps.iter().enumerate() {
        ctx.tick(1)?;
        if current.degree() < 1
            || !identity(
                ctx,
                r,
                &previous,
                &step.quotient,
                &current,
                step.remainder.as_ref(),
                product,
            )?
        {
            return Ok(None);
        }
        let Some((c, s)) = &step.remainder else {
            // A zero remainder: the inputs share the nonconstant factor `current`.
            return Ok((i + 1 == steps.len()).then(|| k.zero()));
        };
        let monic = s.leading().is_some_and(|l| *l == k.one());
        if k.is_zero(c) || !monic || s.degree() >= current.degree() {
            return Ok(None);
        }
        let (dp, dc) = (previous.degree(), current.degree());
        let power = ring_power(ctx, k, c, dc as u64)?;
        value = k.mul(ctx, &value, &power)?;
        if (dp * dc) % 2 == 1 {
            value = k.neg(ctx, &value)?;
        }
        previous = core::mem::replace(&mut current, s.clone());
    }
    // The sequence must end at the monic constant 1.
    Ok((current.degree() == 0).then_some(value))
}

/// res(a, b) from res(s₀, s₁).
fn scaled<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, a: &Poly<F::E>, b: &Poly<F::E>, value: &F::E) -> Res<F::E> {
    let k = &r.base;
    let la = ring_power(ctx, k, &r.leading(a)?, b.degree() as u64)?;
    let lb = ring_power(ctx, k, &r.leading(b)?, a.degree() as u64)?;
    let ab = k.mul(ctx, &la, &lb)?;
    k.mul(ctx, &ab, value)
}

fn monic_inputs<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, a: &Poly<F::E>, b: &Poly<F::E>) -> Res<[Poly<F::E>; 2]> {
    Ok([crate::poly::monic(ctx, r, a)?, crate::poly::monic(ctx, r, b)?])
}

/// A reconstructed sequence with its tensor coordinates.
type SequenceCandidate = (Vec<Step<Alg<Rational>>>, Vec<Vec<Rational>>);

/// res(a, b) over the ring's number field with its proof (TypeScript's `produceNumberFieldModularResultantWithin`).
pub fn produce_number_field_resultant(
    ctx: &mut Ctx,
    r: &NumberFieldRing<'_>,
    a: &Poly<Alg<Rational>>,
    b: &Poly<Alg<Rational>>,
) -> Res<NumberFieldResultant> {
    ctx.producer("produce_number_field_resultant")?;
    check_inputs(r, &[a, b])?;
    let k = r.base;
    if let Some(resultant) = boundary(ctx, r, a, b)? {
        return Ok(NumberFieldResultant {
            input_a: a.clone(),
            input_b: b.clone(),
            resultant,
            proof: ResultantProof::Boundary,
        });
    }
    let [s0, s1] = monic_inputs(ctx, r, a, b)?;
    let (ac, bc) = (polynomial_coordinates(&k, a)?, polynomial_coordinates(&k, b)?);
    let mut primes = Primes::new();
    let mut best: Vec<isize> = Vec::new();
    let mut crt = Accumulator::new();
    let mut candidate: Option<SequenceCandidate> = None;
    let mut products = number_field_products(r);
    loop {
        let p = primes.next_prime(ctx)?;
        let Some(image) = PrimeImage::new(ctx, &k, p)? else {
            continue;
        };
        let Some(found) = images(ctx, &image, &ac, &bc)? else {
            continue;
        };
        if found.degrees < best {
            continue;
        }
        if found.degrees > best {
            best = found.degrees.clone();
            crt = Accumulator::new();
            candidate = None;
        }
        if let Some((steps, cs)) = candidate.take() {
            let mut same = cs.len() == found.native.len();
            for (c, v) in cs.iter().zip(&found.native) {
                if !same {
                    break;
                }
                same = image.element(ctx, c)?.as_ref() == Some(v);
            }
            if same && let Some(value) = sequence_value(ctx, r, &s0, &s1, &steps, &mut products)? {
                let resultant = scaled(ctx, r, a, b, &value)?;
                return Ok(NumberFieldResultant {
                    input_a: a.clone(),
                    input_b: b.clone(),
                    resultant,
                    proof: ResultantProof::Sequence(steps),
                });
            }
        }
        crt.combine(ctx, image.field(), &found.values)?;
        if let Some(cs) = crt.reconstruct(ctx)?
            && let Some(steps) = steps_of(ctx, r, &best, &cs)?
        {
            candidate = Some((steps, cs));
        }
    }
}

/// Checks a resultant's proof over any field without producing, with the given product check.
pub fn verify_resultant<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    a: &Poly<F::E>,
    b: &Poly<F::E>,
    proof: &Resultant<F::E>,
    product: ProductCheck<'_, F::E>,
) -> Res<()> {
    demand(
        proof.input_a == *a && proof.input_b == *b,
        Code::VerificationFailed,
        "resultant explicit ordered inputs",
    )?;
    let expected = boundary(ctx, r, a, b)?;
    let value = match (&proof.proof, expected) {
        (ResultantProof::Boundary, Some(v)) => v,
        (ResultantProof::Boundary, None) => {
            return fail(Code::VerificationFailed, "positive-degree resultant evidence");
        }
        (ResultantProof::Sequence(_), Some(_)) => return fail(Code::VerificationFailed, "Brown resultant boundary"),
        (ResultantProof::Sequence(steps), None) => {
            let [s0, s1] = monic_inputs(ctx, r, a, b)?;
            let Some(value) = sequence_value(ctx, r, &s0, &s1, steps, product)? else {
                return fail(Code::VerificationFailed, "exact monic remainder sequence");
            };
            scaled(ctx, r, a, b, &value)?
        }
    };
    demand(
        value == proof.resultant,
        Code::VerificationFailed,
        "exact resultant value",
    )
}

/// Checks a number-field resultant's proof without producing (TypeScript's `verifyNumberFieldModularResultantWithin`).
pub fn verify_number_field_resultant(
    ctx: &mut Ctx,
    r: &NumberFieldRing<'_>,
    a: &Poly<Alg<Rational>>,
    b: &Poly<Alg<Rational>>,
    proof: &NumberFieldResultant,
) -> Res<()> {
    check_inputs(r, &[a, b])?;
    r.base.check(&proof.resultant)?;
    verify_resultant(ctx, r, a, b, proof, &mut number_field_products(r))
}

/// The resultant over any field by its monic remainder sequence computed directly with exact division (for fields
/// without prime images, such as extensions of Q(x)); the same proof as the modular producer's.
pub fn direct_resultant<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    a: &Poly<F::E>,
    b: &Poly<F::E>,
) -> Res<Resultant<F::E>> {
    ctx.producer("direct_resultant")?;
    if let Some(resultant) = boundary(ctx, r, a, b)? {
        return Ok(Resultant {
            input_a: a.clone(),
            input_b: b.clone(),
            resultant,
            proof: ResultantProof::Boundary,
        });
    }
    let [s0, s1] = monic_inputs(ctx, r, a, b)?;
    let (mut previous, mut current) = (s0.clone(), s1.clone());
    let mut steps = Vec::new();
    while current.degree() > 0 {
        let d = divide(ctx, r, &previous, &current)?;
        if d.remainder.is_zero() {
            steps.push(Step {
                quotient: d.quotient,
                remainder: None,
            });
            break;
        }
        let c = r.leading(&d.remainder)?;
        let s = crate::poly::monic(ctx, r, &d.remainder)?;
        steps.push(Step {
            quotient: d.quotient,
            remainder: Some((c, s.clone())),
        });
        previous = core::mem::replace(&mut current, s);
    }
    let Some(value) = sequence_value(ctx, r, &s0, &s1, &steps, &mut schoolbook(r))? else {
        return fail(Code::VerificationFailed, "direct monic remainder sequence");
    };
    let resultant = scaled(ctx, r, a, b, &value)?;
    Ok(Resultant {
        input_a: a.clone(),
        input_b: b.clone(),
        resultant,
        proof: ResultantProof::Sequence(steps),
    })
}

/// The resultant with its proof, checked (TypeScript's `produceNumberFieldModularResultant`).
pub fn number_field_resultant(
    ctx: &mut Ctx,
    r: &NumberFieldRing<'_>,
    a: &Poly<Alg<Rational>>,
    b: &Poly<Alg<Rational>>,
) -> Res<NumberFieldResultant> {
    let proof = produce_number_field_resultant(ctx, r, a, b)?;
    verify_number_field_resultant(ctx, r, a, b, &proof)?;
    Ok(proof)
}

#[cfg(test)]
mod tests;
