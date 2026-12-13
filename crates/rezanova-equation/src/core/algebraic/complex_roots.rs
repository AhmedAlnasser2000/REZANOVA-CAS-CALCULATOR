// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Certified isolation of complex roots (port of `algebraic/complex-roots.ts`): first approximations by Aberth
//! iteration in double precision (Bini's start from the Newton polygon), then in fixed point, each root certified by
//! Smale's α-test and the disks proven pairwise disjoint. The double-precision guesses use the correctly rounded
//! functions of `core::float` (user decision 2026-12-07); every other step is exact.

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{bit_length, imul};
use crate::core::algebraic::complex::{
    Fixed, Gaussian, fx_abs_bound, fx_div, fx_evaluate, fx_mul, g_norm, g_sub, gaussian_taylor_shift,
};
use crate::core::execution::{Code, Ctx, Res, demand};
use crate::core::float::{bigint_of, cos, exp2, js_max, js_round, log2, number_of, sin};

/// A certified disk: centre `(re + im·i)/2^scale`, radius at most `2^radius_exponent` (`None`: the centre is an
/// exact root).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CertifiedDisk {
    /// The centre's numerators.
    pub center: Gaussian,
    /// The centre's binary scale.
    pub scale: i64,
    /// The radius exponent, or `None` for an exact root.
    pub radius_exponent: Option<i64>,
}

/// Aberth rounds per precision level and degree before precision doubles.
const ABERTH_ROUNDS_PER_PRECISION_PER_DEGREE: usize = 6;
const START_PRECISION: i64 = 64;
/// Newton steps tried on an uncertified root before the Aberth fallback.
const NEWTON_POLISH_STEPS: usize = 6;
const PI: f64 = std::f64::consts::PI;

fn shl_signed(v: &BigInt, k: i64) -> BigInt {
    if k >= 0 {
        v.shl(k as u64)
    } else {
        v.shr_floor((-k) as u64)
    }
}

/// Smale's α-test, exact: accept when α < 1/8.
pub fn certify_approximation(ctx: &mut Ctx, f: &[BigInt], center: &Gaussian, scale: i64) -> Res<Option<CertifiedDisk>> {
    let n = f.len() - 1;
    let big_f: Vec<Gaussian> = f
        .iter()
        .enumerate()
        .map(|(i, c)| Gaussian {
            re: c.shl((scale * (n - i) as i64) as u64),
            im: BigInt::ZERO,
        })
        .collect();
    let d = gaussian_taylor_shift(ctx, &big_f, center)?;
    let mut norms = Vec::with_capacity(d.len());
    for x in &d {
        norms.push(g_norm(ctx, x)?);
    }
    if norms[0].is_zero() {
        return Ok(Some(CertifiedDisk {
            center: center.clone(),
            scale,
            radius_exponent: None,
        }));
    }
    if norms[1].is_zero() {
        return Ok(None);
    }
    let l: Vec<i64> = norms.iter().map(|x| bit_length(x) as i64).collect();
    let a = l[0] - l[1] + 1;
    for k in 2..=n {
        ctx.tick(1)?;
        if norms[k].is_zero() {
            continue;
        }
        let k1 = (k - 1) as i64;
        if a * k1 + (l[k] - l[1] + 1) >= -6 * k1 {
            return Ok(None);
        }
    }
    // ⌈a/2⌉ for an integer a.
    let half_up = (a + 1).div_euclid(2);
    Ok(Some(CertifiedDisk {
        center: center.clone(),
        scale,
        radius_exponent: Some(1 + half_up - scale),
    }))
}

/// Whether two disks at the same scale are disjoint (exact).
pub fn disjoint(ctx: &mut Ctx, x: &CertifiedDisk, y: &CertifiedDisk) -> Res<bool> {
    demand(x.scale == y.scale, Code::InvalidInput, "disks at different scales")?;
    let diff = g_sub(ctx, &x.center, &y.center)?;
    let d = g_norm(ctx, &diff)?;
    if d.is_zero() {
        return Ok(false);
    }
    let exps: Vec<i64> = [x.radius_exponent, y.radius_exponent]
        .iter()
        .flatten()
        .map(|e| e + x.scale)
        .collect();
    if exps.is_empty() {
        return Ok(true);
    }
    let shift = 0.max(-exps.iter().copied().min().unwrap_or(0));
    let mut sum = BigInt::ZERO;
    for e in &exps {
        sum = &sum + &BigInt::ONE.shl((e + shift) as u64);
    }
    let left = imul(ctx, &d, &BigInt::ONE.shl((2 * shift) as u64))?;
    let right = imul(ctx, &sum, &sum)?;
    Ok(left > right)
}

/// Whether the disk certainly misses the real axis.
pub fn certainly_non_real(x: &CertifiedDisk) -> bool {
    let Some(r) = x.radius_exponent else {
        return !x.center.im.is_zero();
    };
    let e = r + x.scale;
    let shift = 0.max(-e);
    x.center.im.abs().shl(shift as u64) > BigInt::ONE.shl((e + shift) as u64)
}

fn initial_points(f: &[BigInt], precision: i64) -> Vec<Fixed> {
    let n = f.len() - 1;
    let ln = bit_length(&f[n]) as f64;
    let mut log2r = f64::NEG_INFINITY;
    for (i, c) in f.iter().enumerate().take(n) {
        if !c.is_zero() {
            log2r = js_max(log2r, (bit_length(c) as f64 - ln + 1.0) / (n - i) as f64);
        }
    }
    log2r = (if log2r.is_finite() { log2r } else { 0.0 }) + 1.0;
    let whole = log2r.floor();
    let frac = log2r - whole;
    let to_fixed = |v: f64| {
        let m = bigint_of(js_round(v * exp2(frac) * exp2(40.0)));
        shl_signed(&m, whole as i64 + precision - 40)
    };
    (0..n)
        .map(|k| {
            let theta = (2.0 * PI * k as f64) / n as f64 + 0.4;
            Fixed {
                re: to_fixed(cos(theta)),
                im: to_fixed(sin(theta)),
            }
        })
        .collect()
}

/// Aberth–Ehrlich rounds (Gauss–Seidel) at a fixed precision.
fn aberth(ctx: &mut Ctx, f: &[BigInt], z: &mut [Fixed], precision: u64) -> Res<bool> {
    let n = z.len();
    let one = Fixed {
        re: BigInt::ONE.shl(precision),
        im: BigInt::ZERO,
    };
    let target = BigInt::ONE.shl(precision / 4);
    for _ in 0..ABERTH_ROUNDS_PER_PRECISION_PER_DEGREE * n + 30 {
        let mut largest = BigInt::ZERO;
        for k in 0..n {
            let (value, derivative) = fx_evaluate(ctx, f, &z[k], precision)?;
            let Some(mut newton) = fx_div(ctx, &value, &derivative, precision)? else {
                z[k] = Fixed {
                    re: &z[k].re + &target,
                    im: &z[k].im + &target,
                };
                continue;
            };
            let mut sum = Fixed {
                re: BigInt::ZERO,
                im: BigInt::ZERO,
            };
            for j in 0..n {
                if j == k {
                    continue;
                }
                let d = Fixed {
                    re: &z[k].re - &z[j].re,
                    im: &z[k].im - &z[j].im,
                };
                if let Some(inv) = fx_div(ctx, &one, &d, precision)? {
                    sum = Fixed {
                        re: &sum.re + &inv.re,
                        im: &sum.im + &inv.im,
                    };
                }
            }
            let ns = fx_mul(ctx, &newton, &sum, precision)?;
            let denom = Fixed {
                re: &one.re - &ns.re,
                im: -&ns.im,
            };
            if let Some(w) = fx_div(ctx, &newton, &denom, precision)? {
                newton = w;
            }
            z[k] = Fixed {
                re: &z[k].re - &newton.re,
                im: &z[k].im - &newton.im,
            };
            let size = fx_abs_bound(&newton);
            if size > largest {
                largest = size;
            }
        }
        if largest < target {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `log2 |v|` for a nonzero integer, to double precision.
fn log2_abs(v: &BigInt) -> f64 {
    let a = v.abs();
    let drop = 0.max(bit_length(&a) as i64 - 60) as u64;
    log2(number_of(&a.shr_floor(drop))) + drop as f64
}

/// Bini's initial points: circles with radii from the upper convex hull (Newton polygon) of `(i, log2 |aᵢ|)`.
fn newton_polygon_start(f: &[BigInt]) -> Vec<(f64, f64)> {
    let n = f.len() - 1;
    let pts: Vec<(f64, f64)> = f
        .iter()
        .enumerate()
        .filter(|(_, c)| !c.is_zero())
        .map(|(i, c)| (i as f64, log2_abs(c)))
        .filter(|(_, y)| y.is_finite())
        .collect();
    let mut hull: Vec<(f64, f64)> = Vec::new();
    for p in pts {
        while hull.len() >= 2 {
            let (x1, y1) = hull[hull.len() - 2];
            let (x2, y2) = hull[hull.len() - 1];
            if (x2 - x1) * (p.1 - y1) - (y2 - y1) * (p.0 - x1) >= 0.0 {
                hull.pop();
            } else {
                break;
            }
        }
        hull.push(p);
    }
    let mut z: Vec<(f64, f64)> = Vec::new();
    if hull[0].0 > 0.0 {
        for _ in 0..hull[0].0 as usize {
            z.push((0.0, 0.0));
        }
    }
    for e in 0..hull.len().saturating_sub(1) {
        let (i, yi) = hull[e];
        let (j, yj) = hull[e + 1];
        let m = j - i;
        let log2r = (yi - yj) / m;
        for k in 0..m as usize {
            let theta = (2.0 * PI * k as f64) / m + (2.0 * PI * e as f64) / n as f64 + 0.4;
            z.push((exp2(log2r) * cos(theta), exp2(log2r) * sin(theta)));
        }
    }
    if z.len() == n {
        z.into_iter()
            .map(|(a, b)| if a == 0.0 && b == 0.0 { (1e-3, 1e-3) } else { (a, b) })
            .collect()
    } else {
        Vec::new()
    }
}

/// Horner for `p` and `p′` in double precision, as TypeScript's destructuring evaluates it.
fn horner(coeffs: &[f64], zr: f64, zi: f64) -> (f64, f64, f64, f64) {
    let (mut vr, mut vi, mut dr, mut di) = (0.0, 0.0, 0.0, 0.0);
    for i in (0..coeffs.len()).rev() {
        let (ndr, ndi) = (dr * zr - di * zi + vr, dr * zi + di * zr + vi);
        dr = ndr;
        di = ndi;
        let (nvr, nvi) = (vr * zr - vi * zi + coeffs[i], vr * zi + vi * zr);
        vr = nvr;
        vi = nvi;
    }
    (vr, vi, dr, di)
}

/// First approximations by Aberth iteration in double precision (heuristic; certification decides). `None` on
/// non-finite values.
fn aberth_double(f: &[BigInt], precision: i64) -> Option<Vec<Fixed>> {
    let n = f.len() - 1;
    let mut top = f64::NEG_INFINITY;
    for c in f {
        top = js_max(top, if c.is_zero() { 0.0 } else { bit_length(c) as f64 });
    }
    let drop = 0.max(top as i64 - 900) as u64;
    let c: Vec<f64> = f.iter().map(|v| number_of(&v.shr_floor(drop))).collect();
    if c.iter().any(|v| !v.is_finite()) || c[n] == 0.0 {
        return None;
    }
    let mut z = newton_polygon_start(f);
    if z.len() != n {
        return None;
    }
    let reversed: Vec<f64> = c.iter().rev().copied().collect();
    let nf = n as f64;
    let newton = |zr: f64, zi: f64| -> Option<(f64, f64)> {
        if zr * zr + zi * zi <= 1.0 {
            let (vr, vi, dr, di) = horner(&c, zr, zi);
            let dd = dr * dr + di * di;
            return if dd > 0.0 && dd.is_finite() {
                Some(((vr * dr + vi * di) / dd, (vi * dr - vr * di) / dd))
            } else {
                None
            };
        }
        let zz = zr * zr + zi * zi;
        let (wr, wi) = (zr / zz, -zi / zz);
        let (qr, qi, qdr, qdi) = horner(&reversed, wr, wi);
        let (denr, deni) = (nf * qr - (wr * qdr - wi * qdi), nf * qi - (wr * qdi + wi * qdr));
        let (numr, numi) = (zr * qr - zi * qi, zr * qi + zi * qr);
        let dd = denr * denr + deni * deni;
        if dd > 0.0 && dd.is_finite() {
            Some(((numr * denr + numi * deni) / dd, (numi * denr - numr * deni) / dd))
        } else {
            None
        }
    };
    for _ in 0..50 * n + 200 {
        let mut largest = 0.0f64;
        for k in 0..n {
            let (zr, zi) = z[k];
            let (nr, ni) = newton(zr, zi)?;
            let (mut sr, mut si) = (0.0f64, 0.0f64);
            for (j, zj) in z.iter().enumerate() {
                if j == k {
                    continue;
                }
                let (ar, ai) = (zr - zj.0, zi - zj.1);
                let aa = ar * ar + ai * ai;
                if aa > 0.0 {
                    sr += ar / aa;
                    si -= ai / aa;
                }
            }
            let (pr, pi) = (1.0 - (nr * sr - ni * si), -(nr * si + ni * sr));
            let pp = pr * pr + pi * pi;
            let (wr, wi) = if pp > 0.0 {
                ((nr * pr + ni * pi) / pp, (ni * pr - nr * pi) / pp)
            } else {
                (nr, ni)
            };
            z[k] = (zr - wr, zi - wi);
            let size = wr.abs() + wi.abs();
            largest = js_max(largest, size / (1.0 + zr.abs() + zi.abs()));
        }
        if !largest.is_finite() {
            return None;
        }
        if largest < 1e-14 {
            break;
        }
    }
    if z.iter().any(|(a, b)| !a.is_finite() || !b.is_finite()) {
        return None;
    }
    let to_fixed = |v: f64| -> BigInt {
        if v == 0.0 {
            return BigInt::ZERO;
        }
        // v = μ·2^e with 1 ≤ |μ| < 2; dividing by the power of two is exact even for subnormal v.
        let e = log2(v.abs()).floor();
        let m = bigint_of(js_round((v / exp2(e)) * exp2(52.0)));
        shl_signed(&m, e as i64 - 52 + precision)
    };
    Some(
        z.into_iter()
            .map(|(a, b)| Fixed {
                re: to_fixed(a),
                im: to_fixed(b),
            })
            .collect(),
    )
}

/// Certified isolation of all complex roots of a square-free integer polynomial of degree ≥ 1 with exactly
/// `real_count` real roots: `deg f` pairwise disjoint certified disks, of which exactly `real_count` meet the real
/// axis. Precision doubles until certification succeeds (bounded by the work budget only).
pub fn isolate_complex_roots(ctx: &mut Ctx, f: &[BigInt], real_count: usize) -> Res<Vec<CertifiedDisk>> {
    demand(
        f.len() >= 2,
        Code::InvalidInput,
        "complex isolation needs degree at least one",
    )?;
    let n = f.len() - 1;
    let ln = bit_length(&f[n]) as f64;
    let mut log2r = 0.0f64;
    for (i, c) in f.iter().enumerate().take(n) {
        if !c.is_zero() {
            log2r = js_max(log2r, (bit_length(c) as f64 - ln + 1.0) / (n - i) as f64);
        }
    }
    let mut precision = START_PRECISION + log2r.ceil() as i64;
    let mut z = aberth_double(f, precision).unwrap_or_else(|| initial_points(f, precision));
    loop {
        ctx.tick(1)?;
        if let Some(direct) = certify_all(ctx, f, &mut z, precision, real_count)? {
            return Ok(direct);
        }
        // Fallback: a full Aberth pass separates roots that Newton steps could confuse.
        if aberth(ctx, f, &mut z, precision as u64)?
            && let Some(iterated) = certify_all(ctx, f, &mut z, precision, real_count)?
        {
            return Ok(iterated);
        }
        let grow = precision as u64;
        precision *= 2;
        for c in z.iter_mut() {
            *c = Fixed {
                re: c.re.shl(grow),
                im: c.im.shl(grow),
            };
        }
    }
}

fn certify_all(
    ctx: &mut Ctx,
    f: &[BigInt],
    z: &mut [Fixed],
    precision: i64,
    real_count: usize,
) -> Res<Option<Vec<CertifiedDisk>>> {
    let n = f.len() - 1;
    let mut disks = Vec::with_capacity(n);
    for c in z.iter() {
        disks.push(certify_approximation(ctx, f, c, precision)?);
    }
    // Polish only the roots that failed, by Newton steps from their (already good) approximations.
    for k in 0..n {
        let mut step = 0;
        while disks[k].is_none() && step < NEWTON_POLISH_STEPS {
            z[k] = newton_step(ctx, f, &z[k], precision as u64)?;
            disks[k] = certify_approximation(ctx, f, &z[k], precision)?;
            step += 1;
        }
    }
    let Some(disks) = disks.into_iter().collect::<Option<Vec<_>>>() else {
        return Ok(None);
    };
    for i in 0..n {
        for j in i + 1..n {
            if !disjoint(ctx, &disks[i], &disks[j])? {
                return Ok(None);
            }
        }
    }
    let meeting = disks.iter().filter(|d| !certainly_non_real(d)).count();
    Ok((meeting == real_count).then_some(disks))
}

/// One Newton step at the given precision.
pub fn newton_step(ctx: &mut Ctx, f: &[BigInt], z: &Fixed, precision: u64) -> Res<Fixed> {
    let (value, derivative) = fx_evaluate(ctx, f, z, precision)?;
    Ok(match fx_div(ctx, &value, &derivative, precision)? {
        Some(step) => Fixed {
            re: &z.re - &step.re,
            im: &z.im - &step.im,
        },
        None => z.clone(),
    })
}
