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

use super::{base64, header, w_answer_tail, w_fraction, w_groups, w_list, w_poly, w_readable, write_str};
use crate::admission::{FirstElement, QxElement};
use crate::decision::rational_candidate;
use crate::execution::{Ctx, Res};
use crate::execution_input::{ExecutionInput, ExponentialInput, construct_execution_input};
use crate::exp_certificate::{Obstruction, certify_nonelementary};
use crate::exp_decision::{ExpCandidate, ExpKind, exp_candidate};
use crate::exp_verify::certify_exponential;
use crate::first_primitive::FirstCondition;
use crate::multivariate::Mv;
use crate::normalize::{ExpNormalization, Normalization, NormalizationInput, QFraction, normalize_exponential};
use crate::primitive::FormalDomain;
use crate::proof::exp::encode_exponential;
use crate::proof::negative::encode_nonelementary;
use crate::proof::{RationalProof, encode_rational};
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
    out.push_str("{\"variable\":");
    write_str(out, variable);
    out.push_str(",\"argument\":");
    w_fraction(out, &e.admission.argument);
    out.push_str(",\"integrand\":");
    w_element(out, &e.input);
    w_basis_restrictions(out, n);
    match &c.primitive {
        Some(p) if c.kind == ExpKind::Elementary => {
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
        _ => {
            out.push_str(",\"obstruction\":");
            let name = if c.kind == ExpKind::Laurent {
                "laurent"
            } else {
                "nonconstant-residue"
            };
            write_str(out, name);
        }
    }
    w_conditions(out, &c.conditions);
    out.push('}');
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
fn solve_cancelled(ctx: &mut Ctx, o: &FormalDomain, n: &ExpNormalization, v: &QFraction) -> Res<String> {
    let candidate = rational_candidate(ctx, o, v)?;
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
    out.push_str(",\"answer\":{\"variable\":");
    write_str(&mut out, &o.x.variable);
    out.push_str(",\"integrand\":");
    w_fraction(&mut out, v);
    w_basis_restrictions(&mut out, n);
    w_answer_tail(&mut out, &proof.candidate);
    out.push_str(",\"readable\":");
    w_readable(&mut out, &readable);
    out.push_str(",\"proof\":\"");
    out.push_str(&base64(&bytes));
    out.push('"');
    Ok(out)
}

/// Solves a problem with exponential atoms (without the usage, which the caller appends).
pub fn solve_exponential(ctx: &mut Ctx, o: &FormalDomain, input: &NormalizationInput) -> Res<String> {
    let n = normalize_exponential(ctx, &o.fractions, input)?;
    let e = match construct_execution_input(ctx, &o.fractions, &o.x.variable, &n.classification)? {
        ExecutionInput::Rational(v) => return solve_cancelled(ctx, o, &n, &v),
        ExecutionInput::Exponential(e) => e,
    };
    let candidate = exp_candidate(ctx, o, &e)?;
    let mut answer = String::new();
    write_exponential(&mut answer, &o.x.variable, &n, &e, &candidate);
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
