// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Polynomial and rational problems whose coefficients involve transcendental constants (π, e, ln 2, sin 1, …) and
//! no parameters (port of `core/parameters/constants.ts`).
//!
//! Every maximal number-only subexpression that is not a rational number combination becomes an indeterminate cₖ, so
//! coefficients are polynomials in the cₖ with exact cancellation. A coefficient is zero or signed by `real_sign` of
//! its value (exact zero tests, otherwise certified refinement; an algebraic relation among the constants that no
//! test recognizes ends in a typed work stop). Euclid with these zero tests gives gcds at the actual values, hence a
//! square-free coprime basis. Real roots are counted by Sturm sequences and isolated by bisection to rational bounds;
//! roots of different basis polynomials are separated, and the cells between them are decided at rational samples
//! (the slice-1 assembly). Degree ≤ 2 roots get radical closed forms, higher degrees the j-th real root of
//! B(x; π, e, …) with its isolating bounds. Over ℂ one equation is the set of roots of its polynomial.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_abs, r_add, r_compare, r_divide, r_multiply, r_subtract, rational};
use crate::core::decision::rational_form::owners;
use crate::core::decision::real_set::assemble_values;
use crate::core::evidence::Evidence;
use crate::core::execution::{Code, Ctx, EqError, Res, demand};
use crate::core::insertion::InsertionMap;
use crate::core::js_sort::js_sort_by;
use crate::core::parameters::prover::refute_at;
use crate::core::periodic::complex_verify;
use crate::core::representation::enclosure::{Bounds, Enclosed, enclose};
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, NotExactReason, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore, Node, is_symbol_name};
use crate::core::representation::real_order::real_sign;
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, Op, ProblemInput, Relation, RelationProblem, relation_problem,
};
use crate::core::representation::solution_set::{
    Endpoint, EquationOutcome, PointValue, RootValue, SolutionSet, assert_outcome, compare_values, finite_set,
    normalize_set, resource_outcome, set_key, value_expression,
};
use crate::core::representation::transform::ProofLogBuilder;

use super::mpoly::{MPoly, add, coefficients_in, constant, is_zero, multiply, negate, scale, subtract, to_expression};
use super::specialize::parametric_atoms;
use crate::core::generators::closed_form_set::{condition_operator, holds};
use crate::core::periodic::rectangular::{ZeroTest, complex_is_zero};

/// A number-only leaf of the coefficient arithmetic: a constant, a function application, an algebraic number, or a
/// power whose exponent is not an integer.
pub(super) fn is_atom(store: &mut ExpressionStore, n: ExprId) -> Res<bool> {
    if !store.free_symbols(&[n])?.is_empty() {
        return Ok(false);
    }
    let exponent = match store.node(n) {
        Node::Constant(_) | Node::Apply { .. } | Node::Algebraic { .. } => return Ok(true),
        Node::Pow { exponent, .. } => *exponent,
        _ => return Ok(false),
    };
    let integral = store.number_value(exponent).is_some_and(|e| e.den.is_one());
    Ok(!integral || !store.free_symbols(&[exponent])?.is_empty())
}

/// The roots TypeScript walks: both sides of every relation, then every condition's expressions.
pub fn problem_roots(problem: &RelationProblem) -> Vec<ExprId> {
    let mut roots: Vec<ExprId> = problem.relations.iter().flat_map(|r| [r.lhs, r.rhs]).collect();
    roots.extend(problem.conditions.iter().flat_map(|c| c.exprs()));
    roots
}

/// Whether a problem without parameters has a transcendental number among its coefficients.
pub fn has_transcendental_constants(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<bool> {
    for n in store.postorder(&problem_roots(problem))? {
        if is_atom(store, n)?
            && matches!(
                evaluate_exact(store, n, problem.domain)?,
                Evaluation::NotExact(NotExactReason::Transcendental, _)
            )
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The problem with every transcendental atom replaced by a fresh symbol, and the way back.
#[derive(Clone, Debug)]
pub struct ConstantForm {
    /// [target, …the constants' symbols].
    pub vars: Vec<String>,
    /// Symbol ↦ the atom it stands for.
    pub back: BTreeMap<String, ExprId>,
    /// The replaced problem.
    pub problem: RelationProblem,
}

fn replace_atoms(
    store: &mut ExpressionStore,
    root: ExprId,
    targets: &[String],
    names: &mut InsertionMap<ExprId, String>,
    back: &mut BTreeMap<String, ExprId>,
) -> Res<ExprId> {
    let mut mapped: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    for n in store.postorder(&[root])? {
        let m = |c: &ExprId| mapped[c];
        let out = if is_atom(store, n)? {
            let name = match names.get(&n) {
                Some(name) => name.clone(),
                None => {
                    let mut k = names.len() + 1;
                    while !is_symbol_name(&format!("c{k}")) || targets.contains(&format!("c{k}")) {
                        k += 1;
                    }
                    let name = format!("c{k}");
                    names.insert(n, name.clone());
                    back.insert(name.clone(), n);
                    name
                }
            };
            store.symbol(&name)?
        } else {
            match store.node(n).clone() {
                Node::Add(args) => {
                    let a: Vec<ExprId> = args.iter().map(m).collect();
                    store.add(&a)?
                }
                Node::Mul(args) => {
                    let a: Vec<ExprId> = args.iter().map(m).collect();
                    store.mul(&a)?
                }
                Node::Pow { base, exponent } => store.pow(m(&base), m(&exponent))?,
                // A function of the unknown or of a letter: |x − π|.
                Node::Apply { func, arg } => store.apply(func, m(&arg))?,
                _ => n,
            }
        };
        mapped.insert(n, out);
    }
    Ok(mapped[&root])
}

/// The problem with every transcendental atom replaced by a fresh symbol, and the way back.
pub fn constant_form(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<ConstantForm> {
    let mut back = BTreeMap::new();
    let mut names = InsertionMap::new();
    // The constants' names avoid the targets and the letters (W3a task 4: constants beside letters).
    let mut targets = problem.targets.clone();
    targets.extend(problem.parameters.iter().cloned());
    let mut relations = Vec::with_capacity(problem.relations.len());
    for r in &problem.relations {
        let lhs = replace_atoms(store, r.lhs, &targets, &mut names, &mut back)?;
        let rhs = replace_atoms(store, r.rhs, &targets, &mut names, &mut back)?;
        relations.push(Relation { op: r.op, lhs, rhs });
    }
    let mut conditions = Vec::with_capacity(problem.conditions.len());
    for c in &problem.conditions {
        let expr = replace_atoms(store, c.expr, &targets, &mut names, &mut back)?;
        let other = match c.other {
            Some(o) => Some(replace_atoms(store, o, &targets, &mut names, &mut back)?),
            None => None,
        };
        conditions.push(Condition {
            kind: c.kind,
            expr,
            other,
        });
    }
    let mut input = ProblemInput::new(problem.domain, relations, problem.targets.clone());
    input.conditions = conditions;
    let replaced = relation_problem(store, input)?;
    let mut vars = vec![problem.targets[0].clone()];
    vars.extend(replaced.parameters.iter().cloned());
    Ok(ConstantForm {
        vars,
        back,
        problem: replaced,
    })
}

type U = Vec<MPoly>;

fn zero_like(ctx: &mut Ctx, vars: &[String]) -> Res<MPoly> {
    Ok(constant(vars, rational(ctx, BigInt::ZERO, BigInt::ONE)?))
}

fn int(ctx: &mut Ctx, n: i64) -> Res<Rational> {
    rational(ctx, BigInt::from(n), BigInt::ONE)
}

/// A real root of a square-free basis polynomial: exact, or rational bounds lo < root < hi.
#[derive(Clone, Debug)]
pub struct Root {
    /// The polynomial.
    pub poly: U,
    /// Lower bound.
    pub lo: Rational,
    /// Upper bound.
    pub hi: Rational,
    /// The exact value, when rational.
    pub exact: Option<Rational>,
}

/// Exact arithmetic on univariate polynomials with constant coefficients, decided at the constants' values.
pub struct ConstantAlgebra {
    back: BTreeMap<String, ExprId>,
    signs: BTreeMap<String, i8>,
}

impl ConstantAlgebra {
    /// The algebra of a constant form.
    pub fn new(back: BTreeMap<String, ExprId>) -> ConstantAlgebra {
        ConstantAlgebra {
            back,
            signs: BTreeMap::new(),
        }
    }

    /// A coefficient's value.
    pub fn value(&self, store: &mut ExpressionStore, g: &MPoly) -> Res<ExprId> {
        let e = to_expression(store, g)?;
        store.substitute(e, &self.back)
    }

    /// A coefficient's sign at the constants' values.
    pub fn sign(&mut self, store: &mut ExpressionStore, g: &MPoly) -> Res<i8> {
        if is_zero(g) {
            return Ok(0);
        }
        let mut parts: Vec<String> = g
            .terms
            .iter()
            .map(|(k, v)| format!("{k}:{}/{}", v.num, v.den))
            .collect();
        parts.sort();
        let key = parts.join("|");
        if let Some(&s) = self.signs.get(&key) {
            return Ok(s);
        }
        let v = self.value(store, g)?;
        let s = real_sign(store, v)?;
        self.signs.insert(key, s);
        Ok(s)
    }

    fn trim(&mut self, store: &mut ExpressionStore, u: &[MPoly]) -> Res<U> {
        let mut out = u.to_vec();
        while let Some(last) = out.last() {
            let last = last.clone();
            if self.sign(store, &last)? == 0 {
                out.pop();
            } else {
                break;
            }
        }
        Ok(out)
    }

    fn derivative(&mut self, store: &mut ExpressionStore, u: &[MPoly]) -> Res<U> {
        let mut out = Vec::new();
        for (i, c) in u.iter().enumerate().skip(1) {
            let k = int(&mut store.ctx, i as i64)?;
            out.push(scale(&mut store.ctx, c, &k)?);
        }
        self.trim(store, &out)
    }

    fn reduce_step(ctx: &mut Ctx, r: &[MPoly], b: &[MPoly], lr: &MPoly, lb: &MPoly, shift: usize) -> Res<U> {
        let mut next = Vec::with_capacity(r.len());
        for (i, c) in r.iter().enumerate() {
            let m = multiply(ctx, c, lb)?;
            let t = if i >= shift {
                multiply(ctx, lr, &b[i - shift])?
            } else {
                zero_like(ctx, &c.vars)?
            };
            next.push(subtract(ctx, &m, &t)?);
        }
        Ok(next)
    }

    /// lc(b)^k·a mod b, with k (the number of steps).
    fn prem(&mut self, store: &mut ExpressionStore, a: &[MPoly], b: &[MPoly]) -> Res<(U, usize)> {
        let lb = b[b.len() - 1].clone();
        let mut r = self.trim(store, a)?;
        let mut steps = 0;
        while r.len() >= b.len() {
            store.ctx.tick(1)?;
            let lr = r[r.len() - 1].clone();
            let shift = r.len() - b.len();
            let next = Self::reduce_step(&mut store.ctx, &r, b, &lr, &lb, shift)?;
            r = self.trim(store, &next)?;
            steps += 1;
        }
        Ok((r, steps))
    }

    fn gcd(&mut self, store: &mut ExpressionStore, a: &[MPoly], b: &[MPoly]) -> Res<U> {
        let mut x = self.trim(store, a)?;
        let mut y = self.trim(store, b)?;
        if x.len() < y.len() {
            std::mem::swap(&mut x, &mut y);
        }
        while !y.is_empty() {
            let (r, _) = self.prem(store, &x, &y)?;
            x = y;
            y = r;
        }
        Ok(x)
    }

    /// a/b up to a nonzero constant factor, for b dividing a.
    fn quotient(&mut self, store: &mut ExpressionStore, a: &[MPoly], b: &[MPoly]) -> Res<U> {
        let lb = b[b.len() - 1].clone();
        let mut q: Vec<Option<MPoly>> = Vec::new();
        let mut r = self.trim(store, a)?;
        while r.len() >= b.len() {
            store.ctx.tick(1)?;
            let lr = r[r.len() - 1].clone();
            let shift = r.len() - b.len();
            for qi in q.iter_mut().flatten() {
                *qi = multiply(&mut store.ctx, qi, &lb)?;
            }
            while q.len() <= shift {
                q.push(None);
            }
            let prior = match &q[shift] {
                Some(p) => p.clone(),
                None => zero_like(&mut store.ctx, &lr.vars)?,
            };
            q[shift] = Some(add(&mut store.ctx, &prior, &lr)?);
            // lb·r − lr·x^shift·b: the top coefficient cancels exactly.
            let next = Self::reduce_step(&mut store.ctx, &r, b, &lr, &lb, shift)?;
            r = self.trim(store, &next)?;
        }
        demand(
            r.is_empty(),
            Code::VerificationFailed,
            "a basis polynomial does not divide",
        )?;
        let mut out = Vec::with_capacity(q.len());
        for qi in q {
            out.push(match qi {
                Some(p) => p,
                None => zero_like(&mut store.ctx, &lb.vars)?,
            });
        }
        self.trim(store, &out)
    }

    fn divides(&mut self, store: &mut ExpressionStore, b: &[MPoly], a: &[MPoly]) -> Res<bool> {
        Ok(self.prem(store, a, b)?.0.is_empty())
    }

    /// The square-free part.
    pub fn square_free(&mut self, store: &mut ExpressionStore, u: &[MPoly]) -> Res<U> {
        let d = self.derivative(store, u)?;
        let g = self.gcd(store, u, &d)?;
        if g.len() <= 1 {
            self.trim(store, u)
        } else {
            self.quotient(store, u, &g)
        }
    }

    fn coprime_basis(&mut self, store: &mut ExpressionStore, inputs: &[U]) -> Res<Vec<U>> {
        let mut basis: Vec<U> = Vec::new();
        for input in inputs {
            let mut f = self.square_free(store, input)?;
            let mut i = 0;
            while i < basis.len() && f.len() > 1 {
                let g = self.gcd(store, &f, &basis[i])?;
                if g.len() <= 1 {
                    i += 1;
                    continue;
                }
                let rest = self.quotient(store, &basis[i].clone(), &g)?;
                let keep_rest = rest.len() > 1;
                if keep_rest {
                    basis.splice(i..i + 1, [g.clone(), rest]);
                } else {
                    basis.splice(i..i + 1, [g.clone()]);
                }
                f = self.quotient(store, &f, &g)?;
                i += if keep_rest { 1 } else { 0 };
                i += 1;
            }
            if f.len() > 1 {
                basis.push(f);
            }
        }
        Ok(basis)
    }

    fn at(&self, store: &mut ExpressionStore, u: &[MPoly], q: &Rational) -> Res<MPoly> {
        let vars = u.first().map(|g| g.vars.clone()).unwrap_or_default();
        let mut acc = zero_like(&mut store.ctx, &vars)?;
        for c in u.iter().rev() {
            let s = scale(&mut store.ctx, &acc, q)?;
            acc = add(&mut store.ctx, &s, c)?;
        }
        Ok(acc)
    }

    fn sign_at(&mut self, store: &mut ExpressionStore, u: &[MPoly], q: &Rational) -> Res<i8> {
        if u.is_empty() {
            return Ok(0);
        }
        let v = self.at(store, u, q)?;
        self.sign(store, &v)
    }

    /// The Sturm sequence of u.
    pub fn sturm(&mut self, store: &mut ExpressionStore, u: &[MPoly]) -> Res<Vec<U>> {
        let first = self.trim(store, u)?;
        let second = self.derivative(store, u)?;
        let mut seq = vec![first, second];
        while seq[seq.len() - 1].len() > 1 {
            let a = seq[seq.len() - 2].clone();
            let b = seq[seq.len() - 1].clone();
            let (r, steps) = self.prem(store, &a, &b)?;
            if r.is_empty() {
                break;
            }
            // −prem with a positive multiplier keeps the Sturm property.
            let positive = self.sign(store, &b[b.len() - 1])? > 0 || steps % 2 == 0;
            seq.push(if positive {
                let mut n = Vec::with_capacity(r.len());
                for c in &r {
                    n.push(negate(&mut store.ctx, c)?);
                }
                n
            } else {
                r
            });
        }
        Ok(seq)
    }

    /// Sign variations of a Sturm sequence at q.
    fn variations_at(&mut self, store: &mut ExpressionStore, seq: &[U], q: &Rational) -> Res<usize> {
        let (mut count, mut last) = (0, 0i8);
        for s in seq {
            let v = self.sign_at(store, s, q)?;
            if v != 0 {
                if last != 0 && v != last {
                    count += 1;
                }
                last = v;
            }
        }
        Ok(count)
    }

    /// Sign variations of a Sturm sequence at ±∞.
    fn variations_inf(&mut self, store: &mut ExpressionStore, seq: &[U], side: i8) -> Res<usize> {
        let (mut count, mut last) = (0, 0i8);
        for s in seq {
            let lead = self.sign(store, &s[s.len() - 1])?;
            let v = lead * if side < 0 && (s.len() - 1) % 2 == 1 { -1 } else { 1 };
            if v != 0 {
                if last != 0 && v != last {
                    count += 1;
                }
                last = v;
            }
        }
        Ok(count)
    }

    fn coefficient_bounds(&self, store: &mut ExpressionStore, g: &MPoly) -> Res<Bounds> {
        let mut bits = 32u64;
        loop {
            store.ctx.tick(1)?;
            let v = self.value(store, g)?;
            match enclose(store, v, bits)? {
                Enclosed::Bounds(b) => return Ok(b),
                Enclosed::Unknown => {}
                _ => demand(false, Code::InvalidInput, "a coefficient cannot be enclosed")?,
            }
            bits = bits.saturating_mul(2);
        }
    }

    /// A power of two above every real root (Cauchy, from certified enclosures of the coefficients).
    fn root_bound(&self, store: &mut ExpressionStore, u: &[MPoly]) -> Res<Rational> {
        let lead_poly = &u[u.len() - 1];
        let mut lead = self.coefficient_bounds(store, lead_poly)?;
        let mut bits = 64u64;
        loop {
            let zero = int(&mut store.ctx, 0)?;
            if !(r_compare(&mut store.ctx, &lead.lo, &zero)? != Ordering::Greater
                && r_compare(&mut store.ctx, &lead.hi, &zero)? != Ordering::Less)
            {
                break;
            }
            let v = self.value(store, lead_poly)?;
            if let Enclosed::Bounds(b) = enclose(store, v, bits)? {
                lead = b;
            }
            bits = bits.saturating_mul(2);
        }
        let ctx = &mut store.ctx;
        let zero = int(ctx, 0)?;
        let low = if r_compare(ctx, &lead.lo, &zero)? == Ordering::Greater {
            lead.lo.clone()
        } else {
            r_abs(ctx, &lead.hi)?
        };
        let mut max = int(ctx, 0)?;
        for c in &u[..u.len() - 1] {
            let b = self.coefficient_bounds(store, c)?;
            let ctx = &mut store.ctx;
            let al = r_abs(ctx, &b.lo)?;
            let ah = r_abs(ctx, &b.hi)?;
            let m = if r_compare(ctx, &al, &ah)? == Ordering::Greater {
                r_abs(ctx, &b.lo)?
            } else {
                r_abs(ctx, &b.hi)?
            };
            if r_compare(ctx, &m, &max)? == Ordering::Greater {
                max = m;
            }
        }
        let ctx = &mut store.ctx;
        let one = int(ctx, 1)?;
        let q = r_divide(ctx, &max, &low)?;
        let cauchy = r_add(ctx, &one, &q)?;
        let mut p = int(ctx, 1)?;
        while r_compare(ctx, &p, &cauchy)? != Ordering::Greater {
            let two = int(ctx, 2)?;
            p = r_multiply(ctx, &p, &two)?;
        }
        Ok(p)
    }

    /// Real roots of a square-free polynomial, ascending: exact rationals or rational bounds lo < root < hi.
    pub fn isolate(&mut self, store: &mut ExpressionStore, u: &[MPoly]) -> Res<Vec<Root>> {
        let seq = self.sturm(store, u)?;
        let big_b = self.root_bound(store, u)?;
        let mut out = Vec::new();
        let ctx = &mut store.ctx;
        let half = rational(ctx, BigInt::ONE, BigInt::from(2))?;
        let m1 = int(ctx, -1)?;
        let neg = r_multiply(ctx, &big_b, &m1)?;
        let mut stack: Vec<(Rational, Rational)> = vec![(neg, big_b)];
        while let Some((a, b)) = stack.pop() {
            store.ctx.tick(1)?;
            // Distinct roots in (a, b]: V(a) − V(b); the ends are never roots here (checked below).
            let n = self.variations_at(store, &seq, &a)? as i64 - self.variations_at(store, &seq, &b)? as i64;
            if n == 0 {
                continue;
            }
            if n == 1 {
                out.push(Root {
                    poly: u.to_vec(),
                    lo: a,
                    hi: b,
                    exact: None,
                });
                continue;
            }
            let ctx = &mut store.ctx;
            let s = r_add(ctx, &a, &b)?;
            let m = r_multiply(ctx, &s, &half)?;
            if self.sign_at(store, u, &m)? == 0 {
                out.push(Root {
                    poly: u.to_vec(),
                    lo: m.clone(),
                    hi: m.clone(),
                    exact: Some(m.clone()),
                });
                // Shift the cut off the exact root: a rational strictly between it and the next root is found by
                // halving.
                let ctx = &mut store.ctx;
                let w = r_subtract(ctx, &b, &a)?;
                let quarter = rational(ctx, BigInt::ONE, BigInt::from(4))?;
                let mut d = r_multiply(ctx, &w, &quarter)?;
                loop {
                    let ctx = &mut store.ctx;
                    let lo = r_subtract(ctx, &m, &d)?;
                    let hi = r_add(ctx, &m, &d)?;
                    let bad = self.sign_at(store, u, &lo)? == 0
                        || self.sign_at(store, u, &hi)? == 0
                        || self.variations_at(store, &seq, &lo)? as i64 - self.variations_at(store, &seq, &hi)? as i64
                            != 1;
                    if !bad {
                        break;
                    }
                    store.ctx.tick(1)?;
                    d = r_multiply(&mut store.ctx, &d, &half)?;
                }
                let ctx = &mut store.ctx;
                let lo = r_subtract(ctx, &m, &d)?;
                let hi = r_add(ctx, &m, &d)?;
                stack.push((a, lo));
                stack.push((hi, b));
                continue;
            }
            stack.push((a, m.clone()));
            stack.push((m, b));
        }
        js_sort_by(&mut out, |x, y| r_compare(&mut store.ctx, &x.lo, &y.lo))?;
        Ok(out)
    }

    /// Halve an isolating interval (no exact root).
    pub(crate) fn refine(&mut self, store: &mut ExpressionStore, r: &Root) -> Res<Root> {
        if r.exact.is_some() {
            return Ok(r.clone());
        }
        let ctx = &mut store.ctx;
        let s = r_add(ctx, &r.lo, &r.hi)?;
        let half = rational(ctx, BigInt::ONE, BigInt::from(2))?;
        let m = r_multiply(ctx, &s, &half)?;
        let sm = self.sign_at(store, &r.poly, &m)?;
        if sm == 0 {
            return Ok(Root {
                poly: r.poly.clone(),
                lo: m.clone(),
                hi: m.clone(),
                exact: Some(m),
            });
        }
        Ok(if sm == self.sign_at(store, &r.poly, &r.lo)? {
            Root { lo: m, ..r.clone() }
        } else {
            Root { hi: m, ..r.clone() }
        })
    }
}

/// Decides a problem with transcendental constants among its coefficients.
pub fn decide_constant_problem(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    match constant_set(store, problem) {
        Ok(Ok(set)) => {
            let proof = ProofLogBuilder::new(problem).build();
            if let SolutionSet::Finite { points, .. } = &set
                && points.is_empty()
            {
                return Ok(EquationOutcome::Empty { proof: Box::new(proof) });
            }
            Ok(EquationOutcome::Solved {
                set: normalize_set(store, &set, problem.domain)?,
                proof: Box::new(proof),
            })
        }
        Ok(Err(reason)) => Ok(EquationOutcome::IncompleteImplementation(reason)),
        Err(e) => resource_outcome(e),
    }
}

struct Atom {
    u: U,
    op: Op,
}

fn root_atom_index(roots: &[(Root, usize, usize, usize)], i: usize) -> usize {
    roots[i].1
}

fn constant_set(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Result<SolutionSet, String>> {
    if problem.targets.len() != 1 {
        return Ok(Err(format!("{}: several target variables", owners::SYSTEMS)));
    }
    let x = problem.targets[0].clone();
    let form = constant_form(store, problem)?;
    let atoms = match parametric_atoms(store, &form.problem)? {
        Err(_) => {
            return Ok(Err(format!(
                "{}: transcendental constants beyond rational functions of the target",
                owners::PARAMETERS
            )));
        }
        Ok((_, atoms)) => atoms,
    };
    let mut alg = ConstantAlgebra::new(form.back.clone());
    let polys: Vec<Atom> = atoms
        .iter()
        .map(|a| Atom {
            u: coefficients_in(&a.poly, 0),
            op: a.op,
        })
        .collect();
    if problem.domain == Domain::Complex {
        return complex_set(store, &mut alg, &polys, &x);
    }
    // Constant atoms (no target) decide everything at once.
    let mut in_x = Vec::with_capacity(polys.len());
    for p in &polys {
        in_x.push(Atom {
            u: alg.trim(store, &p.u)?,
            op: p.op,
        });
    }
    for p in &in_x {
        if p.u.len() <= 1 {
            let s = if p.u.is_empty() { 0 } else { alg.sign(store, &p.u[0])? };
            if !holds(p.op, s) {
                return Ok(Ok(finite_set(std::slice::from_ref(&x), Vec::new())?));
            }
        }
    }
    let inputs: Vec<U> = in_x.iter().filter(|p| p.u.len() > 1).map(|p| p.u.clone()).collect();
    let basis = alg.coprime_basis(store, &inputs)?;
    // (root, basis index k, index j among its basis polynomial's roots, their count).
    let mut roots: Vec<(Root, usize, usize, usize)> = Vec::new();
    for (k, b) in basis.iter().enumerate() {
        let isolated = alg.isolate(store, b)?;
        let count = isolated.len();
        for (j, r) in isolated.into_iter().enumerate() {
            roots.push((r, k, j, count));
        }
    }
    // Separate roots of different basis polynomials (closed intervals pairwise disjoint).
    let mut changed = true;
    while changed {
        changed = false;
        js_sort_by(&mut roots, |a, b| r_compare(&mut store.ctx, &a.0.lo, &b.0.lo))?;
        let mut i = 0;
        while i + 1 < roots.len() {
            let ctx = &mut store.ctx;
            let overlap = r_compare(ctx, &roots[i].0.lo, &roots[i + 1].0.hi)? != Ordering::Greater
                && r_compare(ctx, &roots[i + 1].0.lo, &roots[i].0.hi)? != Ordering::Greater;
            if !overlap {
                i += 1;
                continue;
            }
            store.ctx.tick(1)?;
            demand(
                !(roots[i].0.exact.is_some() && roots[i + 1].0.exact.is_some()),
                Code::VerificationFailed,
                "two basis polynomials share a root",
            )?;
            let a = alg.refine(store, &roots[i].0)?;
            let b = alg.refine(store, &roots[i + 1].0)?;
            roots[i].0 = a;
            roots[i + 1].0 = b;
            changed = true;
            i += 1;
        }
    }
    let ctx = &mut store.ctx;
    let half = rational(ctx, BigInt::ONE, BigInt::from(2))?;
    let one = int(ctx, 1)?;
    let samples: Vec<Rational> = if roots.is_empty() {
        vec![int(ctx, 0)?]
    } else {
        let mut out = vec![r_subtract(ctx, &roots[0].0.lo, &one)?];
        for i in 0..roots.len() - 1 {
            let s = r_add(ctx, &roots[i].0.hi, &roots[i + 1].0.lo)?;
            out.push(r_multiply(ctx, &s, &half)?);
        }
        out.push(r_add(ctx, &roots[roots.len() - 1].0.hi, &one)?);
        out
    };
    let mut truth = Vec::with_capacity(2 * samples.len());
    for (i, q) in samples.iter().enumerate() {
        let mut all = true;
        for p in &in_x {
            if !holds(p.op, alg.sign_at(store, &p.u, q)?) {
                all = false;
                break;
            }
        }
        truth.push(all);
        if i < roots.len() {
            let k = root_atom_index(&roots, i);
            let at = roots[i].0.exact.clone().unwrap_or_else(|| roots[i].0.lo.clone());
            // On r's isolating interval no other basis root lies, so an atom not divisible by B keeps its sign
            // there.
            let mut all = true;
            for p in &in_x {
                let s = if p.u.len() > 1 && alg.divides(store, &basis[k], &p.u)? {
                    0
                } else {
                    alg.sign_at(store, &p.u, &at)?
                };
                if !holds(p.op, s) {
                    all = false;
                    break;
                }
            }
            truth.push(all);
        }
    }
    let mut values = Vec::with_capacity(roots.len());
    for (r, k, j, count) in &roots {
        values.push(root_value(store, &mut alg, &basis[*k], r, *j, *count, &x, &form.back)?);
    }
    let intervals = assemble_values(&values, &truth);
    if intervals.is_empty() {
        return Ok(Ok(finite_set(std::slice::from_ref(&x), Vec::new())?));
    }
    if intervals.iter().all(|(_, single)| *single) {
        let points = intervals
            .into_iter()
            .map(|(i, _)| match i.lo {
                Endpoint::Value(v) => vec![v],
                Endpoint::Infinity(_) => unreachable!("a point"),
            })
            .collect();
        return Ok(Ok(finite_set(std::slice::from_ref(&x), points)?));
    }
    Ok(Ok(SolutionSet::Intervals {
        variables: vec![x],
        intervals: intervals.into_iter().map(|(i, _)| i).collect(),
    }))
}

fn polynomial_in(store: &mut ExpressionStore, b: &[MPoly], x: &str, back: &BTreeMap<String, ExprId>) -> Res<ExprId> {
    let mut terms = vec![store.integer(0)?];
    for (i, g) in b.iter().enumerate() {
        terms.push(if i == 0 {
            to_expression(store, g)?
        } else {
            let e = to_expression(store, g)?;
            let s = store.symbol(x)?;
            let k = store.integer(i as i64)?;
            let p = store.pow(s, k)?;
            store.mul(&[e, p])?
        });
    }
    let sum = store.add(&terms)?;
    store.substitute(sum, back)
}

/// The value of an isolated root: a rational, a radical closed form (degree ≤ 2), or the j-th real root with bounds.
#[allow(clippy::too_many_arguments)]
fn root_value(
    store: &mut ExpressionStore,
    alg: &mut ConstantAlgebra,
    b: &[MPoly],
    r: &Root,
    j: usize,
    count: usize,
    x: &str,
    back: &BTreeMap<String, ExprId>,
) -> Res<PointValue> {
    if let Some(e) = &r.exact {
        return Ok(PointValue::Rational(e.clone()));
    }
    let mut c = Vec::with_capacity(b.len());
    for g in b {
        c.push(alg.value(store, g)?);
    }
    if b.len() == 2 {
        let n = store.neg(c[0])?;
        return Ok(PointValue::Expression(store.div(n, c[1])?));
    }
    if b.len() == 3 && count == 2 {
        let a = store.mul(&[c[1], c[1]])?;
        let four = store.integer(4)?;
        let m = store.mul(&[four, c[2], c[0]])?;
        let d = store.sub(a, m)?;
        let s = (if j == 0 { -1 } else { 1 }) * alg.sign(store, &b[2])? as i64;
        let n = store.neg(c[1])?;
        let si = store.integer(s)?;
        let sq = store.sqrt(d)?;
        let t = store.mul(&[si, sq])?;
        let num = store.add(&[n, t])?;
        let two = store.integer(2)?;
        let den = store.mul(&[two, c[2]])?;
        return Ok(PointValue::Expression(store.div(num, den)?));
    }
    let poly = polynomial_in(store, b, x, back)?;
    Ok(PointValue::Root(Box::new(RootValue {
        poly,
        variable: x.to_string(),
        index: j + 1,
        lo: Some(r.lo.clone()),
        hi: Some(r.hi.clone()),
    })))
}

fn complex_set(
    store: &mut ExpressionStore,
    alg: &mut ConstantAlgebra,
    polys: &[Atom],
    x: &str,
) -> Res<Result<SolutionSet, String>> {
    let no_test = || {
        format!(
            "{}: a complex constant coefficient without a zero test",
            owners::PARAMETERS
        )
    };
    let mut atoms = Vec::with_capacity(polys.len());
    for p in polys {
        let mut u = p.u.clone();
        while let Some(last) = u.last() {
            let zero = if is_zero(last) {
                true
            } else {
                let v = alg.value(store, last)?;
                match complex_is_zero(store, v)? {
                    ZeroTest::Unknown | ZeroTest::Undefined => return Ok(Err(no_test())),
                    z => z == ZeroTest::Zero,
                }
            };
            if zero {
                u.pop();
            } else {
                break;
            }
        }
        atoms.push(Atom { u, op: p.op });
    }
    let vars = [x.to_string()];
    for p in &atoms {
        if p.u.len() <= 1 && (p.op == Op::Eq) != p.u.is_empty() {
            return Ok(Ok(finite_set(&vars, Vec::new())?));
        }
    }
    let equations: Vec<&Atom> = atoms.iter().filter(|p| p.op == Op::Eq && p.u.len() > 1).collect();
    let others = atoms.iter().filter(|p| p.u.len() > 1 && p.op != Op::Eq).count();
    if equations.len() != 1 || others > 0 {
        return Ok(Err(format!(
            "{}: several relations in the target with transcendental constants over ℂ (follow-up ledger)",
            owners::PARAMETERS
        )));
    }
    let u = equations[0].u.clone();
    let mut c = Vec::with_capacity(u.len());
    for g in &u {
        c.push(alg.value(store, g)?);
    }
    if u.len() == 2 {
        let n = store.neg(c[0])?;
        let v = store.div(n, c[1])?;
        return Ok(Ok(finite_set(&vars, vec![vec![PointValue::Expression(v)]])?));
    }
    if u.len() == 3 {
        let a = store.mul(&[c[1], c[1]])?;
        let four = store.integer(4)?;
        let m = store.mul(&[four, c[2], c[0]])?;
        let d = store.sub(a, m)?;
        let two = store.integer(2)?;
        let two_a = store.mul(&[two, c[2]])?;
        let r = |store: &mut ExpressionStore, s: i64| -> Res<PointValue> {
            let n = store.neg(c[1])?;
            let si = store.integer(s)?;
            let sq = store.sqrt(d)?;
            let t = store.mul(&[si, sq])?;
            let num = store.add(&[n, t])?;
            Ok(PointValue::Expression(store.div(num, two_a)?))
        };
        let points = if complex_is_zero(store, d)? == ZeroTest::Zero {
            let n = store.neg(c[1])?;
            vec![vec![PointValue::Expression(store.div(n, two_a)?)]]
        } else {
            vec![vec![r(store, -1)?], vec![r(store, 1)?]]
        };
        return Ok(Ok(finite_set(&vars, points)?));
    }
    let poly = polynomial_in(store, &u, x, &alg.back.clone())?;
    Ok(Ok(SolutionSet::RootSet {
        variables: vars.to_vec(),
        poly,
    }))
}

// ---- verification ----

fn fail<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::VerificationFailed,
        reason,
    })
}

/// The checker has no method here: neither proven, tested nor refuted (EQUATION-CHECK1).
fn no_method<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::NotChecked,
        reason,
    })
}

/// Rational bounds of a real value (refined by `bits` for closed forms).
fn bounds_of(store: &mut ExpressionStore, v: &PointValue, bits: u64) -> Res<(Rational, Rational)> {
    let id = match v {
        PointValue::Rational(q) => return Ok((q.clone(), q.clone())),
        PointValue::Root(r) => {
            return match (&r.lo, &r.hi) {
                (Some(lo), Some(hi)) => Ok((lo.clone(), hi.clone())),
                _ => fail("a root without isolating bounds"),
            };
        }
        PointValue::Expression(id) => *id,
        PointValue::Algebraic { root, .. } => store.algebraic(root)?,
    };
    let mut b = bits;
    loop {
        store.ctx.tick(1)?;
        match enclose(store, id, b)? {
            Enclosed::Bounds(e) => return Ok((e.lo, e.hi)),
            Enclosed::Unknown => {}
            _ => return no_method("a value could not be computed to enough digits"),
        }
        b = b.saturating_mul(2);
    }
}

fn contains(store: &mut ExpressionStore, set: &SolutionSet, v: &PointValue) -> Res<bool> {
    match set {
        SolutionSet::Finite { points, .. } => {
            for p in points {
                if compare_values(store, &p[0], v)? == Ordering::Equal {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        SolutionSet::Intervals { intervals, .. } => {
            for i in intervals {
                let lo = match &i.lo {
                    Endpoint::Infinity(_) => Ordering::Less,
                    Endpoint::Value(e) => compare_values(store, e, v)?,
                };
                let hi = match &i.hi {
                    Endpoint::Infinity(_) => Ordering::Greater,
                    Endpoint::Value(e) => compare_values(store, e, v)?,
                };
                if (lo.is_lt() || (lo.is_eq() && i.lo_closed)) && (hi.is_gt() || (hi.is_eq() && i.hi_closed)) {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        _ => Ok(false),
    }
}

/// The work one point may take to be put back exactly; past it the answer is tested, not proven.
const PUT_BACK_CAP: u64 = 5_000_000;

/// The answer's own points put back into the problem: proven when each closed form satisfies it exactly. A root of a
/// polynomial in the constants is only shown to be that polynomial's root (`check_root`), so it leaves the answer
/// tested.
fn put_back(store: &mut ExpressionStore, problem: &RelationProblem, set: &SolutionSet) -> Res<Evidence> {
    let mut members = Vec::new();
    match set {
        SolutionSet::Finite { points, .. } => members.extend(points.iter().map(|p| p[0].clone())),
        SolutionSet::Intervals { intervals, .. } => {
            for i in intervals {
                for (end, closed) in [(&i.lo, i.lo_closed), (&i.hi, i.hi_closed)] {
                    if closed && let Endpoint::Value(v) = end {
                        members.push(v.clone());
                    }
                }
            }
        }
        _ => return Ok(Evidence::Tested),
    }
    let mut evidence = Evidence::Proven;
    for v in &members {
        if matches!(v, PointValue::Root(_)) {
            evidence = Evidence::Tested;
            continue;
        }
        let x = value_expression(store, v)?;
        match store.capped(PUT_BACK_CAP, |s| holds_at(s, problem, x))? {
            Some(true) => {}
            Some(false) => {
                refute_at(store, &problem.targets, &[x])?;
                return fail("a point of the answer does not satisfy the rows");
            }
            None => evidence = Evidence::Tested,
        }
    }
    Ok(evidence)
}

/// Whether every relation and condition holds at `x` (undefined counts as false).
fn holds_at(store: &mut ExpressionStore, problem: &RelationProblem, x: ExprId) -> Res<bool> {
    let values = BTreeMap::from([(problem.targets[0].clone(), x)]);
    let truth = |store: &mut ExpressionStore, e: ExprId, op: Op| -> Res<bool> {
        let id = store.substitute(e, &values)?;
        if let Evaluation::Undefined(_) = evaluate_exact(store, id, EvaluationDomain::Real)? {
            return Ok(false);
        }
        Ok(holds(op, real_sign(store, id)?))
    };
    for r in &problem.relations {
        let d = store.sub(r.lhs, r.rhs)?;
        if !truth(store, d, r.op)? {
            return Ok(false);
        }
    }
    for c in &problem.conditions {
        if c.kind == ConditionKind::InDomain {
            continue;
        }
        let e = match c.other {
            Some(o) => store.sub(c.expr, o)?,
            None => c.expr,
        };
        if !truth(store, e, condition_operator(c.kind))? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The bounds of a root value isolate exactly its index-th distinct real root.
fn check_root(store: &mut ExpressionStore, v: &RootValue) -> Res<()> {
    let zero = store.integer(0)?;
    let own = relation_problem(
        store,
        ProblemInput::new(
            Domain::Real,
            vec![Relation {
                op: Op::Eq,
                lhs: v.poly,
                rhs: zero,
            }],
            vec![v.variable.clone()],
        ),
    )?;
    let form = constant_form(store, &own)?;
    let atoms = match parametric_atoms(store, &form.problem)? {
        Ok((_, atoms)) if !atoms.is_empty() => atoms,
        _ => return fail("a root polynomial is not polynomial"),
    };
    let mut alg = ConstantAlgebra::new(form.back.clone());
    let u = alg.square_free(store, &coefficients_in(&atoms[0].poly, 0))?;
    let (Some(lo), Some(hi)) = (&v.lo, &v.hi) else {
        return fail("root bounds are not an interval");
    };
    if r_compare(&mut store.ctx, lo, hi)? != Ordering::Less {
        return fail("root bounds are not an interval");
    }
    if alg.sign_at(store, &u, lo)? == 0 || alg.sign_at(store, &u, hi)? == 0 {
        return fail("a root bound is itself a root");
    }
    let seq = alg.sturm(store, &u)?;
    let below = alg.variations_inf(store, &seq, -1)? as i64 - alg.variations_at(store, &seq, lo)? as i64;
    let inside = alg.variations_at(store, &seq, lo)? as i64 - alg.variations_at(store, &seq, hi)? as i64;
    if below != v.index as i64 - 1 || inside != 1 {
        return fail("root bounds do not isolate the indexed root");
    }
    Ok(())
}

/// Independent evidence for a constant-coefficient outcome:
/// - the proof is the problem itself;
/// - every root value's bounds isolate exactly its index-th real root (Sturm counts of its square-free polynomial at
///   the bounds);
/// - at rational samples before, between and after the claimed ends, membership in the claimed set equals the truth
///   of the problem there (certified signs);
/// - every claimed closed form satisfies the problem exactly (`put_back`; over ℂ that of `complex_verify`);
/// - re-deriving gives the same set.
pub fn verify_constant_outcome(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
) -> Res<Evidence> {
    assert_outcome(outcome)?;
    let (proof, set) = match outcome {
        EquationOutcome::Solved { set, proof } => (proof, Some(set)),
        EquationOutcome::Empty { proof } => (proof, None),
        _ => return Ok(Evidence::Proven),
    };
    let x = problem.targets[0].clone();
    if proof.root != problem.hash || !proof.records.is_empty() {
        return fail("a constants proof is the problem itself");
    }
    let set = match set {
        Some(s) => s.clone(),
        None => finite_set(std::slice::from_ref(&x), Vec::new())?,
    };
    let mut evidence = Evidence::Tested;
    if problem.domain == Domain::Real {
        let ends: Vec<PointValue> = match &set {
            SolutionSet::Finite { points, .. } => points.iter().map(|p| p[0].clone()).collect(),
            SolutionSet::Intervals { intervals, .. } => intervals
                .iter()
                .flat_map(|i| [&i.lo, &i.hi])
                .filter_map(|e| match e {
                    Endpoint::Value(v) => Some(v.clone()),
                    Endpoint::Infinity(_) => None,
                })
                .collect(),
            _ => return no_method("there is no check for this kind of answer"),
        };
        for v in &ends {
            if let PointValue::Root(r) = v {
                check_root(store, r)?;
            }
        }
        // Distinct ends in order, with rational samples strictly between them.
        let mut distinct: Vec<PointValue> = Vec::new();
        for (i, v) in ends.iter().enumerate() {
            if i == 0 || compare_values(store, &ends[i - 1], v)? != Ordering::Equal {
                distinct.push(v.clone());
            }
        }
        let mut samples = Vec::new();
        let mut bits = 64u64;
        for i in 0..=distinct.len() {
            store.ctx.tick(1)?;
            if i == 0 || i == distinct.len() {
                let (lo, hi) = if distinct.is_empty() {
                    let z = int(&mut store.ctx, 0)?;
                    (z.clone(), z)
                } else {
                    bounds_of(store, &distinct[if i == 0 { 0 } else { i - 1 }], bits)?
                };
                let ctx = &mut store.ctx;
                let one = int(ctx, 1)?;
                samples.push(if i == 0 {
                    r_subtract(ctx, &lo, &one)?
                } else {
                    r_add(ctx, &hi, &one)?
                });
                if distinct.is_empty() || i == distinct.len() {
                    break;
                }
                continue;
            }
            let mut u = bounds_of(store, &distinct[i - 1], bits)?;
            let mut w = bounds_of(store, &distinct[i], bits)?;
            while r_compare(&mut store.ctx, &u.1, &w.0)? != Ordering::Less {
                let closed = |v: &PointValue| matches!(v, PointValue::Expression(_) | PointValue::Algebraic { .. });
                if !closed(&distinct[i - 1]) && !closed(&distinct[i]) {
                    return fail("claimed bounds do not separate the ends");
                }
                bits = bits.saturating_mul(2);
                u = bounds_of(store, &distinct[i - 1], bits)?;
                w = bounds_of(store, &distinct[i], bits)?;
            }
            let ctx = &mut store.ctx;
            let s = r_add(ctx, &u.1, &w.0)?;
            let half = rational(ctx, BigInt::ONE, BigInt::from(2))?;
            samples.push(r_multiply(ctx, &s, &half)?);
        }
        for q in samples {
            let claimed = contains(store, &set, &PointValue::Rational(q.clone()))?;
            let x = store.number(q)?;
            if claimed != holds_at(store, problem, x)? {
                refute_at(store, &problem.targets, &[x])?;
                return fail("the answer and the rows disagree at a value");
            }
        }
        evidence = put_back(store, problem, &set)?;
    } else if matches!(set, SolutionSet::Finite { .. }) {
        let found = store.capped(PUT_BACK_CAP, |s| complex_verify::put_back(s, problem, &set))?;
        evidence = found.unwrap_or(Evidence::Tested);
    }
    let again = decide_constant_problem(store, problem)?;
    if again.kind() != outcome.kind() {
        return fail("the exact method differs from the answer when it runs again");
    }
    if let (EquationOutcome::Solved { set: a, .. }, EquationOutcome::Solved { set: b, .. }) = (&again, outcome) {
        let na = normalize_set(store, a, problem.domain)?;
        let nb = normalize_set(store, b, problem.domain)?;
        if set_key(store, &na)? != set_key(store, &nb)? {
            return fail("the answer differs from the one the exact method gives when it runs again");
        }
    }
    Ok(evidence)
}
