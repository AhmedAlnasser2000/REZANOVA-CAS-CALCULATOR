// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The binder (W0A-4 INPUT1 part 4b-1; spec §5–§8, §11, §15): rows to a bound problem.
//!
//! - **Pass 1** registers every declaration in any order: redeclarations, names that split into other declared
//!   names, and shadowed constants and built-ins are reported.
//! - **Pass 2** binds `let` values (checked acyclic), guards (checked constant), `where` clauses and math rows, in
//!   the binding order of §6: explicit names, meanings stored in tokens, strong built-ins, then the visible
//!   defaults, each recorded as a reading with its switches.
//!
//! The binder never evaluates, simplifies or solves, and never guesses silently: every default is a reading, and
//! every construct it cannot read is a named diagnostic. Undeclared names are reported as free; Equation picks its
//! unknowns among them (user decision, 2026-12-03). The problem checker's syntax and declaration rules (the page
//! features plan §1, groups 1–5 and 7) run here too.

mod angles;
mod calculus;
mod checks;
mod constants;
mod consts;
mod decls;
pub mod dump;
pub mod expr;
mod heads;
mod infer;
pub mod meanings;
mod names;
pub mod registry;
mod rows;
pub mod rules;
mod scopes;
pub mod symbols;
mod walk;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use crate::decl::{Decl, DeclError, Part, parse_decl_fields};
use crate::math::parse_math;
use crate::tree::{Node, Src};
pub use expr::{Expr, ExprKind};
pub use rules::{Diagnostic, Edit, Field, Fix, Level, Location, Reading, Rule, apply};
use symbols::Table;
pub use symbols::{BoundGuard, Origin, SymKind, Symbol, SymbolId};

/// One row of a problem, as the page holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowInput {
    /// A math row's LaTeX.
    Math(String),
    /// A declaration row: its keyword, main field and `where` field.
    Decl {
        /// The keyword (`let`, `var`, …).
        keyword: String,
        /// The main field's LaTeX.
        main: String,
        /// The `where` field's LaTeX, if any.
        where_field: Option<String>,
        /// The meaning field, if any (`constant` rows: a meaning id).
        meaning: Option<String>,
    },
}

/// One bound row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoundRow {
    /// A blank math row.
    Empty,
    /// A math row.
    Math(Expr),
    /// A declaration row: the symbols it declares, a `let` value, and its `where` conditions.
    Decl {
        /// The declaration's structure.
        decl: Box<Decl>,
        /// The symbols it declares, in order.
        symbols: Vec<SymbolId>,
        /// A `let` row's bound value.
        value: Option<Expr>,
        /// The bound `where` conditions.
        conditions: Vec<Expr>,
    },
    /// A row that could not be read; its diagnostic says why.
    Unreadable,
}

/// A bound problem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bound {
    /// The symbols, indexed by [`SymbolId`].
    pub symbols: Vec<Symbol>,
    /// How often each symbol is used in math rows, `where` clauses and `let` values.
    pub uses: Vec<u32>,
    /// The rows, in order.
    pub rows: Vec<BoundRow>,
    /// The visible defaults.
    pub readings: Vec<Reading>,
    /// The diagnostics.
    pub diagnostics: Vec<Diagnostic>,
}

impl Bound {
    /// The undeclared names that can be unknowns, among which Equation picks its own (functions and sequences
    /// inferred from the rows included; independent variables, indices and local variables never).
    pub fn free_names(&self) -> Vec<SymbolId> {
        self.ids()
            .filter(|id| {
                let s = self.symbol(*id);
                matches!(
                    s.origin,
                    Origin::Undeclared | Origin::Inline { .. } | Origin::Inferred(_)
                ) && matches!(s.kind, SymKind::Free | SymKind::Function { .. } | SymKind::Sequence)
            })
            .collect()
    }

    /// The automatic solve-for targets (declared `var`, `function`, `sequence`, `matrix` and `field` names).
    pub fn targets(&self) -> Vec<SymbolId> {
        self.ids().filter(|id| self.symbol(*id).target).collect()
    }

    /// Whether an error blocks solving.
    pub fn blocked(&self) -> bool {
        self.diagnostics.iter().any(|d| d.level == Level::Error)
    }

    /// A symbol.
    pub fn symbol(&self, id: SymbolId) -> &Symbol {
        &self.symbols[id.0 as usize]
    }

    fn ids(&self) -> impl Iterator<Item = SymbolId> {
        (0..self.symbols.len() as u32).map(SymbolId)
    }
}

/// The binder's working state.
pub(crate) struct Binder {
    pub(crate) table: Table,
    pub(crate) readings: Vec<Reading>,
    pub(crate) diagnostics: Vec<Diagnostic>,
    /// The row and field being bound, and that field's text.
    pub(crate) row: usize,
    pub(crate) field: Field,
    pub(crate) text: String,
    /// Declared names with two or more parts, for splitting runs of letters.
    pub(crate) multi_names: Vec<Vec<String>>,
    /// Where each declared name is written.
    pub(crate) decl_at: Vec<(SymbolId, Location)>,
    /// What the rows say about undeclared names (spec §7), gathered before math rows bind.
    pub(crate) evidence: infer::Evidence,
    /// Every sequence term written, for the initial-value checks.
    pub(crate) entries: Vec<rows::EntryUse>,
    /// The inferred names whose chip has been shown (one chip per name).
    pub(crate) announced: Vec<SymbolId>,
    /// Whether the math row being bound has shown its differential-form chip.
    pub(crate) form_read: bool,
    /// The declared sequences, for the index-domain check.
    pub(crate) seq_decls: Vec<(SymbolId, usize, Decl)>,
    /// The sorted ranges of the brace-less arguments in the node being bound.
    pub(crate) bare_args: Vec<(usize, usize)>,
    /// Where each name, constant and local variable is written in math rows, for the problem-wide checks.
    pub(crate) occurrences: Vec<checks::Occurrence>,
    /// Every local variable's binder.
    pub(crate) binders: Vec<checks::Binding>,
    /// Every run of adjacent letters read as a product, for the typo fix on unused declarations.
    pub(crate) runs: Vec<(Vec<String>, Location)>,
    /// How many fixes of the row being bound were checked by reading it again.
    pub(crate) checked: u32,
    /// Plain e's declared as something else and raised to a power whose exponent holds a letter (W0A-8).
    pub(crate) e_powers: Vec<(SymbolId, Location)>,
    /// Each `constant` row's constant, name (LaTeX) and where the name is written, in row order (W0A-8).
    pub(crate) constant_names: Vec<(SymbolId, String, Location)>,
}

impl Binder {
    pub(crate) fn at(&mut self, row: usize, field: Field, text: &str) {
        self.row = row;
        self.field = field;
        self.text = text.into();
        self.bare_args.clear();
        self.checked = 0;
    }

    pub(crate) fn loc(&self, src: Src) -> Location {
        Location {
            row: self.row,
            field: self.field,
            start: src.start,
            end: src.end,
        }
    }

    pub(crate) fn source(&self, src: Src) -> &str {
        self.text.get(src.start..src.end).unwrap_or("")
    }

    pub(crate) fn diag(&mut self, rule: Rule, src: Src, message: String, fixes: Vec<Fix>) {
        let at = self.loc(src);
        self.diagnostics.push(Diagnostic {
            rule,
            level: rule.level(),
            at,
            message,
            fixes,
        });
    }

    pub(crate) fn reading(&mut self, rule: Rule, src: Src, text: String, switches: Vec<Fix>) {
        let at = self.loc(src);
        self.readings.push(Reading {
            rule,
            at,
            text,
            switches,
        });
    }

    /// A replacement of one range.
    pub(crate) fn edit(&self, src: Src, text: &str) -> Edit {
        Edit {
            at: self.loc(src),
            text: text.into(),
        }
    }

    /// A unit at `src` (a declaration's annotation, or a token in an expression): units are read from U1 on, so
    /// solving waits (W0B-1 WIRING1). The fix removes it; a token's fix is offered only when the row still reads
    /// without it (`x = \mathrm{m}` would leave `x =`), an annotation's always (it is an optional suffix).
    pub(crate) fn units_not_yet(&mut self, src: Src, annotation: bool) {
        let fix = Fix {
            title: (if annotation {
                "remove the unit annotation"
            } else {
                "remove the unit"
            })
            .into(),
            edits: alloc::vec![self.edit(src, "")],
            add_rows: Vec::new(),
            remove_rows: Vec::new(),
            jump: None,
        };
        let fixes = if annotation || self.reads_after(&fix.edits) {
            alloc::vec![fix]
        } else {
            Vec::new()
        };
        let message = "Units are read from the units wave (U1) on; remove the unit to solve now.".into();
        self.diag(Rule::UnitsNotYet, src, message, fixes);
    }

    /// An uncertainty token before `operand`: from the token to the end of its operand, with the fix that removes both.
    pub(crate) fn uncertainty_not_yet(&mut self, operand: Src) {
        let head = self.text.get(..operand.start).unwrap_or("");
        let start = head.rfind("\\htmlData{unc=").unwrap_or(operand.start);
        let src = Src::new(start, operand.end);
        let fix = Fix {
            title: "remove the uncertainty".into(),
            edits: alloc::vec![self.edit(src, "")],
            add_rows: Vec::new(),
            remove_rows: Vec::new(),
            jump: None,
        };
        let fixes = if self.reads_after(&fix.edits) {
            alloc::vec![fix]
        } else {
            Vec::new()
        };
        let message = "Uncertainties are read from the units wave (U1) on; remove it to solve now.".into();
        self.diag(Rule::UnitsNotYet, src, message, fixes);
    }
}

enum Parsed {
    Empty,
    Math(Node),
    Decl(Decl),
    Error,
}

/// Binds a problem's rows.
pub fn bind(rows: &[RowInput]) -> Bound {
    let mut b = Binder {
        table: Table::default(),
        readings: Vec::new(),
        diagnostics: Vec::new(),
        row: 0,
        field: Field::Main,
        text: String::new(),
        multi_names: Vec::new(),
        decl_at: Vec::new(),
        evidence: infer::Evidence::default(),
        entries: Vec::new(),
        announced: Vec::new(),
        form_read: false,
        seq_decls: Vec::new(),
        bare_args: Vec::new(),
        occurrences: Vec::new(),
        binders: Vec::new(),
        runs: Vec::new(),
        checked: 0,
        e_powers: Vec::new(),
        constant_names: Vec::new(),
    };
    // Reading: 4a's typed errors become diagnostics on their row.
    let parsed: Vec<Parsed> = rows
        .iter()
        .enumerate()
        .map(|(row, input)| match input {
            RowInput::Math(text) if text.trim().is_empty() => Parsed::Empty,
            RowInput::Math(text) => match parse_math(text) {
                Ok(node) => Parsed::Math(node),
                // A row of spacing and display commands only is blank.
                Err(e) if e.kind == crate::error::ErrorKind::Empty => Parsed::Empty,
                Err(e) => {
                    b.at(row, Field::Main, text);
                    let src = Src::new(e.start, e.end);
                    b.reading_error(&e.kind, src);
                    Parsed::Error
                }
            },
            RowInput::Decl {
                keyword,
                main,
                where_field,
                meaning,
            } => match parse_decl_fields(keyword, main, where_field.as_deref(), meaning.as_deref()) {
                Ok(d) => Parsed::Decl(d),
                Err(DeclError { part, error }) => {
                    let (field, text) = match part {
                        Part::Where => (Field::Where, where_field.as_deref().unwrap_or("")),
                        Part::Meaning => (Field::Meaning, meaning.as_deref().unwrap_or("")),
                        _ => (Field::Main, main.as_str()),
                    };
                    b.at(row, field, text);
                    let src = if part == Part::Keyword {
                        Src::default()
                    } else {
                        Src::new(error.start, error.end)
                    };
                    b.diag(Rule::Unreadable, src, error.kind.message(), Vec::new());
                    Parsed::Error
                }
            },
        })
        .collect();
    // Pass 1: every declaration, in any order.
    let mut declared: Vec<Vec<SymbolId>> = alloc::vec![Vec::new(); rows.len()];
    for (row, p) in parsed.iter().enumerate() {
        if let (Parsed::Decl(d), RowInput::Decl { main, .. }) = (p, &rows[row]) {
            b.at(row, Field::Main, main);
            declared[row] = b.declare(d);
        }
    }
    for (row, p) in parsed.iter().enumerate() {
        if let (Parsed::Decl(d), RowInput::Decl { main, .. }) = (p, &rows[row]) {
            b.at(row, Field::Main, main);
            b.declare_vars(d, &declared[row]);
        }
    }
    b.check_collisions(&parsed_decls(&parsed), rows);
    // Inference across all rows (spec §7).
    let math: Vec<(usize, &Node)> = parsed
        .iter()
        .enumerate()
        .filter_map(|(row, p)| if let Parsed::Math(n) = p { Some((row, n)) } else { None })
        .collect();
    b.infer(&math);
    // Pass 2: declaration values, guards and conditions; then math rows.
    let mut bound: Vec<BoundRow> = Vec::with_capacity(rows.len());
    let mut lets: Vec<decls::LetRow> = Vec::new();
    for (row, p) in parsed.iter().enumerate() {
        bound.push(match p {
            Parsed::Empty => BoundRow::Empty,
            Parsed::Error => BoundRow::Unreadable,
            Parsed::Math(_) => BoundRow::Empty,
            Parsed::Decl(d) => {
                let (value, conditions) = b.bind_decl(row, d, &declared[row], &rows[row], &mut lets);
                BoundRow::Decl {
                    decl: Box::new(d.clone()),
                    symbols: declared[row].clone(),
                    value,
                    conditions,
                }
            }
        });
    }
    b.check_let_cycles(&lets, rows);
    for (row, p) in parsed.iter().enumerate() {
        if let (Parsed::Math(node), RowInput::Math(text)) = (p, &rows[row]) {
            b.at(row, Field::Main, text);
            b.arguments(node);
            b.form_read = false;
            let e = b.bind(node);
            b.check_form(&e);
            b.check_structure(node);
            b.check_formatting();
            bound[row] = BoundRow::Math(e);
        }
    }
    b.check_sequences(rows);
    b.check_unused(&parsed_decls(&parsed), &declared, rows);
    b.check_names();
    b.check_constants();
    b.check_rows(&math, &parsed_decls(&parsed), rows);
    Bound {
        symbols: b.table.symbols,
        uses: b.table.uses,
        rows: bound,
        readings: b.readings,
        diagnostics: b.diagnostics,
    }
}

fn parsed_decls(parsed: &[Parsed]) -> Vec<Option<&Decl>> {
    parsed
        .iter()
        .map(|p| if let Parsed::Decl(d) = p { Some(d) } else { None })
        .collect()
}
