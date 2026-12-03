//! Binding a math tree: names, meanings, built-ins, the visible defaults of spec §6 and §8, and local variables.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

use super::Binder;
use super::expr::{Expr, ExprKind};
use super::meanings::{self, MeaningKind};
use super::names::{Split, atom_parts, key, split};
use super::registry::{self, Builtin, Slot, Strength, Written};
use super::rules::{Edit, Fix, Rule, declare};
use super::symbols::{Origin, SymKind, Symbol, SymbolId};
use crate::print::print;
use crate::tree::{Atom, Base, BigOpKind, Delim, LoneOp, Node, NodeKind, Op, PreOp, Src, Style};

/// A function about to be applied.
enum Head {
    Builtin(&'static Builtin, SymbolId),
    Declared(SymbolId, usize),
}

/// What a subscript on an undeclared name is (spec §8).
enum SubKind {
    /// A number, a label (upright or text, or a sign: F₊), or comma-separated simple parts: part of the name.
    Plain,
    /// One italic letter: part of the name, with the chip "make x a sequence".
    Letter,
    /// Italic letters: a label, with the chip "split into m·a·x".
    Letters(Vec<String>),
    /// Anything with an operation (a_{n+1}): part 4b-2's.
    Operation,
}

fn is_paren(node: Option<&Node>) -> bool {
    matches!(node.map(|n| &n.kind), Some(NodeKind::Group(g)) if g.open == Delim::Paren && g.close == Delim::Paren)
}

fn atom(node: &Node) -> Option<&Atom> {
    if let NodeKind::Atom(a) = &node.kind {
        Some(a)
    } else {
        None
    }
}

/// Whether an atom can be one letter of a run of adjacent letters.
fn run_letter(a: &Atom) -> bool {
    matches!(a.base, Base::Letter(_) | Base::Greek(_))
        && a.style == Style::Italic
        && a.meaning.is_none()
        && a.pre_sub.is_none()
        && a.pre_sup.is_none()
        && a.primes == 0
}

/// The items of a comma chain.
fn comma_items(node: &Node) -> Vec<&Node> {
    match &node.kind {
        NodeKind::Infix(first, rest) if rest.iter().all(|(op, _)| *op == Op::Comma) => {
            let mut out = vec![&**first];
            out.extend(rest.iter().map(|(_, x)| x));
            out
        }
        _ => vec![node],
    }
}

fn letter_of(a: &Atom) -> Option<char> {
    if let Base::Letter(c) = a.base { Some(c) } else { None }
}

fn sub_kind(sub: &Node) -> SubKind {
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

impl Binder {
    /// Binds a node.
    pub(crate) fn bind(&mut self, node: &Node) -> Expr {
        let src = node.src;
        let kind = match &node.kind {
            NodeKind::Number(n) => ExprKind::Number(n.clone()),
            NodeKind::Dms(d) => ExprKind::Dms(d.clone()),
            NodeKind::Atom(_) | NodeKind::Juxt(_) => {
                let items = if let NodeKind::Juxt(items) = &node.kind {
                    items.as_slice()
                } else {
                    core::slice::from_ref(node)
                };
                return self.bind_items(items, src);
            }
            NodeKind::Inline(name) => {
                let parts: Vec<String> = name.chars().map(String::from).collect();
                let k = key(&parts);
                let id = match self.table.lookup(&k) {
                    Some(id) => id,
                    None => self.table.add_global(Symbol {
                        key: k,
                        display: format!("@{name}"),
                        kind: SymKind::Free,
                        origin: Origin::Inline { row: self.row },
                        target: false,
                        guards: Vec::new(),
                    }),
                };
                self.table.used(id);
                ExprKind::Sym(id)
            }
            NodeKind::Text(_) => return self.pending(src, "Text in a math row"),
            NodeKind::Placeholder => return self.pending(src, "An empty slot"),
            NodeKind::Unit(u) => ExprKind::Unit(u.id.clone()),
            NodeKind::LoneOp(_) | NodeKind::Bound(..) => return self.pending(src, "A script's sign or bound"),
            NodeKind::Group(g) => {
                let body = Box::new(self.bind(&g.body));
                match (g.open, g.close) {
                    (Delim::Bar, Delim::Bar) => ExprKind::Abs(body),
                    (Delim::DoubleBar, Delim::DoubleBar) => ExprKind::Norm(body),
                    (open, close) if open != close => match self.interval(g.open, g.close, &g.body) {
                        Some(k) => k,
                        None => ExprKind::Group { open, close, body },
                    },
                    (open, close) => ExprKind::Group { open, close, body },
                }
            }
            NodeKind::Frac(_, b) if self.derivative(b) => return self.pending(src, "A derivative (dy/dx, ∂u/∂x)"),
            NodeKind::Frac(a, b) => ExprKind::Frac(Box::new(self.bind(a)), Box::new(self.bind(b))),
            NodeKind::Binom(a, b) => ExprKind::Binom(Box::new(self.bind(a)), Box::new(self.bind(b))),
            NodeKind::Root { index, body } => ExprKind::Root {
                index: index.as_ref().map(|i| Box::new(self.bind(i))),
                body: Box::new(self.bind(body)),
            },
            NodeKind::Accent(crate::tree::Accent::Dot | crate::tree::Accent::Ddot, _) => {
                return self.pending(src, "A dot derivative");
            }
            NodeKind::Accent(a, x) => ExprKind::Accent(*a, Box::new(self.bind(x))),
            NodeKind::Scripts(sc) => {
                if sc.primes > 0 || sc.sub.is_some() {
                    return self.pending(src, "Primes or a subscript on brackets");
                }
                let base = Box::new(self.bind(&sc.base));
                match sc.sup.as_deref().map(|s| &s.kind) {
                    Some(NodeKind::LoneOp(op @ (LoneOp::Plus | LoneOp::Minus))) => ExprKind::OneSided(base, *op),
                    Some(_) => ExprKind::Power(base, Box::new(self.bind(sc.sup.as_deref().unwrap_or(&sc.base)))),
                    None => return *base,
                }
            }
            NodeKind::Postfix(op, x) => ExprKind::Postfix(*op, Box::new(self.bind(x))),
            NodeKind::Prefix(op, x) => ExprKind::Prefix(*op, Box::new(self.bind(x))),
            NodeKind::Quant(q) => return self.quant(q, src),
            NodeKind::BigOp(b) => return self.big_op(b, src),
            NodeKind::Infix(first, rest) => {
                let lhs = Box::new(self.bind(first));
                let rest = rest
                    .iter()
                    .map(|(op, x)| {
                        let e = if matches!(op, Op::In | Op::NotIn) {
                            self.bind_set(x)
                        } else {
                            self.bind(x)
                        };
                        (op.clone(), e)
                    })
                    .collect();
                ExprKind::Infix(lhs, rest)
            }
        };
        Expr::new(kind, src)
    }

    /// The right side of ∈ or ∉: two items in brackets are an interval.
    fn bind_set(&mut self, node: &Node) -> Expr {
        if let NodeKind::Group(g) = &node.kind
            && let Some(kind) = self.interval(g.open, g.close, &g.body)
        {
            return Expr::new(kind, node.src);
        }
        self.bind(node)
    }

    fn interval(&mut self, open: Delim, close: Delim, body: &Node) -> Option<ExprKind> {
        let ends = |d| matches!(d, Delim::Paren | Delim::Bracket);
        let items = comma_items(body);
        if !ends(open) || !ends(close) || items.len() != 2 {
            return None;
        }
        Some(ExprKind::Interval {
            open_left: open == Delim::Paren,
            open_right: close == Delim::Paren,
            lo: Box::new(self.bind(items[0])),
            hi: Box::new(self.bind(items[1])),
        })
    }

    /// The first differential among adjacent items (spec §7, §9: part 4b-2's): an upright d, ∂ or ∇, or an italic d
    /// before a letter in a row with a differential form.
    fn differential(&self, items: &[Node]) -> Option<Src> {
        for (i, item) in items.iter().enumerate() {
            let Some(a) = atom(item) else { continue };
            let d_letter = a.base == Base::Letter('d') && a.meaning.is_none() && a.sub.is_none();
            let upright_d = d_letter && a.style == Style::Upright;
            let italic_d = d_letter && a.style == Style::Italic && self.differential_form && !self.table.declared("d");
            let next_letter = items.get(i + 1).and_then(atom).is_some_and(|n| atom_parts(n).is_some());
            let partial = matches!(&a.base, Base::Symbol(s) if s == "partial" || s == "nabla");
            if upright_d || partial || italic_d && next_letter {
                return Some(item.src);
            }
        }
        None
    }

    /// Whether a fraction's denominator is d⟨x⟩ or ∂⟨x⟩: a derivative (spec §7, §9: part 4b-2's).
    fn derivative(&self, den: &Node) -> bool {
        let NodeKind::Juxt(items) = &den.kind else { return false };
        let Some(first) = items.first().and_then(atom) else {
            return false;
        };
        let d = first.base == Base::Letter('d')
            && first.is_bare()
            && (first.style == Style::Upright || first.style == Style::Italic && !self.table.declared("d"));
        let partial = matches!(&first.base, Base::Symbol(s) if s == "partial") && first.is_bare();
        (d || partial) && items.get(1).and_then(atom).is_some_and(|x| atom_parts(x).is_some())
    }

    /// Adjacent items: functions take their arguments, runs of letters split into declared names or products,
    /// and everything else is a factor.
    pub(crate) fn bind_items(&mut self, items: &[Node], src: Src) -> Expr {
        if let Some(at) = self.differential(items) {
            return self.pending(at, "Differentials (dx, ∂)");
        }
        let mut factors = Vec::new();
        let mut i = 0;
        while i < items.len() {
            i = self.bind_item(items, i, &mut factors);
        }
        if factors.len() == 1 {
            factors.remove(0)
        } else {
            Expr::new(ExprKind::Product(factors), src)
        }
    }

    fn bind_item(&mut self, items: &[Node], i: usize, out: &mut Vec<Expr>) -> usize {
        let item = &items[i];
        let Some(a) = atom(item) else {
            out.push(self.bind(item));
            return i + 1;
        };
        match self.function_head(item, a, items.get(i + 1)) {
            Some(Ok(head)) => return self.apply(items, i, head, out),
            Some(Err(e)) => {
                out.push(e);
                return i + 1;
            }
            None => {}
        }
        if let Some(e) = self.special(item, a) {
            out.push(e);
            return i + 1;
        }
        if run_letter(a) {
            let mut j = i;
            while j < items.len() && atom(&items[j]).is_some_and(run_letter) {
                j += 1;
                if atom(&items[j - 1]).is_some_and(|a| a.sub.is_some() || a.sup.is_some()) {
                    break;
                }
            }
            return self.run(items, i, j, out);
        }
        let (e, took) = self.name(item, a, false, items.get(i + 1));
        out.push(e);
        i + 1 + usize::from(took)
    }

    /// A function written here: an operator name, a function meaning in a token, Γ or ζ before brackets, ₚF_q, or
    /// a declared function. `Err` carries a diagnosed node.
    fn function_head(&mut self, item: &Node, a: &Atom, next: Option<&Node>) -> Option<Result<Head, Expr>> {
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

    /// An edit replacing one token. Where the token is a brace-less argument (`\\sqrt\\pi`, `x^e`), the replacement
    /// goes in braces, so the row still reads.
    fn token(&self, src: Src, text: String) -> Edit {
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
    fn explicit(&self, key: &str) -> Option<SymbolId> {
        self.table
            .lookup(key)
            .filter(|id| self.table.get(*id).origin != Origin::Undeclared)
    }

    /// The symbol of a built-in.
    fn builtin(&mut self, b: &'static Builtin) -> SymbolId {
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
    fn apply(&mut self, items: &[Node], i: usize, head: Head, out: &mut Vec<Expr>) -> usize {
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
    fn is_head(&self, node: &Node) -> bool {
        atom(node).is_some_and(|a| {
            a.style == Style::Operator || a.meaning.as_deref().is_some_and(|m| registry::by_id(m).is_some())
        })
    }

    /// A constant or set symbol, shared by every occurrence.
    fn constant(&mut self, id: &'static str, origin: Origin) -> SymbolId {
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
        })
    }

    /// A constant's node, its default reading if any, and its power.
    fn constant_expr(&mut self, item: &Node, a: &Atom, id: &'static str, origin: Origin) -> Expr {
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
    fn base_end(&self, item: &Node, a: &Atom) -> usize {
        let Some(sup) = &a.sup else { return item.src.end };
        let before = self.text.get(item.src.start..sup.src.start).unwrap_or("");
        before.rfind('^').map_or(item.src.end, |k| item.src.start + k)
    }

    fn symbol_text(&self, a: &Atom) -> String {
        match &a.base {
            Base::Letter(c) => String::from(*c),
            Base::Greek(g) | Base::Symbol(g) | Base::Word(g) => format!("\\{g}"),
        }
    }

    /// The meaning menu's alternatives for a letter, each as a switch storing the meaning in this occurrence.
    fn meaning_switches(&mut self, a: &Atom, glyph: Src) -> Vec<Fix> {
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
    fn special(&mut self, item: &Node, a: &Atom) -> Option<Expr> {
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

    fn number_set(&mut self, item: &Node, a: &Atom, c: char) -> Expr {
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

    /// A power from the atom's superscript.
    fn power(&mut self, base: Expr, a: &Atom) -> Expr {
        match &a.sup {
            Some(sup) => {
                let src = base.src;
                Expr::new(ExprKind::Power(Box::new(base), Box::new(self.bind(sup))), src)
            }
            None => base,
        }
    }

    /// A run of adjacent letters `items[i..j]`: split into declared multi-letter names (spec §5), the rest
    /// single letters read as a product (spec §6) with the chip "make … one name".
    fn run(&mut self, items: &[Node], i: usize, j: usize, out: &mut Vec<Expr>) -> usize {
        let parts: Vec<String> = items[i..j]
            .iter()
            .filter_map(atom)
            .filter_map(|a| atom_parts(a)?.pop())
            .collect();
        if parts.len() != j - i {
            return i + 1;
        }
        let names = self.multi_names.clone();
        let segments = match split(&parts, &names, &|_| true) {
            Some(Split::One(s)) => s,
            Some(Split::Ambiguous(a, b)) => {
                let src = items[i].src.cover(items[j - 1].src);
                let fixes = [&a, &b].iter().map(|segs| self.split_fix(items, i, segs)).collect();
                let message = format!("{} splits into declared names in two ways.", self.source(src));
                self.diag(Rule::AmbiguousSplit, src, message, fixes);
                a
            }
            None => return i + 1,
        };
        // Adjacent undeclared single letters: the product chip.
        let singles: Vec<usize> = segments
            .iter()
            .filter(|s| s.len == 1 && parts[s.start] != "\\pi" && self.explicit(&parts[s.start]).is_none())
            .map(|s| i + s.start)
            .collect();
        let mut k = 0;
        while k < singles.len() {
            let mut m = k;
            while m + 1 < singles.len()
                && singles[m + 1] == singles[m] + 1
                && atom(&items[singles[m]]).is_some_and(|a| a.sub.is_none() && a.sup.is_none())
            {
                m += 1;
            }
            if m > k {
                self.product_chip(&items[singles[k]..=singles[m]]);
            }
            k = m + 1;
        }
        let mut next = j;
        for (n, seg) in segments.iter().enumerate() {
            let first = &items[i + seg.start];
            let last_item = &items[i + seg.start + seg.len - 1];
            let following = if n + 1 == segments.len() { items.get(j) } else { None };
            if seg.len == 1 {
                let Some(a) = atom(first) else { continue };
                if let Some(e) = self.special(first, a) {
                    out.push(e);
                    continue;
                }
                let (e, took) = self.name(first, a, false, following);
                out.push(e);
                if took {
                    next = j + 1;
                }
                continue;
            }
            let k = key(&parts[seg.start..seg.start + seg.len]);
            let Some(id) = self.table.lookup(&k) else { continue };
            let src = first.src.cover(last_item.src);
            self.table.used(id);
            let last = atom(last_item);
            match self.table.get(id).kind {
                SymKind::Function { arity } | SymKind::Field { arity } | SymKind::Let { arity }
                    if arity > 0 && is_paren(following) =>
                {
                    let g = following.map_or(src, |f| f.src);
                    let args = match following.map(|f| &f.kind) {
                        Some(NodeKind::Group(gr)) => comma_items(&gr.body).into_iter().map(|x| self.bind(x)).collect(),
                        _ => Vec::new(),
                    };
                    out.push(Expr::new(
                        ExprKind::Apply {
                            head: id,
                            args,
                            slots: Vec::new(),
                        },
                        src.cover(g),
                    ));
                    next = j + 1;
                }
                _ => {
                    let e = Expr::new(ExprKind::Sym(id), src);
                    out.push(match last {
                        Some(a) => self.power(e, a),
                        None => e,
                    });
                }
            }
        }
        next
    }

    fn product_chip(&mut self, letters: &[Node]) {
        let last = &letters[letters.len() - 1];
        let end = atom(last).map_or(last.src.end, |a| self.base_end(last, a));
        let src = Src::new(letters[0].src.start, end);
        let bare: Vec<Node> = letters
            .iter()
            .map(|n| match &n.kind {
                NodeKind::Atom(a) => Node::new(NodeKind::Atom(Atom { sup: None, ..a.clone() })),
                _ => n.clone(),
            })
            .collect();
        let shown: Vec<String> = letters.iter().filter_map(atom).map(|a| self.symbol_text(a)).collect();
        let joined = print(&Node::new(NodeKind::Juxt(bare)));
        let text = format!("{} (product)", shown.join("·"));
        let title = match atom(&letters[0]).map(|a| &a.base) {
            Some(Base::Greek(g)) if g == "Delta" => format!("treat {joined} as one variable"),
            _ => format!("make {joined} one name"),
        };
        let switch = declare(&title, "var", &joined);
        self.reading(Rule::AdjacentLetters, src, text, vec![switch]);
    }

    /// The fix that writes one split explicitly, with `\cdot` between its segments.
    fn split_fix(&self, items: &[Node], i: usize, segs: &[super::names::Segment]) -> Fix {
        let edits = segs[1..]
            .iter()
            .map(|s| {
                let at = items[i + s.start].src.start;
                Edit {
                    at: self.loc(Src::new(at, at)),
                    text: "\\cdot ".into(),
                }
            })
            .collect();
        let shown: Vec<String> = segs
            .iter()
            .map(|s| {
                self.source(items[i + s.start].src.cover(items[i + s.start + s.len - 1].src))
                    .into()
            })
            .collect();
        Fix {
            title: format!("read as {}", shown.join("·")),
            edits,
            ..Fix::default()
        }
    }

    /// A name written by one atom: a declared, local or inline name, a sequence term or matrix entry, a default
    /// constant (e, i), or an undeclared name with its subscript defaults; before brackets, a declared function is
    /// applied and an undeclared letter is a product with its switch. Returns whether the following group was
    /// taken as arguments.
    pub(crate) fn name(&mut self, item: &Node, a: &Atom, plain: bool, next: Option<&Node>) -> (Expr, bool) {
        let Some(parts) = atom_parts(a) else {
            return (self.pending(item.src, "This symbol"), false);
        };
        let k = key(&parts);
        let display = print(&Node::new(NodeKind::Atom(Atom {
            sup: None,
            meaning: None,
            ..a.clone()
        })));
        if let Some(id) = self.explicit(&k) {
            self.table.used(id);
            let arity = match self.table.get(id).kind {
                SymKind::Function { arity } | SymKind::Field { arity } => Some(arity),
                SymKind::Let { arity } if arity > 0 => Some(arity),
                _ => None,
            };
            if self.table.get(id).kind == SymKind::Sequence
                && let Some(NodeKind::Group(g)) = next.filter(|n| is_paren(Some(n))).map(|n| &n.kind)
            {
                let index = comma_items(&g.body).into_iter().map(|x| self.bind(x)).collect();
                let src = item.src.cover(next.map_or(item.src, |n| n.src));
                return (Expr::new(ExprKind::Entry { head: id, index }, src), true);
            }
            if let Some(arity) = arity {
                if let Some(NodeKind::Group(g)) = next.filter(|n| is_paren(Some(n))).map(|n| &n.kind) {
                    let args: Vec<Expr> = comma_items(&g.body).into_iter().map(|x| self.bind(x)).collect();
                    let src = item.src.cover(next.map_or(item.src, |n| n.src));
                    if args.len() != arity {
                        let message = format!("This function takes {arity} argument(s); {} given.", args.len());
                        self.diag(Rule::WrongArity, src, message, Vec::new());
                    }
                    return (
                        Expr::new(
                            ExprKind::Apply {
                                head: id,
                                args,
                                slots: Vec::new(),
                            },
                            src,
                        ),
                        true,
                    );
                }
                self.diag(
                    Rule::MissingArgument,
                    item.src,
                    "This function is written without its arguments.".into(),
                    Vec::new(),
                );
                return (Expr::new(ExprKind::Pending, item.src), false);
            }
            return (self.power(Expr::new(ExprKind::Sym(id), item.src), a), false);
        }
        // A declared sequence or matrix with a subscript: a term or an entry.
        if let Some(sub) = &a.sub {
            let base = Atom {
                sub: None,
                sup: None,
                primes: 0,
                ..a.clone()
            };
            if let Some(bk) = atom_parts(&base).map(|p| key(&p))
                && let Some(id) = self.table.lookup(&bk)
                && matches!(self.table.get(id).kind, SymKind::Sequence | SymKind::Matrix)
            {
                self.table.used(id);
                let index = comma_items(sub).into_iter().map(|x| self.bind(x)).collect();
                return (
                    self.power(Expr::new(ExprKind::Entry { head: id, index }, item.src), a),
                    false,
                );
            }
        }
        let bare = a.sub.is_none() && a.primes == 0;
        if !plain && bare && a.style == Style::Italic {
            match a.base {
                Base::Letter('e') => {
                    return (
                        self.constant_expr(item, a, "euler-e", Origin::Default(Rule::DefaultMeaning)),
                        false,
                    );
                }
                Base::Letter('i') => {
                    return (
                        self.constant_expr(item, a, "imaginary-i", Origin::Default(Rule::DefaultMeaning)),
                        false,
                    );
                }
                _ => {}
            }
        }
        if a.primes > 0 {
            // The derivative's argument goes with it.
            let took = is_paren(next);
            let src = if took {
                item.src.cover(next.map_or(item.src, |n| n.src))
            } else {
                item.src
            };
            return (self.pending(src, "Primes (derivatives)"), took);
        }
        if a.sub.as_deref().is_some_and(|s| self.mentions_local(s)) {
            return (
                self.pending(item.src, "A local index in a subscript (a sequence term)"),
                false,
            );
        }
        let before_brackets = is_paren(next) && matches!(a.base, Base::Letter(_) | Base::Greek(_));
        if let Some(sub) = &a.sub
            && !self.subscript(item, a, sub, before_brackets)
        {
            return (Expr::new(ExprKind::Pending, item.src), false);
        }
        if before_brackets {
            self.before_brackets(item, a, next);
        } else if matches!(a.base, Base::Word(_)) && a.style == Style::Upright {
            self.reading(Rule::UprightWord, item.src, format!("{display} · one name"), Vec::new());
        }
        let id = match self.table.lookup(&k) {
            Some(id) => id,
            None => self.table.add_global(Symbol {
                key: k,
                display,
                kind: SymKind::Free,
                origin: Origin::Undeclared,
                target: false,
                guards: Vec::new(),
            }),
        };
        self.table.used(id);
        (self.power(Expr::new(ExprKind::Sym(id), item.src), a), false)
    }

    /// Whether a subscript names a local variable (Σ's index): a sequence term, read by part 4b-2.
    fn mentions_local(&self, sub: &Node) -> bool {
        let local = |n: &Node| {
            atom(n).and_then(atom_parts).is_some_and(|p| {
                self.table
                    .lookup(&key(&p))
                    .is_some_and(|id| self.table.get(id).kind == SymKind::Local)
            })
        };
        match &sub.kind {
            NodeKind::Juxt(items) => items.iter().any(local),
            _ => comma_items(sub).into_iter().any(local),
        }
    }

    /// The defaults for a subscript on an undeclared name (spec §8); `false` when the subscript is part 4b-2's.
    /// Before brackets, the product's chip stands for the name's (W₀(x)).
    fn subscript(&mut self, item: &Node, a: &Atom, sub: &Node, before_brackets: bool) -> bool {
        let base = self.symbol_text(a);
        match sub_kind(sub) {
            SubKind::Plain => true,
            SubKind::Letter if before_brackets => true,
            SubKind::Letter => {
                let index = print(sub);
                // A declared base (var x beside x_n) cannot also become a sequence.
                let bare = Atom {
                    sub: None,
                    sup: None,
                    primes: 0,
                    ..a.clone()
                };
                let declared = atom_parts(&bare).is_some_and(|p| self.explicit(&key(&p)).is_some());
                let switches = if declared {
                    Vec::new()
                } else {
                    vec![declare(
                        &format!("make {base} a sequence"),
                        "sequence",
                        &format!("{base}({index})"),
                    )]
                };
                self.reading(
                    Rule::IndexedName,
                    item.src,
                    format!("{base}_{index} · one name"),
                    switches,
                );
                true
            }
            SubKind::Letters(letters) => {
                let declared: Vec<&String> = letters.iter().filter(|l| self.table.declared(l)).collect();
                let label = Edit {
                    at: self.loc(sub.src),
                    text: format!("\\mathrm{{{}}}", letters.concat()),
                };
                let product = Edit {
                    at: self.loc(sub.src),
                    text: letters.join("\\cdot "),
                };
                let label_fix = Fix {
                    title: format!("a label: {base}_{{{}}}", letters.concat()),
                    edits: vec![label],
                    ..Fix::default()
                };
                let product_fix = Fix {
                    title: format!("split into {}", letters.join("·")),
                    edits: vec![product],
                    ..Fix::default()
                };
                if declared.is_empty() {
                    let text = format!("{base}_{} · one name", letters.concat());
                    self.reading(Rule::SubscriptLabel, item.src, text, vec![product_fix]);
                } else {
                    let message = format!(
                        "{base}_{} could be a label or a product of declared names.",
                        letters.concat()
                    );
                    self.diag(Rule::AmbiguousSubscript, sub.src, message, vec![label_fix, product_fix]);
                }
                true
            }
            SubKind::Operation => {
                self.pending(sub.src, "An operation in a subscript (a sequence)");
                false
            }
        }
    }

    /// An undeclared letter before brackets: a product (spec §6), with the switch to a function, or to a weak
    /// built-in written with that letter.
    fn before_brackets(&mut self, item: &Node, a: &Atom, next: Option<&Node>) {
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
    fn params(&self, head: &str, next: Option<&Node>) -> Vec<String> {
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

    /// ∀ or ∃: the variable is local to the condition and the statement.
    fn quant(&mut self, q: &crate::tree::Quant, src: Src) -> Expr {
        let (var, condition) = match &q.binder.kind {
            NodeKind::Atom(_) => (&*q.binder, None),
            NodeKind::Infix(first, _) if matches!(first.kind, NodeKind::Atom(_)) => (&**first, Some(&*q.binder)),
            _ => return self.pending(q.binder.src, "This quantifier's variable"),
        };
        let Some(parts) = atom(var).and_then(atom_parts) else {
            return self.pending(var.src, "This quantifier's variable");
        };
        let (local, mark) = self.table.push_local(key(&parts), print(var), self.row);
        let condition = condition.map(|c| Box::new(self.bind(c)));
        let body = Box::new(self.bind(&q.body));
        self.table.pop_locals(mark);
        Expr::new(
            ExprKind::Quant {
                kind: q.kind,
                local,
                condition,
                body,
            },
            src,
        )
    }

    /// Σ, ∏, ∫ … d⟨x⟩ and lim: the variable is local to the body; the limits are bound outside it.
    fn big_op(&mut self, b: &crate::tree::BigOp, src: Src) -> Expr {
        match b.kind {
            BigOpKind::Sum | BigOpKind::Prod => {
                let (var, lower) = match b.sub.as_deref().map(|s| (&s.kind, s)) {
                    Some((NodeKind::Atom(_), s)) => (s, None),
                    Some((NodeKind::Infix(first, rest), _)) if rest.len() == 1 && rest[0].0 == Op::Eq => {
                        (&**first, Some(&rest[0].1))
                    }
                    _ => return self.pending(src, "This sum's or product's index"),
                };
                let Some(parts) = atom(var).and_then(atom_parts) else {
                    return self.pending(var.src, "This index");
                };
                let lower = lower.map(|l| Box::new(self.bind(l)));
                let upper = b.sup.as_ref().map(|u| Box::new(self.bind(u)));
                let (local, mark) = self.table.push_local(key(&parts), print(var), self.row);
                let body = Box::new(self.bind(&b.body));
                self.table.pop_locals(mark);
                Expr::new(
                    ExprKind::BigOp {
                        kind: b.kind,
                        local: Some(local),
                        lower,
                        upper,
                        body,
                    },
                    src,
                )
            }
            BigOpKind::Int => {
                let NodeKind::Juxt(items) = &b.body.kind else {
                    return self.pending(src, "An integral without d⟨variable⟩");
                };
                let n = items.len();
                let dx = n >= 3
                    && atom(&items[n - 2])
                        .is_some_and(|a| a.base == Base::Letter('d') && a.sub.is_none() && a.sup.is_none())
                    && atom(&items[n - 1])
                        .is_some_and(|a| a.sub.is_none() && a.sup.is_none() && atom_parts(a).is_some());
                if !dx {
                    return self.pending(src, "An integral without d⟨variable⟩");
                }
                let var = &items[n - 1];
                let Some(parts) = atom(var).and_then(atom_parts) else {
                    return self.pending(var.src, "This variable");
                };
                let lower = b.sub.as_ref().map(|l| Box::new(self.bind(l)));
                let upper = b.sup.as_ref().map(|u| Box::new(self.bind(u)));
                let (local, mark) = self.table.push_local(key(&parts), print(var), self.row);
                let integrand = &items[..n - 2];
                let isrc = integrand[0].src.cover(integrand[integrand.len() - 1].src);
                let body = Box::new(self.bind_items(integrand, isrc));
                self.table.pop_locals(mark);
                Expr::new(
                    ExprKind::BigOp {
                        kind: b.kind,
                        local: Some(local),
                        lower,
                        upper,
                        body,
                    },
                    src,
                )
            }
            BigOpKind::Lim => {
                let Some(NodeKind::Infix(var, rest)) = b.sub.as_deref().map(|s| &s.kind) else {
                    return self.pending(src, "This limit's variable");
                };
                if rest.len() != 1 || rest[0].0 != Op::To {
                    return self.pending(src, "This limit's variable");
                }
                let Some(parts) = atom(var).and_then(atom_parts) else {
                    return self.pending(var.src, "This limit's variable");
                };
                let lower = Some(Box::new(self.bind(&rest[0].1)));
                let (local, mark) = self.table.push_local(key(&parts), print(var), self.row);
                let body = Box::new(self.bind(&b.body));
                self.table.pop_locals(mark);
                Expr::new(
                    ExprKind::BigOp {
                        kind: b.kind,
                        local: Some(local),
                        lower,
                        upper: None,
                        body,
                    },
                    src,
                )
            }
            _ => self.pending(src, "Multiple and contour integrals"),
        }
    }
}

fn italic_d(a: &Atom) -> bool {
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
fn bare_arguments(root: &Node, text: &str) -> Vec<(usize, usize)> {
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
