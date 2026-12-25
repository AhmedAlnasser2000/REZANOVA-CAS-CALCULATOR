// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Conditions on two or more letters as signs (W3a task 3, design §5, owner's decision 5). Every cell of the letters
//! gets its answer from the decomposition; cells with the same answer form a group. The decomposition's projection
//! polynomials of the letter levels keep their sign on every cell, so a sign read at a cell's sample holds on the
//! whole cell, and no candidate has to be added to the decomposition. For each group, cell by cell, a cover picks the
//! fewest sign conditions that exclude every cell of every other group (Brown's thesis, §5.2): among the polynomials,
//! lowest degree first, the condition excluding the most cells, and among equals the weakest (≥, ≠ before >), which
//! holds on more cells of its own group; a cell its group's earlier conditions already hold on needs none of its own.
//! Each case also excludes the cells of its own group that an earlier case holds on, so cases never overlap. A cell
//! whose lifting stopped early has no sign for the polynomials above it; the caller then lifts the decomposition in
//! full (the design's rule 4), and such signs are never used. When signs cannot tell two groups apart, `None`: the
//! caller keeps today's bounds.
//! A condition linear in one letter with a numeric coefficient is written as a bound on that letter (b > −a²/4).

use rezanova_bigint::BigInt;

use crate::core::cad::decompose::{CadCell, Decomposition};
use crate::core::cad::fiber::sign_at;
use crate::core::cad::recursive::to_expression;
use crate::core::cad::region::Desc;
use crate::core::execution::Res;
use crate::core::parameters::cells::ParamCase;
use crate::core::parameters::mpoly::{coefficients_in, constant_value, degree_in, exps, fraction_of};
use crate::core::representation::evaluate::ExactValue;
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Condition, ConditionKind, Domain};
use crate::core::representation::solution_set::{SolutionSet, normalize_set, set_key};

/// One cell of the letters: its sample (shorter when its lifting stopped early) and its answer.
pub struct LetterCell {
    /// x₁ … x_level of the cell's sample point.
    pub sample: Vec<ExactValue>,
    /// The unknowns' answer over the cell.
    pub set: SolutionSet,
}

/// The cells of the first `p` levels, walked under their (merged) description: a piece covers a range of its stack's
/// cells, and a description fixed above the letters (every value of the unknowns, or none) covers every cell below
/// it. Each cell carries the answer of the region it lies in; `None` when the two do not line up.
pub fn letter_cells(
    cell: &CadCell,
    desc: &Desc,
    level: usize,
    p: usize,
    answer: &mut dyn FnMut(&Desc) -> Res<SolutionSet>,
    out: &mut Vec<LetterCell>,
) -> Res<Option<()>> {
    let stack = cell.children.as_deref().unwrap_or(&[]);
    if level == p || (stack.is_empty() && !matches!(desc, Desc::Pieces(_))) {
        out.push(LetterCell {
            sample: cell.sample.clone(),
            set: answer(desc)?,
        });
        return Ok(Some(()));
    }
    match desc {
        Desc::Pieces(pieces) => {
            for piece in pieces {
                let (from, to) = piece.cells;
                if to >= stack.len() || from > to {
                    return Ok(None);
                }
                for c in &stack[from..=to] {
                    if letter_cells(c, &piece.desc, level + 1, p, answer, out)?.is_none() {
                        return Ok(None);
                    }
                }
            }
            Ok(Some(()))
        }
        all_or_none => {
            for c in stack {
                if letter_cells(c, all_or_none, level + 1, p, answer, out)?.is_none() {
                    return Ok(None);
                }
            }
            Ok(Some(()))
        }
    }
}

/// A sign condition's form.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Form {
    Gt,
    Lt,
    Eq,
    Ge,
    Le,
    Ne,
}

impl Form {
    fn holds(self, s: i32) -> bool {
        match self {
            Form::Gt => s > 0,
            Form::Lt => s < 0,
            Form::Eq => s == 0,
            Form::Ge => s >= 0,
            Form::Le => s <= 0,
            Form::Ne => s != 0,
        }
    }
}

/// The cases of the letters as sign conditions on the projection's letter polynomials; `None` when signs cannot tell
/// two answers apart.
pub fn sign_cases(
    store: &mut ExpressionStore,
    d: &Decomposition,
    letters: &[String],
    cells: Vec<LetterCell>,
) -> Res<Option<Vec<ParamCase>>> {
    let p = letters.len();
    // Groups by answer.
    let mut keys = Vec::with_capacity(cells.len());
    for c in &cells {
        let n = normalize_set(store, &c.set, Domain::Real)?;
        keys.push(set_key(store, &n)?);
    }
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut group_keys: Vec<String> = Vec::new();
    for (i, k) in keys.iter().enumerate() {
        match group_keys.iter().position(|g| g == k) {
            Some(g) => groups[g].push(i),
            None => {
                group_keys.push(k.clone());
                groups.push(vec![i]);
            }
        }
    }
    if groups.len() == 1 {
        return Ok(Some(vec![ParamCase {
            conditions: Vec::new(),
            set: cells[0].set.clone(),
        }]));
    }
    // Candidates: the letter levels' projection polynomials, lowest total degree first.
    let mut candidates: Vec<(i64, usize, ExprId)> = Vec::new();
    let mut polys = Vec::new();
    for level in 1..=p {
        for f in d.projection.basis.get(level - 1).into_iter().flatten() {
            let e = to_expression(store, f, level, letters)?;
            let degree = match fraction_of(store, e, letters)? {
                Some(fr) => fr
                    .num
                    .terms
                    .keys()
                    .map(|k| exps(k).iter().sum::<i64>())
                    .max()
                    .unwrap_or(0),
                None => i64::MAX,
            };
            candidates.push((degree, level, e));
            polys.push((f.clone(), level));
        }
    }
    let mut order: Vec<usize> = (0..candidates.len()).collect();
    order.sort_by_key(|&i| (candidates[i].0, candidates[i].1));
    // Signs: cell × candidate, `None` above a cell whose lifting stopped.
    let mut signs = Vec::with_capacity(cells.len());
    for c in &cells {
        let mut row = Vec::with_capacity(polys.len());
        for (f, level) in &polys {
            row.push(if c.sample.len() >= *level {
                Some(sign_at(&mut store.ctx, f, *level, &c.sample[..*level])?)
            } else {
                None
            });
        }
        signs.push(row);
    }
    let forms = [Form::Ge, Form::Le, Form::Ne, Form::Gt, Form::Lt, Form::Eq];
    let mut cases = Vec::new();
    for group in &groups {
        let others: Vec<usize> = (0..cells.len()).filter(|i| !group.contains(i)).collect();
        let mut covered = vec![false; cells.len()];
        // Full-dimensional cells first (fewest zero signs): their conditions hold on more of the group.
        let mut by_dimension = group.clone();
        by_dimension.sort_by_key(|&g| signs[g].iter().filter(|s| **s == Some(0)).count());
        for &c in &by_dimension {
            if covered[c] {
                continue;
            }
            // Every other group's cells, and the cells of this group an earlier case already holds on, so that
            // the cases do not overlap.
            let mut left = others.clone();
            left.extend(group.iter().copied().filter(|&g| covered[g]));
            let mut chosen: Vec<(usize, Form)> = Vec::new();
            while !left.is_empty() {
                store.ctx.tick(1)?;
                let mut best: Option<(usize, usize, usize, Form)> = None;
                for &k in &order {
                    let Some(sc) = signs[c][k] else { continue };
                    for form in forms {
                        if !form.holds(sc) {
                            continue;
                        }
                        let excluded = left
                            .iter()
                            .filter(|&&o| signs[o][k].is_some_and(|s| !form.holds(s)))
                            .count();
                        let kept = group
                            .iter()
                            .filter(|&&g| signs[g][k].is_some_and(|s| form.holds(s)))
                            .count();
                        if excluded > 0 && best.is_none_or(|(e, kk, _, _)| (excluded, kept) > (e, kk)) {
                            best = Some((excluded, kept, k, form));
                        }
                    }
                }
                let Some((_, _, k, form)) = best else {
                    return Ok(None);
                };
                left.retain(|&o| !signs[o][k].is_some_and(|s| !form.holds(s)));
                chosen.push((k, form));
            }
            for &g in group {
                if chosen
                    .iter()
                    .all(|&(k, form)| signs[g][k].is_some_and(|s| form.holds(s)))
                {
                    covered[g] = true;
                }
            }
            let mut conditions = Vec::new();
            for (k, form) in chosen {
                conditions.push(condition(store, candidates[k].2, form, letters)?);
            }
            cases.push(ParamCase {
                conditions,
                set: cells[c].set.clone(),
            });
        }
    }
    Ok(Some(cases))
}

/// `e form 0` as a condition, written as a bound on a letter when `e` is linear in it with a numeric coefficient
/// (the last such letter, as today's bounds are on the innermost letter).
fn condition(store: &mut ExpressionStore, e: ExprId, form: Form, letters: &[String]) -> Res<Condition> {
    let zero = store.integer(BigInt::ZERO)?;
    let mut lhs = e;
    let mut form = form;
    if let Some(f) = fraction_of(store, e, letters)?
        && f.den.terms.keys().all(|k| exps(k).iter().all(|&x| x == 0))
    {
        for i in (0..letters.len()).rev() {
            if degree_in(&f.num, i) != 1 {
                continue;
            }
            let cs = coefficients_in(&f.num, i);
            if cs[1].terms.keys().any(|k| exps(k).iter().any(|&x| x != 0)) {
                continue;
            }
            // e = c·ℓ + r, c a nonzero number: ℓ − (−r/c), with the form turned when c < 0.
            let c = constant_value(&mut store.ctx, &cs[1])?;
            let c_expr = store.number(c.clone())?;
            let r = crate::core::parameters::mpoly::to_expression(store, &cs[0])?;
            let minus_r = store.neg(r)?;
            let v = store.div(minus_r, c_expr)?;
            let l = store.symbol(&letters[i])?;
            lhs = store.sub(l, v)?;
            if c.num.is_negative() {
                form = match form {
                    Form::Gt => Form::Lt,
                    Form::Lt => Form::Gt,
                    Form::Ge => Form::Le,
                    Form::Le => Form::Ge,
                    other => other,
                };
            }
            break;
        }
    }
    Ok(match form {
        Form::Gt => Condition::unary(ConditionKind::Positive, lhs),
        Form::Lt => Condition::unary(ConditionKind::Positive, store.neg(lhs)?),
        Form::Ge => Condition::unary(ConditionKind::Nonnegative, lhs),
        Form::Le => Condition::unary(ConditionKind::Nonnegative, store.neg(lhs)?),
        Form::Eq => Condition::binary(ConditionKind::Equal, lhs, zero),
        Form::Ne => Condition::unary(ConditionKind::Nonzero, lhs),
    })
}
