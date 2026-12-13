// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The surface tree back to LaTeX, one canonical spelling per construct, in MathLive's own forms where it has them
//! (`\le`, `\ne`, `\left(`, `^{\prime}`, `^{\circ}`, `\mathrm{e}`).
//!
//! For every tree the reader produces, reading the printed LaTeX gives the same tree, and printing is idempotent.
//! Unsized bars print as `\lvert … \rvert`, which cannot be misread whatever surrounds them. Spaces are added only
//! where tokens would otherwise merge: after a command name before a letter, and `\,` between adjacent numbers and
//! after an inline name.

use alloc::string::String;

use crate::atoms::OPERATOR_NAMES;
use crate::tokens::{Marker, marker_data};
use crate::tree::{
    Accent, Atom, Base, BigOpKind, Delim, LoneOp, Node, NodeKind, Op, PostOp, PreOp, QuantKind, Scripts, Style,
};

/// The canonical LaTeX of a node.
pub fn print(node: &Node) -> String {
    let mut out = String::new();
    write(node, &mut out);
    out
}

/// Whether `out` ends with a command name made of letters (`\sin`), so a following letter would join it.
fn ends_with_command(out: &str) -> bool {
    let letters = out.len() - out.trim_end_matches(|c: char| c.is_ascii_alphabetic()).len();
    if letters == 0 {
        return false;
    }
    let head = &out[..out.len() - letters];
    head.ends_with('\\') && !head[..head.len() - 1].ends_with('\\')
}

/// Appends `s`, with a space if it would otherwise join a preceding command name.
fn push(out: &mut String, s: &str) {
    if s.starts_with(|c: char| c.is_ascii_alphabetic()) && ends_with_command(out) {
        out.push(' ');
    }
    out.push_str(s);
}

fn write(node: &Node, out: &mut String) {
    match &node.kind {
        NodeKind::Number(n) => push(out, n),
        NodeKind::Atom(a) => atom(a, out),
        NodeKind::Inline(name) => {
            push(out, "@");
            out.push_str(name);
        }
        NodeKind::Text(t) => {
            push(out, "\\text{");
            out.push_str(t);
            out.push('}');
        }
        NodeKind::Placeholder => push(out, "\\placeholder{}"),
        NodeKind::Unit(u) => {
            push(out, "\\htmlData{");
            out.push_str(&marker_data(&Marker::Unit(u.id.clone())));
            out.push_str("}{");
            out.push_str(&u.display);
            out.push('}');
        }
        NodeKind::LoneOp(op) => push(out, lone(*op)),
        NodeKind::Bound(op, rhs) => {
            push(out, op_latex(op).as_str());
            write(rhs, out);
        }
        NodeKind::Dms(d) => {
            for (part, mark) in [
                (&d.deg, "^{\\circ}"),
                (&d.min, "^{\\prime}"),
                (&d.sec, "^{\\prime\\prime}"),
            ] {
                if let Some(n) = part {
                    push(out, n);
                    out.push_str(mark);
                }
            }
        }
        NodeKind::Group(g) => {
            push(out, &open(g.open, g.sized));
            write(&g.body, out);
            push(out, &close(g.close, g.sized));
        }
        NodeKind::Frac(a, b) => two(out, "\\frac", a, b),
        NodeKind::Binom(a, b) => two(out, "\\binom", a, b),
        NodeKind::Root { index, body } => {
            push(out, "\\sqrt");
            if let Some(n) = index {
                out.push('[');
                write(n, out);
                out.push(']');
            }
            braced(out, body);
        }
        NodeKind::Accent(a, body) => {
            push(out, accent(*a));
            braced(out, body);
        }
        NodeKind::Scripts(s) => scripts(s, out),
        NodeKind::Postfix(op, x) => {
            write(x, out);
            out.push_str(match op {
                PostOp::Factorial => "!",
                PostOp::Degree => "^{\\circ}",
                PostOp::Percent => "\\%",
            });
        }
        NodeKind::Prefix(op, x) => {
            push(
                out,
                match op {
                    PreOp::Neg => "-",
                    PreOp::Plus => "+",
                    PreOp::Pm => "\\pm",
                    PreOp::Mp => "\\mp",
                    PreOp::Not => "\\lnot",
                },
            );
            write(x, out);
        }
        NodeKind::Quant(q) => {
            push(
                out,
                if q.kind == QuantKind::Forall {
                    "\\forall"
                } else {
                    "\\exists"
                },
            );
            write(&q.binder, out);
            out.push(':');
            write(&q.body, out);
        }
        NodeKind::BigOp(b) => {
            push(out, big(b.kind));
            if let Some(sub) = &b.sub {
                out.push('_');
                braced(out, sub);
            }
            if let Some(sup) = &b.sup {
                out.push('^');
                braced(out, sup);
            }
            write(&b.body, out);
        }
        NodeKind::Juxt(items) => {
            for (i, item) in items.iter().enumerate() {
                let piece = print(item);
                if i > 0 && separated(&items[i - 1], &piece) {
                    out.push_str("\\,");
                }
                push(out, &piece);
            }
        }
        NodeKind::Infix(first, rest) => {
            write(first, out);
            for (op, x) in rest {
                push(out, &op_latex(op));
                write(x, out);
            }
        }
    }
}

/// Whether two adjacent items need `\,` to stay apart: a number before a digit, or an inline name before a letter
/// or digit.
fn separated(prev: &Node, next: &str) -> bool {
    match &prev.kind {
        NodeKind::Number(_) => next.starts_with(|c: char| c.is_ascii_digit()),
        NodeKind::Inline(_) => next.starts_with(|c: char| c.is_ascii_alphanumeric()),
        _ => false,
    }
}

fn braced(out: &mut String, node: &Node) {
    out.push('{');
    write(node, out);
    out.push('}');
}

fn two(out: &mut String, cmd: &str, a: &Node, b: &Node) {
    push(out, cmd);
    braced(out, a);
    braced(out, b);
}

/// Primes and a superscript, together as MathLive writes them: `^{\prime}`, `^{\prime\prime2}`.
fn primes_and_sup(out: &mut String, primes: u32, sup: Option<&Node>) {
    if primes == 0 && sup.is_none() {
        return;
    }
    out.push_str("^{");
    for _ in 0..primes {
        out.push_str("\\prime");
    }
    if let Some(s) = sup {
        write(s, out);
    }
    out.push('}');
}

fn scripts(s: &Scripts, out: &mut String) {
    write(&s.base, out);
    if let Some(sub) = &s.sub {
        out.push('_');
        braced(out, sub);
    }
    primes_and_sup(out, s.primes, s.sup.as_deref());
}

fn atom(a: &Atom, out: &mut String) {
    if let Some(m) = &a.meaning {
        push(out, "\\htmlData{");
        out.push_str(&marker_data(&Marker::Sym(m.clone())));
        out.push_str("}{");
        let bare = Atom {
            meaning: None,
            ..a.clone()
        };
        atom(&bare, out);
        out.push('}');
        return;
    }
    if a.pre_sub.is_some() || a.pre_sup.is_some() {
        push(out, "{}");
        if let Some(s) = &a.pre_sub {
            out.push('_');
            braced(out, s);
        }
        if let Some(s) = &a.pre_sup {
            out.push('^');
            braced(out, s);
        }
    }
    base(a, out);
    if let Some(sub) = &a.sub {
        out.push('_');
        braced(out, sub);
    }
    primes_and_sup(out, a.primes, a.sup.as_deref());
}

fn base(a: &Atom, out: &mut String) {
    let name = match &a.base {
        Base::Letter(c) => {
            let mut s = String::new();
            s.push(*c);
            s
        }
        Base::Greek(g) | Base::Symbol(g) => {
            let mut s = String::from("\\");
            s.push_str(g);
            s
        }
        Base::Word(w) => w.clone(),
    };
    let wrap = match (a.style, &a.base) {
        (Style::Italic, Base::Word(_)) => "\\mathit",
        (Style::Italic, _) => return push(out, &name),
        (Style::Operator, Base::Word(w)) if OPERATOR_NAMES.contains(&w.as_str()) => {
            push(out, "\\");
            out.push_str(w);
            return;
        }
        (Style::Operator, _) => "\\operatorname",
        (Style::Upright, _) => "\\mathrm",
        (Style::Bold, Base::Greek(_)) => "\\boldsymbol",
        (Style::Bold, _) => "\\mathbf",
        (Style::Blackboard, _) => "\\mathbb",
        (Style::Calligraphic, _) => "\\mathcal",
        (Style::Sans, _) => "\\mathsf",
    };
    push(out, wrap);
    out.push('{');
    out.push_str(&name);
    out.push('}');
}

fn lone(op: LoneOp) -> &'static str {
    match op {
        LoneOp::Plus => "+",
        LoneOp::Minus => "-",
        LoneOp::Pm => "\\pm",
        LoneOp::Mp => "\\mp",
        LoneOp::Star => "*",
    }
}

fn open(d: Delim, sized: bool) -> String {
    let s = match (d, sized) {
        (Delim::Paren, _) => "(",
        (Delim::Bracket, _) => "[",
        (Delim::Brace, _) => "\\{",
        (Delim::Bar, true) => "|",
        (Delim::Bar, false) => "\\lvert",
        (Delim::DoubleBar, _) => "\\lVert",
        (Delim::Angle, _) => "\\langle",
        (Delim::Null, _) => ".",
        (Delim::Invisible, _) => "{",
    };
    if sized { alloc::format!("\\left{s}") } else { s.into() }
}

fn close(d: Delim, sized: bool) -> String {
    let s = match (d, sized) {
        (Delim::Paren, _) => ")",
        (Delim::Bracket, _) => "]",
        (Delim::Brace, _) => "\\}",
        (Delim::Bar, true) => "|",
        (Delim::Bar, false) => "\\rvert",
        (Delim::DoubleBar, _) => "\\rVert",
        (Delim::Angle, _) => "\\rangle",
        (Delim::Null, _) => ".",
        (Delim::Invisible, _) => "}",
    };
    if sized { alloc::format!("\\right{s}") } else { s.into() }
}

fn accent(a: Accent) -> &'static str {
    match a {
        Accent::Overline => "\\overline",
        Accent::Bar => "\\bar",
        Accent::Tilde => "\\tilde",
        Accent::Hat => "\\hat",
        Accent::Vec => "\\vec",
        Accent::Dot => "\\dot",
        Accent::Ddot => "\\ddot",
    }
}

fn big(k: BigOpKind) -> &'static str {
    match k {
        BigOpKind::Sum => "\\sum",
        BigOpKind::Prod => "\\prod",
        BigOpKind::Int => "\\int",
        BigOpKind::Iint => "\\iint",
        BigOpKind::Iiint => "\\iiint",
        BigOpKind::Oint => "\\oint",
        BigOpKind::Lim => "\\lim",
    }
}

/// An operator's canonical LaTeX.
pub fn op_latex(op: &Op) -> String {
    let s = match op {
        Op::Semicolon => ";",
        Op::Mid => "\\mid",
        Op::Colon => ":",
        Op::Comma => ",",
        Op::Iff => "\\iff",
        Op::Implies => "\\implies",
        Op::Or => "\\lor",
        Op::And => "\\land",
        Op::Eq => "=",
        Op::Ne => "\\ne",
        Op::Lt => "<",
        Op::Le => "\\le",
        Op::Gt => ">",
        Op::Ge => "\\ge",
        Op::In => "\\in",
        Op::NotIn => "\\notin",
        Op::Subset => "\\subset",
        Op::SubsetEq => "\\subseteq",
        Op::Supset => "\\supset",
        Op::SupsetEq => "\\supseteq",
        Op::To => "\\to",
        Op::MapsTo => "\\mapsto",
        Op::Approx => "\\approx",
        Op::Equiv => "\\equiv",
        Op::Sim => "\\sim",
        Op::Cup => "\\cup",
        Op::Cap => "\\cap",
        Op::SetMinus => "\\setminus",
        Op::Add => "+",
        Op::Sub => "-",
        Op::Pm => "\\pm",
        Op::Mp => "\\mp",
        Op::Unc(kind) => {
            let data = marker_data(&Marker::Unc(kind.clone()));
            return alloc::format!("\\htmlData{{{data}}}{{\\pm}}");
        }
        Op::Cdot => "\\cdot",
        Op::Times => "\\times",
        Op::Slash => "/",
        Op::Div => "\\div",
        Op::Star => "*",
        Op::Compose => "\\circ",
    };
    s.into()
}

#[cfg(test)]
mod tests {
    use super::print;
    use crate::math::parse_math;

    #[test]
    fn canonical_spellings() {
        for (src, want) in [
            ("x\\leq 2\\neq y", "x\\le2\\ne y"),
            ("\\sin x+\\operatorname{sin}y", "\\sin x+\\sin y"),
            ("\\exponentialE^{x}", "\\mathrm{e}^{x}"),
            ("|x|", "\\lvert x\\rvert"),
            ("\\dfrac{1}{2}\\,\\pi r", "\\frac{1}{2}\\pi r"),
            ("y'", "y^{\\prime}"),
            ("y'^2", "y^{\\prime2}"),
            ("x^{\\prime}y", "x^{\\prime}y"),
            ("30^\\circ15'", "30^{\\circ}15^{\\prime}"),
            ("2\\,3", "2\\,3"),
            ("@mass\\,x", "@mass\\,x"),
            (
                "\\boldsymbol{x}+\\boldsymbol{\\alpha}",
                "\\mathbf{x}+\\boldsymbol{\\alpha}",
            ),
            ("\\R\\cup\\mathbb{Z}", "\\mathbb{R}\\cup\\mathbb{Z}"),
            ("\\left\\{x\\mid x>0\\right.", "\\left\\{x\\mid x>0\\right."),
            ("150\\htmlData{ unc = std }{\\pm}1", "150\\htmlData{unc=std}{\\pm}1"),
            ("\\mathit{mass}\\cdot a", "\\mathit{mass}\\cdot a"),
        ] {
            let tree = parse_math(src).unwrap_or_else(|e| panic!("{src}: {e:?}"));
            let printed = print(&tree);
            assert_eq!(printed, want, "{src}");
            assert_eq!(parse_math(&printed).as_ref(), Ok(&tree), "{src}");
        }
    }
}
