// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Equation's presentation (mirrors `src/lib/symbolic-engine/equation/presentation/`): display values ([`values`])
//! and the layout of a document into rows ([`layout`]), with `presentEquation`, the service's `presentAll` and
//! `presentConditionList`.
//!
//! One core per document across the three styles, as TypeScript's `CORES` map keeps it: it is built in a store of its
//! own on the run's execution context (moved in for the presentation and back after, so work, refinements and root
//! identities stay shared as in TypeScript), and a typed stop falls back to the plain presentation. A core that
//! stops while it is built is not kept, so the next style tries again.
//!
//! The run's catalog of isolated roots is lent with its context (EQUATION-TIDY2 part 5): the display isolates no root
//! that the run already has, and finds each root's digits and position once for all styles.

pub mod layout;
pub mod values;

use std::collections::BTreeMap;

use rezanova_contract::json::Json;
use rezanova_display::printer::equation::{
    EquationPrintOptions, RelationOperator, print_equation_math, print_relation,
};

use crate::core::execution::{Code, Ctx, EqError, Res};
use crate::core::representation::evaluate::EvaluationDomain;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::root_identity::RootCatalog;
use crate::core::representation::solution_set::PointValue;
use crate::new_equation::types::{OutputStyle, PRESENTATION_STYLES};
use crate::result_read::read_root_binders;
use layout::{Core, Layout, NamedPolynomial, Row, field};
use values::proven_equal;

/// A presentation of a document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Presentation {
    /// The rows on screen.
    pub rows: Vec<Row>,
    /// The polynomials that the rows mention by name, each written once at the end of the answer.
    pub polynomials: Vec<NamedPolynomial>,
    /// The exact LaTeX to copy, rows joined.
    pub copy_latex: String,
    /// The rows as plain text.
    pub plain_text: String,
    /// True when the core stopped and the fallback was used.
    pub fallback: bool,
}

impl Presentation {
    /// The snapshot the response carries (`EquationPresentationSnapshot`).
    pub fn to_json(&self) -> Json {
        let rows = self
            .rows
            .iter()
            .map(|r| {
                let mut fields = vec![
                    ("role", Json::str(r.role.name())),
                    ("depth", Json::int(r.depth as i64)),
                    ("latex", Json::str(r.latex.clone())),
                    ("text", Json::str(r.text.clone())),
                ];
                if let Some(name) = &r.name {
                    fields.push((
                        "name",
                        Json::object(vec![
                            ("polynomial", Json::int(name.polynomial as i64)),
                            ("start", Json::int(name.span.0 as i64)),
                            ("end", Json::int(name.span.1 as i64)),
                        ]),
                    ));
                }
                Json::object(fields)
            })
            .collect();
        let mut fields = vec![("rows", Json::Array(rows))];
        if !self.polynomials.is_empty() {
            let named = self.polynomials.iter().map(NamedPolynomial::to_json).collect();
            fields.push(("polynomials", Json::Array(named)));
        }
        fields.extend([
            ("copyLatex", Json::str(self.copy_latex.clone())),
            ("plainText", Json::str(self.plain_text.clone())),
            ("fallback", Json::Bool(self.fallback)),
        ]);
        Json::object(fields)
    }
}

fn is_stop(e: &EqError) -> bool {
    matches!(e.code, Code::Resource(_))
}

fn domain_of(doc: &Json) -> EvaluationDomain {
    if field(field(doc, "primary"), "domain").as_str() == Some("complex") {
        EvaluationDomain::Complex
    } else {
        EvaluationDomain::Real
    }
}

/// Expressions by binder symbol.
type BySymbol = BTreeMap<String, crate::core::representation::expression::ExprId>;

/// `coreFor`: the binders read in the store, their values, and the closed forms proven equal to them.
fn core_parts(store: &mut ExpressionStore, doc: &Json) -> Res<(crate::result_read::RootBinders, BySymbol, BySymbol)> {
    let binders = read_root_binders(store, doc)?;
    let domain = domain_of(doc);
    let (mut values, mut forms) = (BTreeMap::new(), BTreeMap::new());
    let entries: Vec<(String, PointValue)> = binders.algebraic.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    for (s, v) in entries {
        let PointValue::Algebraic { root, form } = v else {
            continue;
        };
        let id = store.algebraic(&root)?;
        values.insert(s.clone(), id);
        // A closed form replaces the binder only when the core proves it equal to the root.
        if let Some(form) = form
            && proven_equal(store, form, id, domain)?
        {
            forms.insert(s, form);
        }
    }
    Ok((binders, values, forms))
}

fn present(doc: &Json, style: OutputStyle, digits: usize, mut core: Option<&mut Core>) -> Res<Presentation> {
    let fallback = core.is_none();
    let mut screen = Layout::new(doc, core.as_deref_mut(), style, digits, false);
    screen.build()?;
    let (rows, polynomials) = (screen.rows, screen.polynomials);
    let mut copy = Layout::new(doc, core, style, digits, true);
    copy.build()?;
    let copy_latex = copy
        .rows
        .iter()
        .map(|r| r.latex.clone())
        .chain(copy.polynomials.iter().map(|p| p.line().latex))
        .collect::<Vec<_>>()
        .join(" \\\\ ");
    let plain_text = rows
        .iter()
        .map(|r| format!("{}{}", "  ".repeat(r.depth), r.text))
        .chain(polynomials.iter().map(|p| p.line().text))
        .collect::<Vec<_>>()
        .join("\n");
    Ok(Presentation {
        rows,
        polynomials,
        copy_latex,
        plain_text,
        fallback,
    })
}

/// The run's context and its roots while a document is presented: in the shared core once built, else waiting for it.
struct Shared {
    core: Option<Core>,
    waiting: Option<(Ctx, RootCatalog)>,
}

impl Shared {
    fn new(ctx: Ctx, roots: RootCatalog) -> Shared {
        Shared {
            core: None,
            waiting: Some((ctx, roots)),
        }
    }

    fn present(&mut self, doc: &Json, style: OutputStyle, digits: usize) -> Res<Presentation> {
        if self.core.is_none() {
            let (ctx, roots) = self.waiting.take().expect("the run's context");
            let mut store = ExpressionStore::new(ctx);
            store.roots = roots;
            match core_parts(&mut store, doc) {
                Ok((binders, values, forms)) => {
                    self.core = Some(Core {
                        store,
                        binders,
                        values,
                        forms,
                        digits: BTreeMap::new(),
                        ranks: BTreeMap::new(),
                    })
                }
                Err(e) => {
                    self.waiting = Some((store.ctx, store.roots));
                    return if is_stop(&e) {
                        present(doc, style, digits, None)
                    } else {
                        Err(e)
                    };
                }
            }
        }
        match present(doc, style, digits, self.core.as_mut()) {
            Err(e) if is_stop(&e) => present(doc, style, digits, None),
            other => other,
        }
    }

    fn give_back(self) -> (Ctx, RootCatalog) {
        match self.core {
            Some(core) => (core.store.ctx, core.store.roots),
            None => self.waiting.expect("the run's context"),
        }
    }

    #[cfg(test)]
    fn work(&self) -> u64 {
        match (&self.core, &self.waiting) {
            (Some(core), _) => core.store.ctx.usage().0,
            (None, Some((ctx, _))) => ctx.usage().0,
            (None, None) => 0,
        }
    }
}

/// `presentAll`: the document in every style, keyed by style; the run's context and its isolated roots are lent from
/// `owner` and given back.
pub fn present_all(owner: &mut ExpressionStore, doc: &Json, digits: usize) -> Res<Json> {
    let ctx = std::mem::replace(&mut owner.ctx, Ctx::new(0, 0));
    let mut shared = Shared::new(ctx, std::mem::take(&mut owner.roots));
    let mut out = Vec::with_capacity(PRESENTATION_STYLES.len());
    let mut failure = None;
    for style in PRESENTATION_STYLES {
        match shared.present(doc, style, digits) {
            Ok(p) => out.push((style.name(), p.to_json())),
            Err(e) => {
                failure = Some(e);
                break;
            }
        }
    }
    (owner.ctx, owner.roots) = shared.give_back();
    match failure {
        Some(e) => Err(e),
        None => Ok(Json::object(out)),
    }
}

/// Conditions on the problem's own expressions, each laid out like a case condition, in reading order
/// (`presentConditionList`).
pub fn present_condition_list(conditions: &[Json]) -> Json {
    let none = EquationPrintOptions::default();
    let shown = conditions
        .iter()
        .map(|c| {
            let expr = field(c, "expr");
            let fallback = || {
                let l = field(expr, "canonicalLatex").as_str().unwrap_or("").to_string();
                (l.clone(), l)
            };
            let kind = field(c, "kind").as_str().unwrap_or("");
            let (latex, text) = if kind == "in-domain" {
                match print_equation_math(field(expr, "mathJson"), &none) {
                    Some(e) => (
                        format!("{}\\text{{ is defined}}", e.latex),
                        format!("{} is defined", e.text),
                    ),
                    None => fallback(),
                }
            } else {
                let op = match kind {
                    "nonzero" | "not-equal" => RelationOperator::Ne,
                    "positive" => RelationOperator::Gt,
                    "nonnegative" => RelationOperator::Ge,
                    _ => RelationOperator::Eq,
                };
                let other = if c.has("other") {
                    field(field(c, "other"), "mathJson").clone()
                } else {
                    Json::int(0)
                };
                match print_relation(field(expr, "mathJson"), op, &other, &none) {
                    Some(p) => (p.latex, p.text),
                    None => fallback(),
                }
            };
            Json::object(vec![("latex", Json::str(latex)), ("text", Json::str(text))])
        })
        .collect();
    Json::Array(shown)
}

#[cfg(test)]
#[path = "work_tests.rs"]
mod work_tests;
