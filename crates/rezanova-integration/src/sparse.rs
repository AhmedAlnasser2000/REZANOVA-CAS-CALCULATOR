// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L2: the sparse helpers of multivariate factorization over Q (PORT3 G1a; port of `core/factorization-sparse.ts`,
//! `core/factorization-sparse-square-free.ts` and `integralSparse` of `core/factorization-conversion.ts`).
//!
//! The outermost variable x_0 is the one factored in; the inner variables x_1, …, x_n are shifted and specialized.
//! Here: division by leading terms with a remainder, partial degrees, the shift x_i → x_i + a_i of the inner
//! variables, specialization at the origin, TypeScript's enumeration of specialization points, the square-free
//! decomposition in x_0 (Musser and Yun, with multivariate GCDs), and integral normalization (integer coefficients
//! without a common factor, the leading term positive).
//!
//! **One image proves square-freeness (9A G2a).** Musser and Yun's first GCD is a non-modular remainder sequence, which
//! exhausts any budget on norms of degree 16 and more over the symbolic constants, although a norm is almost always
//! square-free. A specialization of the inner variables at integers, reduced modulo a word prime, that keeps the
//! degree in x_0 and is square-free proves the polynomial square-free in x_0 ([`SquareFreeImage`]); the GCDs then
//! run only when no image proves it, or not at all when the caller has proved it ([`SquareFreeStep`]).

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, IntegralDomain, RationalField, Ring, ring_power};
use crate::finite::{PrimeField, is_small_prime};
use crate::integer::{igcd, imul, ipow, iquot};
use crate::multivariate::{Mv, MvRing, Term, mv_content, mv_gcd};
use crate::poly::{PolyRing, gcd};
use crate::rational::Rational;

/// `a = quotient · b + remainder`, no monomial of the remainder divisible by the leading monomial of `b`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SparseDivision<E> {
    /// The quotient.
    pub quotient: Mv<E>,
    /// The remainder.
    pub remainder: Mv<E>,
}

/// Division by the leading term of `b` in the ring's term order (the TypeScript `sparseFactorDivide`): a term that
/// the leading monomial of `b` does not divide moves to the remainder. `b` divides `a` exactly when the remainder
/// is zero.
pub fn sparse_divide<F: Field + Clone>(
    ctx: &mut Ctx,
    ring: &MvRing<F>,
    a: &Mv<F::E>,
    b: &Mv<F::E>,
) -> Res<SparseDivision<F::E>> {
    let Some(divisor) = b.terms().first() else {
        return fail(Code::DivisionByZero, "factor sparse divisor");
    };
    let inverse = ring.field.inverse(ctx, &divisor.coefficient)?;
    let (mut current, mut quotient, mut remainder) = (a.clone(), ring.zero(), ring.zero());
    while let Some(lead) = current.terms().first() {
        ctx.allocate(ring.arity as u64 + 2)?;
        let divisible = lead.powers.iter().zip(&divisor.powers).all(|(m, n)| m >= n);
        if divisible {
            let powers = lead.powers.iter().zip(&divisor.powers).map(|(m, n)| m - n).collect();
            let coefficient = ring.field.mul(ctx, &lead.coefficient, &inverse)?;
            let term = ring.make(ctx, vec![Term { powers, coefficient }])?;
            quotient = ring.add(ctx, &quotient, &term)?;
            let product = ring.mul(ctx, &term, b)?;
            current = ring.sub(ctx, &current, &product)?;
        } else {
            let term = ring.make(ctx, vec![lead.clone()])?;
            remainder = ring.add(ctx, &remainder, &term)?;
            current = ring.sub(ctx, &current, &term)?;
        }
    }
    Ok(SparseDivision { quotient, remainder })
}

/// The degree of `p` in each variable (zeros for zero).
pub fn partial_degrees<E>(ctx: &mut Ctx, arity: usize, p: &Mv<E>) -> Res<Vec<u64>> {
    ctx.allocate(arity as u64)?;
    let mut degrees = vec![0u64; arity];
    for t in p.terms() {
        ctx.tick(arity as u64)?;
        for (d, &n) in degrees.iter_mut().zip(&t.powers) {
            *d = (*d).max(n);
        }
    }
    Ok(degrees)
}

/// `p(x_0, x_1 + a_1, …, x_n + a_n)` for the point `(a_1, …, a_n)` (the TypeScript `shiftFactorPolynomial`): each
/// inner variable in turn, by the binomial expansion. Shifting by the negated point undoes it.
pub fn shift(ctx: &mut Ctx, ring: &MvRing<RationalField>, p: &Mv<Rational>, point: &[BigInt]) -> Res<Mv<Rational>> {
    demand(
        ring.arity >= 1 && point.len() == ring.arity - 1,
        Code::VerificationFailed,
        "factor specialization coordinates",
    )?;
    let mut result = p.clone();
    for (coordinate, a) in point.iter().enumerate().map(|(i, a)| (i + 1, a)) {
        if a.is_zero() {
            continue;
        }
        let mut terms = Vec::new();
        for t in result.terms() {
            let n = t.powers[coordinate];
            ctx.allocate((n + 1).saturating_mul(ring.arity as u64 + 3))?;
            let mut binomial = BigInt::ONE;
            for k in 0..=n {
                let mut powers = t.powers.clone();
                powers[coordinate] = k;
                let power = ipow(ctx, a, n - k)?;
                let scale = imul(ctx, &binomial, &power)?;
                let coefficient = t.coefficient.mul(ctx, &Rational::integer(scale))?;
                terms.push(Term { powers, coefficient });
                if k < n {
                    let next = imul(ctx, &binomial, &BigInt::from(n - k))?;
                    binomial = iquot(ctx, &next, &BigInt::from(k + 1))?;
                }
            }
        }
        result = ring.make(ctx, terms)?;
    }
    Ok(result)
}

/// The integer coefficients of `shifted` at the origin of the inner variables, from degree 0 up to the outer
/// degree, zeros kept (the TypeScript `specializeFactorPolynomial`); fails on a noninteger coefficient there.
pub fn specialize(ctx: &mut Ctx, ring: &MvRing<RationalField>, shifted: &Mv<Rational>) -> Res<Vec<BigInt>> {
    let size = (ring.outer_degree(shifted)? + 1) as usize;
    ctx.allocate(size as u64)?;
    let mut cs = vec![BigInt::ZERO; size];
    for t in shifted.terms() {
        if t.powers[1..].iter().all(|&n| n == 0) {
            demand(
                t.coefficient.is_integer(),
                Code::VerificationFailed,
                "specialized integer coefficient",
            )?;
            cs[t.powers[0] as usize] = t.coefficient.numerator().clone();
        }
    }
    Ok(cs)
}

/// The integer polynomial with its trailing zeros removed, divided by its content with the sign of its leading
/// coefficient, so that the leading coefficient is positive (the TypeScript `primitiveInteger`; empty for zero).
pub fn primitive_integer(ctx: &mut Ctx, input: &[BigInt]) -> Res<Vec<BigInt>> {
    ctx.allocate(input.len() as u64)?;
    let mut length = input.len();
    while length > 0 && input[length - 1].is_zero() {
        ctx.tick(1)?;
        length -= 1;
    }
    if length == 0 {
        return Ok(Vec::new());
    }
    let mut content = BigInt::ZERO;
    for c in &input[..length] {
        content = igcd(ctx, &content, c)?;
    }
    if input[length - 1].is_negative() {
        content = -content;
    }
    input[..length].iter().map(|c| iquot(ctx, c, &content)).collect()
}

#[derive(Clone, Debug)]
struct Frame {
    index: usize,
    boundary: bool,
    next: i64,
}

/// TypeScript's specialization points (`factorSpecializationPoints`), in its order: by shells 0, 1, 2, … of the
/// maximum norm, and within a shell lexicographically over `[−s, s]^arity`, keeping the points on the shell's
/// boundary. Arity zero has the single empty point. A depth-first walk on an explicit stack, as in TypeScript.
#[derive(Clone, Debug)]
pub struct SpecializationPoints {
    arity: usize,
    shell: i64,
    frames: Vec<Frame>,
    prefix: Vec<i64>,
    done: bool,
}

impl SpecializationPoints {
    /// The points of `arity` coordinates, starting with the origin.
    pub fn new(arity: usize) -> SpecializationPoints {
        SpecializationPoints {
            arity,
            shell: 0,
            frames: vec![Frame {
                index: 0,
                boundary: false,
                next: 0,
            }],
            prefix: vec![0; arity],
            done: false,
        }
    }

    /// The next point; `None` only after the empty point of arity zero (otherwise the points never run out).
    pub fn next(&mut self, ctx: &mut Ctx) -> Res<Option<Vec<BigInt>>> {
        if self.arity == 0 {
            let first = !self.done;
            self.done = true;
            return Ok(first.then(Vec::new));
        }
        loop {
            ctx.tick(1)?;
            let shell = self.shell;
            let Some(frame) = self.frames.last_mut() else {
                self.shell = shell.checked_add(1).ok_or(crate::execution::Error {
                    code: Code::InvalidInput,
                    reason: "specialization shell".into(),
                })?;
                ctx.allocate(4)?;
                self.frames.push(Frame {
                    index: 0,
                    boundary: false,
                    next: -self.shell,
                });
                continue;
            };
            if frame.index == self.arity {
                let boundary = frame.boundary;
                self.frames.pop();
                if boundary {
                    ctx.allocate(self.arity as u64)?;
                    return Ok(Some(self.prefix.iter().map(|&n| BigInt::from(n)).collect()));
                }
                continue;
            }
            if frame.next > shell {
                self.frames.pop();
                continue;
            }
            let (n, index, boundary) = (frame.next, frame.index, frame.boundary);
            frame.next += 1;
            self.prefix[index] = n;
            ctx.allocate(4)?;
            self.frames.push(Frame {
                index: index + 1,
                boundary: boundary || n == -shell || n == shell,
                next: -shell,
            });
        }
    }
}

/// `∂p/∂x_0`.
pub fn sparse_derivative(ctx: &mut Ctx, ring: &MvRing<RationalField>, p: &Mv<Rational>) -> Res<Mv<Rational>> {
    ctx.allocate((p.terms().len() * (ring.arity + 2)) as u64)?;
    let mut terms = Vec::with_capacity(p.terms().len());
    for t in p.terms().iter().filter(|t| t.powers[0] > 0) {
        let mut powers = t.powers.clone();
        powers[0] -= 1;
        let coefficient = t.coefficient.mul(ctx, &Rational::integer(BigInt::from(t.powers[0])))?;
        terms.push(Term { powers, coefficient });
    }
    ring.make(ctx, terms)
}

/// `input = scalar · Π component^multiplicity`, the components monic (leading term one), of positive degree in
/// x_0, square-free and pairwise coprime, by increasing multiplicity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SparseSquareFree {
    /// The leading coefficient of the input.
    pub scalar: Rational,
    /// The components with their multiplicities.
    pub components: Vec<(Mv<Rational>, u64)>,
}

/// The square-free decomposition in x_0 (the TypeScript `sparseFactorSquareFree`: Musser and Yun with multivariate
/// GCDs). The input must have no content in the inner variables: the decomposition then fails to reconstruct it,
/// as TypeScript's does.
pub fn sparse_square_free(ctx: &mut Ctx, ring: &MvRing<RationalField>, input: &Mv<Rational>) -> Res<SparseSquareFree> {
    let Some(lead) = input.terms().first() else {
        return fail(Code::InvalidInput, "zero sparse square-free input");
    };
    let scalar = lead.coefficient.clone();
    let monic = ring.monic(ctx, input)?;
    let derivative = sparse_derivative(ctx, ring, &monic)?;
    let mut c = mv_gcd(ctx, ring, &monic, &derivative)?.gcd;
    let mut w = ring.exact_divide(ctx, &monic, &c)?;
    let (mut multiplicity, mut components) = (1u64, Vec::new());
    while ring.outer_degree(&w)? > 0 {
        ctx.tick(1)?;
        let y = mv_gcd(ctx, ring, &w, &c)?.gcd;
        let part = ring.exact_divide(ctx, &w, &y)?;
        if ring.outer_degree(&part)? > 0 {
            ctx.allocate(2)?;
            components.push((ring.monic(ctx, &part)?, multiplicity));
        }
        c = ring.exact_divide(ctx, &c, &y)?;
        w = y;
        multiplicity += 1;
    }
    demand(
        w == ring.one(),
        Code::VerificationFailed,
        "square-free coefficient content",
    )?;
    let mut product = ring.constant(ctx, scalar.clone())?;
    for (part, m) in &components {
        let power = ring_power(ctx, ring, part, *m)?;
        product = ring.mul(ctx, &product, &power)?;
    }
    demand(
        product == *input,
        Code::VerificationFailed,
        "sparse square-free reconstruction",
    )?;
    Ok(SparseSquareFree { scalar, components })
}

/// The primes the image search tries, one per image: the three largest primes below 2^31.
const IMAGE_PRIMES: [u64; 3] = [2_147_483_647, 2_147_483_629, 2_147_483_587];

/// A certificate that a polynomial of Q[x_0, x_1, …, x_n] is square-free in x_0 (9A G2a): the inner variables at
/// `point`, everything modulo `prime` (every denominator a unit there). The leading coefficient in x_0 stays nonzero, so
/// the image keeps the degree d, and the image has GCD one with its derivative over F_p. Then a repeated factor A²
/// (deg_{x_0} A ≥ 1) is impossible: by Gauss's lemma over Z_(p)[x_1, …, x_n], A can be taken with coefficients in
/// Z_(p), its leading coefficient divides the input's, so it survives at the point modulo p, and Ā² would divide the
/// image. The checker ([`verify_square_free_image`]) recomputes the image and one GCD over F_p, nothing else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SquareFreeImage {
    /// The integer values of x_1, …, x_n.
    pub point: Vec<BigInt>,
    /// The prime, below 2^32.
    pub prime: u64,
}

/// Whether the image of `p` at `point` modulo `prime` proves `p` square-free in x_0: `prime` is a prime below 2^32,
/// every denominator is a unit modulo it, the image keeps the outer degree d ≥ 1 and has GCD one with its derivative.
fn image_proves(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    p: &Mv<Rational>,
    point: &[BigInt],
    prime: u64,
) -> Res<bool> {
    let degree = ring.outer_degree(p)?;
    if degree < 1 || point.len() + 1 != ring.arity || prime >= 1 << 32 || !is_small_prime(ctx, prime)? {
        return Ok(false);
    }
    let field = PrimeField::new(ctx, prime)?;
    let values = point.iter().map(|a| field.reduce(ctx, a)).collect::<Res<Vec<u64>>>()?;
    ctx.allocate(degree as u64 + 1)?;
    let mut image = vec![0u64; degree as usize + 1];
    for t in p.terms() {
        ctx.tick(ring.arity as u64)?;
        let d = field.reduce(ctx, t.coefficient.denominator())?;
        if d == 0 {
            return Ok(false);
        }
        let n = field.reduce(ctx, t.coefficient.numerator())?;
        let inverse = field.inverse(ctx, &d)?;
        let mut v = field.mul(ctx, &n, &inverse)?;
        for (a, &e) in values.iter().zip(&t.powers[1..]) {
            let power = ring_power(ctx, &field, a, e)?;
            v = field.mul(ctx, &v, &power)?;
        }
        let k = t.powers[0] as usize;
        image[k] = field.add(ctx, &image[k], &v)?;
    }
    if image[degree as usize] == 0 {
        return Ok(false);
    }
    let r = PolyRing::new(field, "x")?;
    let f = r.make(ctx, image)?;
    let df = r.derivative(ctx, &f)?;
    Ok(gcd(ctx, &r, &f, &df)?.degree() == 0)
}

/// SplitMix64's finalizer: spreads the image search's points over F_p, deterministically.
fn spread(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// One image that proves `p` square-free in x_0 (producer): one point spread over F_p for each of [`IMAGE_PRIMES`].
/// A bad point lies on the zeros of the leading coefficient times the discriminant, so for a square-free `p` the first
/// try fails with probability about its degree over 2^31. `None` when none proves it (`p` is then almost surely not
/// square-free, and the exact decomposition decides).
pub fn square_free_image(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    p: &Mv<Rational>,
) -> Res<Option<SquareFreeImage>> {
    ctx.producer("square_free_image")?;
    for (k, &prime) in IMAGE_PRIMES.iter().enumerate() {
        ctx.allocate(ring.arity as u64)?;
        let point: Vec<BigInt> = (1..ring.arity)
            .map(|i| BigInt::from(spread(((k as u64) << 32) | i as u64) % prime))
            .collect();
        if image_proves(ctx, ring, p, &point, prime)? {
            return Ok(Some(SquareFreeImage { point, prime }));
        }
    }
    Ok(None)
}

/// Checks a [`SquareFreeImage`] for `p`: the point's length, the prime, the degree kept and GCD one over F_p.
pub fn verify_square_free_image(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    p: &Mv<Rational>,
    w: &SquareFreeImage,
) -> Res<()> {
    demand(
        image_proves(ctx, ring, p, &w.point, w.prime)?,
        Code::VerificationFailed,
        "square-free image",
    )
}

/// How the square-free decomposition in x_0 is settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SquareFreeStep {
    /// Musser and Yun's GCDs ([`sparse_square_free`]; PORT3's tower factorizations, unchanged).
    Exact,
    /// One image first ([`square_free_image`]); the GCDs only when no image proves it (9A G2a).
    Image,
    /// The caller has proved the input square-free in x_0 (Trager's norm, whose GCD with its derivative is one):
    /// no step (9A G2a).
    Proved,
}

/// [`sparse_square_free`]'s decomposition, settled as `step` says. A square-free input of positive outer degree, proved
/// by the caller or by an image, decomposes as its leading coefficient and itself made monic, with multiplicity one:
/// exactly what Musser and Yun return for it. Everything else goes to them.
pub fn square_free_with(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    input: &Mv<Rational>,
    step: SquareFreeStep,
) -> Res<SparseSquareFree> {
    let proved = match step {
        SquareFreeStep::Exact => false,
        SquareFreeStep::Proved => true,
        SquareFreeStep::Image => square_free_image(ctx, ring, input)?.is_some(),
    };
    match input.terms().first() {
        Some(lead) if proved && ring.outer_degree(input)? >= 1 => Ok(SparseSquareFree {
            scalar: lead.coefficient.clone(),
            components: vec![(ring.monic(ctx, input)?, 1)],
        }),
        _ => sparse_square_free(ctx, ring, input),
    }
}

/// `p · scale` with integer coefficients, no common factor and a positive leading term, and that `scale` (the
/// TypeScript `integralSparse`); fails for zero.
pub fn integral(ctx: &mut Ctx, ring: &MvRing<RationalField>, p: &Mv<Rational>) -> Res<(Rational, Mv<Rational>)> {
    let Some(first) = p.terms().first() else {
        return fail(Code::VerificationFailed, "zero integer conversion");
    };
    let (mut denominator, mut content) = (BigInt::ONE, BigInt::ZERO);
    for t in p.terms() {
        let g = igcd(ctx, &denominator, t.coefficient.denominator())?;
        let reduced = iquot(ctx, &denominator, &g)?;
        denominator = imul(ctx, &reduced, t.coefficient.denominator())?;
    }
    for t in p.terms() {
        let scale = iquot(ctx, &denominator, t.coefficient.denominator())?;
        let n = imul(ctx, t.coefficient.numerator(), &scale)?;
        content = igcd(ctx, &content, &n)?;
    }
    if first.coefficient.numerator().is_negative() {
        content = -content;
    }
    let scale = Rational::new(ctx, &denominator, &content)?;
    let polynomial = ring.scale(ctx, p, &scale)?;
    Ok((scale, polynomial))
}

/// `input = lift(content) · primitive`, and `working = primitive · scale` integral (the TypeScript
/// `sparseFactorPrimitive`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SparsePrimitive {
    /// The content in x_0, a polynomial in the inner variables with leading coefficient one.
    pub content: Mv<Rational>,
    /// The primitive part.
    pub primitive: Mv<Rational>,
    /// The integral scale.
    pub scale: Rational,
    /// The integral primitive polynomial.
    pub working: Mv<Rational>,
}

/// The content, primitive part and integral working polynomial of a nonzero `input`.
pub fn sparse_primitive(ctx: &mut Ctx, ring: &MvRing<RationalField>, input: &Mv<Rational>) -> Res<SparsePrimitive> {
    let (content, primitive) = mv_content(ctx, ring, input)?;
    let (scale, working) = integral(ctx, ring, &primitive)?;
    Ok(SparsePrimitive {
        content,
        primitive,
        scale,
        working,
    })
}

#[cfg(test)]
mod tests;
