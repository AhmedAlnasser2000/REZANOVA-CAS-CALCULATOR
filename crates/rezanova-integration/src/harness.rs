// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The differential-vector harness (PORT1 G5): the canonical text of `tools/integration-port/text.ts`, read and written
//! in Rust, and the replay of the G1 and G2 vectors. Test support only: the product WebAssembly module never refers to
//! it, so the linker leaves it out (`tools/integration-port/wasm-parity.mjs --product` checks the module's bytes).
//!
//! One source for both runs: the native tests (`tests/vectors.rs`, `tests/vectors_g2.rs`) and the WebAssembly
//! harness export (`rint_vectors` in `rezanova-integration-wasm`) call [`replay_g1`] and [`replay_g2`], so the
//! vectors check the same code natively and inside both WebAssembly builds. Malformed text is an error, never a
//! panic: a panic would abort the WebAssembly module. PORT2's vectors are replayed by [`exp`], PORT3 G1's by
//! [`factor`], PORT3 G2a's by [`g2a`], G2b's by [`g2b`], G3a's by [`g3a`], G3b1's by [`g3b1`], G3b2a's by
//! [`g3b2a`], G3b2b's by [`g3b2b`], G3c's by [`g3c`], G4a's by [`g4a`], G4b's by [`g4b`], G5a's by [`g5a`], G5b's by [`g5b`]; PORT4 G2a's by [`port4_g2a`], G2b's by [`port4_g2b`].

pub mod exp;
pub mod factor;
pub mod g2a;
pub mod g2b;
pub mod g3a;
pub mod g3b1;
pub mod g3b2a;
pub mod g3b2b;
pub mod g3c;
pub mod g4a;
pub mod g4b;
pub mod g5a;
pub mod g5b;
pub mod g5c;
pub mod g6;
pub(crate) mod hyper_shape;
pub mod port4_g10;
pub mod port4_g11;
pub mod port4_g12;
pub mod port4_g13;
pub mod port4_g15a;
pub mod port4_g15b;
pub mod port4_g15c;
pub mod port4_g15d;
pub mod port4_g15e;
pub mod port4_g17;
pub mod port4_g2a;
pub mod port4_g2b;
pub mod port4_g3;
pub mod port4_g3r;
pub mod port4_g4;
pub mod port4_g5;
pub mod port4_g7;
pub mod port4_g8;
pub mod port4_g9;

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use crate::decision::integrate_rational;
use crate::execution::{Code, Ctx, Error, Limits};
use crate::factor::factor_rational;
use crate::field::RationalField;
use crate::integer::iparse;
use crate::normalize::{Node as Expr, NormalizationInput, QFraction, Supplied};
use crate::poly::{Poly, PolyRing, extended_gcd, pseudo_divide};
use crate::primitive::FormalDomain;
use crate::quotient::Quotient;
use crate::rational::Rational;
use crate::rational_function::FractionField;
use crate::square_free::square_free;
use crate::subresultant::{IndexKind, Subresultants, subresultants};

/// A harness result: the error is a message naming what went wrong.
pub type R<T> = Result<T, String>;

fn err(e: Error) -> String {
    format!("{}: {}", e.code.name(), e.reason)
}

/// A generous context for replaying vectors (the vectors pin values, not budgets).
pub fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: u64::MAX / 4,
        allocation: u64::MAX / 4,
    })
}

/// A parsed value: an atom or a bracketed list.
pub enum Node {
    /// A token.
    Atom(String),
    /// A bracketed list.
    List(Vec<Node>),
}

/// Parses `[…]` text (nested lists of atoms) with an explicit stack.
pub fn parse(text: &str) -> R<Node> {
    let spaced = text.replace('[', " [ ").replace(']', " ] ");
    let mut stack: Vec<Vec<Node>> = Vec::new();
    let mut done: Option<Node> = None;
    for token in spaced.split_whitespace() {
        if done.is_some() {
            return Err(format!("trailing text in {text}"));
        }
        let node = match token {
            "[" => {
                stack.push(Vec::new());
                continue;
            }
            "]" => Node::List(stack.pop().ok_or_else(|| format!("unbalanced ] in {text}"))?),
            atom => Node::Atom(atom.into()),
        };
        match stack.last_mut() {
            Some(top) => top.push(node),
            None => done = Some(node),
        }
    }
    match (done, stack.is_empty()) {
        (Some(node), true) => Ok(node),
        _ => Err(format!("incomplete value {text}")),
    }
}

/// `n` or `n/d`.
pub fn rational(c: &mut Ctx, node: &Node) -> R<Rational> {
    let Node::Atom(s) = node else {
        return Err("expected a rational".into());
    };
    let (n, d) = s.split_once('/').unwrap_or((s, "1"));
    let (n, d) = (iparse(c, n).map_err(err)?, iparse(c, d).map_err(err)?);
    Rational::new(c, &n, &d).map_err(err)
}

/// A polynomial over Q.
pub fn qx(c: &mut Ctx, r: &PolyRing<RationalField>, node: &Node) -> R<Poly<Rational>> {
    let Node::List(items) = node else {
        return Err("expected a polynomial".into());
    };
    let mut cs = Vec::with_capacity(items.len());
    for n in items {
        cs.push(rational(c, n)?);
    }
    r.make(c, cs).map_err(err)
}

/// Polynomials over Q[t].
pub type QT = PolyRing<PolyRing<RationalField>>;

/// A polynomial over Q[t].
pub fn qtx(c: &mut Ctx, r: &QT, node: &Node) -> R<Poly<Poly<Rational>>> {
    let Node::List(items) = node else {
        return Err("expected a polynomial over Q[t]".into());
    };
    let mut cs = Vec::with_capacity(items.len());
    for n in items {
        cs.push(qx(c, &r.base, n)?);
    }
    r.make(c, cs).map_err(err)
}

/// The text of a rational.
pub fn q(v: &Rational) -> String {
    if v.is_integer() {
        v.numerator().to_string_decimal()
    } else {
        format!(
            "{}/{}",
            v.numerator().to_string_decimal(),
            v.denominator().to_string_decimal()
        )
    }
}

/// The text of a polynomial over Q.
pub fn px(p: &Poly<Rational>) -> String {
    format!("[{}]", p.coefficients().iter().map(q).collect::<Vec<_>>().join(" "))
}

/// The text of a polynomial over Q[t].
pub fn pxt(p: &Poly<Poly<Rational>>) -> String {
    format!("[{}]", p.coefficients().iter().map(px).collect::<Vec<_>>().join(" "))
}

/// A canonical fraction from `[num]/[den]` text.
pub fn fraction(c: &mut Ctx, o: &FormalDomain, text: &str) -> R<QFraction> {
    let (n, d) = text
        .split_once("]/[")
        .ok_or_else(|| format!("not a fraction: {text}"))?;
    let n = qx(c, &o.x, &parse(&format!("{n}]"))?)?;
    let d = qx(c, &o.x, &parse(&format!("[{d}"))?)?;
    o.fractions.make(c, &n, &d).map_err(err)
}

/// The text of a fraction.
pub fn show(f: &QFraction) -> String {
    format!("{}/{}", px(f.numerator()), px(f.denominator()))
}

fn index(s: &str) -> R<usize> {
    s.parse().map_err(|_| format!("not an index: {s}"))
}

fn pair(s: &str) -> R<(usize, usize)> {
    let (l, r) = s.split_once(',').ok_or_else(|| format!("not a pair: {s}"))?;
    Ok((index(l)?, index(r)?))
}

/// A lowered integrand from a G2 vector's node, root and supplied-restriction fields.
pub fn input(c: &mut Ctx, o: &FormalDomain, nodes: &str, root: &str, supplied: &str) -> R<NormalizationInput> {
    let mut parsed = Vec::new();
    for token in nodes.split(';') {
        let (kind, rest) = token.split_once(':').ok_or_else(|| format!("not a node: {token}"))?;
        parsed.push(match kind {
            "q" => Expr::Rational(fraction(c, o, rest)?),
            "exp" => Expr::Exponential(fraction(c, o, rest)?),
            "add" => Expr::Add(pair(rest)?.0, pair(rest)?.1),
            "sub" => Expr::Subtract(pair(rest)?.0, pair(rest)?.1),
            "mul" => Expr::Multiply(pair(rest)?.0, pair(rest)?.1),
            "div" => Expr::Divide(pair(rest)?.0, pair(rest)?.1),
            "neg" => Expr::Negate(index(rest)?),
            "pow" => {
                let (v, e) = rest.split_once(',').ok_or_else(|| format!("not a power: {rest}"))?;
                Expr::Power(index(v)?, iparse(c, e).map_err(err)?)
            }
            other => return Err(format!("unknown node {other}")),
        });
    }
    let mut restrictions = Vec::new();
    if supplied != "-" {
        for s in supplied.split(';') {
            let (root, provenance) = s.split_once(':').ok_or_else(|| format!("not a restriction: {s}"))?;
            restrictions.push(Supplied {
                root: index(root)?,
                provenance: provenance.into(),
            });
        }
    }
    Ok(NormalizationInput {
        nodes: parsed,
        root: index(root)?,
        supplied: restrictions,
    })
}

fn certificate<E>(
    s: &Subresultants<E>,
    item: impl Fn(&Poly<E>) -> String,
    scalar: impl Fn(&E) -> String,
) -> Vec<String> {
    let steps: Vec<String> = s
        .steps
        .iter()
        .map(|k| {
            let principal = k.negative_principal.as_ref().map_or(String::from("-"), &scalar);
            [
                k.pseudo.exponent.to_string(),
                scalar(&k.pseudo.multiplier),
                item(&k.pseudo.quotient),
                item(&k.pseudo.remainder),
                scalar(&k.divisor),
                item(&k.next),
                principal,
            ]
            .join(",")
        })
        .collect();
    let indexed: Vec<String> = s
        .indexed
        .iter()
        .map(|k| {
            let kind = if k.kind == IndexKind::Ordinary { "o" } else { "h" };
            [
                k.index.to_string(),
                kind.into(),
                k.degree.to_string(),
                scalar(&k.principal),
                item(&k.polynomial),
            ]
            .join(",")
        })
        .collect();
    let or_dash = |v: Vec<String>| if v.is_empty() { String::from("-") } else { v.join(";") };
    vec![
        format!("{},{}", s.input_degrees.0, s.input_degrees.1),
        String::from(if s.swapped { "swapped" } else { "kept" }),
        scalar(&s.resultant),
        or_dash(steps),
        or_dash(indexed),
    ]
}

fn operands(c: &mut Ctx, x: &PolyRing<RationalField>, inputs: &[Node]) -> R<(Poly<Rational>, Poly<Rational>)> {
    match inputs {
        [a, b] => Ok((qx(c, x, a)?, qx(c, x, b)?)),
        _ => Err("expected two polynomials".into()),
    }
}

fn operand(c: &mut Ctx, x: &PolyRing<RationalField>, inputs: &[Node]) -> R<Poly<Rational>> {
    match inputs {
        [a] => qx(c, x, a),
        _ => Err("expected one polynomial".into()),
    }
}

/// Runs one G1 operation on its inputs and prints the results in the canonical text.
pub fn run_g1(c: &mut Ctx, op: &str, inputs: &[Node]) -> R<Vec<String>> {
    let x = PolyRing::new(RationalField, "x").map_err(err)?;
    Ok(match op {
        "pdiv" => {
            let (a, b) = operands(c, &x, inputs)?;
            let d = pseudo_divide(c, &x, &a, &b).map_err(err)?;
            vec![
                d.exponent.to_string(),
                q(&d.multiplier),
                px(&d.quotient),
                px(&d.remainder),
            ]
        }
        "exgcd" => {
            let (a, b) = operands(c, &x, inputs)?;
            let g = extended_gcd(c, &x, &a, &b).map_err(err)?;
            vec![px(&g.gcd), px(&g.s), px(&g.t)]
        }
        "subres" => {
            let (a, b) = operands(c, &x, inputs)?;
            certificate(&subresultants(c, &x, &a, &b).map_err(err)?, px, q)
        }
        "fraction" => {
            let (a, b) = operands(c, &x, inputs)?;
            let f = FractionField::new(x.clone()).make(c, &a, &b).map_err(err)?;
            vec![px(f.numerator()), px(f.denominator())]
        }
        "squarefree" => {
            let p = operand(c, &x, inputs)?;
            let s = square_free(c, &x, &p).map_err(err)?;
            let parts: Vec<String> = s
                .factors
                .iter()
                .map(|f| format!("{}^{}", px(&f.factor), f.multiplicity))
                .collect();
            vec![
                q(&s.scalar),
                if parts.is_empty() {
                    String::from("-")
                } else {
                    parts.join(" ")
                },
            ]
        }
        "factor" => {
            let p = operand(c, &x, inputs)?;
            let f = factor_rational(c, &x, &p).map_err(err)?.ok_or("no factorization")?;
            let mut parts: Vec<String> = f.factors.iter().map(|(g, m)| format!("{}^{}", px(g), m)).collect();
            parts.sort();
            vec![q(&f.unit), parts.join(" ")]
        }
        "trace" => {
            let (m, v) = operands(c, &x, inputs)?;
            let k = Quotient::new(c, x, m).map_err(err)?;
            vec![q(&k.trace(c, &v).map_err(err)?)]
        }
        "subres-t" => {
            let xt: QT = PolyRing::new(PolyRing::new(RationalField, "t").map_err(err)?, "x").map_err(err)?;
            let (a, b) = match inputs {
                [a, b] => (qtx(c, &xt, a)?, qtx(c, &xt, b)?),
                _ => return Err("expected two polynomials over Q[t]".into()),
            };
            certificate(&subresultants(c, &xt, &a, &b).map_err(err)?, pxt, px)
        }
        other => return Err(format!("unknown vector operation {other}")),
    })
}

/// Runs one G2 vector's integrand through the rational decision and prints the normalization and the candidate.
pub fn run_g2(c: &mut Ctx, variable: &str, nodes: &str, root: &str, supplied: &str) -> R<Vec<String>> {
    let o = FormalDomain::new(variable).map_err(err)?;
    let input = input(c, &o, nodes, root, supplied)?;
    let (normalization, candidate) = match integrate_rational(c, &o, &input) {
        Ok(v) => v,
        Err(e) if e.code == Code::Unsupported => return Ok(vec!["unsupported".into()]),
        Err(e) => return Ok(vec![format!("error:{}", e.code.name())]),
    };
    let restrictions: Vec<String> = normalization
        .restrictions
        .iter()
        .map(|r| format!("{},{},{},{}", r.node, r.kind.name(), r.provenance, show(&r.value)))
        .collect();
    let restrictions = if restrictions.is_empty() {
        "-".into()
    } else {
        restrictions.join(";")
    };
    let terms: Vec<String> = candidate
        .terms
        .iter()
        .map(|t| [px(&t.modulus), px(&t.weight), pxt(&t.argument), px(&t.norm)].join(","))
        .collect();
    let terms = if terms.is_empty() { "-".into() } else { terms.join(";") };
    let k = &candidate.conditions;
    let mut conditions = vec![px(&k.input_denominator), px(&k.rational_denominator)];
    conditions.extend(k.log_norms.iter().map(px));
    Ok(vec![
        restrictions,
        show(&normalization.integrand),
        show(&candidate.rational_part),
        terms,
        conditions.join(";"),
    ])
}

fn mismatch(number: usize, name: &str, got: &[String], expected: &[&str]) -> String {
    format!("vector {number} ({name}): got {got:?}, expected {expected:?}")
}

/// Replays `g1.tsv`: the number of vectors checked, or the first mismatch.
pub fn replay_g1(text: &str) -> R<usize> {
    let mut checked = 0;
    for (number, line) in text.lines().enumerate() {
        let fields: Vec<&str> = line.split('\t').collect();
        let arrow = fields
            .iter()
            .position(|f| *f == "=>")
            .ok_or_else(|| format!("vector {} has no =>", number + 1))?;
        let mut inputs = Vec::with_capacity(arrow);
        for f in &fields[1..arrow] {
            inputs.push(parse(f)?);
        }
        let expected = &fields[arrow + 1..];
        let got = run_g1(&mut ctx(), fields[0], &inputs)
            .map_err(|e| format!("vector {} ({}): {e}", number + 1, fields[0]))?;
        if got != expected {
            return Err(mismatch(number + 1, fields[0], &got, expected));
        }
        checked += 1;
    }
    Ok(checked)
}

/// Replays `g2.tsv`: the number of vectors checked, or the first mismatch.
pub fn replay_g2(text: &str) -> R<usize> {
    let mut checked = 0;
    for (number, line) in text.lines().enumerate() {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 6 || f[5] != "=>" {
            return Err(format!("vector {} layout", number + 1));
        }
        let got =
            run_g2(&mut ctx(), f[1], f[2], f[3], f[4]).map_err(|e| format!("vector {} ({}): {e}", number + 1, f[0]))?;
        if got != f[6..] {
            return Err(mismatch(number + 1, f[0], &got, &f[6..]));
        }
        checked += 1;
    }
    Ok(checked)
}
