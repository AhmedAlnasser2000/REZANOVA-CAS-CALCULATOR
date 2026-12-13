// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! What can start a term: symbols and styled words, numbers, brackets of every kind, fractions, roots, binomials,
//! accents, text, inline names, placeholders, in-token markers and big operators.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;

use crate::error::{ErrorKind, ParseError};
use crate::lex::{Spanned, Tok};
use crate::math::{MarkerAt, Parser, describe, letter};
use crate::tokens::Marker;
use crate::tree::{Accent, Atom, Base, BigOp, BigOpKind, Delim, Group, Level, Node, NodeKind, Src, Style, Unit};

/// Greek letters, by command name.
pub const GREEK: &[&str] = &[
    "alpha",
    "beta",
    "gamma",
    "delta",
    "epsilon",
    "varepsilon",
    "zeta",
    "eta",
    "theta",
    "vartheta",
    "iota",
    "kappa",
    "varkappa",
    "lambda",
    "mu",
    "nu",
    "xi",
    "omicron",
    "pi",
    "varpi",
    "rho",
    "varrho",
    "sigma",
    "varsigma",
    "tau",
    "upsilon",
    "phi",
    "varphi",
    "chi",
    "psi",
    "omega",
    "Gamma",
    "Delta",
    "Theta",
    "Lambda",
    "Xi",
    "Pi",
    "Sigma",
    "Upsilon",
    "Phi",
    "Psi",
    "Omega",
];

/// Other symbols, by command name.
pub const SYMBOLS: &[&str] = &["infty", "partial", "nabla", "hbar", "ell", "emptyset", "varnothing"];

/// Operator names that are LaTeX commands of their own; any other operator name is written `\operatorname{…}`.
pub const OPERATOR_NAMES: &[&str] = &[
    "sin", "cos", "tan", "cot", "sec", "csc", "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh", "coth", "exp",
    "ln", "log", "lg", "max", "min", "arg", "det", "gcd", "deg", "dim", "ker", "hom", "sup", "inf", "Pr",
];

fn style_of(cmd: &str) -> Option<Style> {
    Some(match cmd {
        "mathrm" => Style::Upright,
        "mathit" => Style::Italic,
        "mathbf" | "boldsymbol" => Style::Bold,
        "mathbb" => Style::Blackboard,
        "mathcal" => Style::Calligraphic,
        "mathsf" => Style::Sans,
        "operatorname" => Style::Operator,
        _ => return None,
    })
}

fn big_op(cmd: &str) -> Option<BigOpKind> {
    Some(match cmd {
        "sum" => BigOpKind::Sum,
        "prod" => BigOpKind::Prod,
        "int" => BigOpKind::Int,
        "iint" => BigOpKind::Iint,
        "iiint" => BigOpKind::Iiint,
        "oint" => BigOpKind::Oint,
        "lim" => BigOpKind::Lim,
        _ => return None,
    })
}

fn accent(cmd: &str) -> Option<Accent> {
    Some(match cmd {
        "overline" => Accent::Overline,
        "bar" => Accent::Bar,
        "tilde" => Accent::Tilde,
        "hat" => Accent::Hat,
        "vec" => Accent::Vec,
        "dot" => Accent::Dot,
        "ddot" => Accent::Ddot,
        _ => return None,
    })
}

/// The delimiter a `\left` token opens with.
fn open_delim(tok: Tok<'_>) -> Option<Delim> {
    Some(match tok {
        Tok::Char('(') => Delim::Paren,
        // MathLive writes a typed [ as \lbrack (W0B-1 WIRING1).
        Tok::Char('[') | Tok::Command("lbrack") => Delim::Bracket,
        Tok::Char('|') | Tok::Command("vert" | "lvert") => Delim::Bar,
        Tok::Char('.') => Delim::Null,
        Tok::Command("{" | "lbrace") => Delim::Brace,
        Tok::Command("|" | "Vert" | "lVert") => Delim::DoubleBar,
        Tok::Command("langle") => Delim::Angle,
        _ => return None,
    })
}

/// The delimiter a `\right` token closes with.
fn close_delim(tok: Tok<'_>) -> Option<Delim> {
    Some(match tok {
        Tok::Char(')') => Delim::Paren,
        Tok::Char(']') | Tok::Command("rbrack") => Delim::Bracket,
        Tok::Char('|') | Tok::Command("vert" | "rvert") => Delim::Bar,
        Tok::Char('.') => Delim::Null,
        Tok::Command("}" | "rbrace") => Delim::Brace,
        Tok::Command("|" | "Vert" | "rVert") => Delim::DoubleBar,
        Tok::Command("rangle") => Delim::Angle,
        _ => return None,
    })
}

/// Whether a group may open with `open` and close with `close`: the same kind, a parenthesis and a square bracket
/// in either order (intervals), or `\left.`/`\right.` on one side of a sized group.
fn pair_ok(open: Delim, close: Delim, sized: bool) -> bool {
    let interval = |d| matches!(d, Delim::Paren | Delim::Bracket);
    open == close || interval(open) && interval(close) || sized && (open == Delim::Null || close == Delim::Null)
}

fn text_of(src: &str, t: &Spanned<'_>) -> String {
    String::from(&src[t.start..t.end])
}

impl Parser<'_> {
    /// One term, before its postfix operators and scripts, with its source range.
    pub(crate) fn atom(&mut self) -> Result<Node, ParseError> {
        let start = self.peek().start;
        let kind = self.atom_kind()?;
        Ok(Node::at(kind, Src::new(start, self.lx.pos())))
    }

    fn atom_kind(&mut self) -> Result<NodeKind, ParseError> {
        let t = self.peek();
        match t.tok {
            Tok::Letter(c) => {
                self.bump();
                Ok(letter(c))
            }
            Tok::Number(n) => {
                self.bump();
                Ok(NodeKind::Number(n.into()))
            }
            Tok::Char('(') => self.group(Delim::Paren, &t),
            Tok::Char('[') | Tok::Command("lbrack") => self.group(Delim::Bracket, &t),
            Tok::Char('|') | Tok::Command("vert") => self.bar_group(false, &t),
            Tok::Command("|" | "Vert") => self.bar_group(true, &t),
            Tok::Command("{" | "lbrace") => self.group(Delim::Brace, &t),
            Tok::Command("lvert") => self.group(Delim::Bar, &t),
            Tok::Command("lVert") => self.group(Delim::DoubleBar, &t),
            Tok::Command("langle") => self.group(Delim::Angle, &t),
            Tok::Char('@') => {
                self.bump();
                match self.lx.read_ident() {
                    Some((s, e)) => Ok(NodeKind::Inline(self.lx.src()[s..e].into())),
                    None => self.err(ErrorKind::BadInline, &t),
                }
            }
            Tok::Open => {
                self.lx.seek(t.start);
                let span = self.lx.read_arg("{")?;
                let body = self.sub_range(span.0, span.1)?;
                Ok(NodeKind::Group(group(Delim::Invisible, Delim::Invisible, false, body)))
            }
            Tok::PreScripts => self.pre_scripts(&t),
            Tok::Command(name) => self.command(name, &t),
            Tok::Other(c) => self.err(ErrorKind::UnsupportedChar(c), &t),
            _ => self.err(ErrorKind::ExpectedOperand { found: describe(&t) }, &t),
        }
    }

    /// The contents of an argument span as an expression; `slot` names it when empty.
    fn arg(&self, span: (usize, usize), slot: &'static str) -> Result<Node, ParseError> {
        let src = self.lx.src();
        if src[span.0..span.1].trim().is_empty() {
            return Err(ParseError::new(ErrorKind::EmptySlot(slot), span.0, span.1));
        }
        self.sub_range(span.0, span.1)
    }

    /// The body of a group, read afresh (no bar groups are open inside it).
    fn inner(&mut self) -> Result<Node, ParseError> {
        let saved = (self.bars, self.double_bars);
        (self.bars, self.double_bars) = (0, 0);
        let body = self.expr(Level::Semicolon);
        (self.bars, self.double_bars) = saved;
        body
    }

    /// An unsized group opened by `t`.
    fn group(&mut self, open: Delim, t: &Spanned<'_>) -> Result<NodeKind, ParseError> {
        self.bump();
        let body = self.inner()?;
        let c = self.peek();
        let close = match (open, c.tok) {
            (Delim::Paren | Delim::Bracket, Tok::Char(')')) => Delim::Paren,
            (Delim::Paren | Delim::Bracket, Tok::Char(']') | Tok::Command("rbrack")) => Delim::Bracket,
            (Delim::Brace, Tok::Command("}" | "rbrace")) => Delim::Brace,
            (Delim::Bar, Tok::Command("rvert")) => Delim::Bar,
            (Delim::DoubleBar, Tok::Command("rVert")) => Delim::DoubleBar,
            (Delim::Angle, Tok::Command("rangle")) => Delim::Angle,
            (_, Tok::End) => return self.err(ErrorKind::Unclosed(text_of(self.lx.src(), t)), t),
            (
                _,
                Tok::Char(')' | ']') | Tok::Command("}" | "rbrace" | "rbrack" | "rvert" | "rVert" | "rangle" | "right"),
            ) => {
                let kind = ErrorKind::Mismatched {
                    open: text_of(self.lx.src(), t),
                    close: text_of(self.lx.src(), &c),
                };
                return self.err(kind, &c);
            }
            _ => return self.err(ErrorKind::Unexpected(describe(&c)), &c),
        };
        self.bump();
        Ok(NodeKind::Group(group(open, close, false, body)))
    }

    /// `| … |` or `‖ … ‖` without `\left`: closed by the next bar that cannot start a term.
    fn bar_group(&mut self, double: bool, t: &Spanned<'_>) -> Result<NodeKind, ParseError> {
        self.bump();
        let saved = (self.bars, self.double_bars);
        if double {
            (self.bars, self.double_bars) = (0, saved.1 + 1);
        } else {
            (self.bars, self.double_bars) = (saved.0 + 1, 0);
        }
        let body = self.expr(Level::Semicolon);
        (self.bars, self.double_bars) = saved;
        let body = body?;
        let c = self.peek();
        let closes = if double {
            matches!(c.tok, Tok::Command("|" | "Vert"))
        } else {
            matches!(c.tok, Tok::Char('|') | Tok::Command("vert"))
        };
        if !closes {
            return match c.tok {
                Tok::End => self.err(ErrorKind::Unclosed(text_of(self.lx.src(), t)), t),
                _ => self.err(ErrorKind::Unexpected(describe(&c)), &c),
            };
        }
        self.bump();
        let d = if double { Delim::DoubleBar } else { Delim::Bar };
        Ok(NodeKind::Group(group(d, d, false, body)))
    }

    /// `\left … \right …`.
    fn sized_group(&mut self, t: &Spanned<'_>) -> Result<NodeKind, ParseError> {
        self.bump();
        let d = self.bump();
        let Some(open) = open_delim(d.tok) else {
            return self.err(ErrorKind::BadDelimiter(describe(&d)), &d);
        };
        let body = self.inner()?;
        let r = self.peek();
        match r.tok {
            Tok::Command("right") => {}
            Tok::End => return self.err(ErrorKind::Unclosed("\\left".into()), t),
            _ => return self.err(ErrorKind::Unexpected(describe(&r)), &r),
        }
        self.bump();
        let c = self.bump();
        let Some(close) = close_delim(c.tok) else {
            return self.err(ErrorKind::BadDelimiter(describe(&c)), &c);
        };
        if !pair_ok(open, close, true) || open == Delim::Null && close == Delim::Null {
            let src = self.lx.src();
            return self.err(
                ErrorKind::Mismatched {
                    open: text_of(src, &d),
                    close: text_of(src, &c),
                },
                &c,
            );
        }
        Ok(NodeKind::Group(group(open, close, true, body)))
    }

    /// `{}` scripts and the symbol they belong to.
    fn pre_scripts(&mut self, t: &Spanned<'_>) -> Result<NodeKind, ParseError> {
        self.bump();
        let (mut sub, mut sup) = (None, None);
        loop {
            let s = self.peek();
            let slot = match s.tok {
                Tok::Sub => &mut sub,
                Tok::Sup => &mut sup,
                _ => break,
            };
            if slot.is_some() {
                return self.err(ErrorKind::DoubleScript(if s.tok == Tok::Sub { '_' } else { '^' }), &s);
            }
            self.bump();
            let span = self.lx.read_arg(if s.tok == Tok::Sub { "_" } else { "^" })?;
            *slot = Some(Box::new(self.script(span)?));
        }
        let at = self.peek();
        let starts = matches!(at.tok, Tok::Letter(_) | Tok::Command(_));
        match if starts {
            self.atom()?.kind
        } else {
            NodeKind::Placeholder
        } {
            NodeKind::Atom(mut a) if a.pre_sub.is_none() && a.pre_sup.is_none() => {
                (a.pre_sub, a.pre_sup) = (sub, sup);
                Ok(NodeKind::Atom(a))
            }
            _ => self.err(ErrorKind::PreScriptsWithoutSymbol, t),
        }
    }

    /// A command that starts a term.
    fn command(&mut self, name: &str, t: &Spanned<'_>) -> Result<NodeKind, ParseError> {
        if GREEK.contains(&name) {
            self.bump();
            return Ok(NodeKind::Atom(Atom::new(Base::Greek(name.into()), Style::Italic)));
        }
        if SYMBOLS.contains(&name) {
            self.bump();
            return Ok(NodeKind::Atom(Atom::new(Base::Symbol(name.into()), Style::Italic)));
        }
        if OPERATOR_NAMES.contains(&name) {
            self.bump();
            return Ok(NodeKind::Atom(Atom::new(Base::Word(name.into()), Style::Operator)));
        }
        let fixed = |base, style| Ok(NodeKind::Atom(Atom::new(base, style)));
        match name {
            "R" | "N" | "Z" | "Q" | "C" => {
                self.bump();
                fixed(Base::Letter(blackboard_letter(name)), Style::Blackboard)
            }
            "exponentialE" | "imaginaryI" | "imaginaryJ" | "differentialD" => {
                self.bump();
                fixed(Base::Letter(upright_letter(name)), Style::Upright)
            }
            "left" => self.sized_group(t),
            "frac" | "dfrac" | "tfrac" | "cfrac" | "binom" | "dbinom" | "tbinom" => {
                self.bump();
                let cmd = format!("\\{name}");
                let (a, b) = (self.lx.read_arg(&cmd)?, self.lx.read_arg(&cmd)?);
                if name.ends_with("frac") {
                    let (a, b) = (self.arg(a, "numerator")?, self.arg(b, "denominator")?);
                    Ok(NodeKind::Frac(Box::new(a), Box::new(b)))
                } else {
                    let (a, b) = (self.arg(a, "binomial's top")?, self.arg(b, "binomial's bottom")?);
                    Ok(NodeKind::Binom(Box::new(a), Box::new(b)))
                }
            }
            "sqrt" => {
                self.bump();
                let index = match self.lx.read_optional()? {
                    Some(span) => Some(Box::new(self.arg(span, "root's index")?)),
                    None => None,
                };
                let body = self.lx.read_arg("\\sqrt")?;
                Ok(NodeKind::Root {
                    index,
                    body: Box::new(self.arg(body, "radicand")?),
                })
            }
            "text" | "textrm" | "textnormal" | "mbox" => {
                self.bump();
                let (s, e) = self.lx.read_arg(&format!("\\{name}"))?;
                let text = &self.lx.src()[s..e];
                if text.trim().is_empty() {
                    return Err(ParseError::new(ErrorKind::EmptySlot("text"), s, e));
                }
                Ok(NodeKind::Text(text.into()))
            }
            "placeholder" => {
                self.bump();
                self.lx.read_optional()?;
                let (s, e) = self.lx.read_arg("\\placeholder")?;
                if !self.lx.src()[s..e].trim().is_empty() {
                    return self.err(ErrorKind::Unexpected("a filled placeholder".into()), t);
                }
                Ok(NodeKind::Placeholder)
            }
            "htmlData" => self.marker(t),
            "begin" => {
                self.bump();
                let (s, e) = self.lx.read_arg("\\begin")?;
                let env = String::from(&self.lx.src()[s..e]);
                Err(ParseError::new(
                    ErrorKind::UnsupportedEnvironment(env),
                    t.start,
                    self.lx.pos(),
                ))
            }
            _ => {
                if let Some(style) = style_of(name) {
                    return self.styled(name, style, t);
                }
                if let Some(kind) = big_op(name) {
                    return self.big_op(kind);
                }
                if let Some(a) = accent(name) {
                    self.bump();
                    let span = self.lx.read_arg(&format!("\\{name}"))?;
                    return Ok(NodeKind::Accent(a, Box::new(self.arg(span, "accent's argument")?)));
                }
                self.err(ErrorKind::UnknownCommand(name.into()), t)
            }
        }
    }

    /// `\mathrm{…}` and the other style commands: letters (and digits after the first letter), or one Greek letter.
    fn styled(&mut self, name: &str, style: Style, t: &Spanned<'_>) -> Result<NodeKind, ParseError> {
        self.bump();
        let raw = self.lx.read_arg(&format!("\\{name}"))?;
        let span = self.lx.trim(raw);
        let text = &self.lx.src()[span.0..span.1];
        let bad = || {
            Err(ParseError::new(
                ErrorKind::BadStyleContent(format!("\\{name}")),
                t.start,
                t.end,
            ))
        };
        let mut chars = text.chars();
        let base = match chars.next() {
            Some(c) if c.is_ascii_alphabetic() => {
                if !text.bytes().all(|b| b.is_ascii_alphanumeric()) {
                    return bad();
                }
                if text.len() == 1 {
                    Base::Letter(c)
                } else {
                    Base::Word(text.into())
                }
            }
            Some('\\') if GREEK.contains(&&text[1..]) => Base::Greek(text[1..].into()),
            _ => return bad(),
        };
        Ok(NodeKind::Atom(Atom::new(base, style)))
    }

    /// An in-token marker in term position: a meaning on one symbol, or a unit.
    fn marker(&mut self, t: &Spanned<'_>) -> Result<NodeKind, ParseError> {
        let Some(MarkerAt { marker, body, after }) = self.peek_marker()? else {
            return self.err(ErrorKind::Unexpected(describe(t)), t);
        };
        self.lx.seek(after);
        match marker {
            Marker::Sym(id) => match self.sub_range(body.0, body.1)?.kind {
                NodeKind::Atom(mut a) if a.meaning.is_none() => {
                    a.meaning = Some(id);
                    Ok(NodeKind::Atom(a))
                }
                _ => Err(ParseError::new(
                    ErrorKind::BadMarker("a meaning marks one symbol".into()),
                    t.start,
                    after,
                )),
            },
            Marker::Unit(id) => {
                let display = &self.lx.src()[body.0..body.1];
                if display.trim().is_empty() {
                    return Err(ParseError::new(ErrorKind::EmptySlot("unit's display"), body.0, body.1));
                }
                Ok(NodeKind::Unit(Unit {
                    id,
                    display: display.into(),
                }))
            }
            Marker::Unc(_) => Err(ParseError::new(
                ErrorKind::ExpectedOperand {
                    found: "an uncertainty marker".into(),
                },
                t.start,
                after,
            )),
        }
    }

    /// Σ, ∏, ∫, lim: limits in either order (`\limits` and `\nolimits` ignored), then the body.
    fn big_op(&mut self, kind: BigOpKind) -> Result<NodeKind, ParseError> {
        self.bump();
        let (mut sub, mut sup) = (None, None);
        loop {
            let s = self.peek();
            let slot = match s.tok {
                Tok::Command("limits" | "nolimits") => {
                    self.bump();
                    continue;
                }
                Tok::Sub => &mut sub,
                Tok::Sup => &mut sup,
                _ => break,
            };
            let c = if s.tok == Tok::Sub { '_' } else { '^' };
            if slot.is_some() {
                return self.err(ErrorKind::DoubleScript(c), &s);
            }
            self.bump();
            let span = self.lx.read_arg(if c == '_' { "_" } else { "^" })?;
            *slot = Some(Box::new(self.script(span)?));
        }
        let body = self.expr(Level::Multiplicative)?;
        Ok(NodeKind::BigOp(BigOp {
            kind,
            sub,
            sup,
            body: Box::new(body),
        }))
    }
}

fn blackboard_letter(name: &str) -> char {
    match name {
        "N" => 'N',
        "Z" => 'Z',
        "Q" => 'Q',
        "C" => 'C',
        _ => 'R',
    }
}

fn upright_letter(name: &str) -> char {
    match name {
        "exponentialE" => 'e',
        "imaginaryI" => 'i',
        "imaginaryJ" => 'j',
        _ => 'd',
    }
}

fn group(open: Delim, close: Delim, sized: bool, body: Node) -> Group {
    Group {
        open,
        close,
        sized,
        body: Box::new(body),
    }
}
