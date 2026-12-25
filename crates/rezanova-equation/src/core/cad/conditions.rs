// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Conditions on two or more letters as signs (W3a task 3, design §5, owner's decision 5). Every cell of the letters
//! gets its answer from the decomposition; cells with the same answer form a group. The decomposition's projection
//! polynomials of the letter levels keep their sign on every cell, so a sign read at a cell's sample holds on the
//! whole cell, and no candidate has to be added to the decomposition. Candidates that separate no two groups are
//! dropped first, highest degree first (Brown 2001, SIMPLECAD). For each group, cell by cell, a cover picks the
//! fewest sign conditions that exclude every cell of every other group (Brown's thesis, §5.2): among the polynomials,
//! lowest degree first, the condition excluding the most cells, and among equals the weakest (≥, ≠ before >), which
//! holds on more cells of its own group; a cell its group's earlier conditions already hold on needs none of its own.
//! Each case also excludes the cells of its own group that an earlier case holds on, so cases never overlap. A cell
//! whose lifting stopped early has no sign for the polynomials above it; the caller then lifts the decomposition in
//! full (the design's rule 4), and such signs are never used. When signs cannot tell two groups apart, `None`: the
//! caller keeps today's bounds.
//! A condition linear in one letter with a numeric coefficient is written as a bound on that letter (b > −a²/4).

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::algebra::recursive::RPoly;
use crate::core::algebraic::root_of::real_roots;
use crate::core::cad::decompose::{CadCell, CadProblem, Decomposition};
use crate::core::cad::fiber::sign_at;
use crate::core::cad::recursive::to_expression;
use crate::core::cad::region::{Desc, piece_holding, tower_below};
use crate::core::execution::{Ctx, Res};
use crate::core::parameters::cells::ParamCase;
use crate::core::parameters::mpoly::{MPoly, coefficients_in, constant_value, degree_in, exps, fraction_of, negate};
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
    /// The cell's place in each stack, from the first letter's: two cells share a stack where their places agree.
    pub path: Vec<usize>,
}

/// The walk over the letters: the decomposition's level names and the number of letters.
pub struct LetterWalk<'a> {
    /// One name per level of the decomposition.
    pub names: &'a [String],
    /// The number of letters.
    pub p: usize,
}

/// Every cell of the first `p` levels, each with the answer its (merged) description gives there: a cell of a stack
/// lies in the piece whose ends hold its coordinate (`piece_holding`; a merged piece's cell ranges count another
/// cell's stack), and a description fixed above the letters (every value of the unknowns, or none) covers every cell
/// below it. So every cell of the decomposition is listed, and the projection polynomials keep their sign on each.
/// `None` when a cell lies in no piece or a piece's end has no value at a cell.
pub fn letter_cells(
    store: &mut ExpressionStore,
    walk: &LetterWalk<'_>,
    at: (&CadCell, &[Option<RPoly>]),
    desc: &Desc,
    answer: &mut dyn FnMut(&Desc) -> Res<SolutionSet>,
    out: &mut Vec<LetterCell>,
) -> Res<Option<()>> {
    cells_from(store, walk, at, desc, answer, out, &mut Vec::new())
}

/// [`letter_cells`] below a cell whose place in each stack is `path`.
fn cells_from(
    store: &mut ExpressionStore,
    walk: &LetterWalk<'_>,
    (cell, tower): (&CadCell, &[Option<RPoly>]),
    desc: &Desc,
    answer: &mut dyn FnMut(&Desc) -> Res<SolutionSet>,
    out: &mut Vec<LetterCell>,
    path: &mut Vec<usize>,
) -> Res<Option<()>> {
    let stack = cell.children.as_deref().unwrap_or(&[]);
    if cell.level == walk.p || (stack.is_empty() && !matches!(desc, Desc::Pieces(_))) {
        out.push(LetterCell {
            sample: cell.sample.clone(),
            set: answer(desc)?,
            path: path.clone(),
        });
        return Ok(Some(()));
    }
    for (place, c) in stack.iter().enumerate() {
        let below = tower_below(tower, c);
        let inner = match desc {
            Desc::Pieces(pieces) => {
                let Some(i) = piece_holding(store, walk.names, pieces, cell, c, tower)? else {
                    return Ok(None);
                };
                &pieces[i].desc
            }
            all_or_none => all_or_none,
        };
        path.push(place);
        let found = cells_from(store, walk, (c, &below), inner, answer, out, path)?;
        path.pop();
        if found.is_none() {
            return Ok(None);
        }
    }
    Ok(Some(()))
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

/// The cells grouped by answer, in the order the answers first appear.
fn groups_of(store: &mut ExpressionStore, cells: &[LetterCell]) -> Res<Vec<Vec<usize>>> {
    let mut keys = Vec::with_capacity(cells.len());
    for c in cells {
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
    Ok(groups)
}

/// A candidate: its total degree, its level and its expression in the letters.
type Candidate = (i64, usize, ExprId);

/// The candidates (the letter levels' projection polynomials) with their polynomials and levels, and each cell's sign
/// on each (`None` above a cell whose lifting stopped).
#[allow(clippy::type_complexity)]
fn candidates_and_signs(
    store: &mut ExpressionStore,
    d: &Decomposition,
    letters: &[String],
    cells: &[LetterCell],
) -> Res<(Vec<Candidate>, Vec<(RPoly, usize)>, Vec<Vec<Option<i32>>>)> {
    let p = letters.len();
    let mut candidates: Vec<Candidate> = Vec::new();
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
    let mut signs = Vec::with_capacity(cells.len());
    for c in cells {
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
    Ok((candidates, polys, signs))
}

/// Brown's conflicting pairs (thesis, 1999, ch. 4, Definition 10): two cells with different answers on which every
/// candidate has the same sign, so that no condition on the candidates can tell them apart (his Theorem 1). Empty
/// exactly where [`sign_cases`] answers; `None` when a cell has no sign for some candidate.
pub fn conflicts(
    store: &mut ExpressionStore,
    d: &Decomposition,
    letters: &[String],
    cells: &[LetterCell],
) -> Res<Option<Vec<(usize, usize)>>> {
    let groups = groups_of(store, cells)?;
    let (_, _, signs) = candidates_and_signs(store, d, letters, cells)?;
    if signs.iter().any(|row| row.iter().any(Option::is_none)) {
        return Ok(None);
    }
    let mut group_of = vec![0; cells.len()];
    for (g, members) in groups.iter().enumerate() {
        for &c in members {
            group_of[c] = g;
        }
    }
    let mut alike: std::collections::BTreeMap<&Vec<Option<i32>>, Vec<usize>> = std::collections::BTreeMap::new();
    for (c, row) in signs.iter().enumerate() {
        alike.entry(row).or_default().push(c);
    }
    let mut pairs = Vec::new();
    for members in alike.values() {
        for (i, &x) in members.iter().enumerate() {
            for &y in &members[i + 1..] {
                store.ctx.tick(1)?;
                if group_of[x] != group_of[y] {
                    pairs.push((x, y));
                }
            }
        }
    }
    Ok(Some(pairs))
}

/// The cases of the letters as sign conditions on the projection's letter polynomials; `None` when signs cannot tell
/// two answers apart.
pub fn sign_cases(
    store: &mut ExpressionStore,
    d: &Decomposition,
    letters: &[String],
    cells: Vec<LetterCell>,
) -> Res<Option<Vec<ParamCase>>> {
    let groups = groups_of(store, &cells)?;
    if groups.len() == 1 {
        return Ok(Some(vec![ParamCase {
            conditions: Vec::new(),
            set: cells[0].set.clone(),
        }]));
    }
    let (candidates, polys, signs) = candidates_and_signs(store, d, letters, &cells)?;
    let mut order: Vec<usize> = (0..candidates.len()).collect();
    order.sort_by_key(|&i| (candidates[i].0, candidates[i].1));
    // Design §5, Task 3 step 2 (Brown 2001, SIMPLECAD): a candidate that separates no two groups is dropped. Highest
    // degree first, each is left out when the cells that agree in the signs of the rest still all have one answer.
    if signs.iter().all(|row| row.iter().all(Option::is_some)) {
        let mut group_of = vec![0; cells.len()];
        for (g, members) in groups.iter().enumerate() {
            for &c in members {
                group_of[c] = g;
            }
        }
        let mut kept = vec![true; polys.len()];
        for &k in order.iter().rev() {
            store.ctx.tick(1)?;
            kept[k] = false;
            if !signs_separate(&signs, &group_of, &kept) {
                kept[k] = true;
            }
        }
        order.retain(|&k| kept[k]);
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

/// The root-counting polynomials of the problem's atoms in the last variable (design §5, Task 3 candidates): for an
/// atom f of degree d ≥ 3 there, the leading coefficients of the subresultants S_{d−2}, …, S₁ of f and f′, whose signs
/// with the discriminant's give the number of distinct real roots and where they meet (Yang, Hou and Zeng's
/// discriminant sequence; González-Vega et al.'s Sturm–Habicht sequence; `literature/root-classification.md`). Each is
/// returned at level n, free of the last variable, for
/// [`decompose_beside_in_full`](crate::core::cad::decompose::decompose_beside_in_full).
pub fn root_counting(ctx: &mut Ctx, problem: &CadProblem) -> Res<Vec<RPoly>> {
    use crate::core::algebra::recursive::{degree, derivative, lc, subresultant_prs};
    let n = problem.n;
    let mut out: Vec<RPoly> = Vec::new();
    for atom in &problem.atoms {
        let f = &atom.poly;
        let d = degree(f);
        if d < 3 {
            continue;
        }
        let df = derivative(ctx, f, n)?;
        for s in subresultant_prs(ctx, f, &df, n)? {
            let k = degree(&s);
            if (1..=d - 2).contains(&k) {
                let c = RPoly::List(vec![lc(&s)]);
                if !out.contains(&c) {
                    out.push(c);
                }
            }
        }
    }
    Ok(out)
}

/// Whether the signs of the kept candidates tell every two cells of different groups apart.
fn signs_separate(signs: &[Vec<Option<i32>>], group_of: &[usize], kept: &[bool]) -> bool {
    let mut seen: std::collections::BTreeMap<Vec<Option<i32>>, usize> = std::collections::BTreeMap::new();
    for (row, &g) in signs.iter().zip(group_of) {
        let key: Vec<Option<i32>> = row.iter().zip(kept).filter(|(_, k)| **k).map(|(s, _)| *s).collect();
        if *seen.entry(key).or_insert(g) != g {
            return false;
        }
    }
    true
}

/// `e form 0` as a condition, written as a bound on a letter when `e` is linear in it with a numeric coefficient
/// (the last such letter, as today's bounds are on the innermost letter).
fn condition(store: &mut ExpressionStore, e: ExprId, form: Form, letters: &[String]) -> Res<Condition> {
    let zero = store.integer(BigInt::ZERO)?;
    // `lhs` and its negation, each written as a difference or a sum of terms (−(b − a²/4) is a²/4 − b).
    let (mut lhs, mut negated) = (e, None);
    let mut form = form;
    if let Some(f) = fraction_of(store, e, letters)?
        && f.den.terms.keys().all(|k| exps(k).iter().all(|&x| x == 0))
    {
        let minus_one = rational(&mut store.ctx, BigInt::from(-1), BigInt::ONE)?;
        let opposite = crate::core::parameters::mpoly::scale(&mut store.ctx, &f.num, &minus_one)?;
        let den = constant_value(&mut store.ctx, &f.den)?;
        let inverse = rational(&mut store.ctx, den.den.clone(), den.num.clone())?;
        let opposite = crate::core::parameters::mpoly::scale(&mut store.ctx, &opposite, &inverse)?;
        negated = Some(crate::core::parameters::mpoly::to_expression(store, &opposite)?);
        for i in (0..letters.len()).rev() {
            if degree_in(&f.num, i) != 1 {
                continue;
            }
            let cs = coefficients_in(&f.num, i);
            if cs[1].terms.keys().any(|k| exps(k).iter().any(|&x| x != 0)) {
                continue;
            }
            // e = c·ℓ + r, c a nonzero number: e/c = ℓ + r/c, multiplied out (no −(…) left inside), with the form
            // turned when c < 0.
            let c = constant_value(&mut store.ctx, &cs[1])?;
            let inverse = rational(&mut store.ctx, c.den.clone(), c.num.clone())?;
            let over = crate::core::parameters::mpoly::scale(&mut store.ctx, &f.num, &inverse)?;
            let opposite = crate::core::parameters::mpoly::negate(&mut store.ctx, &over)?;
            lhs = crate::core::parameters::mpoly::to_expression(store, &over)?;
            negated = Some(crate::core::parameters::mpoly::to_expression(store, &opposite)?);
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
    let negated = match negated {
        Some(n) => n,
        None => store.neg(lhs)?,
    };
    Ok(match form {
        Form::Gt => Condition::unary(ConditionKind::Positive, lhs),
        Form::Lt => Condition::unary(ConditionKind::Positive, negated),
        Form::Ge => Condition::unary(ConditionKind::Nonnegative, lhs),
        Form::Le => Condition::unary(ConditionKind::Nonnegative, negated),
        Form::Eq => Condition::binary(ConditionKind::Equal, lhs, zero),
        Form::Ne => Condition::unary(ConditionKind::Nonzero, lhs),
    })
}

/// Values where roots meet (W3a task 3, design §5 "Values"): in a case of one unknown whose conditions hold an
/// equation (a boundary), whose answer is numbered roots of one polynomial f, and where the degree-1 subresultant
/// S₁ = c₁x + c₀ of f and f′ keeps c₁ ≠ 0, the double root is −c₀/c₁, a rational function of the letters (Yun's
/// decomposition on the boundary). A point of the case tells which numbered root it is; for a cubic the other root is
/// −(coefficient of x²)/(leading coefficient) − 2·(double root). Anything that does not match exactly at that point
/// stays a numbered root, and the checker proves the case either way.
pub fn boundary_values(
    store: &mut ExpressionStore,
    cases: Vec<ParamCase>,
    letters: &[String],
    x: &str,
) -> Res<Vec<ParamCase>> {
    use crate::core::algebra::recursive::{degree, derivative, subresultant_prs};
    use crate::core::cad::recursive::from_mpoly;
    use crate::core::representation::solution_set::PointValue;
    let mut out = Vec::with_capacity(cases.len());
    for case in cases {
        let SolutionSet::Finite { variables, points } = &case.set else {
            out.push(case);
            continue;
        };
        let roots: Vec<_> = points
            .iter()
            .filter_map(|p| match &p[0] {
                PointValue::Root(r) => Some(r.clone()),
                _ => None,
            })
            .collect();
        if let Some(fixed) = at_fixed_letters(store, &case, letters, &roots)? {
            out.push(fixed);
            continue;
        }
        let boundary = case.conditions.iter().any(|c| c.kind == ConditionKind::Equal);
        if !boundary || roots.is_empty() || roots.len() != points.len() || roots.iter().any(|r| r.poly != roots[0].poly)
        {
            out.push(case);
            continue;
        }
        if roots.len() == 1
            && let Some((beta, conditions)) = perfect_power_root(store, &case, letters, x, roots[0].poly)?
        {
            out.push(ParamCase {
                conditions,
                set: SolutionSet::Finite {
                    variables: variables.clone(),
                    points: vec![vec![PointValue::Expression(beta)]],
                },
            });
            continue;
        }
        let mut vars = letters.to_vec();
        vars.push(x.to_string());
        let n = vars.len();
        let Some(f) = fraction_of(store, roots[0].poly, &vars)? else {
            out.push(case);
            continue;
        };
        let levels: Vec<usize> = (1..=n).collect();
        let fr = from_mpoly(&mut store.ctx, &f.num, &levels, n)?;
        let dfr = derivative(&mut store.ctx, &fr, n)?;
        if degree(&dfr) < 1 {
            out.push(case);
            continue;
        }
        let prs = subresultant_prs(&mut store.ctx, &fr, &dfr, n)?;
        let Some(s1) = prs.iter().skip(1).find(|p| degree(p) == 1) else {
            out.push(case);
            continue;
        };
        let (c0, c1) = match s1 {
            crate::core::algebra::recursive::RPoly::List(cs) => (cs[0].clone(), cs[1].clone()),
            _ => {
                out.push(case);
                continue;
            }
        };
        let c0e = to_expression(store, &c0, n - 1, letters)?;
        let c1e = to_expression(store, &c1, n - 1, letters)?;
        // S₁ gives the double root only on f's discriminant: the case must imply that the resultant of f and f′, the
        // chain's last remainder, is 0 there and that c₁ is not. An equation of another kind (x > b gives
        // b³ − 3b + a = 0 for x³ − 3x + a) leaves the roots distinct, and they stay numbered.
        let last = &prs[prs.len() - 1];
        if degree(last) != 0 || !on_discriminant(store, &case, &last.list()[0], c1e, n - 1, letters)? {
            out.push(case);
            continue;
        }
        let minus = store.neg(c0e)?;
        let double = store.div(minus, c1e)?;
        // A cubic with two distinct roots on the boundary: the double root and, by the sum of the roots, the
        // simple one. The pair is the answer whichever is smaller (that changes within the case).
        let mut values: Vec<PointValue> = points.iter().map(|p| p[0].clone()).collect();
        if degree(&fr) == 3 && values.len() == 2 {
            let cs = coefficients_in(&f.num, n - 1);
            let lead = crate::core::parameters::mpoly::to_expression(store, &cs[3])?;
            let next = crate::core::parameters::mpoly::to_expression(store, &cs[2])?;
            let ratio = store.div(next, lead)?;
            let two = store.integer(2)?;
            let twice = store.mul(&[two, double])?;
            let sum = store.add(&[ratio, twice])?;
            let other = store.neg(sum)?;
            values = vec![PointValue::Expression(other), PointValue::Expression(double)];
        }
        out.push(ParamCase {
            conditions: case.conditions.clone(),
            set: SolutionSet::Finite {
                variables: variables.clone(),
                points: values.into_iter().map(|v| vec![v]).collect(),
            },
        });
    }
    Ok(out)
}

/// Whether the conditions of `case` imply that `resultant` (a polynomial in the letters, at `level`) is 0 and `c1`
/// is not: the case lies where f has a double root that S₁ = c₁x + c₀ gives.
fn on_discriminant(
    store: &mut ExpressionStore,
    case: &ParamCase,
    resultant: &RPoly,
    c1: ExprId,
    level: usize,
    letters: &[String],
) -> Res<bool> {
    use crate::core::parameters::prover::{Implied, implies};
    let r = to_expression(store, resultant, level, letters)?;
    let zero = store.integer(0)?;
    let vanishes = Condition::binary(ConditionKind::Equal, r, zero);
    if !matches!(implies(store, &case.conditions, &vanishes, Domain::Real)?, Implied::Yes) {
        return Ok(false);
    }
    let nonzero = Condition::unary(ConditionKind::Nonzero, c1);
    Ok(matches!(
        implies(store, &case.conditions, &nonzero, Domain::Real)?,
        Implied::Yes
    ))
}

/// The letters the conditions of `case` fix, each as an expression in the letters left free: from its equations, and from
/// p ≥ 0 where p is nowhere positive (a cubic's discriminant with b = a²/3 is −27(c − a³/27)²). One letter's value can
/// make another solvable (27ac² + 4b³ = 0 with c = 0 is 4b³ = 0): again until nothing new is solved. The second value
/// is the case's conditions: where a power fixed a letter, the fixed letters as equations beside the conditions that
/// they do not already meet, so that the checker can put them in (b = a²/3 and c = a³/27, not (27c − a³)² ≤ 0).
fn solved_letters(
    store: &mut ExpressionStore,
    case: &ParamCase,
    letters: &[String],
) -> Res<(std::collections::BTreeMap<String, ExprId>, Vec<Condition>)> {
    let mut by_power = false;
    let mut env: std::collections::BTreeMap<String, ExprId> = std::collections::BTreeMap::new();
    let mut fixing = Vec::new();
    for c in &case.conditions {
        match c.kind {
            ConditionKind::Equal => {
                let e = match c.other {
                    Some(o) => store.sub(c.expr, o)?,
                    None => c.expr,
                };
                fixing.push((e, false));
            }
            ConditionKind::Nonnegative => fixing.push((c.expr, true)),
            _ => {}
        }
    }
    loop {
        let before = env.len();
        for &(e, at_least_zero) in &fixing {
            store.ctx.tick(1)?;
            let e = store.substitute(e, &env)?;
            let Some(fr) = fraction_of(store, e, letters)? else {
                continue;
            };
            if !is_number(&fr.den) {
                continue;
            }
            let p = if at_least_zero && constant_value(&mut store.ctx, &fr.den)?.num.is_negative() {
                negate(&mut store.ctx, &fr.num)?
            } else {
                fr.num
            };
            if let Some((i, value, power)) = solved_letter(store, &p, letters, &env, at_least_zero)? {
                by_power |= power;
                // Earlier values may name this letter: put it in them too.
                let one: std::collections::BTreeMap<String, ExprId> =
                    [(letters[i].clone(), value)].into_iter().collect();
                for v in env.values_mut() {
                    *v = store.substitute(*v, &one)?;
                }
                env.insert(letters[i].clone(), value);
            }
        }
        if env.len() == before {
            break;
        }
    }
    if !by_power {
        return Ok((env, case.conditions.clone()));
    }
    let mut conditions = Vec::new();
    for l in letters {
        if let Some(&value) = env.get(l) {
            let own = store.symbol(l)?;
            // ℓ = 3, or ℓ − a²/3 = 0 like every condition with letters on both sides.
            conditions.push(if store.number_value(value).is_some() {
                Condition::binary(ConditionKind::Equal, own, value)
            } else {
                let zero = store.integer(0)?;
                Condition::binary(ConditionKind::Equal, store.sub(own, value)?, zero)
            });
        }
    }
    for c in &case.conditions {
        let met = if matches!(c.kind, ConditionKind::Equal | ConditionKind::Nonnegative) {
            let e = match c.other {
                Some(o) => store.sub(c.expr, o)?,
                None => c.expr,
            };
            let at = store.substitute(e, &env)?;
            fraction_of(store, at, letters)?.is_some_and(|f| f.num.terms.is_empty())
        } else {
            false
        };
        if !met {
            conditions.push(*c);
        }
    }
    Ok((env, conditions))
}

/// β = −aₙ₋₁/(n·aₙ) where p, of degree n ≥ 2 in `vars[k]`, is aₙ(v − β)ⁿ identically; `None` where it is not.
fn one_repeated_root(store: &mut ExpressionStore, p: &MPoly, vars: &[String], k: usize) -> Res<Option<ExprId>> {
    let n = degree_in(p, k);
    if n < 2 {
        return Ok(None);
    }
    let cs = coefficients_in(p, k);
    let lead = crate::core::parameters::mpoly::to_expression(store, &cs[n as usize])?;
    let next = crate::core::parameters::mpoly::to_expression(store, &cs[n as usize - 1])?;
    let times = store.integer(n)?;
    let scaled = store.mul(&[times, lead])?;
    let ratio = store.div(next, scaled)?;
    let beta = store.neg(ratio)?;
    let v = store.symbol(&vars[k])?;
    let shifted = store.sub(v, beta)?;
    let power = store.integer(n)?;
    let pow = store.pow(shifted, power)?;
    let model = store.mul(&[lead, pow])?;
    let num = crate::core::parameters::mpoly::to_expression(store, p)?;
    let diff = store.sub(num, model)?;
    let same = fraction_of(store, diff, vars)?.is_some_and(|d| d.num.terms.is_empty());
    Ok(same.then_some(beta))
}

/// One root of multiplicity n (Caravantes, Diaz-Toca and González-Vega, arXiv:2303.02780, Theorem 9): in a case whose
/// conditions fix letters ([`solved_letters`]) and so turn f into aₙ(x − β)ⁿ exactly, the root is β = −aₙ₋₁/(n·aₙ)
/// (Vieta's triple point b = a²/3, c = a³/27: T = a/3). The test is exact algebra after the substitution, so β holds
/// on the whole case; `None` when no letter is fixed so or f is not such a power.
fn perfect_power_root(
    store: &mut ExpressionStore,
    case: &ParamCase,
    letters: &[String],
    x: &str,
    f: ExprId,
) -> Res<Option<(ExprId, Vec<Condition>)>> {
    let (env, conditions) = solved_letters(store, case, letters)?;
    if env.is_empty() {
        return Ok(None);
    }
    let g = store.substitute(f, &env)?;
    let mut vars = letters.to_vec();
    vars.push(x.to_string());
    let Some(fr) = fraction_of(store, g, &vars)? else {
        return Ok(None);
    };
    Ok(one_repeated_root(store, &fr.num, &vars, vars.len() - 1)?.map(|beta| (beta, conditions)))
}

/// A letter an equation p = 0 fixes, over the real numbers: the one letter of a monomial (c·ℓᵏ = 0 gives ℓ = 0); the
/// last one not yet solved in which p is linear with a numeric coefficient (ℓ = −r/c) or a power of such a polynomial
/// ((27c − a³)² = 0 gives c = a³/27: a discriminant is a square where its polynomial's roots all meet); or the only
/// letter, where p has one real root and it is rational ((a³ − 27)² = 0 gives a = 3). For p ≥ 0 (`at_least_zero`), only
/// a power or a root of even order with a negative leading coefficient: p is negative everywhere else. The last value
/// tells whether it was read from a power or a root.
fn solved_letter(
    store: &mut ExpressionStore,
    p: &MPoly,
    letters: &[String],
    env: &std::collections::BTreeMap<String, ExprId>,
    at_least_zero: bool,
) -> Res<Option<(usize, ExprId, bool)>> {
    let used: Vec<usize> = (0..letters.len()).filter(|&i| degree_in(p, i) > 0).collect();
    if !at_least_zero && p.terms.len() == 1 && used.len() == 1 && !env.contains_key(&letters[used[0]]) {
        return Ok(Some((used[0], store.integer(0)?, false)));
    }
    for i in (0..letters.len()).rev() {
        if at_least_zero || env.contains_key(&letters[i]) || degree_in(p, i) != 1 {
            continue;
        }
        let cs = coefficients_in(p, i);
        if cs[1].terms.keys().any(|k| exps(k).iter().any(|&d| d != 0)) {
            continue;
        }
        let c1 = constant_value(&mut store.ctx, &cs[1])?;
        let rest = crate::core::parameters::mpoly::to_expression(store, &cs[0])?;
        let minus = store.neg(rest)?;
        let w = store.number(c1)?;
        return Ok(Some((i, store.div(minus, w)?, false)));
    }
    for i in (0..letters.len()).rev() {
        let n = degree_in(p, i);
        if env.contains_key(&letters[i]) || n < 2 {
            continue;
        }
        let cs = coefficients_in(p, i);
        if !is_number(&cs[n as usize]) {
            continue;
        }
        let nowhere_positive = n % 2 == 0 && constant_value(&mut store.ctx, &cs[n as usize])?.num.is_negative();
        if at_least_zero && !nowhere_positive {
            continue;
        }
        if let Some(value) = one_repeated_root(store, p, letters, i)? {
            return Ok(Some((i, value, true)));
        }
        if used.len() == 1 {
            let numbers = cs
                .iter()
                .map(|c| constant_value(&mut store.ctx, c))
                .collect::<Res<Vec<_>>>()?;
            if let [(only, times)] = real_roots(&mut store.ctx, &numbers)?.as_slice()
                && only.poly.len() == 2
                && (!at_least_zero || times % 2 == 0)
            {
                let q = rational(&mut store.ctx, -only.poly[0].clone(), only.poly[1].clone())?;
                return Ok(Some((i, store.number(q)?, true)));
            }
        }
    }
    Ok(None)
}

fn is_number(p: &MPoly) -> bool {
    p.terms.keys().all(|k| exps(k).iter().all(|&d| d == 0))
}

/// A case whose equations fix every letter at a number: its numbered roots evaluated there, kept when rational.
fn at_fixed_letters(
    store: &mut ExpressionStore,
    case: &ParamCase,
    letters: &[String],
    roots: &[Box<crate::core::representation::solution_set::RootValue>],
) -> Res<Option<ParamCase>> {
    use crate::core::representation::solution_set::PointValue;
    let SolutionSet::Finite { variables, points } = &case.set else {
        return Ok(None);
    };
    if roots.is_empty() || roots.len() != points.len() {
        return Ok(None);
    }
    let (env, conditions) = solved_letters(store, case, letters)?;
    if env.len() != letters.len() {
        return Ok(None);
    }
    let mut out = Vec::new();
    for r in roots {
        let Some(at) = crate::core::systems::symmetric::real_at(store, &PointValue::Root(r.clone()), &env)? else {
            return Ok(None);
        };
        if at.poly.len() != 2 {
            return Ok(None);
        }
        // A degree-1 minimal polynomial p₀ + p₁x: the root −p₀/p₁.
        let q = rational(&mut store.ctx, -at.poly[0].clone(), at.poly[1].clone())?;
        out.push(vec![PointValue::Rational(q)]);
    }
    Ok(Some(ParamCase {
        conditions,
        set: SolutionSet::Finite {
            variables: variables.clone(),
            points: out,
        },
    }))
}
