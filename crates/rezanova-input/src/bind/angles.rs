// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Angles (spec §15): ° multiplies by π/180 whatever it is attached to (30°, x°, (x + 5)°); D°M′S″ is one exact
//! number (−30°15′ = −(30°15′)); a trigonometric argument with no ° is in radians, shown on a chip only for a bare
//! number (user decision, 2026-12-03); and the checker's degree rules (the page features plan §1, group 1): ° on a
//! power, ° covering part of a sum in a trigonometric argument, a slash fraction before °, and ° on an inverse
//! trigonometric result.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

use super::Binder;
use super::expr::{Expr, ExprKind};
use super::rules::{Edit, Fix, Rule};
use super::symbols::SymKind;
use crate::text::math;
use crate::tree::{Delim, Node, NodeKind, Op, PostOp, PreOp, Src};

/// The trigonometric functions, whose arguments are angles.
const TRIG: &[&str] = &["sin", "cos", "tan", "cot", "sec", "csc"];
/// The inverse trigonometric functions, whose results are angles in radians.
const INVERSE_TRIG: &[&str] = &["arcsin", "arccos", "arctan", "arccot", "arcsec", "arccsc"];

/// Whether a built-in's argument is an angle.
pub(super) fn is_trig(id: &str) -> bool {
    TRIG.contains(&id)
}

impl Binder {
    /// x°: ° on a power reads two ways (an error); ° on an inverse trigonometric result multiplies its radians by
    /// π/180 again (a hint). Binds as `Postfix(Degree, x)`, which means x·π/180.
    pub(super) fn degrees(&mut self, x: &Node, src: Src) -> Expr {
        self.degree_on_power(x, src);
        let inner = self.bind(x);
        if let Some(id) = self.inverse_trig(&inner) {
            let fix = Fix {
                title: "remove the °".into(),
                edits: vec![self.edit(Src::new(x.src.end, src.end), "")],
                ..Fix::default()
            };
            let message = format!("{id} already gives radians; ° multiplies by π/180 again.");
            self.diag(Rule::DegreeOnInverse, src, message, vec![fix]);
        }
        Expr::new(ExprKind::Postfix(PostOp::Degree, Box::new(inner)), src)
    }

    /// x²° (in LaTeX ° is itself a superscript): (x²)° or x^{2°}? An error with both fixes.
    fn degree_on_power(&mut self, x: &Node, src: Src) {
        let lone = |s: &Node| matches!(s.kind, NodeKind::LoneOp(_));
        let (base_end, sup, sub_after) = match &x.kind {
            NodeKind::Atom(a) => match a.sup.as_deref() {
                Some(s) if !lone(s) => {
                    let after = a.sub.as_ref().is_some_and(|b| b.src.start > s.src.start);
                    (self.base_end(x, a), s, after || a.primes > 0)
                }
                _ => return,
            },
            NodeKind::Scripts(sc) => match sc.sup.as_deref() {
                Some(s) if !lone(s) => (sc.base.src.end, s, sc.sub.is_some() || sc.primes > 0),
                _ => return,
            },
            _ => return,
        };
        let whole = String::from(self.source(x.src));
        let mut fixes = vec![Fix {
            title: format!("{}: the power in degrees", math(&format!("({whole})°"))),
            edits: vec![self.insert(x.src.start, "("), self.insert(x.src.end, ")")],
            ..Fix::default()
        }];
        if !sub_after {
            let base = String::from(self.source(Src::new(x.src.start, base_end)));
            let exp = unbraced(self.source(sup.src));
            let atomic =
                matches!(&sup.kind, NodeKind::Number(_)) || matches!(&sup.kind, NodeKind::Atom(a) if a.is_bare());
            let exp_deg = if atomic {
                format!("{exp}^{{\\circ}}")
            } else {
                format!("({exp})^{{\\circ}}")
            };
            fixes.push(Fix {
                title: format!("{}: the exponent in degrees", math(&format!("{base}^{{{exp}°}}"))),
                edits: vec![self.edit(Src::new(x.src.start, src.end), &format!("{base}^{{{exp_deg}}}"))],
                ..Fix::default()
            });
        }
        self.diag(Rule::DegreeOnPower, src, "° on a power reads two ways.".into(), fixes);
    }

    /// The inverse trigonometric function a bound node applies, through brackets.
    fn inverse_trig(&self, e: &Expr) -> Option<&'static str> {
        let mut e = e;
        while let ExprKind::Group {
            open: Delim::Paren,
            body,
            ..
        } = &e.kind
        {
            e = body;
        }
        let ExprKind::Apply { head, .. } = &e.kind else {
            return None;
        };
        match self.table.get(*head).kind {
            SymKind::Builtin(id) if INVERSE_TRIG.contains(&id) => Some(id),
            _ => None,
        }
    }

    /// A trigonometric function's argument, as written (the inside of its brackets, or what follows it): a bare
    /// number is in radians, on a chip with "make it 30°"; a sum that ° covers only in part gets a hint.
    pub(super) fn trig_argument(&mut self, arg: &[Node]) {
        let [node] = arg else { return };
        match &node.kind {
            NodeKind::Number(n) => self.radians(node.src, n),
            NodeKind::Prefix(PreOp::Neg | PreOp::Plus, x) => {
                if let NodeKind::Number(n) = &x.kind {
                    self.radians(x.src, n);
                }
            }
            NodeKind::Infix(first, rest) if rest.iter().all(|(op, _)| op.level() == crate::tree::Level::Additive) => {
                let mut terms = vec![&**first];
                terms.extend(rest.iter().map(|(_, x)| x));
                self.partial_degrees(node, &terms);
            }
            _ => {}
        }
    }

    fn radians(&mut self, src: Src, n: &str) {
        let switch = Fix {
            title: format!("make it {}", math(&format!("{n}°"))),
            edits: vec![self.token(src, format!("{n}^{{\\circ}}"))],
            ..Fix::default()
        };
        self.reading(
            Rule::Radians,
            src,
            format!("{} · radians · default", math(n)),
            vec![switch],
        );
    }

    /// sin(x + 5°): ° applies only to 5, so x is in radians. A hint, with the fix (x + 5)°.
    fn partial_degrees(&mut self, sum: &Node, terms: &[&Node]) {
        let (deg, plain): (Vec<&Node>, Vec<&Node>) = terms.iter().partition(|t| has_degrees(t));
        if deg.is_empty() || plain.is_empty() {
            return;
        }
        let mut strip = Vec::new();
        let fixable = deg.iter().all(|t| strip_degrees(t, &mut strip));
        let shown: Vec<String> = deg.iter().map(|t| self.without(t.src, &strip)).collect();
        let rest: Vec<&str> = plain.iter().map(|t| self.source(t.src)).collect();
        let verb = if rest.len() == 1 { "is" } else { "are" };
        let maths = |parts: &[&str]| parts.iter().map(|p| math(p)).collect::<Vec<_>>().join(" and ");
        let message = format!(
            "° applies only to {} here, so {} {verb} in radians.",
            maths(&shown.iter().map(String::as_str).collect::<Vec<_>>()),
            maths(&rest)
        );
        let fixes = if fixable {
            let mut edits = vec![self.insert(sum.src.start, "(")];
            edits.extend(strip.iter().map(|(at, text)| self.edit(*at, text)));
            edits.push(self.insert(sum.src.end, ")^{\\circ}"));
            let whole = self.without(sum.src, &strip);
            vec![Fix {
                title: math(&format!("({whole})°")),
                edits,
                ..Fix::default()
            }]
        } else {
            Vec::new()
        };
        self.diag(Rule::PartialDegrees, sum.src, message, fixes);
    }

    /// The source of a range with some of its parts replaced (sorted, disjoint replacements inside it).
    fn without(&self, src: Src, parts: &[(Src, String)]) -> String {
        let mut out = String::new();
        let mut at = src.start;
        for (r, text) in parts.iter().filter(|(r, _)| r.start >= src.start && r.end <= src.end) {
            out.push_str(self.source(Src::new(at, r.start)));
            out.push_str(text);
            at = r.end;
        }
        out.push_str(self.source(Src::new(at, src.end)));
        out
    }

    /// 1/2°: ° applies only to 2. A hint, with (1/2)° or 1/(2°).
    pub(super) fn slash_degree(&mut self, first: &Node, rest: &[(Op, Node)]) {
        for k in 0..rest.len() {
            let (op, right) = &rest[k];
            if *op != Op::Slash {
                continue;
            }
            let (close, shown) = match &right.kind {
                NodeKind::Dms(d) if d.min.is_none() && d.sec.is_none() => {
                    let Some(deg) = &d.deg else { continue };
                    (self.edit(right.src, &format!("{deg})^{{\\circ}}")), deg.clone())
                }
                NodeKind::Postfix(PostOp::Degree, y) => (self.insert(y.src.end, ")"), String::from(self.source(y.src))),
                _ => continue,
            };
            let left = if k == 0 { first } else { &rest[k - 1].1 };
            let l = String::from(self.source(left.src));
            let fixes = vec![
                Fix {
                    title: math(&format!("({l}/{shown})°")),
                    edits: vec![self.insert(left.src.start, "("), close],
                    ..Fix::default()
                },
                Fix {
                    title: format!("keep {}", math(&format!("{l}/({shown}°)"))),
                    edits: vec![self.insert(right.src.start, "("), self.insert(right.src.end, ")")],
                    ..Fix::default()
                },
            ];
            let message = format!("° applies only to {} here.", math(&shown));
            self.diag(Rule::SlashDegree, left.src.cover(right.src), message, fixes);
        }
    }

    /// An insertion at one position.
    pub(super) fn insert(&self, at: usize, text: &str) -> Edit {
        self.edit(Src::new(at, at), text)
    }
}

/// Whether a term carries degrees: 5°, x°, 30°15′, −5°, 3x°, x°/2.
fn has_degrees(t: &Node) -> bool {
    match &t.kind {
        NodeKind::Dms(_) | NodeKind::Postfix(PostOp::Degree, _) => true,
        NodeKind::Prefix(_, x) => has_degrees(x),
        NodeKind::Juxt(items) => items.iter().any(has_degrees),
        NodeKind::Infix(first, rest) if is_multiplicative(rest) => {
            has_degrees(first) || rest.iter().any(|(_, x)| has_degrees(x))
        }
        NodeKind::Frac(a, b) => has_degrees(a) || has_degrees(b),
        _ => false,
    }
}

/// The replacements that remove a term's ° markers; false when one cannot be removed (arcminutes).
fn strip_degrees(t: &Node, out: &mut Vec<(Src, String)>) -> bool {
    match &t.kind {
        NodeKind::Dms(d) => match (&d.deg, &d.min, &d.sec) {
            (Some(deg), None, None) => {
                out.push((t.src, deg.clone()));
                true
            }
            _ => false,
        },
        NodeKind::Postfix(PostOp::Degree, x) => {
            out.push((Src::new(x.src.end, t.src.end), String::new()));
            true
        }
        NodeKind::Prefix(_, x) => strip_degrees(x, out),
        NodeKind::Juxt(items) => items.iter().filter(|x| has_degrees(x)).all(|x| strip_degrees(x, out)),
        NodeKind::Infix(first, rest) => {
            let mut ok = !has_degrees(first) || strip_degrees(first, out);
            for (_, x) in rest {
                ok = ok && (!has_degrees(x) || strip_degrees(x, out));
            }
            ok
        }
        NodeKind::Frac(a, b) => {
            (!has_degrees(a) || strip_degrees(a, out)) && (!has_degrees(b) || strip_degrees(b, out))
        }
        _ => true,
    }
}

fn is_multiplicative(rest: &[(Op, Node)]) -> bool {
    rest.iter()
        .all(|(op, _)| op.level() == crate::tree::Level::Multiplicative)
}

/// A script's source without its braces.
fn unbraced(s: &str) -> String {
    let t = s.trim();
    let inner = t.strip_prefix('{').and_then(|x| x.strip_suffix('}')).unwrap_or(t);
    String::from(inner)
}
