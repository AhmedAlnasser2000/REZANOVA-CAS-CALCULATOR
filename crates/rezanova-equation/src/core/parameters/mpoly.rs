// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Sparse multivariate polynomials over ℚ in a fixed, ordered list of named variables (port of
//! `parameters/mpoly.ts`). A term is keyed by its exponent vector ("e₁,e₂,…"); zero coefficients are never stored,
//! and terms keep JavaScript `Map` order. Expressions convert to a fraction n/d without any cancellation.

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_add, r_inverse, r_multiply, r_negate, rational};
use crate::core::execution::{Code, Ctx, EqError, Res};
use crate::core::insertion::InsertionMap;
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};

/// A sparse polynomial.
#[derive(Clone, Debug)]
pub struct MPoly {
    /// The variables, in order.
    pub vars: Vec<String>,
    /// The terms by exponent key.
    pub terms: InsertionMap<String, Rational>,
}

/// The key of an exponent vector.
pub fn key(e: &[i64]) -> String {
    e.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}

/// The exponent vector of a key.
pub fn exps(k: &str) -> Vec<i64> {
    k.split(',').map(|x| x.parse().unwrap_or(0)).collect()
}

/// The constant c.
pub fn constant(vars: &[String], c: Rational) -> MPoly {
    let mut terms = InsertionMap::new();
    if !c.num.is_zero() {
        terms.insert(key(&vec![0; vars.len()]), c);
    }
    MPoly {
        vars: vars.to_vec(),
        terms,
    }
}

/// The variable `name`.
pub fn variable(ctx: &mut Ctx, vars: &[String], name: &str) -> Res<MPoly> {
    let mut terms = InsertionMap::new();
    let e: Vec<i64> = vars.iter().map(|v| i64::from(v == name)).collect();
    terms.insert(key(&e), rational(ctx, BigInt::ONE, BigInt::ONE)?);
    Ok(MPoly {
        vars: vars.to_vec(),
        terms,
    })
}

/// Whether a is zero.
pub fn is_zero(a: &MPoly) -> bool {
    a.terms.is_empty()
}

/// a + b.
pub fn add(ctx: &mut Ctx, a: &MPoly, b: &MPoly) -> Res<MPoly> {
    let mut t = a.terms.clone();
    for (k, c) in b.terms.iter() {
        ctx.tick(1)?;
        let s = match t.get(k) {
            Some(prior) => {
                let prior = prior.clone();
                r_add(ctx, &prior, c)?
            }
            None => c.clone(),
        };
        if s.num.is_zero() {
            t.remove(k);
        } else {
            t.insert(k.clone(), s);
        }
    }
    Ok(MPoly {
        vars: a.vars.clone(),
        terms: t,
    })
}

/// c·a.
pub fn scale(ctx: &mut Ctx, a: &MPoly, c: &Rational) -> Res<MPoly> {
    let mut terms = InsertionMap::new();
    if !c.num.is_zero() {
        for (k, v) in a.terms.iter() {
            terms.insert(k.clone(), r_multiply(ctx, v, c)?);
        }
    }
    Ok(MPoly {
        vars: a.vars.clone(),
        terms,
    })
}

/// −a.
pub fn negate(ctx: &mut Ctx, a: &MPoly) -> Res<MPoly> {
    let m = rational(ctx, BigInt::from(-1), BigInt::ONE)?;
    scale(ctx, a, &m)
}

/// a − b.
pub fn subtract(ctx: &mut Ctx, a: &MPoly, b: &MPoly) -> Res<MPoly> {
    let nb = negate(ctx, b)?;
    add(ctx, a, &nb)
}

/// a·b.
pub fn multiply(ctx: &mut Ctx, a: &MPoly, b: &MPoly) -> Res<MPoly> {
    let mut t: InsertionMap<String, Rational> = InsertionMap::new();
    ctx.allocate((a.terms.len() * b.terms.len()) as u64)?;
    for (ka, ca) in a.terms.iter() {
        let ea = exps(ka);
        for (kb, cb) in b.terms.iter() {
            ctx.tick(1)?;
            let eb = exps(kb);
            let k = key(&ea.iter().zip(&eb).map(|(x, y)| x + y).collect::<Vec<_>>());
            let prior = match t.get(&k) {
                Some(p) => p.clone(),
                None => rational(ctx, BigInt::ZERO, BigInt::ONE)?,
            };
            let prod = r_multiply(ctx, ca, cb)?;
            let s = r_add(ctx, &prior, &prod)?;
            if s.num.is_zero() {
                t.remove(&k);
            } else {
                t.insert(k, s);
            }
        }
    }
    Ok(MPoly {
        vars: a.vars.clone(),
        terms: t,
    })
}

/// aⁿ.
pub fn power(ctx: &mut Ctx, a: &MPoly, n: &BigInt) -> Res<MPoly> {
    let one = rational(ctx, BigInt::ONE, BigInt::ONE)?;
    let mut out = constant(&a.vars, one);
    let mut base = a.clone();
    let mut e = n.clone();
    while e.is_positive() {
        ctx.tick(1)?;
        if e.is_odd() {
            out = multiply(ctx, &out, &base)?;
        }
        e = e.shr_floor(1);
        if e.is_positive() {
            base = multiply(ctx, &base, &base)?;
        }
    }
    Ok(out)
}

/// Degree in the variable at position i (−1 for zero).
pub fn degree_in(a: &MPoly, i: usize) -> i64 {
    a.terms.keys().map(|k| exps(k)[i]).max().unwrap_or(-1)
}

/// Coefficients of a in the variable at position i (index = power), each a polynomial in the other variables.
pub fn coefficients_in(a: &MPoly, i: usize) -> Vec<MPoly> {
    let mut out: Vec<InsertionMap<String, Rational>> = Vec::new();
    for (k, c) in a.terms.iter() {
        let mut e = exps(k);
        let d = e[i] as usize;
        while out.len() <= d {
            out.push(InsertionMap::new());
        }
        e[i] = 0;
        out[d].insert(key(&e), c.clone());
    }
    out.into_iter()
        .map(|terms| MPoly {
            vars: a.vars.clone(),
            terms,
        })
        .collect()
}

/// a with the variable at position i replaced by a rational value.
pub fn substitute(ctx: &mut Ctx, a: &MPoly, i: usize, v: &Rational) -> Res<MPoly> {
    let mut t: InsertionMap<String, Rational> = InsertionMap::new();
    for (k, c) in a.terms.iter() {
        ctx.tick(1)?;
        let mut e = exps(k);
        let d = e[i];
        let mut f = c.clone();
        for _ in 0..d {
            f = r_multiply(ctx, &f, v)?;
        }
        e[i] = 0;
        let nk = key(&e);
        let prior = match t.get(&nk) {
            Some(p) => p.clone(),
            None => rational(ctx, BigInt::ZERO, BigInt::ONE)?,
        };
        let s = r_add(ctx, &prior, &f)?;
        if s.num.is_zero() {
            t.remove(&nk);
        } else {
            t.insert(nk, s);
        }
    }
    Ok(MPoly {
        vars: a.vars.clone(),
        terms: t,
    })
}

/// The single rational value of a polynomial without variables.
pub fn constant_value(ctx: &mut Ctx, a: &MPoly) -> Res<Rational> {
    let mut v = rational(ctx, BigInt::ZERO, BigInt::ONE)?;
    for (k, c) in a.terms.iter() {
        if exps(k).iter().any(|x| *x != 0) {
            return Err(EqError {
                code: Code::InvalidInput,
                reason: "not a constant",
            });
        }
        v = r_add(ctx, &v, c)?;
    }
    Ok(v)
}

/// The polynomial as an expression.
pub fn to_expression(store: &mut ExpressionStore, a: &MPoly) -> Res<ExprId> {
    let mut terms = Vec::new();
    for (k, c) in a.terms.iter() {
        let e = exps(k);
        let mut factors = vec![store.number(c.clone())?];
        for (i, d) in e.iter().enumerate() {
            if *d != 0 {
                let s = store.symbol(&a.vars[i])?;
                let di = store.integer(*d)?;
                factors.push(store.pow(s, di)?);
            }
        }
        terms.push(store.mul(&factors)?);
    }
    if terms.is_empty() {
        store.integer(0)
    } else {
        store.add(&terms)
    }
}

/// n/d over ℚ[vars].
#[derive(Clone, Debug)]
pub struct Fraction {
    /// Numerator.
    pub num: MPoly,
    /// Denominator.
    pub den: MPoly,
}

/// An expression as n/d over ℚ[vars] (explicit stack): numbers, the listed symbols, sums, products and integer
/// powers. Anything else (a function, a non-integer power, a constant such as π) gives None.
pub fn fraction_of(store: &mut ExpressionStore, id: ExprId, vars: &[String]) -> Res<Option<Fraction>> {
    let one_r = rational(&mut store.ctx, BigInt::ONE, BigInt::ONE)?;
    let one = constant(vars, one_r);
    let mut done: std::collections::BTreeMap<ExprId, Option<Fraction>> = std::collections::BTreeMap::new();
    for n in store.postorder(&[id])? {
        store.ctx.tick(1)?;
        let node = store.node(n).clone();
        let get =
            |done: &std::collections::BTreeMap<ExprId, Option<Fraction>>, c: &ExprId| done.get(c).cloned().flatten();
        let ctx = &mut store.ctx;
        let out = match &node {
            Node::Number(v) => Some(Fraction {
                num: constant(vars, v.clone()),
                den: one.clone(),
            }),
            Node::Symbol(name) => {
                if vars.contains(name) {
                    Some(Fraction {
                        num: variable(ctx, vars, name)?,
                        den: one.clone(),
                    })
                } else {
                    None
                }
            }
            Node::Add(args) => {
                let parts: Vec<Option<Fraction>> = args.iter().map(|a| get(&done, a)).collect();
                if parts.iter().any(Option::is_none) {
                    None
                } else {
                    let mut it = parts.into_iter().map(|p| p.expect("present"));
                    let mut x = it.next().expect("an argument");
                    for y in it {
                        let a = multiply(ctx, &x.num, &y.den)?;
                        let b = multiply(ctx, &y.num, &x.den)?;
                        x = Fraction {
                            num: add(ctx, &a, &b)?,
                            den: multiply(ctx, &x.den, &y.den)?,
                        };
                    }
                    Some(x)
                }
            }
            Node::Mul(args) => {
                let parts: Vec<Option<Fraction>> = args.iter().map(|a| get(&done, a)).collect();
                if parts.iter().any(Option::is_none) {
                    None
                } else {
                    let mut it = parts.into_iter().map(|p| p.expect("present"));
                    let mut x = it.next().expect("an argument");
                    for y in it {
                        x = Fraction {
                            num: multiply(ctx, &x.num, &y.num)?,
                            den: multiply(ctx, &x.den, &y.den)?,
                        };
                    }
                    Some(x)
                }
            }
            Node::Pow { base, exponent } => {
                let b = get(&done, base);
                let e = store.number_value(*exponent).cloned();
                let ctx = &mut store.ctx;
                match (b, e) {
                    (Some(b), Some(e)) if e.den.is_one() => {
                        let k = e.num.abs();
                        let (p, q) = if e.num.is_negative() {
                            (b.den, b.num)
                        } else {
                            (b.num, b.den)
                        };
                        if is_zero(&p) && e.num.is_negative() {
                            None
                        } else {
                            Some(Fraction {
                                num: power(ctx, &p, &k)?,
                                den: power(ctx, &q, &k)?,
                            })
                        }
                    }
                    _ => None,
                }
            }
            _ => None,
        };
        done.insert(n, out);
    }
    Ok(done.remove(&id).flatten())
}

/// −1.
pub fn minus_one(ctx: &mut Ctx) -> Res<Rational> {
    let one = rational(ctx, BigInt::ONE, BigInt::ONE)?;
    r_negate(ctx, &one)
}

/// a or −a, whichever has a positive coefficient on its lexicographically largest exponent vector.
pub fn positive_lead(ctx: &mut Ctx, a: &MPoly) -> Res<MPoly> {
    let mut best: Option<Vec<i64>> = None;
    let mut c: Option<Rational> = None;
    for (k, v) in a.terms.iter() {
        let e = exps(k);
        let take = match &best {
            None => true,
            Some(b) => match e.iter().zip(b).position(|(x, y)| x != y) {
                Some(i) => e[i] > b[i],
                None => false,
            },
        };
        if take {
            best = Some(e);
            c = Some(v.clone());
        }
    }
    match c {
        Some(c) if c.num.is_negative() => negate(ctx, a),
        _ => Ok(a.clone()),
    }
}

/// a = k · ∏ varsᵢ^eᵢ · rest: k > 0 the rational content and eᵢ each variable's smallest exponent. None for zero.
pub fn monomial_content(ctx: &mut Ctx, a: &MPoly) -> Res<Option<(Rational, Vec<i64>, MPoly)>> {
    if is_zero(a) {
        return Ok(None);
    }
    fn gcd(x: &BigInt, y: &BigInt) -> BigInt {
        if y.is_zero() { x.abs() } else { gcd(y, &(x % y)) }
    }
    let all: Vec<(Vec<i64>, Rational)> = a.terms.iter().map(|(k, c)| (exps(k), c.clone())).collect();
    let exponents: Vec<i64> = (0..a.vars.len())
        .map(|i| all.iter().map(|(e, _)| e[i]).min().unwrap_or(0))
        .collect();
    let mut num = BigInt::ZERO;
    let mut den = BigInt::ONE;
    for (_, c) in &all {
        ctx.tick(1)?;
        num = gcd(&num, &c.num);
        den = &(&den / &gcd(&den, &c.den)) * &c.den;
    }
    let k = rational(ctx, num, den)?;
    let inverse = r_inverse(ctx, &k)?;
    let mut rest = InsertionMap::new();
    for (e, c) in &all {
        let shifted: Vec<i64> = e.iter().zip(&exponents).map(|(x, m)| x - m).collect();
        rest.insert(key(&shifted), r_multiply(ctx, c, &inverse)?);
    }
    Ok(Some((
        k,
        exponents,
        MPoly {
            vars: a.vars.clone(),
            terms: rest,
        },
    )))
}

/// a · ∏ varsᵢ^eᵢ for non-negative exponents.
pub fn times_monomial(ctx: &mut Ctx, a: &MPoly, exponents: &[i64]) -> Res<MPoly> {
    let mut terms = InsertionMap::new();
    for (k, c) in a.terms.iter() {
        ctx.tick(1)?;
        let e: Vec<i64> = exps(k).iter().zip(exponents).map(|(x, y)| x + y).collect();
        terms.insert(key(&e), c.clone());
    }
    Ok(MPoly {
        vars: a.vars.clone(),
        terms,
    })
}
