// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Relation problems (port of `representation/relation.ts`): what is asked, over which domain, about which
//! variables, under which conditions. Problems are immutable and canonical: `>`/`≥` become `<`/`≤` by swapping
//! sides, `=`/`≠` sides are ordered by digest, and every list is sorted and deduplicated. The state hash is a SHA-256
//! over that canonical content, independent of the store's ids.
//!
//! TypeScript's problems carry their store; here the store is passed beside the problem.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use rezanova_contract::json::Json;

use crate::core::execution::{Code, Res, demand};
use crate::core::insertion::InsertionMap;
use crate::core::representation::digest::sha256;
use crate::core::representation::expression::{ExprId, ExpressionStore, is_symbol_name, js_compare};

/// A relation operator; canonical relations use only `Eq`, `Ne`, `Lt` and `Le`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Op {
    /// =
    Eq,
    /// ≠
    Ne,
    /// <
    Lt,
    /// ≤
    Le,
    /// >
    Gt,
    /// ≥
    Ge,
}

impl Op {
    /// The operator's name in TypeScript.
    pub fn name(self) -> &'static str {
        match self {
            Op::Eq => "eq",
            Op::Ne => "ne",
            Op::Lt => "lt",
            Op::Le => "le",
            Op::Gt => "gt",
            Op::Ge => "ge",
        }
    }

    /// The operator named `name`.
    pub fn from_name(name: &str) -> Option<Op> {
        [Op::Eq, Op::Ne, Op::Lt, Op::Le, Op::Gt, Op::Ge]
            .into_iter()
            .find(|o| o.name() == name)
    }

    /// `=` or `≠`.
    pub fn is_equality(self) -> bool {
        matches!(self, Op::Eq | Op::Ne)
    }
}

/// The domain of a problem.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Domain {
    /// ℝ.
    Real,
    /// ℂ.
    Complex,
}

impl Domain {
    /// `real` or `complex`.
    pub fn name(self) -> &'static str {
        match self {
            Domain::Real => "real",
            Domain::Complex => "complex",
        }
    }
}

/// A relation `lhs op rhs` (canonical when built by [`canonical_relation`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Relation {
    /// The operator.
    pub op: Op,
    /// Left side.
    pub lhs: ExprId,
    /// Right side.
    pub rhs: ExprId,
}

/// The kinds of condition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConditionKind {
    /// expr ≠ 0.
    Nonzero,
    /// expr > 0.
    Positive,
    /// expr ≥ 0.
    Nonnegative,
    /// expr = other.
    Equal,
    /// expr ≠ other.
    NotEqual,
    /// expr is defined.
    InDomain,
}

impl ConditionKind {
    /// The kind's name in TypeScript.
    pub fn name(self) -> &'static str {
        match self {
            ConditionKind::Nonzero => "nonzero",
            ConditionKind::Positive => "positive",
            ConditionKind::Nonnegative => "nonnegative",
            ConditionKind::Equal => "equal",
            ConditionKind::NotEqual => "not-equal",
            ConditionKind::InDomain => "in-domain",
        }
    }

    /// Whether the kind compares two expressions.
    pub fn binary(self) -> bool {
        matches!(self, ConditionKind::Equal | ConditionKind::NotEqual)
    }
}

/// A condition: `equal` and `not-equal` compare `expr` with `other`; the other kinds concern `expr` alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Condition {
    /// The kind.
    pub kind: ConditionKind,
    /// The expression.
    pub expr: ExprId,
    /// The other side, for `equal` and `not-equal`.
    pub other: Option<ExprId>,
}

impl Condition {
    /// A one-expression condition.
    pub fn unary(kind: ConditionKind, expr: ExprId) -> Condition {
        Condition {
            kind,
            expr,
            other: None,
        }
    }

    /// A comparison.
    pub fn binary(kind: ConditionKind, expr: ExprId, other: ExprId) -> Condition {
        Condition {
            kind,
            expr,
            other: Some(other),
        }
    }

    /// The condition's expressions.
    pub fn exprs(&self) -> Vec<ExprId> {
        match self.other {
            Some(o) => vec![self.expr, o],
            None => vec![self.expr],
        }
    }
}

/// A generator slot (filled by later slices): a symbol standing for a defining expression.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Generator {
    /// The symbol.
    pub symbol: String,
    /// Its definition.
    pub definition: ExprId,
}

/// A row's formula in negation normal form: relations under ∧, ∨, ∀ and ∃.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Formula {
    /// A relation.
    Rel(Relation),
    /// ∧.
    And(Vec<Formula>),
    /// ∨.
    Or(Vec<Formula>),
    /// ∀ variable.
    Forall(String, Box<Formula>),
    /// ∃ variable.
    Exists(String, Box<Formula>),
}

/// A canonical relation problem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelationProblem {
    /// ℝ or ℂ.
    pub domain: Domain,
    /// The relations, sorted by key.
    pub relations: Vec<Relation>,
    /// The targets, sorted.
    pub targets: Vec<String>,
    /// Free symbols that are not targets, derived.
    pub parameters: Vec<String>,
    /// The conditions.
    pub conditions: Vec<Condition>,
    /// The generators.
    pub generators: Vec<Generator>,
    /// The constraint store slot.
    pub constraints: Vec<Condition>,
    /// Rows with ∧, ∨, ∀ or ∃.
    pub formulas: Vec<Formula>,
    /// The state hash.
    pub hash: String,
}

/// The input of [`relation_problem`].
#[derive(Clone, Debug)]
pub struct ProblemInput {
    /// ℝ or ℂ.
    pub domain: Domain,
    /// The relations (any operator).
    pub relations: Vec<Relation>,
    /// The targets.
    pub targets: Vec<String>,
    /// The conditions.
    pub conditions: Vec<Condition>,
    /// The generators.
    pub generators: Vec<Generator>,
    /// The constraints.
    pub constraints: Vec<Condition>,
    /// The formulas (canonical).
    pub formulas: Vec<Formula>,
}

impl ProblemInput {
    /// A problem input with relations and targets only.
    pub fn new(domain: Domain, relations: Vec<Relation>, targets: Vec<String>) -> ProblemInput {
        ProblemInput {
            domain,
            relations,
            targets,
            conditions: Vec::new(),
            generators: Vec::new(),
            constraints: Vec::new(),
            formulas: Vec::new(),
        }
    }

    /// The input that rebuilds `problem`.
    pub fn of(problem: &RelationProblem) -> ProblemInput {
        ProblemInput {
            domain: problem.domain,
            relations: problem.relations.clone(),
            targets: problem.targets.clone(),
            conditions: problem.conditions.clone(),
            generators: problem.generators.clone(),
            constraints: problem.constraints.clone(),
            formulas: problem.formulas.clone(),
        }
    }
}

/// A formula's canonical key.
pub fn formula_key(store: &ExpressionStore, f: &Formula) -> String {
    match f {
        Formula::Rel(r) => format!("r({})", relation_key(store, r)),
        Formula::And(args) | Formula::Or(args) => {
            let kind = if matches!(f, Formula::And(_)) { "and" } else { "or" };
            format!(
                "{kind}({})",
                args.iter().map(|a| formula_key(store, a)).collect::<Vec<_>>().join(";")
            )
        }
        Formula::Forall(v, body) => format!("forall({v}:{})", formula_key(store, body)),
        Formula::Exists(v, body) => format!("exists({v}:{})", formula_key(store, body)),
    }
}

/// Every relation in a formula, and the variables it binds.
pub fn formula_parts(f: &Formula) -> (Vec<Relation>, BTreeSet<String>) {
    let mut relations = Vec::new();
    let mut bound = BTreeSet::new();
    let mut pending = vec![f];
    while let Some(g) = pending.pop() {
        match g {
            Formula::Rel(r) => relations.push(*r),
            Formula::And(args) | Formula::Or(args) => pending.extend(args.iter()),
            Formula::Forall(v, body) | Formula::Exists(v, body) => {
                bound.insert(v.clone());
                pending.push(body);
            }
        }
    }
    (relations, bound)
}

/// The canonical form of a relation.
pub fn canonical_relation(store: &ExpressionStore, r: &Relation) -> Relation {
    match r.op {
        Op::Gt => Relation {
            op: Op::Lt,
            lhs: r.rhs,
            rhs: r.lhs,
        },
        Op::Ge => Relation {
            op: Op::Le,
            lhs: r.rhs,
            rhs: r.lhs,
        },
        Op::Eq | Op::Ne if store.compare(r.lhs, r.rhs) == Ordering::Greater => Relation {
            op: r.op,
            lhs: r.rhs,
            rhs: r.lhs,
        },
        _ => *r,
    }
}

/// The canonical form of a condition.
pub fn canonical_condition(store: &ExpressionStore, c: &Condition) -> Condition {
    match c.other {
        Some(other) => {
            let (a, b) = if store.compare(c.expr, other) != Ordering::Greater {
                (c.expr, other)
            } else {
                (other, c.expr)
            };
            Condition::binary(c.kind, a, b)
        }
        None => Condition::unary(c.kind, c.expr),
    }
}

/// The negation of a condition, as a condition (None for `in-domain`).
pub fn condition_negation(store: &mut ExpressionStore, c: &Condition) -> Res<Option<Condition>> {
    Ok(match c.kind {
        ConditionKind::Positive => Some(Condition::unary(ConditionKind::Nonnegative, store.neg(c.expr)?)),
        ConditionKind::Nonnegative => Some(Condition::unary(ConditionKind::Positive, store.neg(c.expr)?)),
        ConditionKind::Nonzero => Some(Condition::binary(ConditionKind::Equal, c.expr, store.integer(0)?)),
        ConditionKind::Equal => Some(Condition {
            kind: ConditionKind::NotEqual,
            ..*c
        }),
        ConditionKind::NotEqual => Some(Condition {
            kind: ConditionKind::Equal,
            ..*c
        }),
        ConditionKind::InDomain => None,
    })
}

/// A relation's canonical key.
pub fn relation_key(store: &ExpressionStore, r: &Relation) -> String {
    format!("{}|{}|{}", r.op.name(), store.digest(r.lhs), store.digest(r.rhs))
}

/// A condition's canonical key.
pub fn condition_key(store: &ExpressionStore, c: &Condition) -> String {
    match c.other {
        Some(o) => format!("{}|{}|{}", c.kind.name(), store.digest(c.expr), store.digest(o)),
        None => format!("{}|{}", c.kind.name(), store.digest(c.expr)),
    }
}

fn generator_key(store: &ExpressionStore, g: &Generator) -> String {
    format!("{}|{}", g.symbol, store.digest(g.definition))
}

/// Sorted by key (JavaScript's order) and deduplicated, the last item of a key winning.
fn sorted_unique<T: Clone>(items: Vec<T>, key: impl Fn(&T) -> String) -> Vec<T> {
    let mut by_key: InsertionMap<String, T> = InsertionMap::new();
    for x in items {
        by_key.insert(key(&x), x);
    }
    let mut entries = by_key.into_entries();
    entries.sort_by(|a, b| js_compare(&a.0, &b.0));
    entries.into_iter().map(|(_, v)| v).collect()
}

/// Sorted (JavaScript's order) and deduplicated strings.
pub fn sorted_names(names: impl IntoIterator<Item = String>) -> Vec<String> {
    let set: BTreeSet<String> = names.into_iter().collect();
    let mut v: Vec<String> = set.into_iter().collect();
    v.sort_by(|a, b| js_compare(a, b));
    v
}

fn strings(items: &[String]) -> Json {
    Json::Array(items.iter().map(|s| Json::str(s.clone())).collect())
}

/// Builds a canonical problem.
pub fn relation_problem(store: &mut ExpressionStore, input: ProblemInput) -> Res<RelationProblem> {
    store.ctx.tick(1)?;
    store
        .ctx
        .allocate((input.relations.len() + input.targets.len()) as u64)?;
    let canonical: Vec<Relation> = input.relations.iter().map(|r| canonical_relation(store, r)).collect();
    let relations = sorted_unique(canonical, |r| relation_key(store, r));
    demand(
        input.domain == Domain::Real || relations.iter().all(|r| r.op.is_equality()),
        Code::InvalidInput,
        "order relations need the real domain",
    )?;
    for t in &input.targets {
        demand(is_symbol_name(t), Code::InvalidInput, "target symbol name")?;
    }
    let targets = sorted_names(input.targets.iter().cloned());
    let conditions = sorted_unique(
        input.conditions.iter().map(|c| canonical_condition(store, c)).collect(),
        |c| condition_key(store, c),
    );
    let constraints = sorted_unique(
        input
            .constraints
            .iter()
            .map(|c| canonical_condition(store, c))
            .collect(),
        |c| condition_key(store, c),
    );
    for g in &input.generators {
        demand(is_symbol_name(&g.symbol), Code::InvalidInput, "generator symbol")?;
    }
    let generators = sorted_unique(input.generators.clone(), |g| generator_key(store, g));
    let symbols: BTreeSet<&String> = generators.iter().map(|g| &g.symbol).collect();
    demand(
        symbols.len() == generators.len(),
        Code::InvalidInput,
        "generator defined twice",
    )?;
    let formulas = sorted_unique(input.formulas.clone(), |f| formula_key(store, f));
    let parts: Vec<(Vec<Relation>, BTreeSet<String>)> = formulas.iter().map(formula_parts).collect();
    let bound: BTreeSet<String> = parts.iter().flat_map(|p| p.1.iter().cloned()).collect();
    demand(
        input.domain == Domain::Real || parts.iter().all(|p| p.0.iter().all(|r| r.op.is_equality())),
        Code::InvalidInput,
        "order relations need the real domain",
    )?;
    demand(
        targets.iter().all(|t| !bound.contains(t)),
        Code::InvalidInput,
        "a quantified variable cannot be a target",
    )?;
    let mut roots: Vec<ExprId> = relations.iter().flat_map(|r| [r.lhs, r.rhs]).collect();
    for c in conditions.iter().chain(constraints.iter()) {
        roots.extend(c.exprs());
    }
    roots.extend(generators.iter().map(|g| g.definition));
    let mut taken: BTreeSet<String> = targets.iter().cloned().collect();
    taken.extend(generators.iter().map(|g| g.symbol.clone()));
    // Bound variables are not parameters (a quantified name used free in another row is refused by the input layer).
    let formula_roots: Vec<ExprId> = parts
        .iter()
        .flat_map(|p| p.0.iter().flat_map(|r| [r.lhs, r.rhs]))
        .collect();
    let formula_symbols: Vec<String> = store
        .free_symbols(&formula_roots)?
        .into_iter()
        .filter(|s| !bound.contains(s))
        .collect();
    let mut all = store.free_symbols(&roots)?;
    all.extend(formula_symbols);
    let parameters = sorted_names(all.into_iter().filter(|s| !taken.contains(s)));
    let mut pairs = vec![
        ("v", Json::int(1)),
        ("domain", Json::str(input.domain.name())),
        ("targets", strings(&targets)),
        ("parameters", strings(&parameters)),
        (
            "relations",
            Json::Array(relations.iter().map(|r| Json::str(relation_key(store, r))).collect()),
        ),
        (
            "conditions",
            Json::Array(conditions.iter().map(|c| Json::str(condition_key(store, c))).collect()),
        ),
        (
            "generators",
            Json::Array(generators.iter().map(|g| Json::str(generator_key(store, g))).collect()),
        ),
        (
            "constraints",
            Json::Array(constraints.iter().map(|c| Json::str(condition_key(store, c))).collect()),
        ),
    ];
    if !formulas.is_empty() {
        pairs.push((
            "formulas",
            Json::Array(formulas.iter().map(|f| Json::str(formula_key(store, f))).collect()),
        ));
    }
    let text = Json::object(pairs).to_text();
    let hash = sha256(&mut store.ctx, &text)?;
    Ok(RelationProblem {
        domain: input.domain,
        relations,
        targets,
        parameters,
        conditions,
        generators,
        constraints,
        formulas,
        hash,
    })
}

/// The same problem with some parts replaced (re-canonicalized and re-hashed).
pub fn with_changes(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    change: impl FnOnce(&mut ProblemInput),
) -> Res<RelationProblem> {
    let mut input = ProblemInput::of(problem);
    change(&mut input);
    relation_problem(store, input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::execution::Ctx;

    #[test]
    fn canonical_problems_hash_alike() {
        let mut s = ExpressionStore::new(Ctx::unbounded());
        let x = s.symbol("x").unwrap();
        let a = s.symbol("a").unwrap();
        let two = s.integer(2).unwrap();
        let p = relation_problem(
            &mut s,
            ProblemInput::new(
                Domain::Real,
                vec![Relation {
                    op: Op::Gt,
                    lhs: x,
                    rhs: two,
                }],
                vec!["x".into()],
            ),
        )
        .unwrap();
        let q = relation_problem(
            &mut s,
            ProblemInput::new(
                Domain::Real,
                vec![Relation {
                    op: Op::Lt,
                    lhs: two,
                    rhs: x,
                }],
                vec!["x".into(), "x".into()],
            ),
        )
        .unwrap();
        assert_eq!(p.hash, q.hash);
        assert_eq!(p.relations[0].op, Op::Lt);
        let r = relation_problem(
            &mut s,
            ProblemInput::new(
                Domain::Real,
                vec![Relation {
                    op: Op::Eq,
                    lhs: x,
                    rhs: a,
                }],
                vec!["x".into()],
            ),
        )
        .unwrap();
        assert_eq!(r.parameters, vec!["a"]);
    }
}
