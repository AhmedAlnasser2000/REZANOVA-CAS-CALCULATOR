// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G4a's differential vectors (`tools/integration-port/vectors-g4.ts`): the transcendental decision's pieces at
//! one level (residues, the polynomial and Laurent reductions, the conditions, the bridge) and the hyperexponential
//! decision, replayed in Rust and printed in the flat canonical form. Each tower is rebuilt by the admission route each
//! level was captured with: first-level (PORT2's and G2b's admissions), structured or recursive. A case where
//! TypeScript reached the owner's 3-minute ceiling (`stop:ceiling`) carries no inputs and is skipped.

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::g3b1::{code, items, joined};
use super::{R, ctx, err, mismatch, q};
use crate::admission::{Admitted, build_exponential};
use crate::execution::Ctx;
use crate::field::RationalField;
use crate::first_primitive::FirstPrimitive;
use crate::first_residue::{LogTerm, log_term};
use crate::hyper_decision::{HyperResult, integrate_hyperexponential};
use crate::log_admission::build_logarithm;
use crate::poly::{Poly, PolyRing};
use crate::rational::Rational;
use crate::tower::{Element, Tower};
use crate::tower_admission::{Admission, CertifiedTower, Construction, FirstLevel, admit_recursive, admit_structured};
use crate::tower_conditions::{listed, transcendental_conditions};
use crate::tower_field::{from_level, level_field, to_level};
use crate::tower_level::{Level, embed_parent, reduce_laurent, reduce_polynomial, tower_residues};
use crate::tower_relations::{from_qx, qx, to_qx};

/// TypeScript prints at most this many conditions, then `many`.
const MANY: usize = 5000;

fn rat(c: &mut Ctx, text: &str) -> R<Rational> {
    super::rational(c, &super::Node::Atom(text.into()))
}

fn rationals(c: &mut Ctx, text: &str) -> R<Poly<Rational>> {
    let mut cs = Vec::new();
    for t in items(text, ',') {
        cs.push(rat(c, t)?);
    }
    PolyRing::new(RationalField, "z").map_err(err)?.make(c, cs).map_err(err)
}

fn qpoly(p: &Poly<Rational>) -> String {
    p.coefficients().iter().map(q).collect::<Vec<_>>().join(",")
}

/// The certified tower of the tags and arguments, each level by its route.
pub(super) fn rebuilt(c: &mut Ctx, tags: &str, args: &str) -> R<CertifiedTower> {
    by_route(c, tags, args)?.map_err(|level| format!("level {level} not admitted"))
}

/// The certified tower of the tags and arguments, each level by its route, or the height of the level admission
/// refuses (PORT3 G6's records).
pub(super) fn by_route(c: &mut Ctx, tags: &str, args: &str) -> R<Result<CertifiedTower, usize>> {
    let (tags, args) = (items(tags, ','), items(args, ';'));
    if tags.len() != args.len() {
        return Err(String::from("tower shape"));
    }
    let k = qx().map_err(err)?;
    let mut tower = CertifiedTower::rational_functions();
    for (tag, arg) in tags.iter().zip(&args) {
        let h = tower.height();
        let level = match *tag {
            "flog" | "fexp" => {
                if h != 1 {
                    return Err(String::from("first level above Q(x)"));
                }
                let first = if *tag == "flog" {
                    let a = tower.tower().parse(c, 1, arg).map_err(err)?;
                    let a = to_qx(c, &k, &a).map_err(err)?;
                    match build_logarithm(c, &k, "t1", &a).map_err(err)? {
                        Ok(field) => FirstLevel::Logarithmic(field.admission),
                        Err(_) => return Ok(Err(h + 1)),
                    }
                } else {
                    let mut batch = Vec::new();
                    for a in arg.split('&') {
                        let e = tower.tower().parse(c, 1, a).map_err(err)?;
                        batch.push(to_qx(c, &k, &e).map_err(err)?);
                    }
                    match build_exponential(c, &k, "t1", &batch).map_err(err)? {
                        Ok(Admitted::Field(f)) => FirstLevel::Exponential(f.admission),
                        _ => return Ok(Err(h + 1)),
                    }
                };
                CertifiedTower::first_level(c, first).map_err(err)?
            }
            _ => {
                let a = tower.tower().parse(c, h, arg).map_err(err)?;
                let built = match *tag {
                    "slog" | "rlog" => Construction::Logarithm(a),
                    "sexp" | "rexp" => Construction::Exponential(a),
                    "prim" => Construction::Primitive(a),
                    "hyp" => Construction::Hyperexponential(a),
                    _ => return Err(format!("unknown level tag {tag}")),
                };
                let admitted = if tag.starts_with('s') {
                    match admit_structured(c, &tower, built).map_err(err)? {
                        Admission::Admitted(next, _) => Some(next),
                        Admission::Dependent(..) => None,
                    }
                } else {
                    match admit_recursive(c, &tower, built).map_err(err)? {
                        Admission::Admitted(next, _) => Some(next),
                        Admission::Dependent(..) => None,
                    }
                };
                match admitted {
                    Some(next) => next,
                    None => return Ok(Err(h + 1)),
                }
            }
        };
        tower = level;
    }
    Ok(Ok(tower))
}

fn term_text(c: &mut Ctx, field: &Level<'_>, t: &LogTerm<Element>) -> R<String> {
    let tower = field.base().tower;
    let mut args = Vec::with_capacity(t.argument.coefficients().len());
    for a in t.argument.coefficients() {
        let e = from_level(c, field, a).map_err(err)?;
        args.push(tower.text(c, &e).map_err(err)?);
    }
    let norm = from_level(c, field, &t.norm).map_err(err)?;
    Ok(format!(
        "{}~{}~{}~{}",
        qpoly(&t.modulus),
        qpoly(&t.weight),
        args.join(";"),
        tower.text(c, &norm).map_err(err)?
    ))
}

pub(super) fn terms_text(c: &mut Ctx, field: &Level<'_>, terms: &[LogTerm<Element>]) -> R<String> {
    let mut out = Vec::with_capacity(terms.len());
    for t in terms {
        out.push(term_text(c, field, t)?);
    }
    Ok(joined(out, "&"))
}

/// A primitive at a level from its field part and terms (`modulus~weight~arguments`, `&`-separated).
fn primitive(c: &mut Ctx, field: &Level<'_>, part: &str, terms: &str) -> R<FirstPrimitive<Element>> {
    let tower = field.base().tower;
    let h = field.base().h + 1;
    let p = tower.parse(c, h, part).map_err(err)?;
    let field_part = to_level(c, field, &p).map_err(err)?;
    let qz = PolyRing::new(RationalField, "z").map_err(err)?;
    let fz = PolyRing::new(field.clone(), "z").map_err(err)?;
    let mut out = Vec::new();
    for t in items(terms, '&') {
        let parts: Vec<&str> = t.split('~').collect();
        let [m, w, a] = parts.as_slice() else {
            return Err(format!("not a log term: {t}"));
        };
        let (modulus, weight) = (rationals(c, m)?, rationals(c, w)?);
        let mut cs = Vec::new();
        for e in items(a, ';') {
            let v = tower.parse(c, h, e).map_err(err)?;
            cs.push(to_level(c, field, &v).map_err(err)?);
        }
        let argument = fz.make(c, cs).map_err(err)?;
        out.push(log_term(c, field, &qz, &modulus, &weight, &argument).map_err(err)?);
    }
    Ok(FirstPrimitive { field_part, terms: out })
}

fn element_text(c: &mut Ctx, t: &Tower, e: &Element) -> R<String> {
    t.text(c, e).map_err(err)
}

fn hyper(c: &mut Ctx, f: &[&str]) -> R<Vec<String>> {
    let t = Tower { levels: Vec::new() };
    let k = qx().map_err(err)?;
    let (b, r) = (t.parse(c, 1, f[0]).map_err(err)?, t.parse(c, 1, f[1]).map_err(err)?);
    let (b, r) = (to_qx(c, &k, &b).map_err(err)?, to_qx(c, &k, &r).map_err(err)?);
    Ok(match integrate_hyperexponential(c, &k, &b, &r) {
        Err(e) => alloc::vec![code(e)],
        Ok(HyperResult::Unsupported) => alloc::vec![String::from("unsupported"), String::from("-"), String::from("-")],
        Ok(HyperResult::Decided(d)) => {
            let coefficient = match &d.primitive {
                Some((y, _)) => {
                    let e = from_qx(c, &t, y).map_err(err)?;
                    element_text(c, &t, &e)?
                }
                None => String::from("-"),
            };
            let kind = if d.primitive.is_some() {
                "elementary"
            } else {
                "non-elementary"
            };
            let exponent = d
                .field
                .admission
                .exponents
                .first()
                .map_or(String::from("-"), ToString::to_string);
            alloc::vec![String::from(kind), coefficient, exponent]
        }
    })
}

/// Runs one case: its outputs.
fn run(c: &mut Ctx, op: &str, f: &[&str]) -> R<Vec<String>> {
    let fields = match op {
        "hypd" => 2,
        "tcond" => 6,
        "tembed" => 5,
        _ => 4,
    };
    if f.len() != fields {
        return Err(format!("{op} has {} inputs, not {fields}", f.len()));
    }
    if op == "hypd" {
        return hyper(c, f);
    }
    let h: usize = f[0].parse().map_err(|_| "height")?;
    let certified = rebuilt(c, f[1], f[2])?;
    let t = certified.tower();
    let field = level_field(t, h).map_err(err)?;
    if op == "tembed" {
        let below = level_field(t, h - 1).map_err(err)?;
        let source = primitive(c, &below, f[3], f[4])?;
        return Ok(match embed_parent(c, &field, &below, &source) {
            Ok(p) => {
                let part = from_level(c, &field, &p.field_part).map_err(err)?;
                alloc::vec![element_text(c, t, &part)?, terms_text(c, &field, &p.terms)?]
            }
            Err(e) => alloc::vec![code(e)],
        });
    }
    let e = t.parse(c, h, f[3]).map_err(err)?;
    match op {
        "tres" => {
            let residual = to_level(c, &field, &e).map_err(err)?;
            Ok(match tower_residues(c, &field, &residual) {
                Ok(r) => alloc::vec![
                    r.residue.nonconstant.map_or(String::from("-"), |i| i.to_string()),
                    joined(r.descent.iter().map(|d| q(&d.constant)).collect(), ","),
                    terms_text(c, &field, &r.residue.terms)?,
                ],
                Err(e) => alloc::vec![code(e)],
            })
        }
        "tpoly" => Ok(match reduce_polynomial(c, t, h, &e) {
            Ok(r) => {
                let remainder = match &r.remainder {
                    Some(v) => element_text(c, t, v)?,
                    None => String::from("-"),
                };
                alloc::vec![
                    r.failure.map_or(String::from("-"), |i| i.to_string()),
                    joined(r.steps.iter().map(|s| s.degree.to_string()).collect(), ","),
                    element_text(c, t, &r.field_part)?,
                    remainder,
                ]
            }
            Err(e) => alloc::vec![code(e)],
        }),
        "tlaur" => Ok(match reduce_laurent(c, t, h, &e) {
            Ok(r) => alloc::vec![
                joined(r.powers.iter().map(ToString::to_string).collect(), ","),
                r.failure.map_or(String::from("-"), |i| i.to_string()),
                element_text(c, t, &r.field_part)?,
                element_text(c, t, &r.remainder)?,
            ],
            Err(e) => alloc::vec![code(e)],
        }),
        "tcond" => {
            let p = if f[4] == "-" {
                None
            } else {
                Some(primitive(c, &field, f[4], f[5])?)
            };
            let cs = match transcendental_conditions(c, &certified, &e, p.as_ref().map(|p| (&field, p))) {
                Ok(cs) => cs,
                Err(e) => return Ok(alloc::vec![code(e)]),
            };
            let Ok(entries) = listed(c, &cs, MANY) else {
                return Ok(alloc::vec![String::from("many")]);
            };
            let mut out = Vec::with_capacity(entries.len());
            for entry in entries {
                out.push(format!(
                    "{},{},{}",
                    entry.category.name(),
                    entry.path,
                    element_text(c, t, &entry.value)?
                ));
            }
            Ok(alloc::vec![joined(out, ";")])
        }
        _ => Err(format!("unknown vector operation {op}")),
    }
}

/// Replays `g4a.tsv`: the number of vectors checked, or the first mismatch.
pub fn replay_g4a(text: &str) -> R<usize> {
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
