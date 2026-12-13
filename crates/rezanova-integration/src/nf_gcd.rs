// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L6 (PORT4 G2a, over `nf_prime`): the monic GCD over a number field by modular images, with its certificate (port of
//! `core/number-field-modular-gcd.ts` and `core/rational-modular-gcd.ts`).
//!
//! The method is Brown's dense modular GCD as Monagan and van Hoeij carry it to number fields (ISSAC 2002; arXiv
//! 1601.01038), each prime's image computed in one simple extension ([`crate::nf_prime`], Ansari and Monagan):
//! - for each prime, the inputs' images in R[x], R = F_p[z]/(M), and their monic Euclidean GCD with its Bézout
//!   identity; a prime is skipped when a denominator vanishes, the degree drops, or a leading coefficient is a zero
//!   divisor (TypeScript skips the same kinds of primes);
//! - the lowest degree wins (Brown): a lower degree restarts the reconstruction;
//! - the GCD's images are combined by Chinese remaindering in the tower's tensor coordinates over Q, and each coordinate
//!   reconstructed by Monagan's maximal quotient rational reconstruction (MQRR), which needs about half the primes of
//!   Wang's balanced bounds when numerators and denominators differ in size;
//! - a reconstructed candidate is first compared with the next prime's image (a cheap modular check), and only then
//!   divided into the inputs exactly over the number field.
//!
//! The certificate is TypeScript's kind, and the Chinese remaindering is never its authority: exact division (the
//! candidate divides both inputs, with the quotients) and one prime's degree evidence, s·ā + t·b̄ = ḡ in R[x] with ḡ
//! monic and lc(b̄) a unit. If the true GCD has degree k, the principal subresultant coefficients of a and b below k
//! vanish over K, hence in R; in every residue field of R, ā and b̄ (of full degree) then have a GCD of degree at
//! least k, and ḡ, a nonzero element of (ā, b̄) with a unit leading coefficient, has degree at least k. A common
//! divisor of degree deg ḡ is therefore the GCD. The evidence is Rust's own (G1's decision): the prime, the
//! primitive-element trial (so that a verifier rebuilds the same ring), and ḡ, s, t in R's power basis.
//!
//! The answer (the monic GCD and the quotients) is unique, so it is TypeScript's; only the primes and the images
//! differ (TypeScript counts primes up from 2 and reduces level by level).

use alloc::vec::Vec;

use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::nf_kron;
use crate::nf_modular::{
    Accumulator, ImagePoly, ImageRing, NumberFieldRing, check_inputs, image_of, native, polynomial_coordinates, rebuild,
};
use crate::nf_prime::{PrimeImage, Primes, Trial};
use crate::poly::{Poly, divide};
use crate::rational::Rational;

/// One prime's degree evidence (Rust's own): s·ā + t·b̄ = ḡ in R[x], ḡ monic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GcdBound {
    /// The prime.
    pub prime: u64,
    /// The primitive-element trial that built R.
    pub trial: Trial,
    /// ḡ.
    pub gcd: ImagePoly,
    /// The cofactor of ā.
    pub s: ImagePoly,
    /// The cofactor of b̄.
    pub t: ImagePoly,
}

/// How the GCD's degree is proven.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GcdKind {
    /// A zero or constant input decides it.
    Trivial,
    /// One prime's degree evidence.
    Modular,
}

/// The monic GCD over a number field with its certificate (TypeScript's `NumberFieldModularGcdCertificate`).
#[derive(Clone, Debug, PartialEq)]
pub struct NumberFieldGcd {
    /// How the degree is proven.
    pub kind: GcdKind,
    /// The first input.
    pub input_a: Poly<Alg<Rational>>,
    /// The second input.
    pub input_b: Poly<Alg<Rational>>,
    /// The monic GCD (zero only when both inputs are zero).
    pub gcd: Poly<Alg<Rational>>,
    /// `input_a / gcd`.
    pub quotient_a: Poly<Alg<Rational>>,
    /// `input_b / gcd`.
    pub quotient_b: Poly<Alg<Rational>>,
    /// The degree evidence of a modular certificate.
    pub bound: Option<GcdBound>,
}

/// A reconstructed GCD with its tensor coordinates.
type Candidate = (Poly<Alg<Rational>>, Vec<Vec<Rational>>);

/// The certificate when the candidate divides both inputs exactly; `None` otherwise.
fn certificate(
    ctx: &mut Ctx,
    r: &NumberFieldRing<'_>,
    a: &Poly<Alg<Rational>>,
    b: &Poly<Alg<Rational>>,
    gcd: Poly<Alg<Rational>>,
    bound: Option<GcdBound>,
) -> Res<Option<NumberFieldGcd>> {
    let mut quotients = Vec::with_capacity(2);
    for p in [a, b] {
        if gcd.is_zero() {
            if !p.is_zero() {
                return Ok(None);
            }
            quotients.push(r.zero());
            continue;
        }
        let d = divide(ctx, r, p, &gcd)?;
        if !d.remainder.is_zero() {
            return Ok(None);
        }
        quotients.push(d.quotient);
    }
    let [quotient_a, quotient_b]: [Poly<Alg<Rational>>; 2] = match quotients.try_into() {
        Ok(pair) => pair,
        Err(_) => return fail(Code::VerificationFailed, "GCD quotients"),
    };
    ctx.allocate(7)?;
    Ok(Some(NumberFieldGcd {
        kind: if bound.is_none() {
            GcdKind::Trivial
        } else {
            GcdKind::Modular
        },
        input_a: a.clone(),
        input_b: b.clone(),
        gcd,
        quotient_a,
        quotient_b,
        bound,
    }))
}

/// The monic GCD of `a` and `b` over the ring's number field with its certificate (TypeScript's
/// `produceNumberFieldModularGcdWithin`).
pub fn produce_number_field_gcd(
    ctx: &mut Ctx,
    r: &NumberFieldRing<'_>,
    a: &Poly<Alg<Rational>>,
    b: &Poly<Alg<Rational>>,
) -> Res<NumberFieldGcd> {
    ctx.producer("produce_number_field_gcd")?;
    modular_gcd(ctx, r, a, b)
}

/// The modular GCD as arithmetic, allowed during replay like Euclid's: its value is unique and the quotients are
/// exact, so nothing it returns is a search's choice (PORT4 G9's curve fields reduce their fractions with it).
pub(crate) fn modular_gcd(
    ctx: &mut Ctx,
    r: &NumberFieldRing<'_>,
    a: &Poly<Alg<Rational>>,
    b: &Poly<Alg<Rational>>,
) -> Res<NumberFieldGcd> {
    check_inputs(r, &[a, b])?;
    let k = r.base;
    if a.is_zero() || b.is_zero() || a.degree() == 0 || b.degree() == 0 {
        let gcd = if a.is_zero() && b.is_zero() {
            r.zero()
        } else if a.degree() == 0 || b.degree() == 0 {
            r.one()
        } else {
            let nonzero = if a.is_zero() { b } else { a };
            crate::poly::monic(ctx, r, nonzero)?
        };
        let Some(out) = certificate(ctx, r, a, b, gcd, None)? else {
            return fail(Code::VerificationFailed, "trivial number-field GCD");
        };
        return Ok(out);
    }
    let (ac, bc) = (polynomial_coordinates(&k, a)?, polynomial_coordinates(&k, b)?);
    let mut degree = a.degree().min(b.degree()) as usize;
    let mut primes = Primes::new();
    // Over Q and simple extensions the quotients are rebuilt from the images too and checked by Kronecker products
    // (G2b); over towers the confirmed candidate is divided into the inputs exactly.
    let cofactors = nf_kron::applies(&k);
    let (mut crt, mut crt_a, mut crt_b) = (Accumulator::new(), Accumulator::new(), Accumulator::new());
    // The last reconstruction, awaiting the next prime's check, with its tensor coordinates.
    let mut candidate: Option<Candidate> = None;
    loop {
        let p = primes.next_prime(ctx)?;
        let Some(image) = PrimeImage::new(ctx, &k, p)? else {
            continue;
        };
        let ring = ImageRing { image: &image };
        let (Some(aa), Some(bb)) = (image_of(ctx, &image, &ac)?, image_of(ctx, &image, &bc)?) else {
            continue;
        };
        let Some((g, s, t)) = ring.bezout(ctx, &aa, &bb)? else {
            continue;
        };
        let d = g.len() - 1;
        if d > degree {
            continue;
        }
        if d < degree {
            degree = d;
            (crt, crt_a, crt_b) = (Accumulator::new(), Accumulator::new(), Accumulator::new());
            candidate = None;
        }
        let bound = GcdBound {
            prime: p,
            trial: image.trial,
            gcd: g.clone(),
            s,
            t,
        };
        if degree == 0 {
            let Some(out) = certificate(ctx, r, a, b, r.one(), Some(bound))? else {
                return fail(Code::VerificationFailed, "modular coprime inputs");
            };
            return Ok(out);
        }
        let tensor = |p: &ImagePoly| -> Vec<Vec<u64>> { p.iter().map(|c| image.to_tensor(c)).collect() };
        crt.combine(ctx, image.field(), &tensor(&g))?;
        if cofactors {
            let (qa, ra) = ring.divide_monic(ctx, &aa, &g)?;
            let (qb, rb) = ring.divide_monic(ctx, &bb, &g)?;
            demand(
                ra.is_empty() && rb.is_empty(),
                Code::VerificationFailed,
                "modular GCD divides its inputs",
            )?;
            crt_a.combine(ctx, image.field(), &tensor(&qa))?;
            crt_b.combine(ctx, image.field(), &tensor(&qb))?;
        }
        let confirmed = match &candidate {
            Some((_, cs)) => image_of(ctx, &image, cs)?.as_ref() == Some(&g),
            None => false,
        };
        if confirmed && let Some((c, cs)) = candidate.take() {
            if !cofactors {
                if let Some(out) = certificate(ctx, r, a, b, c, Some(bound))? {
                    return Ok(out);
                }
            } else {
                match (rebuild(ctx, r, &crt_a)?, rebuild(ctx, r, &crt_b)?) {
                    (Some(qa), Some(qb)) => {
                        if nf_kron::is_product(ctx, &k, &c, &qa, a)? && nf_kron::is_product(ctx, &k, &c, &qb, b)? {
                            ctx.allocate(7)?;
                            return Ok(NumberFieldGcd {
                                kind: GcdKind::Modular,
                                input_a: a.clone(),
                                input_b: b.clone(),
                                gcd: c,
                                quotient_a: qa,
                                quotient_b: qb,
                                bound: Some(bound),
                            });
                        }
                    }
                    // The quotients need more primes than the GCD: keep the confirmed candidate.
                    _ => {
                        candidate = Some((c, cs));
                        continue;
                    }
                }
            }
        }
        if let Some(cs) = crt.reconstruct(ctx)? {
            let c = native(ctx, r, &cs)?;
            if c.degree() == degree as isize && r.leading(&c)? == k.one() {
                candidate = Some((c, cs));
            }
        }
    }
}

/// Checks a GCD certificate without producing (TypeScript's `verifyNumberFieldModularGcdWithin`).
pub fn verify_number_field_gcd(
    ctx: &mut Ctx,
    r: &NumberFieldRing<'_>,
    a: &Poly<Alg<Rational>>,
    b: &Poly<Alg<Rational>>,
    proof: &NumberFieldGcd,
) -> Res<()> {
    check_inputs(r, &[a, b])?;
    demand(
        proof.input_a == *a && proof.input_b == *b,
        Code::VerificationFailed,
        "number-field GCD explicit inputs",
    )?;
    check_inputs(r, &[&proof.gcd, &proof.quotient_a, &proof.quotient_b])?;
    let divides = if nf_kron::applies(&r.base) {
        nf_kron::is_product(ctx, &r.base, &proof.gcd, &proof.quotient_a, a)?
            && nf_kron::is_product(ctx, &r.base, &proof.gcd, &proof.quotient_b, b)?
    } else {
        r.mul(ctx, &proof.gcd, &proof.quotient_a)? == *a && r.mul(ctx, &proof.gcd, &proof.quotient_b)? == *b
    };
    demand(
        divides,
        Code::VerificationFailed,
        "number-field GCD quotient reconstruction",
    )?;
    if proof.gcd.is_zero() {
        return demand(
            proof.kind == GcdKind::Trivial && proof.bound.is_none() && a.is_zero() && b.is_zero(),
            Code::VerificationFailed,
            "zero GCD coverage",
        );
    }
    demand(
        r.leading(&proof.gcd)? == r.base.one(),
        Code::VerificationFailed,
        "number-field monic GCD",
    )?;
    if proof.kind == GcdKind::Trivial {
        demand(
            proof.bound.is_none() && (a.is_zero() || b.is_zero() || a.degree() == 0 || b.degree() == 0),
            Code::VerificationFailed,
            "trivial GCD applicability",
        )?;
        if a.is_zero() || b.is_zero() {
            let nonzero = if a.is_zero() { b } else { a };
            return demand(
                proof.gcd.degree() == nonzero.degree(),
                Code::VerificationFailed,
                "zero-input complete GCD",
            );
        }
        return demand(
            proof.gcd.degree() == 0,
            Code::VerificationFailed,
            "constant-input complete GCD",
        );
    }
    let Some(bound) = &proof.bound else {
        return fail(Code::VerificationFailed, "modular GCD bound coverage");
    };
    let k = r.base;
    let Some(image) = PrimeImage::with_trial(ctx, &k, bound.prime, bound.trial)? else {
        return fail(Code::VerificationFailed, "number-field prime denominators");
    };
    let ring = ImageRing { image: &image };
    let (ac, bc) = (polynomial_coordinates(&k, a)?, polynomial_coordinates(&k, b)?);
    let (Some(aa), Some(bb)) = (image_of(ctx, &image, &ac)?, image_of(ctx, &image, &bc)?) else {
        return fail(Code::VerificationFailed, "modular input degree preservation");
    };
    // The degree bound needs b̄'s leading coefficient to be a unit; the stored identity alone would not show it.
    demand(
        bb.last().and_then(|c| image.inv(c)).is_some(),
        Code::VerificationFailed,
        "modular leading unit",
    )?;
    for p in [&bound.gcd, &bound.s, &bound.t] {
        let canonical = p
            .iter()
            .all(|c| c.len() == image.degree && c.iter().all(|&v| v < bound.prime))
            && p.last().is_none_or(|c| !image.is_zero(c));
        demand(canonical, Code::VerificationFailed, "canonical modular polynomial")?;
    }
    let sa = ring.mul(ctx, &bound.s, &aa)?;
    let tb = ring.mul(ctx, &bound.t, &bb)?;
    let sum = ring.add(ctx, &sa, &tb)?;
    demand(
        sum == bound.gcd && bound.gcd.last() == Some(&image.one()),
        Code::VerificationFailed,
        "modular Bezout identity",
    )?;
    demand(
        bound.gcd.len() as isize - 1 == proof.gcd.degree(),
        Code::VerificationFailed,
        "complete modular GCD degree bound",
    )
}

/// The GCD with its certificate, checked (TypeScript's `produceNumberFieldModularGcd`).
pub fn number_field_gcd(
    ctx: &mut Ctx,
    r: &NumberFieldRing<'_>,
    a: &Poly<Alg<Rational>>,
    b: &Poly<Alg<Rational>>,
) -> Res<NumberFieldGcd> {
    let proof = produce_number_field_gcd(ctx, r, a, b)?;
    verify_number_field_gcd(ctx, r, a, b, &proof)?;
    Ok(proof)
}

/// The monic GCD over Q or a degree-one extension of Q (TypeScript's `rationalModularGcd`); `None` for any other
/// field, which TypeScript leaves to its caller.
pub fn rational_modular_gcd(
    ctx: &mut Ctx,
    r: &NumberFieldRing<'_>,
    a: &Poly<Alg<Rational>>,
    b: &Poly<Alg<Rational>>,
) -> Res<Option<Poly<Alg<Rational>>>> {
    let k = r.base;
    let linear = k.h == 1 && k.degree()? == 1;
    if k.h != 0 && !linear {
        return Ok(None);
    }
    Ok(Some(produce_number_field_gcd(ctx, r, a, b)?.gcd))
}

#[cfg(test)]
mod tests;
