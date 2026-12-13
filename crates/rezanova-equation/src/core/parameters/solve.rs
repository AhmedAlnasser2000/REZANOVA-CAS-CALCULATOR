// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Decide a polynomial or rational problem whose coefficients carry free parameters (port of
//! `core/parameters/solve.ts`, W0C-1 PORT4): a case tree whose conditions are exact conditions on the parameters and
//! whose sets may name the parameters (design rule 8: every pivot on a parameter is a case). One parameter is decided
//! by exact cells, several by sign-condition trees. The proof log is the problem itself; the evidence is the
//! verifier's specialization at samples of every case.

use crate::core::cad::cases::decide_parameters_by_cad;
use crate::core::decide::decide_equation;
use crate::core::decision::rational_form::owners;
use crate::core::decision::solve::decide_polynomial_problem;
use crate::core::execution::Res;
use crate::core::parameters::cells::{CellsResult, ParamCase, decide_cells};
use crate::core::parameters::exclusions::decide_exclusions;
use crate::core::parameters::kernels::decide_kernels;
use crate::core::parameters::outer_power::{PowerResult, decide_outer_power};
use crate::core::parameters::product::decide_product;
use crate::core::parameters::shift::decide_shifted;
use crate::core::parameters::specialize::{parametric_atoms, target_in_kernel};
use crate::core::parameters::tree::decide_tree;
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Condition, ConditionKind, RelationProblem, condition_key};
use crate::core::representation::solution_set::{
    Case, EquationOutcome, SolutionSet, finite_set, normalize_set, resource_outcome, set_key,
};
use crate::core::representation::transform::ProofLogBuilder;

fn incomplete(reason: String) -> EquationOutcome {
    EquationOutcome::IncompleteImplementation(reason)
}

/// The parameters slice (`decideParametricProblem`).
pub fn decide_parametric_problem(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    parametric(store, problem).or_else(resource_outcome)
}

fn parametric(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    if problem.targets.len() != 1 {
        return Ok(incomplete(format!("{}: several target variables", owners::SYSTEMS)));
    }
    if problem.parameters.is_empty() {
        return Ok(EquationOutcome::Unsupported("no parameters".to_string()));
    }
    if !problem.generators.is_empty() || !problem.constraints.is_empty() {
        return Ok(incomplete(
            "generator and constraint tables belong to other slices".to_string(),
        ));
    }
    if target_in_kernel(store, problem)? {
        return Ok(match decide_kernels(store, problem)? {
            CellsResult::Refused(r) => incomplete(r),
            CellsResult::Cases(cases) => {
                let cases = simplify_cases(store, &cases)?;
                case_outcome(store, problem, &cases)?
            }
        });
    }
    // u(x)ⁿ = b: decided through u = w (outer-power decomposition) before anything expands the power.
    let mut decide = |s: &mut ExpressionStore, p: &RelationProblem| decide_equation(s, p);
    match decide_outer_power(store, problem, &mut decide)? {
        Some(PowerResult::Fallback) => {
            // As without the step: the slice, and where its tree refuses with several parameters, the decomposition.
            let plain = decide_without_power(store, problem)?;
            if matches!(plain, EquationOutcome::IncompleteImplementation(_)) && problem.parameters.len() >= 2 {
                return decide_parameters_by_cad(store, problem);
            }
            Ok(plain)
        }
        Some(PowerResult::Refused(out)) => Ok(out),
        Some(PowerResult::Cases(cases)) => {
            let cases = simplify_cases(store, &cases)?;
            case_outcome(store, problem, &cases)
        }
        None => decide_without_power(store, problem),
    }
}

/// The parameters slice after the outer-power step (`decideWithoutPower`).
fn decide_without_power(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    without_power(store, problem).or_else(resource_outcome)
}

fn without_power(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    if problem.parameters.len() >= 2 {
        // Factor first, before anything expands the product: a product equals zero exactly when a factor does.
        let mut decide = |s: &mut ExpressionStore, p: &RelationProblem| decide_parametric_or_polynomial(s, p);
        if let Some(product) = decide_product(store, problem, &mut decide)? {
            let cases = simplify_cases(store, &product)?;
            return case_outcome(store, problem, &cases);
        }
    }
    let atoms = match parametric_atoms(store, problem)? {
        Err(r) => return Ok(incomplete(format!("{}: {}", r.owner, r.detail))),
        Ok((_, atoms)) => atoms,
    };
    if problem.parameters.len() == 1 {
        return Ok(match decide_cells(store, problem, &atoms)? {
            CellsResult::Refused(r) => incomplete(r),
            CellsResult::Cases(cases) => case_outcome(store, problem, &cases)?,
        });
    }
    let mut decide = |s: &mut ExpressionStore, p: &RelationProblem| decide_parametric_problem(s, p);
    if let Some(shifted) = decide_shifted(store, problem, &mut decide)? {
        return Ok(shifted);
    }
    // Exclusions (denominators) beside one equation: split on whether each excluded value is a root.
    let mut tree = |s: &mut ExpressionStore,
                    p: &RelationProblem,
                    a: &[crate::core::parameters::specialize::ParamAtom]| { decide_tree(s, p, a) };
    if let Some(excluded) = decide_exclusions(store, problem, &atoms, &mut tree)? {
        return Ok(match excluded {
            CellsResult::Refused(r) => incomplete(r),
            CellsResult::Cases(cases) => {
                let cases = simplify_cases(store, &cases)?;
                case_outcome(store, problem, &cases)?
            }
        });
    }
    Ok(match decide_tree(store, problem, &atoms)? {
        CellsResult::Refused(r) => incomplete(r),
        CellsResult::Cases(cases) => {
            let cases = simplify_cases(store, &cases)?;
            case_outcome(store, problem, &cases)?
        }
    })
}

fn decide_parametric_or_polynomial(store: &mut ExpressionStore, p: &RelationProblem) -> Res<EquationOutcome> {
    if p.parameters.is_empty() {
        decide_polynomial_problem(store, p)
    } else {
        decide_parametric_problem(store, p)
    }
}

fn is_empty(s: &SolutionSet) -> bool {
    matches!(s, SolutionSet::Finite { points, .. } if points.is_empty())
}

/// The outcome for a list of cases: ∅ when every case is empty, a plain set for one unconditional case, otherwise a
/// case tree (`caseOutcome`).
pub fn case_outcome(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    cases: &[ParamCase],
) -> Res<EquationOutcome> {
    let proof = Box::new(ProofLogBuilder::new(problem).build());
    if cases.iter().all(|c| is_empty(&c.set)) {
        return Ok(EquationOutcome::Empty { proof });
    }
    if cases.len() == 1 && cases[0].conditions.is_empty() {
        return Ok(EquationOutcome::Solved {
            set: normalize_set(store, &cases[0].set, problem.domain)?,
            proof,
        });
    }
    let mut list = Vec::with_capacity(cases.len());
    for c in cases {
        list.push(Case {
            conditions: c.conditions.clone(),
            set: if is_empty(&c.set) {
                finite_set(&problem.targets, Vec::new())?
            } else {
                c.set.clone()
            },
        });
    }
    Ok(EquationOutcome::Solved {
        set: normalize_set(store, &SolutionSet::CaseTree(list), problem.domain)?,
        proof,
    })
}

// ---- merging sign splits ----

/// The signs of `base` a condition allows, or `None` when it does not constrain `base` alone (`signsOf`).
fn signs_of(store: &mut ExpressionStore, c: &Condition, base: ExprId) -> Res<Option<Vec<i32>>> {
    let same = |e: ExprId| e == base;
    let opposite = |store: &mut ExpressionStore, e: ExprId| -> Res<bool> {
        let s = store.add(&[e, base])?;
        Ok(store.number_value(s).is_some_and(|v| v.num.is_zero()))
    };
    Ok(match c.kind {
        ConditionKind::Equal => {
            let zero = c
                .other
                .is_some_and(|o| store.number_value(o).is_some_and(|v| v.num.is_zero()));
            (zero && (same(c.expr) || opposite(store, c.expr)?)).then(|| vec![0])
        }
        ConditionKind::Nonzero => (same(c.expr) || opposite(store, c.expr)?).then(|| vec![-1, 1]),
        ConditionKind::Positive => {
            if same(c.expr) {
                Some(vec![1])
            } else if opposite(store, c.expr)? {
                Some(vec![-1])
            } else {
                None
            }
        }
        ConditionKind::Nonnegative => {
            if same(c.expr) {
                Some(vec![0, 1])
            } else if opposite(store, c.expr)? {
                Some(vec![-1, 0])
            } else {
                None
            }
        }
        _ => None,
    })
}

/// The condition allowing exactly `signs` of `base` (`conditionFor`).
fn condition_for(store: &mut ExpressionStore, base: ExprId, signs: &[i32]) -> Res<Option<Condition>> {
    let mut sorted = signs.to_vec();
    sorted.sort_unstable();
    Ok(match sorted.as_slice() {
        [0] => {
            let zero = store.integer(0u64)?;
            Some(Condition::binary(ConditionKind::Equal, base, zero))
        }
        [1] => Some(Condition::unary(ConditionKind::Positive, base)),
        [-1] => Some(Condition::unary(ConditionKind::Positive, store.neg(base)?)),
        [0, 1] => Some(Condition::unary(ConditionKind::Nonnegative, base)),
        [-1, 0] => Some(Condition::unary(ConditionKind::Nonnegative, store.neg(base)?)),
        [-1, 1] => Some(Condition::unary(ConditionKind::Nonzero, base)),
        _ => None,
    })
}

/// Conditions on one expression intersect into one; an empty intersection drops the case (`intersect`).
fn intersect(store: &mut ExpressionStore, c: &ParamCase) -> Res<Option<ParamCase>> {
    let mut out: Vec<Condition> = Vec::new();
    for k in &c.conditions {
        let mut found = None;
        for (i, o) in out.iter().enumerate() {
            if signs_of(store, o, k.expr)?.is_some() && signs_of(store, k, k.expr)?.is_some() {
                found = Some(i);
                break;
            }
        }
        let Some(i) = found else {
            out.push(*k);
            continue;
        };
        let base = k.expr;
        let sa = signs_of(store, &out[i], base)?.expect("constrains");
        let mut both = Vec::new();
        for v in sa {
            if signs_of(store, k, base)?.expect("constrains").contains(&v) {
                both.push(v);
            }
        }
        if both.is_empty() {
            return Ok(None);
        }
        match condition_for(store, base, &both)? {
            Some(merged) => out[i] = merged,
            None => {
                out.remove(i);
            }
        }
    }
    Ok(Some(ParamCase {
        conditions: out,
        set: c.set.clone(),
    }))
}

/// Sibling cases with the same set that differ only in the sign of one expression merge (a = 0 and a > 0 become
/// a ≥ 0); a condition implied by another on the same expression (a ≠ 0 next to a > 0) is dropped (`simplifyCases`).
pub fn simplify_cases(store: &mut ExpressionStore, input: &[ParamCase]) -> Res<Vec<ParamCase>> {
    let mut cases = Vec::with_capacity(input.len());
    for c in input {
        if let Some(c) = intersect(store, c)? {
            cases.push(c);
        }
    }
    let mut merged = true;
    while merged {
        merged = false;
        'outer: for i in 0..cases.len() {
            for j in i + 1..cases.len() {
                store.ctx.tick(1)?;
                let (a, b) = (&cases[i], &cases[j]);
                if a.conditions.len() != b.conditions.len() || set_key(store, &a.set)? != set_key(store, &b.set)? {
                    continue;
                }
                let a_keys: Vec<String> = a.conditions.iter().map(|k| condition_key(store, k)).collect();
                let b_keys: Vec<String> = b.conditions.iter().map(|k| condition_key(store, k)).collect();
                let only_a: Vec<usize> = (0..a.conditions.len())
                    .filter(|&x| !b_keys.contains(&a_keys[x]))
                    .collect();
                let only_b: Vec<usize> = (0..b.conditions.len())
                    .filter(|&x| !a_keys.contains(&b_keys[x]))
                    .collect();
                if only_a.len() != 1 || only_b.len() != 1 {
                    continue;
                }
                let (ca, cb) = (a.conditions[only_a[0]], b.conditions[only_b[0]]);
                let base = ca.expr;
                let sa = signs_of(store, &ca, base)?;
                let sb = signs_of(store, &cb, base)?;
                let (Some(sa), Some(sb)) = (sa, sb) else {
                    continue;
                };
                if sa.iter().any(|v| sb.contains(v)) {
                    continue;
                }
                let mut all = sa.clone();
                all.extend(sb);
                let union = condition_for(store, base, &all)?;
                let a = &cases[i];
                let mut rest: Vec<Condition> = a
                    .conditions
                    .iter()
                    .enumerate()
                    .filter(|(x, _)| *x != only_a[0])
                    .map(|(_, k)| *k)
                    .collect();
                if let Some(u) = union {
                    rest.push(u);
                }
                let joined = ParamCase {
                    conditions: rest,
                    set: a.set.clone(),
                };
                cases.remove(j);
                cases[i] = joined;
                merged = true;
                break 'outer;
            }
        }
    }
    Ok(cases)
}
