// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L44 (PORT4 G15c): the producer of [`crate::alg_fq_class`]'s chains, on the certificate's own reduced curve and
//! divisor, by linear algebra over F_q (owner decisions 21–24 of 2026-12-14; Hess's reduction along A = r·(x)∞, its
//! Riemann–Roch spaces as kernels).
//!
//! - A space {f′ ∈ L(s·(x)∞) : f′·yₖ ∈ T (finite), u^e·f′·zₖ ∈ T∞ (infinity)}: the unknowns are f′'s coordinates on
//!   L(s·(x)∞)'s basis xʲηᵢ (j ≤ s − δᵢ); each condition is a remainder (or a coefficient of a negative power of u),
//!   linear in them; the first kernel vector is taken.
//! - The start: g = f′/h₊ ∈ L(A + D⁺ − D⁻) with h₊ = det I(D⁺) ∈ I(D⁺) (f′·I(D⁺) ⊆ h₊·I(D⁻), u^(deg h₊ + r)·f′·I∞(D⁺) ⊆
//!   I∞(D⁻)); X = A + D⁺ + div g has ideals g·I(D⁺) and u^r·g·I∞(D⁺); E₁ = X − D⁻ is the colon (X : D⁻), computed in
//!   O/X over F_q (it contains X).
//! - A step: P = Eₐ·E_b, h = det I(P); g = f′/h ∈ L(Eₐ + E_b − A) (f′·I(P) ⊆ h·O, u^(deg h − r)·f′·I∞(P) ⊆ O_∞); E_c
//!   has ideals g·I(P) and u^(−r)·g·I∞(P). No ideal is inverted.
//! - N by double-and-add from the top bit; the end by [`end_of`].

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_fq_class::{
    ClassChain, ClassIdeal, End, Function, Series, Source, evaluation, finite_remainder, function_at_infinity,
    infinity_rows, local_exponents, local_product, local_remainder, series_inverse, series_mul, series_sub,
};
use crate::alg_katz::{FMat, FP, Reduced, row_times, table_product};
use crate::alg_matrix::{Inversion, invert};
use crate::alg_places::{E, Mat};
use crate::alg_residue_divisors::Component;
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, IntegralDomain, Ring};
use crate::fq::FqE;
use crate::fq_lattice::FqFraction;
use crate::integer::{iadd, imul, iquot, irem};
use crate::linear::{LinearSystem, Outcome, solve_linear_system};
use crate::poly::PolyRing;
use crate::poly::divide;
use crate::poly_module::module_hermite;
use crate::rational::Rational;

const FAIL: Code = Code::VerificationFailed;

// ---- Bases, products and the end. ----

/// The upper-triangular basis over F_q\[x\] of the rows' span (the Hermite form, G2b).
pub fn finite_basis(ctx: &mut Ctx, red: &Reduced<'_>, rows: &FMat) -> Res<FMat> {
    let n = red.n;
    let h = module_hermite(ctx, &red.x, rows, n, None)?;
    demand(
        h.pivots.len() == n && h.pivots.iter().enumerate().all(|(i, p)| i == *p),
        FAIL,
        "an ideal of full rank",
    )?;
    Ok(h.reduced[..n].to_vec())
}

/// The upper-triangular basis with diagonal u^dᵢ of the rows' span over F_q\[u\]_(u), modulo u^p (p above Σ dᵢ).
pub fn local_basis(ctx: &mut Ctx, red: &Reduced<'_>, rows: &[Vec<Series>], p: usize) -> Res<FMat> {
    let n = red.n;
    let f = &red.reducer.field;
    let mut a: Vec<Vec<Series>> = rows
        .iter()
        .map(|row| {
            row.iter()
                .map(|s| {
                    let mut s: Series = s.iter().take(p).cloned().collect();
                    s.resize(p, f.zero());
                    s
                })
                .collect()
        })
        .collect();
    let mut exponents = Vec::with_capacity(n);
    for col in 0..n {
        let mut best: Option<(usize, usize)> = None;
        for (i, row) in a.iter().enumerate().skip(col) {
            if let Some(v) = row[col].iter().position(|c| !f.is_zero(c))
                && best.is_none_or(|(_, b)| v < b)
            {
                best = Some((i, v));
            }
        }
        let Some((i, v)) = best else {
            return fail(FAIL, "an ideal of full rank at infinity");
        };
        a.swap(col, i);
        let mut unit: Series = a[col][col][v..].to_vec();
        unit.resize(p, f.zero());
        let inv = series_inverse(ctx, f, &unit, p)?;
        for e in a[col].iter_mut() {
            *e = series_mul(ctx, f, e, &inv, p)?;
        }
        let pivot = a[col].clone();
        for (k, row) in a.iter_mut().enumerate() {
            if k == col {
                continue;
            }
            let mut q: Series = row[col][v..].to_vec();
            if q.iter().all(|c| f.is_zero(c)) {
                continue;
            }
            q.resize(p, f.zero());
            for (e, b) in row.iter_mut().zip(&pivot) {
                let t = series_mul(ctx, f, &q, b, p)?;
                series_sub(ctx, f, e, &t)?;
            }
        }
        exponents.push(v);
    }
    demand(
        a[n..]
            .iter()
            .all(|row| row.iter().all(|s| s.iter().all(|c| f.is_zero(c)))),
        FAIL,
        "dependent rows vanish at infinity",
    )?;
    let total: usize = exponents.iter().sum();
    demand(total < p, FAIL, "enough precision at infinity")?;
    // Entries modulo u^(Σ dᵢ) (the ideal contains u^(Σ dᵢ)·O_∞), each diagonal exactly u^dᵢ.
    let mut out = Vec::with_capacity(n);
    for (i, row) in a[..n].iter().enumerate() {
        let mut line = Vec::with_capacity(n);
        for (j, s) in row.iter().enumerate() {
            let mut c = s.clone();
            if i == j {
                c = vec![f.zero(); exponents[i] + 1];
                c[exponents[i]] = f.one();
            } else {
                c.truncate(total);
            }
            line.push(red.u.ring.make(ctx, c)?);
        }
        out.push(line);
    }
    Ok(out)
}

/// The product of two ideals (producer); `p` above the product's degree.
pub fn product_ideal(ctx: &mut Ctx, red: &Reduced<'_>, a: &ClassIdeal, b: &ClassIdeal, p: usize) -> Res<Pair> {
    let f = &red.reducer.field;
    let mut fin = Vec::with_capacity(red.n * red.n);
    for x in &a.finite {
        for y in &b.finite {
            fin.push(table_product(ctx, &red.x, &red.eta, x, y)?);
        }
    }
    let ra = infinity_rows(f, a, p);
    let rb = infinity_rows(f, b, p);
    let mut inf = Vec::with_capacity(red.n * red.n);
    for x in &ra {
        for y in &rb {
            inf.push(local_product(ctx, red, x, y, p)?);
        }
    }
    Ok((finite_basis(ctx, red, &fin)?, local_basis(ctx, red, &inf, p)?))
}

/// The end of a chain at E_N (producer): a kernel vector, else a full-rank witness.
pub fn end_of(ctx: &mut Ctx, red: &Reduced<'_>, anchor: u64, ideal: &ClassIdeal) -> Res<End> {
    let f = &red.reducer.field;
    let matrix = evaluation(ctx, red, anchor, ideal)?;
    let columns = matrix.first().map_or(0, Vec::len);
    let system = LinearSystem {
        columns,
        matrix: matrix.clone(),
        rhs: vec![f.zero(); matrix.len()],
    };
    let Outcome::Consistent { nullspace, .. } = solve_linear_system(ctx, f, &system)?.outcome else {
        return fail(FAIL, "a homogeneous system");
    };
    if let Some(h) = nullspace.into_iter().next() {
        return Ok(End::Principal(h));
    }
    // Rows adding rank, greedily; then the minor's inverse.
    let mut rows = Vec::with_capacity(columns);
    let mut reduced: Vec<(usize, Vec<FqE>)> = Vec::new();
    for (r, row) in matrix.iter().enumerate() {
        if rows.len() == columns {
            break;
        }
        let mut v = row.clone();
        for (pivot, b) in &reduced {
            if f.is_zero(&v[*pivot]) {
                continue;
            }
            let c = f.exact_divide(ctx, &v[*pivot], &b[*pivot])?;
            for (x, y) in v.iter_mut().zip(b) {
                let t = f.mul(ctx, &c, y)?;
                *x = f.sub(ctx, x, &t)?;
            }
        }
        if let Some(pivot) = v.iter().position(|c| !f.is_zero(c)) {
            reduced.push((pivot, v));
            rows.push(r);
        }
    }
    demand(rows.len() == columns, FAIL, "full column rank")?;
    let minor: Vec<Vec<FqE>> = rows.iter().map(|&r| matrix[r].clone()).collect();
    let Inversion::Inverse { inverse, .. } = invert(ctx, f, &minor)? else {
        return fail(FAIL, "an invertible minor");
    };
    Ok(End::Empty { rows, inverse })
}

// ---- Components. ----

fn identity(red: &Reduced<'_>, infinity: bool) -> FMat {
    let r = if infinity { &red.u.ring } else { &red.x };
    (0..red.n)
        .map(|a| (0..red.n).map(|b| if a == b { r.one() } else { r.zero() }).collect())
        .collect()
}

/// The rational value of an element of a C′ of degree one.
fn rational_of(red: &Reduced<'_>, v: &E) -> Res<Rational> {
    let p = red.reducer.target.representative(v)?;
    match p.coefficients() {
        [] => Ok(Rational::zero()),
        [Alg::Base(q)] => Ok(q.clone()),
        _ => fail(FAIL, "C′ of degree one"),
    }
}

fn modp(ctx: &mut Ctx, v: &BigInt, p: &BigInt) -> Res<u64> {
    let r = irem(ctx, v, p)?;
    let r = if r.is_negative() { iadd(ctx, &r, p)? } else { r };
    r.to_u64().ok_or_else(|| crate::execution::Error {
        code: FAIL,
        reason: "a residue modulo p".into(),
    })
}

/// p-adic saturation (module docs): rows of integers whose Z₍ₚ₎-span becomes V ∩ Z₍ₚ₎ᴺ, V their Q-span.
fn saturate(ctx: &mut Ctx, p: u64, rows: &mut Vec<Vec<BigInt>>) -> Res<()> {
    let pb = BigInt::from(p);
    loop {
        rows.retain(|r| r.iter().any(|v| !v.is_zero()));
        for row in rows.iter_mut() {
            loop {
                let mut all = true;
                for v in row.iter() {
                    if !irem(ctx, v, &pb)?.is_zero() {
                        all = false;
                        break;
                    }
                }
                if !all {
                    break;
                }
                for v in row.iter_mut() {
                    *v = iquot(ctx, v, &pb)?;
                }
            }
        }
        let mut reduced = Vec::with_capacity(rows.len());
        for row in rows.iter() {
            reduced.push(row.iter().map(|v| modp(ctx, v, &pb)).collect::<Res<Vec<u64>>>()?);
        }
        let inv = |a: u64| -> u64 {
            let (mut r, mut e, mut b) = (1u64, p - 2, a % p);
            while e > 0 {
                if e & 1 == 1 {
                    r = r * b % p;
                }
                b = b * b % p;
                e >>= 1;
            }
            r
        };
        let mut basis: Vec<(usize, Vec<u64>, Vec<u64>)> = Vec::new();
        let mut dependency = None;
        for (j, rv) in reduced.iter().enumerate() {
            let mut v = rv.clone();
            let mut combo = vec![0u64; rows.len()];
            combo[j] = 1;
            for (pivot, bv, bc) in &basis {
                if v[*pivot] == 0 {
                    continue;
                }
                let c = v[*pivot] * inv(bv[*pivot]) % p;
                for (x, y) in v.iter_mut().zip(bv) {
                    *x = (*x + p - c * y % p) % p;
                }
                for (x, y) in combo.iter_mut().zip(bc) {
                    *x = (*x + p - c * y % p) % p;
                }
            }
            match v.iter().position(|x| *x != 0) {
                Some(pivot) => basis.push((pivot, v, combo)),
                None => {
                    dependency = Some((j, combo));
                    break;
                }
            }
        }
        let Some((j, combo)) = dependency else {
            return Ok(());
        };
        let mut w = vec![BigInt::ZERO; rows[j].len()];
        for (row, c) in rows.iter().zip(&combo) {
            if *c == 0 {
                continue;
            }
            let cb = BigInt::from(*c);
            for (x, y) in w.iter_mut().zip(row) {
                let t = imul(ctx, &cb, y)?;
                *x = iadd(ctx, x, &t)?;
            }
        }
        for x in w.iter_mut() {
            let r = irem(ctx, x, &pb)?;
            demand(r.is_zero(), FAIL, "a dependency modulo p")?;
            *x = iquot(ctx, x, &pb)?;
        }
        rows[j] = w;
    }
}

/// Integral rows ℓ = U·B of a component's ideal whose reductions span its specialization (producer). Over C′ = Q:
/// with d = det B (u^degree at infinity), I ⊇ d·O, and I/d·O is saturated p-adically in O/d·O ≅ Qᴺ; the
/// saturated rows and d·O generate I ∩ A over Z₍ₚ₎\[x\]; their reductions' Hermite form, its transformation lifted,
/// gives ℓ. Over a larger C′, G15b's basis itself.
fn lifts(ctx: &mut Ctx, red: &Reduced<'_>, comp: &Component) -> Res<(Mat, Mat)> {
    let n = red.n;
    let r = &red.reducer;
    let target = r.target;
    let variable = if comp.infinity { "u" } else { "x" };
    let ring = PolyRing::new(target, variable)?;
    let b = &comp.ideal.basis;
    let unit: Mat = (0..n)
        .map(|i| (0..n).map(|j| if i == j { ring.one() } else { ring.zero() }).collect())
        .collect();
    if target.modulus()?.degree() > 1 {
        return Ok((b.clone(), unit));
    }
    let cf = crate::alg_curve::curve_field(&target, variable)?;
    let m: Vec<Vec<_>> = b
        .iter()
        .map(|row| row.iter().map(|q| cf.from_poly(q.clone())).collect())
        .collect();
    let Some((inverse, det)) = crate::alg_matrix::invert_determinant(ctx, &cf, &m)? else {
        return fail(FAIL, "a component's basis of full rank");
    };
    let d = if comp.infinity {
        ring.monomial(ctx, target.one(), comp.degree)?
    } else {
        demand(det.denominator().degree() == 0, FAIL, "a polynomial determinant")?;
        crate::poly::monic(ctx, &ring, det.numerator())?
    };
    let k = d.degree() as usize;
    let mut rows: Vec<Vec<BigInt>> = Vec::new();
    for bi in b {
        for t in 0..k {
            let mono = ring.monomial(ctx, target.one(), t)?;
            let mut values = Vec::with_capacity(n * k);
            for q in bi {
                let shifted = ring.mul(ctx, &mono, q)?;
                let rem = divide(ctx, &ring, &shifted, &d)?.remainder;
                for c in 0..k {
                    values.push(match rem.coefficients().get(c) {
                        Some(v) => rational_of(red, v)?,
                        None => Rational::zero(),
                    });
                }
            }
            let mut l = BigInt::from(1u64);
            for q in &values {
                let g = crate::integer::igcd(ctx, &l, q.denominator())?;
                let quotient = iquot(ctx, &l, &g)?;
                l = imul(ctx, &quotient, q.denominator())?;
            }
            let mut row = Vec::with_capacity(values.len());
            for q in &values {
                let t = imul(ctx, q.numerator(), &l)?;
                row.push(iquot(ctx, &t, q.denominator())?);
            }
            rows.push(row);
        }
    }
    saturate(ctx, r.prime.characteristic(), &mut rows)?;
    // Generators over C′: the saturated rows, then d·eᵢ.
    let mut gens: Mat = Vec::with_capacity(rows.len() + n);
    for row in &rows {
        let mut line = Vec::with_capacity(n);
        for j in 0..n {
            let mut cs = Vec::with_capacity(k);
            for c in 0..k {
                cs.push(target.rational(ctx, &Rational::integer(row[j * k + c].clone()))?);
            }
            line.push(ring.make(ctx, cs)?);
        }
        gens.push(line);
    }
    for i in 0..n {
        gens.push((0..n).map(|j| if i == j { d.clone() } else { ring.zero() }).collect());
    }
    let fr = if comp.infinity { &red.u.ring } else { &red.x };
    let reduced: FMat = gens
        .iter()
        .map(|row| row.iter().map(|q| r.target_poly(ctx, fr, q)).collect::<Res<Vec<_>>>())
        .collect::<Res<_>>()?;
    let h = module_hermite(ctx, fr, &reduced, n, None)?;
    demand(h.pivots.len() == n, FAIL, "a component's specialization of full rank")?;
    let mut lifted: Mat = Vec::with_capacity(n);
    for row in &h.transformation[..n] {
        let mut line = Vec::with_capacity(row.len());
        for q in row {
            let mut cs = Vec::with_capacity(q.coefficients().len());
            for c in q.coefficients() {
                let FqE::W(w) = c else {
                    return fail(FAIL, "F_q = F_p over C′ = Q");
                };
                cs.push(target.rational(ctx, &Rational::integer(BigInt::from(*w)))?);
            }
            line.push(ring.make(ctx, cs)?);
        }
        lifted.push(line);
    }
    let ell = crate::alg_katz::matrix_product(ctx, &ring, &lifted, &gens)?;
    let ef: Vec<Vec<_>> = ell
        .iter()
        .map(|row| row.iter().map(|q| cf.from_poly(q.clone())).collect())
        .collect();
    let u = crate::alg_katz::matrix_product(ctx, &cf, &ef, &inverse)?;
    let mut coefficients: Mat = Vec::with_capacity(n);
    for row in &u {
        let mut line = Vec::with_capacity(n);
        for v in row {
            demand(v.denominator().degree() == 0, FAIL, "the lifts in the ideal")?;
            let c = cf.ring.leading(v.denominator())?;
            let c = target.inverse(ctx, &c)?;
            line.push(ring.scale(ctx, v.numerator(), &c)?);
        }
        coefficients.push(line);
    }
    Ok((ell, coefficients))
}

/// A component's ideal at 𝔭: its lifts reduced into η (or x^(−δ)·η) and brought to triangular form.
pub fn component_ideal(ctx: &mut Ctx, red: &Reduced<'_>, comp: &Component, index: usize) -> Res<ClassIdeal> {
    let r = &red.reducer;
    let f = &r.field;
    let (ell, coefficients) = lifts(ctx, red, comp)?;
    let (finite, infinity) = if !comp.infinity {
        let mut rows = Vec::with_capacity(red.n);
        for row in &ell {
            let reduced = row
                .iter()
                .map(|p| r.target_poly(ctx, &red.x, p))
                .collect::<Res<Vec<_>>>()?;
            rows.push(row_times(ctx, &red.x, &reduced, &red.to_eta)?);
        }
        (finite_basis(ctx, red, &rows)?, identity(red, true))
    } else {
        let p = comp.degree + 1;
        let mut rows = Vec::with_capacity(red.n);
        for row in &ell {
            let reduced = row
                .iter()
                .map(|q| r.target_poly(ctx, &red.u.ring, q))
                .collect::<Res<Vec<_>>>()?;
            let fr: Vec<FqFraction> = reduced.into_iter().map(|q| red.u.from_poly(q)).collect();
            let local = row_times(ctx, &red.u, &fr, &red.to_local)?;
            rows.push(
                local
                    .iter()
                    .map(|v| crate::alg_fq_class::fraction_series(ctx, f, v, p))
                    .collect::<Res<Vec<_>>>()?,
            );
        }
        (identity(red, false), local_basis(ctx, red, &rows, p)?)
    };
    Ok(ClassIdeal {
        finite,
        infinity,
        source: Source::Component {
            index,
            lifts: ell,
            coefficients,
        },
    })
}

// ---- Spaces as kernels. ----

/// The conditions on f′ (module docs).
struct Conditions<'c> {
    finite: &'c [Vec<FP>],
    finite_target: &'c FMat,
    infinity: &'c [Vec<Series>],
    shift: i64,
    infinity_target: &'c FMat,
}

fn degree(ideal: &FMat) -> usize {
    ideal
        .iter()
        .enumerate()
        .map(|(i, row)| row[i].degree().max(0) as usize)
        .sum()
}

/// The first nonzero f′ ∈ L(s·(x)∞) under the conditions, as η-coordinates.
fn solve_space(ctx: &mut Ctx, red: &Reduced<'_>, s: i64, c: &Conditions<'_>) -> Res<Vec<FP>> {
    let n = red.n;
    let f = &red.reducer.field;
    let x = &red.x;
    let exponents = local_exponents(f, c.infinity_target, n)?;
    let target_p: usize = exponents.iter().sum();
    let mut basis = Vec::new();
    for (i, w) in red.weights.iter().enumerate() {
        let w = *w as i64;
        if w > s {
            continue;
        }
        for j in 0..=(s - w) as usize {
            basis.push((i, j));
        }
    }
    demand(!basis.is_empty(), FAIL, "a nonempty ambient space")?;
    // The most negative exponent any column reaches at infinity.
    let low = c.shift - s;
    let mut columns: Vec<Vec<FqE>> = Vec::with_capacity(basis.len());
    for &(i, j) in &basis {
        let mut col = Vec::new();
        let mut v = vec![x.zero(); n];
        let mut cs = vec![f.zero(); j + 1];
        cs[j] = f.one();
        v[i] = x.make(ctx, cs)?;
        for y in c.finite {
            let p = table_product(ctx, x, &red.eta, &v, y)?;
            let rem = finite_remainder(ctx, x, c.finite_target, &p)?;
            for (t, row) in c.finite_target.iter().enumerate() {
                let d = row[t].degree() as usize;
                for k in 0..d {
                    col.push(rem[t].coefficients().get(k).cloned().unwrap_or_else(|| f.zero()));
                }
            }
        }
        // xʲηᵢ = u^(−j−δᵢ)·(x^(−δᵢ)ηᵢ); times u^shift.
        let e = c.shift - j as i64 - red.weights[i] as i64;
        let len = (target_p as i64 - e).max(1) as usize;
        for z in c.infinity {
            let mut unit = vec![vec![f.zero(); len]; n];
            unit[i][0] = f.one();
            let prod = local_product(ctx, red, &unit, z, len)?;
            // Coefficients of negative powers (from `low` up), then the remainder of the rest.
            let mut shifted = Vec::with_capacity(n);
            for series in &prod {
                for t in low..0 {
                    let k = t - e;
                    col.push(if k >= 0 && (k as usize) < series.len() {
                        series[k as usize].clone()
                    } else {
                        f.zero()
                    });
                }
                let mut out = vec![f.zero(); target_p.max(1)];
                for (k, v) in series.iter().enumerate() {
                    let t = k as i64 + e;
                    if t >= 0 && (t as usize) < out.len() {
                        out[t as usize] = v.clone();
                    }
                }
                shifted.push(out);
            }
            if target_p > 0 {
                let rem = local_remainder(ctx, f, c.infinity_target, &exponents, &shifted)?;
                for (t, d) in exponents.iter().enumerate() {
                    col.extend(rem[t][..*d].iter().cloned());
                }
            }
        }
        columns.push(col);
    }
    let rows = columns.first().map_or(0, Vec::len);
    let matrix: Vec<Vec<FqE>> = (0..rows)
        .map(|r| columns.iter().map(|c| c[r].clone()).collect())
        .collect();
    let system = LinearSystem {
        columns: basis.len(),
        matrix,
        rhs: vec![f.zero(); rows],
    };
    let Outcome::Consistent { nullspace, .. } = solve_linear_system(ctx, f, &system)?.outcome else {
        return fail(FAIL, "a homogeneous system");
    };
    let Some(v) = nullspace.into_iter().next() else {
        return fail(FAIL, "a nonzero Riemann–Roch space");
    };
    let mut out = vec![vec![f.zero(); 1]; n];
    for ((i, j), c) in basis.iter().zip(&v) {
        if out[*i].len() <= *j {
            out[*i].resize(j + 1, f.zero());
        }
        out[*i][*j] = c.clone();
    }
    out.into_iter().map(|cs| x.make(ctx, cs)).collect()
}

/// u^k·g·z for every row z of an ideal at infinity, as series to precision p.
fn scaled_rows(
    ctx: &mut Ctx,
    red: &Reduced<'_>,
    g: &Function,
    k: i64,
    ideal: &ClassIdeal,
    p: usize,
) -> Res<Vec<Vec<Series>>> {
    let f = &red.reducer.field;
    let floor = {
        let dd = g.denominator.degree() as i64;
        g.numerators
            .iter()
            .zip(&red.weights)
            .filter(|(q, _)| !q.is_zero())
            .map(|(q, w)| dd - q.degree() as i64 - *w as i64)
            .min()
            .unwrap_or(0)
    };
    let shift = k + floor;
    let len = (p as i64 - shift).max(1) as usize;
    let (v, gs) = function_at_infinity(ctx, red, g, len)?;
    demand(v == floor, FAIL, "g's valuation at infinity")?;
    let rows = infinity_rows(f, ideal, len);
    let mut out = Vec::with_capacity(rows.len());
    for z in &rows {
        let prod = local_product(ctx, red, &gs, z, len)?;
        let mut line = Vec::with_capacity(red.n);
        for series in &prod {
            let mut s = vec![f.zero(); p];
            for (t, c) in series.iter().enumerate() {
                let e = t as i64 + shift;
                if e < 0 {
                    demand(f.is_zero(c), FAIL, "u^k·g·Y in O_∞")?;
                } else if (e as usize) < p {
                    s[e as usize] = c.clone();
                }
            }
            line.push(s);
        }
        out.push(line);
    }
    Ok(out)
}

/// g·y/1 for the finite rows of an ideal: (f′·y)/h, exactly.
fn divided_rows(ctx: &mut Ctx, red: &Reduced<'_>, g: &Function, ideal: &ClassIdeal) -> Res<FMat> {
    let x = &red.x;
    let mut out = Vec::with_capacity(red.n);
    for y in &ideal.finite {
        let p = table_product(ctx, x, &red.eta, &g.numerators, y)?;
        let mut row = Vec::with_capacity(red.n);
        for c in &p {
            let q = divide(ctx, x, c, &g.denominator)?;
            demand(q.remainder.is_zero(), FAIL, "g·Y polynomial")?;
            row.push(q.quotient);
        }
        out.push(row);
    }
    Ok(out)
}

/// (X : J) = {y ∈ O : y·J ⊆ X} on both charts, computed in O/X over F_q (the colon contains X).
fn colon(ctx: &mut Ctx, red: &Reduced<'_>, x_ideal: &ClassIdeal, j: &ClassIdeal) -> Res<Pair> {
    let n = red.n;
    let f = &red.reducer.field;
    let x = &red.x;
    // Finite: unknown y = Σ a·xᵗeᵢ (t < deg of the i-th diagonal).
    let mut slots = Vec::new();
    for (i, row) in x_ideal.finite.iter().enumerate() {
        for t in 0..row[i].degree() as usize {
            slots.push((i, t));
        }
    }
    let mut columns = Vec::with_capacity(slots.len());
    for &(i, t) in &slots {
        let mut v = vec![x.zero(); n];
        let mut cs = vec![f.zero(); t + 1];
        cs[t] = f.one();
        v[i] = x.make(ctx, cs)?;
        let mut col = Vec::new();
        for y in &j.finite {
            let p = table_product(ctx, x, &red.eta, &v, y)?;
            let rem = finite_remainder(ctx, x, &x_ideal.finite, &p)?;
            for (s, row) in x_ideal.finite.iter().enumerate() {
                for k in 0..row[s].degree() as usize {
                    col.push(rem[s].coefficients().get(k).cloned().unwrap_or_else(|| f.zero()));
                }
            }
        }
        columns.push(col);
    }
    let mut gens: FMat = x_ideal.finite.clone();
    for k in kernel(ctx, red, &columns, slots.len())? {
        let mut v = vec![vec![f.zero(); 1]; n];
        for ((i, t), c) in slots.iter().zip(&k) {
            if v[*i].len() <= *t {
                v[*i].resize(t + 1, f.zero());
            }
            v[*i][*t] = c.clone();
        }
        gens.push(v.into_iter().map(|cs| x.make(ctx, cs)).collect::<Res<Vec<_>>>()?);
    }
    let fin = finite_basis(ctx, red, &gens)?;
    // Infinity: unknown y = Σ a·uᵗ·(x^(−δ)η)ᵢ (t < dᵢ).
    let exponents = local_exponents(f, &x_ideal.infinity, n)?;
    let p: usize = exponents.iter().sum();
    let mut slots = Vec::new();
    for (i, d) in exponents.iter().enumerate() {
        for t in 0..*d {
            slots.push((i, t));
        }
    }
    let jrows = infinity_rows(f, j, p.max(1));
    let mut columns = Vec::with_capacity(slots.len());
    for &(i, t) in &slots {
        let mut v = vec![vec![f.zero(); p.max(1)]; n];
        v[i][t] = f.one();
        let mut col = Vec::new();
        for z in &jrows {
            let prod = local_product(ctx, red, &v, z, p.max(1))?;
            let rem = local_remainder(ctx, f, &x_ideal.infinity, &exponents, &prod)?;
            for (s, d) in exponents.iter().enumerate() {
                col.extend(rem[s][..*d].iter().cloned());
            }
        }
        columns.push(col);
    }
    let mut rows = infinity_rows(f, x_ideal, p + 1);
    for k in kernel(ctx, red, &columns, slots.len())? {
        let mut v = vec![vec![f.zero(); p + 1]; n];
        for ((i, t), c) in slots.iter().zip(&k) {
            v[*i][*t] = c.clone();
        }
        rows.push(v);
    }
    let inf = local_basis(ctx, red, &rows, p + 1)?;
    Ok((fin, inf))
}

/// A basis of the kernel of the matrix whose columns are given (`unknowns` of them).
fn kernel(ctx: &mut Ctx, red: &Reduced<'_>, columns: &[Vec<FqE>], unknowns: usize) -> Res<Vec<Vec<FqE>>> {
    let f = &red.reducer.field;
    if unknowns == 0 {
        return Ok(Vec::new());
    }
    let rows = columns.first().map_or(0, Vec::len);
    let matrix: Vec<Vec<FqE>> = (0..rows)
        .map(|r| columns.iter().map(|c| c[r].clone()).collect())
        .collect();
    let system = LinearSystem {
        columns: unknowns,
        matrix,
        rhs: vec![f.zero(); rows],
    };
    let Outcome::Consistent { nullspace, .. } = solve_linear_system(ctx, f, &system)?.outcome else {
        return fail(FAIL, "a homogeneous system");
    };
    Ok(nullspace)
}

fn diagonal_product(ctx: &mut Ctx, red: &Reduced<'_>, basis: &FMat) -> Res<FP> {
    let mut h = red.x.one();
    for (i, row) in basis.iter().enumerate() {
        h = red.x.mul(ctx, &h, &row[i])?;
    }
    Ok(h)
}

fn local_degree(ideal: &ClassIdeal) -> usize {
    ideal
        .infinity
        .iter()
        .enumerate()
        .map(|(i, row)| row[i].degree().max(0) as usize)
        .sum()
}

/// An ideal's two bases.
type Pair = (FMat, FMat);

/// The start (module docs): f₀ and E₁ (from X = E₁·D⁻).
fn start(
    ctx: &mut Ctx,
    red: &Reduced<'_>,
    anchor: u64,
    positive: &ClassIdeal,
    negative: &ClassIdeal,
) -> Res<(Function, Pair)> {
    let h = diagonal_product(ctx, red, &positive.finite)?;
    let target: FMat = negative
        .finite
        .iter()
        .map(|row| row.iter().map(|p| red.x.mul(ctx, p, &h)).collect::<Res<Vec<_>>>())
        .collect::<Res<_>>()?;
    let shift = h.degree() as i64 + anchor as i64;
    let p = local_degree(positive) + 1;
    let gens = infinity_rows(&red.reducer.field, positive, p + shift.max(0) as usize + 1);
    let s = shift + local_degree(positive) as i64;
    let numerators = solve_space(
        ctx,
        red,
        s,
        &Conditions {
            finite: &positive.finite,
            finite_target: &target,
            infinity: &gens,
            shift,
            infinity_target: &negative.infinity,
        },
    )?;
    let g = Function {
        numerators,
        denominator: h,
    };
    let rows = divided_rows(ctx, red, &g, positive)?;
    let fin = finite_basis(ctx, red, &rows)?;
    let total = anchor as usize * red.n + degree(&positive.finite) + local_degree(positive) + 1;
    let rows = scaled_rows(ctx, red, &g, anchor as i64, positive, total)?;
    let inf = local_basis(ctx, red, &rows, total)?;
    let joined = ClassIdeal {
        finite: fin.clone(),
        infinity: inf.clone(),
        source: Source::Start,
    };
    let e1 = colon(ctx, red, &joined, negative)?;
    Ok((g, e1))
}

/// A step: g and E_c's ideals from Eₐ and E_b (module docs).
fn step(ctx: &mut Ctx, red: &Reduced<'_>, anchor: u64, a: &ClassIdeal, b: &ClassIdeal) -> Res<(Function, FMat, FMat)> {
    let nr = anchor as usize * red.n;
    let (pf, pi) = product_ideal(ctx, red, a, b, 2 * nr + 1)?;
    let p = ClassIdeal {
        finite: pf,
        infinity: pi,
        source: Source::Start,
    };
    let h = diagonal_product(ctx, red, &p.finite)?;
    let target: FMat = (0..red.n)
        .map(|i| {
            (0..red.n)
                .map(|j| if i == j { h.clone() } else { red.x.zero() })
                .collect()
        })
        .collect();
    let shift = h.degree() as i64 - anchor as i64;
    let s = shift + local_degree(&p) as i64;
    let gens = infinity_rows(
        &red.reducer.field,
        &p,
        (local_degree(&p) as i64 + s.max(0) + 2) as usize,
    );
    let unit = identity(red, true);
    let numerators = solve_space(
        ctx,
        red,
        s,
        &Conditions {
            finite: &p.finite,
            finite_target: &target,
            infinity: &gens,
            shift,
            infinity_target: &unit,
        },
    )?;
    let g = Function {
        numerators,
        denominator: h,
    };
    let rows = divided_rows(ctx, red, &g, &p)?;
    let fin = finite_basis(ctx, red, &rows)?;
    let rows = scaled_rows(ctx, red, &g, -(anchor as i64), &p, nr + 1)?;
    let inf = local_basis(ctx, red, &rows, nr + 1)?;
    Ok((g, fin, inf))
}

fn fold_products(
    ctx: &mut Ctx,
    red: &Reduced<'_>,
    ideals: &mut Vec<ClassIdeal>,
    parts: &[(usize, usize)],
    degrees: &[usize],
) -> Res<usize> {
    let mut current: Option<(usize, usize)> = None;
    for &(index, count) in parts {
        for _ in 0..count {
            current = Some(match current {
                None => (index, degrees[index]),
                Some((c, d)) => {
                    let p = d + degrees[index] + 1;
                    let (fin, inf) = product_ideal(ctx, red, &ideals[c], &ideals[index], p)?;
                    ideals.push(ClassIdeal {
                        finite: fin,
                        infinity: inf,
                        source: Source::Product(c, index),
                    });
                    (ideals.len() - 1, p - 1)
                }
            });
        }
    }
    let Some((c, _)) = current else {
        return fail(FAIL, "a nonzero part of the divisor");
    };
    Ok(c)
}

/// A chain from D̄ = Σ counts·components to N·D̄ with its end (producer).
pub fn certify_chain(
    ctx: &mut Ctx,
    red: &Reduced<'_>,
    components: &[Component],
    counts: &[BigInt],
    anchor: u64,
    multiplier: &BigInt,
) -> Res<ClassChain> {
    ctx.producer("certify_chain")?;
    demand(multiplier.is_positive(), FAIL, "a positive multiplier")?;
    let mut ideals = Vec::new();
    let mut index = vec![usize::MAX; components.len()];
    let mut degrees = Vec::new();
    for (c, (comp, k)) in components.iter().zip(counts).enumerate() {
        if k.is_zero() {
            continue;
        }
        ideals.push(component_ideal(ctx, red, comp, c)?);
        degrees.push(comp.degree);
        index[c] = ideals.len() - 1;
    }
    let mut positive_parts = Vec::new();
    let mut negative_parts = Vec::new();
    for (c, k) in counts.iter().enumerate() {
        let magnitude = if k.is_negative() { (-k).to_u64() } else { k.to_u64() };
        let Some(count) = magnitude else {
            return fail(Code::Unsupported, "a component count above 2^64");
        };
        if k.is_positive() {
            positive_parts.push((index[c], count as usize));
        } else if k.is_negative() {
            negative_parts.push((index[c], count as usize));
        }
    }
    let mut all_degrees: Vec<usize> = degrees.clone();
    all_degrees.resize(ideals.len(), 0);
    let positive = fold_products(ctx, red, &mut ideals, &positive_parts, &all_degrees)?;
    let mut all_degrees: Vec<usize> = degrees.clone();
    all_degrees.resize(ideals.len(), 0);
    let negative = fold_products(ctx, red, &mut ideals, &negative_parts, &all_degrees)?;
    let (opening, (e1f, e1i)) = start(ctx, red, anchor, &ideals[positive], &ideals[negative])?;
    ideals.push(ClassIdeal {
        finite: e1f,
        infinity: e1i,
        source: Source::Start,
    });
    let first = ideals.len() - 1;
    let nr = anchor as usize * red.n;
    let deg_negative: usize = negative_parts
        .iter()
        .map(|(i, c)| degrees.get(*i).copied().unwrap_or(0) * c)
        .sum();
    let (jf, ji) = product_ideal(ctx, red, &ideals[first], &ideals[negative], nr + deg_negative + 2)?;
    ideals.push(ClassIdeal {
        finite: jf,
        infinity: ji,
        source: Source::Product(first, negative),
    });
    let joined = ideals.len() - 1;
    let mut bits = crate::fq_poly::exponent_bits(ctx, multiplier)?;
    bits.reverse();
    let mut current = first;
    for bit in bits.iter().skip(1) {
        let (g, fin, inf) = step(ctx, red, anchor, &ideals[current], &ideals[current])?;
        ideals.push(ClassIdeal {
            finite: fin,
            infinity: inf,
            source: Source::Step {
                left: current,
                right: current,
                function: g,
            },
        });
        current = ideals.len() - 1;
        if *bit {
            let (g, fin, inf) = step(ctx, red, anchor, &ideals[current], &ideals[first])?;
            ideals.push(ClassIdeal {
                finite: fin,
                infinity: inf,
                source: Source::Step {
                    left: current,
                    right: first,
                    function: g,
                },
            });
            current = ideals.len() - 1;
        }
    }
    let end = end_of(ctx, red, anchor, &ideals[current])?;
    Ok(ClassChain {
        anchor,
        ideals,
        positive,
        negative,
        joined,
        opening,
        last: current,
        end,
    })
}

#[cfg(test)]
mod tests;
