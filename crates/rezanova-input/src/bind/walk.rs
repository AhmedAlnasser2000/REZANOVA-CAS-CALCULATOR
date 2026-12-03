//! Helpers on surface nodes, and the binder's whole-row walks, which keep their own stack (the walker rule).

use alloc::vec;
use alloc::vec::Vec;

use super::names::atom_parts;
use crate::tree::{Atom, Base, Delim, Node, NodeKind, Op, PreOp, Style};
use alloc::string::String;

pub(super) fn is_paren(node: Option<&Node>) -> bool {
    matches!(node.map(|n| &n.kind), Some(NodeKind::Group(g)) if g.open == Delim::Paren && g.close == Delim::Paren)
}

pub(super) fn atom(node: &Node) -> Option<&Atom> {
    if let NodeKind::Atom(a) = &node.kind {
        Some(a)
    } else {
        None
    }
}

/// Whether an atom can be one letter of a run of adjacent letters.
pub(super) fn run_letter(a: &Atom) -> bool {
    matches!(a.base, Base::Letter(_) | Base::Greek(_))
        && a.style == Style::Italic
        && a.meaning.is_none()
        && a.pre_sub.is_none()
        && a.pre_sup.is_none()
        && a.primes == 0
}

/// The items of a comma chain.
pub(super) fn comma_items(node: &Node) -> Vec<&Node> {
    match &node.kind {
        NodeKind::Infix(first, rest) if rest.iter().all(|(op, _)| *op == Op::Comma) => {
            let mut out = vec![&**first];
            out.extend(rest.iter().map(|(_, x)| x));
            out
        }
        _ => vec![node],
    }
}

pub(super) fn letter_of(a: &Atom) -> Option<char> {
    if let Base::Letter(c) = a.base { Some(c) } else { None }
}

pub(super) fn italic_d(a: &Atom) -> bool {
    a.base == Base::Letter('d') && a.style == Style::Italic && a.is_bare()
}

/// The sorted ranges of a tree's brace-less arguments (`x^e`, `\\sqrt\\pi`, `\\frac12`): a token replaced there
/// needs braces. The walk keeps its own stack.
pub(super) fn bare_arguments(root: &Node, text: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        let args: Vec<&Node> = match &node.kind {
            NodeKind::Frac(a, b) | NodeKind::Binom(a, b) => vec![a, b],
            NodeKind::Root { index, body } => index.iter().map(|i| &**i).chain([&**body]).collect(),
            NodeKind::Accent(_, x) => vec![x],
            NodeKind::Scripts(sc) => sc.sub.iter().chain(sc.sup.iter()).map(|n| &**n).collect(),
            NodeKind::Atom(a) => [&a.pre_sub, &a.pre_sup, &a.sub, &a.sup]
                .into_iter()
                .flatten()
                .map(|n| &**n)
                .collect(),
            NodeKind::BigOp(b) => b.sub.iter().chain(b.sup.iter()).map(|n| &**n).collect(),
            _ => Vec::new(),
        };
        for arg in args {
            let before = text.get(..arg.src.start).unwrap_or("").trim_end();
            if !before.ends_with(['{', '[']) {
                out.push((arg.src.start, arg.src.end));
            }
        }
        stack.extend(node.children());
    }
    out.sort_unstable();
    out
}

/// What a subscript on an undeclared name is (spec §8).
pub(super) enum SubKind {
    /// A number, a label (upright or text, or a sign: F₊), or comma-separated simple parts: part of the name.
    Plain,
    /// One italic letter: part of the name, with the chip "make x a sequence".
    Letter,
    /// Italic letters: a label, with the chip "split into m·a·x".
    Letters(Vec<String>),
    /// Anything with an operation (a_{n+1}): part 4b-2's.
    Operation,
}

pub(super) fn sub_kind(sub: &Node) -> SubKind {
    let simple = |n: &Node| match &n.kind {
        NodeKind::Number(_) | NodeKind::Text(_) => true,
        NodeKind::Atom(a) => a.sub.is_none() && a.sup.is_none() && a.primes == 0,
        NodeKind::Prefix(PreOp::Neg, x) => matches!(x.kind, NodeKind::Number(_)),
        _ => false,
    };
    match &sub.kind {
        NodeKind::Number(_) | NodeKind::Text(_) | NodeKind::LoneOp(_) => SubKind::Plain,
        NodeKind::Prefix(PreOp::Neg, x) if matches!(x.kind, NodeKind::Number(_)) => SubKind::Plain,
        // A meaning in the token (x_{e} with e the charge) makes a constant subscript: part of the name.
        NodeKind::Atom(a) if a.is_bare() => match (&a.base, a.style) {
            (Base::Letter(_) | Base::Greek(_), Style::Italic) => SubKind::Letter,
            (Base::Word(w), Style::Italic) => SubKind::Letters(w.chars().map(String::from).collect()),
            _ => SubKind::Plain,
        },
        NodeKind::Juxt(items)
            if items
                .iter()
                .all(|i| atom(i).is_some_and(|a| run_letter(a) && a.sub.is_none() && a.sup.is_none())) =>
        {
            SubKind::Letters(items.iter().filter_map(atom).filter_map(atom_parts).flatten().collect())
        }
        NodeKind::Infix(_, rest)
            if rest.iter().all(|(op, _)| *op == Op::Comma) && comma_items(sub).into_iter().all(simple) =>
        {
            SubKind::Plain
        }
        _ => SubKind::Operation,
    }
}
