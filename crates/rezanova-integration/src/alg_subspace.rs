// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L48 (PORT4 G15d): Khuri-Makdisi subspaces over GR(p^r, f), checked and produced (owner decision 31 of 2026-12-14;
//! the second outside review's check in `.task_tmp/port4-g15/review-check-g15d-subspace`).
//!
//! **Spaces.** V(m) = L(m·(x)∞) with the basis xʲηᵢ (j ≤ m − δᵢ), coordinates η-major then by degree; products by the
//! η-table (L47). With D₀ = r₀·(x)∞ of degree d₀ = n·r₀ ≥ 2g + 1, a point x = \[D − D₀\] (D effective of degree d₀) is
//! W_D = L(2D₀ − D) ⊂ V(2r₀) (Mascot, *Hensel-lifting torsion points on Jacobians and Galois representations*, arXiv
//! 1808.03939v3, §2.1, the medium model of Khuri-Makdisi). Every space used has degree ≥ 2g + 1, so H¹ = 0 on the
//! special fibre and each true space H⁰(𝒳ᵣ, M) is free of rank χ(M), commutes with base change and is a direct summand
//! of its V(m) (its cokernel is H⁰ of M on a finite flat divisor): 𝒳ᵣ is glued from two affine charts, so Rⁱf_* = 0
//! for i ≥ 2 (Čech); R¹f_* commutes with base change (Stacks Project, Tag 0EX3, Lemma 32.19.1), so it vanishes by
//! Nakayama; then f_*M is free and commutes with base change (Tag 0D4E, Lemma 36.32.4). H⁰(𝒳ᵣ, O) = GR comes from the
//! weight-zero basis element, not from base change (H¹(O) ≠ 0).
//!
//! **Systematic form.** A subspace of rank k is given by pivot rows I (strictly increasing) and a block X: its basis
//! has the identity on I and X on the other rows J. Over GR this is a free direct summand of rank k; v lies in it iff
//! v_J = X·v_I, and res(v) = v_J − X·v_I are coordinates on the quotient. A claimed subspace S of the right rank that
//! contains (or is contained in) the true space T equals it: both are direct summands of rank k, so S̄ = T̄ and
//! Nakayama (p nilpotent) gives S = T.
//!
//! **Three checked operations.**
//! 1. The product W₁·W₂ by chosen products (the second review's S8): k index pairs and a k × k matrix Q over F_q
//!    with Q·(the products' pivot rows mod p) = 1. Then W₁₂ = span(chosen products) ⊆ the true product space, so equal;
//!    soundness needs no surjectivity (Khuri-Makdisi, *Linear algebra algorithms for divisors on an algebraic curve*,
//!    Math. Comp. 73 (2004), Lemma 2.2, is the producer's: both degrees ≥ 2g + 1).
//! 2. Division {v ∈ V(a) : v·S ⊆ W} by a set S that generates the line bundle on the special fibre (hence on 𝒳ᵣ, whose
//!    points are those of the fibre): H⁰(O(aD₀ − D₁)) (Khuri-Makdisi 2004, Lemma/Algorithm 2.3). The result lies in
//!    the true quotient and has its rank. S is {η₀, x^(r₀)·η₀} for O(D₀) (η₀ the weight-zero basis element, a unit
//!    constant; zero loci r₀(x)∞ and r₀(x)₀, disjoint), else a full basis of a space of degree ≥ 2g.
//! 3. f·V(m) for f with f̄ ≠ 0: multiplication by f is an isomorphism onto H⁰ of the residual divisor's bundle, a
//!    relative effective Cartier divisor because f̄ ≠ 0 on the integral fibre (Stacks Project, Tag 062Y, Lemma
//!    31.19.9: a locally principal closed subscheme whose fibres are effective Cartier divisors).
//!
//! **The add-flip** (Mascot, Alg. 3, deterministic): W₁₂ = W₁·W₂ ⊂ V(4r₀); W′₁₂ = {v ∈ V(3r₀) : v·η₀, v·x^(r₀)η₀ ∈
//! W₁₂} = L(3D₀ − D₁ − D₂); f its first basis vector ((f) = D₁ + D₂ + D₃ − 3D₀); W₁₂₃ = f·V(2r₀); W₃ = {v ∈ V(2r₀) :
//! v·W′₁₂ ⊆ W₁₂₃} = L(2D₀ − D₃). Then x₁ + x₂ + x₃ = 0.
//!
//! **The end test** at level r ≥ 2 on W_F: Φ: V(r₀) → (V(2r₀)/W_F)², v ↦ (res(v·η₀), res(v·x^(r₀)η₀)), whose kernel is
//! H⁰(𝒳ᵣ, O(D₀ − F)) (op. 2). F₀ with F̄₀ ≠ 0 and Φ(F₀) ≡ 0 (mod p^(r−1)) makes the bundle trivial on 𝒳_(r−1) with
//! H⁰ = GR_(r−1)·F₀ (H⁰(O) = GR from the weight-zero basis element); κ = Φ(F₀)/p^(r−1) mod p and λ with λ(Φ̄(V̄(r₀))) = 0,
//! λ(κ) ≠ 0 show it is not trivial on 𝒳ᵣ (a generator G ≡ c·F₀ would give c̄κ + Φ̄(l̄) = 0 in a free module). Complete:
//! κ = Φ̄(l̄) makes F₀ − p^(r−1)·l a generator.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use crate::alg_katz::matrix_product;
use crate::alg_lift_curve::{GP, LiftedCurve};
use crate::alg_matrix::invert_determinant;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, Ring};
use crate::fq::{Fq, FqE};
use crate::gr::{Gr, GrE};
use crate::linear::{LinearSystem, Outcome, solve_linear_system};

const FAIL: Code = Code::VerificationFailed;

/// A vector of V(m) over GR.
pub type Vector = Vec<GrE>;

/// GR, from the curve's polynomial ring.
pub fn ring(lc: &LiftedCurve) -> &Gr {
    &lc.x.base
}

/// dim V(m).
pub fn dim(lc: &LiftedCurve, m: usize) -> usize {
    lc.weights
        .iter()
        .map(|d| {
            if (m as u64) >= *d {
                (m as u64 - d + 1) as usize
            } else {
                0
            }
        })
        .sum()
}

pub(crate) fn to_polys(ctx: &mut Ctx, lc: &LiftedCurve, v: &[GrE], m: usize) -> Res<Vec<GP>> {
    demand(v.len() == dim(lc, m), FAIL, "a vector of V(m)")?;
    let mut out = Vec::with_capacity(lc.n);
    let mut at = 0;
    for d in &lc.weights {
        let len = if (m as u64) >= *d {
            (m as u64 - d + 1) as usize
        } else {
            0
        };
        out.push(lc.x.make(ctx, v[at..at + len].to_vec())?);
        at += len;
    }
    Ok(out)
}

fn from_polys(lc: &LiftedCurve, ps: &[GP], m: usize) -> Res<Vector> {
    let g = ring(lc);
    let mut out = Vec::with_capacity(dim(lc, m));
    for (p, d) in ps.iter().zip(&lc.weights) {
        let len = if (m as u64) >= *d {
            (m as u64 - d + 1) as usize
        } else {
            0
        };
        demand(p.is_zero() || p.degree() < len as isize, FAIL, "a product inside V(m)")?;
        for j in 0..len {
            out.push(p.coefficients().get(j).cloned().unwrap_or_else(|| g.zero()));
        }
    }
    Ok(out)
}

/// a·b for a ∈ V(ma), b ∈ V(mb), in V(ma + mb).
pub fn mul(ctx: &mut Ctx, lc: &LiftedCurve, a: &[GrE], ma: usize, b: &[GrE], mb: usize) -> Res<Vector> {
    let pa = to_polys(ctx, lc, a, ma)?;
    let pb = to_polys(ctx, lc, b, mb)?;
    let p = crate::alg_katz::table_product(ctx, &lc.x, &lc.eta, &pa, &pb)?;
    from_polys(lc, &p, ma + mb)
}

/// v ∈ V(m) as a vector of V(m2), m2 ≥ m.
pub fn embed(ctx: &mut Ctx, lc: &LiftedCurve, v: &[GrE], m: usize, m2: usize) -> Res<Vector> {
    demand(m2 >= m, FAIL, "an embedding V(m) ⊆ V(m′)")?;
    let p = to_polys(ctx, lc, v, m)?;
    from_polys(lc, &p, m2)
}

/// x^t·η₀ in V(t), η₀ the weight-zero basis element.
pub fn monomial(lc: &LiftedCurve, t: usize) -> Res<Vector> {
    let g = ring(lc);
    let Some(i0) = lc.weights.iter().position(|d| *d == 0) else {
        return fail(FAIL, "a weight-zero basis element");
    };
    let mut v = vec![g.zero(); dim(lc, t)];
    let start: usize = lc.weights[..i0]
        .iter()
        .map(|d| {
            if (t as u64) >= *d {
                (t as u64 - d + 1) as usize
            } else {
                0
            }
        })
        .sum();
    v[start + t] = g.one();
    Ok(v)
}

fn unit_vectors(lc: &LiftedCurve, m: usize) -> Vec<Vector> {
    let g = ring(lc);
    let n = dim(lc, m);
    (0..n)
        .map(|i| (0..n).map(|j| if i == j { g.one() } else { g.zero() }).collect())
        .collect()
}

/// A subspace in systematic form (module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct Systematic {
    /// m: the subspace lies in V(m).
    pub level: usize,
    /// I, strictly increasing.
    pub pivots: Vec<usize>,
    /// X: rows the other coordinates J in increasing order, columns the pivots.
    pub block: Vec<Vec<GrE>>,
}

impl Systematic {
    /// J.
    pub fn others(&self, lc: &LiftedCurve) -> Vec<usize> {
        (0..dim(lc, self.level)).filter(|i| !self.pivots.contains(i)).collect()
    }

    /// Shape: pivots strictly increasing and in range, rank k, X of shape (dim − k) × k, entries reduced.
    pub fn check(&self, lc: &LiftedCurve, level: usize, rank: usize) -> Res<()> {
        let n = dim(lc, level);
        demand(self.level == level, FAIL, "a subspace of the expected V(m)")?;
        demand(
            self.pivots.len() == rank
                && self.pivots.windows(2).all(|w| w[0] < w[1])
                && self.pivots.last().is_none_or(|p| *p < n),
            FAIL,
            "pivots strictly increasing, in range, of the Riemann–Roch rank",
        )?;
        demand(
            self.block.len() == n - rank && self.block.iter().all(|r| r.len() == rank),
            FAIL,
            "a systematic block of the right shape",
        )?;
        for row in &self.block {
            for e in row {
                ring(lc).check(e)?;
            }
        }
        Ok(())
    }

    /// The basis: column c is the c-th pivot's unit vector plus X's column c on J.
    pub fn basis(&self, lc: &LiftedCurve) -> Vec<Vector> {
        let g = ring(lc);
        let n = dim(lc, self.level);
        let others = self.others(lc);
        (0..self.pivots.len())
            .map(|c| {
                let mut v = vec![g.zero(); n];
                v[self.pivots[c]] = g.one();
                for (r, j) in others.iter().enumerate() {
                    v[*j] = self.block[r][c].clone();
                }
                v
            })
            .collect()
    }

    /// res(v) = v_J − X·v_I.
    pub fn residue(&self, ctx: &mut Ctx, lc: &LiftedCurve, v: &[GrE]) -> Res<Vector> {
        let g = ring(lc);
        demand(v.len() == dim(lc, self.level), FAIL, "a vector of the subspace's V(m)")?;
        let others = self.others(lc);
        let mut out = Vec::with_capacity(others.len());
        for (r, j) in others.iter().enumerate() {
            let mut acc = v[*j].clone();
            for (c, i) in self.pivots.iter().enumerate() {
                if g.is_zero(&self.block[r][c]) || g.is_zero(&v[*i]) {
                    continue;
                }
                let t = g.mul(ctx, &self.block[r][c], &v[*i])?;
                acc = g.sub(ctx, &acc, &t)?;
            }
            out.push(acc);
        }
        Ok(out)
    }

    /// Whether v lies in the subspace.
    pub fn contains(&self, ctx: &mut Ctx, lc: &LiftedCurve, v: &[GrE]) -> Res<bool> {
        let g = ring(lc);
        Ok(self.residue(ctx, lc, v)?.iter().all(|e| g.is_zero(e)))
    }
}

/// The product by chosen products (module docs, op. 1).
#[derive(Clone, Debug, PartialEq)]
pub struct Product {
    /// W₁₂.
    pub space: Systematic,
    /// The chosen basis pairs (i, j).
    pub pairs: Vec<(usize, usize)>,
    /// Q over F_q.
    pub inverse: Vec<Vec<FqE>>,
}

/// One add-flip's data (module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct AddFlip {
    /// W₁·W₂.
    pub product: Product,
    /// W′₁₂.
    pub quotient: Systematic,
    /// f·V(2r₀).
    pub image: Systematic,
    /// W₃.
    pub result: Systematic,
}

/// The model's numbers: r₀, d₀ = n·r₀, g.
#[derive(Clone, Copy, Debug)]
pub struct Model {
    /// r₀.
    pub r0: usize,
    /// d₀.
    pub d0: usize,
    /// g.
    pub genus: usize,
}

impl Model {
    /// The model for r₀, checking d₀ ≥ 2g + 1.
    pub fn new(lc: &LiftedCurve, r0: usize) -> Res<Model> {
        let d0 = lc.n * r0;
        let genus = lc.genus as usize;
        demand(r0 >= 1 && d0 > 2 * genus, FAIL, "d₀ = n·r₀ ≥ 2g + 1")?;
        Ok(Model { r0, d0, genus })
    }

    /// The rank of a point's space W_D (d₀ + 1 − g).
    pub fn point_rank(&self) -> usize {
        self.d0 + 1 - self.genus
    }
}

fn residues_mod_p(ctx: &mut Ctx, g: &Gr, vs: &[Vector], rows: &[usize]) -> Res<Vec<Vec<FqE>>> {
    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        let mut line = Vec::with_capacity(vs.len());
        for v in vs {
            line.push(g.reduce(ctx, &v[*r])?);
        }
        out.push(line);
    }
    Ok(out)
}

fn identity_over(f: &Fq, n: usize) -> Vec<Vec<FqE>> {
    (0..n)
        .map(|i| (0..n).map(|j| if i == j { f.one() } else { f.zero() }).collect())
        .collect()
}

/// Op. 1: W₁₂ ⊂ V(a.level + b.level) of rank k from k chosen products.
pub fn check_product(
    ctx: &mut Ctx,
    lc: &LiftedCurve,
    a: &Systematic,
    b: &Systematic,
    p: &Product,
    rank: usize,
) -> Res<()> {
    let level = a.level + b.level;
    p.space.check(lc, level, rank)?;
    demand(p.pairs.len() == rank, FAIL, "one chosen product per rank")?;
    let ba = a.basis(lc);
    let bb = b.basis(lc);
    let mut products = Vec::with_capacity(rank);
    for (i, j) in &p.pairs {
        demand(*i < ba.len() && *j < bb.len(), FAIL, "a chosen pair in range")?;
        let v = mul(ctx, lc, &ba[*i], a.level, &bb[*j], b.level)?;
        demand(p.space.contains(ctx, lc, &v)?, FAIL, "a chosen product in W₁₂")?;
        products.push(v);
    }
    let g = ring(lc);
    let f = g.field();
    let block = residues_mod_p(ctx, g, &products, &p.space.pivots)?;
    demand(
        p.inverse.len() == rank && p.inverse.iter().all(|r| r.len() == rank),
        FAIL,
        "Q of the rank's size",
    )?;
    for row in &p.inverse {
        for e in row {
            f.check(e)?;
        }
    }
    let prod = matrix_product(ctx, f, &p.inverse, &block)?;
    demand(
        prod == identity_over(f, rank),
        FAIL,
        "the chosen products span W₁₂ (Q inverts their pivot rows)",
    )
}

/// Op. 2: `result` = {v ∈ V(result.level) : v·s ∈ target for s ∈ S}, each s of level `ms`, given its rank.
pub fn check_division(
    ctx: &mut Ctx,
    lc: &LiftedCurve,
    result: &Systematic,
    generators: &[(Vector, usize)],
    target: &Systematic,
) -> Res<()> {
    for v in result.basis(lc) {
        for (s, ms) in generators {
            let prod = mul(ctx, lc, &v, result.level, s, *ms)?;
            let prod = embed(ctx, lc, &prod, result.level + ms, target.level)?;
            demand(
                target.contains(ctx, lc, &prod)?,
                FAIL,
                "a quotient's product in its space",
            )?;
        }
    }
    Ok(())
}

/// Op. 3: `image` = f·V(m), f ∈ V(mf) with f̄ ≠ 0.
pub fn check_image(ctx: &mut Ctx, lc: &LiftedCurve, f: &[GrE], mf: usize, m: usize, image: &Systematic) -> Res<()> {
    let g = ring(lc);
    demand(f.iter().any(|e| g.is_unit(e)), FAIL, "f̄ ≠ 0")?;
    image.check(lc, mf + m, dim(lc, m))?;
    for e in unit_vectors(lc, m) {
        let v = mul(ctx, lc, f, mf, &e, m)?;
        demand(image.contains(ctx, lc, &v)?, FAIL, "f·V(m) in its image")?;
    }
    Ok(())
}

/// One add-flip from W₁, W₂ (points of rank d₀ + 1 − g in V(2r₀)); its result W₃ is checked to be L(2D₀ − D₃).
pub fn check_addflip(
    ctx: &mut Ctx,
    lc: &LiftedCurve,
    model: &Model,
    w1: &Systematic,
    w2: &Systematic,
    step: &AddFlip,
) -> Res<()> {
    let (r0, d0, g) = (model.r0, model.d0, model.genus);
    check_product(ctx, lc, w1, w2, &step.product, 2 * d0 + 1 - g)?;
    step.quotient.check(lc, 3 * r0, d0 + 1 - g)?;
    let one = monomial(lc, 0)?;
    let xr = monomial(lc, r0)?;
    check_division(ctx, lc, &step.quotient, &[(one, 0), (xr, r0)], &step.product.space)?;
    let qb = step.quotient.basis(lc);
    let f = &qb[0];
    check_image(ctx, lc, f, 3 * r0, 2 * r0, &step.image)?;
    step.result.check(lc, 2 * r0, d0 + 1 - g)?;
    let generators: Vec<(Vector, usize)> = qb.into_iter().map(|v| (v, 3 * r0)).collect();
    check_division(ctx, lc, &step.result, &generators, &step.image)
}

/// The end test's certificate (module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct EndTest {
    /// F₀ ∈ V(r₀).
    pub f0: Vector,
    /// λ on (V(2r₀)/W_F)² over F_q (the two residues' coordinates, in order).
    pub lambda: Vec<FqE>,
}

fn phi(ctx: &mut Ctx, lc: &LiftedCurve, r0: usize, wf: &Systematic, v: &[GrE]) -> Res<Vector> {
    let one = monomial(lc, 0)?;
    let xr = monomial(lc, r0)?;
    let a = mul(ctx, lc, v, r0, &one, 0)?;
    let a = embed(ctx, lc, &a, r0, 2 * r0)?;
    let b = mul(ctx, lc, v, r0, &xr, r0)?;
    let mut out = wf.residue(ctx, lc, &a)?;
    out.extend(wf.residue(ctx, lc, &b)?);
    Ok(out)
}

/// The end test (module docs): O(D₀ − F) trivial modulo p^(r−1), not modulo p^r.
pub fn check_end(ctx: &mut Ctx, lc: &LiftedCurve, model: &Model, wf: &Systematic, end: &EndTest) -> Res<()> {
    let g = ring(lc);
    let r = g.level();
    demand(r >= 2, FAIL, "the end test at a level r ≥ 2")?;
    let r0 = model.r0;
    demand(end.f0.len() == dim(lc, r0), FAIL, "F₀ ∈ V(r₀)")?;
    for e in &end.f0 {
        g.check(e)?;
    }
    demand(end.f0.iter().any(|e| g.is_unit(e)), FAIL, "F̄₀ ≠ 0")?;
    let values = phi(ctx, lc, r0, wf, &end.f0)?;
    let f = g.field();
    demand(end.lambda.len() == values.len(), FAIL, "λ on (V(2r₀)/W_F)²")?;
    let mut kappa = Vec::with_capacity(values.len());
    for v in &values {
        let Some(d) = g.digit(ctx, v, r - 1)? else {
            return fail(FAIL, "Φ(F₀) ≡ 0 (mod p^(r−1))");
        };
        kappa.push(d);
    }
    let pair = |ctx: &mut Ctx, a: &[FqE]| -> Res<FqE> {
        let mut acc = f.zero();
        for (l, x) in end.lambda.iter().zip(a) {
            let t = f.mul(ctx, l, x)?;
            acc = f.add(ctx, &acc, &t)?;
        }
        Ok(acc)
    };
    for l in &end.lambda {
        f.check(l)?;
    }
    for e in unit_vectors(lc, r0) {
        let v = phi(ctx, lc, r0, wf, &e)?;
        let reduced = v.iter().map(|x| g.reduce(ctx, x)).collect::<Res<Vec<_>>>()?;
        demand(f.is_zero(&pair(ctx, &reduced)?), FAIL, "λ kills Φ̄(V(r₀))")?;
    }
    demand(!f.is_zero(&pair(ctx, &kappa)?), FAIL, "λ(κ) ≠ 0")
}

// ---- The producer. ----

/// The systematic form of the span of `vectors` (in V(level)) by unit pivots, rows top to bottom; refuses a span that
/// is not a direct summand of the vectors' rank modulo p.
pub fn span(ctx: &mut Ctx, lc: &LiftedCurve, vectors: &[Vector], level: usize) -> Res<Systematic> {
    let g = ring(lc);
    let n = dim(lc, level);
    let mut cols: Vec<Vector> = vectors.to_vec();
    let mut used = vec![false; cols.len()];
    let mut pivots: Vec<(usize, usize)> = Vec::new();
    for row in 0..n {
        let Some(k) = (0..cols.len()).find(|c| !used[*c] && g.is_unit(&cols[*c][row])) else {
            continue;
        };
        let inv = g.inverse(ctx, &cols[k][row])?;
        let col = cols[k].iter().map(|x| g.mul(ctx, x, &inv)).collect::<Res<Vector>>()?;
        cols[k] = col;
        for c in 0..cols.len() {
            if c == k || g.is_zero(&cols[c][row]) {
                continue;
            }
            let t = cols[c][row].clone();
            let mut out = Vec::with_capacity(n);
            for (x, y) in cols[c].iter().zip(&cols[k]) {
                let ty = g.mul(ctx, &t, y)?;
                out.push(g.sub(ctx, x, &ty)?);
            }
            cols[c] = out;
        }
        used[k] = true;
        pivots.push((row, k));
    }
    for (c, col) in cols.iter().enumerate() {
        demand(
            used[c] || col.iter().all(|x| g.is_zero(x)),
            FAIL,
            "a span of full rank modulo p",
        )?;
    }
    let rows: Vec<usize> = pivots.iter().map(|(r, _)| *r).collect();
    let others: Vec<usize> = (0..n).filter(|i| !rows.contains(i)).collect();
    let block = others
        .iter()
        .map(|j| pivots.iter().map(|(_, k)| cols[*k][*j].clone()).collect())
        .collect();
    Ok(Systematic {
        level,
        pivots: rows,
        block,
    })
}

/// The kernel of the map with these rows (each of length `n`) by unit pivots; refuses a rank that drops modulo p.
pub fn kernel(ctx: &mut Ctx, g: &Gr, rows: &[Vector], n: usize) -> Res<Vec<Vector>> {
    let mut a: Vec<Vector> = rows.to_vec();
    let mut pivot_columns = Vec::new();
    let mut top = 0;
    for col in 0..n {
        let Some(k) = (top..a.len()).find(|i| g.is_unit(&a[*i][col])) else {
            continue;
        };
        a.swap(top, k);
        let inv = g.inverse(ctx, &a[top][col])?;
        let row = a[top].iter().map(|x| g.mul(ctx, x, &inv)).collect::<Res<Vector>>()?;
        a[top] = row;
        for i in 0..a.len() {
            if i == top || g.is_zero(&a[i][col]) {
                continue;
            }
            let t = a[i][col].clone();
            let mut out = Vec::with_capacity(n);
            for (x, y) in a[i].iter().zip(&a[top]) {
                let ty = g.mul(ctx, &t, y)?;
                out.push(g.sub(ctx, x, &ty)?);
            }
            a[i] = out;
        }
        pivot_columns.push(col);
        top += 1;
    }
    for row in &a[top..] {
        demand(
            row.iter().all(|x| g.is_zero(x)),
            FAIL,
            "a kernel of constant rank modulo p",
        )?;
    }
    let mut basis = Vec::new();
    for free in (0..n).filter(|c| !pivot_columns.contains(c)) {
        let mut v = vec![g.zero(); n];
        v[free] = g.one();
        for (i, pc) in pivot_columns.iter().enumerate() {
            v[*pc] = g.neg(ctx, &a[i][free])?;
        }
        basis.push(v);
    }
    Ok(basis)
}

/// Op. 1's producer: the product space and k chosen pairs with Q.
pub fn make_product(ctx: &mut Ctx, lc: &LiftedCurve, a: &Systematic, b: &Systematic) -> Res<Product> {
    let g = ring(lc);
    let f = g.field().clone();
    let ba = a.basis(lc);
    let bb = b.basis(lc);
    let level = a.level + b.level;
    let mut all = Vec::with_capacity(ba.len() * bb.len());
    let mut index = Vec::with_capacity(ba.len() * bb.len());
    for (i, u) in ba.iter().enumerate() {
        for (j, v) in bb.iter().enumerate() {
            all.push(mul(ctx, lc, u, a.level, v, b.level)?);
            index.push((i, j));
        }
    }
    let space = span(ctx, lc, &all, level)?;
    let rank = space.pivots.len();
    // Greedy choice: keep a product when its pivot rows mod p raise the rank.
    let mut chosen: Vec<usize> = Vec::new();
    let mut echelon: Vec<(usize, Vec<FqE>)> = Vec::new();
    for (t, v) in all.iter().enumerate() {
        if chosen.len() == rank {
            break;
        }
        let mut w = v.iter().map(|x| g.reduce(ctx, x)).collect::<Res<Vec<_>>>()?;
        w = space.pivots.iter().map(|p| w[*p].clone()).collect();
        for (pc, e) in &echelon {
            if f.is_zero(&w[*pc]) {
                continue;
            }
            let inv = f.inverse(ctx, &e[*pc])?;
            let c = f.mul(ctx, &w[*pc], &inv)?;
            for (x, y) in w.iter_mut().zip(e) {
                let cy = f.mul(ctx, &c, y)?;
                *x = f.sub(ctx, x, &cy)?;
            }
        }
        if let Some(pc) = w.iter().position(|x| !f.is_zero(x)) {
            echelon.push((pc, w));
            chosen.push(t);
        }
    }
    demand(chosen.len() == rank, FAIL, "products spanning modulo p")?;
    let products: Vec<Vector> = chosen.iter().map(|t| all[*t].clone()).collect();
    let block = residues_mod_p(ctx, g, &products, &space.pivots)?;
    let Some((inverse, _)) = invert_determinant(ctx, &f, &block)? else {
        return fail(FAIL, "an invertible pivot block");
    };
    Ok(Product {
        space,
        pairs: chosen.iter().map(|t| index[*t]).collect(),
        inverse,
    })
}

/// Op. 2's producer.
pub fn make_division(
    ctx: &mut Ctx,
    lc: &LiftedCurve,
    level: usize,
    generators: &[(Vector, usize)],
    target: &Systematic,
) -> Res<Systematic> {
    let g = ring(lc);
    let n = dim(lc, level);
    let basis = unit_vectors(lc, level);
    let mut rows: Vec<Vector> = Vec::new();
    for (s, ms) in generators {
        let mut images = Vec::with_capacity(n);
        for e in &basis {
            let prod = mul(ctx, lc, e, level, s, *ms)?;
            let prod = embed(ctx, lc, &prod, level + ms, target.level)?;
            images.push(target.residue(ctx, lc, &prod)?);
        }
        let m = images.first().map_or(0, Vec::len);
        for r in 0..m {
            rows.push(images.iter().map(|im| im[r].clone()).collect());
        }
    }
    let k = kernel(ctx, g, &rows, n)?;
    span(ctx, lc, &k, level)
}

/// Op. 3's producer.
pub fn make_image(ctx: &mut Ctx, lc: &LiftedCurve, f: &[GrE], mf: usize, m: usize) -> Res<Systematic> {
    let mut vs = Vec::with_capacity(dim(lc, m));
    for e in unit_vectors(lc, m) {
        vs.push(mul(ctx, lc, f, mf, &e, m)?);
    }
    span(ctx, lc, &vs, mf + m)
}

/// One add-flip's producer.
pub fn make_addflip(ctx: &mut Ctx, lc: &LiftedCurve, model: &Model, w1: &Systematic, w2: &Systematic) -> Res<AddFlip> {
    let r0 = model.r0;
    let product = make_product(ctx, lc, w1, w2)?;
    let one = monomial(lc, 0)?;
    let xr = monomial(lc, r0)?;
    let quotient = make_division(ctx, lc, 3 * r0, &[(one, 0), (xr, r0)], &product.space)?;
    let qb = quotient.basis(lc);
    let image = make_image(ctx, lc, &qb[0], 3 * r0, 2 * r0)?;
    let generators: Vec<(Vector, usize)> = qb.into_iter().map(|v| (v, 3 * r0)).collect();
    let result = make_division(ctx, lc, 2 * r0, &generators, &image)?;
    Ok(AddFlip {
        product,
        quotient,
        image,
        result,
    })
}

/// The end test's producer at this level: `Ok(Some)` when λ exists, `Ok(None)` when O(D₀ − F) is trivial modulo p^r
/// (raise the level), an error when N·D̄ is not principal.
pub fn make_end(ctx: &mut Ctx, lc: &LiftedCurve, model: &Model, wf: &Systematic) -> Res<Option<EndTest>> {
    let g = ring(lc);
    let f = g.field().clone();
    let r = g.level();
    let r0 = model.r0;
    let n = dim(lc, r0);
    let basis = unit_vectors(lc, r0);
    let mut columns = Vec::with_capacity(n);
    for e in &basis {
        let v = phi(ctx, lc, r0, wf, e)?;
        columns.push(v.iter().map(|x| g.reduce(ctx, x)).collect::<Res<Vec<FqE>>>()?);
    }
    let m = columns.first().map_or(0, Vec::len);
    let rows: Vec<Vec<FqE>> = (0..m).map(|i| columns.iter().map(|c| c[i].clone()).collect()).collect();
    let solve = |ctx: &mut Ctx, rhs: Vec<FqE>| -> Res<Outcome<FqE>> {
        let system = LinearSystem {
            columns: n,
            matrix: rows.clone(),
            rhs,
        };
        Ok(solve_linear_system(ctx, &f, &system)?.outcome)
    };
    // ker Φ̄ over F_q: one line when N·D̄ is principal.
    let Outcome::Consistent { nullspace, .. } = solve(ctx, vec![f.zero(); m])? else {
        return fail(FAIL, "a homogeneous system");
    };
    demand(
        nullspace.len() == 1,
        FAIL,
        "N·D̄ principal at 𝔭 (a one-dimensional kernel)",
    )?;
    let mut f0: Vector = nullspace[0].iter().map(|x| g.lift(ctx, x)).collect::<Res<_>>()?;
    for level in 1..r {
        let values = phi(ctx, lc, r0, wf, &f0)?;
        let mut kappa = Vec::with_capacity(values.len());
        for v in &values {
            let Some(d) = g.digit(ctx, v, level)? else {
                return fail(FAIL, "a trivialization lifted level by level");
            };
            kappa.push(d);
        }
        match solve(ctx, kappa)? {
            Outcome::Consistent { particular, .. } => {
                if level == r - 1 {
                    return Ok(None);
                }
                for (x, y) in f0.iter_mut().zip(&particular) {
                    let y = g.lift(ctx, y)?;
                    let py = g.times_power(ctx, &y, level)?;
                    *x = g.sub(ctx, x, &py)?;
                }
            }
            Outcome::Inconsistent { witness } => {
                demand(level == r - 1, FAIL, "no earlier level shows the bundle nontrivial")?;
                return Ok(Some(EndTest { f0, lambda: witness }));
            }
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests;
