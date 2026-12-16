// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Resultants and subresultant chains in two variables over Z (X1 specification, X1c): for `P`, `Q ∈ Z[x, y]`,
//! `Res_y(P, Q) ∈ Z[x]`, BPR's signed principal coefficients `sRes_j(x)` and any `sResP_j(x, y)`, by Collins' modular
//! method: primes outside, points inside (Collins 1971; Monagan 2005).
//!
//! **At each prime:** the coefficients of `y^j` are evaluated once on `l` points of a coset ([`super::bigrid`]); a
//! derivative or a truncation in `y` reuses those values (coefficient `k` of `∂_y F` is `(k + 1)` times row `k + 1`); the
//! chains run in lockstep tiles of [`TILE`] points ([`super::tile`]), a point leaving its tile finished by the scalar
//! chain ([`super::chain`]); each wanted value is divided by `x₀^{low}` and interpolated from its own number of points,
//! `high − low + 1` ([`super::degrees`]).
//!
//! **Degree drops.** The resultant needs no point avoided: where `lc_y P` or `lc_y Q` vanishes, the specialisation lemma
//! (FLINT's bivariate resultant page, Lemma 2; checked on 400 cases in the X1 notes) gives the value from the image's
//! resultant: `ℓ_P^{n − deg g}·Res(f, g)` when `P` keeps its degree, `(−1)^{n(m − deg f)}·ℓ_Q^{m − deg f}·Res(f, g)` when
//! only `Q` does, `0` when neither does. The chains take a coset on which no guarded leading coefficient vanishes, so
//! every image keeps its degrees and BPR's Prop. 8.48 holds: the image of `sResP_j` is `sResP_j` of the images.
//!
//! **Primes** avoid the integer contents of the leading coefficients (a prime dividing one would lower a degree at every
//! point); their number comes from Goldstein and Graham's bound with each entry `P_k(x)` replaced by `‖P_k‖₁` (the user's
//! decision of 2026-12-15), plus one check prime whose residue must agree ([`Fault::CheckPrime`] otherwise).

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use super::bigrid::{self, CosetPoints};
use super::bounds::{FRAC, hadamard};
use super::chain;
use super::degrees::{self, Range};
use super::fastpoly::Fourier;
use super::fault::Fault;
use super::field::{PrimeField, batch_inverse};
use super::modular::{Image, recombined};
use super::poly;
use super::primes::PrimeStream;
use super::tile::{TILE, principal_tile};
use super::zbipoly::{self, ZBiPoly};
use super::zpoly::{self, ZPoly};

/// A polynomial in `y` at the points: its coefficient of `y^k` is `terms[k].1` times evaluated row `terms[k].0`.
#[derive(Clone, Debug)]
struct Operand {
    terms: Vec<(usize, u64)>,
}

impl Operand {
    /// The rows `first, first + 1, …` of a polynomial with `len` coefficients.
    fn plain(first: usize, len: usize) -> Operand {
        Operand {
            terms: (first..first + len).map(|r| (r, 1)).collect(),
        }
    }

    /// `∂_y` of the polynomial whose coefficients are the rows `first, …, first + len − 1`.
    fn derivative(first: usize, len: usize) -> Operand {
        Operand {
            terms: (1..len).map(|k| (first + k, k as u64)).collect(),
        }
    }

    /// `rows'[k][s]`: the operand's coefficients at the points.
    fn at<F: PrimeField>(&self, f: &F, rows: &[Vec<F::Elem>]) -> Vec<Vec<F::Elem>> {
        self.terms
            .iter()
            .map(|&(r, k)| {
                if k == 1 {
                    rows[r].clone()
                } else {
                    let c = f.constant(f.elem(k));
                    rows[r].iter().map(|&v| f.mul_const(v, c)).collect()
                }
            })
            .collect()
    }
}

/// What a job computes at the points, with the range of each value (`None`: identically zero, nothing sent).
#[derive(Clone, Debug)]
enum Want {
    /// `Res_y(P, Q)` (any degrees, both at least 1).
    Resultant(Option<Range>),
    /// `sRes_j`, `j = 0 ..= n`, for `m > n ≥ 1`.
    Principal(Vec<Option<Range>>),
    /// The coefficients of `y^i`, `i = 0 ..= j`, of `sResP_j`, for `m > n ≥ 1`, `j ≤ n`.
    Polynomial(usize, Vec<Option<Range>>),
}

impl Want {
    fn ranges(&self) -> Vec<Option<Range>> {
        match self {
            Want::Resultant(r) => vec![*r],
            Want::Principal(v) | Want::Polynomial(_, v) => v.clone(),
        }
    }
}

#[derive(Clone, Debug)]
struct Job {
    p: Operand,
    q: Operand,
    want: Want,
}

/// The work at one prime: evaluate the rows once, run every job, interpolate every value.
struct Work {
    jobs: Vec<Job>,
    points: usize,
    /// Rows whose polynomials must not vanish at any point (the leading coefficients of the chains).
    guard: Vec<usize>,
}

impl Image for Work {
    type Out = Option<Vec<u64>>;

    fn run<F: PrimeField>(&self, c: &mut Fourier<F>, x: &[Vec<F::Elem>]) -> Option<Vec<u64>> {
        let f = c.field;
        let guard: Vec<&[F::Elem]> = self.guard.iter().map(|&r| &x[r][..]).collect();
        let pts = CosetPoints::search(f, c.prime, self.points, &guard)?;
        let rows = bigrid::rows(&pts, x);
        let l = self.points;
        let xs: Vec<F::Elem> = (0..l).map(|s| pts.point(s)).collect();
        let mut x_inv = vec![f.zero(); l];
        batch_inverse(&f, &xs, &mut x_inv).expect("0 is not on a coset");
        let mut out = Vec::new();
        for job in &self.jobs {
            let a = job.p.at(&f, &rows);
            let b = job.q.at(&f, &rows);
            let values = match &job.want {
                Want::Resultant(_) => vec![resultants(&f, &a, &b, l)],
                Want::Principal(_) => principals(&f, &a, &b, l),
                Want::Polynomial(j, _) => polynomial(&f, &a, &b, *j, l),
            };
            for (mut v, range) in values.into_iter().zip(job.want.ranges()) {
                let Some(range) = range else { continue };
                let k = range.points();
                v.truncate(k);
                if range.low > 0 {
                    for (y, &xi) in v.iter_mut().zip(&x_inv) {
                        *y = f.mul(*y, f.pow(xi, range.low as u64));
                    }
                }
                pts.interpolate(&mut v);
                out.extend(v.iter().map(|&e| f.value(e)));
            }
        }
        Some(out)
    }
}

/// The tile rows of points `start .. start + t` of the coefficient rows `a`.
fn tile_rows<E: Copy>(a: &[Vec<E>], start: usize, t: usize) -> Vec<E> {
    a.iter().flat_map(|r| r[start..start + t].iter().copied()).collect()
}

/// `Res(A, B)` at each point, by tiles where both keep their degrees and the specialisation lemma elsewhere.
fn resultants<F: PrimeField>(f: &F, a: &[Vec<F::Elem>], b: &[Vec<F::Elem>], l: usize) -> Vec<F::Elem> {
    let (m, n) = (a.len() - 1, b.len() - 1);
    if n > m {
        // Res(A, B) = (−1)^{mn}·Res(B, A), so the tiles take the larger degree first
        let mut v = resultants(f, b, a, l);
        if (m * n) % 2 == 1 {
            for e in v.iter_mut() {
                *e = f.neg(*e);
            }
        }
        return v;
    }
    let mut out = vec![f.zero(); l];
    let mut start = 0;
    while start < l {
        let t = TILE.min(l - start);
        let mut done = false;
        if m > n && n >= 1 && (start..start + t).all(|s| !f.is_zero(b[n][s])) {
            let mut s_out = vec![f.zero(); (n + 1) * t];
            if principal_tile(f, t, m, n, &tile_rows(a, start, t), &tile_rows(b, start, t), &mut s_out) {
                out[start..start + t].copy_from_slice(&s_out[..t]);
                done = true;
            }
        }
        if !done {
            for (s, v) in out.iter_mut().enumerate().skip(start).take(t) {
                *v = resultant_at(f, &bigrid::at_point(a, s), &bigrid::at_point(b, s));
            }
        }
        start += t;
    }
    out
}

/// `R(x₀)` from the images `f = P(x₀, y)`, `g = Q(x₀, y)` of formal degrees `m`, `n`, by the specialisation lemma.
fn resultant_at<F: PrimeField>(f: &F, a: &[F::Elem], b: &[F::Elem]) -> F::Elem {
    let (m, n) = (a.len() - 1, b.len() - 1);
    let (la, lb) = (a[m], b[n]);
    let (mut x, mut y) = (a.to_vec(), b.to_vec());
    poly::trim(f, &mut x);
    poly::trim(f, &mut y);
    match (f.is_zero(la), f.is_zero(lb)) {
        (false, false) => chain::resultant(f, &x, &y),
        (false, true) => match poly::degree(&y) {
            Some(dg) => f.mul(f.pow(la, (n - dg) as u64), chain::resultant(f, &x, &y)),
            None => f.zero(),
        },
        (true, false) => match poly::degree(&x) {
            Some(df) => {
                let v = f.mul(f.pow(lb, (m - df) as u64), chain::resultant(f, &x, &y));
                if (n * (m - df)) % 2 == 1 { f.neg(v) } else { v }
            }
            None => f.zero(),
        },
        (true, true) => f.zero(),
    }
}

/// BPR's signed `sRes_j`, `j = 0 ..= n`, at each point (`out[j][s]`); no leading coefficient vanishes at the points.
fn principals<F: PrimeField>(f: &F, a: &[Vec<F::Elem>], b: &[Vec<F::Elem>], l: usize) -> Vec<Vec<F::Elem>> {
    let (m, n) = (a.len() - 1, b.len() - 1);
    let mut out = vec![vec![f.zero(); l]; n + 1];
    let mut start = 0;
    while start < l {
        let t = TILE.min(l - start);
        let mut s_out = vec![f.zero(); (n + 1) * t];
        if principal_tile(f, t, m, n, &tile_rows(a, start, t), &tile_rows(b, start, t), &mut s_out) {
            for j in 0..=n {
                let negative = chain::epsilon_negative(m - j);
                for k in 0..t {
                    let v = s_out[j * t + k];
                    out[j][start + k] = if negative { f.neg(v) } else { v };
                }
            }
        } else {
            for s in start..start + t {
                let v = chain::signed_principal_coefficients(f, &bigrid::at_point(a, s), &bigrid::at_point(b, s));
                for (row, e) in out.iter_mut().zip(v) {
                    row[s] = e;
                }
            }
        }
        start += t;
    }
    out
}

/// The coefficients of `y^i`, `i = 0 ..= j`, of BPR's signed `sResP_j` at each point (`out[i][s]`).
fn polynomial<F: PrimeField>(f: &F, a: &[Vec<F::Elem>], b: &[Vec<F::Elem>], j: usize, l: usize) -> Vec<Vec<F::Elem>> {
    let mut out = vec![vec![f.zero(); l]; j + 1];
    for s in 0..l {
        let sub = &chain::signed_subresultants(f, &bigrid::at_point(a, s), &bigrid::at_point(b, s))[j];
        for (row, &e) in out.iter_mut().zip(sub) {
            row[s] = e;
        }
    }
    out
}

/// One modular run: the rows (polynomials in `x`) and the jobs on them; the values come back as polynomials in `x`, one
/// per wanted value (in the jobs' order; zero where a range is `None`).
fn run(rows: &[ZPoly], jobs: Vec<Job>, bound: u64, avoid: &BigInt, guard: Vec<usize>) -> Result<Vec<ZPoly>, Fault> {
    let ranges: Vec<Option<Range>> = jobs.iter().flat_map(|j| j.want.ranges()).collect();
    let points = ranges.iter().flatten().map(Range::points).max().unwrap_or(1);
    let outputs: usize = ranges.iter().flatten().map(Range::points).sum();
    let work = Work { jobs, points, guard };
    let inputs: Vec<&[BigInt]> = rows.iter().map(Vec::as_slice).collect();
    let mut stream = PrimeStream::new(points.next_power_of_two().trailing_zeros().max(1));
    let flat = if outputs == 0 {
        Vec::new()
    } else {
        recombined(&work, &inputs, bound, avoid, &mut stream, outputs)?
    };
    let mut it = flat.into_iter();
    Ok(ranges
        .iter()
        .map(|r| match r {
            None => Vec::new(),
            Some(r) => {
                let mut v = vec![BigInt::ZERO; r.low];
                v.extend(it.by_ref().take(r.points()));
                zpoly::trim(&mut v);
                v
            }
        })
        .collect())
}

/// The integer content of a leading coefficient times `k` (a prime dividing it lowers that operand's degree everywhere).
fn lead(a: &[ZPoly], k: u64) -> BigInt {
    &zpoly::content(&a[a.len() - 1]) * &BigInt::from(k)
}

/// `Res_y(P, Q) ∈ Z[x]` (Sylvester's definition in `y`, any degrees; zero when either is zero).
pub fn resultant_y(p: &[ZPoly], q: &[ZPoly]) -> Result<ZPoly, Fault> {
    resultant_y_bounded(p, q, None)
}

/// [`resultant_y`] computed as if every coefficient were below `2^bits` instead of Goldstein and Graham's bound: for the
/// tests of the check prime, which must catch the wrong value a bound too small gives.
#[doc(hidden)]
pub fn resultant_y_assuming_bits(p: &[ZPoly], q: &[ZPoly], bits: u64) -> Result<ZPoly, Fault> {
    resultant_y_bounded(p, q, Some(bits))
}

fn resultant_y_bounded(p: &[ZPoly], q: &[ZPoly], bits: Option<u64>) -> Result<ZPoly, Fault> {
    let (p, q) = (zbipoly::trimmed(p), zbipoly::trimmed(q));
    let (Some(m), Some(n)) = (zbipoly::degree_y(&p), zbipoly::degree_y(&q)) else {
        return Ok(Vec::new());
    };
    // a constant in y: Res(P, Q₀) = Q₀^m, Res(P₀, Q) = P₀^n
    if n == 0 || m == 0 {
        let (base, e) = if n == 0 { (&q[0], m) } else { (&p[0], n) };
        let mut r = vec![BigInt::ONE];
        for _ in 0..e {
            r = zpoly::mul(&r, base);
        }
        return Ok(r);
    }
    let rows: Vec<ZPoly> = p.iter().chain(&q).cloned().collect();
    let job = Job {
        p: Operand::plain(0, m + 1),
        q: Operand::plain(m + 1, n + 1),
        want: Want::Resultant(degrees::subresultant_range(&p, &q, 0, 0)),
    };
    let bound = bits.map_or_else(
        || {
            hadamard(
                &zbipoly::row_norm2_squared(&p),
                n as u64,
                &zbipoly::row_norm2_squared(&q),
                m as u64,
            )
        },
        |b| b << FRAC,
    );
    let avoid = &lead(&p, 1) * &lead(&q, 1);
    Ok(run(&rows, vec![job], bound, &avoid, Vec::new())?
        .pop()
        .expect("one value"))
}

/// `Res_x(P, Q) ∈ Z[y]`: the resultant in `x`, by exchanging the variables.
pub fn resultant_x(p: &[ZPoly], q: &[ZPoly]) -> Result<ZPoly, Fault> {
    resultant_y(&zbipoly::swap(p), &zbipoly::swap(q))
}

/// The checked shape of a chain's inputs: trimmed `P`, `Q` with `deg_y P = m > deg_y Q = n ≥ 1`.
fn chain_inputs(p: &[ZPoly], q: &[ZPoly]) -> (ZBiPoly, ZBiPoly, usize, usize) {
    let (p, q) = (zbipoly::trimmed(p), zbipoly::trimmed(q));
    let (m, n) = (
        zbipoly::degree_y(&p).expect("P is not zero"),
        zbipoly::degree_y(&q).expect("Q is not zero"),
    );
    assert!(1 <= n && n < m, "1 ≤ deg_y Q < deg_y P");
    (p, q, m, n)
}

/// The principal-coefficient job of `P`, `Q` (rows of `P` from `first_p`, of `Q` given), its bound and its avoid.
fn principal_job(p: &[ZPoly], q: &[ZPoly], op_p: Operand, op_q: Operand) -> (Job, u64) {
    let (m, n) = (p.len() - 1, q.len() - 1);
    let ranges = (0..=n).map(|j| degrees::subresultant_range(p, q, j, j)).collect();
    let bound = hadamard(
        &zbipoly::row_norm2_squared(p),
        n as u64,
        &zbipoly::row_norm2_squared(q),
        m as u64,
    );
    (
        Job {
            p: op_p,
            q: op_q,
            want: Want::Principal(ranges),
        },
        bound,
    )
}

/// BPR's signed principal subresultant coefficients `sRes_j(P, Q) ∈ Z[x]`, `j = 0 ..= n`, in `y`, for
/// `deg_y P = m > deg_y Q = n ≥ 1`.
pub fn signed_principal_coefficients(p: &[ZPoly], q: &[ZPoly]) -> Result<Vec<ZPoly>, Fault> {
    let (p, q, m, n) = chain_inputs(p, q);
    let rows: Vec<ZPoly> = p.iter().chain(&q).cloned().collect();
    let (job, bound) = principal_job(&p, &q, Operand::plain(0, m + 1), Operand::plain(m + 1, n + 1));
    let avoid = &lead(&p, 1) * &lead(&q, 1);
    run(&rows, vec![job], bound, &avoid, vec![m, m + 1 + n])
}

/// BPR's signed subresultant polynomial `sResP_j(P, Q) ∈ Z[x, y]` for `0 ≤ j ≤ n`, `deg_y P = m > deg_y Q = n ≥ 1`.
pub fn signed_subresultant(p: &[ZPoly], q: &[ZPoly], j: usize) -> Result<ZBiPoly, Fault> {
    let (p, q, m, n) = chain_inputs(p, q);
    assert!(j <= n, "j ≤ deg_y Q");
    let rows: Vec<ZPoly> = p.iter().chain(&q).cloned().collect();
    let ranges = (0..=j).map(|i| degrees::subresultant_range(&p, &q, j, i)).collect();
    let job = Job {
        p: Operand::plain(0, m + 1),
        q: Operand::plain(m + 1, n + 1),
        want: Want::Polynomial(j, ranges),
    };
    let bound = hadamard(
        &zbipoly::row_norm2_squared(&p),
        (n - j) as u64,
        &zbipoly::row_norm2_squared(&q),
        (m - j) as u64,
    );
    let avoid = &lead(&p, 1) * &lead(&q, 1);
    let mut s = run(&rows, vec![job], bound, &avoid, vec![m, m + 1 + n])?;
    zbipoly::trim(&mut s);
    Ok(s)
}

/// The chains of the truncations `F_ℓ = Σ_{k ≤ ℓ} F_k·y^k`: for each `ℓ` of `ells` (`1 ≤ ℓ ≤ deg_y F`, `F_ℓ`'s top
/// coefficient nonzero), BPR's signed `sRes_j(F_ℓ, ∂_y F_ℓ)`, `j = 0 ..= ℓ − 1` — for `ℓ = deg_y F` the discriminant chain
/// of `F`. One evaluation of `F`'s coefficients per prime serves every truncation and every derivative (the user's
/// decision of 2026-12-15: Diatta et al., Prop. 18, need the principal subdiscriminants of the truncations).
pub fn truncation_chains(f: &[ZPoly], ells: &[usize]) -> Result<Vec<Vec<ZPoly>>, Fault> {
    let f = zbipoly::trimmed(f);
    let d = zbipoly::degree_y(&f).expect("F is not zero");
    let (mut jobs, mut bound, mut avoid, mut guard) = (Vec::new(), 0u64, BigInt::ONE, Vec::new());
    for &l in ells {
        assert!(
            1 <= l && l <= d && !f[l].is_empty(),
            "1 ≤ ℓ ≤ deg_y F with a nonzero coefficient of y^ℓ"
        );
        if l == 1 {
            continue; // sRes_0(a₁y + a₀, a₁) = ε₁·a₁ = a₁, read off below
        }
        let fl = zbipoly::truncate_y(&f, l);
        let dl = zbipoly::derivative_y(&fl);
        let (job, b) = principal_job(&fl, &dl, Operand::plain(0, l + 1), Operand::derivative(0, l + 1));
        jobs.push(job);
        bound = bound.max(b);
        avoid = &avoid * &lead(&fl, l as u64);
        guard.push(l);
    }
    let flat = if jobs.is_empty() {
        Vec::new()
    } else {
        run(&f, jobs, bound, &avoid, guard)?
    };
    let mut it = flat.into_iter();
    Ok(ells
        .iter()
        .map(|&l| {
            if l == 1 {
                vec![f[1].clone()]
            } else {
                it.by_ref().take(l).collect()
            }
        })
        .collect())
}

/// BPR's signed principal coefficients `sRes_j(F, ∂_y F)`, `j = 0 ..= deg_y F − 1` (`deg_y F ≥ 2`): the discriminant
/// chain, `∂_y F` read from `F`'s values.
pub fn discriminant_chain(f: &[ZPoly]) -> Result<Vec<ZPoly>, Fault> {
    let d = zbipoly::degree_y(&zbipoly::trimmed(f)).expect("F is not zero");
    assert!(d >= 2, "deg_y F ≥ 2");
    Ok(truncation_chains(f, &[d])?.pop().expect("one chain"))
}
