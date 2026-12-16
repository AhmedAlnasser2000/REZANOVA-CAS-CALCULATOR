// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L42 (PORT4 G15c): a prime 𝔭 of C′ and the curve reduced there, checked from the proof's own data; only the prime is
//! new (owner decisions 19–24 of 2026-12-14; the review check in `.task_tmp`).
//!
//! **The prime.** C′ = Q(γ′) (G15b: one level), s the scale making s·γ′ integral with relation μ̃ (G4's integral
//! presentation). A prime p < 2³¹, p > max(n, 2) (certified prime by trial division), p ∤ s, and a monic φ over F_p
//! with Rabin's evidence, μ̃ ≡ φ·ψ (mod p) and gcd(φ, ψ) = 1. φ is then a simple factor, so Z₍ₚ₎\[γ′\] localized at
//! 𝔭 = (p, φ(s·γ′)) has the principal maximal ideal (p): a discrete valuation ring, e(𝔭|p) = 1 < p − 1 (Katz's
//! condition), F_q = F_p\[β\]/(φ), γ′ ↦ β/s. C → C′ is G15b's ι.
//!
//! **The curve.** Every datum below is the proof's own, reduced coefficient by coefficient (a denominator that
//! vanishes modulo 𝔭 refuses the prime):
//!
//! - both chart orders' tables, and G15a's maximality certificates re-checked over F_q\[x\] and at u (characteristic
//!   p > n: Newton's identities still make the trace form's kernel the nilradical; κ̄ ≠ 0 and the reduced Bézout
//!   identity keep the discriminant's parts squarefree; at infinity the block is present iff u² | disc̄);
//! - the normal basis (G15b's certificate over C): η's O_fin coordinates and their inverse (polynomial), x^(−δ)·η's
//!   O_∞ coordinates and their inverse in C\[u\]_(u), where each denominator's constant term must stay a unit (1/(p + u)
//!   would reduce to 1/u). The reduced pairs stay inverse, so η̄ is a normal basis of the two reduced charts with the
//!   same weights: the charts glue over the local ring at 𝔭 into a proper flat model whose special fibre is regular
//!   (maximal orders, F_q perfect: smooth) with L(0) = F_q (one weight zero), and the genus is unchanged. X has good
//!   reduction at 𝔭: Pic⁰ of the smooth proper model is a projective abelian scheme (Kleiman, *The Picard scheme*,
//!   arXiv math/0504020, Exercise 5.23, p. 50, and Remark 5.26, p. 51; Kass, *Notes on abelian schemes*, 2014,
//!   Example 1), hence the Néron model of the Jacobian (Raynaud, *Spécialisation du foncteur de Picard*, Publ. Math.
//!   IHÉS 38 (1970), Théorème 8.1.4 (a), p. 65, X regular and κ(s) perfect; Bosch–Lütkebohmert–Raynaud, *Néron
//!   Models*, Prop. 1.2/8, as restated in Akeyr's Leiden notes, Lemma 1.6), and reduction on Pic⁰ is the restriction
//!   of line bundles.
//!
//! **Arithmetic.** Elements in η-coordinates over F_q\[x\] (the η-table), and at infinity in the basis x^(−δ)·η over
//! F_q\[u\]: (x^(−δₐ)ηₐ)(x^(−δ_b)η_b) = Σ u^(δₐ+δ_b−δ_c)·T_abc(1/u)·x^(−δ_c)η_c, a polynomial in u because the product lies in
//! O_∞ (checked).

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_certificate::CurveProof;
use crate::alg_curve::{AlgebraicCurve, CurveConstant, CurveOrder, CurveScalar, CurveSetting};
use crate::alg_maximal::{Block, Maximality, PolyMatrix, Primes, Tables, tables, verify_tables};
use crate::alg_obstruction::{NormalCertificate, normal_matrices};
use crate::alg_places::{E, Nf};
use crate::alg_residue_divisors::{Map, map};
use crate::algebraic::{Alg, AlgebraicTower};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, RationalField, Ring};
use crate::fq::{Fq, FqE};
use crate::fq_lattice::{FqFrac, FqFraction};
use crate::fq_poly::Irreducibility;
use crate::nf_reduce::{integral_presentation, reduce_rational};
use crate::poly::{Bezout, Poly, PolyRing};
use crate::quotient::verify_bezout;
use crate::rational::Rational;
use crate::rational_function::FractionField;

const FAIL: Code = Code::VerificationFailed;

/// A polynomial over F_q.
pub type FP = Poly<FqE>;
/// A matrix over F_q\[x\] or F_q\[u\], by rows.
pub type FMat = PolyMatrix<FqE>;

/// The prime's certificate (module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct KatzPrime {
    /// p.
    pub prime: u64,
    /// φ, monic over F_p.
    pub modulus: FP,
    /// Rabin's evidence for φ.
    pub evidence: Irreducibility<FqE>,
    /// ψ with μ̃ ≡ φ·ψ (mod p).
    pub cofactor: FP,
    /// gcd(φ, ψ) = 1.
    pub coprime: Bezout<FqE>,
}

/// C → F_q and C′ → F_q.
pub struct Reducer<'a> {
    /// F_p.
    pub prime: Fq,
    /// F_q.
    pub field: Fq,
    /// C.
    pub c: Nf<'a>,
    /// C′.
    pub target: Nf<'a>,
    /// ι(γ)ⁱ reduced.
    powers: Vec<FqE>,
    /// γ′ reduced: β/s.
    alpha: FqE,
}

impl Reducer<'_> {
    /// A rational number modulo p (its denominator a unit).
    pub fn rational(&self, ctx: &mut Ctx, q: &Rational) -> Res<FqE> {
        let v = reduce_rational(ctx, &self.prime, q)?;
        self.field.embed(ctx, &v)
    }

    /// An element of C′.
    pub fn scalar(&self, ctx: &mut Ctx, v: &E) -> Res<FqE> {
        let p = self.target.representative(v)?;
        let mut out = self.field.zero();
        for c in p.coefficients().iter().rev() {
            let Alg::Base(q) = c else {
                return fail(FAIL, "C′ over Q");
            };
            let c = self.rational(ctx, q)?;
            out = self.field.mul(ctx, &out, &self.alpha)?;
            out = self.field.add(ctx, &out, &c)?;
        }
        Ok(out)
    }

    /// An element of C, through ι.
    pub fn constant(&self, ctx: &mut Ctx, v: &CurveConstant) -> Res<FqE> {
        let qs = crate::nf_prime::coordinates(&self.c, v)?;
        demand(qs.len() <= self.powers.len(), FAIL, "C of one level")?;
        let mut out = self.field.zero();
        for (q, p) in qs.iter().zip(&self.powers) {
            if q.is_zero() {
                continue;
            }
            let qv = self.rational(ctx, q)?;
            let t = self.field.mul(ctx, &qv, p)?;
            out = self.field.add(ctx, &out, &t)?;
        }
        Ok(out)
    }

    /// A polynomial over C.
    pub fn poly(&self, ctx: &mut Ctx, r: &PolyRing<Fq>, p: &Poly<CurveConstant>) -> Res<FP> {
        let mut out = Vec::with_capacity(p.coefficients().len());
        for c in p.coefficients() {
            out.push(self.constant(ctx, c)?);
        }
        r.make(ctx, out)
    }

    /// A polynomial over C′.
    pub fn target_poly(&self, ctx: &mut Ctx, r: &PolyRing<Fq>, p: &Poly<E>) -> Res<FP> {
        let mut out = Vec::with_capacity(p.coefficients().len());
        for c in p.coefficients() {
            out.push(self.scalar(ctx, c)?);
        }
        r.make(ctx, out)
    }

    /// A matrix over C\[x\] (or C\[u\]).
    pub fn matrix(&self, ctx: &mut Ctx, r: &PolyRing<Fq>, m: &[Vec<Poly<CurveConstant>>]) -> Res<FMat> {
        m.iter()
            .map(|row| row.iter().map(|p| self.poly(ctx, r, p)).collect())
            .collect()
    }

    /// A fraction over C whose denominator's constant term is a unit at 𝔭 when `local` (the infinity chart), else a
    /// nonzero denominator.
    pub fn fraction(&self, ctx: &mut Ctx, f: &FqFrac, v: &CurveScalar, local: bool) -> Res<FqFraction> {
        let n = self.poly(ctx, &f.ring, v.numerator())?;
        let d = self.poly(ctx, &f.ring, v.denominator())?;
        if local {
            let d0 = d.coefficients().first().cloned().unwrap_or_else(|| self.field.zero());
            demand(!self.field.is_zero(&d0), FAIL, "a local denominator stays a unit at 𝔭")?;
        }
        demand(!d.is_zero(), FAIL, "a denominator stays nonzero at 𝔭")?;
        f.make(ctx, &n, &d)
    }
}

/// The checked prime: F_q and the reductions.
pub fn check_prime<'a>(
    ctx: &mut Ctx,
    c: Nf<'a>,
    splitting: &'a AlgebraicTower<RationalField>,
    image: &E,
    n: usize,
    k: &KatzPrime,
) -> Res<Reducer<'a>> {
    demand(k.prime > 2 && k.prime > n as u64, FAIL, "p > max(n, 2)")?;
    let prime = Fq::prime(ctx, &BigInt::from(k.prime))?;
    demand(splitting.height() == 1, FAIL, "C′ of height one")?;
    let target = splitting.top();
    let m: Map<'a> = map(ctx, c, target, image)?;
    let integral = integral_presentation(ctx, &target)?;
    let scale = prime.of_integer(ctx, &integral.scale)?;
    demand(!prime.is_zero(&scale), FAIL, "p ∤ s")?;
    let r = PolyRing::new(prime.clone(), "beta")?;
    let mut coefficients = Vec::with_capacity(integral.integral.len());
    for c in &integral.integral {
        coefficients.push(prime.of_integer(ctx, c)?);
    }
    let relation = r.make(ctx, coefficients)?;
    demand(
        k.modulus.degree() >= 1 && r.leading(&k.modulus)? == prime.one(),
        FAIL,
        "φ monic",
    )?;
    let product = r.mul(ctx, &k.modulus, &k.cofactor)?;
    demand(product == relation, FAIL, "μ̃ ≡ φ·ψ (mod p)")?;
    verify_bezout(ctx, &r, &k.modulus, &k.cofactor, &k.coprime)?;
    demand(k.coprime.gcd == r.one(), FAIL, "φ a simple factor")?;
    let field = Fq::extension(ctx, &prime, "beta", &k.modulus, k.evidence.clone())?;
    let beta = field.generator(ctx)?;
    let inverse = prime.inverse(ctx, &scale)?;
    let inverse = field.embed(ctx, &inverse)?;
    let alpha = field.mul(ctx, &beta, &inverse)?;
    let mut out = Reducer {
        prime,
        field,
        c: m.c,
        target: m.target,
        powers: Vec::new(),
        alpha,
    };
    let mut powers = Vec::with_capacity(m.powers.len());
    for p in &m.powers {
        powers.push(out.scalar(ctx, p)?);
    }
    out.powers = powers;
    Ok(out)
}

/// The curve reduced at 𝔭 (module docs).
pub struct Reduced<'a> {
    /// The reductions.
    pub reducer: Reducer<'a>,
    /// F_q\[x\].
    pub x: PolyRing<Fq>,
    /// F_q(u).
    pub u: FqFrac,
    /// n.
    pub n: usize,
    /// δᵢ.
    pub weights: Vec<u64>,
    /// The genus 1 − n + Σδᵢ.
    pub genus: u64,
    /// eta\[a\]\[i\]\[b\]: the i-th η-coordinate of ηₐ·η_b ([`table_product`]'s layout, the orders' own).
    pub eta: Vec<Vec<Vec<FP>>>,
    /// local\[a\]\[b\]: the same product at infinity in the basis x^(−δ)·η, over F_q\[u\].
    pub local: Vec<Vec<Vec<FP>>>,
    /// O_fin's coordinates → η's (row i: ωᵢ in η).
    pub to_eta: FMat,
    /// O_∞'s coordinates → x^(−δ)·η's, over F_q\[u\]_(u).
    pub to_local: Vec<Vec<FqFraction>>,
}

fn reduce_maximality(ctx: &mut Ctx, red: &Reducer<'_>, r: &PolyRing<Fq>, m: &Maximality) -> Res<Maximality<FqE>> {
    let primes = match &m.primes {
        Primes::Infinity => Primes::Infinity,
        Primes::Finite { unit, parts, coprime } => Primes::Finite {
            unit: red.constant(ctx, unit)?,
            parts: parts
                .iter()
                .map(|(p, k)| Ok((red.poly(ctx, r, p)?, *k)))
                .collect::<Res<_>>()?,
            coprime: Bezout {
                s: red.poly(ctx, r, &coprime.s)?,
                t: red.poly(ctx, r, &coprime.t)?,
                gcd: red.poly(ctx, r, &coprime.gcd)?,
            },
        },
    };
    let mut blocks = Vec::with_capacity(m.blocks.len());
    for b in &m.blocks {
        blocks.push(Block {
            modulus: red.poly(ctx, r, &b.modulus)?,
            radical: red.matrix(ctx, r, &b.radical)?,
            cofactor: red.matrix(ctx, r, &b.cofactor)?,
            section: red.matrix(ctx, r, &b.section)?,
            retraction: red.matrix(ctx, r, &b.retraction)?,
            left_inverse: red.matrix(ctx, r, &b.left_inverse)?,
        });
    }
    Ok(Maximality { primes, blocks })
}

/// G15a's maximality certificate of a chart order, re-checked over F_q.
fn check_reduced_order(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    red: &Reducer<'_>,
    r: &PolyRing<Fq>,
    order: &CurveOrder,
    proof: &Maximality,
) -> Res<Vec<FMat>> {
    let t = tables(s, order)?;
    let trace = red.matrix(ctx, r, &t.trace)?;
    let multiplication = t
        .multiplication
        .iter()
        .map(|m| red.matrix(ctx, r, m))
        .collect::<Res<Vec<_>>>()?;
    let discriminant = red.poly(ctx, r, t.discriminant)?;
    let reduced = Tables {
        trace,
        multiplication: &multiplication,
        discriminant: &discriminant,
    };
    let m = reduce_maximality(ctx, red, r, proof)?;
    verify_tables(ctx, r, order.infinity, &reduced, &m)?;
    Ok(multiplication)
}

/// a·b for coordinate vectors with tables m (m\[a\] entry (i, b): the i-th coordinate of e_a·e_b).
pub fn table_product<F: Ring>(ctx: &mut Ctx, r: &F, m: &[Vec<Vec<F::E>>], a: &[F::E], b: &[F::E]) -> Res<Vec<F::E>> {
    let n = a.len();
    let mut out = vec![r.zero(); n];
    for (ia, va) in a.iter().enumerate() {
        if r.is_zero(va) {
            continue;
        }
        for (ib, vb) in b.iter().enumerate() {
            if r.is_zero(vb) {
                continue;
            }
            let ab = r.mul(ctx, va, vb)?;
            for (i, o) in out.iter_mut().enumerate() {
                let t = &m[ia][i][ib];
                if r.is_zero(t) {
                    continue;
                }
                let v = r.mul(ctx, &ab, t)?;
                *o = r.add(ctx, o, &v)?;
            }
        }
    }
    Ok(out)
}

/// v·M for a row vector v.
pub fn row_times<F: Ring>(ctx: &mut Ctx, r: &F, v: &[F::E], m: &[Vec<F::E>]) -> Res<Vec<F::E>> {
    let columns = m.first().map_or(0, Vec::len);
    let mut out = vec![r.zero(); columns];
    for (x, row) in v.iter().zip(m) {
        if r.is_zero(x) {
            continue;
        }
        for (o, y) in out.iter_mut().zip(row) {
            let t = r.mul(ctx, x, y)?;
            *o = r.add(ctx, o, &t)?;
        }
    }
    Ok(out)
}

fn identity_check<F: Ring>(ctx: &mut Ctx, r: &F, a: &[Vec<F::E>], b: &[Vec<F::E>], what: &'static str) -> Res<()> {
    for (i, row) in a.iter().enumerate() {
        let p = row_times(ctx, r, row, b)?;
        for (j, v) in p.iter().enumerate() {
            let expected = if i == j { r.one() } else { r.zero() };
            demand(*v == expected, FAIL, what)?;
        }
    }
    Ok(())
}

/// The curve reduced at 𝔭 (module docs); `proof` the proof's curve, `normal` G15b's normal certificate.
#[allow(clippy::too_many_arguments)]
pub fn reduce_curve<'a, 's: 'a>(
    ctx: &mut Ctx,
    s: &CurveSetting<'s>,
    curve: &AlgebraicCurve,
    proof: &CurveProof,
    normal: &NormalCertificate,
    splitting: &'a AlgebraicTower<RationalField>,
    image: &E,
    k: &KatzPrime,
) -> Res<Reduced<'a>> {
    let n = curve.coordinates.degree;
    let red = check_prime(ctx, s.c, splitting, image, n, k)?;
    let x = PolyRing::new(red.field.clone(), "x")?;
    let u = FractionField::new(PolyRing::new(red.field.clone(), "u")?);
    let finite = check_reduced_order(ctx, s, &red, &x, &curve.finite, &proof.finite.maximality)?;
    check_reduced_order(ctx, s, &red, &u.ring, &curve.infinity, &proof.infinity.maximality)?;
    let (fin, inf) = normal_matrices(ctx, s, curve, normal)?;
    let mut rows = Vec::with_capacity(n);
    for row in &fin {
        let mut out = Vec::with_capacity(n);
        for v in row {
            demand(v.denominator().degree() == 0, FAIL, "η polynomial in O_fin")?;
            let p = red.poly(ctx, &x, v.numerator())?;
            let d = red.constant(ctx, &v.denominator().coefficients()[0])?;
            let d = red.field.inverse(ctx, &d)?;
            let d = x.constant(ctx, d)?;
            out.push(x.mul(ctx, &p, &d)?);
        }
        rows.push(out);
    }
    let to_eta = red.matrix(ctx, &x, &normal.finite_inverse)?;
    identity_check(ctx, &x, &rows, &to_eta, "η̄ a basis of Ō_fin")?;
    let mut local_rows = Vec::with_capacity(n);
    for row in &inf {
        local_rows.push(
            row.iter()
                .map(|v| red.fraction(ctx, &u, v, true))
                .collect::<Res<Vec<_>>>()?,
        );
    }
    let mut to_local = Vec::with_capacity(n);
    for row in &normal.infinity_inverse {
        to_local.push(
            row.iter()
                .map(|v| red.fraction(ctx, &u, v, true))
                .collect::<Res<Vec<_>>>()?,
        );
    }
    identity_check(ctx, &u, &local_rows, &to_local, "x^(−δ)·η̄ a basis of Ō_∞")?;
    // The η-table: ηₐ·η_b in O_fin's coordinates, then in η's.
    let mut products = Vec::with_capacity(n);
    for a in &rows {
        let mut line = Vec::with_capacity(n);
        for b in &rows {
            let p = table_product(ctx, &x, &finite, a, b)?;
            line.push(row_times(ctx, &x, &p, &to_eta)?);
        }
        products.push(line);
    }
    let eta: Vec<Vec<Vec<FP>>> = products
        .iter()
        .map(|line| {
            (0..n)
                .map(|i| line.iter().map(|coords| coords[i].clone()).collect())
                .collect()
        })
        .collect();
    let weights = normal.weights.clone();
    demand(weights.len() == n, FAIL, "normal weights")?;
    let mut local = Vec::with_capacity(n);
    for (a, line) in products.iter().enumerate() {
        let mut out = Vec::with_capacity(n);
        for (b, coords) in line.iter().enumerate() {
            let mut entry = Vec::with_capacity(n);
            for (c, t) in coords.iter().enumerate() {
                let shift = (weights[a] + weights[b]) as isize - weights[c] as isize;
                demand(t.is_zero() || t.degree() <= shift, FAIL, "the product in O_∞")?;
                // u^shift·T(1/u): the coefficients of T reversed into length shift + 1.
                let mut cs = vec![red.field.zero(); (shift.max(0) + 1) as usize];
                for (i, v) in t.coefficients().iter().enumerate() {
                    cs[shift as usize - i] = v.clone();
                }
                entry.push(u.ring.make(ctx, cs)?);
            }
            out.push(entry);
        }
        local.push(out);
    }
    let total: u64 = weights.iter().sum();
    demand(total + 1 >= n as u64, FAIL, "a nonnegative genus")?;
    let genus = total + 1 - n as u64;
    Ok(Reduced {
        reducer: red,
        x,
        u,
        n,
        weights,
        genus,
        eta,
        local,
        to_eta,
        to_local,
    })
}

/// A·B for matrices over a polynomial ring (rows by rows).
pub fn matrix_product<R: Ring>(ctx: &mut Ctx, r: &R, a: &[Vec<R::E>], b: &[Vec<R::E>]) -> Res<Vec<Vec<R::E>>> {
    a.iter().map(|row| row_times(ctx, r, row, b)).collect()
}
