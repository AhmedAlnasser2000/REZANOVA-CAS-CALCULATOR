// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Route C's producer (L49): the points over C′ (their Riemann–Roch space as a kernel, saturated at 𝔭 over any C′,
//! put in systematic form at 𝔭, with exact membership coefficients), the add-flip program for N·(c_P), and the level
//! climb r = 2, 3, … until the end test's functional exists.

use super::*;
use crate::alg_katz::Reducer;
use crate::alg_matrix::invert_determinant;
use crate::alg_subspace::{make_addflip, make_end};
use crate::fq::FqE;
use crate::linear::{LinearSystem, Outcome, solve_linear_system};
use crate::nf_reduce::integral_presentation;
use crate::poly_module::module_hermite;

fn nullspace<F: Field>(ctx: &mut Ctx, f: &F, rows: Vec<Vec<F::E>>, columns: usize) -> Res<Vec<Vec<F::E>>> {
    let m = rows.len();
    let system = LinearSystem {
        columns,
        matrix: rows,
        rhs: vec![f.zero(); m],
    };
    match solve_linear_system(ctx, f, &system)?.outcome {
        Outcome::Consistent { nullspace, .. } => Ok(nullspace),
        Outcome::Inconsistent { .. } => fail(FAIL, "a homogeneous system"),
    }
}

/// num/den as a power series modulo u^len (den a unit at u = 0).
fn series(ctx: &mut Ctx, t: &Nf<'_>, num: &P, den: &P, len: usize) -> Res<Vec<E>> {
    let at = |p: &P, i: usize| p.coefficients().get(i).cloned().unwrap_or_else(|| t.zero());
    let d0 = at(den, 0);
    let inv0 = t.inverse(ctx, &d0)?;
    let mut inv: Vec<E> = Vec::with_capacity(len);
    for k in 0..len {
        let mut acc = if k == 0 { t.one() } else { t.zero() };
        for j in 1..=k {
            let dj = at(den, j);
            if t.is_zero(&dj) {
                continue;
            }
            let x = t.mul(ctx, &dj, &inv[k - j])?;
            acc = t.sub(ctx, &acc, &x)?;
        }
        inv.push(t.mul(ctx, &acc, &inv0)?);
    }
    let mut out = vec![t.zero(); len];
    for (k, o) in out.iter_mut().enumerate() {
        for j in 0..=k {
            let nj = at(num, j);
            if t.is_zero(&nj) {
                continue;
            }
            let x = t.mul(ctx, &nj, &inv[k - j])?;
            *o = t.add(ctx, o, &x)?;
        }
    }
    Ok(out)
}

fn embed_c(t: &Nf<'_>, weights: &[u64], v: &[E], m: usize, m2: usize) -> Vec<E> {
    let mut out = Vec::new();
    let mut at = 0;
    for d in weights {
        let len = if (m as u64) >= *d {
            (m as u64 - d + 1) as usize
        } else {
            0
        };
        let len2 = if (m2 as u64) >= *d {
            (m2 as u64 - d + 1) as usize
        } else {
            0
        };
        for j in 0..len2 {
            out.push(if j < len { v[at + j].clone() } else { t.zero() });
        }
        at += len;
    }
    out
}

fn p_part(t: &Nf<'_>, v: &E, p: u64) -> Res<u32> {
    let r = t.representative(v)?;
    let mut k = 0;
    for c in r.coefficients() {
        let crate::algebraic::Alg::Base(q) = c else {
            return fail(FAIL, "C′ over Q");
        };
        let mut d = q.denominator().clone();
        let pb = BigInt::from(p);
        let mut e = 0;
        loop {
            let (qq, rr) = d.div_rem_trunc(&pb);
            if !rr.is_zero() {
                break;
            }
            d = qq;
            e += 1;
        }
        k = k.max(e);
    }
    Ok(k)
}

fn scale(ctx: &mut Ctx, t: &Nf<'_>, v: &[E], q: &Rational) -> Res<Vec<E>> {
    let c = t.rational(ctx, q)?;
    v.iter().map(|x| t.mul(ctx, x, &c)).collect()
}

fn reduce(ctx: &mut Ctx, lm: &LevelMap<'_>, v: &[E]) -> Res<Vec<FqE>> {
    v.iter()
        .map(|e| {
            let x = lm.scalar(ctx, e)?;
            lm.gr.reduce(ctx, &x)
        })
        .collect()
}

/// Columns spanning the R-lattice (W ∩ R^N) of their C′-span W, by saturation at 𝔭.
pub(crate) fn saturate(ctx: &mut Ctx, lm: &LevelMap<'_>, red: &Reducer<'_>, mut cols: Vec<Vec<E>>) -> Res<Vec<Vec<E>>> {
    let t = lm.target();
    let p = lm.gr.p();
    let f = lm.gr.field().clone();
    let inv_p = Rational::new(ctx, &BigInt::from(1u64), &BigInt::from(p))?;
    let primitive = |ctx: &mut Ctx, v: Vec<E>| -> Res<Vec<E>> {
        let mut k = 0;
        for e in &v {
            k = k.max(p_part(&t, e, p)?);
        }
        let mut v = scale(ctx, &t, &v, &Rational::integer(BigInt::from(p).pow(k as u64)))?;
        loop {
            let r = reduce(ctx, lm, &v)?;
            if r.iter().any(|x| !f.is_zero(x)) {
                return Ok(v);
            }
            v = scale(ctx, &t, &v, &inv_p)?;
        }
    };
    for c in cols.iter_mut() {
        *c = primitive(ctx, core::mem::take(c))?;
    }
    loop {
        let reduced = cols.iter().map(|c| reduce(ctx, lm, c)).collect::<Res<Vec<_>>>()?;
        let n = reduced.first().map_or(0, Vec::len);
        let rows: Vec<Vec<FqE>> = (0..n).map(|i| reduced.iter().map(|c| c[i].clone()).collect()).collect();
        let deps = nullspace(ctx, &f, rows, cols.len())?;
        let Some(dep) = deps.first() else {
            return Ok(cols);
        };
        let Some(j) = dep.iter().position(|x| !f.is_zero(x)) else {
            return Ok(cols);
        };
        let lead = f.inverse(ctx, &dep[j])?;
        let mut w = vec![t.zero(); cols[j].len()];
        for (c, col) in dep.iter().zip(&cols) {
            if f.is_zero(c) {
                continue;
            }
            let c = f.mul(ctx, c, &lead)?;
            let lifted = lm.lift_residue(ctx, red, &c)?;
            for (x, y) in w.iter_mut().zip(col) {
                let ly = t.mul(ctx, &lifted, y)?;
                *x = t.add(ctx, x, &ly)?;
            }
        }
        let w = scale(ctx, &t, &w, &inv_p)?;
        cols[j] = primitive(ctx, w)?;
    }
}

/// L(m·(x)∞ − n·P) over C′ as the kernel of the membership conditions, with what the coefficients need.
pub(crate) struct MembershipSpace<'a> {
    /// A basis of the space (vectors of V(m)).
    pub(crate) kernel: Vec<Vec<E>>,
    gens: Vec<V>,
    inverse: Vec<Vec<crate::alg_curve::CurveScalar>>,
    u: Vec<Vec<P>>,
    cf: crate::alg_curve::CurveField<'a>,
}

/// The space (module docs): I(P)ⁿ's Hermite basis H; v ∈ V(m) is in I(P)ⁿ when its coordinates times H⁻¹ are
/// polynomial (finite) or local at u = 0 (infinity), linear conditions on v.
pub(crate) fn membership_space<'a>(
    ctx: &mut Ctx,
    side: &Side<'a>,
    comp: &Component,
    n: usize,
    m: usize,
    size: usize,
) -> Res<MembershipSpace<'a>> {
    let t = side.x.base;
    let ring = if comp.infinity { &side.u } else { &side.x };
    let table = if comp.infinity { &side.infinity } else { &side.finite };
    let cf = curve_field(&t, if comp.infinity { "u" } else { "x" })?;
    let gens = generators(ctx, ring, table, &comp.ideal.basis, n)?;
    let hermite = module_hermite(ctx, ring, &gens, n, None)?;
    let mut h = Vec::new();
    let mut u = Vec::new();
    for (row, tr) in hermite.reduced.iter().zip(&hermite.transformation) {
        if row.iter().any(|p| !p.is_zero()) {
            h.push(row.clone());
            u.push(tr.clone());
        }
    }
    demand(h.len() == n, FAIL, "I(P)ⁿ of full rank")?;
    let hm: Vec<Vec<_>> = h
        .iter()
        .map(|r| r.iter().map(|p| cf.from_poly(p.clone())).collect())
        .collect();
    let Some((inverse, det)) = invert_determinant(ctx, &cf, &hm)? else {
        return fail(FAIL, "I(P)ⁿ of full rank");
    };
    demand(det.denominator().degree() == 0, FAIL, "a polynomial determinant")?;
    let det_p = det.numerator().clone();
    let order = det_p.coefficients().iter().take_while(|c| t.is_zero(c)).count();
    let coords = |ctx: &mut Ctx, v: &[E]| -> Res<Vec<_>> {
        if comp.infinity {
            local_coordinates(ctx, side, v, m)
        } else {
            Ok(finite_coordinates(ctx, side, v, m)?
                .into_iter()
                .map(|p| cf.from_poly(p))
                .collect())
        }
    };
    // Membership conditions, linear in v: the coordinates c = w·H⁻¹ polynomial (finite) or local (infinity).
    let mut columns: Vec<Vec<E>> = Vec::with_capacity(size);
    for b in 0..size {
        let mut e = vec![t.zero(); size];
        e[b] = t.one();
        let w = coords(ctx, &e)?;
        let mut col = Vec::new();
        for k in 0..n {
            let mut z = cf.zero();
            for (wi, row) in w.iter().zip(&inverse) {
                let x = cf.mul(ctx, wi, &row[k])?;
                z = cf.add(ctx, &z, &x)?;
            }
            let zd = cf.mul(ctx, &z, &det)?; // w·adj
            if comp.infinity {
                col.extend(series(ctx, &t, zd.numerator(), zd.denominator(), order)?);
            } else {
                demand(zd.denominator().degree() == 0, FAIL, "w·adj polynomial")?;
                let num = zd.numerator().clone();
                let dc = zd.denominator().coefficients()[0].clone();
                let dc = t.inverse(ctx, &dc)?;
                let dcp = ring.constant(ctx, dc)?;
                let num = ring.mul(ctx, &num, &dcp)?;
                let rem = divide(ctx, ring, &num, &det_p)?.remainder;
                let len = det_p.degree().max(0) as usize;
                for i in 0..len {
                    col.push(rem.coefficients().get(i).cloned().unwrap_or_else(|| t.zero()));
                }
            }
        }
        columns.push(col);
    }
    let rows_n = columns.first().map_or(0, Vec::len);
    let rows: Vec<Vec<E>> = (0..rows_n)
        .map(|i| columns.iter().map(|c| c[i].clone()).collect())
        .collect();
    let kernel = nullspace(ctx, &t, rows, size)?;
    Ok(MembershipSpace {
        kernel,
        gens,
        inverse,
        u,
        cf,
    })
}

/// v's coefficients on the products of n rows (v in the space).
pub(crate) fn membership_coefficients(
    ctx: &mut Ctx,
    side: &Side<'_>,
    comp: &Component,
    space: &MembershipSpace<'_>,
    v: &[E],
    m: usize,
) -> Res<Vec<Coefficient>> {
    let n = side.weights.len();
    let cf = &space.cf;
    let w = if comp.infinity {
        local_coordinates(ctx, side, v, m)?
    } else {
        finite_coordinates(ctx, side, v, m)?
            .into_iter()
            .map(|p| cf.from_poly(p))
            .collect()
    };
    let mut c = vec![cf.zero(); n];
    for (k, ck) in c.iter_mut().enumerate() {
        for (wi, row) in w.iter().zip(&space.inverse) {
            let x = cf.mul(ctx, wi, &row[k])?;
            *ck = cf.add(ctx, ck, &x)?;
        }
    }
    let mut out = Vec::with_capacity(space.gens.len());
    for g in 0..space.gens.len() {
        let mut acc = cf.zero();
        for (ck, ur) in c.iter().zip(&space.u) {
            let x = cf.mul(ctx, ck, &cf.from_poly(ur[g].clone()))?;
            acc = cf.add(ctx, &acc, &x)?;
        }
        out.push(Coefficient {
            numerator: acc.numerator().clone(),
            denominator: acc.denominator().clone(),
        });
    }
    Ok(out)
}

/// A component's point (module docs).
#[allow(clippy::too_many_arguments)]
fn make_point(
    ctx: &mut Ctx,
    side: &Side<'_>,
    lm: &LevelMap<'_>,
    red: &Reducer<'_>,
    lc: &LiftedCurve,
    model: &Model,
    d: &Divisor<'_>,
    index: usize,
) -> Res<Point> {
    let t = lm.target();
    let comp = &d.components[index];
    let n = lc.n;
    let m = model.r0 + comp.degree;
    let size = dim(lc, m);
    let space = membership_space(ctx, side, comp, n, m, size)?;
    let kernel = space.kernel.clone();
    demand(
        kernel.len() == model.point_rank(),
        FAIL,
        "the point's Riemann–Roch rank over C′",
    )?;
    let sat = saturate(ctx, lm, red, kernel)?;
    // Pivots at 𝔭 in V(2r₀): the row rank profile of the reductions.
    let level = 2 * model.r0;
    let embedded: Vec<Vec<E>> = sat.iter().map(|v| embed_c(&t, &lc.weights, v, m, level)).collect();
    let reduced = embedded.iter().map(|v| reduce(ctx, lm, v)).collect::<Res<Vec<_>>>()?;
    let f = lm.gr.field().clone();
    let mut pivots = Vec::new();
    let mut echelon: Vec<(usize, Vec<FqE>)> = Vec::new();
    for row in 0..dim(lc, level) {
        let mut r: Vec<FqE> = reduced.iter().map(|c| c[row].clone()).collect();
        for (pc, e) in &echelon {
            if f.is_zero(&r[*pc]) {
                continue;
            }
            let inv = f.inverse(ctx, &e[*pc])?;
            let c = f.mul(ctx, &r[*pc], &inv)?;
            for (x, y) in r.iter_mut().zip(e) {
                let cy = f.mul(ctx, &c, y)?;
                *x = f.sub(ctx, x, &cy)?;
            }
        }
        if let Some(pc) = r.iter().position(|x| !f.is_zero(x)) {
            echelon.push((pc, r));
            pivots.push(row);
        }
    }
    demand(pivots.len() == sat.len(), FAIL, "a saturated point of full rank at 𝔭")?;
    let mi: Vec<Vec<E>> = pivots
        .iter()
        .map(|p| embedded.iter().map(|c| c[*p].clone()).collect())
        .collect();
    let Some((mi_inv, _)) = invert_determinant(ctx, &t, &mi)? else {
        return fail(FAIL, "an invertible pivot block");
    };
    let mut vectors = Vec::with_capacity(sat.len());
    for col in 0..sat.len() {
        let mut v = vec![t.zero(); size];
        for (row, sv) in mi_inv.iter().zip(&sat) {
            let c = &row[col];
            if t.is_zero(c) {
                continue;
            }
            for (x, y) in v.iter_mut().zip(sv) {
                let cy = t.mul(ctx, c, y)?;
                *x = t.add(ctx, x, &cy)?;
            }
        }
        vectors.push(v);
    }
    let mut coefficients = Vec::with_capacity(vectors.len());
    for v in &vectors {
        coefficients.push(membership_coefficients(ctx, side, comp, &space, v, m)?);
    }
    Ok(Point {
        component: index,
        vectors,
        pivots,
        coefficients,
    })
}

struct Program<'a> {
    lc: &'a LiftedCurve,
    model: &'a Model,
    values: Vec<Systematic>,
    steps: Vec<Step>,
}

impl Program<'_> {
    fn flip(&mut self, ctx: &mut Ctx, i: usize, j: usize) -> Res<usize> {
        let data = make_addflip(ctx, self.lc, self.model, &self.values[i], &self.values[j])?;
        self.values.push(data.result.clone());
        self.steps.push(Step {
            left: i,
            right: j,
            data,
        });
        Ok(self.values.len() - 1)
    }

    fn neg(&mut self, ctx: &mut Ctx, i: usize) -> Res<usize> {
        self.flip(ctx, i, 0)
    }

    fn add(&mut self, ctx: &mut Ctx, i: usize, j: usize) -> Res<usize> {
        let s = self.flip(ctx, i, j)?;
        self.neg(ctx, s)
    }

    fn multiple(&mut self, ctx: &mut Ctx, i: usize, k: &BigInt) -> Res<usize> {
        let bits = k.bit_len();
        let mut acc = i;
        for b in (0..bits.saturating_sub(1)).rev() {
            acc = self.add(ctx, acc, acc)?;
            if k.shr_floor(b).is_odd() {
                acc = self.add(ctx, acc, i)?;
            }
        }
        Ok(acc)
    }
}

/// Route C for the divisor at `prime`, with N·D̄ principal there (N from G13's order), climbing to at most `levels`.
pub fn certify_lift(
    ctx: &mut Ctx,
    st: &Setting<'_, '_>,
    d: &Divisor<'_>,
    prime: KatzPrime,
    order: &BigInt,
    levels: u32,
) -> Res<LiftProof> {
    ctx.producer("certify_lift")?;
    let red = reduce_curve(ctx, st.s, st.curve, st.proof, d.normal, d.splitting, d.image, &prime)?;
    let n = red.n;
    let g = red.genus as usize;
    let mut r0 = (2 * g + 1).div_ceil(n).max(1);
    for (c, comp) in d.counts.iter().zip(d.components) {
        if !c.is_zero() {
            r0 = r0.max(comp.degree);
        }
    }
    let integral = integral_presentation(ctx, &red.reducer.target)?;
    let lift2 = hensel(ctx, &red.reducer.prime, &integral.integral, &prime, 2)?;
    let lm2 = level_map(ctx, &red.reducer, d.image, &lift2)?;
    let lc2 = lift_curve(ctx, st.s, st.curve, d.normal, &lm2)?;
    let model2 = Model::new(&lc2, r0)?;
    let side2 = side(ctx, st.s, st.curve, d.normal, &lm2.map)?;
    let mut points = Vec::new();
    for (i, c) in d.counts.iter().enumerate() {
        if !c.is_zero() {
            points.push(make_point(ctx, &side2, &lm2, &red.reducer, &lc2, &model2, d, i)?);
        }
    }
    for level in 2..=levels {
        let lift = hensel(ctx, &red.reducer.prime, &integral.integral, &prime, level)?;
        let lm = level_map(ctx, &red.reducer, d.image, &lift)?;
        let lc = lift_curve(ctx, st.s, st.curve, d.normal, &lm)?;
        let model = Model::new(&lc, r0)?;
        let side = side(ctx, st.s, st.curve, d.normal, &lm.map)?;
        let mut program = Program {
            lc: &lc,
            model: &model,
            values: vec![origin(ctx, &lc, &model)?],
            steps: Vec::new(),
        };
        let mut indices = Vec::with_capacity(points.len());
        for point in &points {
            let sys = check_point(ctx, &side, &lm, &lc, &model, d, point)?;
            program.values.push(sys);
            indices.push((program.values.len() - 1, point.component));
        }
        let mut total: Option<usize> = None;
        for (vi, comp) in &indices {
            let t = order * &d.counts[*comp];
            if t.is_zero() {
                continue;
            }
            let mut v = program.multiple(ctx, *vi, &t.abs())?;
            if t.is_negative() {
                v = program.neg(ctx, v)?;
            }
            total = Some(match total {
                None => v,
                Some(a) => program.add(ctx, a, v)?,
            });
        }
        let Some(last) = total else {
            return fail(FAIL, "a nonzero divisor");
        };
        // The end value must be the last: a single point is moved there by two negations.
        let last = if last + 1 == program.values.len() {
            last
        } else {
            let a = program.neg(ctx, last)?;
            program.neg(ctx, a)?
        };
        if let Some(end) = make_end(ctx, &lc, &model, &program.values[last])? {
            return Ok(LiftProof {
                prime,
                lift,
                r0,
                points,
                steps: program.steps,
                end,
            });
        }
    }
    fail(
        Code::Unsupported,
        "no level within the budget shows the bundle nontrivial",
    )
}
