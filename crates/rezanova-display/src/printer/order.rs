// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The order in which the terms of a sum are written (EQUATION-TIDY2). It depends only on the terms, never on the order
//! in which the store keeps them:
//! 1. letters, the highest power first and then by the alphabet: a² + 2ab + b² + 4c;
//! 2. functions of letters: x + eˣ;
//! 3. a number, and after it letters in a divisor: 1 + 1/a;
//! 4. π and e: 1 + π/6;
//! 5. functions of numbers: 2 + ln 5;
//! 6. roots: a + √(r² − b²), 3 + √2;
//! 7. what holds a whole number of a family: π/4 + 2πk;
//! 8. what holds i, a root of it last: −1 + 2i, ln 5 + 2πki.
//!
//! A positive term is then moved to the front where the first one has a minus: −a + 1 reads 1 − a. In the outermost sum
//! of a value, an even root, a whole number and i are not moved, so that the two answers of a pair read alike: −b + √D beside
//! −b − √D, and −π/2 + 2πk.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashSet};

use rezanova_contract::json::Json;

use super::equation::{args, head, rational_of};
use crate::js::{bigint_to_number, locale_compare};

/// The place of a term, from the first to the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    /// Letters, in powers and quotients.
    Letters,
    /// A function that holds a letter, or a power with one in its exponent.
    LetterFunction,
    /// A rational number.
    Number,
    /// Letters with a negative degree.
    Divisor,
    /// π, e and their powers.
    Constant,
    /// A function of numbers.
    Function,
    /// A root.
    Root,
    /// Holds a whole number of a family as a factor.
    Whole,
    /// Holds i as a factor.
    Imaginary,
    /// A root of a number that holds i.
    ImaginaryRoot,
}

/// What a term is made of.
#[derive(Clone, Debug, Default)]
struct Facts {
    /// i, not inside a root or a function.
    i: bool,
    /// A whole number of a family, not inside a power, a root or a function.
    whole: bool,
    /// A letter, not inside a root or a function.
    letters: bool,
    /// π or e.
    constant: bool,
    root: bool,
    letter_root: bool,
    /// A root with two values ±, such as √ and ∜.
    even_root: bool,
    /// A root that holds i.
    i_root: bool,
    function: bool,
    letter_function: bool,
    /// The degree in all letters together; of a sum, that of its highest term.
    degree: f64,
    /// The power of each letter that is a factor.
    powers: BTreeMap<String, f64>,
}

impl Facts {
    fn join(&mut self, o: &Facts) {
        self.i |= o.i;
        self.whole |= o.whole;
        self.letters |= o.letters;
        self.constant |= o.constant;
        self.root |= o.root;
        self.letter_root |= o.letter_root;
        self.even_root |= o.even_root;
        self.i_root |= o.i_root;
        self.function |= o.function;
        self.letter_function |= o.letter_function;
    }

    /// The degree and the powers of a product with oᵉ.
    fn multiply(&mut self, o: &Facts, e: f64) {
        self.degree += e * o.degree;
        for (x, n) in &o.powers {
            *self.powers.entry(x.clone()).or_insert(0.0) += e * n;
        }
    }

    fn any_letter(&self) -> bool {
        self.letters || self.letter_root || self.letter_function
    }
}

/// The place of a term and what tells it apart from others in the same place.
#[derive(Clone, Debug)]
pub struct Key {
    /// The place.
    pub place: Place,
    /// Whether the term keeps its place in a value, whatever the sign of the terms before it.
    pub keeps: bool,
    whole: bool,
    degree: f64,
    powers: Vec<(String, f64)>,
    text: String,
}

fn facts(v: &Json, whole: &HashSet<String>) -> Facts {
    let mut f = Facts::default();
    if let Some(name) = v.as_str() {
        match name {
            "ImaginaryUnit" => f.i = true,
            "Pi" | "ExponentialE" => f.constant = true,
            _ if whole.contains(name) => f.whole = true,
            _ => {
                f.letters = true;
                f.degree = 1.0;
                f.powers.insert(name.to_string(), 1.0);
            }
        }
        return f;
    }
    let list = args(v);
    match head(v) {
        None | Some("Rational") => {}
        Some("Add") => {
            for (n, a) in list.iter().enumerate() {
                let o = facts(a, whole);
                f.join(&o);
                f.degree = if n == 0 { o.degree } else { f.degree.max(o.degree) };
            }
        }
        Some(h @ ("Multiply" | "Negate" | "Divide")) => {
            for (n, a) in list.iter().enumerate() {
                let o = facts(a, whole);
                f.join(&o);
                f.multiply(&o, if h == "Divide" && n == 1 { -1.0 } else { 1.0 });
            }
        }
        Some(h @ ("Power" | "Sqrt" | "Root")) => {
            let null = Json::Null;
            let (base, exponent) = (list.first().unwrap_or(&null), list.get(1).unwrap_or(&null));
            let o = facts(base, whole);
            let power = (h == "Power").then(|| rational_of(exponent).ok().flatten());
            match power {
                Some(Some((p, q))) if q.to_i64() == Some(1) => {
                    f.join(&o);
                    f.multiply(&o, bigint_to_number(&p));
                    // (2 + 2πk)² is a function of k.
                    f.function |= f.whole;
                    f.whole = false;
                }
                // a^b, and eˣ where e is the base.
                Some(None) => {
                    f.function = true;
                    f.letter_function = o.any_letter() || facts(exponent, whole).any_letter();
                }
                other => {
                    let index = other.flatten().map(|(_, q)| q);
                    f.root = true;
                    f.letter_root = o.any_letter();
                    f.even_root = h == "Sqrt" || index.is_some_and(|q| q.is_even());
                    f.i_root = o.i || o.i_root;
                }
            }
        }
        Some(_) => {
            f.function = true;
            f.letter_function = list.iter().any(|a| facts(a, whole).any_letter());
        }
    }
    f
}

/// The key of a term without its sign, printed as `text`. `whole` holds the names of the whole numbers.
pub fn key(term: &Json, text: &str, whole: &HashSet<String>) -> Key {
    let f = facts(term, whole);
    let mut powers: Vec<(String, f64)> = f.powers.iter().map(|(x, e)| (x.clone(), *e)).collect();
    powers.retain(|(_, e)| *e != 0.0);
    powers.sort_by(|a, b| natural(&a.0, &b.0));
    let place = if f.i_root {
        Place::ImaginaryRoot
    } else if f.i {
        Place::Imaginary
    } else if f.whole {
        Place::Whole
    } else if f.letter_root {
        Place::Root
    } else if f.letter_function {
        Place::LetterFunction
    } else if f.letters {
        if f.degree < 0.0 { Place::Divisor } else { Place::Letters }
    } else if f.function {
        Place::Function
    } else if f.root {
        Place::Root
    } else if f.constant {
        Place::Constant
    } else {
        Place::Number
    };
    Key {
        place,
        keeps: match place {
            Place::Root => f.even_root,
            Place::Whole | Place::Imaginary | Place::ImaginaryRoot => true,
            _ => false,
        },
        whole: f.whole,
        degree: f.degree,
        powers,
        // 4ln(10) and ln(2) are compared as ln(10) and ln(2).
        text: text
            .trim_start_matches(|c: char| c.is_ascii_digit() || c == '·')
            .to_string(),
    }
}

/// The order of two terms.
pub fn compare(a: &Key, b: &Key) -> Ordering {
    a.place
        .cmp(&b.place)
        .then(a.whole.cmp(&b.whole))
        .then_with(|| b.degree.total_cmp(&a.degree))
        .then_with(|| by_powers(&a.powers, &b.powers))
        .then_with(|| natural(&a.text, &b.text))
}

/// a² before ab before b².
fn by_powers(a: &[(String, f64)], b: &[(String, f64)]) -> Ordering {
    for ((x, m), (y, n)) in a.iter().zip(b) {
        let o = natural(x, y).then_with(|| n.total_cmp(m));
        if o.is_ne() {
            return o;
        }
    }
    b.len().cmp(&a.len())
}

/// The place of a factor that is no letter, π, e or i: a root of a number, then sums, then the others, each by its text.
pub fn factor(f: &Json, text: &str) -> (u8, String) {
    let base = if head(f) == Some("Power") {
        args(f).first()
    } else {
        None
    };
    let known = facts(f, &HashSet::new());
    let place = if known.root && !known.letter_root {
        0
    } else if head(base.unwrap_or(f)) == Some("Add") && !known.root {
        1
    } else {
        2
    };
    (place, text.to_string())
}

/// Texts compared with their numbers as numbers: √2 before √10.
pub fn natural(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a, b);
    loop {
        let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
        let (m, n) = (digits(a), digits(b));
        if m > 0 && n > 0 {
            let (p, q) = (a[..m].trim_start_matches('0'), b[..n].trim_start_matches('0'));
            let o = p.len().cmp(&q.len()).then_with(|| p.cmp(q));
            if o.is_ne() {
                return o;
            }
            (a, b) = (&a[m..], &b[n..]);
            continue;
        }
        let (Some(x), Some(y)) = (a.chars().next(), b.chars().next()) else {
            return a.len().cmp(&b.len());
        };
        let o = locale_compare(x.encode_utf8(&mut [0; 4]), y.encode_utf8(&mut [0; 4]));
        if o.is_ne() {
            return o;
        }
        (a, b) = (&a[x.len_utf8()..], &b[y.len_utf8()..]);
    }
}
