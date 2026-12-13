// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The recorded vectors' replay (W0C-1 PORT1, `docs/architecture/equation/w0c1-port-spec.md` §5, §8), shared by the
//! native tests and the WebAssembly harness build. Each line of a vector file is `name`, `operation`, input JSON and
//! expected JSON, tab-separated: Equation's own record of its outputs, changed only with the user's approval (W2
//! decisions 104–106). Every vector runs in a fresh unbounded context in the recording mode (bisection), with its calls
//! in the recorded order:
//! - a polynomial vector runs once with the recorded float values for its guesses (V8's `Math.sin`, `cos` and
//!   `log2`, kept in the vector), and must equal the expected text byte for byte. It runs
//!   again with this crate's correctly rounded floats, and must equal it byte for byte, or by meaning (the complex
//!   disks aside, everything equal) when one of V8's values was not the correctly rounded one (spec §1, §9);
//! - a float vector must equal V8's value, or be proven the nearer one to the exact value;
//! - a decision vector (PORT2a, [`decide`]) runs with the app's default limits: in the recording mode as a polynomial
//!   vector does, and once more in the product mode (quadratic refinement), where it must equal the expected outcome
//!   by meaning: the same everywhere, with every root the same algebraic number;
//! - a response vector (PORT2b, [`respond`]) runs a whole request as a polynomial vector does, preview included, and
//!   once more in the product mode, where it must equal the expected response by meaning: every root binder the same
//!   algebraic number, everything else equal;
//! - a route vector (PORT2b) must name the recorded route, or say the CAD check is needed where the record took CAD,
//!   a system, a parametric problem or formulas;
//! - every other vector must equal the expected text byte for byte.

mod decide;
mod respond;

use rezanova_bigint::BigInt;
use rezanova_contract::json::{Json, parse};

use crate::core::algebra::domain::QQ;
use crate::core::algebra::factor::factor_q;
use crate::core::algebra::integer::{iextgcd, iroot, perfect_power};
use crate::core::algebra::linear::{LinearSolution, determinant, solve_linear};
use crate::core::algebra::modular::rational_reconstruct;
use crate::core::algebra::polynomial::{self as poly};
use crate::core::algebra::polynomial_gcd::{extended_gcd_q, gcd_q};
use crate::core::algebra::rational::{Rational, rational};
use crate::core::algebra::square_free::square_free;
use crate::core::algebra::subresultant::resultant_q;
use crate::core::algebraic::arithmetic::{add, inverse, multiply, negate, power, scale, subtract};
use crate::core::algebraic::cyclotomic::{cyclotomic, euler_phi};
use crate::core::algebraic::root_of::{
    RootOf, all_roots, compare_real, complex_decimal, real_decimal, real_roots, refine_real, sign_at_real,
    to_rational_polynomial,
};
use crate::core::execution::{Ctx, EqError, Refinement};
use crate::core::float::{self, Function};

type Out = Result<Json, String>;

fn eq(e: EqError) -> String {
    format!("{:?}: {}", e.code, e.reason)
}

fn recording_ctx() -> Ctx {
    let mut ctx = Ctx::unbounded();
    ctx.set_refinement(Refinement::Bisection);
    ctx
}

fn int_of(v: &Json) -> Result<BigInt, String> {
    v.as_str()
        .and_then(|s| s.parse::<BigInt>().ok())
        .ok_or_else(|| format!("not an integer: {}", v.to_text()))
}

fn ints_of(v: &Json) -> Result<Vec<BigInt>, String> {
    v.as_array().ok_or("not an array")?.iter().map(int_of).collect()
}

fn rat_of(ctx: &mut Ctx, v: &Json) -> Result<Rational, String> {
    let s = v.as_str().ok_or("not a rational")?;
    let (n, d) = s.split_once('/').ok_or("not n/d")?;
    let n = n.parse::<BigInt>().map_err(|_| "numerator")?;
    let d = d.parse::<BigInt>().map_err(|_| "denominator")?;
    rational(ctx, n, d).map_err(eq)
}

fn rats_of(ctx: &mut Ctx, v: &Json) -> Result<Vec<Rational>, String> {
    v.as_array()
        .ok_or("not an array")?
        .iter()
        .map(|x| rat_of(ctx, x))
        .collect()
}

fn s(v: &BigInt) -> Json {
    Json::str(v.to_string())
}

fn ints(c: &[BigInt]) -> Json {
    Json::Array(c.iter().map(s).collect())
}

fn r(v: &Rational) -> Json {
    Json::str(v.text())
}

fn rats(c: &[Rational]) -> Json {
    Json::Array(c.iter().map(r).collect())
}

fn root_fields(x: &RootOf) -> Vec<(&'static str, Json)> {
    match x {
        RootOf::Real(x) => vec![
            ("kind", Json::str("real")),
            ("poly", ints(&x.poly)),
            ("lo", r(&x.lo)),
            ("hi", r(&x.hi)),
        ],
        RootOf::Complex(c) => vec![
            ("kind", Json::str("complex")),
            ("poly", ints(&c.poly)),
            ("re", r(&c.re)),
            ("im", r(&c.im)),
            ("radius", r(&c.radius)),
        ],
    }
}

fn root(x: &RootOf) -> Json {
    Json::object(root_fields(x))
}

fn polynomial_vector(ctx: &mut Ctx, input: &Json) -> Out {
    let coefficients = ints_of(input.get("p").ok_or("p")?)?;
    let q = to_rational_polynomial(ctx, &coefficients).map_err(eq)?;
    let sf = square_free(ctx, &q).map_err(eq)?;
    let fq = factor_q(ctx, &q).map_err(eq)?;
    let d = poly::derivative::<QQ>(ctx, &q).map_err(eq)?;
    let g = gcd_q(ctx, &q, &d).map_err(eq)?;
    let res = resultant_q(ctx, &q, &d).map_err(eq)?;
    let mut real = Vec::new();
    for (x, m) in real_roots(ctx, &q).map_err(eq)? {
        let width = rational(ctx, BigInt::ONE, BigInt::ONE.shl(64)).map_err(eq)?;
        let refined = refine_real(ctx, &x, &width).map_err(eq)?;
        let d6 = real_decimal(ctx, &x, 6).map_err(eq)?;
        let d12 = real_decimal(ctx, &x, 12).map_err(eq)?;
        let sign = sign_at_real(ctx, &d, &x).map_err(eq)?;
        let mut fields = root_fields(&RootOf::Real(x));
        fields.extend([
            ("m", Json::int(m as i64)),
            ("refined", Json::Array(vec![r(&refined.lo), r(&refined.hi)])),
            ("d6", Json::str(d6)),
            ("d12", Json::str(d12)),
            ("sign", Json::int(i64::from(sign))),
        ]);
        real.push(Json::object(fields));
    }
    let rr: Vec<_> = real_roots(ctx, &q).map_err(eq)?.into_iter().map(|(x, _)| x).collect();
    let mut cmp = Vec::new();
    for i in 1..rr.len() {
        let o = compare_real(ctx, &rr[i - 1], &rr[i]).map_err(eq)?;
        cmp.push(Json::int(o as i64));
    }
    let all = all_roots(ctx, &q).map_err(eq)?;
    let mut complex = Vec::new();
    for (x, m) in &all {
        if let RootOf::Complex(c) = x {
            let (re, im) = complex_decimal(ctx, c, 6).map_err(eq)?;
            let mut fields = root_fields(x);
            fields.extend([
                ("m", Json::int(*m as i64)),
                ("d6", Json::Array(vec![Json::str(re), Json::str(im)])),
            ]);
            complex.push(Json::object(fields));
        }
    }
    // The root operations the record holds (those it finishes; spec §9), in its order.
    let mut arith = Vec::new();
    let ops: Vec<&str> = input
        .get("ops")
        .and_then(Json::as_array)
        .unwrap_or(&[])
        .iter()
        .filter_map(Json::as_str)
        .collect();
    for op in ops {
        let a = all[0].0.clone();
        let b = all[all.len() - 1].0.clone();
        let zero = a.poly().len() == 2 && a.poly()[0].is_zero();
        let result = match op {
            "add" => add(ctx, &a, &b),
            "subtract" => subtract(ctx, &a, &b),
            "multiply" => multiply(ctx, &a, &b),
            "power" => power(ctx, &a, &BigInt::from(2)),
            "negate" => negate(ctx, &a),
            "inverse" if zero => {
                arith.push(Json::Null);
                continue;
            }
            "inverse" => inverse(ctx, &a),
            "scale" => {
                let half = rational(ctx, BigInt::ONE, BigInt::from(2)).map_err(eq)?;
                scale(ctx, &a, &half)
            }
            other => return Err(format!("unknown root operation {other}")),
        };
        arith.push(root(&result.map_err(eq)?));
    }
    let sf_json = Json::object(vec![
        ("unit", r(&sf.unit)),
        (
            "factors",
            Json::Array(
                sf.factors
                    .iter()
                    .map(|(f, m)| Json::object(vec![("factor", rats(f)), ("m", Json::int(*m as i64))]))
                    .collect(),
            ),
        ),
    ]);
    let fq_json = Json::object(vec![
        ("unit", r(&fq.unit)),
        (
            "factors",
            Json::Array(
                fq.factors
                    .iter()
                    .map(|(f, m)| Json::object(vec![("factor", ints(f)), ("m", Json::int(*m as i64))]))
                    .collect(),
            ),
        ),
    ]);
    Ok(Json::object(vec![
        ("sf", sf_json),
        ("factors", fq_json),
        ("gcd", rats(&g)),
        ("res", r(&res)),
        ("real", Json::Array(real)),
        ("cmp", Json::Array(cmp)),
        ("complex", Json::Array(complex)),
        ("arith", Json::Array(arith)),
    ]))
}

fn solution(s: &LinearSolution) -> Json {
    match s {
        LinearSolution::Consistent {
            rank,
            pivots,
            particular,
            nullspace,
        } => Json::object(vec![
            ("kind", Json::str("consistent")),
            ("rank", Json::int(*rank as i64)),
            (
                "pivots",
                Json::Array(pivots.iter().map(|&p| Json::int(p as i64)).collect()),
            ),
            ("particular", rats(particular)),
            ("nullspace", Json::Array(nullspace.iter().map(|v| rats(v)).collect())),
        ]),
        LinearSolution::Inconsistent { rank, witness } => Json::object(vec![
            ("kind", Json::str("inconsistent")),
            ("rank", Json::int(*rank as i64)),
            ("witness", rats(witness)),
        ]),
    }
}

fn matrix_of(ctx: &mut Ctx, v: &Json) -> Result<Vec<Vec<Rational>>, String> {
    v.as_array()
        .ok_or("not a matrix")?
        .iter()
        .map(|row| rats_of(ctx, row))
        .collect()
}

fn bits_of(v: &Json) -> Result<f64, String> {
    let text = v.as_str().ok_or("not float bits")?;
    u64::from_str_radix(text, 16)
        .map(f64::from_bits)
        .map_err(|_| "float bits".into())
}

fn run(ctx: &mut Ctx, op: &str, input: &Json) -> Out {
    match op {
        "poly" => polynomial_vector(ctx, input),
        "iextgcd" => {
            let a = input.as_array().ok_or("pair")?;
            let (g, s_, t) = iextgcd(ctx, &int_of(&a[0])?, &int_of(&a[1])?).map_err(eq)?;
            Ok(Json::Array(vec![s(&g), s(&s_), s(&t)]))
        }
        "iroot" => {
            let a = input.as_array().ok_or("pair")?;
            let k = a[1].as_f64().ok_or("k")? as u64;
            Ok(s(&iroot(ctx, &int_of(&a[0])?, k).map_err(eq)?))
        }
        "perfect_power" => {
            let (root, e) = perfect_power(ctx, &int_of(input)?).map_err(eq)?;
            Ok(Json::Array(vec![s(&root), Json::int(e as i64)]))
        }
        "rational_reconstruct" => {
            let a = input.as_array().ok_or("pair")?;
            Ok(
                match rational_reconstruct(ctx, &int_of(&a[0])?, &int_of(&a[1])?).map_err(eq)? {
                    Some(v) => r(&v),
                    None => Json::Null,
                },
            )
        }
        "extended_gcd_q" => {
            let a = input.as_array().ok_or("pair")?;
            let pa = rats_of(ctx, &a[0])?;
            let pb = rats_of(ctx, &a[1])?;
            let pa = poly::make::<QQ>(ctx, pa).map_err(eq)?;
            let pb = poly::make::<QQ>(ctx, pb).map_err(eq)?;
            let e = extended_gcd_q(ctx, &pa, &pb).map_err(eq)?;
            Ok(Json::object(vec![
                ("gcd", rats(&e.gcd)),
                ("s", rats(&e.s)),
                ("t", rats(&e.t)),
            ]))
        }
        "solve_linear" => {
            let a = matrix_of(ctx, input.get("a").ok_or("a")?)?;
            let b = rats_of(ctx, input.get("b").ok_or("b")?)?;
            Ok(solution(&solve_linear(ctx, &a, &b, None).map_err(eq)?))
        }
        "determinant" => {
            let a = matrix_of(ctx, input)?;
            Ok(r(&determinant(ctx, &a).map_err(eq)?))
        }
        "cyclotomic" => {
            let n = int_of(input)?;
            let phi = cyclotomic(ctx, &n).map_err(eq)?;
            let totient = euler_phi(ctx, &n).map_err(eq)?;
            Ok(Json::object(vec![("phi", ints(&phi)), ("totient", s(&totient))]))
        }
        "float" => {
            let x = bits_of(input.get("x").ok_or("x")?)?;
            let y = match input.get("f").and_then(Json::as_str).ok_or("f")? {
                "sin" => float::sin(x),
                "cos" => float::cos(x),
                "log2" => float::log2(x),
                "exp2" => float::exp2(x),
                other => return Err(format!("unknown float function {other}")),
            };
            Ok(Json::str(format!("{:016x}", y.to_bits())))
        }
        other => Err(format!("unknown operation {other}")),
    }
}

fn function_of(name: &str) -> Option<Function> {
    match name {
        "sin" => Some(Function::Sin),
        "cos" => Some(Function::Cos),
        "log2" => Some(Function::Log2),
        "exp2" => Some(Function::Exp2),
        "exp" => Some(Function::Exp),
        "log" => Some(Function::Log),
        "tan" => Some(Function::Tan),
        "asin" => Some(Function::Asin),
        "acos" => Some(Function::Acos),
        "atan" => Some(Function::Atan),
        "pow" => Some(Function::Pow),
        _ => None,
    }
}

/// V8's float values recorded in a vector (`v8`: `[function, x bits, value bits]`, or for `pow`
/// `[function, x bits, y bits, value bits]`), by function and argument bits.
type Table = std::collections::BTreeMap<float::Call, f64>;

fn recorded_values(input: &Json) -> Result<Table, String> {
    let mut table = std::collections::BTreeMap::new();
    for entry in input.get("v8").and_then(Json::as_array).unwrap_or(&[]) {
        let e = entry.as_array().ok_or("a v8 entry")?;
        let f = e
            .first()
            .and_then(Json::as_str)
            .and_then(function_of)
            .ok_or("a v8 function")?;
        let x = bits_of(e.get(1).ok_or("a v8 argument")?)?;
        let (second, value) = if e.len() == 4 {
            (bits_of(&e[2])?.to_bits(), &e[3])
        } else {
            (0, e.get(2).ok_or("a v8 value")?)
        };
        table.insert((f, x.to_bits(), second), bits_of(value)?);
    }
    Ok(table)
}

/// Whether one of the recorded float values is not the correctly rounded one.
fn recorded_rounding_differs(table: &Table) -> bool {
    table.iter().any(|(&(f, x, second), &y)| {
        let x = f64::from_bits(x);
        let ours = match f {
            Function::Sin => float::sin(x),
            Function::Cos => float::cos(x),
            Function::Log2 => float::log2(x),
            Function::Exp2 => float::exp2(x),
            Function::Exp => float::exp(x),
            Function::Log => float::log(x),
            Function::Tan => float::tan(x),
            Function::Asin => float::asin(x),
            Function::Acos => float::acos(x),
            Function::Atan => float::atan(x),
            Function::Pow => float::pow(x, f64::from_bits(second)),
        };
        ours.to_bits() != y.to_bits()
    })
}

/// A JSON value with the complex disks' centres and radii blanked and the non-real roots taken as a set (the
/// by-meaning comparison): non-real roots are ordered by their disks' centres, so a conjugate pair whose
/// centres differ only in the last bits can swap places when a guess is rounded differently.
fn without_disks(v: &Json) -> Json {
    match v {
        Json::Array(items) => Json::Array(items.iter().map(without_disks).collect()),
        Json::Object(pairs) => {
            let complex = pairs.iter().any(|(k, x)| k == "kind" && x.as_str() == Some("complex"));
            Json::Object(
                pairs
                    .iter()
                    .map(|(k, x)| {
                        let blank = complex && matches!(k.as_str(), "re" | "im" | "radius");
                        let value = match (k.as_str(), without_disks(x)) {
                            _ if blank => Json::Null,
                            ("complex", Json::Array(mut items)) => {
                                items.sort_by_key(Json::to_text);
                                Json::Array(items)
                            }
                            (_, other) => other,
                        };
                        (k.clone(), value)
                    })
                    .collect(),
            )
        }
        other => other.clone(),
    }
}

/// How a vector matched.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Byte for byte.
    Exact,
    /// A polynomial vector: byte for byte with the recorded floats, and by meaning with this crate's correctly
    /// rounded ones, because one of V8's values was not correctly rounded.
    Meaning,
    /// A float vector where V8's value is not correctly rounded and this crate's is proven nearer.
    V8NotCorrectlyRounded,
    /// A response vector where the record stopped on its work limit and this crate answers, verified (W0C-1 PORT3).
    Better,
    /// A response vector where the record stopped on its work limit, the recording mode matches byte for byte, and the
    /// product mode, faster, reaches a typed refusal instead: equal to the stop (W0C-1 PORT4, user 2026-12-09).
    RefusedWhereStopped,
}

/// One line's vector (`name`, `operation`, input, expected) run in a fresh context: the output text, the expected
/// text and the context's usage `(work, allocation)`.
pub fn run_line(line: &str) -> Result<(String, String, (u64, u64)), String> {
    let mut fields = line.split('\t');
    let (Some(name), Some(op), Some(input), Some(expected)) =
        (fields.next(), fields.next(), fields.next(), fields.next())
    else {
        return Err(format!("a malformed line: {line}"));
    };
    let input = parse(input).map_err(|e| format!("{name}: input JSON {}", e.message))?;
    if op == "respond" {
        let (out, usage) = respond::respond(&input, Refinement::Bisection).map_err(|e| format!("{name}: {e}"))?;
        return Ok((out.to_text(), expected.to_string(), usage));
    }
    if op == "route" {
        let out = respond::route(&input).map_err(|e| format!("{name}: {e}"))?;
        return Ok((out.to_text(), expected.to_string(), (0, 0)));
    }
    if op == "decide" {
        let (out, ctx) = decide::decision(decide::context(Refinement::Bisection), &input);
        let got = out.map_err(|e| format!("{name}: {e}"))?.to_text();
        return Ok((got, expected.to_string(), ctx.usage()));
    }
    let mut ctx = recording_ctx();
    let got = run(&mut ctx, op, &input).map_err(|e| format!("{name}: {e}"))?.to_text();
    Ok((got, expected.to_string(), ctx.usage()))
}

/// A decision vector in the product mode (quadratic refinement, this crate's own floats): the output text.
fn run_product(name: &str, input: &Json) -> Result<String, String> {
    let (out, _) = decide::decision(decide::context(Refinement::Quadratic), input);
    Ok(out.map_err(|e| format!("{name}: {e}"))?.to_text())
}

/// One line's vector checked: how it matched, or why it does not.
pub fn check_line(line: &str) -> Result<Outcome, String> {
    let fields: Vec<&str> = line.split('\t').collect();
    let (name, op) = (
        fields.first().copied().unwrap_or("?"),
        fields.get(1).copied().unwrap_or("?"),
    );
    let differs = |expected: &str, got: &str| format!("{name} differs\n  expected {expected}\n  got      {got}");
    let input = parse(fields.get(2).copied().unwrap_or("")).map_err(|e| format!("{name}: input JSON {}", e.message))?;
    match op {
        "respond" => {
            let table = recorded_values(&input)?;
            let with_recorded = float::with_recorded_values(table.clone(), || run_line(line))?;
            if with_recorded.0 != with_recorded.1
                && respond::stopped(&with_recorded.1)
                && respond::answered(&with_recorded.0)
            {
                // The record stopped on its work limit and this crate answered, verified: better, in both modes.
                let (product, _) =
                    respond::respond(&input, Refinement::Quadratic).map_err(|e| format!("{name}: {e}"))?;
                return if respond::answered(&product.to_text()) {
                    Ok(Outcome::Better)
                } else {
                    Err(format!(
                        "{name}: the record stopped and this crate answered with the recorded floats, but not in the \
                         product mode"
                    ))
                };
            }
            if with_recorded.0 != with_recorded.1 {
                return Err(format!(
                    "with the recorded floats: {}",
                    differs(&with_recorded.1, &with_recorded.0)
                ));
            }
            let expected = parse(&with_recorded.1).map_err(|e| e.message)?;
            let (product, _) = respond::respond(&input, Refinement::Quadratic).map_err(|e| format!("{name}: {e}"))?;
            // The record stopped on its work limit and the product mode, faster, reached a typed refusal: equal to the
            // stop (user, 2026-12-09); the recording mode must still match byte for byte.
            let refused_where_stopped = if respond::same_by_meaning(&expected, &product, &table, Refinement::Quadratic)?
            {
                false
            } else if respond::stopped(&with_recorded.1) && respond::refused(&product.to_text()) {
                true
            } else {
                return Err(format!(
                    "in the product mode, not by meaning: {}",
                    differs(&with_recorded.1, &product.to_text())
                ));
            };
            let (got, _, _) = run_line(line)?;
            if got == with_recorded.1 {
                Ok(if refused_where_stopped {
                    Outcome::RefusedWhereStopped
                } else {
                    Outcome::Exact
                })
            } else if recorded_rounding_differs(&table)
                && respond::same_by_meaning(
                    &expected,
                    &parse(&got).map_err(|e| e.message)?,
                    &table,
                    Refinement::Bisection,
                )?
            {
                Ok(Outcome::Meaning)
            } else {
                Err(format!(
                    "with correctly rounded floats: {}",
                    differs(&with_recorded.1, &got)
                ))
            }
        }
        "route" => {
            let (got, expected, _) = run_line(line)?;
            if got == expected {
                Ok(Outcome::Exact)
            } else {
                Err(differs(&expected, &got))
            }
        }
        "poly" | "decide" => {
            let table = recorded_values(&input)?;
            let with_recorded = float::with_recorded_values(table.clone(), || run_line(line))?;
            if with_recorded.0 != with_recorded.1 {
                return Err(format!(
                    "with the recorded floats: {}",
                    differs(&with_recorded.1, &with_recorded.0)
                ));
            }
            let (got, expected, _) = run_line(line)?;
            if op == "decide" {
                let product = run_product(name, &input)?;
                let (pe, pg) = (
                    parse(&expected).map_err(|e| e.message)?,
                    parse(&product).map_err(|e| e.message)?,
                );
                if !decide::same_by_meaning(&pe, &pg)? {
                    return Err(format!(
                        "in the product mode, not by meaning: {}",
                        differs(&expected, &product)
                    ));
                }
            }
            if got == expected {
                return Ok(Outcome::Exact);
            }
            let same_meaning = |a: &str, b: &str| -> Result<bool, String> {
                let (pa, pb) = (parse(a).map_err(|e| e.message)?, parse(b).map_err(|e| e.message)?);
                Ok(without_disks(&pa) == without_disks(&pb))
            };
            if recorded_rounding_differs(&table) && same_meaning(&got, &expected)? {
                Ok(Outcome::Meaning)
            } else {
                let why = if recorded_rounding_differs(&table) {
                    "by meaning"
                } else {
                    "byte for byte (V8 rounded every guess correctly)"
                };
                Err(format!(
                    "with correctly rounded floats, not even {why}: {}",
                    differs(&expected, &got)
                ))
            }
        }
        "float" => {
            let (got, expected, _) = run_line(line)?;
            if got == expected {
                return Ok(Outcome::Exact);
            }
            let f = input.get("f").and_then(Json::as_str).and_then(function_of).ok_or("f")?;
            let x = bits_of(input.get("x").ok_or("x")?)?;
            let value = |t: &str| bits_of(&parse(t).map_err(|e| e.message.to_string())?);
            let (ours, theirs) = (value(&got)?, value(&expected)?);
            if float::nearer(f, x, ours, theirs) == Some(std::cmp::Ordering::Less) {
                Ok(Outcome::V8NotCorrectlyRounded)
            } else {
                Err(differs(&expected, &got))
            }
        }
        _ => {
            let (got, expected, _) = run_line(line)?;
            if got == expected {
                Ok(Outcome::Exact)
            } else {
                Err(differs(&expected, &got))
            }
        }
    }
}

/// The outcome counts of a vector file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// Byte for byte.
    pub exact: usize,
    /// By meaning (polynomial vectors with one of V8's values not correctly rounded).
    pub meaning: usize,
    /// Float vectors where V8 is not correctly rounded.
    pub v8_not_correctly_rounded: usize,
    /// Response vectors where the record stopped and this crate answered.
    pub better: usize,
    /// Response vectors where the record stopped and the product mode refused.
    pub refused_where_stopped: usize,
}

impl Tally {
    /// The summary text.
    pub fn text(&self) -> String {
        let text = format!(
            "{} exact, {} by meaning, {} float values where V8 is not correctly rounded",
            self.exact, self.meaning, self.v8_not_correctly_rounded
        );
        let text = if self.better == 0 {
            text
        } else {
            format!("{text}, {} better than the record (it stopped)", self.better)
        };
        if self.refused_where_stopped == 0 {
            text
        } else {
            format!(
                "{text}, {} refused in the product mode where the record stopped (equal)",
                self.refused_where_stopped
            )
        }
    }

    /// Counts one outcome.
    pub fn add(&mut self, outcome: Outcome) {
        match outcome {
            Outcome::Exact => self.exact += 1,
            Outcome::Meaning => self.meaning += 1,
            Outcome::V8NotCorrectlyRounded => self.v8_not_correctly_rounded += 1,
            Outcome::Better => self.better += 1,
            Outcome::RefusedWhereStopped => self.refused_where_stopped += 1,
        }
    }
}

/// Replays every line of a vector file: the tally, or the first mismatch.
pub fn replay(text: &str) -> Result<Tally, String> {
    let mut tally = Tally::default();
    for line in text.lines().filter(|l| !l.is_empty()) {
        tally.add(check_line(line)?);
    }
    Ok(tally)
}

/// What every vector in a file gives with this crate's own floats: the total work and allocation, and the FNV-1a 64
/// digest of each vector's name, output and usage. It is the same on every platform and digit size (work is counted
/// in 64-bit words from bit lengths, spec §5), so it proves the same answers everywhere, not only answers that each
/// match the record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outputs {
    /// Total work.
    pub work: u64,
    /// Total allocation.
    pub allocation: u64,
    /// The FNV-1a 64 digest of every `name \t output \t work \t allocation \n`, in file order.
    pub digest: u64,
}

impl Outputs {
    /// The pinned text: `work allocation fnv1a64:digest`.
    pub fn text(&self) -> String {
        format!("{} {} fnv1a64:{:016x}", self.work, self.allocation, self.digest)
    }
}

/// Runs every vector in a file once with this crate's own floats ([`Outputs`]).
pub fn outputs(text: &str) -> Result<Outputs, String> {
    let mut out = Outputs {
        digest: 0xcbf2_9ce4_8422_2325,
        ..Outputs::default()
    };
    for line in text.lines().filter(|l| !l.is_empty()) {
        let (got, _, (w, a)) = run_line(line)?;
        out.work += w;
        out.allocation += a;
        let name = line.split('\t').next().unwrap_or("");
        for b in format!("{name}\t{got}\t{w}\t{a}\n").bytes() {
            out.digest = (out.digest ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    Ok(out)
}
