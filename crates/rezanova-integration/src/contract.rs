// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L7 (G5): the boundary contract, versioned JSON documents in INPUT1's style (`rezanova-input`'s contract).
//!
//! **`rezanova-integration/problem` version 1, the input** (built by the TypeScript adapter from today's lowering):
//! - `variable`;
//! - `nodes` in the TypeScript kernel's visiting order: `{"q":F}` and `{"exp":F}` atoms; `{"add":[l,r]}`, `sub`,
//!   `mul` and `div`; `{"neg":c}`; `{"pow":[c,"k"]}`;
//! - `root`, `supplied` (`[{root, provenance}]`), and optional `limits` (`work` and `allocation` as decimal strings).
//!
//! A fraction F is `{"n":P,"d":P}`, and a polynomial P is a list of `"n"` or `"n/d"` strings from low to high.
//!
//! **`rezanova-integration/result` version 1, the output:**
//! - `outcome`: `antiderivative`, `exponential-antiderivative` or `non-elementary` (PORT2, [`exp`]), `unsupported`
//!   (outside one exponential family) or `error` (with `{"code"}`);
//! - `answer`: what the schema-7 projection reads; it is compared with the TypeScript referee byte for byte;
//! - Rust-only parts, never compared: `readable` (G4), `proof` (format v1, base64) and `usage`.
//!
//! [`solve_json`] always returns a result document: malformed input is an `invalid-input` error, never a panic.

pub mod exp;
pub mod json;

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::decision::{Candidate, integrate_rational};
use crate::execution::{Code, Ctx, Error, Limits, Res, demand};
use crate::integer::iparse;
use crate::normalize::{Node, Normalization, NormalizationInput, QFraction, Supplied};
use crate::poly::Poly;
use crate::primitive::{FormalDomain, QPoly, QPolyPoly};
use crate::proof::{RationalProof, encode_rational};
use crate::quadratic::Quad;
use crate::rational::Rational;
use crate::readable::{Group, Piece, Readable, readable_rational};
use crate::verify::certify_rational;
use json::{JSON_BOUNDS, Value, parse, write_str};

/// The contract version both documents carry.
pub const VERSION: u32 = 1;
/// The problem document's name.
pub const PROBLEM: &str = "rezanova-integration/problem";
/// The result document's name.
pub const RESULT: &str = "rezanova-integration/result";

/// The default budgets when a problem gives none: the same stop time as the TypeScript kernel's defaults (owner
/// decision, 2026-12-03), measured in PORT1 G5 (the PORT1 dossier's `g5-parity.md`). On the corpus cases TypeScript
/// spends at least 100 ms on, TypeScript runs out of its work budget (2·10¹⁰) after about 638 s and of its allocation
/// budget (10¹²) after about 308 s; the plain WebAssembly build spends this many of Rust's units in those times. Set
/// from measurements, never guessed; re-measure when the cost model or the kernel's speed changes.
pub const DEFAULT_LIMITS: Limits = Limits {
    work: 38_600_000_000,
    allocation: 11_600_000_000,
};

fn bad(reason: &str) -> Error {
    Error {
        code: Code::InvalidInput,
        reason: reason.into(),
    }
}

fn rational(ctx: &mut Ctx, v: &Value) -> Res<Rational> {
    let text = v.as_str().ok_or_else(|| bad("a rational must be a string"))?;
    let (n, d) = text.split_once('/').unwrap_or((text, "1"));
    let (n, d) = (iparse(ctx, n)?, iparse(ctx, d)?);
    demand(d.is_positive(), Code::InvalidInput, "rational denominator")?;
    let q = Rational::new(ctx, &n, &d)?;
    demand(
        *q.numerator() == n && *q.denominator() == d,
        Code::InvalidInput,
        "unreduced rational",
    )?;
    Ok(q)
}

fn poly(ctx: &mut Ctx, o: &FormalDomain, v: &Value) -> Res<QPoly> {
    let items = v.as_array().ok_or_else(|| bad("a polynomial must be a list"))?;
    let mut cs = Vec::with_capacity(items.len());
    for i in items {
        cs.push(rational(ctx, i)?);
    }
    o.x.make(ctx, cs)
}

fn fraction(ctx: &mut Ctx, o: &FormalDomain, v: &Value) -> Res<QFraction> {
    let (n, d) = (
        v.get("n").ok_or_else(|| bad("fraction n"))?,
        v.get("d").ok_or_else(|| bad("fraction d"))?,
    );
    let (n, d) = (poly(ctx, o, n)?, poly(ctx, o, d)?);
    demand(!d.is_zero(), Code::InvalidInput, "zero denominator")?;
    o.fractions.make(ctx, &n, &d)
}

fn index(v: &Value) -> Res<usize> {
    let n = v.as_int().ok_or_else(|| bad("an index must be an integer"))?;
    usize::try_from(n).map_err(|_| bad("negative index"))
}

fn pair(v: &Value) -> Res<(usize, usize)> {
    match v.as_array() {
        Some([l, r]) => Ok((index(l)?, index(r)?)),
        _ => Err(bad("a binary node takes [left, right]")),
    }
}

fn node(ctx: &mut Ctx, o: &FormalDomain, v: &Value) -> Res<Node> {
    let Value::Object(fields) = v else {
        return Err(bad("a node must be an object"));
    };
    let [(kind, body)] = fields.as_slice() else {
        return Err(bad("a node has one key"));
    };
    Ok(match kind.as_str() {
        "q" => Node::Rational(fraction(ctx, o, body)?),
        "exp" => Node::Exponential(fraction(ctx, o, body)?),
        "add" => Node::Add(pair(body)?.0, pair(body)?.1),
        "sub" => Node::Subtract(pair(body)?.0, pair(body)?.1),
        "mul" => Node::Multiply(pair(body)?.0, pair(body)?.1),
        "div" => Node::Divide(pair(body)?.0, pair(body)?.1),
        "neg" => Node::Negate(index(body)?),
        "pow" => match body.as_array() {
            Some([c, k]) => Node::Power(
                index(c)?,
                iparse(ctx, k.as_str().ok_or_else(|| bad("an exponent is a string"))?)?,
            ),
            _ => return Err(bad("pow takes [child, exponent]")),
        },
        _ => return Err(bad("unknown node kind")),
    })
}

/// A parsed problem document.
pub struct Problem {
    /// The integration variable's domain.
    pub domain: FormalDomain,
    /// The lowered integrand.
    pub input: NormalizationInput,
    /// The budgets.
    pub limits: Limits,
}

fn limit(v: Option<&Value>, default: u64) -> Res<u64> {
    match v {
        None => Ok(default),
        Some(v) => v
            .as_str()
            .and_then(|s| s.parse::<u64>().ok())
            .ok_or_else(|| bad("a limit is a decimal string")),
    }
}

/// Parses a problem document.
pub fn parse_problem(ctx: &mut Ctx, text: &str) -> Res<Problem> {
    let doc = parse(text, JSON_BOUNDS)?;
    demand(
        doc.get("contract").and_then(Value::as_str) == Some(PROBLEM),
        Code::InvalidInput,
        "not an Integration problem",
    )?;
    demand(
        doc.get("version").and_then(Value::as_int) == Some(VERSION as i64),
        Code::InvalidInput,
        "the version is not 1",
    )?;
    let variable = doc
        .get("variable")
        .and_then(Value::as_str)
        .ok_or_else(|| bad("variable"))?;
    let domain = FormalDomain::new(variable)?;
    let nodes = doc.get("nodes").and_then(Value::as_array).ok_or_else(|| bad("nodes"))?;
    let mut parsed = Vec::with_capacity(nodes.len());
    for n in nodes {
        parsed.push(node(ctx, &domain, n)?);
    }
    let root = index(doc.get("root").ok_or_else(|| bad("root"))?)?;
    let mut supplied = Vec::new();
    for s in doc
        .get("supplied")
        .and_then(Value::as_array)
        .ok_or_else(|| bad("supplied"))?
    {
        let root = index(s.get("root").ok_or_else(|| bad("supplied root"))?)?;
        let provenance = s
            .get("provenance")
            .and_then(Value::as_str)
            .ok_or_else(|| bad("supplied provenance"))?;
        supplied.push(Supplied {
            root,
            provenance: provenance.into(),
        });
    }
    let limits = doc.get("limits");
    let limits = Limits {
        work: limit(limits.and_then(|l| l.get("work")), DEFAULT_LIMITS.work)?,
        allocation: limit(limits.and_then(|l| l.get("allocation")), DEFAULT_LIMITS.allocation)?,
    };
    Ok(Problem {
        domain,
        input: NormalizationInput {
            nodes: parsed,
            root,
            supplied,
        },
        limits,
    })
}

pub(crate) fn w_rational(out: &mut String, q: &Rational) {
    let n = q.numerator().to_string_decimal();
    if q.is_integer() {
        write_str(out, &n);
    } else {
        write_str(out, &format!("{n}/{}", q.denominator().to_string_decimal()));
    }
}

pub(crate) fn w_list<T>(out: &mut String, items: &[T], each: impl Fn(&mut String, &T)) {
    out.push('[');
    for (i, x) in items.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        each(out, x);
    }
    out.push(']');
}

pub(crate) fn w_poly(out: &mut String, p: &Poly<Rational>) {
    w_list(out, p.coefficients(), w_rational);
}

pub(crate) fn w_poly2(out: &mut String, p: &QPolyPoly) {
    w_list(out, p.coefficients(), w_poly);
}

pub(crate) fn w_fraction(out: &mut String, f: &QFraction) {
    out.push_str("{\"n\":");
    w_poly(out, f.numerator());
    out.push_str(",\"d\":");
    w_poly(out, f.denominator());
    out.push('}');
}

pub(crate) fn w_quad(out: &mut String, q: &Quad) {
    out.push('[');
    w_rational(out, &q.a);
    out.push(',');
    w_rational(out, &q.b);
    out.push(']');
}

/// The compared answer: everything today's schema-7 projection reads.
pub fn write_answer(out: &mut String, variable: &str, normalization: &Normalization, candidate: &Candidate) {
    out.push_str("{\"variable\":");
    write_str(out, variable);
    out.push_str(",\"integrand\":");
    w_fraction(out, &normalization.integrand);
    out.push_str(",\"restrictions\":");
    w_list(out, &normalization.restrictions, |out, r| {
        out.push_str(&format!("{{\"node\":{},\"kind\":", r.node));
        write_str(out, r.kind.name());
        out.push_str(",\"provenance\":");
        write_str(out, &r.provenance);
        out.push_str(",\"value\":");
        w_fraction(out, &r.value);
        out.push('}');
    });
    w_answer_tail(out, candidate);
}

/// The rational answer's tail, from the rational part to the end of the answer.
pub(crate) fn w_answer_tail(out: &mut String, candidate: &Candidate) {
    out.push_str(",\"rationalPart\":");
    w_fraction(out, &candidate.rational_part);
    out.push_str(",\"terms\":");
    w_list(out, &candidate.terms, |out, t| {
        out.push_str("{\"modulus\":");
        w_poly(out, &t.modulus);
        out.push_str(",\"weight\":");
        w_poly(out, &t.weight);
        out.push_str(",\"argument\":");
        w_poly2(out, &t.argument);
        out.push_str(",\"norm\":");
        w_poly(out, &t.norm);
        out.push('}');
    });
    let k = &candidate.conditions;
    out.push_str(",\"conditions\":{\"inputDenominator\":");
    w_poly(out, &k.input_denominator);
    out.push_str(",\"rationalDenominator\":");
    w_poly(out, &k.rational_denominator);
    out.push_str(",\"logNorms\":");
    w_list(out, &k.log_norms, w_poly);
    out.push_str("}}");
}

/// Readable log groups (PORT1 G4; PORT2 G4 for the logs in x and in t).
pub(crate) fn w_groups(out: &mut String, groups: &[Group]) {
    w_list(out, groups, |out, g| {
        out.push_str("{\"field\":");
        write_str(out, &g.field.to_string_decimal());
        out.push_str(",\"factors\":");
        w_list(out, &g.factors, |out, f| {
            out.push_str(&format!("{{\"term\":{},\"modulus\":", f.term));
            w_poly(out, &f.modulus);
            out.push('}');
        });
        out.push_str(",\"pieces\":");
        w_list(out, &g.pieces, |out, p| match p {
            Piece::Log {
                coefficient,
                numerator,
                denominator,
                absolute,
            } => {
                out.push_str("{\"log\":{\"coefficient\":");
                w_quad(out, coefficient);
                out.push_str(",\"numerator\":");
                w_list(out, numerator, w_quad);
                out.push_str(",\"denominator\":");
                w_list(out, denominator, w_quad);
                out.push_str(&format!(",\"absolute\":{absolute}}}}}"));
            }
            Piece::Atan { coefficient, argument } => {
                out.push_str("{\"atan\":{\"coefficient\":");
                w_quad(out, coefficient);
                out.push_str(",\"argument\":");
                w_list(out, argument, w_quad);
                out.push_str("}}");
            }
            Piece::RootSum { modulus, argument } => {
                out.push_str("{\"rootSum\":{\"modulus\":");
                w_poly(out, modulus);
                out.push_str(",\"argument\":");
                w_poly2(out, argument);
                out.push_str("}}");
            }
        });
        out.push('}');
    });
}

pub(crate) fn w_readable(out: &mut String, r: &Readable) {
    out.push_str("{\"rationalPart\":");
    w_fraction(out, &r.rational_part);
    out.push_str(",\"groups\":");
    w_groups(out, &r.groups);
    out.push_str(",\"conditions\":");
    w_list(out, &r.conditions, |out, c| {
        out.push_str("{\"polynomial\":");
        w_poly(out, &c.polynomial);
        out.push_str(",\"origins\":");
        w_list(out, &c.origins, |out, o| {
            out.push_str("{\"category\":");
            write_str(out, &o.category);
            out.push_str(",\"path\":");
            write_str(out, &o.path);
            out.push('}');
        });
        out.push_str(&format!(",\"alwaysTrue\":{}}}", c.always_true));
    });
    out.push('}');
}

/// Standard base64 with padding.
pub fn base64(bytes: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for (i, shift) in [18, 12, 6, 0].into_iter().enumerate() {
            if i <= chunk.len() {
                out.push(A[((n >> shift) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

pub(crate) fn header(outcome: &str) -> String {
    format!("{{\"contract\":\"{RESULT}\",\"version\":{VERSION},\"outcome\":\"{outcome}\"")
}

pub(crate) fn finish(mut out: String, ctx: &Ctx) -> String {
    let u = ctx.usage();
    out.push_str(&format!(
        ",\"usage\":{{\"work\":\"{}\",\"allocation\":\"{}\"}}}}",
        u.work, u.allocation
    ));
    out
}

/// A failure's result document. The reason follows the usage, outside every compared part (PORT4 G1: the page's
/// error documents carry it, as TypeScript's messages do).
pub(crate) fn failure(e: &Error, ctx: &Ctx) -> String {
    let mut out = if e.code == Code::Unsupported {
        header("unsupported")
    } else {
        let mut out = header("error");
        out.push_str(&format!(",\"error\":{{\"code\":\"{}\"}}", e.code.name()));
        out
    };
    let mut out = finish(core::mem::take(&mut out), ctx);
    out.pop();
    out.push_str(",\"reason\":");
    write_str(&mut out, &e.reason);
    out.push('}');
    out
}

/// What the solver hands over before it checks its answer (PORT4 G1, the page's early answer): the context so far,
/// the outcome, and the compared answer exactly as the result document will carry it.
pub type AnswerHook<'a> = &'a mut dyn FnMut(&Ctx, &str, &str);

/// Solves a problem document and returns its result document.
pub fn solve_json(text: &str) -> String {
    let mut setup = Ctx::new(DEFAULT_LIMITS);
    match parse_problem(&mut setup, text) {
        Ok(problem) => solve_problem(&problem, &mut |_, _, _| {}),
        Err(e) => failure(&e, &Ctx::new(DEFAULT_LIMITS)),
    }
}

/// Solves a parsed problem and returns its result document; `hook` hears the answer before it is checked.
pub fn solve_problem(problem: &Problem, hook: AnswerHook) -> String {
    let ctx = &mut Ctx::new(problem.limits);
    let o = &problem.domain;
    let exponential = problem.input.nodes.iter().any(|n| matches!(n, Node::Exponential(_)));
    let solved = (|| -> Res<String> {
        if exponential {
            return exp::solve_exponential(ctx, o, &problem.input, hook);
        }
        let (normalization, candidate) = integrate_rational(ctx, o, &problem.input)?;
        let mut answer = String::new();
        write_answer(&mut answer, &o.x.variable, &normalization, &candidate);
        hook(ctx, "antiderivative", &answer);
        let certificate = certify_rational(ctx, o, &normalization.integrand, &candidate)?;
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
    })();
    match solved {
        Ok(out) => finish(out, ctx),
        Err(e) => failure(&e, ctx),
    }
}

/// `current − saved` as one problem: the saved nodes follow the current ones, then their difference.
fn difference(current: &NormalizationInput, saved: &NormalizationInput) -> NormalizationInput {
    let offset = current.nodes.len();
    let mut nodes = current.nodes.clone();
    nodes.extend(saved.nodes.iter().map(|n| match n {
        Node::Add(l, r) => Node::Add(l + offset, r + offset),
        Node::Subtract(l, r) => Node::Subtract(l + offset, r + offset),
        Node::Multiply(l, r) => Node::Multiply(l + offset, r + offset),
        Node::Divide(l, r) => Node::Divide(l + offset, r + offset),
        Node::Negate(c) => Node::Negate(c + offset),
        Node::Power(c, k) => Node::Power(c + offset, k.clone()),
        atom => atom.clone(),
    }));
    nodes.push(Node::Subtract(current.root, saved.root + offset));
    NormalizationInput {
        root: nodes.len() - 1,
        nodes,
        supplied: Vec::new(),
    }
}

/// Checks a saved proof without solving (PORT4 G1, the page's saved files) and returns the result document the solve
/// returns, without its `readable` part. The proof is replayed against the `saved` problem (no producer runs); when the
/// page's `current` problem is another one, its integrand must equal the saved one (their difference normalizes to
/// zero, as TypeScript's correspondence showed), and the document carries the current problem's restrictions with the
/// saved answer. `outcome` is the saved outcome; a proof of another integrand is a `verification-failed` error.
pub fn verify_problem(
    current: &Problem,
    saved: &Problem,
    outcome: &str,
    bytes: &[u8],
    bounds: crate::proof::wire::Bounds,
) -> String {
    let ctx = &mut Ctx::new(current.limits);
    let o = &current.domain;
    let exponential = current.input.nodes.iter().any(|n| matches!(n, Node::Exponential(_)));
    let checked = (|| -> Res<String> {
        demand(
            current.domain.variable() == saved.domain.variable(),
            Code::DomainMismatch,
            "source differential binding",
        )?;
        if !core::ptr::eq(current, saved) {
            let zero = match crate::normalize::normalize_exponential(
                ctx,
                &o.fractions,
                &difference(&current.input, &saved.input),
            )?
            .classification
            {
                crate::normalize::classify::Classification::Rational(v) => v.numerator().is_zero(),
                _ => false,
            };
            demand(
                zero,
                Code::VerificationFailed,
                "saved integrand differs from current problem",
            )?;
        }
        let answer = match outcome {
            "antiderivative" if !exponential => {
                let (_, proof) = crate::proof::replay_rational(ctx, o, &saved.input, bytes, bounds)?;
                let normalization = crate::normalize::normalize(ctx, &o.fractions, &current.input)?;
                let mut answer = String::new();
                write_answer(&mut answer, &o.x.variable, &normalization, &proof.candidate);
                answer
            }
            "antiderivative" | "exponential-antiderivative" | "non-elementary"
                if exponential || outcome == "antiderivative" =>
            {
                exp::verify_exponential(ctx, o, &current.input, &saved.input, outcome, bytes, bounds)?
            }
            _ => {
                return Err(Error {
                    code: Code::VerificationFailed,
                    reason: "the proof belongs to another integrand".into(),
                });
            }
        };
        let mut out = header(outcome);
        out.push_str(",\"answer\":");
        out.push_str(&answer);
        out.push_str(",\"proof\":\"");
        out.push_str(&base64(bytes));
        out.push('"');
        Ok(out)
    })();
    match checked {
        Ok(out) => finish(out, ctx),
        Err(e) => failure(&e, ctx),
    }
}

/// The compared part of a result document: everything but `readable`, `proof` and `usage`.
pub fn compared_part(result: &str) -> Res<String> {
    // A result is this module's own output, so only the nesting is bounded: a large readable form or proof is
    // never refused here.
    let doc = parse(
        result,
        json::JsonBounds {
            bytes: usize::MAX,
            values: usize::MAX,
            ..JSON_BOUNDS
        },
    )?;
    let mut out = header(
        doc.get("outcome")
            .and_then(Value::as_str)
            .ok_or_else(|| bad("outcome"))?,
    );
    if let Some(code) = doc.get("error").and_then(|e| e.get("code")).and_then(Value::as_str) {
        out.push_str(&format!(",\"error\":{{\"code\":\"{code}\"}}"));
    }
    if let Some(start) = result.find(",\"answer\":") {
        let rest = &result[start..];
        let end = rest
            .find(",\"readable\":")
            .ok_or_else(|| bad("answer without readable"))?;
        out.push_str(&rest[..end]);
    }
    out.push('}');
    Ok(out)
}
