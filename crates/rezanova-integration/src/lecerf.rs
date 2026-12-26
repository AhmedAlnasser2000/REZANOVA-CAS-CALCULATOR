// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3: Lecerf's deterministic recombination over Q (PORT3 G1b). Bivariate (Lecerf 2010, AAECC 21, Sec. 1–3):
//! under (N) — F(x_0, 0) separable of degree deg_{x_0} F, F primitive in Q[z][x_0] — the monic irreducible factors of
//! F(x_0, 0) are lifted to precision z^(d_z + 1), and the reduced echelon basis of the kernel of the linear map D_F
//! (Prop. 1) gives the 0-1 vectors that recombine them into the irreducible factors over Q (Alg. 1 and 3).
//! Notation follows the paper with y = x_0 (the factored variable) and x = z (the one inner variable).
//!
//! Several inner variables (Lecerf 2007, J. Symb. Comput. 42, Sec. 1.2, Alg. 1): a linear change of variables
//! z_i → z_i + a_i x_0 + b_i reaches Hypothesis (H) — F monic in x_0 of degree its total degree d, F(x_0, 0)
//! separable — and the factors lifted to precision (z)^{2d} recombine by the reduced echelon solution basis of the
//! system D_σ, built from F̂_i ∂F_i/∂x_0 and F̂_i θF_i with the Euler operator θ = Σ z_i ∂/∂z_i (Lemma 3). The
//! factorizer tries Lecerf's line reduction first ([`crate::line`], his Alg. 2), which needs only precision
//! (z)^{deg + 1}; this (z)^{2d} recombination is its guaranteed last resort.

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, RationalField, Ring, ring_power};
use crate::linear::{LinearSystem, Outcome, solve_linear_system};
use crate::multivariate::{Mv, MvRing, Term, mv_content};
use crate::poly::Poly;
use crate::rational::Rational;
use crate::series::{derivative, hensel, inner_degree, inverse, mul_trunc, truncate};
use crate::sparse::{integral, partial_degrees};

/// One column of a recombination system: its entries keyed by part and monomial.
pub type Column = BTreeMap<(u8, Vec<u64>), Rational>;

/// The univariate step of the multivariate path: the monic irreducible factors over Q of an integer polynomial.
pub type Univariate<'a> = dyn FnMut(&mut Ctx, &[BigInt]) -> Res<Vec<Poly<Rational>>> + 'a;

/// The reduced echelon form of a family of vectors, without zero rows.
pub fn reduced_echelon(ctx: &mut Ctx, mut rows: Vec<Vec<Rational>>) -> Res<Vec<Vec<Rational>>> {
    let field = RationalField;
    let columns = rows.first().map_or(0, Vec::len);
    let mut rank = 0;
    for j in 0..columns {
        let Some(p) = (rank..rows.len()).find(|&i| !rows[i][j].is_zero()) else {
            continue;
        };
        rows.swap(rank, p);
        let inv = field.inverse(ctx, &rows[rank][j])?;
        for v in rows[rank].iter_mut() {
            *v = field.mul(ctx, v, &inv)?;
        }
        for i in 0..rows.len() {
            if i != rank && !rows[i][j].is_zero() {
                let factor = rows[i][j].clone();
                for k in 0..columns {
                    let t = field.mul(ctx, &factor, &rows[rank][k])?;
                    rows[i][k] = field.sub(ctx, &rows[i][k], &t)?;
                }
            }
        }
        rank += 1;
    }
    rows.truncate(rank);
    Ok(rows)
}

/// Division by a series monic in x_0 (its x_0-leading coefficient exactly one) modulo (z)^σ: `a = q·b + r`,
/// deg_{x_0} r < deg_{x_0} b.
fn divide_monic(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    a: &Mv<Rational>,
    b: &Mv<Rational>,
    sigma: u64,
) -> Res<(Mv<Rational>, Mv<Rational>)> {
    let db = ring.outer_degree(b)?;
    let (mut quotient, mut rest) = (ring.zero(), truncate(ctx, ring, a, sigma)?);
    while ring.outer_degree(&rest)? >= db {
        ctx.tick(1)?;
        let top = ring.outer_degree(&rest)?;
        let lead = ring.outer_leading(ctx, &rest)?;
        let term = ring.lift(ctx, &lead, (top - db) as u64)?;
        quotient = ring.add(ctx, &quotient, &term)?;
        let product = mul_trunc(ctx, ring, &term, b, sigma)?;
        rest = ring.sub(ctx, &rest, &product)?;
    }
    Ok((quotient, rest))
}

/// The bivariate recombination: the lifted factors, the system's rank, the reduced echelon basis of its kernel and
/// the irreducible factors (integral, primitive, positive leading term) in the basis' order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bivariate {
    /// The precision σ = d_z + 1.
    pub sigma: u64,
    /// The monic lifted factors F_1, …, F_s modulo z^σ.
    pub lifted: Vec<Mv<Rational>>,
    /// The rank of D_F: its kernel has dimension s − rank, the number of irreducible factors (Prop. 1).
    pub rank: usize,
    /// The reduced echelon basis μ_1, …, μ_r of the kernel.
    pub basis: Vec<Vec<Rational>>,
    /// The irreducible factors over Q.
    pub factors: Vec<Mv<Rational>>,
    /// rank(D_F) ≥ s − r: the checker's certificate (PORT4 G15a).
    pub witness: RankWitness,
}

/// rank M ≥ k for a matrix M: k rows and k columns whose minor has this inverse (PORT4 G15a: the checker multiplies,
/// it solves nothing).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RankWitness {
    /// The rows.
    pub rows: Vec<usize>,
    /// The columns.
    pub columns: Vec<usize>,
    /// The minor's inverse.
    pub inverse: Vec<Vec<Rational>>,
}

/// The matrix whose column i has the entries `images[i]` (rows by first occurrence of their keys).
fn columns_matrix<K: Ord + Clone>(ctx: &mut Ctx, images: &[BTreeMap<K, Rational>]) -> Res<Vec<Vec<Rational>>> {
    let s = images.len();
    let mut keys: BTreeMap<K, usize> = BTreeMap::new();
    for image in images {
        for k in image.keys() {
            let next = keys.len();
            keys.entry(k.clone()).or_insert(next);
        }
    }
    ctx.allocate((keys.len() * s) as u64)?;
    let mut matrix = vec![vec![Rational::zero(); s]; keys.len()];
    for (i, image) in images.iter().enumerate() {
        for (k, v) in image {
            matrix[keys[k]][i] = v.clone();
        }
    }
    Ok(matrix)
}

/// A rank witness of M for its rank (producer): Gaussian elimination keeps each pivot's original row.
pub fn rank_witness(ctx: &mut Ctx, matrix: &[Vec<Rational>]) -> Res<RankWitness> {
    let q = RationalField;
    let mut a: Vec<(usize, Vec<Rational>)> = matrix.iter().cloned().enumerate().collect();
    let columns = matrix.first().map_or(0, Vec::len);
    let (mut rows, mut cols) = (Vec::new(), Vec::new());
    for col in 0..columns {
        let rank = rows.len();
        let Some(p) = (rank..a.len()).find(|&i| !a[i].1[col].is_zero()) else {
            continue;
        };
        a.swap(rank, p);
        let inv = q.inverse(ctx, &a[rank].1[col])?;
        for k in rank + 1..a.len() {
            if a[k].1[col].is_zero() {
                continue;
            }
            let factor = q.mul(ctx, &a[k].1[col], &inv)?;
            for j in col..columns {
                let t = q.mul(ctx, &factor, &a[rank].1[j])?;
                a[k].1[j] = q.sub(ctx, &a[k].1[j], &t)?;
            }
        }
        rows.push(a[rank].0);
        cols.push(col);
    }
    let minor: Vec<Vec<Rational>> = rows
        .iter()
        .map(|&i| cols.iter().map(|&j| matrix[i][j].clone()).collect())
        .collect();
    let Some((inverse, _)) = crate::alg_matrix::invert_determinant(ctx, &q, &minor)? else {
        return fail(Code::VerificationFailed, "rank witness minor");
    };
    Ok(RankWitness {
        rows,
        columns: cols,
        inverse,
    })
}

/// Checks rank M ≥ k: distinct rows and columns, the minor times the inverse is the identity.
pub fn verify_rank(ctx: &mut Ctx, matrix: &[Vec<Rational>], k: usize, w: &RankWitness) -> Res<()> {
    let q = RationalField;
    let columns = matrix.first().map_or(0, Vec::len);
    let distinct = |v: &[usize], bound: usize| v.iter().enumerate().all(|(i, a)| *a < bound && !v[..i].contains(a));
    demand(
        w.rows.len() == k
            && w.columns.len() == k
            && w.inverse.len() == k
            && w.inverse.iter().all(|row| row.len() == k)
            && distinct(&w.rows, matrix.len())
            && distinct(&w.columns, columns),
        Code::VerificationFailed,
        "rank witness dimensions",
    )?;
    for (i, &r) in w.rows.iter().enumerate() {
        for j in 0..k {
            let mut acc = Rational::zero();
            for (l, &c) in w.columns.iter().enumerate() {
                let t = q.mul(ctx, &matrix[r][c], &w.inverse[l][j])?;
                acc = q.add(ctx, &acc, &t)?;
            }
            let expected = if i == j { Rational::one() } else { Rational::zero() };
            demand(acc == expected, Code::VerificationFailed, "rank witness inverse")?;
        }
    }
    Ok(())
}

/// The fixed parts of D̃ for one F.
struct Parts {
    dz: u64,
    big: u64,
    fy: Mv<Rational>,
    fx: Mv<Rational>,
    /// F_xy F_y − F_yy F_x.
    mixed: Mv<Rational>,
    /// c^{-1} modulo z^{3 d_z}.
    cinv: Mv<Rational>,
    /// c^{-1} F modulo z^{3 d_z}, monic in x_0.
    monic: Mv<Rational>,
}

fn parts(ctx: &mut Ctx, ring: &MvRing<RationalField>, f: &Mv<Rational>, c: &Mv<Rational>, dz: u64) -> Res<Parts> {
    let big = 3 * dz;
    let (fy, fx) = (derivative(ctx, ring, f, 0)?, derivative(ctx, ring, f, 1)?);
    let (fxy, fyy) = (derivative(ctx, ring, &fx, 0)?, derivative(ctx, ring, &fy, 0)?);
    let (a, b) = (ring.mul(ctx, &fxy, &fy)?, ring.mul(ctx, &fyy, &fx)?);
    let mixed = ring.sub(ctx, &a, &b)?;
    let cinv = inverse(ctx, ring, c, big)?;
    let monic = mul_trunc(ctx, ring, &cinv, f, big)?;
    Ok(Parts {
        dz,
        big,
        fy,
        fx,
        mixed,
        cinv,
        monic,
    })
}

/// D(G) = ([Q]_{2d}^{3d}, ⌈R⌉^{3d}) for D̃(G) = Q F + R in Q[[z]][x_0] (Lemma 3), keyed by part and monomial.
fn d_map(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    p: &Parts,
    g: &Mv<Rational>,
) -> Res<BTreeMap<(u8, Vec<u64>), Rational>> {
    let (gy, gx) = (derivative(ctx, ring, g, 0)?, derivative(ctx, ring, g, 1)?);
    let (a, b) = (ring.mul(ctx, &gx, &p.fy)?, ring.mul(ctx, &gy, &p.fx)?);
    let ab = ring.sub(ctx, &a, &b)?;
    let left = ring.mul(ctx, &ab, &p.fy)?;
    let right = ring.mul(ctx, &p.mixed, g)?;
    let tilde = ring.sub(ctx, &left, &right)?;
    let (quotient, remainder) = divide_monic(ctx, ring, &tilde, &p.monic, p.big)?;
    let quotient = mul_trunc(ctx, ring, &quotient, &p.cinv, p.big)?;
    let mut out = BTreeMap::new();
    for t in quotient.terms().iter().filter(|t| inner_degree(t) >= 2 * p.dz) {
        out.insert((0u8, t.powers.clone()), t.coefficient.clone());
    }
    for t in remainder.terms() {
        out.insert((1u8, t.powers.clone()), t.coefficient.clone());
    }
    Ok(out)
}

/// The reduced echelon basis of the kernel of the linear map whose column i has the entries `images[i]`.
pub fn kernel_basis<K: Ord + Clone>(
    ctx: &mut Ctx,
    images: &[BTreeMap<K, Rational>],
) -> Res<(usize, Vec<Vec<Rational>>)> {
    let s = images.len();
    let matrix = columns_matrix(ctx, images)?;
    let rows = matrix.len();
    let system = LinearSystem {
        columns: s,
        matrix,
        rhs: vec![Rational::zero(); rows],
    };
    let solution = solve_linear_system(ctx, &RationalField, &system)?;
    let rank = solution.pivots.len();
    let Outcome::Consistent { nullspace, .. } = solution.outcome else {
        return fail(Code::VerificationFailed, "homogeneous recombination system");
    };
    Ok((rank, reduced_echelon(ctx, nullspace)?))
}

/// Lecerf's Algorithm 3: the 0-1 vectors must partition the lifted factors; each recombined product, times the
/// leading coefficient and truncated, has the irreducible factor as its primitive part, and their product is F.
pub fn recover(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    f: &Mv<Rational>,
    c: &Mv<Rational>,
    lifted: &[Mv<Rational>],
    basis: &[Vec<Rational>],
    sigma: u64,
) -> Res<Vec<Mv<Rational>>> {
    if basis.len() == 1 {
        return Ok(vec![f.clone()]);
    }
    let mut covered = vec![false; lifted.len()];
    for mu in basis {
        demand(
            mu.len() == lifted.len(),
            Code::VerificationFailed,
            "recombination vector length",
        )?;
        for (j, v) in mu.iter().enumerate() {
            if v.is_zero() {
                continue;
            }
            demand(
                *v == Rational::one() && !covered[j],
                Code::VerificationFailed,
                "recombination partition",
            )?;
            covered[j] = true;
        }
    }
    demand(
        covered.iter().all(|&b| b),
        Code::VerificationFailed,
        "recombination partition",
    )?;
    let mut factors = Vec::with_capacity(basis.len());
    let mut product = ring.one();
    for mu in basis {
        let mut p = c.clone();
        for (j, v) in mu.iter().enumerate() {
            if !v.is_zero() {
                p = mul_trunc(ctx, ring, &p, &lifted[j], sigma)?;
            }
        }
        let (_, primitive) = mv_content(ctx, ring, &p)?;
        let (_, factor) = integral(ctx, ring, &primitive)?;
        product = ring.mul(ctx, &product, &factor)?;
        factors.push(factor);
    }
    demand(
        product == *f,
        Code::VerificationFailed,
        "recombined factors reconstruct the input",
    )?;
    Ok(factors)
}

/// Lecerf's deterministic bivariate factorization (Alg. 1, 3 and 4 after the shift) of an integral primitive
/// F ∈ Q[x_0, z] (arity 2) under (N), given the monic irreducible factors over Q of F(x_0, 0).
pub fn bivariate(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    f: &Mv<Rational>,
    seeds: &[Poly<Rational>],
) -> Res<Bivariate> {
    demand(ring.arity == 2, Code::InvalidInput, "bivariate recombination arity")?;
    let dz = partial_degrees(ctx, 2, f)?[1];
    let sigma = dz + 1;
    let lc = ring.outer_leading(ctx, f)?;
    let c = ring.lift(ctx, &lc, 0)?;
    let cinv = inverse(ctx, ring, &c, sigma)?;
    let target = mul_trunc(ctx, ring, &cinv, f, sigma)?;
    let lifted = hensel(ctx, ring, &target, seeds, sigma)?;
    let images = bivariate_system(ctx, ring, f, &c, &lifted, dz)?;
    let (rank, basis) = kernel_basis(ctx, &images)?;
    let factors = recover(ctx, ring, f, &c, &lifted, &basis, sigma)?;
    let matrix = columns_matrix(ctx, &images)?;
    let witness = rank_witness(ctx, &matrix)?;
    Ok(Bivariate {
        sigma,
        lifted,
        rank,
        basis,
        factors,
        witness,
    })
}

/// The columns D(G_1), …, D(G_s) of D_F for stored lifted factors (Alg. 1, steps 1–3).
fn bivariate_system(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    f: &Mv<Rational>,
    c: &Mv<Rational>,
    lifted: &[Mv<Rational>],
    dz: u64,
) -> Res<Vec<Column>> {
    let sigma = dz + 1;
    let p = parts(ctx, ring, f, c, dz)?;
    let mut images = Vec::with_capacity(lifted.len());
    for i in 0..lifted.len() {
        let mut hat = c.clone();
        for (j, fj) in lifted.iter().enumerate() {
            if j != i {
                hat = mul_trunc(ctx, ring, &hat, fj, sigma)?;
            }
        }
        let di = derivative(ctx, ring, &lifted[i], 0)?;
        let g = mul_trunc(ctx, ring, &hat, &di, sigma)?;
        images.push(d_map(ctx, ring, &p, &g)?);
    }
    Ok(images)
}

/// Checks stored lifts: each monic in x_0 of its seed's degree, equal to its seed at z = 0 and truncated below σ,
/// and `c·Π F_j ≡ f` modulo (z)^σ. Hensel's lemma makes such lifts unique, so they are the analytic factors.
fn check_lifts(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    f: &Mv<Rational>,
    c: &Mv<Rational>,
    seeds: &[Poly<Rational>],
    lifted: &[Mv<Rational>],
    sigma: u64,
) -> Res<()> {
    demand(
        lifted.len() == seeds.len() && !seeds.is_empty(),
        Code::VerificationFailed,
        "lift coverage",
    )?;
    let lower = ring.lower()?;
    let mut product = c.clone();
    for (l, seed) in lifted.iter().zip(seeds) {
        demand(
            ring.outer_degree(l)? == seed.degree() as i64,
            Code::VerificationFailed,
            "lift degree",
        )?;
        demand(
            ring.outer_leading(ctx, l)? == lower.one(),
            Code::VerificationFailed,
            "lift monic",
        )?;
        demand(
            l.terms().iter().all(|t| inner_degree(t) < sigma),
            Code::VerificationFailed,
            "lift precision",
        )?;
        let at_zero = truncate(ctx, ring, l, 1)?;
        demand(
            at_zero == crate::series::embed(ctx, ring, seed)?,
            Code::VerificationFailed,
            "lift seed",
        )?;
        product = mul_trunc(ctx, ring, &product, l, sigma)?;
    }
    demand(
        product == truncate(ctx, ring, f, sigma)?,
        Code::VerificationFailed,
        "lifted product",
    )
}

/// Verifies that an integral primitive F ∈ Q[x_0, z] satisfying (N) has exactly `count` irreducible factors over
/// Q, given `count` nonconstant factors whose product is F: the stored lifts of the monic irreducible factors
/// (`seeds`) of F(x_0, 0) are checked, then D_F is rebuilt from them and its kernel, of dimension the number of
/// irreducible factors (Prop. 1), must have dimension `count`. With a rank witness, rank D_F ≥ s − count is checked
/// by one product and nothing is solved (the given factors make the kernel at least `count`); without one, the
/// kernel is computed (PORT3). Nothing is searched or lifted again. F must have positive degree in z (a z-free F is a
/// degenerate line, which the line checker refuses first).
pub fn verify_bivariate(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    f: &Mv<Rational>,
    seeds: &[Poly<Rational>],
    lifted: &[Mv<Rational>],
    count: usize,
    witness: Option<&RankWitness>,
) -> Res<()> {
    demand(ring.arity == 2, Code::VerificationFailed, "bivariate certificate arity")?;
    let dz = partial_degrees(ctx, 2, f)?[1];
    demand(dz >= 1, Code::VerificationFailed, "bivariate certificate inner degree")?;
    let lc = ring.outer_leading(ctx, f)?;
    let c = ring.lift(ctx, &lc, 0)?;
    check_lifts(ctx, ring, f, &c, seeds, lifted, dz + 1)?;
    let images = bivariate_system(ctx, ring, f, &c, lifted, dz)?;
    if let Some(w) = witness {
        let matrix = columns_matrix(ctx, &images)?;
        demand(
            lifted.len() >= count,
            Code::VerificationFailed,
            "recombination kernel dimension",
        )?;
        return verify_rank(ctx, &matrix, lifted.len() - count, w);
    }
    let (_, basis) = kernel_basis(ctx, &images)?;
    demand(
        basis.len() == count,
        Code::VerificationFailed,
        "recombination kernel dimension",
    )
}

/// The multivariate recombination after the change of variables z_i → z_i + a_i x_0 + b_i.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Multivariate {
    /// The coefficients a_1, …, a_n.
    pub slopes: Vec<BigInt>,
    /// The shifts b_1, …, b_n.
    pub shifts: Vec<BigInt>,
    /// The total degree d; the precision is σ = 2d.
    pub degree: u64,
    /// The monic lifted factors modulo (z)^σ of the transformed polynomial made monic.
    pub lifted: Vec<Mv<Rational>>,
    /// The rank of D_σ: its solution space has dimension s − rank, the number of irreducible factors (Lemma 3).
    pub rank: usize,
    /// The reduced echelon solution basis.
    pub basis: Vec<Vec<Rational>>,
    /// The irreducible factors over Q, in the original variables.
    pub factors: Vec<Mv<Rational>>,
    /// rank D_σ ≥ s − (the number of factors): the checker's certificate (9A G2a, as PORT4 G15a's bivariate one).
    pub witness: RankWitness,
}

/// `p(x_0, z_1 + a_1 x_0 + b_1, …, z_n + a_n x_0 + b_n)`.
pub fn substitute(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    p: &Mv<Rational>,
    slopes: &[BigInt],
    shifts: &[BigInt],
) -> Res<Mv<Rational>> {
    demand(
        slopes.len() + 1 == ring.arity && shifts.len() + 1 == ring.arity,
        Code::InvalidInput,
        "linear change coordinates",
    )?;
    let mut images = Vec::with_capacity(slopes.len());
    for (i, (a, b)) in slopes.iter().zip(shifts).enumerate() {
        let mut terms = Vec::with_capacity(3);
        let mut z = vec![0; ring.arity];
        z[i + 1] = 1;
        terms.push(Term {
            powers: z,
            coefficient: Rational::one(),
        });
        let mut y = vec![0; ring.arity];
        y[0] = 1;
        terms.push(Term {
            powers: y,
            coefficient: Rational::integer(a.clone()),
        });
        terms.push(Term {
            powers: vec![0; ring.arity],
            coefficient: Rational::integer(b.clone()),
        });
        images.push(ring.make(ctx, terms)?);
    }
    let mut out = ring.zero();
    for t in p.terms() {
        let mut y = vec![0; ring.arity];
        y[0] = t.powers[0];
        let mut term = ring.make(
            ctx,
            vec![Term {
                powers: y,
                coefficient: t.coefficient.clone(),
            }],
        )?;
        for (i, image) in images.iter().enumerate() {
            let power = ring_power(ctx, ring, image, t.powers[i + 1])?;
            term = ring.mul(ctx, &term, &power)?;
        }
        out = ring.add(ctx, &out, &term)?;
    }
    Ok(out)
}

/// The total degree, and the coefficient of x_0^d after the change of slopes `a`: the top homogeneous part at
/// (1, a_1, …, a_n).
pub fn top_coefficient(ctx: &mut Ctx, p: &Mv<Rational>, slopes: &[BigInt]) -> Res<(u64, Rational)> {
    let d = p
        .terms()
        .iter()
        .map(|t| t.powers.iter().sum::<u64>())
        .max()
        .unwrap_or(0);
    let mut value = Rational::zero();
    for t in p.terms().iter().filter(|t| t.powers.iter().sum::<u64>() == d) {
        let mut v = t.coefficient.clone();
        for (e, a) in t.powers[1..].iter().zip(slopes) {
            let power = crate::integer::ipow(ctx, a, *e)?;
            v = v.mul(ctx, &Rational::integer(power))?;
        }
        value = value.add(ctx, &v)?;
    }
    Ok((d, value))
}

/// Lecerf's deterministic multivariate factorization (2007, Alg. 1) of an integral primitive polynomial,
/// square-free in x_0, with at least one inner variable. `factor` returns the monic irreducible factors over Q of a
/// univariate polynomial with integer coefficients (the certified univariate factorization).
pub fn multivariate(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    f: &Mv<Rational>,
    factor: &mut Univariate<'_>,
) -> Res<Multivariate> {
    let n = ring.arity - 1;
    demand(n >= 1, Code::InvalidInput, "multivariate recombination arity")?;
    let q = crate::poly::PolyRing::new(RationalField, "y")?;
    let mut points = crate::sparse::SpecializationPoints::new(2 * n);
    let (slopes, shifts, d, g, seeds) = loop {
        let Some(point) = points.next(ctx)? else {
            return fail(Code::VerificationFailed, "no linear change reaches (H)");
        };
        let (slopes, shifts) = (point[..n].to_vec(), point[n..].to_vec());
        if top_coefficient(ctx, f, &slopes)?.1.is_zero() {
            continue;
        }
        let (d, g) = transformed(ctx, ring, f, &slopes, &shifts)?;
        let image = at_origin(ctx, ring, &g)?;
        let derivative_image = q.derivative(ctx, &image)?;
        if crate::poly::gcd(ctx, &q, &image, &derivative_image)?.degree() != 0 {
            continue;
        }
        let (_, integral_image) = integral_poly(ctx, &image)?;
        let seeds = factor(ctx, &integral_image)?;
        break (slopes, shifts, d, g, seeds);
    };
    let sigma = 2 * d;
    let lifted = hensel(ctx, ring, &g, &seeds, sigma)?;
    let images = multivariate_system(ctx, ring, &lifted, d)?;
    let (rank, basis) = kernel_basis(ctx, &images)?;
    let matrix = columns_matrix(ctx, &images)?;
    let witness = rank_witness(ctx, &matrix)?;
    let factors = if basis.len() == 1 {
        vec![f.clone()]
    } else {
        let mut product = ring.one();
        let mut back = Vec::with_capacity(basis.len());
        for mu in &basis {
            let mut p = ring.one();
            let mut degree = 0;
            for (j, v) in mu.iter().enumerate() {
                demand(
                    v.is_zero() || *v == Rational::one(),
                    Code::VerificationFailed,
                    "recombination vector",
                )?;
                if !v.is_zero() {
                    degree += ring.outer_degree(&lifted[j])? as u64;
                    p = mul_trunc(ctx, ring, &p, &lifted[j], sigma)?;
                }
            }
            let p = truncate(ctx, ring, &p, degree + 1)?;
            product = ring.mul(ctx, &product, &p)?;
            back.push(p);
        }
        demand(
            product == g,
            Code::VerificationFailed,
            "recombined factors reconstruct the input",
        )?;
        let (minus_a, minus_b): (Vec<BigInt>, Vec<BigInt>) =
            (slopes.iter().map(|a| -a).collect(), shifts.iter().map(|b| -b).collect());
        let mut out = Vec::with_capacity(back.len());
        let mut check = ring.one();
        for p in &back {
            let original = substitute(ctx, ring, p, &minus_a, &minus_b)?;
            let (_, w) = integral(ctx, ring, &original)?;
            check = ring.mul(ctx, &check, &w)?;
            out.push(w);
        }
        demand(check == *f, Code::VerificationFailed, "factors reconstruct the input")?;
        out
    };
    Ok(Multivariate {
        slopes,
        shifts,
        degree: d,
        lifted,
        rank,
        basis,
        factors,
        witness,
    })
}

/// The columns of D_σ, σ = 2d, for stored lifted factors of a monic G of total degree d (Lecerf 2007, Lemma 3).
fn multivariate_system(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    lifted: &[Mv<Rational>],
    d: u64,
) -> Res<Vec<Column>> {
    let sigma = 2 * d;
    let mut images = Vec::with_capacity(lifted.len());
    for i in 0..lifted.len() {
        let mut hat = ring.one();
        for (j, fj) in lifted.iter().enumerate() {
            if j != i {
                hat = mul_trunc(ctx, ring, &hat, fj, sigma)?;
            }
        }
        let dy = derivative(ctx, ring, &lifted[i], 0)?;
        let a = mul_trunc(ctx, ring, &hat, &dy, sigma)?;
        let theta = euler(ctx, ring, &lifted[i])?;
        let b = mul_trunc(ctx, ring, &hat, &theta, sigma)?;
        let mut image = BTreeMap::new();
        for t in a.terms() {
            let (k, j) = (t.powers[0], inner_degree(t));
            if k < d && d <= j + k && j + k < sigma {
                image.insert((0u8, t.powers.clone()), t.coefficient.clone());
            }
        }
        for t in b.terms() {
            let (k, j) = (t.powers[0], inner_degree(t));
            if k < d && j < sigma && d < j + k && j + k <= sigma {
                image.insert((1u8, t.powers.clone()), t.coefficient.clone());
            }
        }
        images.push(image);
    }
    Ok(images)
}

/// The transformed polynomial made monic, with its total degree; fails unless the slopes keep the top coefficient.
pub fn transformed(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    f: &Mv<Rational>,
    slopes: &[BigInt],
    shifts: &[BigInt],
) -> Res<(u64, Mv<Rational>)> {
    let (d, top) = top_coefficient(ctx, f, slopes)?;
    demand(
        !top.is_zero(),
        Code::VerificationFailed,
        "the change of variables keeps the degree",
    )?;
    let g = substitute(ctx, ring, f, slopes, shifts)?;
    let inv = top.inverse(ctx)?;
    Ok((d, ring.scale(ctx, &g, &inv)?))
}

/// G(x_0, 0) for a polynomial G of the ring.
pub fn at_origin(ctx: &mut Ctx, ring: &MvRing<RationalField>, g: &Mv<Rational>) -> Res<Poly<Rational>> {
    let q = crate::poly::PolyRing::new(RationalField, "y")?;
    let size = (ring.outer_degree(g)? + 1).max(0) as usize;
    let mut cs = vec![Rational::zero(); size];
    for t in g.terms().iter().filter(|t| inner_degree(t) == 0) {
        cs[t.powers[0] as usize] = t.coefficient.clone();
    }
    q.make(ctx, cs)
}

/// Verifies that an integral primitive F, square-free in x_0, has exactly `count` irreducible factors over Q: the
/// change of variables reaches (H), the stored lifts of the monic irreducible factors (`seeds`) of G(x_0, 0) are
/// checked, and D_σ rebuilt from them has a solution space of dimension `count` (Lemma 3: its dimension is the number
/// r of irreducible factors). With a rank witness, rank D_σ ≥ s − count is checked by one product and nothing is
/// solved: the caller's `count` factors multiplying to F give r ≥ count, the witness r ≤ count (9A G2a). Without one
/// (proofs written before 9A G2a) the solution space is computed, which needs a producer.
#[allow(clippy::too_many_arguments)]
pub fn verify_multivariate(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    f: &Mv<Rational>,
    slopes: &[BigInt],
    shifts: &[BigInt],
    seeds: &[Poly<Rational>],
    lifted: &[Mv<Rational>],
    count: usize,
    witness: Option<&RankWitness>,
) -> Res<()> {
    let (d, g) = transformed(ctx, ring, f, slopes, shifts)?;
    demand(
        ring.outer_degree(&g)? == d as i64,
        Code::VerificationFailed,
        "(H) degree",
    )?;
    let q = crate::poly::PolyRing::new(RationalField, "y")?;
    let image = at_origin(ctx, ring, &g)?;
    let derivative_image = q.derivative(ctx, &image)?;
    let separable = crate::poly::gcd(ctx, &q, &image, &derivative_image)?.degree() == 0;
    demand(separable, Code::VerificationFailed, "(H) separable")?;
    let one = ring.one();
    check_lifts(ctx, ring, &g, &one, seeds, lifted, 2 * d)?;
    let images = multivariate_system(ctx, ring, lifted, d)?;
    if let Some(w) = witness {
        demand(
            lifted.len() >= count,
            Code::VerificationFailed,
            "recombination solution dimension",
        )?;
        let matrix = columns_matrix(ctx, &images)?;
        return verify_rank(ctx, &matrix, lifted.len() - count, w);
    }
    let (_, basis) = kernel_basis(ctx, &images)?;
    demand(
        basis.len() == count,
        Code::VerificationFailed,
        "recombination solution dimension",
    )
}

/// θp = Σ z_i ∂p/∂z_i: each term times its inner degree.
fn euler(ctx: &mut Ctx, ring: &MvRing<RationalField>, p: &Mv<Rational>) -> Res<Mv<Rational>> {
    let mut terms = Vec::with_capacity(p.terms().len());
    for t in p.terms() {
        let k = inner_degree(t);
        if k > 0 {
            let coefficient = t.coefficient.mul(ctx, &Rational::integer(BigInt::from(k)))?;
            terms.push(Term {
                powers: t.powers.clone(),
                coefficient,
            });
        }
    }
    ring.make(ctx, terms)
}

/// The primitive integer polynomial with a positive leading coefficient proportional to `p`.
fn integral_poly(ctx: &mut Ctx, p: &Poly<Rational>) -> Res<(Rational, Vec<BigInt>)> {
    let ring = MvRing::new(RationalField, 1);
    let terms = p
        .coefficients()
        .iter()
        .enumerate()
        .map(|(k, c)| Term {
            powers: vec![k as u64],
            coefficient: c.clone(),
        })
        .collect();
    let mv = ring.make(ctx, terms)?;
    let (scale, w) = integral(ctx, &ring, &mv)?;
    let cs = crate::sparse::specialize(ctx, &ring, &w)?;
    Ok((scale, cs))
}

#[cfg(test)]
mod tests;
