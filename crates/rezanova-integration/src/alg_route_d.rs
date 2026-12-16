// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L58 (PORT4 G15e): route D, a residue divisor shown not torsion by a certified nonzero Coleman integral of a
//! holomorphic form (owner decisions 35–41 of 2026-12-15; the outside review checked in
//! `.task_tmp/port4-g15/review-check-g15e/findings.md`).
//!
//! **The theorem.** For ω holomorphic, ∫_D ω = ⟨log_J\[D\], ω⟩ (Zarhin, J. Math. Sci. 81 (1996); Leonhardt–Lüdtke,
//! arXiv 2602.05643, §3, p. 7), and log_J kills torsion; so a holomorphic ω with ∫_D ω ≠ 0 proves D not torsion.
//!
//! **The certificate** at a degree-one Katz prime 𝔭 (K = Q_p): the move of the divisor (L57); the Frobenius matrix
//! B = p^c·A_σ and functions Fᵢ = p^c·fᵢ (cleared denominators, integers modulo p^M); the index of the holomorphic form.
//!
//! **Replay** (decision 37: identities plus published bounds; every producer refused):
//! 1. the prime (G15c's checks, degree one), the model (L50) and the basis (L51) recomputed exactly, the conditions of
//!    Cai–Keller Def. 3.5 at 𝔭: r̄ of r's degree and squarefree, W⁰ and Y integral (their images exist), and the
//!    boundary algebras étale (the trace forms of C\[x\]/(r) ⊗ η and of O_∞/(u) of the same ranks over C and over F_p;
//!    p > n, so the trace form's radical is the nilradical on both sides);
//! 2. the lift modulo p^M with its identities (L52) and, for each basis form, p^c·\[F*ωᵢ\]_M = dFᵢ + Σⱼ Bᵢⱼωⱼ exactly
//!    modulo p^M (L54's differential over GR);
//! 3. the precision of A and f: P_A = min(N_tail, N_ζ), N_tail = M − max(h₀(M) + h₁, h₂) − c_end (CK Lemma 7.5 and
//!    Prop. 7.8; m − h₀(m) is nondecreasing, so m = M is the worst level), N_ζ = M − c − ⌊log_p(L·e₀)⌋ − h₁′ − c_end
//!    for the checked residual (Prop. 5.14 (1), 5.16, 5.18; L its pole order, h₁′ its order at ∞); e₀, e∞ ≤ n;
//! 4. the moved points (L57) and the integral recomputed (L56), its precision by CK Lemma 7.1 from det(I − A)'s
//!    valuation; the claimed holomorphic coordinate nonzero below it.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_coleman::{Integrator, Orbit};
use crate::alg_coleman_model::{Model, eta_table, model, newton_data, w0_over_r};
use crate::alg_curve::CurveConstant;
use crate::alg_dagger::GP;
use crate::alg_de_rham::{DeRham, de_rham};
use crate::alg_frobenius::{AtPrime as FrobeniusAt, down, frobenius_data, map_de_rham, map_model, pullbacks};
use crate::alg_katz::{KatzPrime, reduce_curve};
use crate::alg_lift_curve::{LevelMap, level_map};
use crate::alg_moving::{
    AtPrime as MovingAt, Moving, check_component, check_factors, fibre_points, fibre_polynomial, move_divisor,
    residual_points,
};
use crate::alg_padic::{Pa, PaField};
use crate::alg_reduce::{Sum, differential, normalize};
use crate::alg_route_c::{Divisor, Setting, hensel, side};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, Ring};
use crate::gr::{Gr, Lift};
use crate::nf_reduce::integral_presentation;
use crate::poly::{Poly, PolyRing};

const FAIL: Code = Code::VerificationFailed;

/// Route D's certificate (module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct RouteD {
    /// The degree-one Katz prime.
    pub prime: KatzPrime,
    /// Its Hensel factors at the working level W.
    pub lift: Lift,
    /// M, the Frobenius lift's level.
    pub level: u32,
    /// The move.
    pub moving: Moving,
    /// c.
    pub scale: u32,
    /// B = p^c·A_σ modulo p^M (2g × 2g).
    pub a: Vec<Vec<BigInt>>,
    /// Fᵢ = p^c·fᵢ modulo p^M: `f[i][l][j]` the coefficients (low first) of ηⱼ/r^l.
    pub f: Vec<Vec<Vec<Vec<BigInt>>>>,
    /// The holomorphic form's index.
    pub form: usize,
}

/// The outcome: ∫_D ωᵢ (i < 2g) and their absolute precision.
#[derive(Clone, Debug)]
pub struct Outcome {
    /// The integrals.
    pub integrals: Vec<Pa>,
    /// Their precision.
    pub precision: i64,
    /// det(I − A)'s valuation.
    pub lambda: i64,
    /// #J(F_p) = det(I − A), recovered exactly when p^(P_A) exceeds twice the Weil bound (1 + √p)^(2g).
    pub jacobian: Option<BigInt>,
    /// Route C's level for N = #J(F_p): v_p(N) + min_(i<g) v_p(∫_D ωᵢ) + 1, when both are known.
    pub level: Option<u32>,
}

fn floor_log(p: u64, v: u64) -> i64 {
    if v <= 1 {
        return 0;
    }
    let mut k = 0;
    let mut x = 1u128;
    while x * (p as u128) <= v as u128 {
        x *= p as u128;
        k += 1;
    }
    k
}

/// C → the p-adic field: p^k·c mapped for the least k ≥ 0 that makes it 𝔭-integral.
fn embed_c(ctx: &mut Ctx, lm: &LevelMap<'_>, f: &PaField, c: &CurveConstant) -> Res<Pa> {
    let cf = &lm.map.c;
    let mut v = c.clone();
    let pc = cf.of_integer(ctx, &BigInt::from(f.gr.p()))?;
    for k in 0..64 {
        if let Ok(g) = lm.constant(ctx, &v) {
            let u = f.gr.from_poly(ctx, &g.0[..1])?;
            let x = f.make(ctx, 0, u)?;
            return f.mul(ctx, &x, &Pa { e: -k, u: f.gr.one() });
        }
        v = cf.mul(ctx, &v, &pc)?;
    }
    fail(FAIL, "a constant with a bounded p-adic denominator")
}

/// Everything both sides compute from the setting, the divisor and the prime.
struct Prepared<'a> {
    lm: LevelMap<'a>,
    low: Gr,
    f: PaField,
    model: Model<CurveConstant>,
    w0: Vec<Vec<(Poly<CurveConstant>, u64)>>,
    model_pa: Model<Pa>,
    de_rham_pa: DeRham<Pa>,
    w0_pa: Vec<Vec<(Poly<Pa>, u64)>>,
    newton_pa: (Vec<Poly<Pa>>, Poly<Pa>, u64),
    c_end: i64,
    table: crate::alg_moving::ReducedTable,
    reducer: crate::alg_katz::Reducer<'a>,
    side: crate::alg_route_c::Side<'a>,
}

fn prepare<'a, 's: 'a>(
    ctx: &mut Ctx,
    st: &Setting<'_, 's>,
    d: &Divisor<'a>,
    prime: &KatzPrime,
    lift: &Lift,
    level: u32,
) -> Res<Prepared<'a>> {
    let red = reduce_curve(ctx, st.s, st.curve, st.proof, d.normal, d.splitting, d.image, prime)?;
    demand(red.reducer.field.dim() == 1, FAIL, "a degree-one prime")?;
    demand(level >= 2 && lift.level >= level, FAIL, "W ≥ M ≥ 2")?;
    let lm = level_map(ctx, &red.reducer, d.image, lift)?;
    let low = {
        let modulus = BigInt::from(prime.prime).pow(level as u64);
        let phi: Vec<BigInt> = lift.phi.iter().map(|c| c.div_rem_euclid(&modulus).1).collect();
        Gr::new(ctx, &red.reducer.prime, &red.reducer.field, level, &phi)?
    };
    let f = PaField::new(lm.gr.clone(), lift.level as i64);
    let table = eta_table(ctx, st.s, st.curve, d.normal)?;
    let c = &st.s.c;
    let m = model(ctx, c, &table)?;
    let w0 = w0_over_r(ctx, c, &m)?;
    let (ns, ng, nm) = newton_data(ctx, c, &m)?;
    let dr = de_rham(ctx, c, &m)?;
    let embed = |ctx: &mut Ctx, v: &CurveConstant| embed_c(ctx, &lm, &f, v);
    let model_pa = map_model(ctx, &f, &m, &embed)?;
    let (de_rham_pa, _) = map_de_rham(ctx, &f, &dr, &embed)?;
    let x = PolyRing::new(f.clone(), "x")?;
    let mp = |ctx: &mut Ctx, p: &Poly<CurveConstant>| -> Res<Poly<Pa>> {
        let cs = p
            .coefficients()
            .iter()
            .map(|v| embed(ctx, v))
            .collect::<Res<Vec<_>>>()?;
        x.make(ctx, cs)
    };
    let mut w0_pa = Vec::with_capacity(w0.len());
    for row in &w0 {
        w0_pa.push(
            row.iter()
                .map(|(p, a)| Ok((mp(ctx, p)?, *a)))
                .collect::<Res<Vec<_>>>()?,
        );
    }
    let ns_pa = ns.iter().map(|p| mp(ctx, p)).collect::<Res<Vec<_>>>()?;
    let ng_pa = mp(ctx, &ng)?;
    let c_end = -de_rham_pa
        .inverse
        .iter()
        .flatten()
        .filter_map(|v| f.valuation(v))
        .min()
        .unwrap_or(0)
        .min(0);
    boundary(ctx, &red, &m, st, d)?;
    let side = side(ctx, st.s, st.curve, d.normal, &lm.map)?;
    Ok(Prepared {
        lm,
        low,
        f,
        model: m,
        w0,
        model_pa,
        de_rham_pa,
        w0_pa,
        newton_pa: (ns_pa, ng_pa, nm),
        c_end,
        table: red.eta.clone(),
        reducer: red.reducer,
        side,
    })
}

/// CK Def. 3.5 (1) and (4) at 𝔭 (module docs): r̄ of full degree and squarefree, and equal trace-form ranks.
fn boundary(
    ctx: &mut Ctx,
    red: &crate::alg_katz::Reduced<'_>,
    m: &Model<CurveConstant>,
    st: &Setting<'_, '_>,
    d: &Divisor<'_>,
) -> Res<()> {
    let fx = &red.x;
    let rbar = red.reducer.poly(ctx, fx, &m.r)?;
    demand(rbar.degree() == m.r.degree(), FAIL, "lc(r) a unit at 𝔭")?;
    let drb = fx.derivative(ctx, &rbar)?;
    let g = crate::poly::gcd(ctx, fx, &rbar, &drb)?;
    demand(g.degree() == 0, FAIL, "disc(r) a unit at 𝔭")?;
    let table = eta_table(ctx, st.s, st.curve, d.normal)?;
    let n = m.n;
    let c = &st.s.c;
    let x = PolyRing::new(*c, "x")?;
    let ranks_c = trace_ranks(ctx, c, &x, &table.eta, &m.r, &table.weights)?;
    let ranks_p = trace_ranks(ctx, &red.reducer.field, fx, &red.eta, &rbar, &table.weights)?;
    demand(
        ranks_c == ranks_p,
        FAIL,
        "the boundary étale at 𝔭 (equal trace-form ranks)",
    )?;
    let _ = n;
    Ok(())
}

/// The ranks of the trace forms of F\[x\]/(r) ⊗ η and of O_∞/(u) (module docs).
fn trace_ranks<F: Field + Clone>(
    ctx: &mut Ctx,
    f: &F,
    x: &PolyRing<F>,
    eta: &[Vec<Vec<Poly<F::E>>>],
    r: &Poly<F::E>,
    weights: &[u64],
) -> Res<(usize, usize)> {
    let n = weights.len();
    let d = r.degree() as usize;
    let lc = x.leading(r)?;
    let lci = f.inverse(ctx, &lc)?;
    // Finite: basis x^s·ηᵢ (s < d); multiplication by a basis element as a matrix; trace form entries.
    let dim = n * d;
    let mut mats = Vec::with_capacity(dim);
    for i in 0..n {
        for s in 0..d {
            let mut a = vec![x.zero(); n];
            a[i] = x.monomial(ctx, f.one(), s)?;
            let mut m = vec![vec![f.zero(); dim]; dim];
            for j in 0..n {
                for t in 0..d {
                    let mut b = vec![x.zero(); n];
                    b[j] = x.monomial(ctx, f.one(), t)?;
                    let prod = crate::alg_katz::table_product(ctx, x, eta, &a, &b)?;
                    for (k, pk) in prod.iter().enumerate() {
                        let rem = crate::alg_dagger::divide_unit(ctx, x, pk, r, &lci)?.1;
                        for u in 0..d {
                            m[k * d + u][j * d + t] = rem.coefficient(u).cloned().unwrap_or_else(|| f.zero());
                        }
                    }
                }
            }
            mats.push(m);
        }
    }
    let gram = |ctx: &mut Ctx, mats: &[Vec<Vec<F::E>>]| -> Res<Vec<Vec<F::E>>> {
        let k = mats.len();
        let mut g = vec![vec![f.zero(); k]; k];
        for a in 0..k {
            for b in 0..k {
                let mut tr = f.zero();
                for i in 0..k {
                    for j in 0..k {
                        let t = f.mul(ctx, &mats[a][i][j], &mats[b][j][i])?;
                        tr = f.add(ctx, &tr, &t)?;
                    }
                }
                g[a][b] = tr;
            }
        }
        Ok(g)
    };
    let g1 = gram(ctx, &mats)?;
    let r1 = crate::alg_de_rham::echelon(ctx, f, &g1, dim)?.1.len();
    // Infinity: structure constants = the coefficient of x^(δₐ + δ_b − δ_c) in T_abc.
    let mut inf = Vec::with_capacity(n);
    for a in 0..n {
        let mut m = vec![vec![f.zero(); n]; n];
        for b in 0..n {
            for c in 0..n {
                let k = weights[a] + weights[b];
                if k < weights[c] {
                    continue;
                }
                let e = (k - weights[c]) as usize;
                m[c][b] = eta[a][c][b].coefficient(e).cloned().unwrap_or_else(|| f.zero());
            }
        }
        inf.push(m);
    }
    let g2 = gram(ctx, &inf)?;
    let r2 = crate::alg_de_rham::echelon(ctx, f, &g2, n)?.1.len();
    Ok((r1, r2))
}

fn frobenius_at<'p>(
    ctx: &mut Ctx,
    pr: &'p Prepared<'_>,
    frob: &'p crate::gr::Frobenius,
    frob_high: &'p crate::gr::Frobenius,
) -> FrobeniusAt<'p> {
    let _ = ctx;
    FrobeniusAt {
        f: &pr.f,
        low: &pr.low,
        frob,
        frob_high,
        model: &pr.model_pa,
        de_rham: &pr.de_rham_pa,
        w0: &pr.w0_pa,
        newton: (&pr.newton_pa.0, &pr.newton_pa.1, pr.newton_pa.2),
    }
}

/// The integral model over GR(p^M) (r, q, M⁰) for the differential.
fn integral_model(ctx: &mut Ctx, pr: &Prepared<'_>) -> Res<(PolyRing<Gr>, Model<crate::gr::GrE>)> {
    let lx = PolyRing::new(pr.low.clone(), "x")?;
    let conv = |ctx: &mut Ctx, p: &Poly<Pa>| -> Res<GP> {
        let mut cs = Vec::with_capacity(p.coefficients().len());
        for c in p.coefficients() {
            let g = pr.f.to_gr(ctx, c)?;
            cs.push(down(ctx, &pr.low, &g)?);
        }
        lx.make(ctx, cs)
    };
    let m = &pr.model_pa;
    let mut m0 = Vec::with_capacity(m.n);
    for row in &m.m0 {
        m0.push(row.iter().map(|p| conv(ctx, p)).collect::<Res<Vec<_>>>()?);
    }
    Ok((
        lx.clone(),
        Model {
            n: m.n,
            weights: m.weights.clone(),
            genus: m.genus,
            one: m.one,
            y: Vec::new(),
            powers: Vec::new(),
            q: m.q.iter().map(|p| conv(ctx, p)).collect::<Res<Vec<_>>>()?,
            w0: Vec::new(),
            disc: lx.zero(),
            r: conv(ctx, &m.r)?,
            m0,
            ginf: Vec::new(),
        },
    ))
}

fn orbits(ctx: &mut Ctx, pr: &Prepared<'_>, d: &Divisor<'_>, mv: &Moving, level: u32) -> Res<Vec<Orbit>> {
    let at = MovingAt {
        side: &pr.side,
        lm: &pr.lm,
        reducer: &pr.reducer,
        model: &pr.model,
        w0: &pr.w0,
        n: pr.model.n,
    };
    demand(
        mv.components.len() == d.components.len(),
        FAIL,
        "one move per component",
    )?;
    let q = fibre_polynomial(ctx, &at, &mv.fibre.a)?;
    check_factors(ctx, &pr.reducer.prime, &q, &mv.fibre.factors, level)?;
    let mut fibre_mult = BigInt::ZERO;
    let mut out = Vec::new();
    for (index, mc) in mv.components.iter().enumerate() {
        demand(mc.component == index, FAIL, "the moves in component order")?;
        let comp = &d.components[index];
        check_component(ctx, &at, comp, mc, level)?;
        let cp = &d.counts[index];
        fibre_mult = &fibre_mult + &(cp * &BigInt::from((mc.m - comp.degree) as u64));
        for (field, k, point) in residual_points(ctx, &at, mc, level)? {
            let frob = field.gr.frobenius(ctx)?;
            let mult = -cp.clone();
            let Some(multiplicity) = mult.to_i64() else {
                return fail(FAIL, "a small count");
            };
            out.push(Orbit {
                multiplicity,
                field,
                frob,
                k,
                point,
            });
        }
    }
    for (field, k, point) in fibre_points(ctx, &at, &mv.fibre, level)? {
        let frob = field.gr.frobenius(ctx)?;
        let Some(multiplicity) = fibre_mult.to_i64() else {
            return fail(FAIL, "a small count");
        };
        out.push(Orbit {
            multiplicity,
            field,
            frob,
            k,
            point,
        });
    }
    Ok(out)
}

fn gr_int(ctx: &mut Ctx, low: &Gr, v: &BigInt) -> Res<crate::gr::GrE> {
    low.of_integer(ctx, v)
}

/// The integral model's form for a certificate function or a basis vector.
fn sum_from(ctx: &mut Ctx, lx: &PolyRing<Gr>, f: &[Vec<Vec<BigInt>>]) -> Res<Sum<crate::gr::GrE>> {
    let mut out = Vec::with_capacity(f.len());
    for level in f {
        let mut row = Vec::with_capacity(level.len());
        for cs in level {
            let v = cs.iter().map(|c| gr_int(ctx, &lx.base, c)).collect::<Res<Vec<_>>>()?;
            row.push(lx.make(ctx, v)?);
        }
        out.push(row);
    }
    Ok(out)
}

fn pad(lx: &PolyRing<Gr>, mut s: Sum<crate::gr::GrE>, len: usize, n: usize) -> Sum<crate::gr::GrE> {
    while s.len() < len {
        s.push(vec![lx.zero(); n]);
    }
    s
}

/// Everything but the final claim (module docs, steps 1–4).
pub fn evaluate(ctx: &mut Ctx, st: &Setting<'_, '_>, d: &Divisor<'_>, rd: &RouteD) -> Res<Outcome> {
    let pr = prepare(ctx, st, d, &rd.prime, &rd.lift, rd.level)?;
    let frob = pr.low.frobenius(ctx)?;
    let frob_high = pr.f.gr.frobenius(ctx)?;
    let at = frobenius_at(ctx, &pr, &frob, &frob_high);
    let (_, forms) = pullbacks(ctx, &at)?;
    let g = pr.de_rham_pa.g;
    let g2 = 2 * g;
    let n = pr.model.n;
    demand(
        rd.a.len() == g2 && rd.a.iter().all(|r| r.len() == g2) && rd.f.len() == g2 && rd.form < g,
        FAIL,
        "route D's shapes",
    )?;
    let (lx, im) = integral_model(ctx, &pr)?;
    let lc = lx.leading(&im.r)?;
    let lci = pr.low.inverse(ctx, &lc)?;
    let p = pr.f.gr.p();
    let pc = pr.low.of_integer(ctx, &BigInt::from(p).pow(rd.scale as u64))?;
    // The basis forms over GR(p^M) (level 0).
    let mut omega = Vec::with_capacity(g2);
    for i in 0..g2 {
        let mut w = vec![lx.zero(); n];
        for (t, &(k, j)) in pr.de_rham_pa.monomials.iter().enumerate() {
            let c = &pr.de_rham_pa.basis[i][t];
            if pr.f.is_zero(c) {
                continue;
            }
            let gc = pr.f.to_gr(ctx, c)?;
            let gc = down(ctx, &pr.low, &gc)?;
            let mono = lx.monomial(ctx, gc, j)?;
            w[k] = lx.add(ctx, &w[k], &mono)?;
        }
        omega.push(w);
    }
    let mut levels = 0usize;
    let mut degree = 0isize;
    for i in 0..g2 {
        let fi = sum_from(ctx, &lx, &rd.f[i])?;
        demand(fi.iter().all(|row| row.len() == n), FAIL, "a function's shape")?;
        let mut rhs = differential(ctx, &lx, &im, &lci, &fi)?;
        for (j, wj) in omega.iter().enumerate() {
            let b = gr_int(ctx, &pr.low, &rd.a[i][j])?;
            for (k, wk) in wj.iter().enumerate() {
                let t = lx.scale(ctx, wk, &b)?;
                rhs[0][k] = lx.add(ctx, &rhs[0][k], &t)?;
            }
        }
        let mut lhs: Sum<crate::gr::GrE> = forms[i].clone();
        for row in lhs.iter_mut() {
            for v in row.iter_mut() {
                *v = lx.scale(ctx, v, &pc)?;
            }
        }
        let lhs = normalize(ctx, &lx, &im.r, &lci, lhs)?;
        let rhs = normalize(ctx, &lx, &im.r, &lci, rhs)?;
        let len = lhs.len().max(rhs.len());
        // The residual p^M·ζ = lhs − rhs over Z_p also carries dFᵢ's terms that vanish modulo p^M, so its pole
        // order and its degree are bounded by Fᵢ's own (J₀ + 1, D∞ + deg r): the review's forgery f + x^(p^M).
        levels = levels.max(len).max(rd.f[i].len() + 1);
        if let Some(row) = rd.f[i].first() {
            let d0 = row.iter().map(|cs| cs.len() as isize - 1).max().unwrap_or(0);
            degree = degree.max(d0 + im.r.degree());
        }
        for side in [&lhs, &rhs] {
            if let Some(row) = side.first() {
                degree = degree.max(row.iter().map(Poly::degree).max().unwrap_or(0));
            }
        }
        demand(
            pad(&lx, lhs, len, n) == pad(&lx, rhs, len, n),
            FAIL,
            "p^c·F*ωᵢ = dFᵢ + Σⱼ Bᵢⱼωⱼ (mod p^M)",
        )?;
    }
    // Precision of A and f (module docs, step 3); e₀, e∞ ≤ n.
    let m = rd.level as i64;
    let nn = n as u64;
    let dmax = *pr.model.weights.iter().max().expect("n ≥ 2");
    let degr = pr.model.r.degree();
    let h0 = floor_log(p, (p * m as u64 - 1) * nn);
    let h1 = floor_log(p, (dmax.saturating_sub(1) * nn).max(1));
    let h2 = floor_log(p, (p * dmax.saturating_sub(1) * nn).max(1));
    let tail = m - (h0 + h1).max(h2) - pr.c_end;
    let finite = floor_log(p, (levels as u64).max(1) * nn);
    let mu = (degree + dmax as isize).max(degr - 2 + dmax as isize) - degr + 1;
    let h1z = floor_log(p, (mu.max(1) as u64) * nn);
    let zeta = m - rd.scale as i64 - finite - h1z - pr.c_end;
    let pa = tail.min(zeta);
    demand(pa >= 1, FAIL, "a positive precision for A and f")?;
    // The orbits and the integral.
    let ob = orbits(ctx, &pr, d, &rd.moving, pr.f.gr.level())?;
    let unscale = Pa {
        e: -(rd.scale as i64),
        u: pr.f.gr.one(),
    };
    let mut a = Vec::with_capacity(g2);
    for row in &rd.a {
        let mut out = Vec::with_capacity(g2);
        for v in row {
            let x = pr.f.of_integer(ctx, v)?;
            out.push(pr.f.mul(ctx, &x, &unscale)?);
        }
        a.push(out);
    }
    let fx = PolyRing::new(pr.f.clone(), "x")?;
    let mut fs = Vec::with_capacity(g2);
    for fi in &rd.f {
        let mut levels_pa = Vec::with_capacity(fi.len());
        for level in fi {
            let mut row = Vec::with_capacity(level.len());
            for cs in level {
                let mut v = Vec::with_capacity(cs.len());
                for c in cs {
                    let x = pr.f.of_integer(ctx, c)?;
                    v.push(pr.f.mul(ctx, &x, &unscale)?);
                }
                row.push(fx.make(ctx, v)?);
            }
            levels_pa.push(row);
        }
        fs.push(levels_pa);
    }
    let terms = (pa + floor_log(p, pa as u64) + 3) as usize;
    let ig = Integrator {
        base: &pr.f,
        model: &pr.model_pa,
        de_rham: &pr.de_rham_pa,
        w0: &pr.w0_pa,
        a: &a,
        f: &fs,
        p,
        terms,
    };
    let (sn, rhs) = ig.integrate_with_rhs(ctx, &ob)?;
    // Precision of the solve (CK Lemma 7.1): M = I − A known to P_A.
    let f = &pr.f;
    let mut mm = vec![vec![f.zero(); g2]; g2];
    for i in 0..g2 {
        for j in 0..g2 {
            let v = f.neg(ctx, &a[i][j])?;
            mm[i][j] = if i == j { f.add(ctx, &v, &f.one())? } else { v };
        }
    }
    let det = crate::alg_padic::determinant(ctx, f, &mm)?;
    let Some(lambda) = f.valuation(&det) else {
        return fail(FAIL, "I − A invertible");
    };
    demand(lambda < pa, FAIL, "det(I − A) known")?;
    let vm = mm
        .iter()
        .flatten()
        .filter_map(|v| f.valuation(v))
        .min()
        .unwrap_or(0)
        .min(0);
    let k = g2 as i64;
    let inv_prec = pa - 2 * lambda + 2 * (k - 1) * vm;
    let inv_val = -lambda + (k - 1) * vm;
    let vr = rhs.iter().filter_map(|v| f.valuation(v)).min().unwrap_or(pa).min(pa);
    let precision = (pa + inv_val).min(inv_prec + vr);
    // ∫_D = ∫_(nD)/n.
    let ni = f.of_integer(ctx, &BigInt::from(n as u64))?;
    let ni = f.inverse(ctx, &ni)?;
    let integrals = sn.iter().map(|v| f.mul(ctx, v, &ni)).collect::<Res<Vec<_>>>()?;
    // #J(F_p) from det(I − A) modulo p^(P_A): (1 + √p)^(2g) ≤ (4p)^g, so p^(P_A) > 2·(4p)^g makes it unique.
    let weil = BigInt::from(4 * p).pow(g as u64);
    let modulus = BigInt::from(p).pow(pa as u64);
    let jacobian = if modulus > &weil + &weil && det.e >= 0 {
        let gdet = f.to_gr(ctx, &det)?;
        let r = gdet.0[0].div_rem_euclid(&modulus).1;
        let half = modulus.div_rem_euclid(&BigInt::from(2u64)).0;
        let v = if r > half { &r - &modulus } else { r };
        (!v.is_zero() && v.abs() <= weil).then_some(v)
    } else {
        None
    };
    let least = integrals[..g]
        .iter()
        .filter_map(f_valuation)
        .filter(|e| *e < precision)
        .min();
    let level = match (&jacobian, least) {
        (Some(j), Some(v)) if v >= 0 => {
            let mut vj = 0i64;
            let mut x = j.abs();
            let pb = BigInt::from(p);
            loop {
                let (q, r) = x.div_rem_euclid(&pb);
                if !r.is_zero() {
                    break;
                }
                x = q;
                vj += 1;
            }
            u32::try_from(vj + v + 1).ok()
        }
        _ => None,
    };
    Ok(Outcome {
        integrals,
        precision,
        lambda,
        jacobian,
        level,
    })
}

/// r̄ and the holomorphic basis forms reduced at 𝔭 (wₖ over F_p\[x\]), for the residue pairing (L59).
pub fn holomorphic_reduced(
    ctx: &mut Ctx,
    st: &Setting<'_, '_>,
    d: &Divisor<'_>,
    rd: &RouteD,
) -> Res<(crate::alg_katz::FP, Vec<Vec<crate::alg_katz::FP>>)> {
    let pr = prepare(ctx, st, d, &rd.prime, &rd.lift, rd.level)?;
    let fx = PolyRing::new(pr.reducer.prime.clone(), "x")?;
    let reduce = |ctx: &mut Ctx, v: &Pa| -> Res<crate::fq::FqE> {
        let g = pr.f.to_gr(ctx, v)?;
        pr.f.gr.reduce(ctx, &g)
    };
    let mut rc = Vec::with_capacity(pr.model_pa.r.coefficients().len());
    for c in pr.model_pa.r.coefficients() {
        rc.push(reduce(ctx, c)?);
    }
    let rbar = fx.make(ctx, rc)?;
    let n = pr.model.n;
    let mut forms = Vec::with_capacity(pr.de_rham_pa.g);
    for i in 0..pr.de_rham_pa.g {
        let mut w = vec![Vec::new(); n];
        for (t, &(k, j)) in pr.de_rham_pa.monomials.iter().enumerate() {
            let c = reduce(ctx, &pr.de_rham_pa.basis[i][t])?;
            if w[k].len() <= j {
                w[k].resize(j + 1, fx.base.zero());
            }
            w[k][j] = c;
        }
        forms.push(w.into_iter().map(|cs| fx.make(ctx, cs)).collect::<Res<Vec<_>>>()?);
    }
    Ok((rbar, forms))
}

/// Route D's replay (module docs): the claimed holomorphic integral is nonzero below the certified precision.
pub fn verify_route_d(ctx: &mut Ctx, st: &Setting<'_, '_>, d: &Divisor<'_>, rd: &RouteD) -> Res<Outcome> {
    let out = evaluate(ctx, st, d, rd)?;
    let v = out.integrals[rd.form].clone();
    let nonzero = !out.integrals.is_empty() && f_valuation(&v).is_some_and(|e| e < out.precision);
    demand(
        nonzero,
        FAIL,
        "a holomorphic integral nonzero to the certified precision",
    )?;
    Ok(out)
}

fn f_valuation(v: &Pa) -> Option<i64> {
    (!v.u.0.iter().all(BigInt::is_zero)).then_some(v.e)
}

/// The producer (module docs): the prime's lift to W, the Frobenius data at M, the move, and the first holomorphic
/// form whose integral is certified nonzero.
pub fn certify_route_d(
    ctx: &mut Ctx,
    st: &Setting<'_, '_>,
    d: &Divisor<'_>,
    prime: &KatzPrime,
    level: u32,
    working: u32,
    budget: u64,
) -> Res<RouteD> {
    ctx.producer("certify_route_d")?;
    let red = reduce_curve(ctx, st.s, st.curve, st.proof, d.normal, d.splitting, d.image, prime)?;
    let integral = integral_presentation(ctx, &red.reducer.target)?;
    let lift = hensel(ctx, &red.reducer.prime, &integral.integral, prime, working)?;
    let pr = prepare(ctx, st, d, prime, &lift, level)?;
    let frob = pr.low.frobenius(ctx)?;
    let frob_high = pr.f.gr.frobenius(ctx)?;
    let at = frobenius_at(ctx, &pr, &frob, &frob_high);
    let fd = frobenius_data(ctx, &at)?;
    let f = &pr.f;
    let mut low = 0i64;
    for v in fd.a_sigma.iter().flatten() {
        low = low.min(f.valuation(v).unwrap_or(0));
    }
    for fi in &fd.f {
        for level in fi {
            for poly in level {
                for c in poly.coefficients() {
                    low = low.min(f.valuation(c).unwrap_or(0));
                }
            }
        }
    }
    let scale = (-low) as u32;
    let up = Pa {
        e: scale as i64,
        u: f.gr.one(),
    };
    let int = |ctx: &mut Ctx, v: &Pa| -> Res<BigInt> {
        let x = f.mul(ctx, v, &up)?;
        let g = f.to_gr(ctx, &x)?;
        let g = down(ctx, &pr.low, &g)?;
        Ok(g.0[0].clone())
    };
    let a = fd
        .a_sigma
        .iter()
        .map(|row| row.iter().map(|v| int(ctx, v)).collect::<Res<Vec<_>>>())
        .collect::<Res<Vec<_>>>()?;
    let mut fs = Vec::with_capacity(fd.f.len());
    for fi in &fd.f {
        let mut levels = Vec::with_capacity(fi.len());
        for lv in fi {
            let mut row = Vec::with_capacity(lv.len());
            for poly in lv {
                row.push(
                    poly.coefficients()
                        .iter()
                        .map(|c| int(ctx, c))
                        .collect::<Res<Vec<_>>>()?,
                );
            }
            levels.push(row);
        }
        fs.push(levels);
    }
    let mat = MovingAt {
        side: &pr.side,
        lm: &pr.lm,
        reducer: &pr.reducer,
        model: &pr.model,
        w0: &pr.w0,
        n: pr.model.n,
    };
    let moving = move_divisor(ctx, &mat, d.components, &pr.table, working, budget)?;
    let mut rd = RouteD {
        prime: prime.clone(),
        lift,
        level,
        moving,
        scale,
        a,
        f: fs,
        form: 0,
    };
    let out = evaluate(ctx, st, d, &rd)?;
    let Some(form) = (0..pr.de_rham_pa.g).find(|i| f_valuation(&out.integrals[*i]).is_some_and(|e| e < out.precision))
    else {
        return fail(Code::Unsupported, "no holomorphic integral nonzero at this precision");
    };
    rd.form = form;
    Ok(rd)
}

#[cfg(test)]
mod tests;
