// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Reading the typed integral (Integration PORT4 G1): the page parses the source with the Compute Engine, as before,
//! and sends the tree; this is TypeScript's `parseIntegralSource` checks after the parse, `lowerRationalNode` and
//! `lowerExponentialIntegral`, with their messages, building the problem the solver takes (the nodes of
//! `problemRecord`, children first, left before right; then each exclusion as a supplied restriction).
//!
//! Rust has no integer-size cap (owner, 2026-12-03), so TypeScript's integer-bits check on decimal exponents and digit
//! strings is not made: where TypeScript stops there, Rust answers within its budgets.

use rezanova_bigint::BigInt;
use rezanova_contract::json::Json;
use rezanova_integration::contract::Problem;
use rezanova_integration::execution::{Code, Ctx, Error, Limits, Res, Stop as Budget};
use rezanova_integration::field::{Field, IntegralDomain, Ring, ring_power};
use rezanova_integration::integer::{iparse, ipow};
use rezanova_integration::normalize::{Node, NormalizationInput, QFraction, Supplied};
use rezanova_integration::primitive::FormalDomain;
use rezanova_integration::rational::Rational;

/// Why reading stopped: TypeScript's `UnsupportedIntegral` (the message as it is) or an algebra error.
pub enum Stop {
    /// `UnsupportedIntegral(message)`.
    Unsupported(String),
    /// `AlgebraError(code, reason)`.
    Algebra(Error),
}

impl From<Error> for Stop {
    fn from(e: Error) -> Stop {
        Stop::Algebra(e)
    }
}

type Read<T> = Result<T, Stop>;

/// The reading's input bounds (TypeScript's structure and decimal-exponent bounds) stop as `resource-limit` with
/// TypeScript's reasons; Rust's own stops are its two budgets.
pub const BOUND: Code = Code::Resource(Budget::Work);

fn unsupported<T>(message: &str) -> Read<T> {
    Err(Stop::Unsupported(message.to_string()))
}

fn algebra<T>(code: Code, reason: &str) -> Read<T> {
    Err(Stop::Algebra(Error {
        code,
        reason: reason.into(),
    }))
}

/// `fn(v)`: an operator array, as an array or `{fn: [...]}`.
fn func(v: &Json) -> Option<&[Json]> {
    match v {
        Json::Array(items) => Some(items),
        Json::Object(_) => v.get("fn").and_then(Json::as_array),
        _ => None,
    }
}

/// `sym(v)`: a symbol, as a string or `{sym}`.
fn sym(v: &Json) -> Option<&str> {
    match v {
        Json::String(s) => Some(s),
        Json::Object(_) => v.get("sym").and_then(Json::as_str),
        _ => None,
    }
}

/// `num(v)`: a number's text `{num}`.
fn num(v: &Json) -> Option<&str> {
    match v {
        Json::Object(_) => v.get("num").and_then(Json::as_str),
        _ => None,
    }
}

const RESERVED: [&str; 6] = ["Nothing", "Pi", "ExponentialE", "ImaginaryUnit", "Infinity", "NaN"];

/// `parseIntegralSource` after the parse: the structure's bounds, one explicit integral, its variable.
fn integral(tree: &Json) -> Read<(String, &Json)> {
    fn scan(v: &Json, depth: usize, nodes: &mut usize, integrals: &mut usize) -> Read<()> {
        *nodes += 1;
        if *nodes > 10_000 || depth > 64 {
            return algebra(BOUND, "expression structure");
        }
        if let Some(f) = func(v) {
            if f.first().and_then(Json::as_str) == Some("Integrate") {
                *integrals += 1;
            }
            for a in f.iter().skip(1) {
                scan(a, depth + 1, nodes, integrals)?;
            }
        }
        Ok(())
    }
    let (mut nodes, mut integrals) = (0, 0);
    scan(tree, 0, &mut nodes, &mut integrals)?;
    let top = match func(tree) {
        Some(top) if top.first().and_then(Json::as_str) == Some("Integrate") => top,
        _ => return unsupported("Enter one explicit indefinite integral. For a bare expression, use Insert Integral."),
    };
    if integrals != 1 || top.len() != 3 {
        return unsupported("Only one explicit indefinite integral is executable here.");
    }
    let variable = sym(&top[2]).unwrap_or_default();
    let valid = variable.len() <= 64
        && variable.bytes().next().is_some_and(|b| b.is_ascii_alphabetic())
        && variable.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        && !RESERVED.contains(&variable);
    if !valid {
        return unsupported(
            "Use an explicit differential, such as dx. Bounds, missing or ambiguous differentials are unsupported.",
        );
    }
    Ok((variable.to_string(), &top[1]))
}

/// `lowerRationalNode`'s state: Q(x) and the exclusions (the numerators of divisors, in order).
struct Rationals<'a> {
    o: &'a FormalDomain,
    variable: &'a str,
}

impl Rationals<'_> {
    fn literal(&self, ctx: &mut Ctx, text: &str) -> Read<QFraction> {
        // /^([+-]?)(\d+)(?:\.(\d*))?(?:[eE]([+-]?\d+))?$/
        let invalid = || {
            Stop::Algebra(Error {
                code: Code::InvalidInput,
                reason: "expected exact finite numeric literal".into(),
            })
        };
        let (sign, rest) = match text.as_bytes().first() {
            Some(b'+') => ("+", &text[1..]),
            Some(b'-') => ("-", &text[1..]),
            _ => ("", text),
        };
        let (mantissa, exponent_text) = match rest.find(['e', 'E']) {
            Some(i) => (&rest[..i], Some(&rest[i + 1..])),
            None => (rest, None),
        };
        let (whole, fraction) = match mantissa.split_once('.') {
            Some((w, f)) => (w, f),
            None => (mantissa, ""),
        };
        let digits_only = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
        if whole.is_empty() || !digits_only(whole) || !digits_only(fraction) {
            return Err(invalid());
        }
        let exponent_text = exponent_text.unwrap_or("0");
        let unsigned = exponent_text.strip_prefix(['+', '-']).unwrap_or(exponent_text);
        if unsigned.is_empty() || !digits_only(unsigned) {
            return Err(invalid());
        }
        if exponent_text.len() > 8 {
            return algebra(BOUND, "decimal exponent");
        }
        let exponent = exponent_text.parse::<i64>().map_err(|_| invalid())? - fraction.len() as i64;
        let joined = format!("{whole}{fraction}");
        let digits = joined.trim_start_matches('0');
        let digits = if digits.is_empty() { "0" } else { digits };
        let signed = if sign == "-" && digits != "0" {
            format!("-{digits}")
        } else {
            digits.to_string()
        };
        let n = iparse(ctx, &signed)?;
        let scale = ipow(ctx, &BigInt::from(10u32), exponent.unsigned_abs())?;
        let one = BigInt::from(1u32);
        let q = if exponent >= 0 {
            Rational::new(ctx, &(&n * &scale), &one)?
        } else {
            Rational::new(ctx, &n, &scale)?
        };
        Ok(self.o.fractions.from_coefficient(ctx, q)?)
    }

    fn x(&self, ctx: &mut Ctx) -> Read<QFraction> {
        let x = self.o.x.x(ctx)?;
        Ok(self.o.fractions.from_poly(x))
    }

    fn exclude(&self, v: &QFraction, exclusions: &mut Vec<QFraction>) -> Read<()> {
        if self.o.fractions.is_zero(v) {
            return algebra(Code::DivisionByZero, "identically zero source divisor");
        }
        exclusions.push(self.o.fractions.from_poly(v.numerator().clone()));
        Ok(())
    }

    /// `lowerRationalNode`'s `visit`.
    fn visit(&self, ctx: &mut Ctx, v: &Json, exclusions: &mut Vec<QFraction>) -> Read<QFraction> {
        ctx.tick(1)?;
        if let Some(text) = num(v) {
            return self.literal(ctx, text);
        }
        if let Some(s) = sym(v) {
            if s == self.variable {
                return self.x(ctx);
            }
            return unsupported(&format!(
                "Only the integration variable {} and rational coefficients are supported.",
                self.variable
            ));
        }
        let Some(a) = func(v) else {
            return unsupported("Unsupported expression.");
        };
        let f = &self.o.fractions;
        let head = a.first().and_then(Json::as_str).unwrap_or_default();
        let args = &a[1.min(a.len())..];
        match head {
            "Delimiter" if !args.is_empty() => self.visit(ctx, &args[0], exclusions),
            "Negate" if args.len() == 1 => {
                let value = self.visit(ctx, &args[0], exclusions)?;
                Ok(f.neg(ctx, &value)?)
            }
            "Add" | "Multiply" | "InvisibleOperator" if args.len() >= 2 => {
                let mut acc = if head == "Add" { f.zero() } else { f.one() };
                for t in args {
                    let value = self.visit(ctx, t, exclusions)?;
                    acc = if head == "Add" {
                        f.add(ctx, &acc, &value)?
                    } else {
                        f.mul(ctx, &acc, &value)?
                    };
                }
                Ok(acc)
            }
            "Subtract" if args.len() == 2 => {
                let (a, b) = (
                    self.visit(ctx, &args[0], exclusions)?,
                    self.visit(ctx, &args[1], exclusions)?,
                );
                Ok(f.sub(ctx, &a, &b)?)
            }
            "Divide" | "Rational" if args.len() == 2 => {
                let (a, b) = (
                    self.visit(ctx, &args[0], exclusions)?,
                    self.visit(ctx, &args[1], exclusions)?,
                );
                self.exclude(&b, exclusions)?;
                Ok(f.exact_divide(ctx, &a, &b)?)
            }
            "Power" if args.len() == 2 => {
                let base = self.visit(ctx, &args[0], exclusions)?;
                let exponent = self.visit(ctx, &args[1], exclusions)?;
                if exponent.numerator().degree() > 0 || exponent.denominator().degree() != 0 {
                    return unsupported("Only integer powers are supported.");
                }
                let zero = Rational::zero();
                let e = exponent.numerator().coefficients().first().unwrap_or(&zero);
                if !e.is_integer() {
                    return unsupported("Only integer powers are supported.");
                }
                let mut n = e.numerator().clone();
                if n.is_zero() && f.is_zero(&base) {
                    return algebra(Code::InvalidInput, "zero to zero power");
                }
                let mut base = base;
                if n.is_negative() {
                    self.exclude(&base, exclusions)?;
                    base = f.inverse(ctx, &base)?;
                    n = -n;
                }
                Ok(power(ctx, f, &base, &n)?)
            }
            _ => unsupported("This workspace currently executes rational arithmetic and integer powers only."),
        }
    }
}

/// `base^n` for n ≥ 0. An exponent past 64 bits leaves only 0, 1 and −1 within any budget.
fn power(ctx: &mut Ctx, f: &impl Ring<E = QFraction>, base: &QFraction, n: &BigInt) -> Res<QFraction> {
    if let Some(k) = n.to_u64() {
        return ring_power(ctx, f, base, k);
    }
    let one = f.one();
    if f.is_zero(base) || *base == one {
        return Ok(base.clone());
    }
    if *base == f.neg(ctx, &one)? {
        return Ok(if n.is_even() { one } else { base.clone() });
    }
    // Any other base's power has more than 2^64 bits: no budget covers it.
    Err(Error {
        code: Code::Resource(Budget::Work),
        reason: "work".into(),
    })
}

/// `lowerExponentialIntegral` and `problemRecord`: the nodes in the record's order, and the exclusions.
struct Lowering<'a> {
    r: Rationals<'a>,
    nodes: Vec<Node>,
    restrictions: Vec<(QFraction, String)>,
}

impl Lowering<'_> {
    fn rational_node(&mut self, ctx: &mut Ctx, v: &Json, path: &str) -> Read<QFraction> {
        let mut exclusions = Vec::new();
        let value = self.r.visit(ctx, v, &mut exclusions)?;
        for (i, p) in exclusions.into_iter().enumerate() {
            self.restrictions.push((p, format!("{path}.exclusion.{i}")));
        }
        Ok(value)
    }

    fn push(&mut self, node: Node) -> usize {
        self.nodes.push(node);
        self.nodes.len() - 1
    }

    /// `visit`, emitting each node after its children.
    fn visit(&mut self, ctx: &mut Ctx, v: &Json, path: &str) -> Read<usize> {
        ctx.tick(1)?;
        let Some(f) = func(v) else {
            let value = self.rational_node(ctx, v, path)?;
            return Ok(self.push(Node::Rational(value)));
        };
        let head = f.first().and_then(Json::as_str).unwrap_or_default();
        let args = &f[1.min(f.len())..];
        match head {
            "Delimiter" if !args.is_empty() => self.visit(ctx, &args[0], path),
            "Exp" if args.len() == 1 => {
                let value = self.rational_node(ctx, &args[0], &format!("{path}.argument"))?;
                Ok(self.push(Node::Exponential(value)))
            }
            "Power" if args.len() == 2 => {
                if self.r.variable != "e" && matches!(sym(&args[0]), Some("e" | "ExponentialE")) {
                    let value = self.rational_node(ctx, &args[1], &format!("{path}.argument"))?;
                    return Ok(self.push(Node::Exponential(value)));
                }
                let exponent = self.rational_node(ctx, &args[1], &format!("{path}.exponent"))?;
                if exponent.numerator().coefficients().len() > 1 || exponent.denominator().coefficients().len() != 1 {
                    return unsupported("Only integer powers and exponentials of rational arguments are supported.");
                }
                let k = match exponent.numerator().coefficients().first() {
                    Some(c) if !c.is_integer() => {
                        return unsupported("Only integer powers are supported for general bases.");
                    }
                    Some(c) => c.numerator().clone(),
                    None => BigInt::from(0u32),
                };
                let base = self.visit(ctx, &args[0], &format!("{path}.base"))?;
                Ok(self.push(Node::Power(base, k)))
            }
            "Negate" if args.len() == 1 => {
                let value = self.visit(ctx, &args[0], &format!("{path}.0"))?;
                Ok(self.push(Node::Negate(value)))
            }
            "Add" | "Multiply" | "InvisibleOperator" if args.len() >= 2 => {
                let mut left = self.visit(ctx, &args[0], &format!("{path}.0"))?;
                for (i, a) in args.iter().enumerate().skip(1) {
                    let right = self.visit(ctx, a, &format!("{path}.{i}"))?;
                    left = self.push(if head == "Add" {
                        Node::Add(left, right)
                    } else {
                        Node::Multiply(left, right)
                    });
                }
                Ok(left)
            }
            "Subtract" | "Divide" | "Rational" if args.len() == 2 => {
                let left = self.visit(ctx, &args[0], &format!("{path}.0"))?;
                let right = self.visit(ctx, &args[1], &format!("{path}.1"))?;
                Ok(self.push(match head {
                    "Subtract" => Node::Subtract(left, right),
                    _ => Node::Divide(left, right),
                }))
            }
            _ => unsupported(
                "Supported input uses rational arithmetic and exp(r) or e^r with rational arguments. Nested exponentials, logarithms and other functions are unsupported.",
            ),
        }
    }
}

/// The problem for `tree` (the page's parse of the source) within `limits`, or why it cannot be read.
pub fn read(ctx: &mut Ctx, tree: &Json, limits: Limits) -> Read<Problem> {
    let (variable, integrand) = integral(tree)?;
    let o = FormalDomain::new(&variable)?;
    let mut lowering = Lowering {
        r: Rationals {
            o: &o,
            variable: &variable,
        },
        nodes: Vec::new(),
        restrictions: Vec::new(),
    };
    let root = lowering.visit(ctx, integrand, "source")?;
    let restrictions = core::mem::take(&mut lowering.restrictions);
    let mut supplied = Vec::with_capacity(restrictions.len());
    for (value, provenance) in restrictions {
        let root = lowering.push(Node::Rational(value));
        supplied.push(Supplied { root, provenance });
    }
    let nodes = lowering.nodes;
    Ok(Problem {
        domain: o,
        input: NormalizationInput { nodes, root, supplied },
        limits,
    })
}
