// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! One prover for conditions on the letters (EQUATION-CHECK1 part 2, `docs/architecture/equation/check1-spec.md` §6):
//! can these conditions hold together? The solver asks it when it applies assumptions, the checker when it proves what
//! the solver did. The cheapest method that answers wins:
//!
//! 1. one letter: every sign pattern of the conditions occurs at one of finitely many exact samples;
//! 2. several letters, signs: no assignment of signs to the conditions' irreducible factors fits (`signs.rs`);
//! 3. an equation that gives a letter outright, as c = 1 or a = b + 2: the others with that letter replaced;
//! 4. several letters, an example: exact values at which all of them hold, looked for in a fixed order;
//! 5. roots, exponentials and logarithms: each named by a letter of its own, with what is known of it (r² = a, r ≥ 0);
//!    where that cannot hold, neither can the conditions;
//! 6. several real letters: the cylindrical decomposition; several complex ones: whether 1 is a combination of the
//!    equations and of 1 − tᵢ·qᵢ for each qᵢ ≠ 0 (Hilbert's Nullstellensatz). Each under a work limit of its own.
//!
//! The order chooses speed only: each answer is exact. Where none answers, the result is [`Held::Unknown`], and its
//! user says so. The memory used does not grow with the number of letters, unlike the grid of values it replaced.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::algebraic::root_of::{RootOf, complex_decimal};
use crate::core::cad::feasible::feasible_point;
use crate::core::decision::rational_form::{ExactPoly, LeafPoly, Recognition, exact_polynomial, rational_form};
use crate::core::decision::real_set::{Piece, pieces, sorted_distinct};
use crate::core::decision::univariate::zeros_of;
use crate::core::execution::{Code, Res};
use crate::core::float::number_of;
use crate::core::insertion::InsertionMap;
use crate::core::parameters::mpoly::{MPoly, coefficients_in, degree_in, exps, fraction_of, minus_one, to_expression};
use crate::core::parameters::signs::{Sign, SignTable, expression_of};
use crate::core::parameters::verify::{Values, condition_holds};
use crate::core::periodic::rectangular::complex_bounds;
use crate::core::representation::enclosure::{Bounds, Enclosed, enclose};
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, ExactValue, evaluate_exact};
use crate::core::representation::expression::{Constant, ExprId, ExpressionStore, Func, Node};
use crate::core::representation::relation::{Condition, ConditionKind, Domain, condition_key, condition_negation};
use crate::core::representation::solution_set::{PointValue, compare_values, value_expression, value_key};
use crate::core::systems::groebner::{Order, Poly, Term, check_cofactors, groebner_tracked, normalize};
use crate::core::systems::polynomial::to_poly;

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
/// The work and the examples of the checker's longer search.
const LOOK_CAP: u64 = 50_000_000;
const LOOKS: usize = 10_000;
/// The work one basis over ℂ may take.
const IDEAL_CAP: u64 = 5_000_000;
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
        return Ok(match one_letter(store, conditions, &letter, domain)? {
            // c ≥ 0 and c ≠ √(c²).
            Held::Unknown => by_names(store, conditions, domain)?.unwrap_or(Held::Unknown),
            held => held,
        });
    }
    // The conditions on one letter alone, and the signs each letter can take under them.
    let mut table = SignTable::over(store, conditions, domain)?;
    let mut own: Vec<Vec<Condition>> = Vec::with_capacity(table.letters.len());
    let mut signs: Vec<Vec<Sign>> = Vec::with_capacity(table.letters.len());
    for letter in table.letters.clone() {
        let alone = conditions_on(store, conditions, &exprs, &letter)?;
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
    let possible = table.possible(store, &signs)?;
    if table.contradiction(store, &read, &possible)? {
        return Ok(Held::Never);
    }
    let letters = table.letters;
    if let Some((letter, value, rest)) = given_outright(store, conditions, &letters)? {
        return Ok(match can_hold(store, &rest, domain)? {
            Held::At(mut values) => {
                for l in &letters {
                    if *l != letter && !values.contains_key(l) {
                        values.insert(l.clone(), store.integer(0)?);
                    }
                }
                let at = store.substitute(value, &values)?;
                let ed = EvaluationDomain::Complex;
                match evaluate_exact(store, at, ed)? {
                    Evaluation::Exact(v) => {
                        let e = value_expression(store, &PointValue::from(v))?;
                        values.insert(letter, e);
                        // Checked as every example is.
                        match all_hold(store, conditions, &values, domain)? {
                            Some(true) => Held::At(values),
                            _ => Held::Unknown,
                        }
                    }
                    _ => Held::Unknown,
                }
            }
            other => other,
        });
    }
    if let Some(Some(values)) =
        store.capped(EXAMPLE_CAP, |s| example(s, conditions, &letters, &own, domain, choices))?
    {
        return Ok(Held::At(values));
    }
    if let Some(held) = by_names(store, conditions, domain)? {
        return Ok(held);
    }
    if domain != Domain::Real {
        let never = store.capped(IDEAL_CAP, |s| never_over_c(s, conditions, &letters))?;
        return Ok(if never == Some(true) {
            Held::Never
        } else {
            Held::Unknown
        });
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

/// As [`can_hold`], looking further for values where that has no answer: every combination of the simple ones, from the
/// front of their lists. The checker asks it before it calls a case not checked (W3a decision 37); the solver, which asks
/// many more questions, does not.
pub fn look_inside(store: &mut ExpressionStore, conditions: &[Condition], domain: Domain) -> Res<Held> {
    let held = can_hold(store, conditions, domain)?;
    if !matches!(held, Held::Unknown) {
        return Ok(held);
    }
    let mut exprs = Vec::with_capacity(conditions.len());
    for c in conditions {
        exprs.push(expression_of(store, c)?);
    }
    let letters = store.free_symbols(&exprs)?;
    let mut own = Vec::with_capacity(letters.len());
    for letter in &letters {
        own.push(conditions_on(store, conditions, &exprs, letter)?);
    }
    let found = store.capped(LOOK_CAP, |s| {
        example(s, conditions, &letters, &own, domain, combinations)
    })?;
    Ok(found.flatten().map_or(Held::Unknown, Held::At))
}

/// The conditions, written as `exprs`, on this letter alone.
fn conditions_on(
    store: &mut ExpressionStore,
    conditions: &[Condition],
    exprs: &[ExprId],
    letter: &str,
) -> Res<Vec<Condition>> {
    let mut alone = Vec::new();
    for (c, e) in conditions.iter().zip(exprs) {
        let f = store.free_symbols(&[*e])?;
        if f.len() == 1 && f[0] == letter {
            alone.push(*c);
        }
    }
    Ok(alone)
}

/// Whether the conditions can hold, read with names for their functions and roots; `None` without any.
fn by_names(store: &mut ExpressionStore, conditions: &[Condition], domain: Domain) -> Res<Option<Held>> {
    let Some((names, relaxed)) = named_functions(store, conditions, domain)? else {
        return Ok(None);
    };
    Ok(Some(match can_hold(store, &relaxed, domain)? {
        Held::Never => Held::Never,
        Held::Unknown => Held::Unknown,
        // More may hold for the names than for what they stand for.
        Held::At(mut values) => {
            values.retain(|l, _| !names.contains(l));
            match all_hold(store, conditions, &values, domain)? {
                Some(true) => Held::At(values),
                _ => Held::Unknown,
            }
        }
    }))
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
    if letters.is_empty() {
        // Decided by its value; one that does not hold is implied only where the others never hold.
        return Ok(match all_hold(store, &[*c], &Values::new(), domain)? {
            Some(true) => Implied::Yes,
            Some(false) => match can_hold(store, given, domain)? {
                Held::Never => Implied::Yes,
                Held::At(values) => Implied::No(values),
                Held::Unknown => Implied::Unknown,
            },
            None => Implied::Unknown,
        });
    }
    // 1/√(eᵃ) > 0: read from the form, where nothing else is needed for it to have a value.
    let minus = store.neg(e)?;
    let read = domain == Domain::Real
        && match c.kind {
            ConditionKind::Positive | ConditionKind::Nonnegative => above_zero(store, e)?,
            ConditionKind::Nonzero | ConditionKind::NotEqual => above_zero(store, e)? || above_zero(store, minus)?,
            _ => false,
        };
    if read && let Some(list) = needs(store, e, domain)? {
        let mut all = true;
        for n in &list {
            all &= above_zero(store, n.expr)?;
        }
        if all {
            return Ok(Implied::Yes);
        }
    }
    let mut against = vec![not];
    match fraction_of(store, e, &letters)? {
        // Defined exactly where the denominator is not zero.
        Some(f) if f.den.terms.keys().any(|k| exps(k).iter().any(|x| *x != 0)) => {
            let den = to_expression(store, &f.den)?;
            let zero = store.integer(0)?;
            against.push(Condition::binary(ConditionKind::Equal, den, zero));
        }
        Some(_) => {}
        None => {
            let Some(list) = needs(store, e, domain)? else {
                return Ok(Implied::Unknown);
            };
            for n in &list {
                against.extend(condition_negation(store, n)?);
            }
        }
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

/// Whether `e` > 0 over ℝ, wherever it has a value, can be read from its form: numbers and π, eᵘ, and sums, products and
/// powers of such.
pub fn above_zero(store: &mut ExpressionStore, e: ExprId) -> Res<bool> {
    let mut open = vec![e];
    while let Some(n) = open.pop() {
        store.ctx.tick(1)?;
        match store.node(n).clone() {
            Node::Number(q) if q.num.is_positive() => {}
            Node::Constant(Constant::Pi) | Node::Apply { func: Func::Exp, .. } => {}
            Node::Add(parts) | Node::Mul(parts) => open.extend(parts),
            Node::Pow { base, exponent } if store.number_value(exponent).is_some() => open.push(base),
            _ => return Ok(false),
        }
    }
    Ok(true)
}

/// What must hold for `e` to be defined: a base of a negative power not zero, a radicand of an even root not negative
/// (over ℝ), the argument of a logarithm positive (over ℝ) or not zero (over ℂ), that of arcsin and arccos from −1 to 1.
/// `None` where the list is not known here.
pub fn needs(store: &mut ExpressionStore, e: ExprId, domain: Domain) -> Res<Option<Vec<Condition>>> {
    let real = domain == Domain::Real;
    let mut out: Vec<Condition> = Vec::new();
    for n in store.postorder(&[e])? {
        let c = match store.node(n).clone() {
            Node::Number(_)
            | Node::Symbol(_)
            | Node::Constant(_)
            | Node::Algebraic { .. }
            // One real number, whatever defines it.
            | Node::Isolated { .. }
            | Node::Add(_)
            | Node::Mul(_) => continue,
            Node::Apply {
                func: Func::Exp | Func::Sin | Func::Cos | Func::Abs,
                ..
            } => continue,
            Node::Apply { func: Func::Atan, .. } if real => continue,
            Node::Apply {
                func: Func::Asin | Func::Acos,
                arg,
            } if real => {
                let one = store.integer(1)?;
                let (above, below) = (store.sub(one, arg)?, store.add2(one, arg)?);
                out.push(Condition::unary(ConditionKind::Nonnegative, above));
                Condition::unary(ConditionKind::Nonnegative, below)
            }
            Node::Apply { func: Func::Log, arg } if real => Condition::unary(ConditionKind::Positive, arg),
            Node::Apply { func: Func::Log, arg } => Condition::unary(ConditionKind::Nonzero, arg),
            Node::Pow { base, exponent } => {
                let Some(q) = store.number_value(exponent).cloned() else {
                    return Ok(None);
                };
                let even_root = real && q.den.is_even();
                match (q.num.is_negative(), even_root) {
                    (true, true) => Condition::unary(ConditionKind::Positive, base),
                    (true, false) => Condition::unary(ConditionKind::Nonzero, base),
                    (false, true) => Condition::unary(ConditionKind::Nonnegative, base),
                    (false, false) => continue,
                }
            }
            _ => return Ok(None),
        };
        out.push(c);
    }
    Ok(Some(out))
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

/// Exact values at which every condition holds, or `None` where the fixed list of tries, `order`, holds none. An
/// equation fixes one of its letters from the others.
fn example(
    store: &mut ExpressionStore,
    conditions: &[Condition],
    letters: &[String],
    own: &[Vec<Condition>],
    domain: Domain,
    order: fn(&[usize]) -> Vec<Vec<usize>>,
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
    for choice in order(&free.iter().map(|(_, v)| v.len()).collect::<Vec<_>>()) {
        store.ctx.tick(1)?;
        let mut values: Values = free.iter().zip(&choice).map(|((l, v), i)| (l.clone(), v[*i])).collect();
        let mut solved = true;
        for (letter, e) in &fixed {
            match solve_at(store, *e, letter, &values, domain)? {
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

/// The letters fixed by an equation each, in the order they are solved: of least degree in the equation and in none
/// before it.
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
        // Linear first: its value is rational where theirs are.
        let mut candidates: Vec<(i64, bool, usize)> = (0..letters.len())
            .filter(|&i| !used.contains(&letters[i]))
            .map(|i| (degree_in(&f.num, i), !own[i].is_empty(), i))
            .filter(|(d, _, _)| *d > 0)
            .collect();
        candidates.sort();
        let found = candidates.first().map(|c| c.2);
        if let Some(i) = found {
            out.push((letters[i].clone(), to_expression(store, &f.num)?));
        }
        used.extend(here);
    }
    Ok(out)
}

/// The conditions with every root, exponential and logarithm replaced by a letter no one can type, and what holds for
/// those letters: g^q = u^p for u^(p/q), g ≥ 0 for an even root of a real number, g > 0 for an exponential. `None`
/// without any.
fn named_functions(
    store: &mut ExpressionStore,
    conditions: &[Condition],
    domain: Domain,
) -> Res<Option<(Vec<String>, Vec<Condition>)>> {
    let real = domain == Domain::Real;
    let mut exprs = Vec::with_capacity(conditions.len());
    for c in conditions {
        exprs.push(expression_of(store, c)?);
    }
    let mut by: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    let mut names = Vec::new();
    let mut facts = Vec::new();
    for n in store.postorder(&exprs)? {
        let node = store.node(n).clone();
        let power = match &node {
            Node::Pow { base, exponent } => match store.number_value(*exponent).cloned() {
                Some(q) if q.den.is_one() => continue,
                Some(q) => Some((*base, q)),
                None => None,
            },
            Node::Apply { .. } => None,
            _ => continue,
        };
        let name = format!("ᛃ{}", names.len());
        let g = store.symbol(&name)?;
        names.push(name);
        if let Some((base, q)) = power {
            let inner = store.replace(base, &by)?;
            let (up, down) = (store.integer(q.den.clone())?, store.integer(q.num.clone())?);
            let (l, r) = (store.pow(g, up)?, store.pow(inner, down)?);
            facts.push(Condition::binary(ConditionKind::Equal, l, r));
            if real && q.den.is_even() {
                facts.push(Condition::unary(ConditionKind::Nonnegative, g));
            }
        } else if real && matches!(node, Node::Apply { func: Func::Exp, .. }) {
            facts.push(Condition::unary(ConditionKind::Positive, g));
        }
        by.insert(n, g);
    }
    if names.is_empty() {
        return Ok(None);
    }
    let mut out = Vec::with_capacity(conditions.len() + facts.len());
    for (c, e) in conditions.iter().zip(exprs) {
        let e = store.replace(e, &by)?;
        out.push(match c.kind {
            ConditionKind::Equal | ConditionKind::NotEqual => Condition::binary(c.kind, e, store.integer(0)?),
            kind => Condition::unary(kind, e),
        });
    }
    out.extend(facts);
    Ok(Some((names, out)))
}

/// An equation c·y + r = 0 with a number c ≠ 0 and r a polynomial without y: the letter y, its value −r/c, and the
/// other conditions with that value in place of y. They hold together exactly when all of them do.
fn given_outright(
    store: &mut ExpressionStore,
    conditions: &[Condition],
    letters: &[String],
) -> Res<Option<(String, ExprId, Vec<Condition>)>> {
    let number = |p: &MPoly| p.terms.keys().all(|k| exps(k).iter().all(|x| *x == 0));
    for (j, c) in conditions.iter().enumerate() {
        if c.kind != ConditionKind::Equal {
            continue;
        }
        let e = expression_of(store, c)?;
        let Some(f) = fraction_of(store, e, letters)?.filter(|f| number(&f.den)) else {
            continue;
        };
        for (i, letter) in letters.iter().enumerate() {
            let parts = coefficients_in(&f.num, i);
            if parts.len() != 2 || !number(&parts[1]) {
                continue;
            }
            let (rest, slope) = (to_expression(store, &parts[0])?, to_expression(store, &parts[1])?);
            let q = store.div(rest, slope)?;
            let value = store.neg(q)?;
            let by = Values::from([(letter.clone(), value)]);
            let mut others = Vec::with_capacity(conditions.len() - 1);
            for (k, c) in conditions.iter().enumerate() {
                if k != j {
                    let other = match c.other {
                        Some(o) => Some(store.substitute(o, &by)?),
                        None => None,
                    };
                    others.push(Condition {
                        kind: c.kind,
                        expr: store.substitute(c.expr, &by)?,
                        other,
                    });
                }
            }
            return Ok(Some((letter.clone(), value, others)));
        }
    }
    Ok(None)
}

/// A value of `letter` at which the polynomial `e` is zero, with the other letters at `values`: the first of its zeros.
fn solve_at(
    store: &mut ExpressionStore,
    e: ExprId,
    letter: &str,
    values: &Values,
    domain: Domain,
) -> Res<Option<ExprId>> {
    let at = store.substitute(e, values)?;
    let Recognition::Form(form) = rational_form(store, at, letter)? else {
        return Ok(None);
    };
    let ExactPoly::Ok(leaf) = exact_polynomial(store, &form.num, domain)? else {
        return Ok(None);
    };
    let degree = match &leaf {
        LeafPoly::Rational(c) => c.len(),
        LeafPoly::Algebraic(c) => c.len(),
    };
    if degree < 2 {
        return Ok(None);
    }
    match zeros_of(store, &leaf, domain)?.into_iter().next() {
        Some(v) => Ok(Some(value_expression(store, &PointValue::from(v))?)),
        None => Ok(None),
    }
}

/// Whether the conditions, equations and ≠ only, hold at no complex values: 1 = Σ cᵢ·fᵢ over the equations f and
/// 1 − t·q for every q ≠ 0, with the cofactors cᵢ checked. A denominator is a q of its own.
fn never_over_c(store: &mut ExpressionStore, conditions: &[Condition], letters: &[String]) -> Res<bool> {
    let mut zero = Vec::new();
    let mut nonzero = Vec::new();
    for c in conditions {
        let e = expression_of(store, c)?;
        let Some(f) = fraction_of(store, e, letters)? else {
            continue;
        };
        nonzero.push(f.den);
        match c.kind {
            ConditionKind::Equal => zero.push(f.num),
            ConditionKind::Nonzero | ConditionKind::NotEqual => nonzero.push(f.num),
            _ => {}
        }
    }
    nonzero.retain(|q| q.terms.keys().any(|k| exps(k).iter().any(|x| *x != 0)));
    let (n, order) = (letters.len(), Order::Grevlex);
    let width = n + nonzero.len();
    let mut inputs: Vec<Poly> = zero.iter().map(|f| to_poly(f, n, width, order, None)).collect();
    for (k, q) in nonzero.iter().enumerate() {
        // t·q − 1.
        let mut p = to_poly(q, n, width, order, Some((n + k, 1)));
        p.push(Term {
            e: vec![0; width],
            c: minus_one(&mut store.ctx)?,
        });
        inputs.push(normalize(&mut store.ctx, order, &p)?);
    }
    inputs.retain(|p| !p.is_empty());
    let basis = groebner_tracked(&mut store.ctx, order, &inputs, true)?;
    let [one] = basis.as_slice() else {
        return Ok(false);
    };
    if one.p.len() != 1 || one.p[0].e.iter().any(|d| *d != 0) {
        return Ok(false);
    }
    match check_cofactors(&mut store.ctx, order, &inputs, one) {
        Ok(()) => Ok(true),
        Err(e) if e.code == Code::VerificationFailed => Ok(false),
        Err(e) => Err(e),
    }
}

/// Index choices for lists of the given lengths: every list at the same index first, then those with one list moved,
/// then two, at most [`TRIES`].
fn choices(lengths: &[usize]) -> Vec<Vec<usize>> {
    let most = lengths.iter().copied().max().unwrap_or(0);
    let even: Vec<Vec<usize>> = (0..most.max(1))
        .map(|k| lengths.iter().map(|n| k.min(n - 1)).collect())
        .collect();
    let mut out: Vec<Vec<usize>> = Vec::new();
    let add = |c: Vec<usize>, out: &mut Vec<Vec<usize>>| {
        if out.len() < TRIES && !out.contains(&c) {
            out.push(c);
        }
        out.len() < TRIES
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
        out.push(match store.number_value(v) {
            Some(q) if q.den.is_one() => format!("{name} = {}", q.num),
            Some(q) => format!("{name} = {}/{}", q.num, q.den),
            None => format!("{name} ≈ {}", digits(store, v)?),
        });
    }
    Ok(out.join(", "))
}

/// Keeps the values of `names` at which a checker found a contradiction, beside the failure's reason.
pub fn refute_at(store: &mut ExpressionStore, names: &[String], at: &[ExprId]) -> Res<()> {
    let values: Values = names.iter().cloned().zip(at.iter().copied()).collect();
    let text = written(store, &values)?;
    store.ctx.refute(text);
    Ok(())
}

fn digits(store: &mut ExpressionStore, v: ExprId) -> Res<String> {
    if let Evaluation::Exact(ExactValue::Algebraic(RootOf::Complex(c))) =
        evaluate_exact(store, v, EvaluationDomain::Complex)?
    {
        let (re, im) = complex_decimal(&mut store.ctx, &c, 6)?;
        let sign = if im.starts_with('-') { "" } else { "+" };
        return Ok(format!("{re}{sign}{im}i"));
    }
    if let Enclosed::Bounds(b) = enclose(store, v, 64)? {
        return Ok(rounded(&b));
    }
    Ok(match complex_bounds(store, v, 64)? {
        Some((re, im)) => {
            let im = rounded(&im);
            let sign = if im.starts_with('-') { "" } else { "+" };
            format!("{}{sign}{im}i", rounded(&re))
        }
        None => "a value without digits".to_string(),
    })
}

/// The nearest millionth; the division drops the fraction.
fn rounded(b: &Bounds) -> String {
    let doubled = &b.lo.num * &BigInt::from(2_000_000);
    let half = if b.lo.num.is_negative() {
        -&b.lo.den
    } else {
        b.lo.den.clone()
    };
    let millionths = &(&doubled + &half) / &(&b.lo.den * &BigInt::from(2));
    format!("{:.6}", number_of(&millionths) / 1e6)
}

/// All index choices for lists of the given lengths, by the sum of the indices, at most [`LOOKS`].
fn combinations(lengths: &[usize]) -> Vec<Vec<usize>> {
    let most: usize = lengths.iter().map(|n| n - 1).sum();
    let mut out = Vec::new();
    for sum in 0..=most {
        // The first choice of this sum fills the lists from the last; each next one moves a step to the front.
        let mut open = vec![(Vec::new(), sum)];
        while let Some((start, left)) = open.pop() {
            if start.len() == lengths.len() {
                if out.len() == LOOKS {
                    return out;
                }
                out.push(start);
                continue;
            }
            let i = start.len();
            let after: usize = lengths[i + 1..].iter().map(|n| n - 1).sum();
            for v in (left.saturating_sub(after)..=left.min(lengths[i] - 1)).rev() {
                let mut next = start.clone();
                next.push(v);
                open.push((next, left - v));
            }
        }
    }
    out
}
