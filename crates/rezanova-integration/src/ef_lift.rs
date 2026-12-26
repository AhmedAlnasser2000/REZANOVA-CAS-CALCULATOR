// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (9A G2c, decisions 19, 26 and 27): efactor's lifting and recombination, one constant at a time, the earlier
//! constants evaluated and recovered by interpolation (Javadi–Monagan, ISSAC 2009, Algorithm 3; Chen–Monagan's CMSHL,
//! Chen 2024 Alg. 9; Wang 1978's order; decision 27). A producer: its factors are kept only by the exact product.
//!
//! A true monic factor g has M·g ∈ A[x] for the multiplier M = χ′(θ)·e·ℓ (P1 of spec §13 with Euler's χ′(θ): B̄ ⊆
//! χ′(θ)⁻¹·A; e clears f′'s coordinate denominators, ℓ is f′'s leading coefficient), so M·g has θ-coordinates
//! polynomial in c (Dahan–Schost, ISSAC 2004, Thm 2, bound their degrees).
//!
//! - Stage 0, at the good point a: the image's monic irreducible seeds over L (G2b) are lifted in z = c₀ − a₀ by
//!   Hensel's lifting over L[[z]] ([`crate::series::hensel`]), σ doubling ([`crate::ef_series`]); the groups whose
//!   M·Π seeds have stable θ(z)-coordinates are the factors over Q(c₀) (single seeds first, then subsets up to
//!   [`SUBSET_LIMIT`] seeds, decision 26). Their coordinates form a [`Table`].
//! - Stage s ≥ 1: at points b of c₀, …, c_{s−1} (c_{>s} = a), the previous table evaluated at b and divided by M gives
//!   the seeds over L_b (the inherited images, so Hensel's uniqueness keeps their indices and no matching is needed);
//!   each is lifted in c_s; every coordinate is interpolated recursively, each row with its own good values ([`row`]),
//!   and the groups are the join of the points' partitions (a point's partition only refines the true one).
//! - After the last stage each M·g is rebuilt over K′ and mapped into K by the presentation's embedding, where M is
//!   inverted once in K's own small levels; the factors are accepted only when ℓ·Π g = f exactly over K.
//!
//! Every intermediate result is a table of rational polynomials evaluated over number fields; only the last stage
//! builds values of Q(c).

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_embed::Embedding;
use crate::algebraic::{Alg, AlgebraicField};
use crate::ef_point::{Point, Prepared, image_at, point_field, refusal, value_at};
use crate::ef_recombine::{
    Frac, degrees, euler_term, partition, psi_coordinates, sigma_b, system_a, system_b, windows,
};
use crate::ef_series::{Series, StageBase};
use crate::execution::{Ctx, Res};
use crate::factor::next_subset;
use crate::field::{Field, RationalField, Ring};
use crate::integer::{igcd, imul, ineg, ipow, iquot, isub};
use crate::multivariate::{Mv, Term};
use crate::nf_present::presentation_embedding;
use crate::nf_prime::from_coordinates;
use crate::poly::{Poly, PolyRing, gcd, monic};
use crate::rational::Rational;
use crate::series::hensel;
use crate::symbolic_constants::SymbolicConstants;
use crate::tower::Element;
use crate::zmv::ZPoly;

/// The first precision σ.
const FIRST_SIGMA: u64 = 4;
/// The largest precision before the caller falls back (another point, or Trager's norms).
const LAST_SIGMA: u64 = 256;
/// The most remaining seeds for which subsets are tried (decision 26).
pub const SUBSET_LIMIT: usize = 8;
/// The most interpolation values per earlier constant.
const MAX_NODES: usize = 24;
/// The most values tried per earlier constant, usable or not.
const MAX_TRIES: usize = 2 * MAX_NODES;
/// How many times stage 0 is redone at a higher precision when a later check fails.
const ATTEMPTS: usize = 3;

type P = Poly<Alg<Element>>;

/// One group's raw coordinates of M·Π seeds at a point: by x-degree, by θ-coordinate, the coefficients of
/// (c_s − a_s)^m for m up to the stable degree.
type Raw = Vec<Vec<Vec<Rational>>>;

/// One group's coordinates by (x-degree, θ-coordinate): their polynomials with the power of (c_t − a_t) each multiplies.
type Cells<'t> = BTreeMap<(usize, usize), Vec<(usize, &'t BTreeMap<Vec<u64>, Rational>)>>;

/// A coordinate of M·g: group, x-degree, θ-coordinate, power of (c_t − a_t) for the stage t that made the table.
type Key = (usize, usize, usize, usize);
/// Each coordinate as a polynomial in c₀, …, c_{t−1} (exponent vector → nonzero coefficient) times (c_t − a_t)^m.
type Table = BTreeMap<Key, BTreeMap<Vec<u64>, Rational>>;

/// M = χ′(θ)·e·ℓ in K′.
fn multiplier(ctx: &mut Ctx, kp: &AlgebraicField<'_, SymbolicConstants>, prepared: &Prepared) -> Res<Alg<Element>> {
    let q = kp.tower.base();
    let theta = kp.generator(ctx)?;
    let mut derivative = kp.zero();
    let mut power = kp.one();
    for (i, c) in prepared.chi.iter().enumerate().skip(1) {
        let index = q.of_integer(ctx, &BigInt::from(i as u64))?;
        let ci = q.mul(ctx, c, &index)?;
        let ci = kp.base(ctx, ci)?;
        let term = kp.mul(ctx, &ci, &power)?;
        derivative = kp.add(ctx, &derivative, &term)?;
        power = kp.mul(ctx, &power, &theta)?;
    }
    let mut dens: Vec<ZPoly> = Vec::new();
    for row in &prepared.coordinates {
        for e in row {
            if !dens.contains(&e.den) {
                dens.push(e.den.clone());
            }
        }
    }
    let mut e = q.one();
    for d in dens {
        let one = q.one();
        let de = Element {
            num: d,
            den: one.den.clone(),
        };
        e = q.mul(ctx, &e, &de)?;
    }
    let ring = kp.tower.ring(kp.h, "x")?;
    let lead = ring.leading(&prepared.input)?;
    let e = kp.base(ctx, e)?;
    let m = kp.mul(ctx, &derivative, &e)?;
    kp.mul(ctx, &m, &lead)
}

/// For each constant c_s, a bound on deg_{c_s} of M·g's θ-coordinates for every monic factor g of f′:
/// max_u(deg χ_{u+1} + u·A) + max_k ‖e·a_k‖, with A := max_u deg χ_u/(m − u) ≥ ‖θ‖ (Newton's polygon of χ at c_s = ∞).
/// At each place w over c_s = ∞ (w(c_s) = −1), the Gauss norm is multiplicative (Gauss's lemma, the non-archimedean
/// Mahler identity), so a coefficient y of e·ℓ·g has −w(y) ≤ max_k −w(e·a_k) ≤ max_k ‖e·a_k‖. Euler's dual basis then
/// gives coord_t(χ′(θ)·y) = Σ_u χ_{t+u+1}·Tr(y·θ^u), and Tr(y·θ^u) ∈ Q[c_s] has degree ≤ ‖y‖ + u·A.
/// ‖e·a_k‖ ≤ max_t(deg(e·a_{k,t}) + t·A), with deg(e·n/d) = deg e − deg d + deg n for the cleared coordinate.
/// Specializing the other constants only lowers these degrees. `None` when θ is not integral over Q[c] (χ with a
/// denominator); the precision then stops at [`LAST_SIGMA`]. Only the producer stops there; the exact product decides.
pub(crate) fn caps(prepared: &Prepared, k: usize) -> Option<Vec<u64>> {
    if prepared.coordinates.len() < 2 {
        return None;
    }
    (0..k)
        .map(|s| {
            let d = degrees(prepared, s)?;
            let norm = d.norms.iter().flatten().copied().fold(Frac::int(0), Frac::max);
            Some(euler_term(&d, 0).add(norm).floor().max(0) as u64)
        })
        .collect()
}

/// The precision at which every true factor's M·g is stable (σ/2 ≥ the cap), within [`LAST_SIGMA`].
fn last_sigma(caps: &Option<Vec<u64>>, s: usize) -> u64 {
    match caps {
        Some(c) => (2 * c[s]).max(FIRST_SIGMA).next_power_of_two().min(LAST_SIGMA),
        None => LAST_SIGMA,
    }
}

/// The monic factors of f over K (the field `k` of the presentation's source) lifted from the point's seeds, one
/// constant at a time; `None` when a stage reaches the precision cap, finds no stable interpolant, or the exact product
/// fails at every attempt.
pub fn lift(
    ctx: &mut Ctx,
    prepared: &Prepared,
    point: &Point,
    k: &AlgebraicField<'_, SymbolicConstants>,
    f: &P,
) -> Res<Option<Vec<P>>> {
    ctx.producer("efactor_lift")?;
    let kp = prepared.presentation.field.top();
    let embedding = presentation_embedding(ctx, k, &prepared.presentation)?;
    let constants = point.point.len();
    let m = multiplier(ctx, &kp, prepared)?;
    let m_coordinates = kp.coordinates(ctx, &m)?;
    let l = point.field.top();
    let caps = caps(prepared, constants);
    let last = last_sigma(&caps, 0);
    let mut first = FIRST_SIGMA;
    for _ in 0..ATTEMPTS {
        let factors = &point.factorization.factors;
        let Some((_, raws, used)) = lift_at(
            ctx,
            prepared,
            &m_coordinates,
            &l,
            factors,
            0,
            &point.point,
            None,
            first,
            last,
        )?
        else {
            return Ok(None);
        };
        let mut table = Some(table_of(&raws));
        for s in 1..constants {
            let Some(previous) = table else {
                break;
            };
            table = interpolated_stage(
                ctx,
                prepared,
                &m_coordinates,
                &previous,
                s,
                &point.point,
                last_sigma(&caps, s),
            )?;
        }
        if let Some(table) = table
            && let Some(factors) = rebuild(
                ctx,
                prepared,
                &kp,
                &m,
                &table,
                constants - 1,
                &point.point,
                k,
                &embedding,
                f,
            )?
        {
            return Ok(Some(factors));
        }
        first = 2 * used;
        if first > last {
            break;
        }
    }
    Ok(None)
}

/// Systems A and B's partitions at the point's stage 0 and precision σ (tests only).
#[cfg(test)]
#[allow(clippy::type_complexity)]
pub(crate) fn kernels_at(
    ctx: &mut Ctx,
    prepared: &Prepared,
    point: &Point,
    sigma: u64,
) -> Res<(u64, Option<Vec<Vec<usize>>>, Option<Vec<Vec<usize>>>)> {
    let kp = prepared.presentation.field.top();
    let m = multiplier(ctx, &kp, prepared)?;
    let m_coordinates = kp.coordinates(ctx, &m)?;
    let l = point.field.top();
    let Some(windows) = windows(prepared, 0) else {
        return Ok((0, None, None));
    };
    let sigma = sigma.max(sigma_b(&windows));
    let series = Series::new(l, point.point.clone(), 0, sigma);
    let Some((lifted, m_series, powers)) = setup(ctx, prepared, &m_coordinates, &series, &point.factorization.factors)?
    else {
        return Ok((sigma, None, None));
    };
    let d = prepared.coordinates.len() - 1;
    let psi = psi_coordinates(ctx, &series, &lifted, &m_series, &powers, d)?;
    let a = partition(&system_a(ctx, &psi, &windows, sigma)?.1, lifted.len());
    let b = system_b(ctx, prepared, &point.point, 0, &psi, &windows)?.and_then(|(_, b)| partition(&b, lifted.len()));
    Ok((sigma, a, b))
}

/// The table of one point's raw coordinates (no earlier constants).
fn table_of(raws: &[Raw]) -> Table {
    let mut t: Table = BTreeMap::new();
    for (g, raw) in raws.iter().enumerate() {
        for (e, row) in raw.iter().enumerate() {
            for (j, series) in row.iter().enumerate() {
                for (m, c) in series.iter().enumerate() {
                    if !c.is_zero() {
                        t.entry((g, e, j, m)).or_default().insert(Vec::new(), c.clone());
                    }
                }
            }
        }
    }
    t
}

/// The number of groups in a table (each has M's nonzero leading coordinates).
fn groups_in(table: &Table) -> usize {
    table.keys().map(|k| k.0 + 1).max().unwrap_or(0)
}

/// Σ_e coefficient·Π_j full[j]^{e_j}·(full[t] − point[t])^m.
fn value(
    ctx: &mut Ctx,
    poly: &BTreeMap<Vec<u64>, Rational>,
    m: usize,
    full: &[BigInt],
    point: &[BigInt],
    t: usize,
) -> Res<Rational> {
    let mut acc = Rational::zero();
    for (exponents, c) in poly {
        let mut v = c.clone();
        for (x, &e) in full.iter().zip(exponents) {
            let power = ipow(ctx, x, e)?;
            v = v.mul(ctx, &Rational::integer(power))?;
        }
        acc = acc.add(ctx, &v)?;
    }
    let z = isub(ctx, &full[t], &point[t])?;
    let shift = ipow(ctx, &z, m as u64)?;
    acc.mul(ctx, &Rational::integer(shift))
}

/// The monic factors over L at `full` given by a table of stage t: M·g evaluated there and divided by M(full); `None`
/// when a denominator vanishes or a leading coefficient is not one (the table is not the factors' there).
#[allow(clippy::too_many_arguments)]
fn seeds_at(
    ctx: &mut Ctx,
    prepared: &Prepared,
    m_coordinates: &[Element],
    table: &Table,
    t: usize,
    full: &[BigInt],
    point: &[BigInt],
    l: &AlgebraicField<'_, RationalField>,
) -> Res<Option<Vec<Poly<Alg<Rational>>>>> {
    let width = prepared.chi.len() - 1;
    let mut mv = Vec::with_capacity(m_coordinates.len());
    for e in m_coordinates {
        let Some(q) = value_at(ctx, e, full)? else {
            return Ok(None);
        };
        mv.push(q);
    }
    let m_at = from_coordinates(ctx, l, &mv)?;
    if m_at == l.zero() {
        return Ok(None);
    }
    let m_inverse = l.inverse(ctx, &m_at)?;
    let ring = l.tower.ring(l.h, "x")?;
    let mut sums: Vec<Vec<Vec<Rational>>> = vec![Vec::new(); groups_in(table)];
    for (&(g, e, j, m), poly) in table {
        if sums[g].len() <= e {
            sums[g].resize(e + 1, vec![Rational::zero(); width]);
        }
        let v = value(ctx, poly, m, full, point, t)?;
        sums[g][e][j] = sums[g][e][j].add(ctx, &v)?;
    }
    let mut out = Vec::with_capacity(sums.len());
    for coefficients in &sums {
        let mut cs = Vec::with_capacity(coefficients.len());
        for coordinates in coefficients {
            let a = from_coordinates(ctx, l, coordinates)?;
            cs.push(l.mul(ctx, &a, &m_inverse)?);
        }
        let g = ring.make(ctx, cs)?;
        if g.degree() < 1 || ring.leading(&g)? != l.one() {
            return Ok(None);
        }
        out.push(g);
    }
    Ok(Some(out))
}

/// The lifted seeds, M's series and θ(z)'s powers at a stage's series context; `None` when the point is unusable.
#[allow(clippy::type_complexity)]
fn setup<'a, B: StageBase>(
    ctx: &mut Ctx,
    prepared: &Prepared,
    m_coordinates: &[Element],
    s: &Series<'a, B>,
    seeds: &[Poly<Alg<B::E>>],
) -> Res<Option<(Vec<Mv<Alg<B::E>>>, Mv<Alg<B::E>>, Vec<Mv<Alg<B::E>>>)>>
where
    AlgebraicField<'a, B>: Field<E = Alg<B::E>> + Clone,
{
    let mut chi = Vec::with_capacity(prepared.chi.len());
    for e in &prepared.chi {
        let Some(v) = s.of_constant(ctx, e)? else {
            return Ok(None);
        };
        chi.push(v);
    }
    let d = chi.len() - 1;
    let theta = s.theta(ctx, &chi)?;
    let powers = s.powers(ctx, &theta, d)?;
    let mut coefficients = Vec::with_capacity(prepared.coordinates.len());
    for row in &prepared.coordinates {
        let Some(v) = s.of_coordinates(ctx, row, &powers)? else {
            return Ok(None);
        };
        coefficients.push(v);
    }
    let Some(lead) = coefficients.last().cloned() else {
        return Ok(None);
    };
    let inv = crate::series::inverse(ctx, &s.ring, &lead, s.sigma)?;
    let mut terms = Vec::new();
    for (e, v) in coefficients.iter().enumerate() {
        let monic_part = s.mul(ctx, v, &inv)?;
        for t in monic_part.terms() {
            let mut p = t.powers.clone();
            p[0] = e as u64;
            terms.push(Term {
                powers: p,
                coefficient: t.coefficient.clone(),
            });
        }
    }
    let target = s.ring.make(ctx, terms)?;
    let lifted = match hensel(ctx, &s.ring, &target, seeds, s.sigma) {
        Ok(l) => l,
        Err(e) if refusal(&e.code) => return Ok(None),
        Err(e) => return Err(e),
    };
    let Some(m_series) = s.of_coordinates(ctx, m_coordinates, &powers)? else {
        return Ok(None);
    };
    Ok(Some((lifted, m_series, powers)))
}

/// The raw coordinates of M·Π seeds for a group, when stable below σ/2.
fn raw(
    ctx: &mut Ctx,
    s: &Series<'_, RationalField>,
    lifted: &[Mv<Alg<Rational>>],
    group: &[usize],
    m_series: &Mv<Alg<Rational>>,
    powers: &[Mv<Alg<Rational>>],
) -> Res<Option<Raw>> {
    let mut product = m_series.clone();
    for &i in group {
        product = s.mul(ctx, &product, &lifted[i])?;
    }
    let Some(degree) = product.terms().iter().map(|t| t.powers[0]).max() else {
        return Ok(None);
    };
    let cap = (s.sigma / 2) as usize;
    let mut out = Vec::with_capacity(degree as usize + 1);
    for e in 0..=degree {
        let z = Series::<RationalField>::x_coefficient(&product, e);
        let mut row = Vec::new();
        for b in s.to_coordinates(ctx, &z, powers)? {
            if b[(cap + 1).min(b.len())..].iter().any(|q| !q.is_zero()) {
                return Ok(None);
            }
            row.push(b[..(cap + 1).min(b.len())].to_vec());
        }
        out.push(row);
    }
    Ok(Some(out))
}

/// At one point: the seeds over L lifted in c_s from σ = `first`; the groups (given, or found by stability: single
/// seeds at any σ, groups of several only once σ reaches `last`) with their raw coordinates and the σ used; `None`
/// past σ = `last` (with the proven cap, a group not stable there is not a factor).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn lift_at(
    ctx: &mut Ctx,
    prepared: &Prepared,
    m_coordinates: &[Element],
    l: &AlgebraicField<'_, RationalField>,
    seeds: &[Poly<Alg<Rational>>],
    s: usize,
    point: &[BigInt],
    given: Option<&[Vec<usize>]>,
    first: u64,
    last: u64,
) -> Res<Option<(Vec<Vec<usize>>, Vec<Raw>, u64)>> {
    let mut sigma = first.min(last);
    let mut system_b_groups: Option<Option<Vec<Vec<usize>>>> = None;
    while sigma <= last {
        ctx.tick(1)?;
        let series = Series::new(*l, point.to_vec(), s, sigma);
        let Some((lifted, m_series, powers)) = setup(ctx, prepared, m_coordinates, &series, seeds)? else {
            return Ok(None);
        };
        let linear = if given.is_none() && lifted.len() > SUBSET_LIMIT {
            linear_groups(
                ctx,
                prepared,
                &series,
                &lifted,
                &m_series,
                &powers,
                point,
                &mut system_b_groups,
            )?
        } else {
            None
        };
        if let Some(groups) = given.map(<[Vec<usize>]>::to_vec).or(linear) {
            let mut raws = Vec::with_capacity(groups.len());
            for g in &groups {
                match raw(ctx, &series, &lifted, g, &m_series, &powers)? {
                    Some(r) => raws.push(r),
                    None => break,
                }
            }
            if raws.len() == groups.len() {
                return Ok(Some((groups, raws, sigma)));
            }
        } else if lifted.len() <= SUBSET_LIMIT {
            let (mut remaining, mut groups, mut raws) =
                ((0..lifted.len()).collect::<Vec<usize>>(), Vec::new(), Vec::new());
            let mut size = 1usize;
            while size <= remaining.len() && (size == 1 || remaining.len() <= SUBSET_LIMIT) {
                // A group of several seeds only at the proven cap: below it, a finer group may still become stable,
                // while a coarser one's product is a true product of factors and passes the exact product anyway.
                if size >= 2 && sigma < last {
                    break;
                }
                let mut subset: Vec<usize> = (0..size).collect();
                let mut found = false;
                loop {
                    let chosen: Vec<usize> = subset.iter().map(|&i| remaining[i]).collect();
                    if let Some(r) = raw(ctx, &series, &lifted, &chosen, &m_series, &powers)? {
                        remaining.retain(|i| !chosen.contains(i));
                        groups.push(chosen);
                        raws.push(r);
                        found = true;
                        break;
                    }
                    if !next_subset(&mut subset, remaining.len()) {
                        break;
                    }
                }
                if !found {
                    size += 1;
                }
            }
            if remaining.is_empty() {
                return Ok(Some((groups, raws, sigma)));
            }
        }
        sigma *= 2;
    }
    Ok(None)
}

/// More than [`SUBSET_LIMIT`] seeds (decision 28): System A's partition at this σ, else, once σ reaches σ_B, the exact
/// System B's (computed once and kept); `None` while neither is a 0/1 partition.
#[allow(clippy::too_many_arguments)]
fn linear_groups(
    ctx: &mut Ctx,
    prepared: &Prepared,
    series: &Series<'_, RationalField>,
    lifted: &[Mv<Alg<Rational>>],
    m_series: &Mv<Alg<Rational>>,
    powers: &[Mv<Alg<Rational>>],
    point: &[BigInt],
    system_b_groups: &mut Option<Option<Vec<Vec<usize>>>>,
) -> Res<Option<Vec<Vec<usize>>>> {
    let s = series.stage;
    let Some(windows) = windows(prepared, s) else {
        return Ok(None);
    };
    let d = prepared.coordinates.len() - 1;
    let psi = psi_coordinates(ctx, series, lifted, m_series, powers, d)?;
    let (_, basis) = system_a(ctx, &psi, &windows, series.sigma)?;
    if let Some(groups) = partition(&basis, lifted.len()) {
        return Ok(Some(groups));
    }
    if series.sigma >= sigma_b(&windows) {
        if system_b_groups.is_none() {
            let groups =
                system_b(ctx, prepared, point, s, &psi, &windows)?.and_then(|(_, b)| partition(&b, lifted.len()));
            *system_b_groups = Some(groups);
        }
        return Ok(system_b_groups.clone().flatten());
    }
    Ok(None)
}

/// Newton's interpolation: the coefficients (lowest first) of the polynomial through (xs[i], ys[i]).
fn newton(ctx: &mut Ctx, xs: &[BigInt], ys: &[Rational]) -> Res<Vec<Rational>> {
    let n = xs.len();
    let mut d: Vec<Rational> = ys.to_vec();
    for level in 1..n {
        for i in (level..n).rev() {
            let num = d[i].sub(ctx, &d[i - 1])?;
            let den = isub(ctx, &xs[i], &xs[i - level])?;
            d[i] = num.div(ctx, &Rational::integer(den))?;
        }
    }
    let mut out = vec![Rational::zero(); n];
    for i in (0..n).rev() {
        // out = out·(x − xs[i]) + d[i]
        let mut next = vec![Rational::zero(); n];
        for (k, c) in out.iter().enumerate() {
            if c.is_zero() {
                continue;
            }
            if k + 1 < n {
                next[k + 1] = next[k + 1].add(ctx, c)?;
            }
            let t = c.mul(ctx, &Rational::integer(xs[i].clone()))?;
            next[k] = next[k].sub(ctx, &t)?;
        }
        next[0] = next[0].add(ctx, &d[i])?;
        out = next;
    }
    Ok(out)
}

/// The fixed data of one interpolated stage, with the leaves computed so far and the groups in force.
struct Grid<'p> {
    prepared: &'p Prepared,
    m_coordinates: &'p [Element],
    /// The previous stage's table (stage s − 1).
    previous: &'p Table,
    s: usize,
    point: &'p [BigInt],
    groups: Option<Vec<Vec<usize>>>,
    leaves: BTreeMap<Vec<BigInt>, Option<Table>>,
    /// The precision the last usable point needed (the next starts there).
    sigma: u64,
    /// The precision at which every true factor is stable.
    last: u64,
    /// Set when a point's own partition coarsened the groups: every table so far is void.
    restart: bool,
}

/// The join of two partitions of the seeds (the finest partition both refine).
fn join(a: &[Vec<usize>], b: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let n = a.iter().chain(b).flatten().max().map_or(0, |&m| m + 1);
    let mut root: Vec<usize> = (0..n).collect();
    fn find(root: &mut [usize], i: usize) -> usize {
        let mut r = i;
        while root[r] != r {
            r = root[r];
        }
        root[i] = r;
        r
    }
    for group in a.iter().chain(b) {
        for w in group.windows(2) {
            let (x, y) = (find(&mut root, w[0]), find(&mut root, w[1]));
            root[x.max(y)] = x.min(y);
        }
    }
    let mut out: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..n {
        let r = find(&mut root, i);
        out.entry(r).or_default().push(i);
    }
    out.into_values().collect()
}

/// The interpolant, in the constant of one row, of the tables of its values: (exponent of the row's constant) followed
/// by the inner exponents.
fn newton_table(ctx: &mut Ctx, xs: &[BigInt], parts: &[Table]) -> Res<Table> {
    let mut keys: Vec<(Key, Vec<u64>)> = parts
        .iter()
        .flat_map(|t| t.iter().flat_map(|(k, m)| m.keys().map(move |e| (*k, e.clone()))))
        .collect();
    keys.sort();
    keys.dedup();
    let mut out: Table = BTreeMap::new();
    for (key, inner) in keys {
        let ys: Vec<Rational> = parts
            .iter()
            .map(|t| {
                t.get(&key)
                    .and_then(|m| m.get(&inner))
                    .cloned()
                    .unwrap_or_else(Rational::zero)
            })
            .collect();
        for (power, c) in newton(ctx, xs, &ys)?.into_iter().enumerate() {
            if !c.is_zero() {
                let mut e = vec![power as u64];
                e.extend_from_slice(&inner);
                out.entry(key).or_default().insert(e, c);
            }
        }
    }
    Ok(out)
}

/// The raw lift at one point (b, a_s, …): L there, the previous table's factors evaluated into seeds (checked against
/// the image of f′), then [`lift_at`]; `None` for an unusable point.
#[allow(clippy::type_complexity)]
fn at_grid_point(
    ctx: &mut Ctx,
    grid: &Grid<'_>,
    full: &[BigInt],
    groups: Option<&[Vec<usize>]>,
) -> Res<Option<(Vec<Vec<usize>>, Vec<Raw>, u64)>> {
    let Some(field) = point_field(ctx, &grid.prepared.chi, full)? else {
        return Ok(None);
    };
    let l = field.top();
    let Some(seeds) = seeds_at(
        ctx,
        grid.prepared,
        grid.m_coordinates,
        grid.previous,
        grid.s - 1,
        full,
        grid.point,
        &l,
    )?
    else {
        return Ok(None);
    };
    if !multiply_to_image(ctx, grid.prepared, &l, &seeds, full)? {
        return Ok(None);
    }
    lift_at(
        ctx,
        grid.prepared,
        grid.m_coordinates,
        &l,
        &seeds,
        grid.s,
        full,
        groups,
        grid.sigma,
        grid.last,
    )
}

/// Whether f′'s image at `full` keeps its degree and is square-free over L, and the monic factors multiply to it. A
/// square-free image makes the inherited images pairwise coprime (Hensel's uniqueness, PO-7) and separable (PO-4,
/// PO-5's hypothesis).
fn multiply_to_image(
    ctx: &mut Ctx,
    prepared: &Prepared,
    l: &AlgebraicField<'_, RationalField>,
    factors: &[Poly<Alg<Rational>>],
    full: &[BigInt],
) -> Res<bool> {
    let Some(image) = image_at(ctx, l, &prepared.coordinates, full)? else {
        return Ok(false);
    };
    if image.degree() != prepared.input.degree() {
        return Ok(false);
    }
    let ring = l.tower.ring(l.h, "x")?;
    let image = monic(ctx, &ring, &image)?;
    let derivative = ring.derivative(ctx, &image)?;
    if gcd(ctx, &ring, &image, &derivative)? != ring.one() {
        return Ok(false);
    }
    let mut product = ring.one();
    for g in factors {
        product = ring.mul(ctx, &product, g)?;
    }
    Ok(product == image)
}

/// The table at one point b of the earlier constants: the groups in force imposed, or found at the first usable point;
/// `None` for an unusable point.
fn leaf(ctx: &mut Ctx, grid: &mut Grid<'_>, b: &[BigInt]) -> Res<Option<Table>> {
    if let Some(t) = grid.leaves.get(b) {
        return Ok(t.clone());
    }
    let mut full = b.to_vec();
    full.extend_from_slice(&grid.point[grid.s..]);
    let result = at_grid_point(ctx, grid, &full, grid.groups.as_deref())?;
    if result.is_none()
        && let Some(groups) = grid.groups.clone()
    {
        // The groups may be finer than the true partition there (a point's partition only refines it; notes 3, Q2):
        // the point's own partition, joined with the groups, voids the tables so far when it coarsens them.
        if let Some((partition, _, _)) = at_grid_point(ctx, grid, &full, None)? {
            let joined = join(&groups, &partition);
            if joined != groups {
                grid.groups = Some(joined);
                grid.leaves.clear();
                grid.restart = true;
                return Ok(None);
            }
        }
    }
    let table = match result {
        None => None,
        Some((groups, raws, sigma)) => {
            if grid.groups.is_none() {
                grid.groups = Some(groups);
            }
            grid.sigma = grid.sigma.max(sigma);
            Some(table_of(&raws))
        }
    };
    grid.leaves.insert(b.to_vec(), table.clone());
    Ok(table)
}

/// Recursive (Brown-style) dense interpolation of the earlier constants c_level, …, c_{s−1} with the values in `prefix`
/// fixed: each row takes consecutive small integers, skips the unusable ones (its own good values), and stops once the
/// interpolant is unchanged by `eta` further values (early termination, checked at a fresh point and by the exact
/// product); `None` when no stable interpolant is found within [`MAX_NODES`] values.
fn row(ctx: &mut Ctx, grid: &mut Grid<'_>, level: usize, prefix: &mut Vec<BigInt>, eta: usize) -> Res<Option<Table>> {
    if level == grid.s {
        let b = prefix.clone();
        return leaf(ctx, grid, &b);
    }
    let (mut xs, mut parts) = (Vec::new(), Vec::new());
    let (mut previous, mut stable): (Option<Table>, usize) = (None, 0);
    for tried in 0..MAX_TRIES {
        if xs.len() >= MAX_NODES {
            break;
        }
        ctx.tick(1)?;
        let value = BigInt::from(2 + tried as u64);
        prefix.push(value.clone());
        let part = row(ctx, grid, level + 1, prefix, eta)?;
        prefix.pop();
        if grid.restart {
            return Ok(None);
        }
        let Some(part) = part else {
            continue;
        };
        xs.push(value);
        parts.push(part);
        let table = newton_table(ctx, &xs, &parts)?;
        if previous.as_ref() == Some(&table) {
            stable += 1;
            if stable >= eta {
                return Ok(Some(table));
            }
        } else {
            stable = 0;
        }
        previous = Some(table);
    }
    Ok(None)
}

/// Whether a table of stage t gives f′'s factorization at a fresh point (c₀, …, c_t new, c_{>t} = a); true when no
/// usable fresh point is found (the exact product decides then).
fn fresh_check(
    ctx: &mut Ctx,
    prepared: &Prepared,
    m_coordinates: &[Element],
    table: &Table,
    t: usize,
    point: &[BigInt],
) -> Res<bool> {
    for attempt in 0..4u64 {
        let mut full: Vec<BigInt> = (0..=t)
            .map(|j| BigInt::from(101 + 3 * j as u64 + 17 * attempt))
            .collect();
        full.extend_from_slice(&point[t + 1..]);
        let Some(field) = point_field(ctx, &prepared.chi, &full)? else {
            continue;
        };
        let l = field.top();
        let Some(seeds) = seeds_at(ctx, prepared, m_coordinates, table, t, &full, point, &l)? else {
            return Ok(false);
        };
        return multiply_to_image(ctx, prepared, &l, &seeds, &full);
    }
    Ok(true)
}

/// Stage s ≥ 1 by evaluation and interpolation (decision 27): the previous table's factors evaluated at points b of
/// c₀, …, c_{s−1} (the inherited images), each lifted in c_s over the number field L_b, every coordinate interpolated
/// recursively with per-row good values ([`row`]), the groups joined across points, and the result checked at a fresh
/// point.
fn interpolated_stage(
    ctx: &mut Ctx,
    prepared: &Prepared,
    m_coordinates: &[Element],
    previous: &Table,
    s: usize,
    point: &[BigInt],
    last: u64,
) -> Res<Option<Table>> {
    let seeds = groups_in(previous);
    let mut grid = Grid {
        prepared,
        m_coordinates,
        previous,
        s,
        point,
        groups: None,
        leaves: BTreeMap::new(),
        sigma: FIRST_SIGMA,
        last,
        restart: false,
    };
    for eta in [2, 4] {
        // Each restart joins two groups, so there are fewer restarts than seeds.
        let mut table = None;
        for _ in 0..=seeds {
            grid.restart = false;
            table = row(ctx, &mut grid, 0, &mut Vec::new(), eta)?;
            if !grid.restart {
                break;
            }
        }
        let Some(table) = table else {
            return Ok(None);
        };
        if fresh_check(ctx, prepared, m_coordinates, &table, s, point)? {
            return Ok(Some(table));
        }
    }
    Ok(None)
}

/// Σ_m P_m(c₀, …, c_{t−1})·(c_t − a_t)^m as a value of Q(c): one integer polynomial over one integer (exponent index j
/// is c_j, as in every evaluation here).
fn polynomial_element(
    ctx: &mut Ctx,
    q: &SymbolicConstants,
    parts: &[(usize, &BTreeMap<Vec<u64>, Rational>)],
    t: usize,
    point: &[BigInt],
) -> Res<Element> {
    let k = q.symbols();
    let mut monomials: BTreeMap<Vec<u64>, Rational> = BTreeMap::new();
    let shift = ineg(ctx, &point[t])?;
    for &(m, poly) in parts {
        let mut binomial = BigInt::ONE;
        for i in 0..=m as u64 {
            // C(m, i)·(−a_t)^{m−i}·c_t^i
            let power = ipow(ctx, &shift, m as u64 - i)?;
            let factor = imul(ctx, &binomial, &power)?;
            if !factor.is_zero() {
                for (exponents, c) in poly {
                    let mut e = vec![0u64; k];
                    e[..exponents.len()].copy_from_slice(exponents);
                    e[t] += i;
                    let v = c.mul(ctx, &Rational::integer(factor.clone()))?;
                    let slot = monomials.entry(e).or_insert_with(Rational::zero);
                    *slot = slot.add(ctx, &v)?;
                }
            }
            let next = imul(ctx, &binomial, &BigInt::from(m as u64 - i))?;
            binomial = iquot(ctx, &next, &BigInt::from(i + 1))?;
        }
    }
    let mut den = BigInt::ONE;
    for c in monomials.values() {
        let g = igcd(ctx, &den, c.denominator())?;
        let part = iquot(ctx, c.denominator(), &g)?;
        den = imul(ctx, &den, &part)?;
    }
    let mut terms = Vec::with_capacity(monomials.len());
    for (powers, c) in monomials {
        if c.is_zero() {
            continue;
        }
        let scale = iquot(ctx, &den, c.denominator())?;
        let coefficient = imul(ctx, c.numerator(), &scale)?;
        terms.push(Term { powers, coefficient });
    }
    let r = q.tower().ring(k);
    let num = r.make(ctx, terms)?;
    q.tower().make(ctx, k, num, r.constant(den))
}

/// The table of the last stage t: each group's M·g rebuilt over K′ and mapped into K, times M⁻¹ taken once in K's
/// small levels (the monic factor's leading coefficient is one by construction); kept when ℓ·Π g = f exactly over K.
#[allow(clippy::too_many_arguments)]
fn rebuild(
    ctx: &mut Ctx,
    prepared: &Prepared,
    kp: &AlgebraicField<'_, SymbolicConstants>,
    m: &Alg<Element>,
    table: &Table,
    t: usize,
    point: &[BigInt],
    k: &AlgebraicField<'_, SymbolicConstants>,
    embedding: &Embedding<Element>,
    f: &P,
) -> Res<Option<Vec<P>>> {
    let q = kp.tower.base().clone();
    let ring = k.tower.ring(k.h, "x")?;
    let theta_ring = PolyRing::new(kp.tower.field(0)?, "theta")?;
    let width = prepared.chi.len() - 1;
    let m_k = embedding.map(ctx, kp, k, m)?;
    let m_inverse = k.inverse(ctx, &m_k)?;
    let mut factors = Vec::with_capacity(groups_in(table));
    for g in 0..groups_in(table) {
        let mut cells: Cells<'_> = BTreeMap::new();
        for (&(_, e, j, m), poly) in table.range((g, 0, 0, 0)..(g + 1, 0, 0, 0)) {
            cells.entry((e, j)).or_default().push((m, poly));
        }
        let degree = cells.keys().map(|&(e, _)| e).max().unwrap_or(0);
        if degree < 1 {
            return Ok(None);
        }
        let mut cs = Vec::with_capacity(degree + 1);
        for e in 0..degree {
            let mut bs = Vec::with_capacity(width);
            for j in 0..width {
                let parts = cells.get(&(e, j)).map(Vec::as_slice).unwrap_or(&[]);
                bs.push(Alg::Base(polynomial_element(ctx, &q, parts, t, point)?));
            }
            let poly = theta_ring.make(ctx, bs)?;
            let value = kp.make(ctx, poly)?;
            let moved = embedding.map(ctx, kp, k, &value)?;
            cs.push(k.mul(ctx, &moved, &m_inverse)?);
        }
        cs.push(k.one());
        factors.push(ring.make(ctx, cs)?);
    }
    let mut product = ring.make(ctx, vec![ring.leading(f)?])?;
    for g in &factors {
        product = ring.mul(ctx, &product, g)?;
    }
    Ok((product == *f).then_some(factors))
}
