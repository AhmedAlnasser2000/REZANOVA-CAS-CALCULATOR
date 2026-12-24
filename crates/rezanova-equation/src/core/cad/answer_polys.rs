// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The polynomials of an answer (EQUATION-CHECK1 part 4, `docs/architecture/equation/check1-spec.md` §6, Part 5). An
//! end, a coordinate or a condition of an answer is a function e of the variables before it, written with rational
//! operations and roots, or as the k-th root of a polynomial. A decomposition whose projection also holds the
//! polynomials collected here has cells C over which each such function is
//! - defined: what it divides by, and what it takes an even root of, keeps its sign on C;
//! - continuous, and a root in the next variable t of a polynomial P with P(x, e(x)) = 0 for every x in C.
//!
//! Where P(x, t) is not zero for every t, its real roots over C are finitely many disjoint continuous functions, so e
//! is one of them all along C: what holds between it and the other boundaries at one point of C holds at every point.
//!
//! P is found by elimination: every root g = u^(p/q) in e gives g^q·d^p = n^p with u = n/d, and resultants take the
//! g's out one after another. The same is done for a divisor, a radicand or a condition that itself holds roots, except
//! for u + v·g with one root g of a quotient of polynomials, or one algebraic number g: there the norm N, the product of
//! u + v·gᵢ over the conjugates gᵢ of g, is enough. Take a cell where N, v and (for an even root) the radicand keep
//! their signs. Where N is not zero, neither is u + v·g. Where N = 0, some u + v·gᵢ is zero at each point, and never
//! two of them unless v·g = 0, so one and the same all along the cell; for an odd root of a real number only the real
//! gᵢ counts. Either way u + v·g keeps its sign.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::algebraic::root_of::RootOf;
use crate::core::cad::recursive::{RPoly, coefficient, degree, from_mpoly, is_zero, raise, resultant, terms};
use crate::core::execution::Res;
use crate::core::parameters::mpoly::{
    MPoly, add, coefficients_in, degree_in, fraction_of, multiply, power, scale, subtract, variable,
};
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::solution_set::PointValue;

/// The most roots one end may hold.
const ROOTS: usize = 4;

/// The next variable, and the roots: letters no one can type.
const NEXT: &str = "ᛏ";

fn root_name(i: usize) -> String {
    format!("ᚱ{i}")
}

/// The polynomials collected for one answer over `names`.
pub struct AnswerPolys<'a> {
    names: &'a [String],
    /// All of them, over every variable (level n).
    pub all: Vec<RPoly>,
}

/// A function over the cells of level d by its polynomials P of level d + 1, none of which may be zero for every t
/// over a cell where the function is used.
pub type Function = Vec<RPoly>;

/// The variables of one function: `outer`, then the next variable, then the roots g₁, g₂, …, with the relation of each.
struct Roots {
    d: usize,
    vars: Vec<String>,
    relations: Vec<RPoly>,
}

impl Roots {
    fn width(&self) -> usize {
        self.vars.len()
    }

    /// Whether p holds a root.
    fn in_roots(&self, p: &MPoly) -> bool {
        (self.d + 1..self.width()).any(|i| degree_in(p, i) > 0)
    }

    fn dense(&self, store: &mut ExpressionStore, p: &MPoly) -> Res<RPoly> {
        let levels: Vec<usize> = (1..=self.width()).collect();
        from_mpoly(&mut store.ctx, p, &levels, self.width())
    }

    /// p with the roots taken out, over the outer variables and the next one; `None` when nothing is left.
    fn eliminate(&self, store: &mut ExpressionStore, p: &MPoly) -> Res<Option<RPoly>> {
        // While the roots are read, only the inner ones have their relation; p does not hold the later ones.
        let mut out = lowered(self.dense(store, p)?, self.width(), self.d + 1 + self.relations.len());
        for (i, relation) in self.relations.iter().enumerate().rev() {
            let level = self.d + 2 + i;
            out = if degree(&out) <= 0 {
                coefficient(&out, 0, level)
            } else {
                resultant(&mut store.ctx, &out, relation, level)?
            };
            if is_zero(&out) {
                return Ok(None);
            }
        }
        Ok((!is_zero(&out)).then_some(out))
    }
}

impl<'a> AnswerPolys<'a> {
    /// None yet, over `names` (the parameters, then the unknowns).
    pub fn over(names: &'a [String]) -> AnswerPolys<'a> {
        AnswerPolys { names, all: Vec::new() }
    }

    fn keep(&mut self, p: &RPoly, level: usize) {
        if level > 0 {
            self.all.push(raise(p, level, self.names.len()));
        }
    }

    /// An end or coordinate of the variable number d + 1, over the cells of level d. `None` when it is not a function
    /// of the kind described above.
    pub fn end(&mut self, store: &mut ExpressionStore, v: &PointValue, d: usize) -> Res<Option<Function>> {
        let e = match v {
            PointValue::Rational(q) => store.number(q.clone())?,
            PointValue::Expression(e) => *e,
            PointValue::Algebraic { root, .. } => store.algebraic(root)?,
            PointValue::Root(r) => {
                if r.variable != self.names[d] {
                    return Ok(None);
                }
                let Some(f) = fraction_of(store, r.poly, &self.names[..=d])? else {
                    return Ok(None);
                };
                let levels: Vec<usize> = (1..=d + 1).collect();
                let p = from_mpoly(&mut store.ctx, &f.num, &levels, d + 1)?;
                if degree_in(&f.den, d) > 0 || is_zero(&p) {
                    return Ok(None);
                }
                let den = from_mpoly(&mut store.ctx, &f.den, &levels, d + 1)?;
                self.keep(&p, d + 1);
                self.keep(&den, d + 1);
                return Ok(Some(vec![p]));
            }
        };
        let Some((roots, mut functions)) = self.roots(store, e, d)? else {
            return Ok(None);
        };
        let Some(f) = self.fraction(store, e, &roots)? else {
            return Ok(None);
        };
        // t·den − num.
        let t = variable(&mut store.ctx, &roots.vars, NEXT)?;
        let left = multiply(&mut store.ctx, &t, &f.den)?;
        let p = subtract(&mut store.ctx, &left, &f.num)?;
        let Some(p) = roots.eliminate(store, &p)? else {
            return Ok(None);
        };
        if !self.sign(store, &roots, &f.den, &mut functions)? {
            return Ok(None);
        }
        self.keep(&p, d + 1);
        functions.push(p);
        Ok(Some(functions))
    }

    /// The sign of `e` over the cells of level d, d the number of variables up to its last one.
    pub fn condition(&mut self, store: &mut ExpressionStore, e: ExprId, d: usize) -> Res<Option<Function>> {
        let Some((roots, mut functions)) = self.roots(store, e, d)? else {
            return Ok(None);
        };
        let Some(f) = self.fraction(store, e, &roots)? else {
            return Ok(None);
        };
        for p in [&f.num, &f.den] {
            if !self.sign(store, &roots, p, &mut functions)? {
                return Ok(None);
            }
        }
        Ok(Some(functions))
    }

    fn fraction(
        &self,
        store: &mut ExpressionStore,
        e: ExprId,
        roots: &Roots,
    ) -> Res<Option<crate::core::parameters::mpoly::Fraction>> {
        let mut by = BTreeMap::new();
        for (i, n) in root_nodes(store, e)?.unwrap_or_default().into_iter().enumerate() {
            by.insert(n, store.symbol(&root_name(i))?);
        }
        let named = store.replace(e, &by)?;
        fraction_of(store, named, &roots.vars)
    }

    /// Keeps the sign of p (over the outer variables and the roots) constant on every cell of level d.
    fn sign(&mut self, store: &mut ExpressionStore, roots: &Roots, p: &MPoly, out: &mut Function) -> Res<bool> {
        if p.terms.is_empty() {
            return Ok(true);
        }
        if !roots.in_roots(p) {
            let q = roots.dense(store, p)?;
            // Without roots: its own polynomial, with the variables of the roots left out.
            self.keep(&lowered(q, roots.width(), roots.d), roots.d);
            return Ok(true);
        }
        if let Some(v) = self.beside_one_root(store, roots, p)? {
            let Some(norm) = roots.eliminate(store, p)? else {
                return Ok(false);
            };
            self.keep(&lowered(norm, roots.d + 1, roots.d), roots.d);
            self.keep(&v, roots.d);
            return Ok(true);
        }
        if roots.d == self.names.len() {
            // No variable after the last one to compare in.
            return Ok(false);
        }
        // As a function of its own, compared with 0: t − p and t.
        let t = variable(&mut store.ctx, &roots.vars, NEXT)?;
        let q = subtract(&mut store.ctx, &t, p)?;
        let Some(q) = roots.eliminate(store, &q)? else {
            return Ok(false);
        };
        self.keep(&q, roots.d + 1);
        out.push(q);
        let zero = crate::core::cad::recursive::variable(roots.d + 1, roots.d + 1);
        self.keep(&zero, roots.d + 1);
        Ok(true)
    }

    /// v where p = u + v·g with one root g, whose radicand holds no other.
    fn beside_one_root(&self, store: &mut ExpressionStore, roots: &Roots, p: &MPoly) -> Res<Option<RPoly>> {
        let held: Vec<usize> = (roots.d + 1..roots.width()).filter(|&i| degree_in(p, i) > 0).collect();
        let &[i] = held.as_slice() else {
            return Ok(None);
        };
        // The relation of g, over the variables up to it: nothing between the outer variables and g may occur in it.
        let (relation, level) = (&roots.relations[i - roots.d - 1], i + 1);
        let alone = terms(relation, level)
            .iter()
            .all(|(e, _)| e[roots.d + 1..level - 1].iter().all(|x| *x == 0));
        if degree_in(p, i) != 1 || !alone {
            return Ok(None);
        }
        let v = roots.dense(store, &coefficients_in(p, i)[1])?;
        Ok(Some(lowered(v, roots.width(), roots.d)))
    }

    /// The roots in e, with what keeps each defined and continuous.
    fn roots(&mut self, store: &mut ExpressionStore, e: ExprId, d: usize) -> Res<Option<(Roots, Function)>> {
        let Some(nodes) = root_nodes(store, e)?.filter(|n| n.len() <= ROOTS) else {
            return Ok(None);
        };
        let mut vars = self.names[..d].to_vec();
        vars.push(NEXT.to_string());
        vars.extend((0..nodes.len()).map(root_name));
        let mut roots = Roots {
            d,
            vars,
            relations: Vec::new(),
        };
        let mut functions = Vec::new();
        let mut by: BTreeMap<ExprId, ExprId> = BTreeMap::new();
        for (i, n) in nodes.iter().enumerate() {
            let g = variable(&mut store.ctx, &roots.vars, &root_name(i))?;
            let relation = match store.node(*n).clone() {
                Node::Algebraic { poly, .. } => {
                    // A number: the root of its minimal polynomial.
                    let mut sum = scale_zero(&g);
                    for (k, c) in poly.iter().enumerate() {
                        let p = power(&mut store.ctx, &g, &BigInt::from(k as u64))?;
                        let c = rational(&mut store.ctx, c.clone(), BigInt::ONE)?;
                        let term = scale(&mut store.ctx, &p, &c)?;
                        sum = add(&mut store.ctx, &sum, &term)?;
                    }
                    sum
                }
                Node::Pow { base, exponent } => {
                    let q = store.number_value(exponent).expect("a rational exponent").clone();
                    let inner = store.replace(base, &by)?;
                    let Some(u) = fraction_of(store, inner, &roots.vars)? else {
                        return Ok(None);
                    };
                    let even = q.den.is_even();
                    if !self.sign(store, &roots, &u.den, &mut functions)?
                        || (even || q.num.is_negative()) && !self.sign(store, &roots, &u.num, &mut functions)?
                    {
                        return Ok(None);
                    }
                    // g^q·d^p = n^p; with p < 0, g^q·n^|p| = d^|p|.
                    let p = q.num.abs();
                    let (up, down) = if q.num.is_negative() {
                        (&u.den, &u.num)
                    } else {
                        (&u.num, &u.den)
                    };
                    let left = power(&mut store.ctx, &g, &q.den)?;
                    let below = power(&mut store.ctx, down, &p)?;
                    let left = multiply(&mut store.ctx, &left, &below)?;
                    let right = power(&mut store.ctx, up, &p)?;
                    subtract(&mut store.ctx, &left, &right)?
                }
                _ => return Ok(None),
            };
            // Over the variables up to g itself: later ones do not occur in it.
            let r = roots.dense(store, &relation)?;
            roots.relations.push(lowered(r, roots.width(), d + 2 + i));
            by.insert(*n, store.symbol(&root_name(i))?);
        }
        Ok(Some((roots, functions)))
    }
}

/// p, of level `from`, without the variables after `to`, which do not occur in it.
fn lowered(mut p: RPoly, from: usize, to: usize) -> RPoly {
    for level in (to + 1..=from).rev() {
        p = coefficient(&p, 0, level);
    }
    p
}

/// 0 over p's variables.
fn scale_zero(p: &MPoly) -> MPoly {
    MPoly {
        vars: p.vars.clone(),
        terms: crate::core::insertion::InsertionMap::new(),
    }
}

/// The nodes of e that are roots or algebraic numbers, inner ones first; `None` when e holds anything else that is not
/// a rational operation.
fn root_nodes(store: &mut ExpressionStore, e: ExprId) -> Res<Option<Vec<ExprId>>> {
    let mut out = Vec::new();
    for n in store.postorder(&[e])? {
        match store.node(n).clone() {
            Node::Number(_) | Node::Symbol(_) | Node::Add(_) | Node::Mul(_) => {}
            Node::Algebraic { root, .. } => {
                if !matches!(root, RootOf::Real(_)) {
                    return Ok(None);
                }
                out.push(n);
            }
            Node::Pow { exponent, .. } => match store.number_value(exponent) {
                Some(q) if q.den.is_one() => {}
                Some(_) => out.push(n),
                None => return Ok(None),
            },
            _ => return Ok(None),
        }
    }
    Ok(Some(out))
}
