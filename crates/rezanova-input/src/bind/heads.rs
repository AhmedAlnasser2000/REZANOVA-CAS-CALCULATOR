//! Function heads: operator names, meanings in tokens, Γ and ζ before brackets, ₚF_q and declared functions;
//! applying them to their arguments and script slots; and the switches of a letter before brackets.

use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

use super::Binder;
use super::expr::{Expr, ExprKind};
use super::meanings::{self};
use super::names::{atom_parts, key};
use super::registry::{self, Builtin, Slot, Strength, Written};
use super::rules::{Fix, Rule, declare};
use super::symbols::{Origin, SymKind, Symbol, SymbolId};
use super::walk::{atom, comma_items, is_paren, letter_of};
use crate::print::print;
use crate::tree::{Atom, Base, Node, NodeKind, Src, Style};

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
                _ => return Some(Err(self.pending(item.src, "This operator name"))),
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
                    Err(Expr::new(ExprKind::Pending, item.src))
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
                    Some(Err(Expr::new(ExprKind::Pending, item.src)))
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
        // A declared function, its primes aside (they are part 4b-2's derivatives).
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
        })
    }

    /// Applies a function to its arguments: a bracket group, or for a one-argument built-in written without
    /// brackets, the single item that follows (two or more items have two readings: part 4b-2's).
    pub(super) fn apply(&mut self, items: &[Node], i: usize, head: Head, out: &mut Vec<Expr>) -> usize {
        let item = &items[i];
        let Some(a) = atom(item) else { return i + 1 };
        let (sym, arity, slots_spec) = match head {
            Head::Builtin(b, id) => (id, usize::from(b.arity), Some(b)),
            Head::Declared(id, arity) => (id, arity, None),
        };
        if a.primes > 0 {
            out.push(self.pending(item.src, "Primes on a function"));
            return i + 1;
        }
        let mut slots = Vec::new();
        let declared_scripts = slots_spec.is_none() && (a.sub.is_some() || a.sup.is_some());
        let spec = slots_spec.map(|b| b.slots);
        for (node, role) in [
            (&a.pre_sub, spec.and_then(|s| s.pre_sub)),
            (&a.sub, spec.and_then(|s| s.sub)),
            (&a.sup, spec.and_then(|s| s.sup)),
        ] {
            match (node, role) {
                (Some(n), Some(r)) => {
                    let e = self.bind(n);
                    slots.push((r, e));
                }
                (Some(_), None) if slots_spec.is_some() || declared_scripts => {
                    out.push(self.pending(item.src, "A superscript or subscript on a function (sin², f^{(k)})"));
                    return i + 1;
                }
                _ => {}
            }
        }
        if let Some(b) = slots_spec
            && b.id == "log"
            && slots.iter().all(|(r, _)| *r != Slot::Base)
        {
            let switch = Fix {
                title: "log base 10".into(),
                edits: vec![self.token(item.src, "\\log_{10}".into())],
                ..Fix::default()
            };
            self.reading(
                Rule::DefaultMeaning,
                item.src,
                "log · natural logarithm · default".into(),
                vec![switch],
            );
        }
        self.table.used(sym);
        let next = items.get(i + 1);
        let (args, used, end) = if is_paren(next) {
            let g = next.map_or(item.src, |n| n.src);
            let body = match next.map(|n| &n.kind) {
                Some(NodeKind::Group(g)) => Some(&*g.body),
                _ => None,
            };
            let args: Vec<Expr> = body
                .map(comma_items)
                .unwrap_or_default()
                .into_iter()
                .map(|x| self.bind(x))
                .collect();
            (args, 2, g.end)
        } else if arity == 0 {
            (Vec::new(), 1, item.src.end)
        } else if slots_spec.is_some() && arity == 1 {
            let k = items[i + 1..].iter().take_while(|n| !self.is_head(n)).count();
            match k {
                0 => {
                    self.diag(
                        Rule::MissingArgument,
                        item.src,
                        "This function has no argument.".into(),
                        Vec::new(),
                    );
                    out.push(Expr::new(ExprKind::Pending, item.src));
                    return i + 1;
                }
                1 => (vec![self.bind(&items[i + 1])], 2, items[i + 1].src.end),
                _ => {
                    let span = item.src.cover(items[i + k].src);
                    out.push(self.pending(
                        span,
                        "A function without brackets applied to several items (two readings)",
                    ));
                    return i + 1 + k;
                }
            }
        } else {
            self.diag(
                Rule::MissingArgument,
                item.src,
                "This function is written without its arguments.".into(),
                Vec::new(),
            );
            out.push(Expr::new(ExprKind::Pending, item.src));
            return i + 1;
        };
        if arity > 0 && arity != usize::from(registry::ANY) && args.len() != arity {
            let message = format!("This function takes {arity} argument(s); {} given.", args.len());
            self.diag(Rule::WrongArity, Src::new(item.src.start, end), message, Vec::new());
        }
        out.push(Expr::new(
            ExprKind::Apply { head: sym, args, slots },
            Src::new(item.src.start, end),
        ));
        i + used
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
        let weak: Vec<&'static Builtin> = match letter_of(a) {
            Some(c) => registry::weak_letters(c).filter(|b| b.arity > 0).collect(),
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
            &format!("read {shown} as a function"),
            "function",
            &format!("{shown}({})", params.join(",")),
        ));
        let (rule, text) = if weak.is_empty() {
            (Rule::LetterBeforeBrackets, format!("{shown}·(…) (product)"))
        } else {
            (
                Rule::WeakBuiltin,
                format!("{shown}·(…) (product; not {})", weak[0].name),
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
