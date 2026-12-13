// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `constant` rows (W0A-8 CONSTANT1; user decisions 2026-12-03, after an outside review): a name for a constant of
//! the meaning registry in the whole problem.
//!
//! - Any name may take any mathematical or physical constant (never infinity, a number set or a plain name). The
//!   constant's conventional symbols only order the suggestions and decide a quiet note on an unusual pair.
//! - The name becomes another key of the constant's one symbol, so a token for the same constant is the same object;
//!   the symbol shows the declared name.
//! - Precedence: a token on one occurrence, then the row, then the default. An upright `\mathrm{e}` is always
//!   Euler's number.
//! - Checks: one constant under two names (two rows, a row and a token, a row and a default), and a plain e
//!   declared as something else raised to a power whose exponent holds a letter (e^{eV/(kT)}, never e²).

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};

use super::decls::name_parts;
use super::meanings::{self, Meaning, MeaningKind};
use super::names::key;
use super::rules::{Edit, Field, Fix, Location, Rule, declare as declare_fix};
use super::symbols::{Origin, SymKind, SymbolId};
use super::{Binder, RowInput};
use crate::decl::Name;
use crate::text::{math, mention};
use crate::tree::{Base, Node, NodeKind, Src};

/// The token writing a meaning on one glyph: Euler's number and the imaginary unit are their upright letters
/// (spec §11), every other meaning `\htmlData{sym=<id>}{<glyph>}`.
pub(crate) fn meaning_token(id: &str, glyph: &str) -> String {
    match (id, glyph) {
        ("euler-e", "e") => "\\mathrm{e}".into(),
        ("imaginary-i", "i") => "\\mathrm{i}".into(),
        _ => format!("\\htmlData{{sym={id}}}{{{glyph}}}"),
    }
}

/// The default meaning of a one-symbol name, if it has one (e, i, π).
fn default_of(parts: &[String]) -> Option<&'static Meaning> {
    match parts {
        [p] if p == "e" => meanings::by_id("euler-e"),
        [p] if p == "i" => meanings::by_id("imaginary-i"),
        [p] if p == "\\pi" => meanings::by_id("pi"),
        _ => None,
    }
}

/// Whether a subtree mentions a letter (a Latin or Greek letter, or a word), with its own stack.
pub(crate) fn mentions_letter(root: &Node) -> bool {
    let mut stack = vec![root];
    while let Some(n) = stack.pop() {
        if let NodeKind::Atom(a) = &n.kind
            && matches!(a.base, Base::Letter(_) | Base::Greek(_) | Base::Word(_))
        {
            return true;
        }
        stack.extend(n.children());
    }
    false
}

/// A conventional symbol's plain form (`q_e`, `k_B`) as LaTeX for a row (`q_{e}`, `k_{B}`).
fn plain_latex(plain: &str) -> String {
    match plain.split_once('_') {
        Some((base, sub)) => format!("{base}_{{{sub}}}"),
        None => plain.into(),
    }
}

impl Binder {
    /// Pass 1 for a `constant` row: checks the meaning, then makes the name a key of the constant's symbol.
    pub(crate) fn declare_constant(&mut self, name: &Name, written: &str, src: Src) -> Vec<SymbolId> {
        let row = self.row;
        let at_meaning = Location {
            row,
            field: Field::Meaning,
            start: src.start,
            end: src.end,
        };
        let latex = name.latex();
        let m = match meanings::by_id(written) {
            Some(m) if meanings::accepts_constant(m) => m,
            Some(m) if m.kind == MeaningKind::Name => {
                let message = format!(
                    "A plain name is declared with var or param, not constant: {} is not a constant.",
                    math(&latex)
                );
                let fixes = ["var", "param"]
                    .iter()
                    .map(|kw| Fix {
                        title: format!(
                            "make {} a plain name: the row becomes {kw} {}",
                            math(&latex),
                            math(&latex)
                        ),
                        remove_rows: vec![row],
                        add_rows: vec![RowInput::Decl {
                            keyword: (*kw).into(),
                            main: latex.clone(),
                            where_field: None,
                            meaning: None,
                        }],
                        ..Fix::default()
                    })
                    .collect();
                self.diag_at(Rule::NotAConstant, at_meaning, message, fixes);
                return Vec::new();
            }
            Some(m) => {
                let message = format!(
                    "{} is not a constant: a constant row takes a mathematical or physical constant.",
                    m.name
                );
                self.diag_at(Rule::NotAConstant, at_meaning, message, Vec::new());
                return Vec::new();
            }
            None => {
                let message = format!("{} is not a constant the input language knows.", mention(written));
                let fixes = meanings::closest(written)
                    .into_iter()
                    .map(|c| Fix {
                        title: format!("{} ({})", c.name, c.id),
                        edits: vec![Edit {
                            at: at_meaning,
                            text: c.id.into(),
                        }],
                        ..Fix::default()
                    })
                    .collect();
                self.diag_at(Rule::UnknownMeaning, at_meaning, message, fixes);
                return Vec::new();
            }
        };
        let parts = name_parts(name);
        let k = key(&parts);
        let here = Location {
            row,
            field: Field::Main,
            start: name.src.start,
            end: name.src.end,
        };
        if let Some(other) = self.table.global(&k)
            && let Some(&(_, at)) = self.decl_at.iter().find(|(id, _)| *id == other)
        {
            if self.table.get(other).kind == SymKind::Constant(m.id) {
                let message = format!("{} is already {} (row {}).", math(&latex), m.name, at.row + 1);
                let fix = Fix {
                    title: format!("remove this row (row {} declares it)", at.row + 1),
                    remove_rows: vec![row],
                    ..Fix::default()
                };
                self.diag_at(Rule::DuplicateConstant, here, message, vec![fix]);
            } else {
                let message = format!("{} is declared in rows {} and {}.", math(&latex), at.row + 1, row + 1);
                let fix = super::rules::jump("go to the first declaration", at);
                self.diag_at(Rule::Redeclared, here, message, vec![fix]);
            }
            return Vec::new();
        }
        match default_of(&parts) {
            Some(d) if d.id != m.id => {
                let message = format!(
                    "{} is {} in every row, not {}; write {} for {} where you need it.",
                    math(&latex),
                    m.name,
                    d.name,
                    math(&meaning_token(d.id, &latex)),
                    d.name
                );
                self.diag_at(Rule::ConstantShadows, here, message, Vec::new());
            }
            Some(_) => {}
            None => {
                if let Some(what) = super::decls::shadows(&parts) {
                    let message = format!("{} hides {what} in every row.", math(&latex));
                    self.diag_at(Rule::Shadowing, here, message, Vec::new());
                }
            }
        }
        if !meanings::conventional(m, &latex) {
            let usual: Vec<String> = m.symbols.iter().map(|s| plain_latex(s)).collect();
            let message = format!(
                "{} is an unusual symbol for {} (usually {}).",
                math(&latex),
                m.name,
                usual.iter().map(|u| math(u)).collect::<Vec<_>>().join(", ")
            );
            self.diag_at(Rule::UnusualSymbol, here, message, Vec::new());
        }
        let id = match self.table.global(&format!("#{}", m.id)) {
            Some(id) => id,
            None => {
                let id = self.constant(m.id, Origin::Declared { row });
                self.table.get_mut(id).display = latex;
                id
            }
        };
        self.table.alias(k, id);
        self.decl_at.push((id, here));
        self.constant_names.push((id, name.latex(), here));
        if parts.len() > 1 {
            self.multi_names.push(parts);
        }
        vec![id]
    }

    /// A use of a declared constant in a math row: its reading (the meaning, the row, and the glyph's other
    /// meanings as switches for this occurrence).
    pub(crate) fn declared_constant_use(&mut self, sym: SymbolId, glyph: Src) {
        let SymKind::Constant(id) = self.table.get(sym).kind else {
            return;
        };
        let Some(m) = meanings::by_id(id) else { return };
        let row = match self.table.get(sym).origin {
            Origin::Declared { row } => row,
            _ => return,
        };
        let text = format!("{} · {} · row {}", math(self.source(glyph)), m.name, row + 1);
        let switches = self.meaning_switches(glyph, id, false);
        self.reading(Rule::DeclaredMeaning, glyph, text, switches);
    }

    /// After every row: one constant under two names, and the e-power warning.
    pub(crate) fn check_constants(&mut self) {
        self.two_names();
        self.e_power();
    }

    /// The names a declared constant was given, as LaTeX, in row order.
    fn declared_names(&self, sym: SymbolId) -> Vec<(String, Location)> {
        self.constant_names
            .iter()
            .filter(|(id, _, _)| *id == sym)
            .map(|(_, name, at)| (name.clone(), *at))
            .collect()
    }

    /// One constant under two names: every occurrence (or second `constant` row) whose glyph is not the name the
    /// first row gave it, one warning per glyph.
    fn two_names(&mut self) {
        let mut found: Vec<(Location, String, Vec<Fix>)> = Vec::new();
        let constants: Vec<SymbolId> =
            self.constant_names
                .iter()
                .map(|(id, _, _)| *id)
                .fold(Vec::new(), |mut v, id| {
                    if !v.contains(&id) {
                        v.push(id);
                    }
                    v
                });
        for sym in constants {
            let SymKind::Constant(cid) = self.table.get(sym).kind else {
                continue;
            };
            let Some(m) = meanings::by_id(cid) else { continue };
            let names = self.declared_names(sym);
            let Some((first, first_at)) = names.first().cloned() else {
                continue;
            };
            let first_plain = meanings::plain_symbol(&first);
            // A second `constant` row for the same constant, under another name.
            for (written, at) in names.iter().skip(1) {
                let (written, at) = (written.clone(), *at);
                if meanings::plain_symbol(&written) == first_plain {
                    continue;
                }
                let message = format!(
                    "{} is already {} (row {}): one constant under two names.",
                    m.name,
                    math(&first),
                    first_at.row + 1
                );
                let mut edits: Vec<Edit> = self
                    .occurrences
                    .iter()
                    .filter(|o| {
                        o.sym == sym && !o.token && meanings::plain_symbol(&o.glyph) == meanings::plain_symbol(&written)
                    })
                    .map(|o| Edit {
                        at: o.at,
                        text: first.clone(),
                    })
                    .collect();
                edits.sort_by_key(|e| (e.at.row, e.at.start));
                let fix = Fix {
                    title: format!(
                        "write {} for {} and remove row {}",
                        math(&first),
                        math(&written),
                        at.row + 1
                    ),
                    edits,
                    remove_rows: vec![at.row],
                    ..Fix::default()
                };
                found.push((at, message, vec![fix]));
            }
            // Occurrences written with another glyph: a token, or a default (a plain i beside `constant j`).
            let mut by_glyph: BTreeMap<String, Vec<usize>> = BTreeMap::new();
            for (k, o) in self.occurrences.iter().enumerate() {
                if o.sym == sym && meanings::plain_symbol(&o.glyph) != first_plain {
                    by_glyph.entry(meanings::plain_symbol(&o.glyph)).or_default().push(k);
                }
            }
            for (glyph, ks) in by_glyph {
                if names.iter().any(|(n, _)| meanings::plain_symbol(n) == glyph) {
                    continue;
                }
                let at = self.occurrences[ks[0]].at;
                let all_plain = ks.iter().all(|&k| !self.occurrences[k].token);
                let message = format!(
                    "{} is both {} (row {}) and {} here: one constant under two names.",
                    m.name,
                    math(&first),
                    first_at.row + 1,
                    math(&glyph)
                );
                let edits: Vec<Edit> = ks
                    .iter()
                    .map(|&k| Edit {
                        at: self.occurrences[k].at,
                        text: first.clone(),
                    })
                    .collect();
                let mut fixes = vec![Fix {
                    title: if ks.len() > 1 {
                        format!("write {} for every {} ({})", math(&first), math(&glyph), ks.len())
                    } else {
                        format!("write {}", math(&first))
                    },
                    edits,
                    ..Fix::default()
                }];
                if all_plain {
                    fixes.push(declare_fix(
                        &format!("make {} a plain name", math(&glyph)),
                        "var",
                        &glyph,
                    ));
                    fixes.push(declare_fix(
                        &format!("make {} a parameter", math(&glyph)),
                        "param",
                        &glyph,
                    ));
                }
                found.push((at, message, fixes));
            }
        }
        for (at, message, fixes) in found {
            self.diag_at(Rule::ConstantTwoNames, at, message, fixes);
        }
    }

    /// A plain e declared as something else, raised to a power whose exponent holds a letter: probably meant as
    /// Euler's number (e^{eV/(kT)}); e² never warns (Coulomb's law, 1 − e²).
    fn e_power(&mut self) {
        let sites = core::mem::take(&mut self.e_powers);
        for &(sym, at) in &sites {
            let s = self.table.get(sym);
            let row = match s.origin {
                Origin::Declared { row } => row,
                _ => continue,
            };
            let what = match s.kind {
                SymKind::Constant(id) => meanings::by_id(id).map_or(String::new(), |m| String::from(m.name)),
                SymKind::Var => "the unknown declared".into(),
                SymKind::Param => "the parameter declared".into(),
                _ => continue,
            };
            let message = format!("{} here means {what} (row {}), not Euler's number.", math("e"), row + 1);
            let mut fixes = vec![Fix {
                title: format!("make this {} Euler's number", math("e")),
                edits: vec![Edit {
                    at,
                    text: "\\mathrm{e}".into(),
                }],
                ..Fix::default()
            }];
            if let SymKind::Constant(id) = s.kind
                && let Some(rename) = self.rename_constant(sym, id, &sites)
            {
                fixes.push(rename);
            }
            self.diag_at(Rule::EPower, at, message, fixes);
        }
    }

    /// Renames a constant declared as e to its next conventional symbol not in use (the elementary charge: q):
    /// the row's name and every other plain e it reads, so the e^{…} sites become Euler's number again.
    fn rename_constant(&self, sym: SymbolId, id: &str, sites: &[(SymbolId, Location)]) -> Option<Fix> {
        let m = meanings::by_id(id)?;
        let in_use = |plain: &str| {
            self.table.global(&key(&[String::from(plain)])).is_some()
                || self
                    .occurrences
                    .iter()
                    .any(|o| meanings::plain_symbol(&o.glyph) == plain)
        };
        let next = m.symbols.iter().find(|s| **s != "e" && !in_use(s))?;
        let new = plain_latex(next);
        let mut edits: Vec<Edit> = self
            .decl_at
            .iter()
            .filter(|(s, _)| *s == sym)
            .map(|(_, at)| Edit {
                at: *at,
                text: new.clone(),
            })
            .collect();
        edits.extend(
            self.occurrences
                .iter()
                .filter(|o| o.sym == sym && !o.token && o.glyph == "e" && !sites.iter().any(|(_, at)| *at == o.at))
                .map(|o| Edit {
                    at: o.at,
                    text: new.clone(),
                }),
        );
        Some(Fix {
            title: format!(
                "rename the constant to {}, so {} is Euler's number",
                math(&new),
                math("e^{…}")
            ),
            edits,
            ..Fix::default()
        })
    }
}
