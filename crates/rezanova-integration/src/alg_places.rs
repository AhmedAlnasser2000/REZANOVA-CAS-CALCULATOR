// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L40 (PORT4 G15b): certified components of a residue divisor on the curve over C′, checked by products modulo a
//! polynomial; nothing is factored or solved in the check (owner decisions 12, 14 and 18 of 2026-12-13/14).
//!
//! The curve's maximal orders are moved to C′ by C → C′ (their tables mapped coefficient by coefficient): with C the
//! exact constants, K′ = K ⊗ C′ is a field (Trager 1984, ch. 3, Thm 1) and O ⊗ C′\[x\] its maximal order (G15a's
//! identities hold over C′\[x\] unchanged). Elements are coordinate vectors over C′\[x\] (or C′\[u\]).
//!
//! - **A class** (the poles over D_u, a part of the denominator coprime to the discriminant, hence unramified; Cohen,
//!   GTM 138, Thm 4.8.8): for each residue value c, an idempotent e_c of O′/D_uO′ with Σ e_c ≡ 1, e_c² ≡ e_c,
//!   e_c·e_c′ ≡ 0 and (A − c·D′)·e_c ≡ 0. Then O′/D_uO′ ≅ Π κ(P) splits into the places where A/D′ takes the value c,
//!   which is their residue (e = 1), and I_c = D_uO′ + (1 − e_c)O′ is their product. No factoring.
//! - **A class over a rupture field** (PORT4 G16): the field need not hold the residues; a class is then given by a
//!   monic irreducible g over it (the classes' product factored with Trager's evidence), with
//!   e_g·Σ gᵢ·Aⁱ·D′^(d−i) ≡ 0: every place of the class has a residue ρ with g(ρ) = 0, so g is ρ's minimal polynomial
//!   and the class's value is ρ's normalized trace −g_{d−1}/d. A linear g = t − c is the class above.
//! - **The value at a prime's place** is the residue's normalized trace Tr_{κ(P)/C′}(ρ)/\[κ(P) : C′\] (κ(P) a field by
//!   the certified factorization), the residue itself when it lies in C′ (G15b).
//! - **A prime** p′ of C′\[x\] (or u at infinity) by Kummer–Dedekind (Cohen, Thm 4.8.13): τ whose powers span O′/p′O′
//!   over k = C′\[x\]/(p′) (their matrix W and its inverse), χ̄ = τ̄'s characteristic polynomial read from W⁻¹·τ̄ⁿ, and
//!   χ̄ = Π ψᵢ^eᵢ certified over k. The places over p′ are Pᵢ = p′O′ + ψᵢ(τ)O′ with ramification eᵢ and degree deg ψᵢ,
//!   all of them; the residue at Pᵢ is eᵢ·(A/D′)(Pᵢ) (finite) or eᵢ·g(Pᵢ) for g = −x·r (infinity), evaluated through
//!   W⁻¹ modulo ψᵢ.
//! - **Each component's ideal** by a basis B over C′\[x\] with its generators G: X·B = G and Y·G = B (containment both
//!   ways), and its degree over C′ from det B.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use crate::alg_factor::{Factorization, check_level, factor, verify_factorization};
use crate::alg_matrix::invert_determinant;
use crate::algebraic::{Alg, AlgebraicField, AlgebraicTower, Irreducibility};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, IntegralDomain, RationalField, Ring};
use crate::poly::{Poly, PolyRing, divide};
use crate::poly_module::module_hermite;
use crate::rational::Rational;

const FAIL: Code = Code::VerificationFailed;

/// An element of C′ (or of k).
pub type E = Alg<Rational>;
/// A polynomial over C′.
pub type P = Poly<E>;
/// A coordinate vector over C′\[x\].
pub type V = Vec<P>;
/// A matrix over C′\[x\], by rows.
pub type Mat = Vec<Vec<P>>;
/// A number field of a tower.
pub type Nf<'a> = AlgebraicField<'a, RationalField>;
/// C′\[x\].
pub type Ring1<'a> = PolyRing<Nf<'a>>;

/// A chart's order over C′: Mⱼ (entry (i, k): the i-th coordinate of e_k·eⱼ) and the coordinates of 1.
#[derive(Clone, Debug)]
pub struct Moved {
    /// The multiplication matrices.
    pub multiplication: Vec<Mat>,
    /// 1.
    pub one: V,
}

/// a·b in O′.
pub fn mul(ctx: &mut Ctx, r: &Ring1<'_>, t: &Moved, a: &V, b: &V) -> Res<V> {
    let n = a.len();
    let mut out = vec![r.zero(); n];
    for (j, bj) in b.iter().enumerate() {
        if bj.is_zero() {
            continue;
        }
        let m = &t.multiplication[j];
        for (i, row) in m.iter().enumerate() {
            let mut acc = r.zero();
            for (x, ak) in row.iter().zip(a) {
                if x.is_zero() || ak.is_zero() {
                    continue;
                }
                let p = r.mul(ctx, x, ak)?;
                acc = r.add(ctx, &acc, &p)?;
            }
            if !acc.is_zero() {
                let p = r.mul(ctx, &acc, bj)?;
                out[i] = r.add(ctx, &out[i], &p)?;
            }
        }
    }
    Ok(out)
}

/// v modulo m, coefficient by coefficient.
pub fn reduce(ctx: &mut Ctx, r: &Ring1<'_>, v: &V, m: &P) -> Res<V> {
    v.iter().map(|p| Ok(divide(ctx, r, p, m)?.remainder)).collect()
}

fn sub(ctx: &mut Ctx, r: &Ring1<'_>, a: &V, b: &V) -> Res<V> {
    a.iter().zip(b).map(|(x, y)| r.sub(ctx, x, y)).collect()
}

fn scale(ctx: &mut Ctx, r: &Ring1<'_>, a: &V, c: &P) -> Res<V> {
    a.iter().map(|x| r.mul(ctx, x, c)).collect()
}

fn is_zero_mod(ctx: &mut Ctx, r: &Ring1<'_>, v: &V, m: &P) -> Res<bool> {
    Ok(reduce(ctx, r, v, m)?.iter().all(Poly::is_zero))
}

// ---- Ideals by bases. ----

/// An ideal of O′ by a basis (rows) and the two containments with its generators.
#[derive(Clone, Debug, PartialEq)]
pub struct IdealBasis {
    /// B (n rows).
    pub basis: Mat,
    /// X with X·B = G.
    pub into: Mat,
    /// Y with Y·G = B.
    pub from: Mat,
}

fn product(ctx: &mut Ctx, r: &Ring1<'_>, a: &Mat, b: &Mat) -> Res<Mat> {
    let columns = b.first().map_or(0, Vec::len);
    let mut out = Vec::with_capacity(a.len());
    for row in a {
        demand(row.len() == b.len(), FAIL, "ideal basis dimensions")?;
        let mut line = vec![r.zero(); columns];
        for (x, brow) in row.iter().zip(b) {
            if x.is_zero() {
                continue;
            }
            for (o, y) in line.iter_mut().zip(brow) {
                let p = r.mul(ctx, x, y)?;
                *o = r.add(ctx, o, &p)?;
            }
        }
        out.push(line);
    }
    Ok(out)
}

/// Checks an ideal basis against its generators; returns the ideal's degree over C′ (deg det B; at infinity the
/// order of det B at u = 0).
pub fn check_ideal(ctx: &mut Ctx, r: &Ring1<'_>, generators: &Mat, i: &IdealBasis, infinity: bool) -> Res<usize> {
    let n = generators.first().map_or(0, Vec::len);
    demand(
        i.basis.len() == n && i.basis.iter().all(|row| row.len() == n),
        FAIL,
        "ideal basis dimensions",
    )?;
    demand(
        product(ctx, r, &i.into, &i.basis)? == *generators,
        FAIL,
        "ideal: generators in the basis",
    )?;
    demand(
        product(ctx, r, &i.from, generators)? == i.basis,
        FAIL,
        "ideal: the basis in the ideal",
    )?;
    let f = crate::alg_curve::curve_field(&r.base, if infinity { "u" } else { "x" })?;
    let m: Vec<Vec<_>> = i
        .basis
        .iter()
        .map(|row| row.iter().map(|p| f.from_poly(p.clone())).collect())
        .collect();
    let Some((_, det)) = invert_determinant(ctx, &f, &m)? else {
        return fail(FAIL, "ideal basis of full rank");
    };
    let d = det.numerator();
    Ok(if infinity {
        d.coefficients().iter().take_while(|c| r.base.is_zero(c)).count()
    } else {
        d.degree() as usize
    })
}

/// The basis of the ideal generated by `generators` (rows), by the Hermite form (producer).
pub fn ideal_basis(ctx: &mut Ctx, r: &Ring1<'_>, generators: &Mat) -> Res<IdealBasis> {
    let n = generators.first().map_or(0, Vec::len);
    let h = module_hermite(ctx, r, generators, n, None)?;
    demand(h.pivots.len() == n, FAIL, "ideal of full rank")?;
    let basis: Mat = h.reduced[..n].to_vec();
    let from: Mat = h.transformation[..n].to_vec();
    let mut into = Vec::with_capacity(generators.len());
    for g in generators {
        let mut x = Vec::with_capacity(n);
        for (i, &p) in h.pivots.iter().enumerate() {
            let mut t = g[p].clone();
            for (l, xl) in x.iter().enumerate() {
                let q = r.mul(ctx, xl, &basis[l][p])?;
                t = r.sub(ctx, &t, &q)?;
            }
            let d = divide(ctx, r, &t, &basis[i][p])?;
            demand(d.remainder.is_zero(), FAIL, "ideal generator in the basis")?;
            x.push(d.quotient);
        }
        into.push(x);
    }
    Ok(IdealBasis { basis, into, from })
}

/// The generators m·e_k and a·e_k of mO′ + aO′.
pub fn two_generators(ctx: &mut Ctx, r: &Ring1<'_>, t: &Moved, m: &P, a: &V) -> Res<Mat> {
    let n = a.len();
    let mut out = Vec::with_capacity(2 * n);
    for k in 0..n {
        let mut row = vec![r.zero(); n];
        row[k] = m.clone();
        out.push(row);
    }
    for k in 0..n {
        let mut e = vec![r.zero(); n];
        e[k] = r.one();
        out.push(mul(ctx, r, t, a, &e)?);
    }
    Ok(out)
}

// ---- Classes (unramified poles). ----

/// The residue classes over D_u: one idempotent and one ideal per residue value.
#[derive(Clone, Debug, PartialEq)]
pub struct Classes {
    /// The values (distinct, in C′): the residue c of a linear class, the normalized trace of a class by g.
    pub values: Vec<E>,
    /// The classes' monic irreducible polynomials over C′ (PORT4 G16), or none: every class linear, t − c.
    pub polynomials: Vec<P>,
    /// The certified factorization of their product over C′ (with `polynomials`).
    pub factorization: Option<Factorization<RationalField>>,
    /// e_c (coordinates reduced modulo D_u).
    pub idempotents: Vec<V>,
    /// I_c = D_uO′ + (1 − e_c)O′.
    pub ideals: Vec<IdealBasis>,
}

/// −g_{d−1}/d: the normalized trace of g's roots.
pub fn polynomial_trace(ctx: &mut Ctx, k: Nf<'_>, g: &P) -> Res<E> {
    let d = g.degree();
    demand(d >= 1, FAIL, "a class polynomial of positive degree")?;
    let d = d as usize;
    let next = g.coefficient(d - 1).cloned().unwrap_or_else(|| k.zero());
    let n = k.of_integer(ctx, &rezanova_bigint::BigInt::from(d as u64))?;
    let v = k.exact_divide(ctx, &next, &n)?;
    k.neg(ctx, &v)
}

/// Σ gᵢ·Aⁱ·D′^(d−i) in O′ modulo `modulus` (g·D′^d at A/D′).
fn homogenized(ctx: &mut Ctx, r: &Ring1<'_>, t: &Moved, modulus: &P, g: &P, numerator: &V, derivative: &P) -> Res<V> {
    let d = g.degree().max(0) as usize;
    let mut a_powers = Vec::with_capacity(d + 1);
    let mut power = t.one.clone();
    for _ in 0..=d {
        a_powers.push(power.clone());
        let next = mul(ctx, r, t, &power, numerator)?;
        power = reduce(ctx, r, &next, modulus)?;
    }
    let mut d_powers = Vec::with_capacity(d + 1);
    let mut dp = r.one();
    for _ in 0..=d {
        d_powers.push(dp.clone());
        let next = r.mul(ctx, &dp, derivative)?;
        dp = divide(ctx, r, &next, modulus)?.remainder;
    }
    let mut out = vec![r.zero(); t.one.len()];
    for (i, c) in g.coefficients().iter().enumerate() {
        if r.base.is_zero(c) {
            continue;
        }
        let k = r.constant(ctx, c.clone())?;
        let k = r.mul(ctx, &k, &d_powers[d - i])?;
        let term = scale(ctx, r, &a_powers[i], &k)?;
        out = out
            .iter()
            .zip(&term)
            .map(|(x, y)| r.add(ctx, x, y))
            .collect::<Res<_>>()?;
    }
    reduce(ctx, r, &out, modulus)
}

/// Checks the class polynomials: monic, distinct, their product's certified factorization into exactly them, and each
/// value their normalized trace.
fn check_polynomials(ctx: &mut Ctx, field: &AlgebraicTower<RationalField>, r: &Ring1<'_>, c: &Classes) -> Res<()> {
    let k = r.base;
    demand(c.polynomials.len() == c.values.len(), FAIL, "one polynomial per class")?;
    let Some(f) = &c.factorization else {
        return fail(FAIL, "the class polynomials' factorization");
    };
    let rt = field.ring(1, "t")?;
    let mut product = rt.one();
    for (i, g) in c.polynomials.iter().enumerate() {
        demand(
            g.degree() >= 1 && g.coefficients().last() == Some(&k.one()),
            FAIL,
            "a monic class polynomial",
        )?;
        demand(!c.polynomials[..i].contains(g), FAIL, "class polynomials distinct")?;
        demand(
            polynomial_trace(ctx, k, g)? == c.values[i],
            FAIL,
            "a class value is its trace",
        )?;
        let gt = rt.make(ctx, g.coefficients().to_vec())?;
        product = rt.mul(ctx, &product, &gt)?;
    }
    verify_factorization(ctx, field, 1, &product, f)?;
    demand(
        f.factors.len() == c.polynomials.len()
            && f.factors
                .iter()
                .all(|(q, e)| *e == 1 && c.polynomials.iter().any(|g| g.coefficients() == q.coefficients())),
        FAIL,
        "the class polynomials irreducible",
    )
}

/// Checks the classes for g·D′ ≡ A (`numerator` A, `derivative` D′; at infinity D′ = 1 and A = g = −x·r); returns
/// each class's degree over C′.
#[allow(clippy::too_many_arguments)]
pub fn check_classes(
    ctx: &mut Ctx,
    field: &AlgebraicTower<RationalField>,
    r: &Ring1<'_>,
    t: &Moved,
    modulus: &P,
    numerator: &V,
    derivative: &P,
    c: &Classes,
    infinity: bool,
) -> Res<Vec<usize>> {
    let s = c.values.len();
    demand(c.idempotents.len() == s && c.ideals.len() == s, FAIL, "class coverage")?;
    let linear = c.polynomials.is_empty();
    if linear {
        demand(c.factorization.is_none(), FAIL, "linear classes")?;
        for (i, v) in c.values.iter().enumerate() {
            demand(!c.values[..i].contains(v), FAIL, "class values distinct")?;
        }
    } else {
        check_polynomials(ctx, field, r, c)?;
    }
    let mut sum = vec![r.zero(); t.one.len()];
    let mut degrees = Vec::with_capacity(s);
    for (i, e) in c.idempotents.iter().enumerate() {
        demand(*e == reduce(ctx, r, e, modulus)?, FAIL, "class idempotent reduced")?;
        demand(!e.iter().all(Poly::is_zero), FAIL, "class idempotent nonzero")?;
        sum = sum.iter().zip(e).map(|(a, b)| r.add(ctx, a, b)).collect::<Res<_>>()?;
        let square = mul(ctx, r, t, e, e)?;
        let diff = sub(ctx, r, &square, e)?;
        demand(is_zero_mod(ctx, r, &diff, modulus)?, FAIL, "class idempotent")?;
        for f in &c.idempotents[i + 1..] {
            let p = mul(ctx, r, t, e, f)?;
            demand(is_zero_mod(ctx, r, &p, modulus)?, FAIL, "class idempotents orthogonal")?;
        }
        let shifted = if linear {
            let cd = r.scale(ctx, derivative, &c.values[i])?;
            let scaled = scale(ctx, r, &t.one, &cd)?;
            sub(ctx, r, numerator, &scaled)?
        } else {
            homogenized(ctx, r, t, modulus, &c.polynomials[i], numerator, derivative)?
        };
        let p = mul(ctx, r, t, &shifted, e)?;
        demand(is_zero_mod(ctx, r, &p, modulus)?, FAIL, "class residue value")?;
        let one_minus = sub(ctx, r, &t.one, e)?;
        let g = two_generators(ctx, r, t, modulus, &one_minus)?;
        degrees.push(check_ideal(ctx, r, &g, &c.ideals[i], infinity)?);
    }
    let diff = sub(ctx, r, &sum, &t.one)?;
    demand(is_zero_mod(ctx, r, &diff, modulus)?, FAIL, "class idempotents sum to 1")?;
    Ok(degrees)
}

/// The classes for the candidate values (producer): g = A·(D′)⁻¹ modulo D_u, e_c = Π_{c′≠c} (g − c′)/(c − c′), classes
/// whose idempotent vanishes dropped.
#[allow(clippy::too_many_arguments)]
pub fn certify_classes(
    ctx: &mut Ctx,
    r: &Ring1<'_>,
    t: &Moved,
    modulus: &P,
    numerator: &V,
    derivative: &P,
    candidates: &[E],
) -> Res<Classes> {
    let k = &r.base;
    let b = crate::poly::extended_gcd(ctx, r, derivative, modulus)?;
    demand(b.gcd == r.one(), FAIL, "D′ invertible modulo D_u")?;
    let scaled = scale(ctx, r, numerator, &b.s)?;
    let g = reduce(ctx, r, &scaled, modulus)?;
    let mut values: Vec<E> = Vec::new();
    for v in candidates {
        if !values.contains(v) {
            values.push(v.clone());
        }
    }
    let mut out = Classes {
        values: Vec::new(),
        polynomials: Vec::new(),
        factorization: None,
        idempotents: Vec::new(),
        ideals: Vec::new(),
    };
    for (i, c) in values.iter().enumerate() {
        let mut e = t.one.clone();
        for (j, d) in values.iter().enumerate() {
            if i == j {
                continue;
            }
            let dc = r.constant(ctx, d.clone())?;
            let scaled = scale(ctx, r, &t.one, &dc)?;
            let shifted = sub(ctx, r, &g, &scaled)?;
            let diff = k.sub(ctx, c, d)?;
            let inv = k.inverse(ctx, &diff)?;
            let ic = r.constant(ctx, inv)?;
            let shifted = scale(ctx, r, &shifted, &ic)?;
            let product = mul(ctx, r, t, &e, &shifted)?;
            e = reduce(ctx, r, &product, modulus)?;
        }
        let e = reduce(ctx, r, &e, modulus)?;
        if e.iter().all(Poly::is_zero) {
            continue;
        }
        let one_minus = sub(ctx, r, &t.one, &e)?;
        let gens = two_generators(ctx, r, t, modulus, &one_minus)?;
        out.ideals.push(ideal_basis(ctx, r, &gens)?);
        out.values.push(c.clone());
        out.idempotents.push(e);
    }
    Ok(out)
}

/// p(ρ) in O′ modulo `modulus`, by Horner.
fn evaluate(ctx: &mut Ctx, r: &Ring1<'_>, t: &Moved, modulus: &P, p: &P, rho: &V) -> Res<V> {
    let mut acc = vec![r.zero(); t.one.len()];
    for c in p.coefficients().iter().rev() {
        let next = mul(ctx, r, t, &acc, rho)?;
        let k = r.constant(ctx, c.clone())?;
        let term = scale(ctx, r, &t.one, &k)?;
        let next = next
            .iter()
            .zip(&term)
            .map(|(x, y)| r.add(ctx, x, y))
            .collect::<Res<V>>()?;
        acc = reduce(ctx, r, &next, modulus)?;
    }
    Ok(acc)
}

/// The classes by monic irreducible polynomials over C′ (producer; PORT4 G16): ρ = A·(D′)⁻¹ modulo D_u, Q the
/// candidates' product, e_g = (u·Q/g)(ρ) with u·(Q/g) ≡ 1 modulo g (the Chinese remainder idempotents), classes whose
/// idempotent vanishes dropped, and the kept polynomials' product factored with Trager's evidence.
#[allow(clippy::too_many_arguments)]
pub fn certify_polynomial_classes(
    ctx: &mut Ctx,
    field: &AlgebraicTower<RationalField>,
    r: &Ring1<'_>,
    t: &Moved,
    modulus: &P,
    numerator: &V,
    derivative: &P,
    candidates: &[P],
) -> Res<Classes> {
    let k = r.base;
    let b = crate::poly::extended_gcd(ctx, r, derivative, modulus)?;
    demand(b.gcd == r.one(), FAIL, "D′ invertible modulo D_u")?;
    let scaled = scale(ctx, r, numerator, &b.s)?;
    let rho = reduce(ctx, r, &scaled, modulus)?;
    let rt = PolyRing::new(k, "t")?;
    let mut polys: Vec<P> = Vec::new();
    for g in candidates {
        demand(g.degree() >= 1, FAIL, "a class candidate of positive degree")?;
        let g = crate::poly::monic(ctx, &rt, g)?;
        if !polys.contains(&g) {
            polys.push(g);
        }
    }
    let mut product = rt.one();
    for g in &polys {
        product = rt.mul(ctx, &product, g)?;
    }
    let mut out = Classes {
        values: Vec::new(),
        polynomials: Vec::new(),
        factorization: None,
        idempotents: Vec::new(),
        ideals: Vec::new(),
    };
    for g in &polys {
        let cofactor = crate::poly::exact_divide(ctx, &rt, &product, g)?;
        let bz = crate::poly::extended_gcd(ctx, &rt, &cofactor, g)?;
        demand(bz.gcd == rt.one(), FAIL, "class candidates coprime")?;
        let lifted = rt.mul(ctx, &bz.s, &cofactor)?;
        let lifted = divide(ctx, &rt, &lifted, &product)?.remainder;
        let e = evaluate(ctx, r, t, modulus, &lifted, &rho)?;
        if e.iter().all(Poly::is_zero) {
            continue;
        }
        let one_minus = sub(ctx, r, &t.one, &e)?;
        let gens = two_generators(ctx, r, t, modulus, &one_minus)?;
        out.ideals.push(ideal_basis(ctx, r, &gens)?);
        out.values.push(polynomial_trace(ctx, k, g)?);
        out.polynomials.push(g.clone());
        out.idempotents.push(e);
    }
    let ft = field.ring(1, "t")?;
    let mut kept = ft.one();
    for g in &out.polynomials {
        let gt = ft.make(ctx, g.coefficients().to_vec())?;
        kept = ft.mul(ctx, &kept, &gt)?;
    }
    let Some(f) = factor(ctx, field, 1, &kept)? else {
        return fail(FAIL, "a nonzero class product");
    };
    out.factorization = Some(f);
    Ok(out)
}

// ---- Primes by Kummer–Dedekind. ----

/// One place over a prime.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    /// Its residue's normalized trace to C′ (the residue itself when it lies in C′).
    pub value: E,
    /// Its ideal p′O′ + ψ(τ)O′.
    pub ideal: IdealBasis,
}

/// The places over one prime p′ (u at infinity) by Kummer–Dedekind.
#[derive(Clone, Debug)]
pub struct Prime {
    /// p′, monic (u at infinity).
    pub prime: P,
    /// k = C′\[x\]/(p′) as C′'s tower extended by p′ (C′ itself at infinity).
    pub field: AlgebraicTower<RationalField>,
    /// τ's coordinates.
    pub generator: V,
    /// W⁻¹ over k.
    pub inverse: Vec<Vec<E>>,
    /// χ̄ = Π ψᵢ^eᵢ over k.
    pub factorization: Factorization<RationalField>,
    /// D′'s inverse in k (1 at infinity).
    pub derivative_inverse: E,
    /// One place per factor of χ̄, in order.
    pub places: Vec<Place>,
}

/// The reduction C′\[x\] → k (modulo p′; at infinity evaluation at u = 0).
fn to_k(ctx: &mut Ctx, r: &Ring1<'_>, k: Nf<'_>, p: &P, prime: &P, infinity: bool) -> Res<E> {
    if infinity {
        return Ok(p.coefficient(0).cloned().unwrap_or_else(|| r.base.zero()));
    }
    let rem = divide(ctx, r, p, prime)?.remainder;
    let kr = PolyRing::new(r.base, "rho")?;
    let a = Alg::Ext(kr.make(ctx, rem.coefficients().to_vec())?);
    k.check(&a)?;
    Ok(a)
}

/// τ̄⁰, …, τ̄ⁿ over k.
fn powers(ctx: &mut Ctx, r: &Ring1<'_>, t: &Moved, k: Nf<'_>, p: &Prime, infinity: bool) -> Res<Vec<Vec<E>>> {
    let n = t.one.len();
    let mut out = Vec::with_capacity(n + 1);
    let mut power = t.one.clone();
    for _ in 0..=n {
        let mut col = Vec::with_capacity(n);
        for c in &power {
            col.push(to_k(ctx, r, k, c, &p.prime, infinity)?);
        }
        out.push(col);
        let next = mul(ctx, r, t, &power, &p.generator)?;
        power = reduce(ctx, r, &next, &p.prime)?;
    }
    Ok(out)
}

fn apply(ctx: &mut Ctx, k: Nf<'_>, m: &[Vec<E>], v: &[E]) -> Res<Vec<E>> {
    let mut out = Vec::with_capacity(m.len());
    for row in m {
        let mut acc = k.zero();
        for (a, b) in row.iter().zip(v) {
            let p = k.mul(ctx, a, b)?;
            acc = k.add(ctx, &acc, &p)?;
        }
        out.push(acc);
    }
    Ok(out)
}

/// ψ(τ) in O′: ψ's coefficients lifted from k to C′\[x\] of degree below deg p′.
fn psi_at_tau(ctx: &mut Ctx, r: &Ring1<'_>, t: &Moved, psi: &Poly<E>, tau: &V, infinity: bool) -> Res<V> {
    let n = tau.len();
    let mut out = vec![r.zero(); n];
    let mut power = t.one.clone();
    for c in psi.coefficients() {
        let lift = if infinity {
            r.constant(ctx, c.clone())?
        } else {
            match c {
                Alg::Ext(p) => r.make(ctx, p.coefficients().to_vec())?,
                Alg::Base(_) => return fail(FAIL, "a value of k"),
            }
        };
        let term = scale(ctx, r, &power, &lift)?;
        out = out
            .iter()
            .zip(&term)
            .map(|(a, b)| r.add(ctx, a, b))
            .collect::<Res<_>>()?;
        power = mul(ctx, r, t, &power, tau)?;
    }
    Ok(out)
}

/// The residue e·(A/D′)(P) in κ(P) = k\[T\]/(ψ), as a polynomial in T of degree below deg ψ.
#[allow(clippy::too_many_arguments)]
fn residue_at(
    ctx: &mut Ctx,
    r: &Ring1<'_>,
    k: Nf<'_>,
    p: &Prime,
    numerator: &V,
    psi: &Poly<E>,
    e: u64,
    infinity: bool,
) -> Res<Poly<E>> {
    let mut a = Vec::with_capacity(numerator.len());
    for c in numerator {
        a.push(to_k(ctx, r, k, c, &p.prime, infinity)?);
    }
    let coefficients = apply(ctx, k, &p.inverse, &a)?;
    let kt = PolyRing::new(k, "T")?;
    let poly = kt.make(ctx, coefficients)?;
    let value = divide(ctx, &kt, &poly, psi)?.remainder;
    let factor = k.of_integer(ctx, &rezanova_bigint::BigInt::from(e))?;
    let factor = k.mul(ctx, &factor, &p.derivative_inverse)?;
    kt.scale(ctx, &value, &factor)
}

/// Tr_{κ/C′}(v)/\[κ : C′\] for v in κ = k\[T\]/(ψ) (k = C′\[x\]/(p′), or C′ at infinity).
fn normalized_trace(
    ctx: &mut Ctx,
    r: &Ring1<'_>,
    k: Nf<'_>,
    p: &Prime,
    psi: &Poly<E>,
    value: &Poly<E>,
    infinity: bool,
) -> Res<E> {
    let kt = PolyRing::new(k, "T")?;
    let q = crate::quotient::Quotient::new(ctx, kt, psi.clone())?;
    let t = q.trace(ctx, value)?;
    let n = k.of_integer(ctx, &rezanova_bigint::BigInt::from(psi.degree().max(1) as u64))?;
    let t = k.exact_divide(ctx, &t, &n)?;
    if infinity {
        return Ok(t);
    }
    let poly = match &t {
        Alg::Ext(q) => q.clone(),
        Alg::Base(_) => return fail(FAIL, "a value of k"),
    };
    let base = r.base;
    let kr = PolyRing::new(base, "rho")?;
    let q = crate::quotient::Quotient::new(ctx, kr, p.prime.clone())?;
    let v = q.trace(ctx, &poly)?;
    let n = base.of_integer(ctx, &rezanova_bigint::BigInt::from(p.prime.degree().max(1) as u64))?;
    base.exact_divide(ctx, &v, &n)
}

/// Checks one prime: k's admission, W·W⁻¹ = I, χ̄ read from W⁻¹·τ̄ⁿ and its certified factorization, D′'s inverse,
/// each place's residue and ideal; returns each place's degree over C′.
#[allow(clippy::too_many_arguments)]
pub fn check_prime(
    ctx: &mut Ctx,
    r: &Ring1<'_>,
    t: &Moved,
    numerator: &V,
    derivative: &P,
    p: &Prime,
    infinity: bool,
) -> Res<Vec<usize>> {
    let n = t.one.len();
    let height = if infinity { 1 } else { 2 };
    demand(p.field.height() == height, FAIL, "residue field height")?;
    if infinity {
        demand(p.prime == r.x(ctx)?, FAIL, "the prime u")?;
    } else {
        demand(
            p.prime.degree() >= 1 && r.leading(&p.prime)? == r.base.one(),
            FAIL,
            "a monic prime",
        )?;
        let level = p.field.level(2)?;
        demand(
            level.modulus.coefficients() == p.prime.coefficients(),
            FAIL,
            "the residue field is C′[x]/(p′)",
        )?;
    }
    let k = p.field.top();
    let cols = powers(ctx, r, t, k, p, infinity)?;
    demand(
        p.inverse.len() == n && p.inverse.iter().all(|row| row.len() == n),
        FAIL,
        "W⁻¹ dimensions",
    )?;
    for (i, row) in p.inverse.iter().enumerate() {
        for (j, col) in cols[..n].iter().enumerate() {
            let mut acc = k.zero();
            for (a, b) in row.iter().zip(col) {
                let q = k.mul(ctx, a, b)?;
                acc = k.add(ctx, &acc, &q)?;
            }
            demand(acc == if i == j { k.one() } else { k.zero() }, FAIL, "W⁻¹·W = I")?;
        }
    }
    let c = apply(ctx, k, &p.inverse, &cols[n])?;
    let kt = PolyRing::new(k, "T")?;
    let mut chi: Vec<E> = Vec::with_capacity(n + 1);
    for v in c {
        chi.push(k.neg(ctx, &v)?);
    }
    chi.push(k.one());
    let chi = kt.make(ctx, chi)?;
    verify_factorization(ctx, &p.field, height, &chi, &p.factorization)?;
    let d = to_k(ctx, r, k, derivative, &p.prime, infinity)?;
    demand(
        k.mul(ctx, &d, &p.derivative_inverse)? == k.one(),
        FAIL,
        "D′ invertible at the prime",
    )?;
    demand(
        p.places.len() == p.factorization.factors.len(),
        FAIL,
        "one place per factor",
    )?;
    let mut degrees = Vec::with_capacity(p.places.len());
    for ((psi, e), place) in p.factorization.factors.iter().zip(&p.places) {
        let value = residue_at(ctx, r, k, p, numerator, psi, *e, infinity)?;
        let trace = normalized_trace(ctx, r, k, p, psi, &value, infinity)?;
        demand(trace == place.value, FAIL, "the residue at a place")?;
        let a = psi_at_tau(ctx, r, t, psi, &p.generator, infinity)?;
        let g = two_generators(ctx, r, t, &p.prime, &a)?;
        let d = check_ideal(ctx, r, &g, &place.ideal, infinity)?;
        let f = (p.prime.degree() as usize).max(1) * psi.degree() as usize;
        demand(d == f, FAIL, "a place's degree")?;
        degrees.push(d);
    }
    Ok(degrees)
}

#[allow(clippy::too_many_arguments)]
/// The places over p′ (producer): the cyclic seed τ = (1, s, s², …) for s = 1, 2, … (it exists within
/// s ≤ n(n − 1)²/2 + 1), W⁻¹, χ̄ factored over k, residues and ideals.
pub fn certify_prime(
    ctx: &mut Ctx,
    r: &Ring1<'_>,
    t: &Moved,
    c_tower: &AlgebraicTower<RationalField>,
    numerator: &V,
    derivative: &P,
    prime: &P,
    infinity: bool,
) -> Res<Prime> {
    let n = t.one.len();
    let mut field = c_tower.clone();
    if !infinity {
        let kr = field.ring(1, "rho")?;
        let relation = kr.make(ctx, prime.coefficients().to_vec())?;
        crate::alg_factor::extend(ctx, &mut field, "rho", relation)?;
    }
    let height = field.height();
    let bound = (n * (n.saturating_sub(1)).pow(2) / 2 + 1) as u64;
    for s in 1..=bound {
        let mut tau = Vec::with_capacity(n);
        let mut power = rezanova_bigint::BigInt::from(1u64);
        for _ in 0..n {
            let v = r.base.of_integer(ctx, &power)?;
            tau.push(r.constant(ctx, v)?);
            power = crate::integer::imul(ctx, &power, &rezanova_bigint::BigInt::from(s))?;
        }
        let mut p = Prime {
            prime: prime.clone(),
            field: field.clone(),
            generator: tau,
            inverse: Vec::new(),
            factorization: empty_factorization(),
            derivative_inverse: r.base.one(),
            places: Vec::new(),
        };
        let k = field.top();
        let cols = powers(ctx, r, t, k, &p, infinity)?;
        let w: Vec<Vec<E>> = (0..n)
            .map(|i| cols[..n].iter().map(|c| c[i].clone()).collect())
            .collect();
        let Some((inverse, _)) = invert_determinant(ctx, &k, &w)? else {
            continue;
        };
        p.inverse = inverse;
        let c = apply(ctx, k, &p.inverse, &cols[n])?;
        let kt = PolyRing::new(k, "T")?;
        let mut chi: Vec<E> = Vec::with_capacity(n + 1);
        for v in c {
            chi.push(k.neg(ctx, &v)?);
        }
        chi.push(k.one());
        let chi = kt.make(ctx, chi)?;
        let Some(f) = factor(ctx, &field, height, &chi)? else {
            return fail(FAIL, "a nonzero characteristic polynomial");
        };
        let d = to_k(ctx, r, k, derivative, prime, infinity)?;
        p.derivative_inverse = k.inverse(ctx, &d)?;
        let mut places = Vec::with_capacity(f.factors.len());
        for (psi, e) in &f.factors {
            let value = residue_at(ctx, r, k, &p, numerator, psi, *e, infinity)?;
            let v = normalized_trace(ctx, r, k, &p, psi, &value, infinity)?;
            let a = psi_at_tau(ctx, r, t, psi, &p.generator, infinity)?;
            let g = two_generators(ctx, r, t, prime, &a)?;
            places.push(Place {
                value: v,
                ideal: ideal_basis(ctx, r, &g)?,
            });
        }
        p.factorization = f;
        p.places = places;
        return Ok(p);
    }
    fail(FAIL, "a cyclic element of the residue algebra within the bound")
}

fn empty_factorization() -> Factorization<RationalField> {
    crate::nf_proof::AlgebraicFactorization {
        route: crate::nf_proof::FactorRoute::Linear,
        unit: Alg::Base(Rational::zero()),
        factors: Vec::new(),
        base: None,
        components: Vec::new(),
        rest: None,
    }
}

/// Rebuilds k from p′ and its Trager evidence (replay): C′'s tower extended by the level.
pub fn residue_field(
    ctx: &mut Ctx,
    c_tower: &AlgebraicTower<RationalField>,
    prime: &P,
    evidence: Irreducibility<Rational, crate::mv_factor::RationalFactorEvidence>,
) -> Res<AlgebraicTower<RationalField>> {
    let mut field = c_tower.clone();
    let kr = field.ring(1, "rho")?;
    let relation = kr.make(ctx, prime.coefficients().to_vec())?;
    field.extend_proven(ctx, "rho", relation, evidence, &mut check_level)?;
    Ok(field)
}

#[cfg(test)]
mod tests;
