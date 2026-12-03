//! Binding a math tree: names, meanings, built-ins, the visible defaults of spec §6 and §8, and local variables.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

use super::Binder;
use super::expr::{Expr, ExprKind};
use super::names::{Split, atom_parts, key, split};
use super::rules::{Edit, Fix, Rule, declare};
use super::symbols::{Origin, SymKind, Symbol};
use super::walk::{atom, comma_items, is_paren, run_letter};
use crate::print::print;
use crate::tree::{Atom, Base, Delim, LoneOp, Node, NodeKind, Op, PreOp, Src, Style};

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

    /// A power from the atom's superscript.
    pub(super) fn power(&mut self, base: Expr, a: &Atom) -> Expr {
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
    pub(super) fn run(&mut self, items: &[Node], i: usize, j: usize, out: &mut Vec<Expr>) -> usize {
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

    pub(super) fn product_chip(&mut self, letters: &[Node]) {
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
    pub(super) fn split_fix(&self, items: &[Node], i: usize, segs: &[super::names::Segment]) -> Fix {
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
    pub(super) fn mentions_local(&self, sub: &Node) -> bool {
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
    pub(super) fn subscript(&mut self, item: &Node, a: &Atom, sub: &Node, before_brackets: bool) -> bool {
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
}
