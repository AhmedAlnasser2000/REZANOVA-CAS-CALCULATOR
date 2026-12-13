// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A relation problem as a formula over ℚ[x₁ … xₙ] (port of `core/cad/atoms.ts`, W0C-1 PORT4): `variables[j − 1]` is
//! xⱼ, so the first variable is the base of the decomposition. Each relation e op 0 with e = n/d becomes n op 0 (= and
//! ≠) or n·d op 0 (orders), and every base b of a non-positive power adds num(b) ≠ 0 as a conjunct (the natural
//! domain). The plain rows, conditions and domain conjuncts are equational-constraint candidates when they are
//! equations.
//!
//! Quantified rows are put in prenex form: each ∀ or ∃ is pulled out in order of appearance (outer before inner) with
//! its variable renamed apart, which is sound because a bound variable occurs nowhere else; the bound variables become
//! the last levels. A denominator in a bound variable is not decided here (its natural domain would sit under the
//! quantifier). `None` when an expression is not a rational function of the variables.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::core::cad::decompose::{CadAtom, CadFormula, CadProblem, Op, Quantifier};
use crate::core::cad::recursive::{from_mpoly, key};
use crate::core::decision::rules::domain_bases;
use crate::core::execution::{Code, Res, demand};
use crate::core::parameters::mpoly::{fraction_of, multiply};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::formula::formula_roots;
use crate::core::representation::relation::{ConditionKind, Formula, Relation, RelationProblem};

fn condition_op(kind: ConditionKind) -> Op {
    match kind {
        ConditionKind::Nonzero | ConditionKind::NotEqual => Op::Ne,
        ConditionKind::Positive => Op::Gt,
        ConditionKind::Nonnegative => Op::Ge,
        ConditionKind::Equal => Op::Eq,
        ConditionKind::InDomain => unreachable!("skipped"),
    }
}

struct Prenex<'a> {
    taken: BTreeSet<String>,
    bound: Vec<(Quantifier, String)>,
    store: &'a mut ExpressionStore,
}

impl Prenex<'_> {
    fn fresh(&mut self, v: &str) -> String {
        let mut i = 1;
        while self.taken.contains(&format!("{v}_{i}")) {
            i += 1;
        }
        let name = format!("{v}_{i}");
        self.taken.insert(name.clone());
        name
    }

    fn strip(&mut self, f: &Formula, env: &BTreeMap<String, ExprId>) -> Res<Formula> {
        self.store.ctx.tick(1)?;
        Ok(match f {
            Formula::Rel(r) => {
                if env.is_empty() {
                    f.clone()
                } else {
                    let lhs = self.store.substitute(r.lhs, env)?;
                    let rhs = self.store.substitute(r.rhs, env)?;
                    Formula::Rel(Relation { op: r.op, lhs, rhs })
                }
            }
            Formula::And(args) | Formula::Or(args) => {
                let mut out = Vec::with_capacity(args.len());
                for a in args {
                    out.push(self.strip(a, env)?);
                }
                if matches!(f, Formula::And(_)) {
                    Formula::And(out)
                } else {
                    Formula::Or(out)
                }
            }
            Formula::Forall(variable, body) | Formula::Exists(variable, body) => {
                let name = self.fresh(variable);
                let q = if matches!(f, Formula::Forall(..)) {
                    Quantifier::Forall
                } else {
                    Quantifier::Exists
                };
                self.bound.push((q, name.clone()));
                let mut inner = env.clone();
                let s = self.store.symbol(&name)?;
                inner.insert(variable.clone(), s);
                self.strip(body, &inner)?
            }
        })
    }
}

/// The bound variables (renamed apart, outermost first) and the formulas' matrices.
type Prenexed = (Vec<(Quantifier, String)>, Vec<Formula>);

/// The bound variables and the matrices (`prenex`).
fn prenex(store: &mut ExpressionStore, problem: &RelationProblem, variables: &[String]) -> Res<Prenexed> {
    let taken: BTreeSet<String> = variables
        .iter()
        .chain(&problem.parameters)
        .chain(&problem.targets)
        .cloned()
        .collect();
    let mut p = Prenex {
        taken,
        bound: Vec::new(),
        store,
    };
    let mut matrices = Vec::with_capacity(problem.formulas.len());
    for f in &problem.formulas {
        matrices.push(p.strip(f, &BTreeMap::new())?);
    }
    Ok((p.bound, matrices))
}

struct Builder<'a> {
    all: &'a [String],
    levels: &'a [usize],
    n: usize,
    atoms: Vec<CadAtom>,
    index: HashMap<String, usize>,
}

impl Builder<'_> {
    fn atom(&mut self, store: &mut ExpressionStore, e: ExprId, op: Op) -> Res<Option<usize>> {
        let Some(f) = fraction_of(store, e, self.all)? else {
            return Ok(None);
        };
        let p = if matches!(op, Op::Eq | Op::Ne) {
            f.num.clone()
        } else {
            multiply(&mut store.ctx, &f.num, &f.den)?
        };
        let poly = from_mpoly(&mut store.ctx, &p, self.levels, self.n)?;
        let k = format!("{}:{}", op.name(), key(&poly));
        if let Some(&i) = self.index.get(&k) {
            return Ok(Some(i));
        }
        let i = self.atoms.len();
        self.index.insert(k, i);
        self.atoms.push(CadAtom { poly, op });
        Ok(Some(i))
    }

    fn relation(&mut self, store: &mut ExpressionStore, r: &Relation) -> Res<Option<CadFormula>> {
        let e = store.sub(r.lhs, r.rhs)?;
        Ok(self.atom(store, e, r.op)?.map(CadFormula::Atom))
    }

    fn formula(&mut self, store: &mut ExpressionStore, f: &Formula) -> Res<Option<CadFormula>> {
        let args = match f {
            Formula::Rel(r) => return self.relation(store, r),
            Formula::And(args) | Formula::Or(args) => args,
            _ => return Ok(None),
        };
        let mut out = Vec::with_capacity(args.len());
        for a in args {
            out.push(self.formula(store, a)?);
        }
        let Some(out) = out.into_iter().collect::<Option<Vec<_>>>() else {
            return Ok(None);
        };
        Ok(Some(if matches!(f, Formula::And(_)) {
            CadFormula::And(out)
        } else {
            CadFormula::Or(out)
        }))
    }
}

/// The problem's CAD form over `variables` (then the bound variables), or `None` (`cadProblem`).
pub fn cad_problem(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    variables: &[String],
) -> Res<Option<CadProblem>> {
    cad_problem_in(store, problem, variables, None)
}

/// The quantifiers of the problem's bound variables, outermost first, as [`cad_problem`] orders them.
pub fn bound_quantifiers(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    variables: &[String],
) -> Res<Vec<Quantifier>> {
    Ok(prenex(store, problem, variables)?
        .0
        .into_iter()
        .map(|(q, _)| q)
        .collect())
}

/// The blocks of equal quantifiers: the block index of each bound variable, outermost first.
pub fn quantifier_blocks(quantifiers: &[Quantifier]) -> Vec<usize> {
    let mut out = Vec::with_capacity(quantifiers.len());
    let mut block = 0;
    for (i, q) in quantifiers.iter().enumerate() {
        if i > 0 && *q != quantifiers[i - 1] {
            block += 1;
        }
        out.push(block);
    }
    out
}

/// [`cad_problem`] with the bound variables in the order `bound` (indices into [`cad_problem`]'s order), which may
/// only permute variables within a block of equal quantifiers: a reordering across blocks would change the statement.
pub fn cad_problem_in(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    variables: &[String],
    bound_order: Option<&[usize]>,
) -> Res<Option<CadProblem>> {
    let (mut bound, matrices) = prenex(store, problem, variables)?;
    if let Some(order) = bound_order {
        let blocks = quantifier_blocks(&bound.iter().map(|(q, _)| *q).collect::<Vec<_>>());
        let mut seen = vec![false; bound.len()];
        let legal = order.len() == bound.len()
            && order
                .iter()
                .enumerate()
                .all(|(i, &j)| j < bound.len() && !std::mem::replace(&mut seen[j], true) && blocks[j] == blocks[i]);
        demand(
            legal,
            Code::InvalidInput,
            "a bound-variable order must permute within quantifier blocks",
        )?;
        bound = order.iter().map(|&j| bound[j].clone()).collect();
    }
    let all: Vec<String> = variables
        .iter()
        .cloned()
        .chain(bound.iter().map(|(_, name)| name.clone()))
        .collect();
    let n = all.len();
    let levels: Vec<usize> = (1..=n).collect();
    if n == 0 {
        return Ok(None);
    }
    let bound_names: BTreeSet<&String> = bound.iter().map(|(_, name)| name).collect();
    let mut b = Builder {
        all: &all,
        levels: &levels,
        n,
        atoms: Vec::new(),
        index: HashMap::new(),
    };
    let mut conjuncts = Vec::new();
    for r in &problem.relations {
        let Some(a) = b.relation(store, r)? else {
            return Ok(None);
        };
        conjuncts.push(a);
    }
    for c in &problem.conditions {
        if c.kind == ConditionKind::InDomain {
            continue;
        }
        let e = match c.other {
            Some(o) => store.sub(c.expr, o)?,
            None => c.expr,
        };
        let Some(i) = b.atom(store, e, condition_op(c.kind))? else {
            return Ok(None);
        };
        conjuncts.push(CadFormula::Atom(i));
    }
    let mut roots: Vec<ExprId> = problem.relations.iter().flat_map(|r| [r.lhs, r.rhs]).collect();
    roots.extend(matrices.iter().flat_map(formula_roots));
    roots.extend(problem.conditions.iter().flat_map(|c| c.exprs()));
    for base in domain_bases(store, &roots)? {
        // The natural domain of a bound variable would sit under its quantifier: not decided here.
        if store.free_symbols(&[base])?.iter().any(|v| bound_names.contains(v)) {
            return Ok(None);
        }
        let Some(i) = b.atom(store, base, Op::Ne)? else {
            return Ok(None);
        };
        conjuncts.push(CadFormula::Atom(i));
    }
    let constraints: Vec<usize> = if bound.is_empty() {
        conjuncts
            .iter()
            .filter_map(|c| match c {
                CadFormula::Atom(i) if b.atoms[*i].op == Op::Eq => Some(*i),
                _ => None,
            })
            .collect()
    } else {
        Vec::new()
    };
    for f in &matrices {
        let Some(g) = b.formula(store, f)? else {
            return Ok(None);
        };
        conjuncts.push(g);
    }
    Ok(Some(CadProblem {
        n,
        atoms: b.atoms,
        formula: CadFormula::And(conjuncts),
        constraints: Some(constraints),
        quantifiers: if bound.is_empty() {
            None
        } else {
            Some(bound.iter().map(|(q, _)| *q).collect())
        },
    }))
}
