// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT2's differential vectors, in the canonical text of `tools/integration-port/text.ts`:
//! - G1: the exponential normalization, the admission of Q(x)(t), the execution input and its derivative
//!   (`vectors/exp-g1.tsv`), and field laws and admission batches (`vectors/exp-laws.tsv`);
//! - G2: the exponential decision's stages and candidate (`vectors/exp-g2.tsv`).

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use super::{R, ctx, err, fraction, input, px, q, show};
use crate::admission::{Admitted, ExponentialAdmission, FirstElement, FirstField, Qx, QxElement, build_exponential};
use crate::differential::Differential;
use crate::execution::Ctx;
use crate::execution_input::{ExecutionInput, construct_execution_input};
use crate::field::{IntegralDomain, Ring};
use crate::multivariate::Mv;
use crate::normalize::classify::{Classification, PowerTerm};
use crate::normalize::{ExpFraction, normalize_exponential};
use crate::poly::Poly;
use crate::primitive::FormalDomain;

pub(crate) fn joined(items: Vec<String>, sep: &str) -> String {
    if items.is_empty() {
        String::from("-")
    } else {
        items.join(sep)
    }
}

/// A polynomial over Q(x): `{c0|c1|…}`.
pub fn pqx(p: &Poly<QxElement>) -> String {
    format!(
        "{{{}}}",
        p.coefficients().iter().map(show).collect::<Vec<_>>().join("|")
    )
}

/// An element of Q(x)(t): `{num}/{den}`.
pub fn qxt(e: &FirstElement) -> String {
    format!("{}/{}", pqx(e.numerator()), pqx(e.denominator()))
}

/// A multivariate polynomial over Q(x): `<p.q:c|…>`.
pub fn mv(p: &Mv<QxElement>) -> String {
    let terms: Vec<String> = p
        .terms()
        .iter()
        .map(|t| {
            format!(
                "{}:{}",
                t.powers.iter().map(|n| n.to_string()).collect::<Vec<_>>().join("."),
                show(&t.coefficient)
            )
        })
        .collect();
    format!("<{}>", terms.join("|"))
}

/// A fraction of multivariate polynomials: `<num>//<den>`.
pub fn mvf(f: &ExpFraction) -> String {
    format!("{}//{}", mv(&f.numerator), mv(&f.denominator))
}

/// The admission: obstruction, argument, derivative, a's denominator square-free, conditions, exponents.
pub fn admission_text(a: &ExponentialAdmission) -> String {
    let factors: Vec<String> = a
        .denominator
        .factors
        .iter()
        .map(|f| format!("{}^{}", px(&f.factor), f.multiplicity))
        .collect();
    [
        a.obstruction.name().to_string(),
        show(&a.argument),
        show(&a.derivative),
        format!("{}*{}", q(&a.denominator.scalar), factors.join("*")),
        joined(a.conditions.iter().map(px).collect(), ";"),
        a.exponents
            .iter()
            .map(|n| n.to_string_decimal())
            .collect::<Vec<_>>()
            .join(","),
    ]
    .join(":")
}

fn terms(ts: &[PowerTerm]) -> String {
    ts.iter()
        .map(|t| format!("{}@{}", t.power.to_string_decimal(), show(&t.coefficient)))
        .collect::<Vec<_>>()
        .join(",")
}

/// `buildExponential` on a batch, as text.
fn admit(c: &mut Ctx, k: &Qx, args: &[QxElement]) -> String {
    if args.is_empty() {
        return String::from("admit:none");
    }
    match build_exponential(c, k, "t", args) {
        Err(e) => format!("admit:error:{}", e.code.name()),
        Ok(Err(reason)) => format!("admit:unsupported:{}", reason.name()),
        Ok(Ok(Admitted::Base)) => String::from("admit:base"),
        Ok(Ok(Admitted::Field(a))) => format!("admit:{}", admission_text(&a.admission)),
    }
}

/// Runs one exponential corpus vector: the fields after `=>`.
pub fn run_exp_g1(c: &mut Ctx, variable: &str, nodes: &str, root: &str, supplied: &str) -> R<Vec<String>> {
    let o = FormalDomain::new(variable).map_err(err)?;
    let input = input(c, &o, nodes, root, supplied)?;
    let k = &o.fractions;
    let n = match normalize_exponential(c, k, &input) {
        Ok(n) => n,
        Err(e) => return Ok(alloc::vec![format!("error:{}", e.code.name())]),
    };
    let b = &n.basis;
    let restrictions: Vec<String> = n
        .restrictions
        .iter()
        .map(|r| format!("{},{},{},{}", r.node, r.kind.name(), r.provenance, mvf(&r.value)))
        .collect();
    let classification = match &n.classification {
        Classification::Rational(v) => format!("rational:{}", show(v)),
        Classification::Unsupported(reason) => format!("unsupported:{}", reason.name()),
        Classification::Exponential {
            argument,
            numerator,
            denominator,
        } => {
            format!(
                "exponential:{}:{}:{}",
                show(argument),
                terms(numerator),
                terms(denominator)
            )
        }
    };
    let mut out = alloc::vec![
        format!(
            "S:{}",
            b.scales
                .iter()
                .map(|s| s.to_string_decimal())
                .collect::<Vec<_>>()
                .join(",")
        ),
        format!("B:{}", b.basis.iter().map(show).collect::<Vec<_>>().join("|")),
        format!(
            "C:{}",
            joined(
                b.coordinates
                    .iter()
                    .map(|cs| cs.iter().map(|v| v.to_string_decimal()).collect::<Vec<_>>().join("."))
                    .collect(),
                "|"
            )
        ),
        joined(restrictions, ";"),
        mvf(&n.values[input.root]),
        classification,
        admit(c, k, &n.arguments),
    ];
    if let Classification::Exponential { .. } = n.classification {
        let execution = construct_execution_input(c, k, variable, &n.classification).map_err(err)?;
        let ExecutionInput::Exponential(e) = execution else {
            return Err("not exponential".into());
        };
        let derivative = e.field.derive(c, &e.input).map_err(err)?;
        out.extend([admission_text(&e.admission), qxt(&e.input), qxt(&derivative)]);
    }
    Ok(out)
}

/// An element of Q(x)(t) from `{num}/{den}`.
pub(crate) fn element(c: &mut Ctx, o: &FormalDomain, field: &FirstField, text: &str) -> R<FirstElement> {
    let (n, d) = text
        .split_once("}/{")
        .ok_or_else(|| format!("not an element of Q(x)(t): {text}"))?;
    let mut side = |s: &str| -> R<Poly<QxElement>> {
        let mut cs = Vec::new();
        for part in s
            .trim_start_matches('{')
            .trim_end_matches('}')
            .split('|')
            .filter(|p| !p.is_empty())
        {
            cs.push(fraction(c, o, part)?);
        }
        field.ring().make(c, cs).map_err(err)
    };
    let (n, d) = (side(n)?, side(d)?);
    field.make(c, &n, &d).map_err(err)
}

/// Runs one law line: a field line (arithmetic and derivatives) or an admission batch.
fn run_law(c: &mut Ctx, f: &[&str]) -> R<Vec<String>> {
    let o = FormalDomain::new("x").map_err(err)?;
    let k = &o.fractions;
    match f.first().copied() {
        Some("admit") => {
            let mut args = Vec::new();
            for a in f[2].split('|') {
                args.push(fraction(c, &o, a)?);
            }
            Ok(alloc::vec![admit(c, k, &args)])
        }
        Some("field") => {
            let argument = fraction(c, &o, f[2])?;
            let admitted = build_exponential(c, k, "t", core::slice::from_ref(&argument)).map_err(err)?;
            let Ok(Admitted::Field(admitted)) = admitted else {
                return Err("argument not admitted".into());
            };
            let field = admitted.field;
            let (a, b) = (element(c, &o, &field, f[3])?, element(c, &o, &field, f[4])?);
            let quotient = if field.is_zero(&b) {
                String::from("-")
            } else {
                qxt(&field.exact_divide(c, &a, &b).map_err(err)?)
            };
            Ok(alloc::vec![
                qxt(&field.add(c, &a, &b).map_err(err)?),
                qxt(&field.mul(c, &a, &b).map_err(err)?),
                quotient,
                qxt(&field.derive(c, &a).map_err(err)?),
                qxt(&field.derive(c, &b).map_err(err)?),
            ])
        }
        _ => Err(format!("unknown law line {:?}", f.first())),
    }
}

/// Replays `exp-g1.tsv`: the number of vectors checked, or the first mismatch.
pub fn replay_exp_g1(text: &str) -> R<usize> {
    let mut checked = 0;
    for (number, line) in text.lines().enumerate() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 7 || f[5] != "=>" {
            return Err(format!("vector {} layout", number + 1));
        }
        let got = run_exp_g1(&mut ctx(), f[1], f[2], f[3], f[4])
            .map_err(|e| format!("vector {} ({}): {e}", number + 1, f[0]))?;
        if got != f[6..] {
            return Err(format!(
                "vector {} ({}): got {got:?}, expected {:?}",
                number + 1,
                f[0],
                &f[6..]
            ));
        }
        checked += 1;
    }
    Ok(checked)
}

/// Replays `exp-laws.tsv`: the number of vectors checked, or the first mismatch.
pub fn replay_exp_laws(text: &str) -> R<usize> {
    let mut checked = 0;
    for (number, line) in text.lines().enumerate() {
        let f: Vec<&str> = line.split('\t').collect();
        let expected = match f.first().copied() {
            Some("admit") if f.len() == 4 => &f[3..],
            Some("field") if f.len() == 10 => &f[5..],
            _ => return Err(format!("law {} layout", number + 1)),
        };
        let got = run_law(&mut ctx(), &f).map_err(|e| format!("law {} ({}): {e}", number + 1, f[1]))?;
        if got != expected {
            return Err(format!(
                "law {} ({}): got {got:?}, expected {expected:?}",
                number + 1,
                f[1]
            ));
        }
        checked += 1;
    }
    Ok(checked)
}

/// A polynomial in z over Q(x)(t): `(e0,e1,…)`.
pub fn pfz(p: &Poly<FirstElement>) -> String {
    format!("({})", p.coefficients().iter().map(qxt).collect::<Vec<_>>().join(","))
}

/// A square-free decomposition over Q: `s*[f]^m*…`.
pub fn sfq(d: &crate::square_free::SquareFree<crate::rational::Rational>) -> String {
    let factors: Vec<String> = d
        .factors
        .iter()
        .map(|f| format!("{}^{}", px(&f.factor), f.multiplicity))
        .collect();
    format!("{}*{}", q(&d.scalar), factors.join("*"))
}

/// The log terms as `modulus#weight#argument#norm`, `;`-separated.
pub(crate) fn logs(terms: &[crate::first_residue::LogTerm]) -> String {
    let terms: Vec<String> = terms
        .iter()
        .map(|t| [px(&t.modulus), px(&t.weight), pfz(&t.argument), qxt(&t.norm)].join("#"))
        .collect();
    joined(terms, ";")
}

/// Runs one G2 vector: the decision's stages for an integrand of one exponential family.
pub fn run_exp_g2(c: &mut Ctx, variable: &str, nodes: &str, root: &str, supplied: &str) -> R<Vec<String>> {
    use crate::exp_decision::exp_candidate;
    let o = FormalDomain::new(variable).map_err(err)?;
    let input = input(c, &o, nodes, root, supplied)?;
    let k = &o.fractions;
    let n = normalize_exponential(c, k, &input).map_err(err)?;
    let ExecutionInput::Exponential(e) = construct_execution_input(c, k, variable, &n.classification).map_err(err)?
    else {
        return Err("not one exponential family".into());
    };
    let candidate = exp_candidate(c, &o, &e).map_err(err)?;
    let h = &candidate.hermite;
    let mut out = alloc::vec![
        format!("P:{}", h.power),
        format!("G:{}", qxt(&h.field_part)),
        format!("L:{}", qxt(&h.laurent)),
        format!("R:{}", qxt(&h.residual)),
    ];
    match &candidate.residue {
        None => out.push(String::from("residue:none")),
        Some(r) => out.extend([
            format!("M:{}", pqx(&r.monic)),
            format!("N:{}", r.nonconstant.map_or(String::from("-"), |i| i.to_string())),
            format!("Q:{}", r.decomposition.as_ref().map_or(String::from("-"), sfq)),
            format!("T:{}", logs(&r.terms)),
        ]),
    }
    out.push(format!("K:{}", candidate.kind.name()));
    match &candidate.remainder {
        None => out.push(String::from("remainder:none")),
        Some(r) => {
            let (laurent, sum) = (&r.laurent, &r.sum);
            let terms = laurent.terms.iter().map(|t| {
                format!(
                    "{}#{}#{}",
                    t.power.to_string_decimal(),
                    show(&t.coefficient),
                    show(&t.argument)
                )
            });
            let solved = sum.components.iter().zip(&sum.solved).map(|(component, rde)| {
                let solution = rde.particular.as_ref().map_or(String::from("none"), show);
                format!(
                    "{}:{}:{}:{}:{solution}",
                    component.group,
                    component.exponent.to_string_decimal(),
                    px(&rde.denominator),
                    rde.bound.to_string_decimal()
                )
            });
            out.extend([
                format!("V:{}", qxt(&r.value)),
                format!("S:{}", show(&laurent.rational_part)),
                format!("C:{}", joined(terms.collect(), ";")),
                format!("Y:{}", joined(solved.collect(), ";")),
            ]);
        }
    }
    match &candidate.primitive {
        None => out.push(String::from("primitive:none")),
        Some(p) => out.extend([format!("F:{}", qxt(&p.field_part)), format!("X:{}", logs(&p.terms))]),
    }
    let conditions = candidate
        .conditions
        .iter()
        .map(|z| format!("{}@{}={}", z.category.name(), z.path, qxt(&z.value)));
    out.push(format!("Z:{}", joined(conditions.collect(), ";")));
    Ok(out)
}

/// Replays `exp-g2.tsv`: the number of vectors checked, or the first mismatch.
pub fn replay_exp_g2(text: &str) -> R<usize> {
    let mut checked = 0;
    for (number, line) in text.lines().enumerate() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 7 || f[5] != "=>" {
            return Err(format!("vector {} layout", number + 1));
        }
        let got = run_exp_g2(&mut ctx(), f[1], f[2], f[3], f[4])
            .map_err(|e| format!("vector {} ({}): {e}", number + 1, f[0]))?;
        if got != f[6..] {
            return Err(format!(
                "vector {} ({}): got {got:?}, expected {:?}",
                number + 1,
                f[0],
                &f[6..]
            ));
        }
        checked += 1;
    }
    Ok(checked)
}
