// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G3b2a's differential vectors (`tools/integration-port/vectors-g3b2.ts`): the recursive RDE's weak
//! normalization, universal denominator and polynomial equation, replayed on the flat tower and printed in the flat
//! canonical form. A case where TypeScript reached the owner's 3-minute ceiling (`stop:ceiling`) carries no inputs and is
//! skipped.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::g3a::{polynomial, show_polynomial};
use super::g3b1::{certified, code, items, joined};
use super::{R, ctx, err, mismatch, q};
use crate::execution::Ctx;
use crate::poly::Poly;
use crate::tower::{Element, Tower};
use crate::tower_field::level_ring;
use crate::tower_rde::{PoleKind, bound_denominator, normalize_rde, polynomial_equation};

fn order<T: ToString>(o: &Option<T>) -> String {
    o.as_ref().map_or(String::from("-"), ToString::to_string)
}

fn poly_text(c: &mut Ctx, t: &Tower, p: &Poly<Element>) -> R<String> {
    show_polynomial(c, t, p.coefficients())
}

fn elements(c: &mut Ctx, t: &Tower, es: &[Element]) -> R<String> {
    let mut out = Vec::with_capacity(es.len());
    for e in es {
        out.push(t.text(c, e).map_err(err)?);
    }
    Ok(joined(out, ";"))
}

/// Runs one case: its outputs.
fn run(c: &mut Ctx, op: &str, f: &[&str]) -> R<Vec<String>> {
    let fields = if op == "eq" { 7 } else { 6 };
    if f.len() != fields {
        return Err(format!("{op} has {} inputs, not {fields}", f.len()));
    }
    let h: usize = f[0].parse().map_err(|_| "height")?;
    let t = certified(c, f[1], f[2], f[3])?;
    let a = t.parse(c, h, f[4]).map_err(err)?;
    let mut forcing = Vec::new();
    for e in items(f[5], ';') {
        forcing.push(t.parse(c, h, e).map_err(err)?);
    }
    match op {
        "norm" => {
            let n = match normalize_rde(c, &t, h, &a, &forcing) {
                Ok(n) => n,
                Err(e) => return Ok(alloc::vec![code(e)]),
            };
            let mut poles = Vec::with_capacity(n.poles.len());
            for p in &n.poles {
                let positive = p.resonance.as_ref().and_then(|r| r.positive.clone());
                poles.push(format!(
                    "{}|{}|{}",
                    poly_text(c, &t, &p.factor)?,
                    order(&p.valuation.order),
                    order(&positive)
                ));
            }
            Ok(alloc::vec![
                joined(poles, ";"),
                t.text(c, &n.gauge).map_err(err)?,
                t.text(c, &n.coefficient).map_err(err)?,
                elements(c, &t, &n.forcing)?,
            ])
        }
        "den" => {
            let d = match bound_denominator(c, &t, h, &a, &forcing) {
                Ok(d) => d,
                Err(e) => return Ok(alloc::vec![code(e)]),
            };
            let mut poles = Vec::with_capacity(d.poles.len());
            for p in &d.poles {
                let kind = if p.kind == PoleKind::Normal { "n" } else { "s" };
                let orders = p.forcing.iter().map(|v| order(&v.order)).collect::<Vec<_>>().join(",");
                let positive = p.residue.as_ref().and_then(|r| r.positive.clone());
                let special = p.special.as_ref().map_or(String::from("-"), |s| {
                    format!(
                        "{}@{}",
                        s.exponent.as_ref().map_or(String::from("-"), q),
                        u8::from(s.actual)
                    )
                });
                poles.push(format!(
                    "{}|{kind}|{}|{orders}|{}|{}|{special}",
                    poly_text(c, &t, &p.factor)?,
                    order(&p.coefficient.order),
                    p.bound,
                    order(&positive)
                ));
            }
            Ok(alloc::vec![joined(poles, ";"), poly_text(c, &t, &d.denominator)?])
        }
        "eq" => {
            let r = level_ring(&t, h).map_err(err)?;
            let cs = polynomial(c, &t, h - 1, f[6])?;
            let u = r.make(c, cs).map_err(err)?;
            let e = match polynomial_equation(c, &t, h, &a, &forcing, &u) {
                Ok(e) => e,
                Err(e) => return Ok(alloc::vec![code(e)]),
            };
            let mut cs = Vec::with_capacity(e.c.len());
            for p in &e.c {
                cs.push(poly_text(c, &t, p)?);
            }
            Ok(alloc::vec![
                poly_text(c, &t, &e.common)?,
                poly_text(c, &t, &e.a)?,
                poly_text(c, &t, &e.b)?,
                joined(cs, ";"),
            ])
        }
        _ => Err(format!("unknown vector operation {op}")),
    }
}

/// Replays `g3b2a.tsv`: the number of vectors checked, or the first mismatch.
pub fn replay_g3b2a(text: &str) -> R<usize> {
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
