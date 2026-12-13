// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Complete complex zero sets of target-dependent expressions built from rational operations, exp and log (after
//! `complex-kernel-normal-form`), as exact closed forms (port of `periodic/complex-zeros.ts`): points, affine families
//! a + ω·k (k ∈ ℤ) and families in several integer parameters with constraints.
//!
//! Goals "h(z) = level" are processed with an explicit stack:
//! - h rational in z: exact roots (slice 1); with transcendental coefficients degree ≤ 2 (principal square root),
//!   higher degree to the parameters gate;
//! - a product at level 0: the factors' zeros;
//! - exponential kernels with exponents polynomial in z: one generator t = exp(G + γ) (rational ratios of the
//!   exponents, decided exactly); each root c ≠ 0 gives G + γ = Log c + 2πik — an affine family when G is affine,
//!   otherwise a goal with the parameter k;
//! - one exponential kernel of another argument u: exp(u) = c gives the goal u = Log c + 2πik;
//! - one logarithmic kernel: log u = c (Im c ∈ (−π, π], the principal strip) gives u = e^c;
//! - several logarithmic kernels with rational coefficients (slice 5): the exponentiated rational equation, each root
//!   kept exactly when its Arg sum puts the logarithms back on the principal branch (`several_logs`);
//! - goals with parameters: degree ≤ 2 in z, or one exponential kernel at degree 1 (constraint: the level is nonzero,
//!   an exact integer exclusion).
//!
//! Every step is an equivalence over ℂ, so the list is complete.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{igcd, imul, iquot};
use crate::core::algebra::rational::{Rational, rational};
use crate::core::algebraic::root_of::RootOf;
use crate::core::decision::rational_form::{
    CPoly, ExactPoly, Recognition, Refusal, exact_polynomial, owners, rational_form,
};
use crate::core::decision::univariate::zeros_of as polynomial_zeros;
use crate::core::execution::Res;
use crate::core::insertion::InsertionMap;
use crate::core::representation::angles::expand_constant;
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::evaluate::{
    Evaluation, EvaluationDomain, ExactValue, evaluate_exact, imaginary_part, real_part,
};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::real_order::{START_BITS, real_sign};
use crate::core::representation::relation::{Condition, ConditionKind};

use super::inversion::COMPOSITION;
use super::rectangular::{
    Rect, ZeroTest, complex_form, complex_is_zero, lattice_index, log_parts, quotient, rect, value_expression,
};
use crate::core::generators::inversion::{Fresh, Thrown, Z, linear_form, refuse};
use crate::core::generators::lattice::{
    CERTIFIED_NUMERICS, polynomial_coefficients, replace_subexpressions, scan_kernels,
};
use crate::core::generators::normal_form::depends_on;

/// An affine family anchor + period·k.
#[derive(Clone, Copy, Debug)]
pub struct AffineFamily {
    /// The anchor.
    pub anchor: ExprId,
    /// The period.
    pub period: ExprId,
    /// A real angle φ with Re(anchor/period) = φ/2π (exact boundary decisions without dividing by π).
    pub phase: ExprId,
}

/// A family in several integer parameters.
#[derive(Clone, Debug)]
pub struct GeneralFamily {
    /// The value.
    pub value: ExprId,
    /// The parameters.
    pub params: Vec<String>,
    /// Their constraints.
    pub constraints: Vec<Condition>,
}

/// The complex zeros of an expression.
#[derive(Clone, Debug)]
pub enum ComplexZeros {
    /// Points and families.
    Zeros {
        /// Points.
        points: Vec<ExprId>,
        /// Affine families.
        affine: Vec<AffineFamily>,
        /// General families.
        general: Vec<GeneralFamily>,
    },
    /// Zero wherever defined.
    All,
    /// Not decided here.
    Refused(Refusal),
}

#[derive(Clone, Debug)]
struct Goal {
    h: ExprId,
    level: ExprId,
    top: bool,
    params: Vec<String>,
    constraints: Vec<Condition>,
}

enum CRooted {
    Values(Vec<ExprId>, Vec<Condition>),
    All,
}

/// An exact value as an expression: rectangular with radical parts when both have proven forms.
pub fn exact_expression(store: &mut ExpressionStore, v: &ExactValue) -> Res<ExprId> {
    let root = match v {
        ExactValue::Rational(_) => return value_expression(store, v),
        ExactValue::Algebraic(RootOf::Real(_)) => return value_expression(store, v),
        ExactValue::Algebraic(root) => root,
    };
    let rp = real_part(&mut store.ctx, v)?;
    let re = value_expression(store, &rp)?;
    let ip = imaginary_part(&mut store.ctx, v)?;
    let im = value_expression(store, &ip)?;
    let plain = |store: &ExpressionStore, id: ExprId| !matches!(store.node(id), Node::Algebraic { .. });
    if plain(store, re) && plain(store, im) {
        complex_form(store, Rect { re, im })
    } else {
        store.algebraic(root)
    }
}

/// √D on the principal branch, with real D handled by its sign.
fn principal_sqrt(store: &mut ExpressionStore, d: ExprId) -> Res<ExprId> {
    if store.free_symbols(&[d])?.is_empty()
        && let Some(r) = rect(store, d)?
        && store.number_value(r.im).is_some_and(|v| v.num.is_zero())
    {
        let s = real_sign(store, r.re)?;
        if s >= 0 {
            return store.sqrt(r.re);
        }
        let i = store.constant("i")?;
        let n = store.neg(r.re)?;
        let sq = store.sqrt(n)?;
        return store.mul(&[i, sq]);
    }
    store.sqrt(d)
}

fn provably_zero(store: &mut ExpressionStore, id: ExprId) -> Res<bool> {
    Ok(complex_is_zero(store, id)? == ZeroTest::Zero)
}

fn list(store: &mut ExpressionStore, p: &CPoly) -> Res<Vec<ExprId>> {
    match p {
        CPoly::Q(c) => {
            let mut out = Vec::with_capacity(c.len());
            for v in c {
                out.push(store.number(v.clone())?);
            }
            Ok(out)
        }
        CPoly::E(c) => Ok(c.clone()),
    }
}

/// Zeros of h − level, rational in v, over ℂ (a level with integer parameters: h = N/D gives N − level·D).
fn complex_roots(store: &mut ExpressionStore, h: ExprId, level: ExprId, v: &str, params: &[String]) -> Z<CRooted> {
    let symbolic = !store.free_symbols(&[level])?.is_empty();
    let e = if symbolic { h } else { store.sub(h, level)? };
    let f = match rational_form(store, e, v)? {
        Recognition::Form(f) => f,
        Recognition::UndefinedEverywhere(_) => return Ok(CRooted::Values(Vec::new(), Vec::new())),
        Recognition::Refused(r) => return refuse(&r.owner, r.detail),
    };
    if !symbolic {
        match exact_polynomial(store, &f.num, EvaluationDomain::Complex)? {
            ExactPoly::Undefined(_) => return Ok(CRooted::Values(Vec::new(), Vec::new())),
            ExactPoly::Ok(p) => {
                if p.is_zero() {
                    return Ok(CRooted::All);
                }
                let mut values = Vec::new();
                for z in polynomial_zeros(store, &p, EvaluationDomain::Complex)? {
                    values.push(exact_expression(store, &z)?);
                }
                return Ok(CRooted::Values(values, Vec::new()));
            }
            ExactPoly::Refused(_) => {}
        }
    }
    let mut c = list(store, &f.num)?;
    if symbolic {
        let den = list(store, &f.den)?;
        while c.len() < den.len() {
            c.push(store.integer(0)?);
        }
        for (i, &d) in den.iter().enumerate() {
            if store.number_value(d).is_none_or(|q| !q.num.is_zero()) {
                let m = store.mul(&[level, d])?;
                let s = store.sub(c[i], m)?;
                c[i] = expand_constant(store, s)?;
            }
        }
    }
    while let Some(&last) = c.last() {
        if provably_zero(store, last)? {
            c.pop();
        } else {
            break;
        }
    }
    if c.is_empty() {
        return Ok(CRooted::All);
    }
    let d = c.len() - 1;
    // A leading coefficient in the parameters may vanish at one integer: there the equation drops a degree.
    let lead = if symbolic {
        match nonzero_constraints(store, c[d], params)? {
            None => return refuse(COMPOSITION, "a family with a degenerate member"),
            Some(lead) => lead,
        }
    } else {
        Vec::new()
    };
    if let Some(k0) = lead.first() {
        // Only degree 1 survives: at the excluded integer the equation reads c₀ = 0, which must fail there.
        let name = match store.node(k0.expr) {
            Node::Symbol(n) => n.clone(),
            _ => String::new(),
        };
        if d != 1 {
            return refuse(COMPOSITION, "a family with a degenerate member");
        }
        let other = k0.other.expect("a not-equal condition");
        let s = store.substitute(c[0], &BTreeMap::from([(name, other)]))?;
        if complex_is_zero(store, s)? != ZeroTest::Nonzero {
            return refuse(COMPOSITION, "a family with a degenerate member");
        }
    }
    if d == 0 {
        return Ok(CRooted::Values(Vec::new(), Vec::new()));
    }
    if d == 1 {
        let q = store.div(c[0], c[1])?;
        let n = store.neg(q)?;
        return Ok(CRooted::Values(vec![expand_constant(store, n)?], lead));
    }
    if d == 2 && provably_zero(store, c[1])? {
        // a·v² + c = 0: v = ±√(−c/a).
        let q = store.div(c[0], c[2])?;
        let n = store.neg(q)?;
        let e = expand_constant(store, n)?;
        let r = principal_sqrt(store, e)?;
        if provably_zero(store, c[0])? {
            return Ok(CRooted::Values(vec![store.integer(0)?], Vec::new()));
        }
        let nr = store.neg(r)?;
        return Ok(CRooted::Values(vec![r, expand_constant(store, nr)?], Vec::new()));
    }
    if d == 2 {
        let two = store.integer(2)?;
        let sq = store.pow(c[1], two)?;
        let four = store.integer(4)?;
        let m = store.mul(&[four, c[2], c[0]])?;
        let s = store.sub(sq, m)?;
        let disc = expand_constant(store, s)?;
        let two = store.integer(2)?;
        let two_a = store.mul(&[two, c[2]])?;
        if provably_zero(store, disc)? {
            let q = store.div(c[1], two_a)?;
            let n = store.neg(q)?;
            return Ok(CRooted::Values(vec![expand_constant(store, n)?], Vec::new()));
        }
        let s = principal_sqrt(store, disc)?;
        let a = store.sub(s, c[1])?;
        let first = store.div(a, two_a)?;
        let b = store.add(&[s, c[1]])?;
        let nb = store.neg(b)?;
        let second = store.div(nb, two_a)?;
        let first = expand_constant(store, first)?;
        let second = expand_constant(store, second)?;
        return Ok(CRooted::Values(vec![first, second], Vec::new()));
    }
    refuse(
        owners::PARAMETERS,
        format!("degree-{d} equation with transcendental coefficients"),
    )
}

/// Exact rational value of a number-only expression, if it is one.
pub fn rational_value(store: &mut ExpressionStore, id: ExprId) -> Res<Option<Rational>> {
    if let Some(v) = store.number_value(id) {
        return Ok(Some(v.clone()));
    }
    Ok(match evaluate_exact(store, id, EvaluationDomain::Complex)? {
        Evaluation::Exact(ExactValue::Rational(q)) => Some(q),
        _ => None,
    })
}

struct Lattice {
    g: ExprId,
    gamma: ExprId,
    parts: InsertionMap<ExprId, (BigInt, ExprId)>,
}

fn kernel_arg(store: &ExpressionStore, k: ExprId) -> ExprId {
    match store.node(k) {
        Node::Apply { arg, .. } => *arg,
        _ => k,
    }
}

/// One generator for exponential kernels whose exponents are polynomial in v with rational ratios; None for other
/// exponents.
fn complex_lattice(store: &mut ExpressionStore, kernels: &[ExprId], v: &str) -> Z<Option<Lattice>> {
    let args: Vec<ExprId> = kernels.iter().map(|&k| kernel_arg(store, k)).collect();
    let mut polys = Vec::with_capacity(args.len());
    for &u in &args {
        polys.push(polynomial_coefficients(store, u, v)?);
    }
    if polys.iter().any(|p| p.is_none()) {
        return Ok(None);
    }
    let ps: Vec<Vec<ExprId>> = polys.into_iter().flatten().collect();
    let reference = ps[0].clone();
    let mut pivot = None;
    for (k, &c) in reference.iter().enumerate() {
        if k > 0 && !provably_zero(store, c)? {
            pivot = Some(k);
            break;
        }
    }
    let mut rhos = Vec::with_capacity(ps.len());
    for p in &ps {
        let rho = match pivot {
            Some(pv) if p.len() == reference.len() => {
                let q = quotient(store, p[pv], reference[pv])?;
                rational_value(store, q)?
            }
            _ => None,
        };
        let Some(rho) = rho else {
            return refuse(CERTIFIED_NUMERICS, "independent exponential generators");
        };
        for k in 1..p.len() {
            let r = store.number(rho.clone())?;
            let m = store.mul(&[r, reference[k]])?;
            let d = store.sub(p[k], m)?;
            if !provably_zero(store, d)? {
                return refuse(CERTIFIED_NUMERICS, "independent exponential generators");
            }
        }
        rhos.push(rho);
    }
    let ctx = &mut store.ctx;
    let mut l = BigInt::ONE;
    for r in &rhos {
        let p = imul(ctx, &l, &r.den)?;
        let g = igcd(ctx, &l, &r.den)?;
        l = iquot(ctx, &p, &g)?;
    }
    let mut scaled = Vec::with_capacity(rhos.len());
    for r in &rhos {
        let p = imul(ctx, &r.num, &l)?;
        scaled.push(iquot(ctx, &p, &r.den)?);
    }
    let mut g = scaled[0].clone();
    for s in &scaled[1..] {
        g = igcd(ctx, &g, s)?;
    }
    let mut powers = Vec::with_capacity(scaled.len());
    for a in &scaled {
        powers.push(iquot(ctx, a, &g)?);
    }
    let mut betas = Vec::with_capacity(ps.len());
    for p in &ps {
        betas.push(match p.first() {
            Some(&c) => c,
            None => store.integer(0)?,
        });
    }
    let gl = rational(&mut store.ctx, g, l)?;
    let gl = store.number(gl)?;
    let d = store.sub(args[0], betas[0])?;
    let m = store.mul(&[gl, d])?;
    let mut big_g = expand_constant(store, m)?;
    let mut gamma = store.integer(0)?;
    for k in 0..betas.len() {
        let pk = store.integer(powers[k].clone())?;
        let candidate = store.div(betas[k], pk)?;
        let mut all = true;
        for (i, &b) in betas.iter().enumerate() {
            let pi = store.integer(powers[i].clone())?;
            let m = store.mul(&[pi, candidate])?;
            let s = store.sub(b, m)?;
            let e = store.exp(s)?;
            if !matches!(
                evaluate_exact(store, e, EvaluationDomain::Complex)?,
                Evaluation::Exact(_)
            ) {
                all = false;
                break;
            }
        }
        if all {
            gamma = expand_constant(store, candidate)?;
            break;
        }
    }
    // Orientation: the frequency of an affine G points into the upper half-plane (or along the positive reals).
    if let Some(g1) = polynomial_coefficients(store, big_g, v)?
        && g1.len() == 2
        && let Some(r) = rect(store, g1[1])?
    {
        let si = real_sign(store, r.im)?;
        let sr = real_sign(store, r.re)?;
        if si < 0 || (si == 0 && sr < 0) {
            big_g = store.neg(big_g)?;
            gamma = store.neg(gamma)?;
            powers = powers.into_iter().map(|p| -p).collect();
        }
    }
    let mut parts = InsertionMap::new();
    for (i, &k) in kernels.iter().enumerate() {
        let pi = store.integer(powers[i].clone())?;
        let m = store.mul(&[pi, gamma])?;
        let s = store.sub(betas[i], m)?;
        let e = expand_constant(store, s)?;
        let coefficient = store.exp(e)?;
        parts.insert(k, (powers[i].clone(), coefficient));
    }
    Ok(Some(Lattice { g: big_g, gamma, parts }))
}

/// The integer exclusions of a level that must be nonzero (one parameter, degree ≤ 1); None when never nonzero;
/// refuses otherwise.
fn nonzero_constraints(store: &mut ExpressionStore, level: ExprId, params: &[String]) -> Z<Option<Vec<Condition>>> {
    let mut used = Vec::new();
    for p in params {
        if depends_on(store, level, p)? {
            used.push(p.clone());
        }
    }
    if used.is_empty() {
        return Ok(if provably_zero(store, level)? {
            None
        } else {
            Some(Vec::new())
        });
    }
    if used.len() > 1 {
        return refuse(COMPOSITION, "a nested family in several parameters");
    }
    let k = &used[0];
    let coefficients = match polynomial_coefficients(store, level, k)? {
        Some(c) if c.len() <= 2 => c,
        _ => {
            return refuse(
                COMPOSITION,
                "a nested family whose level is not affine in its parameter",
            );
        }
    };
    if coefficients.len() == 1 {
        return Ok(if provably_zero(store, coefficients[0])? {
            None
        } else {
            Some(Vec::new())
        });
    }
    if coefficients.len() != 2 {
        return refuse(
            COMPOSITION,
            "a nested family whose level is not affine in its parameter",
        );
    }
    let q = store.div(coefficients[0], coefficients[1])?;
    let n = store.neg(q)?;
    let zero = store.integer(0)?;
    let one = store.integer(1)?;
    Ok(Some(match lattice_index(store, n, zero, one)? {
        None => Vec::new(),
        Some(k0) => {
            let ks = store.symbol(k)?;
            let ki = store.integer(k0)?;
            vec![Condition::binary(ConditionKind::NotEqual, ks, ki)]
        }
    }))
}

/// The complex zeros of f in x.
pub fn complex_zeros(store: &mut ExpressionStore, f: ExprId, x: &str, fresh: &mut Fresh) -> Res<ComplexZeros> {
    match complex_zeros_inner(store, f, x, fresh) {
        Ok(z) => Ok(z),
        Err(Thrown::Refused(r)) => Ok(ComplexZeros::Refused(r)),
        Err(Thrown::Err(e)) => Err(e),
    }
}

fn complex_zeros_inner(store: &mut ExpressionStore, f: ExprId, x: &str, fresh: &mut Fresh) -> Z<ComplexZeros> {
    let mut points: InsertionMap<ExprId, ()> = InsertionMap::new();
    let mut affine = Vec::new();
    let mut general = Vec::new();
    let level0 = store.integer(0)?;
    let mut stack = vec![Goal {
        h: f,
        level: level0,
        top: true,
        params: Vec::new(),
        constraints: Vec::new(),
    }];
    let two = store.integer(2)?;
    let pi = store.constant("pi")?;
    let i = store.constant("i")?;
    let two_pi_i = store.mul(&[two, pi, i])?;
    while let Some(g) = stack.pop() {
        store.ctx.tick(1)?;
        let push = |stack: &mut Vec<Goal>, h, level, params: Vec<String>, constraints: Vec<Condition>| {
            stack.push(Goal {
                h,
                level,
                top: false,
                params,
                constraints,
            });
        };
        let mut parametric = false;
        for p in &g.params {
            if depends_on(store, g.level, p)? {
                parametric = true;
                break;
            }
        }
        if !parametric
            && store.number_value(g.level).is_some_and(|v| v.num.is_zero())
            && let Node::Mul(args) = store.node(g.h).clone()
        {
            let mut dependent = Vec::new();
            for &a in &args {
                if depends_on(store, a, x)? {
                    dependent.push(a);
                }
            }
            if dependent.len() > 1 {
                for a in args {
                    if depends_on(store, a, x)? {
                        push(&mut stack, a, g.level, g.params.clone(), g.constraints.clone());
                    }
                }
                continue;
            }
        }
        let scan = scan_kernels(store, g.h, x)?;
        if scan.kernels.is_empty() {
            match complex_roots(store, g.h, g.level, x, &g.params)? {
                CRooted::All => {
                    if g.top {
                        return Ok(ComplexZeros::All);
                    }
                    return refuse(owners::GENERATORS, "an inner identity");
                }
                CRooted::Values(values, constraints) => {
                    if parametric {
                        for v in values {
                            let mut cs = g.constraints.clone();
                            cs.extend(constraints.iter().copied());
                            general.push(GeneralFamily {
                                value: v,
                                params: g.params.clone(),
                                constraints: cs,
                            });
                        }
                    } else {
                        for v in values {
                            points.insert(v, ());
                        }
                    }
                }
            }
            continue;
        }
        let fns: Vec<Option<Func>> = scan
            .kernels
            .iter()
            .map(|&k| match store.node(k) {
                Node::Apply { func, .. } => Some(*func),
                _ => None,
            })
            .collect();
        if let Some(other) = fns.iter().find(|f| !matches!(f, Some(Func::Exp | Func::Log))) {
            let Some(other) = other else {
                return refuse(CERTIFIED_NUMERICS, "a power with the variable in its base and exponent");
            };
            let owner = if matches!(other, Func::Lambertw | Func::Lambertwm1) {
                CERTIFIED_NUMERICS
            } else {
                COMPOSITION
            };
            return refuse(owner, format!("{} of the variable over ℂ", other.name()));
        }
        if scan.variable_outside {
            return refuse(
                CERTIFIED_NUMERICS,
                "the variable outside exponential or logarithmic kernels over ℂ (Lambert class)",
            );
        }
        let tau = fresh.name("τ");
        let t = store.symbol(&tau)?;
        if fns.iter().all(|f| *f == Some(Func::Log)) {
            if parametric {
                return refuse(COMPOSITION, "a logarithm behind a family");
            }
            if scan.kernels.len() > 1 {
                let e = store.sub(g.h, g.level)?;
                for p in several_logs(store, e, &scan.kernels, x, fresh)? {
                    points.insert(p, ());
                }
                continue;
            }
            let kernel = scan.kernels[0];
            let u = kernel_arg(store, kernel);
            let r = replace_subexpressions(store, g.h, &BTreeMap::from([(kernel, t)]))?;
            let values = match complex_roots(store, r, g.level, &tau, &[])? {
                CRooted::All => {
                    if g.top {
                        return Ok(ComplexZeros::All);
                    }
                    return refuse(owners::GENERATORS, "an identity in the logarithm");
                }
                CRooted::Values(values, _) => values,
            };
            for c in values {
                // log u = c needs c in the principal strip −π < Im c ≤ π.
                let Some(parts) = rect(store, c)? else {
                    return refuse(COMPOSITION, "a logarithm level without rectangular parts");
                };
                let pi = store.constant("pi")?;
                let d = store.sub(parts.im, pi)?;
                let d = expand_constant(store, d)?;
                if real_sign(store, d)? > 0 {
                    continue;
                }
                let s = store.add(&[parts.im, pi])?;
                let s = expand_constant(store, s)?;
                if real_sign(store, s)? <= 0 {
                    continue;
                }
                let level = store.exp(c)?;
                push(&mut stack, u, level, g.params.clone(), g.constraints.clone());
            }
            continue;
        }
        if fns.contains(&Some(Func::Log)) {
            return refuse(
                CERTIFIED_NUMERICS,
                "exponential and logarithmic kernels together over ℂ",
            );
        }
        // Exponential kernels.
        let lattice = if parametric {
            None
        } else {
            complex_lattice(store, &scan.kernels, x)?
        };
        let Some(lattice) = lattice else {
            if scan.kernels.len() > 1 {
                return if parametric {
                    refuse(COMPOSITION, "several exponentials behind a family")
                } else {
                    refuse(CERTIFIED_NUMERICS, "exponentials of non-polynomial arguments")
                };
            }
            let kernel = scan.kernels[0];
            let u = kernel_arg(store, kernel);
            let r = replace_subexpressions(store, g.h, &BTreeMap::from([(kernel, t)]))?;
            let (values, constraints) = match complex_roots(store, r, g.level, &tau, &g.params)? {
                CRooted::All => {
                    if g.top {
                        return Ok(ComplexZeros::All);
                    }
                    return refuse(owners::GENERATORS, "an identity in the exponential");
                }
                CRooted::Values(values, constraints) => (values, constraints),
            };
            if parametric && values.len() > 1 {
                return refuse(COMPOSITION, "a nested family of degree above 1");
            }
            for c in values {
                let Some(exclusions) = nonzero_constraints(store, c, &g.params)? else {
                    continue;
                };
                let k = fresh.name("κ");
                let base = if parametric { store.log(c)? } else { log_of(store, c)? };
                let ks = store.symbol(&k)?;
                let m = store.mul(&[two_pi_i, ks])?;
                let level = store.add(&[base, m])?;
                let mut params = g.params.clone();
                params.push(k);
                let mut cs = g.constraints.clone();
                cs.extend(constraints.iter().copied());
                cs.extend(exclusions);
                push(&mut stack, u, level, params, cs);
            }
            continue;
        };
        let mut map = BTreeMap::new();
        for (k, (power, coefficient)) in lattice.parts.iter() {
            let n = store.integer(power.clone())?;
            let p = store.pow(t, n)?;
            map.insert(*k, store.mul(&[*coefficient, p])?);
        }
        let substituted = replace_subexpressions(store, g.h, &map)?;
        let values = match complex_roots(store, substituted, g.level, &tau, &[])? {
            CRooted::All => {
                if g.top {
                    return Ok(ComplexZeros::All);
                }
                return refuse(owners::GENERATORS, "an identity in the generator");
            }
            CRooted::Values(values, _) => values,
        };
        let big_g = polynomial_coefficients(store, lattice.g, x)?.unwrap_or_default();
        let gamma_parts = rect(store, lattice.gamma)?;
        for c in values {
            let zero = complex_is_zero(store, c)?;
            if zero == ZeroTest::Zero || zero == ZeroTest::Undefined {
                continue; // t = exp(…) ≠ 0
            }
            let l = match rect(store, c)? {
                Some(cp) => log_parts(store, cp)?,
                None => None,
            };
            let (Some(l), Some(gp)) = (l, gamma_parts) else {
                return refuse(COMPOSITION, "a generator root without rectangular parts");
            };
            let log = complex_form(store, l)?;
            if big_g.len() == 2 {
                // G₁·z + G₀ + γ = Log c + 2πik.
                let a = store.sub(log, lattice.gamma)?;
                let a = store.sub(a, big_g[0])?;
                let anchor = quotient(store, a, big_g[1])?;
                let period = quotient(store, two_pi_i, big_g[1])?;
                let Some(sp) = rect(store, big_g[0])? else {
                    return refuse(COMPOSITION, "a shift without rectangular parts");
                };
                let ph = store.sub(l.im, gp.im)?;
                let ph = store.sub(ph, sp.im)?;
                let phase = expand_constant(store, ph)?;
                affine.push(AffineFamily { anchor, period, phase });
                continue;
            }
            let k = fresh.name("κ");
            let a = store.sub(log, lattice.gamma)?;
            let ks = store.symbol(&k)?;
            let m = store.mul(&[two_pi_i, ks])?;
            let level = store.add(&[a, m])?;
            push(&mut stack, lattice.g, level, vec![k], Vec::new());
        }
    }
    Ok(ComplexZeros::Zeros {
        points: points.keys().copied().collect(),
        affine,
        general,
    })
}

/// Zeros of Σ cⱼ·Log uⱼ(z) + R with rational cⱼ (slice 5). With L the lcm of the denominators, every zero satisfies
/// ∏ uⱼ^{L·cⱼ} = e^{−L·R} (exp(n·Log u) = uⁿ for integer n), a rational equation with exact roots. At such a root the
/// sum is 2πi·m/L for an integer m, so it vanishes exactly when the Arg sum gives m = 0; m is an integer, so
/// enclosures fix it without any transcendental zero test.
fn several_logs(
    store: &mut ExpressionStore,
    h: ExprId,
    kernels: &[ExprId],
    x: &str,
    fresh: &mut Fresh,
) -> Z<Vec<ExprId>> {
    let mut symbols = Vec::with_capacity(kernels.len());
    for _ in kernels {
        let name = fresh.name("λ");
        symbols.push(store.symbol(&name)?);
    }
    let map: BTreeMap<ExprId, ExprId> = kernels.iter().copied().zip(symbols.iter().copied()).collect();
    let r = replace_subexpressions(store, h, &map)?;
    let Some(lin) = linear_form(store, r, &symbols)? else {
        return refuse(COMPOSITION, "logarithms combined non-linearly over ℂ");
    };
    if depends_on(store, lin.constant, x)? {
        return refuse(CERTIFIED_NUMERICS, "the variable outside the logarithms over ℂ");
    }
    let mut cs = Vec::with_capacity(symbols.len());
    for sy in &symbols {
        let c = match lin.coefficients.get(sy) {
            Some(&c) => c,
            None => store.integer(0)?,
        };
        cs.push(rational_value(store, c)?);
    }
    if cs.iter().any(|c| c.is_none()) {
        return refuse(owners::PARAMETERS, "a non-rational multiple of a logarithm over ℂ");
    }
    let cs: Vec<Rational> = cs.into_iter().flatten().collect();
    let ctx = &mut store.ctx;
    let mut l = BigInt::ONE;
    for c in &cs {
        let p = imul(ctx, &l, &c.den)?;
        let g = igcd(ctx, &l, &c.den)?;
        l = iquot(ctx, &p, &g)?;
    }
    let mut n = Vec::with_capacity(cs.len());
    for c in &cs {
        let p = imul(ctx, &c.num, &l)?;
        n.push(iquot(ctx, &p, &c.den)?);
    }
    let args: Vec<ExprId> = kernels.iter().map(|&k| kernel_arg(store, k)).collect();
    let mut factors = Vec::with_capacity(args.len());
    for (j, &u) in args.iter().enumerate() {
        let e = store.integer(n[j].clone())?;
        factors.push(store.pow(u, e)?);
    }
    let product = store.mul(&factors)?;
    let li = store.integer(l.clone())?;
    let m = store.mul(&[li, lin.constant])?;
    let nm = store.neg(m)?;
    let level = store.exp(nm)?;
    let values = match complex_roots(store, product, level, x, &[])? {
        CRooted::All => return refuse(owners::GENERATORS, "an identity among logarithms over ℂ"),
        CRooted::Values(values, _) => values,
    };
    let Some(big_r) = rect(store, lin.constant)? else {
        return refuse(COMPOSITION, "a constant without rectangular parts");
    };
    let two = store.integer(2)?;
    let pi = store.constant("pi")?;
    let two_pi = store.mul(&[two, pi])?;
    let mut out = Vec::new();
    'roots: for z in values {
        let mut at = Vec::with_capacity(args.len());
        for &u in &args {
            at.push(store.substitute(u, &BTreeMap::from([(x.to_string(), z)]))?);
        }
        for &u in &at {
            if complex_is_zero(store, u)? != ZeroTest::Nonzero {
                continue 'roots;
            }
        }
        let mut parts = Vec::with_capacity(at.len());
        for &u in &at {
            parts.push(match rect(store, u)? {
                Some(p) => log_parts(store, p)?,
                None => None,
            });
        }
        if parts.iter().any(|p| p.is_none()) {
            return refuse(COMPOSITION, "a logarithm argument without rectangular parts");
        }
        let mut terms = Vec::with_capacity(parts.len() + 1);
        for (j, p) in parts.iter().enumerate() {
            let nj = store.integer(n[j].clone())?;
            terms.push(store.mul(&[nj, p.expect("checked").im])?);
        }
        let li = store.integer(l.clone())?;
        terms.push(store.mul(&[li, big_r.im])?);
        let turns = store.add(&terms)?;
        let q = store.div(turns, two_pi)?;
        if nearest_integer(store, q)?.is_zero() {
            out.push(z);
        }
    }
    Ok(out)
}

/// The integer a real closed form is known to equal, from enclosures.
fn nearest_integer(store: &mut ExpressionStore, id: ExprId) -> Z<BigInt> {
    let round = |q: &Rational| {
        let t = &(&q.num * &BigInt::from(2)) + &q.den;
        let d = &BigInt::from(2) * &q.den;
        if !t.is_negative() {
            &t / &d
        } else {
            -((&(-&t) + &d - BigInt::ONE) / &d)
        }
    };
    let mut bits = START_BITS;
    loop {
        store.ctx.tick(1)?;
        match enclose(store, id, bits)? {
            Enclosed::Bounds(e) => {
                let (a, b) = (round(&e.lo), round(&e.hi));
                if a == b {
                    return Ok(a);
                }
            }
            Enclosed::Unknown => {}
            _ => return refuse(COMPOSITION, "an Arg sum that cannot be enclosed"),
        }
        bits = bits.saturating_mul(2);
    }
}

/// The canonical principal logarithm of a nonzero constant.
fn log_of(store: &mut ExpressionStore, c: ExprId) -> Z<ExprId> {
    let l = match rect(store, c)? {
        Some(p) => log_parts(store, p)?,
        None => None,
    };
    match l {
        Some(l) => Ok(complex_form(store, l)?),
        None => refuse(COMPOSITION, "a logarithm without rectangular parts"),
    }
}
