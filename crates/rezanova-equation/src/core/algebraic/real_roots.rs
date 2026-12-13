// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Real root isolation (port of `algebraic/real-roots.ts`): Vincent–Collins–Akritas isolation, exact evaluation at
//! rational points, and Descartes bounds on an interval. W2e step 5 (`docs/architecture/equation/w2-spec.md` decisions
//! 100 and 101) starts the subdivision from the smaller of Cauchy's and Fujiwara's root bounds. It checks each
//! subdivision's certificate independently (`certificate.rs`), in place of TypeScript's Sturm count.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::ZZ;
use crate::core::algebra::integer::{iabs, iadd, idivmod, imul, ipow};
use crate::core::algebra::polynomial::{self as poly};
use crate::core::algebra::polynomial_division::{primitive_part, pseudo_divide};
use crate::core::algebra::rational::{Rational, r_add, r_multiply, r_subtract, rational};
use crate::core::algebraic::certificate::{Certificate, Leaf, check_certificate};
use crate::core::execution::{Code, Ctx, Res, demand, measured};

/// An isolating interval `(lo, hi)`, or a point when `lo = hi`.
pub type Interval = (Rational, Rational);

fn trim_low(c: &[BigInt]) -> Vec<BigInt> {
    let mut i = 0;
    while i + 1 < c.len() && c[i].is_zero() {
        i += 1;
    }
    c[i..].to_vec()
}

fn variations(ctx: &mut Ctx, c: &[BigInt]) -> Res<usize> {
    let (mut count, mut last) = (0, 0);
    for v in c {
        ctx.tick(1)?;
        if v.is_zero() {
            continue;
        }
        let s = v.signum();
        if last != 0 && s != last {
            count += 1;
        }
        last = s;
    }
    Ok(count)
}

/// `P(x + 1)` by repeated synthetic division.
pub fn taylor_shift1(ctx: &mut Ctx, c: &[BigInt]) -> Res<Vec<BigInt>> {
    let mut a = c.to_vec();
    let n = a.len();
    ctx.allocate(n as u64)?;
    for i in 0..n.saturating_sub(1) {
        for j in (i..=n - 2).rev() {
            a[j] = iadd(ctx, &a[j], &a[j + 1])?;
        }
    }
    Ok(a)
}

pub(crate) fn descartes01(ctx: &mut Ctx, c: &[BigInt]) -> Res<usize> {
    let mut rev = c.to_vec();
    rev.reverse();
    let shifted = taylor_shift1(ctx, &rev)?;
    variations(ctx, &trim_low(&shifted))
}

fn halve(ctx: &mut Ctx, c: &[BigInt]) -> Res<Vec<BigInt>> {
    let n = c.len() - 1;
    let mut out = Vec::with_capacity(c.len());
    for (i, v) in c.iter().enumerate() {
        out.push(imul(ctx, v, &BigInt::ONE.shl((n - i) as u64))?);
    }
    Ok(out)
}

/// `1 + ⌈max |aᵢ| / |aₙ|⌉`: every real root lies strictly inside `(−B, B)`.
pub fn cauchy_bound(ctx: &mut Ctx, c: &[BigInt]) -> Res<BigInt> {
    let lead = iabs(&c[c.len() - 1]);
    let m = c[..c.len() - 1].iter().map(BigInt::abs).max().unwrap_or(BigInt::ZERO);
    let (q, r) = idivmod(ctx, &m, &lead)?;
    Ok(&(&BigInt::ONE + &q) + &if r.is_zero() { BigInt::ZERO } else { BigInt::ONE })
}

/// W2e step 5 (decision 100): Fujiwara's bound, rounded up to a power of two. Every complex root z of aₙxⁿ + … + a₀
/// has |z| ≤ 2·max(|aₙ₋₁/aₙ|, …, |a₁/aₙ|^(1/(n−1)), |a₀/(2aₙ)|^(1/n)). With |a| < 2^bits(a) and |aₙ| ≥ 2^(bits(aₙ)−1),
/// each term is below 2^tᵢ, tᵢ = ⌈(bits(aₙ₋ᵢ) − bits(aₙ) + 1 − [i = n])/i⌉. So every root lies strictly inside
/// (−2^(k+1), 2^(k+1)) for k = maxᵢ tᵢ. The exponent is kept at 0 or more.
pub fn fujiwara_bound(ctx: &mut Ctx, c: &[BigInt]) -> Res<BigInt> {
    let n = c.len() - 1;
    let lead = c[n].bit_len() as i64;
    let mut k = i64::MIN;
    for i in 1..=n {
        ctx.tick(1)?;
        if c[n - i].is_zero() {
            continue;
        }
        let top = c[n - i].bit_len() as i64 - lead + 1 - i64::from(i == n);
        k = k.max((top + i as i64 - 1).div_euclid(i as i64));
    }
    Ok(BigInt::ONE.shl(k.saturating_add(1).max(0) as u64))
}

/// W2e step 5 (decision 100): the smaller of Cauchy's bound and Fujiwara's. Both are proven: every complex root has a
/// smaller modulus.
pub fn root_bound(ctx: &mut Ctx, c: &[BigInt]) -> Res<BigInt> {
    let cauchy = cauchy_bound(ctx, c)?;
    let fujiwara = fujiwara_bound(ctx, c)?;
    Ok(if cauchy <= fujiwara { cauchy } else { fujiwara })
}

/// A root found in (0, 1): `(a, k, false)` for the isolating interval (a/2ᵏ, (a + 1)/2ᵏ), `(a, k, true)` for the exact
/// root a/2ᵏ.
pub(crate) type Found = (BigInt, u64, bool);

/// The isolating intervals (a/2ᵏ, (a + 1)/2ᵏ) of `p`'s roots in (0, 1), or the exact roots a/2ᵏ, in the order found,
/// and the subdivision's certificate (decision 101): every final interval with its count, and the exact roots.
pub(crate) fn isolate01(ctx: &mut Ctx, p: Vec<BigInt>) -> Res<(Vec<Found>, Certificate)> {
    let mut out = Vec::new();
    let mut certificate = Certificate::default();
    let mut stack = vec![(p, BigInt::ZERO, 0u64)];
    while let Some((c, a, k)) = stack.pop() {
        ctx.tick(1)?;
        let v = descartes01(ctx, &c)?;
        if v <= 1 {
            if v == 1 {
                out.push((a.clone(), k, false));
            }
            certificate.leaves.push(Leaf { a, k, count: v });
            continue;
        }
        let left = halve(ctx, &c)?;
        let mut sum = BigInt::ZERO;
        for x in &left {
            sum = iadd(ctx, &sum, x)?;
        }
        let a2 = a.shl(1);
        let a21 = &a2 + &BigInt::ONE;
        if sum.is_zero() {
            out.push((a21.clone(), k + 1, true));
            certificate.exact.push((a21.clone(), k + 1));
        }
        let shifted = taylor_shift1(ctx, &left)?;
        stack.push((shifted, a21, k + 1));
        stack.push((left, a2, k + 1));
    }
    Ok((out, certificate))
}

pub(crate) fn scale_x(ctx: &mut Ctx, c: &[BigInt], b: &BigInt) -> Res<Vec<BigInt>> {
    let mut power = BigInt::ONE;
    let mut out = Vec::with_capacity(c.len());
    for v in c {
        out.push(imul(ctx, v, &power)?);
        power = imul(ctx, &power, b)?;
    }
    Ok(out)
}

/// Exact comparison of rationals.
pub fn compare_rational(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Ordering> {
    let x = imul(ctx, &a.num, &b.den)?;
    let y = imul(ctx, &b.num, &a.den)?;
    Ok(x.cmp(&y))
}

/// Disjoint isolating intervals for the real roots of a square-free `f ∈ ℤ[x]`, ascending, each subdivision's
/// certificate checked (decision 101).
pub fn isolate_real_roots(ctx: &mut Ctx, f: &[BigInt]) -> Res<Vec<Interval>> {
    demand(!f.is_empty(), Code::InvalidInput, "real isolation of zero")?;
    let mut c = f.to_vec();
    let mut intervals: Vec<Interval> = Vec::new();
    let mut proven = 0;
    if c.len() > 1 && c[0].is_zero() {
        let z = rational(ctx, BigInt::ZERO, BigInt::ONE)?;
        intervals.push((z.clone(), z));
        proven += 1;
        c = trim_low(&c);
        demand(
            !c[0].is_zero(),
            Code::InvalidInput,
            "real isolation needs a square-free polynomial",
        )?;
    }
    if c.len() > 1 {
        let b = root_bound(ctx, &c)?;
        for positive in [true, false] {
            let oriented: Vec<BigInt> = if positive {
                c.clone()
            } else {
                c.iter()
                    .enumerate()
                    .map(|(i, v)| if i % 2 == 1 { -v } else { v.clone() })
                    .collect()
            };
            let scaled = scale_x(ctx, &oriented, &b)?;
            let (found, certificate) = isolate01(ctx, scaled.clone())?;
            proven += measured!("iso_check", ctx, check_certificate(ctx, &scaled, &certificate))?;
            for (a, k, exact) in found {
                let den = BigInt::ONE.shl(k);
                let ab = imul(ctx, &a, &b)?;
                let lo = rational(ctx, ab, den.clone())?;
                let hi = if exact {
                    lo.clone()
                } else {
                    let a1b = imul(ctx, &(&a + &BigInt::ONE), &b)?;
                    rational(ctx, a1b, den)?
                };
                intervals.push(if positive {
                    (lo, hi)
                } else {
                    (
                        Rational {
                            num: -&hi.num,
                            den: hi.den.clone(),
                        },
                        Rational {
                            num: -&lo.num,
                            den: lo.den.clone(),
                        },
                    )
                });
            }
        }
    }
    // Stable, as JavaScript's sort; each comparison is two charged cross products, as in TypeScript.
    let mut keyed = intervals;
    for i in 1..keyed.len() {
        let mut j = i;
        while j > 0 && compare_rational(ctx, &keyed[j - 1].0, &keyed[j].0)? == Ordering::Greater {
            keyed.swap(j - 1, j);
            j -= 1;
        }
    }
    demand(
        keyed.len() == proven,
        Code::VerificationFailed,
        "the real roots differ from the count the certificate proves",
    )?;
    Ok(keyed)
}

/// The number of distinct real roots by a Sturm sequence of primitive pseudo-remainders. Since W2e step 5 it no
/// longer checks every isolation (decision 101); tests use it as an independent count.
pub fn sturm_real_root_count(ctx: &mut Ctx, f: &[BigInt]) -> Res<usize> {
    let mut seq: Vec<Vec<BigInt>> = vec![f.to_vec(), poly::derivative::<ZZ>(ctx, f)?];
    while !seq[seq.len() - 1].is_empty() {
        let (a, b) = (seq[seq.len() - 2].clone(), seq[seq.len() - 1].clone());
        let (_, remainder, multiplier) = pseudo_divide::<ZZ>(ctx, &a, &b)?;
        if remainder.is_empty() {
            break;
        }
        let signed = if multiplier.is_negative() {
            remainder
        } else {
            poly::neg::<ZZ>(ctx, &remainder)?
        };
        let pp = primitive_part(ctx, &signed)?;
        let same = poly::leading(&signed)?.is_negative() == poly::leading(&pp)?.is_negative();
        seq.push(if same { pp } else { poly::neg::<ZZ>(ctx, &pp)? });
    }
    let signs_at = |at_plus: bool| -> Vec<i32> {
        seq.iter()
            .filter(|p| !p.is_empty())
            .map(|p| {
                let d = p.len() - 1;
                let s = if p[d].is_negative() { -1 } else { 1 };
                if at_plus || d % 2 == 0 { s } else { -s }
            })
            .collect()
    };
    let changes = |s: &[i32]| s.windows(2).filter(|w| w[0] != w[1]).count();
    Ok(changes(&signs_at(false)) - changes(&signs_at(true)))
}

/// The exact value of `f` at a rational point (Horner with a common denominator: `Σ cᵢ·nⁱ·d^(n−i) / dⁿ`).
pub fn evaluate_at(ctx: &mut Ctx, f: &[BigInt], x: &Rational) -> Res<Rational> {
    if f.is_empty() {
        return rational(ctx, BigInt::ZERO, BigInt::ONE);
    }
    let n = f.len() - 1;
    let mut acc = BigInt::ZERO;
    for i in (0..=n).rev() {
        let a = imul(ctx, &acc, &x.num)?;
        let dp = ipow(ctx, &x.den, (n - i) as u64)?;
        let c = imul(ctx, &f[i], &dp)?;
        acc = iadd(ctx, &a, &c)?;
    }
    let den = ipow(ctx, &x.den, n as u64)?;
    rational(ctx, acc, den)
}

/// A Descartes upper bound for the number of roots of `f` in the open interval `(lo, hi)`.
pub fn roots_in_interval_bound(ctx: &mut Ctx, f: &[BigInt], lo: &Rational, hi: &Rational) -> Res<usize> {
    // g(t) = f(lo + (hi − lo)·t) with cleared denominators, then Descartes on (0, 1).
    let width = r_subtract(ctx, hi, lo)?;
    let mut g = vec![rational(ctx, BigInt::ZERO, BigInt::ONE)?];
    for c in f.iter().rev() {
        let mut next = Vec::with_capacity(g.len() + 1);
        for _ in 0..=g.len() {
            next.push(rational(ctx, BigInt::ZERO, BigInt::ONE)?);
        }
        for (j, v) in g.iter().enumerate() {
            let a = r_multiply(ctx, v, lo)?;
            next[j] = r_add(ctx, &next[j], &a)?;
            let b = r_multiply(ctx, v, &width)?;
            next[j + 1] = r_add(ctx, &next[j + 1], &b)?;
        }
        let cr = rational(ctx, c.clone(), BigInt::ONE)?;
        next[0] = r_add(ctx, &next[0], &cr)?;
        g = next;
    }
    let mut lcm = BigInt::ONE;
    for v in &g {
        let p = imul(ctx, &lcm, &v.den)?;
        lcm = p.div_rem_trunc(&lcm.gcd(&v.den)).0;
    }
    let mut ints = Vec::with_capacity(g.len());
    for v in &g {
        let k = lcm.div_rem_trunc(&v.den).0;
        ints.push(imul(ctx, &v.num, &k)?);
    }
    while ints.len() > 1 && ints[ints.len() - 1].is_zero() {
        ints.pop();
    }
    descartes01(ctx, &ints)
}
