//! Real root isolation and real algebraic numbers (ports of the parts of `algebraic/real-roots.ts` and
//! `algebraic/root-of.ts` that CAD sign evaluation uses): Vincent–Collins–Akritas isolation checked against an
//! independent Sturm count, real roots through the complete factorization, exact comparison, bisection, and
//! refinement with the per-context cache TypeScript keeps.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::division::{primitive_part, pseudo_divide};
use crate::execution::{Code, Ctx, Res, demand};
use crate::factor::factor_q;
use crate::integer::{iabs, iadd, idivmod, imul};
use crate::poly::{self, QQ, ZZ};
use crate::rational::{Rational, r_compare, r_subtract, rational};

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

fn descartes01(ctx: &mut Ctx, c: &[BigInt]) -> Res<usize> {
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

/// A real algebraic number: minimal polynomial (irreducible, primitive, positive leading coefficient) and an
/// isolating interval; a rational number has a linear polynomial and `lo = hi`.
#[derive(Clone, Debug)]
pub struct RealRoot {
    /// Identity for the refinement cache.
    pub id: u64,
    /// Minimal polynomial, ascending.
    pub poly: Vec<BigInt>,
    /// Interval start.
    pub lo: Rational,
    /// Interval end.
    pub hi: Rational,
}

impl RealRoot {
    /// Whether the number is rational.
    pub fn is_rational(&self) -> bool {
        self.poly.len() == 2
    }
}

fn make_real(ctx: &mut Ctx, poly: Vec<BigInt>, lo: Rational, hi: Rational) -> Res<RealRoot> {
    let id = ctx.root_id();
    if poly.len() == 2 {
        let v = rational(ctx, -&poly[0], poly[1].clone())?;
        return Ok(RealRoot {
            id,
            poly,
            lo: v.clone(),
            hi: v,
        });
    }
    Ok(RealRoot { id, poly, lo, hi })
}

/// All distinct real roots of a nonzero integer polynomial, ascending (multiplicities dropped).
pub fn real_roots(ctx: &mut Ctx, p: &[BigInt]) -> Res<Vec<RealRoot>> {
    let mut q = Vec::with_capacity(p.len());
    for c in p {
        q.push(rational(ctx, c.clone(), BigInt::ONE)?);
    }
    let q = poly::make::<QQ>(ctx, q)?;
    demand(!q.is_empty(), Code::InvalidInput, "real roots of the zero polynomial")?;
    let mut out = Vec::new();
    if poly::degree(&q) == 0 {
        return Ok(out);
    }
    for (factor, _) in factor_q(ctx, &q)?.factors {
        for (lo, hi) in isolate_real_roots(ctx, &factor)? {
            out.push(make_real(ctx, factor.clone(), lo, hi)?);
        }
    }
    // Stable insertion sort by exact comparison (refinement can fail, so no comparator closure).
    for i in 1..out.len() {
        let mut j = i;
        while j > 0 && compare_real(ctx, &out[j - 1], &out[j])? == Ordering::Greater {
            out.swap(j - 1, j);
            j -= 1;
        }
    }
    Ok(out)
}

/// Sign of `f(p/q)`, `q > 0`, by homogeneous integer Horner.
pub fn sign_scaled(ctx: &mut Ctx, f: &[BigInt], p: &BigInt, q: &BigInt) -> Res<i32> {
    let mut acc = f[f.len() - 1].clone();
    let mut q_power = BigInt::ONE;
    for i in (0..f.len() - 1).rev() {
        q_power = imul(ctx, &q_power, q)?;
        let x = imul(ctx, &acc, p)?;
        let y = imul(ctx, &f[i], &q_power)?;
        acc = &x + &y;
    }
    Ok(acc.signum())
}

fn sign_at(ctx: &mut Ctx, f: &[BigInt], x: &Rational) -> Res<i32> {
    sign_scaled(ctx, f, &x.num, &x.den)
}

/// Halves the isolating interval, keeping the sign change.
pub fn bisect_real(ctx: &mut Ctx, r: &RealRoot) -> Res<RealRoot> {
    if r.is_rational() {
        return Ok(r.clone());
    }
    let n = &(&r.lo.num * &r.hi.den) + &(&r.hi.num * &r.lo.den);
    let d = (&r.lo.den * &r.hi.den).shl(1);
    let mid = rational(ctx, n, d)?;
    let s_mid = sign_at(ctx, &r.poly, &mid)?;
    let s_lo = sign_at(ctx, &r.poly, &r.lo)?;
    demand(
        s_mid != 0 && s_lo != 0,
        Code::VerificationFailed,
        "irreducible polynomial vanished at a rational point",
    )?;
    let mut out = r.clone();
    out.id = ctx.root_id();
    if s_mid == s_lo {
        out.lo = mid;
    } else {
        out.hi = mid;
    }
    Ok(out)
}

/// Refines until the interval width is at most `width`, reusing the narrowest refinement already reached for
/// the same number in this context.
pub fn refine_real(ctx: &mut Ctx, r: &RealRoot, width: &Rational) -> Res<RealRoot> {
    demand(
        width.num.is_positive(),
        Code::InvalidInput,
        "refinement width must be positive",
    )?;
    let start = match ctx.refined.get(&r.id) {
        Some((lo, hi)) => RealRoot {
            id: r.id,
            poly: r.poly.clone(),
            lo: lo.clone(),
            hi: hi.clone(),
        },
        None => r.clone(),
    };
    if start.is_rational() {
        return Ok(start);
    }
    let w = r_subtract(ctx, &start.hi, &start.lo)?;
    if r_compare(ctx, &w, width)? != Ordering::Greater {
        return Ok(start);
    }
    let b = imul(ctx, &start.lo.den, &start.hi.den)?;
    let mut lo = imul(ctx, &start.lo.num, &start.hi.den)?;
    let mut hi = imul(ctx, &start.hi.num, &start.lo.den)?;
    let mut scale = b;
    let s_lo = sign_scaled(ctx, &start.poly, &lo, &scale)?;
    demand(
        s_lo != 0,
        Code::VerificationFailed,
        "irreducible polynomial vanished at a rational point",
    )?;
    loop {
        let gap = imul(ctx, &(&hi - &lo), &width.den)?;
        let limit = imul(ctx, &width.num, &scale)?;
        if gap <= limit {
            break;
        }
        ctx.tick(1)?;
        let mid = &lo + &hi;
        lo = lo.shl(1);
        hi = hi.shl(1);
        scale = scale.shl(1);
        let s = sign_scaled(ctx, &start.poly, &mid, &scale)?;
        demand(
            s != 0,
            Code::VerificationFailed,
            "irreducible polynomial vanished at a rational point",
        )?;
        if s == s_lo {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let out_lo = rational(ctx, lo, scale.clone())?;
    let out_hi = rational(ctx, hi, scale)?;
    ctx.refined.insert(r.id, (out_lo.clone(), out_hi.clone()));
    Ok(RealRoot {
        id: r.id,
        poly: r.poly.clone(),
        lo: out_lo,
        hi: out_hi,
    })
}

/// Exact ordering of two real algebraic numbers.
pub fn compare_real(ctx: &mut Ctx, a: &RealRoot, b: &RealRoot) -> Res<Ordering> {
    let (mut x, mut y) = (a.clone(), b.clone());
    loop {
        ctx.tick(1)?;
        if compare_rational(ctx, &x.hi, &y.lo)? == Ordering::Less {
            return Ok(Ordering::Less);
        }
        if compare_rational(ctx, &y.hi, &x.lo)? == Ordering::Less {
            return Ok(Ordering::Greater);
        }
        if x.is_rational() && y.is_rational() {
            return Ok(Ordering::Equal);
        }
        if x.poly == y.poly {
            let lo = if compare_rational(ctx, &x.lo, &y.lo)? == Ordering::Greater {
                x.lo.clone()
            } else {
                y.lo.clone()
            };
            let hi = if compare_rational(ctx, &x.hi, &y.hi)? == Ordering::Less {
                x.hi.clone()
            } else {
                y.hi.clone()
            };
            if compare_rational(ctx, &lo, &hi)? == Ordering::Less
                && sign_at(ctx, &x.poly, &lo)? * sign_at(ctx, &x.poly, &hi)? < 0
            {
                return Ok(Ordering::Equal);
            }
        }
        x = bisect_real(ctx, &x)?;
        y = bisect_real(ctx, &y)?;
    }
}
