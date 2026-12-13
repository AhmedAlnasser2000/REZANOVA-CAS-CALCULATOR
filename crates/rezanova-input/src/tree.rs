// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The lossless surface tree (math input language spec §11).
//!
//! It keeps what was written, not what it means: a juxtaposition stays a list of adjacent items for the binder to
//! read as a product, an application, a name or a differential; brackets and their kinds are kept; nothing is
//! reordered, evaluated or simplified. "Lossless" covers the mathematics and glyph style. Spacing and display sizes
//! (`\,`, `\dfrac`) are not kept, and synonyms (`\leq`, `\le`) have one canonical spelling ([`crate::print`]).

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

/// The byte range of the source a node was read from (for a declaration row, of its own field). Equality ignores
/// it, so two trees are equal when their mathematics is, wherever it was written.
#[derive(Clone, Copy, Debug, Default)]
pub struct Src {
    /// The first byte.
    pub start: usize,
    /// One past the last byte.
    pub end: usize,
}

impl Src {
    /// The range `start..end`.
    pub fn new(start: usize, end: usize) -> Src {
        Src { start, end }
    }

    /// The smallest range covering both.
    pub fn cover(self, other: Src) -> Src {
        Src {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }
}

impl PartialEq for Src {
    fn eq(&self, _: &Src) -> bool {
        true
    }
}

impl Eq for Src {}

/// A node of the surface tree and where it was written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Node {
    /// What it is.
    pub kind: NodeKind,
    /// Where it was read from.
    pub src: Src,
}

impl Node {
    /// A node with an empty range.
    pub fn new(kind: NodeKind) -> Node {
        Node {
            kind,
            src: Src::default(),
        }
    }

    /// A node read from `src`.
    pub fn at(kind: NodeKind, src: Src) -> Node {
        Node { kind, src }
    }
}

impl Node {
    /// The direct children, in source order where it is fixed (an atom's pre-scripts, subscript, then
    /// superscript).
    pub fn children(&self) -> Vec<&Node> {
        fn opt<'a>(out: &mut Vec<&'a Node>, n: &'a Option<Box<Node>>) {
            if let Some(n) = n {
                out.push(n);
            }
        }
        let mut out: Vec<&Node> = Vec::new();
        match &self.kind {
            NodeKind::Number(_)
            | NodeKind::Inline(_)
            | NodeKind::Text(_)
            | NodeKind::Placeholder
            | NodeKind::Unit(_)
            | NodeKind::LoneOp(_)
            | NodeKind::Dms(_) => {}
            NodeKind::Atom(a) => {
                opt(&mut out, &a.pre_sub);
                opt(&mut out, &a.pre_sup);
                opt(&mut out, &a.sub);
                opt(&mut out, &a.sup);
            }
            NodeKind::Bound(_, x) | NodeKind::Accent(_, x) | NodeKind::Postfix(_, x) | NodeKind::Prefix(_, x) => {
                out.push(x)
            }
            NodeKind::Group(g) => out.push(&g.body),
            NodeKind::Frac(a, b) | NodeKind::Binom(a, b) => {
                out.push(a);
                out.push(b);
            }
            NodeKind::Root { index, body } => {
                opt(&mut out, index);
                out.push(body);
            }
            NodeKind::Scripts(sc) => {
                out.push(&sc.base);
                opt(&mut out, &sc.sub);
                opt(&mut out, &sc.sup);
            }
            NodeKind::Quant(q) => {
                out.push(&q.binder);
                out.push(&q.body);
            }
            NodeKind::BigOp(b) => {
                opt(&mut out, &b.sub);
                opt(&mut out, &b.sup);
                out.push(&b.body);
            }
            NodeKind::Juxt(items) => out.extend(items.iter()),
            NodeKind::Infix(first, rest) => {
                out.push(first);
                out.extend(rest.iter().map(|(_, x)| x));
            }
        }
        out
    }
}

impl From<NodeKind> for Node {
    fn from(kind: NodeKind) -> Node {
        Node::new(kind)
    }
}

/// What a node of the surface tree is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeKind {
    /// A decimal number, exactly as written (`0.500` keeps its zeros).
    Number(String),
    /// A symbol: a letter, Greek letter, operator name or styled word, with its scripts.
    Atom(Atom),
    /// An inline name, `@mass`.
    Inline(String),
    /// Text, `\text{…}`, kept verbatim.
    Text(String),
    /// An empty template slot, `\placeholder{}`.
    Placeholder,
    /// A unit token (units spec §13): `\htmlData{unit=<id>}{<display>}`.
    Unit(Unit),
    /// A script holding only a sign or a star: `0^{+}`, `x^{*}`.
    LoneOp(LoneOp),
    /// A script holding a relation with no left side: `\mathbb{R}_{>0}`, `\mathbb{N}_{\ge 1}`.
    Bound(Op, Box<Node>),
    /// Degrees, arcminutes and arcseconds written after numbers, as one number (spec §15): 30°15′.
    Dms(Dms),
    /// Brackets of any kind, with their delimiters.
    Group(Group),
    /// `\frac{a}{b}`.
    Frac(Box<Node>, Box<Node>),
    /// `\binom{n}{k}`.
    Binom(Box<Node>, Box<Node>),
    /// `\sqrt{x}` or `\sqrt[n]{x}`.
    Root {
        /// The index, if written.
        index: Option<Box<Node>>,
        /// The radicand.
        body: Box<Node>,
    },
    /// An accent over its argument: `\overline{z}`, `\dot{x}`.
    Accent(Accent, Box<Node>),
    /// Scripts on a base that is not a symbol: `(x + 1)^2`, `10^{-3}`.
    Scripts(Scripts),
    /// A postfix operator: `n!`, `(x + 5)°`, `5\%`.
    Postfix(PostOp, Box<Node>),
    /// A prefix operator: `−x`, `±x`, `¬P`.
    Prefix(PreOp, Box<Node>),
    /// `∀ binder : body` or `∃ binder : body`.
    Quant(Quant),
    /// Σ, ∏, ∫ or lim with its limits and body.
    BigOp(BigOp),
    /// Adjacent items in order, left for the binder (two or more).
    Juxt(Vec<Node>),
    /// A chain of binary operators of one precedence level: the first operand, then each operator with its right
    /// operand. Relations stay chained (`0 < a < b`).
    Infix(Box<Node>, Vec<(Op, Node)>),
}

/// A symbol and its scripts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Atom {
    /// The glyph.
    pub base: Base,
    /// Its style.
    pub style: Style,
    /// Primes (′) on it.
    pub primes: u32,
    /// The pre-subscript, `{}_p F_q`.
    pub pre_sub: Option<Box<Node>>,
    /// The pre-superscript, `{}^{C}D`.
    pub pre_sup: Option<Box<Node>>,
    /// The subscript; comma-separated parts are an [`Op::Comma`] chain.
    pub sub: Option<Box<Node>>,
    /// The superscript.
    pub sup: Option<Box<Node>>,
    /// A meaning stored in the token (spec §11): `\htmlData{sym=<id>}{…}`.
    pub meaning: Option<String>,
}

impl Atom {
    /// A bare symbol in its default style.
    pub fn new(base: Base, style: Style) -> Atom {
        Atom {
            base,
            style,
            primes: 0,
            pre_sub: None,
            pre_sup: None,
            sub: None,
            sup: None,
            meaning: None,
        }
    }

    /// Whether it carries no scripts, primes or meaning.
    pub fn is_bare(&self) -> bool {
        self.primes == 0
            && self.pre_sub.is_none()
            && self.pre_sup.is_none()
            && self.sub.is_none()
            && self.sup.is_none()
            && self.meaning.is_none()
    }
}

/// The glyph of an [`Atom`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Base {
    /// A Latin letter.
    Letter(char),
    /// A Greek letter, by its command name (`alpha`, `Delta`, `varphi`).
    Greek(String),
    /// Another symbol, by its command name (`infty`, `partial`, `nabla`, `hbar`, `ell`, `emptyset`).
    Symbol(String),
    /// Several letters (and digits) written as one styled token: `\mathrm{Heat}`, `\sin`, `\operatorname{Re}`.
    Word(String),
}

/// The style of an [`Atom`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// Italic: plain letters, and `\mathit{…}`.
    Italic,
    /// Upright: `\mathrm{…}`, `\exponentialE` (as `\mathrm{e}`), `\imaginaryI`.
    Upright,
    /// Bold: `\mathbf{…}`, `\boldsymbol{…}`.
    Bold,
    /// Blackboard bold: `\mathbb{…}`, `\R`.
    Blackboard,
    /// Calligraphic: `\mathcal{…}`.
    Calligraphic,
    /// Sans-serif: `\mathsf{…}`.
    Sans,
    /// An operator name: `\sin`, `\operatorname{…}`.
    Operator,
}

/// A unit token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    /// The registry id: what the token means.
    pub id: String,
    /// What is shown, as verbatim LaTeX (the registry's symbol, such as `{}^{\circ}\mathrm{C}`).
    pub display: String,
}

/// A script holding only an operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoneOp {
    /// `+`
    Plus,
    /// `-`
    Minus,
    /// `\pm`
    Pm,
    /// `\mp`
    Mp,
    /// `*`
    Star,
}

/// Degrees, arcminutes and arcseconds; at least one is present, in this order in the source.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dms {
    /// Degrees (`30^{\circ}`).
    pub deg: Option<String>,
    /// Arcminutes (`15'` or `15^{\prime}`).
    pub min: Option<String>,
    /// Arcseconds (`10''` or `10^{\prime\prime}`).
    pub sec: Option<String>,
}

/// Brackets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// The opening delimiter.
    pub open: Delim,
    /// The closing delimiter (may differ: `[0, 1)`).
    pub close: Delim,
    /// Written with `\left` and `\right`.
    pub sized: bool,
    /// The contents.
    pub body: Box<Node>,
}

/// A delimiter kind; the side is given by its place in [`Group`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delim {
    /// `( )`
    Paren,
    /// `[ ]`
    Bracket,
    /// `\{ \}`
    Brace,
    /// `| |`
    Bar,
    /// `‖ ‖`
    DoubleBar,
    /// `⟨ ⟩`
    Angle,
    /// `\left.` or `\right.`
    Null,
    /// Plain TeX braces `{ }`, which group without showing.
    Invisible,
}

/// An accent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accent {
    /// `\overline`
    Overline,
    /// `\bar`
    Bar,
    /// `\tilde`
    Tilde,
    /// `\hat`
    Hat,
    /// `\vec`
    Vec,
    /// `\dot`
    Dot,
    /// `\ddot`
    Ddot,
}

/// Scripts on a base that is not an [`Atom`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scripts {
    /// The base.
    pub base: Box<Node>,
    /// Primes on it.
    pub primes: u32,
    /// The subscript.
    pub sub: Option<Box<Node>>,
    /// The superscript.
    pub sup: Option<Box<Node>>,
}

/// A postfix operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PostOp {
    /// `!`
    Factorial,
    /// `^{\circ}` on anything other than a number (spec §15: ° multiplies by π/180).
    Degree,
    /// `\%`
    Percent,
}

/// A prefix operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreOp {
    /// `-`
    Neg,
    /// `+`
    Plus,
    /// `\pm`
    Pm,
    /// `\mp`
    Mp,
    /// `\lnot`
    Not,
}

/// A quantifier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quant {
    /// ∀ or ∃.
    pub kind: QuantKind,
    /// The variable part, before `:`.
    pub binder: Box<Node>,
    /// The statement, after `:`.
    pub body: Box<Node>,
}

/// ∀ or ∃.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuantKind {
    /// `\forall`
    Forall,
    /// `\exists`
    Exists,
}

/// A big operator; its body runs to the next additive operator at its level.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BigOp {
    /// Which.
    pub kind: BigOpKind,
    /// The lower limit or subscript.
    pub sub: Option<Box<Node>>,
    /// The upper limit.
    pub sup: Option<Box<Node>>,
    /// The body.
    pub body: Box<Node>,
}

/// Which big operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BigOpKind {
    /// `\sum`
    Sum,
    /// `\prod`
    Prod,
    /// `\int`
    Int,
    /// `\iint`
    Iint,
    /// `\iiint`
    Iiint,
    /// `\oint`
    Oint,
    /// `\lim`
    Lim,
}

/// The kind of an uncertainty token (units spec §16): `\htmlData{unc=<kind>}{\pm}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UncKind {
    /// `unc=std`: a standard uncertainty u (GUM, 1σ).
    Standard,
    /// `unc=exp,k=<k>`: an expanded uncertainty U with its coverage factor k (exact decimal).
    Expanded(String),
    /// `unc=bnd`: guaranteed bounds.
    Bounds,
}

/// A binary operator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    /// `;`
    Semicolon,
    /// `\mid`
    Mid,
    /// `:`
    Colon,
    /// `,`
    Comma,
    /// `\iff`
    Iff,
    /// `\implies`
    Implies,
    /// `\lor`
    Or,
    /// `\land`
    And,
    /// `=`
    Eq,
    /// `\ne`
    Ne,
    /// `<`
    Lt,
    /// `\le`
    Le,
    /// `>`
    Gt,
    /// `\ge`
    Ge,
    /// `\in`
    In,
    /// `\notin`
    NotIn,
    /// `\subset`
    Subset,
    /// `\subseteq`
    SubsetEq,
    /// `\supset`
    Supset,
    /// `\supseteq`
    SupsetEq,
    /// `\to`
    To,
    /// `\mapsto`
    MapsTo,
    /// `\approx`
    Approx,
    /// `\equiv`
    Equiv,
    /// `\sim`
    Sim,
    /// `\cup`
    Cup,
    /// `\cap`
    Cap,
    /// `\setminus`
    SetMinus,
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `\pm`
    Pm,
    /// `\mp`
    Mp,
    /// An uncertainty token (units spec §16), never a plain ±.
    Unc(UncKind),
    /// `\cdot`
    Cdot,
    /// `\times`
    Times,
    /// `/`
    Slash,
    /// `\div`
    Div,
    /// `*`
    Star,
    /// `\circ` between operands (composition).
    Compose,
}

/// Precedence levels, lowest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// `;`
    Semicolon,
    /// `\mid`, `:`
    Such,
    /// `,`
    Comma,
    /// `\iff`
    Iff,
    /// `\implies`
    Implies,
    /// `\lor`
    Or,
    /// `\land`
    And,
    /// `\lnot`, `\forall`, `\exists`
    Not,
    /// Relation chains.
    Relation,
    /// `\cup`, `\cap`, `\setminus`
    Set,
    /// `+`, `-`, `\pm`, `\mp`, uncertainty
    Additive,
    /// `\cdot`, `\times`, `/`, `\div`, `*`, `\circ`
    Multiplicative,
    /// Prefix signs, then juxtaposition, postfix operators and scripts.
    Unary,
}

impl Level {
    /// The next tighter level.
    pub fn next(self) -> Level {
        match self {
            Level::Semicolon => Level::Such,
            Level::Such => Level::Comma,
            Level::Comma => Level::Iff,
            Level::Iff => Level::Implies,
            Level::Implies => Level::Or,
            Level::Or => Level::And,
            Level::And => Level::Not,
            Level::Not => Level::Relation,
            Level::Relation => Level::Set,
            Level::Set => Level::Additive,
            Level::Additive => Level::Multiplicative,
            Level::Multiplicative | Level::Unary => Level::Unary,
        }
    }
}

impl Op {
    /// The operator's precedence level.
    pub fn level(&self) -> Level {
        match self {
            Op::Semicolon => Level::Semicolon,
            Op::Mid | Op::Colon => Level::Such,
            Op::Comma => Level::Comma,
            Op::Iff => Level::Iff,
            Op::Implies => Level::Implies,
            Op::Or => Level::Or,
            Op::And => Level::And,
            Op::Cup | Op::Cap | Op::SetMinus => Level::Set,
            Op::Add | Op::Sub | Op::Pm | Op::Mp | Op::Unc(_) => Level::Additive,
            Op::Cdot | Op::Times | Op::Slash | Op::Div | Op::Star | Op::Compose => Level::Multiplicative,
            _ => Level::Relation,
        }
    }
}
