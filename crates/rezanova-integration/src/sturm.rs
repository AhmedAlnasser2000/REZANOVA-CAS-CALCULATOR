// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L2 (G4): exact real-root counting by Sturm sequences, over any real field (Q or Q(√d)).
//!
//! The sequence is p, p′, then each negated remainder; the number of distinct real roots is the number of sign
//! changes at −∞ minus the number at +∞, read from the leading coefficients and degrees. A count of zero proves
//! that a polynomial never vanishes on the real line: the always-true conditions and positive log arguments of the
//! readable form.

use alloc::vec::Vec;

use crate::execution::{Ctx, Res};
use crate::field::Ring;
use crate::poly::{Poly, PolyRing, divide};
use crate::quadratic::RealField;

fn changes(signs: &[i8]) -> usize {
    let nonzero: Vec<i8> = signs.iter().copied().filter(|&s| s != 0).collect();
    nonzero.windows(2).filter(|w| w[0] != w[1]).count()
}

/// The number of distinct real roots of a nonzero `p`.
pub fn real_root_count<F: RealField>(ctx: &mut Ctx, r: &PolyRing<F>, p: &Poly<F::E>) -> Res<usize> {
    if p.degree() < 1 {
        return Ok(0);
    }
    let chain = chain(ctx, r, p)?;
    let (mut plus, mut minus) = (Vec::with_capacity(chain.len()), Vec::with_capacity(chain.len()));
    for q in &chain {
        let s = r.base.sign(ctx, &r.leading(q)?)?;
        plus.push(s);
        minus.push(if q.degree() % 2 == 0 { s } else { -s });
    }
    Ok(changes(&minus) - changes(&plus))
}

/// Whether `p` is positive on the whole real line: no real root and a positive leading coefficient.
pub fn positive<F: RealField>(ctx: &mut Ctx, r: &PolyRing<F>, p: &Poly<F::E>) -> Res<bool> {
    if p.is_zero() {
        return Ok(false);
    }
    Ok(real_root_count(ctx, r, p)? == 0 && r.base.sign(ctx, &r.leading(p)?)? > 0)
}

/// The Sturm chain of a nonconstant `p`: p, p′, then each negated remainder.
fn chain<F: RealField>(ctx: &mut Ctx, r: &PolyRing<F>, p: &Poly<F::E>) -> Res<Vec<Poly<F::E>>> {
    let mut chain = Vec::from([p.clone(), r.derivative(ctx, p)?]);
    loop {
        ctx.tick(1)?;
        let n = chain.len();
        let rem = divide(ctx, r, &chain[n - 2], &chain[n - 1])?.remainder;
        if rem.is_zero() {
            return Ok(chain);
        }
        chain.push(r.neg(ctx, &rem)?);
    }
}

/// Whether `p` is positive for every t > 0 (PORT2 G4: t = e^g never vanishes and is positive). Powers of t are
/// stripped; then p has no root in (0, ∞) (Sturm's count of sign changes at 0 minus at +∞, valid since p(0) ≠ 0)
/// and a positive leading coefficient.
pub fn positive_on_half_line<F: RealField>(ctx: &mut Ctx, r: &PolyRing<F>, p: &Poly<F::E>) -> Res<bool> {
    if p.is_zero() {
        return Ok(false);
    }
    let low = p.coefficients().iter().take_while(|c| r.base.is_zero(c)).count();
    let p = r.make(ctx, p.coefficients()[low..].to_vec())?;
    let lead = r.base.sign(ctx, &r.leading(&p)?)?;
    if p.degree() < 1 {
        return Ok(lead > 0);
    }
    let chain = chain(ctx, r, &p)?;
    let (mut zero, mut plus) = (Vec::with_capacity(chain.len()), Vec::with_capacity(chain.len()));
    for q in &chain {
        let c0 = q.coefficient(0).cloned().unwrap_or_else(|| r.base.zero());
        zero.push(r.base.sign(ctx, &c0)?);
        plus.push(r.base.sign(ctx, &r.leading(q)?)?);
    }
    Ok(changes(&zero) == changes(&plus) && lead > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::execution::Limits;
    use crate::field::RationalField;
    use crate::quadratic::{Quad, QuadraticField};
    use crate::rational::Rational;
    use rezanova_bigint::BigInt;

    #[test]
    fn counts_real_roots_over_q_and_q_sqrt2() {
        let mut c = Ctx::new(Limits {
            work: 1 << 40,
            allocation: 1 << 40,
        });
        let c = &mut c;
        let r = PolyRing::new(RationalField, "x").unwrap();
        let p = |c: &mut Ctx, v: &[i64]| {
            r.make(c, v.iter().map(|&n| Rational::integer(BigInt::from(n))).collect())
                .unwrap()
        };
        for (v, n) in [
            (&[1, 0, 1][..], 0),
            (&[-1, 0, 1][..], 2),
            (&[-1, -1, 0, 0, 0, 1][..], 1),
            (&[1, 0, 0, 0, 1][..], 0),
            (&[0, -1, 0, 1][..], 3),
            (&[1, -2, 1][..], 1),
            (&[5][..], 0),
        ] {
            let q = p(c, v);
            assert_eq!(real_root_count(c, &r, &q).unwrap(), n, "{v:?}");
        }
        let one = p(c, &[1, 0, 1]);
        assert!(positive(c, &r, &one).unwrap());
        let neg = p(c, &[-1, 0, -1]);
        assert!(!positive(c, &r, &neg).unwrap());
        // Over Q(√2): x² − √2x + 1 has no real roots; x² − 2√2x + 1 has two.
        let k = QuadraticField::new(&BigInt::from(2)).unwrap();
        let rk = PolyRing::new(k.clone(), "x").unwrap();
        let qd = |a: i64, b: i64| Quad {
            a: Rational::integer(BigInt::from(a)),
            b: Rational::integer(BigInt::from(b)),
        };
        let f = rk.make(c, Vec::from([qd(1, 0), qd(0, -1), qd(1, 0)])).unwrap();
        assert_eq!(real_root_count(c, &rk, &f).unwrap(), 0);
        let g = rk.make(c, Vec::from([qd(1, 0), qd(0, -2), qd(1, 0)])).unwrap();
        assert_eq!(real_root_count(c, &rk, &g).unwrap(), 2);
        // On t > 0: t + 2 and t² − t + 1 are positive; t − 1, t² − 3t + 2 and −t are not; t²·(t + 1) is.
        for (v, yes) in [
            (&[2, 1][..], true),
            (&[1, -1, 1][..], true),
            (&[-1, 1][..], false),
            (&[2, -3, 1][..], false),
            (&[0, -1][..], false),
            (&[0, 0, 1, 1][..], true),
            (&[3][..], true),
        ] {
            let q = p(c, v);
            assert_eq!(positive_on_half_line(c, &r, &q).unwrap(), yes, "{v:?}");
        }
    }
}
