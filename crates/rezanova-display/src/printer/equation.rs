// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Visible LaTeX and plain text for Equation math (port of `src/lib/display/printer/equation.ts`,
//! EQUATION-PRESENTATION1 part B; TIDY1's layout identities).
//!
//! A deterministic, precedence-aware structural printer over the Equation math grammar. It changes no value: the
//! layout identities it applies are ring identities (a −1 distributed over a sum, or into the lone sum of a
//! fraction's numerator, a positive term moved to the front, factors with negative integer exponents moved under a
//! fraction bar, q^(1/n) shown as a root) and, for relations, multiplying both sides by a nonzero rational.
//!
//! The port keeps TypeScript's call structure, so its depth guard and its failures are the same: anything TypeScript
//! throws on (an unknown head, a malformed integer, a division by zero) makes the public functions return `None`, as
//! TypeScript's `try`/`catch` returns `undefined`. A missing argument is read as `null`, which every function here
//! treats as JavaScript treats `undefined`. Printing is pure, so a fragment printed twice in TypeScript (a sum's first
//! and last terms) is printed once here.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use rezanova_bigint::BigInt;
use rezanova_contract::json::{Json, MAX_SAFE_INTEGER, utf16_len};
use rezanova_contract::limits::CANONICAL_RESULT_MAX_DEPTH;

use super::order;
use crate::js::{bigint_from_string, bigint_to_number, locale_compare};

/// How to print (`EquationPrintOptions`).
#[derive(Clone, Debug, Default)]
pub struct EquationPrintOptions {
    /// Display names for bound symbols (`r_1` → r₁ is the default for `r_<n>`).
    pub names: HashMap<String, PrintedEquationMath>,
    /// Order the terms of a sum by descending degree in this variable: the definition of a root, set equal to 0 by the
    /// caller, so a minus in front of every term is left out.
    pub descending_in: Option<String>,
    /// Symbols that stand for numbers (root binders), for relation layout.
    pub constants: HashSet<String>,
    /// Relation layout: a sum against 0 with one of these symbols as a lone term, alone or times a rational, and
    /// nowhere else, reads as that symbol against the rest; the last listed symbol is preferred.
    pub isolate: Vec<String>,
    /// The whole numbers of families of solutions, such as k in π/4 + 2πk.
    pub whole: HashSet<String>,
    /// Whether what is printed is a value of an unknown: in its outermost sum −b + √D keeps the order of −b − √D.
    pub value: bool,
}

/// Printed math: LaTeX and plain text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrintedEquationMath {
    /// The LaTeX.
    pub latex: String,
    /// The plain text.
    pub text: String,
}

/// A relation's operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelationOperator {
    /// `=`.
    Eq,
    /// `≠`.
    Ne,
    /// `>`.
    Gt,
    /// `≥`.
    Ge,
    /// `<`.
    Lt,
    /// `≤`.
    Le,
}

impl RelationOperator {
    /// The LaTeX and the plain-text symbol (`RELATION`).
    pub fn symbols(self) -> (&'static str, &'static str) {
        match self {
            RelationOperator::Eq => ("=", "="),
            RelationOperator::Ne => ("\\ne", "≠"),
            RelationOperator::Gt => (">", ">"),
            RelationOperator::Ge => ("\\ge", "≥"),
            RelationOperator::Lt => ("<", "<"),
            RelationOperator::Le => ("\\le", "≤"),
        }
    }

    /// The operator with its sides swapped (`FLIP`).
    pub fn flip(self) -> RelationOperator {
        match self {
            RelationOperator::Gt => RelationOperator::Lt,
            RelationOperator::Ge => RelationOperator::Le,
            RelationOperator::Lt => RelationOperator::Gt,
            RelationOperator::Le => RelationOperator::Ge,
            o => o,
        }
    }

    /// TypeScript's name for the operator.
    pub fn name(self) -> &'static str {
        match self {
            RelationOperator::Eq => "eq",
            RelationOperator::Ne => "ne",
            RelationOperator::Gt => "gt",
            RelationOperator::Ge => "ge",
            RelationOperator::Lt => "lt",
            RelationOperator::Le => "le",
        }
    }
}

/// A relation laid out for reading.
#[derive(Clone, Debug, PartialEq)]
pub struct PrintedRelation {
    /// The whole relation in LaTeX.
    pub latex: String,
    /// The whole relation in plain text.
    pub text: String,
    /// The left side.
    pub left: PrintedEquationMath,
    /// The operator after layout.
    pub op: RelationOperator,
    /// The right side.
    pub right: PrintedEquationMath,
    /// The structure of the left side, for ordering and chaining (never the printed text).
    pub left_json: Json,
    /// The structure of the right side.
    pub right_json: Json,
}

/// A value printed as sign and magnitude, from its structure.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrintedSigned {
    /// Whether it reads as negative.
    pub negative: bool,
    /// Its magnitude.
    pub magnitude: PrintedEquationMath,
}

/// TypeScript threw: the public functions return `None`.
pub(super) struct Fail;
pub(super) type R<T> = Result<T, Fail>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Starts {
    Digit,
    Letter,
    Other,
}

/// A printed fragment, with the structural facts its neighbours need (never read back from its text).
#[derive(Clone, Debug)]
struct Out {
    latex: String,
    text: String,
    prec: u8,
    starts: Starts,
    ends_word: bool,
}

const SUM: u8 = 1;
const PRODUCT: u8 = 2;
const POWER: u8 = 4;
const ATOM: u8 = 5;
const SUBSCRIPT: [&str; 10] = ["₀", "₁", "₂", "₃", "₄", "₅", "₆", "₇", "₈", "₉"];

fn atom(latex: impl Into<String>, text: impl Into<String>, starts: Starts, ends_word: bool) -> Out {
    Out {
        latex: latex.into(),
        text: text.into(),
        prec: ATOM,
        starts,
        ends_word,
    }
}

fn function(head: &str) -> Option<(&'static str, &'static str)> {
    Some(match head {
        "Ln" => ("\\ln", "ln"),
        "Sin" => ("\\sin", "sin"),
        "Cos" => ("\\cos", "cos"),
        "Tan" => ("\\tan", "tan"),
        "Arcsin" => ("\\arcsin", "arcsin"),
        "Arccos" => ("\\arccos", "arccos"),
        "Arctan" => ("\\arctan", "arctan"),
        _ => return None,
    })
}

fn paren_latex(o: &Out, wrap: bool) -> String {
    if wrap {
        format!("\\left({}\\right)", o.latex)
    } else {
        o.latex.clone()
    }
}

fn paren_text(o: &Out, wrap: bool) -> String {
    if wrap { format!("({})", o.text) } else { o.text.clone() }
}

/// The head of a call (`["Add", …]` → `Add`).
pub fn head(v: &Json) -> Option<&str> {
    match v {
        Json::Array(items) => items.first().and_then(Json::as_str),
        _ => None,
    }
}

/// A call's arguments (an array's elements after the first).
pub fn args(v: &Json) -> &[Json] {
    match v {
        Json::Array(items) if !items.is_empty() => &items[1..],
        _ => &[],
    }
}

fn arg(v: &Json, i: usize) -> Json {
    args(v).get(i).cloned().unwrap_or(Json::Null)
}

fn call(name: &str, rest: impl IntoIterator<Item = Json>) -> Json {
    let mut items = vec![Json::str(name)];
    items.extend(rest);
    Json::Array(items)
}

fn num(n: &BigInt) -> Json {
    Json::object(vec![("num", Json::str(n.to_string_decimal()))])
}

/// Whether `v` is written with a root sign in both outputs: a square or a cube root (432^(1/6) is not, as text).
fn is_root(v: &Json) -> bool {
    head(v) == Some("Sqrt")
        || head(v) == Some("Power")
            && rational_of(&arg(v, 1))
                .ok()
                .flatten()
                .is_some_and(|(p, q)| p == big(1) && (q == big(2) || q == big(3)))
}

fn is_symbol(v: &Json, x: &str) -> bool {
    v.as_str() == Some(x)
}

fn big(n: i64) -> BigInt {
    BigInt::from(n)
}

/// `integerOf`: a safe integer, or a `{ num }` record read by `BigInt(num)`.
fn integer_of(v: &Json) -> R<Option<BigInt>> {
    match v {
        Json::Number(x) if x.fract() == 0.0 && x.abs() <= MAX_SAFE_INTEGER => Ok(Some(big(*x as i64))),
        Json::Object(_) => match v.get("num") {
            Some(Json::String(s)) => bigint_from_string(s).map(Some).ok_or(Fail),
            _ => Ok(None),
        },
        _ => Ok(None),
    }
}

/// `rationalOf`: an integer or a `Rational` of two integers, with a positive denominator.
pub(super) fn rational_of(v: &Json) -> R<Option<(BigInt, BigInt)>> {
    if let Some(n) = integer_of(v)? {
        return Ok(Some((n, big(1))));
    }
    if head(v) == Some("Rational") {
        let mut read = Vec::new();
        for a in args(v) {
            read.push(integer_of(a)?);
        }
        if let (Some(Some(p)), Some(Some(q))) = (read.first(), read.get(1)) {
            return Ok(Some(if q.is_negative() {
                (-p.clone(), -q.clone())
            } else {
                (p.clone(), q.clone())
            }));
        }
    }
    Ok(None)
}

#[derive(Clone, Debug)]
struct Signed {
    negative: bool,
    body: Json,
}

/// The factors of nested products, in order.
fn flatten_product(v: &Json, out: &mut Vec<Json>) {
    if head(v) == Some("Multiply") {
        for a in args(v) {
            flatten_product(a, out);
        }
    } else {
        out.push(v.clone());
    }
}

/// A divisor's factors, each on its own: X/(2πL), not X/(2(πL)). A product with a number in it stays whole.
fn below(v: &Json, down: &mut Vec<Json>) -> R<()> {
    let mut factors = Vec::new();
    flatten_product(v, &mut factors);
    for f in &factors {
        if rational_of(f)?.is_some() || head(f) == Some("Divide") {
            down.push(v.clone());
            return Ok(());
        }
    }
    down.extend(factors);
    Ok(())
}

/// `occurs`: `x` anywhere in the value, heads included.
fn occurs(v: &Json, x: &str) -> bool {
    is_symbol(v, x) || v.as_array().is_some_and(|items| items.iter().any(|w| occurs(w, x)))
}

struct Printer<'a> {
    options: &'a EquationPrintOptions,
}

impl Printer<'_> {
    fn symbol(&self, name: &str) -> Out {
        if let Some(given) = self.options.names.get(name) {
            return atom(given.latex.clone(), given.text.clone(), Starts::Other, false);
        }
        match name {
            "Pi" => return atom("\\pi", "π", Starts::Other, true),
            "ExponentialE" => return atom("e", "e", Starts::Letter, false),
            "ImaginaryUnit" => return atom("i", "i", Starts::Letter, false),
            _ => {}
        }
        if let Some((letters, digits)) = name.split_once('_')
            && !letters.is_empty()
            && letters.bytes().all(|b| b.is_ascii_alphabetic())
            && !digits.is_empty()
            && digits.bytes().all(|b| b.is_ascii_digit())
        {
            let sub: String = digits.bytes().map(|d| SUBSCRIPT[(d - b'0') as usize]).collect();
            return atom(
                format!("{letters}_{{{digits}}}"),
                format!("{letters}{sub}"),
                Starts::Letter,
                false,
            );
        }
        if utf16_len(name) == 1 {
            atom(name, name, Starts::Letter, false)
        } else {
            atom(format!("\\mathrm{{{name}}}"), name, Starts::Other, false)
        }
    }

    /// Split a value into sign and magnitude, structurally.
    fn signed(&self, v: &Json) -> R<Signed> {
        if let Some(n) = integer_of(v)? {
            return Ok(if n.is_negative() {
                Signed {
                    negative: true,
                    body: num(&-n),
                }
            } else {
                Signed {
                    negative: false,
                    body: v.clone(),
                }
            });
        }
        let h = head(v);
        if h == Some("Rational")
            && let Some((p, q)) = rational_of(v)?
            && p.is_negative()
        {
            return Ok(Signed {
                negative: true,
                body: call("Rational", [num(&-p), num(&q)]),
            });
        }
        if h == Some("Negate") {
            let inner = self.signed(&arg(v, 0))?;
            return Ok(Signed {
                negative: !inner.negative,
                body: inner.body,
            });
        }
        if h == Some("Multiply") {
            let first = self.signed(&arg(v, 0))?;
            if first.negative {
                let tail = args(v).get(1..).unwrap_or(&[]);
                let mut rest: Vec<Json> = Vec::new();
                if integer_of(&first.body)? != Some(big(1)) {
                    rest.push(first.body);
                }
                rest.extend(tail.iter().cloned());
                let body = if rest.len() == 1 {
                    rest.pop().unwrap_or(Json::Null)
                } else {
                    call("Multiply", rest)
                };
                return Ok(Signed { negative: true, body });
            }
        }
        Ok(Signed {
            negative: false,
            body: v.clone(),
        })
    }

    /// The terms of a sum, with −1 distributed over inner sums.
    fn terms(&self, v: &Json) -> R<Vec<Signed>> {
        let mut out = Vec::new();
        self.visit_terms(v, false, &mut out)?;
        Ok(out)
    }

    fn visit_terms(&self, t: &Json, flip: bool, out: &mut Vec<Signed>) -> R<()> {
        if head(t) == Some("Add") {
            for x in args(t) {
                self.visit_terms(x, flip, out)?;
            }
            return Ok(());
        }
        let s = self.signed(t)?;
        if head(&s.body) == Some("Add") {
            for x in args(&s.body) {
                self.visit_terms(x, flip != s.negative, out)?;
            }
            return Ok(());
        }
        out.push(Signed {
            negative: s.negative != flip,
            body: s.body,
        });
        Ok(())
    }

    /// Factor order: constants (π, e) first, then symbols and their powers alphabetically, then the rest in one order of
    /// its own, then i, and after it a root: i√3, since √3i could be read as √(3i).
    fn ordered(&self, factors: Vec<Json>, depth: usize, outer: bool) -> R<Vec<Out>> {
        let turned = factors.iter().any(|f| f.as_str() == Some("ImaginaryUnit"));
        let rank = |f: &Json, text: &str| -> (u8, u8, String) {
            if turned && is_root(f) {
                return (4, 0, String::new());
            }
            let base = if head(f) == Some("Power") { arg(f, 0) } else { f.clone() };
            match base.as_str() {
                Some(s @ ("Pi" | "ExponentialE")) => (0, 0, s.to_string()),
                Some("ImaginaryUnit") => (3, 0, String::new()),
                Some(s) => (1, 0, s.to_string()),
                None => {
                    let (place, text) = order::factor(f, text);
                    (2, place, text)
                }
            }
        };
        let mut keyed = Vec::with_capacity(factors.len());
        for f in factors {
            let printed = self.print_as(&f, depth + 1, outer)?;
            keyed.push((rank(&f, &printed.text), printed));
        }
        keyed.sort_by(|(a, _), (b, _)| {
            (a.0, a.1).cmp(&(b.0, b.1)).then_with(|| match a.0 {
                1 => locale_compare(&a.2, &b.2),
                2 => order::natural(&a.2, &b.2),
                _ => Ordering::Equal,
            })
        });
        Ok(keyed.into_iter().map(|(_, o)| o).collect())
    }

    fn constant(&self, v: &Json) -> bool {
        let mut pending = vec![v];
        while let Some(x) = pending.pop() {
            if let Some(s) = x.as_str()
                && !matches!(s, "Pi" | "ExponentialE" | "ImaginaryUnit")
                && !self.options.constants.contains(s)
            {
                return false;
            }
            if let Json::Array(items) = x {
                pending.extend(items.iter().skip(1));
            }
        }
        true
    }

    fn degree(&self, v: &Json, x: &str) -> R<f64> {
        if is_symbol(v, x) {
            return Ok(1.0);
        }
        let h = head(v);
        if h == Some("Power") && is_symbol(&arg(v, 0), x) {
            return Ok(integer_of(&arg(v, 1))?.map_or(0.0, |n| bigint_to_number(&n)));
        }
        if matches!(h, Some("Multiply" | "Negate")) {
            let mut d = 0.0;
            for t in args(v) {
                d += self.degree(t, x)?;
            }
            return Ok(d);
        }
        Ok(0.0)
    }

    /// The terms of a sum in the order of [`order`]; `outer` where it is the outermost sum of a value.
    fn sum(&self, v: &Json, depth: usize, outer: bool) -> R<Out> {
        let mut keyed = Vec::new();
        for t in self.terms(v)? {
            let printed = self.print(&t.body, depth + 1)?;
            let power = match &self.options.descending_in {
                Some(x) => self.degree(&t.body, x)?,
                None => 0.0,
            };
            let key = order::key(&t.body, &printed.text, &self.options.whole);
            keyed.push((power, key, t, printed));
        }
        keyed.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| order::compare(&a.1, &b.1)));
        // −1 + e is shown e − 1; a power of the variable of a definition stays first.
        if keyed
            .first()
            .is_some_and(|(power, _, t, _)| t.negative && *power == 0.0)
            && let Some(k) = keyed
                .iter()
                .position(|(_, key, t, _)| !t.negative && !(outer && key.keeps))
        {
            let term = keyed.remove(k);
            keyed.insert(0, term);
        }
        let (ts, printed): (Vec<Signed>, Vec<Out>) = keyed.into_iter().map(|(_, _, t, o)| (t, o)).unzip();
        let mut latex = String::new();
        let mut text = String::new();
        for (i, (t, b)) in ts.iter().zip(&printed).enumerate() {
            let wrap = b.prec <= SUM;
            let (bl, bt) = (paren_latex(b, wrap), paren_text(b, wrap));
            if i == 0 {
                let sign = if t.negative { "-" } else { "" };
                latex = format!("{sign}{bl}");
                text = format!("{sign}{bt}");
            } else {
                let sign = if t.negative { " - " } else { " + " };
                latex.push_str(sign);
                latex.push_str(&bl);
                text.push_str(sign);
                text.push_str(&bt);
            }
        }
        let (Some(first), Some(last)) = (printed.first(), printed.last()) else {
            return Err(Fail);
        };
        let prec = if ts.len() > 1 {
            SUM
        } else if ts[0].negative {
            PRODUCT
        } else {
            first.prec
        };
        Ok(Out {
            latex,
            text,
            prec,
            starts: if ts[0].negative || first.prec <= SUM {
                Starts::Other
            } else {
                first.starts
            },
            ends_word: last.prec > SUM && last.ends_word,
        })
    }

    /// −(1 − z)/2 as (z − 1)/2: a fraction whose whole numerator is one sum takes the −1 into that sum (TIDY1 step
    /// 1b), when that leaves fewer minus signs: the sum has no more positive terms than negative ones. In a value (`outer`)
    /// it also does where the sum holds one half of a pair: −(1 + √5)/2 as (−1 − √5)/2, beside (−1 + √5)/2.
    fn negated_fraction(&self, body: &Json, outer: bool) -> R<Option<Json>> {
        let mut flat = Vec::new();
        flatten_product(body, &mut flat);
        let (mut sums, mut others, mut below) = (0, 0, false);
        for f in &flat {
            if let Some((_, q)) = rational_of(f)? {
                below |= q != big(1);
                continue;
            }
            let e = if head(f) == Some("Power") {
                integer_of(&arg(f, 1))?
            } else {
                None
            };
            if e.is_some_and(|e| e.is_negative()) {
                below = true;
                continue;
            }
            if head(f) == Some("Add") {
                sums += 1;
            } else {
                others += 1;
            }
        }
        if sums != 1 || others != 0 || !below {
            return Ok(None);
        }
        let Some(add) = flat.iter().find(|f| head(f) == Some("Add")) else {
            return Ok(None);
        };
        let ts = self.terms(add)?;
        let paired = outer && ts.iter().any(|t| order::key(&t.body, "", &self.options.whole).keeps);
        if !paired && ts.iter().filter(|t| !t.negative).count() > ts.iter().filter(|t| t.negative).count() {
            return Ok(None);
        }
        let flipped = call(
            "Add",
            ts.iter().map(|t| {
                if t.negative {
                    t.body.clone()
                } else {
                    call("Negate", [t.body.clone()])
                }
            }),
        );
        Ok(Some(call(
            "Multiply",
            flat.iter().map(|f| {
                if head(f) == Some("Add") {
                    flipped.clone()
                } else {
                    f.clone()
                }
            }),
        )))
    }

    fn join(&self, factors: Vec<Json>, coefficient: &BigInt, depth: usize, outer: bool) -> R<Out> {
        // (−b + √D)/(2a): a numerator that is one sum is the outermost one.
        let outer = outer && factors.len() == 1 && *coefficient == big(1);
        let parts = self.ordered(factors, depth, outer)?;
        let mut items = Vec::new();
        if *coefficient != big(1) || parts.is_empty() {
            let c = coefficient.to_string_decimal();
            items.push(atom(c.clone(), c, Starts::Digit, false));
        }
        items.extend(parts);
        if items.len() == 1 {
            return Ok(items.remove(0));
        }
        let (mut latex, mut text, mut previous_ends_word) = (String::new(), String::new(), false);
        for (i, p) in items.iter().enumerate() {
            let wrap = p.prec <= SUM || (i > 0 && p.prec == PRODUCT);
            let (pl, pt) = (paren_latex(p, wrap), paren_text(p, wrap));
            // Juxtaposed digits need a dot (2·3^x); a control word followed by a letter needs a space (\pi k).
            let digit_next = !wrap && p.starts == Starts::Digit;
            let spaced = previous_ends_word && !wrap && p.starts == Starts::Letter;
            if i == 0 {
                latex.push_str(&pl);
                text.push_str(&pt);
            } else if digit_next {
                latex.push_str(&format!("\\cdot {pl}"));
                text.push_str(&format!("·{pt}"));
            } else {
                if spaced {
                    latex.push(' ');
                }
                latex.push_str(&pl);
                text.push_str(&pt);
            }
            previous_ends_word = !wrap && p.ends_word;
        }
        let (head0, last) = (&items[0], &items[items.len() - 1]);
        Ok(Out {
            latex,
            text,
            prec: PRODUCT,
            starts: if head0.prec <= SUM { Starts::Other } else { head0.starts },
            ends_word: last.prec > PRODUCT && last.ends_word,
        })
    }

    fn product(&self, v: &Json, depth: usize, outer: bool) -> R<Out> {
        let s = self.signed(v)?;
        if s.negative {
            if let Some(flipped) = self.negated_fraction(&s.body, outer)? {
                return self.product(&flipped, depth, outer);
            }
            let b = self.print(&s.body, depth + 1)?;
            let wrap = b.prec <= SUM;
            return Ok(Out {
                latex: format!("-{}", paren_latex(&b, wrap)),
                text: format!("-{}", paren_text(&b, wrap)),
                prec: PRODUCT,
                starts: Starts::Other,
                ends_word: !wrap && b.ends_word,
            });
        }
        // Numerator and denominator factors; a rational coefficient splits across the bar.
        let mut flat = Vec::new();
        flatten_product(&s.body, &mut flat);
        let (mut cn, mut cd) = (big(1), big(1));
        let (mut up, mut down) = (Vec::new(), Vec::new());
        for f in flat {
            if let Some((p, q)) = rational_of(&f)? {
                cn = cn * p;
                cd = cd * q;
                continue;
            }
            if head(&f) == Some("Power")
                && let Some(e) = integer_of(&arg(&f, 1))?
                && e.is_negative()
            {
                if e == big(-1) {
                    below(&arg(&f, 0), &mut down)?;
                } else {
                    down.push(call("Power", [arg(&f, 0), num(&-e)]));
                }
                continue;
            }
            if head(&f) == Some("Divide") {
                up.push(arg(&f, 0));
                below(&arg(&f, 1), &mut down)?;
                continue;
            }
            up.push(f);
        }
        // (6 − 2√2)/14 reads (3 − √2)/7: a common integer factor of a lone sum and the denominator cancels.
        if cd > big(1) && up.len() == 1 && head(&up[0]) == Some("Add") {
            let ts = self.terms(&up[0])?;
            let coefficient = |t: &Json| -> R<BigInt> {
                if let Some(n) = integer_of(t)? {
                    return Ok(n);
                }
                let r = if head(t) == Some("Multiply") {
                    integer_of(&arg(t, 0))?
                } else {
                    None
                };
                Ok(r.unwrap_or_else(|| big(1)))
            };
            let mut g = big(0);
            for t in &ts {
                g = g.gcd(&coefficient(&t.body)?);
            }
            let h = g.gcd(&cd);
            if h > big(1) {
                let mut divided = Vec::with_capacity(ts.len());
                for t in &ts {
                    let body = match integer_of(&t.body)? {
                        Some(n) => num(&(n / &h)),
                        None => {
                            let rest: Vec<Json> = args(&t.body).get(1..).unwrap_or(&[]).to_vec();
                            let c = integer_of(&arg(&t.body, 0))?.ok_or(Fail)? / &h;
                            if c == big(1) {
                                if rest.len() == 1 {
                                    rest[0].clone()
                                } else {
                                    call("Multiply", rest)
                                }
                            } else {
                                call("Multiply", std::iter::once(num(&c)).chain(rest))
                            }
                        }
                    };
                    divided.push(if t.negative { call("Negate", [body]) } else { body });
                }
                up[0] = call("Add", divided);
                cd = cd / &h;
            }
        }
        let numerator = self.join(up, &cn, depth, outer)?;
        if cd == big(1) && down.is_empty() {
            return Ok(numerator);
        }
        let denominator = self.join(down, &cd, depth, false)?;
        let tn = paren_text(&numerator, numerator.prec <= SUM);
        let td = paren_text(&denominator, denominator.prec < POWER);
        Ok(Out {
            latex: format!("\\frac{{{}}}{{{}}}", numerator.latex, denominator.latex),
            text: format!("{tn}/{td}"),
            prec: PRODUCT,
            starts: Starts::Other,
            ends_word: false,
        })
    }

    fn power(&self, base: &Json, exponent: &Json, depth: usize) -> R<Out> {
        let b = self.print(base, depth + 1)?;
        let r = rational_of(exponent)?;
        let bt = paren_text(&b, b.prec < ATOM);
        if let Some((p, q)) = &r {
            if p.is_negative() {
                // base^(−p/q) reads 1/base^(p/q), and 1/base only for −1 itself (fixed in both engines, user
                // 2026-12-08: x^(−1/2) was shown as 1/x).
                let inner = if *p == big(-1) && *q == big(1) {
                    base.clone()
                } else {
                    let magnitude = if *q == big(1) {
                        num(&-p.clone())
                    } else {
                        call("Rational", [num(&-p.clone()), num(q)])
                    };
                    call("Power", [base.clone(), magnitude])
                };
                return self.product(&call("Divide", [Json::int(1), inner]), depth, false);
            }
            if *p == big(1) && *q > big(1) {
                if *q == big(2) {
                    return Ok(atom(
                        format!("\\sqrt{{{}}}", b.latex),
                        format!("√{bt}"),
                        Starts::Other,
                        false,
                    ));
                }
                let t = if *q == big(3) {
                    format!("∛{bt}")
                } else if *q == big(4) {
                    format!("∜{bt}")
                } else {
                    format!("{bt}^(1/{q})")
                };
                return Ok(atom(format!("\\sqrt[{q}]{{{}}}", b.latex), t, Starts::Other, false));
            }
        }
        let e = self.print(exponent, depth + 1)?;
        let wrapped = b.prec < ATOM || self.signed(base)?.negative;
        Ok(Out {
            latex: format!("{}^{{{}}}", paren_latex(&b, wrapped), e.latex),
            text: format!("{bt}^{}", paren_text(&e, e.prec < ATOM)),
            prec: POWER,
            starts: if wrapped { Starts::Other } else { b.starts },
            ends_word: false,
        })
    }

    fn print(&self, v: &Json, depth: usize) -> R<Out> {
        self.print_as(v, depth, false)
    }

    /// `outer`: whether `v` is a whole value, or its numerator.
    fn print_as(&self, v: &Json, depth: usize, outer: bool) -> R<Out> {
        if depth > CANONICAL_RESULT_MAX_DEPTH * 4 {
            return Err(Fail);
        }
        if let Some(n) = integer_of(v)? {
            return Ok(if n.is_negative() {
                let m = (-n).to_string_decimal();
                Out {
                    latex: format!("-{m}"),
                    text: format!("-{m}"),
                    prec: PRODUCT,
                    starts: Starts::Other,
                    ends_word: false,
                }
            } else {
                let s = n.to_string_decimal();
                atom(s.clone(), s, Starts::Digit, false)
            });
        }
        if let Some(name) = v.as_str() {
            return Ok(self.symbol(name));
        }
        let a0 = arg(v, 0);
        match head(v) {
            Some("Add") => self.sum(v, depth, outer),
            Some("Multiply" | "Negate") => {
                // −(1 − e) is a sum once the −1 is distributed.
                if self.terms(v)?.len() > 1 {
                    self.sum(v, depth, outer)
                } else {
                    self.product(v, depth, outer)
                }
            }
            Some("Divide") => self.product(
                &call("Multiply", [a0, call("Power", [arg(v, 1), Json::int(-1)])]),
                depth,
                outer,
            ),
            Some("Rational") => self.product(&call("Multiply", [v.clone()]), depth, outer),
            Some("Power") => self.power(&a0, &arg(v, 1), depth),
            Some("Sqrt") => self.power(&a0, &call("Rational", [Json::int(1), Json::int(2)]), depth),
            Some("Root") => match integer_of(&arg(v, 1))? {
                Some(k) => self.power(&a0, &call("Rational", [Json::int(1), num(&k)]), depth),
                None => self.power(&a0, &call("Divide", [Json::int(1), arg(v, 1)]), depth),
            },
            Some("Exp") => {
                if integer_of(&a0)? == Some(big(1)) {
                    return Ok(atom("e", "e", Starts::Letter, false));
                }
                let e = self.print(&a0, depth + 1)?;
                Ok(Out {
                    latex: format!("e^{{{}}}", e.latex),
                    text: format!("e^{}", paren_text(&e, e.prec < ATOM)),
                    prec: POWER,
                    starts: Starts::Letter,
                    ends_word: false,
                })
            }
            Some("Abs") => {
                let u = self.print(&a0, depth + 1)?;
                Ok(atom(
                    format!("\\left|{}\\right|", u.latex),
                    format!("|{}|", u.text),
                    Starts::Other,
                    false,
                ))
            }
            Some("Log") => {
                let u = self.print(&a0, depth + 1)?;
                let b = self.print(&arg(v, 1), depth + 1)?;
                Ok(atom(
                    format!("\\log_{{{}}}\\left({}\\right)", b.latex, u.latex),
                    format!("log_{}({})", paren_text(&b, b.prec < ATOM), u.text),
                    Starts::Other,
                    false,
                ))
            }
            Some("LambertW") => {
                let u = self.print(&a0, depth + 1)?;
                let lower = args(v).len() == 2;
                Ok(atom(
                    format!("W_{{{}}}\\left({}\\right)", if lower { "-1" } else { "0" }, u.latex),
                    format!("W{}({})", if lower { "₋₁" } else { "₀" }, u.text),
                    Starts::Other,
                    false,
                ))
            }
            h => {
                let (latex, text) = function(h.unwrap_or("")).ok_or(Fail)?;
                let u = self.print(&a0, depth + 1)?;
                Ok(atom(
                    format!("{latex}\\left({}\\right)", u.latex),
                    format!("{text}({})", u.text),
                    Starts::Other,
                    false,
                ))
            }
        }
    }
}

/// a ≤ V ≤ b from V ≥ a and V ≤ b (strictness kept), or `None` when they do not pair.
pub fn chain_relations(lower: &PrintedRelation, upper: &PrintedRelation) -> Option<PrintedEquationMath> {
    if lower.left_json.to_text() != upper.left_json.to_text()
        || !matches!(lower.op, RelationOperator::Gt | RelationOperator::Ge)
        || !matches!(upper.op, RelationOperator::Lt | RelationOperator::Le)
    {
        return None;
    }
    let (ll, lt) = lower.op.flip().symbols();
    let (ul, ut) = upper.op.symbols();
    Some(PrintedEquationMath {
        latex: format!(
            "{} {ll} {} {ul} {}",
            lower.right.latex, lower.left.latex, upper.right.latex
        ),
        text: format!(
            "{} {lt} {} {ut} {}",
            lower.right.text, lower.left.text, upper.right.text
        ),
    })
}

/// A rational coefficient of `x` in a term `r·x` with `r > 0`, or `None`.
fn coefficient_of(body: &Json, x: &str) -> R<Option<(BigInt, BigInt)>> {
    if is_symbol(body, x) {
        return Ok(Some((big(1), big(1))));
    }
    if head(body) != Some("Multiply") || args(body).len() != 2 {
        return Ok(None);
    }
    let (a, b) = (&args(body)[0], &args(body)[1]);
    let r = if is_symbol(b, x) {
        rational_of(a)?
    } else if is_symbol(a, x) {
        rational_of(b)?
    } else {
        None
    };
    Ok(r.filter(|(p, _)| *p > big(0)))
}

struct Lone {
    x: String,
    ts: Vec<Signed>,
    i: usize,
    r: (BigInt, BigInt),
}

fn relation(expr: &Json, op: RelationOperator, other: &Json, options: &EquationPrintOptions) -> R<PrintedRelation> {
    let pr = Printer { options };
    let zero = |v: &Json| -> R<bool> { Ok(integer_of(v)? == Some(big(0))) };
    let (mut lhs, mut rhs, mut o) = (expr.clone(), other.clone(), op);
    if zero(&lhs)? && !zero(&rhs)? {
        std::mem::swap(&mut lhs, &mut rhs);
        o = o.flip();
    }
    let mut lone: Option<Lone> = None;
    if zero(&rhs)? {
        // TypeScript maps every listed symbol (in reverse) before taking the first that applies.
        let mut found = Vec::new();
        for x in options.isolate.iter().rev() {
            let ts = pr.terms(&lhs)?;
            let mut i = None;
            for (j, t) in ts.iter().enumerate() {
                if coefficient_of(&t.body, x)?.is_some() {
                    i = Some(j);
                    break;
                }
            }
            let candidate = match i {
                Some(i) if ts.len() > 1 && ts.iter().enumerate().all(|(j, t)| j == i || !occurs(&t.body, x)) => {
                    let r = coefficient_of(&ts[i].body, x)?.ok_or(Fail)?;
                    Some(Lone { x: x.clone(), ts, i, r })
                }
                _ => None,
            };
            found.push(candidate);
        }
        lone = found.into_iter().flatten().next();
    }
    if let Some(lone) = lone {
        // σ·r·x + rest op 0  ⇔  x op −rest/r (σ = +)  or  x flip(op) rest/r (σ = −), with r > 0 (TIDY1 step 3).
        let (p, q) = &lone.r;
        let divided = |t: &Signed| -> R<Json> {
            let whole = rational_of(&t.body)?;
            let lead = if head(&t.body) == Some("Multiply") {
                rational_of(&arg(&t.body, 0))?
            } else {
                None
            };
            let (cn, cd) = whole.clone().or(lead.clone()).unwrap_or((big(1), big(1)));
            let factors: Vec<Json> = if whole.is_some() {
                Vec::new()
            } else if lead.is_some() {
                args(&t.body).get(1..).unwrap_or(&[]).to_vec()
            } else {
                vec![t.body.clone()]
            };
            let (a, b) = (cn * q, cd * p);
            let g = a.gcd(&b);
            if g == big(0) {
                return Err(Fail);
            }
            let (n, d) = (a / &g, b / &g);
            let c = if d == big(1) {
                num(&n)
            } else {
                call("Rational", [num(&n), num(&d)])
            };
            let body = if factors.is_empty() {
                c
            } else if n == big(1) && d == big(1) {
                if factors.len() == 1 {
                    factors[0].clone()
                } else {
                    call("Multiply", factors)
                }
            } else {
                call("Multiply", std::iter::once(c).chain(factors))
            };
            Ok(if t.negative { call("Negate", [body]) } else { body })
        };
        let mut rest = Vec::new();
        for (j, t) in lone.ts.iter().enumerate() {
            if j != lone.i {
                rest.push(divided(t)?);
            }
        }
        let sum = if rest.len() == 1 {
            rest.remove(0)
        } else {
            call("Add", rest)
        };
        lhs = Json::str(lone.x.clone());
        if lone.ts[lone.i].negative {
            o = o.flip();
            rhs = sum;
        } else {
            rhs = call("Negate", [sum]);
        }
    } else if zero(&rhs)? {
        let ts = pr.terms(&lhs)?;
        let constants = ts.iter().filter(|t| pr.constant(&t.body)).count();
        if ts.len() == 1 && ts[0].negative {
            lhs = ts[0].body.clone();
            o = o.flip();
        } else if ts.len() == 2 && constants == 1 {
            let v = ts.iter().find(|t| !pr.constant(&t.body)).ok_or(Fail)?;
            let c = ts.iter().find(|t| pr.constant(&t.body)).ok_or(Fail)?;
            // σv·V + σc·C op 0  ⇔  V op −σc·C (σv = +)  or  V flip(op) σc·C (σv = −).
            lhs = v.body.clone();
            rhs = if v.negative == c.negative {
                call("Negate", [c.body.clone()])
            } else {
                c.body.clone()
            };
            if v.negative {
                o = o.flip();
                rhs = if c.negative {
                    call("Negate", [c.body.clone()])
                } else {
                    c.body.clone()
                };
            }
        } else if ts.len() > 1 && ts.iter().all(|t| t.negative) {
            // Every term negative (TIDY1 step 1c): −E op 0 reads E flip(op) 0.
            lhs = call("Add", ts.iter().map(|t| t.body.clone()));
            o = o.flip();
        }
    }
    let a = pr.print(&lhs, 0)?;
    let b = pr.print(&rhs, 0)?;
    let (sl, st) = o.symbols();
    Ok(PrintedRelation {
        latex: format!("{} {sl} {}", a.latex, b.latex),
        text: format!("{} {st} {}", a.text, b.text),
        left: PrintedEquationMath {
            latex: a.latex,
            text: a.text,
        },
        op: o,
        right: PrintedEquationMath {
            latex: b.latex,
            text: b.text,
        },
        left_json: lhs,
        right_json: rhs,
    })
}

/// A relation laid out for reading, by ring identities only: 0 moves to the right; E op 0 whose terms are all
/// negative flips to −E flip(op) 0; a variable term and a constant term are separated (1 − a ≥ 0 reads a ≤ 1).
/// `other` is the right side (TypeScript's default is 0).
pub fn print_relation(
    expr: &Json,
    op: RelationOperator,
    other: &Json,
    options: &EquationPrintOptions,
) -> Option<PrintedRelation> {
    relation(expr, op, other, options).ok()
}

/// Sign and magnitude of a value from its structure (a sum counts as positive), for "a + b" / "a − b" layout.
pub fn print_signed(value: &Json, options: &EquationPrintOptions) -> Option<PrintedSigned> {
    let pr = Printer { options };
    let run = || -> R<PrintedSigned> {
        let mut ts = pr.terms(value)?;
        let s = if ts.len() == 1 {
            ts.remove(0)
        } else {
            Signed {
                negative: false,
                body: value.clone(),
            }
        };
        let out = pr.print(&s.body, 0)?;
        Ok(PrintedSigned {
            negative: s.negative,
            magnitude: PrintedEquationMath {
                latex: out.latex,
                text: out.text,
            },
        })
    };
    run().ok()
}

/// Print Equation math; `None` when the value cannot be printed (the caller falls back).
pub fn print_equation_math(value: &Json, options: &EquationPrintOptions) -> Option<PrintedEquationMath> {
    let printer = Printer { options };
    // A definition is set equal to 0: −ln x − eˣ = 0 is ln x + eˣ = 0.
    let turned = options.descending_in.is_some() && printer.terms(value).ok()?.iter().all(|t| t.negative);
    let value = if turned {
        &call("Negate", [value.clone()])
    } else {
        value
    };
    let out = printer.print_as(value, 0, options.value).ok()?;
    Some(PrintedEquationMath {
        latex: out.latex,
        text: out.text,
    })
}

#[cfg(test)]
#[path = "equation_tests.rs"]
mod tests;
