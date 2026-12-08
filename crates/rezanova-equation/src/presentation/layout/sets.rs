//! Sets, regions and point order in the layout (the `set`, `cellCondition`, `region`, `complementary` and `order`
//! parts of `presentation/layout.ts`).

use rezanova_bigint::BigInt;
use rezanova_contract::json::{Json, number_text};
use rezanova_display::printer::equation::{EquationPrintOptions, RelationOperator, print_equation_math};

use super::{Layout, P, Part, Role, field, items, math_json, printed_name};
use crate::core::execution::Res;
use crate::core::representation::solution_set::PointValue;
use crate::presentation::values::order_points;

/// Whether a value is a polynomial with non-negative integer powers (structure only).
fn polynomial(v: &Json) -> bool {
    match v {
        Json::String(_) | Json::Number(_) | Json::Object(_) => true,
        Json::Array(items) => {
            let (h, a) = match items.split_first() {
                Some((h, a)) => (h.as_str(), a),
                None => (None, &[][..]),
            };
            match h {
                Some("Add" | "Multiply" | "Negate") => a.iter().all(polynomial),
                Some("Rational") => true,
                Some("Power") => {
                    let n = match a.get(1) {
                        Some(Json::Number(x)) => *x,
                        Some(e @ Json::Object(_)) => match e.get("num") {
                            Some(Json::String(s)) => s.trim().parse::<f64>().unwrap_or(f64::NAN),
                            _ => f64::NAN,
                        },
                        _ => f64::NAN,
                    };
                    a.first().is_some_and(polynomial) && n.is_finite() && n.fract() == 0.0 && n >= 0.0
                }
                _ => false,
            }
        }
        _ => false,
    }
}

/// Structure with every integer written one way (1 and {num: "1"} are the same number).
fn canon(v: &Json) -> Json {
    match v {
        Json::Number(x) => Json::object(vec![("num", Json::str(number_text(*x)))]),
        Json::Array(items) => Json::Array(items.iter().map(canon).collect()),
        other => other.clone(),
    }
}

fn opposite(op: RelationOperator) -> RelationOperator {
    match op {
        RelationOperator::Gt => RelationOperator::Le,
        RelationOperator::Le => RelationOperator::Gt,
        RelationOperator::Ge => RelationOperator::Lt,
        RelationOperator::Lt => RelationOperator::Ge,
        RelationOperator::Eq => RelationOperator::Ne,
        RelationOperator::Ne => RelationOperator::Eq,
    }
}

fn join(ps: &[P], latex: &str, text: &str) -> P {
    P::new(
        ps.iter().map(|p| p.latex.as_str()).collect::<Vec<_>>().join(latex),
        ps.iter().map(|p| p.text.as_str()).collect::<Vec<_>>().join(text),
    )
}

fn bracket(closed: bool, open: &'static str, shut: &'static str) -> &'static str {
    if closed { open } else { shut }
}

impl Layout<'_> {
    /// Two cases whose single conditions are exact complements, the one with solutions first, or `None` (TIDY1 step 4).
    fn complementary(&mut self, cases: &[Json]) -> Res<Option<[Json; 2]>> {
        let single = |c: &Json| {
            let cs = items(field(c, "conditions"));
            cs.len() == 1 && field(&cs[0], "kind").as_str() != Some("in-domain")
        };
        if cases.len() != 2 || !cases.iter().all(single) {
            return Ok(None);
        }
        // Root definitions print after the last case; under "Otherwise: No solution" they would read as part of it.
        if !items(field(self.primary(), "roots")).is_empty() {
            return Ok(None);
        }
        let mut sides = Vec::with_capacity(2);
        for c in cases {
            let k = &items(field(c, "conditions"))[0];
            let mut json = vec![math_json(field(k, "expr"))];
            if k.has("other") {
                json.push(math_json(field(k, "other")));
            }
            let printed = if json.iter().all(|j| polynomial(j)) {
                Some(self.condition(k)?.0)
            } else {
                None
            };
            sides.push(match printed {
                Some(Part::Relation(r)) => Some(r),
                _ => None,
            });
        }
        let same = |x: &Json, y: &Json| canon(x).to_text() == canon(y).to_text();
        let (Some(a), Some(b)) = (&sides[0], &sides[1]) else {
            return Ok(None);
        };
        if opposite(a.op) != b.op || !same(&a.left_json, &b.left_json) || !same(&a.right_json, &b.right_json) {
            return Ok(None);
        }
        let empty = |s: &Json| field(s, "kind").as_str() == Some("finite") && items(field(s, "points")).is_empty();
        Ok(Some(
            if empty(field(&cases[0], "set")) && !empty(field(&cases[1], "set")) {
                [cases[1].clone(), cases[0].clone()]
            } else {
                [cases[0].clone(), cases[1].clone()]
            },
        ))
    }

    /// Lays out a set at `depth`.
    pub(super) fn set(&mut self, s: &Json, depth: usize) -> Res<()> {
        let lhs = self.lhs();
        let space = self.space();
        match field(s, "kind").as_str().unwrap_or("") {
            "finite" => {
                let points = items(field(s, "points"));
                if points.is_empty() {
                    self.push(Role::Solution, depth, P::new("\\text{No solution}", "No solution"));
                    return Ok(());
                }
                for p in self.order(points)? {
                    self.solution_row(depth, items(&p), &P::default())?;
                }
            }
            "cofinite" => {
                let all = if self.targets.len() == 1 {
                    format!(
                        "All {} numbers",
                        if self.domain == crate::core::representation::evaluate::EvaluationDomain::Real {
                            "real"
                        } else {
                            "complex"
                        }
                    )
                } else {
                    format!("All {}", lhs.text)
                };
                let except = items(field(s, "except"));
                if except.is_empty() {
                    self.push(Role::Solution, depth, P::new(format!("\\text{{{all}}}"), all));
                    return Ok(());
                }
                let mut ex = Vec::new();
                for p in self.order(except)? {
                    let p = items(&p).to_vec();
                    if p.len() == 1 {
                        ex.push(self.plain(&p[0])?);
                    } else {
                        let mut latex = Vec::with_capacity(p.len());
                        for v in &p {
                            latex.push(self.plain(v)?.latex);
                        }
                        let mut text = Vec::with_capacity(p.len());
                        for v in &p {
                            text.push(self.plain(v)?.text);
                        }
                        ex.push(P::new(
                            format!("\\left({}\\right)", latex.join(", ")),
                            format!("({})", text.join(", ")),
                        ));
                    }
                }
                let e = join(&ex, ", ", ", ");
                self.push(
                    Role::Solution,
                    depth,
                    P::new(
                        format!("\\text{{{all} except }}{}", e.latex),
                        format!("{all} except {}", e.text),
                    ),
                );
            }
            "intervals" => {
                let intervals = items(field(s, "intervals"));
                if intervals.len() == 1 && Layout::whole(&intervals[0]) {
                    self.push(
                        Role::Solution,
                        depth,
                        P::new("\\text{All real numbers}", "All real numbers"),
                    );
                    return Ok(());
                }
                let mut parts = Vec::with_capacity(intervals.len());
                for i in intervals {
                    parts.push(self.interval(i)?);
                }
                let u = join(&parts, " \\cup ", " ∪ ");
                self.push(
                    Role::Solution,
                    depth,
                    P::new(
                        format!("{} \\in {}", lhs.latex, u.latex),
                        format!("{} ∈ {}", lhs.text, u.text),
                    ),
                );
            }
            "union" => {
                for x in items(field(s, "sets")) {
                    self.set(x, depth)?;
                }
            }
            "case-tree" => {
                let cases = items(field(s, "cases"));
                if let Some([first, second]) = self.complementary(cases)? {
                    let cond = self.conditions(items(field(&first, "conditions")))?;
                    self.push(
                        Role::Case,
                        depth,
                        P::new(
                            format!("\\text{{If }} {}\\text{{:}}", cond.latex),
                            format!("If {}:", cond.text),
                        ),
                    );
                    self.set(field(&first, "set"), depth + 1)?;
                    self.push(Role::Case, depth, P::new("\\text{Otherwise:}", "Otherwise:"));
                    self.set(field(&second, "set"), depth + 1)?;
                    return Ok(());
                }
                for c in cases {
                    let conditions = items(field(c, "conditions"));
                    if conditions.is_empty() {
                        self.set(field(c, "set"), depth)?;
                        continue;
                    }
                    let cond = self.conditions(conditions)?;
                    self.push(
                        Role::Case,
                        depth,
                        P::new(
                            format!("\\text{{If }} {}\\text{{:}}", cond.latex),
                            format!("If {}:", cond.text),
                        ),
                    );
                    self.set(field(c, "set"), depth + 1)?;
                }
            }
            "periodic-set" => {
                let k = self.fresh("k");
                let kp = printed_name(&k);
                let range_json = field(s, "range");
                let range = if Layout::whole(range_json) {
                    P::default()
                } else {
                    let r = self.interval(range_json)?;
                    P::new(
                        format!(",\\ {} \\in {}", lhs.latex, r.latex),
                        format!(", {} ∈ {}", lhs.text, r.text),
                    )
                };
                let tail = P::new(
                    format!(",\\ {} \\in \\mathbb{{Z}}{}", kp.latex, range.latex),
                    format!(", {} ∈ ℤ{}", kp.text, range.text),
                );
                let period = field(s, "period");
                for c in items(field(s, "components")) {
                    let (lo, hi) = (field(c, "lo"), field(c, "hi"));
                    let is_value = |e: &Json| field(e, "kind").as_str() == Some("value");
                    if is_value(lo)
                        && is_value(hi)
                        && math_json(field(lo, "value")).to_text() == math_json(field(hi, "value")).to_text()
                    {
                        let v = self.shifted(field(lo, "value"), period, &k)?;
                        self.push(
                            Role::Solution,
                            depth,
                            P::new(
                                format!("{} = {}{}", lhs.latex, v.latex, tail.latex),
                                format!("{} = {}{}", lhs.text, v.text, tail.text),
                            ),
                        );
                    } else {
                        let l = if is_value(lo) {
                            self.shifted(field(lo, "value"), period, &k)?
                        } else {
                            self.endpoint(lo)?
                        };
                        let h = if is_value(hi) {
                            self.shifted(field(hi, "value"), period, &k)?
                        } else {
                            self.endpoint(hi)?
                        };
                        let (lc, hc) = (
                            field(c, "loClosed").as_bool().unwrap_or(false),
                            field(c, "hiClosed").as_bool().unwrap_or(false),
                        );
                        self.push(
                            Role::Solution,
                            depth,
                            P::new(
                                format!(
                                    "{} \\in \\left{}{}, {}\\right{}{}",
                                    lhs.latex,
                                    bracket(lc, "[", "("),
                                    l.latex,
                                    h.latex,
                                    bracket(hc, "]", ")"),
                                    tail.latex
                                ),
                                format!(
                                    "{} ∈ {}{}, {}{}{}",
                                    lhs.text,
                                    bracket(lc, "[", "("),
                                    l.text,
                                    h.text,
                                    bracket(hc, "]", ")"),
                                    tail.text
                                ),
                            ),
                        );
                    }
                }
            }
            "interval-family" => {
                let lo = self.exact(field(s, "lo"))?;
                let hi = self.exact(field(s, "hi"))?;
                let parameter = field(s, "parameter").as_str().unwrap_or("").to_string();
                let kp = printed_name(&parameter);
                let int = |key: &str| field(s, key).as_str().map(str::to_string);
                let plus = |t: &str, d: i64| {
                    t.parse::<BigInt>()
                        .map(|n| (n + BigInt::from(d)).to_string())
                        .unwrap_or_default()
                };
                let range = match (int("from"), int("to")) {
                    (Some(f), Some(t)) => Some(format!("{f}, …, {t}")),
                    (Some(f), None) => Some(format!("{f}, {}, {}, …", plus(&f, 1), plus(&f, 2))),
                    (None, Some(t)) => Some(format!("…, {}, {t}", plus(&t, -1))),
                    (None, None) => None,
                };
                let tail = match range {
                    Some(r) => P::new(
                        format!(",\\ {} = {}", kp.latex, r.replacen('…', "\\ldots", 1)),
                        format!(", {} = {r}", kp.text),
                    ),
                    None => P::new(
                        format!(",\\ {} \\in \\mathbb{{Z}}", kp.latex),
                        format!(", {} ∈ ℤ", kp.text),
                    ),
                };
                let (lc, hc) = (
                    field(s, "loClosed").as_bool().unwrap_or(false),
                    field(s, "hiClosed").as_bool().unwrap_or(false),
                );
                self.push(
                    Role::Solution,
                    depth,
                    P::new(
                        format!(
                            "{} \\in \\left{}{}, {}\\right{}{}",
                            lhs.latex,
                            bracket(lc, "[", "("),
                            lo.latex,
                            hi.latex,
                            bracket(hc, "]", ")"),
                            tail.latex
                        ),
                        format!(
                            "{} ∈ {}{}, {}{}{}",
                            lhs.text,
                            bracket(lc, "[", "("),
                            lo.text,
                            hi.text,
                            bracket(hc, "]", ")"),
                            tail.text
                        ),
                    ),
                );
            }
            "root-set" => {
                let polynomial_value = field(s, "polynomial");
                let options = EquationPrintOptions {
                    descending_in: self.targets.first().cloned(),
                    ..EquationPrintOptions::default()
                };
                let poly = match print_equation_math(math_json(polynomial_value), &options) {
                    Some(p) => P::from(p),
                    None => self.exact(polynomial_value)?,
                };
                self.push(
                    Role::Solution,
                    depth,
                    P::new(
                        format!("{}\\text{{ is any root of }} {} = 0", lhs.latex, poly.latex),
                        format!("{} is any root of {} = 0", lhs.text, poly.text),
                    ),
                );
            }
            "periodic" => {
                let ks: Vec<P> = items(field(s, "integerParameters"))
                    .iter()
                    .map(|k| printed_name(k.as_str().unwrap_or("")))
                    .collect();
                let mut vals = Vec::new();
                for v in items(field(s, "values")) {
                    vals.push(self.exact(v)?);
                }
                let value = if vals.len() == 1 {
                    vals[0].clone()
                } else {
                    let j = join(&vals, ", ", ", ");
                    P::new(format!("\\left({}\\right)", j.latex), format!("({})", j.text))
                };
                let constraints = items(field(s, "constraints"));
                let wh = if constraints.is_empty() {
                    P::default()
                } else {
                    let c = self.conditions(constraints)?;
                    P::new(format!(",\\ {}", c.latex), format!(", {}", c.text))
                };
                let k = join(&ks, ", ", ", ");
                self.push(
                    Role::Solution,
                    depth,
                    P::new(
                        format!(
                            "{} = {},\\ {} \\in \\mathbb{{Z}}{}",
                            lhs.latex, value.latex, k.latex, wh.latex
                        ),
                        format!("{} = {}, {} ∈ ℤ{}", lhs.text, value.text, k.text, wh.text),
                    ),
                );
            }
            "parametric" => {
                let free_names: Vec<String> = items(field(s, "freeParameters"))
                    .iter()
                    .filter_map(|f| f.as_str().map(str::to_string))
                    .collect();
                let free: Vec<P> = free_names.iter().map(|f| printed_name(f)).collect();
                let variables: Vec<String> = items(field(s, "variables"))
                    .iter()
                    .filter_map(|t| t.as_str().map(str::to_string))
                    .collect();
                let values = items(field(s, "values"));
                let mut parts = Vec::new();
                for (i, t) in variables.iter().enumerate() {
                    if free_names.contains(t) {
                        continue;
                    }
                    let n = printed_name(t);
                    let e = self.exact(values.get(i).unwrap_or(&Json::Null))?;
                    parts.push(P::new(
                        format!("{} = {}", n.latex, e.latex),
                        format!("{} = {}", n.text, e.text),
                    ));
                }
                let f = join(&free, ", ", ", ");
                parts.push(P::new(
                    format!("{} \\in {}", f.latex, space.latex),
                    format!("{} ∈ {}", f.text, space.text),
                ));
                let constraints = items(field(s, "constraints"));
                if !constraints.is_empty() {
                    parts.push(self.conditions(constraints)?);
                }
                let j = join(&parts, ",\\ ", ", ");
                self.push(Role::Solution, depth, j);
            }
            "reduced-form" => {
                let mut parts = Vec::new();
                for r in items(field(s, "relations")) {
                    let a = self.exact(field(r, "lhs"))?;
                    let b = self.exact(field(r, "rhs"))?;
                    let (l, t) = match field(r, "op").as_str().unwrap_or("eq") {
                        "ne" => ("\\ne", "≠"),
                        "lt" => ("<", "<"),
                        "le" => ("\\le", "≤"),
                        _ => ("=", "="),
                    };
                    parts.push(P::new(
                        format!("{} {l} {}", a.latex, b.latex),
                        format!("{} {t} {}", a.text, b.text),
                    ));
                }
                let conditions = items(field(s, "conditions"));
                if !conditions.is_empty() {
                    parts.push(self.conditions(conditions)?);
                }
                let j = join(&parts, ",\\ ", ", ");
                self.push(
                    Role::Solution,
                    depth,
                    P::new(
                        format!("\\text{{Equivalent to: }} {}", j.latex),
                        format!("Equivalent to: {}", j.text),
                    ),
                );
            }
            "unconfirmed" => {
                let suffix = P::new("\\ \\text{(candidate, not confirmed)}", " (candidate, not confirmed)");
                for c in items(field(s, "candidates")) {
                    self.solution_row(depth, items(field(c, "point")), &suffix)?;
                }
            }
            "cylindrical" => self.region(items(field(s, "cells")), depth, 0, &[])?,
            "truth" => {
                let p = if field(s, "value").as_bool() == Some(true) {
                    P::new("\\text{True}", "True")
                } else {
                    P::new("\\text{False}", "False")
                };
                self.push(Role::Solution, depth, p);
            }
            _ => {}
        }
        Ok(())
    }

    // ---- regions ----

    /// One cell's condition on its variable: x = a, a < x ≤ b, x > a, or nothing for the whole line.
    fn cell_condition(&mut self, c: &Json, depth: usize) -> Res<Option<P>> {
        let x = self.targets.get(depth).cloned().unwrap_or_default();
        let v = printed_name(&x);
        let (lo, hi) = (field(c, "lo"), field(c, "hi"));
        for e in [lo, hi] {
            if field(e, "kind").as_str() == Some("value")
                && let Some(s) = math_json(field(e, "value")).as_str()
                && self
                    .binder
                    .get(&s.to_string())
                    .is_some_and(|b| field(b, "kind").as_str() == Some("indexed-real-root"))
            {
                self.cell_variable.insert(s.to_string(), x.clone());
            }
        }
        let (lc, hc) = (
            field(c, "loClosed").as_bool().unwrap_or(false),
            field(c, "hiClosed").as_bool().unwrap_or(false),
        );
        let is_value = |e: &Json| field(e, "kind").as_str() == Some("value");
        if is_value(lo)
            && is_value(hi)
            && lc
            && hc
            && math_json(field(lo, "value")).to_text() == math_json(field(hi, "value")).to_text()
        {
            let a = self.plain(field(lo, "value"))?;
            return Ok(Some(P::new(
                format!("{} = {}", v.latex, a.latex),
                format!("{} = {}", v.text, a.text),
            )));
        }
        let l = if is_value(lo) {
            Some(self.plain(field(lo, "value"))?)
        } else {
            None
        };
        let h = if is_value(hi) {
            Some(self.plain(field(hi, "value"))?)
        } else {
            None
        };
        let lop = if lc { ("\\le", "≤") } else { ("<", "<") };
        let hip = if hc { ("\\le", "≤") } else { ("<", "<") };
        Ok(match (l, h) {
            (Some(l), Some(h)) => Some(P::new(
                format!("{} {} {} {} {}", l.latex, lop.0, v.latex, hip.0, h.latex),
                format!("{} {} {} {} {}", l.text, lop.1, v.text, hip.1, h.text),
            )),
            (Some(l), None) => Some(P::new(
                format!("{} {} {}", v.latex, if lc { "\\ge" } else { ">" }, l.latex),
                format!("{} {} {}", v.text, if lc { "≥" } else { ">" }, l.text),
            )),
            (None, Some(h)) => Some(P::new(
                format!("{} {} {}", v.latex, hip.0, h.latex),
                format!("{} {} {}", v.text, hip.1, h.text),
            )),
            (None, None) => None,
        })
    }

    /// A cylindrical region, in the form of Mathematica's Reduce: one row per alternative, the cells' conditions
    /// joined by "and" from the first variable on; where a cell branches, its condition heads the rows of its
    /// alternatives. Alternatives after the first read "or".
    fn region(&mut self, cells: &[Json], depth: usize, level: usize, prefix: &[P]) -> Res<()> {
        for (i, c) in cells.iter().enumerate() {
            let own = self.cell_condition(c, level)?;
            let mut parts: Vec<P> = prefix.to_vec();
            if let Some(own) = own {
                parts.push(own);
            }
            let or = if i > 0 {
                P::new("\\text{or }", "or ")
            } else {
                P::default()
            };
            // A chain of single children reads as one row.
            let mut chain = parts;
            let mut cur = c.clone();
            let mut l = level;
            while let Some(children) = cur.get("children").and_then(Json::as_array)
                && children.len() == 1
            {
                cur = children[0].clone();
                l += 1;
                if let Some(k) = self.cell_condition(&cur, l)? {
                    chain.push(k);
                }
            }
            let joined = if chain.is_empty() {
                None
            } else {
                Some(join(&chain, "\\text{ and }", " and "))
            };
            let Some(children) = cur.get("children").and_then(Json::as_array).map(<[Json]>::to_vec) else {
                let all = joined.unwrap_or_else(|| {
                    let lhs = self.lhs();
                    P::new(format!("\\text{{All }} {}", lhs.latex), format!("All {}", lhs.text))
                });
                self.push(
                    Role::Solution,
                    depth,
                    P::new(format!("{}{}", or.latex, all.latex), format!("{}{}", or.text, all.text)),
                );
                continue;
            };
            if let Some(head) = &joined {
                self.push(
                    Role::Case,
                    depth,
                    P::new(
                        format!("{}{}\\text{{ and:}}", or.latex, head.latex),
                        format!("{}{} and:", or.text, head.text),
                    ),
                );
            }
            self.region(&children, if joined.is_some() { depth + 1 } else { depth }, l + 1, &[])?;
        }
        Ok(())
    }

    /// The points in display order.
    fn order(&mut self, points: &[Json]) -> Res<Vec<Json>> {
        if self.core.is_none() {
            return Ok(points.to_vec());
        }
        let mut values: Vec<Vec<PointValue>> = Vec::with_capacity(points.len());
        let mut placeable = true;
        for p in points {
            let mut vs = Vec::new();
            for v in items(p) {
                match self.point_value(v)? {
                    Some(x) => vs.push(x),
                    None => placeable = false,
                }
            }
            values.push(vs);
        }
        if !placeable {
            return Ok(points.to_vec());
        }
        let domain = self.domain;
        let core = self.core.as_deref_mut().expect("core");
        let order = order_points(&mut core.store, &values, domain)?;
        Ok(order.into_iter().map(|i| points[i].clone()).collect())
    }
}
