// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! An equation over ℝ in one unknown, unfolded from the outside in (EQUATION-TIDY2 part 3,
//! `docs/architecture/equation/tidy2-spec.md` §5). Each line of the table is an "exactly when":
//! - a product is zero when a factor is, and N/D is zero when N is (D ≠ 0 was read from the problem before);
//! - a polynomial in one expression g is zero when g is one of its roots;
//! - f(u) = c for a function or a root f gives u, for every c that f takes, with every whole number k.
//!
//! What is left is x = a value that holds letters and the numbers k, or every x.

use std::collections::BTreeMap;

use crate::core::algebra::rational::{Rational, rational};
use crate::core::execution::Res;
use crate::core::representation::closed_zero::closed_form_is_zero;
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::real_order::real_sign;
use crate::core::representation::relation::{Condition, ConditionKind};
use crate::core::unfold::conditions::substituted;
use crate::core::unfold::families::digits;
use crate::core::unfold::shape::{Poly, atoms, holds, is_zero, ratio};

/// The most branches one problem may have.
const BRANCHES: usize = 64;

/// e = 0, still to be unfolded.
#[derive(Clone)]
struct Goal {
    e: ExprId,
    /// Conditions on the letters and the whole numbers.
    side: Vec<Condition>,
    /// What the problem needs to have a value, in the unknown too.
    needs: Vec<Condition>,
    whole: Vec<String>,
}

/// Values of the unknown that solve the problem.
pub struct Branch {
    /// The value; `None` for every x.
    pub value: Option<ExprId>,
    /// What must hold: conditions on the letters and the whole numbers, and on the unknown where every x is meant.
    pub conditions: Vec<Condition>,
    /// The whole numbers in it, each over all of ℤ.
    pub whole: Vec<String>,
}

/// Every solution of e = 0 in `x` over ℝ, where `needs` are the conditions under which the problem has a value. `None`
/// where a step is not in the table.
pub fn unfold(store: &mut ExpressionStore, e: ExprId, needs: Vec<Condition>, x: &str) -> Res<Option<Vec<Branch>>> {
    let mut open = vec![Goal {
        e,
        side: Vec::new(),
        needs,
        whole: Vec::new(),
    }];
    let mut out = Vec::new();
    let mut names = 0;
    while let Some(goal) = open.pop() {
        store.ctx.tick(1)?;
        if open.len() + out.len() > BRANCHES {
            return Ok(None);
        }
        if !holds(store, goal.e, x)? {
            constant(store, goal, &mut out)?;
            continue;
        }
        let Some(next) = step(store, goal, x, &mut names, &mut out)? else {
            return Ok(None);
        };
        open.extend(next);
    }
    Ok(Some(out))
}

/// e = 0 without the unknown: every x, or none.
fn constant(store: &mut ExpressionStore, goal: Goal, out: &mut Vec<Branch>) -> Res<()> {
    // A number is decided exactly; "not shown to be zero" would not do here.
    let Some(mut goal) = also(store, &goal, ConditionKind::Equal, goal.e)? else {
        return Ok(());
    };
    goal.side.append(&mut goal.needs);
    out.push(Branch {
        value: None,
        conditions: goal.side,
        whole: goal.whole,
    });
    Ok(())
}

fn step(
    store: &mut ExpressionStore,
    goal: Goal,
    x: &str,
    names: &mut usize,
    out: &mut Vec<Branch>,
) -> Res<Option<Vec<Goal>>> {
    // A product. Its divisors are not zero, as `needs` says.
    if let Node::Mul(factors) = store.node(goal.e).clone() {
        let mut parts = Vec::new();
        for f in factors {
            if let Some(q) = store.number_value(f) {
                if q.num.is_zero() {
                    // 0·ln x = 0 wherever ln x has a value.
                    constant(store, Goal { e: f, ..goal }, out)?;
                    return Ok(Some(Vec::new()));
                }
                continue;
            }
            match store.node(f).clone() {
                Node::Pow { base, exponent } => match store.number_value(exponent) {
                    Some(q) if q.num.is_negative() => {}
                    Some(_) => parts.push(base),
                    None => return Ok(None),
                },
                _ => parts.push(f),
            }
        }
        return Ok(Some(parts.into_iter().map(|e| Goal { e, ..goal.clone() }).collect()));
    }
    let atom = match only_power(store, goal.e, x)? {
        Some(power) => power,
        None => {
            let atoms: Vec<ExprId> = atoms(store, goal.e, x)?.into_iter().collect();
            let [atom] = atoms.as_slice() else {
                return Ok(None);
            };
            *atom
        }
    };
    let (e, name) = if matches!(store.node(atom), Node::Symbol(_)) {
        (goal.e, x.to_string())
    } else {
        let name = "ᚷ".to_string();
        let g = store.symbol(&name)?;
        (store.replace(goal.e, &BTreeMap::from([(atom, g)]))?, name)
    };
    let Some(read) = ratio(store, e, &name)? else {
        return Ok(None);
    };
    let Some(roots) = roots(store, &read.num, &goal)? else {
        return Ok(None);
    };
    let mut next = Vec::new();
    for root in roots {
        let goal = root.goal;
        let Some(value) = root.value else {
            // Every value of the atom: every x where the problem has a value.
            constant(store, goal, out)?;
            continue;
        };
        if name == x {
            let by = BTreeMap::from([(x.to_string(), value)]);
            let mut conditions = goal.side;
            for c in &goal.needs {
                conditions.push(substituted(store, c, &by)?);
            }
            out.push(Branch {
                value: Some(value),
                conditions,
                whole: goal.whole,
            });
            continue;
        }
        let Some(more) = invert(store, atom, value, goal, x, names)? else {
            return Ok(None);
        };
        next.extend(more);
    }
    Ok(Some(next))
}

/// The whole power (2x + 1)³ that holds every x of the sum `e`, where its base is a sum.
fn only_power(store: &mut ExpressionStore, e: ExprId, x: &str) -> Res<Option<ExprId>> {
    let Node::Add(terms) = store.node(e).clone() else {
        return Ok(None);
    };
    let mut with = Vec::new();
    for t in terms {
        if holds(store, t, x)? {
            with.push(t);
        }
    }
    let [term] = with.as_slice() else {
        return Ok(None);
    };
    let factors = match store.node(*term).clone() {
        Node::Mul(factors) => factors,
        _ => vec![*term],
    };
    let mut found = None;
    for f in factors {
        if !holds(store, f, x)? {
            continue;
        }
        let Node::Pow { base, .. } = store.node(f).clone() else {
            return Ok(None);
        };
        if found.is_some() || !matches!(store.node(base), Node::Add(_)) {
            return Ok(None);
        }
        found = Some(f);
    }
    Ok(found)
}

/// A root of a polynomial, with the conditions under which it is one.
struct Root {
    value: Option<ExprId>,
    goal: Goal,
}

fn number_only(store: &mut ExpressionStore, e: ExprId) -> Res<bool> {
    Ok(store.free_symbols(&[e])?.is_empty())
}

/// `goal` where `c` holds too; `None` where c is between numbers and does not hold.
fn also(store: &mut ExpressionStore, goal: &Goal, kind: ConditionKind, e: ExprId) -> Res<Option<Goal>> {
    let mut goal = goal.clone();
    if number_only(store, e)? {
        let sign = real_sign(store, e)?;
        let holds = match kind {
            ConditionKind::Equal => sign == 0,
            ConditionKind::NotEqual | ConditionKind::Nonzero => sign != 0,
            ConditionKind::Positive => sign > 0,
            ConditionKind::Nonnegative => sign >= 0,
            ConditionKind::InDomain => return Ok(Some(goal)),
        };
        return Ok(holds.then_some(goal));
    }
    goal.side.push(match kind {
        ConditionKind::Equal | ConditionKind::NotEqual => Condition::binary(kind, e, store.integer(0)?),
        _ => Condition::unary(kind, e),
    });
    Ok(Some(goal))
}

/// The real roots of a polynomial: of degree 0, 1 and 2, and aτⁿ + b. `None` for the others.
fn roots(store: &mut ExpressionStore, p: &Poly, goal: &Goal) -> Res<Option<Vec<Root>>> {
    use ConditionKind::{Equal, Nonzero};
    let mut out = Vec::new();
    let mut rest = p.clone();
    let mut under = goal.clone();
    loop {
        let Some(top) = rest.last().copied() else {
            out.push(Root {
                value: None,
                goal: under,
            });
            return Ok(Some(out));
        };
        if rest.len() == 1 {
            if let Some(mut goal) = also(store, &under, Equal, top)? {
                // Every x: the condition stands with the others.
                goal.e = store.integer(0)?;
                out.push(Root { value: None, goal });
            }
            return Ok(Some(out));
        }
        // Where the first coefficient is zero the polynomial is a shorter one.
        if let Some(goal) = also(store, &under, Nonzero, top)? {
            let Some(values) = with_top(store, &rest, &goal)? else {
                return Ok(None);
            };
            out.extend(values);
        }
        if known_nonzero(store, &under, top)? {
            return Ok(Some(out));
        }
        let Some(zero) = also(store, &under, Equal, top)? else {
            return Ok(Some(out));
        };
        under = zero;
        rest.pop();
        while let Some(last) = rest.last().copied() {
            if !is_zero(store, last)? {
                break;
            }
            rest.pop();
        }
    }
}

/// Whether the goal says that `e`, up to a number in front, is not zero.
fn known_nonzero(store: &mut ExpressionStore, goal: &Goal, e: ExprId) -> Res<bool> {
    let (_, rest) = store.split_coefficient(e)?;
    let mut list = goal.side.iter().chain(&goal.needs);
    Ok(list.any(|c| c.kind == ConditionKind::Nonzero && (c.expr == rest || c.expr == e)))
}

/// The roots of a polynomial whose first coefficient is not zero.
fn with_top(store: &mut ExpressionStore, p: &Poly, goal: &Goal) -> Res<Option<Vec<Root>>> {
    use ConditionKind::Nonnegative;
    let n = p.len() - 1;
    let top = p[n];
    let mut only_last = true;
    for c in &p[1..n] {
        only_last &= is_zero(store, *c)?;
    }
    let mut out = Vec::new();
    if only_last {
        let w = store.div(p[0], top)?;
        let w = store.neg(w)?;
        let exponent = store.fraction(1, n as i64)?;
        if n % 2 == 1 {
            let value = store.pow(w, exponent)?;
            out.push(Root {
                value: Some(value),
                goal: goal.clone(),
            });
            return Ok(Some(out));
        }
        if let Some(goal) = also(store, goal, Nonnegative, w)? {
            let value = store.pow(w, exponent)?;
            let minus = store.neg(value)?;
            out.push(Root {
                value: Some(value),
                goal: goal.clone(),
            });
            out.push(Root {
                value: Some(minus),
                goal,
            });
        }
        return Ok(Some(out));
    }
    if n != 2 {
        return Ok(None);
    }
    let (c, b, a) = (p[0], p[1], p[2]);
    let four = store.integer(-4)?;
    let (square, product) = (store.mul2(b, b)?, store.mul(&[four, a, c])?);
    let d = store.add2(square, product)?;
    let Some(goal) = also(store, goal, Nonnegative, d)? else {
        return Ok(Some(out));
    };
    let root = store.sqrt(d)?;
    let minus_b = store.neg(b)?;
    let two = store.integer(2)?;
    let below = store.mul2(two, a)?;
    for sign in [1, -1] {
        let sign = store.integer(sign)?;
        let part = store.mul2(sign, root)?;
        let top = store.add2(minus_b, part)?;
        let value = store.div(top, below)?;
        out.push(Root {
            value: Some(value),
            goal: goal.clone(),
        });
    }
    Ok(Some(out))
}

/// g(u) = r for the atom g(u): what u is.
fn invert(
    store: &mut ExpressionStore,
    atom: ExprId,
    r: ExprId,
    goal: Goal,
    x: &str,
    names: &mut usize,
) -> Res<Option<Vec<Goal>>> {
    use ConditionKind::{Nonnegative, Nonzero, Positive};
    let one = store.integer(1)?;
    let minus_r = store.neg(r)?;
    let pi = store.pi()?;
    let mut out = Vec::new();
    let node = store.node(atom).clone();
    let u = match node {
        Node::Apply { arg, .. } => arg,
        Node::Pow { base, .. } => base,
        _ => return Ok(None),
    };
    // a·z + b with a = 0 is no longer about z: that case is unfolded by itself.
    if let Node::Apply {
        func: Func::Sin | Func::Cos | Func::Tan,
        ..
    } = node
        && let Some(split) = first_letter(store, u, &goal, x)?
    {
        let zero = store.integer(0)?;
        let by = BTreeMap::from([(split.clone(), zero)]);
        let letter = store.symbol(&split)?;
        let mut flat = goal.clone();
        flat.e = store.substitute(goal.e, &by)?;
        for c in flat.side.iter_mut().chain(&mut flat.needs) {
            *c = substituted(store, c, &by)?;
        }
        flat.side.push(Condition::binary(ConditionKind::Equal, letter, zero));
        let mut steep = goal;
        steep.side.push(Condition::unary(Nonzero, letter));
        return Ok(Some(vec![flat, steep]));
    }
    // What the inversion itself makes sure of.
    let without = |goal: &Goal, gone: &[(ConditionKind, ExprId)]| -> Goal {
        let mut goal = goal.clone();
        goal.needs.retain(|c| !gone.contains(&(c.kind, c.expr)));
        goal
    };
    // u = value, for each of the values.
    let mut give = |store: &mut ExpressionStore, goal: &Goal, value: ExprId| -> Res<()> {
        let e = store.sub(u, value)?;
        out.push(Goal { e, ..goal.clone() });
        Ok(())
    };
    match node {
        Node::Apply { func, .. } => match func {
            Func::Exp => {
                if let Some(goal) = also(store, &goal, Positive, r)? {
                    let v = store.log(r)?;
                    give(store, &goal, v)?;
                }
            }
            Func::Log => {
                let v = store.exp(r)?;
                give(store, &without(&goal, &[(Positive, u)]), v)?;
            }
            Func::Abs => {
                if let Some(goal) = also(store, &goal, Nonnegative, r)? {
                    give(store, &goal, r)?;
                    give(store, &goal, minus_r)?;
                }
            }
            Func::Sin | Func::Cos => {
                let (above, below) = (store.sub(one, r)?, store.add2(one, r)?);
                let Some(goal) = also(store, &goal, Nonnegative, above)? else {
                    return Ok(Some(out));
                };
                let Some(goal) = also(store, &goal, Nonnegative, below)? else {
                    return Ok(Some(out));
                };
                let two = store.integer(2)?;
                let (goal, turn) = turned(store, goal, &[two, pi], names)?;
                let inverse = angle(store, if func == Func::Sin { Func::Asin } else { Func::Acos }, r)?;
                let v = store.add2(inverse, turn)?;
                give(store, &goal, v)?;
                let other = store.neg(inverse)?;
                let other = if func == Func::Sin {
                    store.add2(pi, other)?
                } else {
                    other
                };
                let v = store.add2(other, turn)?;
                give(store, &goal, v)?;
            }
            Func::Tan => {
                let cos = store.cos(u)?;
                let goal = without(&goal, &[(Nonzero, cos)]);
                let (goal, turn) = turned(store, goal, &[pi], names)?;
                let inverse = angle(store, Func::Atan, r)?;
                let v = store.add2(inverse, turn)?;
                give(store, &goal, v)?;
            }
            Func::Asin | Func::Acos | Func::Atan => {
                let half = store.fraction(1, 2)?;
                let half = store.mul2(half, pi)?;
                let zero = store.integer(0)?;
                let minus_half = store.neg(half)?;
                let (lo, hi) = if func == Func::Acos {
                    (zero, pi)
                } else {
                    (minus_half, half)
                };
                let kind = if func == Func::Atan { Positive } else { Nonnegative };
                let (above, below) = (store.sub(hi, r)?, store.sub(r, lo)?);
                let Some(goal) = also(store, &goal, kind, above)? else {
                    return Ok(Some(out));
                };
                let Some(goal) = also(store, &goal, kind, below)? else {
                    return Ok(Some(out));
                };
                let (p, q) = (store.sub(one, u)?, store.add2(one, u)?);
                let goal = without(&goal, &[(Nonnegative, p), (Nonnegative, q)]);
                let inverse = match func {
                    Func::Asin => Func::Sin,
                    Func::Acos => Func::Cos,
                    _ => Func::Tan,
                };
                let v = store.apply(inverse, r)?;
                give(store, &goal, v)?;
            }
            Func::Lambertw | Func::Lambertwm1 => return Ok(None),
        },
        Node::Pow { exponent, .. } => {
            let Some(q) = store.number_value(exponent).cloned() else {
                return Ok(None);
            };
            let goal = without(&goal, &[(Nonnegative, u)]);
            // u^(−s) = r is uˢ = 1/r with r ≠ 0, and then u ≠ 0.
            let (goal, r) = if q.num.is_negative() {
                let Some(goal) = also(store, &goal, Nonzero, r)? else {
                    return Ok(Some(out));
                };
                let goal = without(&goal, &[(Nonzero, u), (Positive, u)]);
                (goal, store.div(one, r)?)
            } else {
                (goal, r)
            };
            let (p, d) = (q.num.abs(), q.den.clone());
            let (even_p, even_d) = (p.is_even(), d.is_even());
            let back: Rational = rational(&mut store.ctx, d, p)?;
            let back = store.number(back)?;
            let goal = if even_p || even_d {
                let Some(goal) = also(store, &goal, Nonnegative, r)? else {
                    return Ok(Some(out));
                };
                goal
            } else {
                goal
            };
            let v = store.pow(r, back)?;
            give(store, &goal, v)?;
            if even_p {
                let v = store.neg(v)?;
                give(store, &goal, v)?;
            }
        }
        _ => return Ok(None),
    }
    Ok(Some(out))
}

/// The denominators n of the angles πm/n that are looked for.
const ANGLES: i64 = 60;

/// f(r) for f = arcsin, arccos or arctan: πm/n where that is exact, such as arcsin(√2/2) = π/4. The angle is found with
/// digits; sin(πm/n) = r is then shown, and πm/n lies where f takes its values.
pub fn angle(store: &mut ExpressionStore, f: Func, r: ExprId) -> Res<ExprId> {
    let plain = store.apply(f, r)?;
    if !matches!(store.node(plain), Node::Apply { .. }) || !number_only(store, r)? {
        return Ok(plain);
    }
    let pi = store.pi()?;
    let turns = store.div(plain, pi)?;
    let Some(t) = digits(store, turns)? else {
        return Ok(plain);
    };
    for n in 1..=ANGLES {
        let m = (t * n as f64).round();
        if (t * n as f64 - m).abs() > 1e-9 {
            continue;
        }
        let q = store.fraction(m as i64, n)?;
        let value = store.mul2(q, pi)?;
        let back = store.apply(
            match f {
                Func::Asin => Func::Sin,
                Func::Acos => Func::Cos,
                _ => Func::Tan,
            },
            value,
        )?;
        // m/n is within −1/2 to 1/2, or 0 to 1, since it agrees with f(r)/π to nine digits and has a small denominator.
        let d = store.sub(back, r)?;
        return Ok(if closed_form_is_zero(store, d)? { value } else { plain });
    }
    Ok(plain)
}

/// A new whole number k, and k times the period.
fn turned(store: &mut ExpressionStore, mut goal: Goal, period: &[ExprId], names: &mut usize) -> Res<(Goal, ExprId)> {
    *names += 1;
    let name = format!("ᚲ{names}");
    let k = store.symbol(&name)?;
    goal.whole.push(name);
    let mut factors = period.to_vec();
    factors.push(k);
    let turn = store.mul(&factors)?;
    Ok((goal, turn))
}

/// The letter a of an argument a·x + b (times a number), unless the goal already says a ≠ 0.
fn first_letter(store: &mut ExpressionStore, u: ExprId, goal: &Goal, x: &str) -> Res<Option<String>> {
    let Some(r) = ratio(store, u, x)? else {
        return Ok(None);
    };
    let Some(top) = r.num.last().copied().filter(|_| r.num.len() > 1) else {
        return Ok(None);
    };
    let (_, rest) = store.split_coefficient(top)?;
    let Node::Symbol(name) = store.node(rest).clone() else {
        return Ok(None);
    };
    Ok((!known_nonzero(store, goal, top)? && !goal.whole.contains(&name)).then_some(name))
}
