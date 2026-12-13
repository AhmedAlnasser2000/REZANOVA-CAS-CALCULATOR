// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Derivatives and differentials (spec §7, §9): Leibniz and partial derivatives (dy/dx, d²y/dx², ∂²u/∂x∂y), d/dx and
//! ∂_x before what they act on, differentials (M dx + N dy = 0), ∂Ω, ∇, fractional derivatives (D^α), primes and
//! dots on names and brackets, and the chips and rules that go with them.

use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};

use super::Binder;
use super::expr::{Convention, Expr, ExprKind};
use super::infer::{VarSource, diff_op, leibniz_vars};
use super::names::{atom_parts, key};
use super::registry;
use super::rules::{Edit, Fix, Rule, declare};
use super::symbols::{Origin, SymKind, Symbol, SymbolId};
use super::walk::{atom, comma_items, is_paren, italic_d};
use crate::print::print;
use crate::text::math;
use crate::tree::{Atom, Base, Node, NodeKind, Op, PreOp, Src, Style};

/// The order written as a superscript on d, ∂ or a variable: none is 1; anything but a whole number is `None`.
fn order_of(a: &Atom) -> Option<u32> {
    match a.sup.as_deref().map(|s| &s.kind) {
        None => Some(1),
        Some(NodeKind::Number(n)) => n.parse().ok().filter(|n| *n > 0),
        _ => None,
    }
}

/// A name's key and display (an atom without its superscript).
fn name(a: &Atom) -> Option<(String, String)> {
    let base = Atom { sup: None, ..a.clone() };
    Some((key(&atom_parts(&base)?), print(&Node::new(NodeKind::Atom(base)))))
}

fn is_partial(a: &Atom) -> bool {
    matches!(&a.base, Base::Symbol(s) if s == "partial")
}

impl Binder {
    /// A derivative's variable.
    fn wrt(&mut self, a: &Atom) -> Option<SymbolId> {
        let (k, d) = name(a)?;
        // The inference pass registered every derivative's variable, so binding only looks it up: what a later
        // occurrence of the same letter means never depends on the order of the rows.
        let id = self.var_symbol(&k, &d, SymKind::Independent, Rule::Derivative);
        self.table.used(id);
        Some(id)
    }

    /// Whether an inferred name's chip still has to be shown (one chip per name).
    pub(super) fn announce(&mut self, id: SymbolId) -> bool {
        if self.announced.contains(&id) {
            return false;
        }
        self.announced.push(id);
        true
    }

    /// Where an operator's glyph ends (before its superscript).
    fn glyph_end(&self, node: &Node) -> usize {
        match atom(node) {
            Some(a) => self.base_end(node, a),
            None => node.src.end,
        }
    }

    /// A Leibniz or partial derivative: the operator `op` (d, d², ∂, ∂²) on `body` over the denominator `den`.
    /// `None` when it is not one (a declared d, mixed operators, an order that is not a whole number); an italic d
    /// used elsewhere in the problem is an error with both readings.
    fn leibniz_with(&mut self, op: &Node, body: &[Node], den: &Node, src: Src, operator: bool) -> Option<Expr> {
        let op_atom = atom(op).filter(|a| diff_op(a))?;
        let vars = leibniz_vars(den)?;
        let den_ops: Vec<&Node> = match &den.kind {
            NodeKind::Juxt(items) => items.iter().step_by(2).collect(),
            _ => return None,
        };
        let partial = is_partial(op_atom);
        if den_ops.iter().any(|o| atom(o).is_some_and(is_partial) != partial) {
            return None;
        }
        let italic: Vec<&Node> = core::iter::once(op)
            .chain(den_ops.iter().copied())
            .filter(|o| atom(o).is_some_and(italic_d))
            .collect();
        if !italic.is_empty() {
            if self.table.declared("d") {
                return None;
            }
            if !self.evidence.leibniz_ok {
                let upright = italic
                    .iter()
                    .map(|o| Edit {
                        at: self.loc(Src::new(o.src.start, self.glyph_end(o))),
                        text: "\\mathrm{d}".into(),
                    })
                    .collect();
                let product = italic
                    .iter()
                    .map(|o| {
                        let at = self.glyph_end(o);
                        Edit {
                            at: self.loc(Src::new(at, at)),
                            text: "\\cdot ".into(),
                        }
                    })
                    .collect();
                let fixes = vec![
                    Fix {
                        title: "a derivative: write an upright d".into(),
                        edits: upright,
                        ..Fix::default()
                    },
                    Fix {
                        title: format!("a product: {} over {}", math("d\\cdot y"), math("d\\cdot x")),
                        edits: product,
                        ..Fix::default()
                    },
                ];
                let message = "d is used elsewhere in this problem, so this could be a derivative or a product.";
                self.diag(Rule::LeibnizAmbiguous, src, message.into(), fixes);
                return None;
            }
        }
        let n = order_of(op_atom)?;
        let mut wrt: Vec<(SymbolId, u32)> = Vec::new();
        for (_, v) in &vars {
            let power = order_of(v)?;
            let id = self.wrt(v)?;
            match wrt.iter_mut().find(|(w, _)| *w == id) {
                Some(entry) => entry.1 += power,
                None => wrt.push((id, power)),
            }
        }
        let m: u32 = wrt.iter().map(|(_, p)| p).sum();
        if n != m {
            let glyph = String::from(self.source(Src::new(op.src.start, self.glyph_end(op))));
            // A command keeps a space after it, so it never runs into the letter that follows (\partial u).
            let text = if m == 1 {
                format!("{glyph} ")
            } else {
                format!("{glyph}^{{{m}}}")
            };
            let fix = Fix {
                title: format!("make the order {m}"),
                edits: vec![Edit {
                    at: self.loc(op.src),
                    text,
                }],
                ..Fix::default()
            };
            let message = format!("The derivative's order above is {n}, but the variables below add up to {m}.");
            self.diag(Rule::DerivativeOrder, op.src, message, vec![fix]);
        }
        let body_is_empty = body.is_empty();
        let body = match body {
            [] => {
                self.diag(
                    Rule::MissingArgument,
                    src,
                    "This derivative has nothing to act on.".into(),
                    Vec::new(),
                );
                Expr::new(ExprKind::Invalid, src)
            }
            [one] => self.bind(one),
            many => self.bind_items(many, many[0].src.cover(many[many.len() - 1].src)),
        };
        // The product switch reads d·y over d·x; d/dx with nothing above but d has no product reading.
        let operator = operator || body_is_empty;
        if !italic.is_empty() && !operator {
            let edits = italic
                .iter()
                .map(|o| {
                    let at = self.glyph_end(o);
                    Edit {
                        at: self.loc(Src::new(at, at)),
                        text: "\\cdot ".into(),
                    }
                })
                .collect();
            let switch = Fix {
                title: format!("{}, a product", math("(d\\cdot y)/(d\\cdot x)")),
                edits,
                ..Fix::default()
            };
            self.reading(
                Rule::Leibniz,
                src,
                format!("{} · a derivative · default", math("dy/dx")),
                vec![switch],
            );
        }
        if !italic.is_empty() && operator {
            self.reading(
                Rule::Leibniz,
                src,
                format!("{} · a derivative · default", math("d/dx")),
                Vec::new(),
            );
        }
        Some(Expr::new(
            ExprKind::Diff {
                body: Box::new(body),
                wrt,
            },
            src,
        ))
    }

    /// A fraction that is a derivative (dy/dx, ∂u/∂x); the bare operator d/dx alone has nothing to act on.
    pub(super) fn leibniz(&mut self, num: &Node, den: &Node, src: Src) -> Option<Expr> {
        let items: &[Node] = match &num.kind {
            NodeKind::Juxt(items) => items,
            _ => core::slice::from_ref(num),
        };
        let (op, body) = items.split_first()?;
        self.leibniz_with(op, body, den, src, false)
    }

    /// ∂_x u, ∂Ω, ∇, d/dx before what it acts on, a differential, or D^α at `items[i]`: the bound node pushed to
    /// `out` and the next index, or `None` when `items[i]` is none of them.
    pub(super) fn calculus_item(&mut self, items: &[Node], i: usize, out: &mut Vec<Expr>) -> Option<usize> {
        let item = &items[i];
        let rest = &items[i + 1..];
        let span = item.src.cover(items[items.len() - 1].src);
        if let NodeKind::Frac(num, den) = &item.kind
            && atom(num).is_some_and(diff_op)
            && leibniz_vars(den).is_some()
        {
            let e = self.leibniz_with(num, rest, den, span, true)?;
            out.push(e);
            return Some(items.len());
        }
        let a = atom(item)?;
        // Primes on ∂ or ∇ are an error, reported where symbols are read.
        if a.primes > 0 && matches!(a.base, Base::Symbol(_)) {
            return None;
        }
        if is_partial(a) && a.meaning.is_none() {
            return Some(self.partial(items, i, a, out));
        }
        if matches!(&a.base, Base::Symbol(s) if s == "nabla") {
            let power = order_of(a).unwrap_or(1);
            let body = (!rest.is_empty()).then(|| Box::new(self.bind_items(rest, rest[0].src.cover(span))));
            out.push(Expr::new(ExprKind::Nabla { power, body }, span));
            return Some(items.len());
        }
        let upright_d = a.base == Base::Letter('d') && a.style == Style::Upright && a.is_bare();
        let form_d = italic_d(a) && self.evidence.form && !self.table.declared("d");
        if upright_d || form_d {
            let var = rest
                .first()
                .and_then(atom)
                .filter(|v| v.is_bare() && atom_parts(v).is_some());
            let Some(v) = var else {
                if !upright_d {
                    return None;
                }
                self.diag(
                    Rule::MissingArgument,
                    item.src,
                    "This d has no variable after it.".into(),
                    Vec::new(),
                );
                out.push(Expr::new(ExprKind::Invalid, item.src));
                return Some(i + 1);
            };
            let id = self.wrt(v)?;
            let src = item.src.cover(rest[0].src);
            if form_d && !self.form_read {
                self.form_read = true;
                let switch = declare("d is a coefficient", "param", "d");
                self.reading(
                    Rule::DifferentialForm,
                    src,
                    "d⟨x⟩ · a differential form · default".into(),
                    vec![switch],
                );
            }
            out.push(Expr::new(ExprKind::Differential(id), src));
            return Some(i + 2);
        }
        let fractional = a.base == Base::Letter('D')
            && a.meaning.is_none()
            && a.sup.is_some()
            && self.explicit("D").is_none()
            && (a.pre_sup.is_some() || a.sub.is_none() && a.pre_sub.is_none() && !rest.is_empty());
        if fractional {
            out.push(self.fractional(item, a, rest, span));
            return Some(items.len());
        }
        None
    }

    /// Whether `items[j]` is an italic d starting a differential in a differential form.
    pub(super) fn differential_d(&self, items: &[Node], j: usize) -> bool {
        atom(&items[j]).is_some_and(italic_d)
            && self.evidence.form
            && !self.table.declared("d")
            && items
                .get(j + 1)
                .and_then(atom)
                .is_some_and(|v| v.is_bare() && atom_parts(v).is_some())
    }

    /// ∂_x u and ∂_{xy} u (a partial derivative of the rest), ∂Ω (a boundary, a name), or a lone ∂.
    fn partial(&mut self, items: &[Node], i: usize, a: &Atom, out: &mut Vec<Expr>) -> usize {
        let item = &items[i];
        let rest = &items[i + 1..];
        let span = item.src.cover(items[items.len() - 1].src);
        if let Some(sub) = &a.sub {
            let vars: Vec<&Node> = match &sub.kind {
                NodeKind::Juxt(vs) => vs.iter().collect(),
                _ => comma_items(sub),
            };
            let single = vars.len() == 1;
            let mut wrt: Vec<(SymbolId, u32)> = Vec::new();
            for v in vars {
                let Some(id) = atom(v).and_then(|v| self.wrt(v)) else {
                    self.diag(
                        Rule::NoSuchSlot,
                        v.src,
                        "∂ takes variables in its subscript.".into(),
                        Vec::new(),
                    );
                    out.push(Expr::new(ExprKind::Invalid, span));
                    return items.len();
                };
                let power = if single { order_of(a).unwrap_or(1) } else { 1 };
                wrt.push((id, power));
            }
            let body = if rest.is_empty() {
                self.diag(
                    Rule::MissingArgument,
                    item.src,
                    "This ∂ has nothing to act on.".into(),
                    Vec::new(),
                );
                Expr::new(ExprKind::Invalid, item.src)
            } else {
                self.bind_items(rest, rest[0].src.cover(span))
            };
            out.push(Expr::new(
                ExprKind::Diff {
                    body: Box::new(body),
                    wrt,
                },
                span,
            ));
            return items.len();
        }
        if let Some((k, d)) = rest.first().and_then(atom).filter(|n| n.is_bare()).and_then(name) {
            let src = item.src.cover(rest[0].src);
            let k = format!("\\partial {k}");
            let display = format!("\\partial {d}");
            let id = match self.table.lookup(&k) {
                Some(id) => id,
                None => self
                    .table
                    .add_global(Symbol::new(k, display.clone(), SymKind::Free, Origin::Undeclared)),
            };
            self.table.used(id);
            self.reading(
                Rule::Boundary,
                src,
                format!("{} · a boundary (one name)", math(&display)),
                Vec::new(),
            );
            out.push(Expr::new(ExprKind::Sym(id), src));
            return i + 2;
        }
        self.diag(
            Rule::MissingArgument,
            item.src,
            "This ∂ has no variable.".into(),
            Vec::new(),
        );
        out.push(Expr::new(ExprKind::Invalid, item.src));
        i + 1
    }

    /// D^α y(t) asks for its convention; `{}_a^{C}D_t^{α}` and `{}_a^{RL}D_t^{α}` are written with it.
    fn fractional(&mut self, item: &Node, a: &Atom, rest: &[Node], span: Src) -> Expr {
        let order = Box::new(match &a.sup {
            Some(s) => self.bind(s),
            None => Expr::new(ExprKind::Invalid, item.src),
        });
        let body = Box::new(if rest.is_empty() {
            self.diag(
                Rule::MissingArgument,
                item.src,
                "This derivative has nothing to act on.".into(),
                Vec::new(),
            );
            Expr::new(ExprKind::Invalid, item.src)
        } else {
            self.bind_items(rest, rest[0].src.cover(span))
        });
        let convention = match a.pre_sup.as_deref().map(|p| &p.kind) {
            Some(NodeKind::Atom(p)) if p.base == Base::Letter('C') => Some(Convention::Caputo),
            Some(NodeKind::Atom(p)) if p.base == Base::Word("RL".into()) => Some(Convention::RiemannLiouville),
            Some(NodeKind::Juxt(ps))
                if ps.len() == 2
                    && atom(&ps[0]).is_some_and(|p| p.base == Base::Letter('R'))
                    && atom(&ps[1]).is_some_and(|p| p.base == Base::Letter('L')) =>
            {
                Some(Convention::RiemannLiouville)
            }
            _ => None,
        };
        let lower = a.pre_sub.as_ref().map(|l| Box::new(self.bind(l)));
        let var = a.sub.as_deref().and_then(atom).and_then(|v| self.wrt(v));
        if convention.is_none() {
            // The variable: the one plain letter the function is written with, else t.
            let t = match rest {
                [_, g, ..] if is_paren(Some(g)) => match &g.kind {
                    NodeKind::Group(gr) => match comma_items(&gr.body)[..] {
                        [v] if atom(v).is_some_and(|v| v.is_bare()) => self.source(v.src).to_string(),
                        _ => String::from("t"),
                    },
                    _ => String::from("t"),
                },
                _ => String::from("t"),
            };
            let alpha = a
                .sup
                .as_ref()
                .map_or(String::new(), |s| String::from(self.source(s.src)));
            let fixes = [("Caputo", "C"), ("Riemann–Liouville", "\\mathrm{RL}")]
                .iter()
                .map(|(title, mark)| Fix {
                    title: format!("{title}, from 0"),
                    edits: vec![self.token(item.src, format!("{{}}_{{0}}^{{{mark}}}D_{{{t}}}^{{{alpha}}}"))],
                    ..Fix::default()
                })
                .collect();
            let message = "A fractional derivative needs its convention: Caputo or Riemann–Liouville.";
            self.diag(Rule::FractionalConvention, item.src, message.into(), fixes);
        }
        Expr::new(
            ExprKind::FracDeriv {
                convention,
                lower,
                var,
                order,
                body,
            },
            span,
        )
    }

    /// The chip of a derivative of an inferred function, at each occurrence: its variable, and the switches to the
    /// other common variable and (for primes) to a plain name, as x′ in a rotation.
    pub(super) fn derivative_reading(&mut self, head: SymbolId, item: &Node, a: Option<&Atom>) {
        let s = self.table.get(head);
        if s.origin != Origin::Inferred(Rule::Derivative) {
            return;
        }
        let display = s.display.clone();
        let vars: Vec<String> = s.vars.iter().map(|v| self.table.get(*v).display.clone()).collect();
        let source = self.evidence.sources.get(&head).copied().unwrap_or(VarSource::Default);
        let var = vars.join(",");
        let text = match source {
            VarSource::Default => format!("{} · a function of {} · default", math(&display), math(&var)),
            _ => format!("{} · a function of {} · inferred", math(&display), math(&var)),
        };
        let mut switches = Vec::new();
        // The other usual variable, never the function's own name (x′ = … in a rotation is a function of t).
        let other = ["x", "t"].into_iter().find(|v| *v != var && *v != display);
        if vars.len() == 1
            && let Some(other) = other
        {
            switches.push(declare(
                &format!("a function of {}", math(other)),
                "function",
                &format!("{display}({other})"),
            ));
        }
        if let Some(a) = a.filter(|a| a.primes > 0) {
            let primed = print(&Node::new(NodeKind::Atom(Atom { sup: None, ..a.clone() })));
            switches.push(declare(&format!("{} is a name", math(&primed)), "var", &primed));
            // J_ν′(x) typed by hand: also the weak built-in written this way (spec §8).
            if let Base::Letter(c) = a.base
                && a.sup.is_none()
            {
                let glyph = print(&Node::new(NodeKind::Atom(Atom { primes: 0, ..a.clone() })));
                let primes = "'".repeat(a.primes as usize);
                for b in registry::matching(c, a.sub.is_some(), true) {
                    switches.push(Fix {
                        title: format!("the derivative of {}", b.name),
                        edits: vec![self.token(item.src, format!("\\htmlData{{sym={}}}{{{glyph}}}{primes}", b.id))],
                        ..Fix::default()
                    });
                }
            }
        }
        self.reading(Rule::Derivative, item.src, text, switches);
    }

    /// Primes or dots on a declared variable (var x beside x′): an error, with the switches to a name or a function.
    pub(super) fn prime_on_variable(&mut self, item: &Node, a: &Atom, base: SymbolId, src: Src) -> Expr {
        self.table.used(base);
        let s = self.table.get(base);
        let display = s.display.clone();
        let mut fixes = Vec::new();
        if a.primes > 0 {
            let primed = print(&Node::new(NodeKind::Atom(Atom { sup: None, ..a.clone() })));
            fixes.push(declare(&format!("{} is a name", math(&primed)), "var", &primed));
        }
        // A declaration of this name alone becomes a function of t.
        let alone = self
            .decl_at
            .iter()
            .find(|(id, _)| *id == base)
            .map(|(_, at)| *at)
            .filter(|at| self.decl_at.iter().filter(|(_, other)| other.row == at.row).count() == 1);
        if let Some(at) = alone {
            let mut fix = declare(
                &format!("make {} a function of {}", math(&display), math("t")),
                "function",
                &format!("{display}(t)"),
            );
            fix.remove_rows.push(at.row);
            fixes.push(fix);
        }
        let what = match s.kind {
            SymKind::Param => "is declared as a parameter",
            SymKind::Index(_) => "is an index",
            SymKind::Independent => "is a derivative's variable here",
            _ => "is declared as a variable",
        };
        let message = format!(
            "{} {what}; primes and dots mean derivatives of functions.",
            math(&display)
        );
        self.diag(Rule::PrimeOnVariable, item.src, message, fixes);
        Expr::new(ExprKind::Invalid, src)
    }

    /// ẋ and ẍ: the derivative in time of a function; on a declared variable, the error above.
    pub(super) fn dotted(&mut self, x: &Node, order: u32, src: Src) -> Expr {
        let Some((a, (k, _))) = atom(x).and_then(|a| Some((a, name(a)?))) else {
            return self.bracket_derivative(x, order, true, src);
        };
        let Some(id) = self.table.lookup(&k) else {
            return self.bracket_derivative(x, order, true, src);
        };
        self.table.used(id);
        if !matches!(
            self.table.get(id).kind,
            SymKind::Function { .. } | SymKind::Field { .. }
        ) {
            let dot = Atom { primes: 0, ..a.clone() };
            return self.prime_on_variable(x, &dot, id, src);
        }
        let node = Node::at(x.kind.clone(), src);
        self.derivative_reading(id, &node, None);
        let order = Box::new(Expr::new(ExprKind::Number(order.to_string()), src));
        Expr::new(
            ExprKind::Derivative {
                head: id,
                slots: Vec::new(),
                order,
                args: Vec::new(),
            },
            src,
        )
    }

    /// Primes or dots on brackets, (f + g)′: the derivative of what is inside, in x (t for dots), on a chip.
    pub(super) fn bracket_derivative(&mut self, body: &Node, order: u32, dotted: bool, src: Src) -> Expr {
        let var = if dotted { "t" } else { "x" };
        let id = self.var_symbol(var, var, SymKind::Independent, Rule::Derivative);
        let e = self.bind(body);
        self.reading(
            Rule::Derivative,
            src,
            format!("(…)′ · a derivative in {} · default", math(var)),
            Vec::new(),
        );
        Expr::new(
            ExprKind::Diff {
                body: Box::new(e),
                wrt: vec![(id, order)],
            },
            src,
        )
    }

    /// After a math row binds: in a differential form, every term on either side has a differential, or is 0.
    pub(crate) fn check_form(&mut self, e: &Expr) {
        let ExprKind::Infix(lhs, rest) = &e.kind else { return };
        if !rest.iter().all(|(op, _)| *op == Op::Eq) {
            return;
        }
        let mut terms: Vec<&Expr> = Vec::new();
        for side in core::iter::once(&**lhs).chain(rest.iter().map(|(_, x)| x)) {
            match &side.kind {
                ExprKind::Infix(first, more) if more.iter().all(|(op, _)| matches!(op, Op::Add | Op::Sub)) => {
                    terms.push(first);
                    terms.extend(more.iter().map(|(_, x)| x));
                }
                _ => terms.push(side),
            }
        }
        let has = |t: &Expr| {
            let t = match &t.kind {
                ExprKind::Prefix(PreOp::Neg | PreOp::Plus, x) => x,
                _ => t,
            };
            match &t.kind {
                ExprKind::Differential(_) => true,
                ExprKind::Product(fs) => fs.iter().any(|f| matches!(f.kind, ExprKind::Differential(_))),
                _ => false,
            }
        };
        if !terms.iter().any(|t| has(t)) {
            return;
        }
        let zero = |t: &Expr| matches!(&t.kind, ExprKind::Number(n) if n.chars().all(|c| c == '0' || c == '.'));
        for t in terms.into_iter().filter(|t| !has(t) && !zero(t)) {
            let fixes = if self.evidence.form {
                vec![declare("d is a coefficient", "param", "d")]
            } else {
                Vec::new()
            };
            let message = "In a differential form every term ends with a differential d⟨x⟩.";
            self.diag(Rule::DifferentialFormShape, t.src, message.into(), fixes);
        }
    }
}
