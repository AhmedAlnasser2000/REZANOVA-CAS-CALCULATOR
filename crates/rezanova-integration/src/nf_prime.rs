// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L6 (PORT4 G2a): a tower of number fields modulo a word-size prime, as one simple extension (Ansari and Monagan,
//! "Computing GCDs of multivariate polynomials over algebraic number fields presented with multiple extensions",
//! CASC 2023, and their failure analysis, CASC 2025).
//!
//! TypeScript reduces a tower Q(α₁, …, α_n) modulo p level by level, one modular ring per level
//! (`number-field-modular-image`, `nested-modular-ring`). Rust maps the whole tower into one ring
//! L̄_p = F_p[z]/(M(z)) instead: a primitive element γ = α_n + c_{n−1}α_{n−1} + … + c₁α₁ (deterministic coefficients)
//! is accepted when 1, γ, …, γ^{D−1} are a basis of the tower modulo p (its matrix A is invertible), and M is then
//! γ's minimal polynomial, of degree D = [K : Q]. Arithmetic is dense polynomial arithmetic modulo one monic M on
//! machine words, without the per-level recursion. L̄_p is a product of local rings, not a field: an inverse that does
//! not exist is a typed refusal ([`None`]), and the prime is skipped, as TypeScript skips it. A single extension needs
//! no primitive element (A = I).
//!
//! Elements of the tower are exchanged in TypeScript's tensor coordinates over Q (`NumberFieldModularDescriptor`):
//! an element of height h is deg m_h blocks, the coordinates of its representative's coefficients at height h − 1.
//! Chinese remaindering happens in those coordinates, which do not depend on the prime.
//!
//! Primes are below 2³¹, so a product fits a 64-bit word: WebAssembly multiplies and divides 64-bit words natively,
//! while a 128-bit remainder is a library call there.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::algebraic::{Alg, AlgebraicField};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::rational::Rational;

/// The largest prime the sequence starts from, 2³¹ − 1.
const FIRST: u64 = (1 << 31) - 1;

/// Primitive-element trials per prime before the prime is skipped.
const TRIALS: u64 = 4;

/// Whether `n < 2³²` is prime (deterministic Miller–Rabin with bases 2, 7 and 61, exact below 4 759 123 141).
pub fn is_word_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    for p in [2, 3, 5, 7, 11, 13, 61] {
        if n.is_multiple_of(p) {
            return n == p;
        }
    }
    let (mut d, mut s) = (n - 1, 0);
    while d % 2 == 0 {
        d /= 2;
        s += 1;
    }
    let f = Zp { p: n };
    'bases: for a in [2u64, 7, 61] {
        let mut x = f.pow(a % n, d);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..s {
            x = f.mul(x, x);
            if x == n - 1 {
                continue 'bases;
            }
        }
        return false;
    }
    true
}

/// The deterministic prime sequence: the primes below 2³¹, largest first.
#[derive(Clone, Debug)]
pub struct Primes {
    next: u64,
}

impl Primes {
    /// The sequence from its start.
    pub fn new() -> Primes {
        Primes { next: FIRST }
    }

    /// The next prime; a work stop on exhaustion.
    pub fn next_prime(&mut self, ctx: &mut Ctx) -> Res<u64> {
        while self.next > 2 {
            ctx.tick(1)?;
            let n = self.next;
            self.next -= 1;
            if is_word_prime(n) {
                return Ok(n);
            }
        }
        fail(Code::VerificationFailed, "complete number-field prime coverage")
    }
}

impl Default for Primes {
    fn default() -> Primes {
        Primes::new()
    }
}

/// The prime field F_p for p < 2³²; residues in `0..p`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Zp {
    p: u64,
}

impl Zp {
    /// F_p; fails unless p is a prime below 2³².
    pub fn new(p: u64) -> Res<Zp> {
        demand(p < 1 << 32 && is_word_prime(p), Code::InvalidInput, "word-size prime")?;
        Ok(Zp { p })
    }
    /// The prime.
    pub fn prime(&self) -> u64 {
        self.p
    }
    /// `a + b`.
    #[inline]
    pub fn add(&self, a: u64, b: u64) -> u64 {
        let s = a + b;
        if s >= self.p { s - self.p } else { s }
    }
    /// `a − b`.
    #[inline]
    pub fn sub(&self, a: u64, b: u64) -> u64 {
        if a >= b { a - b } else { a + self.p - b }
    }
    /// `−a`.
    #[inline]
    pub fn neg(&self, a: u64) -> u64 {
        if a == 0 { 0 } else { self.p - a }
    }
    /// `a · b`.
    #[inline]
    pub fn mul(&self, a: u64, b: u64) -> u64 {
        a * b % self.p
    }
    /// `a^e`.
    pub fn pow(&self, mut a: u64, mut e: u64) -> u64 {
        let mut out = 1 % self.p;
        while e != 0 {
            if e & 1 == 1 {
                out = self.mul(out, a);
            }
            a = self.mul(a, a);
            e >>= 1;
        }
        out
    }
    /// `1 / a`, `None` for zero.
    pub fn inv(&self, a: u64) -> Option<u64> {
        if a == 0 {
            return None;
        }
        let (mut r0, mut r1) = (self.p as i64, a as i64);
        let (mut t0, mut t1) = (0i64, 1i64);
        while r1 != 0 {
            let q = r0 / r1;
            (r0, r1) = (r1, r0 - q * r1);
            (t0, t1) = (t1, t0 - q * t1);
        }
        Some(if t0 < 0 { (t0 + self.p as i64) as u64 } else { t0 as u64 })
    }
    /// The residue of an integer.
    pub fn integer(&self, ctx: &mut Ctx, n: &BigInt) -> Res<u64> {
        let p = BigInt::from(self.p);
        let r = crate::integer::irem(ctx, n, &p)?;
        let r = if r.is_negative() {
            crate::integer::iadd(ctx, &r, &p)?
        } else {
            r
        };
        match r.to_u64() {
            Some(v) => Ok(v),
            None => fail(Code::VerificationFailed, "word residue"),
        }
    }
    /// The residue of a rational, `None` when p divides its denominator.
    pub fn rational(&self, ctx: &mut Ctx, q: &Rational) -> Res<Option<u64>> {
        let d = self.integer(ctx, q.denominator())?;
        let Some(inverse) = self.inv(d) else {
            return Ok(None);
        };
        let n = self.integer(ctx, q.numerator())?;
        Ok(Some(self.mul(n, inverse)))
    }
}

/// Dense polynomials over F_p, coefficients from degree 0, trailing zeros trimmed.
fn trim(mut a: Vec<u64>) -> Vec<u64> {
    while a.last() == Some(&0) {
        a.pop();
    }
    a
}

/// `a mod m` for a monic m, in place; `a` keeps length `deg m`.
fn reduce(f: Zp, a: &mut Vec<u64>, m: &[u64]) {
    let d = m.len() - 1;
    while a.len() > d {
        let top = a.pop().unwrap_or(0);
        if top != 0 {
            let offset = a.len() - d;
            for (i, &c) in m[..d].iter().enumerate() {
                a[offset + i] = f.sub(a[offset + i], f.mul(top, c));
            }
        }
    }
    a.resize(d, 0);
}

/// The product of two polynomials over F_p.
fn multiply(f: Zp, a: &[u64], b: &[u64]) -> Vec<u64> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut out = vec![0u64; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        if x == 0 {
            continue;
        }
        for (j, &y) in b.iter().enumerate() {
            out[i + j] = f.add(out[i + j], f.mul(x, y));
        }
    }
    out
}

/// The tower of a field of height h over Q modulo p, in nested (tensor) form: its levels' monic relations with
/// coefficients in tensor coordinates modulo p.
#[derive(Clone, Debug)]
struct Nested {
    f: Zp,
    /// Level degrees d₁, …, d_h.
    degrees: Vec<usize>,
    /// Dimensions D₀ = 1, D_i = D_{i−1}·d_i.
    dims: Vec<usize>,
    /// Level i's relation m_i: d_i + 1 coefficients, each D_{i−1} tensor coordinates.
    relations: Vec<Vec<Vec<u64>>>,
}

impl Nested {
    /// The product of two tensor vectors of height h (both of length D_h).
    fn mul(&self, h: usize, a: &[u64], b: &[u64]) -> Vec<u64> {
        if h == 0 {
            return vec![self.f.mul(a[0], b[0])];
        }
        let (d, below) = (self.degrees[h - 1], self.dims[h - 1]);
        let mut product = vec![vec![0u64; below]; 2 * d - 1];
        for i in 0..d {
            let x = &a[i * below..(i + 1) * below];
            if x.iter().all(|&v| v == 0) {
                continue;
            }
            for j in 0..d {
                let y = &b[j * below..(j + 1) * below];
                if y.iter().all(|&v| v == 0) {
                    continue;
                }
                let t = self.mul(h - 1, x, y);
                for (slot, v) in product[i + j].iter_mut().zip(t) {
                    *slot = self.f.add(*slot, v);
                }
            }
        }
        let m = &self.relations[h - 1];
        for k in (d..2 * d - 1).rev() {
            let top = core::mem::take(&mut product[k]);
            if top.iter().all(|&v| v == 0) {
                continue;
            }
            for (i, c) in m[..d].iter().enumerate() {
                let t = self.mul(h - 1, &top, c);
                for (slot, v) in product[k - d + i].iter_mut().zip(t) {
                    *slot = self.f.sub(*slot, v);
                }
            }
        }
        product.truncate(d);
        product.concat()
    }
}

/// The tensor coordinates over Q of an element of height h of a tower over Q (TypeScript's descriptor).
pub fn coordinates(k: &AlgebraicField<'_, RationalField>, a: &Alg<Rational>) -> Res<Vec<Rational>> {
    k.check(a)?;
    let mut out = Vec::new();
    push_coordinates(k, a, &mut out)?;
    Ok(out)
}

fn push_coordinates(k: &AlgebraicField<'_, RationalField>, a: &Alg<Rational>, out: &mut Vec<Rational>) -> Res<()> {
    match a {
        Alg::Base(q) => out.push(q.clone()),
        Alg::Ext(p) => {
            let below = k.tower.field(k.h - 1)?;
            let zero = below.zero();
            for i in 0..k.degree()? {
                push_coordinates(&below, p.coefficient(i).unwrap_or(&zero), out)?;
            }
        }
    }
    Ok(())
}

/// The element of height h with the given tensor coordinates (TypeScript's `native`).
pub fn from_coordinates(ctx: &mut Ctx, k: &AlgebraicField<'_, RationalField>, cs: &[Rational]) -> Res<Alg<Rational>> {
    demand(
        cs.len() == dimension(k)?,
        Code::InvalidInput,
        "complete number-field tensor coverage",
    )?;
    if k.h == 0 {
        return Ok(Alg::Base(cs[0].clone()));
    }
    let below = k.tower.field(k.h - 1)?;
    let step = dimension(&below)?;
    let mut coefficients = Vec::with_capacity(k.degree()?);
    for block in cs.chunks(step) {
        coefficients.push(from_coordinates(ctx, &below, block)?);
    }
    let reps = k.tower.ring(k.h - 1, "z")?;
    let p = reps.make(ctx, coefficients)?;
    k.make(ctx, p)
}

/// [K : Q] for the field of height h, with a work stop when it does not fit memory.
pub fn dimension(k: &AlgebraicField<'_, RationalField>) -> Res<usize> {
    let mut d: usize = 1;
    for h in 1..=k.h {
        let level = k.tower.field(h)?;
        d = match d.checked_mul(level.degree()?) {
            Some(v) => v,
            None => {
                return fail(
                    Code::Resource(crate::execution::Stop::Allocation),
                    "number-field tensor dimension",
                );
            }
        };
    }
    Ok(d)
}

/// How γ was chosen: its trial number (γ = α_h + Σ c_i α_i with c_i = trial·(h − i), i < h).
pub type Trial = u64;

/// The field of height h modulo p as F_p[z]/(M): the change of basis A (tensor coordinates of γ^j in its columns)
/// and its inverse.
#[derive(Clone, Debug)]
pub struct PrimeImage {
    f: Zp,
    /// D.
    pub degree: usize,
    /// M, monic of degree D (D + 1 coefficients).
    pub modulus: Vec<u64>,
    /// The trial that chose γ (0 when h ≤ 1: γ = α_h).
    pub trial: Trial,
    /// A (row-major D×D), `None` when it is the identity.
    basis: Option<Vec<u64>>,
    /// A⁻¹ (row-major), `None` when it is the identity.
    inverse: Option<Vec<u64>>,
}

impl PrimeImage {
    /// The image of the field of height h of a tower over Q modulo p; `None` when p divides a relation's
    /// denominator or no trial gives a primitive element.
    pub fn new(ctx: &mut Ctx, k: &AlgebraicField<'_, RationalField>, p: u64) -> Res<Option<PrimeImage>> {
        Self::build(ctx, k, p, None)
    }

    /// The image for a recorded trial (a verifier rebuilds the prover's ring); `None` when that trial fails.
    pub fn with_trial(
        ctx: &mut Ctx,
        k: &AlgebraicField<'_, RationalField>,
        p: u64,
        trial: Trial,
    ) -> Res<Option<PrimeImage>> {
        Self::build(ctx, k, p, Some(trial))
    }

    fn build(
        ctx: &mut Ctx,
        k: &AlgebraicField<'_, RationalField>,
        p: u64,
        only: Option<Trial>,
    ) -> Res<Option<PrimeImage>> {
        let f = Zp::new(p)?;
        let Some(nested) = nested(ctx, k, f)? else {
            return Ok(None);
        };
        let degree = nested.dims[k.h];
        if k.h <= 1 {
            demand(
                only.is_none_or(|t| t == 0),
                Code::VerificationFailed,
                "primitive element trial",
            )?;
            let modulus = if k.h == 0 {
                vec![0, 1]
            } else {
                nested.relations[0].iter().map(|c| c[0]).collect()
            };
            ctx.allocate(degree as u64 + 1)?;
            return Ok(Some(PrimeImage {
                f,
                degree,
                modulus,
                trial: 0,
                basis: None,
                inverse: None,
            }));
        }
        let trials = match only {
            Some(t) => t..t + 1,
            None => 1..TRIALS + 1,
        };
        for trial in trials {
            ctx.tick((degree * degree * degree) as u64)?;
            ctx.allocate((3 * degree * degree) as u64)?;
            if let Some(image) = primitive(&nested, k.h, trial) {
                return Ok(Some(image));
            }
        }
        Ok(None)
    }

    /// The prime field.
    pub fn field(&self) -> Zp {
        self.f
    }

    /// The image of tensor coordinates modulo p (a polynomial in z of degree below D, length D).
    pub fn from_tensor(&self, v: &[u64]) -> Vec<u64> {
        match &self.inverse {
            None => v.to_vec(),
            Some(inv) => apply(self.f, inv, v),
        }
    }

    /// The tensor coordinates modulo p of an image.
    pub fn to_tensor(&self, a: &[u64]) -> Vec<u64> {
        match &self.basis {
            None => a.to_vec(),
            Some(basis) => apply(self.f, basis, a),
        }
    }

    /// The image of a tower element given by its rational tensor coordinates; `None` when p divides a denominator.
    pub fn element(&self, ctx: &mut Ctx, cs: &[Rational]) -> Res<Option<Vec<u64>>> {
        demand(
            cs.len() == self.degree,
            Code::InvalidInput,
            "modular tensor coordinate coverage",
        )?;
        let mut v = Vec::with_capacity(cs.len());
        for c in cs {
            match self.f.rational(ctx, c)? {
                Some(x) => v.push(x),
                None => return Ok(None),
            }
        }
        Ok(Some(self.from_tensor(&v)))
    }

    /// Zero (length D).
    pub fn zero(&self) -> Vec<u64> {
        vec![0; self.degree]
    }
    /// One (length D).
    pub fn one(&self) -> Vec<u64> {
        let mut v = self.zero();
        v[0] = 1;
        v
    }
    /// Whether `a` is zero.
    pub fn is_zero(&self, a: &[u64]) -> bool {
        a.iter().all(|&v| v == 0)
    }
    /// `a + b`.
    pub fn add(&self, a: &[u64], b: &[u64]) -> Vec<u64> {
        a.iter().zip(b).map(|(&x, &y)| self.f.add(x, y)).collect()
    }
    /// `a − b`.
    pub fn sub(&self, a: &[u64], b: &[u64]) -> Vec<u64> {
        a.iter().zip(b).map(|(&x, &y)| self.f.sub(x, y)).collect()
    }
    /// `a · b`.
    pub fn mul(&self, a: &[u64], b: &[u64]) -> Vec<u64> {
        if self.degree == 1 {
            return vec![self.f.mul(a[0], b[0])];
        }
        let mut out = multiply(self.f, a, b);
        reduce(self.f, &mut out, &self.modulus);
        out
    }
    /// `1 / a`, `None` when `a` is zero or a zero divisor (its GCD with M is not one).
    pub fn inv(&self, a: &[u64]) -> Option<Vec<u64>> {
        if self.degree == 1 {
            return self.f.inv(a[0]).map(|v| vec![v]);
        }
        let f = self.f;
        let (mut r0, mut r1) = (self.modulus.clone(), trim(a.to_vec()));
        let (mut t0, mut t1): (Vec<u64>, Vec<u64>) = (Vec::new(), vec![1]);
        while !r1.is_empty() {
            let (q, r) = divide(f, &r0, &r1)?;
            let t2 = subtract(f, &t0, &multiply(f, &q, &t1));
            r0 = core::mem::replace(&mut r1, r);
            t0 = core::mem::replace(&mut t1, t2);
        }
        if r0.len() != 1 {
            return None;
        }
        let scale = f.inv(r0[0])?;
        let mut out: Vec<u64> = t0.iter().map(|&v| f.mul(v, scale)).collect();
        reduce(f, &mut out, &self.modulus);
        Some(out)
    }
}

/// `a − b` for polynomials over F_p, trimmed.
fn subtract(f: Zp, a: &[u64], b: &[u64]) -> Vec<u64> {
    let n = a.len().max(b.len());
    trim(
        (0..n)
            .map(|i| f.sub(*a.get(i).unwrap_or(&0), *b.get(i).unwrap_or(&0)))
            .collect(),
    )
}

/// Division with remainder over F_p by a nonzero trimmed divisor.
fn divide(f: Zp, a: &[u64], b: &[u64]) -> Option<(Vec<u64>, Vec<u64>)> {
    let lead = f.inv(*b.last()?)?;
    let mut r = trim(a.to_vec());
    let mut q = vec![0u64; r.len().saturating_sub(b.len()) + 1];
    while r.len() >= b.len() {
        let c = f.mul(*r.last()?, lead);
        let offset = r.len() - b.len();
        q[offset] = c;
        for (i, &y) in b.iter().enumerate() {
            r[offset + i] = f.sub(r[offset + i], f.mul(c, y));
        }
        r = trim(r);
    }
    Some((trim(q), r))
}

/// `matrix · v` for a row-major square matrix.
fn apply(f: Zp, matrix: &[u64], v: &[u64]) -> Vec<u64> {
    let n = v.len();
    (0..n)
        .map(|i| {
            let row = &matrix[i * n..(i + 1) * n];
            row.iter().zip(v).fold(0, |acc, (&a, &b)| f.add(acc, f.mul(a, b)))
        })
        .collect()
}

/// The nested tower of height h modulo p; `None` when p divides a relation's denominator.
fn nested(ctx: &mut Ctx, k: &AlgebraicField<'_, RationalField>, f: Zp) -> Res<Option<Nested>> {
    let (mut degrees, mut dims, mut relations) = (Vec::new(), vec![1usize], Vec::new());
    for h in 1..=k.h {
        let level = k.tower.field(h)?;
        let below = k.tower.field(h - 1)?;
        let m = level.modulus()?;
        let mut relation = Vec::with_capacity(m.coefficients().len());
        for c in m.coefficients() {
            let mut v = Vec::new();
            for q in coordinates(&below, c)? {
                match f.rational(ctx, &q)? {
                    Some(x) => v.push(x),
                    None => return Ok(None),
                }
            }
            relation.push(v);
        }
        degrees.push(m.degree() as usize);
        dims.push(dimension(&level)?);
        relations.push(relation);
    }
    Ok(Some(Nested {
        f,
        degrees,
        dims,
        relations,
    }))
}

/// The tensor coordinates of α_i (1 ≤ i ≤ h) in the field of height h.
fn generator(n: &Nested, i: usize, h: usize) -> Vec<u64> {
    let mut v = vec![0u64; n.dims[h]];
    if n.degrees[i - 1] == 1 {
        // A linear level: α_i is the root of m_i = z + c, so α_i = −c, an element of height i − 1.
        let c = &n.relations[i - 1][0];
        for (slot, &x) in v.iter_mut().zip(c) {
            *slot = n.f.neg(x);
        }
    } else {
        // α_i is the second basis vector of level i, embedded below the higher levels as their constant block.
        v[n.dims[i - 1]] = 1;
    }
    v
}

/// The image through γ for one trial; `None` when A is singular.
fn primitive(n: &Nested, h: usize, trial: Trial) -> Option<PrimeImage> {
    let (f, d) = (n.f, n.dims[h]);
    let mut gamma = generator(n, h, h);
    for i in 1..h {
        let c = f.mul(trial % f.p, (h - i) as u64);
        let a = generator(n, i, h);
        for (slot, &x) in gamma.iter_mut().zip(&a) {
            *slot = f.add(*slot, f.mul(c, x));
        }
    }
    // Columns γ^0, …, γ^D.
    let mut columns = Vec::with_capacity(d + 1);
    let mut power = vec![0u64; d];
    power[0] = 1;
    for _ in 0..=d {
        let next = n.mul(h, &power, &gamma);
        columns.push(core::mem::replace(&mut power, next));
    }
    let mut basis = vec![0u64; d * d];
    for (j, column) in columns[..d].iter().enumerate() {
        for (i, &x) in column.iter().enumerate() {
            basis[i * d + j] = x;
        }
    }
    let inverse = invert(f, &basis, d)?;
    // M(z) = z^D − Σ c_j z^j with A·c = γ^D.
    let c = apply(f, &inverse, &columns[d]);
    let mut modulus: Vec<u64> = c.iter().map(|&x| f.neg(x)).collect();
    modulus.push(1);
    Some(PrimeImage {
        f,
        degree: d,
        modulus,
        trial,
        basis: Some(basis),
        inverse: Some(inverse),
    })
}

/// The inverse of a row-major square matrix over F_p by Gauss–Jordan elimination; `None` when singular.
fn invert(f: Zp, matrix: &[u64], n: usize) -> Option<Vec<u64>> {
    let mut a = matrix.to_vec();
    let mut inv = vec![0u64; n * n];
    for i in 0..n {
        inv[i * n + i] = 1;
    }
    for col in 0..n {
        let pivot = (col..n).find(|&r| a[r * n + col] != 0)?;
        if pivot != col {
            for j in 0..n {
                a.swap(pivot * n + j, col * n + j);
                inv.swap(pivot * n + j, col * n + j);
            }
        }
        let scale = f.inv(a[col * n + col])?;
        for j in 0..n {
            a[col * n + j] = f.mul(a[col * n + j], scale);
            inv[col * n + j] = f.mul(inv[col * n + j], scale);
        }
        for r in 0..n {
            let factor = a[r * n + col];
            if r == col || factor == 0 {
                continue;
            }
            for j in 0..n {
                a[r * n + j] = f.sub(a[r * n + j], f.mul(factor, a[col * n + j]));
                inv[r * n + j] = f.sub(inv[r * n + j], f.mul(factor, inv[col * n + j]));
            }
        }
    }
    Some(inv)
}

#[cfg(test)]
mod tests;
