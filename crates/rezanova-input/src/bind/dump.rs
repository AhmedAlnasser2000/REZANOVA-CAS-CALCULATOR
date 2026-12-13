// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A compact text dump of a bound problem, for tests and part 4c's reports.
//!
//! ```text
//! symbols
//!   #0 m param declared(0) guards(>0)
//! rows
//!   0 decl param #0
//!   1 math ((* m a) = F)
//! readings
//!   r1:3..5 adjacent-letters "a·b (product)"
//!     switch "make ab one name: adds `var ab`" +var ab
//! diagnostics
//!   error r2:0..4 unknown-function "foo is not a known function."
//! ```
//!
//! Bound trees print in prefix form, operator chains infix; a local variable prints with its id (`k#3`).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write;

use super::expr::{Convention, Expr, ExprKind};
use super::registry::Slot;
use super::rules::{Field, Fix, Level, Location};
use super::symbols::{BoundGuard, Origin, SymKind, SymbolId};
use super::{Bound, BoundRow, RowInput};
use crate::decl::ScalarDomain;
use crate::print::op_latex;
use crate::tree::{BigOpKind, Delim, LoneOp, PostOp, PreOp, QuantKind};

/// The dump of a bound problem.
pub fn dump(b: &Bound) -> String {
    let mut out = String::from("symbols\n");
    for (i, s) in b.symbols.iter().enumerate() {
        let _ = write!(out, "  #{i} {} {} {}", s.display, kind(&s.kind), origin(&s.origin));
        if s.target {
            out.push_str(" target");
        }
        if !s.guards.is_empty() {
            let guards: Vec<String> = s.guards.iter().map(|g| guard(b, g)).collect();
            let _ = write!(out, " guards({})", guards.join(","));
        }
        let _ = writeln!(out, " uses={}", b.uses[i]);
    }
    out.push_str("rows\n");
    for (i, row) in b.rows.iter().enumerate() {
        match row {
            BoundRow::Empty => {
                let _ = writeln!(out, "  {i} empty");
            }
            BoundRow::Unreadable => {
                let _ = writeln!(out, "  {i} unreadable");
            }
            BoundRow::Math(e) => {
                let _ = writeln!(out, "  {i} math {}", expr(b, e));
            }
            BoundRow::Decl {
                decl,
                symbols,
                value,
                conditions,
            } => {
                let ids: Vec<String> = symbols.iter().map(|id| format!("#{}", id.0)).collect();
                let _ = write!(out, "  {i} decl {}", decl.keyword().word());
                if !ids.is_empty() {
                    let _ = write!(out, " {}", ids.join(","));
                }
                if let Some(v) = value {
                    let _ = write!(out, " = {}", expr(b, v));
                }
                if !conditions.is_empty() {
                    let c: Vec<String> = conditions.iter().map(|c| expr(b, c)).collect();
                    let _ = write!(out, " where {}", c.join(", "));
                }
                out.push('\n');
            }
        }
    }
    out.push_str("readings\n");
    for r in &b.readings {
        let _ = writeln!(out, "  {} {} {:?}", loc(&r.at), r.rule.id(), r.text);
        for s in &r.switches {
            let _ = writeln!(out, "    switch {}", fix(s));
        }
    }
    out.push_str("diagnostics\n");
    for d in &b.diagnostics {
        let level = match d.level {
            Level::Error => "error",
            Level::Warning => "warning",
            Level::Hint => "hint",
        };
        let _ = writeln!(out, "  {level} {} {} {:?}", loc(&d.at), d.rule.id(), d.message);
        for f in &d.fixes {
            let _ = writeln!(out, "    fix {}", fix(f));
        }
    }
    out
}

/// A location: `r<row>` (with `w` for a `where` field), then the byte range.
pub fn loc(at: &Location) -> String {
    let w = if at.field == Field::Where { "w" } else { "" };
    format!("r{}{w}:{}..{}", at.row, at.start, at.end)
}

/// A fix: its title, edits, rows added and removed, and jump.
pub fn fix(f: &Fix) -> String {
    let mut out = format!("{:?}", f.title);
    for e in &f.edits {
        let _ = write!(out, " {}={:?}", loc(&e.at), e.text);
    }
    for r in &f.add_rows {
        match r {
            RowInput::Math(t) => {
                let _ = write!(out, " +math {t:?}");
            }
            RowInput::Decl {
                keyword,
                main,
                where_field,
                meaning,
            } => {
                let _ = write!(out, " +{keyword} {main:?}");
                if let Some(w) = where_field {
                    let _ = write!(out, " where {w:?}");
                }
                if let Some(m) = meaning {
                    let _ = write!(out, " meaning {m:?}");
                }
            }
        }
    }
    for r in &f.remove_rows {
        let _ = write!(out, " -row{r}");
    }
    if let Some(j) = &f.jump {
        let _ = write!(out, " jump {}", loc(j));
    }
    out
}

fn domain(d: ScalarDomain) -> &'static str {
    match d {
        ScalarDomain::R => "R",
        ScalarDomain::C => "C",
        ScalarDomain::Q => "Q",
        ScalarDomain::Z => "Z",
        ScalarDomain::N0 => "N0",
        ScalarDomain::N1 => "N1",
    }
}

fn kind(k: &SymKind) -> String {
    match k {
        SymKind::Var => "var".into(),
        SymKind::Param => "param".into(),
        SymKind::Index(None) => "index".into(),
        SymKind::Index(Some(d)) => format!("index({})", domain(*d)),
        SymKind::Let { arity } => format!("let/{arity}"),
        SymKind::Function { arity } => format!("function/{arity}"),
        SymKind::Sequence => "sequence".into(),
        SymKind::Matrix => "matrix".into(),
        SymKind::Field { arity } => format!("field/{arity}"),
        SymKind::Builtin(id) => format!("builtin({id})"),
        SymKind::Constant(id) => format!("constant({id})"),
        SymKind::Local => "local".into(),
        SymKind::Independent => "independent".into(),
        SymKind::Free => "free".into(),
    }
}

fn origin(o: &Origin) -> String {
    match o {
        Origin::Declared { row } => format!("declared({row})"),
        Origin::Inline { row } => format!("inline({row})"),
        Origin::Builtin => "builtin".into(),
        Origin::Meaning { row } => format!("meaning({row})"),
        Origin::Default(rule) => format!("default({})", rule.id()),
        Origin::Inferred(rule) => format!("inferred({})", rule.id()),
        Origin::Local { row } => format!("local({row})"),
        Origin::Undeclared => "undeclared".into(),
    }
}

fn guard(b: &Bound, g: &BoundGuard) -> String {
    match g {
        BoundGuard::In(d) => format!("in {}", domain(*d)),
        BoundGuard::Cmp(op, e) => format!("{}{}", op_latex(op), expr(b, e)),
    }
}

fn sym(b: &Bound, id: SymbolId) -> String {
    let s = b.symbol(id);
    if s.kind == SymKind::Local {
        format!("{}#{}", s.display, id.0)
    } else {
        s.display.clone()
    }
}

fn delim(d: Delim) -> &'static str {
    match d {
        Delim::Paren => "paren",
        Delim::Bracket => "bracket",
        Delim::Brace => "brace",
        Delim::Bar => "bar",
        Delim::DoubleBar => "dbar",
        Delim::Angle => "angle",
        Delim::Null => "null",
        Delim::Invisible => "invisible",
    }
}

fn slot(s: Slot) -> &'static str {
    match s {
        Slot::Base => "base",
        Slot::Branch => "branch",
        Slot::Order => "order",
        Slot::Degree => "degree",
        Slot::Parameter => "parameter",
        Slot::Count => "count",
    }
}

/// A bound tree in prefix form.
pub fn expr(b: &Bound, e: &Expr) -> String {
    let all = |xs: &[Expr]| xs.iter().map(|x| expr(b, x)).collect::<Vec<_>>().join(" ");
    match &e.kind {
        ExprKind::Number(n) => n.clone(),
        ExprKind::Dms(d) => {
            let part = |p: &Option<String>| p.clone().unwrap_or_else(|| "_".into());
            format!("(dms {} {} {})", part(&d.deg), part(&d.min), part(&d.sec))
        }
        ExprKind::Sym(id) => sym(b, *id),
        ExprKind::Apply { head, args, slots } => {
            let mut out = format!("({}", sym(b, *head));
            for (s, x) in slots {
                let _ = write!(out, " :{} {}", slot(*s), expr(b, x));
            }
            if !args.is_empty() {
                let _ = write!(out, " {}", all(args));
            }
            out.push(')');
            out
        }
        ExprKind::Entry { head, index } => format!("(entry {} {})", sym(b, *head), all(index)),
        ExprKind::Product(xs) => format!("(* {})", all(xs)),
        ExprKind::Power(a, x) => format!("(^ {} {})", expr(b, a), expr(b, x)),
        ExprKind::Infix(first, rest) => {
            let mut out = format!("({}", expr(b, first));
            for (op, x) in rest {
                let _ = write!(out, " {} {}", op_latex(op), expr(b, x));
            }
            out.push(')');
            out
        }
        ExprKind::Prefix(op, x) => {
            let op = match op {
                PreOp::Neg => "-",
                PreOp::Plus => "+",
                PreOp::Pm => "\\pm",
                PreOp::Mp => "\\mp",
                PreOp::Not => "\\lnot",
            };
            format!("({op} {})", expr(b, x))
        }
        ExprKind::Postfix(op, x) => {
            let op = match op {
                PostOp::Factorial => "!",
                PostOp::Degree => "deg",
                PostOp::Percent => "%",
            };
            format!("({op} {})", expr(b, x))
        }
        ExprKind::Frac(a, x) => format!("(frac {} {})", expr(b, a), expr(b, x)),
        ExprKind::Binom(a, x) => format!("(binom {} {})", expr(b, a), expr(b, x)),
        ExprKind::Root { index: Some(i), body } => format!("(root {} {})", expr(b, i), expr(b, body)),
        ExprKind::Root { index: None, body } => format!("(sqrt {})", expr(b, body)),
        ExprKind::Group { open, close, body } if open == close => format!("({} {})", delim(*open), expr(b, body)),
        ExprKind::Group { open, close, body } => format!("({}-{} {})", delim(*open), delim(*close), expr(b, body)),
        ExprKind::Interval {
            open_left,
            open_right,
            lo,
            hi,
        } => {
            let l = if *open_left { "(" } else { "[" };
            let r = if *open_right { ")" } else { "]" };
            format!("(interval {l}{}, {}{r})", expr(b, lo), expr(b, hi))
        }
        ExprKind::Abs(x) => format!("(abs {})", expr(b, x)),
        ExprKind::Norm(x) => format!("(norm {})", expr(b, x)),
        ExprKind::Accent(a, x) => format!("({} {})", format!("{a:?}").to_lowercase(), expr(b, x)),
        ExprKind::OneSided(x, side) => {
            let side = match side {
                LoneOp::Plus => "+",
                LoneOp::Minus => "-",
                LoneOp::Pm => "\\pm",
                LoneOp::Mp => "\\mp",
                LoneOp::Star => "*",
            };
            format!("(side {} {side})", expr(b, x))
        }
        ExprKind::Restricted(set, op, x) => format!("(restrict {} {} {})", expr(b, set), op_latex(op), expr(b, x)),
        ExprKind::BigOp {
            kind,
            locals,
            lower,
            upper,
            body,
        } => {
            let name = match kind {
                BigOpKind::Sum => "sum",
                BigOpKind::Prod => "prod",
                BigOpKind::Int => "int",
                BigOpKind::Iint => "iint",
                BigOpKind::Iiint => "iiint",
                BigOpKind::Oint => "oint",
                BigOpKind::Lim => "lim",
            };
            let mut out = format!("({name}");
            for l in locals {
                let _ = write!(out, " {}", sym(b, *l));
            }
            if let Some(l) = lower {
                let at = if *kind == BigOpKind::Lim { "to" } else { "from" };
                let _ = write!(out, " :{at} {}", expr(b, l));
            }
            if let Some(u) = upper {
                let _ = write!(out, " :to {}", expr(b, u));
            }
            let _ = write!(out, " {})", expr(b, body));
            out
        }
        ExprKind::Quant {
            kind,
            local,
            condition,
            body,
        } => {
            let name = match kind {
                QuantKind::Forall => "forall",
                QuantKind::Exists => "exists",
            };
            let mut out = format!("({name} {}", sym(b, *local));
            if let Some(c) = condition {
                let _ = write!(out, " :if {}", expr(b, c));
            }
            let _ = write!(out, " {})", expr(b, body));
            out
        }
        ExprKind::Unit(id) => format!("(unit {id})"),
        ExprKind::Derivative {
            head,
            slots,
            order,
            args,
        } => {
            let mut out = format!("(d^{} {}", expr(b, order), sym(b, *head));
            for (s, x) in slots {
                let _ = write!(out, " :{} {}", slot(*s), expr(b, x));
            }
            if !args.is_empty() {
                let _ = write!(out, " {}", all(args));
            }
            out.push(')');
            out
        }
        ExprKind::Diff { body, wrt } => {
            let vars: Vec<String> = wrt.iter().map(|(v, n)| format!("{}^{n}", sym(b, *v))).collect();
            format!("(diff [{}] {})", vars.join(" "), expr(b, body))
        }
        ExprKind::Differential(v) => format!("(dx {})", sym(b, *v)),
        ExprKind::FracDeriv {
            convention,
            lower,
            var,
            order,
            body,
        } => {
            let c = match convention {
                Some(Convention::Caputo) => "caputo",
                Some(Convention::RiemannLiouville) => "riemann-liouville",
                None => "unknown",
            };
            let mut out = format!("(fracderiv {c} :order {}", expr(b, order));
            if let Some(l) = lower {
                let _ = write!(out, " :from {}", expr(b, l));
            }
            if let Some(v) = var {
                let _ = write!(out, " :in {}", sym(b, *v));
            }
            let _ = write!(out, " {})", expr(b, body));
            out
        }
        ExprKind::Nabla { power, body } => match body {
            Some(x) => format!("(nabla^{power} {})", expr(b, x)),
            None => format!("nabla^{power}"),
        },
        ExprKind::Invalid => "invalid".into(),
    }
}
