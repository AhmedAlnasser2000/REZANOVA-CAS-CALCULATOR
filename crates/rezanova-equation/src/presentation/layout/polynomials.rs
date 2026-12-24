// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Names for the polynomials of an answer's roots (EQUATION-TIDY2 part 5). A polynomial that more than one row would
//! write out, and that is longer than [`NAMED_ABOVE`] characters, gets a name such as p₁: the rows say "the 2nd
//! smallest real root of p₁", and the answer ends with p₁(x) = …, once. One longer than [`FOLDED_ABOVE`] gets a name
//! wherever it stands, and the page folds it: its degree is shown, and its terms are drawn one by one on demand.
//!
//! Which polynomials get a name is known only when all rows are there, so a row about a root is held back
//! ([`Mention`]) and written at the end ([`Layout::write_mentions`]).

use std::collections::BTreeSet;

use rezanova_bigint::BigInt;
use rezanova_contract::json::{Json, utf16_len};
use rezanova_display::printer::equation::{EquationPrintOptions, print_equation_math};

use crate::stored_polynomials::{named_coefficients, term_json};

use super::{Layout, P, Role, Row, printed_name};

/// A polynomial that more than one row would write out gets a name when its text is longer than this.
const NAMED_ABOVE: usize = 40;
/// A polynomial whose text is longer than this is always named, and the page folds it.
const FOLDED_ABOVE: usize = 300;

/// What a row says about a root: words, the polynomial, and words after it.
pub(super) struct What {
    pub before: P,
    /// The polynomial's place in the answer's list and the variable it is written in there; `None` when the words
    /// hold everything.
    pub polynomial: Option<(usize, String)>,
    pub after: P,
}

impl What {
    pub fn words(p: P) -> What {
        What {
            before: p,
            polynomial: None,
            after: P::default(),
        }
    }
}

/// A row that names a polynomial of the list, held back until the names are given.
pub(super) struct Mention {
    row: usize,
    place: usize,
    variable: String,
    before: P,
    after: P,
}

/// Where a written row says the name of a polynomial: the page makes a link of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NameInRow {
    /// Which of the answer's named polynomials.
    pub polynomial: usize,
    /// Where the name begins and ends in the row's LaTeX, in UTF-16 units.
    pub span: (usize, usize),
}

/// One term of a named polynomial, in parts: the page writes the digits as text, which costs nothing and can wrap, and
/// draws only the power.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Term {
    /// Whether it is subtracted.
    pub negative: bool,
    /// The digits in front: empty when there are none, or when they do not stand directly before the rest.
    pub digits: String,
    /// The rest.
    pub rest: P,
}

/// A polynomial written once, at the end of the answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedPolynomial {
    /// p₁.
    pub name: P,
    /// p₁(x).
    pub head: P,
    /// Its degree.
    pub degree: usize,
    /// Whether the page folds it.
    pub folded: bool,
    /// Its terms by descending degree.
    pub terms: Vec<Term>,
}

impl NamedPolynomial {
    /// p₁(x) = x⁷ − 3x + 1.
    pub fn line(&self) -> P {
        let whole = joined(&self.terms);
        P::new(
            format!("{} = {}", self.head.latex, whole.latex),
            format!("{} = {}", self.head.text, whole.text),
        )
    }

    /// As the page reads it.
    pub fn to_json(&self) -> Json {
        Json::object(vec![
            ("name", Json::str(self.name.latex.clone())),
            ("nameText", Json::str(self.name.text.clone())),
            ("head", Json::str(self.head.latex.clone())),
            ("degree", Json::int(self.degree as i64)),
            ("folded", Json::Bool(self.folded)),
            ("terms", Json::Array(self.terms.iter().map(Term::to_json).collect())),
        ])
    }
}

impl Term {
    /// `[sign, digits, rest]`, the rest in LaTeX.
    fn to_json(&self) -> Json {
        Json::Array(vec![
            Json::str(if self.negative { "-" } else { "+" }),
            Json::str(self.digits.clone()),
            Json::str(self.rest.latex.clone()),
        ])
    }
}

/// A polynomial's terms by descending degree.
pub(super) fn terms(coefficients: &[BigInt], variable: &str) -> Vec<Term> {
    let options = EquationPrintOptions::default();
    let printed = |v: &Json| print_equation_math(v, &options).map(P::from).unwrap_or_default();
    let one = BigInt::from(1);
    let mut out = Vec::new();
    for (k, c) in coefficients.iter().enumerate().rev().filter(|(_, c)| !c.is_zero()) {
        let magnitude = c.abs();
        let whole = printed(&term_json(k, &magnitude, variable));
        let digits = if k > 0 && magnitude.is_one() {
            String::new()
        } else {
            magnitude.to_string()
        };
        let power = if k == 0 {
            P::default()
        } else {
            printed(&term_json(k, &one, variable))
        };
        // 3x: the digits stand directly before the power. Otherwise the term stays whole.
        let split =
            whole.latex == format!("{digits}{}", power.latex) && whole.text == format!("{digits}{}", power.text);
        out.push(Term {
            negative: c.is_negative(),
            digits: if split { digits } else { String::new() },
            rest: if split { power } else { whole },
        });
    }
    out
}

/// x⁷ − 3x + 1 from its terms.
fn joined(terms: &[Term]) -> P {
    let mut out = P::default();
    for (i, t) in terms.iter().enumerate() {
        let sign = match (i, t.negative) {
            (0, false) => "",
            (0, true) => "-",
            (_, false) => " + ",
            (_, true) => " - ",
        };
        for (whole, rest) in [(&mut out.latex, &t.rest.latex), (&mut out.text, &t.rest.text)] {
            whole.push_str(sign);
            whole.push_str(&t.digits);
            whole.push_str(rest);
        }
    }
    out
}

impl Layout<'_> {
    /// A row about a root: `prefix`, what is said, `suffix`.
    pub(super) fn push_what(&mut self, role: Role, depth: usize, prefix: &P, what: What, suffix: &P) {
        let join = |a: &P, b: &P| P::new(format!("{}{}", a.latex, b.latex), format!("{}{}", a.text, b.text));
        let before = join(prefix, &what.before);
        let after = join(&what.after, suffix);
        match what.polynomial {
            None => self.push(role, depth, join(&before, &after)),
            Some((place, variable)) => {
                self.mentions.push(Mention {
                    row: self.rows.len(),
                    place,
                    variable,
                    before,
                    after,
                });
                self.push(role, depth, P::default());
            }
        }
    }

    /// Writes the rows held back, now that it is known how often each polynomial is mentioned.
    pub(super) fn write_mentions(&mut self) {
        let mentions = std::mem::take(&mut self.mentions);
        let mut places: Vec<usize> = Vec::new();
        for m in &mentions {
            if !places.contains(&m.place) {
                places.push(m.place);
            }
        }
        let letter = self.name_letter();
        for place in places {
            let of: Vec<&Mention> = mentions.iter().filter(|m| m.place == place).collect();
            let coefficients = named_coefficients(self.primary(), place);
            let variable = self.variable_of(&of);
            let whole = terms(&coefficients, &variable);
            let length = joined(&whole).text.chars().count();
            if length > FOLDED_ABOVE || (length > NAMED_ABOVE && of.len() > 1) {
                let name = self.numbered(letter);
                self.taken.insert(name.clone());
                let name = printed_name(&name);
                let x = printed_name(&variable);
                let head = P::new(
                    format!("{}\\left({}\\right)", name.latex, x.latex),
                    format!("{}({})", name.text, x.text),
                );
                for m in of {
                    let start = utf16_len(&m.before.latex);
                    self.rows[m.row] = Row {
                        latex: format!("{}{}{}", m.before.latex, name.latex, m.after.latex),
                        text: format!("{}{}{}", m.before.text, name.text, m.after.text),
                        name: Some(NameInRow {
                            polynomial: self.polynomials.len(),
                            span: (start, start + utf16_len(&name.latex)),
                        }),
                        ..self.rows[m.row]
                    };
                }
                self.polynomials.push(NamedPolynomial {
                    name,
                    head,
                    degree: coefficients.len().saturating_sub(1),
                    folded: length > FOLDED_ABOVE,
                    terms: whole,
                });
            } else {
                for m in of {
                    // Written out in each row, in that row's own variable.
                    let own = joined(&terms(&coefficients, &m.variable));
                    let row = &mut self.rows[m.row];
                    row.latex = format!("{}{} = 0{}", m.before.latex, own.latex, m.after.latex);
                    row.text = format!("{}{} = 0{}", m.before.text, own.text, m.after.text);
                }
            }
        }
    }

    /// The variable of a named polynomial: the unknown that all its mentions are about, or a neutral letter when they
    /// are about several, or about a root's own symbol.
    fn variable_of(&self, mentions: &[&Mention]) -> String {
        let unknowns: BTreeSet<&str> = mentions.iter().map(|m| m.variable.as_str()).collect();
        match unknowns.first() {
            Some(x) if unknowns.len() == 1 && !self.binder.contains_key(&x.to_string()) => x.to_string(),
            _ => ["t", "s", "u", "v", "w", "z"]
                .into_iter()
                .find(|c| !self.is_taken(c))
                .map_or_else(|| self.numbered("t"), str::to_string),
        }
    }

    fn is_taken(&self, name: &str) -> bool {
        self.taken.contains(name) || self.whole.contains(name)
    }

    /// `letter` with the first number that makes a new name.
    fn numbered(&self, letter: &str) -> String {
        (1..)
            .map(|i| format!("{letter}_{i}"))
            .find(|n| !self.is_taken(n))
            .unwrap_or_default()
    }

    /// The letter of the polynomials' names: p, or the next of q, P and Q when the answer has names with that letter.
    fn name_letter(&self) -> &'static str {
        let has = |letter: &str| {
            self.taken.iter().chain(&self.whole).any(|name| {
                name.strip_prefix(letter)
                    .is_some_and(|rest| rest.is_empty() || rest.starts_with(|c: char| c == '_' || c.is_ascii_digit()))
            })
        };
        ["p", "q", "P", "Q"].into_iter().find(|l| !has(l)).unwrap_or("p")
    }
}

#[cfg(test)]
#[path = "polynomials_tests.rs"]
mod tests;
