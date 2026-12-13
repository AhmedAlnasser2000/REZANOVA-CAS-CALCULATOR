// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G2a's differential vectors (`tools/integration-port/vectors-g2a.ts`): the Q(x) building blocks (integer roots,
//! the ordered rational factorization, the RDE with its resonance, limited integration, the parametric RDE and the
//! logarithmic relations), replayed in Rust and printed as the TypeScript exporter prints them.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::{R, ctx, err, mismatch, parse, px, q, qx};
use crate::admission::{Qx, QxElement};
use crate::execution::{Ctx, Error};
use crate::field::RationalField;
use crate::integer_roots::positive_integer_roots;
use crate::limited::{LimitedPair, solve_limited};
use crate::log_relations::solve_log_relations;
use crate::mv_factor::factor_rational_ordered;
use crate::param_rde::{ParametricPair, solve_parametric_rde};
use crate::poly::{Poly, PolyRing};
use crate::rational::Rational;
use crate::rde::solve_rde;

fn code(e: Error) -> String {
    format!("error:{}", e.code.name())
}

fn joined(items: Vec<String>, sep: &str) -> String {
    if items.is_empty() {
        String::from("-")
    } else {
        items.join(sep)
    }
}

fn rationals(vs: &[Rational]) -> String {
    joined(vs.iter().map(q).collect(), ",")
}

fn show(e: &QxElement) -> String {
    format!("{}/{}", px(e.numerator()), px(e.denominator()))
}

fn poly(c: &mut Ctx, r: &PolyRing<RationalField>, text: &str) -> R<Poly<Rational>> {
    qx(c, r, &parse(text)?)
}

fn element(c: &mut Ctx, k: &Qx, text: &str) -> R<QxElement> {
    let (n, d) = text
        .split_once("]/[")
        .ok_or_else(|| format!("not an element of Q(x): {text}"))?;
    let n = poly(c, &k.ring, &format!("{n}]"))?;
    let d = poly(c, &k.ring, &format!("[{d}"))?;
    k.make(c, &n, &d).map_err(err)
}

fn elements(c: &mut Ctx, k: &Qx, text: &str) -> R<Vec<QxElement>> {
    if text == "-" {
        Ok(Vec::new())
    } else {
        text.split(';').map(|t| element(c, k, t)).collect()
    }
}

fn run(c: &mut Ctx, op: &str, f: &[&str]) -> R<Vec<String>> {
    let need = |n: usize| {
        if f.len() == n {
            Ok(())
        } else {
            Err(format!("{op} takes {n} inputs"))
        }
    };
    let k = Qx::new(PolyRing::new(RationalField, "x").map_err(err)?);
    let orders = PolyRing::new(RationalField, "m").map_err(err)?;
    Ok(match op {
        "introots" => {
            need(1)?;
            let p = poly(c, &orders, f[0])?;
            match positive_integer_roots(c, &orders, &p) {
                Err(e) => alloc::vec![code(e)],
                Ok(r) => alloc::vec![joined(r.roots.iter().map(|v| v.to_string()).collect(), ",")],
            }
        }
        "ratfactor" => {
            need(1)?;
            let p = poly(c, &k.ring, f[0])?;
            match factor_rational_ordered(c, &k.ring, &p) {
                Err(e) => alloc::vec![code(e)],
                Ok(None) => alloc::vec!["zero".to_string()],
                Ok(Some(r)) => {
                    let parts = r.factors.iter().map(|(g, m)| format!("{}^{m}", px(g))).collect();
                    alloc::vec![q(&r.unit), joined(parts, ";")]
                }
            }
        }
        "rde" => {
            need(2)?;
            let (a, b) = (element(c, &k, f[0])?, element(c, &k, f[1])?);
            match solve_rde(c, &k, &a, &b) {
                Err(e) => alloc::vec![code(e)],
                Ok(r) => {
                    let mut out = alloc::vec![px(&r.denominator), r.bound.to_string()];
                    match &r.particular {
                        None => out.push("no-rational-solution".to_string()),
                        Some(y) => {
                            out.push("solutions".to_string());
                            out.push(show(y));
                            out.push(joined(r.homogeneous.iter().map(show).collect(), ";"));
                        }
                    }
                    out
                }
            }
        }
        "limited" => {
            need(2)?;
            let (g, gens) = (element(c, &k, f[0])?, elements(c, &k, f[1])?);
            let pair = |p: &LimitedPair| format!("{}|{}", rationals(&p.coefficients), show(&p.primitive));
            match solve_limited(c, &k, &g, &gens) {
                Err(e) => alloc::vec![code(e)],
                Ok(r) => match &r.family {
                    None => alloc::vec!["no-rational-solution".to_string()],
                    Some((p, d)) => alloc::vec![
                        "solutions".to_string(),
                        pair(p),
                        joined(d.iter().map(pair).collect(), ";")
                    ],
                },
            }
        }
        "paramrde" => {
            need(3)?;
            let (a, b, forcing) = (element(c, &k, f[0])?, element(c, &k, f[1])?, elements(c, &k, f[2])?);
            let pair = |p: &ParametricPair| format!("{}|{}", rationals(&p.coefficients), show(&p.value));
            match solve_parametric_rde(c, &k, &a, &b, &forcing) {
                Err(e) => alloc::vec![code(e)],
                Ok(r) => {
                    let mut out = alloc::vec![px(&r.denominator), r.bound.to_string()];
                    match &r.family {
                        None => out.push("no-field-solution".to_string()),
                        Some((p, d)) => {
                            out.push("solutions".to_string());
                            out.push(pair(p));
                            out.push(joined(d.iter().map(pair).collect(), ";"));
                        }
                    }
                    out
                }
            }
        }
        "logrel" => {
            need(1)?;
            let inputs = elements(c, &k, f[0])?;
            match solve_log_relations(c, &k, &inputs) {
                Err(e) => alloc::vec![code(e)],
                Ok(r) => {
                    let basis = r
                        .basis
                        .iter()
                        .map(|b| {
                            let powers = joined(b.powers.iter().map(|v| v.to_string()).collect(), ",");
                            format!(
                                "{}|{}|{}|{powers}",
                                rationals(&b.coefficients),
                                rationals(&b.valuations),
                                b.index
                            )
                        })
                        .collect();
                    let independence = r.independence.iter().map(|v| rationals(v)).collect();
                    alloc::vec![
                        joined(r.factors.iter().map(px).collect(), ";"),
                        joined(basis, ";"),
                        joined(independence, ";")
                    ]
                }
            }
        }
        _ => return Err(format!("unknown vector operation {op}")),
    })
}

/// Replays `g2a.tsv`: the number of vectors checked, or the first mismatch.
pub fn replay_g2a(text: &str) -> R<usize> {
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
