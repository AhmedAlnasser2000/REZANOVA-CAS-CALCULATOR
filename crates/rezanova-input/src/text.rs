// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Text the page shows: diagnostic messages, readings' texts and the titles of switches and fixes (W0B-1 WIRING1 part
//! 1b). Maths inside such text is wrapped in `\(…\)`, the delimiters LaTeX uses for maths in running text, so the page
//! renders the maths and prints the prose. Read as LaTeX tokens (a backslash and the next character are one token),
//! maths starts at the token `\(` and ends at the token `\)`; the prose between holds no LaTeX at all.

use alloc::string::String;

/// LaTeX as maths inside a text. The tokens `\(` and `\)` inside it (pasted text) become plain brackets, so the
/// delimiters stay unambiguous; blank LaTeX gives no maths at all.
pub fn math(latex: &str) -> String {
    let mut inner = String::with_capacity(latex.len());
    let mut chars = latex.trim().chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            inner.push(c);
            continue;
        }
        match chars.next() {
            Some(b @ ('(' | ')')) => inner.push(b),
            Some(next) => {
                inner.push('\\');
                inner.push(next);
            }
            None => inner.push('\\'),
        }
    }
    if inner.trim().is_empty() {
        return String::new();
    }
    alloc::format!("\\({inner}\\)")
}

/// A delimiter as written (`\left(`, `\Bigr]`, `\{`) as maths: the size and side commands dropped, so it renders
/// alone.
pub fn delimiter(written: &str) -> String {
    let mut d = written.trim();
    for prefix in [
        "\\middle", "\\Biggl", "\\Biggr", "\\biggl", "\\biggr", "\\Bigl", "\\Bigr", "\\bigl", "\\bigr", "\\Bigg",
        "\\bigg", "\\Big", "\\big", "\\left", "\\right",
    ] {
        if let Some(rest) = d.strip_prefix(prefix) {
            d = rest.trim_start();
            break;
        }
    }
    match d {
        // TeX's grouping braces, as written in an argument: words, since a lone brace is not maths.
        "{" => "an opening brace".into(),
        "}" => "a closing brace".into(),
        "" => alloc::format!("the fence {}", written.trim_start_matches('\\')),
        "." => "an invisible fence".into(),
        _ => math(d),
    }
}

/// A LaTeX command as written, with its backslash, in prose: the name in quotation marks without the backslash
/// (`\frac` is “frac”).
pub fn command(cmd: &str) -> String {
    match cmd.strip_prefix('\\').unwrap_or(cmd) {
        "" => "a lone backslash".into(),
        "\\" => "a line break".into(),
        name => alloc::format!("“{name}”"),
    }
}

/// Text quoted from the user's input in prose: in quotation marks, or as maths when it holds LaTeX.
pub fn mention(quoted: &str) -> String {
    if quoted.contains(['\\', '_', '^', '{', '}']) {
        math(quoted)
    } else {
        alloc::format!("“{quoted}”")
    }
}

/// Whether a text keeps to the form: maths only inside `\(…\)`, balanced and never nested, never empty, and no LaTeX
/// in the prose. The page relies on it; every binding test checks it.
pub fn well_formed(text: &str) -> Result<(), &'static str> {
    let mut chars = text.chars();
    let mut in_math = false;
    let mut segment_empty = true;
    while let Some(c) = chars.next() {
        if !in_math {
            match c {
                '\\' => match chars.next() {
                    Some('(') => {
                        in_math = true;
                        segment_empty = true;
                    }
                    Some(')') => return Err("closes maths it never opened"),
                    _ => return Err("has LaTeX in its prose"),
                },
                '_' | '^' | '{' | '}' => return Err("has LaTeX in its prose"),
                _ => {}
            }
            continue;
        }
        match c {
            '\\' => match chars.next() {
                Some(')') => {
                    if segment_empty {
                        return Err("has empty maths");
                    }
                    in_math = false;
                }
                Some('(') => return Err("nests maths"),
                _ => segment_empty = false,
            },
            c if !c.is_whitespace() => segment_empty = false,
            _ => {}
        }
    }
    if in_math { Err("leaves maths open") } else { Ok(()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maths_is_wrapped_and_its_own_delimiters_neutralised() {
        assert_eq!(math("x_n"), "\\(x_n\\)");
        assert_eq!(math("  \\sin x "), "\\(\\sin x\\)");
        assert_eq!(math("a\\(b\\)c"), "\\(a(b)c\\)");
        // A line break before a bracket is the token \\ then (, not the delimiter.
        assert_eq!(math("a\\\\)"), "\\(a\\\\)\\)");
        assert_eq!(math("  "), "");
        assert_eq!(well_formed(&math("a\\\\)")), Ok(()));
    }

    #[test]
    fn delimiters_render_alone() {
        assert_eq!(delimiter("\\left("), "\\((\\)");
        assert_eq!(delimiter("\\Bigr\\}"), "\\(\\}\\)");
        assert_eq!(delimiter("\\right."), "an invisible fence");
        assert_eq!(delimiter("\\left"), "the fence left");
        assert_eq!(delimiter("{"), "an opening brace");
        assert_eq!(command("\\frac"), "“frac”");
        assert_eq!(command("\\"), "a lone backslash");
        assert_eq!(command("\\\\"), "a line break");
    }

    #[test]
    fn the_form_is_checked() {
        assert_eq!(well_formed("plain words."), Ok(()));
        assert_eq!(well_formed("\\(x_n\\) could be a label."), Ok(()));
        assert_eq!(well_formed("x_n could be a label."), Err("has LaTeX in its prose"));
        assert_eq!(well_formed("\\(x"), Err("leaves maths open"));
        assert_eq!(well_formed("x\\)"), Err("closes maths it never opened"));
        assert_eq!(well_formed("\\( \\)"), Err("has empty maths"));
        assert_eq!(well_formed("\\(a \\(b\\)\\)"), Err("nests maths"));
        assert_eq!(well_formed("\\(\\left(x\\right)\\)"), Ok(()));
    }
}
