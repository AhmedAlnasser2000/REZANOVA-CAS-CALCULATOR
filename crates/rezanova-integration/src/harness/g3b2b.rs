// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G3b2b's differential vectors (`tools/integration-port/vectors-g3b2.ts`): the recursive RDE's degree bound and
//! polynomial solutions, the homogeneous and parametric families, limited integration and their compact variants,
//! replayed on the flat tower and printed in the flat canonical form. A case where TypeScript reached the owner's
//! 3-minute ceiling (`stop:ceiling`) carries no inputs and is skipped.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::g3a::polynomial;
use super::g3b1::{certified, code, conditions_text, items, joined};
use super::{R, ctx, err, mismatch, q};
use crate::conditions::Conditions;
use crate::execution::Ctx;
use crate::poly::Poly;
use crate::tower::{Element, Tower};
use crate::tower_field::level_ring;
use crate::tower_rde::RdePair;
use crate::tower_rde_solve::{
    BasisMember, Family, bound_degree, solve_compact_limited, solve_compact_parametric, solve_homogeneous,
    solve_limited, solve_parametric, solve_polynomial,
};

fn member(c: &mut Ctx, t: &Tower, coefficients: &[crate::rational::Rational], value: &Element) -> R<String> {
    let cs = coefficients.iter().map(q).collect::<Vec<_>>().join(",");
    Ok(format!("{cs}|{}", t.text(c, value).map_err(err)?))
}

fn members(c: &mut Ctx, t: &Tower, ms: &[BasisMember]) -> R<String> {
    let mut out = Vec::with_capacity(ms.len());
    for m in ms {
        out.push(member(c, t, &m.coefficients, &m.value)?);
    }
    Ok(joined(out, ";"))
}

fn pairs(c: &mut Ctx, t: &Tower, ps: &[RdePair]) -> R<String> {
    let mut out = Vec::with_capacity(ps.len());
    for p in ps {
        out.push(member(c, t, &p.coefficients, &p.value)?);
    }
    Ok(joined(out, ";"))
}

fn family(c: &mut Ctx, t: &Tower, family: &Option<Family>, conditions: &Conditions) -> R<Vec<String>> {
    Ok(match family {
        None => alloc::vec![
            String::from("no-field-solution"),
            String::from("-"),
            String::from("-"),
            conditions_text(c, t, conditions)?,
        ],
        Some(f) => alloc::vec![
            String::from("solutions"),
            member(c, t, &f.particular.coefficients, &f.particular.value)?,
            pairs(c, t, &f.directions)?,
            conditions_text(c, t, conditions)?,
        ],
    })
}

pub(super) fn elements(c: &mut Ctx, t: &Tower, h: usize, text: &str) -> R<Vec<Element>> {
    let mut out = Vec::new();
    for e in items(text, ';') {
        out.push(t.parse(c, h, e).map_err(err)?);
    }
    Ok(out)
}

/// Polynomials `(…)` joined by `;`.
pub(super) fn polynomials(c: &mut Ctx, t: &Tower, h: usize, text: &str) -> R<Vec<Poly<Element>>> {
    let r = level_ring(t, h).map_err(err)?;
    let mut out = Vec::new();
    if text == "-" {
        return Ok(out);
    }
    for p in text.split(");(") {
        let cs = polynomial(
            c,
            t,
            h - 1,
            &format!("({})", p.trim_start_matches('(').trim_end_matches(')')),
        )?;
        out.push(r.make(c, cs).map_err(err)?);
    }
    Ok(out)
}

/// Runs one case: its outputs.
fn run(c: &mut Ctx, op: &str, f: &[&str]) -> R<Vec<String>> {
    let fields = match op {
        "spde" => 8,
        "deg" | "rde" | "crde" => 7,
        _ => 6,
    };
    if f.len() != fields {
        return Err(format!("{op} has {} inputs, not {fields}", f.len()));
    }
    let h: usize = f[0].parse().map_err(|_| "height")?;
    let t = certified(c, f[1], f[2], f[3])?;
    match op {
        "deg" | "spde" => {
            let mut ps = polynomials(c, &t, h, f[4])?;
            ps.extend(polynomials(c, &t, h, f[5])?);
            let (a, b) = (ps[0].clone(), ps[1].clone());
            let cs = polynomials(c, &t, h, f[6])?;
            if op == "deg" {
                let d = match bound_degree(c, &t, h, &a, &b, &cs) {
                    Ok(d) => d,
                    Err(e) => return Ok(alloc::vec![code(e)]),
                };
                let membership = d
                    .membership
                    .as_ref()
                    .map_or(String::from("-"), |m| String::from(if m.actual { "1" } else { "0" }));
                let limited = d.limited.as_ref().map_or(String::from("-"), |l| match &l.family {
                    None => String::from("none"),
                    Some(f) => q(&f.particular.coefficients[0]),
                });
                let hyper = d.hyper.as_ref().map_or(String::from("-"), |r| {
                    format!(
                        "{}@{}",
                        r.exponent.as_ref().map_or(String::from("-"), q),
                        u8::from(r.actual)
                    )
                });
                return Ok(alloc::vec![
                    d.baseline.to_string(),
                    d.bound.to_string(),
                    membership,
                    limited,
                    hyper
                ]);
            }
            let n: i64 = f[7].parse().map_err(|_| "degree")?;
            Ok(match solve_polynomial(c, &t, h, &a, &b, &cs, n) {
                Ok(basis) => alloc::vec![members(c, &t, &basis.basis)?],
                Err(e) => alloc::vec![code(e)],
            })
        }
        "lim" | "clim" => {
            let x = t.parse(c, h, f[4]).map_err(err)?;
            let gens = elements(c, &t, h, f[5])?;
            let l = if op == "lim" {
                solve_limited(c, &t, h, &x, &gens).map(|l| (*l).clone())
            } else {
                solve_compact_limited(c, &t, h, &x, &gens)
            };
            match l {
                Ok(l) => family(c, &t, &l.family, &l.conditions),
                Err(e) => Ok(alloc::vec![code(e)]),
            }
        }
        "rde" | "crde" => {
            let a = t.parse(c, h, f[4]).map_err(err)?;
            let b = t.parse(c, h, f[5]).map_err(err)?;
            let forcing = elements(c, &t, h, f[6])?;
            let p = if op == "rde" {
                solve_parametric(c, &t, h, &a, &b, &forcing).map(|p| (*p).clone())
            } else {
                solve_compact_parametric(c, &t, h, &a, &b, &forcing)
            };
            match p {
                Ok(p) => family(c, &t, &p.family, &p.conditions),
                Err(e) => Ok(alloc::vec![code(e)]),
            }
        }
        "hom" => {
            let a = t.parse(c, h, f[4]).map_err(err)?;
            let forcing = elements(c, &t, h, f[5])?;
            Ok(match solve_homogeneous(c, &t, h, &a, &forcing) {
                Ok(x) => alloc::vec![pairs(c, &t, &x.basis)?],
                Err(e) => alloc::vec![code(e)],
            })
        }
        _ => Err(format!("unknown vector operation {op}")),
    }
}

/// Replays `g3b2b.tsv`: the number of vectors checked, or the first mismatch.
pub fn replay_g3b2b(text: &str) -> R<usize> {
    let mut checked = 0;
    for (number, line) in text.lines().enumerate() {
        let fields: Vec<&str> = line.split('\t').collect();
        let arrow = fields
            .iter()
            .position(|f| *f == "=>")
            .ok_or_else(|| format!("vector {} has no =>", number + 1))?;
        let expected = &fields[arrow + 1..];
        if expected == ["stop:ceiling"] {
            continue;
        }
        let got = run(&mut ctx(), fields[0], &fields[1..arrow])
            .map_err(|e| format!("vector {} ({}): {e}", number + 1, fields[0]))?;
        if got != expected {
            return Err(mismatch(number + 1, fields[0], &got, expected));
        }
        checked += 1;
    }
    Ok(checked)
}
