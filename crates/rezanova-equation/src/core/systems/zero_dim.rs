// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Zero-dimensional systems (port of `core/systems/zero-dim.ts`, W0C-1 PORT4): the quotient ℚ[x]/I has a finite
//! monomial basis B (the normal set of a Gröbner basis), multiplication by xᵥ is a matrix Mᵥ on B, and every symmetric
//! function of the solutions is a trace.
//!
//! - The Hermite form H = (Tr(M_{bᵢ}·M_{bⱼ})) has rank = the number of distinct complex solutions and signature = the
//!   number of distinct real ones.
//! - A separating element t = Σ cᵥ·xᵥ is accepted when the square-free part f of χ_t = det(T − M_t) has degree equal
//!   to that rank.
//! - The rational univariate representation gives each coordinate as xᵥ = gᵥ(t)/g₁(t) with
//!   g_q(T) = Σᵢ Tr(q·tⁱ)·Σⱼ a_{i+j+1}Tʲ (Rouillier).
//! - Each root τ of f is one solution; each coordinate is the unique root of the eliminant χ_{xᵥ} whose certified
//!   disk contains gᵥ(τ)/g₁(τ).

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::QQ;
use crate::core::algebra::factor::factor_q;
use crate::core::algebra::integer::imul;
use crate::core::algebra::linear::determinant;
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::polynomial_division::exact_quotient;
use crate::core::algebra::polynomial_gcd::gcd_q;
use crate::core::algebra::rational::{
    Rational, r_abs, r_add, r_compare, r_divide, r_dyadic, r_is_zero, r_multiply, r_negate, r_subtract, rational,
};
use crate::core::algebraic::root_of::RootOf;
use crate::core::decision::algebraic_coefficients::{Disk, ceil_div, disk_add, disk_multiply, disk_of, floor_div};
use crate::core::decision::radical_forms::attach_form;
use crate::core::execution::{Code, Ctx, Res, demand, measured};
use crate::core::representation::evaluate::{EvaluationDomain, ExactValue, normalize_value};
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::solution_set::{Point, PointValue};
use crate::core::representation::transform::RurClaim;
use crate::core::systems::groebner::{Order, Poly, Term, reduce};
use crate::core::systems::modular_rur::modular_rur;

/// A square rational matrix.
pub type Matrix = Vec<Vec<Rational>>;

/// The quotient ring's monomial basis.
#[derive(Clone, Debug)]
pub struct Quotient {
    /// The normal set.
    pub basis: Vec<Vec<u64>>,
    /// A basis monomial's position, by key.
    pub index: BTreeMap<String, usize>,
    /// The Gröbner basis.
    pub g: Vec<Poly>,
    /// Its order.
    pub order: Order,
    /// The number of variables.
    pub n: usize,
}

/// A monomial's key in `Quotient::index`.
pub(crate) fn key(e: &[u64]) -> String {
    e.iter().map(u64::to_string).collect::<Vec<_>>().join(",")
}

fn zero(ctx: &mut Ctx) -> Res<Rational> {
    rational(ctx, BigInt::ZERO, BigInt::ONE)
}

fn one(ctx: &mut Ctx) -> Res<Rational> {
    rational(ctx, BigInt::ONE, BigInt::ONE)
}

/// The normal set, or `None` when it is infinite (some variable has no pure power leading monomial) (`quotient`).
pub fn quotient(ctx: &mut Ctx, order: Order, g: &[Poly], n: usize) -> Res<Option<Quotient>> {
    let lts: Vec<&[u64]> = g.iter().map(|p| p[0].e.as_slice()).collect();
    for v in 0..n {
        if !lts
            .iter()
            .any(|e| e[v] > 0 && e.iter().enumerate().all(|(i, x)| i == v || *x == 0))
        {
            return Ok(None);
        }
    }
    let mut basis: Vec<Vec<u64>> = Vec::new();
    let mut index = BTreeMap::new();
    let mut stack: Vec<Vec<u64>> = vec![vec![0; n]];
    while let Some(e) = stack.pop() {
        ctx.tick(1)?;
        if index.contains_key(&key(&e)) || lts.iter().any(|l| l.iter().zip(&e).all(|(x, y)| x <= y)) {
            continue;
        }
        index.insert(key(&e), basis.len());
        for v in 0..n {
            let mut next = e.clone();
            next[v] += 1;
            stack.push(next);
        }
        basis.push(e);
    }
    Ok(Some(Quotient {
        basis,
        index,
        g: g.to_vec(),
        order,
        n,
    }))
}

/// W2e Gate 0 (feature `profile` only): a pass over `q` begins at `site`, with the quotient's shape.
#[cfg(feature = "profile")]
pub(crate) fn note_quotient(site: &'static str, q: &Quotient) {
    use crate::core::profile::{bits, systems_begin, systems_note};
    systems_begin(site);
    systems_note("width", q.n as u64);
    systems_note("basis", q.g.len() as u64);
    systems_note("basis_terms", q.g.iter().map(|p| p.len() as u64).sum());
    systems_note("basis_bits", bits(q.g.iter().flatten().map(|t| &t.c)));
    systems_note("d", q.basis.len() as u64);
}

/// W2e Gate 0 (feature `profile` only): the multiplication matrices' and the Hermite form's largest bit lengths, the
/// rank and the signature.
#[cfg(feature = "profile")]
pub(crate) fn note_forms(vars: &[Matrix], h: &Matrix, rank: usize, real: i64) {
    use crate::core::profile::{bits, systems_note};
    systems_note("matrix_bits", bits(vars.iter().flatten().flatten()));
    systems_note("hermite_bits", bits(h.iter().flatten()));
    systems_note("rank", rank as u64);
    systems_note("real", real.max(0) as u64);
}

fn coordinates(ctx: &mut Ctx, q: &Quotient, e: Vec<u64>) -> Res<Vec<Rational>> {
    let c = one(ctx)?;
    let r = reduce(ctx, q.order, &[Term { e, c }], &q.g)?;
    let mut out = Vec::with_capacity(q.basis.len());
    for _ in &q.basis {
        out.push(zero(ctx)?);
    }
    for t in r {
        let i = q.index.get(&key(&t.e)).copied();
        demand(
            i.is_some(),
            Code::VerificationFailed,
            "a normal form left the normal set",
        )?;
        out[i.unwrap_or(0)] = t.c;
    }
    Ok(out)
}

/// M with M[i][j] = coefficient of bᵢ in NF(x^m · bⱼ) (`multiplication`).
pub fn multiplication(ctx: &mut Ctx, q: &Quotient, m: &[u64]) -> Res<Matrix> {
    let d = q.basis.len();
    let mut out: Matrix = Vec::with_capacity(d);
    for _ in 0..d {
        let mut row = Vec::with_capacity(d);
        for _ in 0..d {
            row.push(zero(ctx)?);
        }
        out.push(row);
    }
    for (j, b) in q.basis.iter().enumerate() {
        let e: Vec<u64> = b.iter().zip(m).map(|(x, y)| x + y).collect();
        for (i, c) in coordinates(ctx, q, e)?.into_iter().enumerate() {
            out[i][j] = c;
        }
    }
    Ok(out)
}

/// a·b (`matMul`).
#[allow(clippy::needless_range_loop)]
pub fn mat_mul(ctx: &mut Ctx, a: &Matrix, b: &Matrix) -> Res<Matrix> {
    let d = a.len();
    ctx.allocate((d * d) as u64)?;
    let mut out = Vec::with_capacity(d);
    for row in a {
        let mut r = Vec::with_capacity(d);
        for j in 0..d {
            let mut s = zero(ctx)?;
            for k in 0..d {
                if !r_is_zero(ctx, &row[k])? && !r_is_zero(ctx, &b[k][j])? {
                    let p = r_multiply(ctx, &row[k], &b[k][j])?;
                    s = r_add(ctx, &s, &p)?;
                }
            }
            r.push(s);
        }
        out.push(r);
    }
    Ok(out)
}

fn linear(ctx: &mut Ctx, ms: &[Matrix], cs: &[Rational]) -> Res<Matrix> {
    let d = ms[0].len();
    let mut out = Vec::with_capacity(d);
    for i in 0..d {
        let mut row = Vec::with_capacity(d);
        for j in 0..ms[0][i].len() {
            let mut s = zero(ctx)?;
            for (k, m) in ms.iter().enumerate() {
                let p = r_multiply(ctx, &cs[k], &m[i][j])?;
                s = r_add(ctx, &s, &p)?;
            }
            row.push(s);
        }
        out.push(row);
    }
    Ok(out)
}

/// The trace (`trace`).
pub fn trace(ctx: &mut Ctx, a: &Matrix) -> Res<Rational> {
    let mut s = zero(ctx)?;
    for (i, row) in a.iter().enumerate() {
        s = r_add(ctx, &s, &row[i])?;
    }
    Ok(s)
}

fn trace_product(ctx: &mut Ctx, a: &Matrix, b: &Matrix) -> Res<Rational> {
    let mut s = zero(ctx)?;
    for i in 0..a.len() {
        for k in 0..a.len() {
            if !r_is_zero(ctx, &a[i][k])? && !r_is_zero(ctx, &b[k][i])? {
                let p = r_multiply(ctx, &a[i][k], &b[k][i])?;
                s = r_add(ctx, &s, &p)?;
            }
        }
    }
    Ok(s)
}

/// det(T·I − M) by Bareiss determinants at T = 0..D and Newton interpolation (`charpoly`).
pub fn charpoly(ctx: &mut Ctx, m: &Matrix) -> Res<Vec<Rational>> {
    let d = m.len();
    let mut xs: Vec<Rational> = Vec::with_capacity(d + 1);
    let mut ys: Vec<Rational> = Vec::with_capacity(d + 1);
    for k in 0..=d {
        ctx.tick(1)?;
        let t = rational(ctx, BigInt::from(k as u64), BigInt::ONE)?;
        let mut shifted = Vec::with_capacity(d);
        for (i, row) in m.iter().enumerate() {
            let mut r = Vec::with_capacity(row.len());
            for (j, v) in row.iter().enumerate() {
                r.push(if i == j {
                    r_subtract(ctx, &t, v)?
                } else {
                    r_negate(ctx, v)?
                });
            }
            shifted.push(r);
        }
        xs.push(t);
        ys.push(determinant(ctx, &shifted)?);
    }
    let mut c = ys;
    for j in 1..xs.len() {
        for i in (j..xs.len()).rev() {
            let num = r_subtract(ctx, &c[i], &c[i - 1])?;
            let den = r_subtract(ctx, &xs[i], &xs[i - j])?;
            c[i] = r_divide(ctx, &num, &den)?;
        }
    }
    let mut out = poly::constant::<QQ>(ctx, c[c.len() - 1].clone())?;
    for i in (0..c.len() - 1).rev() {
        let lo = r_negate(ctx, &xs[i])?;
        let hi = one(ctx)?;
        let linear = poly::make::<QQ>(ctx, vec![lo, hi])?;
        let p = poly::mul::<QQ>(ctx, &out, &linear)?;
        let k = poly::constant::<QQ>(ctx, c[i].clone())?;
        out = poly::add::<QQ>(ctx, &p, &k)?;
    }
    Ok(out)
}

/// Rank and signature of a symmetric rational matrix (congruence diagonalization, Sylvester's law): (rank, positive,
/// negative) (`rankSignature`).
#[allow(clippy::needless_range_loop)]
pub fn rank_signature(ctx: &mut Ctx, h: &Matrix) -> Res<(usize, usize, usize)> {
    let mut a = h.clone();
    let d = a.len();
    let (mut positive, mut negative) = (0, 0);
    for k in 0..d {
        ctx.tick(1)?;
        let mut p = None;
        for i in k..d {
            if !r_is_zero(ctx, &a[i][i])? {
                p = Some(i);
                break;
            }
        }
        let p = match p {
            Some(p) => p,
            None => {
                // No nonzero diagonal: add row/column j to i where A[i][j] ≠ 0 (2·A[i][j] appears on the diagonal).
                let mut found = None;
                'search: for i in k..d {
                    for j in i + 1..d {
                        if !r_is_zero(ctx, &a[i][j])? {
                            found = Some((i, j));
                            break 'search;
                        }
                    }
                }
                let Some((i, j)) = found else {
                    break;
                };
                for c in 0..d {
                    a[i][c] = r_add(ctx, &a[i][c], &a[j][c])?;
                }
                for r in 0..d {
                    a[r][i] = r_add(ctx, &a[r][i], &a[r][j])?;
                }
                i
            }
        };
        a.swap(k, p);
        for row in a.iter_mut() {
            row.swap(k, p);
        }
        let dk = a[k][k].clone();
        if dk.num.is_positive() {
            positive += 1;
        } else {
            negative += 1;
        }
        for i in k + 1..d {
            if r_is_zero(ctx, &a[i][k])? {
                continue;
            }
            let f = r_divide(ctx, &a[i][k], &dk)?;
            for j in k..d {
                let m = r_multiply(ctx, &f, &a[k][j])?;
                a[i][j] = r_subtract(ctx, &a[i][j], &m)?;
            }
            for r in k..d {
                let m = r_multiply(ctx, &f, &a[r][k])?;
                a[r][i] = r_subtract(ctx, &a[r][i], &m)?;
            }
        }
    }
    Ok((positive + negative, positive, negative))
}

fn identity(ctx: &mut Ctx, d: usize) -> Res<Matrix> {
    let mut m = Vec::with_capacity(d);
    for i in 0..d {
        let mut row = Vec::with_capacity(d);
        for j in 0..d {
            row.push(if i == j { one(ctx)? } else { zero(ctx)? });
        }
        m.push(row);
    }
    Ok(m)
}

/// The matrices of multiplication by each basis monomial, and the Hermite form (`hermite`).
pub fn hermite(ctx: &mut Ctx, q: &Quotient, vars: &[Matrix]) -> Res<Matrix> {
    let d = q.basis.len();
    let mut mono = Vec::with_capacity(d);
    for b in &q.basis {
        let mut m = identity(ctx, d)?;
        for (v, k) in b.iter().enumerate() {
            for _ in 0..*k {
                m = mat_mul(ctx, &m, &vars[v])?;
            }
        }
        mono.push(m);
    }
    let mut out = Vec::with_capacity(d);
    for a in &mono {
        let mut row = Vec::with_capacity(d);
        for b in &mono {
            row.push(trace_product(ctx, a, b)?);
        }
        out.push(row);
    }
    Ok(out)
}

/// The monic square-free part (`squareFreePart`).
pub fn square_free_part(ctx: &mut Ctx, f: &[Rational]) -> Res<Vec<Rational>> {
    let df = poly::derivative::<QQ>(ctx, f)?;
    let g = gcd_q(ctx, f, &df)?;
    let s = exact_quotient::<QQ>(ctx, f, &g)?;
    ctx.tick(1)?;
    let lc = poly::leading(&s)?;
    poly::divide_scalar::<QQ>(ctx, &s, &lc)
}

/// All distinct roots (real only over ℝ) of a nonzero polynomial over ℚ (`rootsOf`). Over ℝ only the real roots
/// are isolated (W2e step 5, decision 97).
pub fn roots_of(store: &mut ExpressionStore, f: &[Rational], domain: EvaluationDomain) -> Res<Vec<ExactValue>> {
    let mut out = Vec::new();
    store.ctx.tick(1)?;
    if poly::degree(f) <= 0 {
        return Ok(out);
    }
    for (factor, _) in measured!("iso_factor", store.ctx, factor_q(&mut store.ctx, f))?.factors {
        for r in catalog_roots(store, &factor, domain)? {
            out.push(normalize_value(r));
        }
    }
    Ok(out)
}

/// The catalog's roots of an irreducible factor: all of them over ℂ, the real ones alone over ℝ.
fn catalog_roots(store: &mut ExpressionStore, factor: &[BigInt], domain: EvaluationDomain) -> Res<Vec<RootOf>> {
    if domain == EvaluationDomain::Complex {
        store.roots.roots(&mut store.ctx, factor)
    } else {
        store.roots.real_roots(&mut store.ctx, factor)
    }
}

// ---- certified disks ----

/// A disk holding 1/z for every z in the disk, or `None` when the disk may contain 0.
pub fn disk_inverse(ctx: &mut Ctx, d: &Disk) -> Res<Option<Disk>> {
    // |1/z − 1/c| ≤ r/(|c|(|c| − r)) with |c| bounded below by max(|re|, |im|).
    let are = r_abs(ctx, &d.re)?;
    let aim = r_abs(ctx, &d.im)?;
    let low = if r_compare(ctx, &are, &aim)? == Ordering::Greater {
        r_abs(ctx, &d.re)?
    } else {
        r_abs(ctx, &d.im)?
    };
    if r_compare(ctx, &low, &d.r)? != Ordering::Greater {
        return Ok(None);
    }
    let a = r_multiply(ctx, &d.re, &d.re)?;
    let b = r_multiply(ctx, &d.im, &d.im)?;
    let n2 = r_add(ctx, &a, &b)?;
    let re = r_divide(ctx, &d.re, &n2)?;
    let nim = r_negate(ctx, &d.im)?;
    let im = r_divide(ctx, &nim, &n2)?;
    let gap = r_subtract(ctx, &low, &d.r)?;
    let m = r_multiply(ctx, &low, &gap)?;
    let r = r_divide(ctx, &d.r, &m)?;
    Ok(Some(Disk { re, im, r }))
}

/// A disk holding f(z) for every z in the disk (`diskPoly`).
pub fn disk_poly(ctx: &mut Ctx, f: &[Rational], z: &Disk) -> Res<Disk> {
    let zero = zero(ctx)?;
    let mut acc = Disk {
        re: f.last().cloned().unwrap_or_else(|| zero.clone()),
        im: zero.clone(),
        r: zero.clone(),
    };
    for i in (0..f.len().saturating_sub(1)).rev() {
        let m = disk_multiply(ctx, &acc, z)?;
        let c = Disk {
            re: f[i].clone(),
            im: zero.clone(),
            r: zero.clone(),
        };
        acc = disk_add(ctx, &m, &c)?;
    }
    Ok(acc)
}

/// W2e step 2: a disk holding f(z) for every z in the disk, by Horner's scheme in fixed point with units of 2^−`w`,
/// each rounding absorbed into the radius (as `algebraic_coefficients::disk_value` does for its sign decisions). Exact
/// disk arithmetic lets the centre's size grow with every step of Horner's scheme; here it stays near `w` bits.
pub fn disk_poly_fixed(ctx: &mut Ctx, f: &[Rational], z: &Disk, w: u64) -> Res<Disk> {
    let unit = BigInt::ONE.shl(w);
    let two = BigInt::from(2);
    let fixed = |ctx: &mut Ctx, q: &Rational| -> Res<(BigInt, BigInt)> {
        let n = imul(ctx, &q.num, &unit)?;
        let exact = q.den.is_one();
        Ok((floor_div(&n, &q.den), if exact { BigInt::ZERO } else { BigInt::ONE }))
    };
    let (xr, _) = fixed(ctx, &z.re)?;
    let (xi, _) = fixed(ctx, &z.im)?;
    let xrad = &ceil_div(&imul(ctx, &z.r.num, &unit)?, &z.r.den) + &two;
    let xs = &xr.abs() + &xi.abs();
    let Some(last) = f.last() else {
        return Ok(Disk {
            re: zero(ctx)?,
            im: zero(ctx)?,
            r: zero(ctx)?,
        });
    };
    let (mut re, mut rad) = fixed(ctx, last)?;
    let mut im = BigInt::ZERO;
    for c in f[..f.len() - 1].iter().rev() {
        ctx.tick(1)?;
        let (cr, crad) = fixed(ctx, c)?;
        let p1 = imul(ctx, &re, &xr)?;
        let p2 = imul(ctx, &im, &xi)?;
        let nre = floor_div(&(&p1 - &p2), &unit);
        let p1 = imul(ctx, &re, &xi)?;
        let p2 = imul(ctx, &im, &xr)?;
        let nim = floor_div(&(&p1 + &p2), &unit);
        let size = &re.abs() + &im.abs();
        let t1 = imul(ctx, &size, &xrad)?;
        let t2 = imul(ctx, &xs, &rad)?;
        let t3 = imul(ctx, &rad, &xrad)?;
        let nrad = &ceil_div(&(&(&t1 + &t2) + &t3), &unit) + &two;
        re = &nre + &cr;
        im = nim;
        rad = &nrad + &crad;
    }
    Ok(Disk {
        re: r_dyadic(ctx, &re, w)?,
        im: r_dyadic(ctx, &im, w)?,
        r: r_dyadic(ctx, &rad, w)?,
    })
}

/// Whether two disks may meet (their bounding squares do) (`meets`).
pub fn meets(ctx: &mut Ctx, a: &Disk, b: &Disk) -> Res<bool> {
    let d = r_subtract(ctx, &a.re, &b.re)?;
    let d = r_abs(ctx, &d)?;
    let s = r_add(ctx, &a.r, &b.r)?;
    if r_compare(ctx, &d, &s)? == Ordering::Greater {
        return Ok(false);
    }
    let d = r_subtract(ctx, &a.im, &b.im)?;
    let d = r_abs(ctx, &d)?;
    let s = r_add(ctx, &a.r, &b.r)?;
    Ok(r_compare(ctx, &d, &s)? != Ordering::Greater)
}

/// The rational univariate representation for `rank` distinct solutions: a separating element t = Σ cᵥ·xᵥ (the first
/// of cᵥ = aᵛ, a = 0, 1, … whose square-free characteristic polynomial f has degree `rank`), f, and g(q) = g_q, so
/// that each coordinate is xᵥ = g(Mᵥ)(t)/g(None)(t) at the roots of f.
pub struct Univariate {
    /// f.
    pub f: Vec<Rational>,
    /// The separating element's coefficients.
    pub cs: Vec<Rational>,
    powers: Vec<Matrix>,
    rank: usize,
}

impl Univariate {
    /// g_q, or g₁ for `None`.
    pub fn g(&self, ctx: &mut Ctx, qm: Option<&Matrix>) -> Res<Vec<Rational>> {
        let n = self.rank;
        let mut tr = Vec::with_capacity(self.powers.len());
        for p in &self.powers {
            tr.push(match qm {
                Some(q) => trace_product(ctx, q, p)?,
                None => trace(ctx, p)?,
            });
        }
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            out.push(zero(ctx)?);
        }
        let a = &self.f;
        for i in 0..n {
            let mut j = 0;
            while j + i < n {
                let m = r_multiply(ctx, &tr[i], &a[i + j + 1])?;
                out[j] = r_add(ctx, &out[j], &m)?;
                j += 1;
            }
        }
        poly::make::<QQ>(ctx, out)
    }
}

/// The rational univariate representation (`univariate`).
pub fn univariate(ctx: &mut Ctx, vars: &[Matrix], rank: usize) -> Res<Univariate> {
    let mut a: u64 = 0;
    let (mt, f, chosen) = loop {
        ctx.tick(1)?;
        let mut cs = Vec::with_capacity(vars.len());
        for v in 0..vars.len() {
            cs.push(rational(ctx, BigInt::from(a).pow(v as u64), BigInt::ONE)?);
        }
        let m = linear(ctx, vars, &cs)?;
        let chi = charpoly(ctx, &m)?;
        let sf = square_free_part(ctx, &chi)?;
        ctx.tick(1)?;
        if poly::degree(&sf) == rank as isize {
            break (m, sf, cs);
        }
        a += 1;
    };
    // Traces Tr(q·tⁱ) for i < N via powers of M_t.
    let mut powers = vec![identity(ctx, vars[0].len())?];
    for i in 1..rank {
        let p = mat_mul(ctx, &powers[i - 1], &mt)?;
        powers.push(p);
    }
    Ok(Univariate {
        f,
        cs: chosen,
        powers,
        rank,
    })
}

/// All solutions, projected, and the counts of distinct complex and real solutions.
pub struct ZeroDimResult {
    /// The points.
    pub points: Vec<Point>,
    /// Distinct complex solutions.
    pub complex_count: usize,
    /// Distinct real solutions.
    pub real_count: i64,
    /// W2e step 2: the representation the points came from, proven, for the verifier to check (decision 79); `None`
    /// on the route over ℚ.
    pub claim: Option<RurClaim>,
}

/// All solutions of a zero-dimensional system (over ℝ: the real ones), projected to the first `keep` coordinates
/// (later ones are auxiliary) (`zeroDimensionalPoints`). `inputs` generate the ideal of `q`.
/// W2d profile section (feature `profile` only): the work of `zero_dimensional_points`.
pub fn zero_dimensional_points(
    store: &mut ExpressionStore,
    q: &Quotient,
    inputs: &[Poly],
    domain: EvaluationDomain,
    keep: usize,
) -> Res<ZeroDimResult> {
    #[cfg(feature = "profile")]
    crate::core::profile::open();
    let start = store.ctx.usage().0;
    let r = zero_dimensional_points_profiled(store, q, inputs, domain, keep);
    #[cfg(feature = "profile")]
    crate::core::profile::close("zero_dim_points", store.ctx.usage().0 - start);
    let _ = start;
    r
}

fn zero_dimensional_points_profiled(
    store: &mut ExpressionStore,
    q: &Quotient,
    inputs: &[Poly],
    domain: EvaluationDomain,
    keep: usize,
) -> Res<ZeroDimResult> {
    // W2e Gate 0 sections (feature `profile` only): each step of the points, apart from the verifier's own.
    #[cfg(feature = "profile")]
    note_quotient("solver", q);
    // W2e step 2: in shape position, the representation is rebuilt from primes and proven (spec §8.6, decision 80).
    let claim = measured!("zd_modular", store.ctx, modular_rur(&mut store.ctx, q, inputs, keep))?;
    if let Some(claim) = claim {
        return shape_points(store, claim, domain, keep);
    }
    let n = q.n;
    let vars = measured!("zd_multiplication", store.ctx, {
        (|| -> Res<Vec<Matrix>> {
            let mut vars = Vec::with_capacity(n);
            for v in 0..n {
                let unit: Vec<u64> = (0..n).map(|i| u64::from(i == v)).collect();
                vars.push(multiplication(&mut store.ctx, q, &unit)?);
            }
            Ok(vars)
        })()
    })?;
    let h = measured!("zd_hermite", store.ctx, hermite(&mut store.ctx, q, &vars))?;
    let (rank, positive, negative) = measured!("zd_signature", store.ctx, rank_signature(&mut store.ctx, &h))?;
    let real_count = positive as i64 - negative as i64;
    #[cfg(feature = "profile")]
    note_forms(&vars, &h, rank, real_count);
    if rank == 0 || (domain == EvaluationDomain::Real && real_count == 0) {
        return Ok(ZeroDimResult {
            points: Vec::new(),
            complex_count: rank,
            real_count,
            claim: None,
        });
    }
    let (u, g1, gv) = measured!("zd_rur", store.ctx, {
        (|| -> Res<_> {
            let u = univariate(&mut store.ctx, &vars, rank)?;
            let g1 = u.g(&mut store.ctx, None)?;
            let mut gv = Vec::with_capacity(keep);
            for m in &vars[..keep] {
                gv.push(u.g(&mut store.ctx, Some(m))?);
            }
            Ok((u, g1, gv))
        })()
    })?;
    #[cfg(feature = "profile")]
    {
        use crate::core::profile::{bits, systems_note};
        systems_note("eliminant_degree", u.f.len().saturating_sub(1) as u64);
        systems_note("eliminant_bits", bits(&u.f));
        systems_note("rur_bits", bits(g1.iter().chain(gv.iter().flatten())));
    }
    let mut candidates = Vec::with_capacity(keep);
    for m in &vars[..keep] {
        let sf = measured!("zd_eliminant", store.ctx, {
            (|| -> Res<Vec<Rational>> {
                let chi = charpoly(&mut store.ctx, m)?;
                square_free_part(&mut store.ctx, &chi)
            })()
        })?;
        // Over ℝ each coordinate gᵥ(τ)/g₁(τ) of a real τ is real (W2e step 5).
        candidates.push(measured!(
            "zd_eliminant_roots",
            store.ctx,
            roots_of(store, &sf, domain)
        )?);
    }
    let taus = measured!("zd_roots", store.ctx, roots_of(store, &u.f, domain))?;
    let points = measured!("zd_match", store.ctx, match_points(store, &taus, &candidates, &g1, &gv))?;
    Ok(ZeroDimResult {
        points,
        complex_count: rank,
        real_count,
        claim: None,
    })
}

/// The points of a proven representation: the roots of f (over ℝ, the real ones), each coordinate the root of its
/// eliminant that gᵥ(τ)/g₁(τ) singles out.
fn shape_points(
    store: &mut ExpressionStore,
    claim: RurClaim,
    domain: EvaluationDomain,
    keep: usize,
) -> Res<ZeroDimResult> {
    let complex_count = claim.f.len().saturating_sub(1);
    let (taus, real) = measured!("zd_roots", store.ctx, roots_counted(store, &claim.f, domain))?;
    let real_count = real as i64;
    if domain == EvaluationDomain::Real && real_count == 0 {
        return Ok(ZeroDimResult {
            points: Vec::new(),
            complex_count,
            real_count,
            claim: Some(claim),
        });
    }
    let mut candidates = Vec::with_capacity(keep);
    for chi in &claim.eliminants[..keep] {
        // Over ℝ each coordinate gᵥ(τ)/g₁(τ) of a real τ is real (W2e step 5).
        candidates.push(measured!(
            "zd_eliminant_roots",
            store.ctx,
            roots_of(store, chi, domain)
        )?);
    }
    let points = measured!(
        "zd_match",
        store.ctx,
        match_points(store, &taus, &candidates, &claim.g1, &claim.g[..keep])
    )?;
    Ok(ZeroDimResult {
        points,
        complex_count,
        real_count,
        claim: Some(claim),
    })
}

/// The roots of f (real only over ℝ), and how many of all its roots are real. Over ℝ only the real roots are
/// isolated (W2e step 5, decision 97).
fn roots_counted(
    store: &mut ExpressionStore,
    f: &[Rational],
    domain: EvaluationDomain,
) -> Res<(Vec<ExactValue>, usize)> {
    let mut out = Vec::new();
    let mut real = 0;
    store.ctx.tick(1)?;
    if poly::degree(f) <= 0 {
        return Ok((out, real));
    }
    for (factor, _) in measured!("iso_factor", store.ctx, factor_q(&mut store.ctx, f))?.factors {
        for r in catalog_roots(store, &factor, domain)? {
            let is_real = matches!(r, RootOf::Real(_));
            real += usize::from(is_real);
            if domain == EvaluationDomain::Complex || is_real {
                out.push(normalize_value(r));
            }
        }
    }
    Ok((out, real))
}

/// W2e step 2: the certified disks of fixed values at the widths 2⁻ᵇ (b = 16, 32, …), each refined once and kept,
/// so matching D points against the same roots refines each root once per width, not once per point.
pub struct Disks<'a> {
    values: &'a [ExactValue],
    levels: BTreeMap<u64, Vec<Disk>>,
}

impl<'a> Disks<'a> {
    /// No disk refined yet.
    pub fn new(values: &'a [ExactValue]) -> Disks<'a> {
        Disks {
            values,
            levels: BTreeMap::new(),
        }
    }

    /// Every value's disk at width `w` = 2^−`bits`.
    pub fn at(&mut self, ctx: &mut Ctx, bits: u64, w: &Rational) -> Res<&[Disk]> {
        if !self.levels.contains_key(&bits) {
            let mut out = Vec::with_capacity(self.values.len());
            for x in self.values {
                out.push(disk_of(ctx, x, w)?);
            }
            self.levels.insert(bits, out);
        }
        Ok(&self.levels[&bits])
    }
}

/// W2e step 2: a root τ of f, with its disk and the disk of 1/g₁(τ) at each width, computed once per width and
/// shared by every coordinate.
pub struct AtRoot<'a> {
    tau: &'a ExactValue,
    g1: &'a [Rational],
    levels: BTreeMap<u64, (Disk, Option<Disk>)>,
}

impl<'a> AtRoot<'a> {
    /// Nothing computed yet.
    pub fn new(tau: &'a ExactValue, g1: &'a [Rational]) -> AtRoot<'a> {
        AtRoot {
            tau,
            g1,
            levels: BTreeMap::new(),
        }
    }

    /// A disk holding gᵥ(τ)/g₁(τ) at width `w` = 2^−`bits`, or `None` while the disk of g₁(τ) may hold 0.
    pub fn value(&mut self, ctx: &mut Ctx, bits: u64, w: &Rational, gv: &[Rational]) -> Res<Option<Disk>> {
        // Twice the width's bits: fixed point works in absolute units, and g₁(τ) is small where roots cluster.
        let fixed = 2 * bits + 16 + u64::from(usize::BITS - self.g1.len().leading_zeros());
        if !self.levels.contains_key(&bits) {
            let z = disk_of(ctx, self.tau, w)?;
            let at = disk_poly_fixed(ctx, self.g1, &z, fixed)?;
            let inverse = disk_inverse(ctx, &at)?;
            self.levels.insert(bits, (z, inverse));
        }
        let (z, inverse) = &self.levels[&bits];
        let Some(inverse) = inverse else {
            return Ok(None);
        };
        let num = disk_poly_fixed(ctx, gv, z, fixed)?;
        Ok(Some(disk_multiply(ctx, &num, inverse)?))
    }
}

/// Each root τ's point: per coordinate, the one eliminant root whose certified disk meets gᵥ(τ)/g₁(τ)'s.
fn match_points(
    store: &mut ExpressionStore,
    taus: &[ExactValue],
    candidates: &[Vec<ExactValue>],
    g1: &[Rational],
    gv: &[Vec<Rational>],
) -> Res<Vec<Vec<PointValue>>> {
    let keep = gv.len();
    let mut disks: Vec<Disks> = candidates.iter().map(|c| Disks::new(c)).collect();
    let mut points = Vec::new();
    for tau in taus {
        let mut at = AtRoot::new(tau, g1);
        let mut point: Vec<PointValue> = Vec::with_capacity(keep);
        for v in 0..keep {
            let mut bits: u64 = 16;
            let chosen = loop {
                store.ctx.tick(1)?;
                let ctx = &mut store.ctx;
                let w = rational(ctx, BigInt::ONE, BigInt::ONE.shl(bits))?;
                let level = bits;
                bits *= 2;
                let Some(value) = at.value(ctx, level, &w, &gv[v])? else {
                    continue;
                };
                let mut hits = Vec::new();
                for (i, dc) in disks[v].at(ctx, level, &w)?.iter().enumerate() {
                    if meets(ctx, dc, &value)? {
                        hits.push(i);
                    }
                }
                demand(
                    !hits.is_empty(),
                    Code::VerificationFailed,
                    "a coordinate matches no root of its eliminant",
                )?;
                if hits.len() == 1 {
                    break candidates[v][hits[0]].clone();
                }
            };
            point.push(match chosen {
                ExactValue::Algebraic(_) => {
                    measured!("zd_forms", store.ctx, attach_form(store, &PointValue::from(chosen)))?
                }
                ExactValue::Rational(_) => PointValue::from(chosen),
            });
        }
        points.push(point);
    }
    Ok(points)
}
