//! Helpers on surface nodes, and the binder's whole-row walks, which keep their own stack (the walker rule).

use alloc::vec;
use alloc::vec::Vec;

use super::names::{atom_parts, key};
use crate::tree::{Atom, Base, Delim, Node, NodeKind, Op, Style};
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

/// Whether a row writes two or more different differentials d⟨x⟩ with an italic d (M dx + N dy = 0): a differential
/// form, part 4b-2's (spec §7). One d⟨x⟩ alone is a product (a x³ + … + d x + e = 0). The walk keeps its own stack.
pub(crate) fn differential_form(root: &Node) -> bool {
    let mut seen: Vec<String> = Vec::new();
    let mut stack = vec![root];
    while let Some(node) = stack.pop() {
        if let NodeKind::Juxt(items) = &node.kind {
            for pair in items.windows(2) {
                if let (Some(d), Some(x)) = (atom(&pair[0]), atom(&pair[1]))
                    && italic_d(d)
                    && let Some(parts) = atom_parts(x)
                {
                    let k = key(&parts);
                    if !seen.contains(&k) {
                        seen.push(k);
                    }
                }
            }
        }
        stack.extend(node.children());
    }
    seen.len() >= 2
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
