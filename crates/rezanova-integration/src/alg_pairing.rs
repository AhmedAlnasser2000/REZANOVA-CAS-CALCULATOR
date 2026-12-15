// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L59 (PORT4 G15e): the residue pairing, route C's second certificate (owner decision 36 of 2026-12-15: two charts, no
//! places; the outside review confirmed the kernel identification, the two-chart H¹ and the residue formula).
//!
//! **The class.** At route C's level r the bundle L = O(D₀ − F) is trivial on 𝒳_(r−1) and lies in
//! ker(Pic 𝒳ᵣ → Pic 𝒳_(r−1)) ≅ H¹(X̄, O) (h ↦ 1 + p^(r−1)h). L48's end test gives F₀·η₀ and F₀·x^(r₀)·η₀ in W_F
//! modulo p^(r−1). Two charts: U₀ = X̄ minus the points over ∞ is affine, so H¹(X̄, O) = K̂_∞/(O(Ū₀) + Ô_∞) (Serre,
//! *Algebraic groups and class fields*, II.5). On U₀, s₀ = the projection of F₀·η₀ onto W_F (identity on the pivot
//! rows) lies in I_F; near ∞, s_∞ = (the projection of F₀·x^(r₀)·η₀)/x^(r₀) has poles at most D₀ there and vanishes on
//! F's points at ∞, so it is a section of O(D₀ − F) at ∞. Both are ≡ F₀·η₀ (mod p^(r−1)) and reduce to F̄₀·η̄₀, whose
//! divisor is exactly F̄ − D̄₀, so both generate. The cocycle s₀/s_∞ = 1 + p^(r−1)·f has
//! f = ((0, κ₂)/x^(r₀) − (0, κ₁))/(F̄₀·η₀) modulo p, κ = Φ(F₀)/p^(r−1) the end test's two residues placed on the
//! non-pivot rows. Nothing is assumed about F at ∞.
//!
//! **The pairing** with a holomorphic ω̄ = Σ wₖηₖ·dx/r̄ (L51's forms reduced at 𝔭): by Tate's residue theorem
//! (Ann. Sci. ÉNS 1 (1968), Thm 4) and Serre duality, ⟨\[f\], ω̄⟩ = Σ_(P|∞) res_P(f·ω̄) = res_(x=∞) Tr(f·ω̄)
//! = −c₁, c₁ the coefficient of x^(−1) at ∞ of T = (1/r̄)·Σᵢ,ₖ wₖ·Gᵢₖ·fᵢ, Gᵢₖ = Tr(ηᵢηₖ). It is well defined on H¹
//! (f·ω̄ for f regular on U₀ or at ∞ has no residue there), and a nonzero value proves \[f\] ≠ 0: L is not trivial on
//! 𝒳ᵣ, independently of λ. It equals p^(−(r−1))·∫_([F − D₀]) ω modulo p, with no sign and no Frobenius twist: checked
//! against route D's integral on y² = x³ + 17 at 7 (L48's tests) and on G13's non-torsion answers (G15e's harness).

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use crate::alg_katz::{FP, table_product};
use crate::alg_lift_curve::LiftedCurve;
use crate::alg_matrix::invert_determinant;
use crate::alg_subspace::{Systematic, embed, monomial, mul, ring, to_polys};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, IntegralDomain, Ring};
use crate::fq::{Fq, FqE};
use crate::poly::{PolyRing, divide};
use crate::rational_function::{Fraction, FractionField};

const FAIL: Code = Code::VerificationFailed;

/// The class \[f\] in η's coordinates over F_q(x), with the reduced η-table and trace form.
pub struct Class {
    /// F_q\[x\].
    pub x: PolyRing<Fq>,
    /// fᵢ.
    pub f: Vec<Fraction<FqE>>,
    /// Gᵢₖ = Tr(ηᵢηₖ).
    pub gram: Vec<Vec<FP>>,
}

fn reduce_poly(ctx: &mut Ctx, lc: &LiftedCurve, x: &PolyRing<Fq>, p: &crate::alg_lift_curve::GP) -> Res<FP> {
    let g = ring(lc);
    let cs = p
        .coefficients()
        .iter()
        .map(|c| g.reduce(ctx, c))
        .collect::<Res<Vec<_>>>()?;
    x.make(ctx, cs)
}

/// The class of route C's bundle at level r (module docs).
#[allow(clippy::needless_range_loop, reason = "the η-table's indices")]
pub fn class(ctx: &mut Ctx, lc: &LiftedCurve, r0: usize, wf: &Systematic, f0: &[crate::gr::GrE]) -> Res<Class> {
    let g = ring(lc);
    let r = g.level();
    demand(r >= 2, FAIL, "a level r ≥ 2")?;
    let n = lc.n;
    let fq = g.field().clone();
    let x = PolyRing::new(fq.clone(), "x")?;
    let ff = FractionField::new(x.clone());
    // v = F₀·η₀ and v₂ = F₀·x^(r₀)·η₀ in V(2r₀); κᵢ = res/p^(r−1) on the non-pivot rows.
    let one = monomial(lc, 0)?;
    let v = mul(ctx, lc, f0, r0, &one, 0)?;
    let v = embed(ctx, lc, &v, r0, 2 * r0)?;
    let xr = monomial(lc, r0)?;
    let v2 = mul(ctx, lc, f0, r0, &xr, r0)?;
    let others = wf.others(lc);
    let mut kappa = Vec::with_capacity(2);
    for w in [&v, &v2] {
        let res = wf.residue(ctx, lc, w)?;
        let mut h = vec![g.zero(); w.len()];
        for (k, j) in others.iter().enumerate() {
            let Some(d) = g.digit(ctx, &res[k], r - 1)? else {
                return fail(FAIL, "F₀·η₀, F₀·x^(r₀)·η₀ ∈ W_F (mod p^(r−1))");
            };
            h[*j] = g.lift(ctx, &d)?;
        }
        let hp = to_polys(ctx, lc, &h, 2 * r0)?;
        kappa.push(
            hp.iter()
                .map(|p| reduce_poly(ctx, lc, &x, p))
                .collect::<Res<Vec<_>>>()?,
        );
    }
    let vp = to_polys(ctx, lc, &v, 2 * r0)?;
    let vbar = vp
        .iter()
        .map(|p| reduce_poly(ctx, lc, &x, p))
        .collect::<Res<Vec<_>>>()?;
    let eta: Vec<Vec<Vec<FP>>> = lc
        .eta
        .iter()
        .map(|a| {
            a.iter()
                .map(|row| row.iter().map(|p| reduce_poly(ctx, lc, &x, p)).collect::<Res<Vec<_>>>())
                .collect::<Res<Vec<_>>>()
        })
        .collect::<Res<_>>()?;
    // Numerator κ₂ − x^(r₀)·κ₁ over the denominator x^(r₀)·F̄₀·η₀.
    let xr0 = x.monomial(ctx, fq.one(), r0)?;
    let mut hbar = Vec::with_capacity(n);
    for (a, b) in kappa[1].iter().zip(&kappa[0]) {
        let t = x.mul(ctx, &xr0, b)?;
        hbar.push(x.sub(ctx, a, &t)?);
    }
    let vbar: Vec<FP> = vbar.iter().map(|p| x.mul(ctx, p, &xr0)).collect::<Res<_>>()?;
    // f = h̄/(x^(r₀)·F̄₀·η₀) over F_q(x).
    let mut mat = vec![vec![ff.zero(); n]; n];
    for b in 0..n {
        let mut e = vec![x.zero(); n];
        e[b] = x.one();
        let col = table_product(ctx, &x, &eta, &vbar, &e)?;
        for (i, p) in col.into_iter().enumerate() {
            mat[i][b] = ff.from_poly(p);
        }
    }
    let Some((inv, _)) = invert_determinant(ctx, &ff, &mat)? else {
        return fail(FAIL, "F̄₀ ≠ 0");
    };
    let hf: Vec<Fraction<FqE>> = hbar.iter().map(|p| ff.from_poly(p.clone())).collect();
    let mut f = Vec::with_capacity(n);
    for row in &inv {
        let mut acc = ff.zero();
        for (a, b) in row.iter().zip(&hf) {
            let t = ff.mul(ctx, a, b)?;
            acc = ff.add(ctx, &acc, &t)?;
        }
        f.push(acc);
    }
    // Gᵢₖ = Σ_c (ηᵢηₖ)_c·Tr(η_c), Tr(η_c) = Σ_b (η_cη_b)_b.
    let mut tr = Vec::with_capacity(n);
    for c in 0..n {
        let mut acc = x.zero();
        for b in 0..n {
            acc = x.add(ctx, &acc, &eta[c][b][b])?;
        }
        tr.push(acc);
    }
    let mut gram = vec![vec![x.zero(); n]; n];
    for i in 0..n {
        for k in 0..n {
            let mut acc = x.zero();
            for (c, t) in tr.iter().enumerate() {
                let prod = x.mul(ctx, &eta[i][c][k], t)?;
                acc = x.add(ctx, &acc, &prod)?;
            }
            gram[i][k] = acc;
        }
    }
    Ok(Class { x, f, gram })
}

/// ⟨\[f\], ω̄⟩ for ω̄ = Σ wₖηₖ·dx/r̄ (module docs).
pub fn pair(ctx: &mut Ctx, cl: &Class, rbar: &FP, w: &[FP]) -> Res<FqE> {
    let x = &cl.x;
    let ff = FractionField::new(x.clone());
    let mut t = ff.zero();
    for (i, fi) in cl.f.iter().enumerate() {
        for (k, wk) in w.iter().enumerate() {
            if wk.is_zero() {
                continue;
            }
            let p = x.mul(ctx, wk, &cl.gram[i][k])?;
            let s = ff.mul(ctx, &ff.from_poly(p), fi)?;
            t = ff.add(ctx, &t, &s)?;
        }
    }
    let rf = ff.from_poly(rbar.clone());
    let t = ff.exact_divide(ctx, &t, &rf)?;
    if ff.is_zero(&t) {
        return Ok(x.base.zero());
    }
    let d = divide(ctx, x, t.numerator(), t.denominator())?;
    let rem = d.remainder;
    let den = t.denominator();
    if rem.is_zero() || rem.degree() != den.degree() - 1 {
        return Ok(x.base.zero());
    }
    let lr = x.leading(&rem)?;
    let ld = x.leading(den)?;
    let ldi = x.base.inverse(ctx, &ld)?;
    let c1 = x.base.mul(ctx, &lr, &ldi)?;
    x.base.neg(ctx, &c1)
}

#[cfg(test)]
mod tests;
