// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The canonical LaTeX of Equation math (port of `equationMathLatex`, `src/lib/result-contract/equation-math-latex.ts`,
//! with `exactSymbolLatex` from `exact-arithmetic-latex.ts`): structural and fully delimited, the `canonicalLatex`
//! every math value of an Equation document carries. TypeScript's validator rejects any other text, so it must be
//! equal byte for byte. Callers pass members of the grammar; the walk keeps an explicit stack, as TypeScript's does.

use rezanova_contract::json::{Json, number_text};

const GREEK: [&str; 22] = [
    "alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta", "iota", "kappa", "lambda", "mu", "nu", "xi",
    "rho", "sigma", "tau", "upsilon", "phi", "chi", "psi", "omega",
];

/// `exactSymbolLatex`: Greek names as commands, `name_<digits>` subscripted, one letter as itself, other names upright.
pub fn exact_symbol_latex(name: &str) -> String {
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
    if rezanova_contract::json::utf16_len(name) == 1 {
        name.to_string()
    } else {
        format!("\\mathrm{{{}}}", name.replace('_', "\\_"))
    }
}

fn constant(name: &str) -> Option<&'static str> {
    match name {
        "Pi" => Some("\\pi"),
        "ExponentialE" => Some("e"),
        "ImaginaryUnit" => Some("i"),
        _ => None,
    }
}

fn function(head: &str) -> Option<&'static str> {
    Some(match head {
        "Exp" => "\\exp",
        "Ln" => "\\ln",
        "Sin" => "\\sin",
        "Cos" => "\\cos",
        "Tan" => "\\tan",
        "Arcsin" => "\\arcsin",
        "Arccos" => "\\arccos",
        "Arctan" => "\\arctan",
        _ => return None,
    })
}

/// `String(x)` of a `{ num }` field.
fn string_of(v: Option<&Json>) -> String {
    match v {
        None => "undefined".to_string(),
        Some(Json::String(s)) => s.clone(),
        Some(Json::Number(x)) => number_text(*x),
        Some(Json::Bool(b)) => b.to_string(),
        Some(Json::Null) => "null".to_string(),
        Some(other) => other.to_text(),
    }
}

/// A leaf's LaTeX, or `None` for a call.
fn leaf(x: &Json) -> Option<String> {
    match x {
        Json::Number(n) => Some(number_text(*n)),
        Json::Object(_) => Some(string_of(x.get("num"))),
        Json::String(s) => Some(constant(s).map_or_else(|| exact_symbol_latex(s), str::to_string)),
        _ => None,
    }
}

/// `equationMathLatex`: the canonical LaTeX of a grammar member.
pub fn equation_math_latex(value: &Json) -> String {
    if let Some(s) = leaf(value) {
        return s;
    }
    // Post-order with an explicit stack: a call is visited after its arguments, whose results are popped in order.
    enum Step<'a> {
        Visit(&'a Json),
        Build(&'a Json),
    }
    let mut steps = vec![Step::Visit(value)];
    let mut results: Vec<String> = Vec::new();
    while let Some(step) = steps.pop() {
        match step {
            Step::Visit(x) => {
                if let Some(s) = leaf(x) {
                    results.push(s);
                    continue;
                }
                steps.push(Step::Build(x));
                let items = x.as_array().unwrap_or(&[]);
                for a in items.iter().skip(1).rev() {
                    steps.push(Step::Visit(a));
                }
            }
            Step::Build(x) => {
                let items = x.as_array().unwrap_or(&[]);
                let n = items.len().saturating_sub(1);
                let args: Vec<String> = results.split_off(results.len() - n);
                let r = |i: usize| args.get(i).cloned().unwrap_or_else(|| "undefined".to_string());
                let head = items.first().and_then(Json::as_str).unwrap_or("");
                let s = match head {
                    "Add" => args.join("+"),
                    "Multiply" => args.iter().map(|a| format!("\\left({a}\\right)")).collect(),
                    "Negate" => format!("-\\left({}\\right)", r(0)),
                    "Divide" | "Rational" => format!("\\frac{{{}}}{{{}}}", r(0), r(1)),
                    "Power" => format!("\\left({}\\right)^{{{}}}", r(0), r(1)),
                    "Sqrt" => format!("\\sqrt{{{}}}", r(0)),
                    "Root" => format!("\\sqrt[{}]{{{}}}", r(1), r(0)),
                    "Abs" => format!("\\left|{}\\right|", r(0)),
                    "Log" => format!("\\log_{{{}}}\\left({}\\right)", r(1), r(0)),
                    "LambertW" => format!("W_{{{}}}\\left({}\\right)", if n == 2 { "-1" } else { "0" }, r(0)),
                    other => format!("{}\\left({}\\right)", function(other).unwrap_or("undefined"), r(0)),
                };
                results.push(s);
            }
        }
    }
    results.pop().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rezanova_contract::json::parse;

    #[test]
    fn canonical_latex_as_typescript_writes_it() {
        // equationMathLatex(JSON.parse(text)) in Node 24.
        for (text, want) in [
            ("2", "2"),
            (r#"{"num":"123456789012345678901"}"#, "123456789012345678901"),
            (r#""x""#, "x"),
            (r#""r_1""#, "r_{1}"),
            (r#""alpha""#, "\\alpha"),
            (r#""xy""#, "\\mathrm{xy}"),
            (r#""a_b""#, "\\mathrm{a\\_b}"),
            (r#""Pi""#, "\\pi"),
            (r#"["Add","x",1,["Negate","y"]]"#, "x+1+-\\left(y\\right)"),
            (r#"["Multiply",2,"x"]"#, "\\left(2\\right)\\left(x\\right)"),
            (r#"["Rational",-3,4]"#, "\\frac{-3}{4}"),
            (r#"["Power","x",["Rational",1,2]]"#, "\\left(x\\right)^{\\frac{1}{2}}"),
            (r#"["Root","x",3]"#, "\\sqrt[3]{x}"),
            (r#"["Sqrt",["Add","x",1]]"#, "\\sqrt{x+1}"),
            (r#"["Log","x",2]"#, "\\log_{2}\\left(x\\right)"),
            (r#"["LambertW","x",-1]"#, "W_{-1}\\left(x\\right)"),
            (r#"["LambertW","x"]"#, "W_{0}\\left(x\\right)"),
            (
                r#"["Exp",["Multiply","ImaginaryUnit","Pi"]]"#,
                "\\exp\\left(\\left(i\\right)\\left(\\pi\\right)\\right)",
            ),
            (r#"["Abs",["Arctan","x"]]"#, "\\left|\\arctan\\left(x\\right)\\right|"),
        ] {
            assert_eq!(equation_math_latex(&parse(text).expect("parse")), want, "{text}");
        }
    }
}
