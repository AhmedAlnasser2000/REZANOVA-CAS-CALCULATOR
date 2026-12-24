// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The presentation read model of a typed Equation document (port of `presentation/layout.ts`,
//! EQUATION-PRESENTATION1 part B).
//!
//! Rows for the screen follow the user's settings (Exact, Decimal, Both; decimal places); `copyLatex` is always exact
//! and carries the definition of every root it mentions. Value rewrites come from `values` (proven by the core); the
//! printer only lays out. If the core stops (a typed resource stop) anywhere, the presentation falls back to the
//! printer alone: the canonical values, unsimplified and without decimals. The document is never changed.
//!
//! Sets, regions and point order are in [`sets`]. A certified system solution's binder (`isolated-real-point`) is not
//! ported yet (PORT4); reading the document refuses it before the layout is reached.

mod sets;

use std::collections::{BTreeMap, BTreeSet};

use rezanova_contract::json::Json;
use rezanova_display::printer::equation::{
    EquationPrintOptions, PrintedEquationMath, PrintedRelation, RelationOperator, chain_relations, print_equation_math,
    print_relation, print_signed,
};

use crate::core::algebraic::root_of::{RootOf, compare_real};
use crate::core::execution::Res;
use crate::core::insertion::InsertionMap;
use crate::core::representation::evaluate::EvaluationDomain;
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::mathjson::{read_expression, write_expression};
use crate::core::representation::solution_set::PointValue;
use crate::new_equation::types::OutputStyle;
use crate::presentation::values::{Decimal, decimal_of, display_form};
use crate::result_read::RootBinders;

/// Printed LaTeX and plain text.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct P {
    /// The LaTeX.
    pub latex: String,
    /// The plain text.
    pub text: String,
}

impl P {
    fn new(latex: impl Into<String>, text: impl Into<String>) -> P {
        P {
            latex: latex.into(),
            text: text.into(),
        }
    }
}

impl From<PrintedEquationMath> for P {
    fn from(p: PrintedEquationMath) -> P {
        P {
            latex: p.latex,
            text: p.text,
        }
    }
}

/// A row's role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// An assumption.
    Assumption,
    /// A solution.
    Solution,
    /// A case heading.
    Case,
    /// A root's definition.
    Definition,
    /// A message.
    Message,
}

impl Role {
    /// The role's name.
    pub fn name(self) -> &'static str {
        match self {
            Role::Assumption => "assumption",
            Role::Solution => "solution",
            Role::Case => "case",
            Role::Definition => "definition",
            Role::Message => "message",
        }
    }
}

/// A presentation row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// Its role.
    pub role: Role,
    /// Its nesting depth.
    pub depth: usize,
    /// Its LaTeX.
    pub latex: String,
    /// Its plain text.
    pub text: String,
}

/// The core side of the presentation, absent in the fallback.
pub struct Core {
    /// The presentation's own store (on the run's context).
    pub store: ExpressionStore,
    /// The document's root binders read in it.
    pub binders: RootBinders,
    /// Each algebraic binder's value, as a node.
    pub values: BTreeMap<String, ExprId>,
    /// The closed forms proven equal to their binders.
    pub forms: BTreeMap<String, ExprId>,
    /// The digits found so far, by the value's MathJSON: the three styles, on screen and copied, show the same ones.
    pub digits: BTreeMap<String, Option<Decimal>>,
    /// The position found so far of a real root among its polynomial's real roots, by the root's symbol.
    pub ranks: BTreeMap<String, Option<(usize, usize)>>,
}

/// The value as the reader takes it: `{ mathJson, canonicalLatex }`.
fn math_json(v: &Json) -> &Json {
    field(v, "mathJson")
}

fn canonical_latex(v: &Json) -> String {
    field(v, "canonicalLatex").as_str().unwrap_or("").to_string()
}

pub(crate) fn field<'a>(v: &'a Json, key: &str) -> &'a Json {
    const NULL: Json = Json::Null;
    v.get(key).unwrap_or(&NULL)
}

pub(crate) fn items(v: &Json) -> &[Json] {
    v.as_array().unwrap_or(&[])
}

fn value_of(json: Json) -> Json {
    Json::object(vec![("mathJson", json), ("canonicalLatex", Json::str(""))])
}

fn ordinal(n: usize) -> String {
    let suffix = if (11..=13).contains(&(n % 100)) {
        "th"
    } else {
        match n % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        }
    };
    format!("{n}{suffix}")
}

/// `escapeText`: TeX's special characters escaped for `\text{…}`.
pub fn escape_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\textbackslash{}"),
            '{' | '}' | '$' | '&' | '#' | '^' | '_' | '%' | '~' => {
                out.push('\\');
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out
}

fn text_row(role: Role, depth: usize, text: &str) -> Row {
    Row {
        role,
        depth,
        latex: format!("\\text{{{}}}", escape_text(text)),
        text: text.to_string(),
    }
}

fn printed_name(name: &str) -> P {
    print_equation_math(&Json::str(name), &EquationPrintOptions::default()).map_or_else(|| P::new(name, name), P::from)
}

fn stop_message(stop: &str) -> &'static str {
    match stop {
        "work" => "Stopped: the work limit was reached.",
        "allocation" => "Stopped: the memory limit was reached.",
        "cancelled" => "Stopped: cancelled.",
        "result-size" => "Stopped: the answer is too large to show.",
        _ => "",
    }
}

fn operator(name: &str) -> RelationOperator {
    match name {
        "ne" => RelationOperator::Ne,
        "lt" => RelationOperator::Lt,
        "le" => RelationOperator::Le,
        "gt" => RelationOperator::Gt,
        "ge" => RelationOperator::Ge,
        _ => RelationOperator::Eq,
    }
}

/// A laid-out condition: a relation (it may chain) or plain text.
#[derive(Clone, Debug)]
enum Part {
    Relation(Box<PrintedRelation>),
    Plain(P),
}

impl Part {
    fn p(&self) -> P {
        match self {
            Part::Relation(r) => P::new(r.latex.clone(), r.text.clone()),
            Part::Plain(p) => p.clone(),
        }
    }
}

/// One layout of a document: the screen (`copy` false) or the copied LaTeX (`copy` true).
pub struct Layout<'a> {
    /// The rows built.
    pub rows: Vec<Row>,
    /// Binder symbols the rows mention, in the order first noted (their definitions follow in it).
    used: Vec<String>,
    binder: InsertionMap<String, Json>,
    constants: BTreeSet<String>,
    /// Names of whole numbers in the solution sets.
    whole: BTreeSet<String>,
    cell_variable: BTreeMap<String, String>,
    domain: EvaluationDomain,
    targets: Vec<String>,
    taken: BTreeSet<String>,
    /// Certified system solutions already defined (by their symbols).
    points_defined: BTreeSet<String>,
    doc: &'a Json,
    core: Option<&'a mut Core>,
    style: OutputStyle,
    digits: usize,
    copy: bool,
}

fn names(v: &Json) -> Vec<String> {
    items(v).iter().filter_map(|s| s.as_str().map(str::to_string)).collect()
}

fn binder_symbols(b: &Json) -> Vec<String> {
    if field(b, "kind").as_str() == Some("isolated-real-point") {
        names(field(b, "symbols"))
    } else {
        vec![field(b, "symbol").as_str().unwrap_or("").to_string()]
    }
}

/// The names of the whole numbers in the families of a document.
fn whole_names(v: &Json) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut open = vec![v];
    while let Some(v) = open.pop() {
        match v {
            Json::Array(items) => open.extend(items),
            Json::Object(pairs) => {
                out.extend(names(field(v, "integerParameters")));
                if field(v, "kind").as_str() == Some("interval-family") {
                    out.extend(field(v, "parameter").as_str().map(str::to_string));
                }
                open.extend(pairs.iter().map(|(_, v)| v));
            }
            _ => {}
        }
    }
    out
}

impl<'a> Layout<'a> {
    /// A layout of `doc` with the core (or the fallback without it).
    pub fn new(doc: &'a Json, core: Option<&'a mut Core>, style: OutputStyle, digits: usize, copy: bool) -> Layout<'a> {
        let p = field(doc, "primary");
        let domain = if field(p, "domain").as_str() == Some("complex") {
            EvaluationDomain::Complex
        } else {
            EvaluationDomain::Real
        };
        let targets = names(field(p, "targets"));
        let mut taken: BTreeSet<String> = targets.iter().cloned().collect();
        taken.extend(names(field(p, "parameters")));
        let mut binder = InsertionMap::new();
        for b in items(field(p, "roots")) {
            for s in binder_symbols(b) {
                taken.insert(s.clone());
                binder.insert(s, b.clone());
            }
        }
        let constants = binder.keys().cloned().collect();
        Layout {
            rows: Vec::new(),
            used: Vec::new(),
            binder,
            constants,
            whole: whole_names(doc),
            cell_variable: BTreeMap::new(),
            domain,
            targets,
            taken,
            points_defined: BTreeSet::new(),
            doc,
            core,
            style: if copy { OutputStyle::Exact } else { style },
            digits,
            copy,
        }
    }

    fn primary(&self) -> &'a Json {
        field(self.doc, "primary")
    }

    fn with_constants(&self) -> EquationPrintOptions {
        EquationPrintOptions {
            constants: self.constants.iter().cloned().collect(),
            whole: self.whole.iter().cloned().collect(),
            ..EquationPrintOptions::default()
        }
    }

    fn has_form(&self, symbol: &str) -> bool {
        self.core.as_ref().is_some_and(|c| c.forms.contains_key(symbol))
    }

    // ---- values ----

    /// Exact display of a math leaf (proven rewrites when the core is available).
    fn exact(&mut self, v: &Json) -> Res<P> {
        let json = self.exact_json(v)?;
        let options = EquationPrintOptions {
            value: true,
            ..self.with_constants()
        };
        Ok(print_equation_math(&json, &options).map_or_else(
            || {
                let c = canonical_latex(v);
                P::new(c.clone(), c)
            },
            P::from,
        ))
    }

    /// Parameters for a condition's layout, the preferred last: those named in an assumption first, the rest after.
    fn isolate(&self) -> Vec<String> {
        fn visit(v: &Json, named: &mut BTreeSet<String>) {
            match v {
                Json::String(s) => {
                    named.insert(s.clone());
                }
                Json::Array(items) => items.iter().skip(1).for_each(|x| visit(x, named)),
                _ => {}
            }
        }
        let mut named = BTreeSet::new();
        for r in items(field(self.primary(), "assumptions")) {
            visit(math_json(field(r, "lhs")), &mut named);
            visit(math_json(field(r, "rhs")), &mut named);
        }
        let ps = names(field(self.primary(), "parameters"));
        ps.iter()
            .filter(|p| named.contains(*p))
            .chain(ps.iter().filter(|p| !named.contains(*p)))
            .cloned()
            .collect()
    }

    fn exact_json(&mut self, v: &Json) -> Res<Json> {
        let mut json = math_json(v).clone();
        let domain = self.domain;
        if let Some(core) = self.core.as_deref_mut()
            && let Ok(mut id) = read_expression(&mut core.store, &json)?
        {
            if !core.forms.is_empty() {
                id = core.store.substitute(id, &core.forms)?;
            }
            id = display_form(&mut core.store, id, &core.values, domain)?;
            json = write_expression(&mut core.store, id)?;
        }
        self.note(&json);
        Ok(json)
    }

    fn note(&mut self, json: &Json) {
        let mut pending = vec![json];
        while let Some(x) = pending.pop() {
            match x {
                Json::String(s) => {
                    if self.binder.contains_key(s) && !self.has_form(s) && !self.used.contains(s) {
                        self.used.push(s.clone());
                    }
                }
                Json::Array(items) => pending.extend(items.iter()),
                _ => {}
            }
        }
    }

    fn decimal(&mut self, v: &Json) -> Res<Option<Decimal>> {
        if self.core.is_none() {
            return Ok(None);
        }
        let key = math_json(v).to_text();
        if let Some(known) = self.core.as_deref().and_then(|core| core.digits.get(&key)) {
            return Ok(known.clone());
        }
        let found = match self.point_value(v)? {
            Some(value) => {
                let (digits, domain) = (self.digits, self.domain);
                let core = self.core.as_deref_mut().expect("core");
                decimal_of(&mut core.store, &value, digits, domain)?
            }
            None => None,
        };
        self.core
            .as_deref_mut()
            .expect("core")
            .digits
            .insert(key, found.clone());
        Ok(found)
    }

    fn point_value(&mut self, v: &Json) -> Res<Option<PointValue>> {
        let targets = self.targets.clone();
        let Some(core) = self.core.as_deref_mut() else {
            return Ok(None);
        };
        if let Some(j) = math_json(v).as_str() {
            if let Some(a) = core.binders.algebraic.get(&j.to_string()) {
                return Ok(Some(a.clone()));
            }
            if let Some(b) = core.binders.indexed.get(j).cloned() {
                // A root in a cylindrical cell's variable has no value of its own (it depends on the outer variables).
                return if targets.len() == 1 {
                    Ok(Some(core.binders.indexed_value(&mut core.store, &b, &targets[0])?))
                } else {
                    Ok(None)
                };
            }
        }
        match core.binders.read(&mut core.store, v) {
            Ok(id) => Ok(Some(match core.store.node(id) {
                Node::Number(q) => PointValue::Rational(q.clone()),
                _ => PointValue::Expression(id),
            })),
            Err(_) => Ok(None),
        }
    }

    fn decimal_text(d: &Decimal) -> P {
        let Some((negative, magnitude)) = &d.im else {
            return P::new(d.re.clone(), d.re.clone());
        };
        let minus = if *negative { "-" } else { "" };
        if d.re_zero == Some(true) {
            let s = format!("{minus}{magnitude}i");
            return P::new(s.clone(), s);
        }
        let sign = if *negative { "-" } else { "+" };
        let s = format!("{} {sign} {magnitude}i", d.re);
        P::new(s.clone(), s)
    }

    /// "= exact", "≈ decimal" or "= exact ≈ decimal" for one value, by the output style; and whether it is a bare
    /// root shown by its decimal.
    fn valued(&mut self, v: &Json) -> Res<(P, bool)> {
        let bare_root = self.bare_root(v);
        if bare_root
            && !self.copy
            && let Some(d) = self.decimal(v)?
        {
            let t = Layout::decimal_text(&d);
            return Ok((P::new(format!("\\approx {}", t.latex), format!("≈ {}", t.text)), true));
        }
        let exact = self.exact(v)?;
        let integer = matches!(math_json(v), Json::Number(_) | Json::Object(_));
        // Copy is always exact; integers never repeat as decimals.
        let d = if self.copy || (self.style == OutputStyle::Exact && !bare_root) || integer {
            None
        } else {
            self.decimal(v)?
        };
        let dec = d.as_ref().map(Layout::decimal_text);
        if let Some(dec) = &dec {
            // A bare root without a closed form shows its decimal (the user's choice), its definition follows.
            if bare_root || self.style == OutputStyle::Decimal {
                return Ok((
                    P::new(format!("\\approx {}", dec.latex), format!("≈ {}", dec.text)),
                    false,
                ));
            }
            if self.style == OutputStyle::Both {
                return Ok((
                    P::new(
                        format!("= {} \\approx {}", exact.latex, dec.latex),
                        format!("= {} ≈ {}", exact.text, dec.text),
                    ),
                    false,
                ));
            }
        }
        Ok((P::new(format!("= {}", exact.latex), format!("= {}", exact.text)), false))
    }

    /// A value without its relation sign (endpoints, excepted points): exact, or decimal in Decimal style.
    fn plain(&mut self, v: &Json) -> Res<P> {
        let exact = self.exact(v)?;
        if self.style != OutputStyle::Decimal {
            return Ok(exact);
        }
        Ok(match self.decimal(v)? {
            Some(d) => Layout::decimal_text(&d),
            None => exact,
        })
    }

    fn lhs(&self) -> P {
        let names: Vec<P> = self.targets.iter().map(|t| printed_name(t)).collect();
        if names.len() == 1 {
            return names[0].clone();
        }
        let latex: Vec<&str> = names.iter().map(|n| n.latex.as_str()).collect();
        let text: Vec<&str> = names.iter().map(|n| n.text.as_str()).collect();
        P::new(
            format!("\\left({}\\right)", latex.join(", ")),
            format!("({})", text.join(", ")),
        )
    }

    // ---- conditions, intervals ----

    fn condition(&mut self, c: &Json) -> Res<(Part, String)> {
        let kind = field(c, "kind").as_str().unwrap_or("");
        if kind == "in-domain" {
            let json = self.exact_json(field(c, "expr"))?;
            let e = print_equation_math(&json, &self.with_constants()).map_or_else(
                || {
                    let l = canonical_latex(field(c, "expr"));
                    P::new(l.clone(), l)
                },
                P::from,
            );
            let printed = P::new(
                format!("{}\\text{{ is defined}}", e.latex),
                format!("{} is defined", e.text),
            );
            return Ok((Part::Plain(printed), format!("{}\u{0}z", json.to_text())));
        }
        let op = match kind {
            "nonzero" | "not-equal" => RelationOperator::Ne,
            "positive" => RelationOperator::Gt,
            "nonnegative" => RelationOperator::Ge,
            _ => RelationOperator::Eq,
        };
        let other = if c.has("other") {
            self.exact_json(field(c, "other"))?
        } else {
            Json::int(0)
        };
        // Case conditions read with a parameter alone on one side where it stands alone in the sum (b > −√a).
        let expr = self.exact_json(field(c, "expr"))?;
        let options = EquationPrintOptions {
            isolate: self.isolate(),
            ..self.with_constants()
        };
        let Some(printed) = print_relation(&expr, op, &other, &options) else {
            let l = canonical_latex(field(c, "expr"));
            return Ok((Part::Plain(P::new(l.clone(), l)), math_json(field(c, "expr")).to_text()));
        };
        // Reading order from structure: the left side, then the relation, then the right side.
        let rank = match printed.op {
            RelationOperator::Eq => 0,
            RelationOperator::Ne => 1,
            RelationOperator::Lt => 2,
            RelationOperator::Le => 3,
            RelationOperator::Gt => 4,
            RelationOperator::Ge => 5,
        };
        let key = format!(
            "{}\u{0}{rank}\u{0}{}",
            printed.left_json.to_text(),
            printed.right_json.to_text()
        );
        Ok((Part::Relation(Box::new(printed)), key))
    }

    /// Conditions joined by "and", in reading order, with paired bounds chained (−1 ≤ y ≤ 1).
    fn conditions(&mut self, cs: &[Json]) -> Res<P> {
        let mut keyed = Vec::with_capacity(cs.len());
        for c in cs {
            keyed.push(self.condition(c)?);
        }
        keyed.sort_by(|a, b| a.1.encode_utf16().cmp(b.1.encode_utf16()));
        let mut parts: Vec<Part> = keyed.into_iter().map(|(p, _)| p).collect();
        let mut i = 0;
        while i < parts.len() {
            if let Part::Relation(a) = &parts[i] {
                let a = a.clone();
                let j = parts
                    .iter()
                    .enumerate()
                    .position(|(k, b)| k != i && matches!(b, Part::Relation(b) if chain_relations(&a, b).is_some()));
                if let Some(j) = j {
                    let Part::Relation(b) = &parts[j] else { unreachable!() };
                    let chained = chain_relations(&a, b).map(P::from).unwrap_or_default();
                    let mut kept: Vec<Part> = parts
                        .iter()
                        .enumerate()
                        .filter(|(k, _)| *k != i && *k != j)
                        .map(|(_, p)| p.clone())
                        .collect();
                    kept.insert(i.min(j), Part::Plain(chained));
                    parts = kept;
                }
            }
            i += 1;
        }
        let ps: Vec<P> = parts.iter().map(Part::p).collect();
        Ok(P::new(
            ps.iter()
                .map(|p| p.latex.as_str())
                .collect::<Vec<_>>()
                .join("\\text{ and }"),
            ps.iter().map(|p| p.text.as_str()).collect::<Vec<_>>().join(" and "),
        ))
    }

    fn endpoint(&mut self, e: &Json) -> Res<P> {
        if field(e, "kind").as_str() == Some("infinity") {
            let negative = field(e, "sign").as_f64().is_some_and(|s| s < 0.0);
            return Ok(if negative {
                P::new("-\\infty", "-∞")
            } else {
                P::new("\\infty", "∞")
            });
        }
        self.plain(field(e, "value"))
    }

    fn interval(&mut self, i: &Json) -> Res<P> {
        let (lo, hi) = (field(i, "lo"), field(i, "hi"));
        if field(lo, "kind").as_str() == Some("value")
            && field(hi, "kind").as_str() == Some("value")
            && math_json(field(lo, "value")).to_text() == math_json(field(hi, "value")).to_text()
        {
            let v = self.plain(field(lo, "value"))?;
            return Ok(P::new(
                format!("\\left\\{{{}\\right\\}}", v.latex),
                format!("{{{}}}", v.text),
            ));
        }
        let l = self.endpoint(lo)?;
        let h = self.endpoint(hi)?;
        let lc = field(i, "loClosed").as_bool().unwrap_or(false);
        let hc = field(i, "hiClosed").as_bool().unwrap_or(false);
        Ok(P::new(
            format!(
                "\\left{}{}, {}\\right{}",
                if lc { "[" } else { "(" },
                l.latex,
                h.latex,
                if hc { "]" } else { ")" }
            ),
            format!(
                "{}{}, {}{}",
                if lc { "[" } else { "(" },
                l.text,
                h.text,
                if hc { "]" } else { ")" }
            ),
        ))
    }

    fn whole(i: &Json) -> bool {
        field(field(i, "lo"), "kind").as_str() == Some("infinity")
            && field(field(i, "hi"), "kind").as_str() == Some("infinity")
    }

    fn space(&self) -> P {
        if self.domain == EvaluationDomain::Real {
            P::new("\\mathbb{R}", "ℝ")
        } else {
            P::new("\\mathbb{C}", "ℂ")
        }
    }

    fn fresh(&self, preferred: &str) -> String {
        for c in [preferred, "n", "m", "j"] {
            if !self.taken.contains(c) {
                return c.to_string();
            }
        }
        let mut i = 1;
        while self.taken.contains(&format!("k_{i}")) {
            i += 1;
        }
        format!("k_{i}")
    }

    /// a + P·k with a first (the user's family notation), each part with proven rewrites.
    fn shifted(&mut self, a: &Json, period: &Json, k: &str) -> Res<P> {
        let step_json = self.exact_json(&value_of(Json::Array(vec![
            Json::str("Multiply"),
            math_json(period).clone(),
            Json::str(k),
        ])))?;
        let step = print_signed(&step_json, &self.with_constants());
        let base = if matches!(math_json(a), Json::Number(x) if *x == 0.0) {
            None
        } else {
            Some(self.exact(a)?)
        };
        let Some(step) = step else {
            return self.exact(&value_of(Json::Array(vec![
                Json::str("Add"),
                math_json(a).clone(),
                step_json,
            ])));
        };
        let magnitude = P::from(step.magnitude);
        let Some(base) = base else {
            return Ok(if step.negative {
                P::new(format!("-{}", magnitude.latex), format!("-{}", magnitude.text))
            } else {
                magnitude
            });
        };
        let sign = if step.negative { "-" } else { "+" };
        Ok(P::new(
            format!("{} {sign} {}", base.latex, magnitude.latex),
            format!("{} {sign} {}", base.text, magnitude.text),
        ))
    }

    // ---- rows ----

    fn push(&mut self, role: Role, depth: usize, p: P) {
        self.rows.push(Row {
            role,
            depth,
            latex: p.latex,
            text: p.text,
        });
    }

    fn solution_row(&mut self, depth: usize, values: &[Json], suffix: &P) -> Res<()> {
        let lhs = self.lhs();
        if values.len() == 1 {
            let (rel, root_decimal) = self.valued(&values[0])?;
            self.push(
                Role::Solution,
                depth,
                P::new(
                    format!("{} {}{}", lhs.latex, rel.latex, suffix.latex),
                    format!("{} {}{}", lhs.text, rel.text, suffix.text),
                ),
            );
            if root_decimal {
                let symbol = math_json(&values[0]).as_str().unwrap_or("").to_string();
                let target = self.targets[0].clone();
                self.inline_definition(depth + 1, &symbol, &target, false)?;
            }
            return Ok(());
        }
        let mut parts = Vec::with_capacity(values.len());
        for v in values {
            parts.push(self.plain_or_root(v)?);
        }
        let approx = self.style == OutputStyle::Decimal || values.iter().any(|v| self.bare_root(v) && !self.copy);
        let latex: Vec<&str> = parts.iter().map(|p| p.latex.as_str()).collect();
        let text: Vec<&str> = parts.iter().map(|p| p.text.as_str()).collect();
        self.push(
            Role::Solution,
            depth,
            P::new(
                format!(
                    "{} {} \\left({}\\right){}",
                    lhs.latex,
                    if approx { "\\approx" } else { "=" },
                    latex.join(", "),
                    suffix.latex
                ),
                format!(
                    "{} {} ({}){}",
                    lhs.text,
                    if approx { "≈" } else { "=" },
                    text.join(", "),
                    suffix.text
                ),
            ),
        );
        if self.copy {
            return Ok(());
        }
        let mut points = BTreeSet::new();
        for (i, v) in values.iter().enumerate() {
            if !self.bare_root(v) || self.decimal(v)?.is_none() {
                continue;
            }
            let symbol = math_json(v).as_str().unwrap_or("").to_string();
            let b = self.binder.get(&symbol).cloned().unwrap_or(Json::Null);
            if field(&b, "kind").as_str() != Some("isolated-real-point") {
                let target = self.targets.get(i).cloned().unwrap_or_default();
                self.inline_definition(depth + 1, &symbol, &target, true)?;
                continue;
            }
            let id = binder_symbols(&b).join(",");
            if !points.insert(id.clone()) {
                continue;
            }
            // One row for a certified system solution, its symbols named by the targets they stand for here.
            let symbols = binder_symbols(&b);
            let mut named = BTreeMap::new();
            for (k, w) in values.iter().enumerate() {
                if let Some(s) = math_json(w).as_str()
                    && symbols.iter().any(|x| x == s)
                {
                    named.insert(s.to_string(), self.targets.get(k).cloned().unwrap_or_default());
                }
            }
            let row = self.describe_point(&b, &named)?;
            self.push(Role::Definition, depth + 1, row);
            if named.len() == symbols.len() {
                self.points_defined.insert(id);
            }
        }
        Ok(())
    }

    /// "the solution of eˣ + sin y − 1 = 0, … with a ≤ x ≤ b, …": a certified system solution, its symbols renamed
    /// (`describePoint`).
    fn describe_point(&mut self, b: &Json, names: &BTreeMap<String, String>) -> Res<P> {
        fn rename(j: &Json, names: &BTreeMap<String, String>) -> Json {
            match j {
                Json::String(s) if names.contains_key(s) => Json::str(names[s].clone()),
                Json::Array(items) => Json::Array(items.iter().map(|x| rename(x, names)).collect()),
                other => other.clone(),
            }
        }
        let mut eqs = Vec::new();
        for e in items(field(b, "equations")) {
            let p = match self.equation(&rename(math_json(e), names))? {
                Some(p) => p,
                None => {
                    let c = canonical_latex(e);
                    P::new(format!("{c} = 0"), format!("{c} = 0"))
                }
            };
            eqs.push(p);
        }
        let symbols = binder_symbols(b);
        let mut bounds = Vec::new();
        for (i, iv) in items(field(b, "box")).iter().enumerate() {
            let own = symbols.get(i).cloned().unwrap_or_default();
            let name = names.get(&own).cloned().unwrap_or(own);
            let v = printed_name(&name);
            let lo = self.exact(field(iv, "lo"))?;
            let hi = self.exact(field(iv, "hi"))?;
            bounds.push(P::new(
                format!("{} \\le {} \\le {}", lo.latex, v.latex, hi.latex),
                format!("{} ≤ {} ≤ {}", lo.text, v.text, hi.text),
            ));
        }
        let join = |ps: &[P], latex: bool, sep: &str| -> String {
            ps.iter()
                .map(|p| if latex { p.latex.as_str() } else { p.text.as_str() })
                .collect::<Vec<_>>()
                .join(sep)
        };
        Ok(P::new(
            format!(
                "\\text{{the solution of }} {}\\text{{ with }} {}",
                join(&eqs, true, ",\\ "),
                join(&bounds, true, ",\\ ")
            ),
            format!(
                "the solution of {} with {}",
                join(&eqs, false, ", "),
                join(&bounds, false, ", ")
            ),
        ))
    }

    /// E = 0 read as a relation (`#equation`): E in the core's canonical term order (the same for every binder,
    /// whatever its symbols), its constant term moved right, and the side with fewer negative terms kept, a positive
    /// constant on a tie (1 − eʸ + sin x = 0 reads eʸ − sin x = 1); without a constant, negative terms move right. Ring
    /// identities only.
    fn equation(&mut self, json: &Json) -> Res<Option<P>> {
        let Some(core) = self.core.as_deref_mut() else {
            return Ok(None);
        };
        let store = &mut core.store;
        let Ok(e) = read_expression(store, json)? else {
            return Ok(None);
        };
        let constant = match store.node(e) {
            Node::Add(args) => args.iter().copied().find(|a| store.number_value(*a).is_some()),
            _ => None,
        };
        let (mut lhs, mut rhs) = match constant {
            None => (e, store.integer(0)?),
            Some(c) => (store.sub(e, c)?, store.neg(c)?),
        };
        let terms = match store.node(lhs) {
            Node::Add(args) => args.clone(),
            _ => vec![lhs],
        };
        let is_negative = |store: &ExpressionStore, t: ExprId| match store.node(t) {
            Node::Mul(args) => store.number_value(args[0]).is_some_and(|q| q.num.is_negative()),
            _ => false,
        };
        let negatives: Vec<ExprId> = terms.iter().copied().filter(|t| is_negative(store, *t)).collect();
        let positives: Vec<ExprId> = terms.iter().copied().filter(|t| !is_negative(store, *t)).collect();
        if constant.is_none() && !negatives.is_empty() && !positives.is_empty() {
            // No constant: the negative terms move right (y − cos(x − y) = 0 reads y = cos(x − y)).
            lhs = store.add(&positives)?;
            let n = store.add(&negatives)?;
            rhs = store.neg(n)?;
        } else if 2 * negatives.len() > terms.len()
            || (2 * negatives.len() == terms.len() && store.number_value(rhs).is_some_and(|q| q.num.is_negative()))
        {
            lhs = store.neg(lhs)?;
            rhs = store.neg(rhs)?;
        }
        let l = write_expression(store, lhs)?;
        let g = write_expression(store, rhs)?;
        let options = EquationPrintOptions::default();
        Ok(
            match (print_equation_math(&l, &options), print_equation_math(&g, &options)) {
                (Some(l), Some(g)) => {
                    let (l, g) = (P::from(l), P::from(g));
                    Some(P::new(
                        format!("{} = {}", l.latex, g.latex),
                        format!("{} = {}", l.text, g.text),
                    ))
                }
                _ => None,
            },
        )
    }

    /// "the 2nd smallest real root of x⁷ − 3x + 1 = 0" under a row that shows the root's decimal.
    fn inline_definition(&mut self, depth: usize, symbol: &str, variable: &str, named: bool) -> Res<()> {
        let b = self.binder.get(&symbol.to_string()).cloned().unwrap_or(Json::Null);
        if field(&b, "kind").as_str() == Some("isolated-real-point") {
            // One coordinate shown alone (a single target): the whole solution, this coordinate named by the target.
            let row = self.describe_point(&b, &BTreeMap::from([(symbol.to_string(), variable.to_string())]))?;
            self.push(Role::Definition, depth, row);
            return Ok(());
        }
        let what = self.describe(&b, variable)?;
        let name = printed_name(variable);
        let row = if named {
            P::new(
                format!("{}:\\ {}", name.latex, what.latex),
                format!("{}: {}", name.text, what.text),
            )
        } else {
            what
        };
        self.push(Role::Definition, depth, row);
        Ok(())
    }

    fn plain_or_root(&mut self, v: &Json) -> Res<P> {
        if self.bare_root(v)
            && !self.copy
            && let Some(d) = self.decimal(v)?
        {
            return Ok(Layout::decimal_text(&d));
        }
        self.plain(v)
    }

    /// A value that is a root binder without a proven closed form.
    fn bare_root(&self, v: &Json) -> bool {
        math_json(v)
            .as_str()
            .is_some_and(|s| self.binder.contains_key(&s.to_string()) && !self.has_form(s))
    }

    // ---- definitions ----

    fn definitions(&mut self) -> Res<()> {
        let mut seen = BTreeSet::new();
        let mut progress = true;
        while progress {
            progress = false;
            for s in self.used.clone() {
                if !seen.insert(s.clone()) {
                    continue;
                }
                progress = true;
                let b = self.binder.get(&s).cloned().unwrap_or(Json::Null);
                self.definition(&b)?;
            }
        }
        Ok(())
    }

    /// Which root a binder is, in words, with its polynomial in `variable`.
    fn describe(&mut self, b: &Json, variable: &str) -> Res<P> {
        let symbol = field(b, "symbol").as_str().unwrap_or("").to_string();
        fn rename(j: &Json, symbol: &str, variable: &str) -> Json {
            match j {
                Json::String(s) if s == symbol => Json::str(variable),
                Json::Array(items) => Json::Array(items.iter().map(|x| rename(x, symbol, variable)).collect()),
                other => other.clone(),
            }
        }
        let kind = field(b, "kind").as_str().unwrap_or("");
        let main = if kind == "isolated-real-root" {
            field(b, "expression")
        } else {
            field(b, "polynomial")
        };
        let options = EquationPrintOptions {
            descending_in: Some(variable.to_string()),
            ..EquationPrintOptions::default()
        };
        let poly = print_equation_math(&rename(math_json(main), &symbol, variable), &options).map_or_else(
            || {
                let l = canonical_latex(main);
                P::new(l.clone(), l)
            },
            P::from,
        );
        let eq = P::new(format!("{} = 0", poly.latex), format!("{} = 0", poly.text));
        match kind {
            "isolated-real-root" => {
                // Certified numerics: the unique zero on its isolating interval (the copy and the screen say the same).
                let lo = self.exact(field(b, "lo"))?;
                let hi = self.exact(field(b, "hi"))?;
                Ok(P::new(
                    format!(
                        "\\text{{the root of }} {}\\text{{ between }} {}\\text{{ and }} {}",
                        eq.latex, lo.latex, hi.latex
                    ),
                    format!("the root of {} between {} and {}", eq.text, lo.text, hi.text),
                ))
            }
            "indexed-real-root" => {
                let index = field(b, "index").as_safe_integer().unwrap_or(1) as usize;
                let which = if index == 1 {
                    "smallest".to_string()
                } else {
                    format!("{} smallest", ordinal(index))
                };
                Ok(P::new(
                    format!("\\text{{the {which} real root of }} {}", eq.latex),
                    format!("the {which} real root of {}", eq.text),
                ))
            }
            "complex-algebraic" => {
                if !self.copy {
                    return Ok(P::new(
                        format!("\\text{{a root of }} {}", eq.latex),
                        format!("a root of {}", eq.text),
                    ));
                }
                let re = self.exact(field(b, "re"))?;
                let im = self.exact(field(b, "im"))?;
                let r = self.exact(field(b, "radius"))?;
                let v = printed_name(variable);
                Ok(P::new(
                    format!(
                        "\\text{{the root of }} {}\\text{{ with }} \\left|{} - \\left({} + {}i\\right)\\right| \\le {}",
                        eq.latex, v.latex, re.latex, im.latex, r.latex
                    ),
                    format!(
                        "the root of {} with |{} - ({} + {}i)| ≤ {}",
                        eq.text, v.text, re.text, im.text, r.text
                    ),
                ))
            }
            _ => {
                let rank = if self.copy { None } else { self.rank(&symbol)? };
                if let Some((index, count)) = rank {
                    if count == 1 {
                        return Ok(P::new(
                            format!("\\text{{the real root of }} {}", eq.latex),
                            format!("the real root of {}", eq.text),
                        ));
                    }
                    let which = if index == 1 {
                        "smallest".to_string()
                    } else if index == count {
                        "largest".to_string()
                    } else {
                        format!("{} smallest", ordinal(index))
                    };
                    return Ok(P::new(
                        format!("\\text{{the {which} real root of }} {}", eq.latex),
                        format!("the {which} real root of {}", eq.text),
                    ));
                }
                let lo = self.exact(field(b, "lo"))?;
                let hi = self.exact(field(b, "hi"))?;
                Ok(P::new(
                    format!(
                        "\\text{{the real root of }} {}\\text{{ in }} \\left({}, {}\\right)",
                        eq.latex, lo.latex, hi.latex
                    ),
                    format!("the real root of {} in ({}, {})", eq.text, lo.text, hi.text),
                ))
            }
        }
    }

    /// Position of a real algebraic binder among the real roots of its minimal polynomial.
    fn rank(&mut self, symbol: &str) -> Res<Option<(usize, usize)>> {
        let Some(core) = self.core.as_deref_mut() else {
            return Ok(None);
        };
        if let Some(known) = core.ranks.get(symbol) {
            return Ok(*known);
        }
        let Some(PointValue::Algebraic { root, .. }) = core.binders.algebraic.get(&symbol.to_string()) else {
            return Ok(None);
        };
        let RootOf::Real(v) = root.as_ref() else {
            return Ok(None);
        };
        let v = v.clone();
        let run = |store: &mut ExpressionStore| -> Res<(usize, usize)> {
            // Every real root of the polynomial counts, also those that the answer leaves out.
            let roots = store.roots.real_roots(&mut store.ctx, &v.poly)?;
            let reals: Vec<_> = roots
                .iter()
                .filter_map(|r| match r {
                    RootOf::Real(r) => Some(r.clone()),
                    RootOf::Complex(_) => None,
                })
                .collect();
            let mut below = 0;
            for r in &reals {
                if compare_real(&mut store.ctx, r, &v)? == std::cmp::Ordering::Less {
                    below += 1;
                }
            }
            Ok((1 + below, reals.len()))
        };
        let found = run(&mut core.store).ok();
        core.ranks.insert(symbol.to_string(), found);
        Ok(found)
    }

    fn definition(&mut self, b: &Json) -> Res<()> {
        if field(b, "kind").as_str() == Some("isolated-real-point") {
            // A certified system solution used inside other values: its symbols with decimals, then the definition.
            let symbols = binder_symbols(b);
            if !self.points_defined.insert(symbols.join(",")) {
                return Ok(());
            }
            let names: Vec<P> = symbols.iter().map(|s| printed_name(s)).collect();
            let mut ds = Vec::new();
            if !self.copy {
                for s in &symbols {
                    ds.push(self.decimal(&value_of(Json::str(s.clone())))?);
                }
            }
            let approx = if !ds.is_empty() && ds.iter().all(Option::is_some) {
                let t: Vec<P> = ds.iter().flatten().map(Layout::decimal_text).collect();
                let latex: Vec<&str> = t.iter().map(|x| x.latex.as_str()).collect();
                let text: Vec<&str> = t.iter().map(|x| x.text.as_str()).collect();
                P::new(
                    format!(" \\approx \\left({}\\right)", latex.join(", ")),
                    format!(" ≈ ({})", text.join(", ")),
                )
            } else {
                P::default()
            };
            let what = self.describe_point(b, &BTreeMap::new())?;
            let latex: Vec<&str> = names.iter().map(|x| x.latex.as_str()).collect();
            let text: Vec<&str> = names.iter().map(|x| x.text.as_str()).collect();
            self.push(
                Role::Definition,
                1,
                P::new(
                    format!("\\left({}\\right){}:\\ {}", latex.join(", "), approx.latex, what.latex),
                    format!("({}){}: {}", text.join(", "), approx.text, what.text),
                ),
            );
            return Ok(());
        }
        let symbol = field(b, "symbol").as_str().unwrap_or("").to_string();
        let name = printed_name(&symbol);
        let d = if self.copy {
            None
        } else {
            self.decimal(&value_of(Json::str(symbol.clone())))?
        };
        let approx = match &d {
            Some(d) => {
                let t = Layout::decimal_text(d);
                P::new(format!(" \\approx {}", t.latex), format!(" ≈ {}", t.text))
            }
            None => P::default(),
        };
        // A root bounding a region's cells is a function of the outer variables: written in its own cell's variable.
        let what = match self.cell_variable.get(&symbol).cloned() {
            None => self.describe(b, &symbol)?,
            Some(variable) => {
                let w = self.describe(b, &variable)?;
                let x = printed_name(&variable);
                P::new(
                    format!("{}\\text{{ in }} {}", w.latex, x.latex),
                    format!("{} in {}", w.text, x.text),
                )
            }
        };
        self.push(
            Role::Definition,
            1,
            P::new(
                format!("{}{}:\\ {}", name.latex, approx.latex, what.latex),
                format!("{}{}: {}", name.text, approx.text, what.text),
            ),
        );
        Ok(())
    }

    /// "Assuming a > 0 and b ≠ 1": the assumptions, laid out like conditions.
    fn assumptions(&mut self) -> Res<()> {
        let rs = items(field(self.primary(), "assumptions"));
        if rs.is_empty() {
            return Ok(());
        }
        let zero = |v: &Json| matches!(v, Json::Number(x) if *x == 0.0);
        let mut parts = Vec::with_capacity(rs.len());
        for r in rs {
            let l = self.exact_json(field(r, "lhs"))?;
            let g = self.exact_json(field(r, "rhs"))?;
            // As one side against 0 (ring identity), so the printer lays it out like a condition: 1 < a reads a > 1.
            let side = if zero(&g) {
                l
            } else if zero(&l) {
                Json::Array(vec![Json::str("Negate"), g])
            } else {
                Json::Array(vec![Json::str("Add"), l, Json::Array(vec![Json::str("Negate"), g])])
            };
            let op_name = field(r, "op").as_str().unwrap_or("eq");
            let printed = print_relation(&side, operator(op_name), &Json::int(0), &self.with_constants());
            parts.push(match printed {
                Some(p) => P::new(p.latex, p.text),
                None => {
                    let sym = match op_name {
                        "ne" => "\\ne",
                        "lt" => "<",
                        "le" => "\\le",
                        _ => "=",
                    };
                    let s = format!(
                        "{} {sym} {}",
                        canonical_latex(field(r, "lhs")),
                        canonical_latex(field(r, "rhs"))
                    );
                    P::new(s.clone(), s)
                }
            });
        }
        let latex: Vec<&str> = parts.iter().map(|p| p.latex.as_str()).collect();
        let text: Vec<&str> = parts.iter().map(|p| p.text.as_str()).collect();
        self.push(
            Role::Assumption,
            0,
            P::new(
                format!("\\text{{Assuming }}{}", latex.join("\\text{ and }")),
                format!("Assuming {}", text.join(" and ")),
            ),
        );
        Ok(())
    }

    /// Lays the document out.
    pub fn build(&mut self) -> Res<()> {
        let o = field(self.primary(), "outcome");
        self.assumptions()?;
        let reason = field(o, "reason").as_str().unwrap_or("").to_string();
        match field(o, "kind").as_str().unwrap_or("") {
            "solved" => self.set(field(o, "set"), 0)?,
            "empty" => self.push(Role::Solution, 0, P::new("\\text{No solution}", "No solution")),
            "undecided" => self
                .rows
                .push(text_row(Role::Message, 0, &format!("Not decided: {reason}"))),
            "incomplete" => self
                .rows
                .push(text_row(Role::Message, 0, &format!("Not solved yet: {reason}"))),
            "unsupported" => self
                .rows
                .push(text_row(Role::Message, 0, &format!("Not supported: {reason}"))),
            "stopped" => {
                let stop = field(o, "stop").as_str().unwrap_or("");
                self.rows.push(text_row(Role::Message, 0, stop_message(stop)));
            }
            _ => {}
        }
        self.definitions()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinals_and_escapes_as_typescript_writes_them() {
        let got: Vec<String> = [1, 2, 3, 4, 11, 12, 13, 21, 22, 111, 112, 101]
            .iter()
            .map(|n| ordinal(*n))
            .collect();
        assert_eq!(
            got,
            [
                "1st", "2nd", "3rd", "4th", "11th", "12th", "13th", "21st", "22nd", "111th", "112th", "101st"
            ]
        );
        assert_eq!(
            escape_text("a\\b{c}$&#^_%~"),
            "a\\textbackslash{}b\\{c\\}\\$\\&\\#\\^\\_\\%\\~"
        );
    }
}
