// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G3a's differential vectors (`tools/integration-port/vectors-g3a.ts`): tower arithmetic (sums, products,
//! polynomial GCDs over a tower field, derivatives), replayed on the flat tower ([`crate::tower`]) and printed in the
//! flat canonical form. A case where TypeScript reached the owner's 3-minute ceiling (`stop:ceiling`) carries no
//! inputs and is skipped.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::{R, ctx, err, mismatch, q};
use crate::coefficients::{TowerSystem, solve_tower_system};
use crate::execution::Ctx;
use crate::linear::Outcome;
use crate::rational::Rational;
use crate::tower::{Element, Kind, Level, Tower};
use crate::tower_factor::factor_tower_polynomial;

/// A tower of height h with placeholder levels, for arithmetic that never differentiates.
pub(super) fn plain(h: usize) -> Tower {
    let empty = Tower { levels: Vec::new() };
    let levels = (1..h)
        .map(|base| Level {
            kind: Kind::Exponential,
            argument: empty.zero(base),
            rule: empty.one(base),
            logarithm: false,
        })
        .collect();
    Tower { levels }
}

pub(super) fn polynomial(c: &mut Ctx, t: &Tower, h: usize, text: &str) -> R<Vec<Element>> {
    let inner = text
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .ok_or_else(|| format!("not a polynomial: {text}"))?;
    if inner.is_empty() {
        return Ok(Vec::new());
    }
    inner.split(';').map(|e| t.parse(c, h, e).map_err(err)).collect()
}

pub(super) fn show_polynomial(c: &mut Ctx, t: &Tower, p: &[Element]) -> R<String> {
    let mut parts = Vec::with_capacity(p.len());
    for e in p {
        parts.push(t.text(c, e).map_err(err)?);
    }
    Ok(format!("({})", parts.join(";")))
}

/// The tower whose rules for heights 2…h are given: no coefficient is t′ = 0, one is a logarithm (t′ = η), two with a
/// zero constant an exponential (t′ = rate·t). The arguments are placeholders: these vectors only differentiate.
pub(super) fn from_rules(c: &mut Ctx, rules: &str) -> R<Tower> {
    let mut tower = Tower { levels: Vec::new() };
    // `(a;b);(c)`: the rules are separated by `);(`.
    for (i, rule) in rules.split(");(").enumerate() {
        let base = i + 1;
        let text = format!("({})", rule.trim_start_matches('(').trim_end_matches(')'));
        let cs = polynomial(c, &tower, base, &text)?;
        let level = match cs.as_slice() {
            // t′ = 0 (a degenerate formal level some tests build).
            [] => Level {
                kind: Kind::Logarithmic,
                argument: tower.zero(base),
                rule: tower.zero(base),
                logarithm: false,
            },
            [eta] => Level {
                kind: Kind::Logarithmic,
                argument: tower.zero(base),
                rule: eta.clone(),
                logarithm: false,
            },
            [zero, rate] if tower.is_zero(zero) => Level {
                kind: Kind::Exponential,
                argument: tower.zero(base),
                rule: rate.clone(),
                logarithm: false,
            },
            _ => return Err(format!("rule shape at height {}: {text}", base + 1)),
        };
        tower.levels.push(level);
    }
    Ok(tower)
}

fn rationals(vs: &[Rational]) -> String {
    if vs.is_empty() {
        String::from("-")
    } else {
        vs.iter().map(q).collect::<Vec<_>>().join(",")
    }
}

/// Runs one case: its outputs.
fn run(c: &mut Ctx, op: &str, f: &[&str]) -> R<Vec<String>> {
    if op == "sys" {
        return system(c, f);
    }
    if op == "fac" {
        let h: usize = f[0].parse().map_err(|_| "height")?;
        let t = plain(h);
        let p = polynomial(c, &t, h, f[1])?;
        return Ok(match factor_tower_polynomial(c, &t, h, &p).map_err(err)? {
            None => alloc::vec![String::from("zero")],
            Some(r) => {
                let mut factors = Vec::with_capacity(r.factors.len());
                for (g, m) in &r.factors {
                    factors.push(format!("{}^{m}", show_polynomial(c, &t, g)?));
                }
                let joined = if factors.is_empty() {
                    String::from("-")
                } else {
                    factors.join("&")
                };
                alloc::vec![t.text(c, &r.unit).map_err(err)?, joined]
            }
        });
    }
    Ok(alloc::vec![single(c, op, f)?])
}

/// A coefficient system: its constant solutions.
fn system(c: &mut Ctx, f: &[&str]) -> R<Vec<String>> {
    let h: usize = f[0].parse().map_err(|_| "height")?;
    let columns: usize = f[1].parse().map_err(|_| "columns")?;
    let t = plain(h);
    let mut matrix = Vec::new();
    if f[2] != "-" {
        for row in f[2].split(';') {
            let entries = if row.is_empty() {
                Vec::new()
            } else {
                row.split(',')
                    .map(|e| t.parse(c, h, e).map_err(err))
                    .collect::<R<Vec<_>>>()?
            };
            matrix.push(entries);
        }
    }
    let rhs = if f[3] == "-" {
        Vec::new()
    } else {
        f[3].split(',')
            .map(|e| t.parse(c, h, e).map_err(err))
            .collect::<R<Vec<_>>>()?
    };
    // Rows without entries print as nothing: with no unknowns, there is one empty row per right-hand side.
    if columns == 0 {
        matrix = alloc::vec![Vec::new(); rhs.len()];
    }
    let solution = solve_tower_system(c, &t, h, &TowerSystem { columns, matrix, rhs }).map_err(err)?;
    Ok(match solution.outcome {
        Outcome::Inconsistent { .. } => alloc::vec![String::from("inconsistent")],
        Outcome::Consistent { particular, nullspace } => {
            let basis = if nullspace.is_empty() {
                String::from("-")
            } else {
                nullspace.iter().map(|v| rationals(v)).collect::<Vec<_>>().join(";")
            };
            alloc::vec![String::from("consistent"), rationals(&particular), basis]
        }
    })
}

/// A case with one output.
fn single(c: &mut Ctx, op: &str, f: &[&str]) -> R<String> {
    let h: usize = f.first().ok_or("no height")?.parse().map_err(|_| "height")?;
    match op {
        "mul" | "add" => {
            let t = plain(h);
            let (a, b) = (t.parse(c, h, f[1]).map_err(err)?, t.parse(c, h, f[2]).map_err(err)?);
            let r = if op == "mul" {
                t.mul(c, h, &a, &b)
            } else {
                t.add(c, h, &a, &b)
            }
            .map_err(err)?;
            t.text(c, &r).map_err(err)
        }
        "gcd" => {
            let t = plain(h);
            let (a, b) = (polynomial(c, &t, h, f[1])?, polynomial(c, &t, h, f[2])?);
            let g = t.poly_gcd(c, h, &a, &b).map_err(err)?;
            show_polynomial(c, &t, &g)
        }
        "der" => {
            let t = from_rules(c, f[1])?;
            let e = t.parse(c, h, f[2]).map_err(err)?;
            let d = t.derive(c, h, &e).map_err(err)?;
            t.text(c, &d).map_err(err)
        }
        _ => Err(format!("unknown vector operation {op}")),
    }
}

/// Replays `g3a.tsv`: the number of vectors checked, or the first mismatch.
pub fn replay_g3a(text: &str) -> R<usize> {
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
