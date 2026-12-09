//! Recursive dense polynomials over ℤ for cylindrical algebraic decomposition (port of `cad/recursive.ts`;
//! the spike ported what projection and sign evaluation use, PORT2a the rest). A level-n polynomial lives in
//! ℤ[x₁…xₙ₋₁][xₙ]: level 0 is an integer, level n a vector of level-(n − 1) coefficients, ascending in xₙ and
//! trimmed (zero is empty). Gcds and resultants use the subresultant PRS with exact divisions.

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{iadd, iexact, igcd, imul, ipow};
use crate::core::algebra::rational::{Rational, rational};
use crate::core::execution::{Code, Ctx, Res, demand};
use crate::core::parameters::mpoly::{MPoly, exps};
use crate::core::representation::expression::{ExprId, ExpressionStore};

/// A recursive polynomial.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RPoly {
    /// Level 0.
    Int(BigInt),
    /// Level ≥ 1: ascending coefficients in the main variable.
    List(Vec<RPoly>),
}

impl RPoly {
    pub(crate) fn list(&self) -> &[RPoly] {
        match self {
            RPoly::List(v) => v,
            RPoly::Int(_) => &[],
        }
    }
    fn int(&self) -> &BigInt {
        match self {
            RPoly::Int(v) => v,
            RPoly::List(_) => panic!("level-0 value expected"),
        }
    }
    /// Canonical nested text, as TypeScript's output tree.
    pub fn tree_json(&self) -> String {
        match self {
            RPoly::Int(v) => format!("\"{v}\""),
            RPoly::List(v) => format!("[{}]", v.iter().map(RPoly::tree_json).collect::<Vec<_>>().join(",")),
        }
    }
}

/// Whether `a` is zero.
pub fn is_zero(a: &RPoly) -> bool {
    match a {
        RPoly::Int(v) => v.is_zero(),
        RPoly::List(v) => v.is_empty(),
    }
}

/// Zero at level n.
pub fn zero(n: usize) -> RPoly {
    if n == 0 {
        RPoly::Int(BigInt::ZERO)
    } else {
        RPoly::List(Vec::new())
    }
}

/// The constant `c` at level n.
pub fn constant(c: BigInt, n: usize) -> RPoly {
    let mut out = RPoly::Int(c.clone());
    for _ in 0..n {
        out = if c.is_zero() {
            RPoly::List(Vec::new())
        } else {
            RPoly::List(vec![out])
        };
    }
    out
}

fn trim(mut c: Vec<RPoly>) -> RPoly {
    while c.last().is_some_and(is_zero) {
        c.pop();
    }
    RPoly::List(c)
}

/// Degree in the main variable (−1 for zero); n ≥ 1.
pub fn degree(a: &RPoly) -> isize {
    a.list().len() as isize - 1
}

/// Leading coefficient in the main variable.
pub fn lc(a: &RPoly) -> RPoly {
    a.list()[a.list().len() - 1].clone()
}

fn coeff(a: &RPoly, i: usize, n: usize) -> RPoly {
    a.list().get(i).cloned().unwrap_or_else(|| zero(n - 1))
}

/// The variable `x_j` at level n (1 ≤ j ≤ n).
pub fn variable(j: usize, n: usize) -> RPoly {
    let mut out = RPoly::Int(BigInt::ONE);
    for i in 1..=n {
        out = RPoly::List(if i == j { vec![zero(i - 1), out] } else { vec![out] });
    }
    out
}

/// The lowest nonzero coefficient in xₙ (Lazard's trailing coefficient).
pub fn tc(a: &RPoly) -> RPoly {
    a.list()
        .iter()
        .find(|c| !is_zero(c))
        .cloned()
        .unwrap_or(RPoly::Int(BigInt::ZERO))
}

/// The coefficient of xₙ^i.
pub fn coefficient(a: &RPoly, i: usize, n: usize) -> RPoly {
    coeff(a, i, n)
}

/// Whether `a = b` (same level).
pub fn equal(a: &RPoly, b: &RPoly) -> bool {
    a == b
}

/// A canonical text key (equal polynomials of one level have equal keys).
pub fn key(a: &RPoly) -> String {
    match a {
        RPoly::Int(v) => v.to_string(),
        RPoly::List(v) => format!("[{}]", v.iter().map(key).collect::<Vec<_>>().join(",")),
    }
}

/// `a + b`.
pub fn add(ctx: &mut Ctx, a: &RPoly, b: &RPoly, n: usize) -> Res<RPoly> {
    if n == 0 {
        return Ok(RPoly::Int(iadd(ctx, a.int(), b.int())?));
    }
    if is_zero(a) {
        return Ok(b.clone());
    }
    if is_zero(b) {
        return Ok(a.clone());
    }
    let len = a.list().len().max(b.list().len());
    ctx.allocate(len as u64)?;
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        out.push(add(ctx, &coeff(a, i, n), &coeff(b, i, n), n - 1)?);
    }
    Ok(trim(out))
}

/// `a · c` for an integer c.
pub fn scale(ctx: &mut Ctx, a: &RPoly, c: &BigInt, n: usize) -> Res<RPoly> {
    if n == 0 {
        return Ok(RPoly::Int(imul(ctx, a.int(), c)?));
    }
    if c.is_zero() {
        return Ok(zero(n));
    }
    ctx.allocate(a.list().len() as u64)?;
    let mut out = Vec::with_capacity(a.list().len());
    for v in a.list() {
        out.push(scale(ctx, v, c, n - 1)?);
    }
    Ok(RPoly::List(out))
}

/// `−a`.
pub fn negate(ctx: &mut Ctx, a: &RPoly, n: usize) -> Res<RPoly> {
    scale(ctx, a, &BigInt::from(-1), n)
}

/// `a − b`.
pub fn subtract(ctx: &mut Ctx, a: &RPoly, b: &RPoly, n: usize) -> Res<RPoly> {
    let nb = negate(ctx, b, n)?;
    add(ctx, a, &nb, n)
}

/// `a · b`.
pub fn multiply(ctx: &mut Ctx, a: &RPoly, b: &RPoly, n: usize) -> Res<RPoly> {
    if n == 0 {
        return Ok(RPoly::Int(imul(ctx, a.int(), b.int())?));
    }
    if is_zero(a) || is_zero(b) {
        return Ok(zero(n));
    }
    let (x, y) = (a.list(), b.list());
    let mut out = vec![zero(n - 1); x.len() + y.len() - 1];
    ctx.allocate(out.len() as u64)?;
    for i in 0..x.len() {
        if is_zero(&x[i]) {
            continue;
        }
        for j in 0..y.len() {
            ctx.tick(1)?;
            if !is_zero(&y[j]) {
                let p = multiply(ctx, &x[i], &y[j], n - 1)?;
                out[i + j] = add(ctx, &out[i + j], &p, n - 1)?;
            }
        }
    }
    Ok(trim(out))
}

/// `a^e`.
pub fn power(ctx: &mut Ctx, a: &RPoly, e: u64, n: usize) -> Res<RPoly> {
    let mut out = constant(BigInt::ONE, n);
    let mut base = a.clone();
    let mut k = e;
    while k > 0 {
        if k & 1 == 1 {
            out = multiply(ctx, &out, &base, n)?;
        }
        if k > 1 {
            base = multiply(ctx, &base, &base, n)?;
        }
        k >>= 1;
    }
    Ok(out)
}

/// `a·xₙᵏ`.
fn shift(ctx: &mut Ctx, a: &RPoly, k: usize, n: usize) -> Res<RPoly> {
    if is_zero(a) || k == 0 {
        return Ok(a.clone());
    }
    ctx.allocate((a.list().len() + k) as u64)?;
    let mut out = vec![zero(n - 1); k];
    out.extend_from_slice(a.list());
    Ok(RPoly::List(out))
}

/// The exact quotient `a / b`; a failed division is `NonexactDivision`.
pub fn divide(ctx: &mut Ctx, a: &RPoly, b: &RPoly, n: usize) -> Res<RPoly> {
    demand(
        !is_zero(b),
        Code::DivisionByZero,
        "recursive polynomial division by zero",
    )?;
    if n == 0 {
        return Ok(RPoly::Int(iexact(ctx, a.int(), b.int())?));
    }
    if is_zero(a) {
        return Ok(a.clone());
    }
    let db = degree(b) as usize;
    let lb = lc(b);
    let mut r = a.list().to_vec();
    demand(r.len() > db, Code::NonexactDivision, "recursive exact division")?;
    let mut q = vec![zero(n - 1); r.len() - db];
    ctx.allocate(q.len() as u64)?;
    for k in (db..r.len()).rev() {
        ctx.tick(1)?;
        if is_zero(&r[k]) {
            continue;
        }
        let c = divide(ctx, &r[k], &lb, n - 1)?;
        for j in 0..=db {
            let p = multiply(ctx, &c, &b.list()[j], n - 1)?;
            r[k - db + j] = subtract(ctx, &r[k - db + j], &p, n - 1)?;
        }
        q[k - db] = c;
    }
    demand(
        r.iter().all(is_zero),
        Code::NonexactDivision,
        "recursive exact division",
    )?;
    Ok(trim(q))
}

/// The pseudo-remainder `lc(b)^(deg a − deg b + 1)·a mod b` in xₙ, `deg a ≥ deg b ≥ 0`.
pub fn pseudo_remainder(ctx: &mut Ctx, a: &RPoly, b: &RPoly, n: usize) -> Res<RPoly> {
    let db = degree(b);
    let lb = lc(b);
    let mut r = a.clone();
    let mut steps = 0i64;
    let target = degree(a) as i64 - db as i64 + 1;
    while !is_zero(&r) && degree(&r) >= db {
        ctx.tick(1)?;
        let rl = scale_by(ctx, &r, &lb, n)?;
        let bl = scale_by(ctx, b, &lc(&r), n)?;
        let shifted = shift(ctx, &bl, (degree(&r) - db) as usize, n)?;
        r = subtract(ctx, &rl, &shifted, n)?;
        steps += 1;
    }
    if steps < target {
        let pw = power(ctx, &lb, (target - steps) as u64, n - 1)?;
        scale_by(ctx, &r, &pw, n)
    } else {
        Ok(r)
    }
}

/// `a·c` for a level-(n − 1) polynomial `c` (coefficient-wise).
pub fn scale_by(ctx: &mut Ctx, a: &RPoly, c: &RPoly, n: usize) -> Res<RPoly> {
    if is_zero(c) {
        return Ok(zero(n));
    }
    ctx.allocate(a.list().len() as u64)?;
    let mut out = Vec::with_capacity(a.list().len());
    for v in a.list() {
        out.push(multiply(ctx, v, c, n - 1)?);
    }
    Ok(trim(out))
}

/// `a / c`, exactly, for a level-(n − 1) `c` dividing every coefficient.
pub fn divide_by(ctx: &mut Ctx, a: &RPoly, c: &RPoly, n: usize) -> Res<RPoly> {
    ctx.allocate(a.list().len() as u64)?;
    let mut out = Vec::with_capacity(a.list().len());
    for v in a.list() {
        out.push(divide(ctx, v, c, n - 1)?);
    }
    Ok(trim(out))
}

/// The leading integer of `a` (taken recursively down to level 0).
pub fn base_leading(a: &RPoly, n: usize) -> BigInt {
    let mut v = a.clone();
    for _ in 0..n {
        v = lc(&v);
    }
    v.int().clone()
}

/// The associate with a positive base leading coefficient.
pub fn positive(ctx: &mut Ctx, a: &RPoly, n: usize) -> Res<RPoly> {
    if !is_zero(a) && base_leading(a, n).is_negative() {
        negate(ctx, a, n)
    } else {
        Ok(a.clone())
    }
}

/// The gcd of the coefficients in xₙ (a positive level-(n − 1) polynomial); zero for zero.
pub fn content(ctx: &mut Ctx, a: &RPoly, n: usize) -> Res<RPoly> {
    let mut g = zero(n - 1);
    let one = constant(BigInt::ONE, n - 1);
    for c in a.list() {
        if is_zero(c) {
            continue;
        }
        g = gcd(ctx, &g, c, n - 1)?;
        if g == one {
            break;
        }
    }
    Ok(g)
}

/// The canonical primitive associate.
pub fn primitive(ctx: &mut Ctx, a: &RPoly, n: usize) -> Res<RPoly> {
    if n == 0 {
        return Ok(RPoly::Int(if is_zero(a) { BigInt::ZERO } else { BigInt::ONE }));
    }
    if is_zero(a) {
        return Ok(a.clone());
    }
    let c = content(ctx, a, n)?;
    let d = divide_by(ctx, a, &c, n)?;
    positive(ctx, &d, n)
}

fn next_h(ctx: &mut Ctx, h: &RPoly, g: &RPoly, delta: u64, n: usize) -> Res<RPoly> {
    match delta {
        0 => Ok(h.clone()),
        1 => Ok(g.clone()),
        _ => {
            let gd = power(ctx, g, delta, n)?;
            let hd = power(ctx, h, delta - 1, n)?;
            divide(ctx, &gd, &hd, n)
        }
    }
}

/// The gcd in ℤ[x₁…xₙ] with a positive base leading coefficient.
pub fn gcd(ctx: &mut Ctx, a: &RPoly, b: &RPoly, n: usize) -> Res<RPoly> {
    ctx.tick(1)?;
    if n == 0 {
        return Ok(RPoly::Int(igcd(ctx, a.int(), b.int())?));
    }
    if is_zero(a) {
        return positive(ctx, b, n);
    }
    if is_zero(b) {
        return positive(ctx, a, n);
    }
    let ca = content(ctx, a, n)?;
    let cb = content(ctx, b, n)?;
    let c = gcd(ctx, &ca, &cb, n - 1)?;
    let mut aa = primitive(ctx, a, n)?;
    let mut bb = primitive(ctx, b, n)?;
    if degree(&aa) < degree(&bb) {
        std::mem::swap(&mut aa, &mut bb);
    }
    let (mut g, mut h) = (constant(BigInt::ONE, n - 1), constant(BigInt::ONE, n - 1));
    loop {
        ctx.tick(1)?;
        if degree(&bb) == 0 {
            return Ok(RPoly::List(vec![c]));
        }
        let delta = (degree(&aa) - degree(&bb)) as u64;
        let r = pseudo_remainder(ctx, &aa, &bb, n)?;
        if is_zero(&r) {
            let pp = primitive(ctx, &bb, n)?;
            return scale_by(ctx, &pp, &c, n);
        }
        aa = bb;
        let hd = power(ctx, &h, delta, n - 1)?;
        let divisor = multiply(ctx, &g, &hd, n - 1)?;
        bb = divide_by(ctx, &r, &divisor, n)?;
        g = lc(&aa);
        h = next_h(ctx, &h, &g, delta, n - 1)?;
    }
}

/// The resultant in xₙ (level n − 1) by the subresultant PRS; zero when either input is zero.
pub fn resultant(ctx: &mut Ctx, a: &RPoly, b: &RPoly, n: usize) -> Res<RPoly> {
    if is_zero(a) || is_zero(b) {
        return Ok(zero(n - 1));
    }
    let (mut aa, mut bb) = (a.clone(), b.clone());
    let mut sign = BigInt::ONE;
    if degree(&aa) < degree(&bb) {
        std::mem::swap(&mut aa, &mut bb);
        if (degree(&aa) * degree(&bb)) % 2 == 1 {
            sign = -sign;
        }
    }
    let (da0, db0) = (degree(&aa) as u64, degree(&bb) as u64);
    if db0 == 0 {
        let pw = power(ctx, &lc(&bb), da0, n - 1)?;
        return scale(ctx, &pw, &sign, n - 1);
    }
    let ca = content(ctx, &aa, n)?;
    let cb = content(ctx, &bb, n)?;
    aa = divide_by(ctx, &aa, &ca, n)?;
    bb = divide_by(ctx, &bb, &cb, n)?;
    let pa = power(ctx, &ca, db0, n - 1)?;
    let pb = power(ctx, &cb, da0, n - 1)?;
    let t = multiply(ctx, &pa, &pb, n - 1)?;
    let (mut g, mut h) = (constant(BigInt::ONE, n - 1), constant(BigInt::ONE, n - 1));
    loop {
        ctx.tick(1)?;
        let (da, dbb) = (degree(&aa), degree(&bb));
        let delta = (da - dbb) as u64;
        if da % 2 == 1 && dbb % 2 == 1 {
            sign = -sign;
        }
        let r = pseudo_remainder(ctx, &aa, &bb, n)?;
        aa = bb;
        if is_zero(&r) {
            return Ok(zero(n - 1));
        }
        let hd = power(ctx, &h, delta, n - 1)?;
        let divisor = multiply(ctx, &g, &hd, n - 1)?;
        bb = divide_by(ctx, &r, &divisor, n)?;
        g = lc(&aa);
        h = next_h(ctx, &h, &g, delta, n - 1)?;
        if degree(&bb) == 0 {
            let da2 = degree(&aa) as u64;
            let top = power(ctx, &lc(&bb), da2, n - 1)?;
            let hp = power(ctx, &h, da2 - 1, n - 1)?;
            let last = divide(ctx, &top, &hp, n - 1)?;
            let tl = multiply(ctx, &t, &last, n - 1)?;
            return scale(ctx, &tl, &sign, n - 1);
        }
    }
}

/// `∂/∂xₙ`.
pub fn derivative(ctx: &mut Ctx, a: &RPoly, n: usize) -> Res<RPoly> {
    ctx.allocate(a.list().len() as u64)?;
    let mut out = Vec::new();
    for (i, c) in a.list().iter().enumerate().skip(1) {
        out.push(scale(ctx, c, &BigInt::from(i as u64), n - 1)?);
    }
    Ok(trim(out))
}

/// `∂/∂xⱼ` for `1 ≤ j ≤ n`.
pub fn derivative_in(ctx: &mut Ctx, a: &RPoly, n: usize, j: usize) -> Res<RPoly> {
    if j == n {
        return derivative(ctx, a, n);
    }
    ctx.allocate(a.list().len() as u64)?;
    let mut out = Vec::with_capacity(a.list().len());
    for c in a.list() {
        out.push(derivative_in(ctx, c, n - 1, j)?);
    }
    Ok(trim(out))
}

/// `a` divided by the gcd of its integer coefficients, with a positive base leading coefficient.
pub fn canonical(ctx: &mut Ctx, a: &RPoly, n: usize) -> Res<RPoly> {
    if is_zero(a) {
        return Ok(a.clone());
    }
    let mut g = BigInt::ZERO;
    for (_, c) in terms(a, n) {
        g = igcd(ctx, &g, &c)?;
        if g.is_one() {
            break;
        }
    }
    let s = if base_leading(a, n).is_negative() { -g } else { g };
    fn walk(ctx: &mut Ctx, v: &RPoly, k: usize, s: &BigInt) -> Res<RPoly> {
        if k == 0 {
            return Ok(RPoly::Int(iexact(ctx, v.int(), s)?));
        }
        let mut out = Vec::with_capacity(v.list().len());
        for c in v.list() {
            out.push(walk(ctx, c, k - 1, s)?);
        }
        Ok(RPoly::List(out))
    }
    walk(ctx, a, n, &s)
}

/// The discriminant in xₙ up to sign: res(a, ∂a/∂xₙ) / lc(a), for deg a ≥ 2.
pub fn discriminant(ctx: &mut Ctx, a: &RPoly, n: usize) -> Res<RPoly> {
    let d = derivative(ctx, a, n)?;
    let r = resultant(ctx, a, &d, n)?;
    divide(ctx, &r, &lc(a), n - 1)
}

/// Square-free part in xₙ of a primitive polynomial of positive degree (primitive, positive).
pub fn square_free(ctx: &mut Ctx, a: &RPoly, n: usize) -> Res<RPoly> {
    let d = derivative(ctx, a, n)?;
    let g = gcd(ctx, a, &d, n)?;
    let q = divide(ctx, a, &g, n)?;
    primitive(ctx, &q, n)
}

/// A square-free basis of pairwise coprime primitive polynomials of positive degree in xₙ whose products give the
/// square-free parts of the inputs' primitive parts (inputs primitive with positive degree).
pub fn coprime_basis(ctx: &mut Ctx, inputs: &[RPoly], n: usize) -> Res<Vec<RPoly>> {
    let mut basis: Vec<RPoly> = Vec::new();
    for input in inputs {
        let mut f = square_free(ctx, input, n)?;
        let mut i = 0;
        while i < basis.len() && degree(&f) > 0 {
            ctx.tick(1)?;
            let g = gcd(ctx, &f, &basis[i], n)?;
            if degree(&g) == 0 {
                i += 1;
                continue;
            }
            let q = divide(ctx, &basis[i], &g, n)?;
            let rest = primitive(ctx, &q, n)?;
            let pg = primitive(ctx, &g, n)?;
            let keep = degree(&rest) > 0;
            basis[i] = pg;
            if keep {
                basis.insert(i + 1, rest);
            }
            let fq = divide(ctx, &f, &g, n)?;
            f = primitive(ctx, &fq, n)?;
            i += if keep { 2 } else { 1 };
        }
        if degree(&f) > 0 {
            basis.push(f);
        }
    }
    Ok(basis)
}

/// The level of the highest variable `a` depends on (0 for a constant), and `a` at that level.
pub fn true_level(a: &RPoly, n: usize) -> (usize, RPoly) {
    let mut v = a.clone();
    let mut k = n;
    while k > 0 && degree(&v) <= 0 {
        v = if is_zero(&v) { zero(k - 1) } else { v.list()[0].clone() };
        k -= 1;
    }
    (k, v)
}

/// `a` of level m as a polynomial of level n ≥ m.
pub fn raise(a: &RPoly, m: usize, n: usize) -> RPoly {
    let mut v = a.clone();
    for k in m..n {
        v = if is_zero(&v) { zero(k + 1) } else { RPoly::List(vec![v]) };
    }
    v
}

/// Every level-m subpolynomial (the coefficients of `a` in the monomials of x_{m+1}…xₙ), m ≤ n.
pub fn coefficients_below(a: &RPoly, n: usize, m: usize) -> Vec<RPoly> {
    if n == m {
        return vec![a.clone()];
    }
    a.list().iter().flat_map(|c| coefficients_below(c, n - 1, m)).collect()
}

/// Degree per variable: `degs[j − 1] = deg_{xⱼ} a` (−1 where absent).
pub fn degrees(a: &RPoly, n: usize) -> Vec<isize> {
    fn walk(v: &RPoly, k: usize, out: &mut [isize]) {
        if k == 0 || is_zero(v) {
            return;
        }
        out[k - 1] = out[k - 1].max(degree(v));
        for c in v.list() {
            walk(c, k - 1, out);
        }
    }
    let mut out = vec![-1; n];
    walk(a, n, &mut out);
    out
}

/// Every term: exponent vector (index j − 1 for xⱼ) and integer coefficient.
pub fn terms(a: &RPoly, n: usize) -> Vec<(Vec<usize>, BigInt)> {
    fn walk(v: &RPoly, k: usize, exps: &mut Vec<usize>, out: &mut Vec<(Vec<usize>, BigInt)>) {
        if k == 0 {
            if !is_zero(v) {
                out.push((exps.clone(), v.int().clone()));
            }
            return;
        }
        for (i, c) in v.list().iter().enumerate() {
            exps[k - 1] = i;
            walk(c, k - 1, exps, out);
        }
        exps[k - 1] = 0;
    }
    let mut out = Vec::new();
    walk(a, n, &mut vec![0; n], &mut out);
    out
}

/// The polynomial of level n with the given terms.
pub fn from_terms(ctx: &mut Ctx, list: &[(Vec<usize>, BigInt)], n: usize) -> Res<RPoly> {
    let mut out = zero(n);
    for (exps, c) in list {
        ctx.tick(1)?;
        let mut m = RPoly::Int(c.clone());
        for k in 1..=n {
            m = if is_zero(&m) {
                zero(k)
            } else {
                let mut v = vec![zero(k - 1); exps[k - 1]];
                v.push(m);
                RPoly::List(v)
            };
        }
        out = add(ctx, &out, &m, n)?;
    }
    Ok(out)
}

/// `a` with `xⱼ` replaced by a rational `p/q`, scaled by `q^(deg_{xⱼ} a) > 0` so it stays integral.
pub fn substitute(ctx: &mut Ctx, a: &RPoly, n: usize, j: usize, q: &Rational) -> Res<RPoly> {
    let d = degrees(a, n)[j - 1].max(0) as u64;
    let mut powers = Vec::with_capacity(d as usize + 1);
    for i in 0..=d {
        let x = ipow(ctx, &q.num, i)?;
        let y = ipow(ctx, &q.den, d - i)?;
        powers.push(imul(ctx, &x, &y)?);
    }
    let mut list = Vec::new();
    for (exps, c) in terms(a, n) {
        let e = exps[j - 1];
        let mut exps2 = exps.clone();
        exps2[j - 1] = 0;
        list.push((exps2, imul(ctx, &c, &powers[e])?));
    }
    from_terms(ctx, &list, n)
}

/// `a` with its variables renumbered: variable xⱼ of `a` becomes x_{order[j − 1]} of the result (level m; 0 drops a
/// variable, which must not occur).
pub fn permute(ctx: &mut Ctx, a: &RPoly, n: usize, order: &[usize], m: usize) -> Res<RPoly> {
    let mut list = Vec::new();
    for (e, c) in terms(a, n) {
        let mut out = vec![0; m];
        for (i, d) in e.iter().enumerate() {
            if *d > 0 {
                demand(order[i] >= 1, Code::InvalidInput, "a dropped variable occurs")?;
                out[order[i] - 1] = *d;
            }
        }
        list.push((out, c));
    }
    from_terms(ctx, &list, m)
}

/// A sparse rational polynomial as an integer polynomial of level n, scaled by a positive integer (relation signs are
/// kept): variable `vars[i]` of `a` becomes x_{levels[i]} (levels[i] ≥ 1 for every variable that occurs).
pub fn from_mpoly(ctx: &mut Ctx, a: &MPoly, levels: &[usize], n: usize) -> Res<RPoly> {
    let mut den = BigInt::ONE;
    for c in a.terms.values() {
        let p = imul(ctx, &den, &c.den)?;
        let g = igcd(ctx, &den, &c.den)?;
        den = iexact(ctx, &p, &g)?;
    }
    let mut list = Vec::new();
    for (k, c) in a.terms.iter() {
        let mut e = vec![0; n];
        for (i, d) in exps(k).iter().enumerate() {
            if *d > 0 {
                demand(levels[i] >= 1, Code::InvalidInput, "a variable without a level")?;
                e[levels[i] - 1] = *d as usize;
            }
        }
        let q = iexact(ctx, &den, &c.den)?;
        list.push((e, imul(ctx, &c.num, &q)?));
    }
    from_terms(ctx, &list, n)
}

/// Σ c·x^e as an expression, with xⱼ named `names[j − 1]`.
pub fn to_expression(store: &mut ExpressionStore, a: &RPoly, n: usize, names: &[String]) -> Res<ExprId> {
    let mut parts = Vec::new();
    for (e, c) in terms(a, n) {
        let r = rational(&mut store.ctx, c, BigInt::ONE)?;
        let mut factors = vec![store.number(r)?];
        for (i, d) in e.iter().enumerate() {
            if *d != 0 {
                let s = store.symbol(&names[i])?;
                let di = store.integer(*d as i64)?;
                factors.push(store.pow(s, di)?);
            }
        }
        parts.push(store.mul(&factors)?);
    }
    if parts.is_empty() {
        store.integer(0)
    } else {
        store.add(&parts)
    }
}
