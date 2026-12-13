// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact recognition of an expression as a rational function of one target variable x (port of
//! `decision/rational-form.ts`). Number-only subexpressions are coefficients; sums, products and integer powers of
//! x-dependent parts are polynomial arithmetic. Pure rational coefficients use ℚ[x] (gcd cancellation); anything else
//! keeps coefficients as number-only expressions, evaluated exactly at the end. What this slice does not own is
//! refused with the gate that owns it, never approximated.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::{Domain, QQ};
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::polynomial_division::exact_quotient;
use crate::core::algebra::polynomial_gcd::gcd_q;
use crate::core::algebra::rational::{Rational, r_add, r_negate, rational};
use crate::core::execution::{Code, Ctx, Res, demand};
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, ExactValue, NotExactReason, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node, safe_count};

/// The gates that own what this slice refuses.
pub mod owners {
    /// Exponentials, logarithms, Lambert W.
    pub const GENERATORS: &str = "EQUATION-GENERATORS1";
    /// Absolute values and radicals.
    pub const CONSTRAINTS: &str = "EQUATION-CONSTRAINTS1";
    /// Trigonometric functions.
    pub const PERIODIC: &str = "EQUATION-PERIODIC1";
    /// Parameters.
    pub const PARAMETERS: &str = "EQUATION-PARAMETERS1";
    /// Several targets.
    pub const SYSTEMS: &str = "EQUATION-SYSTEMS1";
}

/// This slice's own gate.
pub const POLYNOMIAL_DECISION: &str = "EQUATION-POLYNOMIAL-DECISION1";

/// A refusal naming the gate that owns the problem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// The owning gate.
    pub owner: String,
    /// What was refused.
    pub detail: String,
    /// More precise than a caller's own refusal for the same problem.
    pub specific: bool,
}

impl Refusal {
    /// A refusal.
    pub fn new(owner: &str, detail: impl Into<String>) -> Refusal {
        Refusal {
            owner: owner.to_string(),
            detail: detail.into(),
            specific: false,
        }
    }
}

/// Ascending coefficients: rationals, or number-only expression ids.
#[derive(Clone, Debug)]
pub enum CPoly {
    /// Rational coefficients.
    Q(Vec<Rational>),
    /// Expression coefficients.
    E(Vec<ExprId>),
}

impl CPoly {
    fn len(&self) -> usize {
        match self {
            CPoly::Q(c) => c.len(),
            CPoly::E(c) => c.len(),
        }
    }
}

/// num/den.
#[derive(Clone, Debug)]
pub struct RationalForm {
    /// Numerator.
    pub num: CPoly,
    /// Denominator.
    pub den: CPoly,
}

/// The result of recognition.
#[derive(Clone, Debug)]
pub enum Recognition {
    /// A rational function.
    Form(RationalForm),
    /// Not this slice's.
    Refused(Refusal),
    /// A negative power of an expression that is identically zero: defined nowhere.
    UndefinedEverywhere(String),
}

fn function_owner(f: Func) -> &'static str {
    match f {
        Func::Exp | Func::Log | Func::Lambertw | Func::Lambertwm1 => owners::GENERATORS,
        Func::Abs => owners::CONSTRAINTS,
        Func::Sin | Func::Cos | Func::Tan | Func::Asin | Func::Acos | Func::Atan => owners::PERIODIC,
    }
}

// ---- coefficient polynomial arithmetic ----

fn int(ctx: &mut Ctx, n: i64) -> Res<Rational> {
    rational(ctx, BigInt::from(n), BigInt::ONE)
}

fn constant(store: &ExpressionStore, id: ExprId) -> CPoly {
    match store.number_value(id) {
        Some(v) => trim(store, CPoly::Q(vec![v.clone()])),
        None => CPoly::E(vec![id]),
    }
}

fn q(store: &ExpressionStore, values: Vec<Rational>) -> CPoly {
    trim(store, CPoly::Q(values))
}

fn one(ctx: &mut Ctx) -> Res<CPoly> {
    Ok(CPoly::Q(vec![int(ctx, 1)?]))
}

fn variable(ctx: &mut Ctx) -> Res<CPoly> {
    Ok(CPoly::Q(vec![int(ctx, 0)?, int(ctx, 1)?]))
}

fn trim(store: &ExpressionStore, p: CPoly) -> CPoly {
    match p {
        CPoly::Q(mut c) => {
            while c.last().is_some_and(|v| v.num.is_zero()) {
                c.pop();
            }
            CPoly::Q(c)
        }
        CPoly::E(mut c) => {
            while c
                .last()
                .is_some_and(|v| store.number_value(*v).is_some_and(|x| x.num.is_zero()))
            {
                c.pop();
            }
            CPoly::E(c)
        }
    }
}

fn lift(store: &mut ExpressionStore, p: &CPoly) -> Res<Vec<ExprId>> {
    match p {
        CPoly::E(c) => Ok(c.clone()),
        CPoly::Q(c) => c.iter().map(|v| store.number(v.clone())).collect(),
    }
}

fn add(store: &mut ExpressionStore, a: &CPoly, b: &CPoly) -> Res<CPoly> {
    let n = a.len().max(b.len());
    store.ctx.allocate(n as u64)?;
    if let (CPoly::Q(x), CPoly::Q(y)) = (a, b) {
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            out.push(if i >= x.len() {
                y[i].clone()
            } else if i >= y.len() {
                x[i].clone()
            } else {
                r_add(&mut store.ctx, &x[i], &y[i])?
            });
        }
        return Ok(q(store, out));
    }
    let x = lift(store, a)?;
    let y = lift(store, b)?;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        out.push(if i >= x.len() {
            y[i]
        } else if i >= y.len() {
            x[i]
        } else {
            store.add(&[x[i], y[i]])?
        });
    }
    Ok(trim(store, CPoly::E(out)))
}

/// −a.
pub fn negate(store: &mut ExpressionStore, a: &CPoly) -> Res<CPoly> {
    match a {
        CPoly::Q(c) => {
            let mut out = Vec::with_capacity(c.len());
            for v in c {
                out.push(r_negate(&mut store.ctx, v)?);
            }
            Ok(q(store, out))
        }
        CPoly::E(c) => {
            let mut out = Vec::with_capacity(c.len());
            for v in c {
                out.push(store.neg(*v)?);
            }
            Ok(trim(store, CPoly::E(out)))
        }
    }
}

fn multiply(store: &mut ExpressionStore, a: &CPoly, b: &CPoly) -> Res<CPoly> {
    if a.len() == 0 || b.len() == 0 {
        return Ok(CPoly::Q(Vec::new()));
    }
    if let (CPoly::Q(x), CPoly::Q(y)) = (a, b) {
        let raw = QQ::multiply_arrays(&mut store.ctx, x, y)?;
        return Ok(q(store, raw));
    }
    let x = lift(store, a)?;
    let y = lift(store, b)?;
    store.ctx.allocate((x.len() + y.len()) as u64)?;
    let mut out: Vec<Vec<ExprId>> = vec![Vec::new(); x.len() + y.len() - 1];
    for i in 0..x.len() {
        for j in 0..y.len() {
            let m = store.mul(&[x[i], y[j]])?;
            out[i + j].push(m);
        }
    }
    let mut sums = Vec::with_capacity(out.len());
    for terms in out {
        sums.push(store.add(&terms)?);
    }
    Ok(trim(store, CPoly::E(sums)))
}

fn power(store: &mut ExpressionStore, a: &CPoly, k: u64) -> Res<CPoly> {
    let mut result = one(&mut store.ctx)?;
    let mut base = a.clone();
    let mut e = k;
    while e > 0 {
        store.ctx.tick(1)?;
        if e % 2 == 1 {
            result = multiply(store, &result, &base)?;
        }
        e /= 2;
        if e > 0 {
            base = multiply(store, &base, &base)?;
        }
    }
    Ok(result)
}

fn is_one(p: &CPoly) -> bool {
    matches!(p, CPoly::Q(c) if c.len() == 1 && c[0].num.is_one() && c[0].den.is_one())
}

/// a/b + c/d, cancelling the common factor exactly when everything is rational.
fn sum(store: &mut ExpressionStore, f: &RationalForm, g: &RationalForm) -> Res<RationalForm> {
    if is_one(&f.den) && is_one(&g.den) {
        return Ok(RationalForm {
            num: add(store, &f.num, &g.num)?,
            den: f.den.clone(),
        });
    }
    let a = multiply(store, &f.num, &g.den)?;
    let b = multiply(store, &g.num, &f.den)?;
    let num = add(store, &a, &b)?;
    let den = multiply(store, &f.den, &g.den)?;
    reduce(store, RationalForm { num, den })
}

fn product(store: &mut ExpressionStore, f: &RationalForm, g: &RationalForm) -> Res<RationalForm> {
    let num = multiply(store, &f.num, &g.num)?;
    let den = multiply(store, &f.den, &g.den)?;
    reduce(store, RationalForm { num, den })
}

/// Cancel gcd(num, den) over ℚ, normalizing den to be monic. Value-preserving where den ≠ 0.
fn reduce(store: &mut ExpressionStore, f: RationalForm) -> Res<RationalForm> {
    let (CPoly::Q(nc), CPoly::Q(dc)) = (&f.num, &f.den) else {
        return Ok(f);
    };
    if is_one(&f.den) {
        return Ok(f);
    }
    let ctx = &mut store.ctx;
    let n = poly::make::<QQ>(ctx, nc.clone())?;
    let d = poly::make::<QQ>(ctx, dc.clone())?;
    if n.is_empty() {
        let o = one(ctx)?;
        return Ok(RationalForm {
            num: q(store, Vec::new()),
            den: o,
        });
    }
    let g = gcd_q(ctx, &n, &d)?;
    let nn = exact_quotient::<QQ>(ctx, &n, &g)?;
    let dd = exact_quotient::<QQ>(ctx, &d, &g)?;
    let lc = poly::leading(&dd)?;
    let num = poly::divide_scalar::<QQ>(ctx, &nn, &lc)?;
    let den = poly::divide_scalar::<QQ>(ctx, &dd, &lc)?;
    Ok(RationalForm {
        num: q(store, num),
        den: q(store, den),
    })
}

/// A product as a balanced tree, so long products multiply large halves.
fn balanced(store: &mut ExpressionStore, xs: Vec<RationalForm>) -> Res<RationalForm> {
    let mut level = xs;
    while level.len() > 1 {
        let mut next = Vec::with_capacity(level.len().div_ceil(2));
        let mut i = 0;
        while i + 1 < level.len() {
            next.push(product(store, &level[i], &level[i + 1])?);
            i += 2;
        }
        if level.len() % 2 == 1 {
            next.push(level[level.len() - 1].clone());
        }
        level = next;
    }
    Ok(level.remove(0))
}

/// Recognize `id` as a rational function of `variable` (explicit-stack walk).
pub fn rational_form(store: &mut ExpressionStore, id: ExprId, variable: &str) -> Res<Recognition> {
    let mut forms: BTreeMap<ExprId, RationalForm> = BTreeMap::new();
    let mut free: BTreeMap<ExprId, bool> = BTreeMap::new();
    let refuse = |owner: &str, detail: String| Ok(Recognition::Refused(Refusal::new(owner, detail)));
    for n in store.postorder(&[id])? {
        store.ctx.tick(1)?;
        let node = store.node(n).clone();
        if let Node::Symbol(name) = &node {
            if name != variable {
                return refuse(owners::PARAMETERS, format!("symbol {name} is a parameter"));
            }
            free.insert(n, false);
            let num = variable_form(&mut store.ctx)?;
            let den = one(&mut store.ctx)?;
            forms.insert(n, RationalForm { num, den });
            continue;
        }
        let kids: Vec<ExprId> = match &node {
            Node::Add(args) | Node::Mul(args) => args.clone(),
            Node::Pow { base, exponent } => vec![*base, *exponent],
            Node::Apply { arg, .. } => vec![*arg],
            _ => Vec::new(),
        };
        if kids.iter().all(|k| free.get(k) != Some(&false)) {
            free.insert(n, true);
            let num = constant(store, n);
            let den = one(&mut store.ctx)?;
            forms.insert(n, RationalForm { num, den });
            continue;
        }
        free.insert(n, false);
        let form = match &node {
            Node::Add(args) => {
                let mut it = args.iter();
                let mut acc = forms[it.next().expect("an argument")].clone();
                for a in it {
                    let g = forms[a].clone();
                    acc = sum(store, &acc, &g)?;
                }
                acc
            }
            Node::Mul(args) => {
                let xs: Vec<RationalForm> = args.iter().map(|a| forms[a].clone()).collect();
                balanced(store, xs)?
            }
            Node::Pow { base, exponent } => {
                if free.get(exponent) == Some(&false) {
                    return refuse(owners::GENERATORS, "the variable appears in an exponent".into());
                }
                let Some(e) = store.number_value(*exponent).cloned().filter(|e| e.den.is_one()) else {
                    return refuse(
                        owners::CONSTRAINTS,
                        "a non-integer power of the variable (radical)".into(),
                    );
                };
                let k = safe_count(&mut store.ctx, &e.num.abs())?;
                let b = forms[base].clone();
                if !e.num.is_positive() && b.num.len() == 0 {
                    return Ok(Recognition::UndefinedEverywhere(
                        "a non-positive power of an expression that is identically zero".into(),
                    ));
                }
                let num = power(store, &b.num, k)?;
                let den = power(store, &b.den, k)?;
                if e.num.is_negative() {
                    reduce(store, RationalForm { num: den, den: num })?
                } else {
                    RationalForm { num, den }
                }
            }
            Node::Apply { func, .. } => {
                return refuse(function_owner(*func), format!("{} of the variable", func.name()));
            }
            _ => {
                demand(false, Code::InvalidInput, "leaf node cannot depend on the variable")?;
                unreachable!("demand(false) fails")
            }
        };
        forms.insert(n, form);
    }
    Ok(Recognition::Form(forms.remove(&id).expect("the root's form")))
}

fn variable_form(ctx: &mut Ctx) -> Res<CPoly> {
    variable(ctx)
}

/// The polynomial as a canonical expression Σ cᵢ·xⁱ.
pub fn polynomial_expression(store: &mut ExpressionStore, p: &CPoly, variable: &str) -> Res<ExprId> {
    let x = store.symbol(variable)?;
    // xⁱ only for i ≥ 1: x⁰ is deliberately not simplified and would add the condition x ≠ 0.
    let cs = lift(store, p)?;
    let mut terms = Vec::with_capacity(cs.len());
    for (i, c) in cs.into_iter().enumerate() {
        terms.push(if i == 0 {
            c
        } else {
            let k = store.integer(i as i64)?;
            let xi = store.pow(x, k)?;
            store.mul(&[c, xi])?
        });
    }
    store.add(&terms)
}

/// a·b.
pub fn multiply_forms(store: &mut ExpressionStore, a: &CPoly, b: &CPoly) -> Res<CPoly> {
    multiply(store, a, b)
}

/// A polynomial with exact coefficients: over ℚ, or with algebraic coefficients (trimmed, leading nonzero).
#[derive(Clone, Debug)]
pub enum LeafPoly {
    /// Over ℚ.
    Rational(Vec<Rational>),
    /// Algebraic coefficients.
    Algebraic(Vec<ExactValue>),
}

impl LeafPoly {
    /// Whether the polynomial is zero.
    pub fn is_zero(&self) -> bool {
        match self {
            LeafPoly::Rational(c) => c.is_empty(),
            LeafPoly::Algebraic(c) => c.is_empty(),
        }
    }
    /// The number of coefficients.
    pub fn coefficient_count(&self) -> usize {
        match self {
            LeafPoly::Rational(c) => c.len(),
            LeafPoly::Algebraic(c) => c.len(),
        }
    }
}

/// Exact coefficients, or why there are none.
#[derive(Clone, Debug)]
pub enum ExactPoly {
    /// The polynomial.
    Ok(LeafPoly),
    /// A coefficient is undefined.
    Undefined(String),
    /// A coefficient is not this slice's.
    Refused(Refusal),
}

/// Evaluate the coefficients exactly in the problem's domain.
pub fn exact_polynomial(store: &mut ExpressionStore, p: &CPoly, domain: EvaluationDomain) -> Res<ExactPoly> {
    let ids = match p {
        CPoly::Q(c) => {
            return Ok(ExactPoly::Ok(LeafPoly::Rational(poly::make::<QQ>(
                &mut store.ctx,
                c.clone(),
            )?)));
        }
        CPoly::E(ids) => ids,
    };
    let mut values: Vec<ExactValue> = Vec::with_capacity(ids.len());
    for id in ids {
        match evaluate_exact(store, *id, domain)? {
            Evaluation::Undefined(detail) => return Ok(ExactPoly::Undefined(detail)),
            Evaluation::NotExact(reason, detail) => {
                return Ok(ExactPoly::Refused(if reason == NotExactReason::Transcendental {
                    Refusal::new(owners::PARAMETERS, format!("transcendental coefficient ({detail})"))
                } else {
                    Refusal::new(
                        POLYNOMIAL_DECISION,
                        format!("coefficient not evaluated exactly yet: {detail}"),
                    )
                }));
            }
            Evaluation::Exact(v) => values.push(v),
        }
    }
    while values
        .last()
        .is_some_and(|v| matches!(v, ExactValue::Rational(r) if r.num.is_zero()))
    {
        values.pop();
    }
    if values.iter().all(|v| matches!(v, ExactValue::Rational(_))) {
        let rs = values
            .into_iter()
            .map(|v| match v {
                ExactValue::Rational(r) => r,
                ExactValue::Algebraic(_) => unreachable!("all rational"),
            })
            .collect();
        return Ok(ExactPoly::Ok(LeafPoly::Rational(poly::make::<QQ>(&mut store.ctx, rs)?)));
    }
    Ok(ExactPoly::Ok(LeafPoly::Algebraic(values)))
}
