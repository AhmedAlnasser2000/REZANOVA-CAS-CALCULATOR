// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Declaration rows: pass 1 registers their names (redeclarations, collisions, shadowing); pass 2 binds `let`
//! values (checked acyclic), guards (checked constant) and `where` clauses; unused declarations are reported last.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

use super::expr::{Expr, ExprKind};
use super::names::{Split, atom_parts, key, split};
use super::registry::{self, Written};
use super::rules::{Edit, Field, Fix, Location, Rule, jump};
use super::symbols::{BoundGuard, Origin, SymKind, Symbol, SymbolId};
use super::{Binder, RowInput};
use crate::decl::{Decl, Guard, Keyword, Name};
use crate::print::op_latex;
use crate::text::math;
use crate::tree::{Level, Src};

/// A `let` row, for the cycle check: its row, symbol, name, parameters' count, and the symbols its value refers to.
pub(crate) struct LetRow {
    pub(crate) row: usize,
    pub(crate) id: SymbolId,
    pub(crate) name: Name,
    pub(crate) arity: usize,
    pub(crate) refs: Vec<SymbolId>,
}

/// A declared name's parts.
pub(crate) fn name_parts(name: &Name) -> Vec<String> {
    name.parts.iter().filter_map(atom_parts).flatten().collect()
}

/// What a declared name hides: e, i, π, a built-in's word typed as letters, or Γ and ζ.
pub(crate) fn shadows(parts: &[String]) -> Option<String> {
    match parts {
        [p] if p == "e" => return Some(format!("Euler's number {}", crate::text::math("e"))),
        [p] if p == "i" => return Some(format!("the imaginary unit {}", crate::text::math("i"))),
        [p] if p == "\\pi" => return Some(crate::text::math("\\pi")),
        _ => {}
    }
    let joined: String = parts.concat();
    registry::BUILTINS.iter().find_map(|b| match b.written {
        Written::Word(w) if parts.len() > 1 && w == joined => Some(format!("the built-in function {w}")),
        Written::Greek(g) if parts.len() == 1 && parts[0] == format!("\\{g}") => {
            Some(format!("the built-in function {} before brackets", b.name))
        }
        _ => None,
    })
}

/// The symbols a bound expression refers to (applications and entries included).
fn refs(e: &Expr, out: &mut Vec<SymbolId>) {
    match &e.kind {
        ExprKind::Sym(id) => out.push(*id),
        ExprKind::Apply { head, args, slots } => {
            out.push(*head);
            args.iter().for_each(|x| refs(x, out));
            slots.iter().for_each(|(_, x)| refs(x, out));
        }
        ExprKind::Entry { head, index } => {
            out.push(*head);
            index.iter().for_each(|x| refs(x, out));
        }
        ExprKind::Product(xs) => xs.iter().for_each(|x| refs(x, out)),
        ExprKind::Infix(first, rest) => {
            refs(first, out);
            rest.iter().for_each(|(_, x)| refs(x, out));
        }
        ExprKind::Power(a, b)
        | ExprKind::Frac(a, b)
        | ExprKind::Binom(a, b)
        | ExprKind::Interval { lo: a, hi: b, .. }
        | ExprKind::Restricted(a, _, b) => {
            refs(a, out);
            refs(b, out);
        }
        ExprKind::Root { index, body } => {
            index.iter().for_each(|x| refs(x, out));
            refs(body, out);
        }
        ExprKind::Prefix(_, x)
        | ExprKind::Postfix(_, x)
        | ExprKind::Group { body: x, .. }
        | ExprKind::Abs(x)
        | ExprKind::Norm(x)
        | ExprKind::Accent(_, x)
        | ExprKind::OneSided(x, _) => refs(x, out),
        ExprKind::BigOp { lower, upper, body, .. } => {
            lower.iter().chain(upper.iter()).for_each(|x| refs(x, out));
            refs(body, out);
        }
        ExprKind::Quant { condition, body, .. } => {
            condition.iter().for_each(|x| refs(x, out));
            refs(body, out);
        }
        ExprKind::Derivative {
            head,
            slots,
            order,
            args,
        } => {
            out.push(*head);
            slots.iter().for_each(|(_, x)| refs(x, out));
            refs(order, out);
            args.iter().for_each(|x| refs(x, out));
        }
        ExprKind::Diff { body, wrt } => {
            out.extend(wrt.iter().map(|(v, _)| *v));
            refs(body, out);
        }
        ExprKind::Differential(v) => out.push(*v),
        ExprKind::FracDeriv {
            lower,
            var,
            order,
            body,
            ..
        } => {
            lower.iter().for_each(|x| refs(x, out));
            out.extend(var.iter().copied());
            refs(order, out);
            refs(body, out);
        }
        ExprKind::Nabla { body, .. } => body.iter().for_each(|x| refs(x, out)),
        ExprKind::Number(_) | ExprKind::Dms(_) | ExprKind::Unit(_) | ExprKind::Invalid => {}
    }
}

/// Where an operator before `before` starts in `text`: one character (`>`), or a command (`\ge`).
fn op_start(text: &str, before: usize) -> usize {
    let head = text.get(..before).unwrap_or("").trim_end();
    match head.chars().next_back() {
        Some(c) if !c.is_ascii_alphabetic() => head.len() - c.len_utf8(),
        _ => head.rfind('\\').unwrap_or(head.len()),
    }
}

impl Binder {
    fn name_loc(&self, row: usize, name: &Name) -> Location {
        Location {
            row,
            field: Field::Main,
            start: name.src.start,
            end: name.src.end,
        }
    }

    /// Pass 1: registers one declaration row's names.
    pub(crate) fn declare(&mut self, d: &Decl) -> Vec<SymbolId> {
        let (names, kind): (Vec<&Name>, SymKind) = match d {
            Decl::Constant {
                name,
                meaning,
                meaning_src,
            } => return self.declare_constant(name, meaning, *meaning_src),
            Decl::Let { name, params, .. } => (vec![name], SymKind::Let { arity: params.len() }),
            Decl::Symbols {
                keyword: Keyword::Var,
                names,
                ..
            } => (names.iter().collect(), SymKind::Var),
            Decl::Symbols { names, .. } => (names.iter().collect(), SymKind::Param),
            Decl::Function {
                keyword: Keyword::Field,
                name,
                args,
                ..
            } => (vec![name], SymKind::Field { arity: args.len() }),
            Decl::Function { name, args, .. } => (vec![name], SymKind::Function { arity: args.len() }),
            Decl::Sequence { name, .. } => (vec![name], SymKind::Sequence),
            Decl::Index { names, domain } => (names.iter().collect(), SymKind::Index(*domain)),
            Decl::Matrix { names, .. } => (names.iter().collect(), SymKind::Matrix),
        };
        let target = matches!(
            kind,
            SymKind::Var | SymKind::Function { .. } | SymKind::Sequence | SymKind::Matrix | SymKind::Field { .. }
        );
        let mut ids = Vec::new();
        for name in names {
            let parts = name_parts(name);
            let k = key(&parts);
            if let Some(other) = self.table.global(&k)
                && let Some(&(_, at)) = self.decl_at.iter().find(|(id, _)| *id == other)
            {
                let message = format!(
                    "{} is declared in rows {} and {}.",
                    math(&name.latex()),
                    at.row + 1,
                    self.row + 1
                );
                self.diag(
                    Rule::Redeclared,
                    name.src,
                    message,
                    vec![jump("go to the first declaration", at)],
                );
                continue;
            }
            if let Some(what) = shadows(&parts) {
                let message = format!("{} hides {what} in every row.", math(&name.latex()));
                self.diag(Rule::Shadowing, name.src, message, Vec::new());
            }
            let origin = Origin::Declared { row: self.row };
            let sym = Symbol {
                key: k,
                display: name.latex(),
                kind: kind.clone(),
                origin,
                target,
                guards: Vec::new(),
                vars: Vec::new(),
            };
            let id = self.table.add_global(sym);
            let at = self.name_loc(self.row, name);
            self.decl_at.push((id, at));
            if parts.len() > 1 {
                self.multi_names.push(parts);
            }
            ids.push(id);
        }
        ids
    }

    /// After pass 1: a function's or field's arguments and a sequence's index become its variables. A name declared
    /// elsewhere (`var t`) is used as it is; otherwise it becomes an independent variable (or an index), never a
    /// target, so `t` in `function y(t)` is not a free name.
    pub(crate) fn declare_vars(&mut self, d: &Decl, ids: &[SymbolId]) {
        let (args, kind): (Vec<&Name>, SymKind) = match d {
            Decl::Function { args, .. } => (args.iter().collect(), SymKind::Independent),
            Decl::Sequence {
                index, index_domain, ..
            } => (vec![index], SymKind::Index(*index_domain)),
            _ => return,
        };
        let Some(&fid) = ids.first() else { return };
        let mut vars = Vec::new();
        for arg in args {
            let k = key(&name_parts(arg));
            let id = match self.table.global(&k) {
                Some(id) => id,
                None => self.table.add_global(Symbol::new(
                    k,
                    arg.latex(),
                    kind.clone(),
                    Origin::Declared { row: self.row },
                )),
            };
            vars.push(id);
        }
        self.table.get_mut(fid).vars = vars;
        if let Decl::Sequence { .. } = d {
            self.seq_decls.push((fid, self.row, d.clone()));
        }
    }

    /// A multi-part name that reads as other declared names (`param mass, m, a, s`).
    pub(crate) fn check_collisions(&mut self, decls: &[Option<&Decl>], rows: &[RowInput]) {
        for (row, d) in decls.iter().enumerate() {
            let (Some(d), RowInput::Decl { main, .. }) = (d, &rows[row]) else {
                continue;
            };
            self.at(row, Field::Main, main);
            for name in decl_names(d) {
                let parts = name_parts(name);
                if parts.len() < 2 {
                    continue;
                }
                let others: Vec<Vec<String>> = self.multi_names.iter().filter(|n| **n != parts).cloned().collect();
                let table = &self.table;
                let segments = match split(&parts, &others, &|p| table.declared(p)) {
                    Some(Split::One(s) | Split::Ambiguous(s, _)) => s,
                    None => continue,
                };
                let shown: Vec<String> = segments
                    .iter()
                    .map(|s| parts[s.start..s.start + s.len].concat())
                    .collect();
                let mut distinct: Vec<&String> = Vec::new();
                for s in &shown {
                    if !distinct.contains(&s) {
                        distinct.push(s);
                    }
                }
                let fixes = distinct
                    .iter()
                    .filter_map(|s| {
                        let keyed: Vec<String> = segments
                            .iter()
                            .find(|g| parts[g.start..g.start + g.len].concat() == **s)
                            .map(|g| parts[g.start..g.start + g.len].to_vec())?;
                        let id = self.table.global(&key(&keyed))?;
                        let at = self.decl_at.iter().find(|(i, _)| *i == id)?.1;
                        Some(jump(&format!("go to the declaration of {}", math(s)), at))
                    })
                    .collect();
                let message = format!(
                    "{} also reads as {} from declared names; rename one of them.",
                    math(&name.latex()),
                    math(&shown.join("·"))
                );
                self.diag(Rule::NameCollision, name.src, message, fixes);
            }
        }
    }

    /// Pass 2: a declaration row's guards, `where` conditions and `let` value.
    pub(crate) fn bind_decl(
        &mut self,
        row: usize,
        d: &Decl,
        ids: &[SymbolId],
        input: &RowInput,
        lets: &mut Vec<LetRow>,
    ) -> (Option<Expr>, Vec<Expr>) {
        let RowInput::Decl { main, where_field, .. } = input else {
            return (None, Vec::new());
        };
        self.at(row, Field::Main, main);
        match d {
            Decl::Let { name, params, value } => {
                let mut marks = Vec::new();
                for p in params {
                    let (_, mark) = self.table.push_local(key(&name_parts(p)), p.latex(), row);
                    marks.push(mark);
                }
                self.arguments(value);
                let bound = self.bind(value);
                if let Some(&mark) = marks.first() {
                    self.table.pop_locals(mark);
                }
                if let Some(&id) = ids.first() {
                    let mut r = Vec::new();
                    refs(&bound, &mut r);
                    lets.push(LetRow {
                        row,
                        id,
                        name: name.clone(),
                        arity: params.len(),
                        refs: r,
                    });
                }
                (Some(bound), Vec::new())
            }
            Decl::Symbols {
                names,
                guards,
                conditions,
                annotation_src,
                ..
            } => {
                if let Some(src) = annotation_src {
                    self.units_not_yet(*src, true);
                }
                let mut bound_guards = Vec::new();
                let mut moved = Vec::new();
                for g in guards {
                    match g {
                        Guard::In(domain) => bound_guards.push(BoundGuard::In(domain.scalar)),
                        Guard::Cmp(op, rhs) => {
                            self.arguments(rhs);
                            let e = self.bind(rhs);
                            if self.is_constant(&e) {
                                bound_guards.push(BoundGuard::Cmp(op.clone(), e));
                            } else {
                                moved.push((op, rhs.src));
                            }
                        }
                    }
                }
                for &id in ids {
                    self.table.get_mut(id).guards = bound_guards.clone();
                }
                if !moved.is_empty() {
                    self.guard_fix(row, names, &moved, where_field.as_deref());
                }
                self.at(row, Field::Where, where_field.as_deref().unwrap_or(""));
                let mut lowered = Vec::new();
                for c in conditions {
                    self.arguments(c);
                    let e = self.bind(c);
                    lower(e, &mut lowered);
                }
                (None, lowered)
            }
            Decl::Matrix { rows: r, cols: c, .. } => {
                // The shape's names are uses; the shape itself stays in the declaration.
                self.bind(r);
                self.bind(c);
                (None, Vec::new())
            }
            _ => (None, Vec::new()),
        }
    }

    /// Guards whose right sides are not constant: an error with the fix that moves them into `where`.
    fn guard_fix(&mut self, row: usize, names: &[Name], moved: &[(&crate::tree::Op, Src)], where_field: Option<&str>) {
        let mut edits = Vec::new();
        let mut conditions = Vec::new();
        for (op, rhs) in moved {
            let start = op_start(&self.text, rhs.start);
            edits.push(Edit {
                at: self.loc(Src::new(start, rhs.end)),
                text: String::new(),
            });
            for n in names {
                conditions.push(format!("{}{}{}", n.latex(), op_latex(op), self.source(*rhs)));
            }
        }
        let existing = where_field.unwrap_or("");
        let mut text = conditions.join(",");
        if !existing.trim().is_empty() {
            text.insert(0, ',');
        }
        let end = existing.len();
        edits.push(Edit {
            at: Location {
                row,
                field: Field::Where,
                start: end,
                end,
            },
            text,
        });
        let fix = Fix {
            title: "move into where".into(),
            edits,
            ..Fix::default()
        };
        let (_, first) = moved[0];
        let src = Src::new(op_start(&self.text, first.start), first.end);
        let message = "A guard compares with a constant; a relation between names goes in where.".into();
        self.diag(Rule::GuardNotConstant, src, message, vec![fix]);
    }

    /// Whether a bound expression is constant: numbers, constants, units and `let` values without parameters.
    fn is_constant(&self, e: &Expr) -> bool {
        let mut r = Vec::new();
        refs(e, &mut r);
        r.iter().all(|id| {
            matches!(
                self.table.get(*id).kind,
                SymKind::Constant(_) | SymKind::Builtin(_) | SymKind::Let { arity: 0 }
            )
        })
    }

    /// A `let` whose value refers to itself, directly or through other `let` rows.
    pub(crate) fn check_let_cycles(&mut self, lets: &[LetRow], rows: &[RowInput]) {
        for l in lets {
            let mut seen: Vec<SymbolId> = Vec::new();
            let mut todo: Vec<SymbolId> = l.refs.clone();
            let mut cyclic = false;
            while let Some(id) = todo.pop() {
                if id == l.id {
                    cyclic = true;
                    break;
                }
                if seen.contains(&id) {
                    continue;
                }
                seen.push(id);
                if let Some(other) = lets.iter().find(|o| o.id == id) {
                    todo.extend(other.refs.iter().copied());
                }
            }
            if !cyclic {
                continue;
            }
            let RowInput::Decl { main, .. } = &rows[l.row] else {
                continue;
            };
            self.at(l.row, Field::Main, main);
            let n = l.name.latex();
            let params: Vec<String> = match l.arity {
                0 => Vec::new(),
                1 => vec![String::from("x")],
                a => (1..=a).map(|i| format!("x_{{{i}}}")).collect(),
            };
            let mut heads: Vec<(&str, String)> = match l.arity {
                0 => vec![("var", n.clone())],
                _ => vec![("function", format!("{n}({})", params.join(",")))],
            };
            if l.arity == 1 {
                heads.push(("sequence", format!("{n}(n)")));
            }
            let fixes = heads
                .into_iter()
                .map(|(kw, head)| Fix {
                    title: format!("declare {kw} {} and write an equation row", math(&head)),
                    remove_rows: vec![l.row],
                    add_rows: vec![
                        RowInput::Decl {
                            keyword: kw.into(),
                            main: head,
                            where_field: None,
                            meaning: None,
                        },
                        RowInput::Math(main.clone()),
                    ],
                    ..Fix::default()
                })
                .collect();
            let message = format!(
                "The value of {} refers to {}; a let is a known definition, not an equation.",
                math(&n),
                math(&n)
            );
            self.diag(Rule::RecursiveLet, l.name.src, message, fixes);
        }
    }

    /// Declarations used nowhere: a warning with the fix that removes the name.
    pub(crate) fn check_unused(&mut self, decls: &[Option<&Decl>], declared: &[Vec<SymbolId>], rows: &[RowInput]) {
        for (row, d) in decls.iter().enumerate() {
            let (Some(d), RowInput::Decl { main, .. }) = (d, &rows[row]) else {
                continue;
            };
            self.at(row, Field::Main, main);
            let names = decl_names(d);
            for &id in &declared[row] {
                if self.table.uses[id.0 as usize] > 0 {
                    continue;
                }
                let Some(i) = names.iter().position(|n| key(&name_parts(n)) == self.table.get(id).key) else {
                    continue;
                };
                let fix = if names.len() == 1 {
                    Fix {
                        title: "remove this row".into(),
                        remove_rows: vec![row],
                        ..Fix::default()
                    }
                } else {
                    let range = if i + 1 < names.len() {
                        Src::new(names[i].src.start, names[i + 1].src.start)
                    } else {
                        Src::new(names[i - 1].src.end, names[i].src.end)
                    };
                    let title = format!("remove {}", math(&names[i].latex()));
                    Fix {
                        title,
                        edits: vec![Edit {
                            at: self.loc(range),
                            text: String::new(),
                        }],
                        ..Fix::default()
                    }
                };
                let mut message = format!("{} is declared but not used.", math(&names[i].latex()));
                let mut fixes = self.near_spellings(&name_parts(names[i]), &names[i].latex(), &mut message);
                fixes.push(fix);
                self.diag(Rule::Unused, names[i].src, message, fixes);
            }
        }
    }
}

impl Binder {
    /// The typo fix on an unused declaration (user decision, 2026-12-03): a run of letters read as a product that is
    /// one letter from the declared name (added, dropped, changed, or two swapped): "make it mass", first, with the
    /// message naming the row. Names of one letter never match.
    fn near_spellings(&self, parts: &[String], latex: &str, message: &mut String) -> Vec<Fix> {
        if parts.len() < 2 {
            return Vec::new();
        }
        let near: Vec<&(Vec<String>, Location)> = self.runs.iter().filter(|(run, _)| one_apart(run, parts)).collect();
        if let Some((run, at)) = near.first() {
            message.push_str(&format!(
                " Row {} has {}, one letter away.",
                at.row + 1,
                math(&run.concat())
            ));
        }
        near.iter()
            .take(3)
            .map(|(_, at)| Fix {
                title: format!("make it {} (row {})", math(latex), at.row + 1),
                edits: vec![Edit {
                    at: *at,
                    text: format!("{latex} "),
                }],
                ..Fix::default()
            })
            .collect()
    }
}

/// Whether two spellings are one edit apart: a part added, dropped or changed, or two adjacent parts swapped.
fn one_apart(a: &[String], b: &[String]) -> bool {
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    match long.len() - short.len() {
        0 => {
            let diff: Vec<usize> = (0..a.len()).filter(|&k| a[k] != b[k]).collect();
            match diff.as_slice() {
                [_] => true,
                [x, y] => *y == x + 1 && a[*x] == b[*y] && a[*y] == b[*x],
                _ => false,
            }
        }
        1 => {
            let k = (0..short.len()).find(|&k| short[k] != long[k]).unwrap_or(short.len());
            short[k..] == long[k + 1..]
        }
        _ => false,
    }
}

/// A `where` condition lowered like math rows: a chain of relations (0 < a < b) becomes one condition per relation.
fn lower(e: Expr, out: &mut Vec<Expr>) {
    match e.kind {
        ExprKind::Infix(first, rest) if rest.len() > 1 && rest.iter().all(|(op, _)| op.level() == Level::Relation) => {
            let mut lhs = *first;
            for (op, rhs) in rest {
                let src = lhs.src.cover(rhs.src);
                let pair = ExprKind::Infix(Box::new(lhs), vec![(op, rhs.clone())]);
                out.push(Expr::new(pair, src));
                lhs = rhs;
            }
        }
        kind => out.push(Expr::new(kind, e.src)),
    }
}

/// The names a declaration declares.
pub(crate) fn decl_names(d: &Decl) -> Vec<&Name> {
    match d {
        Decl::Let { name, .. }
        | Decl::Function { name, .. }
        | Decl::Sequence { name, .. }
        | Decl::Constant { name, .. } => vec![name],
        Decl::Symbols { names, .. } | Decl::Index { names, .. } | Decl::Matrix { names, .. } => names.iter().collect(),
    }
}
