//! Constants and sets: by glyph or by meaning token, the default meanings with their switches, number sets, and
//! the token edits switches make.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

use super::Binder;
use super::expr::{Expr, ExprKind};
use super::meanings::{self, MeaningKind};
use super::rules::{Edit, Fix, Rule};
use super::symbols::{Origin, SymKind, Symbol, SymbolId};
use super::walk::bare_arguments;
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
            let text = format!("{} · {} · default", self.symbol_text(a), m.map_or("", |m| m.name));
            let switches = self.meaning_switches(a, glyph);
            self.reading(Rule::DefaultMeaning, glyph, text, switches);
        }
        let sym = self.constant(id, origin);
        self.table.used(sym);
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

    /// The meaning menu's alternatives for a letter, each as a switch storing the meaning in this occurrence.
    pub(super) fn meaning_switches(&mut self, a: &Atom, glyph: Src) -> Vec<Fix> {
        let alternatives: &[&str] = match &a.base {
            Base::Letter(c) => meanings::alternatives(*c),
            Base::Greek(g) if g == "pi" => &["name"],
            _ => &[],
        };
        let text = String::from(self.source(glyph));
        alternatives
            .iter()
            .filter_map(|id| meanings::by_id(id))
            .map(|m| Fix {
                title: format!("{} (this occurrence)", m.name),
                edits: vec![self.token(glyph, format!("\\htmlData{{sym={}}}{{{text}}}", m.id))],
                ..Fix::default()
            })
            .collect()
    }

    /// Atoms with a fixed reading: constants and sets by glyph or token, and symbols part 4b-2 reads.
    pub(super) fn special(&mut self, item: &Node, a: &Atom) -> Option<Expr> {
        if let Some(id) = &a.meaning {
            let m = meanings::by_id(id)?;
            if m.kind == MeaningKind::Name {
                let plain = Atom {
                    meaning: None,
                    ..a.clone()
                };
                return Some(self.name(item, &plain, true, None).0);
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
            (Base::Letter('d'), Style::Upright) => Some(self.pending(item.src, "An upright d")),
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
                _ => self.pending(item.src, "∂ and ∇"),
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
                        title: format!("write {t}"),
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
                return Expr::new(ExprKind::Pending, item.src);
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
            _ => return self.pending(item.src, "This set"),
        };
        let sym = self.constant(id, builtin);
        self.table.used(sym);
        self.power(Expr::new(ExprKind::Sym(sym), item.src), a)
    }
}
