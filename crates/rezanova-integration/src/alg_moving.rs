// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L57 (PORT4 G15e): the divisor moved into good residue discs over unramified extensions of Q_p (owner decision 39,
//! amended after the outside review: `.task_tmp/port4-g15/review-check-g15e/findings.md`, item 3).
//!
//! **The move.** For a component P of degree d_P, z_P = n·P − d_P·(x)∞ (route C's class, L49). A function F in route
//! C's space L(m·(x)∞ − n·P) (vectors of V(m) in I(P)ⁿ, exact membership) has E′ := div F + m·(x)∞ − n·P ≥ 0, of
//! degree n(m − d_P). With A_a = (x − a)₀ for an integer a and div(x − a)^(m − d_P):
//! z_P ~ (m − d_P)·A_a − E′. E′ is accepted when its norm polynomial N_E′ = Norm_(K/C′(x))(F)/N_P(x)ⁿ (N_P the norm
//! of P's ideal; 1 at infinity) has a unit leading coefficient and degree n(m − d_P) (so E′ meets no infinite place,
//! nor does its reduction), and modulo 𝔭 is squarefree and prime to r̄ (so every point of E′ is good and defined over
//! an unramified extension: x̄ separates them). A_a needs r̄(ā) ≠ 0; Q(a, Y) is then squarefree modulo p.
//!
//! **Termination.** F runs through the base-p digit vectors of k = 1, 2, … on 𝔭-saturated bases of the spaces, m
//! from d_P + 1 up; the reductions cover the whole linear system |m·(x̄)∞ − n·P̄|. Every divisor class of degree d
//! with q^(d/2) large enough holds a prime divisor whose x̄ generates its residue field (explicit Chebotarev for the
//! Hilbert class field, Murty–Scherk 1994 Thm 1 as stated by Ding 2016 eq. (3.1) and Benbenishty Shpilka 2026
//! eq. (1); the non-generating ones are at most (n/d)·Σ_(d′|d, d′<d)(q^d′ + 1)), and such an E′ passes.
//!
//! **Points.** N̄_E′ and Q(a, Y) mod p are factored over F_p (Berlekamp, with Rabin's evidence) and each factor h̄ is
//! Hensel-lifted to h̃ dividing the polynomial modulo p^N. An orbit lives in Z/p^W\[t\]/(h̃): for E′, x = t and y is the
//! common root of Q(t, Y) and F(t, Y) (ȳ by a gcd over F_(p^k), then Newton on Q); for A_a, x = a and y = t.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_coleman::Point;
use crate::alg_coleman_model::Model;
use crate::alg_curve::{CurveConstant, curve_field};
use crate::alg_katz::{FP, Reducer};
use crate::alg_lift_curve::LevelMap;
use crate::alg_matrix::invert_determinant;
use crate::alg_padic::{Pa, PaField};
use crate::alg_places::{E, P, mul as order_mul};
use crate::alg_residue_divisors::Component;
use crate::alg_route_c::{Coefficient, Side, check_membership, finite_coordinates};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, Ring};
use crate::fq::{Fq, FqE};
use crate::fq_factor::{FqFactorization, verify_factor_fq};
use crate::gr::{Gr, GrE};
use crate::integer::{iadd, imul, isub};
use crate::poly::{Poly, PolyRing, divide, exact_divide, gcd};

const FAIL: Code = Code::VerificationFailed;

/// A factor modulo p with Rabin's evidence and its Hensel lift modulo p^W, the working level (monic, low degree
/// first). One level W serves the lifts, the orbit fields and the points, so the points are exact there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lifted {
    /// h̄ and its evidence, as one irreducible factor.
    pub factor: crate::fq_factor::FqFactor,
    /// h̃ modulo p^N.
    pub lift: Vec<BigInt>,
}

/// One component's move (module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct MovedComponent {
    /// The component's index.
    pub component: usize,
    /// m.
    pub m: usize,
    /// F in V(m) over C′.
    pub vector: Vec<E>,
    /// F's membership coefficients in I(P)ⁿ.
    pub coefficients: Vec<Coefficient>,
    /// The factors of N̄_E′.
    pub factors: Vec<Lifted>,
}

/// The good fibre A_a and its factors of Q(a, Y) mod p.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fibre {
    /// a.
    pub a: BigInt,
    /// The factors.
    pub factors: Vec<Lifted>,
}

/// The move of a divisor (module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct Moving {
    /// A_a.
    pub fibre: Fibre,
    /// Per component.
    pub components: Vec<MovedComponent>,
}

/// An orbit for L56: multiplicity, the field's modulus lift, and one point.
pub struct OrbitPoint {
    /// n_O.
    pub multiplicity: BigInt,
    /// The orbit's field Q_(p^k) at the working level.
    pub field: PaField,
    /// k.
    pub k: usize,
    /// The point.
    pub point: Point,
}

/// The data the move needs at the prime.
pub struct AtPrime<'a, 'c> {
    /// The curve over C′.
    pub side: &'a Side<'c>,
    /// C′ → GR(p^N).
    pub lm: &'a LevelMap<'c>,
    /// The reduction at 𝔭.
    pub reducer: &'a Reducer<'c>,
    /// The model over C (Q, r, W⁰).
    pub model: &'a Model<CurveConstant>,
    /// W⁰ over r (over C).
    pub w0: &'a [Vec<(Poly<CurveConstant>, u64)>],
    /// n.
    pub n: usize,
}

/// a·b in O_fin over C′\[x\] through the moved table.
fn norm(ctx: &mut Ctx, at: &AtPrime<'_, '_>, f: &[P]) -> Res<P> {
    let side = at.side;
    let n = at.n;
    let t = side.x.base;
    let cf = curve_field(&t, "x")?;
    let mut cols = Vec::with_capacity(n);
    for b in 0..n {
        let mut e = vec![side.x.zero(); n];
        e[b] = side.x.one();
        cols.push(order_mul(ctx, &side.x, &side.finite, &f.to_vec(), &e)?);
    }
    let m: Vec<Vec<_>> = (0..n)
        .map(|i| cols.iter().map(|c| cf.from_poly(c[i].clone())).collect())
        .collect();
    let Some((_, det)) = invert_determinant(ctx, &cf, &m)? else {
        return fail(FAIL, "F ≠ 0");
    };
    demand(det.denominator().degree() == 0, FAIL, "a polynomial norm")?;
    let d0 = det.denominator().coefficients()[0].clone();
    let inv = t.inverse(ctx, &d0)?;
    side.x.scale(ctx, det.numerator(), &inv)
}

/// N_P for a finite component: the determinant of its ideal's basis (O_fin coordinates), monic.
fn ideal_norm(ctx: &mut Ctx, at: &AtPrime<'_, '_>, comp: &Component) -> Res<P> {
    let side = at.side;
    if comp.infinity {
        return Ok(side.x.one());
    }
    let t = side.x.base;
    let cf = curve_field(&t, "x")?;
    let m: Vec<Vec<_>> = comp
        .ideal
        .basis
        .iter()
        .map(|row| row.iter().map(|p| cf.from_poly(p.clone())).collect())
        .collect();
    let Some((_, det)) = invert_determinant(ctx, &cf, &m)? else {
        return fail(FAIL, "I(P) of full rank");
    };
    demand(det.denominator().degree() == 0, FAIL, "a polynomial ideal norm")?;
    let num = det.numerator().clone();
    let lc = side.x.leading(&num)?;
    let inv = t.inverse(ctx, &lc)?;
    side.x.scale(ctx, &num, &inv)
}

/// N_E′ = Norm(F)/N_Pⁿ over C′, checked (module docs).
pub fn residual_norm(ctx: &mut Ctx, at: &AtPrime<'_, '_>, comp: &Component, f: &[P], m: usize) -> Res<P> {
    let side = at.side;
    let nf = norm(ctx, at, f)?;
    let np = ideal_norm(ctx, at, comp)?;
    let npn = side.x.power(ctx, &np, at.n as u64)?;
    let q = exact_divide(ctx, &side.x, &nf, &npn)?;
    let expected = (at.n * (m - comp.degree)) as isize;
    demand(
        q.degree() == expected,
        FAIL,
        "E′ of degree n(m − d_P) with no infinite support",
    )?;
    Ok(q)
}

/// A C′ polynomial modulo 𝔭, monic (its leading coefficient a unit at 𝔭).
fn reduced_monic(ctx: &mut Ctx, red: &Reducer<'_>, fx: &PolyRing<Fq>, p: &P) -> Res<FP> {
    let r = red.target_poly(ctx, fx, p)?;
    demand(r.degree() == p.degree(), FAIL, "a unit leading coefficient at 𝔭")?;
    let lc = fx.leading(&r)?;
    let inv = fx.base.inverse(ctx, &lc)?;
    fx.scale(ctx, &r, &inv)
}

/// N̄ squarefree, prime to r̄.
fn good(ctx: &mut Ctx, fx: &PolyRing<Fq>, n: &FP, rbar: &FP) -> Res<bool> {
    let d = fx.derivative(ctx, n)?;
    let g1 = gcd(ctx, fx, n, &d)?;
    let g2 = gcd(ctx, fx, n, rbar)?;
    Ok(g1.degree() == 0 && g2.degree() == 0)
}

/// Hensel lifts of a squarefree factorization f ≡ Π h̄ (mod p) to modulo p^level (f monic over Z, coordinates).
pub fn hensel_factors(
    ctx: &mut Ctx,
    prime: &Fq,
    f: &[BigInt],
    factors: &[Poly<FqE>],
    level: u32,
) -> Res<Vec<Vec<BigInt>>> {
    let p = prime.characteristic();
    let pb = BigInt::from(p);
    let modulus = pb.pow(level as u64);
    let fx = PolyRing::new(prime.clone(), "x")?;
    let to_fp = |ctx: &mut Ctx, v: &[BigInt]| -> Res<FP> {
        let cs = v.iter().map(|c| FqE::W(c.rem_euclid_u64(p).unwrap_or(0))).collect();
        fx.make(ctx, cs)
    };
    let mul = |ctx: &mut Ctx, a: &[BigInt], b: &[BigInt]| -> Res<Vec<BigInt>> {
        let mut out = vec![BigInt::ZERO; a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                let t = imul(ctx, x, y)?;
                out[i + j] = iadd(ctx, &out[i + j], &t)?;
            }
        }
        Ok(out.into_iter().map(|c| c.div_rem_euclid(&modulus).1).collect())
    };
    let ints = |p: &FP| -> Vec<BigInt> {
        p.coefficients()
            .iter()
            .map(|c| {
                if let FqE::W(w) = c {
                    BigInt::from(*w)
                } else {
                    BigInt::ZERO
                }
            })
            .collect()
    };
    let mut rest: Vec<BigInt> = f.iter().map(|c| c.div_rem_euclid(&modulus).1).collect();
    let mut out = Vec::with_capacity(factors.len());
    for (i, h) in factors.iter().enumerate() {
        if i + 1 == factors.len() {
            demand(to_fp(ctx, &rest)? == *h, FAIL, "the last factor")?;
            out.push(rest.clone());
            break;
        }
        let rbar = to_fp(ctx, &rest)?;
        let d = divide(ctx, &fx, &rbar, h)?;
        demand(d.remainder.is_zero(), FAIL, "a factor of f modulo p")?;
        let hbar = h.clone();
        let cbar = d.quotient;
        let bez = crate::poly::extended_gcd(ctx, &fx, &hbar, &cbar)?;
        demand(bez.gcd.degree() == 0, FAIL, "coprime factors modulo p")?;
        let g0 = fx.leading(&bez.gcd)?;
        let g0 = fx.base.inverse(ctx, &g0)?;
        let s = fx.scale(ctx, &bez.s, &g0)?;
        let t = fx.scale(ctx, &bez.t, &g0)?;
        let mut g = ints(&hbar);
        let mut c = ints(&cbar);
        let mut pk = pb.clone();
        for _ in 1..level {
            let gc = mul(ctx, &g, &c)?;
            let mut e = Vec::with_capacity(rest.len());
            for (k, rk) in rest.iter().enumerate() {
                let v = isub(ctx, rk, gc.get(k).unwrap_or(&BigInt::ZERO))?;
                let v = v.div_rem_euclid(&modulus).1;
                demand(v.div_rem_euclid(&pk).1.is_zero(), FAIL, "the Hensel step")?;
                e.push(v.div_rem_euclid(&pk).0);
            }
            let ebar = to_fp(ctx, &e)?;
            // a = (t·e) mod ḡ for g, b = (s·e) mod c̄ for c: a·c̄ + b·ḡ ≡ e (s·ḡ + t·c̄ = 1).
            let te = fx.mul(ctx, &t, &ebar)?;
            let a = divide(ctx, &fx, &te, &hbar)?.remainder;
            let se = fx.mul(ctx, &s, &ebar)?;
            let b = divide(ctx, &fx, &se, &cbar)?.remainder;
            for (k, v) in ints(&a).into_iter().enumerate() {
                let add = imul(ctx, &v, &pk)?;
                g[k] = iadd(ctx, &g[k], &add)?.div_rem_euclid(&modulus).1;
            }
            for (k, v) in ints(&b).into_iter().enumerate() {
                let add = imul(ctx, &v, &pk)?;
                c[k] = iadd(ctx, &c[k], &add)?.div_rem_euclid(&modulus).1;
            }
            pk = imul(ctx, &pk, &pb)?;
        }
        let gc = mul(ctx, &g, &c)?;
        demand(gc == rest, FAIL, "f ≡ g·c (mod p^N)")?;
        out.push(g);
        rest = c;
    }
    Ok(out)
}

/// Checks the factors of `f` modulo p (product, irreducibility, distinctness, squarefree) and their lifts modulo p^N.
pub fn check_factors(ctx: &mut Ctx, prime: &Fq, f: &[BigInt], factors: &[Lifted], level: u32) -> Res<()> {
    let p = prime.characteristic();
    let fx = PolyRing::new(prime.clone(), "x")?;
    let fbar = fx.make(
        ctx,
        f.iter().map(|c| FqE::W(c.rem_euclid_u64(p).unwrap_or(0))).collect(),
    )?;
    demand(
        factors.iter().all(|l| l.factor.multiplicity == 1),
        FAIL,
        "a squarefree polynomial",
    )?;
    let fac = FqFactorization::Factors {
        unit: fx.base.one(),
        factors: factors.iter().map(|l| l.factor.clone()).collect(),
    };
    verify_factor_fq(ctx, &fx, &fbar, &fac)?;
    let modulus = BigInt::from(p).pow(level as u64);
    let mut prod = vec![BigInt::from(1u64)];
    for l in factors {
        demand(
            l.lift.len() == l.factor.polynomial.coefficients().len() && l.lift.last() == Some(&BigInt::from(1u64)),
            FAIL,
            "a monic lift",
        )?;
        for (c, w) in l.lift.iter().zip(l.factor.polynomial.coefficients()) {
            demand(FqE::W(c.rem_euclid_u64(p).unwrap_or(0)) == *w, FAIL, "h̃ ≡ h̄ (mod p)")?;
        }
        let mut next = vec![BigInt::ZERO; prod.len() + l.lift.len() - 1];
        for (i, x) in prod.iter().enumerate() {
            for (j, y) in l.lift.iter().enumerate() {
                let t = imul(ctx, x, y)?;
                next[i + j] = iadd(ctx, &next[i + j], &t)?;
            }
        }
        prod = next.into_iter().map(|c| c.div_rem_euclid(&modulus).1).collect();
    }
    let fm: Vec<BigInt> = f.iter().map(|c| c.div_rem_euclid(&modulus).1).collect();
    demand(prod == fm, FAIL, "Π h̃ ≡ f (mod p^N)")
}

/// The field Z/p^W\[t\]/(h̃) of an orbit.
pub fn orbit_field(ctx: &mut Ctx, prime: &Fq, l: &Lifted, level: u32) -> Res<(PaField, Gr)> {
    let field = Fq::extension(ctx, prime, "t", &l.factor.polynomial, l.factor.irreducibility.clone())?;
    let modulus = BigInt::from(prime.characteristic()).pow(level as u64);
    let phi: Vec<BigInt> = l.lift.iter().map(|c| c.div_rem_euclid(&modulus).1).collect();
    let gr = Gr::new(ctx, prime, &field, level, &phi)?;
    Ok((PaField::new(gr.clone(), level as i64), gr))
}

/// A C polynomial's coefficients in GR(p^W, k) through C → C′ → Z/p^N.
pub fn constant_poly(ctx: &mut Ctx, lm: &LevelMap<'_>, k: &Gr, p: &Poly<CurveConstant>) -> Res<Vec<GrE>> {
    let mut out = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        let v = lm.constant(ctx, c)?;
        out.push(k.from_poly(ctx, &v.0[..1])?);
    }
    Ok(out)
}

fn eval(ctx: &mut Ctx, k: &Gr, cs: &[GrE], x: &GrE) -> Res<GrE> {
    let mut out = k.zero();
    for c in cs.iter().rev() {
        out = k.mul(ctx, &out, x)?;
        out = k.add(ctx, &out, c)?;
    }
    Ok(out)
}

/// Q(x, Y) as polynomials over GR(k) in Y: coefficients q₀(x)…q_(n−1)(x), 1.
fn q_at(ctx: &mut Ctx, at: &AtPrime<'_, '_>, k: &Gr, x: &GrE) -> Res<Vec<GrE>> {
    let mut out = Vec::with_capacity(at.n + 1);
    for q in &at.model.q {
        let cs = constant_poly(ctx, at.lm, k, q)?;
        out.push(eval(ctx, k, &cs, x)?);
    }
    out.push(k.one());
    Ok(out)
}

/// The root of Q(x, Y) congruent to y₀, by Newton's iteration (∂Q/∂y a unit at a good point).
fn newton(ctx: &mut Ctx, k: &Gr, q: &[GrE], y0: &GrE) -> Res<GrE> {
    let mut y = y0.clone();
    let mut precision = 1;
    loop {
        let mut v = k.zero();
        for c in q.iter().rev() {
            v = k.mul(ctx, &v, &y)?;
            v = k.add(ctx, &v, c)?;
        }
        // ∂Q/∂y = Σ_(i≥1) i·cᵢ·y^(i−1), by Horner over i ≥ 1.
        let mut dv = k.zero();
        for (i, c) in q.iter().enumerate().skip(1).rev() {
            dv = k.mul(ctx, &dv, &y)?;
            let ii = k.of_integer(ctx, &BigInt::from(i as u64))?;
            let t = k.mul(ctx, &ii, c)?;
            dv = k.add(ctx, &dv, &t)?;
        }
        if k.is_zero(&v) {
            return Ok(y);
        }
        demand(precision < 2 * k.level(), FAIL, "Newton's iteration for y")?;
        demand(k.is_unit(&dv), FAIL, "∂Q/∂y a unit at a good point")?;
        let inv = k.inverse(ctx, &dv)?;
        let step = k.mul(ctx, &v, &inv)?;
        y = k.sub(ctx, &y, &step)?;
        precision *= 2;
    }
}

/// F(x, Y) = Σₖ [Σᵢ Fᵢ(x)·W⁰ᵢₖ(x)]·Yᵏ over GR(k) (F in η's coordinates over C′, r(x) a unit).
fn f_at(ctx: &mut Ctx, at: &AtPrime<'_, '_>, k: &Gr, eta: &[P], x: &GrE) -> Res<Vec<GrE>> {
    let r = constant_poly(ctx, at.lm, k, &at.model.r)?;
    let rx = eval(ctx, k, &r, x)?;
    demand(k.is_unit(&rx), FAIL, "r(x) a unit")?;
    let rinv = k.inverse(ctx, &rx)?;
    let mut out = vec![k.zero(); at.n];
    for (i, fi) in eta.iter().enumerate() {
        let mut cs = Vec::with_capacity(fi.coefficients().len());
        for c in fi.coefficients() {
            let v = at.lm.scalar(ctx, c)?;
            cs.push(k.from_poly(ctx, &v.0[..1])?);
        }
        let fv = eval(ctx, k, &cs, x)?;
        for (j, (num, a)) in at.w0[i].iter().enumerate() {
            if num.is_zero() {
                continue;
            }
            let ncs = constant_poly(ctx, at.lm, k, num)?;
            let nv = eval(ctx, k, &ncs, x)?;
            let mut t = k.mul(ctx, &fv, &nv)?;
            for _ in 0..*a {
                t = k.mul(ctx, &t, &rinv)?;
            }
            out[j] = k.add(ctx, &out[j], &t)?;
        }
    }
    Ok(out)
}

/// The orbit points of E′ for one moved component (module docs), checked: Q(P) = 0, F(P) ≡ 0 (mod p^N).
pub fn residual_points(
    ctx: &mut Ctx,
    at: &AtPrime<'_, '_>,
    mc: &MovedComponent,
    level: u32,
) -> Res<Vec<(PaField, usize, Point)>> {
    let prime = &at.reducer.prime;
    let eta = crate::alg_route_c::eta_polys(ctx, &at.side.x, &at.side.weights, &mc.vector, mc.m)?;
    let mut out = Vec::with_capacity(mc.factors.len());
    for l in &mc.factors {
        let (pf, k) = orbit_field(ctx, prime, l, level)?;
        let t = k.generator(ctx)?;
        let q = q_at(ctx, at, &k, &t)?;
        let fy = f_at(ctx, at, &k, &eta, &t)?;
        // ȳ: the root of gcd(Q̄(t̄, Y), F̄(t̄, Y)) over F_(p^k).
        let fk = k.field().clone();
        let yr = PolyRing::new(fk.clone(), "Y")?;
        let qr = q.iter().map(|c| k.reduce(ctx, c)).collect::<Res<Vec<_>>>()?;
        let qb = yr.make(ctx, qr)?;
        let fr = fy.iter().map(|c| k.reduce(ctx, c)).collect::<Res<Vec<_>>>()?;
        let fb = yr.make(ctx, fr)?;
        let g = gcd(ctx, &yr, &qb, &fb)?;
        demand(g.degree() == 1, FAIL, "one point of E′ above x")?;
        let y0 = fk.neg(ctx, &g.coefficients()[0])?;
        let y0 = k.lift(ctx, &y0)?;
        let y = newton(ctx, &k, &q, &y0)?;
        let fv = {
            let mut v = k.zero();
            for c in fy.iter().rev() {
                v = k.mul(ctx, &v, &y)?;
                v = k.add(ctx, &v, c)?;
            }
            v
        };
        demand(k.is_zero(&fv), FAIL, "F(P) = 0 at the working level")?;
        let x = pf.of_gr(ctx, &t)?;
        let yv = pf.of_gr(ctx, &y)?;
        out.push((pf, l.factor.polynomial.degree() as usize, Point { x, y: yv }));
    }
    Ok(out)
}

/// The orbit points of A_a: x = a, y = t for each factor of Q(a, Y) mod p.
pub fn fibre_points(ctx: &mut Ctx, at: &AtPrime<'_, '_>, fib: &Fibre, level: u32) -> Res<Vec<(PaField, usize, Point)>> {
    let prime = &at.reducer.prime;
    let mut out = Vec::with_capacity(fib.factors.len());
    for l in &fib.factors {
        let (pf, k) = orbit_field(ctx, prime, l, level)?;
        let t = k.generator(ctx)?;
        let a = k.of_integer(ctx, &fib.a)?;
        let q = q_at(ctx, at, &k, &a)?;
        let y = newton(ctx, &k, &q, &t)?;
        demand(y == t, FAIL, "t a root of Q(a, Y) at the working level")?;
        out.push((
            pf.clone(),
            l.factor.polynomial.degree() as usize,
            Point {
                x: pf.of_gr(ctx, &a)?,
                y: pf.of_gr(ctx, &t)?,
            },
        ));
    }
    Ok(out)
}

/// Q(a, Y) over Z/p^N (monic, coordinates) and r̄(ā) ≠ 0.
pub fn fibre_polynomial(ctx: &mut Ctx, at: &AtPrime<'_, '_>, a: &BigInt) -> Res<Vec<BigInt>> {
    let g = &at.lm.gr;
    let av = g.of_integer(ctx, a)?;
    let r = constant_poly(ctx, at.lm, g, &at.model.r)?;
    let ra = eval(ctx, g, &r, &av)?;
    demand(g.is_unit(&ra), FAIL, "r̄(ā) ≠ 0: a good fibre")?;
    let q = q_at(ctx, at, g, &av)?;
    Ok(q.into_iter().map(|c| c.0[0].clone()).collect())
}

/// Checks a moved component over C′ and modulo 𝔭, returning N_E′ over Z/p^N (module docs).
pub fn check_component(
    ctx: &mut Ctx,
    at: &AtPrime<'_, '_>,
    comp: &Component,
    mc: &MovedComponent,
    level: u32,
) -> Res<Vec<BigInt>> {
    demand(mc.m > comp.degree, FAIL, "m > d_P")?;
    check_membership(ctx, at.side, comp, at.n, &mc.vector, mc.m, &mc.coefficients)?;
    let f = finite_coordinates(ctx, at.side, &mc.vector, mc.m)?;
    let ne = residual_norm(ctx, at, comp, &f, mc.m)?;
    let fx = PolyRing::new(at.reducer.prime.clone(), "x")?;
    let nbar = reduced_monic(ctx, at.reducer, &fx, &ne)?;
    let rbar = at.reducer.poly(ctx, &fx, &at.model.r)?;
    demand(good(ctx, &fx, &nbar, &rbar)?, FAIL, "N̄_E′ squarefree and prime to r̄")?;
    // N_E′ over Z/p^N, monic.
    let g = &at.lm.gr;
    let lc = at.side.x.leading(&ne)?;
    let lci = at.side.x.base.inverse(ctx, &lc)?;
    let monic = at.side.x.scale(ctx, &ne, &lci)?;
    let mut out = Vec::with_capacity(monic.coefficients().len());
    for c in monic.coefficients() {
        let v = at.lm.scalar(ctx, c)?;
        out.push(v.0[0].clone());
    }
    let _ = g;
    check_factors(ctx, &at.reducer.prime, &out, &mc.factors, level)?;
    Ok(out)
}

/// Pa over Q_p from an integer.
pub fn integer(ctx: &mut Ctx, f: &PaField, v: &BigInt) -> Res<Pa> {
    f.of_integer(ctx, v)
}

/// The reduced curve's η-table over F_p\[x\] (`eta[a][i][b]`, L42's layout).
pub type ReducedTable = Vec<Vec<Vec<FP>>>;

/// Norm(F̄) over F_p\[x\] from F's reduced η-coordinates.
fn reduced_norm(ctx: &mut Ctx, fx: &PolyRing<Fq>, table: &ReducedTable, f: &[FP]) -> Res<FP> {
    let n = f.len();
    let ff = crate::rational_function::FractionField::new(fx.clone());
    let mut m = vec![vec![ff.zero(); n]; n];
    for b in 0..n {
        let mut e = vec![fx.zero(); n];
        e[b] = fx.one();
        let col = crate::alg_katz::table_product(ctx, fx, table, f, &e)?;
        for (i, v) in col.into_iter().enumerate() {
            m[i][b] = ff.from_poly(v);
        }
    }
    let Some((_, det)) = invert_determinant(ctx, &ff, &m)? else {
        return Ok(fx.zero());
    };
    demand(det.denominator().degree() == 0, FAIL, "a polynomial norm modulo 𝔭")?;
    let d0 = det.denominator().coefficients()[0].clone();
    let inv = fx.base.inverse(ctx, &d0)?;
    fx.scale(ctx, det.numerator(), &inv)
}

/// The base-p digits of k, as integer coefficients for `len` basis vectors.
fn digits(k: u64, p: u64, len: usize) -> Vec<u64> {
    let mut out = vec![0; len];
    let mut k = k;
    for o in out.iter_mut() {
        *o = k % p;
        k /= p;
    }
    out
}

/// Factors a monic polynomial modulo p (Berlekamp) and lifts the factors to p^level.
fn lifted_factors(ctx: &mut Ctx, prime: &Fq, f: &[BigInt], level: u32) -> Res<Vec<Lifted>> {
    let p = prime.characteristic();
    let fx = PolyRing::new(prime.clone(), "x")?;
    let fbar = fx.make(
        ctx,
        f.iter().map(|c| FqE::W(c.rem_euclid_u64(p).unwrap_or(0))).collect(),
    )?;
    let FqFactorization::Factors { factors, .. } = crate::fq_factor::factor_fq(ctx, &fx, &fbar)? else {
        return fail(FAIL, "a nonzero polynomial");
    };
    demand(
        factors.iter().all(|f| f.multiplicity == 1),
        FAIL,
        "a squarefree polynomial modulo p",
    )?;
    let polys: Vec<_> = factors.iter().map(|f| f.polynomial.clone()).collect();
    let lifts = hensel_factors(ctx, prime, f, &polys, level)?;
    Ok(factors
        .into_iter()
        .zip(lifts)
        .map(|(factor, lift)| Lifted { factor, lift })
        .collect())
}

/// The producer: a good fibre (a = 0, 1, −1, 2, −2, …) and a move of every component (module docs).
pub fn move_divisor(
    ctx: &mut Ctx,
    at: &AtPrime<'_, '_>,
    components: &[Component],
    table: &ReducedTable,
    level: u32,
    budget: u64,
) -> Res<Moving> {
    ctx.producer("move_divisor")?;
    let prime = at.reducer.prime.clone();
    let p = prime.characteristic();
    let fx = PolyRing::new(prime.clone(), "x")?;
    let rbar = at.reducer.poly(ctx, &fx, &at.model.r)?;
    // The fibre.
    let mut fibre = None;
    for i in 0..(2 * p + 2) {
        let a = if i % 2 == 1 {
            BigInt::from(i.div_ceil(2))
        } else {
            -BigInt::from(i / 2)
        };
        let Ok(q) = fibre_polynomial(ctx, at, &a) else {
            continue;
        };
        let factors = lifted_factors(ctx, &prime, &q, level)?;
        fibre = Some(Fibre { a, factors });
        break;
    }
    let Some(fibre) = fibre else {
        return fail(Code::Unsupported, "no good fibre over F_p");
    };
    let mut moved = Vec::with_capacity(components.len());
    for (index, comp) in components.iter().enumerate() {
        let mut found = None;
        let np = ideal_norm(ctx, at, comp)?;
        let npbar = reduced_monic(ctx, at.reducer, &fx, &np)?;
        let npn = fx.power(ctx, &npbar, at.n as u64)?;
        'm: for m in comp.degree + 1..=comp.degree + 3 * at.n + 8 {
            let size: usize = at
                .side
                .weights
                .iter()
                .map(|d| (m as u64 + 1).saturating_sub(*d) as usize)
                .sum();
            let space = crate::alg_route_c::membership_space(ctx, at.side, comp, at.n, m, size)?;
            if space.kernel.is_empty() {
                continue;
            }
            let basis = crate::alg_route_c::saturate(ctx, at.lm, at.reducer, space.kernel.clone())?;
            let t = at.side.x.base;
            for k in 1..budget {
                let ds = digits(k, p, basis.len());
                if k >= p.saturating_pow(basis.len() as u32) {
                    break;
                }
                let mut v = vec![t.zero(); size];
                for (d, b) in ds.iter().zip(&basis) {
                    if *d == 0 {
                        continue;
                    }
                    let c = t.rational(ctx, &crate::rational::Rational::integer(BigInt::from(*d)))?;
                    for (x, y) in v.iter_mut().zip(b) {
                        let cy = t.mul(ctx, &c, y)?;
                        *x = t.add(ctx, x, &cy)?;
                    }
                }
                let eta = crate::alg_route_c::eta_polys(ctx, &at.side.x, &at.side.weights, &v, m)?;
                let fbar = eta
                    .iter()
                    .map(|q| at.reducer.target_poly(ctx, &fx, q))
                    .collect::<Res<Vec<_>>>()?;
                let nbar = reduced_norm(ctx, &fx, table, &fbar)?;
                if nbar.is_zero() {
                    continue;
                }
                let d = divide(ctx, &fx, &nbar, &npn)?;
                if !d.remainder.is_zero() || d.quotient.degree() != (at.n * (m - comp.degree)) as isize {
                    continue;
                }
                if !good(ctx, &fx, &d.quotient, &rbar)? {
                    continue;
                }
                let coefficients = crate::alg_route_c::membership_coefficients(ctx, at.side, comp, &space, &v, m)?;
                found = Some((m, v, coefficients));
                break 'm;
            }
        }
        let Some((m, vector, coefficients)) = found else {
            return fail(Code::Unsupported, "no good residual within the budget");
        };
        let f = finite_coordinates(ctx, at.side, &vector, m)?;
        let ne = residual_norm(ctx, at, comp, &f, m)?;
        let lc = at.side.x.leading(&ne)?;
        let lci = at.side.x.base.inverse(ctx, &lc)?;
        let monic = at.side.x.scale(ctx, &ne, &lci)?;
        let mut ints = Vec::with_capacity(monic.coefficients().len());
        for c in monic.coefficients() {
            ints.push(at.lm.scalar(ctx, c)?.0[0].clone());
        }
        let factors = lifted_factors(ctx, &prime, &ints, level)?;
        moved.push(MovedComponent {
            component: index,
            m,
            vector,
            coefficients,
            factors,
        });
    }
    Ok(Moving {
        fibre,
        components: moved,
    })
}

#[cfg(test)]
mod tests;
