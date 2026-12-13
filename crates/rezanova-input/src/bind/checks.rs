// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The problem checker's binder rules beyond reading (the page features plan §1): the row's shape (group 1),
//! names across the problem (group 3), the problem as a whole (group 5) and pasted LaTeX (group 7). Each is a
//! fixed, deterministic rule; each fix is an edit of the user's own LaTeX, rows to add or remove, or a jump.
//! Row checks walk the row once with their own stack; problem checks read what binding recorded.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

use super::rules::{Diagnostic, Edit, Field, Fix, Location, Rule, jump};
use super::symbols::{SymKind, Symbol, SymbolId};
use super::{Binder, RowInput, meanings};
use crate::decl::{Decl, Guard, Name};
use crate::error::ErrorKind;
use crate::print::print;
use crate::text::{command, delimiter, math, mention};
use crate::tree::{Atom, Base, Delim, Level, Node, NodeKind, Op, Src};

/// Where a name, constant or local variable is written.
#[derive(Clone, Debug)]
pub(crate) struct Occurrence {
    /// The symbol.
    pub(crate) sym: SymbolId,
    /// The glyph, without its superscript.
    pub(crate) at: Location,
    /// The written symbol, whatever its style: its letter or Greek command and subscript (`k`, `k_{\mathrm{B}}`).
    pub(crate) glyph: String,
    /// Whether a meaning token chose its meaning.
    pub(crate) token: bool,
}

/// The occurrences of each symbol and every key in use, built once for the name checks.
struct NameIndex {
    by_sym: BTreeMap<SymbolId, Vec<usize>>,
    keys: BTreeSet<String>,
}

/// What binds a local variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BinderKind {
    /// Σ or ∏.
    Sum,
    /// ∫, ∮, ∬ or ∭.
    Integral,
    /// lim.
    Limit,
    /// ∀ or ∃.
    Quantifier,
}

/// A local variable and where its binder names it.
#[derive(Clone, Debug)]
pub(crate) struct Binding {
    pub(crate) local: SymbolId,
    pub(crate) at: Location,
    pub(crate) kind: BinderKind,
}

/// Names that look alike, each with the one it is compared as (the page features plan §1, group 3).
const LOOK_ALIKE: &[(&str, &str)] = &[
    ("\\varphi", "\\phi"),
    ("\\nu", "v"),
    ("\\varepsilon", "\\epsilon"),
    ("\\vartheta", "\\theta"),
];

/// How many fixes per row are checked by reading the row again.
const CHECKS_PER_ROW: u32 = 16;

/// Letters offered when a sum's index is renamed, in order.
const FRESH_INDEX: &[&str] = &["j", "k", "m", "n", "l", "p", "q"];
/// Letters offered when another bound variable is renamed, in order.
const FRESH_VARIABLE: &[&str] = &["t", "u", "s", "w", "v", "r"];

impl Binder {
    /// Records where a name is written: the atom's glyph without its superscript.
    pub(crate) fn occurs(&mut self, sym: SymbolId, item: &Node, a: &Atom) {
        let at = self.loc(Src::new(item.src.start, self.base_end(item, a)));
        self.occurrences.push(Occurrence {
            sym,
            at,
            glyph: glyph(a),
            token: a.meaning.is_some(),
        });
    }

    /// Records a local variable's binder (also an occurrence, so a rename reaches it).
    pub(crate) fn binds(&mut self, local: SymbolId, var: &Node, kind: BinderKind) {
        let at = self.loc(var.src);
        self.binders.push(Binding { local, at, kind });
        if let NodeKind::Atom(a) = &var.kind {
            self.occurs(local, var, a);
        }
    }

    /// The field being bound with these edits made (all in it).
    fn edited(&self, edits: &[Edit]) -> String {
        let mut out = self.text.clone();
        let mut sorted: Vec<&Edit> = edits.iter().collect();
        sorted.sort_by_key(|e| core::cmp::Reverse(e.at.start));
        for e in sorted {
            if e.at.start <= e.at.end && out.is_char_boundary(e.at.start) && out.is_char_boundary(e.at.end) {
                out.replace_range(e.at.start..e.at.end, &e.text);
            }
        }
        out
    }

    /// Whether the row reads after a fix's edits, or stops only at another unknown command (each removed in turn).
    /// Checked at most [`CHECKS_PER_ROW`] times per row, so a row of many texts stays linear; past that, no fix.
    pub(crate) fn reads_after(&mut self, edits: &[Edit]) -> bool {
        if self.checked >= CHECKS_PER_ROW {
            return false;
        }
        self.checked += 1;
        match crate::math::parse_math(&self.edited(edits)) {
            Ok(_) => true,
            Err(e) => matches!(e.kind, ErrorKind::UnknownCommand(_)),
        }
    }

    pub(crate) fn diag_at(&mut self, rule: Rule, at: Location, message: String, fixes: Vec<Fix>) {
        self.diagnostics.push(Diagnostic {
            rule,
            level: rule.level(),
            at,
            message,
            fixes,
        });
    }

    // ----- Reading errors (group 1 and 7, from part 4a's typed errors) -----

    /// A reading error as a diagnostic: the checker's structure and pasted-LaTeX rules with their fixes, else
    /// `unreadable`.
    pub(crate) fn reading_error(&mut self, kind: &ErrorKind, src: Src) {
        let message = kind.message();
        match kind {
            ErrorKind::DoubleScript('^') => {
                let fixes = self.double_script_fixes(src);
                self.diag(Rule::DoubleScript, src, "A power tower reads two ways.".into(), fixes);
            }
            ErrorKind::Unclosed(_) => {
                let end = self.text.len();
                let fixes = closer(self.source(Src::new(src.start, end)))
                    .map(|c| Fix {
                        title: format!("close it at the end with {}", delimiter(&c)),
                        edits: vec![self.insert(end, &c)],
                        ..Fix::default()
                    })
                    .filter(|f| crate::math::parse_math(&self.edited(&f.edits)).is_ok())
                    .into_iter()
                    .collect();
                let message = "The bracket opened here is never closed.".into();
                self.diag(Rule::Unclosed, src, message, fixes);
            }
            ErrorKind::EmptySlot(_) => {
                let fixes = vec![jump("go to the slot", self.loc(src))];
                self.diag(Rule::EmptySlot, src, message, fixes);
            }
            ErrorKind::ExpectedOperand { .. } => {
                let fixes = vec![jump("go to the gap", self.loc(Src::new(src.start, src.start)))];
                self.diag(Rule::DanglingOperator, src, message, fixes);
            }
            ErrorKind::UnknownCommand(_) => {
                let fix = Fix {
                    title: format!("remove {}", command(self.source(src))),
                    edits: vec![self.edit(src, " ")],
                    ..Fix::default()
                };
                let fixes = if self.reads_after(&fix.edits) {
                    vec![fix]
                } else {
                    Vec::new()
                };
                self.diag(Rule::UnknownCommand, src, message, fixes);
            }
            ErrorKind::UnsupportedEnvironment(_) => self.diag(Rule::UnknownCommand, src, message, Vec::new()),
            _ => self.diag(Rule::Unreadable, src, message, Vec::new()),
        }
    }

    /// `\text{…}` outside a subscript: an error, with "remove it", and ∧ or ∨ for the words and and or.
    pub(crate) fn text_in_math(&mut self, src: Src, text: &str) -> super::Expr {
        let mut fixes = vec![Fix {
            title: "remove it".into(),
            edits: vec![self.edit(src, " ")],
            ..Fix::default()
        }];
        let symbol = match text.trim() {
            "and" => Some(("∧", " \\land ")),
            "or" => Some(("∨", " \\lor ")),
            _ => None,
        };
        if let Some((shown, latex)) = symbol {
            fixes.push(Fix {
                title: format!("write {shown}"),
                edits: vec![self.edit(src, latex)],
                ..Fix::default()
            });
        }
        fixes.retain(|f| self.reads_after(&f.edits));
        let message = format!("Text is not read in a math row: {}.", mention(text.trim()));
        self.diag(Rule::TextInMath, src, message, fixes);
        super::Expr::new(super::ExprKind::Invalid, src)
    }

    /// An empty template slot: an error, with a jump to it.
    pub(crate) fn empty_slot(&mut self, src: Src) -> super::Expr {
        let fixes = vec![jump("go to the slot", self.loc(src))];
        self.diag(Rule::EmptySlot, src, "This slot is empty.".into(), fixes);
        super::Expr::new(super::ExprKind::Invalid, src)
    }

    /// Display commands (`\displaystyle`, the `\big` sizes, `\limits`), which arrive by paste: one hint per row,
    /// with a fix removing them all. Spacing commands are not reported (user decision 2026-12-06).
    pub(crate) fn check_formatting(&mut self) {
        let found = crate::lex::display_formatting(&self.text);
        let Some(&(start, end)) = found.first() else { return };
        let mut shown: Vec<String> = Vec::new();
        for &(s, e) in &found {
            let n = formatting_name(self.text.get(s..e).unwrap_or(""));
            if !shown.contains(&n) {
                shown.push(n);
            }
        }
        let message = format!("Display formatting, ignored when reading: {}.", shown.join(", "));
        let fix = Fix {
            title: "remove them".into(),
            edits: found.iter().map(|&(s, e)| self.edit(Src::new(s, e), " ")).collect(),
            ..Fix::default()
        };
        self.diag(Rule::FormattingOnly, Src::new(start, end), message, vec![fix]);
    }

    // ----- The row's shape (group 1) -----

    /// One walk of a math row: invisible closing fences, ambiguous bars, relation chains pointing both ways, and
    /// commas between digits outside lists.
    pub(crate) fn check_structure(&mut self, root: &Node) {
        // Each node with whether it sits inside brackets or a script, where commas separate items.
        let mut stack: Vec<(&Node, bool)> = vec![(root, false)];
        while let Some((node, listed)) = stack.pop() {
            match &node.kind {
                NodeKind::Group(g) => {
                    self.invisible_fence(node, g.open, g.close);
                    stack.push((&g.body, true));
                }
                NodeKind::Atom(a) => {
                    for s in [&a.pre_sub, &a.pre_sup, &a.sub, &a.sup].into_iter().flatten() {
                        stack.push((s, true));
                    }
                }
                NodeKind::Scripts(sc) => {
                    stack.push((&sc.base, listed));
                    for s in [&sc.sub, &sc.sup].into_iter().flatten() {
                        stack.push((s, true));
                    }
                }
                NodeKind::BigOp(b) => {
                    for s in [&b.sub, &b.sup].into_iter().flatten() {
                        stack.push((s, true));
                    }
                    stack.push((&b.body, listed));
                }
                NodeKind::Juxt(items) => {
                    self.ambiguous_bars(items);
                    stack.extend(items.iter().map(|n| (n, listed)));
                }
                NodeKind::Infix(first, rest) => {
                    if rest.iter().any(|(op, _)| op.level() == Level::Relation) {
                        self.both_ways(node, first, rest);
                    }
                    if !listed && rest.iter().all(|(op, _)| *op == Op::Comma) {
                        self.decimal_commas(first, rest);
                    }
                    stack.push((first, listed));
                    stack.extend(rest.iter().map(|(_, x)| (x, listed)));
                }
                _ => stack.extend(node.children().into_iter().map(|c| (c, listed))),
            }
        }
    }

    /// `\left( … \right.`: a warning, with the fix writing the matching fence. A system brace `\left\{ … \right.`
    /// is intended.
    fn invisible_fence(&mut self, node: &Node, open: Delim, close: Delim) {
        if close != Delim::Null || matches!(open, Delim::Null | Delim::Brace | Delim::Invisible) {
            return;
        }
        let text = self.source(node.src);
        let Some(k) = text.rfind("\\right") else { return };
        let fence = Src::new(node.src.start + k, node.src.end);
        let matching = match open {
            Delim::Paren => "\\right)",
            Delim::Bracket => "\\right]",
            Delim::Bar => "\\right|",
            Delim::DoubleBar => "\\right\\|",
            _ => "\\right\\rangle",
        };
        let fix = Fix {
            title: format!("write {}", delimiter(matching)),
            edits: vec![self.edit(fence, matching)],
            ..Fix::default()
        };
        let message = "This bracket is closed by an invisible fence; probably not intended.".into();
        self.diag(Rule::InvisibleFence, fence, message, vec![fix]);
    }

    /// |a|b|c|: |a|·b·|c| or |a·|b|·c|? An error with both, written with `\lvert` and `\rvert`.
    fn ambiguous_bars(&mut self, items: &[Node]) {
        let bars: Vec<usize> = (0..items.len()).filter(|&k| self.plain_bars(&items[k])).collect();
        for w in bars.windows(2) {
            let (p, q) = (&items[w[0]], &items[w[1]]);
            if w[1] == w[0] + 1 {
                continue;
            }
            let inner = |n: &Node| Src::new(n.src.start + 1, n.src.end - 1);
            let (a, c) = (inner(p), inner(q));
            let mid = Src::new(items[w[0] + 1].src.start, items[w[1] - 1].src.end);
            let (ta, tb, tc) = (self.source(a), self.source(mid), self.source(c));
            let titles = [
                math(&format!("|{ta}|·{tb}·|{tc}|")),
                math(&format!("|{ta}·|{tb}|·{tc}|")),
            ];
            let bar = |b: &Binder, at: usize, text: &str| b.edit(Src::new(at, at + 1), text);
            let [l, r] = ["\\lvert ", "\\rvert "];
            let fixes = vec![
                Fix {
                    title: titles[0].clone(),
                    edits: vec![
                        bar(self, p.src.start, l),
                        bar(self, p.src.end - 1, r),
                        bar(self, q.src.start, l),
                        bar(self, q.src.end - 1, r),
                    ],
                    ..Fix::default()
                },
                Fix {
                    title: titles[1].clone(),
                    edits: vec![
                        bar(self, p.src.start, l),
                        bar(self, p.src.end - 1, l),
                        bar(self, q.src.start, r),
                        bar(self, q.src.end - 1, r),
                    ],
                    ..Fix::default()
                },
            ];
            let message = "Bars written as | read two ways here.".into();
            self.diag(Rule::AmbiguousBars, p.src.cover(q.src), message, fixes);
        }
    }

    /// An absolute value written with plain `|` on both sides.
    fn plain_bars(&self, n: &Node) -> bool {
        let NodeKind::Group(g) = &n.kind else { return false };
        let t = self.source(n.src);
        g.open == Delim::Bar && g.close == Delim::Bar && t.len() >= 2 && t.starts_with('|') && t.ends_with('|')
    }

    /// 1 < x > 2: a warning; when the chain is the whole row, the fix splits it into rows that each point one way.
    fn both_ways(&mut self, node: &Node, first: &Node, rest: &[(Op, Node)]) {
        let dir = |op: &Op| match op {
            Op::Lt | Op::Le => 1i8,
            Op::Gt | Op::Ge => -1,
            _ => 0,
        };
        if !(rest.iter().any(|(op, _)| dir(op) > 0) && rest.iter().any(|(op, _)| dir(op) < 0)) {
            return;
        }
        // Segments of one direction, sharing their end operands.
        let operands: Vec<&Node> = core::iter::once(first).chain(rest.iter().map(|(_, x)| x)).collect();
        let mut cuts = vec![0usize];
        let mut current = 0i8;
        for (k, (op, _)) in rest.iter().enumerate() {
            let d = dir(op);
            if d != 0 && current != 0 && d != current {
                cuts.push(k);
                current = d;
            } else if d != 0 {
                current = d;
            }
        }
        cuts.push(rest.len());
        let segments: Vec<String> = cuts
            .windows(2)
            .map(|w| String::from(self.source(operands[w[0]].src.cover(operands[w[1]].src))))
            .collect();
        // x < −2 ∪ x > 2 reads x < (−2 ∪ x) > 2, since ∪ binds tighter: meant as "or".
        let unions: Vec<Src> = operands
            .iter()
            .filter_map(|o| match &o.kind {
                NodeKind::Infix(a, ops) if ops.iter().all(|(op, _)| *op == Op::Cup) => Some((a, ops)),
                _ => None,
            })
            .flat_map(|(a, ops)| {
                let mut at = a.src.end;
                ops.iter()
                    .map(|(_, x)| {
                        let gap = Src::new(at, x.src.start);
                        at = x.src.end;
                        gap
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        let whole = self.text.trim();
        let fixes = if !unions.is_empty() {
            vec![Fix {
                title: "write ∨ (or) for ∪".into(),
                edits: unions.iter().map(|g| self.edit(*g, " \\lor ")).collect(),
                ..Fix::default()
            }]
        } else if self.source(node.src).trim() == whole && segments.len() >= 2 {
            vec![Fix {
                title: format!(
                    "split into {}",
                    segments.iter().map(|s| math(s)).collect::<Vec<_>>().join(" and ")
                ),
                edits: vec![self.edit(node.src, &segments[0])],
                add_rows: segments[1..].iter().map(|s| RowInput::Math(s.clone())).collect(),
                ..Fix::default()
            }]
        } else {
            Vec::new()
        };
        let message = if unions.is_empty() {
            "This chain of relations points both ways.".into()
        } else {
            "This chain of relations points both ways: ∪ joins sets and binds tighter than a relation.".into()
        };
        self.diag(Rule::RelationBothWays, node.src, message, fixes);
    }

    /// x = 1,5 outside a list: 1.5 or two items? An error with both. A space after the comma marks a list, and so
    /// does a run of digit groups (0,1,2), since a number has one decimal comma.
    fn decimal_commas(&mut self, first: &Node, rest: &[(Op, Node)]) {
        let operands: Vec<&Node> = core::iter::once(first).chain(rest.iter().map(|(_, x)| x)).collect();
        let tight: Vec<bool> = operands
            .windows(2)
            .map(|w| {
                let (l, r) = (w[0].src.end, w[1].src.start);
                self.source(Src::new(l, r)) == ","
                    && self.text[..l].chars().next_back().is_some_and(|c| c.is_ascii_digit())
                    && self.text[r..].chars().next().is_some_and(|c| c.is_ascii_digit())
            })
            .collect();
        for k in 0..tight.len() {
            let alone = !(k > 0 && tight[k - 1]) && !tight.get(k + 1).copied().unwrap_or(false);
            if tight[k] && alone {
                let (l, r) = (operands[k].src.end, operands[k + 1].src.start);
                let start = self.text[..l].trim_end_matches(|c: char| c.is_ascii_digit()).len();
                let end =
                    r + self.text[r..].len() - self.text[r..].trim_start_matches(|c: char| c.is_ascii_digit()).len();
                let comma = Src::new(l, r);
                let (a, b) = (
                    String::from(self.source(Src::new(start, l))),
                    String::from(self.source(Src::new(r, end))),
                );
                let mut fixes = vec![
                    Fix {
                        title: format!("{}, one number", math(&format!("{a}.{b}"))),
                        edits: vec![self.edit(comma, ".")],
                        ..Fix::default()
                    },
                    Fix {
                        title: format!("{} and {}: two items", math(&a), math(&b)),
                        edits: vec![self.edit(comma, ", ")],
                        ..Fix::default()
                    },
                ];
                fixes.retain(|f| self.reads_after(&f.edits));
                let message = format!("{} reads two ways: one number or two items.", math(&format!("{a},{b}")));
                self.diag(Rule::DecimalComma, Src::new(start, end), message, fixes);
            }
        }
    }

    // ----- Names (group 3) -----

    /// Names across the problem: case only, look-alike glyphs, i as a Σ index beside the imaginary unit, a bound
    /// variable that is also a free name, and one letter with two meanings.
    pub(crate) fn check_names(&mut self) {
        // One index of the occurrences and keys, so each check stays linear in the problem's size.
        let mut by_sym: BTreeMap<SymbolId, Vec<usize>> = BTreeMap::new();
        for (k, o) in self.occurrences.iter().enumerate() {
            by_sym.entry(o.sym).or_default().push(k);
        }
        let keys = self.table.symbols.iter().map(|s| s.key.clone()).collect();
        let idx = NameIndex { by_sym, keys };
        self.case_only(&idx);
        self.look_alike(&idx);
        self.bound_names(&idx);
        self.two_meanings();
    }

    /// Where a symbol is first written: its declaration, else its first occurrence.
    fn first_at(&self, sym: SymbolId, idx: &NameIndex) -> Option<Location> {
        self.decl_at
            .iter()
            .find(|(id, _)| *id == sym)
            .map(|(_, at)| *at)
            .or_else(|| {
                idx.by_sym
                    .get(&sym)
                    .and_then(|ks| ks.first())
                    .map(|&k| self.occurrences[k].at)
            })
    }

    /// The user's names that are written somewhere.
    fn written_names(&self, idx: &NameIndex) -> Vec<SymbolId> {
        (0..self.table.symbols.len() as u32)
            .map(SymbolId)
            .filter(|id| user_name(self.table.get(*id)) && self.first_at(*id, idx).is_some())
            .collect()
    }

    /// x and X: a warning, with a jump to the other.
    fn case_only(&mut self, idx: &NameIndex) {
        let names = self.written_names(idx);
        let mut groups: BTreeMap<String, Vec<SymbolId>> = BTreeMap::new();
        for id in names {
            let k = &self.table.get(id).key;
            if !k.contains('\\') && k.chars().any(|c| c.is_ascii_alphabetic()) {
                groups.entry(k.to_ascii_lowercase()).or_default().push(id);
            }
        }
        for ids in groups.into_values().filter(|g| g.len() >= 2) {
            let (a, b) = (ids[0], ids[1]);
            let (Some(at_a), Some(at_b)) = (self.first_at(a, idx), self.first_at(b, idx)) else {
                continue;
            };
            let (da, db) = (self.table.get(a).display.clone(), self.table.get(b).display.clone());
            let message = format!("{} and {} differ only in case.", math(&da), math(&db));
            self.diag_at(
                Rule::CaseOnly,
                at_b,
                message,
                vec![jump(&format!("go to {}", math(&da)), at_a)],
            );
        }
    }

    /// φ and ϕ: a warning, with a fix merging each into the other (where that declares no name twice).
    fn look_alike(&mut self, idx: &NameIndex) {
        let names = self.written_names(idx);
        let mut groups: BTreeMap<String, Vec<SymbolId>> = BTreeMap::new();
        for id in names {
            let mut skeleton = self.table.get(id).key.clone();
            for (alike, like) in LOOK_ALIKE {
                skeleton = skeleton
                    .split(' ')
                    .map(|p| match p.strip_prefix(alike) {
                        Some(rest) if !rest.starts_with(|c: char| c.is_ascii_alphabetic()) => format!("{like}{rest}"),
                        _ => String::from(p),
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
            }
            groups.entry(skeleton).or_default().push(id);
        }
        for ids in groups.into_values().filter(|g| g.len() >= 2) {
            let (a, b) = (ids[0], ids[1]);
            let Some(at) = self.first_at(b, idx) else { continue };
            let (da, db) = (self.table.get(a).display.clone(), self.table.get(b).display.clone());
            let mut fixes = Vec::new();
            for (from, to, shown) in [(b, a, &da), (a, b, &db)] {
                let declared = |s: SymbolId| self.decl_at.iter().any(|(id, _)| *id == s);
                if declared(from) && declared(to) {
                    continue;
                }
                let mut edits = self.rename(from, shown, idx);
                edits.extend(self.decl_at.iter().filter(|(id, _)| *id == from).map(|(_, at)| Edit {
                    at: *at,
                    text: shown.clone(),
                }));
                fixes.push(Fix {
                    title: format!("merge into {}", math(shown)),
                    edits,
                    ..Fix::default()
                });
            }
            let message = format!("{} and {} look alike but are different names.", math(&da), math(&db));
            self.diag_at(Rule::LookAlike, at, message, fixes);
        }
    }

    /// Edits renaming every math-row occurrence of a symbol.
    fn rename(&self, sym: SymbolId, to: &str, idx: &NameIndex) -> Vec<Edit> {
        idx.by_sym
            .get(&sym)
            .map(|ks| {
                ks.iter()
                    .map(|&k| Edit {
                        at: self.occurrences[k].at,
                        text: to.into(),
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// A letter no symbol of the problem uses.
    fn fresh(kind: BinderKind, idx: &NameIndex) -> Option<&'static str> {
        let letters = if kind == BinderKind::Sum {
            FRESH_INDEX
        } else {
            FRESH_VARIABLE
        };
        letters.iter().copied().find(|c| !idx.keys.contains(*c))
    }

    /// i as a Σ or ∏ index while i is the imaginary unit elsewhere (a hint), and a bound variable that is also a
    /// free name (a warning); each fix renames the bound variable.
    fn bound_names(&mut self, idx: &NameIndex) {
        let imaginary = self
            .table
            .global("#imaginary-i")
            .is_some_and(|id| self.table.uses[id.0 as usize] > 0);
        // A function's arguments and a sequence's index are its own bound names, not free ones.
        let own: BTreeSet<SymbolId> = self.table.symbols.iter().flat_map(|s| s.vars.iter().copied()).collect();
        for k in 0..self.binders.len() {
            let Binding { local, at, kind } = self.binders[k].clone();
            let key = self.table.get(local).key.clone();
            let display = self.table.get(local).display.clone();
            let free = self.table.global(&key).filter(|g| {
                let s = self.table.get(*g);
                user_name(s) && s.kind != SymKind::Independent && !own.contains(g) && self.first_at(*g, idx).is_some()
            });
            let (rule, message) = if kind == BinderKind::Sum && key == "i" && imaginary {
                (
                    Rule::IndexI,
                    format!("Inside this sum, {} is the index, not the imaginary unit.", math("i")),
                )
            } else if free.is_some() {
                let message = format!(
                    "{} is bound here and is also a name elsewhere in the problem.",
                    math(&display)
                );
                (Rule::BoundAndFree, message)
            } else {
                continue;
            };
            let fixes = Self::fresh(kind, idx)
                .map(|c| Fix {
                    title: format!("rename the bound {} to {}", math(&display), math(c)),
                    edits: self.rename(local, c, idx),
                    ..Fix::default()
                })
                .into_iter()
                .collect();
            self.diag_at(rule, at, message, fixes);
        }
    }

    /// One letter with two meanings, one of them chosen in a token (a hint); for a constant with a symbol of its
    /// own, the fix writes it (k_B).
    fn two_meanings(&mut self) {
        let mut groups: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for (k, o) in self.occurrences.iter().enumerate() {
            groups.entry(o.glyph.as_str()).or_default().push(k);
        }
        let mut found: Vec<(Location, String, Vec<Fix>)> = Vec::new();
        for (glyph, ks) in groups {
            let Some(&t) = ks.iter().find(|&&k| self.occurrences[k].token) else {
                continue;
            };
            let token = &self.occurrences[t];
            let Some(&other) = ks.iter().find(|&&k| self.occurrences[k].sym != token.sym) else {
                continue;
            };
            let row = self.occurrences[other].at.row + 1;
            let message = format!("{} has two meanings in this problem (row {row}).", math(glyph));
            let own = match self.table.get(token.sym).kind {
                SymKind::Constant(id) => meanings::by_id(id).filter(|m| m.symbol != glyph && !m.symbol.is_empty()),
                _ => None,
            };
            let fixes = own
                .map(|m| Fix {
                    title: format!("write it as {}", math(m.symbol)),
                    edits: vec![Edit {
                        at: token.at,
                        text: format!("\\htmlData{{sym={}}}{{{}}}", m.id, m.symbol),
                    }],
                    ..Fix::default()
                })
                .into_iter()
                .collect();
            found.push((token.at, message, fixes));
        }
        for (at, message, fixes) in found {
            self.diag_at(Rule::TwoMeanings, at, message, fixes);
        }
    }

    // ----- The problem as a whole (group 5) -----

    /// Duplicate math rows (a warning) and rows repeating a declaration's guard or `where` relation (a hint); each
    /// fix removes the row.
    pub(crate) fn check_rows(&mut self, math: &[(usize, &Node)], decls: &[Option<&Decl>], rows: &[RowInput]) {
        let mut guards: BTreeMap<String, usize> = BTreeMap::new();
        for (row, d) in decls.iter().enumerate() {
            let Some(Decl::Symbols {
                names,
                guards: gs,
                conditions,
                ..
            }) = d
            else {
                continue;
            };
            for name in names {
                for g in gs {
                    if let Guard::Cmp(op, value) = g {
                        let rel = Node::new(NodeKind::Infix(
                            alloc::boxed::Box::new(name_node(name)),
                            vec![(op.clone(), value.clone())],
                        ));
                        guards.entry(print(&rel)).or_insert(row);
                    }
                }
            }
            for c in conditions {
                guards.entry(print(c)).or_insert(row);
            }
        }
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for &(row, node) in math {
            let RowInput::Math(text) = &rows[row] else { continue };
            let printed = print(node);
            let at = Location {
                row,
                field: Field::Main,
                start: 0,
                end: text.len(),
            };
            let remove = Fix {
                title: "remove this row".into(),
                remove_rows: vec![row],
                ..Fix::default()
            };
            if let Some(&first) = seen.get(&printed) {
                let message = format!("This row repeats row {}.", first + 1);
                self.diag_at(Rule::DuplicateRow, at, message, vec![remove]);
                continue;
            }
            if let Some(&d) = guards.get(&printed) {
                let message = format!("This row repeats a condition of row {}.", d + 1);
                self.diag_at(Rule::RepeatedGuard, at, message, vec![remove]);
            }
            seen.insert(printed, row);
        }
    }
}

/// Whether a symbol is the user's name (not a built-in, constant or local variable).
fn user_name(s: &Symbol) -> bool {
    !s.key.starts_with('#')
        && matches!(
            s.kind,
            SymKind::Var
                | SymKind::Param
                | SymKind::Index(_)
                | SymKind::Let { .. }
                | SymKind::Function { .. }
                | SymKind::Sequence
                | SymKind::Matrix
                | SymKind::Field { .. }
                | SymKind::Independent
                | SymKind::Free
        )
}

/// The written symbol of an atom, whatever its style: its glyph and subscript.
fn glyph(a: &Atom) -> String {
    let mut out = match &a.base {
        Base::Letter(c) => String::from(*c),
        Base::Greek(g) | Base::Symbol(g) => format!("\\{g}"),
        Base::Word(w) => w.clone(),
    };
    if let Some(sub) = &a.sub {
        out.push_str("_{");
        out.push_str(&print(sub));
        out.push('}');
    }
    out
}

/// A declared name as a node.
fn name_node(name: &Name) -> Node {
    match name.parts.as_slice() {
        [a] => Node::new(NodeKind::Atom(a.clone())),
        parts => Node::new(NodeKind::Juxt(
            parts.iter().map(|a| Node::new(NodeKind::Atom(a.clone()))).collect(),
        )),
    }
}

/// The fence that closes an opening one, from the source at the opening: `(` → `)`, `\left[` → `\right]`.
fn closer(src: &str) -> Option<String> {
    let (sized, rest) = match src.strip_prefix("\\left") {
        Some(r) => (true, r.trim_start()),
        None => (false, src),
    };
    const PAIRS: &[(&str, &str)] = &[
        ("\\{", "\\}"),
        ("\\lbrace", "\\rbrace"),
        ("\\langle", "\\rangle"),
        ("\\lvert", "\\rvert"),
        ("\\lVert", "\\rVert"),
        ("\\lbrack", "\\rbrack"),
        ("\\|", "\\|"),
        ("(", ")"),
        ("[", "]"),
        ("|", "|"),
        (".", "."),
        ("{", "}"),
    ];
    let close = PAIRS.iter().find(|(o, _)| rest.starts_with(o))?.1;
    match (sized, close) {
        (true, "}") => None,
        (false, ".") => None,
        (true, c) => Some(format!("\\right{c}")),
        (false, c) => Some(String::from(c)),
    }
}

/// A display command in a message, in words (spacing commands are never reported: the page's editor writes them).
fn formatting_name(written: &str) -> String {
    let name = written.trim_end().trim_start_matches('\\');
    match name {
        "displaystyle" => "display style".into(),
        "textstyle" => "text style".into(),
        "limits" | "nolimits" => "limits placement".into(),
        _ if name.starts_with("big") || name.starts_with("Big") => "a bracket size".into(),
        _ => command(written.trim_end()),
    }
}
