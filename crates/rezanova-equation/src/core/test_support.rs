// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Test fixtures for the ported suites (TypeScript's `test-support.ts` and `decision/test-helpers.ts`): a problem read
//! from MathJSON, decided through the router, verified independently and described exactly as TypeScript's
//! `describe` writes it. Not used by production code.

use rezanova_contract::json::parse;

use crate::core::algebraic::root_of::{RootOf, complex_decimal, real_decimal};
use crate::core::decide::{decide_equation, verify_equation_outcome};
use crate::core::execution::{Ctx, Stop};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::mathjson::{read_expression, read_relations, write_expression};
use crate::core::representation::relation::{Condition, Domain, ProblemInput, RelationProblem, relation_problem};
use crate::core::representation::solution_set::{
    Endpoint, EquationOutcome, Interval, PointValue, RegionCell, SolutionSet,
};

/// TypeScript's `TEST_BUDGET`.
pub(crate) const TEST_BUDGET: u64 = 50_000_000_000;

/// A store with the test budget.
pub(crate) fn store() -> ExpressionStore {
    ExpressionStore::new(Ctx::new(TEST_BUDGET, TEST_BUDGET))
}

/// The relation problem of a MathJSON relation (or list of them) in `targets`.
pub(crate) fn problem_in(s: &mut ExpressionStore, json: &str, domain: Domain, targets: &[&str]) -> RelationProblem {
    let j = parse(json).unwrap_or_else(|e| panic!("{json}: {}", e.message));
    let relations = read_relations(s, &j)
        .unwrap()
        .unwrap_or_else(|r| panic!("{json}: {r:?}"));
    relation_problem(
        s,
        ProblemInput::new(domain, relations, targets.iter().map(|t| t.to_string()).collect()),
    )
    .unwrap()
}

/// A decided and independently verified problem in x.
pub(crate) struct Run {
    pub store: ExpressionStore,
    pub outcome: EquationOutcome,
    pub text: String,
}

/// Decide through the router, verify independently, and describe exactly (each suite's `run`).
pub(crate) fn run_in(json: &str, domain: Domain) -> Run {
    run_for(json, domain, "x")
}

/// [`run_in`] in another target.
pub(crate) fn run_for(json: &str, domain: Domain, target: &str) -> Run {
    let mut s = store();
    let problem = problem_in(&mut s, json, domain, &[target]);
    let outcome = decide_equation(&mut s, &problem).unwrap_or_else(|e| panic!("{json}: {e:?}"));
    let _ =
        verify_equation_outcome(&mut s, &problem, &outcome).unwrap_or_else(|e| panic!("{json}: the verifier: {e:?}"));
    let text = describe(&mut s, &outcome);
    Run {
        store: s,
        outcome,
        text,
    }
}

/// [`run_in`] over ℝ, its description.
pub(crate) fn real(json: &str) -> String {
    run_in(json, Domain::Real).text
}

/// [`run_in`] over ℂ, its description.
pub(crate) fn complex(json: &str) -> String {
    run_in(json, Domain::Complex).text
}

/// An expression read from MathJSON.
pub(crate) fn read(s: &mut ExpressionStore, json: &str) -> ExprId {
    let j = parse(json).unwrap_or_else(|e| panic!("{json}: {}", e.message));
    read_expression(s, &j)
        .unwrap()
        .unwrap_or_else(|r| panic!("{json}: {r:?}"))
}

/// An expression's MathJSON text.
pub(crate) fn mj(s: &mut ExpressionStore, id: ExprId) -> String {
    write_expression(s, id).unwrap().to_text()
}

/// TypeScript's `show`: rationals as n/d, roots by index, irrationals to 6 decimals (computed exactly).
pub(crate) fn show_value(s: &mut ExpressionStore, v: &PointValue) -> String {
    match v {
        PointValue::Rational(r) => {
            if r.den.is_one() {
                r.num.to_string()
            } else {
                format!("{}/{}", r.num, r.den)
            }
        }
        PointValue::Expression(id) => mj(s, *id),
        PointValue::Root(r) => {
            let poly = mj(s, r.poly);
            format!("root{}({poly}, {})", r.index, r.variable)
        }
        PointValue::Algebraic { root, .. } => match &**root {
            RootOf::Real(r) => format!("≈{}", real_decimal(&mut s.ctx, r, 6).unwrap()),
            RootOf::Complex(c) => {
                let (re, im) = complex_decimal(&mut s.ctx, c, 6).unwrap();
                format!("≈{re}{}{im}i", if im.starts_with('-') { "" } else { "+" })
            }
        },
    }
}

/// [`show_value`] of an endpoint.
pub(crate) fn show(s: &mut ExpressionStore, e: &Endpoint) -> String {
    match e {
        Endpoint::Infinity(sign) => if *sign < 0 { "-inf" } else { "+inf" }.into(),
        Endpoint::Value(v) => show_value(s, v),
    }
}

fn bracketed(s: &mut ExpressionStore, lo: &Endpoint, hi: &Endpoint, lo_closed: bool, hi_closed: bool) -> String {
    let (a, b) = (show(s, lo), show(s, hi));
    format!(
        "{}{a}, {b}{}",
        if lo_closed { '[' } else { '(' },
        if hi_closed { ']' } else { ')' }
    )
}

fn interval(s: &mut ExpressionStore, i: &Interval) -> String {
    bracketed(s, &i.lo, &i.hi, i.lo_closed, i.hi_closed)
}

/// TypeScript's `describe`.
pub(crate) fn describe(s: &mut ExpressionStore, outcome: &EquationOutcome) -> String {
    match outcome {
        EquationOutcome::Solved { set, .. } => describe_set(s, set),
        EquationOutcome::Empty { .. } => "empty".into(),
        EquationOutcome::Undecided(r) => format!("undecided: {r}"),
        EquationOutcome::IncompleteImplementation(r) => format!("incomplete-implementation: {r}"),
        EquationOutcome::Unsupported(r) => format!("unsupported: {r}"),
        EquationOutcome::Resource(stop) => format!(
            "resource: {}",
            match stop {
                Stop::Work => "work",
                Stop::Allocation => "allocation",
            }
        ),
    }
}

fn conditions(s: &mut ExpressionStore, list: &[Condition], separator: &str) -> String {
    list.iter()
        .map(|c| {
            let e = mj(s, c.expr);
            let other = c.other.map(|o| format!(" {}", mj(s, o))).unwrap_or_default();
            format!("{separator}{} {e}{other}", c.kind.name())
        })
        .collect::<String>()
}

/// TypeScript's `describeSet`.
pub(crate) fn describe_set(s: &mut ExpressionStore, set: &SolutionSet) -> String {
    match set {
        SolutionSet::Finite { points, .. } => {
            let parts: Vec<String> = points
                .iter()
                .map(|p| {
                    if p.len() == 1 {
                        show_value(s, &p[0])
                    } else {
                        let each: Vec<String> = p.iter().map(|v| show_value(s, v)).collect();
                        format!("({})", each.join(", "))
                    }
                })
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
        SolutionSet::Cofinite { except, .. } => {
            let parts: Vec<String> = except.iter().map(|p| show_value(s, &p[0])).collect();
            format!("C\\{{{}}}", parts.join(", "))
        }
        SolutionSet::Intervals { intervals, .. } => {
            intervals.iter().map(|i| interval(s, i)).collect::<Vec<_>>().join(" ∪ ")
        }
        SolutionSet::PeriodicSet(p) => {
            let points = p.components.iter().all(|c| {
                c.lo_closed && c.hi_closed && {
                    let (a, b) = (show(s, &c.lo), show(s, &c.hi));
                    a == b
                }
            });
            let body = if points {
                let each: Vec<String> = p.components.iter().map(|c| show(s, &c.lo)).collect();
                format!("{{{}}}", each.join(", "))
            } else if p.components.len() == 1 {
                interval(s, &p.components[0])
            } else {
                let each: Vec<String> = p.components.iter().map(|c| interval(s, c)).collect();
                format!("({})", each.join(" ∪ "))
            };
            let full = matches!(p.range.lo, Endpoint::Infinity(_)) && matches!(p.range.hi, Endpoint::Infinity(_));
            let period = show_value(s, &p.period);
            let on = if full {
                String::new()
            } else {
                format!(" on {}", interval(s, &p.range))
            };
            format!("{body} + {period}ℤ{on}")
        }
        SolutionSet::IntervalFamily {
            parameter,
            from,
            to,
            lo,
            hi,
            lo_closed,
            hi_closed,
            ..
        } => {
            let range = match (from, to) {
                (Some(f), Some(t)) => format!("{f} ≤ {parameter} ≤ {t}"),
                (Some(f), None) => format!("{parameter} ≥ {f}"),
                (None, Some(t)) => format!("{parameter} ≤ {t}"),
                (None, None) => format!("{parameter} ∈ ℤ"),
            };
            let (a, b) = (mj(s, *lo), mj(s, *hi));
            format!(
                "⋃ {}{a}, {b}{} : {range}",
                if *lo_closed { '[' } else { '(' },
                if *hi_closed { ']' } else { ')' }
            )
        }
        SolutionSet::RootSet { poly, .. } => format!("roots({})", mj(s, *poly)),
        SolutionSet::CaseTree(cases) => cases
            .iter()
            .map(|c| {
                let conds: Vec<String> = c
                    .conditions
                    .iter()
                    .map(|k| conditions(s, std::slice::from_ref(k), ""))
                    .collect();
                format!("[{}] {}", conds.join(" & "), describe_set(s, &c.set))
            })
            .collect::<Vec<_>>()
            .join(" | "),
        SolutionSet::Periodic {
            values,
            integer_parameters,
            constraints,
            ..
        } => {
            let each: Vec<String> = values.iter().map(|v| mj(s, *v)).collect();
            format!(
                "{{{} : {} ∈ ℤ{}}}",
                each.join(", "),
                integer_parameters.join(", "),
                conditions(s, constraints, ", ")
            )
        }
        SolutionSet::Union(sets) => sets.iter().map(|x| describe_set(s, x)).collect::<Vec<_>>().join(" ∪ "),
        SolutionSet::Parametric {
            values,
            free_parameters,
            constraints,
            ..
        } => {
            let each: Vec<String> = values.iter().map(|v| mj(s, *v)).collect();
            format!(
                "{{({}) : {} free{}}}",
                each.join(", "),
                free_parameters.join(", "),
                conditions(s, constraints, ", ")
            )
        }
        SolutionSet::Cylindrical { variables, cells } => cylinder(s, variables, cells, 0),
        SolutionSet::Truth(v) => if *v { "True" } else { "False" }.into(),
        other => other.kind().to_string(),
    }
}

fn cylinder(s: &mut ExpressionStore, variables: &[String], list: &[RegionCell], depth: usize) -> String {
    list.iter()
        .map(|c| {
            let x = &variables[depth];
            let point = c.lo_closed && c.hi_closed && {
                let (a, b) = (show(s, &c.lo), show(s, &c.hi));
                a == b
            };
            let head = if point {
                format!("{x} = {}", show(s, &c.lo))
            } else {
                format!("{x} ∈ {}", bracketed(s, &c.lo, &c.hi, c.lo_closed, c.hi_closed))
            };
            match &c.children {
                Some(children) if children.len() > 1 => {
                    format!("{head} ∧ ({})", cylinder(s, variables, children, depth + 1))
                }
                Some(children) => format!("{head} ∧ {}", cylinder(s, variables, children, depth + 1)),
                None => head,
            }
        })
        .collect::<Vec<_>>()
        .join(" ∨ ")
}

/// TypeScript's `forms`: the MathJSON of the radical forms attached to a finite set's points (`null` where none), as
/// one JSON array.
pub(crate) fn forms(s: &mut ExpressionStore, outcome: &EquationOutcome) -> String {
    let EquationOutcome::Solved {
        set: SolutionSet::Finite { points, .. },
        ..
    } = outcome
    else {
        return "[]".into();
    };
    let each: Vec<String> = points
        .iter()
        .map(|p| match &p[0] {
            PointValue::Algebraic { form: Some(f), .. } => mj(s, *f),
            _ => "null".into(),
        })
        .collect();
    format!("[{}]", each.join(","))
}

/// The suites' LaTeX rows as the page's reader builds them (`suite_rows.tsv`, printed by TypeScript).
const SUITE_ROWS: &str = include_str!("suite_rows.tsv");

/// A suite's request read through the Rust row reading (`lowerEquation`), in a store on the request's limits (or on
/// `work` instead of its work limit): the store, the problem and the assumptions. `key` is `rows ; … | targets |
/// domain`, with `auto` for the targets the reader chooses.
pub(crate) fn lowered_with(
    key: &str,
    work: Option<u64>,
) -> (
    ExpressionStore,
    RelationProblem,
    Vec<crate::core::representation::relation::Relation>,
) {
    use crate::new_equation::types::read_request;
    use crate::service::input::lower_equation;
    let line = SUITE_ROWS
        .lines()
        .find(|l| l.split('\t').next() == Some(key))
        .unwrap_or_else(|| panic!("no suite row {key}"));
    let json = parse(line.split('\t').nth(1).expect("a request")).expect("JSON");
    let request = read_request(&json).unwrap_or_else(|| panic!("{key}: an invalid request"));
    let mut s = ExpressionStore::new(Ctx::new(work.unwrap_or(request.work), request.allocation));
    let lowered = lower_equation(&mut s, &request).unwrap_or_else(|e| panic!("{key}: {e:?}"));
    (s, lowered.problem, lowered.assumptions)
}

/// [`lowered_with`] on the request's own limits.
pub(crate) fn lowered(
    key: &str,
) -> (
    ExpressionStore,
    RelationProblem,
    Vec<crate::core::representation::relation::Relation>,
) {
    lowered_with(key, None)
}

/// TypeScript's `seeded` (test-support.ts): a deterministic mulberry32 generator for seeded law tests.
pub(crate) struct Seeded {
    state: u32,
}

impl Seeded {
    /// From a seed.
    pub(crate) fn new(seed: u32) -> Seeded {
        Seeded { state: seed }
    }

    /// The next value in [0, 1).
    pub(crate) fn next(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x6d2b_79f5);
        let mut t = self.state;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }

    /// An integer in [lo, hi].
    pub(crate) fn int(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next() * (hi - lo + 1) as f64).floor() as i64
    }

    /// A signed integer with up to `bits` bits.
    pub(crate) fn big(&mut self, bits: u64) -> rezanova_bigint::BigInt {
        use rezanova_bigint::BigInt;
        // v = (v << 16) | word, then the low `bits` bits: v is non-negative, so the mask is a remainder by 2^bits.
        let mut v = BigInt::from(0);
        let mut i = 0;
        while i < bits {
            v = &v.shl(16) + &BigInt::from(self.int(0, 0xffff));
            i += 16;
        }
        v = v.div_rem_floor(&BigInt::from(1).shl(bits)).1;
        if self.next() < 0.5 { -v } else { v }
    }
}
