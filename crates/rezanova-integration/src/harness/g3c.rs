// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G3c's differential vectors (`tools/integration-port/vectors-g3b2.ts`): recursive and structured admission of a
//! new level over a certified tower, replayed by Rust's own admissions and printed in the flat canonical form. Each
//! parent tower is rebuilt by admission as TypeScript's exporter rebuilds it: structured for logarithms and
//! exponentials, recursive for levels given by their integrand. A case where TypeScript reached the owner's 3-minute
//! ceiling (`stop:ceiling`) carries no inputs and is skipped.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::g3b1::{code, conditions_text, items, joined};
use super::{R, ctx, err, mismatch, q};
use crate::conditions::Conditions;
use crate::execution::{Ctx, Res};
use crate::tower::Element;
use crate::tower_admission::{Admission, CertifiedTower, Construction, Invariant, admit_recursive, admit_structured};

pub(super) fn construction(kind: &str, argument: Element) -> R<Construction> {
    Ok(match kind {
        "logarithm" | "log" => Construction::Logarithm(argument),
        "exponential" | "exp" => Construction::Exponential(argument),
        "primitive" | "prim" => Construction::Primitive(argument),
        "hyperexponential" | "hyp" => Construction::Hyperexponential(argument),
        _ => return Err(format!("unknown construction {kind}")),
    })
}

/// The certified tower of the tags and arguments, level by level by admission.
pub(super) fn rebuilt(c: &mut Ctx, tags: &str, args: &str) -> R<CertifiedTower> {
    let (tags, args) = (items(tags, ','), items(args, ';'));
    if tags.len() != args.len() {
        return Err(String::from("tower shape"));
    }
    let mut tower = CertifiedTower::rational_functions();
    for (tag, arg) in tags.iter().zip(&args) {
        let h = tower.height();
        let argument = tower.tower().parse(c, h, arg).map_err(err)?;
        let built = construction(tag, argument)?;
        let next = if matches!(*tag, "log" | "exp") {
            match admit_structured(c, &tower, built).map_err(err)? {
                Admission::Admitted(next, _) => next,
                Admission::Dependent(..) => return Err(format!("level {} not admitted", h + 1)),
            }
        } else {
            match admit_recursive(c, &tower, built).map_err(err)? {
                Admission::Admitted(next, _) => next,
                Admission::Dependent(..) => return Err(format!("level {} not admitted", h + 1)),
            }
        };
        tower = next;
    }
    Ok(tower)
}

fn invariant(c: &mut Ctx, t: &CertifiedTower, i: &Invariant) -> R<String> {
    Ok(match i {
        Invariant::Additive { representative, .. } => format!("a|{}", t.tower().text(c, representative).map_err(err)?),
        Invariant::Multiplicative { index, factors, powers } => {
            let mut fs = Vec::with_capacity(factors.len());
            for f in factors {
                fs.push(t.tower().text(c, f).map_err(err)?);
            }
            let ps = powers.iter().map(ToString::to_string).collect::<Vec<_>>().join(",");
            format!("m|{index}|{}|{ps}", fs.join(";"))
        }
    })
}

/// The printed outcome: admitted or dependent, the rate, the invariant, the particular solution, the conditions.
fn outcome<E>(
    c: &mut Ctx,
    parent: &CertifiedTower,
    result: Res<Admission<E>>,
    parts: impl Fn(&E) -> (&Element, Option<String>, &Conditions),
) -> R<Vec<String>> {
    let a = match result {
        Ok(a) => a,
        Err(e) => return Ok(alloc::vec![code(e)]),
    };
    let (kind, evidence, inv) = match &a {
        Admission::Admitted(_, e) => ("admitted", e, String::from("-")),
        Admission::Dependent(e, i) => ("dependent", e, invariant(c, parent, i)?),
    };
    let (rate, particular, conditions) = parts(evidence);
    Ok(alloc::vec![
        String::from(kind),
        parent.tower().text(c, rate).map_err(err)?,
        inv,
        particular.unwrap_or_else(|| String::from("-")),
        conditions_text(c, parent.tower(), conditions)?,
    ])
}

/// Runs one case: its outputs.
fn run(c: &mut Ctx, op: &str, f: &[&str]) -> R<Vec<String>> {
    if f.len() != 6 {
        return Err(format!("{op} has {} inputs, not 6", f.len()));
    }
    let h: usize = f[0].parse().map_err(|_| "height")?;
    let parent = rebuilt(c, f[1], f[2])?;
    if parent.height() != h {
        return Err(String::from("parent height"));
    }
    let argument = parent.tower().parse(c, h, f[5]).map_err(err)?;
    let built = construction(f[4], argument)?;
    match op {
        "radm" => {
            let result = admit_recursive(c, &parent, built);
            outcome(c, &parent, result, |e| (&e.rate, None, &e.conditions))
        }
        "sadm" => {
            let result = admit_structured(c, &parent, built);
            outcome(c, &parent, result, |e| {
                let particular = e.particular.as_ref().map(|p| joined(p.iter().map(q).collect(), ","));
                (&e.rate, particular, &e.conditions)
            })
        }
        _ => Err(format!("unknown vector operation {op}")),
    }
}

/// Replays `g3c.tsv`: the number of vectors checked, or the first mismatch.
pub fn replay_g3c(text: &str) -> R<usize> {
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
