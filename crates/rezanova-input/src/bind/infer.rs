// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Cross-row inference (spec §7). Before math rows bind, one walk per row (with its own stack) gathers how undeclared
//! names are used, and the binder registers what that implies, each shown on a chip where it is read:
//! - a name written with primes or dots is a function; its independent variable is the argument it is written with
//!   in some row (y(t)), else the variable of its Leibniz derivative (dy/dx), else x (t for dots) (user decision,
//!   2026-12-03);
//! - a name with an operation in its subscript (a_{n+1}), or subscripted by a Σ/∏ index, is a sequence, unless the
//!   index is declared as something else;
//! - italic d's are differentials when two or more different d⟨x⟩ are written and d is used no other way, and
//!   italic dy/dx is a derivative when d is used no other way.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::Binder;
use super::names::{atom_parts, key};
use super::rules::{Field, Location, Rule};
use super::symbols::{Origin, SymKind, Symbol, SymbolId};
use super::walk::{SubKind, atom, comma_items, differentials, is_paren, italic_d, sub_kind};
use crate::print::print;
use crate::tree::{Accent, Atom, Base, BigOpKind, Node, NodeKind, Op, Src, Style};

/// Names with their displays (a subscript's letters, a derivative's variables).
type Letters = Vec<(String, String)>;

/// Where a function's independent variable comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VarSource {
    /// The argument it is written with in some row (y(t)).
    Written,
    /// The variable of its Leibniz or partial derivative (dy/dx).
    Leibniz,
    /// x, or t for dots: nothing in the problem says.
    Default,
}

/// A name, its display, and where it was first seen.
struct Use {
    display: String,
    at: Location,
    dotted: bool,
    primed: bool,
}

/// What the rows say, problem-wide, and what the binder made of it.
#[derive(Default)]
pub(crate) struct Evidence {
    /// Names written with primes or dots.
    functions: BTreeMap<String, Use>,
    /// The one plain letter a name is written with in brackets: name → (letter, display).
    args: BTreeMap<String, (String, String)>,
    /// The variables of a name's Leibniz or partial derivatives, in order.
    leibniz: BTreeMap<String, (Use, Vec<(String, String)>)>,
    /// Every variable of a derivative (Leibniz, partial, upright d⟨x⟩, primes or dots on brackets).
    vars: BTreeMap<String, String>,
    /// The variables of italic d⟨x⟩ pairs: variables only in a differential form.
    pair_vars: BTreeMap<String, String>,
    /// Names with an operation or a Σ/∏ index in their subscript: name → (use, index letters).
    sequences: BTreeMap<String, (Use, Vec<(String, String)>)>,
    /// The different x of italic d⟨x⟩ pairs, and whether italic d is used any other way.
    pairs: Vec<String>,
    other_d: bool,
    /// Where each inferred function's variable came from.
    pub(crate) sources: BTreeMap<SymbolId, VarSource>,
    /// The first place each inferred sequence was written with its index.
    pub(crate) first: BTreeMap<SymbolId, Location>,
    /// The functions differentiated anywhere in the problem (a bare y beside y′ means y itself).
    pub(crate) differentiated: Vec<SymbolId>,
    /// Whether italic d⟨x⟩ are differentials (a differential form).
    pub(crate) form: bool,
    /// Whether an italic dy/dx is a derivative.
    pub(crate) leibniz_ok: bool,
}

/// A name's key and display, from an atom without its primes and superscript.
fn name_of(a: &Atom) -> Option<(String, String)> {
    let base = Atom {
        primes: 0,
        sup: None,
        ..a.clone()
    };
    let parts = atom_parts(&base)?;
    Some((key(&parts), print(&Node::new(NodeKind::Atom(base)))))
}

/// Whether an atom is d (italic or upright) or ∂ as a derivative's operator.
pub(crate) fn diff_op(a: &Atom) -> bool {
    let d = a.base == Base::Letter('d') && matches!(a.style, Style::Italic | Style::Upright);
    let partial = matches!(&a.base, Base::Symbol(s) if s == "partial");
    (d || partial) && a.sub.is_none() && a.primes == 0 && a.meaning.is_none()
}

/// The variables of a Leibniz denominator (d x, d x^2, ∂x ∂y): each with its node and power.
pub(crate) fn leibniz_vars(den: &Node) -> Option<Vec<(&Node, &Atom)>> {
    let NodeKind::Juxt(items) = &den.kind else { return None };
    if items.len() % 2 != 0 {
        return None;
    }
    let mut out = Vec::new();
    for pair in items.chunks(2) {
        let op = atom(&pair[0])?;
        let var = atom(&pair[1])?;
        if !diff_op(op)
            || op.sup.is_some()
            || atom_parts(&Atom {
                sup: None,
                ..var.clone()
            })
            .is_none()
        {
            return None;
        }
        out.push((&pair[1], var));
    }
    Some(out)
}

impl Evidence {
    fn place(row: usize, src: Src) -> Location {
        Location {
            row,
            field: Field::Main,
            start: src.start,
            end: src.end,
        }
    }

    /// Gathers one row's evidence. `scopes` holds the Σ/∏ indices in force, as (parent, key) links.
    fn gather(&mut self, root: &Node, row: usize) {
        let mut scopes: Vec<(usize, String)> = Vec::new();
        let mut stack: Vec<(&Node, usize)> = vec![(root, 0)];
        let in_scope = |scopes: &[(usize, String)], mut s: usize, k: &str| {
            while s > 0 {
                let (parent, key) = &scopes[s - 1];
                if key == k {
                    return true;
                }
                s = *parent;
            }
            false
        };
        while let Some((node, scope)) = stack.pop() {
            match &node.kind {
                NodeKind::Atom(a) => {
                    if italic_d(a) {
                        self.other_d = true;
                    }
                    if a.style != Style::Operator && a.meaning.is_none() {
                        if a.primes > 0
                            && let Some((k, display)) = name_of(a)
                        {
                            let at = Self::place(row, node.src);
                            let entry = self.functions.entry(k).or_insert(Use {
                                display,
                                at,
                                dotted: false,
                                primed: true,
                            });
                            entry.primed = true;
                        }
                        if let (Some(sub), Some((k, display))) = (&a.sub, name_of(&Atom { sub: None, ..a.clone() })) {
                            // A Σ/∏ index is local: it marks a sequence, but is not the sequence's own index.
                            let (local, letters): (Vec<_>, Vec<_>) = letters_of(sub)
                                .into_iter()
                                .partition(|(l, _)| in_scope(&scopes, scope, l));
                            if matches!(sub_kind(sub), SubKind::Operation) || !local.is_empty() {
                                let at = Self::place(row, node.src);
                                let entry = self.sequences.entry(k).or_insert((
                                    Use {
                                        display,
                                        at,
                                        dotted: false,
                                        primed: false,
                                    },
                                    Vec::new(),
                                ));
                                extend_vars(&mut entry.1, letters);
                            }
                        }
                    }
                    stack.extend(node.children().into_iter().map(|c| (c, scope)));
                }
                // Primes on brackets, (f + g)′: a derivative in x.
                NodeKind::Scripts(sc) if sc.primes > 0 => {
                    self.vars.insert(String::from("x"), String::from("x"));
                    stack.extend(node.children().into_iter().map(|c| (c, scope)));
                }
                // Dots on anything but a name: a derivative in t.
                NodeKind::Accent(Accent::Dot | Accent::Ddot, x) if atom(x).and_then(name_of).is_none() => {
                    self.vars.insert(String::from("t"), String::from("t"));
                    stack.push((x, scope));
                }
                NodeKind::Accent(Accent::Dot | Accent::Ddot, x) if atom(x).is_some_and(|a| a.meaning.is_none()) => {
                    if let Some((k, display)) = atom(x).and_then(name_of) {
                        let at = Self::place(row, node.src);
                        let entry = self.functions.entry(k).or_insert(Use {
                            display,
                            at,
                            dotted: true,
                            primed: false,
                        });
                        entry.dotted |= !entry.primed;
                    }
                }
                NodeKind::Juxt(items) => {
                    let mut skip = vec![false; items.len()];
                    for i in 0..items.len() {
                        let Some(a) = atom(&items[i]) else { continue };
                        let next = items.get(i + 1);
                        // f(t): the one plain letter a name is written with.
                        if let (Some(g), Some((k, _))) = (next, name_of(a))
                            && is_paren(Some(g))
                            && let NodeKind::Group(gr) = &g.kind
                            && let [arg] = comma_items(&gr.body)[..]
                            && let Some(v) = atom(arg).filter(|v| v.is_bare()).and_then(name_of)
                        {
                            self.args.entry(k).or_insert(v);
                        }
                        // d⟨x⟩ with an upright d: a differential, always.
                        if a.base == Base::Letter('d')
                            && a.style == Style::Upright
                            && a.is_bare()
                            && let Some(v) = next.and_then(atom).filter(|v| v.is_bare()).and_then(name_of)
                        {
                            self.vars.insert(v.0, v.1);
                        }
                        // d⟨x⟩ with an italic d.
                        if italic_d(a)
                            && let Some(v) = next.and_then(atom).filter(|v| v.is_bare()).and_then(name_of)
                        {
                            skip[i] = true;
                            if !self.pairs.contains(&v.0) {
                                self.pairs.push(v.0.clone());
                            }
                            self.pair_vars.insert(v.0, v.1);
                        }
                        // ∂_x u: u is a function of x.
                        if matches!(&a.base, Base::Symbol(s) if s == "partial")
                            && let Some(sub) = &a.sub
                            && let Some((k, display)) = next.and_then(atom).and_then(name_of)
                        {
                            let vars = letters_of(sub);
                            vars.iter().for_each(|(v, d)| {
                                self.vars.insert(v.clone(), d.clone());
                            });
                            let at = Self::place(row, node.src);
                            let entry = self.leibniz.entry(k).or_insert((
                                Use {
                                    display,
                                    at,
                                    dotted: false,
                                    primed: false,
                                },
                                Vec::new(),
                            ));
                            extend_vars(&mut entry.1, vars);
                        }
                    }
                    for (i, item) in items.iter().enumerate() {
                        if !skip[i] {
                            stack.push((item, scope));
                        }
                    }
                }
                NodeKind::Frac(num, den) => match leibniz_vars(den) {
                    Some(vars) => {
                        let vars: Vec<(String, String)> = vars.iter().filter_map(|(_, v)| name_of(v)).collect();
                        vars.iter().for_each(|(v, d)| {
                            self.vars.insert(v.clone(), d.clone());
                        });
                        let items: &[Node] = match &num.kind {
                            NodeKind::Juxt(items) => items,
                            _ => core::slice::from_ref(&**num),
                        };
                        if items.first().and_then(atom).is_some_and(diff_op) {
                            if let [_, body] = items
                                && let Some((k, display)) = atom(body).and_then(name_of)
                            {
                                let at = Self::place(row, node.src);
                                let entry = self.leibniz.entry(k).or_insert((
                                    Use {
                                        display,
                                        at,
                                        dotted: false,
                                        primed: false,
                                    },
                                    Vec::new(),
                                ));
                                extend_vars(&mut entry.1, vars);
                            }
                            stack.extend(items[1..].iter().map(|n| (n, scope)));
                        } else {
                            stack.push((num, scope));
                        }
                    }
                    None => stack.extend(node.children().into_iter().map(|c| (c, scope))),
                },
                NodeKind::BigOp(b) => {
                    b.sub.iter().chain(b.sup.iter()).for_each(|n| stack.push((n, scope)));
                    match (&b.kind, &b.body.kind) {
                        (BigOpKind::Sum | BigOpKind::Prod, _) => {
                            let var = match b.sub.as_deref().map(|s| &s.kind) {
                                Some(NodeKind::Atom(a)) => name_of(a),
                                Some(NodeKind::Infix(first, rest)) if rest.len() == 1 && rest[0].0 == Op::Eq => {
                                    atom(first).and_then(name_of)
                                }
                                _ => None,
                            };
                            let inner = match var {
                                Some((k, _)) => {
                                    scopes.push((scope, k));
                                    scopes.len()
                                }
                                None => scope,
                            };
                            stack.push((&b.body, inner));
                        }
                        // ∫ … d⟨x⟩: the integral's own differentials are not evidence.
                        (kind, NodeKind::Juxt(items)) if differentials(*kind, items).is_some() => {
                            let start = differentials(*kind, items).unwrap_or(items.len());
                            stack.extend(items[..start].iter().map(|n| (n, scope)));
                        }
                        _ => stack.push((&b.body, scope)),
                    }
                }
                _ => stack.extend(node.children().into_iter().map(|c| (c, scope))),
            }
        }
    }
}

fn extend_vars(into: &mut Vec<(String, String)>, vars: Vec<(String, String)>) {
    for v in vars {
        if !into.iter().any(|(k, _)| *k == v.0) {
            into.push(v);
        }
    }
}

/// The plain letters in a subscript (its index variables), in order.
fn letters_of(sub: &Node) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut stack = vec![sub];
    while let Some(n) = stack.pop() {
        match &n.kind {
            NodeKind::Atom(a)
                if a.is_bare() && a.style == Style::Italic && matches!(a.base, Base::Letter(_) | Base::Greek(_)) =>
            {
                if let Some(v) = name_of(a)
                    && !out.contains(&v)
                {
                    out.push(v);
                }
            }
            _ => stack.extend(n.children().into_iter().rev()),
        }
    }
    out
}

impl Binder {
    /// The symbol of a derivative's or sequence's variable: the declared or already inferred one, else a new one.
    pub(crate) fn var_symbol(&mut self, k: &str, display: &str, kind: SymKind, rule: Rule) -> SymbolId {
        if let Some(id) = self.table.global(k) {
            return id;
        }
        self.table
            .add_global(Symbol::new(k.into(), display.into(), kind, Origin::Inferred(rule)))
    }

    /// Gathers the evidence of every math row and registers the functions, sequences and variables it implies.
    pub(crate) fn infer(&mut self, rows: &[(usize, &Node)]) {
        let mut ev = Evidence::default();
        for (row, node) in rows {
            ev.gather(node, *row);
        }
        let d_free = !self.table.declared("d");
        ev.form = d_free && !ev.other_d && ev.pairs.len() >= 2;
        ev.leibniz_ok = d_free && !ev.other_d && (ev.pairs.is_empty() || ev.form);
        // Every variable is registered here, before any row binds, so a letter means the same in every row.
        let mut vars: Vec<(String, String)> = ev.vars.iter().map(|(k, d)| (k.clone(), d.clone())).collect();
        if ev.form {
            vars.extend(ev.pair_vars.iter().map(|(k, d)| (k.clone(), d.clone())));
        }
        for (k, display) in vars {
            self.var_symbol(&k, &display, SymKind::Independent, Rule::Derivative);
        }
        // Functions: primes and dots, then Leibniz and partial derivatives.
        let mut names: Vec<String> = ev.functions.keys().cloned().collect();
        names.extend(ev.leibniz.keys().filter(|k| !ev.functions.contains_key(*k)).cloned());
        for k in names {
            if let Some(id) = self.table.global(&k) {
                if matches!(
                    self.table.get(id).kind,
                    SymKind::Function { .. } | SymKind::Field { .. }
                ) {
                    ev.differentiated.push(id);
                }
                continue;
            }
            let (display, dotted) = match (ev.functions.get(&k), ev.leibniz.get(&k)) {
                (Some(u), _) => (u.display.clone(), u.dotted),
                (None, Some((u, _))) => (u.display.clone(), false),
                (None, None) => continue,
            };
            let (vars, source) = match (ev.args.get(&k), ev.leibniz.get(&k)) {
                (Some(v), _) => (vec![v.clone()], VarSource::Written),
                (None, Some((_, vs))) if !vs.is_empty() => (vs.clone(), VarSource::Leibniz),
                // x (t for dots), never the function's own name (x′ in a rotation is a function of t).
                _ => {
                    let v = match (dotted, k.as_str()) {
                        (true, "t") | (false, "x") => {
                            if dotted {
                                "x"
                            } else {
                                "t"
                            }
                        }
                        (true, _) => "t",
                        (false, _) => "x",
                    };
                    (vec![(String::from(v), String::from(v))], VarSource::Default)
                }
            };
            let ids: Vec<SymbolId> = vars
                .iter()
                .map(|(v, d)| self.var_symbol(v, d, SymKind::Independent, Rule::Derivative))
                .collect();
            let kind = SymKind::Function { arity: ids.len() };
            let mut sym = Symbol::new(k, display, kind, Origin::Inferred(Rule::Derivative));
            sym.vars = ids;
            let id = self.table.add_global(sym);
            ev.differentiated.push(id);
            ev.sources.insert(id, source);
        }
        // Sequences, unless the base or an index is declared as something else.
        let seqs: Vec<(String, String, Location, Letters)> = ev
            .sequences
            .iter()
            .map(|(k, (u, idx))| (k.clone(), u.display.clone(), u.at, idx.clone()))
            .collect();
        for (k, display, at, index) in seqs {
            if self.table.global(&k).is_some() {
                continue;
            }
            let blocked = index.iter().any(|(v, _)| {
                self.table.global(v).is_some_and(|id| {
                    let s = self.table.get(id);
                    matches!(s.origin, Origin::Declared { .. }) && !matches!(s.kind, SymKind::Index(_))
                })
            });
            if blocked {
                continue;
            }
            // The index: a letter with no other role, the usual index letters first (letters from every term).
            let free: Vec<&(String, String)> = index
                .iter()
                .filter(|(v, _)| {
                    self.table
                        .global(v)
                        .is_none_or(|id| matches!(self.table.get(id).kind, SymKind::Index(_)))
                })
                .collect();
            let usual = ["n", "k", "m", "i", "j", "l"];
            let pick = usual
                .iter()
                .find_map(|u| free.iter().find(|(v, _)| v == u))
                .or(free.first())
                .copied();
            let ids: Vec<SymbolId> = pick
                .into_iter()
                .map(|(v, d)| self.var_symbol(v, d, SymKind::Index(None), Rule::Sequence))
                .collect();
            let mut sym = Symbol::new(k, display, SymKind::Sequence, Origin::Inferred(Rule::Sequence));
            sym.vars = ids;
            let id = self.table.add_global(sym);
            ev.first.insert(id, at);
        }
        self.evidence = ev;
    }
}
