// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The rows that say what a root is (the `definitions`, `describe`, `describePoint` and `rank` parts of
//! `presentation/layout.ts`): which root of which polynomial, the zero of an expression between two numbers, or the
//! solution of a system in a box. A polynomial's own text comes from [`super::polynomials`].

use std::collections::{BTreeMap, BTreeSet};

use rezanova_contract::json::Json;
use rezanova_display::printer::equation::{EquationPrintOptions, print_equation_math};

use super::{
    Layout, P, Role, What, binder_symbols, canonical_latex, field, items, math_json, ordinal, printed_name, value_of,
};
use crate::core::algebraic::root_of::{RootOf, compare_real};
use crate::core::execution::Res;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::solution_set::PointValue;

impl Layout<'_> {
    /// "the 2nd smallest real root of x⁷ − 3x + 1 = 0" under a row that shows the root's decimal.
    pub(super) fn inline_definition(&mut self, depth: usize, symbol: &str, variable: &str, named: bool) -> Res<()> {
        let b = self.binder.get(&symbol.to_string()).cloned().unwrap_or(Json::Null);
        if field(&b, "kind").as_str() == Some("isolated-real-point") {
            // One coordinate shown alone (a single target): the whole solution, this coordinate named by the target.
            let row = self.describe_point(&b, &BTreeMap::from([(symbol.to_string(), variable.to_string())]))?;
            self.push(Role::Definition, depth, row);
            return Ok(());
        }
        let what = self.describe(&b, variable)?;
        let name = printed_name(variable);
        let prefix = if named {
            P::new(format!("{}:\\ ", name.latex), format!("{}: ", name.text))
        } else {
            P::default()
        };
        self.push_what(Role::Definition, depth, &prefix, what, &P::default());
        Ok(())
    }

    /// "the solution of eˣ + sin y − 1 = 0, … with a ≤ x ≤ b, …": a certified system solution, its symbols renamed
    /// (`describePoint`).
    pub(super) fn describe_point(&mut self, b: &Json, names: &BTreeMap<String, String>) -> Res<P> {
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

    pub(super) fn definitions(&mut self) -> Res<()> {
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

    /// Which root a binder is, in words; an algebraic number's polynomial is written at the end, in `variable` or by
    /// its name ([`polynomials`]).
    fn describe(&mut self, b: &Json, variable: &str) -> Res<What> {
        let symbol = field(b, "symbol").as_str().unwrap_or("").to_string();
        let words = |which: &str| P::new(format!("\\text{{{which} of }} "), format!("{which} of "));
        let kind = field(b, "kind").as_str().unwrap_or("");
        let polynomial = field(b, "polynomial")
            .as_safe_integer()
            .map(|i| (i as usize, variable.to_string()));
        match kind {
            "isolated-real-root" => {
                // Certified numerics: the unique zero on its isolating interval (the copy and the screen say the same).
                let eq = self.own_equation(field(b, "expression"), &symbol, variable);
                let lo = self.exact(field(b, "lo"))?;
                let hi = self.exact(field(b, "hi"))?;
                Ok(What::words(P::new(
                    format!(
                        "\\text{{the root of }} {}\\text{{ between }} {}\\text{{ and }} {}",
                        eq.latex, lo.latex, hi.latex
                    ),
                    format!("the root of {} between {} and {}", eq.text, lo.text, hi.text),
                )))
            }
            "indexed-real-root" => {
                let eq = self.own_equation(field(b, "polynomial"), &symbol, variable);
                let index = field(b, "index").as_safe_integer().unwrap_or(1) as usize;
                let which = if index == 1 {
                    "smallest".to_string()
                } else {
                    format!("{} smallest", ordinal(index))
                };
                Ok(What::words(P::new(
                    format!("\\text{{the {which} real root of }} {}", eq.latex),
                    format!("the {which} real root of {}", eq.text),
                )))
            }
            "complex-algebraic" => {
                if !self.copy {
                    return Ok(What {
                        before: words("a root"),
                        polynomial,
                        after: P::default(),
                    });
                }
                let re = self.exact(field(b, "re"))?;
                let im = self.exact(field(b, "im"))?;
                let r = self.exact(field(b, "radius"))?;
                let v = printed_name(variable);
                Ok(What {
                    before: words("the root"),
                    polynomial,
                    after: P::new(
                        format!(
                            "\\text{{ with }} \\left|{} - \\left({} + {}i\\right)\\right| \\le {}",
                            v.latex, re.latex, im.latex, r.latex
                        ),
                        format!(" with |{} - ({} + {}i)| ≤ {}", v.text, re.text, im.text, r.text),
                    ),
                })
            }
            _ => {
                let rank = if self.copy { None } else { self.rank(&symbol)? };
                if let Some((index, count)) = rank {
                    let which = if count == 1 {
                        "the real root".to_string()
                    } else if index == 1 {
                        "the smallest real root".to_string()
                    } else if index == count {
                        "the largest real root".to_string()
                    } else {
                        format!("the {} smallest real root", ordinal(index))
                    };
                    return Ok(What {
                        before: words(&which),
                        polynomial,
                        after: P::default(),
                    });
                }
                let lo = self.exact(field(b, "lo"))?;
                let hi = self.exact(field(b, "hi"))?;
                Ok(What {
                    before: words("the real root"),
                    polynomial,
                    after: P::new(
                        format!("\\text{{ in }} \\left({}, {}\\right)", lo.latex, hi.latex),
                        format!(" in ({}, {})", lo.text, hi.text),
                    ),
                })
            }
        }
    }

    /// "x + eˣ = 0": a binder's own expression in `variable`, against 0.
    fn own_equation(&self, value: &Json, symbol: &str, variable: &str) -> P {
        fn rename(j: &Json, symbol: &str, variable: &str) -> Json {
            match j {
                Json::String(s) if s == symbol => Json::str(variable),
                Json::Array(items) => Json::Array(items.iter().map(|x| rename(x, symbol, variable)).collect()),
                other => other.clone(),
            }
        }
        let options = EquationPrintOptions {
            descending_in: Some(variable.to_string()),
            ..EquationPrintOptions::default()
        };
        let printed = print_equation_math(&rename(math_json(value), symbol, variable), &options).map_or_else(
            || {
                let l = canonical_latex(value);
                P::new(l.clone(), l)
            },
            P::from,
        );
        P::new(format!("{} = 0", printed.latex), format!("{} = 0", printed.text))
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
        let (what, suffix) = match self.cell_variable.get(&symbol).cloned() {
            None => (self.describe(b, &symbol)?, P::default()),
            Some(variable) => {
                let x = printed_name(&variable);
                let place = P::new(format!("\\text{{ in }} {}", x.latex), format!(" in {}", x.text));
                (self.describe(b, &variable)?, place)
            }
        };
        let prefix = P::new(
            format!("{}{}:\\ ", name.latex, approx.latex),
            format!("{}{}: ", name.text, approx.text),
        );
        self.push_what(Role::Definition, 1, &prefix, what, &suffix);
        Ok(())
    }
}
