// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Floating-point evaluation for the systems solver's guesses (port of `core/numeric/floats.ts`, W0C-1 PORT4).
//! Nothing computed here is trusted: a Newton guess only says where to try the exact Krawczyk test. NaN marks a
//! value outside the domain or a construct without a double counterpart. The elementary functions are
//! [`crate::core::float`]'s correctly rounded ones (the parity harness replays V8's own values).

use std::collections::BTreeMap;

use crate::core::execution::Res;
use crate::core::float;
use crate::core::numeric::interval::{approximate_inverse, to_double};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};

/// The value of `id` in doubles, with the variables' values from `env` (`evaluateDouble`).
pub fn evaluate_double(store: &mut ExpressionStore, id: ExprId, env: &BTreeMap<String, f64>) -> Res<f64> {
    let mut out: BTreeMap<ExprId, f64> = BTreeMap::new();
    for n in store.postorder(&[id])? {
        let get = |c: &ExprId| out[c];
        let v = match store.node(n) {
            Node::Number(q) => to_double(q),
            Node::Symbol(name) => env.get(name).copied().unwrap_or(f64::NAN),
            Node::Constant(c) => {
                if c.name() == "pi" {
                    std::f64::consts::PI
                } else {
                    f64::NAN
                }
            }
            Node::Add(args) => args.iter().fold(0.0, |s, a| s + get(a)),
            Node::Mul(args) => args.iter().fold(1.0, |s, a| s * get(a)),
            Node::Pow { base, exponent } => {
                let b = get(base);
                match store.number_value(*exponent) {
                    Some(e) if !e.den.is_one() && !e.den.is_even() && b < 0.0 => -float::pow(-b, to_double(e)),
                    _ => float::pow(b, get(exponent)),
                }
            }
            Node::Apply { func, arg } => {
                let a = get(arg);
                match func {
                    Func::Exp => float::exp(a),
                    Func::Log => {
                        if a > 0.0 {
                            float::log(a)
                        } else {
                            f64::NAN
                        }
                    }
                    Func::Sin => float::sin(a),
                    Func::Cos => float::cos(a),
                    Func::Tan => float::tan(a),
                    Func::Asin => float::asin(a),
                    Func::Acos => float::acos(a),
                    Func::Atan => float::atan(a),
                    Func::Abs => a.abs(),
                    _ => f64::NAN,
                }
            }
            // Algebraic and isolated values never occur in a system's equations.
            _ => f64::NAN,
        };
        out.insert(n, v);
    }
    Ok(out[&id])
}

/// Newton's method in doubles from `start`, staying inside `[lo, hi]` per coordinate (`newtonGuess`): the converged
/// point, or `None` when it leaves the box, meets a singular Jacobian or does not settle within a few dozen steps (a
/// guess that fails is not an answer: the caller splits the box instead).
pub fn newton_guess(
    store: &mut ExpressionStore,
    fs: &[ExprId],
    jacobian: &[Vec<ExprId>],
    vars: &[String],
    start: &[f64],
    lo: &[f64],
    hi: &[f64],
) -> Res<Option<Vec<f64>>> {
    let mut x = start.to_vec();
    for _ in 0..40 {
        store.ctx.tick(1)?;
        let env: BTreeMap<String, f64> = vars.iter().cloned().zip(x.iter().copied()).collect();
        let mut f = Vec::with_capacity(fs.len());
        for &e in fs {
            f.push(evaluate_double(store, e, &env)?);
        }
        let mut j = Vec::with_capacity(jacobian.len());
        for row in jacobian {
            let mut r = Vec::with_capacity(row.len());
            for &d in row {
                r.push(evaluate_double(store, d, &env)?);
            }
            j.push(r);
        }
        if !f.iter().all(|v| v.is_finite()) || !j.iter().all(|r| r.iter().all(|v| v.is_finite())) {
            return Ok(None);
        }
        let Some(inv) = approximate_inverse(&j) else {
            return Ok(None);
        };
        let dx: Vec<f64> = inv
            .iter()
            .map(|row| row.iter().enumerate().fold(0.0, |s, (k, c)| s + c * f[k]))
            .collect();
        x = x.iter().zip(&dx).map(|(v, d)| v - d).collect();
        if !x.iter().enumerate().all(|(i, &v)| v >= lo[i] && v <= hi[i]) {
            return Ok(None);
        }
        if dx
            .iter()
            .enumerate()
            .all(|(i, d)| d.abs() <= 1e-14 * (1.0 + x[i].abs()))
        {
            return Ok(Some(x));
        }
    }
    Ok(None)
}
