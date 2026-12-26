// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (9A G2a): a tower over the symbolic constants modulo a word prime at a point of the constants, the ring in which
//! the sparse modular GCD ([`crate::sc_gcd`]) takes its images, and the monic Euclidean algorithm over it.
//!
//! K = Q(c₁, …, c_k)(α₁, …, α_r) has levels m_i, monic over the field below. Values a ∈ F_p^k for the constants (every
//! denominator a unit) give R = F_p[z₁, …, z_r]/⟨m̄₁, …, m̄_r⟩, a free F_p-algebra of dimension D = Π d_i, held densely
//! in K's tensor coordinates: an element of level i is d_i blocks of level i − 1, the coefficients of z_i⁰, z_i¹, ….
//!
//! **Zero divisors are routine.** R is a product of local rings, not a field, when p or a splits a level (about half
//! the primes split a quadratic). That is harmless until the monic Euclidean algorithm meets a leading coefficient that
//! is a zero divisor (Ansari and Monagan, CASC 2025, Thm 13: rare). Then, as Javadi's IP_INV reports it (Ph.D. thesis
//! 2011, Alg. 3.6), the zero divisor comes with its level i and a monic proper factor e of m̄_i. R splits into R′
//! (m̄_i → e) and R″ (m̄_i → m̄_i/e) when gcd(e, m̄_i/e) = 1, that is when the ring is reduced there; the algorithm runs
//! in both, and equal degrees recombine coefficient by coefficient by the Chinese remainder theorem (a ring map into
//! each component keeps van Hoeij and Monagan's degree theorem). Different degrees make the point unlucky; a ring that
//! is not reduced there, or a leading coefficient that vanishes in a component, makes it bad. A level of K is never
//! split on this evidence: K's levels are certified irreducible, and only the image ring splits.

use alloc::vec;
use alloc::vec::Vec;

use crate::execution::{Ctx, Res};
use crate::nf_prime::Zp;

/// An element of a level of R, dense: level i is d_i blocks of level i − 1.
pub(crate) type El = Vec<u64>;

/// A polynomial over R (or over a level of it): coefficients from degree 0, the leading one nonzero (empty for zero).
pub(crate) type RPoly = Vec<El>;

/// A zero divisor met at `level` (1-based; 0 when a zero of F_p was inverted): `factor` is a monic proper divisor of
/// m̄_level over level − 1, its coefficients from degree 0.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ZeroDivisor {
    /// The level whose modulus it splits.
    pub(crate) level: usize,
    /// The monic proper factor of that modulus.
    pub(crate) factor: Vec<El>,
}

/// A value, or the zero divisor that stopped its computation.
pub(crate) type Zd<T> = Result<T, ZeroDivisor>;

/// R = F_p[z₁, …, z_r]/⟨m̄₁, …, m̄_r⟩ for monic m̄_i over level i − 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TowerImage {
    zp: Zp,
    degrees: Vec<usize>,
    sizes: Vec<usize>,
    moduli: Vec<Vec<El>>,
}

fn is_zero(a: &[u64]) -> bool {
    a.iter().all(|&v| v == 0)
}

fn trim(p: &mut Vec<El>) {
    while p.last().is_some_and(|c| is_zero(c)) {
        p.pop();
    }
}

impl TowerImage {
    /// The ring with these monic moduli, level 1 first (each coefficient an element of the level below).
    pub(crate) fn new(zp: Zp, moduli: Vec<Vec<El>>) -> TowerImage {
        let degrees: Vec<usize> = moduli.iter().map(|m| m.len().saturating_sub(1)).collect();
        let mut sizes = vec![1usize];
        for &d in &degrees {
            sizes.push(sizes[sizes.len() - 1] * d);
        }
        TowerImage {
            zp,
            degrees,
            sizes,
            moduli,
        }
    }

    /// The number of levels.
    pub(crate) fn height(&self) -> usize {
        self.degrees.len()
    }

    /// D, the dimension over F_p.
    pub(crate) fn dimension(&self) -> usize {
        self.sizes[self.height()]
    }

    /// One of level i.
    fn one_at(&self, i: usize) -> El {
        let mut v = vec![0; self.sizes[i]];
        v[0] = 1;
        v
    }

    /// One of R.
    #[cfg(test)]
    pub(crate) fn one(&self) -> El {
        self.one_at(self.height())
    }

    /// Whether `a` is zero.
    pub(crate) fn is_zero(&self, a: &[u64]) -> bool {
        is_zero(a)
    }

    fn add_into(&self, a: &mut [u64], b: &[u64]) {
        for (x, &y) in a.iter_mut().zip(b) {
            *x = self.zp.add(*x, y);
        }
    }

    fn sub_into(&self, a: &mut [u64], b: &[u64]) {
        for (x, &y) in a.iter_mut().zip(b) {
            *x = self.zp.sub(*x, y);
        }
    }

    /// a − b.
    pub(crate) fn sub(&self, a: &[u64], b: &[u64]) -> El {
        let mut out = a.to_vec();
        self.sub_into(&mut out, b);
        out
    }

    /// The product at level i: one Cauchy product over level i − 1, then one reduction by the monic m̄_i.
    fn mul_at(&self, i: usize, a: &[u64], b: &[u64]) -> El {
        if i == 0 {
            return vec![self.zp.mul(a[0], b[0])];
        }
        let (n, d) = (self.sizes[i - 1], self.degrees[i - 1]);
        let mut c = vec![vec![0u64; n]; 2 * d - 1];
        for (j, x) in a.chunks(n).enumerate() {
            if is_zero(x) {
                continue;
            }
            for (l, y) in b.chunks(n).enumerate() {
                if is_zero(y) {
                    continue;
                }
                if n == 1 {
                    c[j + l][0] = self.zp.add(c[j + l][0], self.zp.mul(x[0], y[0]));
                } else {
                    let t = self.mul_at(i - 1, x, y);
                    self.add_into(&mut c[j + l], &t);
                }
            }
        }
        let m = &self.moduli[i - 1];
        for t in (d..2 * d - 1).rev() {
            let top = core::mem::take(&mut c[t]);
            if is_zero(&top) {
                continue;
            }
            for (j, mj) in m[..d].iter().enumerate() {
                if n == 1 {
                    c[t - d + j][0] = self.zp.sub(c[t - d + j][0], self.zp.mul(top[0], mj[0]));
                } else {
                    let s = self.mul_at(i - 1, &top, mj);
                    self.sub_into(&mut c[t - d + j], &s);
                }
            }
        }
        c.truncate(d);
        c.concat()
    }

    /// a·b in R.
    #[cfg(test)]
    pub(crate) fn mul(&self, a: &[u64], b: &[u64]) -> El {
        self.mul_at(self.height(), a, b)
    }

    /// A level-i element as a polynomial in z_i over level i − 1, trimmed.
    fn blocks(&self, i: usize, a: &[u64]) -> Vec<El> {
        let mut out: Vec<El> = a.chunks(self.sizes[i - 1]).map(<[u64]>::to_vec).collect();
        trim(&mut out);
        out
    }

    /// A polynomial in z_i of degree below d_i over level i − 1, as a level-i element.
    fn unblocks(&self, i: usize, p: &[El]) -> El {
        let mut out = p.concat();
        out.resize(self.sizes[i], 0);
        out
    }

    fn pmul(&self, lvl: usize, a: &[El], b: &[El]) -> Vec<El> {
        if a.is_empty() || b.is_empty() {
            return Vec::new();
        }
        let mut out = vec![vec![0u64; self.sizes[lvl]]; a.len() + b.len() - 1];
        for (j, x) in a.iter().enumerate() {
            for (l, y) in b.iter().enumerate() {
                let t = self.mul_at(lvl, x, y);
                self.add_into(&mut out[j + l], &t);
            }
        }
        trim(&mut out);
        out
    }

    fn psub(&self, a: &[El], b: &[El]) -> Vec<El> {
        let n = a.len().max(b.len());
        let zero = vec![0u64; a.first().or(b.first()).map_or(0, Vec::len)];
        let mut out: Vec<El> = (0..n)
            .map(|i| self.sub(a.get(i).unwrap_or(&zero), b.get(i).unwrap_or(&zero)))
            .collect();
        trim(&mut out);
        out
    }

    fn pscale(&self, lvl: usize, a: &[El], c: &[u64]) -> Vec<El> {
        let mut out: Vec<El> = a.iter().map(|x| self.mul_at(lvl, x, c)).collect();
        trim(&mut out);
        out
    }

    /// Division with remainder by a monic divisor, over level `lvl`.
    fn pdivmod(&self, lvl: usize, a: &[El], b: &[El]) -> (Vec<El>, Vec<El>) {
        let db = b.len() - 1;
        let mut r = a.to_vec();
        let mut q = vec![vec![0u64; self.sizes[lvl]]; r.len().saturating_sub(db)];
        while r.len() > db {
            let top = r.pop().unwrap_or_default();
            if is_zero(&top) {
                continue;
            }
            let offset = r.len() - db;
            for (i, y) in b[..db].iter().enumerate() {
                let t = self.mul_at(lvl, &top, y);
                self.sub_into(&mut r[offset + i], &t);
            }
            q[offset] = top;
        }
        trim(&mut q);
        trim(&mut r);
        (q, r)
    }

    /// The monic associate over level `lvl` with the inverse used; a zero divisor when the leading coefficient is one.
    fn pmonic(&self, lvl: usize, a: &[El]) -> Zd<(Vec<El>, El)> {
        let u = self.inv_at(lvl, &a[a.len() - 1])?;
        Ok((self.pscale(lvl, a, &u), u))
    }

    /// 1/a at level i, by the extended Euclidean algorithm over level i − 1 against m̄_i; the zero divisor otherwise.
    fn inv_at(&self, i: usize, a: &[u64]) -> Zd<El> {
        if i == 0 {
            return match self.zp.inv(a[0]) {
                Some(v) => Ok(vec![v]),
                None => Err(ZeroDivisor {
                    level: 0,
                    factor: Vec::new(),
                }),
            };
        }
        let x = self.blocks(i, a);
        if x.is_empty() {
            return Err(ZeroDivisor {
                level: 0,
                factor: Vec::new(),
            });
        }
        if x.len() == 1 {
            let v = self.inv_at(i - 1, &x[0])?;
            return Ok(self.unblocks(i, &[v]));
        }
        let lvl = i - 1;
        let mut r0 = self.moduli[i - 1].clone();
        let mut s0: Vec<El> = Vec::new();
        let (mut r1, u) = self.pmonic(lvl, &x)?;
        let mut s1 = vec![u];
        loop {
            if r1.len() == 1 {
                let (_, s) = self.pdivmod(lvl, &s1, &self.moduli[i - 1]);
                return Ok(self.unblocks(i, &s));
            }
            let (q, r2) = self.pdivmod(lvl, &r0, &r1);
            let qs = self.pmul(lvl, &q, &s1);
            let s2 = self.psub(&s0, &qs);
            if r2.is_empty() {
                return Err(ZeroDivisor { level: i, factor: r1 });
            }
            let (r2, w) = self.pmonic(lvl, &r2)?;
            let s2 = self.pscale(lvl, &s2, &w);
            r0 = core::mem::replace(&mut r1, r2);
            s0 = core::mem::replace(&mut s1, s2);
        }
    }

    /// 1/a in R, or the zero divisor met.
    #[cfg(test)]
    pub(crate) fn inv(&self, a: &[u64]) -> Zd<El> {
        self.inv_at(self.height(), a)
    }

    /// s, t with s·a + t·b = 1 for monic a, b over level `lvl`; `None` when their GCD is not one.
    #[allow(clippy::type_complexity)]
    fn bezout(&self, lvl: usize, a: &[El], b: &[El]) -> Zd<Option<(Vec<El>, Vec<El>)>> {
        let one = vec![self.one_at(lvl)];
        let (mut r0, mut r1) = (a.to_vec(), b.to_vec());
        let (mut s0, mut s1) = (one.clone(), Vec::new());
        let (mut t0, mut t1) = (Vec::new(), one);
        while !r1.is_empty() {
            let (q, r2) = self.pdivmod(lvl, &r0, &r1);
            let qs = self.pmul(lvl, &q, &s1);
            let mut s2 = self.psub(&s0, &qs);
            let qt = self.pmul(lvl, &q, &t1);
            let mut t2 = self.psub(&t0, &qt);
            let mut r2 = r2;
            if !r2.is_empty() {
                let (monic, w) = self.pmonic(lvl, &r2)?;
                r2 = monic;
                s2 = self.pscale(lvl, &s2, &w);
                t2 = self.pscale(lvl, &t2, &w);
            }
            r0 = core::mem::replace(&mut r1, r2);
            s0 = core::mem::replace(&mut s1, s2);
            t0 = core::mem::replace(&mut t1, t2);
        }
        Ok((r0.len() == 1).then_some((s0, t0)))
    }

    /// The image of a level-`lvl` element in the component whose level-`i` modulus is `f` (a factor of m̄_i).
    fn project_at(&self, lvl: usize, a: &[u64], i: usize, f: &[El]) -> El {
        if lvl == i {
            let (_, r) = self.pdivmod(i - 1, &self.blocks(i, a), f);
            let mut out = r.concat();
            out.resize(self.sizes[i - 1] * (f.len() - 1), 0);
            return out;
        }
        a.chunks(self.sizes[lvl - 1])
            .flat_map(|x| self.project_at(lvl - 1, x, i, f))
            .collect()
    }

    /// The component whose level-`i` modulus is `f`.
    fn component(&self, i: usize, f: &[El]) -> TowerImage {
        let mut moduli = self.moduli.clone();
        moduli[i - 1] = f.to_vec();
        for j in i + 1..=self.height() {
            moduli[j - 1] = self.moduli[j - 1]
                .iter()
                .map(|c| self.project_at(j - 1, c, i, f))
                .collect();
        }
        TowerImage::new(self.zp, moduli)
    }

    /// R ≅ R′ × R″ along a zero divisor met at `level`: `None` when R is not reduced there (gcd(e, m̄/e) ≠ 1), the
    /// zero divisor of a lower level when deciding that meets one.
    pub(crate) fn split(&self, z: &ZeroDivisor) -> Zd<Option<Split>> {
        let i = z.level;
        if i == 0 || i > self.height() || z.factor.len() < 2 || z.factor.len() > self.degrees[i - 1] {
            return Ok(None);
        }
        let (e2, rest) = self.pdivmod(i - 1, &self.moduli[i - 1], &z.factor);
        if !rest.is_empty() {
            return Ok(None);
        }
        let Some((s, t)) = self.bezout(i - 1, &z.factor, &e2)? else {
            return Ok(None);
        };
        let m = &self.moduli[i - 1];
        let first_unit = self.pdivmod(i - 1, &self.pmul(i - 1, &t, &e2), m).1;
        let second_unit = self.pdivmod(i - 1, &self.pmul(i - 1, &s, &z.factor), m).1;
        Ok(Some(Split {
            level: i,
            first: self.component(i, &z.factor),
            second: self.component(i, &e2),
            factors: [z.factor.clone(), e2],
            units: [first_unit, second_unit],
            parent: self.clone(),
        }))
    }

    /// The monic associate of a nonzero polynomial over R.
    pub(crate) fn monic(&self, ctx: &mut Ctx, p: &RPoly) -> Res<Zd<RPoly>> {
        self.charge(ctx, p.len())?;
        let h = self.height();
        Ok(self.pmonic(h, p).map(|(m, _)| m))
    }

    /// Division with remainder by a monic polynomial over R.
    pub(crate) fn divide(&self, ctx: &mut Ctx, a: &RPoly, b: &RPoly) -> Res<(RPoly, RPoly)> {
        self.charge(ctx, a.len() * b.len())?;
        Ok(self.pdivmod(self.height(), a, b))
    }

    /// The monic GCD of two nonzero polynomials over R by the monic Euclidean algorithm, or the zero divisor met.
    pub(crate) fn gcd(&self, ctx: &mut Ctx, a: &RPoly, b: &RPoly) -> Res<Zd<RPoly>> {
        let h = self.height();
        self.charge(ctx, a.len() + b.len())?;
        let (mut r0, mut r1) = match (self.pmonic(h, a), self.pmonic(h, b)) {
            (Ok((x, _)), Ok((y, _))) => (x, y),
            (Err(z), _) | (_, Err(z)) => return Ok(Err(z)),
        };
        if r0.len() < r1.len() {
            core::mem::swap(&mut r0, &mut r1);
        }
        while r1.len() > 1 {
            self.charge(ctx, r0.len() * r1.len())?;
            let (_, r) = self.pdivmod(h, &r0, &r1);
            if r.is_empty() {
                return Ok(Ok(r1));
            }
            let r = match self.pmonic(h, &r) {
                Ok((m, _)) => m,
                Err(z) => return Ok(Err(z)),
            };
            r0 = core::mem::replace(&mut r1, r);
        }
        Ok(Ok(r1))
    }

    /// The work of `products` products in R.
    fn charge(&self, ctx: &mut Ctx, products: usize) -> Res<()> {
        let d = self.dimension();
        ctx.tick((products.max(1) * d * d) as u64)
    }
}

/// A split R ≅ R′ × R″ at one level, with the idempotents that recombine it.
#[derive(Clone, Debug)]
pub(crate) struct Split {
    level: usize,
    /// R′ (the level's modulus replaced by e).
    pub(crate) first: TowerImage,
    /// R″ (the level's modulus replaced by m̄/e).
    pub(crate) second: TowerImage,
    factors: [Vec<El>; 2],
    /// u′ ≡ 1 mod e, ≡ 0 mod m̄/e; u″ the other way.
    units: [Vec<El>; 2],
    parent: TowerImage,
}

impl Split {
    /// A polynomial over R in component 0 (R′) or 1 (R″), trimmed.
    pub(crate) fn project(&self, which: usize, p: &RPoly) -> RPoly {
        let (r, h) = (&self.parent, self.parent.height());
        let mut out: RPoly = p
            .iter()
            .map(|c| r.project_at(h, c, self.level, &self.factors[which]))
            .collect();
        trim(&mut out);
        out
    }

    fn lift_at(&self, lvl: usize, a: &[u64], b: &[u64]) -> El {
        let r = &self.parent;
        let i = self.level;
        if lvl == i {
            let (pa, pb) = (self.first.blocks(i, a), self.second.blocks(i, b));
            let x = r.pmul(i - 1, &pa, &self.units[0]);
            let y = r.pmul(i - 1, &pb, &self.units[1]);
            let n = x.len().max(y.len());
            let zero = vec![0u64; r.sizes[i - 1]];
            let mut sum: Vec<El> = (0..n)
                .map(|j| {
                    let mut v = x.get(j).unwrap_or(&zero).clone();
                    r.add_into(&mut v, y.get(j).unwrap_or(&zero));
                    v
                })
                .collect();
            trim(&mut sum);
            let (_, rem) = r.pdivmod(i - 1, &sum, &r.moduli[i - 1]);
            return r.unblocks(i, &rem);
        }
        a.chunks(self.first.sizes[lvl - 1])
            .zip(b.chunks(self.second.sizes[lvl - 1]))
            .flat_map(|(x, y)| self.lift_at(lvl - 1, x, y))
            .collect()
    }

    /// The polynomial over R with these images in R′ and R″ (of equal length).
    pub(crate) fn lift(&self, a: &RPoly, b: &RPoly) -> RPoly {
        let h = self.parent.height();
        let mut out: RPoly = a.iter().zip(b).map(|(x, y)| self.lift_at(h, x, y)).collect();
        trim(&mut out);
        out
    }
}

/// Which monic polynomial an image reports: the GCD, or the cofactor of the first or second input (Huang and Monagan,
/// ISSAC 2024, §6: reconstruct the smallest of the three).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Target {
    /// The monic GCD.
    Gcd,
    /// The monic cofactor of the first input.
    First,
    /// The monic cofactor of the second input.
    Second,
}

/// One point's image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// The GCD's degree and the target's monic image.
    Image(usize, RPoly),
    /// A leading coefficient vanishes in a component, or the ring is not reduced where a zero divisor was met.
    Bad,
    /// The components' GCDs differ in degree.
    Unlucky,
}

/// The target's image of a pair over R, splitting R along any zero divisor met.
pub(crate) fn image(ctx: &mut Ctx, ring: &TowerImage, a: &RPoly, b: &RPoly, target: Target) -> Res<Outcome> {
    image_in(ctx, ring, a, b, target, 0)
}

fn leaf(ctx: &mut Ctx, ring: &TowerImage, a: &RPoly, b: &RPoly, target: Target) -> Res<Zd<Outcome>> {
    let g = match ring.gcd(ctx, a, b)? {
        Ok(g) => g,
        Err(z) => return Ok(Err(z)),
    };
    let degree = g.len() - 1;
    let source = match target {
        Target::Gcd => return Ok(Ok(Outcome::Image(degree, g))),
        Target::First => a,
        Target::Second => b,
    };
    let (q, r) = ring.divide(ctx, source, &g)?;
    if !r.is_empty() || q.is_empty() {
        return Ok(Ok(Outcome::Bad));
    }
    Ok(ring.monic(ctx, &q)?.map(|m| Outcome::Image(degree, m)))
}

fn image_in(ctx: &mut Ctx, ring: &TowerImage, a: &RPoly, b: &RPoly, target: Target, depth: usize) -> Res<Outcome> {
    let full = |p: &RPoly| p.last().is_some_and(|c| !ring.is_zero(c));
    if !full(a) || !full(b) || depth > ring.dimension() {
        return Ok(Outcome::Bad);
    }
    let mut z = match leaf(ctx, ring, a, b, target)? {
        Ok(o) => return Ok(o),
        Err(z) => z,
    };
    loop {
        ctx.tick(1)?;
        let split = match ring.split(&z) {
            Ok(Some(s)) => s,
            Ok(None) => return Ok(Outcome::Bad),
            Err(lower) if lower.level < z.level => {
                z = lower;
                continue;
            }
            Err(_) => return Ok(Outcome::Bad),
        };
        // A component where an input's degree drops (its trimmed projection is shorter) is bad.
        let mut parts = [Outcome::Bad, Outcome::Bad];
        for (which, out) in parts.iter_mut().enumerate() {
            let (pa, pb) = (split.project(which, a), split.project(which, b));
            if pa.len() == a.len() && pb.len() == b.len() {
                let component = if which == 0 { &split.first } else { &split.second };
                *out = image_in(ctx, component, &pa, &pb, target, depth + 1)?;
            }
        }
        let [first, second] = parts;
        return Ok(match (first, second) {
            (Outcome::Image(d1, t1), Outcome::Image(d2, t2)) if d1 == d2 && t1.len() == t2.len() => {
                Outcome::Image(d1, split.lift(&t1, &t2))
            }
            (Outcome::Bad, _) | (_, Outcome::Bad) => Outcome::Bad,
            _ => Outcome::Unlucky,
        });
    }
}

#[cfg(test)]
mod tests;
