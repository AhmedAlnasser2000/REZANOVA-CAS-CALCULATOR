// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (9A G2b): one precision level of the relative van Hoeij factoring at a degree-one place 𝔭 = (p, θ − r): the
//! root lifted to r_a modulo p^a (Newton), the local factors lifted modulo p^a (Hensel, on the image F(r_a)), and the
//! reconstruction lattice of 𝔭^a ∩ Z[θ].
//!
//! The map e: Z[θ] → Z/p^a, θ ↦ r_a, is a ring homomorphism (H(r_a) ≡ 0). Its kernel has the triangular basis
//! p^a·e₀ and e_i − (r_a^i mod p^a)·e₀ (rows), which LLL reduces to M (Belabas 2004, Sec. 3.8). With N = p^a·M⁻¹ an
//! integer matrix (M·N = p^a·I):
//! - **knapsack congruences:** if c ∈ Z^d and e(c) ≡ x (mod p^a), then c − x·e₀ lies in the kernel, so
//!   c·N ≡ x·N₀ (mod p^a) coordinate by coordinate, N₀ being N's first row. Every coordinate is one congruence of
//!   integers modulo p^a, exactly as over Q; the outside review's "M⁻¹ coordinates" with an exact modulus;
//! - **rebuilding:** the short y with e(y) ≡ x is x·e₀ − ⌊x·N₀/p^a⌉·M, correct when |(y·N)_l| < p^a/2 for every l.
//!
//! For soundness the lattice need only contain the kernel: the checker verifies the kernel's basis = U·M and
//! M·N = p^a·I, and never that M is reduced.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::factor::{product_mod, residue};
use crate::finite::PrimeField;
use crate::integer::{imul, ipow, isub};
use crate::lattice::{Matrix, lll, multiply, round_div};
use crate::poly::PolyRing;
use crate::rational::Rational;
use crate::rel_place::LocalFactorization;
use crate::rel_ring::{Element, derivative_element, evaluate, image};

/// One precision level: a, r_a, the lifted local factors, and the reconstruction lattice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Level {
    /// The precision a ≥ 1.
    pub precision: u64,
    /// r_a: a root of H modulo p^a, ≡ r modulo p.
    pub root: BigInt,
    /// The monic lifts of the local factors modulo p^a (canonical residues).
    pub lifted: Vec<Vec<BigInt>>,
    /// M: rows spanning a lattice that contains the kernel of θ ↦ r_a modulo p^a.
    pub basis: Matrix,
    /// U with kernel basis = U·M.
    pub backward: Matrix,
    /// N = p^a·M⁻¹.
    pub scaled_inverse: Matrix,
}

/// The kernel's triangular basis: p^a·e₀, then e_i − (r_a^i mod p^a)·e₀.
pub fn kernel_basis(ctx: &mut Ctx, d: usize, root: &BigInt, m: &BigInt) -> Res<Matrix> {
    ctx.allocate((d * d) as u64)?;
    let mut rows = vec![vec![BigInt::ZERO; d]; d];
    rows[0][0] = m.clone();
    let mut power = BigInt::ONE;
    for (i, row) in rows.iter_mut().enumerate().skip(1) {
        let t = imul(ctx, &power, root)?;
        power = residue(ctx, &t, m)?;
        row[0] = isub(ctx, &BigInt::ZERO, &power)?;
        row[i] = BigInt::ONE;
    }
    Ok(rows)
}

/// s·M⁻¹ for a nonsingular square integer M, when it is an integer matrix (Gauss–Jordan over Q).
fn scaled_inverse(ctx: &mut Ctx, m: &[Vec<BigInt>], s: &BigInt) -> Res<Matrix> {
    let d = m.len();
    let mut a: Vec<Vec<Rational>> = Vec::with_capacity(d);
    for (i, row) in m.iter().enumerate() {
        let mut r: Vec<Rational> = row.iter().cloned().map(Rational::integer).collect();
        r.extend((0..d).map(|j| if i == j { Rational::one() } else { Rational::zero() }));
        a.push(r);
    }
    for col in 0..d {
        let pivot = (col..d).find(|&i| !a[i][col].is_zero());
        let Some(pivot) = pivot else {
            return crate::execution::fail(Code::VerificationFailed, "reconstruction lattice singular");
        };
        a.swap(col, pivot);
        let inv = a[col][col].inverse(ctx)?;
        for v in a[col].iter_mut() {
            *v = v.mul(ctx, &inv)?;
        }
        for i in 0..d {
            if i == col || a[i][col].is_zero() {
                continue;
            }
            let factor = a[i][col].clone();
            for j in 0..2 * d {
                let t = factor.mul(ctx, &a[col][j])?;
                a[i][j] = a[i][j].sub(ctx, &t)?;
            }
        }
    }
    let scale = Rational::integer(s.clone());
    let mut out = Vec::with_capacity(d);
    for row in a {
        let mut r = Vec::with_capacity(d);
        for q in &row[d..] {
            let t = q.mul(ctx, &scale)?;
            demand(t.is_integer(), Code::VerificationFailed, "integral scaled inverse")?;
            r.push(t.numerator().clone());
        }
        out.push(r);
    }
    Ok(out)
}

/// r lifted to a root of H modulo p^a by Newton's iteration (r simple modulo p).
pub fn lift_root(ctx: &mut Ctx, h: &[BigInt], p: u64, r: u64, a: u64) -> Res<BigInt> {
    let p = BigInt::from(p);
    let target = ipow(ctx, &p, a)?;
    let dh = derivative_element(ctx, h)?;
    let (mut root, mut m) = (BigInt::from(r), p.clone());
    while m < target {
        ctx.tick(1)?;
        m = imul(ctx, &m, &m)?;
        if m > target {
            m = target.clone();
        }
        let value = evaluate(ctx, h, &root, &m)?;
        let slope = evaluate(ctx, &dh, &root, &m)?;
        let Some(inverse) = slope.mod_inverse(&m) else {
            return crate::execution::fail(Code::VerificationFailed, "simple root");
        };
        let step = imul(ctx, &value, &inverse)?;
        let next = isub(ctx, &root, &step)?;
        root = residue(ctx, &next, &m)?;
    }
    residue(ctx, &root, &target)
}

/// The producer's level of precision a at the local factorization's place.
pub fn level(ctx: &mut Ctx, h: &[BigInt], f: &[Element], local: &LocalFactorization, a: u64) -> Res<Level> {
    let d = h.len() - 1;
    let p = local.place.prime;
    let m = ipow(ctx, &BigInt::from(p), a)?;
    let root = lift_root(ctx, h, p, local.place.root, a)?;
    let target = image(ctx, f, &root, &m)?;
    let ring = PolyRing::new(PrimeField::new(ctx, p)?, "x")?;
    let lc = target.last().cloned().unwrap_or(BigInt::ZERO);
    let Some(inverse) = lc.mod_inverse(&m) else {
        return crate::execution::fail(Code::VerificationFailed, "leading coefficient unit");
    };
    let mut monic_target = Vec::with_capacity(target.len());
    for c in &target {
        let t = imul(ctx, c, &inverse)?;
        monic_target.push(residue(ctx, &t, &m)?);
    }
    let lifted = crate::rel_hensel::lift(ctx, &ring, &monic_target, &local.factors, &m)?;
    let kernel = kernel_basis(ctx, d, &root, &m)?;
    let reduction = lll(ctx, &kernel)?;
    let scaled_inverse = scaled_inverse(ctx, &reduction.reduced, &m)?;
    Ok(Level {
        precision: a,
        root,
        lifted,
        basis: reduction.reduced,
        backward: reduction.backward,
        scaled_inverse,
    })
}

/// The short y ∈ Z^d with e(y) ≡ x: x·e₀ − ⌊x·N₀/p^a⌉·M.
pub fn rebuild(ctx: &mut Ctx, level: &Level, m: &BigInt, x: &BigInt) -> Res<Element> {
    let d = level.basis.len();
    let mut y = vec![BigInt::ZERO; d];
    y[0] = x.clone();
    for (l, row) in level.basis.iter().enumerate() {
        let t = imul(ctx, x, &level.scaled_inverse[0][l])?;
        let z = round_div(ctx, &t, m)?;
        if z.is_zero() {
            continue;
        }
        for (yi, mi) in y.iter_mut().zip(row) {
            let t = imul(ctx, &z, mi)?;
            *yi = isub(ctx, yi, &t)?;
        }
    }
    Ok(y)
}

/// Checks a level against the place's checked local factorization (no producers) and returns p^a: r_a ≡ r and
/// H(r_a) ≡ 0; the lifts monic, reducing to the local factors, with product F(r_a)/lc modulo p^a; the kernel's basis
/// U·M; M·N = p^a·I.
pub fn check_level(
    ctx: &mut Ctx,
    h: &[BigInt],
    f: &[Element],
    local: &LocalFactorization,
    level: &Level,
) -> Res<BigInt> {
    let d = h.len() - 1;
    let p = BigInt::from(local.place.prime);
    demand(level.precision >= 1, Code::VerificationFailed, "level precision")?;
    let m = ipow(ctx, &p, level.precision)?;
    demand(
        residue(ctx, &level.root, &p)? == BigInt::from(local.place.root)
            && level.root >= BigInt::ZERO
            && level.root < m
            && evaluate(ctx, h, &level.root, &m)?.is_zero(),
        Code::VerificationFailed,
        "lifted root",
    )?;
    demand(
        level.lifted.len() == local.factors.len(),
        Code::VerificationFailed,
        "lifted factor count",
    )?;
    for (g, seed) in level.lifted.iter().zip(&local.factors) {
        demand(
            g.len() == seed.coefficients().len()
                && g.last() == Some(&BigInt::ONE)
                && g.iter().all(|c| *c >= BigInt::ZERO && *c < m),
            Code::VerificationFailed,
            "lifted factor shape",
        )?;
        for (c, &s) in g.iter().zip(seed.coefficients()) {
            demand(
                residue(ctx, c, &p)? == BigInt::from(s),
                Code::VerificationFailed,
                "lift of the local factor",
            )?;
        }
    }
    let target = image(ctx, f, &level.root, &m)?;
    let lc = target.last().cloned().unwrap_or(BigInt::ZERO);
    let Some(inverse) = lc.mod_inverse(&m) else {
        return crate::execution::fail(Code::VerificationFailed, "leading coefficient unit");
    };
    let mut monic_target = Vec::with_capacity(target.len());
    for c in &target {
        let t = imul(ctx, c, &inverse)?;
        monic_target.push(residue(ctx, &t, &m)?);
    }
    let refs: Vec<&Vec<BigInt>> = level.lifted.iter().collect();
    demand(
        product_mod(ctx, &refs, &m)? == monic_target,
        Code::VerificationFailed,
        "lifted product",
    )?;
    let kernel = kernel_basis(ctx, d, &level.root, &m)?;
    demand(
        level.basis.len() == d
            && level.basis.iter().all(|r| r.len() == d)
            && multiply(ctx, &level.backward, &level.basis)? == kernel,
        Code::VerificationFailed,
        "reconstruction lattice contains the kernel",
    )?;
    let mut identity = vec![vec![BigInt::ZERO; d]; d];
    for (i, row) in identity.iter_mut().enumerate() {
        row[i] = m.clone();
    }
    demand(
        multiply(ctx, &level.basis, &level.scaled_inverse)? == identity,
        Code::VerificationFailed,
        "scaled inverse",
    )?;
    Ok(m)
}
