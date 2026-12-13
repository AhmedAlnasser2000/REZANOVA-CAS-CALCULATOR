// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The binder-text rule (port of `binderTextProblem`, `src/lib/input-language/text.ts`): maths opens with `\(` and
//! closes with `\)`, never nested and never empty; prose holds no `\`, `_`, `^`, `{` or `}`. Characters are code
//! points, and "empty" maths holds only what JavaScript's `String.prototype.trim` removes.

/// Whether JavaScript's `trim` removes `c` (ECMAScript WhiteSpace and LineTerminator).
pub fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\u{9}' | '\u{a}' | '\u{b}' | '\u{c}' | '\u{d}' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'
    )
}

/// Why a binder text is malformed, or `None` when it is well formed.
pub fn binder_text_problem(text: &str) -> Option<&'static str> {
    let mut chars = text.chars();
    let mut in_math = false;
    let mut empty = true;
    while let Some(c) = chars.next() {
        if !in_math {
            if c == '\\' {
                match chars.next() {
                    Some('(') => {
                        in_math = true;
                        empty = true;
                    }
                    Some(')') => return Some("closes maths it never opened"),
                    _ => return Some("has LaTeX in its prose"),
                }
            } else if matches!(c, '_' | '^' | '{' | '}') {
                return Some("has LaTeX in its prose");
            }
            continue;
        }
        if c == '\\' {
            match chars.next() {
                Some(')') => {
                    if empty {
                        return Some("has empty maths");
                    }
                    in_math = false;
                }
                Some('(') => return Some("nests maths"),
                _ => empty = false,
            }
        } else if !is_js_whitespace(c) {
            empty = false;
        }
    }
    in_math.then_some("leaves maths open")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_typescript_reads_texts() {
        // binderTextProblem(text) in Node 24.
        for (text, want) in [
            ("plain prose", None),
            ("Solve for \\(x\\).", None),
            ("a_b", Some("has LaTeX in its prose")),
            ("\\frac", Some("has LaTeX in its prose")),
            ("\\)", Some("closes maths it never opened")),
            ("\\(  \\)", Some("has empty maths")),
            ("\\(\u{feff}\\)", Some("has empty maths")),
            ("\\(\u{85}\\)", None),
            ("\\(x \\(y\\)\\)", Some("nests maths")),
            ("\\(x", Some("leaves maths open")),
            ("\\(\\", Some("leaves maths open")),
            ("trailing \\", Some("has LaTeX in its prose")),
            ("\\(\\alpha\\)", None),
        ] {
            assert_eq!(binder_text_problem(text), want, "{text:?}");
        }
    }
}
