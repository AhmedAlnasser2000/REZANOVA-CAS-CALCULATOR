// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Function heads: operator names, meanings in tokens, Γ and ζ before brackets, ₚF_q and declared functions;
//! applying them to their arguments and script slots; and the switches of a letter before brackets.

use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::{format, vec};

use super::Binder;
use super::angles::is_trig;
use super::expr::{Expr, ExprKind};
use super::meanings::{self};
use super::names::{atom_parts, key};
use super::registry::{self, Builtin, Slot, Strength, Written};
use super::rules::{Edit, Fix, Rule, declare};
use super::symbols::{Origin, SymKind, Symbol, SymbolId};
use super::walk::{atom, comma_items, is_paren, letter_of};
use crate::lex::{Lexer, Tok};
use crate::print::print;
use crate::text::math;
use crate::tree::{Atom, Base, Node, NodeKind, PreOp, Src, Style};

/// A function about to be applied.
pub(super) enum Head {
    Builtin(&'static Builtin, SymbolId),
    Declared(SymbolId, usize),
}

impl Binder {
    /// A function written here: an operator name, a function meaning in a token, Γ or ζ before brackets, ₚF_q, or
    /// a declared function. `Err` carries a diagnosed node.
    pub(super) fn function_head(&mut self, item: &Node, a: &Atom, next: Option<&Node>) -> Option<Result<Head, Expr>> {
        if a.style == Style::Operator {
            let word = match &a.base {
                Base::Word(w) => w.clone(),
                Base::Letter(c) => String::from(*c),
                _ => {
                    let message = format!("{} is not a known function.", math(self.source(item.src)));
                    self.diag(Rule::UnknownFunction, item.src, message, Vec::new());
                    return Some(Err(Expr::new(ExprKind::Invalid, item.src)));
                }
            };
            return Some(match registry::by_word(&word) {
                Some(b) => Ok(Head::Builtin(b, self.builtin(b))),
                None => {
                    self.diag(
                        Rule::UnknownFunction,
                        item.src,
                        format!("{word} is not a known function."),
                        Vec::new(),
                    );
                    Err(Expr::new(ExprKind::Invalid, item.src))
                }
            });
        }
        if let Some(id) = &a.meaning {
            return match (registry::by_id(id), meanings::by_id(id)) {
                (Some(b), _) => Some(Ok(Head::Builtin(b, self.builtin(b)))),
                (None, Some(_)) => None,
                (None, None) => {
                    self.diag(
                        Rule::UnknownMeaning,
                        item.src,
                        format!("{id} is not a known meaning."),
                        Vec::new(),
                    );
                    Some(Err(Expr::new(ExprKind::Invalid, item.src)))
                }
            };
        }
        if let Base::Greek(g) = &a.base
            && a.style == Style::Italic
            && is_paren(next)
            && let Some(b) = registry::BUILTINS
                .iter()
                .find(|b| matches!(b.written, Written::Greek(x) if x == g))
            && self.explicit(&format!("\\{g}")).is_none()
        {
            return Some(Ok(Head::Builtin(b, self.builtin(b))));
        }
        if a.base == Base::Letter('F') && a.pre_sub.is_some() {
            let b = registry::by_id("hypergeometric")?;
            return Some(Ok(Head::Builtin(b, self.builtin(b))));
        }
        // A declared or inferred function, its primes aside (they are its derivative), unless the primed name is
        // itself declared (var x′).
        if a.primes > 0 && atom_parts(a).is_some_and(|p| self.explicit(&key(&p)).is_some()) {
            return None;
        }
        let parts = atom_parts(&Atom { primes: 0, ..a.clone() })?;
        let id = self.table.lookup(&key(&parts))?;
        match self.table.get(id).kind {
            SymKind::Function { arity } | SymKind::Field { arity } => Some(Ok(Head::Declared(id, arity))),
            SymKind::Let { arity } if arity > 0 => Some(Ok(Head::Declared(id, arity))),
            _ => None,
        }
    }

    /// The symbol of a built-in.
    pub(super) fn builtin(&mut self, b: &'static Builtin) -> SymbolId {
        let k = format!("#fn:{}", b.id);
        if let Some(id) = self.table.global(&k) {
            return id;
        }
        let display = match b.written {
            Written::Word(w) => print(&Node::new(NodeKind::Atom(Atom::new(
                Base::Word(w.into()),
                Style::Operator,
            )))),
            Written::Greek(g) => format!("\\{g}"),
            Written::Letter(c) => String::from(c),
            Written::TokenOnly => String::from(b.name),
        };
        let origin = if b.strength == Strength::Strong {
            Origin::Builtin
        } else {
            Origin::Meaning { row: self.row }
        };
        self.table.add_global(Symbol {
            key: k,
            display,
            kind: SymKind::Builtin(b.id),
            origin,
            target: false,
            guards: Vec::new(),
            vars: Vec::new(),
        })
    }

    /// Applies a function to its arguments: a bracket group; for a one-argument built-in written without brackets,
    /// what follows up to the next function (sin 2x is sin(2x); sin x y reads two ways); nothing for a derivative
    /// written without its argument (y′) or a differentiated function beside its derivative (y in y″ + y = 0).
    /// Scripts: the registry's slots; primes and f^{(k)} are derivatives; sin² x is (sin x)²; sin⁻¹ is arcsin, on a
    /// chip; a power on a declared function asks.
    pub(super) fn apply(&mut self, items: &[Node], i: usize, head: Head, out: &mut Vec<Expr>) -> usize {
        let item = &items[i];
        let Some(a) = atom(item) else { return i + 1 };
        let (mut sym, arity, builtin) = match head {
            Head::Builtin(b, id) => (id, usize::from(b.arity), Some(b)),
            Head::Declared(id, arity) => {
                self.occurs(id, item, a);
                (id, arity, None)
            }
        };
        let spec = builtin.map(|b| b.slots);
        let mut slots = Vec::new();
        let mut order: Option<Expr> =
            (a.primes > 0).then(|| Expr::new(ExprKind::Number(a.primes.to_string()), item.src));
        let mut power: Option<&Node> = None;
        let mut inverse: Option<&'static Builtin> = None;
        let scripts = [
            (&a.pre_sub, spec.and_then(|s| s.pre_sub), false),
            (&a.sub, spec.and_then(|s| s.sub), false),
            (&a.sup, spec.and_then(|s| s.sup), true),
        ];
        for (node, role, is_sup) in scripts {
            let Some(n) = node else { continue };
            // A declared function's subscript is part of its name.
            if builtin.is_none() && !is_sup {
                continue;
            }
            let inner = paren_body(n);
            if is_sup && matches!(n.kind, NodeKind::LoneOp(_)) {
                let message = format!("A lone {} on a function means nothing.", math(self.source(n.src)));
                self.diag(Rule::LoneScript, n.src, message, Vec::new());
                continue;
            }
            match (role, is_sup) {
                (Some(r), _) => {
                    if r == Slot::Parameter && inner.is_some() {
                        let text = format!("{} · a parameter, not a derivative", math(self.source(n.src)));
                        self.reading(Rule::ParameterSlot, n.src, text, Vec::new());
                    }
                    let e = self.bind(inner.unwrap_or(n));
                    slots.push((r, e));
                }
                (None, true) if inner.is_some() => order = inner.map(|k| self.bind(k)),
                (None, true) if is_minus_one(n) && builtin.and_then(|b| registry::inverse(b.id)).is_some() => {
                    inverse = builtin.and_then(|b| registry::inverse(b.id));
                }
                (None, true) => power = Some(n),
                (None, false) => {
                    let message = format!("{} has no subscript here.", math(&self.table.get(sym).display));
                    self.diag(Rule::NoSuchSlot, n.src, message, Vec::new());
                }
            }
        }
        if let Some(b) = builtin
            && b.id == "log"
            && slots.iter().all(|(r, _)| *r != Slot::Base)
        {
            let switch = Fix {
                title: format!("{}, log base 10", math("\\log_{10}")),
                edits: vec![self.token(item.src, "\\log_{10}".into())],
                ..Fix::default()
            };
            self.reading(
                Rule::DefaultMeaning,
                item.src,
                format!("{} · natural logarithm · default", math("\\log")),
                vec![switch],
            );
        }
        self.table.used(sym);
        // sin(x)² is (sin x)²: a power on the argument's brackets applies to the function's value.
        let (next, outer) = match items.get(i + 1).map(|n| &n.kind) {
            Some(NodeKind::Scripts(sc)) if sc.sub.is_none() && sc.primes == 0 && is_paren(Some(&sc.base)) => {
                (Some(&*sc.base), sc.sup.as_deref())
            }
            _ => (items.get(i + 1), None),
        };
        let differentiated = builtin.is_none() && self.evidence.differentiated.contains(&sym);
        let (args, used, end) = if is_paren(next) {
            let g = next.map_or(item.src, |n| n.src);
            let body = match next.map(|n| &n.kind) {
                Some(NodeKind::Group(g)) => Some(&*g.body),
                _ => None,
            };
            let items = body.map(comma_items).unwrap_or_default();
            let args: Vec<Expr> = items.iter().map(|x| self.bind(x)).collect();
            if builtin.is_some_and(|b| is_trig(b.id))
                && let (Some(body), 1) = (body, items.len())
            {
                self.trig_argument(core::slice::from_ref(body));
            }
            (args, 2, g.end)
        } else if arity == 0 || (builtin.is_none() && (order.is_some() || differentiated)) {
            (Vec::new(), 1, item.src.end)
        } else if builtin.is_some() && arity == 1 {
            let k = items[i + 1..].iter().take_while(|n| !self.is_head(n)).count();
            if k == 0 {
                if let Some(inv) = inverse {
                    self.inverse_reading(item, a, inv, item.src.end);
                }
                self.diag(
                    Rule::MissingArgument,
                    item.src,
                    "This function has no argument.".into(),
                    Vec::new(),
                );
                // The power is still read, so what it holds is checked.
                if let Some(p) = power {
                    let _ = self.bind(p);
                }
                out.push(Expr::new(ExprKind::Invalid, item.src));
                return i + 1;
            }
            let following = &items[i + 1..=i + k];
            let letters = following
                .iter()
                .filter(|n| atom(n).and_then(atom_parts).is_some())
                .count();
            if letters >= 2 {
                // The first item with its brackets (y(t)) is the argument of the first reading.
                let (arg, took) = if is_paren(following.get(1)) {
                    let mut first = Vec::new();
                    let took = self.bind_item(following, 0, &mut first);
                    let src = following[0].src.cover(following[took - 1].src);
                    let arg = match first.len() {
                        1 => first.remove(0),
                        _ => Expr::new(ExprKind::Product(first), src),
                    };
                    (arg, took)
                } else {
                    (self.bind(&following[0]), 1)
                };
                let end = following[took - 1].src.end;
                self.two_readings(item, following, end);
                (vec![arg], 1 + took, end)
            } else {
                let span = following[0].src.cover(following[k - 1].src);
                let arg = self.bind_items(following, span);
                if builtin.is_some_and(|b| is_trig(b.id)) {
                    self.trig_argument(following);
                }
                (vec![arg], 1 + k, span.end)
            }
        } else {
            if let Some(inv) = inverse {
                self.inverse_reading(item, a, inv, item.src.end);
            }
            let message = "This function is written without its arguments.".into();
            let fixes = if builtin.is_none() {
                self.add_arguments(sym, item.src.end)
            } else {
                Vec::new()
            };
            self.diag(Rule::MissingArgument, item.src, message, fixes);
            if let Some(p) = power {
                let _ = self.bind(p);
            }
            out.push(Expr::new(ExprKind::Invalid, item.src));
            return i + 1;
        };
        if arity > 0 && arity != usize::from(registry::ANY) && !args.is_empty() && args.len() != arity {
            let message = format!("This function takes {arity} argument(s); {} given.", args.len());
            let fixes = if builtin.is_none() {
                self.to_declaration(sym)
            } else {
                Vec::new()
            };
            self.diag(Rule::WrongArity, Src::new(item.src.start, end), message, fixes);
        }
        let src = Src::new(item.src.start, end);
        let glyph = String::from(self.source(Src::new(item.src.start, self.base_end(item, a))));
        let rest = String::from(self.source(Src::new(item.src.end, end)));
        if let Some(inv) = inverse {
            sym = self.inverse_reading(item, a, inv, end);
        }
        let mut e = match order {
            Some(o) => {
                self.derivative_reading(sym, item, Some(a));
                Expr::new(
                    ExprKind::Derivative {
                        head: sym,
                        slots,
                        order: Box::new(o),
                        args,
                    },
                    src,
                )
            }
            None if args.is_empty() && arity > 0 && builtin.is_none() => Expr::new(ExprKind::Sym(sym), src),
            None => Expr::new(ExprKind::Apply { head: sym, args, slots }, src),
        };
        if let Some(p) = power {
            if builtin.is_none() {
                self.function_power(item, src, &glyph, &rest, p);
            }
            e = Expr::new(ExprKind::Power(Box::new(e), Box::new(self.bind(p))), src);
        }
        if let Some(p) = outer {
            let whole = Src::new(item.src.start, items[i + 1].src.end);
            e = Expr::new(ExprKind::Power(Box::new(e), Box::new(self.bind(p))), whole);
        }
        out.push(e);
        i + used
    }

    /// sin⁻¹ read as arcsin, on a chip with the switch to 1/sin (the application up to `end` as a reciprocal);
    /// shown wherever sin⁻¹ is written, its argument there or not. Returns the inverse's symbol.
    fn inverse_reading(&mut self, item: &Node, a: &Atom, inv: &'static Builtin, end: usize) -> SymbolId {
        let src = Src::new(item.src.start, end);
        let glyph = String::from(self.source(Src::new(item.src.start, self.base_end(item, a))));
        let rest = String::from(self.source(Src::new(item.src.end, end)));
        let switch = Fix {
            title: format!("{}, a reciprocal", math(&format!("1/{glyph}"))),
            edits: vec![self.token(src, format!("\\frac{{1}}{{{glyph}{rest}}}"))],
            ..Fix::default()
        };
        let text = format!("{} · {} · default", math(&format!("{glyph}^{{-1}}")), inv.name);
        self.reading(Rule::InverseFunction, item.src, text, vec![switch]);
        let sym = self.builtin(inv);
        self.table.used(sym);
        sym
    }

    /// sin x y: sin(x)·y or sin(xy)? An error with both fixes (checker group 2).
    fn two_readings(&mut self, item: &Node, following: &[Node], first_end: usize) {
        let first = &following[0];
        let last = &following[following.len() - 1];
        let insert = |b: &Binder, at: usize, text: &str| Edit {
            at: b.loc(Src::new(at, at)),
            text: text.into(),
        };
        let head = String::from(self.source(item.src));
        let fixes = vec![
            Fix {
                title: format!(
                    "{}·…",
                    math(&format!(
                        "{head}({})",
                        self.source(Src::new(first.src.start, first_end))
                    ))
                ),
                edits: vec![insert(self, first.src.start, "("), insert(self, first_end, ")")],
                ..Fix::default()
            },
            Fix {
                title: math(&format!("{head}({})", self.source(first.src.cover(last.src)))),
                edits: vec![insert(self, first.src.start, "("), insert(self, last.src.end, ")")],
                ..Fix::default()
            },
        ];
        let message = "A function without brackets before several letters reads two ways.".into();
        self.diag(Rule::TwoReadings, item.src.cover(last.src), message, fixes);
    }

    /// f²(x) on a declared function: (f(x))² or f(f(x))? An error with both fixes (spec §8).
    fn function_power(&mut self, item: &Node, src: Src, glyph: &str, rest: &str, p: &Node) {
        let sup = String::from(self.source(p.src));
        let mut fixes = vec![Fix {
            title: format!("{}, a power", math(&format!("({glyph}{rest})^{{{sup}}}"))),
            edits: vec![self.token(src, format!("\\left({glyph}{rest}\\right)^{{{sup}}}"))],
            ..Fix::default()
        }];
        if sup == "2" && !rest.is_empty() {
            fixes.push(Fix {
                title: format!("{}, a composition", math(&format!("{glyph}({glyph}{rest})"))),
                edits: vec![self.token(src, format!("{glyph}\\left({glyph}{rest}\\right)"))],
                ..Fix::default()
            });
        }
        let message = format!("A power on the function {} reads two ways.", math(glyph));
        self.diag(Rule::FunctionPower, item.src, message, fixes);
    }

    /// Whether an item is a function written by itself (it ends a function's bracket-free argument).
    pub(super) fn is_head(&self, node: &Node) -> bool {
        atom(node).is_some_and(|a| {
            a.style == Style::Operator || a.meaning.as_deref().is_some_and(|m| registry::by_id(m).is_some())
        })
    }

    /// An undeclared letter before brackets: a product (spec §6), with the switch to a function, or to a weak
    /// built-in written with that letter.
    pub(super) fn before_brackets(&mut self, item: &Node, a: &Atom, next: Option<&Node>) {
        let glyph = String::from(self.source(item.src));
        let group_src = next.map_or(item.src, |n| n.src);
        let shown = print(&Node::new(NodeKind::Atom(Atom { sup: None, ..a.clone() })));
        // Only built-ins whose slots and arity match what is written (K(k) is elliptic, K_ν(x) is Bessel).
        let weak: Vec<&'static Builtin> = match letter_of(a) {
            Some(c) => registry::matching(c, a.sub.is_some(), true).collect(),
            None => Vec::new(),
        };
        let params = self.params(&shown, next);
        let mut switches: Vec<Fix> = weak
            .iter()
            .map(|b| Fix {
                title: format!("read as {}", b.name),
                edits: vec![self.token(item.src, format!("\\htmlData{{sym={}}}{{{glyph}}}", b.id))],
                ..Fix::default()
            })
            .collect();
        switches.push(declare(
            &format!("read {} as a function", math(&shown)),
            "function",
            &format!("{shown}({})", params.join(",")),
        ));
        let (rule, text) = if weak.is_empty() {
            (
                Rule::LetterBeforeBrackets,
                format!("{} (product)", math(&format!("{shown}·(…)"))),
            )
        } else {
            (
                Rule::WeakBuiltin,
                format!("{} (product; not {})", math(&format!("{shown}·(…)")), weak[0].name),
            )
        };
        self.reading(rule, item.src.cover(group_src), text, switches);
    }

    /// The parameters of the switch "read f as a function": the names in the brackets when each is one plain
    /// letter (x(t) gives x(t)), otherwise x, or x₁, x₂, … (t when the function itself is x).
    pub(super) fn params(&self, head: &str, next: Option<&Node>) -> Vec<String> {
        let items = match next.map(|n| &n.kind) {
            Some(NodeKind::Group(g)) => comma_items(&g.body),
            _ => Vec::new(),
        };
        let names: Vec<String> = items
            .iter()
            .filter(|n| atom(n).is_some_and(|a| a.is_bare() && matches!(a.base, Base::Letter(_) | Base::Greek(_))))
            .map(|n| print(n))
            .collect();
        let distinct = names
            .iter()
            .enumerate()
            .all(|(i, n)| n != head && !names[..i].contains(n));
        if !names.is_empty() && names.len() == items.len() && distinct {
            return names;
        }
        match items.len() {
            0 | 1 if head == "x" => vec![String::from("t")],
            0 | 1 => vec![String::from("x")],
            n => (1..=n).map(|k| format!("x_{{{k}}}")).collect(),
        }
    }
}

/// The contents of a script written in round brackets: f^{(k)}, L_n^{(α)}.
fn paren_body(n: &Node) -> Option<&Node> {
    match &n.kind {
        NodeKind::Group(g) if is_paren(Some(n)) => Some(&g.body),
        _ => None,
    }
}

/// Whether a script is −1 (sin⁻¹).
fn is_minus_one(n: &Node) -> bool {
    matches!(&n.kind, NodeKind::Prefix(PreOp::Neg, x) if matches!(&x.kind, NodeKind::Number(v) if v == "1"))
}

impl Binder {
    /// 2^3^2 in pasted LaTeX (the reader's double-script error): 2^{3^2} or (2^3)^2. `at` is the second ^.
    pub(crate) fn double_script_fixes(&self, at: Src) -> Vec<Fix> {
        let text = self.text.clone();
        // The first ^ at the same depth, and the start of its base.
        let mut lx = Lexer::new(&text, 0, at.start);
        let (mut depth, mut opens, mut item, mut caret) = (0usize, Vec::new(), None, None);
        let mut marks: Vec<(usize, Option<usize>, Option<usize>)> = vec![(0, None, None)];
        loop {
            let t = lx.bump();
            match t.tok {
                Tok::End => break,
                Tok::Open => {
                    opens.push(t.start);
                    depth += 1;
                    marks.push((depth, None, None));
                }
                Tok::Close => {
                    marks.pop();
                    depth = depth.saturating_sub(1);
                    let start = opens.pop();
                    if let Some(m) = marks.last_mut() {
                        m.1 = start;
                    }
                }
                Tok::Sup => {
                    if let Some(m) = marks.last_mut() {
                        m.2 = Some(t.start);
                        (item, caret) = (m.1, m.2);
                    }
                }
                Tok::Sub => {}
                _ => {
                    if let Some(m) = marks.last_mut() {
                        m.1 = Some(t.start);
                    }
                }
            }
        }
        let _ = depth;
        let (Some(base), Some(first)) = (item, caret) else {
            return Vec::new();
        };
        let mut after = Lexer::new(&text, at.end, text.len());
        let Ok(second) = after.read_arg("^") else {
            return Vec::new();
        };
        let end = after.pos();
        let one = text.get(first + 1..at.start).unwrap_or("").trim();
        let two = text.get(second.0..second.1).unwrap_or("");
        let base_text = text.get(base..first).unwrap_or("");
        let edit = |start: usize, end: usize, t: String| Edit {
            at: self.loc(Src::new(start, end)),
            text: t,
        };
        vec![
            Fix {
                title: math(&format!("{base_text}^{{({one}^{{{two}}})}}")),
                edits: vec![edit(first, end, format!("^{{{one}^{{{two}}}}}"))],
                ..Fix::default()
            },
            Fix {
                title: math(&format!("({base_text}^{{{one}}})^{{{two}}}")),
                edits: vec![
                    edit(base, base, "\\left(".into()),
                    edit(at.start, at.start, "\\right)".into()),
                ],
                ..Fix::default()
            },
        ]
    }
}
