// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Declaration rows (spec §4): a keyword, a MathLive field, and for `var` and `param` an optional `where` field.
//! Part 4a reads their structure only; what the names mean (kinds, collisions, the two passes) is the binder's.
//!
//! | Keyword | Field (LaTeX) |
//! | --- | --- |
//! | `let` | `c = 3`, `V(x, y) = x^2 + y^2` |
//! | `var`, `param` | `a, b > 0`, `x, y \in \mathbb{R}`, `m [kg] > 0`, `v [\text{dim: length/time}]`; `where a < b, …` |
//! | `function`, `field` | `y(t)`, `u(x, t): \mathbb{R}^2 \to \mathbb{R}` (a field always has its signature) |
//! | `sequence` | `F(n)`, `F(n \in \mathbb{N}_0): \to \mathbb{R}` |
//! | `index` | `n, k \in \mathbb{Z}` |
//! | `matrix` | `A \in \mathbb{R}^{2 \times 2}` |
//! | `constant` | `e`, `k_{\mathrm{B}}`, with a meaning field holding a meaning id: `elementary-charge` (W0A-8) |
//!
//! - A name is adjacent symbols read as one name (`mass`, `\Delta t`); only the last may carry primes and a
//!   subscript (`x'`, `v_{\mathrm{max}}`).
//! - Guards (`> 0`, `\in \mathbb{Z}`) and an annotation (`[…]`) follow the last name and apply to every name.
//! - Sets are ℝ, ℂ, ℚ, ℤ, ℕ₀ and ℕ≥1 (`\mathbb{N}_0`, `\mathbb{N}_{\ge 1}`), with an optional power. A bare ℕ is
//!   never stored.
//! - The canonical text form is the keyword, the field and ` where ` with the where field: `param a, b > 0 where a < b`;
//!   a `constant` row is the keyword, the name, `: ` and the meaning id: `constant e: elementary-charge`.
//! - A `constant` row's meaning is read as written; whether it names a constant is the binder's (it offers the
//!   closest ones). `constant g = …` is reserved for valued constants, which come with the units work.
//! - Errors carry the field they come from; a structural error spans the whole field.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

use crate::error::{ErrorKind, ParseError};
use crate::lex::{Lexer, Tok};
use crate::math::parse_range;
use crate::print::{op_latex, print};
use crate::tree::{Atom, Base, Delim, Level, Node, NodeKind, Op, Src, Style};

/// A declaration keyword.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keyword {
    /// `let`
    Let,
    /// `var`
    Var,
    /// `param`
    Param,
    /// `function`
    Function,
    /// `sequence`
    Sequence,
    /// `index`
    Index,
    /// `matrix` (Phase 3)
    Matrix,
    /// `field` (Phase 3)
    Field,
    /// `constant` (W0A-8): a name for a constant of the meaning registry, in the whole problem.
    Constant,
}

impl Keyword {
    /// The keyword for a word.
    pub fn from_word(word: &str) -> Option<Keyword> {
        Some(match word {
            "let" => Keyword::Let,
            "var" => Keyword::Var,
            "param" => Keyword::Param,
            "function" => Keyword::Function,
            "sequence" => Keyword::Sequence,
            "index" => Keyword::Index,
            "matrix" => Keyword::Matrix,
            "field" => Keyword::Field,
            "constant" => Keyword::Constant,
            _ => return None,
        })
    }

    /// The word.
    pub fn word(self) -> &'static str {
        match self {
            Keyword::Let => "let",
            Keyword::Var => "var",
            Keyword::Param => "param",
            Keyword::Function => "function",
            Keyword::Sequence => "sequence",
            Keyword::Index => "index",
            Keyword::Matrix => "matrix",
            Keyword::Field => "field",
            Keyword::Constant => "constant",
        }
    }
}

/// A declared name: one symbol, or adjacent symbols read as one name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    /// The symbols in order; only the last may carry primes and a subscript.
    pub parts: Vec<Atom>,
    /// Where it was written in its field.
    pub src: Src,
}

impl Name {
    /// The name's LaTeX.
    pub fn latex(&self) -> String {
        let mut nodes: Vec<Node> = self
            .parts
            .iter()
            .cloned()
            .map(|a| Node::new(NodeKind::Atom(a)))
            .collect();
        print(&if nodes.len() == 1 {
            nodes.remove(0)
        } else {
            Node::new(NodeKind::Juxt(nodes))
        })
    }
}

/// A scalar set of the grammar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScalarDomain {
    /// ℝ
    R,
    /// ℂ
    C,
    /// ℚ
    Q,
    /// ℤ
    Z,
    /// ℕ₀ = {0, 1, 2, …}
    N0,
    /// ℕ≥1 = {1, 2, …}
    N1,
}

impl ScalarDomain {
    /// The canonical LaTeX.
    pub fn latex(self) -> &'static str {
        match self {
            ScalarDomain::R => "\\mathbb{R}",
            ScalarDomain::C => "\\mathbb{C}",
            ScalarDomain::Q => "\\mathbb{Q}",
            ScalarDomain::Z => "\\mathbb{Z}",
            ScalarDomain::N0 => "\\mathbb{N}_{0}",
            ScalarDomain::N1 => "\\mathbb{N}_{\\ge1}",
        }
    }

    fn is_integral(self) -> bool {
        matches!(self, ScalarDomain::Z | ScalarDomain::N0 | ScalarDomain::N1)
    }
}

/// A set with an optional power (ℝ², ℝ^{2×2}).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Domain {
    /// The scalar set.
    pub scalar: ScalarDomain,
    /// The power, as written.
    pub power: Option<Box<Node>>,
}

impl Domain {
    /// The canonical LaTeX.
    pub fn latex(&self) -> String {
        match &self.power {
            Some(p) => format!("{}^{{{}}}", self.scalar.latex(), print(p)),
            None => self.scalar.latex().into(),
        }
    }
}

/// A guard on declared names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Guard {
    /// `\in` a set.
    In(Domain),
    /// A comparison with a constant, kept as typed (spec §10): `>`, `≥`, `<`, `≤` or `≠`.
    Cmp(Op, Node),
}

/// A reserved annotation in brackets (units spec §3). Part 4a keeps it uninterpreted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Annotation {
    /// `[km/h]`: a unit expression.
    Unit(Node),
    /// `[\text{dim: length/time}]`: a dimension.
    Dim(String),
    /// `[\text{kind: torque}]`: a quantity kind.
    Kind(String),
}

/// A declaration row's structure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decl {
    /// `let name = value` or `let name(params) = value`.
    Let {
        /// The name.
        name: Name,
        /// The parameters, if any.
        params: Vec<Name>,
        /// The value.
        value: Node,
    },
    /// `var` or `param`.
    Symbols {
        /// [`Keyword::Var`] or [`Keyword::Param`].
        keyword: Keyword,
        /// The names.
        names: Vec<Name>,
        /// The annotation, if any.
        annotation: Option<Annotation>,
        /// The annotation's brackets in the field, if any (W0B-1: the binder reports units until U1 reads them).
        annotation_src: Option<Src>,
        /// The guards, in order.
        guards: Vec<Guard>,
        /// The `where` relations, in order.
        conditions: Vec<Node>,
    },
    /// `function` or `field`.
    Function {
        /// [`Keyword::Function`] or [`Keyword::Field`].
        keyword: Keyword,
        /// The name.
        name: Name,
        /// The arguments.
        args: Vec<Name>,
        /// The signature (domain, codomain), if written; a field always has one.
        signature: Option<(Domain, Domain)>,
    },
    /// `sequence`.
    Sequence {
        /// The name.
        name: Name,
        /// The index.
        index: Name,
        /// The index's set, if written.
        index_domain: Option<ScalarDomain>,
        /// The codomain, if written.
        codomain: Option<Domain>,
    },
    /// `index`.
    Index {
        /// The names.
        names: Vec<Name>,
        /// Their set, if written.
        domain: Option<ScalarDomain>,
    },
    /// `matrix`.
    Matrix {
        /// The names.
        names: Vec<Name>,
        /// The entries' set.
        scalar: ScalarDomain,
        /// The number of rows, as written.
        rows: Box<Node>,
        /// The number of columns, as written.
        cols: Box<Node>,
    },
    /// `constant name: meaning`.
    Constant {
        /// The name.
        name: Name,
        /// The meaning, as written (trimmed): a meaning id when well formed.
        meaning: String,
        /// Where the meaning was written in the meaning field.
        meaning_src: Src,
    },
}

/// Which part of a declaration row an error comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The keyword.
    Keyword,
    /// The main field.
    Main,
    /// The `where` field.
    Where,
    /// A `constant` row's meaning field.
    Meaning,
}

/// A declaration error and the part of the row it comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclError {
    /// The part.
    pub part: Part,
    /// The error, with byte offsets into that part.
    pub error: ParseError,
}

type Res<T> = Result<T, ErrorKind>;

/// Reads a declaration row: its keyword, its main field, and its `where` field (for `var` and `param` only).
pub fn parse_decl(keyword: &str, main: &str, where_field: Option<&str>) -> Result<Decl, DeclError> {
    parse_decl_fields(keyword, main, where_field, None)
}

/// Reads a declaration row from all its fields: the keyword, the main field, the `where` field (`var` and `param`)
/// and the meaning field (`constant`).
pub fn parse_decl_fields(
    keyword: &str,
    main: &str,
    where_field: Option<&str>,
    meaning: Option<&str>,
) -> Result<Decl, DeclError> {
    let kw = Keyword::from_word(keyword.trim()).ok_or_else(|| DeclError {
        part: Part::Keyword,
        error: ParseError::new(ErrorKind::UnknownKeyword(keyword.trim().into()), 0, keyword.len()),
    })?;
    let whole = |kind| DeclError {
        part: Part::Main,
        error: ParseError::new(kind, 0, main.len()),
    };
    match (kw, meaning) {
        (Keyword::Constant, _) => {}
        (_, Some(m)) => {
            let kind = ErrorKind::Unexpected(format!("a meaning on {}", kw.word()));
            return Err(DeclError {
                part: Part::Meaning,
                error: ParseError::new(kind, 0, m.len()),
            });
        }
        (_, None) => {}
    }
    let conditions = match where_field {
        Some(w) if matches!(kw, Keyword::Var | Keyword::Param) => {
            let tree = parse_range(w, 0, w.len()).map_err(|error| DeclError {
                part: Part::Where,
                error,
            })?;
            let items = commas(tree);
            if items.iter().any(|c| !is_relation(c)) {
                let error = ParseError::new(ErrorKind::NotARelation, 0, w.len());
                return Err(DeclError {
                    part: Part::Where,
                    error,
                });
            }
            items
        }
        Some(w) => {
            let error = ParseError::new(
                ErrorKind::Unexpected(format!("a where clause on {}", kw.word())),
                0,
                w.len(),
            );
            return Err(DeclError {
                part: Part::Where,
                error,
            });
        }
        None => Vec::new(),
    };
    let parse_main = |s: &str, start: usize, end: usize| {
        parse_range(s, start, end).map_err(|error| DeclError {
            part: Part::Main,
            error,
        })
    };
    match kw {
        Keyword::Constant => constant(main, meaning),
        Keyword::Sequence | Keyword::Function | Keyword::Field => {
            let (head, sig) = split_colon(main);
            let head = parse_main(main, head.0, head.1)?;
            let sig = match sig {
                Some((s, e)) => Some(signature(main, kw, s, e).map_err(|e| match e {
                    Ok(kind) => whole(kind),
                    Err(error) => DeclError {
                        part: Part::Main,
                        error,
                    },
                })?),
                None => None,
            };
            function_like(kw, head, sig).map_err(whole)
        }
        _ => {
            let tree = parse_main(main, 0, main.len())?;
            symbols_like(kw, tree, conditions).map_err(whole)
        }
    }
}

/// Reads the canonical text form: the keyword, the main field, and ` where ` with the where field; for `constant`,
/// the name, `:` and the meaning.
pub fn parse_decl_text(text: &str) -> Result<Decl, DeclError> {
    let text = text.trim();
    let (keyword, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    if keyword == Keyword::Constant.word() {
        return match split_colon(rest) {
            ((hs, he), Some((s, e))) => {
                parse_decl_fields(keyword, rest[hs..he].trim_end(), None, Some(rest[s..e].trim()))
            }
            (_, None) => parse_decl_fields(keyword, rest, None, None),
        };
    }
    let mut split = None;
    for (i, _) in rest.match_indices("where") {
        let before = rest[..i].chars().next_back().is_none_or(char::is_whitespace);
        let after = rest[i + 5..].chars().next().is_none_or(char::is_whitespace);
        if before && after && i > 0 {
            split = Some(i);
            break;
        }
    }
    match split {
        Some(i) => parse_decl(keyword, rest[..i].trim_end(), Some(rest[i + 5..].trim())),
        None => parse_decl(keyword, rest, None),
    }
}

/// The top-level `:` of a field, splitting a head from its signature (spans of each side).
fn split_colon(src: &str) -> ((usize, usize), Option<(usize, usize)>) {
    let mut lx = Lexer::new(src, 0, src.len());
    let mut depth = 0usize;
    loop {
        let t = lx.bump();
        match t.tok {
            Tok::End => return ((0, src.len()), None),
            Tok::Open | Tok::Char('(' | '[') | Tok::Command("left" | "lbrack") => depth += 1,
            Tok::Close | Tok::Char(')' | ']') | Tok::Command("right" | "rbrack") => depth = depth.saturating_sub(1),
            Tok::Char(':') | Tok::Command("colon") if depth == 0 => return ((0, t.start), Some((t.end, src.len()))),
            _ => {}
        }
    }
}

/// A signature after the colon: `D \to D` for functions and fields, `\to D` for sequences.
fn signature(src: &str, kw: Keyword, start: usize, end: usize) -> Result<Sig, Result<ErrorKind, ParseError>> {
    if kw == Keyword::Sequence {
        let mut lx = Lexer::new(src, start, end);
        let arrow = lx.bump();
        if !matches!(arrow.tok, Tok::Command("to" | "rightarrow")) {
            return Err(Ok(ErrorKind::BadSignature("a sequence's signature is : → set".into())));
        }
        let codomain = parse_range(src, arrow.end, end).map_err(Err)?;
        return Ok(Sig::To(domain(&codomain).map_err(Ok)?));
    }
    let tree = parse_range(src, start, end).map_err(Err)?;
    match tree.kind {
        NodeKind::Infix(from, rest) if rest.len() == 1 && rest[0].0 == Op::To => {
            Ok(Sig::FromTo(domain(&from).map_err(Ok)?, domain(&rest[0].1).map_err(Ok)?))
        }
        _ => Err(Ok(ErrorKind::BadSignature("a signature is set → set".into()))),
    }
}

enum Sig {
    FromTo(Domain, Domain),
    To(Domain),
}

/// A `constant` row: one name in the main field, a meaning in the meaning field.
fn constant(main: &str, meaning: Option<&str>) -> Result<Decl, DeclError> {
    let whole = |reason: &str| DeclError {
        part: Part::Main,
        error: ParseError::new(ErrorKind::BadConstant(reason.into()), 0, main.len()),
    };
    let tree = parse_range(main, 0, main.len()).map_err(|error| DeclError {
        part: Part::Main,
        error,
    })?;
    if let NodeKind::Infix(_, rest) = &tree.kind {
        return Err(whole(if rest.iter().any(|(op, _)| *op == Op::Eq) {
            "a constant with a value comes with the units work; write the meaning after a colon"
        } else if rest.iter().any(|(op, _)| *op == Op::Comma) {
            "one name per constant row"
        } else {
            "a constant row takes no guards"
        }));
    }
    let name = name_of(&tree).map_err(|kind| DeclError {
        part: Part::Main,
        error: ParseError::new(kind, 0, main.len()),
    })?;
    if name.parts.iter().any(|a| a.primes > 0) {
        return Err(whole("a constant's name has no primes"));
    }
    let field = meaning.unwrap_or("");
    let start = field.len() - field.trim_start().len();
    let text = field.trim();
    if text.is_empty() {
        return Err(DeclError {
            part: Part::Meaning,
            error: ParseError::new(ErrorKind::BadConstant("the meaning is missing".into()), 0, field.len()),
        });
    }
    Ok(Decl::Constant {
        name,
        meaning: text.into(),
        meaning_src: Src::new(start, start + text.len()),
    })
}

/// The usual way to write a declaration's head, for messages: `a(n)` for a sequence, `f(t)` otherwise.
/// The head a declaration takes, as maths in a message.
fn head_example(kw: Keyword) -> String {
    crate::text::math(if kw == Keyword::Sequence { "a(n)" } else { "f(t)" })
}

fn function_like(kw: Keyword, head: Node, sig: Option<Sig>) -> Res<Decl> {
    // An equation typed in the declaration (`function f(x+1)=2`) belongs in a Math row (PAGE-FIX: plain messages).
    if is_relation(&head) {
        let what = if kw == Keyword::Sequence { "index" } else { "variables" };
        return Err(ErrorKind::BadSignature(format!(
            "a {} row declares the name and its {what}, {}; write its equation in a Math row",
            kw.word(),
            head_example(kw)
        )));
    }
    let (name, args) = head_of(head)?;
    let Some(args) = args else {
        return Err(ErrorKind::BadSignature(if kw == Keyword::Sequence {
            "a sequence is declared with its index in parentheses, \\(a(n)\\); in Math rows \\(a_n\\) reads as \\(a(n)\\)".into()
        } else {
            format!(
                "a {} is declared with its variables in parentheses, {}",
                kw.word(),
                head_example(kw)
            )
        }));
    };
    if kw == Keyword::Sequence {
        let [arg]: [Node; 1] = args
            .try_into()
            .map_err(|_| ErrorKind::BadSignature("a sequence has one index, \\(a(n)\\)".into()))?;
        let (index, index_domain) = match &arg.kind {
            NodeKind::Infix(n, rest) if rest.len() == 1 && rest[0].0 == Op::In => {
                let d = domain(&rest[0].1)?;
                if !d.scalar.is_integral() || d.power.is_some() {
                    return Err(ErrorKind::BadDomain("an index ranges over ℤ, ℕ₀ or ℕ≥1".into()));
                }
                (name_of(n)?, Some(d.scalar))
            }
            _ => (
                name_of(&arg)
                    .map_err(|_| ErrorKind::BadSignature("a sequence's index is a name, as in \\(a(n)\\)".into()))?,
                None,
            ),
        };
        let codomain = match sig {
            Some(Sig::To(d)) => Some(d),
            _ => None,
        };
        return Ok(Decl::Sequence {
            name,
            index,
            index_domain,
            codomain,
        });
    }
    let args = args
        .iter()
        .map(|a| {
            name_of(a).map_err(|_| {
                ErrorKind::BadSignature(format!(
                    "a {}'s variables are names, as in {}",
                    kw.word(),
                    head_example(kw)
                ))
            })
        })
        .collect::<Res<Vec<Name>>>()?;
    let signature = match sig {
        Some(Sig::FromTo(a, b)) => Some((a, b)),
        _ if kw == Keyword::Field => return Err(ErrorKind::BadSignature("a field needs its signature".into())),
        _ => None,
    };
    Ok(Decl::Function {
        keyword: kw,
        name,
        args,
        signature,
    })
}

fn symbols_like(kw: Keyword, tree: Node, conditions: Vec<Node>) -> Res<Decl> {
    if kw == Keyword::Let {
        let NodeKind::Infix(lhs, mut rest) = tree.kind else {
            return Err(ErrorKind::BadSignature("a let row is name = value".into()));
        };
        if rest.len() != 1 || rest[0].0 != Op::Eq {
            return Err(ErrorKind::BadSignature("a let row is name = value".into()));
        }
        let value = rest.remove(0).1;
        let (name, params) = head_of(*lhs)?;
        let params = params
            .unwrap_or_default()
            .iter()
            .map(name_of)
            .collect::<Res<Vec<Name>>>()?;
        return Ok(Decl::Let { name, params, value });
    }
    let mut items = commas(tree);
    let last = items.pop().ok_or(ErrorKind::BadName(String::new()))?;
    let last_src = last.src;
    let (last, raw_guards) = match last.kind {
        NodeKind::Infix(first, rest) if is_relation_chain(&rest) => (*first, rest),
        kind => (Node::at(kind, last_src), Vec::new()),
    };
    let mut names = items.iter().map(name_of).collect::<Res<Vec<Name>>>()?;
    let (name, annotation, annotation_src) = annotated_name(last)?;
    names.push(name);
    let mut guards = Vec::new();
    for (op, rhs) in raw_guards {
        guards.push(match op {
            Op::In => Guard::In(domain(&rhs)?),
            Op::Gt | Op::Ge | Op::Lt | Op::Le | Op::Ne => Guard::Cmp(op, rhs),
            Op::Eq => return Err(ErrorKind::BadGuard("use let for a known value".into())),
            other => {
                return Err(ErrorKind::BadGuard(format!(
                    "{} is not a guard",
                    crate::text::math(&op_latex(&other))
                )));
            }
        });
    }
    match kw {
        Keyword::Var | Keyword::Param => Ok(Decl::Symbols {
            keyword: kw,
            names,
            annotation,
            annotation_src,
            guards,
            conditions,
        }),
        Keyword::Index => {
            no_annotation(&annotation)?;
            let domain = match guards.as_slice() {
                [] => None,
                [Guard::In(d)] if d.scalar.is_integral() && d.power.is_none() => Some(d.scalar),
                _ => return Err(ErrorKind::BadGuard("an index takes only ∈ ℤ, ℕ₀ or ℕ≥1".into())),
            };
            Ok(Decl::Index { names, domain })
        }
        _ => {
            no_annotation(&annotation)?;
            let shape = match guards.as_slice() {
                [Guard::In(Domain { scalar, power: Some(p) })] => match &p.kind {
                    NodeKind::Infix(r, rest) if rest.len() == 1 && rest[0].0 == Op::Times => {
                        Some((*scalar, r.clone(), Box::new(rest[0].1.clone())))
                    }
                    _ => None,
                },
                _ => None,
            };
            let (scalar, rows, cols) =
                shape.ok_or_else(|| ErrorKind::BadDomain("a matrix is written \\(A \\in S^{m\\times n}\\)".into()))?;
            Ok(Decl::Matrix {
                names,
                scalar,
                rows,
                cols,
            })
        }
    }
}

fn no_annotation(a: &Option<Annotation>) -> Res<()> {
    match a {
        Some(_) => Err(ErrorKind::BadAnnotation("only var and param take an annotation".into())),
        None => Ok(()),
    }
}

/// The items of a top-level comma chain.
fn commas(tree: Node) -> Vec<Node> {
    let src = tree.src;
    match tree.kind {
        NodeKind::Infix(first, rest) if rest.iter().all(|(op, _)| *op == Op::Comma) => {
            let mut items = vec![*first];
            items.extend(rest.into_iter().map(|(_, x)| x));
            items
        }
        kind => vec![Node::at(kind, src)],
    }
}

fn is_relation_chain(rest: &[(Op, Node)]) -> bool {
    rest.iter().all(|(op, _)| op.level() == Level::Relation)
}

fn is_relation(node: &Node) -> bool {
    matches!(&node.kind, NodeKind::Infix(_, rest) if is_relation_chain(rest))
}

/// The items of a head: name symbols, then possibly one group.
fn split_head(node: Node) -> (Vec<Node>, Option<(crate::tree::Group, Src)>) {
    let src = node.src;
    let mut items = match node.kind {
        NodeKind::Juxt(items) => items,
        kind => vec![Node::at(kind, src)],
    };
    match items.last() {
        Some(Node {
            kind: NodeKind::Group(_),
            ..
        }) => match items.pop() {
            Some(Node {
                kind: NodeKind::Group(g),
                src,
            }) => (items, Some((g, src))),
            _ => (items, None),
        },
        _ => (items, None),
    }
}

/// A name and, if written, its parenthesised arguments.
fn head_of(node: Node) -> Res<(Name, Option<Vec<Node>>)> {
    let (items, group) = split_head(node);
    let args = match group {
        Some((g, _)) if g.open == Delim::Paren && g.close == Delim::Paren => Some(commas(*g.body)),
        Some((g, _)) => return Err(ErrorKind::BadName(print(&Node::new(NodeKind::Group(g))))),
        None => None,
    };
    Ok((name_from(items)?, args))
}

/// A name and, if written, its bracketed annotation with the brackets' range.
fn annotated_name(node: Node) -> Res<(Name, Option<Annotation>, Option<Src>)> {
    let (items, group) = split_head(node);
    let (annotation, src) = match group {
        Some((g, src)) if g.open == Delim::Bracket && g.close == Delim::Bracket => {
            (Some(annotation(*g.body)?), Some(src))
        }
        Some((g, _)) => return Err(ErrorKind::BadName(print(&Node::new(NodeKind::Group(g))))),
        None => (None, None),
    };
    Ok((name_from(items)?, annotation, src))
}

fn annotation(body: Node) -> Res<Annotation> {
    if let NodeKind::Text(t) = &body.kind {
        let t = t.trim();
        for (prefix, make) in [
            ("dim:", Annotation::Dim as fn(String) -> Annotation),
            ("kind:", Annotation::Kind),
        ] {
            if let Some(rest) = t.strip_prefix(prefix) {
                if rest.trim().is_empty() {
                    return Err(ErrorKind::BadAnnotation(format!("{prefix} needs its value")));
                }
                return Ok(make(rest.trim().into()));
            }
        }
        return Err(ErrorKind::BadAnnotation(
            "bare brackets hold units; write dim: or kind: before others".into(),
        ));
    }
    Ok(Annotation::Unit(body))
}

fn name_of(node: &Node) -> Res<Name> {
    match annotated_name(node.clone())? {
        (name, None, _) => Ok(name),
        (_, Some(_), _) => Err(ErrorKind::BadAnnotation(
            "write the annotation after the last name; it applies to all".into(),
        )),
    }
}

/// A name from its symbols.
fn name_from(items: Vec<Node>) -> Res<Name> {
    if items.is_empty() {
        return Err(ErrorKind::BadName(String::new()));
    }
    let last = items.len() - 1;
    let src = items[0].src.cover(items[last].src);
    let mut parts = Vec::new();
    for (i, item) in items.into_iter().enumerate() {
        let ok = match &item.kind {
            NodeKind::Atom(a) => {
                matches!(a.base, Base::Letter(_) | Base::Greek(_) | Base::Word(_))
                    && matches!(a.style, Style::Italic | Style::Upright | Style::Bold)
                    && a.sup.is_none()
                    && a.pre_sub.is_none()
                    && a.pre_sup.is_none()
                    && a.meaning.is_none()
                    && (i == last || a.sub.is_none() && a.primes == 0)
            }
            _ => false,
        };
        match item.kind {
            NodeKind::Atom(a) if ok => parts.push(a),
            _ => return Err(ErrorKind::BadName(print(&item))),
        }
    }
    Ok(Name { parts, src })
}

/// A set of the grammar.
fn domain(node: &Node) -> Res<Domain> {
    let bad = || ErrorKind::BadDomain("expected ℝ, ℂ, ℚ, ℤ, ℕ₀ or ℕ≥1".into());
    let NodeKind::Atom(a) = &node.kind else {
        return Err(bad());
    };
    let Base::Letter(c) = a.base else { return Err(bad()) };
    if a.style != Style::Blackboard || a.primes > 0 || a.pre_sub.is_some() || a.pre_sup.is_some() || a.meaning.is_some()
    {
        return Err(bad());
    }
    let sub = a.sub.as_deref().map(|n| &n.kind);
    let scalar = match (c, sub) {
        ('R', None) => ScalarDomain::R,
        ('C', None) => ScalarDomain::C,
        ('Q', None) => ScalarDomain::Q,
        ('Z', None) => ScalarDomain::Z,
        ('N', None) => return Err(ErrorKind::BareNaturals),
        ('N', Some(NodeKind::Number(n))) if n == "0" => ScalarDomain::N0,
        ('N', Some(NodeKind::Number(n))) if n == "1" => ScalarDomain::N1,
        ('N', Some(NodeKind::Bound(Op::Ge, b))) if matches!(&b.kind, NodeKind::Number(n) if n == "1") => {
            ScalarDomain::N1
        }
        ('R' | 'C' | 'Q' | 'Z' | 'N', Some(_)) => {
            return Err(ErrorKind::BadDomain(
                "write a bound on a set as a guard (> 0) or in where".into(),
            ));
        }
        _ => return Err(bad()),
    };
    Ok(Domain {
        scalar,
        power: a.sup.clone(),
    })
}

fn names_latex(names: &[Name]) -> String {
    names.iter().map(Name::latex).collect::<Vec<_>>().join(",")
}

fn args_latex(name: &Name, args: &[Name]) -> String {
    format!("{}({})", name.latex(), names_latex(args))
}

impl Decl {
    /// The keyword.
    pub fn keyword(&self) -> Keyword {
        match self {
            Decl::Let { .. } => Keyword::Let,
            Decl::Symbols { keyword, .. } | Decl::Function { keyword, .. } => *keyword,
            Decl::Sequence { .. } => Keyword::Sequence,
            Decl::Index { .. } => Keyword::Index,
            Decl::Matrix { .. } => Keyword::Matrix,
            Decl::Constant { .. } => Keyword::Constant,
        }
    }

    /// The main field's canonical LaTeX.
    pub fn main_latex(&self) -> String {
        match self {
            Decl::Let { name, params, value } => {
                let head = if params.is_empty() {
                    name.latex()
                } else {
                    args_latex(name, params)
                };
                format!("{head}={}", print(value))
            }
            Decl::Symbols {
                names,
                annotation,
                guards,
                ..
            } => {
                let mut out = names_latex(names);
                match annotation {
                    Some(Annotation::Unit(u)) => out.push_str(&format!("[{}]", print(u))),
                    Some(Annotation::Dim(d)) => out.push_str(&format!("[\\text{{dim: {d}}}]")),
                    Some(Annotation::Kind(k)) => out.push_str(&format!("[\\text{{kind: {k}}}]")),
                    None => {}
                }
                for g in guards {
                    match g {
                        Guard::In(d) => out.push_str(&format!("\\in {}", d.latex())),
                        Guard::Cmp(op, rhs) => {
                            out.push_str(&print(&Node::new(NodeKind::Bound(op.clone(), Box::new(rhs.clone())))))
                        }
                    }
                }
                out
            }
            Decl::Function {
                name, args, signature, ..
            } => {
                let mut out = args_latex(name, args);
                if let Some((a, b)) = signature {
                    out.push_str(&format!(":{}\\to {}", a.latex(), b.latex()));
                }
                out
            }
            Decl::Sequence {
                name,
                index,
                index_domain,
                codomain,
            } => {
                let index = match index_domain {
                    Some(d) => format!("{}\\in {}", index.latex(), d.latex()),
                    None => index.latex(),
                };
                let mut out = format!("{}({index})", name.latex());
                if let Some(c) = codomain {
                    out.push_str(&format!(":\\to {}", c.latex()));
                }
                out
            }
            Decl::Index { names, domain } => match domain {
                Some(d) => format!("{}\\in {}", names_latex(names), d.latex()),
                None => names_latex(names),
            },
            Decl::Matrix {
                names,
                scalar,
                rows,
                cols,
            } => {
                format!(
                    "{}\\in {}^{{{}\\times {}}}",
                    names_latex(names),
                    scalar.latex(),
                    print(rows),
                    print(cols)
                )
            }
            Decl::Constant { name, .. } => name.latex(),
        }
    }

    /// The `where` field's canonical LaTeX, if any.
    pub fn where_latex(&self) -> Option<String> {
        match self {
            Decl::Symbols { conditions, .. } if !conditions.is_empty() => {
                Some(conditions.iter().map(print).collect::<Vec<_>>().join(","))
            }
            _ => None,
        }
    }

    /// The meaning field, if any (`constant` rows).
    pub fn meaning(&self) -> Option<&str> {
        match self {
            Decl::Constant { meaning, .. } => Some(meaning),
            _ => None,
        }
    }

    /// The canonical text form.
    pub fn text(&self) -> String {
        let mut out = format!("{} {}", self.keyword().word(), self.main_latex());
        if let Some(m) = self.meaning() {
            out.push_str(": ");
            out.push_str(m);
        }
        if let Some(w) = self.where_latex() {
            out.push_str(" where ");
            out.push_str(&w);
        }
        out
    }
}
