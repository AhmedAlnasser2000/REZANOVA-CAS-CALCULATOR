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

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::algebraic::{Alg, AlgebraicField};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::integer::{iadd, imul};
use crate::modular::maximal_quotient_reconstruction;
use crate::nf_prime::{PrimeImage, Primes, Trial, Zp, coordinates, from_coordinates};
use crate::poly::{Poly, PolyRing, divide};
use crate::rational::Rational;

/// MQRR's threshold exponent: a wrong fraction has probability about 2^−16, and the next prime's image catches it.
const MQRR_BITS: u32 = 16;

/// A polynomial over R = F_p[z]/(M): coefficients from degree 0, each of length D, the leading one nonzero.
pub type ImagePoly = Vec<Vec<u64>>;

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

/// Polynomials over a number field.
pub type NumberFieldRing<'a> = PolyRing<AlgebraicField<'a, RationalField>>;

/// R[x] for one prime's image.
struct ImageRing<'a> {
    image: &'a PrimeImage,
}

impl ImageRing<'_> {
    fn trim(&self, mut p: ImagePoly) -> ImagePoly {
        while p.last().is_some_and(|c| self.image.is_zero(c)) {
            p.pop();
        }
        p
    }

    fn charge(&self, ctx: &mut Ctx, products: usize) -> Res<()> {
        let d = self.image.degree;
        ctx.tick((products * d * d) as u64)
    }

    fn scale(&self, ctx: &mut Ctx, p: &ImagePoly, c: &[u64]) -> Res<ImagePoly> {
        self.charge(ctx, p.len())?;
        Ok(self.trim(p.iter().map(|x| self.image.mul(x, c)).collect()))
    }

    fn add(&self, ctx: &mut Ctx, a: &ImagePoly, b: &ImagePoly) -> Res<ImagePoly> {
        let n = a.len().max(b.len());
        ctx.tick(n as u64)?;
        let zero = self.image.zero();
        let out = (0..n)
            .map(|i| self.image.add(a.get(i).unwrap_or(&zero), b.get(i).unwrap_or(&zero)))
            .collect();
        Ok(self.trim(out))
    }

    fn sub(&self, ctx: &mut Ctx, a: &ImagePoly, b: &ImagePoly) -> Res<ImagePoly> {
        let n = a.len().max(b.len());
        ctx.tick(n as u64)?;
        let zero = self.image.zero();
        let out = (0..n)
            .map(|i| self.image.sub(a.get(i).unwrap_or(&zero), b.get(i).unwrap_or(&zero)))
            .collect();
        Ok(self.trim(out))
    }

    fn mul(&self, ctx: &mut Ctx, a: &ImagePoly, b: &ImagePoly) -> Res<ImagePoly> {
        if a.is_empty() || b.is_empty() {
            return Ok(Vec::new());
        }
        self.charge(ctx, a.len() * b.len())?;
        ctx.allocate((a.len() + b.len()) as u64)?;
        let mut out = vec![self.image.zero(); a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                out[i + j] = self.image.add(&out[i + j], &self.image.mul(x, y));
            }
        }
        Ok(self.trim(out))
    }

    /// Division with remainder by a monic divisor.
    fn divide_monic(&self, ctx: &mut Ctx, a: &ImagePoly, b: &ImagePoly) -> Res<(ImagePoly, ImagePoly)> {
        let db = b.len() - 1;
        let mut r = a.clone();
        let mut q = vec![self.image.zero(); r.len().saturating_sub(db)];
        while r.len() > db {
            let top = r.pop().unwrap_or_default();
            if self.image.is_zero(&top) {
                continue;
            }
            self.charge(ctx, db)?;
            let offset = r.len() - db;
            for (i, y) in b[..db].iter().enumerate() {
                r[offset + i] = self.image.sub(&r[offset + i], &self.image.mul(&top, y));
            }
            q[offset] = top;
        }
        Ok((self.trim(q), self.trim(r)))
    }

    /// The monic polynomial with the same roots; `None` when the leading coefficient is a zero divisor.
    fn monic(&self, ctx: &mut Ctx, p: &ImagePoly) -> Res<Option<(ImagePoly, Vec<u64>)>> {
        let Some(lead) = p.last() else {
            return fail(Code::VerificationFailed, "nonzero modular polynomial");
        };
        self.charge(ctx, 1)?;
        let Some(u) = self.image.inv(lead) else {
            return Ok(None);
        };
        Ok(Some((self.scale(ctx, p, &u)?, u)))
    }

    /// The monic Euclidean GCD of two nonzero polynomials with its Bézout identity; `None` when a leading coefficient
    /// is a zero divisor.
    fn bezout(&self, ctx: &mut Ctx, a: &ImagePoly, b: &ImagePoly) -> Res<Option<(ImagePoly, ImagePoly, ImagePoly)>> {
        let Some((mut r0, u)) = self.monic(ctx, a)? else {
            return Ok(None);
        };
        let Some((mut r1, v)) = self.monic(ctx, b)? else {
            return Ok(None);
        };
        let (mut s0, mut t0): (ImagePoly, ImagePoly) = (vec![u], Vec::new());
        let (mut s1, mut t1): (ImagePoly, ImagePoly) = (Vec::new(), vec![v]);
        while !r1.is_empty() {
            let (q, mut r) = self.divide_monic(ctx, &r0, &r1)?;
            let qs = self.mul(ctx, &q, &s1)?;
            let mut s2 = self.sub(ctx, &s0, &qs)?;
            let qt = self.mul(ctx, &q, &t1)?;
            let mut t2 = self.sub(ctx, &t0, &qt)?;
            if !r.is_empty() {
                let Some((monic, w)) = self.monic(ctx, &r)? else {
                    return Ok(None);
                };
                r = monic;
                s2 = self.scale(ctx, &s2, &w)?;
                t2 = self.scale(ctx, &t2, &w)?;
            }
            r0 = core::mem::replace(&mut r1, r);
            s0 = core::mem::replace(&mut s1, s2);
            t0 = core::mem::replace(&mut t1, t2);
        }
        Ok(Some((r0, s0, t0)))
    }
}

/// The tensor coordinates of every coefficient.
fn polynomial_coordinates(k: &AlgebraicField<'_, RationalField>, p: &Poly<Alg<Rational>>) -> Res<Vec<Vec<Rational>>> {
    p.coefficients().iter().map(|c| coordinates(k, c)).collect()
}

/// A polynomial's image; `None` when a denominator vanishes or the degree drops.
fn image_of(ctx: &mut Ctx, image: &PrimeImage, cs: &[Vec<Rational>]) -> Res<Option<ImagePoly>> {
    ctx.allocate(cs.len() as u64)?;
    let mut out = Vec::with_capacity(cs.len());
    for c in cs {
        match image.element(ctx, c)? {
            Some(v) => out.push(v),
            None => return Ok(None),
        }
    }
    if out.last().is_some_and(|c| image.is_zero(c)) {
        return Ok(None);
    }
    Ok(Some(out))
}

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

/// Fails unless every coefficient belongs to the ring's number field.
fn check_inputs(r: &NumberFieldRing<'_>, ps: &[&Poly<Alg<Rational>>]) -> Res<()> {
    for p in ps {
        for c in p.coefficients() {
            r.base.check(c)?;
        }
        demand(
            p.leading().is_none_or(|c| !r.base.is_zero(c)),
            Code::DomainMismatch,
            "polynomial ring",
        )?;
    }
    Ok(())
}

/// The Chinese remainder accumulator of a polynomial's tensor coordinates.
struct Accumulator {
    modulus: BigInt,
    residues: Vec<Vec<BigInt>>,
}

impl Accumulator {
    fn new() -> Accumulator {
        Accumulator {
            modulus: BigInt::ONE,
            residues: Vec::new(),
        }
    }

    /// Adds one prime's coordinates: x ← x + m·((v − x)·m⁻¹ mod p).
    fn combine(&mut self, ctx: &mut Ctx, f: Zp, values: &[Vec<u64>]) -> Res<()> {
        let p = BigInt::from(f.prime());
        let Some(inverse) = f.inv(f.integer(ctx, &self.modulus)?) else {
            return fail(Code::VerificationFailed, "distinct CRT primes");
        };
        if self.residues.is_empty() {
            self.residues = values.iter().map(|c| vec![BigInt::ZERO; c.len()]).collect();
        }
        for (old, new) in self.residues.iter_mut().zip(values) {
            for (x, &v) in old.iter_mut().zip(new) {
                ctx.tick(1)?;
                let xp = f.integer(ctx, x)?;
                let correction = f.mul(f.sub(v, xp), inverse);
                let step = imul(ctx, &self.modulus, &BigInt::from(correction))?;
                *x = iadd(ctx, x, &step)?;
            }
        }
        self.modulus = imul(ctx, &self.modulus, &p)?;
        Ok(())
    }

    /// Every coordinate by MQRR; `None` when one fails.
    fn reconstruct(&self, ctx: &mut Ctx) -> Res<Option<Vec<Vec<Rational>>>> {
        let mut out = Vec::with_capacity(self.residues.len());
        for c in &self.residues {
            let mut qs = Vec::with_capacity(c.len());
            for x in c {
                match maximal_quotient_reconstruction(ctx, x, &self.modulus, MQRR_BITS)? {
                    Some(q) => qs.push(q),
                    None => return Ok(None),
                }
            }
            out.push(qs);
        }
        Ok(Some(out))
    }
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
    let mut crt = Accumulator::new();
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
            crt = Accumulator::new();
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
        if let Some((c, cs)) = candidate.take()
            && image_of(ctx, &image, &cs)?.as_ref() == Some(&g)
            && let Some(out) = certificate(ctx, r, a, b, c, Some(bound))?
        {
            return Ok(out);
        }
        let tensor: Vec<Vec<u64>> = g.iter().map(|c| image.to_tensor(c)).collect();
        crt.combine(ctx, image.field(), &tensor)?;
        if let Some(cs) = crt.reconstruct(ctx)? {
            let mut coefficients = Vec::with_capacity(cs.len());
            for c in &cs {
                coefficients.push(from_coordinates(ctx, &k, c)?);
            }
            let c = r.make(ctx, coefficients)?;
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
    let ga = r.mul(ctx, &proof.gcd, &proof.quotient_a)?;
    let gb = r.mul(ctx, &proof.gcd, &proof.quotient_b)?;
    demand(
        ga == *a && gb == *b,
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
