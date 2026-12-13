// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Constants and sets: by glyph or by meaning token, the default meanings with their switches, number sets, and
//! the token edits switches make.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

use super::expr::{Expr, ExprKind};
use super::meanings::{self, MeaningKind};
use super::rules::{Edit, Fix, Rule};
use super::symbols::{Origin, SymKind, Symbol, SymbolId};
use super::walk::bare_arguments;
use super::{Binder, RowInput};
use crate::text::math;
use crate::tree::{Atom, Base, Node, NodeKind, Op, Src, Style};

impl Binder {
    /// An edit replacing one token. Where the token is a brace-less argument (`\\sqrt\\pi`, `x^e`), the replacement
    /// goes in braces, so the row still reads.
    pub(super) fn token(&self, src: Src, text: String) -> Edit {
        let bare = self.bare_args.binary_search(&(src.start, src.end)).is_ok();
        let text = if bare { format!("{{{text}}}") } else { text };
        Edit {
            at: self.loc(src),
            text,
        }
    }

    /// Records the brace-less arguments of a node about to be bound, for [`Binder::token`].
    pub(crate) fn arguments(&mut self, node: &Node) {
        self.bare_args = bare_arguments(node, &self.text);
    }

    /// The symbol with this key, unless it is an undeclared name (whose readings every occurrence shows, whatever
    /// the order of the rows).
    pub(super) fn explicit(&self, key: &str) -> Option<SymbolId> {
        self.table
            .lookup(key)
            .filter(|id| self.table.get(*id).origin != Origin::Undeclared)
    }

    /// A constant or set symbol, shared by every occurrence.
    pub(super) fn constant(&mut self, id: &'static str, origin: Origin) -> SymbolId {
        let k = format!("#{id}");
        if let Some(s) = self.table.global(&k) {
            return s;
        }
        let display = meanings::by_id(id).map_or(String::new(), |m| String::from(m.symbol));
        self.table.add_global(Symbol {
            key: k,
            display,
            kind: SymKind::Constant(id),
            origin,
            target: false,
            guards: Vec::new(),
            vars: Vec::new(),
        })
    }

    /// A constant's node, its default reading if any, and its power.
    pub(super) fn constant_expr(&mut self, item: &Node, a: &Atom, id: &'static str, origin: Origin) -> Expr {
        if let Origin::Default(_) = origin {
            let m = meanings::by_id(id);
            let glyph = Src::new(item.src.start, self.base_end(item, a));
            let text = format!(
                "{} · {} · default",
                math(&self.symbol_text(a)),
                m.map_or("", |m| m.name)
            );
            let switches = self.meaning_switches(glyph, id, true);
            self.reading(Rule::DefaultMeaning, glyph, text, switches);
        }
        let sym = self.constant(id, origin);
        self.table.used(sym);
        self.occurs(sym, item, a);
        self.power(Expr::new(ExprKind::Sym(sym), item.src), a)
    }

    /// Where an atom's glyph ends, before its superscript.
    pub(super) fn base_end(&self, item: &Node, a: &Atom) -> usize {
        let Some(sup) = &a.sup else { return item.src.end };
        let before = self.text.get(item.src.start..sup.src.start).unwrap_or("");
        before.rfind('^').map_or(item.src.end, |k| item.src.start + k)
    }

    pub(super) fn symbol_text(&self, a: &Atom) -> String {
        match &a.base {
            Base::Letter(c) => String::from(*c),
            Base::Greek(g) | Base::Symbol(g) | Base::Word(g) => format!("\\{g}"),
        }
    }

    /// The meaning menu's alternatives for a symbol whose meaning is `current`: each as a switch storing it in this
    /// occurrence, and for a default (`problem`) also the switch declaring a constant in the whole problem (a
    /// `constant` row, W0A-8). A declared constant offers no plain name: a plain-name token still finds the row.
    pub(super) fn meaning_switches(&mut self, glyph: Src, current: &str, problem: bool) -> Vec<Fix> {
        let text = String::from(self.source(glyph));
        let mut out = Vec::new();
        let offered = meanings::alternatives(&text, current)
            .into_iter()
            .filter(|m| problem || m.kind != MeaningKind::Name);
        for m in offered {
            out.push(Fix {
                title: format!("{} (this occurrence)", m.name),
                edits: vec![self.token(glyph, super::constants::meaning_token(m.id, &text))],
                ..Fix::default()
            });
            if problem && meanings::accepts_constant(m) {
                out.push(Fix {
                    title: format!("{} (every {} in the problem)", m.name, math(&text)),
                    add_rows: vec![RowInput::Decl {
                        keyword: "constant".into(),
                        main: text.clone(),
                        where_field: None,
                        meaning: Some(m.id.into()),
                    }],
                    ..Fix::default()
                });
            }
        }
        out
    }

    /// Atoms with a fixed reading: constants and sets by glyph or token, and symbols part 4b-2 reads.
    pub(super) fn special(&mut self, item: &Node, a: &Atom) -> Option<Expr> {
        // Primes on a constant, a set or another symbol mean nothing (never dropped silently).
        let fixed = match &a.meaning {
            Some(id) => meanings::by_id(id).is_some_and(|m| m.kind != MeaningKind::Name),
            None => matches!(a.base, Base::Symbol(_)) || a.style == Style::Blackboard,
        };
        if a.primes > 0 && fixed {
            let message = format!("Primes cannot go on {}.", math(self.source(item.src)));
            self.diag(Rule::NotAName, item.src, message, Vec::new());
            return Some(Expr::new(ExprKind::Invalid, item.src));
        }
        if let Some(id) = &a.meaning {
            let m = meanings::by_id(id)?;
            if m.kind == MeaningKind::Name {
                let plain = Atom {
                    meaning: None,
                    ..a.clone()
                };
                let n = self.occurrences.len();
                let e = self.name(item, &plain, true, None).0;
                // The token chose this meaning.
                for o in self.occurrences[n..]
                    .iter_mut()
                    .filter(|o| o.at.start == item.src.start)
                {
                    o.token = true;
                }
                return Some(e);
            }
            let origin = Origin::Meaning { row: self.row };
            return Some(self.constant_expr(item, a, m.id, origin));
        }
        let explicit = Origin::Meaning { row: self.row };
        let default = Origin::Default(Rule::DefaultMeaning);
        let bare = a.sub.is_none() && a.primes == 0 && a.pre_sub.is_none();
        match (&a.base, a.style) {
            (Base::Letter('e'), Style::Upright) if bare => Some(self.constant_expr(item, a, "euler-e", explicit)),
            (Base::Letter('i'), Style::Upright) if bare => Some(self.constant_expr(item, a, "imaginary-i", explicit)),
            (Base::Letter('d'), Style::Upright) => {
                let message = format!(
                    "An upright {} is a differential: write its variable after it, as in {}.",
                    math("\\mathrm{d}"),
                    math("\\mathrm{d}x")
                );
                self.diag(Rule::NotAName, item.src, message, Vec::new());
                Some(Expr::new(ExprKind::Invalid, item.src))
            }
            (Base::Symbol(s), _) => Some(match s.as_str() {
                "infty" => self.constant_expr(item, a, "infinity", Origin::Builtin),
                "hbar" => self.constant_expr(item, a, "reduced-planck", default),
                "emptyset" | "varnothing" => self.constant_expr(item, a, "empty-set", Origin::Builtin),
                "ell" => {
                    let plain = Atom {
                        base: Base::Letter('ℓ'),
                        ..a.clone()
                    };
                    self.name(item, &plain, true, None).0
                }
                _ => {
                    let message = format!("{} needs something to act on after it.", math(self.source(item.src)));
                    self.diag(Rule::NotAName, item.src, message, Vec::new());
                    Expr::new(ExprKind::Invalid, item.src)
                }
            }),
            (Base::Greek(g), Style::Italic) if g == "pi" && bare && self.explicit("\\pi").is_none() => {
                Some(self.constant_expr(item, a, "pi", default))
            }
            (Base::Letter(c), Style::Blackboard) => Some(self.number_set(item, a, *c)),
            _ => None,
        }
    }

    pub(super) fn number_set(&mut self, item: &Node, a: &Atom, c: char) -> Expr {
        let builtin = Origin::Builtin;
        let id = match (c, a.sub.as_deref().map(|s| &s.kind)) {
            ('R', None) => "reals",
            ('C', None) => "complexes",
            ('Q', None) => "rationals",
            ('Z', None) => "integers",
            ('N', Some(NodeKind::Number(n))) if n == "0" => "naturals-0",
            ('N', Some(NodeKind::Number(n))) if n == "1" => "naturals-1",
            ('N', Some(NodeKind::Bound(Op::Ge, b))) if matches!(&b.kind, NodeKind::Number(n) if n == "1") => {
                "naturals-1"
            }
            ('N', None) => {
                let fixes = ["\\mathbb{N}_{0}", "\\mathbb{N}_{\\ge 1}"]
                    .iter()
                    .map(|t| Fix {
                        title: format!("write {}", math(t)),
                        edits: vec![self.token(item.src, String::from(*t))],
                        ..Fix::default()
                    })
                    .collect();
                self.diag(
                    Rule::BareNaturals,
                    item.src,
                    "A bare ℕ is ambiguous: ℕ₀ (from 0) or ℕ≥1 (from 1).".into(),
                    fixes,
                );
                return Expr::new(ExprKind::Invalid, item.src);
            }
            (_, Some(NodeKind::Bound(op, bound))) => {
                let set = Atom { sub: None, ..a.clone() };
                let set_node = Node::at(NodeKind::Atom(set.clone()), item.src);
                let base = Box::new(self.number_set(&set_node, &set, c));
                return Expr::new(
                    ExprKind::Restricted(base, op.clone(), Box::new(self.bind(bound))),
                    item.src,
                );
            }
            _ => {
                let message = format!(
                    "{} is not a number set the input language knows.",
                    math(self.source(item.src))
                );
                self.diag(Rule::UnknownSet, item.src, message, Vec::new());
                return Expr::new(ExprKind::Invalid, item.src);
            }
        };
        let sym = self.constant(id, builtin);
        self.table.used(sym);
        self.power(Expr::new(ExprKind::Sym(sym), item.src), a)
    }
}
