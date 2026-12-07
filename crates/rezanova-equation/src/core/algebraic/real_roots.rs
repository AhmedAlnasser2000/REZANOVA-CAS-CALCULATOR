//! Real root isolation (port of `algebraic/real-roots.ts`): Vincent–Collins–Akritas isolation checked against an
//! independent Sturm count, exact evaluation at rational points, and Descartes bounds on an interval.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::ZZ;
use crate::core::algebra::integer::{iabs, iadd, idivmod, imul, ipow};
use crate::core::algebra::polynomial::{self as poly};
use crate::core::algebra::polynomial_division::{primitive_part, pseudo_divide};
use crate::core::algebra::rational::{Rational, r_add, r_multiply, r_subtract, rational};
use crate::core::execution::{Code, Ctx, Res, demand};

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

fn isolate01(ctx: &mut Ctx, p: Vec<BigInt>) -> Res<Vec<(BigInt, u64, bool)>> {
    let mut out = Vec::new();
    let mut stack = vec![(p, BigInt::ZERO, 0u64)];
    while let Some((c, a, k)) = stack.pop() {
        ctx.tick(1)?;
        let v = descartes01(ctx, &c)?;
        if v == 0 {
            continue;
        }
        if v == 1 {
            out.push((a, k, false));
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
        }
        let shifted = taylor_shift1(ctx, &left)?;
        stack.push((shifted, a21, k + 1));
        stack.push((left, a2, k + 1));
    }
    Ok(out)
}

fn scale_x(ctx: &mut Ctx, c: &[BigInt], b: &BigInt) -> Res<Vec<BigInt>> {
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

/// Disjoint isolating intervals for the real roots of a square-free `f ∈ ℤ[x]`, ascending, checked against the
/// Sturm count.
pub fn isolate_real_roots(ctx: &mut Ctx, f: &[BigInt]) -> Res<Vec<Interval>> {
    demand(!f.is_empty(), Code::InvalidInput, "real isolation of zero")?;
    let mut c = f.to_vec();
    let mut intervals: Vec<Interval> = Vec::new();
    if c.len() > 1 && c[0].is_zero() {
        let z = rational(ctx, BigInt::ZERO, BigInt::ONE)?;
        intervals.push((z.clone(), z));
        c = trim_low(&c);
        demand(
            !c[0].is_zero(),
            Code::InvalidInput,
            "real isolation needs a square-free polynomial",
        )?;
    }
    if c.len() > 1 {
        let b = cauchy_bound(ctx, &c)?;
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
            for (a, k, exact) in isolate01(ctx, scaled)? {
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
    let count = sturm_real_root_count(ctx, f)?;
    demand(
        keyed.len() == count,
        Code::VerificationFailed,
        "real root count differs from the Sturm count",
    )?;
    Ok(keyed)
}

/// The number of distinct real roots by a Sturm sequence of primitive pseudo-remainders.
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
