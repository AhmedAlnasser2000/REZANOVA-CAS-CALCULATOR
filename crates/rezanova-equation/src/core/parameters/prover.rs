// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! One prover for conditions on the letters (EQUATION-CHECK1 part 2, `docs/architecture/equation/check1-spec.md` §6):
//! can these conditions hold together? The solver asks it when it applies assumptions, the checker when it proves what
//! the solver did. The cheapest method that answers wins:
//!
//! 1. one letter: every sign pattern of the conditions occurs at one of finitely many exact samples;
//! 2. several letters, signs: no assignment of signs to the conditions' irreducible factors fits (`signs.rs`);
//! 3. several letters, an example: exact values at which all of them hold, looked for in a fixed order;
//! 4. several real letters: the cylindrical decomposition, under a work limit of its own.
//!
//! The order chooses speed only: each answer is exact. Where none answers, the result is [`Held::Unknown`], and its
//! user says so. The memory used does not grow with the number of letters, unlike the grid of values it replaced.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::cad::feasible::feasible_point;
use crate::core::decision::rational_form::{ExactPoly, LeafPoly, Recognition, exact_polynomial, rational_form};
use crate::core::decision::real_set::{Piece, pieces, sorted_distinct};
use crate::core::decision::univariate::zeros_of;
use crate::core::execution::{Code, Res};
use crate::core::float::number_of;
use crate::core::insertion::InsertionMap;
use crate::core::parameters::mpoly::{degree_in, exps, fraction_of, to_expression};
use crate::core::parameters::signs::{Sign, SignTable, expression_of};
use crate::core::parameters::verify::{Values, condition_holds};
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, ExactValue, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Condition, ConditionKind, Domain, condition_key, condition_negation};
use crate::core::representation::solution_set::{PointValue, compare_values, value_expression, value_key};

/// Whether conditions can hold together.
#[derive(Clone, Debug)]
pub enum Held {
    /// They cannot, at any values of the letters.
    Never,
    /// They do at these exact values.
    At(Values),
    /// No method here answers.
    Unknown,
}

/// Whether some conditions imply another.
#[derive(Clone, Debug)]
pub enum Implied {
    /// Wherever they hold, it is defined and holds.
    Yes,
    /// They hold at these exact values and it does not.
    No(Values),
    /// No method here answers.
    Unknown,
}

/// The work the search for an example may take.
const EXAMPLE_CAP: u64 = 5_000_000;
/// The examples tried.
const TRIES: usize = 300;
/// The work one decomposition may take.
const CAD_CAP: u64 = 20_000_000;

/// Whether every condition holds at `values`; `None` where one cannot be evaluated exactly.
pub fn all_hold(
    store: &mut ExpressionStore,
    conditions: &[Condition],
    values: &Values,
    domain: Domain,
) -> Res<Option<bool>> {
    for c in conditions {
        match condition_holds(store, c, values, domain) {
            Ok(true) => {}
            Ok(false) => return Ok(Some(false)),
            Err(e) if e.code == Code::NotChecked => return Ok(None),
            Err(e) => return Err(e),
        }
    }
    Ok(Some(true))
}

/// Whether the conditions can hold together (see the module comment).
pub fn can_hold(store: &mut ExpressionStore, conditions: &[Condition], domain: Domain) -> Res<Held> {
    let mut exprs = Vec::with_capacity(conditions.len());
    for c in conditions {
        exprs.push(expression_of(store, c)?);
    }
    let letters = store.free_symbols(&exprs)?;
    if letters.len() <= 1 {
        let letter = letters.first().map_or("_", String::as_str).to_string();
        return one_letter(store, conditions, &letter, domain);
    }
    // The conditions on one letter alone, and the signs each letter can take under them.
    let mut table = SignTable::over(store, conditions)?;
    let mut own: Vec<Vec<Condition>> = Vec::with_capacity(table.letters.len());
    let mut signs: Vec<Vec<Sign>> = Vec::with_capacity(table.letters.len());
    for letter in table.letters.clone() {
        let mut alone = Vec::new();
        for (c, e) in conditions.iter().zip(&exprs) {
            let f = store.free_symbols(&[*e])?;
            if f.len() == 1 && f[0] == letter {
                alone.push(*c);
            }
        }
        let can = letter_signs(store, &letter, &alone, domain)?;
        if can.is_empty() {
            return Ok(Held::Never);
        }
        own.push(alone);
        signs.push(can);
    }
    let mut read = Vec::with_capacity(conditions.len());
    for c in conditions {
        read.extend(table.read(store, c)?);
    }
    let possible = table.possible(store, &signs, domain)?;
    if table.contradiction(store, &read, &possible)? {
        return Ok(Held::Never);
    }
    let letters = table.letters;
    if let Some(Some(values)) = store.capped(EXAMPLE_CAP, |s| example(s, conditions, &letters, &own, domain))? {
        return Ok(Held::At(values));
    }
    if domain != Domain::Real {
        return Ok(Held::Unknown);
    }
    Ok(match store.capped(CAD_CAP, |s| feasible_point(s, conditions))? {
        Some(Some(None)) => Held::Never,
        Some(Some(Some(point))) => {
            let mut values = Values::new();
            for (name, v) in point {
                values.insert(name, value_expression(store, &PointValue::from(v))?);
            }
            Held::At(values)
        }
        Some(None) | None => Held::Unknown,
    })
}

/// Whether `given` implies `c`: neither its negation nor a point where it is undefined can hold with them.
pub fn implies(store: &mut ExpressionStore, given: &[Condition], c: &Condition, domain: Domain) -> Res<Implied> {
    let key = condition_key(store, c);
    if given.iter().any(|g| condition_key(store, g) == key) {
        return Ok(Implied::Yes);
    }
    let Some(not) = condition_negation(store, c)? else {
        return Ok(Implied::Unknown);
    };
    let e = expression_of(store, c)?;
    let letters = store.free_symbols(&[e])?;
    let mut against = vec![not];
    match fraction_of(store, e, &letters)? {
        // Defined exactly where the denominator is not zero.
        Some(f) if f.den.terms.keys().any(|k| exps(k).iter().any(|x| *x != 0)) => {
            let den = to_expression(store, &f.den)?;
            let zero = store.integer(0)?;
            against.push(Condition::binary(ConditionKind::Equal, den, zero));
        }
        Some(_) => {}
        // Not a quotient of polynomials: where it is defined is not known here, unless it has no letters.
        None if letters.is_empty() => {}
        None => return Ok(Implied::Unknown),
    }
    let mut all = true;
    for a in against {
        let mut with = given.to_vec();
        with.push(a);
        match can_hold(store, &with, domain)? {
            Held::Never => {}
            Held::At(values) => return Ok(Implied::No(values)),
            Held::Unknown => all = false,
        }
    }
    Ok(if all { Implied::Yes } else { Implied::Unknown })
}

/// Conditions on at most one letter: decided at [`samples_of_one`].
fn one_letter(store: &mut ExpressionStore, conditions: &[Condition], letter: &str, domain: Domain) -> Res<Held> {
    let Some(samples) = samples_of_one(store, conditions, letter, domain)? else {
        return Ok(Held::Unknown);
    };
    for e in samples {
        let values = BTreeMap::from([(letter.to_string(), e)]);
        let mut all = true;
        for c in conditions {
            if !condition_holds(store, c, &values, domain)? {
                all = false;
                break;
            }
        }
        if all {
            return Ok(Held::At(values));
        }
    }
    Ok(Held::Never)
}

/// Sample values of one letter at which every condition's sign pattern occurs: over ℝ every zero of a numerator or
/// denominator and a rational in every gap and beyond, over ℂ every zero and one generic rational; `None` when not
/// decidable here (`parameterSamples`).
pub fn samples_of_one(
    store: &mut ExpressionStore,
    conditions: &[Condition],
    p: &str,
    domain: Domain,
) -> Res<Option<Vec<ExprId>>> {
    let mut critical: Vec<ExactValue> = Vec::new();
    for c in conditions {
        store.ctx.tick(1)?;
        if c.kind == ConditionKind::InDomain {
            return Ok(None);
        }
        let e = expression_of(store, c)?;
        let Recognition::Form(form) = rational_form(store, e, p)? else {
            return Ok(None);
        };
        for part in [&form.num, &form.den] {
            let ExactPoly::Ok(leaf) = exact_polynomial(store, part, domain)? else {
                return Ok(None);
            };
            let zero = match &leaf {
                LeafPoly::Rational(c) => c.is_empty(),
                LeafPoly::Algebraic(c) => c.is_empty(),
            };
            if !zero {
                critical.extend(zeros_of(store, &leaf, domain)?);
            }
        }
    }
    if domain == Domain::Real {
        let distinct = sorted_distinct(store, &critical)?;
        let mut out = Vec::new();
        for x in pieces(store, &distinct)? {
            out.push(match x {
                Piece::Open(sample) => store.number(sample)?,
                Piece::Point(v) => value_expression(store, &PointValue::from(v))?,
            });
        }
        return Ok(Some(out));
    }
    let mut distinct: InsertionMap<String, ExactValue> = InsertionMap::new();
    for v in critical {
        let k = value_key(store, &PointValue::from(v.clone()))?;
        distinct.insert(k, v);
    }
    let values: Vec<ExactValue> = distinct.into_entries().into_iter().map(|(_, v)| v).collect();
    let mut n: i64 = 0;
    let mut t = rational(&mut store.ctx, BigInt::ZERO, BigInt::ONE)?;
    // One generic rational: not a zero of anything above (there are finitely many).
    loop {
        let mut hit = false;
        for v in &values {
            if compare_values(store, &PointValue::from(v.clone()), &PointValue::Rational(t.clone()))? == Ordering::Equal
            {
                hit = true;
                break;
            }
        }
        if !hit {
            break;
        }
        n += 1;
        let k = if n % 2 == 1 { (n + 1) / 2 } else { -n / 2 };
        t = rational(&mut store.ctx, BigInt::from(k), BigInt::ONE)?;
    }
    let mut out = Vec::with_capacity(values.len() + 1);
    for v in values {
        out.push(value_expression(store, &PointValue::from(v))?);
    }
    out.push(store.number(t)?);
    Ok(Some(out))
}

/// The signs a letter can take under the conditions on it alone. A question that is not decided keeps the sign.
fn letter_signs(store: &mut ExpressionStore, letter: &str, own: &[Condition], domain: Domain) -> Res<Vec<Sign>> {
    let real = domain == Domain::Real;
    let all = if real { vec![-1, 0, 1] } else { vec![0, 1] };
    if own.is_empty() {
        return Ok(all);
    }
    let x = store.symbol(letter)?;
    let mut out = Vec::with_capacity(3);
    for s in all {
        let c = match s {
            0 => Condition::binary(ConditionKind::Equal, x, store.integer(0)?),
            1 if !real => Condition::unary(ConditionKind::Nonzero, x),
            1 => Condition::unary(ConditionKind::Positive, x),
            _ => Condition::unary(ConditionKind::Positive, store.neg(x)?),
        };
        let mut with = own.to_vec();
        with.push(c);
        if !matches!(one_letter(store, &with, letter, domain)?, Held::Never) {
            out.push(s);
        }
    }
    Ok(out)
}

/// The rationals tried for a letter, simplest first.
const SIMPLE: [(i64, i64); 9] = [
    (1, 1),
    (-1, 1),
    (2, 1),
    (-2, 1),
    (0, 1),
    (1, 2),
    (3, 1),
    (-3, 1),
    (5, 1),
];

/// Exact values at which every condition holds, or `None` where the fixed list of tries holds none. An equation that
/// is linear in some letter fixes that letter from the others.
fn example(
    store: &mut ExpressionStore,
    conditions: &[Condition],
    letters: &[String],
    own: &[Vec<Condition>],
    domain: Domain,
) -> Res<Option<Values>> {
    let fixed = dependents(store, conditions, letters, own)?;
    // Each free letter's values: the simple rationals its own conditions allow, then the exact samples they allow.
    let mut free: Vec<(String, Vec<ExprId>)> = Vec::new();
    for (letter, own) in letters.iter().zip(own) {
        if fixed.iter().any(|(l, _)| l == letter) {
            continue;
        }
        let mut list = Vec::with_capacity(SIMPLE.len());
        for (n, d) in SIMPLE {
            list.push(store.fraction(n, d)?);
        }
        list.extend(samples_of_one(store, own, letter, domain)?.unwrap_or_default());
        let mut allowed = Vec::with_capacity(list.len());
        for v in list {
            let at = Values::from([(letter.clone(), v)]);
            if !allowed.contains(&v) && all_hold(store, own, &at, domain)? == Some(true) {
                allowed.push(v);
            }
        }
        if allowed.is_empty() {
            return Ok(None);
        }
        free.push((letter.clone(), allowed));
    }
    for choice in choices(&free.iter().map(|(_, v)| v.len()).collect::<Vec<_>>(), TRIES) {
        store.ctx.tick(1)?;
        let mut values: Values = free.iter().zip(&choice).map(|((l, v), i)| (l.clone(), v[*i])).collect();
        let mut solved = true;
        for (letter, e) in &fixed {
            match solve_linear_at(store, *e, letter, &values)? {
                Some(v) => {
                    values.insert(letter.clone(), v);
                }
                None => {
                    solved = false;
                    break;
                }
            }
        }
        if solved && all_hold(store, conditions, &values, domain)? == Some(true) {
            return Ok(Some(values));
        }
    }
    Ok(None)
}

/// The letters fixed by an equation each, in the order they are solved: linear in the equation and in none before it.
fn dependents(
    store: &mut ExpressionStore,
    conditions: &[Condition],
    letters: &[String],
    own: &[Vec<Condition>],
) -> Res<Vec<(String, ExprId)>> {
    let mut out: Vec<(String, ExprId)> = Vec::new();
    let mut used: Vec<String> = Vec::new();
    for c in conditions.iter().filter(|c| c.kind == ConditionKind::Equal) {
        let e = expression_of(store, c)?;
        let here = store.free_symbols(&[e])?;
        if here.len() < 2 {
            continue;
        }
        let Some(f) = fraction_of(store, e, letters)? else {
            continue;
        };
        // A letter with no condition of its own first: the others may be kept from the value found.
        let linear = |i: &usize| degree_in(&f.num, *i) == 1 && !used.contains(&letters[*i]);
        let candidates: Vec<usize> = (0..letters.len()).filter(linear).collect();
        let free = candidates.iter().copied().find(|&i| own[i].is_empty());
        let found = free.or(candidates.first().copied());
        if let Some(i) = found {
            out.push((letters[i].clone(), to_expression(store, &f.num)?));
        }
        used.extend(here);
    }
    Ok(out)
}

/// The value of `letter` at which `e`, linear in it, is zero, with the other letters at `values`.
fn solve_linear_at(store: &mut ExpressionStore, e: ExprId, letter: &str, values: &Values) -> Res<Option<ExprId>> {
    let at = store.substitute(e, values)?;
    let mut f = Vec::with_capacity(2);
    for n in [0, 1] {
        let v = store.integer(n)?;
        f.push(store.substitute(at, &Values::from([(letter.to_string(), v)]))?);
    }
    let slope = store.sub(f[1], f[0])?;
    let Evaluation::Exact(s) = evaluate_exact(store, slope, EvaluationDomain::Real)? else {
        return Ok(None);
    };
    if matches!(&s, ExactValue::Rational(q) if q.num.is_zero()) {
        return Ok(None);
    }
    let minus = store.neg(f[0])?;
    let root = store.div(minus, slope)?;
    match evaluate_exact(store, root, EvaluationDomain::Real)? {
        Evaluation::Exact(v) => Ok(Some(value_expression(store, &PointValue::from(v))?)),
        _ => Ok(None),
    }
}

/// Index choices for lists of the given lengths: every list at the same index first, then those with one list moved,
/// then two, at most `max`.
fn choices(lengths: &[usize], max: usize) -> Vec<Vec<usize>> {
    let most = lengths.iter().copied().max().unwrap_or(0);
    let even: Vec<Vec<usize>> = (0..most.max(1))
        .map(|k| lengths.iter().map(|n| k.min(n - 1)).collect())
        .collect();
    let mut out: Vec<Vec<usize>> = Vec::new();
    let add = |c: Vec<usize>, out: &mut Vec<Vec<usize>>| {
        if out.len() < max && !out.contains(&c) {
            out.push(c);
        }
        out.len() < max
    };
    for c in &even {
        add(c.clone(), &mut out);
    }
    for c in &even {
        for i in 0..lengths.len() {
            for v in 0..lengths[i] {
                let mut d = c.clone();
                d[i] = v;
                if !add(d, &mut out) {
                    return out;
                }
            }
        }
    }
    for c in &even {
        for i in 0..lengths.len() {
            for j in i + 1..lengths.len() {
                for v in 0..lengths[i] {
                    for w in 0..lengths[j] {
                        let mut d = c.clone();
                        (d[i], d[j]) = (v, w);
                        if !add(d, &mut out) {
                            return out;
                        }
                    }
                }
            }
        }
    }
    out
}

/// Exact values as they are written in a contradiction: a rational exactly, any other value by its first digits.
pub fn written(store: &mut ExpressionStore, values: &Values) -> Res<String> {
    let mut out = Vec::with_capacity(values.len());
    for (name, &v) in values {
        let text = match store.number_value(v) {
            Some(q) if q.den.is_one() => format!("{}", q.num),
            Some(q) => format!("{}/{}", q.num, q.den),
            None => match enclose(store, v, 64)? {
                Enclosed::Bounds(b) => {
                    let millionths = &(&b.lo.num * &BigInt::from(1_000_000)) / &b.lo.den;
                    format!("≈ {:.6}", number_of(&millionths) / 1e6)
                }
                _ => "a value without digits".to_string(),
            },
        };
        out.push(if text.starts_with('≈') {
            format!("{name} {text}")
        } else {
            format!("{name} = {text}")
        });
    }
    Ok(out.join(", "))
}
