// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The bound tree: the surface tree with every name resolved to a symbol, juxtapositions resolved into products,
//! applications and names, and local variables bound. Operator chains stay as written (relations stay chained);
//! nothing is evaluated or simplified. Every node keeps the source range it came from.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use super::registry::Slot;
use super::symbols::SymbolId;
use crate::tree::{Accent, BigOpKind, Delim, Dms, LoneOp, Op, PostOp, PreOp, QuantKind, Src};

/// A bound node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expr {
    /// What it is.
    pub kind: ExprKind,
    /// Where it was read from.
    pub src: Src,
}

/// What a bound node is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExprKind {
    /// A decimal number as written.
    Number(String),
    /// Degrees, arcminutes and arcseconds as one exact angle, (D + M/60 + S/3600)·π/180 (spec §15): −30°15′ is
    /// −(30°15′).
    Dms(Dms),
    /// A symbol: a name, a constant, a set, or a local variable.
    Sym(SymbolId),
    /// A function applied to arguments, with its script slots.
    Apply {
        /// The function.
        head: SymbolId,
        /// The arguments.
        args: Vec<Expr>,
        /// The slot values (a logarithm's base, a Bessel order).
        slots: Vec<(Slot, Expr)>,
    },
    /// A sequence term or matrix entry: `F_{n+1}`, `A_{i,j}`.
    Entry {
        /// The sequence or matrix.
        head: SymbolId,
        /// The indices.
        index: Vec<Expr>,
    },
    /// Adjacent factors (a resolved juxtaposition).
    Product(Vec<Expr>),
    /// A power.
    Power(Box<Expr>, Box<Expr>),
    /// An operator chain of one level, as written.
    Infix(Box<Expr>, Vec<(Op, Expr)>),
    /// A prefix operator.
    Prefix(PreOp, Box<Expr>),
    /// A postfix operator. `Postfix(Degree, x)` is x·π/180, whatever x is (spec §15).
    Postfix(PostOp, Box<Expr>),
    /// `\frac{a}{b}`.
    Frac(Box<Expr>, Box<Expr>),
    /// `\binom{n}{k}`.
    Binom(Box<Expr>, Box<Expr>),
    /// A root.
    Root {
        /// The index, if written.
        index: Option<Box<Expr>>,
        /// The radicand.
        body: Box<Expr>,
    },
    /// Brackets kept as written (tuples and lists included).
    Group {
        /// The opening delimiter.
        open: Delim,
        /// The closing delimiter.
        close: Delim,
        /// The contents.
        body: Box<Expr>,
    },
    /// An interval: two items in brackets on the right of ∈ or ∉, or with mismatched delimiters.
    Interval {
        /// Whether the left end is excluded.
        open_left: bool,
        /// Whether the right end is excluded.
        open_right: bool,
        /// The left end.
        lo: Box<Expr>,
        /// The right end.
        hi: Box<Expr>,
    },
    /// `|x|`.
    Abs(Box<Expr>),
    /// `‖x‖`.
    Norm(Box<Expr>),
    /// An accent.
    Accent(Accent, Box<Expr>),
    /// A one-sided value, `0^{+}` (as in a limit's approach).
    OneSided(Box<Expr>, LoneOp),
    /// A set restricted by a relation, `\mathbb{R}_{>0}`.
    Restricted(Box<Expr>, Op, Box<Expr>),
    /// Σ, ∏, ∫, ∮, ∬, ∭ or lim with its local variables.
    BigOp {
        /// Which.
        kind: BigOpKind,
        /// The local variables: the index, the integration variables (two for ∬, three for ∭), the limit's
        /// variable; none when they could not be read (an error says why).
        locals: Vec<SymbolId>,
        /// The lower limit, the start, or the limit's approach.
        lower: Option<Box<Expr>>,
        /// The upper limit.
        upper: Option<Box<Expr>>,
        /// The body.
        body: Box<Expr>,
    },
    /// ∀ or ∃ with its local variable and condition.
    Quant {
        /// Which.
        kind: QuantKind,
        /// The local variable.
        local: SymbolId,
        /// The condition on it, if written (`t ∈ [−τ, 0]`).
        condition: Option<Box<Expr>>,
        /// The statement.
        body: Box<Expr>,
    },
    /// A unit token (reserved; uninterpreted until the units wave).
    Unit(String),
    /// A function's derivative written with primes, dots or a bracketed order (y′, ẋ, f^{(k)}, J_ν′(x)): the
    /// `order`-th derivative of `head` with its slots, applied to `args`, or, when none are written (y′ = y), to
    /// the function's independent variables.
    Derivative {
        /// The function.
        head: SymbolId,
        /// Its slot values (a Bessel order).
        slots: Vec<(Slot, Expr)>,
        /// The order.
        order: Box<Expr>,
        /// The arguments, if written.
        args: Vec<Expr>,
    },
    /// A Leibniz or partial derivative of an expression: dy/dx, d/dx(…), ∂²u/∂x∂y, ∂_x u.
    Diff {
        /// What is differentiated.
        body: Box<Expr>,
        /// The variables, each with its order.
        wrt: Vec<(SymbolId, u32)>,
    },
    /// A differential d⟨x⟩: in a differential form (M dx + N dy = 0), or written with an upright d.
    Differential(SymbolId),
    /// A fractional derivative (Phase 3, spec §9), with its convention; `None` when not written (an error asks).
    FracDeriv {
        /// Caputo or Riemann–Liouville.
        convention: Option<Convention>,
        /// The lower limit.
        lower: Option<Box<Expr>>,
        /// The variable.
        var: Option<SymbolId>,
        /// The order α.
        order: Box<Expr>,
        /// What is differentiated.
        body: Box<Expr>,
    },
    /// ∇, or ∇² for `power` 2, applied to what follows it, if anything.
    Nabla {
        /// 1 or 2.
        power: u32,
        /// What it applies to.
        body: Option<Box<Expr>>,
    },
    /// A construct that could not be bound; its diagnostic says why.
    Invalid,
}

/// A fractional derivative's convention (spec §9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Convention {
    /// Caputo, `{}_a^{C}D_t^{α}`.
    Caputo,
    /// Riemann–Liouville, `{}_a^{RL}D_t^{α}`.
    RiemannLiouville,
}

impl Expr {
    /// A bound node from `src`.
    pub fn new(kind: ExprKind, src: Src) -> Expr {
        Expr { kind, src }
    }
}
