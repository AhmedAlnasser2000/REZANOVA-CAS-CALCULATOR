// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L5 (G4): Rioboo's real forms of the logarithmic part (Bronstein, *Symbolic Integration I*, §2.8: LogToReal and
//! LogToAtan), for the readable answer.
//!
//! A canonical term sums a·log S(a, x) over the roots a of its modulus. For each irreducible factor f of the
//! modulus over Q, the roots are found in closed form (u + iv with u and v in Q or in one real Q(√d), the owner's
//! "up to one square root"):
//! - f(u + iv) = P(u, v) + i·Q(u, v); the real u are roots of H(u) = res_v(P, Q);
//! - each v is a root of gcd(P(u, v), Q(u, v)).
//!
//! The pieces, with A + iB = S(u + iv, x):
//! - a real root gives u·log|S(u, x)|;
//! - a conjugate pair gives u·log(A² + B²) + v·LogToAtan(A, B), a sum of arctangents of polynomials, so the result
//!   is continuous on the whole real line.
//!
//! When the roots are out of reach (an irreducible factor of degree 3 or more than 4, a quartic with a real root,
//! or a second square root), the factor stays an exact root sum.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::factor::factor_rational;
use crate::field::{Field, RationalField, Ring};
use crate::poly::{Poly, PolyRing, divide, exact_divide, extended_gcd, gcd};
use crate::primitive::{QPoly, QPolyPoly};
use crate::quadratic::{Quad, QuadraticField, RealField, Sqrt};
use crate::rational::Rational;
use crate::sturm::real_root_count;
use crate::subresultant::resultant;

/// re + i·im.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Complex<E> {
    /// The real part.
    pub re: E,
    /// The imaginary part.
    pub im: E,
}

fn cmul<R: Ring>(ctx: &mut Ctx, r: &R, x: &Complex<R::E>, y: &Complex<R::E>) -> Res<Complex<R::E>> {
    let (rr, ii) = (r.mul(ctx, &x.re, &y.re)?, r.mul(ctx, &x.im, &y.im)?);
    let (ri, ir) = (r.mul(ctx, &x.re, &y.im)?, r.mul(ctx, &x.im, &y.re)?);
    Ok(Complex {
        re: r.sub(ctx, &rr, &ii)?,
        im: r.add(ctx, &ri, &ir)?,
    })
}

/// p(z) for p ∈ Q[a], with the coefficients read in the ring by `lift`.
fn eval_complex<R: Ring>(
    ctx: &mut Ctx,
    r: &R,
    p: &QPoly,
    z: &Complex<R::E>,
    lift: &dyn Fn(&mut Ctx, &Rational) -> Res<R::E>,
) -> Res<Complex<R::E>> {
    let mut acc = Complex {
        re: r.zero(),
        im: r.zero(),
    };
    for c in p.coefficients().iter().rev() {
        ctx.tick(1)?;
        acc = cmul(ctx, r, &acc, z)?;
        let c = lift(ctx, c)?;
        acc.re = r.add(ctx, &acc.re, &c)?;
    }
    Ok(acc)
}

/// A real and an imaginary part.
pub type Parts<E> = (Poly<E>, Poly<E>);

/// A + iB = S(z, x) for S given as a polynomial in x over Q[a].
pub fn specialize<F: RealField>(ctx: &mut Ctx, rx: &PolyRing<F>, s: &QPolyPoly, z: &Complex<F::E>) -> Res<Parts<F::E>> {
    let f = &rx.base;
    let lift = |c: &mut Ctx, q: &Rational| f.rational(c, q);
    let (mut re, mut im) = (Vec::new(), Vec::new());
    for c in s.coefficients() {
        let w = eval_complex(ctx, f, c, z, &lift)?;
        re.push(w.re);
        im.push(w.im);
    }
    Ok((rx.make(ctx, re)?, rx.make(ctx, im)?))
}

/// Bronstein's LogToAtan as a loop: polynomials P with d/dx Σ 2·atan(P) = d/dx i·log((A + iB)/(A − iB)).
pub fn log_to_atan<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, a: &Poly<F::E>, b: &Poly<F::E>) -> Res<Vec<Poly<F::E>>> {
    demand(!b.is_zero(), Code::InvalidInput, "LogToAtan needs B ≠ 0")?;
    let (mut a, mut b) = (a.clone(), b.clone());
    let mut out = Vec::new();
    loop {
        ctx.tick(1)?;
        if b.is_zero() {
            return Ok(out);
        }
        let d = divide(ctx, r, &a, &b)?;
        if d.remainder.is_zero() {
            out.push(d.quotient);
            return Ok(out);
        }
        if a.degree() < b.degree() {
            let nb = r.neg(ctx, &b)?;
            (a, b) = (nb, a);
            continue;
        }
        // B·D − A·C = G, then 2·atan((A·D + B·C)/G) and continue with (D, C).
        let na = r.neg(ctx, &a)?;
        let e = extended_gcd(ctx, r, &b, &na)?;
        let ad = r.mul(ctx, &a, &e.s)?;
        let bc = r.mul(ctx, &b, &e.t)?;
        let top = r.add(ctx, &ad, &bc)?;
        out.push(exact_divide(ctx, r, &top, &e.gcd)?);
        (a, b) = (e.s, e.t);
    }
}

/// The roots of an irreducible factor in a field F, or why not.
pub enum Solved<E> {
    /// (u, v) with v = 0 for each real root and v > 0 for one root of each conjugate pair.
    Roots(Vec<(E, E)>),
    /// The roots need Q(√core); try again there.
    Needs(BigInt),
    /// Out of reach (degree, a real root of a quartic, a second square root).
    Unsolvable,
}

/// The roots of f in closed form within F.
pub fn solve_factor<F: RealField>(ctx: &mut Ctx, field: &F, f: &QPoly) -> Res<Solved<F::E>> {
    let n = f.degree();
    let rq = PolyRing::new(RationalField, "a")?;
    if n == 1 {
        let lc = rq.leading(f)?;
        let root = f.coefficients()[0].div(ctx, &lc)?.neg(ctx)?;
        return Ok(Solved::Roots(Vec::from([(field.rational(ctx, &root)?, field.zero())])));
    }
    if (n != 2 && n != 4) || (n == 4 && real_root_count(ctx, &rq, f)? > 0) {
        return Ok(Solved::Unsolvable);
    }
    // f(u + iv) = P + iQ over Q[u][v] (outer v).
    let uv = PolyRing::new(PolyRing::new(RationalField, "u")?, "v")?;
    let u = uv.base.x(ctx)?;
    let z = Complex {
        re: uv.constant(ctx, u)?,
        im: uv.x(ctx)?,
    };
    let lift = |c: &mut Ctx, q: &Rational| {
        let k = uv.base.constant(c, q.clone())?;
        uv.constant(c, k)
    };
    let w = eval_complex(ctx, &uv, f, &z, &lift)?;
    let h = resultant(ctx, &uv, &w.re, &w.im)?;
    let Some(factors) = factor_rational(ctx, &uv.base, &h)? else {
        return Ok(Solved::Unsolvable);
    };
    let rv = PolyRing::new(field.clone(), "v")?;
    let mut roots: Vec<(F::E, F::E)> = Vec::new();
    for (g, _) in &factors.factors {
        if g.degree() > 2 {
            continue;
        }
        let gf = field_poly(ctx, field, g)?;
        let us = match quadratic_roots(ctx, field, &gf)? {
            Ok(us) => us,
            Err(core) => return Ok(Solved::Needs(core)),
        };
        for u0 in us {
            let at = |c: &mut Ctx, p: &Poly<QPoly>| -> Res<Poly<F::E>> {
                let mut out = Vec::with_capacity(p.coefficients().len());
                for k in p.coefficients() {
                    let kf = field_poly(c, field, k)?;
                    out.push(rv.evaluate(c, &kf, &u0)?);
                }
                rv.make(c, out)
            };
            let (pu, qu) = (at(ctx, &w.re)?, at(ctx, &w.im)?);
            // A u with no common v (degree 0), or whose common v are out of reach (degree > 2, as where Q(u, v)
            // vanishes identically), adds nothing; the final coverage count decides.
            let g = gcd(ctx, &rv, &pu, &qu)?;
            if g.degree() < 1 || g.degree() > 2 {
                continue;
            }
            let vs = match quadratic_roots(ctx, field, &g)? {
                Ok(vs) => vs,
                Err(core) => return Ok(Solved::Needs(core)),
            };
            for v0 in vs {
                if field.sign(ctx, &v0)? >= 0 && !roots.iter().any(|(a, b)| *a == u0 && *b == v0) {
                    roots.push((u0.clone(), v0));
                }
            }
        }
    }
    let covered: isize = roots.iter().map(|(_, v)| if field.is_zero(v) { 1 } else { 2 }).sum();
    Ok(if covered == n {
        Solved::Roots(roots)
    } else {
        Solved::Unsolvable
    })
}

/// A polynomial over Q read in F.
fn field_poly<F: RealField>(ctx: &mut Ctx, field: &F, p: &QPoly) -> Res<Poly<F::E>> {
    let r = PolyRing::new(field.clone(), "t")?;
    let mut cs = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        cs.push(field.rational(ctx, c)?);
    }
    r.make(ctx, cs)
}

/// The real roots in F of a polynomial of degree 1 or 2 over F; `Err(core)` when they need Q(√core).
fn quadratic_roots<F: RealField>(ctx: &mut Ctx, field: &F, g: &Poly<F::E>) -> Res<Result<Vec<F::E>, BigInt>> {
    let r = PolyRing::new(field.clone(), "t")?;
    let g = crate::poly::monic(ctx, &r, g)?;
    let c = g.coefficients();
    if g.degree() == 1 {
        return Ok(Ok(Vec::from([field.neg(ctx, &c[0])?])));
    }
    // t² + pt + q: (−p ± √(p² − 4q))/2.
    let pp = field.mul(ctx, &c[1], &c[1])?;
    let four = field.of_integer(ctx, &BigInt::from(4))?;
    let fq = field.mul(ctx, &four, &c[0])?;
    let disc = field.sub(ctx, &pp, &fq)?;
    let two = field.of_integer(ctx, &BigInt::from(2))?;
    match field.sqrt(ctx, &disc)? {
        Sqrt::Root(s) => {
            let np = field.neg(ctx, &c[1])?;
            let (a, b) = (field.add(ctx, &np, &s)?, field.sub(ctx, &np, &s)?);
            let (a, b) = (field.exact_divide(ctx, &a, &two)?, field.exact_divide(ctx, &b, &two)?);
            Ok(Ok(if a == b { Vec::from([a]) } else { Vec::from([a, b]) }))
        }
        Sqrt::Needs(core) => Ok(Err(core)),
        Sqrt::Unavailable => Ok(Ok(Vec::new())),
    }
}

/// The closed-form roots of f: in Q, or in one Q(√d); `None` when out of reach.
pub enum Solution {
    /// All roots' real and imaginary parts are rational.
    Rational(Vec<(Rational, Rational)>),
    /// They all lie in this Q(√d).
    Quadratic(QuadraticField, Vec<(Quad, Quad)>),
}

/// Solves f in Q, or else in the one Q(√d) it asks for.
pub fn solve(ctx: &mut Ctx, f: &QPoly) -> Res<Option<Solution>> {
    match solve_factor(ctx, &RationalField, f)? {
        Solved::Roots(r) => Ok(Some(Solution::Rational(r))),
        Solved::Unsolvable => Ok(None),
        Solved::Needs(core) => {
            let k = QuadraticField::new(&core)?;
            match solve_factor(ctx, &k, f)? {
                Solved::Roots(r) => Ok(Some(Solution::Quadratic(k, r))),
                _ => Ok(None),
            }
        }
    }
}

/// One familiar piece before merging: c·log(N/D) (with |·| when `absolute`), or c·atan(P).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Raw<E> {
    /// c·log|N/D|.
    Log {
        /// c.
        coefficient: E,
        /// N.
        numerator: Poly<E>,
        /// D.
        denominator: Poly<E>,
        /// Whether |·| is needed.
        absolute: bool,
    },
    /// c·atan(P).
    Atan {
        /// c.
        coefficient: E,
        /// P.
        argument: Poly<E>,
    },
}

/// LogToReal's pieces for one factor whose roots are `roots`, with the term's argument `s`.
pub fn real_pieces<F: RealField>(
    ctx: &mut Ctx,
    rx: &PolyRing<F>,
    s: &QPolyPoly,
    roots: &[(F::E, F::E)],
) -> Res<Vec<Raw<F::E>>> {
    let f = &rx.base;
    let mut out = Vec::new();
    for (u0, v0) in roots {
        let z = Complex {
            re: u0.clone(),
            im: v0.clone(),
        };
        let (a, b) = specialize(ctx, rx, s, &z)?;
        if f.is_zero(v0) {
            demand(
                b.is_zero(),
                Code::VerificationFailed,
                "a real root gives a real log argument",
            )?;
            out.push(Raw::Log {
                coefficient: u0.clone(),
                numerator: a,
                denominator: rx.one(),
                absolute: true,
            });
            continue;
        }
        if !f.is_zero(u0) {
            let (aa, bb) = (rx.mul(ctx, &a, &a)?, rx.mul(ctx, &b, &b)?);
            let sum = rx.add(ctx, &aa, &bb)?;
            out.push(Raw::Log {
                coefficient: u0.clone(),
                numerator: sum,
                denominator: rx.one(),
                absolute: false,
            });
        }
        let two = f.of_integer(ctx, &BigInt::from(2))?;
        let coefficient = f.mul(ctx, &two, v0)?;
        for p in log_to_atan(ctx, rx, &a, &b)? {
            out.push(Raw::Atan {
                coefficient: coefficient.clone(),
                argument: p,
            });
        }
    }
    Ok(out)
}
