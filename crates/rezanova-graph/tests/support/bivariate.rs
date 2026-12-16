// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The X1c referee (X1c plan, Verification): values in two variables from one variable. At integer points `x₀` where
//! both leading coefficients in `y` are nonzero, BPR's Prop. 8.48 makes every subresultant of the specialisations the
//! specialisation of the subresultant, so the X1b referee ([`super::bezout`]) gives the values there and exact
//! interpolation over Q (Newton's divided differences in fractions) gives the polynomial in `x`, with more points than
//! BPR's Prop. 8.45 degree bound `d·(m + n − 2j)`. To check this referee itself on small cases, the resultant comes also
//! from the Sylvester matrix over Z[x] by Bareiss's elimination with exact division of polynomials. Nothing here uses the
//! `exact` module.

use rezanova_bigint::BigInt;

use super::bezout::{resultant_by_definition, signed_chain, signed_subresultant_by_definition};

/// A polynomial in two variables: the coefficients of `y^j`, each lowest first in `x`.
pub type Bi = Vec<Vec<BigInt>>;

fn trimmed(mut a: Vec<BigInt>) -> Vec<BigInt> {
    while a.last().is_some_and(BigInt::is_zero) {
        a.pop();
    }
    a
}

fn eval(c: &[BigInt], x: i64) -> BigInt {
    let x = BigInt::from(x);
    c.iter().rev().fold(BigInt::ZERO, |acc, v| &(&acc * &x) + v)
}

/// `F(x₀, y)` with the formal degree kept (not trimmed).
pub fn specialize(f: &Bi, x0: i64) -> Vec<BigInt> {
    f.iter().map(|c| eval(c, x0)).collect()
}

fn degree_x(f: &Bi) -> usize {
    f.iter().map(|c| c.len().saturating_sub(1)).max().unwrap_or(0)
}

/// A fraction in lowest terms with a positive denominator.
#[derive(Clone, Debug)]
struct Frac {
    n: BigInt,
    d: BigInt,
}

impl Frac {
    fn int(n: BigInt) -> Frac {
        Frac { n, d: BigInt::ONE }
    }
    fn new(n: BigInt, d: BigInt) -> Frac {
        let g = n.gcd(&d);
        let (mut n, mut d) = (n.div_exact(&g).expect("gcd"), d.div_exact(&g).expect("gcd"));
        if d.is_negative() {
            n = -n;
            d = -d;
        }
        Frac { n, d }
    }
    fn sub(&self, o: &Frac) -> Frac {
        Frac::new(&(&self.n * &o.d) - &(&o.n * &self.d), &self.d * &o.d)
    }
    fn add(&self, o: &Frac) -> Frac {
        Frac::new(&(&self.n * &o.d) + &(&o.n * &self.d), &self.d * &o.d)
    }
    fn mul(&self, o: &Frac) -> Frac {
        Frac::new(&self.n * &o.n, &self.d * &o.d)
    }
    fn div_int(&self, k: i64) -> Frac {
        Frac::new(self.n.clone(), &self.d * &BigInt::from(k))
    }
}

/// The polynomial of degree `< nodes.len()` through `(nodes[i], values[i])`, which must have integer coefficients.
pub fn interpolate(nodes: &[i64], values: &[BigInt]) -> Vec<BigInt> {
    let n = nodes.len();
    let mut dd: Vec<Frac> = values.iter().cloned().map(Frac::int).collect();
    for k in 1..n {
        for i in (k..n).rev() {
            dd[i] = dd[i].sub(&dd[i - 1]).div_int(nodes[i] - nodes[i - k]);
        }
    }
    // Newton form to monomials: p = dd[n−1]; p = p·(x − x_i) + dd[i]
    let mut p: Vec<Frac> = vec![dd[n - 1].clone()];
    for i in (0..n - 1).rev() {
        let mut q = vec![Frac::int(BigInt::ZERO); p.len() + 1];
        for (k, c) in p.iter().enumerate() {
            q[k + 1] = q[k + 1].add(c);
            q[k] = q[k].sub(&c.mul(&Frac::int(BigInt::from(nodes[i]))));
        }
        q[0] = q[0].add(&dd[i]);
        p = q;
    }
    trimmed(
        p.into_iter()
            .map(|c| {
                assert!(c.d.is_one(), "an integer polynomial");
                c.n
            })
            .collect(),
    )
}

/// `count` integer points `0, 1, −1, 2, −2, …` at which none of `leads` vanishes.
fn nodes(leads: &[&[BigInt]], count: usize) -> Vec<i64> {
    let mut out = Vec::with_capacity(count);
    let mut k = 0i64;
    while out.len() < count {
        let x = if k % 2 == 0 { k / 2 } else { -(k + 1) / 2 };
        k += 1;
        if leads.iter().all(|c| !eval(c, x).is_zero()) {
            out.push(x);
        }
    }
    out
}

/// `Res_y(F, G)` (nonzero, `y`-degrees at least 1).
pub fn resultant_y(f: &Bi, g: &Bi) -> Vec<BigInt> {
    let (m, n) = (f.len() - 1, g.len() - 1);
    let k = (m + n) * degree_x(f).max(degree_x(g)) + 1;
    let xs = nodes(&[&f[m], &g[n]], k + 1);
    let values: Vec<BigInt> = xs
        .iter()
        .map(|&x| resultant_by_definition(&specialize(f, x), &specialize(g, x)))
        .collect();
    interpolate(&xs, &values)
}

/// BPR's signed `sResP_j(P, Q)`, `j = 0 ..= n`, each in two variables, for `deg_y P = m > deg_y Q = n ≥ 1`.
pub fn signed_chain_y(p: &Bi, q: &Bi) -> Vec<Bi> {
    let (m, n) = (p.len() - 1, q.len() - 1);
    let k = (m + n) * degree_x(p).max(degree_x(q)) + 1;
    let xs = nodes(&[&p[m], &q[n]], k + 1);
    let chains: Vec<Vec<Vec<BigInt>>> = xs
        .iter()
        .map(|&x| signed_chain(&specialize(p, x), &specialize(q, x)))
        .collect();
    (0..=n)
        .map(|j| {
            let mut s: Bi = (0..=j)
                .map(|i| {
                    let v: Vec<BigInt> = chains
                        .iter()
                        .map(|c| c[j].get(i).cloned().unwrap_or(BigInt::ZERO))
                        .collect();
                    interpolate(&xs, &v)
                })
                .collect();
            while s.last().is_some_and(Vec::is_empty) {
                s.pop();
            }
            s
        })
        .collect()
}

/// BPR's signed `sResP_j(P, Q)` by its definition at each point (the Sylvester–Habicht determinants), interpolated: a
/// second referee for small cases.
pub fn signed_subresultant_y_by_definition(p: &Bi, q: &Bi, j: usize) -> Bi {
    let (m, n) = (p.len() - 1, q.len() - 1);
    let k = (m + n) * degree_x(p).max(degree_x(q)) + 1;
    let xs = nodes(&[&p[m], &q[n]], k + 1);
    let vals: Vec<Vec<BigInt>> = xs
        .iter()
        .map(|&x| signed_subresultant_by_definition(&trimmed(specialize(p, x)), &trimmed(specialize(q, x)), j))
        .collect();
    let mut s: Bi = (0..=j)
        .map(|i| {
            interpolate(
                &xs,
                &vals
                    .iter()
                    .map(|v| v.get(i).cloned().unwrap_or(BigInt::ZERO))
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    while s.last().is_some_and(Vec::is_empty) {
        s.pop();
    }
    s
}

fn pmul(a: &[BigInt], b: &[BigInt]) -> Vec<BigInt> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut r = vec![BigInt::ZERO; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            r[i + j] = &r[i + j] + &(x * y);
        }
    }
    trimmed(r)
}

fn psub(a: &[BigInt], b: &[BigInt]) -> Vec<BigInt> {
    let n = a.len().max(b.len());
    trimmed(
        (0..n)
            .map(|i| {
                let x = a.get(i).cloned().unwrap_or(BigInt::ZERO);
                let y = b.get(i).cloned().unwrap_or(BigInt::ZERO);
                &x - &y
            })
            .collect(),
    )
}

fn pdiv_exact(a: &[BigInt], b: &[BigInt]) -> Vec<BigInt> {
    if a.is_empty() {
        return Vec::new();
    }
    let (m, n) = (a.len() - 1, b.len() - 1);
    let mut r = a.to_vec();
    let mut q = vec![BigInt::ZERO; m - n + 1];
    for k in (0..=m - n).rev() {
        let c = r[k + n].div_exact(&b[n]).expect("Bareiss divides exactly");
        for (i, y) in b.iter().enumerate() {
            r[k + i] = &r[k + i] - &(&c * y);
        }
        q[k] = c;
    }
    assert!(r.iter().all(BigInt::is_zero), "Bareiss divides exactly");
    trimmed(q)
}

/// `Res_y(F, G)` from the Sylvester matrix over Z[x] (rows `y^{n−1}F … F, y^{m−1}G … G`), by Bareiss's elimination with
/// row exchanges and exact division in Z[x].
pub fn resultant_y_by_definition(f: &Bi, g: &Bi) -> Vec<BigInt> {
    let (m, n) = (f.len() - 1, g.len() - 1);
    let w = m + n;
    let row = |c: &Bi, s: usize| -> Vec<Vec<BigInt>> {
        let d = c.len() - 1;
        (0..w)
            .map(|col| {
                let e = w - 1 - col; // the power of y of this column
                e.checked_sub(s)
                    .filter(|&k| k <= d)
                    .map(|k| c[k].clone())
                    .unwrap_or_default()
            })
            .collect()
    };
    let mut mm: Vec<Vec<Vec<BigInt>>> = (0..n)
        .rev()
        .map(|s| row(f, s))
        .chain((0..m).rev().map(|s| row(g, s)))
        .collect();
    let (mut negative, mut prev) = (false, vec![BigInt::ONE]);
    for k in 0..w - 1 {
        if mm[k][k].is_empty() {
            let Some(r) = (k + 1..w).find(|&r| !mm[r][k].is_empty()) else {
                return Vec::new();
            };
            mm.swap(k, r);
            negative = !negative;
        }
        for i in k + 1..w {
            for j in k + 1..w {
                let v = psub(&pmul(&mm[i][j], &mm[k][k]), &pmul(&mm[i][k], &mm[k][j]));
                mm[i][j] = pdiv_exact(&v, &prev);
            }
        }
        prev = mm[k][k].clone();
    }
    let d = mm[w - 1][w - 1].clone();
    if negative { d.iter().map(|x| -x).collect() } else { d }
}
