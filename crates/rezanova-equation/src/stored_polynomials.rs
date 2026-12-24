// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! An answer's list of polynomials (EQUATION-TIDY2 part 5): each minimal polynomial with integer coefficients is
//! written once, and an algebraic root names the one it belongs to by its place in the list, from 0. Before, every
//! root carried its own copy, which was over 90 % of a large answer.
//!
//! The list is strict, so that an answer has one form only: the polynomials stand in the order in which the roots
//! first name them, each one once, and none is unused; a polynomial is the list of its coefficients as decimal text,
//! the constant term first, with degree at least 1 and a last coefficient that is not zero, and a number is written in
//! one way (no `+`, no leading zero, no `-0`). That a polynomial is minimal is proven by the reader, as before.

use std::collections::{BTreeMap, BTreeSet};

use rezanova_bigint::BigInt;
use rezanova_contract::json::Json;

use crate::core::execution::{Code, Ctx, EqError, Res};
use crate::core::representation::mathjson::integer_json;
use crate::core::representation::root_identity::polynomial_key;

/// The list of a document that is being written.
#[derive(Clone, Debug, Default)]
pub struct PolynomialList {
    stored: Vec<Json>,
    places: BTreeMap<String, usize>,
}

impl PolynomialList {
    /// The place of a polynomial, which is added when no root has named it yet.
    pub fn place(&mut self, coefficients: &[BigInt]) -> usize {
        let key = polynomial_key(coefficients);
        if let Some(&known) = self.places.get(&key) {
            return known;
        }
        let place = self.stored.len();
        self.stored.push(Json::Array(key.split(',').map(Json::str).collect()));
        self.places.insert(key, place);
        place
    }

    /// The list as the document stores it; `None` when no root names a polynomial.
    pub fn to_json(&self) -> Option<Json> {
        (!self.stored.is_empty()).then(|| Json::Array(self.stored.clone()))
    }
}

/// The term c·s^k as MathJSON.
pub fn term_json(k: usize, c: &BigInt, s: &str) -> Json {
    let power = match k {
        0 => return integer_json(c),
        1 => Json::str(s),
        _ => Json::Array(vec![Json::str("Power"), Json::str(s), Json::int(k as i64)]),
    };
    if c.is_one() {
        power
    } else {
        Json::Array(vec![Json::str("Multiply"), integer_json(c), power])
    }
}

/// The coefficients of a document's polynomial, for display: a document that the reader has checked, or this run's
/// own.
pub fn named_coefficients(primary: &Json, place: usize) -> Vec<BigInt> {
    let list = primary.get("polynomials").and_then(Json::as_array).unwrap_or(&[]);
    list.get(place)
        .and_then(Json::as_array)
        .unwrap_or(&[])
        .iter()
        .map(|c| c.as_str().and_then(|t| t.parse().ok()).unwrap_or(BigInt::ZERO))
        .collect()
}

/// Whether a number is written in the one way the list allows.
fn plain_integer(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    text == "0" || (!digits.starts_with('0') && !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
}

fn fail<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::VerificationFailed,
        reason,
    })
}

/// The list of a document that is being read, and which of its polynomials the roots have named so far.
#[derive(Clone, Debug, Default)]
pub struct StoredPolynomials {
    list: Vec<Vec<BigInt>>,
    named: usize,
}

impl StoredPolynomials {
    /// The list of a document's `primary`, read by the strict rules above. The roots are held to it one by one
    /// ([`StoredPolynomials::name`]), and [`StoredPolynomials::finish`] ends the reading.
    pub fn read(ctx: &mut Ctx, primary: &Json) -> Res<StoredPolynomials> {
        let Some(stored) = primary.get("polynomials") else {
            return Ok(StoredPolynomials::default());
        };
        let Some(stored) = stored.as_array().filter(|l| !l.is_empty()) else {
            return fail("the list of polynomials is empty or not a list");
        };
        let mut seen = BTreeSet::new();
        let mut list = Vec::with_capacity(stored.len());
        for p in stored {
            let texts: Option<Vec<&str>> = p.as_array().and_then(|cs| cs.iter().map(Json::as_str).collect());
            let Some(texts) = texts.filter(|t| t.iter().all(|c| plain_integer(c))) else {
                return fail("a stored coefficient is not a plain integer");
            };
            if texts.len() < 2 || texts.last() == Some(&"0") {
                return fail("a stored polynomial has no degree or a leading zero");
            }
            let mut coefficients = Vec::with_capacity(texts.len());
            for text in &texts {
                let units = (text.len() as u64).div_ceil(16);
                ctx.charge_units(units, units)?;
                let Ok(c) = text.parse::<BigInt>() else {
                    return fail("a stored coefficient is not a plain integer");
                };
                coefficients.push(c);
            }
            if !seen.insert(texts) {
                return fail("a polynomial is stored twice");
            }
            list.push(coefficients);
        }
        Ok(StoredPolynomials { list, named: 0 })
    }

    /// How many polynomials the list holds.
    pub fn len(&self) -> usize {
        self.list.len()
    }

    /// Whether the document stores no polynomial.
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// The polynomial that a root names: one named before, or the next one of the list.
    pub fn name(&mut self, root: &Json) -> Res<usize> {
        let place = root
            .get("polynomial")
            .and_then(Json::as_safe_integer)
            .and_then(|i| usize::try_from(i).ok());
        match place {
            Some(i) if i <= self.named && i < self.list.len() => {
                self.named = self.named.max(i + 1);
                Ok(i)
            }
            _ => fail("a root names a polynomial that is not the next of the list"),
        }
    }

    /// The end of the roots: every polynomial of the list has been named.
    pub fn finish(&self) -> Res<()> {
        if self.named == self.list.len() {
            Ok(())
        } else {
            fail("a stored polynomial belongs to no root")
        }
    }

    /// The coefficients of a polynomial, the constant term first.
    pub fn coefficients(&self, place: usize) -> &[BigInt] {
        self.list.get(place).map_or(&[], Vec::as_slice)
    }
}

#[cfg(test)]
#[path = "stored_polynomials_tests.rs"]
mod tests;
