// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Pure-data MathJSON reader and writer for the subset the app produces (port of `representation/mathjson.ts`).
//! Input is plain JSON (`rezanova_contract::json`). An unknown head or constant is the typed `unsupported` result
//! naming it; malformed input is `invalid`. Nesting depth costs only budget (explicit stack). [`read_formula`] reads
//! logic rows (PORT2b, with `formula.ts`).

use rezanova_bigint::BigInt;
use rezanova_contract::json::{Json, number_text};

use crate::core::algebra::integer::ipow;
use crate::core::algebra::rational::{Rational, r_multiply, rational};
use crate::core::execution::{Code, EqError, Res};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node, is_symbol_name, safe_count};
use crate::core::representation::formula::FormulaInput;
use crate::core::representation::relation::{Op, Relation};
use crate::core::representation::root_identity::minimal_polynomial;

/// Why a row could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadFailure {
    /// A head or constant outside the vocabulary.
    Unsupported {
        /// The head.
        head: String,
        /// Why.
        reason: String,
    },
    /// Malformed input.
    Invalid(String),
}

/// A read: `Ok(Ok(value))`, `Ok(Err(failure))`, or `Err` for a resource stop.
pub type ReadResult<T> = Res<Result<T, ReadFailure>>;

enum ReadErr {
    Fail(ReadFailure),
    Algebra(EqError),
}

impl From<EqError> for ReadErr {
    fn from(e: EqError) -> Self {
        ReadErr::Algebra(e)
    }
}

type R<T> = Result<T, ReadErr>;

fn invalid<T>(reason: impl Into<String>) -> R<T> {
    Err(ReadErr::Fail(ReadFailure::Invalid(reason.into())))
}

fn unsupported<T>(head: impl Into<String>, reason: impl Into<String>) -> R<T> {
    Err(ReadErr::Fail(ReadFailure::Unsupported {
        head: head.into(),
        reason: reason.into(),
    }))
}

fn function_head(head: &str) -> Option<Func> {
    Some(match head {
        "Exp" => Func::Exp,
        "Ln" => Func::Log,
        "Sin" => Func::Sin,
        "Cos" => Func::Cos,
        "Tan" => Func::Tan,
        "Arcsin" => Func::Asin,
        "Arccos" => Func::Acos,
        "Arctan" => Func::Atan,
        "Abs" => Func::Abs,
        _ => return None,
    })
}

fn function_write(f: Func) -> &'static str {
    match f {
        Func::Exp => "Exp",
        Func::Log => "Ln",
        Func::Sin => "Sin",
        Func::Cos => "Cos",
        Func::Tan => "Tan",
        Func::Asin => "Arcsin",
        Func::Acos => "Arccos",
        Func::Atan => "Arctan",
        Func::Abs => "Abs",
        Func::Lambertw | Func::Lambertwm1 => "LambertW",
    }
}

/// Heads with a fixed arity, or (min, max); `None` for no upper bound.
fn arity(head: &str) -> Option<(usize, Option<usize>)> {
    if function_head(head).is_some() {
        return Some((1, Some(1)));
    }
    Some(match head {
        "Add" | "Multiply" => (0, None),
        "Subtract" => (1, None),
        "Negate" | "Square" | "Sqrt" | "Lb" | "Lg" | "Sec" | "Csc" | "Cot" | "Sinh" | "Cosh" | "Tanh" | "Delimiter" => {
            (1, Some(1))
        }
        "Divide" | "Power" | "Root" | "Rational" => (2, Some(2)),
        "Log" | "LambertW" => (1, Some(2)),
        _ => return None,
    })
}

fn relation_head(head: &str) -> Option<Op> {
    Some(match head {
        "Equal" => Op::Eq,
        "NotEqual" => Op::Ne,
        "Less" => Op::Lt,
        "LessEqual" => Op::Le,
        "Greater" => Op::Gt,
        "GreaterEqual" => Op::Ge,
        _ => return None,
    })
}

fn relation_write(op: Op) -> &'static str {
    match op {
        Op::Eq => "Equal",
        Op::Ne => "NotEqual",
        Op::Lt => "Less",
        Op::Le => "LessEqual",
        Op::Gt => "Greater",
        Op::Ge => "GreaterEqual",
    }
}

/// MathJSON constants outside the elementary vocabulary of this core.
const UNSUPPORTED_SYMBOLS: [&str; 15] = [
    "Infinity",
    "PositiveInfinity",
    "NegativeInfinity",
    "ComplexInfinity",
    "NaN",
    "Nothing",
    "Undefined",
    "True",
    "False",
    "EulerGamma",
    "CatalanConstant",
    "MachineEpsilon",
    "Missing",
    "None",
    "All",
];

/// The parts of a decimal text: sign, integer digits, fraction digits, repeating digits, exponent.
fn decimal_parts(text: &str) -> Option<(bool, &str, &str, &str, &str)> {
    let b = text.as_bytes();
    let mut i = 0;
    let negative = match b.first() {
        Some(b'+') => {
            i = 1;
            false
        }
        Some(b'-') => {
            i = 1;
            true
        }
        _ => false,
    };
    let digits = |from: usize| from + b[from..].iter().take_while(|c| c.is_ascii_digit()).count();
    let int_end = digits(i);
    let int = &text[i..int_end];
    i = int_end;
    let (mut frac, mut repeat) = ("", "");
    if b.get(i) == Some(&b'.') {
        let frac_end = digits(i + 1);
        frac = &text[i + 1..frac_end];
        i = frac_end;
        if b.get(i) == Some(&b'(') {
            let rep_end = digits(i + 1);
            if rep_end > i + 1 && b.get(rep_end) == Some(&b')') {
                repeat = &text[i + 1..rep_end];
                i = rep_end + 1;
            } else {
                return None;
            }
        }
    }
    let mut exponent = "0";
    if matches!(b.get(i), Some(b'e' | b'E')) {
        let mut j = i + 1;
        if matches!(b.get(j), Some(b'+' | b'-')) {
            j += 1;
        }
        let end = digits(j);
        if end == j {
            return None;
        }
        exponent = &text[i + 1..end];
        i = end;
    }
    if i != b.len() {
        return None;
    }
    Some((negative, int, frac, repeat, exponent))
}

fn big(text: &str) -> BigInt {
    text.parse().unwrap_or(BigInt::ZERO)
}

/// The exact value of a MathJSON decimal text, including repeating digits "0.(3)" and exponents.
fn decimal(store: &mut ExpressionStore, text: &str) -> R<Rational> {
    let ctx = &mut store.ctx;
    let units = (text.encode_utf16().count() as u64).div_ceil(16);
    ctx.charge_units(units, units)?;
    let Some((negative, int, frac, repeat, exponent)) = decimal_parts(text) else {
        return invalid(format!("not a number: {text}"));
    };
    if int.is_empty() && frac.is_empty() && repeat.is_empty() {
        return invalid(format!("not a number: {text}"));
    }
    let ten = BigInt::from(10);
    let digits = format!("{int}{frac}");
    let fixed = if digits.is_empty() { BigInt::ZERO } else { big(&digits) };
    let frac_scale = ipow(ctx, &ten, frac.len() as u64)?;
    let mut value = rational(ctx, fixed.clone(), frac_scale.clone())?;
    if !repeat.is_empty() {
        let with_repeat = big(&format!("{int}{frac}{repeat}"));
        let rep_scale = ipow(ctx, &ten, repeat.len() as u64)?;
        value = rational(ctx, &with_repeat - &fixed, &frac_scale * &(&rep_scale - &BigInt::ONE))?;
    }
    let e = big(exponent.trim_start_matches('+'));
    let k = safe_count(ctx, &e.abs())?;
    let scale = ipow(ctx, &ten, k)?;
    let factor = if e.is_negative() {
        rational(ctx, BigInt::ONE, scale)?
    } else {
        rational(ctx, scale.clone(), BigInt::ONE)?
    };
    value = r_multiply(ctx, &value, &factor)?;
    if negative {
        let m = rational(ctx, BigInt::from(-1), BigInt::ONE)?;
        value = r_multiply(ctx, &value, &m)?;
    }
    Ok(value)
}

fn symbol_leaf(store: &mut ExpressionStore, name: &str) -> R<ExprId> {
    match name {
        "Pi" => return Ok(store.constant("pi")?),
        "ExponentialE" => return Ok(store.constant("e")?),
        "ImaginaryUnit" => return Ok(store.constant("i")?),
        "Half" => return Ok(store.fraction(1, 2)?),
        "GoldenRatio" => {
            let one = store.integer(1)?;
            let five = store.integer(5)?;
            let root = store.sqrt(five)?;
            let sum = store.add(&[one, root])?;
            let two = store.integer(2)?;
            return Ok(store.div(sum, two)?);
        }
        _ => {}
    }
    if UNSUPPORTED_SYMBOLS.contains(&name) {
        return unsupported(name, format!("constant {name} is outside the elementary vocabulary"));
    }
    if !is_symbol_name(name) {
        return invalid(format!("invalid symbol name: {name}"));
    }
    Ok(store.symbol(name)?)
}

fn integer_argument(value: &Json) -> Option<BigInt> {
    match value {
        Json::Number(x) if x.fract() == 0.0 && x.abs() <= 9_007_199_254_740_991.0 => Some(BigInt::from(*x as i64)),
        Json::Object(_) => match value.get("num") {
            Some(Json::String(s)) if is_integer_text(s) => Some(big(s)),
            _ => None,
        },
        _ => None,
    }
}

fn is_integer_text(s: &str) -> bool {
    let digits = s.strip_prefix('-').unwrap_or(s);
    !digits.is_empty() && digits.bytes().all(|c| c.is_ascii_digit())
}

fn root_of_leaf(store: &mut ExpressionStore, args: &[Json]) -> R<ExprId> {
    let list = match (args.len(), args.first()) {
        (2, Some(Json::Array(list))) if matches!(list.first(), Some(Json::String(h)) if h == "List") => list,
        _ => return invalid("RootOf expects [\"List\", coefficients…] and an index"),
    };
    let mut coefficients = Vec::new();
    for c in &list[1..] {
        match integer_argument(c) {
            Some(v) => coefficients.push(v),
            None => return invalid("RootOf coefficient must be an integer"),
        }
    }
    let k = integer_argument(&args[1]);
    let p = minimal_polynomial(&mut store.ctx, &coefficients)?;
    let roots = store.roots.roots(&mut store.ctx, &p)?;
    match k {
        Some(k) if !k.is_negative() && k < BigInt::from(roots.len() as u64) => {
            let index = k.to_i64().unwrap_or(0) as usize;
            Ok(store.algebraic(&roots[index])?)
        }
        _ => invalid("RootOf index out of range"),
    }
}

struct Frame {
    head: String,
    children: Vec<Json>,
    results: Vec<ExprId>,
}

enum Start {
    Leaf(ExprId),
    Frame(Frame),
}

/// A leaf id, or a frame whose children must be read first.
fn start(store: &mut ExpressionStore, json: &Json) -> R<Start> {
    store.ctx.tick(1)?;
    match json {
        Json::Number(x) => {
            let text = number_text(*x);
            let v = decimal(store, &text)?;
            return Ok(Start::Leaf(store.number(v)?));
        }
        Json::String(s) => return Ok(Start::Leaf(symbol_leaf(store, s)?)),
        Json::Object(_) => {
            if let Some(Json::String(num)) = json.get("num") {
                let bare = num.trim_start_matches(['+', '-']);
                if (bare == "Infinity" || bare == "NaN") && num.len() - bare.len() <= 1 {
                    return unsupported(num.clone(), "non-finite number");
                }
                let v = decimal(store, num)?;
                return Ok(Start::Leaf(store.number(v)?));
            }
            if let Some(Json::String(sym)) = json.get("sym") {
                return Ok(Start::Leaf(symbol_leaf(store, sym)?));
            }
            if let Some(f @ Json::Array(_)) = json.get("fn") {
                return start(store, f);
            }
            if let Some(Json::String(_)) = json.get("str") {
                return unsupported("String", "string literals are not expressions");
            }
            return invalid("unrecognized MathJSON object");
        }
        _ => {}
    }
    let Json::Array(items) = json else {
        return invalid("expected a MathJSON expression");
    };
    if items.is_empty() {
        return invalid("expected a MathJSON expression");
    }
    let head = match &items[0] {
        Json::String(h) => h.clone(),
        o @ Json::Object(_) => match o.get("sym") {
            Some(Json::String(h)) => h.clone(),
            _ => return invalid("head must be a name"),
        },
        _ => return invalid("head must be a name"),
    };
    let children = &items[1..];
    store.ctx.allocate(children.len() as u64)?;
    if head == "RootOf" {
        return Ok(Start::Leaf(root_of_leaf(store, children)?));
    }
    if relation_head(&head).is_some() {
        return unsupported(head, "a relation inside an expression");
    }
    let Some((lo, hi)) = arity(&head) else {
        return unsupported(head.clone(), format!("MathJSON head {head} is not supported"));
    };
    let n = children.len();
    if n < lo || hi.is_some_and(|h| n > h) {
        let hi_text = hi.map_or("Infinity".to_string(), |h| h.to_string());
        let expects = if Some(lo) == hi {
            lo.to_string()
        } else {
            format!("{lo}–{hi_text}")
        };
        return invalid(format!("{head} expects {expects} arguments, got {n}"));
    }
    Ok(Start::Frame(Frame {
        head,
        children: children.to_vec(),
        results: Vec::new(),
    }))
}

fn combine(s: &mut ExpressionStore, head: &str, a: &[ExprId]) -> R<ExprId> {
    Ok(match head {
        "Add" => s.add(a)?,
        "Multiply" => s.mul(a)?,
        "Subtract" => {
            if a.len() == 1 {
                s.neg(a[0])?
            } else {
                let mut acc = a[0];
                for x in &a[1..] {
                    acc = s.sub(acc, *x)?;
                }
                acc
            }
        }
        "Negate" => s.neg(a[0])?,
        "Divide" => s.div(a[0], a[1])?,
        "Power" => s.pow(a[0], a[1])?,
        "Square" => {
            let two = s.integer(2)?;
            s.pow(a[0], two)?
        }
        "Sqrt" => s.sqrt(a[0])?,
        "Root" => {
            let one = s.integer(1)?;
            let e = s.div(one, a[1])?;
            s.pow(a[0], e)?
        }
        "Log" => {
            let base = match a.get(1) {
                Some(b) => *b,
                None => s.integer(10)?,
            };
            s.log_base(a[0], base)?
        }
        "Lb" => {
            let two = s.integer(2)?;
            s.log_base(a[0], two)?
        }
        "Lg" => {
            let ten = s.integer(10)?;
            s.log_base(a[0], ten)?
        }
        "Sec" => {
            let c = s.cos(a[0])?;
            let m = s.integer(-1)?;
            s.pow(c, m)?
        }
        "Csc" => {
            let c = s.sin(a[0])?;
            let m = s.integer(-1)?;
            s.pow(c, m)?
        }
        "Cot" => {
            let c = s.cos(a[0])?;
            let si = s.sin(a[0])?;
            s.div(c, si)?
        }
        // sinh, cosh, tanh by their exponential definitions (same value and domain).
        "Sinh" | "Cosh" => {
            let e = s.exp(a[0])?;
            let n = s.neg(a[0])?;
            let en = s.exp(n)?;
            let top = if head == "Sinh" {
                s.sub(e, en)?
            } else {
                s.add(&[e, en])?
            };
            let two = s.integer(2)?;
            s.div(top, two)?
        }
        "Tanh" => {
            let e = s.exp(a[0])?;
            let n = s.neg(a[0])?;
            let en = s.exp(n)?;
            let top = s.sub(e, en)?;
            let e2 = s.exp(a[0])?;
            let n2 = s.neg(a[0])?;
            let en2 = s.exp(n2)?;
            let bottom = s.add(&[e2, en2])?;
            s.div(top, bottom)?
        }
        "Rational" => {
            let (n, d) = match (s.number_value(a[0]), s.number_value(a[1])) {
                (Some(n), Some(d)) if n.den.is_one() && d.den.is_one() => (n.num.clone(), d.num.clone()),
                _ => return invalid("Rational expects two integers"),
            };
            if d.is_zero() {
                return invalid("Rational with zero denominator");
            }
            let v = rational(&mut s.ctx, n, d)?;
            s.number(v)?
        }
        "Delimiter" => a[0],
        "LambertW" => {
            // ["LambertW", z] is the principal branch W₀; ["LambertW", z, -1] is W₋₁.
            let k = if a.len() == 2 {
                s.number_value(a[1]).cloned()
            } else {
                Some(rational(&mut s.ctx, BigInt::ZERO, BigInt::ONE)?)
            };
            let branch = match k {
                Some(k) if k.den.is_one() && k.num.is_zero() => Func::Lambertw,
                Some(k) if k.den.is_one() && k.num == BigInt::from(-1) => Func::Lambertwm1,
                _ => return unsupported("LambertW", "only the real branches 0 and −1 are supported"),
            };
            s.apply(branch, a[0])?
        }
        _ => match function_head(head) {
            Some(f) => s.apply(f, a[0])?,
            None => return invalid(format!("MathJSON head {head} is not supported")),
        },
    })
}

fn read_tree(store: &mut ExpressionStore, json: &Json) -> R<ExprId> {
    let first = match start(store, json)? {
        Start::Leaf(id) => return Ok(id),
        Start::Frame(f) => f,
    };
    let mut stack = vec![first];
    loop {
        store.ctx.tick(1)?;
        let top = stack.len() - 1;
        if stack[top].results.len() < stack[top].children.len() {
            let child = stack[top].children[stack[top].results.len()].clone();
            match start(store, &child)? {
                Start::Leaf(id) => stack[top].results.push(id),
                Start::Frame(f) => stack.push(f),
            }
            continue;
        }
        let frame = stack.pop().expect("a frame");
        let value = combine(store, &frame.head, &frame.results)?;
        match stack.last_mut() {
            None => return Ok(value),
            Some(parent) => parent.results.push(value),
        }
    }
}

fn guarded<T>(read: R<T>) -> ReadResult<T> {
    match read {
        Ok(v) => Ok(Ok(v)),
        Err(ReadErr::Fail(f)) => Ok(Err(f)),
        Err(ReadErr::Algebra(e)) if matches!(e.code, Code::Resource(_)) => Err(e),
        Err(ReadErr::Algebra(e)) => Ok(Err(ReadFailure::Invalid(e.reason.to_string()))),
    }
}

/// Reads one expression.
pub fn read_expression(store: &mut ExpressionStore, json: &Json) -> ReadResult<ExprId> {
    guarded(read_tree(store, json))
}

/// A relation, a chain such as ["Less", a, b, c] (a < b and b < c), or ["And", …] of relations.
pub fn read_relations(store: &mut ExpressionStore, json: &Json) -> ReadResult<Vec<Relation>> {
    guarded(read_relations_inner(store, json))
}

fn read_relations_inner(store: &mut ExpressionStore, json: &Json) -> R<Vec<Relation>> {
    let mut out = Vec::new();
    let mut pending: std::collections::VecDeque<Json> = std::collections::VecDeque::from([json.clone()]);
    while let Some(item) = pending.pop_front() {
        store.ctx.tick(1)?;
        let list = match &item {
            o @ Json::Object(_) => match o.get("fn") {
                Some(f @ Json::Array(_)) => f.clone(),
                _ => item.clone(),
            },
            _ => item.clone(),
        };
        let items = match &list {
            Json::Array(items) if matches!(items.first(), Some(Json::String(_))) => items,
            _ => return invalid("expected a relation"),
        };
        let Json::String(head) = &items[0] else {
            return invalid("expected a relation");
        };
        if head == "And" {
            for x in items[1..].iter().rev() {
                pending.push_front(x.clone());
            }
            continue;
        }
        let Some(op) = relation_head(head) else {
            return if arity(head).is_some() || function_head(head).is_some() {
                invalid("expected a relation, got an expression")
            } else {
                unsupported(head.clone(), format!("relation {head} is not supported"))
            };
        };
        if items.len() < 3 {
            return invalid(format!("{head} needs at least two sides"));
        }
        let mut sides = Vec::new();
        for x in &items[1..] {
            sides.push(read_tree(store, x)?);
        }
        for i in 0..sides.len() - 1 {
            out.push(Relation {
                op,
                lhs: sides[i],
                rhs: sides[i + 1],
            });
        }
    }
    Ok(out)
}

/// `{ "fn": [...] }` unwrapped, as the reader accepts both forms.
fn unwrap_fn(item: &Json) -> &Json {
    match item.get("fn") {
        Some(f @ Json::Array(_)) => f,
        _ => item,
    }
}

/// A quantified variable: a name, `{ "sym": name }`, or `["Element", name, "RealNumbers"]`.
fn quantified_name(v: &Json) -> Option<&str> {
    fn name_of(x: &Json) -> Option<&str> {
        match x {
            Json::String(s) => Some(s),
            Json::Object(_) => x.get("sym").and_then(Json::as_str),
            _ => None,
        }
    }
    let v = unwrap_fn(v);
    match v {
        Json::String(s) => Some(s),
        Json::Object(_) => v.get("sym").and_then(Json::as_str),
        Json::Array(items)
            if items.len() == 3
                && items[0].as_str() == Some("Element")
                && (items[2].as_str() == Some("RealNumbers")
                    || (matches!(items[2], Json::Object(_))
                        && items[2].get("sym").and_then(Json::as_str) == Some("RealNumbers"))) =>
        {
            name_of(&items[1])
        }
        _ => None,
    }
}

fn read_formula_inner(store: &mut ExpressionStore, item: &Json) -> R<FormulaInput> {
    store.ctx.tick(1)?;
    let list = unwrap_fn(item);
    let items = match list {
        Json::Array(items) if matches!(items.first(), Some(Json::String(_))) => items,
        _ => return invalid("expected a relation"),
    };
    let Json::String(head) = &items[0] else {
        return invalid("expected a relation");
    };
    let args = &items[1..];
    match head.as_str() {
        "Delimiter" => {
            if args.len() == 1 {
                read_formula_inner(store, &args[0])
            } else {
                invalid("a parenthesized list")
            }
        }
        "And" | "Or" => {
            if args.is_empty() {
                return invalid(format!("{head} needs arguments"));
            }
            let mut read = Vec::with_capacity(args.len());
            for a in args {
                read.push(read_formula_inner(store, a)?);
            }
            Ok(if head == "And" {
                FormulaInput::And(read)
            } else {
                FormulaInput::Or(read)
            })
        }
        "Not" => {
            if args.len() == 1 {
                Ok(FormulaInput::Not(Box::new(read_formula_inner(store, &args[0])?)))
            } else {
                invalid("Not takes one formula")
            }
        }
        "ForAll" | "Exists" => {
            if args.len() != 2 {
                return invalid(format!("{head} needs a variable and a formula"));
            }
            let Some(name) = quantified_name(&args[0])
                .filter(|n| is_symbol_name(n))
                .map(str::to_string)
            else {
                return invalid(format!("{head} needs a variable name"));
            };
            let body = Box::new(read_formula_inner(store, &args[1])?);
            Ok(if head == "ForAll" {
                FormulaInput::Forall(name, body)
            } else {
                FormulaInput::Exists(name, body)
            })
        }
        _ => {
            let Some(op) = relation_head(head) else {
                return if arity(head).is_some() || function_head(head).is_some() {
                    invalid("expected a relation, got an expression")
                } else {
                    unsupported(head.clone(), format!("relation {head} is not supported"))
                };
            };
            if args.len() < 2 {
                return invalid(format!("{head} needs at least two sides"));
            }
            let mut sides = Vec::with_capacity(args.len());
            for x in args {
                sides.push(read_tree(store, x)?);
            }
            let mut rels: Vec<FormulaInput> = sides
                .windows(2)
                .map(|w| {
                    FormulaInput::Rel(Relation {
                        op,
                        lhs: w[0],
                        rhs: w[1],
                    })
                })
                .collect();
            Ok(if rels.len() == 1 {
                rels.remove(0)
            } else {
                FormulaInput::And(rels)
            })
        }
    }
}

/// A row's formula (EQUATION-SEMIALGEBRAIC1): relations and chains under ["And", …], ["Or", …], ["Not", f],
/// ["ForAll", x, f] and ["Exists", x, f], parentheses (["Delimiter", f]) dropped. A quantified variable may be
/// written x or ["Element", x, "RealNumbers"]. ¬ applies to a formula, never to an expression.
pub fn read_formula(store: &mut ExpressionStore, json: &Json) -> ReadResult<FormulaInput> {
    guarded(read_formula_inner(store, json))
}

// ---- writer ----

/// An integer as MathJSON: a number in the safe range, `{"num": "…"}` beyond it.
pub fn integer_json(n: &BigInt) -> Json {
    let limit = BigInt::from(9_007_199_254_740_991_i64);
    if n.abs() <= limit {
        Json::Number(n.to_i64().unwrap_or(0) as f64)
    } else {
        Json::Object(vec![("num".to_string(), Json::str(n.to_string()))])
    }
}

/// A rational as MathJSON: an integer, or ["Rational", n, d].
pub fn rational_json(r: &Rational) -> Json {
    if r.den.is_one() {
        integer_json(&r.num)
    } else {
        Json::Array(vec![Json::str("Rational"), integer_json(&r.num), integer_json(&r.den)])
    }
}

fn head(name: &str, mut args: Vec<Json>) -> Json {
    args.insert(0, Json::str(name));
    Json::Array(args)
}

/// Writes an expression as MathJSON.
pub fn write_expression(store: &mut ExpressionStore, id: ExprId) -> Res<Json> {
    let mut out: std::collections::BTreeMap<ExprId, Json> = std::collections::BTreeMap::new();
    for n in store.postorder(&[id])? {
        let node = store.node(n).clone();
        let get = |out: &std::collections::BTreeMap<ExprId, Json>, c: &ExprId| out[c].clone();
        let json = match &node {
            Node::Number(v) => rational_json(v),
            Node::Symbol(name) => Json::str(name.clone()),
            Node::Constant(c) => Json::str(if c.name() == "pi" { "Pi" } else { "ImaginaryUnit" }),
            Node::Algebraic { poly, index, .. } => head(
                "RootOf",
                vec![
                    head("List", poly.iter().map(integer_json).collect()),
                    Json::Number(*index as f64),
                ],
            ),
            Node::Isolated { expr, lo, hi, .. } => {
                let inner = write_expression(store, *expr)?;
                head("IsolatedRoot", vec![inner, rational_json(lo), rational_json(hi)])
            }
            Node::IsolatedPoint { system, bounds, index } => {
                let mut eqs = Vec::new();
                for e in system {
                    eqs.push(write_expression(store, *e)?);
                }
                let boxes = bounds
                    .iter()
                    .map(|b| head("List", vec![rational_json(&b.lo), rational_json(&b.hi)]))
                    .collect();
                head(
                    "IsolatedPoint",
                    vec![head("List", eqs), head("List", boxes), Json::Number(*index as f64)],
                )
            }
            Node::Add(args) => head("Add", args.iter().map(|a| get(&out, a)).collect()),
            Node::Mul(args) => head("Multiply", args.iter().map(|a| get(&out, a)).collect()),
            Node::Pow { base, exponent } => head("Power", vec![get(&out, base), get(&out, exponent)]),
            Node::Apply { func, arg } => match func {
                Func::Lambertw => head("LambertW", vec![get(&out, arg)]),
                Func::Lambertwm1 => head("LambertW", vec![get(&out, arg), Json::Number(-1.0)]),
                f => head(function_write(*f), vec![get(&out, arg)]),
            },
        };
        out.insert(n, json);
    }
    Ok(out.remove(&id).unwrap_or(Json::Null))
}

/// Writes a relation as MathJSON.
pub fn write_relation(store: &mut ExpressionStore, r: &Relation) -> Res<Json> {
    let lhs = write_expression(store, r.lhs)?;
    let rhs = write_expression(store, r.rhs)?;
    Ok(head(relation_write(r.op), vec![lhs, rhs]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::execution::Ctx;
    use rezanova_contract::json::parse;

    fn read(s: &mut ExpressionStore, text: &str) -> Result<ExprId, ReadFailure> {
        read_expression(s, &parse(text).unwrap()).unwrap()
    }

    #[test]
    fn reads_and_writes_round_trip() {
        let mut s = ExpressionStore::new(Ctx::unbounded());
        let e = read(&mut s, r#"["Add", ["Power", "x", 2], ["Multiply", -3, "x"], 2]"#).unwrap();
        let written = write_expression(&mut s, e).unwrap();
        assert!(written.to_text().starts_with(r#"["Add",2,"#));
        assert_eq!(read_expression(&mut s, &written).unwrap(), Ok(e));
        let d = read(&mut s, r#"{"num": "0.(3)"}"#).unwrap();
        assert_eq!(write_expression(&mut s, d).unwrap().to_text(), r#"["Rational",1,3]"#);
        let big = read(&mut s, r#"{"num": "1e30"}"#).unwrap();
        assert_eq!(
            write_expression(&mut s, big).unwrap().to_text(),
            r#"{"num":"1000000000000000000000000000000"}"#
        );
        assert_eq!(
            read(&mut s, r#"["Foo", 1]"#),
            Err(ReadFailure::Unsupported {
                head: "Foo".into(),
                reason: "MathJSON head Foo is not supported".into()
            })
        );
        assert_eq!(
            read(&mut s, r#"["Divide", 1]"#),
            Err(ReadFailure::Invalid("Divide expects 2 arguments, got 1".into()))
        );
    }

    #[test]
    fn reads_chains_and_conjunctions() {
        let mut s = ExpressionStore::new(Ctx::unbounded());
        let rels = read_relations(
            &mut s,
            &parse(r#"["And", ["Less", 0, "x", 1], ["Equal", "y", 2]]"#).unwrap(),
        )
        .unwrap()
        .unwrap();
        assert_eq!(rels.len(), 3);
        assert_eq!(rels[0].op, Op::Lt);
        assert_eq!(rels[2].op, Op::Eq);
    }
}
