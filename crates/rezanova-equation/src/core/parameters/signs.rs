// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Conditions on the letters as signs of their irreducible factors (EQUATION-CHECK1 part 2,
//! `docs/architecture/equation/check1-spec.md` §6; Dolzmann and Sturm 1997, §6.3). Every condition's expression is
//! factored over ℤ; its sign is a unit times the signs of its factors, and a denominator is a factor that must not be
//! zero. Which conditions hold then depends only on the sign of each factor, so:
//!
//! - conditions that no assignment of signs satisfies cannot hold together ([`SignTable::contradiction`]);
//! - a list of cases of which every assignment satisfies exactly one covers every value of the letters once
//!   (`cover_cases`).
//!
//! Signs that cannot occur together are only partly known here (the signs one letter can take, and sums whose terms
//! all have one sign), so a satisfied assignment proves nothing. An expression that is not a quotient of polynomials
//! is a factor of its own, of any sign: it can take part in a contradiction only with itself.
//!
//! Over ℂ a factor is zero or not zero, and conditions with an order do not occur.

use std::collections::BTreeMap;
use std::rc::Rc;

use crate::core::algebra::factor_multivariate::factor_capped;
use crate::core::algebra::recursive::{from_terms, key, terms};
use crate::core::cad::recursive::from_mpoly;
use crate::core::execution::Res;
use crate::core::parameters::mpoly::{MPoly, fraction_of};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Condition, ConditionKind, Domain};

/// The most assignments one search tries; past it the question stays open.
const STEPS: u64 = 200_000;

/// A sign: −1, 0 or 1 (over ℂ: 0, or 1 for any other value).
pub type Sign = i8;

/// One condition: the sign of its expression is `unit` times its factors' signs (squared where `odd` is false), and it
/// holds when that sign is one of the kind's.
#[derive(Clone, Debug)]
pub struct SignCondition {
    kind: ConditionKind,
    unit: Sign,
    factors: Vec<(usize, bool)>,
}

impl SignCondition {
    /// Whether the condition holds where the factors have the signs `at`.
    pub fn holds(&self, at: &[Sign]) -> bool {
        let mut sign = self.unit;
        for (f, odd) in &self.factors {
            let s = at[*f];
            sign *= if *odd { s } else { s * s };
        }
        match self.kind {
            ConditionKind::Positive => sign > 0,
            ConditionKind::Nonnegative => sign >= 0,
            ConditionKind::Nonzero | ConditionKind::NotEqual => sign != 0,
            ConditionKind::Equal => sign == 0,
            ConditionKind::InDomain => true,
        }
    }

    /// The highest factor it reads, counted from 1; 0 for a constant.
    fn last(&self) -> usize {
        self.factors.iter().map(|(f, _)| f + 1).max().unwrap_or(0)
    }
}

/// A factor: a polynomial by its terms (each a list of letters with their exponents, and the coefficient's sign), or
/// an expression of its own.
#[derive(Clone, Debug)]
enum Factor {
    Polynomial(Terms),
    Other,
}

type Terms = Vec<(Vec<(String, usize)>, Sign)>;

/// A polynomial as a unit times irreducible factors, each with its key and whether its power is odd.
type Product = (Sign, Vec<(String, Terms, bool)>);

/// An expression n/d in the letters, both as products of irreducible factors.
#[derive(Debug)]
pub struct Signed {
    num: Product,
    den: Product,
}

/// The product for one polynomial in `letters`; `None` where the factorization stops at its cap.
fn product_of(store: &mut ExpressionStore, p: &MPoly, letters: &[String]) -> Res<Option<Product>> {
    let n = letters.len();
    if p.terms.is_empty() {
        return Ok(Some((0, Vec::new())));
    }
    let levels: Vec<usize> = (1..=n).collect();
    let r = from_mpoly(&mut store.ctx, p, &levels, n)?;
    let Some(found) = factor_capped(&mut store.ctx, &r, n)? else {
        return Ok(None);
    };
    let mut out = Vec::with_capacity(found.factors.len());
    for (g, m) in &found.factors {
        store.ctx.tick(1)?;
        // Written in its own letters, so that a factor has one key whatever the letters around it.
        let list: Terms = terms(g, n)
            .into_iter()
            .map(|(e, c)| {
                let own = e
                    .iter()
                    .zip(letters)
                    .filter(|(d, _)| **d > 0)
                    .map(|(d, l)| (l.clone(), *d))
                    .collect();
                (own, if c.is_negative() { -1 } else { 1 })
            })
            .collect();
        let mut names: Vec<&String> = list.iter().flat_map(|(e, _)| e.iter().map(|(l, _)| l)).collect();
        names.sort();
        names.dedup();
        let own: Vec<String> = names.into_iter().cloned().collect();
        let mut small = Vec::new();
        for (e, c) in terms(g, n) {
            let d = own
                .iter()
                .map(|l| e[letters.iter().position(|x| x == l).expect("a letter")])
                .collect();
            small.push((d, c));
        }
        let small = from_terms(&mut store.ctx, &small, own.len())?;
        out.push((format!("{}|{}", own.join(","), key(&small)), list, m % 2 == 1));
    }
    Ok(Some((if found.unit.is_negative() { -1 } else { 1 }, out)))
}

/// `e` as a quotient of products, remembered by expression; `None` when it is not a quotient of polynomials or is not
/// factored within the cap.
fn signed(store: &mut ExpressionStore, e: ExprId) -> Res<Option<Rc<Signed>>> {
    if let Some(known) = store.ctx.signed.get(&e.0) {
        return Ok(known.clone());
    }
    let mut letters = store.free_symbols(&[e])?;
    letters.sort();
    let mut out = None;
    if let Some(f) = fraction_of(store, e, &letters)?
        && let Some(num) = product_of(store, &f.num, &letters)?
        && let Some(den) = product_of(store, &f.den, &letters)?
    {
        out = Some(Rc::new(Signed { num, den }));
    }
    store.ctx.signed.insert(e.0, out.clone());
    Ok(out)
}

/// The irreducible factors of a set of conditions, and the conditions in them.
#[derive(Clone, Debug, Default)]
pub struct SignTable {
    /// The letters, sorted.
    pub letters: Vec<String>,
    factors: Vec<Factor>,
    index: BTreeMap<String, usize>,
}

/// The expression a condition compares with zero.
pub fn expression_of(store: &mut ExpressionStore, c: &Condition) -> Res<ExprId> {
    match c.other {
        Some(o) => store.sub(c.expr, o),
        None => Ok(c.expr),
    }
}

impl SignTable {
    /// An empty table over the letters of `conditions`.
    pub fn over<'c>(
        store: &mut ExpressionStore,
        conditions: impl IntoIterator<Item = &'c Condition>,
    ) -> Res<SignTable> {
        let mut exprs = Vec::new();
        for c in conditions {
            exprs.push(expression_of(store, c)?);
        }
        let mut letters = store.free_symbols(&exprs)?;
        letters.sort();
        Ok(SignTable {
            letters,
            ..SignTable::default()
        })
    }

    /// The number of factors so far.
    pub fn len(&self) -> usize {
        self.factors.len()
    }

    /// Whether no condition with a letter was read yet.
    pub fn is_empty(&self) -> bool {
        self.factors.is_empty()
    }

    fn factor(&mut self, key: String, f: impl FnOnce() -> Factor) -> usize {
        if let Some(&i) = self.index.get(&key) {
            return i;
        }
        let i = self.factors.len();
        self.factors.push(f());
        self.index.insert(key, i);
        i
    }

    /// The condition in the table's factors, with a second one where a denominator must not be zero. A condition that
    /// holds only where its expression is defined, so both must hold.
    pub fn read(&mut self, store: &mut ExpressionStore, c: &Condition) -> Res<Vec<SignCondition>> {
        let e = expression_of(store, c)?;
        if c.kind == ConditionKind::InDomain {
            return Ok(Vec::new());
        }
        if let Some(read) = signed(store, e)? {
            let mut index = |p: &Product| -> Vec<(usize, bool)> {
                let of = |(k, t, odd): &(String, Terms, bool)| {
                    (self.factor(k.clone(), || Factor::Polynomial(t.clone())), *odd)
                };
                p.1.iter().map(of).collect()
            };
            let (mut factors, below) = (index(&read.num), index(&read.den));
            let (num, den) = (read.num.0, read.den.0);
            if below.is_empty() {
                return Ok(vec![SignCondition {
                    kind: c.kind,
                    unit: num * den,
                    factors,
                }]);
            }
            // The sign of n/d is the sign of n·d.
            factors.extend(below.iter().copied());
            return Ok(vec![
                SignCondition {
                    kind: c.kind,
                    unit: num * den,
                    factors,
                },
                SignCondition {
                    kind: ConditionKind::Nonzero,
                    unit: den,
                    factors: below,
                },
            ]);
        }
        // An expression of its own; −e is e with the other sign.
        let minus = store.neg(e)?;
        let known = format!("e|{}", store.digest(minus));
        let (i, unit) = match self.index.get(&known) {
            Some(&i) => (i, -1),
            None => (self.factor(format!("e|{}", store.digest(e)), || Factor::Other), 1),
        };
        Ok(vec![SignCondition {
            kind: c.kind,
            unit,
            factors: vec![(i, true)],
        }])
    }

    /// The signs each factor can take, given the signs each letter can take (`letters[i]` for `self.letters[i]`): a
    /// sum whose terms all have one sign has that sign. Never a sign too few.
    pub fn possible(&self, store: &mut ExpressionStore, letters: &[Vec<Sign>], domain: Domain) -> Res<Vec<Vec<Sign>>> {
        let mut out = Vec::with_capacity(self.factors.len());
        for f in &self.factors {
            let terms = match f {
                Factor::Polynomial(terms) => terms,
                Factor::Other => {
                    out.push(if domain == Domain::Real {
                        vec![-1, 0, 1]
                    } else {
                        vec![0, 1]
                    });
                    continue;
                }
            };
            let mut taken: Vec<Vec<Sign>> = Vec::with_capacity(terms.len());
            for (e, s) in terms {
                store.ctx.tick(1)?;
                let mut values = vec![*s];
                for (l, d) in e {
                    let j = self.letters.binary_search(l).expect("a letter of the table");
                    let mut next = Vec::with_capacity(3);
                    for v in &values {
                        for t in &letters[j] {
                            let w = v * if d % 2 == 0 { t * t } else { *t };
                            if !next.contains(&w) {
                                next.push(w);
                            }
                        }
                    }
                    values = next;
                }
                taken.push(values);
            }
            let any = |s: Sign| taken.iter().any(|v| v.contains(&s));
            let always = |s: Sign| taken.iter().any(|v| v == &[s]);
            out.push(if domain != Domain::Real {
                // Over ℂ only a single term decides: zero when a letter in it is, else not zero.
                match taken.as_slice() {
                    [one] if !one.contains(&0) => vec![1],
                    _ if taken.iter().all(|v| v == &[0]) => vec![0],
                    _ => vec![0, 1],
                }
            } else {
                match (any(-1), any(1)) {
                    (false, false) => vec![0],
                    (false, true) if always(1) => vec![1],
                    (false, true) => vec![0, 1],
                    (true, false) if always(-1) => vec![-1],
                    (true, false) => vec![-1, 0],
                    (true, true) => vec![-1, 0, 1],
                }
            });
        }
        Ok(out)
    }

    /// Whether no assignment of the possible signs satisfies every condition: then they cannot hold together. `false`
    /// proves nothing.
    pub fn contradiction(
        &self,
        store: &mut ExpressionStore,
        conditions: &[SignCondition],
        possible: &[Vec<Sign>],
    ) -> Res<bool> {
        let mut by_last: Vec<Vec<&SignCondition>> = vec![Vec::new(); possible.len() + 1];
        for c in conditions {
            by_last[c.last()].push(c);
        }
        let mut at = Vec::with_capacity(possible.len());
        if by_last[0].iter().any(|c| !c.holds(&at)) {
            return Ok(true);
        }
        let mut steps = 0;
        let found = search(&mut at, possible, &by_last, &mut steps);
        store.ctx.tick(steps)?;
        Ok(found == Some(false))
    }
}

/// Whether some extension of `at` satisfies every condition; `None` past the step limit.
fn search(
    at: &mut Vec<Sign>,
    possible: &[Vec<Sign>],
    by_last: &[Vec<&SignCondition>],
    steps: &mut u64,
) -> Option<bool> {
    if at.len() == possible.len() {
        return Some(true);
    }
    for s in &possible[at.len()] {
        *steps += 1;
        if *steps > STEPS {
            return None;
        }
        at.push(*s);
        let fits = by_last[at.len()].iter().all(|c| c.holds(at));
        let r = if fits {
            search(at, possible, by_last, steps)
        } else {
            Some(false)
        };
        at.pop();
        if r != Some(false) {
            return r;
        }
    }
    Some(false)
}
