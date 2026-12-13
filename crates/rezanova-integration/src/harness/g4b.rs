// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G4b's differential vectors (`tools/integration-port/vectors-g4.ts`): the transcendental decision over a
//! certified tower, replayed in Rust and printed in the flat canonical form: elementary or not, the stage, the
//! obstruction, each level's outcome down the parent chain, the antiderivative and the conditions. Each tower is rebuilt
//! by its levels' admission routes, as G4a's vectors are. A case where TypeScript reached the owner's 3-minute ceiling
//! (`stop:ceiling`) carries no inputs and is skipped.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::g3b1::{code, joined};
use super::g4a::{rebuilt, terms_text};
use super::{R, ctx, err, mismatch};
use crate::execution::Ctx;
use crate::tower_conditions::listed;
use crate::tower_decision::{DecisionKind, LevelDecision, Stage, integrate_transcendental};
use crate::tower_field::{from_level, level_field};

/// TypeScript prints at most this many conditions, then `many`.
const MANY: usize = 5000;

fn kind(d: &LevelDecision) -> &'static str {
    match d.kind {
        DecisionKind::Elementary => "elementary",
        DecisionKind::NonElementary => "non-elementary",
    }
}

/// Runs one case: its outputs.
fn run(c: &mut Ctx, f: &[&str]) -> R<Vec<String>> {
    if f.len() != 4 {
        return Err(format!("tdec has {} inputs, not 4", f.len()));
    }
    let h: usize = f[0].parse().map_err(|_| "height")?;
    let certified = rebuilt(c, f[1], f[2])?;
    let t = certified.tower();
    let e = t.parse(c, h, f[3]).map_err(err)?;
    let d = match integrate_transcendental(c, &certified, &e) {
        Ok(d) => d,
        Err(e) => return Ok(alloc::vec![code(e)]),
    };
    let top = d.top().map_err(err)?;
    let stage = match top.stage {
        Stage::Rational => "rational",
        Stage::Logarithmic => "logarithmic",
        Stage::Exponential => "exponential",
    };
    let obstruction = top.obstruction.as_ref().map_or(String::from("-"), |o| {
        let index = o.index.map_or(String::from("-"), |i| i.to_string());
        format!("{}@{index}@{}", o.kind.name(), o.level)
    });
    let chain = d
        .levels
        .iter()
        .map(|l| format!("{}:{}", kind(l), l.obstruction.as_ref().map_or("-", |o| o.kind.name())))
        .collect::<Vec<_>>()
        .join(",");
    let field = level_field(t, h).map_err(err)?;
    let (part, terms) = match &top.primitive {
        Some(p) => {
            let v = from_level(c, &field, &p.field_part).map_err(err)?;
            (t.text(c, &v).map_err(err)?, terms_text(c, &field, &p.terms)?)
        }
        None => (String::from("-"), String::from("-")),
    };
    let conditions = match listed(c, &top.conditions, MANY) {
        Ok(entries) => {
            let mut out = Vec::with_capacity(entries.len());
            for entry in entries {
                out.push(format!(
                    "{},{},{}",
                    entry.category.name(),
                    entry.path,
                    t.text(c, &entry.value).map_err(err)?
                ));
            }
            joined(out, ";")
        }
        Err(_) => String::from("many"),
    };
    Ok(alloc::vec![
        String::from(kind(top)),
        String::from(stage),
        obstruction,
        chain,
        part,
        terms,
        conditions,
    ])
}

/// Replays `g4b.tsv`: the number of vectors checked, or the first mismatch.
pub fn replay_g4b(text: &str) -> R<usize> {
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
        if fields[0] != "tdec" {
            return Err(format!("vector {}: unknown vector operation {}", number + 1, fields[0]));
        }
        let got = run(&mut ctx(), &fields[1..arrow]).map_err(|e| format!("vector {} (tdec): {e}", number + 1))?;
        if got != expected {
            return Err(mismatch(number + 1, fields[0], &got, expected));
        }
        checked += 1;
    }
    Ok(checked)
}
