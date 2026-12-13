// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A compact, unambiguous text form of the surface tree, for tests and reports (not an input format).
//!
//! - Symbols print as written, with a style prefix when not italic (`rm:e`, `op:sin`, `it:mass` for an italic word),
//!   primes as `'`, scripts as `_{…}` and `^{…}`, pre-scripts in `[…]` and a meaning as `#id`: `[_{2}]F_{1}`,
//!   `e#elementary-charge`.
//! - Every other node is a parenthesised form: `(juxt 2 x)`, `(frac a b)`, `(group () x)`, `(dms 30 15 _)`.
//! - An operator chain prints its operands and operators in order: `(0 < a < b)`.

use alloc::format;
use alloc::string::String;

use crate::tree::{
    Accent, Atom, Base, BigOpKind, Delim, LoneOp, Node, NodeKind, Op, PostOp, PreOp, QuantKind, Style, UncKind,
};

/// The text form of a node.
pub fn sexp(node: &Node) -> String {
    let mut out = String::new();
    write(node, &mut out);
    out
}

fn write(node: &Node, out: &mut String) {
    match &node.kind {
        NodeKind::Number(n) => out.push_str(n),
        NodeKind::Atom(a) => atom(a, out),
        NodeKind::Inline(name) => {
            out.push('@');
            out.push_str(name);
        }
        NodeKind::Text(t) => out.push_str(&format!("{t:?}")),
        NodeKind::Placeholder => out.push('?'),
        NodeKind::Unit(u) => {
            out.push_str("(unit ");
            out.push_str(&u.id);
            out.push(' ');
            out.push_str(&format!("\"{}\"", u.display));
            out.push(')');
        }
        NodeKind::LoneOp(op) => out.push_str(lone(*op)),
        NodeKind::Bound(op, rhs) => form(out, "bound", &[op_text(op).as_str()], &[rhs]),
        NodeKind::Dms(d) => {
            let part = |p: &Option<String>| p.clone().unwrap_or_else(|| "_".into());
            out.push_str(&format!("(dms {} {} {})", part(&d.deg), part(&d.min), part(&d.sec)));
        }
        NodeKind::Group(g) => {
            let delims = format!("{}{}{}", if g.sized { "L" } else { "" }, open(g.open), close(g.close));
            form(out, "group", &[delims.as_str()], &[&g.body]);
        }
        NodeKind::Frac(a, b) => form(out, "frac", &[], &[a, b]),
        NodeKind::Binom(a, b) => form(out, "binom", &[], &[a, b]),
        NodeKind::Root { index: Some(n), body } => form(out, "root", &[], &[n, body]),
        NodeKind::Root { index: None, body } => form(out, "sqrt", &[], &[body]),
        NodeKind::Accent(a, body) => form(out, accent(*a), &[], &[body]),
        NodeKind::Scripts(s) => {
            out.push_str("(scripts ");
            write(&s.base, out);
            for _ in 0..s.primes {
                out.push_str(" '");
            }
            if let Some(sub) = &s.sub {
                out.push(' ');
                script(out, '_', sub);
            }
            if let Some(sup) = &s.sup {
                out.push(' ');
                script(out, '^', sup);
            }
            out.push(')');
        }
        NodeKind::Postfix(op, x) => {
            let name = match op {
                PostOp::Factorial => "!",
                PostOp::Degree => "deg",
                PostOp::Percent => "%",
            };
            form(out, name, &[], &[x]);
        }
        NodeKind::Prefix(op, x) => {
            let name = match op {
                PreOp::Neg => "neg",
                PreOp::Plus => "pos",
                PreOp::Pm => "pm",
                PreOp::Mp => "mp",
                PreOp::Not => "not",
            };
            form(out, name, &[], &[x]);
        }
        NodeKind::Quant(q) => {
            let name = if q.kind == QuantKind::Forall {
                "forall"
            } else {
                "exists"
            };
            form(out, name, &[], &[&q.binder, &q.body]);
        }
        NodeKind::BigOp(b) => {
            out.push('(');
            out.push_str(big(b.kind));
            if let Some(sub) = &b.sub {
                out.push(' ');
                script(out, '_', sub);
            }
            if let Some(sup) = &b.sup {
                out.push(' ');
                script(out, '^', sup);
            }
            out.push(' ');
            write(&b.body, out);
            out.push(')');
        }
        NodeKind::Juxt(items) => {
            out.push_str("(juxt");
            for item in items {
                out.push(' ');
                write(item, out);
            }
            out.push(')');
        }
        NodeKind::Infix(first, rest) => {
            out.push('(');
            write(first, out);
            for (op, x) in rest {
                out.push(' ');
                out.push_str(&op_text(op));
                out.push(' ');
                write(x, out);
            }
            out.push(')');
        }
    }
}

fn form(out: &mut String, name: &str, words: &[&str], nodes: &[&Node]) {
    out.push('(');
    out.push_str(name);
    for w in words {
        out.push(' ');
        out.push_str(w);
    }
    for n in nodes {
        out.push(' ');
        write(n, out);
    }
    out.push(')');
}

fn script(out: &mut String, c: char, node: &Node) {
    out.push(c);
    out.push('{');
    write(node, out);
    out.push('}');
}

fn atom(a: &Atom, out: &mut String) {
    if a.pre_sub.is_some() || a.pre_sup.is_some() {
        out.push('[');
        if let Some(s) = &a.pre_sub {
            script(out, '_', s);
        }
        if let Some(s) = &a.pre_sup {
            script(out, '^', s);
        }
        out.push(']');
    }
    out.push_str(match a.style {
        Style::Italic if matches!(a.base, Base::Word(_)) => "it:",
        Style::Italic => "",
        Style::Upright => "rm:",
        Style::Bold => "bf:",
        Style::Blackboard => "bb:",
        Style::Calligraphic => "cal:",
        Style::Sans => "sf:",
        Style::Operator => "op:",
    });
    match &a.base {
        Base::Letter(c) => out.push(*c),
        Base::Greek(name) | Base::Symbol(name) => {
            out.push('\\');
            out.push_str(name);
        }
        Base::Word(w) => out.push_str(w),
    }
    for _ in 0..a.primes {
        out.push('\'');
    }
    if let Some(s) = &a.sub {
        script(out, '_', s);
    }
    if let Some(s) = &a.sup {
        script(out, '^', s);
    }
    if let Some(m) = &a.meaning {
        out.push('#');
        out.push_str(m);
    }
}

fn lone(op: LoneOp) -> &'static str {
    match op {
        LoneOp::Plus => "+",
        LoneOp::Minus => "-",
        LoneOp::Pm => "±",
        LoneOp::Mp => "∓",
        LoneOp::Star => "*",
    }
}

fn open(d: Delim) -> char {
    match d {
        Delim::Paren => '(',
        Delim::Bracket => '[',
        Delim::Brace => '{',
        Delim::Bar => '|',
        Delim::DoubleBar => '‖',
        Delim::Angle => '<',
        Delim::Null => '.',
        Delim::Invisible => '_',
    }
}

fn close(d: Delim) -> char {
    match d {
        Delim::Paren => ')',
        Delim::Bracket => ']',
        Delim::Brace => '}',
        Delim::Angle => '>',
        other => open(other),
    }
}

fn accent(a: Accent) -> &'static str {
    match a {
        Accent::Overline => "overline",
        Accent::Bar => "bar",
        Accent::Tilde => "tilde",
        Accent::Hat => "hat",
        Accent::Vec => "vec",
        Accent::Dot => "dot",
        Accent::Ddot => "ddot",
    }
}

fn big(k: BigOpKind) -> &'static str {
    match k {
        BigOpKind::Sum => "sum",
        BigOpKind::Prod => "prod",
        BigOpKind::Int => "int",
        BigOpKind::Iint => "iint",
        BigOpKind::Iiint => "iiint",
        BigOpKind::Oint => "oint",
        BigOpKind::Lim => "lim",
    }
}

/// An operator's symbol in the text form.
pub fn op_text(op: &Op) -> String {
    let s = match op {
        Op::Semicolon => ";",
        Op::Mid => "∣",
        Op::Colon => ":",
        Op::Comma => ",",
        Op::Iff => "⇔",
        Op::Implies => "⇒",
        Op::Or => "∨",
        Op::And => "∧",
        Op::Eq => "=",
        Op::Ne => "≠",
        Op::Lt => "<",
        Op::Le => "≤",
        Op::Gt => ">",
        Op::Ge => "≥",
        Op::In => "∈",
        Op::NotIn => "∉",
        Op::Subset => "⊂",
        Op::SubsetEq => "⊆",
        Op::Supset => "⊃",
        Op::SupsetEq => "⊇",
        Op::To => "→",
        Op::MapsTo => "↦",
        Op::Approx => "≈",
        Op::Equiv => "≡",
        Op::Sim => "∼",
        Op::Cup => "∪",
        Op::Cap => "∩",
        Op::SetMinus => "∖",
        Op::Add => "+",
        Op::Sub => "-",
        Op::Pm => "±",
        Op::Mp => "∓",
        Op::Unc(UncKind::Standard) => "±u",
        Op::Unc(UncKind::Bounds) => "±b",
        Op::Unc(UncKind::Expanded(k)) => return format!("±U[k={k}]"),
        Op::Cdot => "·",
        Op::Times => "×",
        Op::Slash => "/",
        Op::Div => "÷",
        Op::Star => "*",
        Op::Compose => "∘",
    };
    s.into()
}
