// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The answer document's math (Integration PORT4 G1): MathJSON trees as TypeScript's builders make them
//! (`exact-math.ts`, `exponential-math.ts`), the two exact LaTeX printers (`exact-arithmetic-latex.ts` and
//! `integration-schema.ts`'s `exactIntegrationMathLatex`), and the proved value `{canonicalLatex, mathJson}` with
//! `requireProvenCanonicalMathValue`'s bounds and messages.
//!
//! The trees use standard operators only, so TypeScript's operator checks always pass; Rust checks the bounds, which
//! can fail on a large answer, with TypeScript's traversal order and texts.

use std::collections::HashSet;

use rezanova_contract::json::Json;

/// `{num: text}`.
pub fn num(text: &str) -> Json {
    Json::object(vec![("num", Json::str(text))])
}

/// `[head, ...args]`.
pub fn op(head: &str, args: Vec<Json>) -> Json {
    let mut items = Vec::with_capacity(args.len() + 1);
    items.push(Json::str(head));
    items.extend(args);
    Json::Array(items)
}

/// Whether `t` is `{num: text}`.
pub fn is_num(t: &Json, text: &str) -> bool {
    matches!(t, Json::Object(pairs) if pairs.len() == 1 && pairs[0].0 == "num" && pairs[0].1.as_str() == Some(text))
}

/// A record coefficient `"n"` or `"n/d"` as `rationalTree` prints it.
pub fn rational_tree(c: &str) -> Json {
    match c.split_once('/') {
        Some((n, d)) if d != "1" => op("Divide", vec![num(n), num(d)]),
        Some((n, _)) => num(n),
        None => num(c),
    }
}

/// `x^i` as the builders print it: `x` itself for i = 1.
fn power(variable: &str, i: usize) -> Json {
    if i == 1 {
        Json::str(variable)
    } else {
        op("Power", vec![Json::str(variable), Json::int(i as i64)])
    }
}

/// The sum of the parts: `0`, the one part, or `Add`.
fn sum(mut parts: Vec<Json>) -> Json {
    match parts.len() {
        0 => num("0"),
        1 => parts.pop().expect("one part"),
        _ => op("Add", parts),
    }
}

/// `polynomialTree`: a polynomial over Q from its record coefficients (low to high).
pub fn polynomial_tree(coefficients: &[String], variable: &str) -> Json {
    let mut terms = Vec::new();
    for (i, c) in coefficients.iter().enumerate() {
        if c == "0" {
            continue;
        }
        let scalar = rational_tree(c);
        terms.push(if i == 0 {
            scalar
        } else if c == "1" {
            power(variable, i)
        } else {
            op("Multiply", vec![scalar, power(variable, i)])
        });
    }
    sum(terms)
}

/// `fractionTree`: a fraction over Q, the denominator left out when it is 1.
pub fn fraction_tree(n: &[String], d: &[String], variable: &str) -> Json {
    let numerator = polynomial_tree(n, variable);
    if d.len() == 1 && d[0].split_once('/').map_or(d[0].as_str(), |(n, _)| n) == "1" {
        numerator
    } else {
        op("Divide", vec![numerator, polynomial_tree(d, variable)])
    }
}

/// `powersTree`: coefficient trees times powers of `variable`, zeros left out and ones as the bare power.
pub fn powers_tree(coefficients: Vec<Json>, variable: &str) -> Json {
    let mut parts = Vec::new();
    for (i, c) in coefficients.into_iter().enumerate() {
        if is_num(&c, "0") {
            continue;
        }
        parts.push(if i == 0 {
            c
        } else if is_num(&c, "1") {
            power(variable, i)
        } else {
            op("Multiply", vec![c, power(variable, i)])
        });
    }
    sum(parts)
}

/// `freshName`: `base`, or `base_1`, `base_2`, … the first not used yet; it is then used.
pub fn fresh_name(base: &str, used: &mut HashSet<String>) -> String {
    let mut name = base.to_string();
    let mut i = 0;
    while used.contains(&name) {
        i += 1;
        name = format!("{base}_{i}");
    }
    used.insert(name.clone());
    name
}

const GREEK: [&str; 22] = [
    "alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta", "iota", "kappa", "lambda", "mu", "nu", "xi",
    "rho", "sigma", "tau", "upsilon", "phi", "chi", "psi", "omega",
];

/// `exactSymbolLatex`.
pub fn symbol_latex(name: &str) -> String {
    if GREEK.contains(&name) {
        return format!("\\{name}");
    }
    if let Some((letters, digits)) = name.split_once('_')
        && !letters.is_empty()
        && letters.bytes().all(|b| b.is_ascii_alphabetic())
        && !digits.is_empty()
        && digits.bytes().all(|b| b.is_ascii_digit())
    {
        return format!("{letters}_{{{digits}}}");
    }
    if name.encode_utf16().count() == 1 {
        name.to_string()
    } else {
        format!("\\mathrm{{{}}}", name.replace('_', "\\_"))
    }
}

/// Which printer: `exactArithmeticLatex` (rational answers) or `exactIntegrationMathLatex` (with `Exp`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Printer {
    /// `exactArithmeticLatex`.
    Arithmetic,
    /// `exactIntegrationMathLatex`.
    Integration,
}

/// The tree's LaTeX by `printer`. The trees here use only the operators both printers know.
pub fn latex(t: &Json, printer: Printer) -> String {
    match t {
        Json::Number(n) => rezanova_contract::json::number_text(*n),
        Json::String(s) => symbol_latex(s),
        Json::Object(pairs) => pairs[0].1.as_str().unwrap_or_default().to_string(),
        Json::Array(items) => {
            let head = items[0].as_str().unwrap_or_default();
            let args = &items[1..];
            let r = |i: usize| latex(&args[i], printer);
            match head {
                "Add" => args.iter().map(|a| latex(a, printer)).collect::<Vec<_>>().join("+"),
                "Multiply" => args
                    .iter()
                    .map(|a| format!("\\left({}\\right)", latex(a, printer)))
                    .collect(),
                "Negate" => format!("-\\left({}\\right)", r(0)),
                "Divide" | "Rational" => format!("\\frac{{{}}}{{{}}}", r(0), r(1)),
                "Power" => format!("\\left({}\\right)^{{{}}}", r(0), r(1)),
                "Exp" if printer == Printer::Integration => format!("\\exp\\left({}\\right)", r(0)),
                "NotEqual" if printer == Printer::Arithmetic => format!("{}\\ne {}", r(0), r(1)),
                _ => unreachable!("the answer trees use standard arithmetic only"),
            }
        }
        _ => unreachable!("the answer trees hold no booleans or nulls"),
    }
}

/// MathJSON's bounds (`math-json.ts`).
const MAX_NODES: usize = 2_000;
const MAX_DEPTH: usize = 64;
const MAX_BYTES: usize = 320_000;

/// `validateSerializableMathJson`'s bounds, in its order (values in pre-order, then the text's length): the failure's
/// reason and message, or none.
fn bounds(t: &Json) -> Option<(&'static str, String)> {
    let mut pending = vec![(t, 1usize)];
    let mut nodes = 0;
    while let Some((v, depth)) = pending.pop() {
        nodes += 1;
        if nodes > MAX_NODES {
            return Some(("node-limit", format!("MathJSON exceeds the {MAX_NODES} node limit.")));
        }
        if depth > MAX_DEPTH {
            return Some((
                "depth-limit",
                format!("MathJSON exceeds the {MAX_DEPTH} level depth limit."),
            ));
        }
        if let Json::Array(items) = v {
            for item in items[1..].iter().rev() {
                pending.push((item, depth + 1));
            }
        }
    }
    let bytes = t.to_text().len();
    (bytes > MAX_BYTES).then(|| ("byte-limit", format!("MathJSON exceeds the {MAX_BYTES} byte limit.")))
}

/// `provenMath` or `integrationMath`: `{canonicalLatex, mathJson}`, or `requireProvenCanonicalMathValue`'s message.
pub fn proven(t: Json, printer: Printer) -> Result<Json, String> {
    if let Some((reason, message)) = bounds(&t) {
        return Err(format!(
            "Producer MathJSON proof failed for calculus.integrals: {reason}: {message}"
        ));
    }
    let canonical = latex(&t, printer);
    Ok(Json::object(vec![
        ("canonicalLatex", Json::str(canonical)),
        ("mathJson", t),
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|c| c.to_string()).collect()
    }

    #[test]
    fn trees_and_latex_follow_the_typescript_builders() {
        let p = polynomial_tree(&s(&["1/4", "0", "1"]), "a");
        assert_eq!(
            p.to_text(),
            r#"["Add",["Divide",{"num":"1"},{"num":"4"}],["Power","a",2]]"#
        );
        assert_eq!(latex(&p, Printer::Arithmetic), r"\frac{1}{4}+\left(a\right)^{2}");
        assert_eq!(fraction_tree(&s(&[]), &s(&["1"]), "x").to_text(), r#"{"num":"0"}"#);
        let q = fraction_tree(&s(&["-3", "2"]), &s(&["1", "0", "1"]), "x");
        assert_eq!(
            latex(&q, Printer::Arithmetic),
            r"\frac{-3+\left(2\right)\left(x\right)}{1+\left(x\right)^{2}}"
        );
        let e = op("Exp", vec![Json::str("x")]);
        assert_eq!(
            latex(&op("Power", vec![e, Json::int(2)]), Printer::Integration),
            r"\left(\exp\left(x\right)\right)^{2}"
        );
        assert_eq!(symbol_latex("C_1"), "C_{1}");
        assert_eq!(symbol_latex("theta"), r"\theta");
        assert_eq!(symbol_latex("ab_c"), r"\mathrm{ab\_c}");
        let mut used = HashSet::from(["x".to_string(), "C".to_string()]);
        assert_eq!(fresh_name("C", &mut used), "C_1");
        assert_eq!(fresh_name("C", &mut used), "C_2");
    }

    #[test]
    fn the_proof_bounds_use_typescript_messages() {
        let wide = op("Add", (0..2_000).map(|_| Json::str("x")).collect());
        assert_eq!(
            proven(wide, Printer::Arithmetic).unwrap_err(),
            "Producer MathJSON proof failed for calculus.integrals: node-limit: MathJSON exceeds the 2000 node limit."
        );
        let mut deep = Json::str("x");
        for _ in 0..64 {
            deep = op("Negate", vec![deep]);
        }
        assert!(
            proven(deep, Printer::Arithmetic)
                .unwrap_err()
                .ends_with("depth-limit: MathJSON exceeds the 64 level depth limit.")
        );
    }
}
