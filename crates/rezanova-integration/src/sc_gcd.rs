// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (9A G2a, decision 20): the monic GCD over K = Q(c₁, …, c_k)(α₁, …, α_r) by Javadi and Monagan's sparse modular
//! GCD (ISSAC 2007), with Javadi's corrections (Ph.D. thesis, SFU, 2011, §§3.2–3.3). Its answer is certified by
//! [`crate::sc_coprime`] (exact cofactors and a coprimality witness), so nothing here is trusted.
//!
//! The monic GCD g has coordinates C_{i,e}/L over Q(c) in K's tensor basis, with L = lc_x(ǧ) of its primitive
//! associate ǧ. An image at a prime p and a point of the constants, computed over the ring of [`crate::sc_image`] by
//! the monic Euclidean algorithm, is monic(ǧ(point)) mod p when the point is lucky: its coordinates are values of the
//! rational functions C_{i,e}/L. The three loops:
//! - **M (primes).** The first prime runs P; every later prime runs S over all the constants at once, with the form
//!   of the first. The images, normalized so that the lexicographically leading coefficient of L is 1, are combined
//!   by Chinese remaindering and each coefficient rebuilt by MQRR ([`crate::nf_modular`]). A candidate is first
//!   compared with one image at a fresh prime (Ansari and Monagan, CASC 2025, Alg. 5), then divided into the inputs
//!   exactly over K: the division gives the cofactors.
//! - **P (one constant dense).** The last active constant is interpolated densely, each of its values giving an image
//!   in the others: the first recursively by P (Zippel's first dense image, whose support is the form), the rest by
//!   S. Every coefficient is a rational function of the dense constant, rebuilt by maximal quotient rational
//!   reconstruction with threshold 2 (Javadi, Thm 3.21: one point more than the degrees need, a wrong answer with
//!   probability at most N²/p), **with no trial division modulo p** (Javadi §3.2).
//! - **S (sparse, Zippel).** The constants take the geometric points α¹, α², … (α random with the form's monomials
//!   distinct), so each coefficient's system is a transposed Vandermonde system, solved in O(n²). The images fix only
//!   the ratios C_{i,e}/L, so the scale is set by **one** coefficient (Javadi §3.3): L's leading coefficient is fixed
//!   to 1, L is solved jointly with one partner coefficient, and every other coefficient alone. At most 2·n_max − 1
//!   images are needed when the form is solvable at all (Javadi, Thm 3.28), plus one extra image that catches a wrong
//!   form (Thm 3.22); a system still underdetermined after them means an unlucky content (Remark 3.32), and the
//!   prime is dropped.
//!
//! Failures, as in the 2007 algorithm: a bad point (a denominator or leading coefficient vanishes) is skipped; an image
//! of higher degree is unlucky (Brown's rule keeps the least degree); one of lower degree, or a coefficient outside the
//! form, means the form is wrong and the whole computation restarts with a new prime; zero divisors modulo p are
//! handled inside the image ring by splitting it. Every loop has a cap; past it the GCD gives up (`None`) and the
//! caller falls back to the Euclidean GCD.
//!
//! **The target (Huang and Monagan, ISSAC 2024, §6).** After a first image fixes the GCD's degree n, the smallest of
//! the GCD and the two cofactors (degrees n, deg a − n, deg b − n) is reconstructed: the images report the monic
//! cofactor just as well, and the exact division then gives the GCD.
//!
//! **Primes and scope.** Primes are the word primes below 2³¹ of [`crate::nf_prime`] (a product fits a 64-bit word,
//! which WebAssembly multiplies natively), not the 62-bit primes the reading suggested: the failure probabilities grow
//! from about 10⁻¹⁵ to about 10⁻⁸ per image, which only costs retries. The polynomials have one main variable over K,
//! which is what Trager's factorization needs ([`crate::alg_factor::TragerBase`]). Multivariate polynomials over K
//! (Javadi and Monagan append x₂, … to the parameters, with a content computed first; the review's F10 needs a
//! witness per variable and a content certificate) are left for G3: the witness format already carries the other
//! variables' values.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::algebraic::{Alg, AlgebraicField};
use crate::execution::{Ctx, Res};
use crate::field::Ring;
use crate::integer::{igcd, imul, iquot};
use crate::multivariate::Term;
use crate::nf_modular::Accumulator;
use crate::nf_prime::{Primes, Zp};
use crate::poly::{Poly, PolyRing, divide, monic};
use crate::rational::Rational;
use crate::sc_image::{El, Outcome, RPoly, Target, TowerImage, image};
use crate::symbolic_constants::SymbolicConstants;
use crate::tower::Element;
use crate::zmv::ZRing;

/// A field of a tower over the constants.
type K<'t> = AlgebraicField<'t, SymbolicConstants>;
/// A polynomial over it.
type P = Poly<Alg<Element>>;
/// A polynomial over F_p in the constants: (exponents by coordinate, coefficient), exponents descending.
type Terms = Vec<(Vec<u64>, u64)>;
/// A form: the monomials of every slot, descending.
type Form = Vec<Vec<Vec<u64>>>;
/// An element of Q(c) reduced modulo p: its numerator's and denominator's coefficients, term by term.
type Residues = (Vec<u64>, Vec<u64>);

/// Bad or unlucky points tolerated in a row before a loop gives up.
const MISSES: usize = 8;
/// Values of the dense constant before P gives up.
const MAX_DENSE: usize = 128;
/// New first primes before the GCD gives up.
const RESTARTS: usize = 4;
/// Later primes per first prime.
const PRIMES: usize = 24;
/// MQRR's threshold (Javadi: T = 2).
const THRESHOLD: usize = 2;

/// The GCD with both cofactors: g·quotients[0] = a, g·quotients[1] = b.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Found {
    /// The monic GCD.
    pub(crate) gcd: P,
    /// a/g and b/g.
    pub(crate) quotients: [P; 2],
}

/// Deterministic choices (SplitMix64).
pub(crate) struct Seeds(u64);

impl Seeds {
    /// The sequence from `seed`.
    pub(crate) fn new(seed: u64) -> Seeds {
        Seeds(seed)
    }
    /// The next word.
    pub(crate) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// A nonzero residue modulo p.
    pub(crate) fn nonzero(&mut self, zp: Zp) -> u64 {
        1 + self.next() % (zp.prime() - 1)
    }
}

/// The inputs and the tower as elements of Q(c) in tensor coordinates.
struct Problem {
    k: usize,
    dim: usize,
    degrees: [usize; 2],
    moduli: Vec<Vec<Vec<Element>>>,
    inputs: [Vec<Vec<Element>>; 2],
    top: Vec<usize>,
}

impl Problem {
    fn new(ctx: &mut Ctx, r: &PolyRing<K<'_>>, a: &P, b: &P) -> Res<Problem> {
        let field = r.base;
        let tower = field.tower;
        let k = tower.base().symbols();
        let mut moduli = Vec::with_capacity(field.h);
        for i in 1..=field.h {
            let below = tower.field(i - 1)?;
            let mut level = Vec::new();
            for c in tower.level(i)?.modulus.coefficients() {
                level.push(below.coordinates(ctx, c)?);
            }
            moduli.push(level);
        }
        let mut inputs: [Vec<Vec<Element>>; 2] = [Vec::new(), Vec::new()];
        for (slot, p) in inputs.iter_mut().zip([a, b]) {
            for c in p.coefficients() {
                slot.push(field.coordinates(ctx, c)?);
            }
        }
        let mut top = vec![0usize; k];
        let every = moduli.iter().flatten().chain(inputs.iter().flatten()).flatten();
        for e in every {
            for t in e.num.terms().iter().chain(e.den.terms()) {
                for (m, &x) in top.iter_mut().zip(&t.powers) {
                    *m = (*m).max(x as usize);
                }
            }
        }
        Ok(Problem {
            k,
            dim: field.dimension()?,
            degrees: [a.degree() as usize, b.degree() as usize],
            moduli,
            inputs,
            top,
        })
    }
}

/// The problem reduced modulo one prime.
struct Reduced<'p> {
    zp: Zp,
    problem: &'p Problem,
    moduli: Vec<Vec<Vec<Residues>>>,
    inputs: [Vec<Vec<Residues>>; 2],
}

fn residues(ctx: &mut Ctx, zp: Zp, e: &Element) -> Res<Residues> {
    let mut num = Vec::with_capacity(e.num.terms().len());
    for t in e.num.terms() {
        num.push(zp.integer(ctx, &t.coefficient)?);
    }
    let mut den = Vec::with_capacity(e.den.terms().len());
    for t in e.den.terms() {
        den.push(zp.integer(ctx, &t.coefficient)?);
    }
    Ok((num, den))
}

#[allow(clippy::type_complexity)]
fn reduce_all(ctx: &mut Ctx, zp: Zp, xs: &[Vec<Vec<Element>>]) -> Res<Vec<Vec<Vec<Residues>>>> {
    let mut out = Vec::with_capacity(xs.len());
    for level in xs {
        let mut l = Vec::with_capacity(level.len());
        for c in level {
            let mut v = Vec::with_capacity(c.len());
            for e in c {
                v.push(residues(ctx, zp, e)?);
            }
            l.push(v);
        }
        out.push(l);
    }
    Ok(out)
}

/// Powers of every coordinate's value up to the problem's degrees.
fn power_table(zp: Zp, point: &[u64], top: &[usize]) -> Vec<Vec<u64>> {
    point
        .iter()
        .zip(top)
        .map(|(&v, &m)| {
            let mut row = Vec::with_capacity(m + 1);
            let mut x = 1 % zp.prime();
            for _ in 0..=m {
                row.push(x);
                x = zp.mul(x, v);
            }
            row
        })
        .collect()
}

fn value_of(zp: Zp, terms: &[Term<BigInt>], rs: &[u64], pw: &[Vec<u64>]) -> u64 {
    let mut out = 0;
    for (t, &c) in terms.iter().zip(rs) {
        let mut v = c;
        for (row, &e) in pw.iter().zip(&t.powers) {
            v = zp.mul(v, row[e as usize]);
        }
        out = zp.add(out, v);
    }
    out
}

/// An element of Q(c) at the point; `None` when its denominator vanishes.
fn evaluate(zp: Zp, e: &Element, r: &Residues, pw: &[Vec<u64>]) -> Option<u64> {
    let d = zp.inv(value_of(zp, e.den.terms(), &r.1, pw))?;
    Some(zp.mul(value_of(zp, e.num.terms(), &r.0, pw), d))
}

fn evaluate_all(zp: Zp, cs: &[Element], rs: &[Residues], pw: &[Vec<u64>]) -> Option<El> {
    cs.iter().zip(rs).map(|(e, r)| evaluate(zp, e, r, pw)).collect()
}

impl<'p> Reduced<'p> {
    fn new(ctx: &mut Ctx, problem: &'p Problem, zp: Zp) -> Res<Reduced<'p>> {
        let moduli = reduce_all(ctx, zp, &problem.moduli)?;
        let mut inputs = reduce_all(ctx, zp, &problem.inputs)?.into_iter();
        let (Some(a), Some(b)) = (inputs.next(), inputs.next()) else {
            return crate::execution::fail(crate::execution::Code::VerificationFailed, "two inputs");
        };
        Ok(Reduced {
            zp,
            problem,
            moduli,
            inputs: [a, b],
        })
    }

    /// The ring and the inputs at a point; `None` when a denominator vanishes or an input's degree drops.
    fn at(&self, ctx: &mut Ctx, point: &[u64]) -> Res<Option<(TowerImage, [RPoly; 2])>> {
        let (zp, problem) = (self.zp, self.problem);
        ctx.tick((problem.dim * (problem.degrees[0] + problem.degrees[1] + 2)) as u64)?;
        let pw = power_table(zp, point, &problem.top);
        let mut moduli = Vec::with_capacity(problem.moduli.len());
        for (level, rs) in problem.moduli.iter().zip(&self.moduli) {
            let mut cs = Vec::with_capacity(level.len());
            for (c, r) in level.iter().zip(rs) {
                let Some(v) = evaluate_all(zp, c, r, &pw) else {
                    return Ok(None);
                };
                cs.push(v);
            }
            moduli.push(cs);
        }
        let mut images: [RPoly; 2] = [Vec::new(), Vec::new()];
        for (j, out) in images.iter_mut().enumerate() {
            for (c, r) in problem.inputs[j].iter().zip(&self.inputs[j]) {
                let Some(v) = evaluate_all(zp, c, r, &pw) else {
                    return Ok(None);
                };
                out.push(v);
            }
            if out.last().is_none_or(|c| c.iter().all(|&v| v == 0)) {
                return Ok(None);
            }
        }
        Ok(Some((TowerImage::new(zp, moduli), images)))
    }
}

/// Why a loop stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fail {
    /// A denominator or leading coefficient vanished.
    Bad,
    /// An image of higher degree.
    Unlucky,
    /// An image of lower degree, a coefficient outside the form, or an inconsistent system: restart.
    Form,
    /// Underdetermined after 2·n_max − 1 images.
    Content,
    /// A cap was reached.
    GiveUp,
}

type Step<T> = Result<T, Fail>;

fn support(slots: &[Terms]) -> Form {
    slots
        .iter()
        .map(|t| t.iter().map(|(m, _)| m.clone()).collect())
        .collect()
}

fn coefficients(slots: &[Terms]) -> Vec<Vec<u64>> {
    slots.iter().map(|t| t.iter().map(|&(_, c)| c).collect()).collect()
}

/// ∏ αⱼ^μⱼ over the active coordinates.
fn monomial_value(zp: Zp, m: &[u64], alpha: &[u64]) -> u64 {
    alpha
        .iter()
        .zip(m)
        .fold(1 % zp.prime(), |acc, (&a, &e)| zp.mul(acc, zp.pow(a, e)))
}

fn distinct(xs: &[u64]) -> bool {
    xs.iter().enumerate().all(|(i, x)| !xs[..i].contains(x))
}

/// Solves Σⱼ cⱼ·kⱼ^m = r_m (m < n) for distinct nodes kⱼ, in O(n²) (Zippel's transposed Vandermonde solver).
fn transposed_vandermonde(zp: Zp, nodes: &[u64], rhs: &[u64]) -> Option<Vec<u64>> {
    let n = nodes.len();
    let mut master = vec![1u64];
    for &k in nodes {
        let mut next = vec![0u64; master.len() + 1];
        for (i, &c) in master.iter().enumerate() {
            next[i + 1] = zp.add(next[i + 1], c);
            next[i] = zp.sub(next[i], zp.mul(c, k));
        }
        master = next;
    }
    let mut out = Vec::with_capacity(n);
    for &k in nodes {
        let mut q = vec![0u64; n];
        q[n - 1] = 1;
        for i in (1..n).rev() {
            q[i - 1] = zp.add(master[i], zp.mul(k, q[i]));
        }
        let (mut num, mut den, mut power) = (0u64, 0u64, 1 % zp.prime());
        for (i, &qi) in q.iter().enumerate() {
            num = zp.add(num, zp.mul(qi, rhs[i]));
            den = zp.add(den, zp.mul(qi, power));
            power = zp.mul(power, k);
        }
        out.push(zp.mul(num, zp.inv(den)?));
    }
    Some(out)
}

/// A linear system's outcome.
enum Solution {
    Unique(Vec<u64>),
    Under,
    Inconsistent,
}

/// Gaussian elimination modulo p on rows [coefficients | right-hand side].
fn solve(zp: Zp, mut rows: Vec<Vec<u64>>, unknowns: usize) -> Solution {
    let mut rank = 0;
    let mut pivots = Vec::with_capacity(unknowns);
    for col in 0..unknowns {
        let Some(found) = (rank..rows.len()).find(|&i| rows[i][col] != 0) else {
            continue;
        };
        rows.swap(rank, found);
        let Some(inv) = zp.inv(rows[rank][col]) else {
            return Solution::Inconsistent;
        };
        for x in rows[rank].iter_mut() {
            *x = zp.mul(*x, inv);
        }
        for i in 0..rows.len() {
            if i != rank && rows[i][col] != 0 {
                let f = rows[i][col];
                for j in 0..=unknowns {
                    let t = zp.mul(f, rows[rank][j]);
                    rows[i][j] = zp.sub(rows[i][j], t);
                }
            }
        }
        pivots.push(col);
        rank += 1;
    }
    if rows[rank..].iter().any(|r| r[unknowns] != 0) {
        return Solution::Inconsistent;
    }
    if rank < unknowns {
        return Solution::Under;
    }
    let mut out = vec![0u64; unknowns];
    for (i, &col) in pivots.iter().enumerate() {
        out[col] = rows[i][unknowns];
    }
    Solution::Unique(out)
}

// ---- univariate polynomials over F_p, for the dense constant ----

pub(crate) fn ptrim(mut a: Vec<u64>) -> Vec<u64> {
    while a.last() == Some(&0) {
        a.pop();
    }
    a
}

pub(crate) fn pmul(zp: Zp, a: &[u64], b: &[u64]) -> Vec<u64> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut out = vec![0u64; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            out[i + j] = zp.add(out[i + j], zp.mul(x, y));
        }
    }
    ptrim(out)
}

pub(crate) fn psub(zp: Zp, a: &[u64], b: &[u64]) -> Vec<u64> {
    let n = a.len().max(b.len());
    ptrim(
        (0..n)
            .map(|i| zp.sub(a.get(i).copied().unwrap_or(0), b.get(i).copied().unwrap_or(0)))
            .collect(),
    )
}

/// Division with remainder by a nonzero divisor.
pub(crate) fn pdivmod(zp: Zp, a: &[u64], b: &[u64]) -> Option<(Vec<u64>, Vec<u64>)> {
    let inv = zp.inv(*b.last()?)?;
    let db = b.len() - 1;
    let mut r = a.to_vec();
    let mut q = vec![0u64; r.len().saturating_sub(db)];
    while r.len() > db {
        let top = zp.mul(r.pop().unwrap_or(0), inv);
        if top == 0 {
            continue;
        }
        let offset = r.len() - db;
        for (i, &y) in b[..db].iter().enumerate() {
            r[offset + i] = zp.sub(r[offset + i], zp.mul(top, y));
        }
        q[offset] = top;
    }
    Some((ptrim(q), ptrim(r)))
}

pub(crate) fn pgcd(zp: Zp, a: &[u64], b: &[u64]) -> Vec<u64> {
    let (mut x, mut y) = (ptrim(a.to_vec()), ptrim(b.to_vec()));
    while !y.is_empty() {
        let Some((_, r)) = pdivmod(zp, &x, &y) else {
            break;
        };
        x = core::mem::replace(&mut y, r);
    }
    match x.last().and_then(|&l| zp.inv(l)) {
        Some(inv) => x.iter().map(|&c| zp.mul(c, inv)).collect(),
        None => x,
    }
}

fn pevaluate(zp: Zp, a: &[u64], x: u64) -> u64 {
    a.iter().rev().fold(0, |acc, &c| zp.add(zp.mul(acc, x), c))
}

/// The interpolating polynomial through (xs[i], ys[i]) (Newton's divided differences).
fn interpolate(zp: Zp, xs: &[u64], ys: &[u64]) -> Option<Vec<u64>> {
    let n = xs.len();
    let mut d = ys.to_vec();
    for j in 1..n {
        for i in (j..n).rev() {
            let den = zp.inv(zp.sub(xs[i], xs[i - j]))?;
            d[i] = zp.mul(zp.sub(d[i], d[i - 1]), den);
        }
    }
    let mut out = vec![d[n - 1]];
    for i in (0..n - 1).rev() {
        let shifted = pmul(zp, &out, &[zp.neg(xs[i]), 1]);
        out = psub(zp, &shifted, &[zp.neg(d[i])]);
    }
    Some(ptrim(out))
}

/// The rational function through the points by maximal quotient rational reconstruction with threshold T = 2
/// (Monagan 2004, as Javadi's thesis uses it, Thm 3.21): the denominator monic, coprime to the numerator and nonzero at
/// every point; `None` when no quotient reaches the threshold.
fn rational_function(zp: Zp, xs: &[u64], ys: &[u64]) -> Option<(Vec<u64>, Vec<u64>)> {
    let u = interpolate(zp, xs, ys)?;
    if u.is_empty() {
        return (xs.len() >= THRESHOLD).then(|| (Vec::new(), vec![1]));
    }
    let mut m = vec![1u64];
    for &x in xs {
        m = pmul(zp, &m, &[zp.neg(x), 1]);
    }
    let (mut r0, mut r1) = (m, u);
    let (mut t0, mut t1) = (Vec::new(), vec![1u64]);
    let mut best: Option<(Vec<u64>, Vec<u64>)> = None;
    let mut top = THRESHOLD - 1;
    while !r1.is_empty() {
        let (q, r2) = pdivmod(zp, &r0, &r1)?;
        if q.len() > top + 1 {
            top = q.len() - 1;
            best = Some((r1.clone(), t1.clone()));
        }
        let qt = pmul(zp, &q, &t1);
        let t2 = psub(zp, &t0, &qt);
        r0 = core::mem::replace(&mut r1, r2);
        t0 = core::mem::replace(&mut t1, t2);
    }
    let (n, d) = best?;
    if pgcd(zp, &n, &d).len() != 1 || xs.iter().any(|&x| pevaluate(zp, &d, x) == 0) {
        return None;
    }
    let inv = zp.inv(*d.last()?)?;
    let scale = |p: &[u64]| p.iter().map(|&c| zp.mul(c, inv)).collect::<Vec<u64>>();
    Some((scale(&n), scale(&d)))
}

/// One run of the loops for a fixed degree and target.
struct Run<'p> {
    problem: &'p Problem,
    target: Target,
    degree: usize,
    slots: usize,
    lead: usize,
    seeds: Seeds,
}

impl Run<'_> {
    /// The target's coordinates at a point, slot by slot (slot i·D + e for xⁱ times basis element e).
    fn point(&mut self, ctx: &mut Ctx, red: &Reduced<'_>, point: &[u64]) -> Res<Step<Vec<u64>>> {
        let Some((ring, [a, b])) = red.at(ctx, point)? else {
            return Ok(Err(Fail::Bad));
        };
        Ok(match image(ctx, &ring, &a, &b, self.target)? {
            Outcome::Image(d, t) if d == self.degree && t.len() * self.problem.dim == self.slots => Ok(t.concat()),
            Outcome::Image(d, _) if d > self.degree => Err(Fail::Unlucky),
            Outcome::Image(..) => Err(Fail::Form),
            Outcome::Bad => Err(Fail::Bad),
            Outcome::Unlucky => Err(Fail::Unlucky),
        })
    }

    /// Subroutine P: the target's slot polynomials over F_p in coordinates below `active` (the others at `fixed`),
    /// the last active coordinate dense, normalized so that L's leading coefficient is 1.
    fn dense(&mut self, ctx: &mut Ctx, red: &Reduced<'_>, active: usize, fixed: &[u64]) -> Res<Step<Vec<Terms>>> {
        let (zp, k) = (red.zp, self.problem.k);
        if active == 0 {
            return Ok(self.point(ctx, red, fixed)?.map(|v| {
                v.into_iter()
                    .map(|x| if x == 0 { Vec::new() } else { vec![(vec![0; k], x)] })
                    .collect()
            }));
        }
        let c = active - 1;
        let mut misses = 0;
        let mut points = Vec::new();
        let (form, mut table) = loop {
            let a = self.seeds.nonzero(zp);
            let mut at = vec![a];
            at.extend_from_slice(fixed);
            match self.dense(ctx, red, c, &at)? {
                Ok(first) => {
                    points.push(a);
                    break (support(&first), vec![coefficients(&first)]);
                }
                Err(Fail::Bad | Fail::Unlucky) if misses < MISSES => misses += 1,
                Err(f) => return Ok(Err(f)),
            }
        };
        let mut failed = 0usize;
        loop {
            if points.len() >= MAX_DENSE {
                return Ok(Err(Fail::GiveUp));
            }
            let a = loop {
                let a = self.seeds.nonzero(zp);
                if !points.contains(&a) {
                    break a;
                }
            };
            let mut at = vec![a];
            at.extend_from_slice(fixed);
            match self.sparse(ctx, red, c, &form, &at)? {
                Ok(v) => {
                    points.push(a);
                    table.push(v);
                }
                Err(Fail::Bad | Fail::Unlucky) => {
                    misses += 1;
                    if misses > points.len() + MISSES {
                        return Ok(Err(Fail::Unlucky));
                    }
                    continue;
                }
                Err(f) => return Ok(Err(f)),
            }
            if let Some(out) = rebuild(ctx, zp, &points, &table, &form, c, &mut failed)? {
                return Ok(Ok(out));
            }
        }
    }

    /// Subroutine S: the target's coefficients on `form` (slot by slot, L's leading one fixed to 1) by sparse
    /// interpolation of the coordinates below `active` at geometric points, the others at `fixed`.
    fn sparse(
        &mut self,
        ctx: &mut Ctx,
        red: &Reduced<'_>,
        active: usize,
        form: &Form,
        fixed: &[u64],
    ) -> Res<Step<Vec<Vec<u64>>>> {
        let zp = red.zp;
        let on_form = |v: &[u64]| -> Step<()> {
            match form.iter().zip(v).any(|(ms, &x)| ms.is_empty() && x != 0) {
                true => Err(Fail::Form),
                false => Ok(()),
            }
        };
        if active == 0 {
            let v = match self.point(ctx, red, fixed)? {
                Ok(v) => v,
                Err(f) => return Ok(Err(f)),
            };
            if let Err(f) = on_form(&v) {
                return Ok(Err(f));
            }
            return Ok(Ok(form
                .iter()
                .zip(v)
                .map(|(ms, x)| if ms.is_empty() { Vec::new() } else { vec![x] })
                .collect()));
        }
        let lead = self.lead;
        let sizes: Vec<usize> = form.iter().map(Vec::len).collect();
        let nmax = sizes.iter().copied().max().unwrap_or(1);
        let nl = sizes[lead];
        let mut partners: Vec<usize> = (0..form.len()).filter(|&s| s != lead && sizes[s] > 0).collect();
        partners.sort_by_key(|&s| core::cmp::Reverse(sizes[s]));
        if nl > 1 && partners.is_empty() {
            return Ok(Err(Fail::Content));
        }
        let mut misses = 0;
        'attempts: loop {
            if misses > MISSES {
                return Ok(Err(Fail::Unlucky));
            }
            let alpha: Vec<u64> = (0..active).map(|_| self.seeds.nonzero(zp)).collect();
            let nodes: Vec<Vec<u64>> = form
                .iter()
                .map(|ms| ms.iter().map(|m| monomial_value(zp, &m[..active], &alpha)).collect())
                .collect();
            if !nodes.iter().all(|ns| distinct(ns)) {
                misses += 1;
                continue;
            }
            let needed = if nl <= 1 {
                nmax
            } else {
                nmax.max(nl + sizes[partners[0]] - 1)
            };
            let mut wanted = needed + 1;
            let mut images: Vec<Vec<u64>> = Vec::with_capacity(wanted);
            // β_m = α^(m+1): the sequence avoids the point (1, …, 1), which an unlucky fixture can hit every time.
            let mut point = alpha.clone();
            let scale = loop {
                while images.len() < wanted {
                    let mut at = point.clone();
                    at.extend_from_slice(fixed);
                    match self.point(ctx, red, &at)? {
                        Ok(v) => {
                            if let Err(f) = on_form(&v) {
                                return Ok(Err(f));
                            }
                            images.push(v);
                        }
                        Err(Fail::Bad | Fail::Unlucky) => {
                            misses += 1;
                            continue 'attempts;
                        }
                        Err(f) => return Ok(Err(f)),
                    }
                    for (x, &a) in point.iter_mut().zip(&alpha) {
                        *x = zp.mul(*x, a);
                    }
                }
                if nl <= 1 {
                    break vec![1u64];
                }
                match joint(ctx, zp, lead, &nodes, &images, &partners)? {
                    Solution::Unique(l) => break l,
                    Solution::Inconsistent => return Ok(Err(Fail::Form)),
                    Solution::Under if wanted < 2 * nmax => wanted += 1,
                    Solution::Under => return Ok(Err(Fail::Content)),
                }
            };
            return finish_sparse(ctx, zp, lead, &nodes, &images, scale);
        }
    }
}

/// L's coefficients (the leading one 1) solved jointly with one partner coefficient from the ratio equations
/// C_P(β_m) = v_{P,m}·L(β_m), partners tried in decreasing size (Javadi, Thm 3.28).
fn joint(
    ctx: &mut Ctx,
    zp: Zp,
    lead: usize,
    nodes: &[Vec<u64>],
    images: &[Vec<u64>],
    partners: &[usize],
) -> Res<Solution> {
    let nl = nodes[lead].len();
    for &s in partners {
        let np = nodes[s].len();
        let unknowns = nl - 1 + np;
        ctx.tick((images.len() * unknowns * unknowns) as u64)?;
        let rows = images
            .iter()
            .enumerate()
            .map(|(m, v)| {
                let m = m as u64 + 1;
                let mut row = Vec::with_capacity(unknowns + 1);
                for &k in &nodes[lead][1..] {
                    row.push(zp.neg(zp.mul(v[s], zp.pow(k, m))));
                }
                for &k in &nodes[s] {
                    row.push(zp.pow(k, m));
                }
                row.push(zp.mul(v[s], zp.pow(nodes[lead][0], m)));
                row
            })
            .collect();
        match solve(zp, rows, unknowns) {
            Solution::Unique(x) => {
                let mut l = vec![1u64];
                l.extend_from_slice(&x[..nl - 1]);
                return Ok(Solution::Unique(l));
            }
            Solution::Inconsistent => return Ok(Solution::Inconsistent),
            Solution::Under => {}
        }
    }
    Ok(Solution::Under)
}

/// Every other coefficient from its transposed Vandermonde system, then every image checked (the extra one catches a
/// wrong form).
fn finish_sparse(
    ctx: &mut Ctx,
    zp: Zp,
    lead: usize,
    nodes: &[Vec<u64>],
    images: &[Vec<u64>],
    scale: Vec<u64>,
) -> Res<Step<Vec<Vec<u64>>>> {
    let at = |cs: &[u64], ks: &[u64], m: u64| -> u64 {
        cs.iter()
            .zip(ks)
            .fold(0, |acc, (&c, &k)| zp.add(acc, zp.mul(c, zp.pow(k, m))))
    };
    let lv: Vec<u64> = (0..images.len())
        .map(|m| at(&scale, &nodes[lead], m as u64 + 1))
        .collect();
    let mut out = Vec::with_capacity(nodes.len());
    for (s, ks) in nodes.iter().enumerate() {
        ctx.tick((ks.len() * ks.len() + images.len() * ks.len()) as u64)?;
        let cs = if s == lead {
            scale.clone()
        } else if ks.is_empty() {
            Vec::new()
        } else {
            // Σⱼ cⱼ·kⱼ^(m+1) = rhs_m: the transposed Vandermonde system in dⱼ = cⱼ·kⱼ.
            let rhs: Vec<u64> = (0..ks.len()).map(|m| zp.mul(images[m][s], lv[m])).collect();
            let solved = transposed_vandermonde(zp, ks, &rhs).and_then(|ds| {
                ds.iter()
                    .zip(ks)
                    .map(|(&d, &k)| zp.inv(k).map(|i| zp.mul(d, i)))
                    .collect()
            });
            match solved {
                Some(cs) => cs,
                None => return Ok(Err(Fail::Form)),
            }
        };
        let consistent = images
            .iter()
            .enumerate()
            .all(|(m, v)| at(&cs, ks, m as u64 + 1) == zp.mul(v[s], lv[m]));
        if !consistent {
            return Ok(Err(Fail::Form));
        }
        out.push(cs);
    }
    Ok(Ok(out))
}

/// P's dense step: every coefficient a rational function of the dense coordinate `c`, rebuilt by MQRR (the one that
/// failed last tried first), then all brought over their least common denominator. `None` until all succeed.
fn rebuild(
    ctx: &mut Ctx,
    zp: Zp,
    points: &[u64],
    table: &[Vec<Vec<u64>>],
    form: &Form,
    c: usize,
    failed: &mut usize,
) -> Res<Option<Vec<Terms>>> {
    let index: Vec<(usize, usize)> = form
        .iter()
        .enumerate()
        .flat_map(|(s, ms)| (0..ms.len()).map(move |j| (s, j)))
        .collect();
    if points.len() < THRESHOLD + 1 || index.is_empty() {
        return Ok(None);
    }
    let n = points.len();
    let mut fractions = vec![(Vec::new(), Vec::new()); index.len()];
    let start = *failed % index.len();
    for step in 0..index.len() {
        let i = (start + step) % index.len();
        let (s, j) = index[i];
        ctx.tick((n * n) as u64)?;
        let ys: Vec<u64> = table.iter().map(|row| row[s][j]).collect();
        match rational_function(zp, points, &ys) {
            Some(f) => fractions[i] = f,
            None => {
                *failed = i;
                return Ok(None);
            }
        }
    }
    let mut lcm = vec![1u64];
    for (_, d) in &fractions {
        let g = pgcd(zp, &lcm, d);
        let Some((q, _)) = pdivmod(zp, d, &g) else {
            return Ok(None);
        };
        lcm = pmul(zp, &lcm, &q);
    }
    let mut out: Vec<Terms> = vec![Vec::new(); form.len()];
    for ((s, j), (num, den)) in index.iter().zip(&fractions) {
        let Some((cofactor, _)) = pdivmod(zp, &lcm, den) else {
            return Ok(None);
        };
        for (e, &v) in pmul(zp, num, &cofactor).iter().enumerate() {
            if v != 0 {
                let mut m = form[*s][*j].clone();
                m[c] = e as u64;
                out[*s].push((m, v));
            }
        }
    }
    for t in &mut out {
        t.sort_by(|x, y| y.0.cmp(&x.0));
    }
    Ok(Some(out))
}

/// The degree of the GCD from the first lucky-looking image at random points.
fn probe(ctx: &mut Ctx, red: &Reduced<'_>, seeds: &mut Seeds) -> Res<Option<usize>> {
    for _ in 0..MISSES {
        let point: Vec<u64> = (0..red.problem.k).map(|_| seeds.nonzero(red.zp)).collect();
        let Some((ring, [a, b])) = red.at(ctx, &point)? else {
            continue;
        };
        if let Outcome::Image(d, _) = image(ctx, &ring, &a, &b, Target::Gcd)? {
            return Ok(Some(d));
        }
    }
    Ok(None)
}

/// The smallest of the GCD and the two cofactors, with its degree (the GCD on ties).
fn choose(degree: usize, degrees: [usize; 2]) -> (Target, usize) {
    let mut best = (Target::Gcd, degree);
    for (t, d) in [
        (Target::First, degrees[0] - degree),
        (Target::Second, degrees[1] - degree),
    ] {
        if d < best.1 {
            best = (t, d);
        }
    }
    best
}

/// The least common multiple of the denominators.
fn common_denominator(ctx: &mut Ctx, rats: &[Vec<Rational>]) -> Res<BigInt> {
    let mut l = BigInt::ONE;
    for q in rats.iter().flatten() {
        let g = igcd(ctx, &l, q.denominator())?;
        let f = iquot(ctx, q.denominator(), &g)?;
        l = imul(ctx, &l, &f)?;
    }
    Ok(l)
}

/// The candidate over K from rebuilt rational coefficients on the form: coordinate (i, e) is C_{i,e}/L.
fn candidate(
    ctx: &mut Ctx,
    r: &PolyRing<K<'_>>,
    problem: &Problem,
    form: &Form,
    rats: &[Vec<Rational>],
    lead: usize,
) -> Res<P> {
    let (k, dim) = (problem.k, problem.dim);
    let ring = ZRing::new(k);
    let l = common_denominator(ctx, rats)?;
    let mut nums = Vec::with_capacity(form.len());
    for (ms, qs) in form.iter().zip(rats) {
        let mut terms = Vec::with_capacity(ms.len());
        for (m, q) in ms.iter().zip(qs) {
            let scaled = imul(ctx, q.numerator(), &l)?;
            let coefficient = iquot(ctx, &scaled, q.denominator())?;
            terms.push(Term {
                powers: m.clone(),
                coefficient,
            });
        }
        nums.push(ring.make(ctx, terms)?);
    }
    let base = r.base.tower.base();
    let tower = base.tower();
    let mut coefficients = Vec::with_capacity(form.len() / dim);
    for (i, chunk) in nums.chunks(dim).enumerate() {
        let mut coords = Vec::with_capacity(dim);
        for (e, num) in chunk.iter().enumerate() {
            coords.push(if i * dim == lead {
                if e == 0 { base.one() } else { base.zero() }
            } else {
                tower.make(ctx, k, num.clone(), nums[lead].clone())?
            });
        }
        coefficients.push(r.base.native(ctx, &coords)?);
    }
    r.make(ctx, coefficients)
}

/// `a / g` when `g` divides `a`.
fn exact(ctx: &mut Ctx, r: &PolyRing<K<'_>>, a: &P, g: &P) -> Res<Option<P>> {
    let d = divide(ctx, r, a, g)?;
    Ok(d.remainder.is_zero().then_some(d.quotient))
}

/// The GCD and both cofactors from the target's candidate, by exact division over K; `None` when one does not divide.
fn finish(ctx: &mut Ctx, r: &PolyRing<K<'_>>, inputs: [&P; 2], target: Target, candidate: P) -> Res<Option<Found>> {
    let gcd = match target {
        Target::Gcd => candidate,
        Target::First | Target::Second => {
            let source = inputs[usize::from(target == Target::Second)];
            let Some(q) = exact(ctx, r, source, &candidate)? else {
                return Ok(None);
            };
            monic(ctx, r, &q)?
        }
    };
    let (Some(qa), Some(qb)) = (exact(ctx, r, inputs[0], &gcd)?, exact(ctx, r, inputs[1], &gcd)?) else {
        return Ok(None);
    };
    Ok(Some(Found {
        gcd,
        quotients: [qa, qb],
    }))
}

/// One image at a fresh prime compared with the candidate's coefficients there: false only on a disagreement.
fn agrees(ctx: &mut Ctx, run: &mut Run<'_>, primes: &mut Primes, form: &Form, rats: &[Vec<Rational>]) -> Res<bool> {
    let zp = Zp::new(primes.next_prime(ctx)?)?;
    let mut residues = Vec::with_capacity(rats.len());
    for qs in rats {
        let mut row = Vec::with_capacity(qs.len());
        for q in qs {
            match zp.rational(ctx, q)? {
                Some(v) => row.push(v),
                None => return Ok(true),
            }
        }
        residues.push(row);
    }
    let red = Reduced::new(ctx, run.problem, zp)?;
    for _ in 0..MISSES {
        let point: Vec<u64> = (0..run.problem.k).map(|_| run.seeds.nonzero(zp)).collect();
        let Ok(v) = run.point(ctx, &red, &point)? else {
            continue;
        };
        let value = |s: usize| -> u64 {
            form[s]
                .iter()
                .zip(&residues[s])
                .fold(0, |acc, (m, &c)| zp.add(acc, zp.mul(c, monomial_value(zp, m, &point))))
        };
        let l = value(run.lead);
        return Ok((0..form.len()).all(|s| value(s) == zp.mul(v[s], l)));
    }
    Ok(true)
}

/// The monic GCD of two nonzero polynomials over K with both cofactors, by the sparse modular GCD; `None` when it
/// gives up within its caps (then the caller's Euclidean GCD decides). Its answer is unproved: the caller certifies it.
pub(crate) fn sparse_gcd(ctx: &mut Ctx, r: &PolyRing<K<'_>>, a: &P, b: &P) -> Res<Option<Found>> {
    ctx.producer("sparse_modular_gcd")?;
    if a.is_zero() || b.is_zero() {
        return Ok(None);
    }
    if a.degree() == 0 || b.degree() == 0 {
        return Ok(Some(Found {
            gcd: r.one(),
            quotients: [a.clone(), b.clone()],
        }));
    }
    let problem = Problem::new(ctx, r, a, b)?;
    let mut primes = Primes::new();
    for restart in 0..RESTARTS {
        let mut seeds = Seeds::new(0x9A_2A00 + restart as u64);
        let zp = Zp::new(primes.next_prime(ctx)?)?;
        let red = Reduced::new(ctx, &problem, zp)?;
        let Some(degree) = probe(ctx, &red, &mut seeds)? else {
            continue;
        };
        let (target, nt) = choose(degree, problem.degrees);
        if nt == 0 {
            if let Some(found) = finish(ctx, r, [a, b], target, r.one())? {
                return Ok(Some(found));
            }
            continue;
        }
        let dim = problem.dim;
        let mut run = Run {
            problem: &problem,
            target,
            degree,
            slots: (nt + 1) * dim,
            lead: nt * dim,
            seeds,
        };
        let Ok(first) = run.dense(ctx, &red, problem.k, &[])? else {
            continue;
        };
        let form = support(&first);
        let mut acc = Accumulator::new();
        acc.combine(ctx, zp, &coefficients(&first))?;
        // Whether the accumulator holds a prime not yet tried for a candidate.
        let mut fresh = true;
        for _ in 0..PRIMES {
            if fresh
                && let Some(rats) = acc.reconstruct(ctx)?
                && agrees(ctx, &mut run, &mut primes, &form, &rats)?
            {
                let c = candidate(ctx, r, &problem, &form, &rats, run.lead)?;
                if let Some(found) = finish(ctx, r, [a, b], target, c)? {
                    return Ok(Some(found));
                }
            }
            let zp = Zp::new(primes.next_prime(ctx)?)?;
            let red = Reduced::new(ctx, &problem, zp)?;
            fresh = match run.sparse(ctx, &red, problem.k, &form, &[])? {
                Ok(v) => {
                    acc.combine(ctx, zp, &v)?;
                    true
                }
                Err(Fail::Form) => break,
                Err(_) => false,
            };
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests;
