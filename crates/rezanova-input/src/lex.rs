// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! LaTeX tokens, read on demand with their byte spans.
//!
//! Math-mode rules: whitespace is insignificant; spacing commands (`\,`, `\quad`, `~`) and display directives
//! (`\displaystyle`, `\big`) carry no mathematics and are skipped; an empty `{}` is skipped unless scripts follow it,
//! when it anchors pre-scripts (`{}_2F_1`). A command name is a backslash and letters, or a backslash and one other
//! character. Arguments follow TeX: a braced group, a command, or a single character (`\frac12` is ½).

use alloc::vec::Vec;

use crate::error::{ErrorKind, ParseError};

/// A token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tok<'a> {
    /// A Latin letter.
    Letter(char),
    /// Digits with an optional fractional part (`12`, `0.500`).
    Number(&'a str),
    /// A command, by its name without the backslash (`frac`, `{`, `|`, `%`).
    Command(&'a str),
    /// `{`
    Open,
    /// `}`
    Close,
    /// `^`
    Sup,
    /// `_`
    Sub,
    /// `'`
    Prime,
    /// `{}` followed by a script: the anchor of pre-scripts.
    PreScripts,
    /// Any other ASCII character.
    Char(char),
    /// A character outside ASCII.
    Other(char),
    /// The end of the input.
    End,
}

/// A token and its byte span.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spanned<'a> {
    /// The token.
    pub tok: Tok<'a>,
    /// Its first byte.
    pub start: usize,
    /// One past its last byte.
    pub end: usize,
}

/// Commands that are spacing or display directives only.
/// Spacing commands: reading skips them, and the problem checker does not mention them, because the page's editor
/// writes `\quad` for a typed space (user decision 2026-12-06, W0B-1 1c).
const SPACING_COMMANDS: &[&str] = &[
    ",",
    ";",
    ":",
    "!",
    " ",
    ">",
    "quad",
    "qquad",
    "enspace",
    "thinspace",
    "medspace",
    "thickspace",
    "negthinspace",
    "negmedspace",
    "negthickspace",
];

/// Display commands: reading skips them too, and the problem checker names them, because they only arrive in
/// pasted LaTeX.
const DISPLAY_COMMANDS: &[&str] = &[
    "displaystyle",
    "textstyle",
    "big",
    "Big",
    "bigg",
    "Bigg",
    "bigl",
    "Bigl",
    "biggl",
    "Biggl",
    "bigr",
    "Bigr",
    "biggr",
    "Biggr",
    "bigm",
    "Bigm",
    "biggm",
    "Biggm",
];

/// Whether reading skips the command `\name` as blank (`\limits` and `\nolimits` are skipped where they follow an
/// operator, not here).
fn is_blank_command(name: &str) -> bool {
    SPACING_COMMANDS.contains(&name) || DISPLAY_COMMANDS.contains(&name)
}

/// The display-only commands written in a source (`\displaystyle`, `\big`, `\limits`), which reading skips: their
/// byte ranges, in order (the problem checker's formatting hint). Spacing commands (`\,`, `\quad`, `~`) are skipped
/// too but not listed.
pub fn display_formatting(src: &str) -> Vec<(usize, usize)> {
    let lx = Lexer::new(src, 0, src.len());
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(c) = src[i..].chars().next() {
        if c == '\\' {
            let e = lx.command_end(i);
            let name = &src[i + 1..e];
            if DISPLAY_COMMANDS.contains(&name) || name == "limits" || name == "nolimits" {
                out.push((i, e));
            }
            i = e;
        } else {
            i += c.len_utf8();
        }
    }
    out
}

/// A lexer over `src[start..end]`.
#[derive(Clone, Debug)]
pub struct Lexer<'a> {
    src: &'a str,
    pos: usize,
    end: usize,
}

impl<'a> Lexer<'a> {
    /// A lexer over `src[start..end]`.
    pub fn new(src: &'a str, start: usize, end: usize) -> Lexer<'a> {
        Lexer { src, pos: start, end }
    }

    /// The source.
    pub fn src(&self) -> &'a str {
        self.src
    }

    /// The current byte position (before any blanks).
    pub fn pos(&self) -> usize {
        self.pos
    }

    /// The end of this lexer's range.
    pub fn end(&self) -> usize {
        self.end
    }

    /// Moves to `pos` (a position returned by this lexer).
    pub fn seek(&mut self, pos: usize) {
        self.pos = pos;
    }

    fn byte(&self, i: usize) -> Option<u8> {
        if i < self.end {
            Some(self.src.as_bytes()[i])
        } else {
            None
        }
    }

    fn char_at(&self, i: usize) -> Option<char> {
        if i < self.end {
            self.src[i..self.end].chars().next()
        } else {
            None
        }
    }

    fn skip_ws(&self, mut i: usize) -> usize {
        while let Some(b) = self.byte(i) {
            if b.is_ascii_whitespace() { i += 1 } else { break }
        }
        i
    }

    /// The end of the command name starting after the backslash at `i`.
    fn command_end(&self, i: usize) -> usize {
        let mut j = i + 1;
        match self.byte(j) {
            Some(b) if b.is_ascii_alphabetic() => {
                while matches!(self.byte(j), Some(b) if b.is_ascii_alphabetic()) {
                    j += 1;
                }
                j
            }
            Some(_) => j + self.char_at(j).map_or(1, char::len_utf8),
            None => j,
        }
    }

    /// The position after blanks starting at `i`.
    fn skip_blanks(&self, mut i: usize) -> usize {
        loop {
            i = self.skip_ws(i);
            match self.byte(i) {
                Some(b'~') => i += 1,
                Some(b'\\') => {
                    let e = self.command_end(i);
                    if is_blank_command(&self.src[i + 1..e]) {
                        i = e
                    } else {
                        return i;
                    }
                }
                Some(b'{') => {
                    let close = self.skip_ws(i + 1);
                    if self.byte(close) != Some(b'}') {
                        return i;
                    }
                    let after = self.skip_ws(close + 1);
                    if matches!(self.byte(after), Some(b'_' | b'^')) {
                        return i;
                    } else {
                        i = close + 1
                    }
                }
                _ => return i,
            }
        }
    }

    /// The next token, without consuming it.
    pub fn peek(&self) -> Spanned<'a> {
        let start = self.skip_blanks(self.pos);
        let Some(c) = self.char_at(start) else {
            return Spanned {
                tok: Tok::End,
                start: self.end,
                end: self.end,
            };
        };
        let (tok, end) = match c {
            '\\' => {
                let e = self.command_end(start);
                (Tok::Command(&self.src[start + 1..e]), e)
            }
            '{' => {
                let close = self.skip_ws(start + 1);
                if self.byte(close) == Some(b'}') {
                    (Tok::PreScripts, close + 1)
                } else {
                    (Tok::Open, start + 1)
                }
            }
            '}' => (Tok::Close, start + 1),
            '^' => (Tok::Sup, start + 1),
            '_' => (Tok::Sub, start + 1),
            '\'' => (Tok::Prime, start + 1),
            c if c.is_ascii_alphabetic() => (Tok::Letter(c), start + 1),
            c if c.is_ascii_digit() => {
                let mut e = start;
                while matches!(self.byte(e), Some(b) if b.is_ascii_digit()) {
                    e += 1;
                }
                if self.byte(e) == Some(b'.') && matches!(self.byte(e + 1), Some(b) if b.is_ascii_digit()) {
                    e += 1;
                    while matches!(self.byte(e), Some(b) if b.is_ascii_digit()) {
                        e += 1;
                    }
                }
                (Tok::Number(&self.src[start..e]), e)
            }
            c if c.is_ascii() => (Tok::Char(c), start + 1),
            c => (Tok::Other(c), start + c.len_utf8()),
        };
        Spanned { tok, start, end }
    }

    /// Consumes and returns the next token.
    pub fn bump(&mut self) -> Spanned<'a> {
        let t = self.peek();
        self.pos = t.end;
        t
    }

    /// The span of a braced group's contents starting at `open` (a `{`); the position after the closing brace.
    fn braced(&self, open: usize) -> Result<((usize, usize), usize), ParseError> {
        let mut depth = 0usize;
        let mut i = open;
        while let Some(b) = self.byte(i) {
            match b {
                b'\\' => {
                    i = self.command_end(i);
                    continue;
                }
                b'{' => depth += 1,
                b'}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(((open + 1, i), i + 1));
                    }
                }
                _ => {}
            }
            i += 1;
        }
        Err(ParseError::new(ErrorKind::Unclosed("{".into()), open, open + 1))
    }

    /// Reads a TeX argument: a braced group, a command, or one character. Returns the span of its contents (inside
    /// the braces for a group). `cmd` names the command for the error when the argument is missing.
    pub fn read_arg(&mut self, cmd: &str) -> Result<(usize, usize), ParseError> {
        let i = self.skip_ws(self.pos);
        let missing = || ParseError::new(ErrorKind::MissingArgument(cmd.into()), i, i);
        match self.byte(i) {
            None | Some(b'}' | b'^' | b'_') => Err(missing()),
            Some(b'{') => {
                let (span, after) = self.braced(i)?;
                self.pos = after;
                Ok(span)
            }
            Some(b'\\') => {
                let e = self.command_end(i);
                self.pos = e;
                Ok((i, e))
            }
            Some(_) => {
                let e = i + self.char_at(i).map_or(1, char::len_utf8);
                self.pos = e;
                Ok((i, e))
            }
        }
    }

    /// Reads an optional `[…]` argument (as of `\sqrt[n]{x}`), counting nested brackets outside braces; the
    /// delimiter after `\left` or `\right` does not count, so `\sqrt[\left[0,1\right)]{x}` reads.
    pub fn read_optional(&mut self) -> Result<Option<(usize, usize)>, ParseError> {
        let open = self.skip_ws(self.pos);
        if self.byte(open) != Some(b'[') {
            return Ok(None);
        }
        let (mut depth, mut braces, mut i) = (0usize, 0usize, open);
        while let Some(b) = self.byte(i) {
            match b {
                b'\\' => {
                    let e = self.command_end(i);
                    let sized = matches!(&self.src[i + 1..e], "left" | "right");
                    i = e;
                    if sized {
                        let d = self.skip_ws(i);
                        i = match self.byte(d) {
                            Some(b'\\') => self.command_end(d),
                            Some(_) => d + self.char_at(d).map_or(1, char::len_utf8),
                            None => d,
                        };
                    }
                    continue;
                }
                b'{' => braces += 1,
                b'}' => braces = braces.saturating_sub(1),
                b'[' if braces == 0 => depth += 1,
                b']' if braces == 0 => {
                    depth -= 1;
                    if depth == 0 {
                        self.pos = i + 1;
                        return Ok(Some((open + 1, i)));
                    }
                }
                _ => {}
            }
            i += 1;
        }
        Err(ParseError::new(ErrorKind::Unclosed("[".into()), open, open + 1))
    }

    /// Reads a name written right after `@` (no blanks): a letter, then letters and digits.
    pub fn read_ident(&mut self) -> Option<(usize, usize)> {
        let start = self.pos;
        if !matches!(self.byte(start), Some(b) if b.is_ascii_alphabetic()) {
            return None;
        }
        let mut e = start;
        while matches!(self.byte(e), Some(b) if b.is_ascii_alphanumeric()) {
            e += 1;
        }
        self.pos = e;
        Some((start, e))
    }

    /// The span with surrounding whitespace removed.
    pub fn trim(&self, (s, e): (usize, usize)) -> (usize, usize) {
        let t = &self.src[s..e];
        let lead = t.len() - t.trim_start().len();
        let trail = t.len() - t.trim_end().len();
        if lead == t.len() { (s, s) } else { (s + lead, e - trail) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec::Vec;

    fn toks(src: &str) -> Vec<Tok<'_>> {
        let mut lx = Lexer::new(src, 0, src.len());
        let mut out = Vec::new();
        loop {
            let t = lx.bump();
            if t.tok == Tok::End {
                return out;
            }
            out.push(t.tok);
        }
    }

    #[test]
    fn tokens_and_blanks() {
        use Tok::*;
        assert_eq!(
            toks("x_1 + 0.50"),
            [Letter('x'), Sub, Number("1"), Char('+'), Number("0.50")]
        );
        assert_eq!(
            toks("\\sin\\,x\\quad;~3."),
            [Command("sin"), Letter('x'), Char(';'), Number("3"), Char('.')]
        );
        assert_eq!(
            toks("\\{\\}\\|\\%"),
            [Command("{"), Command("}"), Command("|"), Command("%")]
        );
        assert_eq!(
            toks("{}_2F{ }x"),
            [PreScripts, Sub, Number("2"), Letter('F'), Letter('x')]
        );
        assert_eq!(toks("y'\\quadx"), [Letter('y'), Prime, Command("quadx")]);
        assert_eq!(toks("é\\"), [Other('é'), Command("")]);
    }

    #[test]
    fn arguments_follow_tex() {
        let src = "\\frac12";
        let mut lx = Lexer::new(src, 5, src.len());
        assert_eq!(lx.read_arg("\\frac"), Ok((5, 6)));
        assert_eq!(lx.read_arg("\\frac"), Ok((6, 7)));
        assert!(lx.read_arg("\\frac").is_err());
        let src = "{a{b}\\}c} \\alpha";
        let mut lx = Lexer::new(src, 0, src.len());
        assert_eq!(lx.read_arg("x"), Ok((1, 8)));
        assert_eq!(lx.read_arg("x"), Ok((10, 16)));
        let src = "[[n]{]}]{x}";
        let mut lx = Lexer::new(src, 0, src.len());
        assert_eq!(lx.read_optional(), Ok(Some((1, 7))));
        let src = "{x";
        assert!(Lexer::new(src, 0, 2).read_arg("x").is_err());
    }
}
