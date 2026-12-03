//! Local variables: ∀ and ∃, Σ and ∏, ∫ … d⟨x⟩ and lim.

use alloc::boxed::Box;

use super::Binder;
use super::expr::{Expr, ExprKind};
use super::names::{atom_parts, key};
use super::walk::atom;
use crate::print::print;
use crate::tree::{Base, BigOpKind, NodeKind, Op, Src};

impl Binder {
    /// ∀ or ∃: the variable is local to the condition and the statement.
    pub(super) fn quant(&mut self, q: &crate::tree::Quant, src: Src) -> Expr {
        let (var, condition) = match &q.binder.kind {
            NodeKind::Atom(_) => (&*q.binder, None),
            NodeKind::Infix(first, _) if matches!(first.kind, NodeKind::Atom(_)) => (&**first, Some(&*q.binder)),
            _ => return self.pending(q.binder.src, "This quantifier's variable"),
        };
        let Some(parts) = atom(var).and_then(atom_parts) else {
            return self.pending(var.src, "This quantifier's variable");
        };
        let (local, mark) = self.table.push_local(key(&parts), print(var), self.row);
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

    /// Σ, ∏, ∫ … d⟨x⟩ and lim: the variable is local to the body; the limits are bound outside it.
    pub(super) fn big_op(&mut self, b: &crate::tree::BigOp, src: Src) -> Expr {
        match b.kind {
            BigOpKind::Sum | BigOpKind::Prod => {
                let (var, lower) = match b.sub.as_deref().map(|s| (&s.kind, s)) {
                    Some((NodeKind::Atom(_), s)) => (s, None),
                    Some((NodeKind::Infix(first, rest), _)) if rest.len() == 1 && rest[0].0 == Op::Eq => {
                        (&**first, Some(&rest[0].1))
                    }
                    _ => return self.pending(src, "This sum's or product's index"),
                };
                let Some(parts) = atom(var).and_then(atom_parts) else {
                    return self.pending(var.src, "This index");
                };
                let lower = lower.map(|l| Box::new(self.bind(l)));
                let upper = b.sup.as_ref().map(|u| Box::new(self.bind(u)));
                let (local, mark) = self.table.push_local(key(&parts), print(var), self.row);
                let body = Box::new(self.bind(&b.body));
                self.table.pop_locals(mark);
                Expr::new(
                    ExprKind::BigOp {
                        kind: b.kind,
                        local: Some(local),
                        lower,
                        upper,
                        body,
                    },
                    src,
                )
            }
            BigOpKind::Int => {
                let NodeKind::Juxt(items) = &b.body.kind else {
                    return self.pending(src, "An integral without d⟨variable⟩");
                };
                let n = items.len();
                let dx = n >= 3
                    && atom(&items[n - 2])
                        .is_some_and(|a| a.base == Base::Letter('d') && a.sub.is_none() && a.sup.is_none())
                    && atom(&items[n - 1])
                        .is_some_and(|a| a.sub.is_none() && a.sup.is_none() && atom_parts(a).is_some());
                if !dx {
                    return self.pending(src, "An integral without d⟨variable⟩");
                }
                let var = &items[n - 1];
                let Some(parts) = atom(var).and_then(atom_parts) else {
                    return self.pending(var.src, "This variable");
                };
                let lower = b.sub.as_ref().map(|l| Box::new(self.bind(l)));
                let upper = b.sup.as_ref().map(|u| Box::new(self.bind(u)));
                let (local, mark) = self.table.push_local(key(&parts), print(var), self.row);
                let integrand = &items[..n - 2];
                let isrc = integrand[0].src.cover(integrand[integrand.len() - 1].src);
                let body = Box::new(self.bind_items(integrand, isrc));
                self.table.pop_locals(mark);
                Expr::new(
                    ExprKind::BigOp {
                        kind: b.kind,
                        local: Some(local),
                        lower,
                        upper,
                        body,
                    },
                    src,
                )
            }
            BigOpKind::Lim => {
                let Some(NodeKind::Infix(var, rest)) = b.sub.as_deref().map(|s| &s.kind) else {
                    return self.pending(src, "This limit's variable");
                };
                if rest.len() != 1 || rest[0].0 != Op::To {
                    return self.pending(src, "This limit's variable");
                }
                let Some(parts) = atom(var).and_then(atom_parts) else {
                    return self.pending(var.src, "This limit's variable");
                };
                let lower = Some(Box::new(self.bind(&rest[0].1)));
                let (local, mark) = self.table.push_local(key(&parts), print(var), self.row);
                let body = Box::new(self.bind(&b.body));
                self.table.pop_locals(mark);
                Expr::new(
                    ExprKind::BigOp {
                        kind: b.kind,
                        local: Some(local),
                        lower,
                        upper: None,
                        body,
                    },
                    src,
                )
            }
            _ => self.pending(src, "Multiple and contour integrals"),
        }
    }
}
