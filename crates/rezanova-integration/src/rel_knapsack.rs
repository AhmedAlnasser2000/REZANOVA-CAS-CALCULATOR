// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (9A G2b, decisions 18, 23 and 24): van Hoeij's knapsack recombination over a number field, fed gradually, and
//! its lattice certificate.
//!
//! At a degree-one place with local factors f₁, …, f_r lifted modulo p^a, a true factor u of F has the 0-1 vector v
//! of its local factors. The coefficient k of Φ(u) = F·u′/u, times H′(θ), lies in Z[θ] with coordinates at most C_{k,i}
//! ([`crate::rel_bounds`]), and its value at r_a is Σ_j v_j·H′(r_a)·Φ(f_j)_k modulo p^a. In the reconstruction
//! lattice's coordinates ([`crate::rel_lift`]) that gives, for every coordinate l < d, one congruence of integers
//! Σ_j v_j·t_{k,l,j} ≡ T (mod p^a) with t_{k,l,j} = H′(r_a)·Φ(f_j)_k·N_{0,l} and |T| ≤ X_{k,l} = Σ_i C_{k,i}·|N_{i,l}|.
//! Each (k, l) is then a column exactly as in the knapsack over Q ([`crate::knapsack`]): a window of p-adic digits
//! low..high with p^low > X_{k,l}, each local factor's own value rounded before it is combined (the outside review's
//! point), and the row (0, …, 0, p^{high − low}). The true vector keeps every entry below 1 + r/2, so its squared norm
//! is at most r + t(r + 2)²/4 after t columns, for every divisor, F itself included. Windows of an earlier precision
//! stay valid when the precision doubles.
//!
//! **The stage certificate** (decision 23, amended): the stage's rows F_t, its reduced rows R and one matrix U with
//! F_t = U·R. Then every true vector of Λ(F_t) lies in Λ(R); written in R's rows, its last nonzero coordinate's
//! Gram–Schmidt norm bounds it below, so every row whose exact Gram–Schmidt norm exceeds the bound can be cut. V and
//! unimodularity are not needed, and R must have full row rank (exact Gram–Schmidt fails otherwise). At the end the
//! kept rows are constant on each class of a partition of the local factors; each class's product is a true factor
//! (exact division), so every true factor is a union of classes and each class's factor is irreducible (Belabas, van
//! Hoeij, Klüners and Steel 2009, Lemma 3.4). Termination over number fields is not proved (their p. 15); the precision
//! doubles up to a cap, and the caller falls back to Trager's norms.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::algebraic::{Alg, AlgebraicField};
use crate::execution::{Code, Ctx, Res, demand};
use crate::factor::{product_mod, residue};
use crate::field::{RationalField, Ring};
use crate::integer::{imul, ipow};
use crate::knapsack::{classes, cut, derivatives, digits, extend, identity, kept_rows, next_window, window};
use crate::lattice::{Matrix, gram_schmidt, lll, multiply};
use crate::poly::{Poly, PolyRing, divide, monic};
use crate::rational::Rational;
use crate::rel_bounds::{Bounds, transformed};
use crate::rel_lift::{Level, check_level, level, rebuild};
use crate::rel_place::{LocalFactorization, check_square_free_local};
use crate::rel_ring::{Element, derivative_element, evaluate, from_theta, image};

/// Information fed per step beyond its rounding noise, in bits: r + 2·⌈log₂(r + 2)⌉ + MARGIN_BITS. Over Q the knapsack
/// runs only above 10 local factors, where r bits dwarf the noise of log₂(r/2 + 1) bits; here it also runs for few
/// local factors, so each window must outweigh the noise and the cut bound's growth per column.
const MARGIN_BITS: u64 = 4;
/// Windows of information per column at the first precision.
const FIRST_WINDOWS: u64 = 2;
/// The most precision doublings before the caller falls back to Trager's norms.
const DOUBLINGS: u32 = 6;

/// One step: digits low..high of column (k, l) at a level joined the lattice; R and U with F_t = U·R; the rows from
/// `kept` on were cut.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// The level whose lifts and lattice built the column.
    pub level: usize,
    /// The coefficient k of the logarithmic derivatives.
    pub coefficient: usize,
    /// The coordinate l of the reconstruction lattice.
    pub coordinate: usize,
    /// The lowest digit used: p^low exceeds X_{k,l}.
    pub low: u64,
    /// One past the highest digit used.
    pub high: u64,
    /// R, of full row rank.
    pub reduced: Matrix,
    /// U: the step's rows = U·R.
    pub backward: Matrix,
    /// The rows before the cut.
    pub kept: usize,
}

/// The factors found with their lattice certificate.
pub type Recombined = (Vec<Poly<Alg<Rational>>>, Lattice);

/// The lattice certificate of a factorization over Q(θ).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lattice {
    /// The place, F̄ square-free there, and its local factors.
    pub local: LocalFactorization,
    /// The precision levels used.
    pub levels: Vec<Level>,
    /// The steps, in order.
    pub steps: Vec<Step>,
    /// For each factor, in order, its local factors.
    pub subsets: Vec<Vec<usize>>,
}

/// The column values t_{k,l,j} of one level, by local factor j then column c = k·d + l, and p^a.
fn columns(ctx: &mut Ctx, h: &[BigInt], f: &[Element], p: u64, lv: &Level) -> Res<(BigInt, Vec<Vec<BigInt>>)> {
    let d = h.len() - 1;
    let m = ipow(ctx, &BigInt::from(p), lv.precision)?;
    let target = image(ctx, f, &lv.root, &m)?;
    let phi = derivatives(ctx, &target, &lv.lifted, &m)?;
    let dh = derivative_element(ctx, h)?;
    let scale = evaluate(ctx, &dh, &lv.root, &m)?;
    let n = f.len() - 1;
    let mut out = Vec::with_capacity(phi.len());
    for row in &phi {
        let mut values = Vec::with_capacity(n * d);
        for k in 0..n {
            let x = row.get(k).cloned().unwrap_or(BigInt::ZERO);
            let x = imul(ctx, &x, &scale)?;
            for scale in &lv.scaled_inverse[0] {
                let t = imul(ctx, &x, scale)?;
                values.push(residue(ctx, &t, &m)?);
            }
        }
        out.push(values);
    }
    Ok((m, out))
}

/// The smallest digit counts low_{k,l} with p^low > X_{k,l} at one level.
fn lows(ctx: &mut Ctx, p: &BigInt, bounds: &Bounds, lv: &Level) -> Res<Vec<u64>> {
    let d = lv.basis.len();
    let mut out = Vec::with_capacity(bounds.derivatives.len() * d);
    for ck in &bounds.derivatives {
        for l in 0..d {
            let x = transformed(ctx, &lv.scaled_inverse, ck, l)?;
            out.push(digits(ctx, p, &x)?);
        }
    }
    Ok(out)
}

/// The monic factor of a class rebuilt from its lifts at a level: H′(r_a)·lc(F(r_a))·Π f_j modulo p^a, each coefficient
/// rebuilt in Z[θ], then made monic over the field. A rebuilt coordinate above its bound Y_{i,j} cannot belong to a true
/// factor, so the candidate is dropped before any division (a wrong candidate's division blows up).
#[allow(clippy::too_many_arguments)]
fn candidate(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalField>,
    lambda: &Rational,
    h: &[BigInt],
    f: &[Element],
    lv: &Level,
    m: &BigInt,
    subset: &[usize],
    bounds: &Bounds,
) -> Res<Option<Poly<Alg<Rational>>>> {
    let chosen: Vec<&Vec<BigInt>> = subset.iter().map(|&i| &lv.lifted[i]).collect();
    let product = product_mod(ctx, &chosen, m)?;
    let dh = derivative_element(ctx, h)?;
    let target = image(ctx, f, &lv.root, m)?;
    let lc = target.last().cloned().unwrap_or(BigInt::ZERO);
    let slope = evaluate(ctx, &dh, &lv.root, m)?;
    let scale = imul(ctx, &slope, &lc)?;
    let ring = k.tower.ring(k.h, "x")?;
    let mut coefficients = Vec::with_capacity(product.len());
    for (i, c) in product.iter().enumerate() {
        let x = imul(ctx, c, &scale)?;
        let x = residue(ctx, &x, m)?;
        let y = rebuild(ctx, lv, m, &x)?;
        if y.iter().zip(&bounds.coefficients[i]).any(|(v, b)| v.abs() > *b) {
            return Ok(None);
        }
        let q: Vec<Rational> = y.into_iter().map(Rational::integer).collect();
        coefficients.push(from_theta(ctx, k, lambda, &q)?);
    }
    let g = ring.make(ctx, coefficients)?;
    if g.degree() != (product.len() - 1) as isize {
        return Ok(None);
    }
    Ok(Some(monic(ctx, &ring, &g)?))
}

/// The classes' factors when all but at most one divide f (rebuilt) and the last is the quotient.
#[allow(clippy::too_many_arguments)]
fn recovered(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalField>,
    lambda: &Rational,
    h: &[BigInt],
    f: &[Element],
    field_f: &Poly<Alg<Rational>>,
    lv: &Level,
    m: &BigInt,
    subsets: &[Vec<usize>],
    bounds: &Bounds,
) -> Res<Option<Vec<Poly<Alg<Rational>>>>> {
    let ring = k.tower.ring(k.h, "x")?;
    let mut rest = monic(ctx, &ring, field_f)?;
    let (mut factors, mut pending) = (vec![ring.one(); subsets.len()], None);
    for (i, subset) in subsets.iter().enumerate() {
        let quotient = match candidate(ctx, k, lambda, h, f, lv, m, subset, bounds)? {
            Some(g) if g.degree() >= 1 => {
                let division = divide(ctx, &ring, &rest, &g)?;
                division.remainder.is_zero().then_some((g, division.quotient))
            }
            _ => None,
        };
        match quotient {
            Some((g, q)) => {
                rest = q;
                factors[i] = g;
            }
            None if pending.is_none() => pending = Some(i),
            None => return Ok(None),
        }
    }
    match pending {
        Some(i) if rest.degree() >= 1 => factors[i] = rest,
        Some(_) => return Ok(None),
        None if rest.degree() != 0 => return Ok(None),
        None => {}
    }
    Ok(Some(factors))
}

/// The relative recombination: windows of every column fed one at a time, reduced and cut after each, until the
/// classes give the factorization; the precision doubles when every window is used, up to the cap (`None` then).
#[allow(clippy::too_many_arguments)]
pub fn recombine(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalField>,
    lambda: &Rational,
    h: &[BigInt],
    f: &[Element],
    field_f: &Poly<Alg<Rational>>,
    local: &LocalFactorization,
    bounds: &Bounds,
) -> Res<Option<Recombined>> {
    ctx.producer("relative_recombination")?;
    let r = local.factors.len();
    let p = BigInt::from(local.place.prime);
    let noise = 64 - (r as u64 + 2).leading_zeros() as u64;
    let width = digits(ctx, &p, &BigInt::ONE.shl(r as u64 + 2 * noise + MARGIN_BITS))?;
    let d = h.len() as u64 - 1;
    let largest = bounds
        .derivatives
        .iter()
        .flatten()
        .max()
        .cloned()
        .unwrap_or(BigInt::ONE);
    let mut a = d * (digits(ctx, &p, &largest)? + FIRST_WINDOWS * width) + 1;
    let (mut rows, mut steps, mut levels) = (identity(r), Vec::new(), Vec::new());
    let mut free: Vec<Vec<(u64, u64)>> = Vec::new();
    let mut previous = 0u64;
    for _ in 0..=DOUBLINGS {
        ctx.tick(1)?;
        let lv = level(ctx, h, f, local, a)?;
        let low = lows(ctx, &p, bounds, &lv)?;
        free.resize(low.len(), Vec::new());
        for (c, &l) in low.iter().enumerate() {
            let start = l.max(previous);
            if start < a {
                free[c].push((start, a));
            }
        }
        let (m, values) = columns(ctx, h, f, local.place.prime, &lv)?;
        levels.push(lv);
        let index = levels.len() - 1;
        loop {
            let subsets = classes(&rows, r);
            if subsets.len() <= rows.len()
                && let Some(factors) = recovered(ctx, k, lambda, h, f, field_f, &levels[index], &m, &subsets, bounds)?
            {
                return Ok(Some((
                    factors,
                    Lattice {
                        local: local.clone(),
                        levels,
                        steps,
                        subsets,
                    },
                )));
            }
            let Some((c, low, high)) = next_window(&mut free, width) else {
                break;
            };
            let column = window(ctx, &values, c, &p, low, high)?;
            let modulus = ipow(ctx, &p, high - low)?;
            let input = extend(ctx, &rows, &column, modulus)?;
            let reduction = lll(ctx, &input)?;
            let (gs, _) = gram_schmidt(ctx, &reduction.reduced)?;
            let kept = kept_rows(ctx, &gs, &cut(r, steps.len() + 1))?;
            demand(kept >= 1, Code::VerificationFailed, "a true factor's vector cut")?;
            rows = reduction.reduced[..kept].to_vec();
            steps.push(Step {
                level: index,
                coefficient: c / d as usize,
                coordinate: c % d as usize,
                low,
                high,
                reduced: reduction.reduced,
                backward: reduction.backward,
                kept,
            });
        }
        previous = a;
        a *= 2;
    }
    Ok(None)
}

/// Checks a lattice certificate of `factors` (monic, over the field) without producers, F being f's integral form.
#[allow(clippy::too_many_arguments)]
pub fn check_lattice(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalField>,
    lambda: &Rational,
    h: &[BigInt],
    f: &[Element],
    bounds: &Bounds,
    factors: &[Poly<Alg<Rational>>],
    z: &Lattice,
) -> Res<()> {
    let ring = check_square_free_local(ctx, h, f, &z.local)?;
    let (r, n, d) = (z.local.factors.len(), f.len() - 1, h.len() - 1);
    let p = BigInt::from(z.local.place.prime);
    let mut tables = Vec::with_capacity(z.levels.len());
    for lv in &z.levels {
        check_level(ctx, h, f, &z.local, lv)?;
        tables.push(columns(ctx, h, f, z.local.place.prime, lv)?.1);
    }
    let mut rows = identity(r);
    for (t, step) in z.steps.iter().enumerate() {
        demand(
            step.level < z.levels.len() && step.coefficient < n && step.coordinate < d,
            Code::VerificationFailed,
            "step column",
        )?;
        let lv = &z.levels[step.level];
        demand(
            step.low < step.high && step.high <= lv.precision,
            Code::VerificationFailed,
            "window digits",
        )?;
        let x = transformed(
            ctx,
            &lv.scaled_inverse,
            &bounds.derivatives[step.coefficient],
            step.coordinate,
        )?;
        demand(
            ipow(ctx, &p, step.low)? > x,
            Code::VerificationFailed,
            "window above the bound",
        )?;
        let c = step.coefficient * d + step.coordinate;
        let column = window(ctx, &tables[step.level], c, &p, step.low, step.high)?;
        let modulus = ipow(ctx, &p, step.high - step.low)?;
        let input = extend(ctx, &rows, &column, modulus)?;
        demand(
            step.backward.len() == input.len()
                && step.reduced.len() == input.len()
                && multiply(ctx, &step.backward, &step.reduced)? == input,
            Code::VerificationFailed,
            "stage lattice inside the reduced one",
        )?;
        let (gs, _) = gram_schmidt(ctx, &step.reduced)?;
        demand(
            step.kept >= 1 && step.kept <= step.reduced.len(),
            Code::VerificationFailed,
            "kept rows",
        )?;
        let bound = cut(r, t + 1);
        for i in step.kept..step.reduced.len() {
            let left = imul(ctx, &gs[i + 1], &BigInt::from(4))?;
            let right = imul(ctx, &bound, &gs[i])?;
            demand(left > right, Code::VerificationFailed, "Gram-Schmidt cut")?;
        }
        rows = step.reduced[..step.kept].to_vec();
    }
    let mut seen = vec![false; r];
    for subset in &z.subsets {
        demand(!subset.is_empty(), Code::VerificationFailed, "empty class")?;
        for &j in subset {
            demand(j < r && !seen[j], Code::VerificationFailed, "classes partition")?;
            seen[j] = true;
        }
        for row in &rows {
            demand(
                subset.iter().all(|&j| row[j] == row[subset[0]]),
                Code::VerificationFailed,
                "final rows constant on each class",
            )?;
        }
    }
    demand(seen.iter().all(|&s| s), Code::VerificationFailed, "classes partition")?;
    demand(
        factors.len() == z.subsets.len(),
        Code::VerificationFailed,
        "one factor per class",
    )?;
    check_residues(ctx, k, lambda, h, f, &ring, &z.local, factors, &z.subsets)
}

/// Each factor g, as H′(θ)·lc(F)·g over Z[θ] (integral by Gauss's lemma over O_K), reduces at the place to
/// H′(r)·lc(F)(r)·Π_{j∈S} f̄_j: so its local factors are its class.
#[allow(clippy::too_many_arguments)]
fn check_residues(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalField>,
    lambda: &Rational,
    h: &[BigInt],
    f: &[Element],
    ring: &PolyRing<crate::finite::PrimeField>,
    local: &LocalFactorization,
    factors: &[Poly<Alg<Rational>>],
    subsets: &[Vec<usize>],
) -> Res<()> {
    let (pb, rb) = (BigInt::from(local.place.prime), BigInt::from(local.place.root));
    let dh = derivative_element(ctx, h)?;
    let to_rational = |e: &[BigInt]| e.iter().cloned().map(Rational::integer).collect::<Vec<Rational>>();
    let lead = f.last().cloned().unwrap_or_default();
    let scale_element = {
        let a = from_theta(ctx, k, lambda, &to_rational(&dh))?;
        let b = from_theta(ctx, k, lambda, &to_rational(&lead))?;
        k.mul(ctx, &a, &b)?
    };
    let (slope, top) = (evaluate(ctx, &dh, &rb, &pb)?, evaluate(ctx, &lead, &rb, &pb)?);
    let s = imul(ctx, &slope, &top)?;
    let s = ring.base.reduce(ctx, &s)?;
    for (g, subset) in factors.iter().zip(subsets) {
        let fr = k.tower.ring(k.h, "x")?;
        demand(
            g.degree() >= 1 && fr.leading(g)? == k.one(),
            Code::VerificationFailed,
            "monic factor",
        )?;
        let mut residues = Vec::with_capacity(g.coefficients().len());
        for c in g.coefficients() {
            let e = k.mul(ctx, &scale_element, c)?;
            let cs = crate::rel_ring::theta_coordinates(ctx, k, lambda, &e)?;
            demand(
                cs.iter().all(Rational::is_integer),
                Code::VerificationFailed,
                "integral scaled factor",
            )?;
            let ints: Vec<BigInt> = cs.iter().map(|q| q.numerator().clone()).collect();
            let v = evaluate(ctx, &ints, &rb, &pb)?;
            residues.push(ring.base.reduce(ctx, &v)?);
        }
        let got = ring.make(ctx, residues)?;
        let mut expected = ring.make(ctx, vec![s])?;
        for &j in subset {
            expected = ring.mul(ctx, &expected, &local.factors[j])?;
        }
        demand(got == expected, Code::VerificationFailed, "factor's class at the place")?;
    }
    Ok(())
}
