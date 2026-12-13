// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The contract's exponential outcomes (PORT2 G5), in the TypeScript adapter's record order
//! (`src/lib/calculus/new-integration/rust-records.ts`):
//! - `exponential-antiderivative`: `variable`, `argument` (g), `integrand`, `basis`, `restrictions` (over the
//!   exponential basis), `fieldPart`, `terms`, `conditions`;
//! - `non-elementary`: the same through `restrictions`, then `obstruction` and `conditions`;
//! - `antiderivative` when the exponentials cancel: PORT1's answer with `basis` after `integrand` and its restrictions
//!   over the basis.
//!
//! An element of Q(x)(t) is `{"n":[F…],"d":[F…]}` (its coefficients in t, each in Q(x)); a polynomial over the basis
//! is `[{"powers":[…],"coefficient":F}…]` in the ring's term order. The readable form and the proof are Rust-only parts.

use alloc::string::String;
use alloc::vec::Vec;

use super::{AnswerHook, base64, header, w_answer_tail, w_fraction, w_groups, w_list, w_poly, w_readable, write_str};
use crate::admission::{FirstElement, QxElement};
use crate::decision::rational_candidate;
use crate::execution::{Ctx, Res};
use crate::execution_input::{ExecutionInput, ExponentialInput, construct_execution_input};
use crate::exp_certificate::{Obstruction, certify_nonelementary};
use crate::exp_decision::{ExpCandidate, ExpKind, exp_candidate};
use crate::exp_verify::certify_exponential;
use crate::first_primitive::{FirstCondition, FirstPrimitive};
use crate::multivariate::Mv;
use crate::normalize::{ExpNormalization, Normalization, NormalizationInput, QFraction, normalize_exponential};
use crate::primitive::FormalDomain;
use crate::proof::exp::{encode_exponential, replay_exponential};
use crate::proof::negative::{encode_nonelementary, replay_nonelementary};
use crate::proof::wire::Bounds;
use crate::proof::{RationalProof, encode_rational, replay_rational};
use crate::readable::readable_rational;
use crate::readable_exp::{ExpReadableCondition, readable_conditions, readable_exponential};
use crate::verify::certify_rational;

fn w_element(out: &mut String, e: &FirstElement) {
    out.push_str("{\"n\":");
    w_list(out, e.numerator().coefficients(), w_fraction);
    out.push_str(",\"d\":");
    w_list(out, e.denominator().coefficients(), w_fraction);
    out.push('}');
}

fn w_mv(out: &mut String, p: &Mv<QxElement>) {
    w_list(out, p.terms(), |out, t| {
        out.push_str("{\"powers\":");
        w_list(out, &t.powers, |out, n| out.push_str(&alloc::format!("{n}")));
        out.push_str(",\"coefficient\":");
        w_fraction(out, &t.coefficient);
        out.push('}');
    });
}

/// `"basis":[…],"restrictions":[…]` over the exponential basis.
fn w_basis_restrictions(out: &mut String, n: &ExpNormalization) {
    out.push_str(",\"basis\":");
    w_list(out, &n.basis.basis, w_fraction);
    out.push_str(",\"restrictions\":");
    w_list(out, &n.restrictions, |out, r| {
        out.push_str(&alloc::format!("{{\"node\":{},\"kind\":", r.node));
        write_str(out, r.kind.name());
        out.push_str(",\"provenance\":");
        write_str(out, &r.provenance);
        out.push_str(",\"numerator\":");
        w_mv(out, &r.value.numerator);
        out.push_str(",\"denominator\":");
        w_mv(out, &r.value.denominator);
        out.push('}');
    });
}

fn w_conditions(out: &mut String, conditions: &[FirstCondition]) {
    out.push_str(",\"conditions\":");
    w_list(out, conditions, |out, c| {
        out.push_str("{\"category\":");
        write_str(out, c.category.name());
        out.push_str(",\"path\":");
        write_str(out, &c.path);
        out.push_str(",\"value\":");
        w_element(out, &c.value);
        out.push('}');
    });
}

/// The compared exponential answer or non-elementary result.
fn write_exponential(out: &mut String, variable: &str, n: &ExpNormalization, e: &ExponentialInput, c: &ExpCandidate) {
    let primitive = c.primitive.as_ref().filter(|_| c.kind == ExpKind::Elementary);
    let obstruction = if c.kind == ExpKind::Laurent {
        "laurent"
    } else {
        "nonconstant-residue"
    };
    write_parts(
        out,
        variable,
        n,
        &e.admission.argument,
        &e.input,
        primitive,
        obstruction,
        &c.conditions,
    );
}

/// The compared answer from its parts: a candidate's, or a replayed proof's (PORT4 G1, saved files).
#[allow(clippy::too_many_arguments)]
fn write_parts(
    out: &mut String,
    variable: &str,
    n: &ExpNormalization,
    argument: &QxElement,
    input: &FirstElement,
    primitive: Option<&FirstPrimitive>,
    obstruction: &str,
    conditions: &[FirstCondition],
) {
    out.push_str("{\"variable\":");
    write_str(out, variable);
    out.push_str(",\"argument\":");
    w_fraction(out, argument);
    out.push_str(",\"integrand\":");
    w_element(out, input);
    w_basis_restrictions(out, n);
    match primitive {
        Some(p) => {
            out.push_str(",\"fieldPart\":");
            w_element(out, &p.field_part);
            out.push_str(",\"terms\":");
            w_list(out, &p.terms, |out, t| {
                out.push_str("{\"modulus\":");
                w_poly(out, &t.modulus);
                out.push_str(",\"weight\":");
                w_poly(out, &t.weight);
                out.push_str(",\"argument\":");
                w_list(out, t.argument.coefficients(), w_element);
                out.push_str(",\"norm\":");
                w_element(out, &t.norm);
                out.push('}');
            });
        }
        None => {
            out.push_str(",\"obstruction\":");
            write_str(out, obstruction);
        }
    }
    w_conditions(out, conditions);
    out.push('}');
}

/// The compared answer of a saved proof over exponentials (PORT4 G1): replays it against the saved problem's input
/// (no producer runs) and writes the answer the solve writes, with the restrictions of `current` (the problem on the
/// page, whose integrand the caller has shown equal to the saved one). `outcome` is the saved outcome.
pub fn verify_exponential(
    ctx: &mut Ctx,
    o: &FormalDomain,
    current: &NormalizationInput,
    input: &NormalizationInput,
    outcome: &str,
    bytes: &[u8],
    bounds: Bounds,
) -> Res<String> {
    let n = normalize_exponential(ctx, &o.fractions, current)?;
    let mut out = String::new();
    match outcome {
        "antiderivative" => {
            let (normalization, proof) = replay_rational(ctx, o, input, bytes, bounds)?;
            out.push_str("{\"variable\":");
            write_str(&mut out, &o.x.variable);
            out.push_str(",\"integrand\":");
            w_fraction(&mut out, &normalization.integrand);
            w_basis_restrictions(&mut out, &n);
            w_answer_tail(&mut out, &proof.candidate);
        }
        "exponential-antiderivative" => {
            let (_, p) = replay_exponential(ctx, o, input, bytes, bounds)?;
            write_parts(
                &mut out,
                &o.x.variable,
                &n,
                &p.argument,
                &p.input,
                Some(&p.primitive),
                "",
                &p.conditions,
            );
        }
        _ => {
            let (_, p) = replay_nonelementary(ctx, o, input, bytes, bounds)?;
            let obstruction = match p.obstruction {
                Obstruction::Laurent(_) => "laurent",
                Obstruction::Residue(_) => "nonconstant-residue",
            };
            write_parts(
                &mut out,
                &o.x.variable,
                &n,
                &p.argument,
                &p.input,
                None,
                obstruction,
                &p.conditions,
            );
        }
    }
    Ok(out)
}

/// Rust-only: the readable conditions.
fn w_readable_conditions(out: &mut String, conditions: &[ExpReadableCondition]) {
    w_list(out, conditions, |out, c| {
        out.push_str("{\"polynomial\":");
        match &c.polynomial {
            Some(p) => w_list(out, p.coefficients(), w_fraction),
            None => out.push_str("null"),
        }
        out.push_str(",\"origins\":");
        w_list(out, &c.origins, |out, o| {
            out.push_str("{\"category\":");
            write_str(out, &o.category);
            out.push_str(",\"path\":");
            write_str(out, &o.path);
            out.push('}');
        });
        out.push_str(&alloc::format!(",\"alwaysTrue\":{}}}", c.always_true));
    });
}

/// The answer with its readable form and proof, when the exponentials cancel: PORT1's rational decision on the
/// surviving rational integrand.
fn solve_cancelled(
    ctx: &mut Ctx,
    o: &FormalDomain,
    n: &ExpNormalization,
    v: &QFraction,
    hook: AnswerHook,
) -> Res<String> {
    let candidate = rational_candidate(ctx, o, v)?;
    let mut answer = String::from("{\"variable\":");
    write_str(&mut answer, &o.x.variable);
    answer.push_str(",\"integrand\":");
    w_fraction(&mut answer, v);
    w_basis_restrictions(&mut answer, n);
    w_answer_tail(&mut answer, &candidate);
    hook(ctx, "antiderivative", &answer);
    let certificate = certify_rational(ctx, o, v, &candidate)?;
    // The readable form's conditions come from the answer; the restrictions over the basis stay in the answer.
    let normalization = Normalization {
        values: Vec::new(),
        restrictions: Vec::new(),
        integrand: v.clone(),
    };
    let readable = readable_rational(ctx, o, &normalization, &candidate)?;
    let proof = RationalProof { candidate, certificate };
    let bytes = encode_rational(ctx, &proof)?;
    let mut out = header("antiderivative");
    out.push_str(",\"answer\":");
    out.push_str(&answer);
    out.push_str(",\"readable\":");
    w_readable(&mut out, &readable);
    out.push_str(",\"proof\":\"");
    out.push_str(&base64(&bytes));
    out.push('"');
    Ok(out)
}

/// Solves a problem with exponential atoms (without the usage, which the caller appends).
pub fn solve_exponential(ctx: &mut Ctx, o: &FormalDomain, input: &NormalizationInput, hook: AnswerHook) -> Res<String> {
    let n = normalize_exponential(ctx, &o.fractions, input)?;
    let e = match construct_execution_input(ctx, &o.fractions, &o.x.variable, &n.classification)? {
        ExecutionInput::Rational(v) => return solve_cancelled(ctx, o, &n, &v, hook),
        ExecutionInput::Exponential(e) => e,
    };
    let candidate = exp_candidate(ctx, o, &e)?;
    let mut answer = String::new();
    write_exponential(&mut answer, &o.x.variable, &n, &e, &candidate);
    let elementary = matches!((&candidate.primitive, candidate.kind), (Some(_), ExpKind::Elementary));
    hook(
        ctx,
        if elementary {
            "exponential-antiderivative"
        } else {
            "non-elementary"
        },
        &answer,
    );
    let (outcome, readable, bytes) = match (&candidate.primitive, candidate.kind) {
        (Some(p), ExpKind::Elementary) => {
            let proof = certify_exponential(ctx, &e, &candidate)?;
            let r = readable_exponential(ctx, o, &n, &e, p, &candidate.conditions)?;
            let mut readable = String::from("{\"fieldPart\":");
            w_element(&mut readable, &r.field_part);
            readable.push_str(",\"xGroups\":");
            w_groups(&mut readable, &r.x_groups);
            readable.push_str(",\"tGroups\":");
            w_groups(&mut readable, &r.t_groups);
            readable.push_str(",\"exact\":");
            w_list(&mut readable, &r.exact, |out, (i, _)| {
                out.push_str(&alloc::format!("{i}"))
            });
            readable.push_str(",\"conditions\":");
            w_readable_conditions(&mut readable, &r.conditions);
            readable.push('}');
            ("exponential-antiderivative", readable, encode_exponential(ctx, &proof)?)
        }
        _ => {
            let proof = certify_nonelementary(ctx, &e, &candidate)?;
            debug_assert!(matches!(
                proof.obstruction,
                Obstruction::Residue(_) | Obstruction::Laurent(_)
            ));
            let conditions = readable_conditions(ctx, o, &n, &e, &candidate.conditions)?;
            let mut readable = String::from("{\"conditions\":");
            w_readable_conditions(&mut readable, &conditions);
            readable.push('}');
            ("non-elementary", readable, encode_nonelementary(ctx, &proof)?)
        }
    };
    let mut out = header(outcome);
    out.push_str(",\"answer\":");
    out.push_str(&answer);
    out.push_str(",\"readable\":");
    out.push_str(&readable);
    out.push_str(",\"proof\":\"");
    out.push_str(&base64(&bytes));
    out.push('"');
    Ok(out)
}
