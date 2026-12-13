// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Local variables: ∀ and ∃, Σ and ∏, ∫ … d⟨x⟩ (∬ and ∭ with two and three), ∮, and lim. A binder whose variable
//! cannot be read is an error naming the form it needs; its body is still bound, so its names count as used.

use alloc::boxed::Box;
use alloc::vec::Vec;
use alloc::{format, vec};

use super::Binder;
use super::checks::BinderKind;
use super::expr::{Expr, ExprKind};
use super::names::{atom_parts, key};
use super::rules::Rule;
use super::walk::{atom, differentials};
use crate::print::print;
use crate::text::math;
use crate::tree::{BigOp, BigOpKind, NodeKind, Op, Quant, Src};

impl Binder {
    /// ∀ or ∃: the variable is local to the condition and the statement.
    pub(super) fn quant(&mut self, q: &Quant, src: Src) -> Expr {
        let (var, condition) = match &q.binder.kind {
            NodeKind::Atom(_) => (&*q.binder, None),
            NodeKind::Infix(first, _) if matches!(first.kind, NodeKind::Atom(_)) => (&**first, Some(&*q.binder)),
            _ => (&*q.binder, None),
        };
        let Some(parts) = atom(var).and_then(atom_parts) else {
            let message = "A quantifier names its variable before the colon: ∀x : … or ∀x ∈ ℝ : ….".into();
            self.diag(Rule::BadLocal, q.binder.src, message, Vec::new());
            let _ = self.bind(&q.body);
            return Expr::new(ExprKind::Invalid, src);
        };
        let (local, mark) = self.table.push_local(key(&parts), print(var), self.row);
        self.binds(local, var, BinderKind::Quantifier);
        let condition = condition.map(|c| Box::new(self.bind(c)));
        let body = Box::new(self.bind(&q.body));
        self.table.pop_locals(mark);
        Expr::new(
            ExprKind::Quant {
                kind: q.kind,
                local,
                condition,
                body,
            },
            src,
        )
    }

    /// Σ, ∏, ∫ … d⟨x⟩ and lim: the variables are local to the body; the limits are bound outside it.
    pub(super) fn big_op(&mut self, b: &BigOp, src: Src) -> Expr {
        match b.kind {
            BigOpKind::Sum | BigOpKind::Prod => {
                let (var, lower) = match b.sub.as_deref().map(|s| (&s.kind, s)) {
                    Some((NodeKind::Atom(_), s)) => (Some(s), None),
                    Some((NodeKind::Infix(first, rest), _)) if rest.len() == 1 && rest[0].0 == Op::Eq => {
                        (Some(&**first), Some(&rest[0].1))
                    }
                    _ => (None, None),
                };
                let Some((var, parts)) = var.and_then(|v| Some((v, atom(v).and_then(atom_parts)?))) else {
                    let message = "A sum or product names its index below it: k = 1, or k alone.".into();
                    self.diag(
                        Rule::BadLocal,
                        b.sub.as_deref().map_or(src, |s| s.src),
                        message,
                        Vec::new(),
                    );
                    return self.unbound(b, src);
                };
                let lower = lower.map(|l| Box::new(self.bind(l)));
                let upper = b.sup.as_ref().map(|u| Box::new(self.bind(u)));
                let (local, mark) = self.table.push_local(key(&parts), print(var), self.row);
                self.binds(local, var, BinderKind::Sum);
                let body = Box::new(self.bind(&b.body));
                self.table.pop_locals(mark);
                let locals = vec![local];
                Expr::new(
                    ExprKind::BigOp {
                        kind: b.kind,
                        locals,
                        lower,
                        upper,
                        body,
                    },
                    src,
                )
            }
            BigOpKind::Int | BigOpKind::Oint | BigOpKind::Iint | BigOpKind::Iiint => {
                let items = match &b.body.kind {
                    NodeKind::Juxt(items) => items.as_slice(),
                    _ => core::slice::from_ref(&*b.body),
                };
                let Some(start) = differentials(b.kind, items) else {
                    let needs = match b.kind {
                        BigOpKind::Iint => "two differentials at the end, as in dx dy",
                        BigOpKind::Iiint => "three differentials at the end, as in dx dy dz",
                        _ => "its differential at the end, as in dx",
                    };
                    self.diag(
                        Rule::MissingDifferential,
                        src,
                        format!("This integral needs {needs}."),
                        Vec::new(),
                    );
                    return self.unbound(b, src);
                };
                let lower = b.sub.as_ref().map(|l| Box::new(self.bind(l)));
                let upper = b.sup.as_ref().map(|u| Box::new(self.bind(u)));
                let mut locals = Vec::new();
                let mut mark = None;
                for var in items[start..].iter().skip(1).step_by(2) {
                    let Some(parts) = atom(var).and_then(atom_parts) else {
                        continue;
                    };
                    let (local, m) = self.table.push_local(key(&parts), print(var), self.row);
                    mark.get_or_insert(m);
                    self.binds(local, var, BinderKind::Integral);
                    locals.push(local);
                }
                let integrand = &items[..start];
                let isrc = integrand[0].src.cover(integrand[integrand.len() - 1].src);
                let body = Box::new(self.bind_items(integrand, isrc));
                if let Some(m) = mark {
                    self.table.pop_locals(m);
                }
                Expr::new(
                    ExprKind::BigOp {
                        kind: b.kind,
                        locals,
                        lower,
                        upper,
                        body,
                    },
                    src,
                )
            }
            BigOpKind::Lim => {
                let var = match b.sub.as_deref().map(|s| &s.kind) {
                    Some(NodeKind::Infix(var, rest)) if rest.len() == 1 && rest[0].0 == Op::To => {
                        Some((&**var, &rest[0].1))
                    }
                    _ => None,
                };
                let Some((var, to, parts)) = var.and_then(|(v, to)| Some((v, to, atom(v).and_then(atom_parts)?)))
                else {
                    let message = format!(
                        "A limit names its variable and approach below it: {}.",
                        math("x \\to 0")
                    );
                    self.diag(
                        Rule::BadLocal,
                        b.sub.as_deref().map_or(src, |s| s.src),
                        message,
                        Vec::new(),
                    );
                    return self.unbound(b, src);
                };
                let lower = Some(Box::new(self.bind(to)));
                let (local, mark) = self.table.push_local(key(&parts), print(var), self.row);
                self.binds(local, var, BinderKind::Limit);
                let body = Box::new(self.bind(&b.body));
                self.table.pop_locals(mark);
                Expr::new(
                    ExprKind::BigOp {
                        kind: b.kind,
                        locals: vec![local],
                        lower,
                        upper: None,
                        body,
                    },
                    src,
                )
            }
        }
    }

    /// A big operator whose variables could not be read: its limits and body bound without them.
    fn unbound(&mut self, b: &BigOp, src: Src) -> Expr {
        let upper = b.sup.as_ref().map(|u| Box::new(self.bind(u)));
        let body = Box::new(self.bind(&b.body));
        Expr::new(
            ExprKind::BigOp {
                kind: b.kind,
                locals: Vec::new(),
                lower: None,
                upper,
                body,
            },
            src,
        )
    }
}
