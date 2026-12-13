// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The math-row reader: MathLive LaTeX to the surface tree, by precedence climbing over the levels of
//! [`Level`] (lowest first): `;`, then `\mid` and `:`, `,`, `\iff`, `\implies`, `\lor`, `\land`, then `\lnot` and
//! the quantifiers, relation chains, set operators, additive operators, multiplicative operators, prefix signs,
//! juxtaposition, and postfix operators and scripts.
//!
//! - A juxtaposition keeps its items in order for the binder.
//! - A big operator (Σ, ∏, ∫, lim) takes as its body everything up to the next additive operator at its level.
//! - Bars: `|` opens a group where a term starts, and closes the innermost open bar group elsewhere. Every other
//!   bracket starts afresh, so `|f(|x|)|` reads as written.
//! - D°M′S″: degrees, arcminutes and arcseconds after numbers, written next to each other in that order, are one
//!   number (spec §15), so −30°15′ negates the whole angle.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::error::{ErrorKind, ParseError};
use crate::lex::{Lexer, Spanned, Tok};
use crate::tokens::{Marker, parse_marker};
use crate::tree::{Atom, Dms, Level, LoneOp, Node, NodeKind, Op, PostOp, PreOp, Quant, QuantKind, Scripts, Src};

/// Reads one math row.
pub fn parse_math(src: &str) -> Result<Node, ParseError> {
    parse_range(src, 0, src.len())
}

/// How deeply terms may nest: brackets, fractions, scripts, signs and postfix operators each add a level. Deeper
/// input is a typed [`ErrorKind::TooDeep`], never a stack overflow. 32 levels is far beyond hand-written
/// mathematics (the parity corpus never passes 7: seven nested cosines). Reading, printing and dropping a tree at the
/// limit fits a 1 MiB stack optimised and 2 MiB unoptimised (`tests/sweeps.rs` checks every kind of nesting). At Phase 2's close-out the bound rises to 256 with an 8 MiB stack for
/// every WebAssembly module (user decision, 2026-12-03); depth tests use this constant, never a literal.
pub const MAX_DEPTH: u32 = 32;

/// Reads `src[start..end]` as a whole expression.
pub(crate) fn parse_range(src: &str, start: usize, end: usize) -> Result<Node, ParseError> {
    Parser::new(src, start, end).whole()
}

impl Parser<'_> {
    /// Reads this parser's whole range as one expression.
    fn whole(mut self) -> Result<Node, ParseError> {
        let p = &mut self;
        let first = p.peek();
        let (start, end) = (p.lx.pos(), p.lx.end());
        if first.tok == Tok::End {
            return Err(ParseError::new(ErrorKind::Empty, start, end));
        }
        let node = p.expr(Level::Semicolon)?;
        p.expect_end()?;
        Ok(node)
    }

    /// Reads `src[start..end]` as a whole expression nested inside this one.
    pub(crate) fn sub_range(&self, start: usize, end: usize) -> Result<Node, ParseError> {
        let mut p = Parser::new(self.lx.src(), start, end);
        p.depth = self.depth;
        p.whole()
    }

    /// Enters one level of nesting, or fails with [`ErrorKind::TooDeep`]. The row itself is the first term, so
    /// the depth may reach `MAX_DEPTH + 1`.
    fn enter(&mut self) -> Result<(), ParseError> {
        if self.depth > MAX_DEPTH {
            let t = self.peek();
            return self.err(ErrorKind::TooDeep, &t);
        }
        self.depth += 1;
        Ok(())
    }
}

/// An in-token marker ahead of the reader: the marker, its body's span and the position after it.
pub(crate) struct MarkerAt {
    pub(crate) marker: Marker,
    pub(crate) body: (usize, usize),
    pub(crate) after: usize,
}

/// The reader's state over one range of the source.
pub(crate) struct Parser<'a> {
    pub(crate) lx: Lexer<'a>,
    /// Open bar groups `| |` and `‖ ‖` whose closing bar may end the current term.
    pub(crate) bars: u32,
    pub(crate) double_bars: u32,
    /// Nesting depth, shared with the parsers of nested ranges.
    depth: u32,
}

/// Describes a token for messages.
pub(crate) fn describe(t: &Spanned<'_>) -> String {
    match t.tok {
        // Text the page shows marks its maths (W0B-1 WIRING1 part 1b, `crate::text`).
        Tok::End => "the end of the row".into(),
        Tok::Char(c @ ('&' | '#' | '$' | '%' | '~')) | Tok::Other(c) => format!("“{c}”"),
        Tok::Letter(c) | Tok::Char(c) => crate::text::math(c.encode_utf8(&mut [0; 4])),
        Tok::Number(n) => crate::text::math(n),
        Tok::Command("htmlData") => "a token marker".into(),
        Tok::Command(c) => crate::text::command(&format!("\\{c}")),
        Tok::Open => "an opening brace".into(),
        Tok::Close => "a closing brace".into(),
        Tok::Sup => "a superscript mark".into(),
        Tok::Sub => "a subscript mark".into(),
        Tok::Prime => "a prime".into(),
        Tok::PreScripts => "empty braces before scripts".into(),
    }
}

/// The operator a token spells, by command name or character.
fn op_of(tok: Tok<'_>) -> Option<Op> {
    Some(match tok {
        Tok::Char(c) => match c {
            ';' => Op::Semicolon,
            ':' => Op::Colon,
            ',' => Op::Comma,
            '=' => Op::Eq,
            '<' => Op::Lt,
            '>' => Op::Gt,
            '+' => Op::Add,
            '-' => Op::Sub,
            '/' => Op::Slash,
            '*' => Op::Star,
            _ => return None,
        },
        Tok::Command(name) => match name {
            "mid" => Op::Mid,
            "colon" => Op::Colon,
            "iff" | "Leftrightarrow" | "Longleftrightarrow" => Op::Iff,
            "implies" | "Rightarrow" | "Longrightarrow" => Op::Implies,
            "lor" | "vee" => Op::Or,
            "land" | "wedge" => Op::And,
            "ne" | "neq" => Op::Ne,
            "lt" => Op::Lt,
            "le" | "leq" | "leqslant" => Op::Le,
            "gt" => Op::Gt,
            "ge" | "geq" | "geqslant" => Op::Ge,
            "in" => Op::In,
            "notin" => Op::NotIn,
            "subset" => Op::Subset,
            "subseteq" => Op::SubsetEq,
            "supset" => Op::Supset,
            "supseteq" => Op::SupsetEq,
            "to" | "rightarrow" => Op::To,
            "mapsto" => Op::MapsTo,
            "approx" => Op::Approx,
            "equiv" => Op::Equiv,
            "sim" => Op::Sim,
            "cup" => Op::Cup,
            "cap" => Op::Cap,
            "setminus" => Op::SetMinus,
            "pm" => Op::Pm,
            "mp" => Op::Mp,
            "cdot" => Op::Cdot,
            "times" => Op::Times,
            "div" => Op::Div,
            "circ" => Op::Compose,
            _ => return None,
        },
        _ => return None,
    })
}

/// Commands that never start a term: operators, closers and postfix operators.
fn ends_term(name: &str) -> bool {
    op_of(Tok::Command(name)).is_some()
        || matches!(
            name,
            "right"
                | "rvert"
                | "rVert"
                | "rangle"
                | "}"
                | "rbrace"
                | "%"
                | "degree"
                | "lnot"
                | "neg"
                | "forall"
                | "exists"
        )
}

/// What a superscript's contents are.
enum SupKind {
    Degree,
    /// Primes, then the rest of the superscript if any.
    Primes(u32, Option<(usize, usize)>),
    Plain((usize, usize)),
}

/// Scripts read after a base, not yet attached.
#[derive(Default)]
struct Pending {
    primes: u32,
    sub: Option<Box<Node>>,
    sup: Option<Box<Node>>,
}

impl<'a> Parser<'a> {
    pub(crate) fn new(src: &'a str, start: usize, end: usize) -> Parser<'a> {
        Parser {
            lx: Lexer::new(src, start, end),
            bars: 0,
            double_bars: 0,
            depth: 0,
        }
    }

    pub(crate) fn peek(&self) -> Spanned<'a> {
        self.lx.peek()
    }

    pub(crate) fn bump(&mut self) -> Spanned<'a> {
        self.lx.bump()
    }

    pub(crate) fn err<T>(&self, kind: ErrorKind, t: &Spanned<'_>) -> Result<T, ParseError> {
        Err(ParseError::new(kind, t.start, t.end))
    }

    /// Fails unless the range is used up, naming what is left.
    pub(crate) fn expect_end(&self) -> Result<(), ParseError> {
        let t = self.peek();
        match t.tok {
            Tok::End => Ok(()),
            Tok::Close => self.err(ErrorKind::UnexpectedClose("}".into()), &t),
            Tok::Char(c @ (')' | ']')) => self.err(ErrorKind::UnexpectedClose(c.into()), &t),
            Tok::Command(c @ ("right" | "rvert" | "rVert" | "rangle" | "}" | "rbrace")) => {
                self.err(ErrorKind::UnexpectedClose(format!("\\{c}")), &t)
            }
            _ => self.err(ErrorKind::Unexpected(describe(&t)), &t),
        }
    }

    /// The marker of an `\htmlData` at the next token, without consuming it; with the position after its body.
    pub(crate) fn peek_marker(&self) -> Result<Option<MarkerAt>, ParseError> {
        let t = self.peek();
        if t.tok != Tok::Command("htmlData") {
            return Ok(None);
        }
        let mut lx = self.lx.clone();
        lx.seek(t.end);
        let data = lx.read_arg("\\htmlData")?;
        let body = lx.read_arg("\\htmlData")?;
        let marker = parse_marker(&lx.src()[data.0..data.1])
            .map_err(|r| ParseError::new(ErrorKind::BadMarker(r), t.start, lx.pos()))?;
        Ok(Some(MarkerAt {
            marker,
            body,
            after: lx.pos(),
        }))
    }

    /// The binary operator at the next token, with the position after it.
    fn peek_op(&self) -> Result<Option<(Op, usize)>, ParseError> {
        let t = self.peek();
        if let Some(MarkerAt {
            marker: Marker::Unc(kind),
            body,
            after,
        }) = self.peek_marker()?
        {
            let inner = self.lx.trim(body);
            if &self.lx.src()[inner.0..inner.1] != "\\pm" {
                return Err(ParseError::new(
                    ErrorKind::BadMarker("an uncertainty marker shows \\(\\pm\\)".into()),
                    t.start,
                    after,
                ));
            }
            return Ok(Some((Op::Unc(kind), after)));
        }
        Ok(op_of(t.tok).map(|op| (op, t.end)))
    }

    /// An expression whose operators are all at `min` or tighter, by precedence climbing: a term, then chains of
    /// operators, each chain at one level and its operands at the tighter levels.
    pub(crate) fn expr(&mut self, min: Level) -> Result<Node, ParseError> {
        let mut lhs = self.operand(min)?;
        while let Some((op, _)) = self.peek_op()? {
            let level = op.level();
            if level < min {
                break;
            }
            let mut rest = Vec::new();
            while let Some((op, after)) = self.peek_op()? {
                if op.level() != level {
                    break;
                }
                self.lx.seek(after);
                rest.push((op, self.expr(level.next())?));
            }
            let src = Src::new(lhs.src.start, self.lx.pos());
            lhs = Node::at(NodeKind::Infix(Box::new(lhs), rest), src);
        }
        Ok(lhs)
    }

    /// A term, with the prefixes allowed at `min`: `\lnot` and the quantifiers at the logic levels, then signs.
    fn operand(&mut self, min: Level) -> Result<Node, ParseError> {
        self.enter()?;
        let node = self.operand_inner(min);
        self.depth -= 1;
        node
    }

    fn operand_inner(&mut self, min: Level) -> Result<Node, ParseError> {
        let t = self.peek();
        let kind = match t.tok {
            Tok::Command("lnot" | "neg") if min <= Level::Not => {
                self.bump();
                NodeKind::Prefix(PreOp::Not, Box::new(self.expr(Level::Not)?))
            }
            Tok::Command(q @ ("forall" | "exists")) if min <= Level::Not => {
                self.bump();
                let kind = if q == "forall" {
                    QuantKind::Forall
                } else {
                    QuantKind::Exists
                };
                let binder = self.expr(Level::Relation)?;
                let colon = self.peek();
                if !matches!(colon.tok, Tok::Char(':') | Tok::Command("colon")) {
                    return self.err(ErrorKind::ExpectedColon, &colon);
                }
                self.bump();
                let body = self.expr(Level::Iff)?;
                NodeKind::Quant(Quant {
                    kind,
                    binder: Box::new(binder),
                    body: Box::new(body),
                })
            }
            _ => {
                let op = match t.tok {
                    Tok::Char('-') => PreOp::Neg,
                    Tok::Char('+') => PreOp::Plus,
                    Tok::Command("pm") => PreOp::Pm,
                    Tok::Command("mp") => PreOp::Mp,
                    _ => return self.juxt(),
                };
                self.bump();
                NodeKind::Prefix(op, Box::new(self.operand(Level::Unary)?))
            }
        };
        Ok(Node::at(kind, Src::new(t.start, self.lx.pos())))
    }

    /// Whether the next token starts a term. A bar always opens a group where a term must start (`first`), and
    /// elsewhere only when no bar group is open.
    fn starts_term(&self, first: bool) -> Result<bool, ParseError> {
        let t = self.peek();
        Ok(match t.tok {
            Tok::Letter(_) | Tok::Number(_) | Tok::Open | Tok::PreScripts | Tok::Other(_) => true,
            Tok::Char('(' | '[' | '@') => true,
            Tok::Char('|') | Tok::Command("vert") => first || self.bars == 0,
            Tok::Command("|" | "Vert") => first || self.double_bars == 0,
            Tok::Command("htmlData") => !matches!(
                self.peek_marker()?,
                Some(MarkerAt {
                    marker: Marker::Unc(_),
                    ..
                })
            ),
            Tok::Command(name) => !ends_term(name),
            _ => false,
        })
    }

    /// Adjacent terms.
    fn juxt(&mut self) -> Result<Node, ParseError> {
        let mut items: Vec<Node> = Vec::new();
        while self.starts_term(items.is_empty())? {
            let item = self.postfix()?;
            let big = matches!(item.kind, NodeKind::BigOp(_));
            let merged = match (items.last_mut(), &item.kind) {
                (Some(last), NodeKind::Dms(b)) => match &mut last.kind {
                    NodeKind::Dms(a) if dms_follows(a, b) => {
                        merge_dms(a, b.clone());
                        last.src = last.src.cover(item.src);
                        true
                    }
                    _ => false,
                },
                _ => false,
            };
            if !merged {
                items.push(item);
            }
            if big {
                break;
            }
        }
        match items.len() {
            0 => {
                let t = self.peek();
                match t.tok {
                    Tok::Sup => self.err(ErrorKind::ScriptWithoutBase('^'), &t),
                    Tok::Sub => self.err(ErrorKind::ScriptWithoutBase('_'), &t),
                    Tok::Prime => self.err(ErrorKind::ScriptWithoutBase('\''), &t),
                    _ => self.err(ErrorKind::ExpectedOperand { found: describe(&t) }, &t),
                }
            }
            1 => Ok(items.remove(0)),
            _ => {
                let src = items[0].src.cover(items[items.len() - 1].src);
                Ok(Node::at(NodeKind::Juxt(items), src))
            }
        }
    }

    /// A term and its postfix operators and scripts; each operator wrapping the term adds a nesting level.
    fn postfix(&mut self) -> Result<Node, ParseError> {
        let mut node = self.atom()?;
        if matches!(node.kind, NodeKind::BigOp(_)) {
            return Ok(node);
        }
        let start = node.src.start;
        let mut s = Pending::default();
        let mut wraps = 0;
        loop {
            let t = self.peek();
            if matches!(t.tok, Tok::Char('!') | Tok::Command("%" | "degree")) || t.tok == Tok::Sup && s.sup.is_some() {
                wraps += 1;
                if self.depth - 1 + wraps > MAX_DEPTH {
                    return self.err(ErrorKind::TooDeep, &t);
                }
            }
            let before = self.lx.pos();
            match t.tok {
                Tok::Sup => {
                    self.bump();
                    let span = self.lx.read_arg("^")?;
                    match self.classify_sup(span) {
                        SupKind::Degree => {
                            let base = attach(node, core::mem::take(&mut s), &t, before)?;
                            node = degree(base, self.lx.pos());
                        }
                        SupKind::Primes(n, rest) => {
                            if s.primes > 0 || s.sup.is_some() {
                                return self.err(ErrorKind::DoubleScript('^'), &t);
                            }
                            s.primes = n;
                            if let Some(rest) = rest {
                                s.sup = Some(Box::new(self.script(rest)?));
                            }
                        }
                        SupKind::Plain(span) => {
                            if s.sup.is_some() {
                                return self.err(ErrorKind::DoubleScript('^'), &t);
                            }
                            s.sup = Some(Box::new(self.script(span)?));
                        }
                    }
                }
                Tok::Sub => {
                    self.bump();
                    if s.sub.is_some() {
                        return self.err(ErrorKind::DoubleScript('_'), &t);
                    }
                    let span = self.lx.read_arg("_")?;
                    s.sub = Some(Box::new(self.script(span)?));
                }
                Tok::Prime => {
                    self.bump();
                    if s.sup.is_some() {
                        return self.err(ErrorKind::DoubleScript('\''), &t);
                    }
                    s.primes += 1;
                }
                Tok::Char('!') | Tok::Command("%") => {
                    self.bump();
                    let op = if t.tok == Tok::Char('!') {
                        PostOp::Factorial
                    } else {
                        PostOp::Percent
                    };
                    let base = attach(node, core::mem::take(&mut s), &t, before)?;
                    node = Node::at(NodeKind::Postfix(op, Box::new(base)), Src::new(start, self.lx.pos()));
                }
                Tok::Command("degree") => {
                    self.bump();
                    let base = attach(node, core::mem::take(&mut s), &t, before)?;
                    node = degree(base, self.lx.pos());
                }
                _ => break,
            }
        }
        let end = self.peek();
        attach(node, s, &end, self.lx.pos())
    }

    fn classify_sup(&self, span: (usize, usize)) -> SupKind {
        let mut lx = Lexer::new(self.lx.src(), span.0, span.1);
        let first = lx.bump();
        if matches!(first.tok, Tok::Command("circ" | "degree")) && lx.peek().tok == Tok::End {
            return SupKind::Degree;
        }
        let mut lx = Lexer::new(self.lx.src(), span.0, span.1);
        let mut primes = 0;
        loop {
            match lx.peek().tok {
                Tok::Command("prime") => primes += 1,
                Tok::Command("doubleprime") => primes += 2,
                Tok::Command("tripleprime") => primes += 3,
                _ => break,
            }
            lx.bump();
        }
        if primes == 0 {
            return SupKind::Plain(span);
        }
        let rest = (lx.peek().start, span.1);
        SupKind::Primes(primes, if lx.peek().tok == Tok::End { None } else { Some(rest) })
    }

    /// A script's contents: a lone sign, a relation with no left side, or an expression.
    pub(crate) fn script(&self, span: (usize, usize)) -> Result<Node, ParseError> {
        let src = self.lx.src();
        let mut p = Parser::new(src, span.0, span.1);
        p.depth = self.depth;
        let first = p.peek();
        let lone = match first.tok {
            Tok::End => return Err(ParseError::new(ErrorKind::EmptySlot("script"), span.0, span.1)),
            Tok::Char('+') => Some(LoneOp::Plus),
            Tok::Char('-') => Some(LoneOp::Minus),
            Tok::Char('*') => Some(LoneOp::Star),
            Tok::Command("pm") => Some(LoneOp::Pm),
            Tok::Command("mp") => Some(LoneOp::Mp),
            _ => None,
        };
        if let Some(lone) = lone {
            let mut q = Parser::new(src, span.0, span.1);
            q.bump();
            if q.peek().tok == Tok::End {
                return Ok(Node::at(NodeKind::LoneOp(lone), Src::new(first.start, first.end)));
            }
        }
        if let Some((op, after)) = p.peek_op()?
            && op.level() == Level::Relation
        {
            p.lx.seek(after);
            let rhs = p.expr(Level::Set)?;
            p.expect_end()?;
            let src = Src::new(first.start, p.lx.pos());
            return Ok(Node::at(NodeKind::Bound(op, Box::new(rhs)), src));
        }
        self.sub_range(span.0, span.1)
    }
}

/// Wraps a base in a degree sign ending at `end`: a number becomes degrees of an angle.
fn degree(node: Node, end: usize) -> Node {
    let src = Src::new(node.src.start, end);
    match node.kind {
        NodeKind::Number(n) => Node::at(
            NodeKind::Dms(Dms {
                deg: Some(n),
                min: None,
                sec: None,
            }),
            src,
        ),
        _ => Node::at(NodeKind::Postfix(PostOp::Degree, Box::new(node)), src),
    }
}

/// Attaches scripts ending at `end` to their base.
fn attach(node: Node, s: Pending, at: &Spanned<'_>, end: usize) -> Result<Node, ParseError> {
    if s.primes == 0 && s.sub.is_none() && s.sup.is_none() {
        return Ok(node);
    }
    let src = Src::new(node.src.start, end);
    let double = |c| Err(ParseError::new(ErrorKind::DoubleScript(c), at.start, at.end));
    match node.kind {
        NodeKind::Atom(mut a) => {
            if s.primes > 0 {
                if a.primes > 0 || a.sup.is_some() {
                    return double('\'');
                }
                a.primes = s.primes;
            }
            if let Some(sub) = s.sub {
                if a.sub.is_some() {
                    return double('_');
                }
                a.sub = Some(sub);
            }
            if let Some(sup) = s.sup {
                if a.sup.is_some() {
                    return double('^');
                }
                a.sup = Some(sup);
            }
            Ok(Node::at(NodeKind::Atom(a), src))
        }
        NodeKind::Number(n) if s.primes > 0 => {
            if s.sub.is_some() || s.sup.is_some() {
                return double('\'');
            }
            let dms = match s.primes {
                1 => Dms {
                    deg: None,
                    min: Some(n),
                    sec: None,
                },
                2 => Dms {
                    deg: None,
                    min: None,
                    sec: Some(n),
                },
                _ => return Err(ParseError::new(ErrorKind::TooManyPrimes, at.start, at.end)),
            };
            Ok(Node::at(NodeKind::Dms(dms), src))
        }
        kind => {
            let base = Box::new(Node::at(kind, node.src));
            Ok(Node::at(
                NodeKind::Scripts(Scripts {
                    base,
                    primes: s.primes,
                    sub: s.sub,
                    sup: s.sup,
                }),
                src,
            ))
        }
    }
}

fn dms_parts(d: &Dms) -> [bool; 3] {
    [d.deg.is_some(), d.min.is_some(), d.sec.is_some()]
}

/// Whether `b`'s first part comes after `a`'s last.
fn dms_follows(a: &Dms, b: &Dms) -> bool {
    let last = dms_parts(a).iter().rposition(|&p| p);
    let first = dms_parts(b).iter().position(|&p| p);
    matches!((last, first), (Some(l), Some(f)) if f > l)
}

fn merge_dms(a: &mut Dms, b: Dms) {
    a.deg = a.deg.take().or(b.deg);
    a.min = a.min.take().or(b.min);
    a.sec = a.sec.take().or(b.sec);
}

/// A bare letter in italic.
pub(crate) fn letter(c: char) -> NodeKind {
    NodeKind::Atom(Atom::new(crate::tree::Base::Letter(c), crate::tree::Style::Italic))
}

#[cfg(test)]
pub(crate) fn sexp_of(src: &str) -> String {
    match parse_math(src) {
        Ok(n) => crate::sexp::sexp(&n),
        Err(e) => format!("error {} at {}..{}", e.kind.class(), e.start, e.end),
    }
}

#[cfg(test)]
mod tests {
    use super::sexp_of;

    #[test]
    fn precedence() {
        for (src, want) in [
            ("a+b\\cdot c=d", "((a + (b · c)) = d)"),
            ("-2x^2", "(neg (juxt 2 x^{2}))"),
            ("a-\\pm b", "(a - (pm b))"),
            ("0<a<b", "(0 < a < b)"),
            ("P\\land Q\\lor R\\implies S\\iff T", "((((P ∧ Q) ∨ R) ⇒ S) ⇔ T)"),
            ("\\lnot P\\land Q", "((not P) ∧ Q)"),
            ("x\\in A\\cup B", "(x ∈ (A ∪ B))"),
            ("x=1,y=2;z=3", "(((x = 1) , (y = 2)) ; (z = 3))"),
            ("\\{x\\mid x>0\\}", "(group {} (x ∣ (x > 0)))"),
            (
                "2\\sum_{k=0}^{n}a_k b_k+1",
                "((juxt 2 (sum _{(k = 0)} ^{n} (juxt a_{k} b_{k}))) + 1)",
            ),
            ("\\int x\\,dx+x=3", "(((int (juxt x d x)) + x) = 3)"),
            (
                "\\forall t\\in[-\\tau,0]:y(t)=1",
                "(forall (t ∈ (group [] ((neg \\tau) , 0))) ((juxt y (group () t)) = 1))",
            ),
            ("f\\circ g", "(f ∘ g)"),
        ] {
            assert_eq!(sexp_of(src), want, "{src}");
        }
    }

    #[test]
    fn bars_and_brackets() {
        for (src, want) in [
            ("|x|", "(group || x)"),
            ("||x|-1|", "(group || ((group || x) - 1))"),
            ("|a||b|", "(juxt (group || a) (group || b))"),
            ("|f(|x|)|", "(group || (juxt f (group () (group || x))))"),
            ("\\left|x\\right|", "(group L|| x)"),
            ("[0,1)", "(group [) (0 , 1))"),
            ("\\left[0,1\\right)", "(group L[) (0 , 1))"),
            // MathLive writes typed square brackets as \lbrack and \rbrack.
            ("\\left\\lbrack 0,1\\right\\rbrack", "(group L[] (0 , 1))"),
            ("\\lbrack 0,1)", "(group [) (0 , 1))"),
            ("\\left\\lbrack 0,1\\right)", "(group L[) (0 , 1))"),
            (
                "\\left.\\frac{d}{dx}x\\right|_{x=0}",
                "(scripts (group L.| (juxt (frac d (juxt d x)) x)) _{(x = 0)})",
            ),
            ("\\lvert x\\rvert", "(group || x)"),
            ("\\|v\\|", "(group ‖‖ v)"),
            ("{x+1}^2", "(scripts (group __ (x + 1)) ^{2})"),
        ] {
            assert_eq!(sexp_of(src), want, "{src}");
        }
    }

    #[test]
    fn scripts_primes_and_angles() {
        for (src, want) in [
            ("y'=y", "(y' = y)"),
            ("y''", "y''"),
            ("y^{\\prime\\prime}", "y''"),
            ("y'^2", "y'^{2}"),
            ("y^{\\prime 2}", "y'^{2}"),
            ("x_1^2", "x_{1}^{2}"),
            ("x^2_1", "x_{1}^{2}"),
            ("x^23", "(juxt x^{2} 3)"),
            ("\\frac12", "(frac 1 2)"),
            ("30^{\\circ}", "(dms 30 _ _)"),
            ("-30^{\\circ}15'", "(neg (dms 30 15 _))"),
            ("30^\\circ15^{\\prime}10^{\\prime\\prime}", "(dms 30 15 10)"),
            ("30^{\\circ}15^{\\circ}", "(juxt (dms 30 _ _) (dms 15 _ _))"),
            ("(x+5)^{\\circ}", "(deg (group () (x + 5)))"),
            ("x^{2}^{\\circ}", "(deg x^{2})"),
            ("x^{\\circ}", "(deg x)"),
            ("n!^2", "(scripts (! n) ^{2})"),
            ("5\\%", "(% 5)"),
            ("0^{+}", "(scripts 0 ^{+})"),
            ("\\mathbb{N}_{\\ge 1}", "bb:N_{(bound ≥ 1)}"),
            ("{}_2F_1", "[_{2}]F_{1}"),
            ("{}_a^{C}D_t^{\\alpha}", "[_{a}^{C}]D_{t}^{\\alpha}"),
            ("10^{-19}", "(scripts 10 ^{(neg 19)})"),
        ] {
            assert_eq!(sexp_of(src), want, "{src}");
        }
    }

    #[test]
    fn typed_errors() {
        for (src, want) in [
            ("", "error empty at 0..0"),
            ("\\Delta=", "error expected-operand at 7..7"),
            ("x^2^3", "error double-script at 3..4"),
            ("x__1", "error missing-argument at 2..2"),
            ("x_1_2", "error double-script at 3..4"),
            ("y^2'", "error double-script at 3..4"),
            ("^2", "error script-without-base at 0..1"),
            ("(x", "error unclosed at 0..1"),
            ("x)", "error unexpected-close at 1..2"),
            ("\\left(x\\right\\}", "error mismatched at 13..15"),
            ("\\left(x\\right]", "(group L(] x)"),
            ("\\mathtip{x}", "error unknown-command at 0..8"),
            ("x+\\quadx", "error unknown-command at 2..8"),
            ("\\frac{}{2}", "error empty-slot at 6..6"),
            ("\\frac{1}", "error missing-argument at 8..8"),
            ("\\mathrm{2+x}", "error bad-style-content at 0..7"),
            ("@ x", "error bad-inline at 0..1"),
            ("x\\htmlData{colour=red}{y}", "error bad-marker at 1..25"),
            ("15'''", "error too-many-primes at 5..5"),
            ("\\forall x P", "error expected-colon at 11..11"),
            ("x=1;", "error expected-operand at 4..4"),
            ("é", "error unsupported-char at 0..2"),
            ("\\begin{cases}x\\end{cases}", "error unsupported-environment at 0..13"),
            ("\\sin(\\cdot)", "error expected-operand at 5..10"),
        ] {
            assert_eq!(sexp_of(src), want, "{src}");
        }
    }
}
