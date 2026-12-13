// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The bound problem as JSON (`rezanova-input/bound-problem`, version 2; INPUT1 spec §14, W0A-8).
//!
//! ```text
//! {"contract", "version",
//!  "rows":        [{"kind": "empty" | "unreadable"} | {"kind": "math", "tree": node}
//!                  | {"kind": "decl", "keyword", "symbols": [id], "value": node | null, "conditions": [node]}],
//!  "symbols":     [{"id", "key", "display", "kind": {"k", …}, "origin": {"k", …}, "target", "guards", "vars", "uses"}],
//!  "free": [id], "targets": [id], "blocked",
//!  "readings":    [{"rule", "at", "text", "switches": [fix]}],
//!  "diagnostics": [{"rule", "level", "at", "message", "fixes": [fix]}]}
//! at:   {"row", "field": "main" | "where" | "meaning", "start", "end"}
//! row:  {"math"} | {"keyword", "main", "where": text | null, "meaning": text | null}
//! fix:  {"title", "edits": [{"at", "text"}], "addRows": [row], "removeRows": [n], "jump": at | null}
//! node: {"k": kind, "at": [start, end], …one shape per kind}
//! ```
//!
//! Positions are UTF-16 code units of the field the node or location belongs to. Keys are written in a fixed order,
//! so equal problems give equal bytes. The tree is written with its own stack (the walker rule).

use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};
use core::fmt::Write;

use super::json::string;
use super::{BOUND_PROBLEM, VERSION};
use crate::bind::expr::{Convention, Expr, ExprKind};
use crate::bind::registry::Slot;
use crate::bind::rules::{Fix, Level, Location};
use crate::bind::{Bound, BoundGuard, BoundRow, Field, Origin, RowInput, SymKind, Symbol, SymbolId};
use crate::decl::ScalarDomain;
use crate::tree::{Accent, BigOpKind, Delim, LoneOp, Op, PostOp, PreOp, QuantKind, UncKind};

/// UTF-8 byte offsets to UTF-16 code units, per field; an ASCII field needs no table.
struct Positions<'a> {
    rows: &'a [RowInput],
    tables: Vec<Option<Option<Vec<u32>>>>,
}

impl Positions<'_> {
    fn field_text(&self, row: usize, field: Field) -> &str {
        match (self.rows.get(row), field) {
            (Some(RowInput::Math(t)), _) => t,
            (Some(RowInput::Decl { main, .. }), Field::Main) => main,
            (Some(RowInput::Decl { where_field, .. }), Field::Where) => where_field.as_deref().unwrap_or(""),
            (Some(RowInput::Decl { meaning, .. }), Field::Meaning) => meaning.as_deref().unwrap_or(""),
            (None, _) => "",
        }
    }

    /// The UTF-16 offset of a byte offset of a field (inside a character: that character's start).
    fn utf16(&mut self, row: usize, field: Field, byte: usize) -> usize {
        let slot = row * 3
            + match field {
                Field::Main => 0,
                Field::Where => 1,
                Field::Meaning => 2,
            };
        if slot >= self.tables.len() {
            self.tables.resize(slot + 1, None);
        }
        if self.tables[slot].is_none() {
            let text = self.field_text(row, field);
            let table = (!text.is_ascii()).then(|| {
                let mut t = vec![0u32; text.len() + 1];
                let mut units = 0u32;
                let mut prev = 0;
                for (i, c) in text.char_indices() {
                    for b in &mut t[prev..=i] {
                        *b = units;
                    }
                    for b in &mut t[i + 1..i + c.len_utf8()] {
                        *b = units;
                    }
                    units += c.len_utf16() as u32;
                    prev = i + c.len_utf8();
                }
                t[text.len()] = units;
                t
            });
            self.tables[slot] = Some(table);
        }
        let len = self.field_text(row, field).len();
        match &self.tables[slot] {
            Some(Some(t)) => t[byte.min(len)] as usize,
            _ => byte.min(len),
        }
    }

    fn at(&mut self, out: &mut String, at: &Location) {
        let field = match at.field {
            Field::Main => "main",
            Field::Where => "where",
            Field::Meaning => "meaning",
        };
        let (s, e) = (
            self.utf16(at.row, at.field, at.start),
            self.utf16(at.row, at.field, at.end),
        );
        let _ = write!(
            out,
            "{{\"row\":{},\"field\":\"{field}\",\"start\":{s},\"end\":{e}}}",
            at.row
        );
    }
}

/// Writes a bound problem for its rows.
pub fn bound_json(rows: &[RowInput], b: &Bound) -> String {
    let mut out = String::with_capacity(256 + 64 * b.symbols.len());
    let mut pos = Positions {
        rows,
        tables: Vec::new(),
    };
    let _ = write!(
        out,
        "{{\"contract\":\"{BOUND_PROBLEM}\",\"version\":{VERSION},\"rows\":["
    );
    for (k, r) in b.rows.iter().enumerate() {
        if k > 0 {
            out.push(',');
        }
        match r {
            BoundRow::Empty => out.push_str("{\"kind\":\"empty\"}"),
            BoundRow::Unreadable => out.push_str("{\"kind\":\"unreadable\"}"),
            BoundRow::Math(e) => {
                out.push_str("{\"kind\":\"math\",\"tree\":");
                tree(&mut out, &mut pos, e, Some((k, Field::Main)));
                out.push('}');
            }
            BoundRow::Decl {
                decl,
                symbols,
                value,
                conditions,
            } => {
                out.push_str("{\"kind\":\"decl\",\"keyword\":");
                string(&mut out, decl.keyword().word());
                out.push_str(",\"symbols\":");
                ids(&mut out, symbols);
                out.push_str(",\"value\":");
                match value {
                    Some(v) => tree(&mut out, &mut pos, v, Some((k, Field::Main))),
                    None => out.push_str("null"),
                }
                out.push_str(",\"conditions\":[");
                for (n, c) in conditions.iter().enumerate() {
                    if n > 0 {
                        out.push(',');
                    }
                    tree(&mut out, &mut pos, c, Some((k, Field::Where)));
                }
                out.push_str("]}");
            }
        }
    }
    out.push_str("],\"symbols\":[");
    for (k, s) in b.symbols.iter().enumerate() {
        if k > 0 {
            out.push(',');
        }
        symbol(&mut out, &mut pos, k, s, b.uses[k]);
    }
    out.push_str("],\"free\":");
    ids(&mut out, &b.free_names());
    out.push_str(",\"targets\":");
    ids(&mut out, &b.targets());
    let _ = write!(out, ",\"blocked\":{},\"readings\":[", b.blocked());
    for (k, r) in b.readings.iter().enumerate() {
        if k > 0 {
            out.push(',');
        }
        out.push_str("{\"rule\":");
        string(&mut out, r.rule.id());
        out.push_str(",\"at\":");
        pos.at(&mut out, &r.at);
        out.push_str(",\"text\":");
        string(&mut out, &r.text);
        out.push_str(",\"switches\":");
        fixes(&mut out, &mut pos, &r.switches);
        out.push('}');
    }
    out.push_str("],\"diagnostics\":[");
    for (k, d) in b.diagnostics.iter().enumerate() {
        if k > 0 {
            out.push(',');
        }
        let level = match d.level {
            Level::Error => "error",
            Level::Warning => "warning",
            Level::Hint => "hint",
        };
        out.push_str("{\"rule\":");
        string(&mut out, d.rule.id());
        let _ = write!(out, ",\"level\":\"{level}\",\"at\":");
        pos.at(&mut out, &d.at);
        out.push_str(",\"message\":");
        string(&mut out, &d.message);
        out.push_str(",\"fixes\":");
        fixes(&mut out, &mut pos, &d.fixes);
        out.push('}');
    }
    out.push_str("]}");
    out
}

fn ids(out: &mut String, ids: &[SymbolId]) {
    out.push('[');
    for (k, id) in ids.iter().enumerate() {
        if k > 0 {
            out.push(',');
        }
        let _ = write!(out, "{}", id.0);
    }
    out.push(']');
}

/// A row as the rows contract writes it.
pub(super) fn row_input(out: &mut String, r: &RowInput) {
    match r {
        RowInput::Math(t) => {
            out.push_str("{\"math\":");
            string(out, t);
            out.push('}');
        }
        RowInput::Decl {
            keyword,
            main,
            where_field,
            meaning,
        } => {
            out.push_str("{\"keyword\":");
            string(out, keyword);
            out.push_str(",\"main\":");
            string(out, main);
            out.push_str(",\"where\":");
            match where_field {
                Some(w) => string(out, w),
                None => out.push_str("null"),
            }
            out.push_str(",\"meaning\":");
            match meaning {
                Some(m) => string(out, m),
                None => out.push_str("null"),
            }
            out.push('}');
        }
    }
}

fn fixes(out: &mut String, pos: &mut Positions, list: &[Fix]) {
    out.push('[');
    for (k, f) in list.iter().enumerate() {
        if k > 0 {
            out.push(',');
        }
        out.push_str("{\"title\":");
        string(out, &f.title);
        out.push_str(",\"edits\":[");
        for (n, e) in f.edits.iter().enumerate() {
            if n > 0 {
                out.push(',');
            }
            out.push_str("{\"at\":");
            pos.at(out, &e.at);
            out.push_str(",\"text\":");
            string(out, &e.text);
            out.push('}');
        }
        out.push_str("],\"addRows\":[");
        for (n, r) in f.add_rows.iter().enumerate() {
            if n > 0 {
                out.push(',');
            }
            row_input(out, r);
        }
        out.push_str("],\"removeRows\":[");
        for (n, r) in f.remove_rows.iter().enumerate() {
            if n > 0 {
                out.push(',');
            }
            let _ = write!(out, "{r}");
        }
        out.push_str("],\"jump\":");
        match &f.jump {
            Some(at) => pos.at(out, at),
            None => out.push_str("null"),
        }
        out.push('}');
    }
    out.push(']');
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

fn symbol(out: &mut String, pos: &mut Positions, id: usize, s: &Symbol, uses: u32) {
    let _ = write!(out, "{{\"id\":{id},\"key\":");
    string(out, &s.key);
    out.push_str(",\"display\":");
    string(out, &s.display);
    out.push_str(",\"kind\":");
    match &s.kind {
        SymKind::Var => out.push_str("{\"k\":\"var\"}"),
        SymKind::Param => out.push_str("{\"k\":\"param\"}"),
        SymKind::Index(d) => match d {
            Some(d) => {
                let _ = write!(out, "{{\"k\":\"index\",\"domain\":\"{}\"}}", domain(*d));
            }
            None => out.push_str("{\"k\":\"index\",\"domain\":null}"),
        },
        SymKind::Let { arity } => {
            let _ = write!(out, "{{\"k\":\"let\",\"arity\":{arity}}}");
        }
        SymKind::Function { arity } => {
            let _ = write!(out, "{{\"k\":\"function\",\"arity\":{arity}}}");
        }
        SymKind::Sequence => out.push_str("{\"k\":\"sequence\"}"),
        SymKind::Matrix => out.push_str("{\"k\":\"matrix\"}"),
        SymKind::Field { arity } => {
            let _ = write!(out, "{{\"k\":\"field\",\"arity\":{arity}}}");
        }
        SymKind::Builtin(b) => {
            out.push_str("{\"k\":\"builtin\",\"id\":");
            string(out, b);
            out.push('}');
        }
        SymKind::Constant(c) => {
            out.push_str("{\"k\":\"constant\",\"id\":");
            string(out, c);
            out.push('}');
        }
        SymKind::Local => out.push_str("{\"k\":\"local\"}"),
        SymKind::Independent => out.push_str("{\"k\":\"independent\"}"),
        SymKind::Free => out.push_str("{\"k\":\"free\"}"),
    }
    out.push_str(",\"origin\":");
    let declared_row = match &s.origin {
        Origin::Declared { row } => {
            let _ = write!(out, "{{\"k\":\"declared\",\"row\":{row}}}");
            Some(*row)
        }
        Origin::Inline { row } => {
            let _ = write!(out, "{{\"k\":\"inline\",\"row\":{row}}}");
            None
        }
        Origin::Builtin => {
            out.push_str("{\"k\":\"builtin\"}");
            None
        }
        Origin::Meaning { row } => {
            let _ = write!(out, "{{\"k\":\"meaning\",\"row\":{row}}}");
            None
        }
        Origin::Default(rule) => {
            let _ = write!(out, "{{\"k\":\"default\",\"rule\":\"{}\"}}", rule.id());
            None
        }
        Origin::Inferred(rule) => {
            let _ = write!(out, "{{\"k\":\"inferred\",\"rule\":\"{}\"}}", rule.id());
            None
        }
        Origin::Local { row } => {
            let _ = write!(out, "{{\"k\":\"local\",\"row\":{row}}}");
            None
        }
        Origin::Undeclared => {
            out.push_str("{\"k\":\"undeclared\"}");
            None
        }
    };
    let _ = write!(out, ",\"target\":{},\"guards\":[", s.target);
    for (k, g) in s.guards.iter().enumerate() {
        if k > 0 {
            out.push(',');
        }
        match g {
            BoundGuard::In(d) => {
                let _ = write!(out, "{{\"k\":\"in\",\"domain\":\"{}\"}}", domain(*d));
            }
            BoundGuard::Cmp(op, value) => {
                out.push_str("{\"k\":\"cmp\",");
                op_fields(out, op);
                out.push_str(",\"value\":");
                tree(out, pos, value, declared_row.map(|r| (r, Field::Main)));
                out.push('}');
            }
        }
    }
    out.push_str("],\"vars\":");
    ids(out, &s.vars);
    let _ = write!(out, ",\"uses\":{uses}}}");
}

/// `"op":"<id>"`, with an uncertainty's kind.
fn op_fields(out: &mut String, op: &Op) {
    let id = match op {
        Op::Semicolon => "semicolon",
        Op::Mid => "mid",
        Op::Colon => "colon",
        Op::Comma => "comma",
        Op::Iff => "iff",
        Op::Implies => "implies",
        Op::Or => "or",
        Op::And => "and",
        Op::Eq => "eq",
        Op::Ne => "ne",
        Op::Lt => "lt",
        Op::Le => "le",
        Op::Gt => "gt",
        Op::Ge => "ge",
        Op::In => "in",
        Op::NotIn => "notin",
        Op::Subset => "subset",
        Op::SubsetEq => "subseteq",
        Op::Supset => "supset",
        Op::SupsetEq => "supseteq",
        Op::To => "to",
        Op::MapsTo => "mapsto",
        Op::Approx => "approx",
        Op::Equiv => "equiv",
        Op::Sim => "sim",
        Op::Cup => "cup",
        Op::Cap => "cap",
        Op::SetMinus => "setminus",
        Op::Add => "add",
        Op::Sub => "sub",
        Op::Pm => "pm",
        Op::Mp => "mp",
        Op::Unc(u) => {
            out.push_str("\"op\":\"unc\",\"unc\":");
            match u {
                UncKind::Standard => out.push_str("{\"k\":\"standard\"}"),
                UncKind::Bounds => out.push_str("{\"k\":\"bounds\"}"),
                UncKind::Expanded(k) => {
                    out.push_str("{\"k\":\"expanded\",\"coverage\":");
                    string(out, k);
                    out.push('}');
                }
            }
            return;
        }
        Op::Cdot => "cdot",
        Op::Times => "times",
        Op::Slash => "slash",
        Op::Div => "div",
        Op::Star => "star",
        Op::Compose => "compose",
    };
    let _ = write!(out, "\"op\":\"{id}\"");
}

fn delim(d: Delim) -> &'static str {
    match d {
        Delim::Paren => "paren",
        Delim::Bracket => "bracket",
        Delim::Brace => "brace",
        Delim::Bar => "bar",
        Delim::DoubleBar => "doubleBar",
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

fn lone(op: LoneOp) -> &'static str {
    match op {
        LoneOp::Plus => "plus",
        LoneOp::Minus => "minus",
        LoneOp::Pm => "pm",
        LoneOp::Mp => "mp",
        LoneOp::Star => "star",
    }
}

/// A step of writing a tree: literal text, or a node still to write.
enum Step<'e> {
    Text(String),
    Lit(&'static str),
    Node(&'e Expr),
}

/// Writes a bound tree whose positions belong to `field` (none: written unconverted), with its own stack.
fn tree(out: &mut String, pos: &mut Positions, root: &Expr, field: Option<(usize, Field)>) {
    let mut stack = vec![Step::Node(root)];
    while let Some(step) = stack.pop() {
        match step {
            Step::Text(t) => out.push_str(&t),
            Step::Lit(t) => out.push_str(t),
            Step::Node(e) => {
                let parts = node(pos, e, field);
                stack.extend(parts.into_iter().rev());
            }
        }
    }
}

/// The steps that write one node: its kind, its range, then its fields in a fixed order.
fn node<'e>(pos: &mut Positions, e: &'e Expr, field: Option<(usize, Field)>) -> Vec<Step<'e>> {
    let (s, t) = match field {
        Some((row, f)) => (pos.utf16(row, f, e.src.start), pos.utf16(row, f, e.src.end)),
        None => (e.src.start, e.src.end),
    };
    let head = |kind: &str| Step::Text(format!("{{\"k\":\"{kind}\",\"at\":[{s},{t}]"));
    let quoted = |key: &str, v: &str| {
        let mut o = format!(",\"{key}\":");
        string(&mut o, v);
        Step::Text(o)
    };
    let list = |steps: &mut Vec<Step<'e>>, key: &'static str, items: &'e [Expr]| {
        steps.push(Step::Text(format!(",\"{key}\":[")));
        for (k, x) in items.iter().enumerate() {
            if k > 0 {
                steps.push(Step::Lit(","));
            }
            steps.push(Step::Node(x));
        }
        steps.push(Step::Lit("]"));
    };
    let opt = |steps: &mut Vec<Step<'e>>, key: &'static str, x: &'e Option<alloc::boxed::Box<Expr>>| {
        steps.push(Step::Text(format!(",\"{key}\":")));
        match x {
            Some(x) => steps.push(Step::Node(x)),
            None => steps.push(Step::Lit("null")),
        }
    };
    let slots = |steps: &mut Vec<Step<'e>>, list: &'e [(Slot, Expr)]| {
        steps.push(Step::Lit(",\"slots\":["));
        for (k, (sl, x)) in list.iter().enumerate() {
            if k > 0 {
                steps.push(Step::Lit(","));
            }
            steps.push(Step::Text(format!("{{\"slot\":\"{}\",\"value\":", slot(*sl))));
            steps.push(Step::Node(x));
            steps.push(Step::Lit("}"));
        }
        steps.push(Step::Lit("]"));
    };
    let mut steps: Vec<Step<'e>> = Vec::new();
    match &e.kind {
        ExprKind::Number(n) => {
            steps.push(head("num"));
            steps.push(quoted("value", n));
        }
        ExprKind::Dms(d) => {
            steps.push(head("dms"));
            for (key, part) in [("deg", &d.deg), ("min", &d.min), ("sec", &d.sec)] {
                match part {
                    Some(v) => steps.push(quoted(key, v)),
                    None => steps.push(Step::Text(format!(",\"{key}\":null"))),
                }
            }
        }
        ExprKind::Sym(id) => {
            steps.push(head("sym"));
            steps.push(Step::Text(format!(",\"id\":{}", id.0)));
        }
        ExprKind::Apply {
            head: h,
            args,
            slots: sl,
        } => {
            steps.push(head("apply"));
            steps.push(Step::Text(format!(",\"head\":{}", h.0)));
            list(&mut steps, "args", args);
            slots(&mut steps, sl);
        }
        ExprKind::Entry { head: h, index } => {
            steps.push(head("entry"));
            steps.push(Step::Text(format!(",\"head\":{}", h.0)));
            list(&mut steps, "index", index);
        }
        ExprKind::Product(fs) => {
            steps.push(head("product"));
            list(&mut steps, "factors", fs);
        }
        ExprKind::Power(b, x) => {
            steps.push(head("power"));
            steps.push(Step::Lit(",\"base\":"));
            steps.push(Step::Node(b));
            steps.push(Step::Lit(",\"exponent\":"));
            steps.push(Step::Node(x));
        }
        ExprKind::Infix(first, rest) => {
            steps.push(head("infix"));
            steps.push(Step::Lit(",\"first\":"));
            steps.push(Step::Node(first));
            steps.push(Step::Lit(",\"rest\":["));
            for (k, (op, x)) in rest.iter().enumerate() {
                let mut o = String::from(if k > 0 { ",{" } else { "{" });
                op_fields(&mut o, op);
                o.push_str(",\"operand\":");
                steps.push(Step::Text(o));
                steps.push(Step::Node(x));
                steps.push(Step::Lit("}"));
            }
            steps.push(Step::Lit("]"));
        }
        ExprKind::Prefix(op, x) => {
            let id = match op {
                PreOp::Neg => "neg",
                PreOp::Plus => "plus",
                PreOp::Pm => "pm",
                PreOp::Mp => "mp",
                PreOp::Not => "not",
            };
            steps.push(head("prefix"));
            steps.push(Step::Text(format!(",\"op\":\"{id}\",\"operand\":")));
            steps.push(Step::Node(x));
        }
        ExprKind::Postfix(op, x) => {
            let id = match op {
                PostOp::Factorial => "factorial",
                PostOp::Degree => "degree",
                PostOp::Percent => "percent",
            };
            steps.push(head("postfix"));
            steps.push(Step::Text(format!(",\"op\":\"{id}\",\"operand\":")));
            steps.push(Step::Node(x));
        }
        ExprKind::Frac(a, b) => {
            steps.push(head("frac"));
            steps.push(Step::Lit(",\"numerator\":"));
            steps.push(Step::Node(a));
            steps.push(Step::Lit(",\"denominator\":"));
            steps.push(Step::Node(b));
        }
        ExprKind::Binom(a, b) => {
            steps.push(head("binom"));
            steps.push(Step::Lit(",\"top\":"));
            steps.push(Step::Node(a));
            steps.push(Step::Lit(",\"bottom\":"));
            steps.push(Step::Node(b));
        }
        ExprKind::Root { index, body } => {
            steps.push(head("root"));
            opt(&mut steps, "index", index);
            steps.push(Step::Lit(",\"radicand\":"));
            steps.push(Step::Node(body));
        }
        ExprKind::Group { open, close, body } => {
            steps.push(head("group"));
            steps.push(Step::Text(format!(
                ",\"open\":\"{}\",\"close\":\"{}\",\"body\":",
                delim(*open),
                delim(*close)
            )));
            steps.push(Step::Node(body));
        }
        ExprKind::Interval {
            open_left,
            open_right,
            lo,
            hi,
        } => {
            steps.push(head("interval"));
            steps.push(Step::Text(format!(
                ",\"openLeft\":{open_left},\"openRight\":{open_right},\"lo\":"
            )));
            steps.push(Step::Node(lo));
            steps.push(Step::Lit(",\"hi\":"));
            steps.push(Step::Node(hi));
        }
        ExprKind::Abs(x) | ExprKind::Norm(x) => {
            steps.push(head(if matches!(e.kind, ExprKind::Abs(_)) {
                "abs"
            } else {
                "norm"
            }));
            steps.push(Step::Lit(",\"body\":"));
            steps.push(Step::Node(x));
        }
        ExprKind::Accent(a, x) => {
            let id = match a {
                Accent::Overline => "overline",
                Accent::Bar => "bar",
                Accent::Tilde => "tilde",
                Accent::Hat => "hat",
                Accent::Vec => "vec",
                Accent::Dot => "dot",
                Accent::Ddot => "ddot",
            };
            steps.push(head("accent"));
            steps.push(Step::Text(format!(",\"accent\":\"{id}\",\"body\":")));
            steps.push(Step::Node(x));
        }
        ExprKind::OneSided(x, side) => {
            steps.push(head("oneSided"));
            steps.push(Step::Text(format!(",\"side\":\"{}\",\"body\":", lone(*side))));
            steps.push(Step::Node(x));
        }
        ExprKind::Restricted(set, op, bound) => {
            steps.push(head("restricted"));
            steps.push(Step::Lit(",\"set\":"));
            steps.push(Step::Node(set));
            let mut o = String::from(",");
            op_fields(&mut o, op);
            o.push_str(",\"bound\":");
            steps.push(Step::Text(o));
            steps.push(Step::Node(bound));
        }
        ExprKind::BigOp {
            kind,
            locals,
            lower,
            upper,
            body,
        } => {
            let id = match kind {
                BigOpKind::Sum => "sum",
                BigOpKind::Prod => "prod",
                BigOpKind::Int => "int",
                BigOpKind::Iint => "iint",
                BigOpKind::Iiint => "iiint",
                BigOpKind::Oint => "oint",
                BigOpKind::Lim => "lim",
            };
            let mut o = format!(",\"op\":\"{id}\",\"locals\":");
            ids(&mut o, locals);
            steps.push(head("bigOp"));
            steps.push(Step::Text(o));
            opt(&mut steps, "lower", lower);
            opt(&mut steps, "upper", upper);
            steps.push(Step::Lit(",\"body\":"));
            steps.push(Step::Node(body));
        }
        ExprKind::Quant {
            kind,
            local,
            condition,
            body,
        } => {
            let id = match kind {
                QuantKind::Forall => "forall",
                QuantKind::Exists => "exists",
            };
            steps.push(head("quant"));
            steps.push(Step::Text(format!(",\"op\":\"{id}\",\"local\":{}", local.0)));
            opt(&mut steps, "condition", condition);
            steps.push(Step::Lit(",\"body\":"));
            steps.push(Step::Node(body));
        }
        ExprKind::Unit(id) => {
            steps.push(head("unit"));
            steps.push(quoted("id", id));
        }
        ExprKind::Derivative {
            head: h,
            slots: sl,
            order,
            args,
        } => {
            steps.push(head("derivative"));
            steps.push(Step::Text(format!(",\"head\":{}", h.0)));
            slots(&mut steps, sl);
            steps.push(Step::Lit(",\"order\":"));
            steps.push(Step::Node(order));
            list(&mut steps, "args", args);
        }
        ExprKind::Diff { body, wrt } => {
            let mut o = String::from(",\"wrt\":[");
            for (k, (v, n)) in wrt.iter().enumerate() {
                if k > 0 {
                    o.push(',');
                }
                let _ = write!(o, "{{\"var\":{},\"order\":{n}}}", v.0);
            }
            o.push_str("],\"body\":");
            steps.push(head("diff"));
            steps.push(Step::Text(o));
            steps.push(Step::Node(body));
        }
        ExprKind::Differential(v) => {
            steps.push(head("differential"));
            steps.push(Step::Text(format!(",\"var\":{}", v.0)));
        }
        ExprKind::FracDeriv {
            convention,
            lower,
            var,
            order,
            body,
        } => {
            let c = match convention {
                Some(Convention::Caputo) => "\"caputo\"",
                Some(Convention::RiemannLiouville) => "\"riemannLiouville\"",
                None => "null",
            };
            let v = var.map_or(String::from("null"), |v| format!("{}", v.0));
            steps.push(head("fracDeriv"));
            steps.push(Step::Text(format!(",\"convention\":{c},\"var\":{v}")));
            opt(&mut steps, "lower", lower);
            steps.push(Step::Lit(",\"order\":"));
            steps.push(Step::Node(order));
            steps.push(Step::Lit(",\"body\":"));
            steps.push(Step::Node(body));
        }
        ExprKind::Nabla { power, body } => {
            steps.push(head("nabla"));
            steps.push(Step::Text(format!(",\"power\":{power}")));
            opt(&mut steps, "body", body);
        }
        ExprKind::Invalid => steps.push(head("invalid")),
    }
    steps.push(Step::Lit("}"));
    steps
}
