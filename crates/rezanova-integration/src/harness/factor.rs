// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G1's differential vectors (`tools/integration-port/vectors-factor-g1.ts`): the sparse helpers of
//! multivariate factorization, the modular ring, rational reconstruction, TypeScript's choice of a point, a prime
//! and the modular factors, and (G1b) the factors in TypeScript's order, replayed in Rust and printed as the
//! TypeScript exporter prints them.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use super::{R, ctx, mismatch};
use crate::execution::{Ctx, Error};
use crate::field::RationalField;
use crate::integer::iparse;
use crate::modular::{ModularRing, modular_divide, multiply_mod, rational_reconstruction, reduce};
use crate::multivariate::{Mv, MvRing, Term};
use crate::mv_factor::{choose, factor_certified_multivariate, factor_multivariate, verify_factored};
use crate::poly::PolyRing;
use crate::rational::Rational;
use crate::sparse::{
    SpecializationPoints, partial_degrees, shift, sparse_divide, sparse_primitive, sparse_square_free, specialize,
};

fn code(e: Error) -> String {
    format!("error:{}", e.code.name())
}

fn joined<T: ToString>(items: &[T], sep: &str, empty: &str) -> String {
    let parts: Vec<String> = items.iter().map(ToString::to_string).collect();
    if parts.is_empty() {
        empty.into()
    } else {
        parts.join(sep)
    }
}

fn q(v: &Rational) -> String {
    super::q(v)
}

fn integer(c: &mut Ctx, s: &str) -> R<BigInt> {
    iparse(c, s).map_err(|e| format!("integer {s}: {e}"))
}

fn rational(c: &mut Ctx, s: &str) -> R<Rational> {
    match s.split_once('/') {
        None => Ok(Rational::integer(integer(c, s)?)),
        Some((n, d)) => {
            let (n, d) = (integer(c, n)?, integer(c, d)?);
            Rational::new(c, &n, &d).map_err(|e| format!("rational {s}: {e}"))
        }
    }
}

/// `[c0 c1 …]`.
fn ints(c: &mut Ctx, s: &str) -> R<Vec<BigInt>> {
    let inner = s
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .ok_or_else(|| format!("integers {s}"))?;
    inner.split_whitespace().map(|t| integer(c, t)).collect()
}

fn show_ints<T: ToString>(cs: &[T]) -> String {
    format!("[{}]", joined(cs, " ", ""))
}

/// `a,b,…`, or `-` for the empty point.
fn point(c: &mut Ctx, s: &str) -> R<Vec<BigInt>> {
    if s == "-" {
        Ok(Vec::new())
    } else {
        s.split(',').map(|t| integer(c, t)).collect()
    }
}

/// `<p.q:c|…>`.
fn mv(c: &mut Ctx, ring: &MvRing<RationalField>, s: &str) -> R<Mv<Rational>> {
    let inner = s
        .strip_prefix('<')
        .and_then(|t| t.strip_suffix('>'))
        .ok_or_else(|| format!("polynomial {s}"))?;
    let mut terms = Vec::new();
    for term in inner.split('|').filter(|t| !t.is_empty()) {
        let (powers, coefficient) = term.split_once(':').ok_or_else(|| format!("term {term}"))?;
        let powers = if powers.is_empty() {
            Vec::new()
        } else {
            powers
                .split('.')
                .map(|n| n.parse::<u64>().map_err(|_| format!("exponent {n}")))
                .collect::<R<_>>()?
        };
        terms.push(Term {
            powers,
            coefficient: rational(c, coefficient)?,
        });
    }
    let p = ring.make(c, terms).map_err(|e| format!("polynomial {s}: {e}"))?;
    if show(&p) != s {
        return Err(format!("noncanonical polynomial {s}"));
    }
    Ok(p)
}

fn show(p: &Mv<Rational>) -> String {
    let terms: Vec<String> = p
        .terms()
        .iter()
        .map(|t| format!("{}:{}", joined(&t.powers, ".", ""), q(&t.coefficient)))
        .collect();
    format!("<{}>", terms.join("|"))
}

fn arity(s: &str) -> R<MvRing<RationalField>> {
    let n = s.parse::<usize>().map_err(|_| format!("arity {s}"))?;
    Ok(MvRing::new(RationalField, n))
}

fn run(c: &mut Ctx, op: &str, f: &[&str]) -> R<Vec<String>> {
    let need = |n: usize| {
        if f.len() == n {
            Ok(())
        } else {
            Err(format!("{op} takes {n} inputs"))
        }
    };
    Ok(match op {
        "points" => {
            need(2)?;
            let n: usize = f[0].parse().map_err(|_| "arity")?;
            let count: usize = f[1].parse().map_err(|_| "count")?;
            let mut walk = SpecializationPoints::new(n);
            let mut points = Vec::new();
            for _ in 0..count {
                let Some(p) = walk.next(c).map_err(super::err)? else {
                    break;
                };
                points.push(joined(&p, ",", "-"));
            }
            alloc::vec![points.join(";")]
        }
        "shift" => {
            need(3)?;
            let r = arity(f[0])?;
            let (p, at) = (mv(c, &r, f[1])?, point(c, f[2])?);
            match shift(c, &r, &p, &at) {
                Err(e) => alloc::vec![code(e)],
                Ok(s) => {
                    let degrees = partial_degrees(c, r.arity, &s).map_err(super::err)?;
                    let special = specialize(c, &r, &s).map_or_else(code, |v| show_ints(&v));
                    alloc::vec![show(&s), joined(&degrees, ",", ""), special]
                }
            }
        }
        "divide" => {
            need(3)?;
            let r = arity(f[0])?;
            let (a, b) = (mv(c, &r, f[1])?, mv(c, &r, f[2])?);
            match sparse_divide(c, &r, &a, &b) {
                Err(e) => alloc::vec![code(e)],
                Ok(d) => alloc::vec![show(&d.quotient), show(&d.remainder)],
            }
        }
        "squarefree" => {
            need(2)?;
            let r = arity(f[0])?;
            let p = mv(c, &r, f[1])?;
            match sparse_square_free(c, &r, &p) {
                Err(e) => alloc::vec![code(e)],
                Ok(d) => {
                    let parts: Vec<String> = d.components.iter().map(|(p, m)| format!("{}^{m}", show(p))).collect();
                    alloc::vec![q(&d.scalar), joined(&parts, ";", "-")]
                }
            }
        }
        "primitive" => {
            need(2)?;
            let r = arity(f[0])?;
            let p = mv(c, &r, f[1])?;
            match sparse_primitive(c, &r, &p) {
                Err(e) => alloc::vec![code(e)],
                Ok(s) => alloc::vec![show(&s.content), show(&s.primitive), q(&s.scale), show(&s.working)],
            }
        }
        "modular" => {
            need(4)?;
            let m = ModularRing::new(integer(c, f[0])?).map_err(super::err)?;
            let r = PolyRing::new(m, "z").map_err(super::err)?;
            let (a, b, g) = (ints(c, f[1])?, ints(c, f[2])?, ints(c, f[3])?);
            let (pa, pb, pg) = (
                reduce(c, &r, &a).map_err(super::err)?,
                reduce(c, &r, &b).map_err(super::err)?,
                reduce(c, &r, &g).map_err(super::err)?,
            );
            let mut out = match modular_divide(c, &r, &pa, &pb) {
                Err(e) => alloc::vec![code(e)],
                Ok(d) => alloc::vec![
                    show_ints(d.quotient.coefficients()),
                    show_ints(d.remainder.coefficients())
                ],
            };
            out.push(multiply_mod(c, &r, &pa, &pb, &pg).map_or_else(code, |p| show_ints(p.coefficients())));
            out.push(r.base.inverse(c, &a[0]).map_or_else(code, |v| v.to_string()));
            out
        }
        "reconstruct" => {
            need(2)?;
            let (residue, m) = (integer(c, f[0])?, integer(c, f[1])?);
            alloc::vec![match rational_reconstruction(c, &residue, &m) {
                Err(e) => code(e),
                Ok(None) => "none".into(),
                Ok(Some(v)) => q(&v),
            }]
        }
        "choose" => {
            need(2)?;
            let r = arity(f[0])?;
            let p = mv(c, &r, f[1])?;
            match choose(c, &r, &p) {
                Err(e) => alloc::vec![code(e)],
                Ok(choice) => {
                    let factors: Vec<String> = choice.modular.iter().map(|g| show_ints(g.coefficients())).collect();
                    alloc::vec![
                        joined(&choice.point, ",", "-"),
                        show(&choice.shifted),
                        choice.prime.to_string(),
                        factors.join(";")
                    ]
                }
            }
        }
        "mvfactor" => {
            need(2)?;
            let r = arity(f[0])?;
            let p = mv(c, &r, f[1])?;
            match factor_multivariate(c, &r, &p) {
                Err(e) => alloc::vec![code(e)],
                Ok(leaves) => alloc::vec![leaves.iter().map(show).collect::<Vec<_>>().join(";")],
            }
        }
        "mvstop" => {
            // TypeScript stops here; Rust must factor the input and its certificate must verify.
            need(2)?;
            let r = arity(f[0])?;
            let p = mv(c, &r, f[1])?;
            let claim = factor_certified_multivariate(c, &r, &p).map_err(super::err)?;
            verify_factored(c, &r, &p, &claim).map_err(super::err)?;
            alloc::vec!["typescript-stops".into()]
        }
        _ => return Err(format!("unknown vector operation {op}")),
    })
}

/// Replays `factor-g1.tsv`: the number of vectors checked, or the first mismatch.
pub fn replay_factor_g1(text: &str) -> R<usize> {
    let mut checked = 0;
    for (number, line) in text.lines().enumerate() {
        let fields: Vec<&str> = line.split('\t').collect();
        let arrow = fields
            .iter()
            .position(|f| *f == "=>")
            .ok_or_else(|| format!("vector {} has no =>", number + 1))?;
        let expected = &fields[arrow + 1..];
        let got = run(&mut ctx(), fields[0], &fields[1..arrow])
            .map_err(|e| format!("vector {} ({}): {e}", number + 1, fields[0]))?;
        if got != expected {
            return Err(mismatch(number + 1, fields[0], &got, expected));
        }
        checked += 1;
    }
    Ok(checked)
}
