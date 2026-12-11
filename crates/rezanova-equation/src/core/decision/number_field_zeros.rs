//! Zeros of f = Σ cᵢ·yⁱ whose non-rational coefficients are all one algebraic number γ, by dynamic evaluation in
//! K = ℚ(γ) = ℚ[z]/(m) (port of `decision/number-field-zeros.ts`). For each ℚ-irreducible factor h of the norm N(f),
//! G = gcd(f, h) in K[y] (Euclid; inverses in K by the extended gcd with m). h is square-free, so at a root θ of h
//! exactly one of G and h/G vanishes: θ is a zero of f exactly when G(θ) = 0, decided by refining certified disks of
//! G(θ) and (h/G)(θ) until one excludes 0. None when f has several distinct non-rational coefficients.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::QQ;
use crate::core::algebra::factor::factor_q;
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::polynomial_division::{divide_with_remainder, integer_to_rational, monic};
use crate::core::algebra::polynomial_gcd::extended_gcd_q;
use crate::core::algebra::rational::{Rational, rational};
use crate::core::algebraic::root_of::RootOf;
use crate::core::execution::{Code, Ctx, Res, demand};
use crate::core::representation::evaluate::{EvaluationDomain, ExactValue, normalize_value};
use crate::core::representation::expression::ExpressionStore;

use super::algebraic_coefficients::{disk_of as disk_of_value, norm_polynomial};

type K = Vec<Rational>;
type KPoly = Vec<K>;

struct NumberField {
    m: K,
}

impl NumberField {
    fn reduce(&self, ctx: &mut Ctx, a: &K) -> Res<K> {
        Ok(divide_with_remainder::<QQ>(ctx, a, &self.m)?.1)
    }
    fn sub(&self, ctx: &mut Ctx, a: &K, b: &K) -> Res<K> {
        poly::sub::<QQ>(ctx, a, b)
    }
    fn mul(&self, ctx: &mut Ctx, a: &K, b: &K) -> Res<K> {
        let p = poly::mul::<QQ>(ctx, a, b)?;
        self.reduce(ctx, &p)
    }
    fn inverse(&self, ctx: &mut Ctx, a: &K) -> Res<K> {
        let e = extended_gcd_q(ctx, a, &self.m)?;
        demand(
            poly::degree(&e.gcd) == 0,
            Code::VerificationFailed,
            "a nonzero element of a number field is invertible",
        )?;
        self.reduce(ctx, &e.s)
    }
    fn trim(&self, a: &[K]) -> KPoly {
        let mut out = a.to_vec();
        while out.last().is_some_and(|c| c.is_empty()) {
            out.pop();
        }
        out
    }
    /// a = q·b + r in K[y] (b ≠ 0).
    fn divide(&self, ctx: &mut Ctx, a: &[K], b: &[K]) -> Res<(KPoly, KPoly)> {
        let mut r = self.trim(a);
        let db = b.len() - 1;
        let inv = self.inverse(ctx, &b[db])?;
        let mut q: KPoly = Vec::with_capacity(r.len().saturating_sub(db));
        for _ in 0..r.len().saturating_sub(db) {
            q.push(poly::zero::<QQ>(ctx)?);
        }
        let mut k = r.len() as isize - 1;
        while k >= db as isize {
            ctx.tick(1)?;
            let ku = k as usize;
            if !r[ku].is_empty() {
                let c = self.mul(ctx, &r[ku], &inv)?;
                q[ku - db] = c.clone();
                for j in 0..=db {
                    let t = self.mul(ctx, &c, &b[j])?;
                    r[ku - db + j] = self.sub(ctx, &r[ku - db + j], &t)?;
                }
            }
            k -= 1;
        }
        let rest = self.trim(&r[..db.min(r.len())]);
        Ok((self.trim(&q), rest))
    }
    fn gcd(&self, ctx: &mut Ctx, a: &[K], b: &[K]) -> Res<KPoly> {
        let mut x = self.trim(a);
        let mut y = self.trim(b);
        while !y.is_empty() {
            ctx.tick(1)?;
            let (_, r) = self.divide(ctx, &x, &y)?;
            x = y;
            y = r;
        }
        let inv = self.inverse(ctx, &x[x.len() - 1])?;
        let mut out = Vec::with_capacity(x.len());
        for c in &x {
            out.push(self.mul(ctx, c, &inv)?);
        }
        Ok(out)
    }
}

/// Fixed-point disks: centre (re, im)·2^−W and radius r·2^−W in big integers.
#[derive(Clone)]
struct Fixed {
    re: BigInt,
    im: BigInt,
    r: BigInt,
}

fn floor_div(n: &BigInt, d: &BigInt) -> BigInt {
    if !n.is_negative() {
        n / d
    } else {
        -(&(&(-n) + d) - &BigInt::ONE) / d.clone()
    }
}

fn fixed_of(q: &Rational, s: &BigInt) -> Fixed {
    let n = &q.num * s;
    let r = if (&n % &q.den).is_zero() {
        BigInt::ZERO
    } else {
        BigInt::ONE
    };
    Fixed {
        re: floor_div(&n, &q.den),
        im: BigInt::ZERO,
        r,
    }
}

fn fixed_disk(d: &super::algebraic_coefficients::Disk, s: &BigInt) -> Fixed {
    let at = |q: &Rational| floor_div(&(&q.num * s), &q.den);
    let r = -floor_div(&-(&d.r.num * s), &d.r.den);
    Fixed {
        re: at(&d.re),
        im: at(&d.im),
        r: &r + &BigInt::from(2),
    }
}

fn fixed_mul_add(ctx: &mut Ctx, acc: &Fixed, x: &Fixed, c: &Fixed, s: &BigInt) -> Res<Fixed> {
    ctx.tick(1)?;
    let re = floor_div(&(&(&acc.re * &x.re) - &(&acc.im * &x.im)), s);
    let im = floor_div(&(&(&acc.re * &x.im) + &(&acc.im * &x.re)), s);
    let a = &(&acc.re.abs() + &acc.im.abs()) * &x.r;
    let b = &(&x.re.abs() + &x.im.abs()) * &acc.r;
    let t = &(&a + &b) + &(&acc.r * &x.r);
    let r = &-floor_div(&-t, s) + &BigInt::from(2);
    Ok(Fixed {
        re: &re + &c.re,
        im: &im + &c.im,
        r: &r + &c.r,
    })
}

fn horner(ctx: &mut Ctx, cs: &[Fixed], x: &Fixed, s: &BigInt) -> Res<Fixed> {
    let mut acc = Fixed {
        re: BigInt::ZERO,
        im: BigInt::ZERO,
        r: BigInt::ZERO,
    };
    for c in cs.iter().rev() {
        acc = fixed_mul_add(ctx, &acc, x, c, s)?;
    }
    Ok(acc)
}

fn excludes_zero(d: &Fixed) -> bool {
    &(&d.re * &d.re) + &(&d.im * &d.im) > &d.r * &d.r
}

/// The zeros of f in the domain, or None when f's non-rational coefficients are not one generator.
pub fn number_field_zeros(
    store: &mut ExpressionStore,
    coefficients: &[ExactValue],
    domain: EvaluationDomain,
) -> Res<Option<Vec<ExactValue>>> {
    let generators: Vec<&RootOf> = coefficients
        .iter()
        .filter_map(|c| match c {
            ExactValue::Algebraic(r) => Some(r),
            ExactValue::Rational(_) => None,
        })
        .collect();
    if generators.is_empty() {
        return Ok(None);
    }
    let mut keys = std::collections::BTreeSet::new();
    for g in &generators {
        keys.insert(store.roots.canonical(&mut store.ctx, g)?.key);
    }
    if keys.len() != 1 {
        return Ok(None);
    }
    #[cfg(feature = "profile")]
    crate::core::profile::algebraic_path("one generator");
    let gamma = ExactValue::Algebraic(generators[0].clone());
    let ctx = &mut store.ctx;
    let m = {
        let q = integer_to_rational(ctx, generators[0].poly())?;
        monic::<QQ>(ctx, &q)?
    };
    let field = NumberField { m };
    let z = {
        let a = rational(ctx, BigInt::ZERO, BigInt::ONE)?;
        let b = rational(ctx, BigInt::ONE, BigInt::ONE)?;
        poly::make::<QQ>(ctx, vec![a, b])?
    };
    let mut f: KPoly = Vec::with_capacity(coefficients.len());
    for c in coefficients {
        f.push(match c {
            ExactValue::Rational(v) => poly::constant::<QQ>(ctx, v.clone())?,
            ExactValue::Algebraic(_) => z.clone(),
        });
    }
    // γ's disk and the coefficient disks cᵢ(γ) of each polynomial, once per working precision.
    let mut coefficient_disks: BTreeMap<(usize, u64), Vec<Fixed>> = BTreeMap::new();
    let mut coefficients_at = |ctx: &mut Ctx, key: usize, p: &[K], w: u64| -> Res<Vec<Fixed>> {
        if let Some(cs) = coefficient_disks.get(&(key, w)) {
            return Ok(cs.clone());
        }
        let s = BigInt::ONE.shl(w + 16);
        let width = rational(ctx, BigInt::ONE, BigInt::ONE.shl(w))?;
        let g = fixed_disk(&disk_of_value(ctx, &gamma, &width)?, &s);
        let mut cs = Vec::with_capacity(p.len());
        for c in p {
            let fixed: Vec<Fixed> = c.iter().map(|q| fixed_of(q, &s)).collect();
            cs.push(horner(ctx, &fixed, &g, &s)?);
        }
        coefficient_disks.insert((key, w), cs.clone());
        Ok(cs)
    };
    #[cfg(feature = "profile")]
    let w = store.ctx.usage().0;
    let norm = norm_polynomial(store, coefficients)?;
    #[cfg(feature = "profile")]
    crate::core::profile::algebraic_phase("norm", store.ctx.usage().0 - w);
    let mut out: Vec<ExactValue> = Vec::new();
    let mut next_key = 0usize;
    #[cfg(feature = "profile")]
    let w = store.ctx.usage().0;
    let factors = factor_q(&mut store.ctx, &norm)?.factors;
    #[cfg(feature = "profile")]
    crate::core::profile::algebraic_phase("factor", store.ctx.usage().0 - w);
    for (factor, _) in factors {
        let ctx = &mut store.ctx;
        let h = integer_to_rational(ctx, &factor)?;
        let mut big_h: KPoly = Vec::with_capacity(h.len());
        for c in &h {
            big_h.push(poly::constant::<QQ>(ctx, c.clone())?);
        }
        if big_h.len() <= 1 {
            continue;
        }
        #[cfg(feature = "profile")]
        let w = ctx.usage().0;
        let big_g = field.gcd(ctx, &f, &big_h)?;
        #[cfg(feature = "profile")]
        crate::core::profile::algebraic_phase("gcd", ctx.usage().0 - w);
        if big_g.len() <= 1 {
            continue;
        }
        #[cfg(feature = "profile")]
        let w = store.ctx.usage().0;
        let roots: Vec<ExactValue> = store
            .roots
            .roots(&mut store.ctx, &factor)?
            .into_iter()
            .filter(|r| domain == EvaluationDomain::Complex || matches!(r, RootOf::Real(_)))
            .map(normalize_value)
            .collect();
        let ctx = &mut store.ctx;
        #[cfg(feature = "profile")]
        crate::core::profile::algebraic_phase("roots", ctx.usage().0 - w);
        if big_g.len() == big_h.len() {
            #[cfg(feature = "profile")]
            crate::core::profile::algebraic_roots(roots.len(), 0);
            out.extend(roots);
            continue;
        }
        #[cfg(feature = "profile")]
        crate::core::profile::algebraic_roots(roots.len(), roots.len());
        #[cfg(feature = "profile")]
        let w = ctx.usage().0;
        let (quotient, rest) = field.divide(ctx, &big_h, &big_g)?;
        demand(rest.is_empty(), Code::VerificationFailed, "gcd divides the factor")?;
        let (q_key, g_key) = (next_key, next_key + 1);
        next_key += 2;
        for theta in roots {
            let mut w: u64 = 16;
            loop {
                ctx.tick(1)?;
                let s = BigInt::ONE.shl(w + 16);
                let cs = coefficients_at(ctx, q_key, &quotient, w)?;
                let width = rational(ctx, BigInt::ONE, BigInt::ONE.shl(w))?;
                let x = fixed_disk(&disk_of_value(ctx, &theta, &width)?, &s);
                if excludes_zero(&horner(ctx, &cs, &x, &s)?) {
                    out.push(theta);
                    break;
                }
                let cs = coefficients_at(ctx, g_key, &big_g, w)?;
                let width = rational(ctx, BigInt::ONE, BigInt::ONE.shl(w))?;
                let x = fixed_disk(&disk_of_value(ctx, &theta, &width)?, &s);
                if excludes_zero(&horner(ctx, &cs, &x, &s)?) {
                    break;
                }
                w *= 2;
            }
        }
        #[cfg(feature = "profile")]
        crate::core::profile::algebraic_phase("assign", ctx.usage().0 - w);
    }
    Ok(Some(out))
}
