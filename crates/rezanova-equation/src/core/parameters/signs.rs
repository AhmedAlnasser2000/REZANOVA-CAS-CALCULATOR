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
//! is a factor of its own, of any sign where it is defined and [`UNDEFINED`] elsewhere: it can take part in a
//! contradiction only with itself and with what it needs to be defined. e^(0·u) is read as 1 where u is defined: the solver writes it where the unknown drops out.
//!
//! Over ℂ a factor is zero or not zero, and conditions with an order do not occur.

use std::collections::BTreeMap;
use std::rc::Rc;

use rezanova_bigint::BigInt;

use crate::core::algebra::factor_multivariate::factor_capped;
use crate::core::algebra::recursive::{from_terms, key, terms};
use crate::core::cad::recursive::from_mpoly;
use crate::core::execution::Res;
use crate::core::parameters::mpoly::{MPoly, fraction_of};
use crate::core::parameters::prover::needs;
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::relation::{Condition, ConditionKind, Domain};

/// The most assignments one search tries; past it the question stays open.
const STEPS: u64 = 200_000;

/// A sign: −1, 0 or 1 (over ℂ: 0, or 1 for any other value).
pub type Sign = i8;

/// The sign of a factor that has no value: no condition on it holds.
pub const UNDEFINED: Sign = 2;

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
            if s == UNDEFINED {
                return false;
            }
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
    pub fn last(&self) -> usize {
        self.factors.iter().map(|(f, _)| f + 1).max().unwrap_or(0)
    }
}

/// A factor: a polynomial by its terms (each a list of letters with their exponents, and the coefficient's sign), or
/// an expression of its own.
#[derive(Clone, Debug)]
enum Factor {
    Polynomial(Terms, Rc<Written>),
    Other(ExprId),
}

type Terms = Vec<(Vec<(String, usize)>, Sign)>;

/// A polynomial by its letters, and its terms as exponents and coefficients.
#[derive(Debug)]
struct Written {
    letters: Vec<String>,
    terms: Vec<(Vec<usize>, BigInt)>,
}

impl Written {
    fn expression(&self, store: &mut ExpressionStore) -> Res<ExprId> {
        let mut sum = Vec::with_capacity(self.terms.len());
        for (e, c) in &self.terms {
            let mut t = vec![store.integer(c.clone())?];
            // Without powers of 0: a⁰ has no value at a = 0.
            for (d, l) in e.iter().zip(&self.letters).filter(|(d, _)| **d > 0) {
                let (x, k) = (store.symbol(l)?, store.integer(*d as u64)?);
                t.push(store.pow(x, k)?);
            }
            sum.push(store.mul(&t)?);
        }
        store.add(&sum)
    }
}

/// One irreducible factor of a product.
#[derive(Debug)]
struct Part {
    key: String,
    terms: Terms,
    written: Rc<Written>,
    /// Whether its power is odd.
    odd: bool,
}

/// A polynomial as a unit times irreducible factors.
type Product = (Sign, Vec<Part>);

/// An expression n/d in the letters, both as products of irreducible factors.
#[derive(Debug)]
pub struct Signed {
    num: Product,
    den: Product,
    /// Further products that must not be zero.
    needs: Vec<Product>,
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
        let mut small: Vec<(Vec<usize>, BigInt)> = Vec::new();
        for (e, c) in terms(g, n) {
            let d = own
                .iter()
                .map(|l| e[letters.iter().position(|x| x == l).expect("a letter")])
                .collect();
            small.push((d, c));
        }
        let nested = from_terms(&mut store.ctx, &small, own.len())?;
        out.push(Part {
            key: format!("{}|{}", own.join(","), key(&nested)),
            terms: list,
            written: Rc::new(Written {
                letters: own,
                terms: small,
            }),
            odd: m % 2 == 1,
        });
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
    let (plain, below) = without_exponential_of_zero(store, e, &letters)?;
    if let Some(f) = fraction_of(store, plain, &letters)?
        && let Some(num) = product_of(store, &f.num, &letters)?
        && let Some(den) = product_of(store, &f.den, &letters)?
    {
        let mut needs = Vec::with_capacity(below.len());
        for d in &below {
            needs.push(product_of(store, d, &letters)?);
        }
        out = needs
            .into_iter()
            .collect::<Option<Vec<Product>>>()
            .map(|needs| Rc::new(Signed { num, den, needs }));
    }
    store.ctx.signed.insert(e.0, out.clone());
    Ok(out)
}

/// `e` with every e^(0/d) written as 1, and the denominators d that must then not be zero.
fn without_exponential_of_zero(
    store: &mut ExpressionStore,
    e: ExprId,
    letters: &[String],
) -> Res<(ExprId, Vec<MPoly>)> {
    let mut ones: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    let mut below = Vec::new();
    for n in store.postorder(&[e])? {
        if let Node::Apply { func: Func::Exp, arg } = store.node(n).clone()
            && let Some(f) = fraction_of(store, arg, letters)?
            && f.num.terms.is_empty()
        {
            ones.insert(n, store.integer(1)?);
            below.push(f.den);
        }
    }
    if ones.is_empty() {
        return Ok((e, below));
    }
    Ok((store.replace(e, &ones)?, below))
}

/// The irreducible factors of a condition that a product is zero, when it has several; `None` otherwise.
pub fn zero_factors(store: &mut ExpressionStore, c: &Condition) -> Res<Option<Vec<ExprId>>> {
    if c.kind != ConditionKind::Equal {
        return Ok(None);
    }
    let e = expression_of(store, c)?;
    let Some(read) = signed(store, e)?.filter(|s| s.num.1.len() > 1 && s.den.1.is_empty() && s.needs.is_empty()) else {
        return Ok(None);
    };
    let factors: Vec<Rc<Written>> = read.num.1.iter().map(|p| Rc::clone(&p.written)).collect();
    factors
        .iter()
        .map(|p| p.expression(store))
        .collect::<Res<_>>()
        .map(Some)
}

/// The irreducible factors of a set of conditions, and the conditions in them.
#[derive(Clone, Debug)]
pub struct SignTable {
    /// The letters, sorted.
    pub letters: Vec<String>,
    domain: Domain,
    factors: Vec<Factor>,
    /// For each factor that is an expression of its own: the conditions for it to be defined, where they are known.
    needs: BTreeMap<usize, Vec<SignCondition>>,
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
        domain: Domain,
    ) -> Res<SignTable> {
        let mut exprs = Vec::new();
        for c in conditions {
            exprs.push(expression_of(store, c)?);
        }
        let mut letters = store.free_symbols(&exprs)?;
        letters.sort();
        Ok(SignTable {
            letters,
            domain,
            factors: Vec::new(),
            needs: BTreeMap::new(),
            index: BTreeMap::new(),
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
                let of = |p: &Part| {
                    let make = || Factor::Polynomial(p.terms.clone(), Rc::clone(&p.written));
                    (self.factor(p.key.clone(), make), p.odd)
                };
                p.1.iter().map(of).collect()
            };
            // The sign of n/d is the sign of n·d.
            let mut factors = index(&read.num);
            let below = index(&read.den);
            factors.extend(below.iter().copied());
            let mut out = vec![SignCondition {
                kind: c.kind,
                unit: read.num.0 * read.den.0,
                factors,
            }];
            let mut not_zero = |unit: Sign, factors: Vec<(usize, bool)>| {
                if !factors.is_empty() {
                    out.push(SignCondition {
                        kind: ConditionKind::Nonzero,
                        unit,
                        factors,
                    });
                }
            };
            not_zero(read.den.0, below);
            for p in &read.needs {
                not_zero(p.0, index(p));
            }
            return Ok(out);
        }
        // An expression of its own; −e is e with the other sign.
        let minus = store.neg(e)?;
        let known = format!("e|{}", store.digest(minus));
        let own = format!("e|{}", store.digest(e));
        let (i, unit) = if let Some(&i) = self.index.get(&known) {
            (i, -1)
        } else if let Some(&i) = self.index.get(&own) {
            (i, 1)
        } else {
            // What it needs is read first, so that its signs are chosen after theirs.
            let mut rows = None;
            if let Some(list) = needs(store, e, self.domain)? {
                let mut read = Vec::with_capacity(list.len());
                for c in &list {
                    read.extend(self.read(store, c)?);
                }
                rows = Some(read);
            }
            let i = self.factor(own, || Factor::Other(e));
            if let Some(rows) = rows {
                self.needs.insert(i, rows);
            }
            (i, 1)
        };
        Ok(vec![SignCondition {
            kind: c.kind,
            unit,
            factors: vec![(i, true)],
        }])
    }

    /// "Factor `i` has the sign `s`" as a condition; `None` for [`UNDEFINED`].
    pub fn condition(&self, store: &mut ExpressionStore, i: usize, s: Sign) -> Res<Option<Condition>> {
        let e = match &self.factors[i] {
            Factor::Other(e) => *e,
            Factor::Polynomial(_, p) => p.expression(store)?,
        };
        Ok(Some(match s {
            0 => Condition::binary(ConditionKind::Equal, e, store.integer(0)?),
            1 if self.domain == Domain::Real => Condition::unary(ConditionKind::Positive, e),
            1 => Condition::unary(ConditionKind::Nonzero, e),
            -1 => Condition::unary(ConditionKind::Positive, store.neg(e)?),
            _ => return Ok(None),
        }))
    }

    /// Whether the last sign of `at` agrees with the others: a factor has no value exactly where something it needs
    /// does not hold.
    pub fn fits(&self, at: &[Sign]) -> bool {
        match self.needs.get(&(at.len() - 1)) {
            Some(rows) => (at[at.len() - 1] != UNDEFINED) == rows.iter().all(|c| c.holds(at)),
            None => true,
        }
    }

    /// The signs each factor can take, given the signs each letter can take (`letters[i]` for `self.letters[i]`): a
    /// sum whose terms all have one sign has that sign. Never a sign too few.
    pub fn possible(&self, store: &mut ExpressionStore, letters: &[Vec<Sign>]) -> Res<Vec<Vec<Sign>>> {
        let domain = self.domain;
        let mut out = Vec::with_capacity(self.factors.len());
        for f in &self.factors {
            let terms = match f {
                Factor::Polynomial(terms, _) => terms,
                Factor::Other(_) => {
                    out.push(if domain == Domain::Real {
                        vec![-1, 0, 1, UNDEFINED]
                    } else {
                        vec![0, 1, UNDEFINED]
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
        let found = self.search(&mut at, possible, &by_last, &mut steps);
        store.ctx.tick(steps)?;
        Ok(found == Some(false))
    }

    /// Whether some extension of `at` satisfies every condition; `None` past the step limit.
    fn search(
        &self,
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
            let fits = self.fits(at) && by_last[at.len()].iter().all(|c| c.holds(at));
            let r = if fits {
                self.search(at, possible, by_last, steps)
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
}
