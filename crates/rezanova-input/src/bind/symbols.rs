// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The symbol table: interned symbols with their kinds, guards, origins and solve-for defaults, and the scopes of
//! local variables.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use super::expr::Expr;
use super::rules::Rule;
use crate::decl::ScalarDomain;
use crate::tree::Op;

/// A symbol's id: its index in [`super::Bound::symbols`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SymbolId(pub u32);

/// What a symbol is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SymKind {
    /// `var`: a scalar unknown.
    Var,
    /// `param`: a parameter.
    Param,
    /// `index`: an integer index.
    Index(Option<ScalarDomain>),
    /// `let`: a known definition with its parameters.
    Let {
        /// The number of parameters.
        arity: usize,
    },
    /// `function`: an unknown function.
    Function {
        /// The number of arguments.
        arity: usize,
    },
    /// `sequence`.
    Sequence,
    /// `matrix` (Phase 3).
    Matrix,
    /// `field` (Phase 3).
    Field {
        /// The number of arguments.
        arity: usize,
    },
    /// A built-in function, by registry id.
    Builtin(&'static str),
    /// A constant or set, by meaning id.
    Constant(&'static str),
    /// A variable local to a Σ, ∏, ∫, lim, ∀, ∃ or `let` parameter list.
    Local,
    /// A function's independent variable: a declared function's argument (`function y(t)`), or the variable of a
    /// derivative (spec §7).
    Independent,
    /// An undeclared name: Equation picks its unknowns among these (user decision, 2026-12-03).
    Free,
}

/// Where a symbol's reading comes from (spec §11).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    /// A declaration row.
    Declared {
        /// The row.
        row: usize,
    },
    /// An inline `@name`.
    Inline {
        /// The row of its first use.
        row: usize,
    },
    /// The built-in registry.
    Builtin,
    /// A meaning stored in a token.
    Meaning {
        /// The row of its first use.
        row: usize,
    },
    /// A visible default.
    Default(Rule),
    /// Inferred from how the rows use it (spec §7), shown on a chip.
    Inferred(Rule),
    /// A local variable's binder.
    Local {
        /// The row.
        row: usize,
    },
    /// Undeclared and read as a plain name.
    Undeclared,
}

/// A guard on a symbol, bound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BoundGuard {
    /// In a set.
    In(ScalarDomain),
    /// A comparison with a constant.
    Cmp(Op, Expr),
}

/// A symbol.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Symbol {
    /// Its identity: the name's parts, or a registry or meaning id.
    pub key: String,
    /// How it is shown (LaTeX).
    pub display: String,
    /// What it is.
    pub kind: SymKind,
    /// Where its reading comes from.
    pub origin: Origin,
    /// Whether it is an automatic solve-for target (var, function, sequence, matrix, field).
    pub target: bool,
    /// Its guards.
    pub guards: Vec<BoundGuard>,
    /// A function's independent variables, or a sequence's index, declared or inferred.
    pub vars: Vec<SymbolId>,
}

impl Symbol {
    /// A symbol with no guards and no variables, not a target.
    pub fn new(key: String, display: String, kind: SymKind, origin: Origin) -> Symbol {
        Symbol {
            key,
            display,
            kind,
            origin,
            target: false,
            guards: Vec::new(),
            vars: Vec::new(),
        }
    }
}

/// The table and its scopes.
#[derive(Default)]
pub(crate) struct Table {
    pub(crate) symbols: Vec<Symbol>,
    /// Top-level names by key.
    globals: BTreeMap<String, SymbolId>,
    /// Local variables, innermost last.
    locals: Vec<(String, SymbolId)>,
    /// Uses per symbol (math rows, `where` clauses, `let` values).
    pub(crate) uses: Vec<u32>,
}

impl Table {
    pub(crate) fn add(&mut self, sym: Symbol) -> SymbolId {
        let id = SymbolId(self.symbols.len() as u32);
        self.symbols.push(sym);
        self.uses.push(0);
        id
    }

    /// Adds a top-level symbol under its key.
    pub(crate) fn add_global(&mut self, sym: Symbol) -> SymbolId {
        let key = sym.key.clone();
        let id = self.add(sym);
        self.globals.insert(key, id);
        id
    }

    /// Names an existing symbol with another top-level key (a `constant` row's name for its constant).
    pub(crate) fn alias(&mut self, key: String, id: SymbolId) {
        self.globals.insert(key, id);
    }

    /// The top-level symbol with this key.
    pub(crate) fn global(&self, key: &str) -> Option<SymbolId> {
        self.globals.get(key).copied()
    }

    /// The innermost local, else the top-level symbol, with this key.
    pub(crate) fn lookup(&self, key: &str) -> Option<SymbolId> {
        self.locals
            .iter()
            .rev()
            .find(|(k, _)| k == key)
            .map(|(_, id)| *id)
            .or_else(|| self.global(key))
    }

    /// Opens a local variable; returns the scope mark to close it with.
    pub(crate) fn push_local(&mut self, key: String, display: String, row: usize) -> (SymbolId, usize) {
        let mark = self.locals.len();
        let id = self.add(Symbol {
            key: key.clone(),
            display,
            kind: SymKind::Local,
            origin: Origin::Local { row },
            target: false,
            guards: Vec::new(),
            vars: Vec::new(),
        });
        self.locals.push((key, id));
        (id, mark)
    }

    /// Closes the locals opened since `mark`.
    pub(crate) fn pop_locals(&mut self, mark: usize) {
        self.locals.truncate(mark);
    }

    pub(crate) fn get(&self, id: SymbolId) -> &Symbol {
        &self.symbols[id.0 as usize]
    }

    pub(crate) fn get_mut(&mut self, id: SymbolId) -> &mut Symbol {
        &mut self.symbols[id.0 as usize]
    }

    /// Records a use.
    pub(crate) fn used(&mut self, id: SymbolId) {
        self.uses[id.0 as usize] += 1;
    }

    /// Whether a declared name with this key exists.
    pub(crate) fn declared(&self, key: &str) -> bool {
        self.global(key)
            .is_some_and(|id| matches!(self.get(id).origin, Origin::Declared { .. }))
    }
}
