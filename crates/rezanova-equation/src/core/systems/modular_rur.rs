//! W2e step 2 (spec §8.6 step 2; decisions 66, 79, 80): the quotient's linear algebra modulo word primes.
//!
//! For a zero-dimensional ideal I with normal set B (|B| = D), every quantity of the rational univariate
//! representation is a trace, and Tr(q) = τ·NF(q), where τⱼ = Tr(M_{bⱼ}) is the trace of the basis monomial bⱼ. So,
//! modulo a prime p, with e₁ the coordinates of 1:
//! - the multiplication matrices Mᵥ are sparse columns (a column is a unit vector unless xᵥ·bⱼ is on the border);
//! - τⱼ = Σᵢ (M_{bᵢ})ᵢⱼ, so τ = Σᵢ eᵢᵀ·M_{bᵢ}: one chain of row-vector products per basis monomial;
//! - the power sums Tr(tⁱ) = τ·M_tⁱ·e₁ (i ≤ D) give χ_t by Newton's identities. When χ_t mod p is square-free, so is
//!   χ_t over ℚ: t separates D distinct solutions and I is radical (shape position). Then f = χ_t, g₁ = f′, and
//!   gᵥ = Σᵢ Tr(xᵥ·tⁱ)·Σⱼ a_{i+j+1}Tʲ (Rouillier), with Tr(xᵥ·tⁱ) = (τᵀ·Mᵥ)·M_tⁱ·e₁;
//! - each coordinate's eliminant, the square-free part of χᵥ, is the minimal polynomial of the power sums
//!   Tr(xᵥᵏ) = τ·Mᵥᵏ·e₁ (k < 2D), found by Berlekamp–Massey. Primes where its degree drops are set aside.
//!
//! The images are rebuilt over ℚ by the Chinese remainder theorem and rational reconstruction (Monagan's maximal
//! quotient, with a running common denominator), and a rebuilt polynomial is kept once one more prime agrees.
//! Nothing rebuilt is trusted: `rur_check` proves it exactly, in the solver and again in the verifier. `None` sends
//! the caller to the route over ℚ: no separating form among the first few at two primes (the system may not be
//! radical, decision 80), or the exact checks still failing after three rounds of more primes.

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::QQ;
use crate::core::algebra::finite_field::fp_is_square_free;
use crate::core::algebra::integer::{iadd, igcd, imul, iquot, irem, isub};
use crate::core::algebra::modular::{inv_mod, word_prime};
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::rational::{Rational, rational};
use crate::core::execution::{Code, Ctx, EqError, Res};
use crate::core::representation::transform::RurClaim;
use crate::core::systems::groebner::{Poly, Term, reduce};
use crate::core::systems::rur_check::{eliminant_vanishes, prove_rur};
use crate::core::systems::zero_dim::{Quotient, key};

/// Separating forms tried (cᵥ = aᵛ for a = 0, 1, …) at each of two primes before the route over ℚ takes over.
const FORMS: u64 = 12;
/// A reconstruction is accepted only when some quotient of its Euclidean sequence exceeds 2^THRESHOLD_BITS.
const THRESHOLD_BITS: u64 = 20;
/// Rounds of more primes after a failed exact check, before the route over ℚ takes over.
const ROUNDS: usize = 3;

/// The multiplication matrices over ℚ as sparse columns: `cols[v][j]` lists the nonzero coordinates (i, c) of
/// NF(xᵥ·bⱼ), and `one` is the position of the monomial 1.
pub struct NormalColumns {
    /// The columns, by variable and basis monomial.
    pub cols: Vec<Vec<Vec<(usize, Rational)>>>,
    /// The position of 1 in the normal set.
    pub one: usize,
}

/// The sparse multiplication matrices of `q` over ℚ.
pub fn normal_columns(ctx: &mut Ctx, q: &Quotient) -> Res<NormalColumns> {
    let d = q.basis.len();
    let one = q.index.get(&key(&vec![0; q.n])).copied().unwrap_or(0);
    let mut cols = Vec::with_capacity(q.n);
    for v in 0..q.n {
        let mut per = Vec::with_capacity(d);
        for b in &q.basis {
            let mut e = b.clone();
            e[v] += 1;
            if let Some(&i) = q.index.get(&key(&e)) {
                ctx.tick(1)?;
                per.push(vec![(i, Rational::integer(BigInt::ONE))]);
                continue;
            }
            let c = Rational::integer(BigInt::ONE);
            let r = reduce(ctx, q.order, &[Term { e, c }], &q.g)?;
            let mut col = Vec::with_capacity(r.len());
            for t in r {
                let Some(&i) = q.index.get(&key(&t.e)) else {
                    return Err(EqError {
                        code: Code::VerificationFailed,
                        reason: "a normal form left the normal set",
                    });
                };
                col.push((i, t.c));
            }
            per.push(col);
        }
        cols.push(per);
    }
    Ok(NormalColumns { cols, one })
}

// ---- arithmetic modulo p ----

/// One multiplication matrix modulo p, as sparse columns.
pub(crate) type Columns = Vec<Vec<(usize, u64)>>;

/// W2e step 3: a supply of the multiplication matrices modulo successive primes, in the fixed order of `word_prime`.
pub(crate) trait ColumnSource {
    /// The next prime whose matrices exist, with them; `None` when the primes run out.
    fn next(&mut self, ctx: &mut Ctx) -> Res<Option<(u64, Vec<Columns>)>>;
}

/// The matrices over ℚ, reduced modulo each prime dividing no denominator.
struct RationalColumns<'a> {
    nc: &'a NormalColumns,
    index: usize,
}

impl ColumnSource for RationalColumns<'_> {
    fn next(&mut self, ctx: &mut Ctx) -> Res<Option<(u64, Vec<Columns>)>> {
        loop {
            let Some(p) = word_prime(ctx, self.index)? else {
                return Ok(None);
            };
            self.index += 1;
            if let Some(ms) = columns_mod(ctx, self.nc, p)? {
                return Ok(Some((p, ms)));
            }
        }
    }
}

fn residue(ctx: &mut Ctx, q: &Rational, p: u64) -> Res<Option<u64>> {
    ctx.tick(1 + (q.num.bit_len() + q.den.bit_len()) / 64)?;
    let den = q.den.rem_euclid_u64(p).unwrap_or(0);
    if den == 0 {
        return Ok(None);
    }
    let num = q.num.rem_euclid_u64(p).unwrap_or(0);
    Ok(Some(num * inv_mod(den, p)? % p))
}

/// The columns modulo p, or `None` when p divides a denominator.
fn columns_mod(ctx: &mut Ctx, nc: &NormalColumns, p: u64) -> Res<Option<Vec<Columns>>> {
    let mut out = Vec::with_capacity(nc.cols.len());
    for per in &nc.cols {
        let mut cols = Vec::with_capacity(per.len());
        for col in per {
            let mut c = Vec::with_capacity(col.len());
            for (i, x) in col {
                let Some(r) = residue(ctx, x, p)? else {
                    return Ok(None);
                };
                if r != 0 {
                    c.push((*i, r));
                }
            }
            cols.push(c);
        }
        out.push(cols);
    }
    Ok(Some(out))
}

/// y = M·x.
fn apply(ctx: &mut Ctx, m: &Columns, x: &[u64], p: u64) -> Res<Vec<u64>> {
    let mut y = vec![0u64; x.len()];
    let mut work = 1u64;
    for (j, col) in m.iter().enumerate() {
        let xj = x[j];
        if xj == 0 {
            continue;
        }
        work += col.len() as u64;
        for &(i, c) in col {
            y[i] = (y[i] + c * xj) % p;
        }
    }
    ctx.tick(work)?;
    Ok(y)
}

/// yᵀ = xᵀ·M.
fn apply_row(ctx: &mut Ctx, m: &Columns, x: &[u64], p: u64) -> Res<Vec<u64>> {
    let mut y = Vec::with_capacity(m.len());
    let mut work = 1u64;
    for col in m {
        work += col.len() as u64;
        let mut s = 0u64;
        for &(i, c) in col {
            s = (s + c * x[i]) % p;
        }
        y.push(s);
    }
    ctx.tick(work)?;
    Ok(y)
}

fn dot(ctx: &mut Ctx, a: &[u64], b: &[u64], p: u64) -> Res<u64> {
    ctx.tick(a.len() as u64)?;
    Ok(a.iter().zip(b).fold(0u64, |s, (x, y)| (s + x * y) % p))
}

/// Σᵥ cᵥ·Mᵥ, merged column by column.
fn combine(ctx: &mut Ctx, ms: &[Columns], cs: &[u64], p: u64) -> Res<Columns> {
    let d = ms[0].len();
    let mut acc = vec![0u64; d];
    let mut touched = Vec::new();
    let mut out = Vec::with_capacity(d);
    for j in 0..d {
        for (m, &c) in ms.iter().zip(cs) {
            if c == 0 {
                continue;
            }
            ctx.tick(m[j].len() as u64 + 1)?;
            for &(i, x) in &m[j] {
                if acc[i] == 0 {
                    touched.push(i);
                }
                acc[i] = (acc[i] + c * x) % p;
            }
        }
        touched.sort_unstable();
        let mut col = Vec::with_capacity(touched.len());
        for &i in &touched {
            if acc[i] != 0 {
                col.push((i, acc[i]));
            }
            acc[i] = 0;
        }
        touched.clear();
        out.push(col);
    }
    Ok(out)
}

/// τⱼ = Tr(M_{bⱼ}) = Σᵢ (eᵢᵀ·M_{bᵢ})ⱼ.
fn traces(ctx: &mut Ctx, ms: &[Columns], basis: &[Vec<u64>], p: u64) -> Res<Vec<u64>> {
    let d = basis.len();
    let mut tau = vec![0u64; d];
    for (i, b) in basis.iter().enumerate() {
        let mut row = vec![0u64; d];
        row[i] = 1;
        for (v, k) in b.iter().enumerate() {
            for _ in 0..*k {
                row = apply_row(ctx, &ms[v], &row, p)?;
            }
        }
        for (t, r) in tau.iter_mut().zip(&row) {
            *t = (*t + r) % p;
        }
        ctx.tick(d as u64)?;
    }
    Ok(tau)
}

/// The monic polynomial with power sums `s[1..=n]` (Newton's identities, p > n), ascending.
fn newton(ctx: &mut Ctx, s: &[u64], n: usize, p: u64) -> Res<Vec<u64>> {
    let mut e = vec![0u64; n + 1];
    e[0] = 1;
    for k in 1..=n {
        ctx.tick(k as u64)?;
        let mut acc = 0u64;
        for i in 1..=k {
            let term = e[k - i] * s[i] % p;
            acc = if i % 2 == 1 {
                (acc + term) % p
            } else {
                (acc + p - term) % p
            };
        }
        e[k] = acc * inv_mod(k as u64, p)? % p;
    }
    let mut a = vec![0u64; n + 1];
    for k in 0..=n {
        a[n - k] = if k % 2 == 0 { e[k] } else { (p - e[k]) % p };
    }
    Ok(a)
}

/// The minimal polynomial of a linearly recurrent sequence (Berlekamp–Massey), monic and ascending.
fn minimal_polynomial(ctx: &mut Ctx, s: &[u64], p: u64) -> Res<Vec<u64>> {
    let mut c = vec![1u64];
    let mut b = vec![1u64];
    let (mut l, mut m, mut last) = (0usize, 1usize, 1u64);
    for n in 0..s.len() {
        ctx.tick(l as u64 + 1)?;
        let mut delta = s[n];
        for i in 1..=l.min(c.len() - 1) {
            delta = (delta + c[i] * s[n - i]) % p;
        }
        if delta == 0 {
            m += 1;
            continue;
        }
        let coef = delta * inv_mod(last, p)? % p;
        let previous = c.clone();
        if c.len() < b.len() + m {
            c.resize(b.len() + m, 0);
        }
        for (i, x) in b.iter().enumerate() {
            c[i + m] = (c[i + m] + p - coef * x % p) % p;
        }
        if 2 * l <= n {
            l = n + 1 - l;
            b = previous;
            last = delta;
            m = 1;
        } else {
            m += 1;
        }
    }
    c.resize(l + 1, 0);
    Ok((0..=l).map(|j| c[l - j]).collect())
}

/// The images of one prime: f, the gᵥ (all variables), and the eliminants (the first `keep` variables).
struct Images {
    f: Vec<u64>,
    g: Vec<Vec<u64>>,
    eliminants: Vec<Vec<u64>>,
}

/// The separating element's image at p, or `None` when χ_t is not square-free modulo p.
#[allow(clippy::too_many_arguments)]
fn images(
    ctx: &mut Ctx,
    d: usize,
    ms: &[Columns],
    tau: &[u64],
    one: usize,
    cs: &[u64],
    keep: usize,
    p: u64,
) -> Res<Option<Images>> {
    let mt = combine(ctx, ms, cs, p)?;
    let mut rows = Vec::with_capacity(ms.len());
    for m in ms {
        rows.push(apply_row(ctx, m, tau, p)?);
    }
    let mut u = vec![0u64; d];
    u[one] = 1;
    let mut sums = vec![d as u64 % p];
    let mut tr = vec![Vec::with_capacity(d); ms.len()];
    for i in 0..d {
        if i > 0 {
            sums.push(dot(ctx, tau, &u, p)?);
        }
        for (v, row) in rows.iter().enumerate() {
            tr[v].push(dot(ctx, row, &u, p)?);
        }
        u = apply(ctx, &mt, &u, p)?;
    }
    sums.push(dot(ctx, tau, &u, p)?);
    let f = newton(ctx, &sums, d, p)?;
    if !fp_is_square_free(ctx, &f, p)? {
        return Ok(None);
    }
    let mut g = Vec::with_capacity(ms.len());
    for t in &tr {
        let mut out = vec![0u64; d];
        ctx.tick((d * d) as u64)?;
        for (i, ti) in t.iter().enumerate() {
            for (j, o) in out.iter_mut().enumerate().take(d - i) {
                *o = (*o + ti * f[i + j + 1]) % p;
            }
        }
        g.push(out);
    }
    let mut eliminants = Vec::with_capacity(keep);
    for m in &ms[..keep] {
        let mut y = vec![0u64; d];
        y[one] = 1;
        let mut s = Vec::with_capacity(2 * d);
        for k in 0..2 * d {
            s.push(if k == 0 { d as u64 % p } else { dot(ctx, tau, &y, p)? });
            if k + 1 < 2 * d {
                y = apply(ctx, m, &y, p)?;
            }
        }
        eliminants.push(minimal_polynomial(ctx, &s, p)?);
    }
    Ok(Some(Images { f, g, eliminants }))
}

// ---- rebuilding over ℚ ----

/// One polynomial's images, combined by the Chinese remainder theorem, and its last reconstruction.
struct Rebuild {
    modulus: BigInt,
    values: Vec<BigInt>,
    candidate: Option<Vec<Rational>>,
    agreed: bool,
    probe: usize,
}

impl Rebuild {
    fn new() -> Rebuild {
        Rebuild {
            modulus: BigInt::ONE,
            values: Vec::new(),
            candidate: None,
            agreed: false,
            probe: 0,
        }
    }

    fn reset(&mut self) {
        *self = Rebuild::new();
    }

    /// Takes one prime's image: checks a standing candidate against it, else combines it and tries to rebuild.
    fn take(&mut self, ctx: &mut Ctx, image: &[u64], p: u64) -> Res<()> {
        if self.agreed {
            return Ok(());
        }
        if self.values.len() != image.len() {
            self.reset();
            self.values = vec![BigInt::ZERO; image.len()];
        }
        if let Some(c) = &self.candidate {
            let mut same = true;
            for (x, r) in c.iter().zip(image) {
                if residue(ctx, x, p)? != Some(*r) {
                    same = false;
                    break;
                }
            }
            if same {
                self.agreed = true;
                return Ok(());
            }
            self.candidate = None;
        }
        let pb = BigInt::from(p);
        let mp = self.modulus.rem_euclid_u64(p).unwrap_or(0);
        let inverse = inv_mod(mp, p)?;
        for (x, &r) in self.values.iter_mut().zip(image) {
            let xr = x.rem_euclid_u64(p).unwrap_or(0);
            ctx.tick(1 + x.bit_len() / 64)?;
            let k = (r + p - xr) % p * inverse % p;
            if k != 0 {
                let step = imul(ctx, &self.modulus, &BigInt::from(k))?;
                *x = iadd(ctx, x, &step)?;
            }
        }
        self.modulus = imul(ctx, &self.modulus, &pb)?;
        self.candidate = self.reconstruct(ctx)?;
        Ok(())
    }

    /// Every coefficient over ℚ, or `None` while some coefficient does not reconstruct. The coefficient that failed
    /// last is tried first, alone, so a failing attempt costs one reconstruction.
    fn reconstruct(&mut self, ctx: &mut Ctx) -> Res<Option<Vec<Rational>>> {
        if self.values.is_empty() {
            return Ok(Some(Vec::new()));
        }
        if mqrr(ctx, &self.values[self.probe], &self.modulus)?.is_none() {
            return Ok(None);
        }
        let mut common = BigInt::ONE;
        let mut out = Vec::with_capacity(self.values.len());
        for (k, x) in self.values.iter().enumerate() {
            let scaled = imul(ctx, x, &common)?;
            let w = irem(ctx, &scaled, &self.modulus)?;
            let Some((n, d)) = mqrr(ctx, &w, &self.modulus)? else {
                self.probe = k;
                return Ok(None);
            };
            let den = imul(ctx, &d, &common)?;
            out.push(rational(ctx, n, den)?);
            common = imul(ctx, &common, &d)?;
        }
        Ok(Some(out))
    }
}

/// Monagan's maximal-quotient rational reconstruction of u mod m: the fraction n/d (d > 0, gcd 1) of the Euclidean
/// sequence of (m, u) that precedes its largest quotient, when that quotient exceeds 2^THRESHOLD_BITS.
fn mqrr(ctx: &mut Ctx, u: &BigInt, m: &BigInt) -> Res<Option<(BigInt, BigInt)>> {
    if u.is_zero() {
        return Ok(Some((BigInt::ZERO, BigInt::ONE)));
    }
    let threshold = BigInt::ONE.shl(THRESHOLD_BITS);
    let (mut r0, mut r1) = (m.clone(), u.clone());
    let (mut t0, mut t1) = (BigInt::ZERO, BigInt::ONE);
    let mut best: Option<(BigInt, BigInt, BigInt)> = None;
    while !r1.is_zero() {
        let q = iquot(ctx, &r0, &r1)?;
        if best.as_ref().is_none_or(|(b, _, _)| q > *b) {
            best = Some((q.clone(), r1.clone(), t1.clone()));
        }
        let qr = imul(ctx, &q, &r1)?;
        let r2 = isub(ctx, &r0, &qr)?;
        let qt = imul(ctx, &q, &t1)?;
        let t2 = isub(ctx, &t0, &qt)?;
        (r0, r1) = (r1, r2);
        (t0, t1) = (t1, t2);
    }
    let Some((q, n, d)) = best else {
        return Ok(None);
    };
    if q <= threshold || d.is_zero() {
        return Ok(None);
    }
    let (n, d) = if d.is_negative() { (-n, -d) } else { (n, d) };
    if !igcd(ctx, &n, &d)?.is_one() {
        return Ok(None);
    }
    Ok(Some((n, d)))
}

// ---- the route ----

/// The rational univariate representation of a radical system in shape position, rebuilt from primes and proven
/// exactly (`inputs` generate the ideal of `q`), or `None` for the route over ℚ.
pub fn modular_rur(ctx: &mut Ctx, q: &Quotient, inputs: &[Poly], keep: usize) -> Res<Option<RurClaim>> {
    let nc = normal_columns(ctx, q)?;
    modular_rur_from(ctx, q, &nc, inputs, keep)
}

/// `modular_rur` with the sparse columns already built.
pub fn modular_rur_from(
    ctx: &mut Ctx,
    q: &Quotient,
    nc: &NormalColumns,
    inputs: &[Poly],
    keep: usize,
) -> Res<Option<RurClaim>> {
    let d = q.basis.len();
    let mut source = RationalColumns { nc, index: 0 };
    let mut prove = |ctx: &mut Ctx, claim: &RurClaim| proven(ctx, claim, d, inputs, nc);
    rur_from_source(ctx, &q.basis, nc.one, q.n, &mut source, keep, &mut prove)
}

/// The representation rebuilt from the matrices that `source` gives modulo successive primes, over the normal set
/// `basis` (with 1 at `one`) of a `width`-variable system, kept once `prove` accepts it.
pub(crate) fn rur_from_source(
    ctx: &mut Ctx,
    basis: &[Vec<u64>],
    one: usize,
    width: usize,
    source: &mut dyn ColumnSource,
    keep: usize,
    prove: &mut dyn FnMut(&mut Ctx, &RurClaim) -> Res<bool>,
) -> Res<Option<RurClaim>> {
    let d = basis.len();
    if d == 0 {
        return Ok(None);
    }
    // The separating form: the first a whose χ_t is square-free at the first permissible prime, else at the second.
    let mut chosen = None;
    let mut tried_primes = 0;
    while chosen.is_none() && tried_primes < 2 {
        let Some((p, ms)) = source.next(ctx)? else {
            return Ok(None);
        };
        tried_primes += 1;
        let tau = traces(ctx, &ms, basis, p)?;
        for a in 0..FORMS {
            let cs: Vec<u64> = (0..width).map(|v| pow_mod(a, v as u64, p)).collect();
            if let Some(im) = images(ctx, d, &ms, &tau, one, &cs, keep, p)? {
                chosen = Some((a, p, im));
                break;
            }
        }
    }
    let Some((a, p0, first)) = chosen else {
        return Ok(None);
    };
    let mut cs_q = Vec::with_capacity(width);
    for v in 0..width {
        cs_q.push(Rational::integer(BigInt::from(a).pow(v as u64)));
    }
    let mut f = Rebuild::new();
    let mut g: Vec<Rebuild> = (0..width).map(|_| Rebuild::new()).collect();
    let mut eliminants: Vec<Rebuild> = (0..keep).map(|_| Rebuild::new()).collect();
    let mut degrees = vec![0usize; keep];
    let mut pending = Some((p0, first));
    let mut rounds = 0;
    loop {
        let (p, im) = match pending.take() {
            Some(x) => x,
            None => {
                let Some((p, ms)) = source.next(ctx)? else {
                    return Ok(None);
                };
                let cs: Vec<u64> = (0..width).map(|v| pow_mod(a, v as u64, p)).collect();
                let tau = traces(ctx, &ms, basis, p)?;
                match images(ctx, d, &ms, &tau, one, &cs, keep, p)? {
                    Some(im) => (p, im),
                    // χ_t is square-free over ℚ, so this prime divides its discriminant: set it aside.
                    None => continue,
                }
            }
        };
        f.take(ctx, &im.f, p)?;
        for (r, image) in g.iter_mut().zip(&im.g) {
            r.take(ctx, image, p)?;
        }
        for (v, image) in im.eliminants.iter().enumerate() {
            let degree = image.len() - 1;
            if degree > degrees[v] {
                degrees[v] = degree;
                eliminants[v].reset();
            }
            if degree == degrees[v] {
                eliminants[v].take(ctx, image, p)?;
            }
        }
        let all = f.agreed && g.iter().all(|r| r.agreed) && eliminants.iter().all(|r| r.agreed);
        if !all {
            continue;
        }
        let fq = poly::make::<QQ>(ctx, f.candidate.clone().unwrap_or_default())?;
        let mut gq = Vec::with_capacity(width);
        for r in &g {
            gq.push(poly::make::<QQ>(ctx, r.candidate.clone().unwrap_or_default())?);
        }
        let mut eq = Vec::with_capacity(keep);
        for r in &eliminants {
            eq.push(poly::make::<QQ>(ctx, r.candidate.clone().unwrap_or_default())?);
        }
        let claim = RurClaim {
            g1: poly::derivative::<QQ>(ctx, &fq)?,
            f: fq,
            g: gq,
            cs: cs_q.clone(),
            eliminants: eq,
            count: None,
        };
        if prove(ctx, &claim)? {
            return Ok(Some(claim));
        }
        rounds += 1;
        if rounds >= ROUNDS {
            return Ok(None);
        }
        for r in std::iter::once(&mut f).chain(g.iter_mut()).chain(eliminants.iter_mut()) {
            r.agreed = false;
            r.candidate = None;
        }
    }
}

/// The solver's own exact checks of a rebuilt claim (the verifier repeats them).
fn proven(ctx: &mut Ctx, claim: &RurClaim, d: usize, inputs: &[Poly], nc: &NormalColumns) -> Res<bool> {
    if prove_rur(ctx, claim, d, inputs)?.is_some() {
        return Ok(false);
    }
    for (v, chi) in claim.eliminants.iter().enumerate() {
        if !eliminant_vanishes(ctx, nc, v, chi)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn pow_mod(a: u64, e: u64, p: u64) -> u64 {
    let mut r = 1u64 % p;
    for _ in 0..e {
        r = r * (a % p) % p;
    }
    r
}

#[cfg(test)]
#[path = "modular_rur_tests.rs"]
mod tests;
