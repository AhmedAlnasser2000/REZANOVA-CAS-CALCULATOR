// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Binding a math tree: names, meanings, built-ins, the visible defaults of spec §6 and §8, and local variables.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

use super::Binder;
use super::RowInput;
use super::expr::{Expr, ExprKind};
use super::names::{Split, atom_parts, key, split};
use super::registry;
use super::rules::{Diagnostic, Edit, Field, Fix, Location, Rule, declare, jump};
use super::symbols::{Origin, SymKind, Symbol, SymbolId};
use super::walk::{SubKind, atom, comma_items, is_paren, run_letter, sub_kind};
use crate::decl::{Decl, ScalarDomain};
use crate::print::print;
use crate::text::math;
use crate::tree::{Atom, Base, Delim, LoneOp, Node, NodeKind, Op, PostOp, PreOp, Src, Style};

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
                        vars: Vec::new(),
                    }),
                };
                self.table.used(id);
                ExprKind::Sym(id)
            }
            NodeKind::Text(t) => return self.text_in_math(src, t),
            NodeKind::Placeholder => return self.empty_slot(src),
            NodeKind::Unit(u) => {
                self.units_not_yet(src, false);
                ExprKind::Unit(u.id.clone())
            }
            NodeKind::LoneOp(_) | NodeKind::Bound(..) => {
                let message = "A lone sign or relation means nothing here.".into();
                self.diag(Rule::LoneScript, src, message, Vec::new());
                return Expr::new(ExprKind::Invalid, src);
            }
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
            NodeKind::Frac(a, b) => match self.leibniz(a, b, src) {
                Some(e) => return e,
                None => ExprKind::Frac(Box::new(self.bind(a)), Box::new(self.bind(b))),
            },
            NodeKind::Binom(a, b) => ExprKind::Binom(Box::new(self.bind(a)), Box::new(self.bind(b))),
            NodeKind::Root { index, body } => ExprKind::Root {
                index: index.as_ref().map(|i| Box::new(self.bind(i))),
                body: Box::new(self.bind(body)),
            },
            NodeKind::Accent(crate::tree::Accent::Dot, x) => return self.dotted(x, 1, src),
            NodeKind::Accent(crate::tree::Accent::Ddot, x) => return self.dotted(x, 2, src),
            NodeKind::Accent(a, x) => ExprKind::Accent(*a, Box::new(self.bind(x))),
            NodeKind::Scripts(sc) => {
                if let Some(sub) = &sc.sub {
                    let message = "Brackets take no subscript.".into();
                    self.diag(Rule::NoSuchSlot, sub.src, message, Vec::new());
                }
                let base = Box::new(if sc.primes > 0 {
                    self.bracket_derivative(&sc.base, sc.primes, false, src)
                } else {
                    self.bind(&sc.base)
                });
                match sc.sup.as_deref().map(|s| &s.kind) {
                    Some(NodeKind::LoneOp(op @ (LoneOp::Plus | LoneOp::Minus))) => ExprKind::OneSided(base, *op),
                    Some(_) => ExprKind::Power(base, Box::new(self.bind(sc.sup.as_deref().unwrap_or(&sc.base)))),
                    None => return *base,
                }
            }
            NodeKind::Postfix(PostOp::Degree, x) => return self.degrees(x, src),
            NodeKind::Postfix(op, x) => ExprKind::Postfix(*op, Box::new(self.bind(x))),
            NodeKind::Prefix(op, x) => ExprKind::Prefix(*op, Box::new(self.bind(x))),
            NodeKind::Quant(q) => return self.quant(q, src),
            NodeKind::BigOp(b) => return self.big_op(b, src),
            NodeKind::Infix(first, rest) => {
                self.slash_juxtaposition(first, rest);
                self.slash_degree(first, rest);
                let lhs = Box::new(self.bind(first));
                let rest = rest
                    .iter()
                    .map(|(op, x)| {
                        if matches!(op, Op::Unc(_)) {
                            self.uncertainty_not_yet(x.src);
                        }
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

    /// Adjacent items: functions take their arguments, runs of letters split into declared names or products,
    /// and everything else is a factor.
    pub(crate) fn bind_items(&mut self, items: &[Node], src: Src) -> Expr {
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

    pub(super) fn bind_item(&mut self, items: &[Node], i: usize, out: &mut Vec<Expr>) -> usize {
        let item = &items[i];
        if let Some(next) = self.calculus_item(items, i, out) {
            return next;
        }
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
                // A differential's d ends the run (M dx is M·dx).
                if j > i && self.differential_d(items, j) {
                    break;
                }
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

    /// A slash fraction followed by adjacent items, 1/2x: (1/2)·x or 1/(2x)? (checker group 2).
    fn slash_juxtaposition(&mut self, first: &Node, rest: &[(Op, Node)]) {
        for (k, (op, rhs)) in rest.iter().enumerate() {
            let NodeKind::Juxt(items) = &rhs.kind else { continue };
            if *op != Op::Slash || items.len() < 2 {
                continue;
            }
            let lhs = if k == 0 { first } else { &rest[k - 1].1 };
            // a/b/c d: the first reading brackets the whole run of slashes, (a/b/c)·d.
            let mut m = k;
            while m > 0 && rest[m - 1].0 == Op::Slash {
                m -= 1;
            }
            let run = if m == 0 { first } else { &rest[m - 1].1 };
            let insert = |b: &Binder, at: usize, text: &str| Edit {
                at: b.loc(Src::new(at, at)),
                text: text.into(),
            };
            let left = math(&format!("({})", self.source(run.src.cover(items[0].src))));
            let right = math(&format!("{}/({})", self.source(lhs.src), self.source(rhs.src)));
            let fixes = vec![
                Fix {
                    title: format!("{left}·…"),
                    edits: vec![insert(self, run.src.start, "("), insert(self, items[0].src.end, ")")],
                    ..Fix::default()
                },
                Fix {
                    title: right,
                    edits: vec![insert(self, rhs.src.start, "("), insert(self, rhs.src.end, ")")],
                    ..Fix::default()
                },
            ];
            let message = "A slash fraction followed by more items reads two ways.".into();
            self.diag(Rule::SlashJuxtaposition, lhs.src.cover(rhs.src), message, fixes);
        }
    }

    /// A power from the atom's superscript; a lone + or − is a one-sided value (a⁺, as in a limit's approach), and
    /// a lone star an error with the conjugate as its fix.
    pub(super) fn power(&mut self, base: Expr, a: &Atom) -> Expr {
        let src = base.src;
        match a.sup.as_deref().map(|s| (&s.kind, s)) {
            Some((NodeKind::LoneOp(op @ (LoneOp::Plus | LoneOp::Minus)), _)) => {
                Expr::new(ExprKind::OneSided(Box::new(base), *op), src)
            }
            Some((NodeKind::LoneOp(LoneOp::Star), sup)) => {
                let before = self.source(Src::new(src.start, sup.src.start));
                let glyph = String::from(&before[..before.rfind('^').unwrap_or(before.len())]);
                let fix = Fix {
                    title: format!("{}, the conjugate", math(&format!("\\overline{{{glyph}}}"))),
                    edits: vec![self.edit(src, &format!("\\overline{{{glyph}}}"))],
                    ..Fix::default()
                };
                let message = format!(
                    "{} has no agreed meaning; write the conjugate as {}.",
                    math(&format!("{glyph}^{{*}}")),
                    math(&format!("\\overline{{{glyph}}}"))
                );
                self.diag(Rule::LoneScript, sup.src, message, vec![fix]);
                Expr::new(ExprKind::Invalid, src)
            }
            Some((_, sup)) => Expr::new(ExprKind::Power(Box::new(base), Box::new(self.bind(sup))), src),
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
                let message = format!("{} splits into declared names in two ways.", math(self.source(src)));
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
            let glyph = String::from(self.source(src));
            let at = self.loc(src);
            self.occurrences.push(super::checks::Occurrence {
                sym: id,
                at,
                glyph,
                token: false,
            });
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
        let text = format!("{} (product)", math(&shown.join("·")));
        let title = match atom(&letters[0]).map(|a| &a.base) {
            Some(Base::Greek(g)) if g == "Delta" => format!("treat {} as one variable", math(&joined)),
            _ => format!("make {} one name", math(&joined)),
        };
        let switch = declare(&title, "var", &joined);
        self.reading(Rule::AdjacentLetters, src, text, vec![switch]);
        let parts = letters
            .iter()
            .filter_map(atom)
            .filter_map(|a| atom_parts(a)?.pop())
            .collect();
        let at = self.loc(src);
        self.runs.push((parts, at));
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
            title: format!("read as {}", math(&shown.join("·"))),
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
            let message = format!("{} cannot be a name here.", math(self.source(item.src)));
            self.diag(Rule::NotAName, item.src, message, Vec::new());
            return (Expr::new(ExprKind::Invalid, item.src), false);
        };
        let k = key(&parts);
        let display = print(&Node::new(NodeKind::Atom(Atom {
            sup: None,
            meaning: None,
            ..a.clone()
        })));
        if let Some(id) = self.explicit(&k) {
            self.table.used(id);
            self.occurs(id, item, a);
            let glyph = Src::new(item.src.start, self.base_end(item, a));
            if matches!(self.table.get(id).kind, SymKind::Constant(_)) {
                self.declared_constant_use(id, glyph);
            }
            // A plain e declared as something else, raised to a power whose exponent holds a letter (W0A-8).
            let not_euler = match self.table.get(id).kind {
                SymKind::Constant(c) => c != "euler-e",
                SymKind::Var | SymKind::Param => true,
                _ => false,
            };
            if k == "e"
                && a.style == Style::Italic
                && not_euler
                && a.sup.as_deref().is_some_and(super::constants::mentions_letter)
            {
                let at = self.loc(glyph);
                self.e_powers.push((id, at));
            }
            let arity = match self.table.get(id).kind {
                SymKind::Function { arity } | SymKind::Field { arity } => Some(arity),
                SymKind::Let { arity } if arity > 0 => Some(arity),
                _ => None,
            };
            if self.table.get(id).kind == SymKind::Sequence {
                if let Some(NodeKind::Group(g)) = next.filter(|n| is_paren(Some(n))).map(|n| &n.kind) {
                    let items = comma_items(&g.body);
                    let src = item.src.cover(next.map_or(item.src, |n| n.src));
                    return (self.entry(id, &items, a, src), true);
                }
                self.sequence_conflict(id, item.src);
            }
            if arity.is_some() && !is_paren(next) && self.evidence.differentiated.contains(&id) {
                // y beside y′: the function itself.
                return (self.power(Expr::new(ExprKind::Sym(id), item.src), a), false);
            }
            if let Some(arity) = arity {
                if let Some(NodeKind::Group(g)) = next.filter(|n| is_paren(Some(n))).map(|n| &n.kind) {
                    let args: Vec<Expr> = comma_items(&g.body).into_iter().map(|x| self.bind(x)).collect();
                    let src = item.src.cover(next.map_or(item.src, |n| n.src));
                    if args.len() != arity {
                        let message = format!("This function takes {arity} argument(s); {} given.", args.len());
                        let fixes = self.to_declaration(id);
                        self.diag(Rule::WrongArity, src, message, fixes);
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
                let fixes = self.add_arguments(id, item.src.end);
                self.diag(
                    Rule::MissingArgument,
                    item.src,
                    "This function is written without its arguments.".into(),
                    fixes,
                );
                return (Expr::new(ExprKind::Invalid, item.src), false);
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
                let items: Vec<&Node> = match (&self.table.get(id).kind, &sub.kind) {
                    (SymKind::Matrix, NodeKind::Juxt(ix)) if ix.len() > 1 => {
                        self.matrix_comma(sub, ix);
                        ix.iter().collect()
                    }
                    _ => comma_items(sub),
                };
                let e = self.entry(id, &items, a, item.src);
                return (self.power(e, a), false);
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
            // Primes on a name that is not a function (undeclared names written with primes are inferred functions).
            let took = is_paren(next);
            let src = if took {
                item.src.cover(next.map_or(item.src, |n| n.src))
            } else {
                item.src
            };
            let base = atom_parts(&Atom { primes: 0, ..a.clone() }).and_then(|p| self.table.lookup(&key(&p)));
            return match base {
                Some(id) => (self.prime_on_variable(item, a, id, src), took),
                None => {
                    let message = format!("Primes cannot go on {}.", math(self.source(item.src)));
                    self.diag(Rule::NotAName, src, message, Vec::new());
                    (Expr::new(ExprKind::Invalid, src), took)
                }
            };
        }
        if let Some(sub) = a.sub.as_deref().filter(|s| self.mentions_local(s)) {
            self.subscript_operation(item, a, sub);
            return (Expr::new(ExprKind::Invalid, item.src), false);
        }
        let before_brackets = is_paren(next) && matches!(a.base, Base::Letter(_) | Base::Greek(_));
        if let Some(sub) = &a.sub
            && !self.subscript(item, a, sub, before_brackets)
        {
            return (Expr::new(ExprKind::Invalid, item.src), false);
        }
        if before_brackets {
            self.before_brackets(item, a, next);
        } else if matches!(a.base, Base::Word(_)) && a.style == Style::Upright {
            self.reading(
                Rule::UprightWord,
                item.src,
                format!("{} · one name", math(&display)),
                Vec::new(),
            );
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
                vars: Vec::new(),
            }),
        };
        self.table.used(id);
        self.occurs(id, item, a);
        (self.power(Expr::new(ExprKind::Sym(id), item.src), a), false)
    }

    /// "add the argument": the declared function's own arguments written after it (f + 1 with `function f(x)`).
    pub(super) fn add_arguments(&self, id: SymbolId, at: usize) -> Vec<Fix> {
        let vars: Vec<String> = self
            .table
            .get(id)
            .vars
            .iter()
            .map(|v| self.table.get(*v).display.clone())
            .collect();
        // A postfix sign or script after the function would take the brackets instead (f!(x)).
        let after = self.text.get(at..).unwrap_or("").trim_start();
        if vars.is_empty() || after.starts_with(['!', '\'', '^', '_']) || after.starts_with("\\%") {
            return Vec::new();
        }
        let args = format!("({})", vars.join(","));
        vec![Fix {
            title: format!(
                "add the argument: {}",
                math(&format!("{}{args}", self.table.get(id).display))
            ),
            edits: vec![self.insert(at, &args)],
            ..Fix::default()
        }]
    }

    /// "go to the declaration" of a declared name.
    pub(super) fn to_declaration(&self, id: SymbolId) -> Vec<Fix> {
        self.decl_at
            .iter()
            .find(|(d, _)| *d == id)
            .map(|(_, at)| jump("go to the declaration", *at))
            .into_iter()
            .collect()
    }

    /// A sequence term or matrix entry: the node, the term recorded for the initial-value checks, and the chip of an
    /// inferred sequence (once per name).
    fn entry(&mut self, head: SymbolId, items: &[&Node], a: &Atom, src: Src) -> Expr {
        // Letters in an index are index names: i and e are not the imaginary unit or Euler's number there.
        let index: Vec<Expr> = items
            .iter()
            .map(|x| match &x.kind {
                NodeKind::Atom(l) if l.is_bare() && atom_parts(l).is_some() => self.name(x, l, true, None).0,
                _ => self.bind(x),
            })
            .collect();
        if self.table.get(head).kind == SymKind::Sequence {
            let constant = match items {
                [x] => constant_index(x),
                _ => None,
            };
            self.entries.push(EntryUse {
                head,
                constant,
                at: self.loc(src),
            });
            let inferred = self.table.get(head).origin == Origin::Inferred(Rule::Sequence);
            if inferred && self.announce(head) {
                let s = self.table.get(head);
                let display = s.display.clone();
                let var = s
                    .vars
                    .first()
                    .map_or(String::from("n"), |v| self.table.get(*v).display.clone());
                let text = format!("{} · a sequence in {} · inferred", math(&display), math(&var));
                let switch = declare(
                    &format!("declare sequence {}", math(&format!("{display}({var})"))),
                    "sequence",
                    &format!("{display}({var})"),
                );
                self.reading(Rule::Sequence, src, text, vec![switch]);
            }
        }
        let _ = a;
        Expr::new(ExprKind::Entry { head, index }, src)
    }

    /// A sequence used without an index (a bare F beside F_{n+1}): an error, with a jump to where it is indexed.
    fn sequence_conflict(&mut self, id: SymbolId, src: Src) {
        let s = self.table.get(id);
        let display = s.display.clone();
        let place = match s.origin {
            Origin::Declared { .. } => self.decl_at.iter().find(|(d, _)| *d == id).map(|(_, at)| *at),
            _ => self.evidence.first.get(&id).copied(),
        };
        let fixes = place
            .map(|at| vec![jump(&format!("go to {} with its index", math(&display)), at)])
            .unwrap_or_default();
        let message = format!("{} is a sequence, and is used here without an index.", math(&display));
        self.diag(Rule::SequenceConflict, src, message, fixes);
    }

    /// Two indices without a comma on a declared matrix, A_{ij}: the fix writes A_{i,j}.
    fn matrix_comma(&mut self, sub: &Node, items: &[Node]) {
        let parts: Vec<&str> = items.iter().map(|n| self.source(n.src)).collect();
        let fix = Fix {
            title: format!("write {}", math(&parts.join(","))),
            edits: vec![Edit {
                at: self.loc(sub.src),
                text: parts.join(","),
            }],
            ..Fix::default()
        };
        let message = "A matrix's indices are separated by a comma.".into();
        self.diag(Rule::MatrixIndexComma, sub.src, message, vec![fix]);
    }

    /// An operation or a Σ/∏ index in the subscript of a name that cannot be a sequence: its base or index is
    /// declared as something else. Undeclared bases get the fix that declares the sequence.
    fn subscript_operation(&mut self, item: &Node, a: &Atom, sub: &Node) {
        // The subscript is still read, so an error inside it is reported now, not after this one is fixed.
        self.bind(sub);
        let base = Atom {
            sub: None,
            sup: None,
            primes: 0,
            ..a.clone()
        };
        let display = print(&Node::new(NodeKind::Atom(base.clone())));
        let declared = atom_parts(&base).and_then(|p| self.explicit(&key(&p))).is_some();
        // The sequence's index: the letter declared as something else (n in `var n ∈ ℝ`), which is what blocked
        // the inference, else the first letter.
        let letters = letters_in(sub);
        let blocking = letters.iter().find(|l| {
            self.table.global(l).is_some_and(|id| {
                let s = self.table.get(id);
                matches!(s.origin, Origin::Declared { .. }) && !matches!(s.kind, SymKind::Index(_))
            })
        });
        let index = blocking
            .or(letters.first())
            .cloned()
            .unwrap_or_else(|| String::from("n"));
        let (message, fixes) = if declared {
            (
                format!(
                    "{} is declared, so its subscript cannot hold an operation or a sum's index.",
                    math(&display)
                ),
                Vec::new(),
            )
        } else {
            let fix = declare(
                &format!("declare sequence {}", math(&format!("{display}({index})"))),
                "sequence",
                &format!("{display}({index})"),
            );
            (
                format!(
                    "{} would be a sequence, but {} is declared as something else.",
                    math(&display),
                    math(&index)
                ),
                vec![fix],
            )
        };
        self.diag(Rule::SubscriptOperation, item.src, message, fixes);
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
                let mut switches = if declared {
                    Vec::new()
                } else {
                    vec![declare(
                        &format!("make {} a sequence", math(&base)),
                        "sequence",
                        &format!("{base}({index})"),
                    )]
                };
                // A weak built-in written this way without brackets: Hₙ the harmonic number, Bₙ Bernoulli's.
                if let Base::Letter(c) = a.base {
                    let glyph = String::from(self.source(Src::new(item.src.start, self.base_end(item, a))));
                    let glyph_src = Src::new(item.src.start, item.src.start + glyph.len());
                    for b in registry::matching(c, true, false) {
                        switches.push(Fix {
                            title: format!("read as the {}", b.name),
                            edits: vec![self.token(glyph_src, format!("\\htmlData{{sym={}}}{{{glyph}}}", b.id))],
                            ..Fix::default()
                        });
                    }
                }
                self.reading(
                    Rule::IndexedName,
                    item.src,
                    format!("{} · one name", math(&format!("{base}_{index}"))),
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
                    title: format!("a label: {}", math(&format!("{base}_{{{}}}", letters.concat()))),
                    edits: vec![label],
                    ..Fix::default()
                };
                let product_fix = Fix {
                    title: format!("split into {}", math(&letters.join("·"))),
                    edits: vec![product],
                    ..Fix::default()
                };
                if declared.is_empty() {
                    let text = format!("{} · one name", math(&format!("{base}_{}", letters.concat())));
                    self.reading(Rule::SubscriptLabel, item.src, text, vec![product_fix]);
                } else {
                    let message = format!(
                        "{} could be a label or a product of declared names.",
                        math(&format!("{base}_{}", letters.concat()))
                    );
                    self.diag(Rule::AmbiguousSubscript, sub.src, message, vec![label_fix, product_fix]);
                }
                true
            }
            SubKind::Operation => {
                self.subscript_operation(item, a, sub);
                false
            }
        }
    }
}

/// A sequence term written, for the initial-value checks.
pub(crate) struct EntryUse {
    head: SymbolId,
    /// The index, when it is one whole number.
    constant: Option<i64>,
    at: Location,
}

/// A whole-number index (F_0, F_{-1}).
fn constant_index(x: &Node) -> Option<i64> {
    match &x.kind {
        NodeKind::Number(n) => n.parse().ok(),
        NodeKind::Prefix(PreOp::Neg, y) => constant_index(y).map(|v| -v),
        _ => None,
    }
}

/// The plain italic letters in a subscript, in order (a sequence's index candidates), as their keys.
fn letters_in(sub: &Node) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut stack = vec![sub];
    while let Some(n) = stack.pop() {
        if let NodeKind::Atom(a) = &n.kind
            && a.is_bare()
            && a.style == Style::Italic
            && matches!(a.base, Base::Letter(_) | Base::Greek(_))
            && let Some(p) = atom_parts(a)
        {
            let k = key(&p);
            if !out.contains(&k) {
                out.push(k);
            }
            continue;
        }
        stack.extend(n.children().into_iter().rev());
    }
    out
}

impl Binder {
    /// After the rows: a constant index below a declared sequence's index set (F₋₁ with ℕ₀) is an error, and a
    /// sequence with terms but no initial values gets a hint.
    pub(crate) fn check_sequences(&mut self, rows: &[RowInput]) {
        let mut heads: Vec<SymbolId> = self.entries.iter().map(|e| e.head).collect();
        heads.sort_unstable();
        heads.dedup();
        for head in heads {
            let uses: Vec<(Option<i64>, Location)> = self
                .entries
                .iter()
                .filter(|e| e.head == head)
                .map(|e| (e.constant, e.at))
                .collect();
            let decl = self
                .seq_decls
                .iter()
                .find(|(id, _, _)| *id == head)
                .map(|(_, row, d)| (*row, d.clone()));
            let display = self.table.get(head).display.clone();
            if let Some((
                row,
                Decl::Sequence {
                    name,
                    index,
                    index_domain: Some(domain),
                    codomain,
                },
            )) = decl
            {
                let min = match domain {
                    ScalarDomain::N0 => 0,
                    ScalarDomain::N1 => 1,
                    _ => i64::MIN,
                };
                let main_len = match &rows[row] {
                    RowInput::Decl { main, .. } => main.len(),
                    RowInput::Math(_) => 0,
                };
                for (value, at) in uses.iter().filter(|(v, _)| v.is_some_and(|v| v < min)) {
                    let widened = Decl::Sequence {
                        name: name.clone(),
                        index: index.clone(),
                        index_domain: Some(ScalarDomain::Z),
                        codomain: codomain.clone(),
                    };
                    let domain_fix = Fix {
                        title: String::from("change the index set to ℤ"),
                        edits: vec![Edit {
                            at: Location {
                                row,
                                field: Field::Main,
                                start: 0,
                                end: main_len,
                            },
                            text: widened.main_latex(),
                        }],
                        ..Fix::default()
                    };
                    let remove = Fix {
                        title: String::from("remove this row"),
                        remove_rows: vec![at.row],
                        ..Fix::default()
                    };
                    let message = format!(
                        "{} starts at {min}, so it has no term at {}.",
                        math(&display),
                        value.unwrap_or(0)
                    );
                    self.diagnostics.push(Diagnostic {
                        rule: Rule::InitialValueDomain,
                        level: Rule::InitialValueDomain.level(),
                        at: *at,
                        message,
                        fixes: vec![domain_fix, remove],
                    });
                }
            }
            if uses.iter().all(|(v, _)| v.is_none()) {
                let message = format!(
                    "{} has no initial values, so the answer will contain free constants.",
                    math(&display)
                );
                self.diagnostics.push(Diagnostic {
                    rule: Rule::NoInitialValues,
                    level: Rule::NoInitialValues.level(),
                    at: uses[0].1,
                    message,
                    fixes: Vec::new(),
                });
            }
        }
    }
}
