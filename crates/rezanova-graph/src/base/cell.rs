// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! What a value is on a cell (K1 specification G9), written once for any interval type.
//!
//! Beside its enclosure and its claim, a single value carries what it is on the cell when that is known
//! ([`Identity`]): an exact number, or a line `p·v + q` of an earlier value `v`. An identity comes from the tape (a
//! typed number, a slider, the loader's forms) or from a decision that the evaluation takes on the cell: a minimum
//! one of whose sides wins everywhere *is* that side; a floor that takes one value *is* that whole number. The
//! operations after it read the identity: they take exact ends, so nothing is rounded twice and nothing is decided
//! from two doubles where the number itself is known.
//!
//! The method is Miné's (2006, "Symbolic methods to enhance the precision of numerical abstract domains"):
//! expressions are simplified on the fly, with what the analysis has learnt, into affine forms in a product with the
//! interval domain; sums and differences of forms and products and quotients by a constant are exact. Here a form
//! has one variable and single exact fractions as coefficients.
//!
//! **Rules that keep every path to the same bits** (a shortened tape must give what the full tape gives):
//!
//! - **A line's base is never itself a line,** and a plain value `v` counts as the line `1·v + 0`. Two lines of one
//!   value are therefore always recognised as such.
//! - **An identity is born from a decision under the condition that shortening has:** the side that is dropped is
//!   defined on the whole cell; a step that takes one value is defined on the whole cell. Where both sides of a
//!   minimum win, the first operand is taken, as shortening does.
//! - **Ends from the identity, claim from the values:** an identity decides how tightly a value is enclosed. The
//!   decoration and the flag are the weakest of the operands' claims and the operation's own, as for every
//!   operation (G4), so an enclosure that has overflowed still lowers what follows it.
//! - **One rule for a value made of numbers alone,** whether the loader saw it (an exact part, computed once per
//!   call) or a decision made it so on a cell: the exact operation where the operands are kept exactly, and
//!   otherwise the operation on the enclosures, which is then a constant of the cell.
//! - **A fraction that would pass the length limit is not formed into an identity:** the operation falls back to
//!   the enclosures.
//! - **The value of a line is the tightest enclosure of the line's exact ends, and the value of a number the
//!   tightest enclosure of the number:** every operation here makes them so, and a cap or a constant's claim changes
//!   the claim only. An operation may therefore read from a value what it would otherwise compute from the base
//!   again (K1 specification G10): the sign of a line on the cell, its opposite, the enclosure of a number it is
//!   compared with.

use super::evaluate::Value;
use super::exact::{self, MAX_EXACT_BITS, Outcome};
use super::interval::{Decoration, Enclosure, Of};
use super::rational::Rational;
use super::tape::{Binary, Unary};

/// Where a single value lives: an instruction, and for a list its element (0 for a single number).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    /// The instruction.
    pub at: usize,
    /// The element of its list; 0 for a single number.
    pub element: usize,
}

/// What a single value is on the cell.
#[derive(Clone, Debug, PartialEq)]
pub enum Identity {
    /// Nothing beyond its enclosure. As a base it counts as the line `1·v + 0` of itself.
    Plain,
    /// Made of numbers alone, so the same at every point of the cell, but not kept exactly (an inexact root, a
    /// result beyond the length limit).
    Constant,
    /// This fraction, at every point of the cell.
    Number(Rational),
    /// `p·v + q` at every point of the cell, for the plain value `v` at `base`.
    Line {
        /// The value the line is a line of; never a line itself.
        base: Place,
        /// The factor.
        p: Rational,
        /// The addend.
        q: Rational,
    },
}

/// A single value on a cell: its enclosure with its claim, and what it is there.
#[derive(Clone, Debug, PartialEq)]
pub struct Known<I> {
    /// The enclosure, with the decoration and the flag.
    pub value: I,
    /// What the value is on the cell.
    pub identity: Identity,
}

/// An operand: a value computed earlier on the cell.
pub struct Operand<'a, I> {
    /// Where it lives.
    pub place: Place,
    /// Its enclosure.
    pub value: &'a I,
    /// What it is on the cell.
    pub identity: &'a Identity,
}

impl<I> Clone for Operand<'_, I> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<I> Copy for Operand<'_, I> {}

/// The values computed so far on the cell: where a line's base is read.
pub struct Cell<'a, I> {
    /// The value of each earlier instruction.
    pub values: &'a [Value<I>],
}

impl<'a, I> Cell<'a, I> {
    fn at(&self, place: Place) -> &'a I {
        match &self.values[place.at] {
            Value::Scalar(x) => x,
            Value::List(elements) => &elements[place.element],
        }
    }
}

impl<'a, I: Enclosure> Operand<'a, I> {
    fn number(&self) -> Option<&'a Rational> {
        match self.identity {
            Identity::Number(c) => Some(c),
            _ => None,
        }
    }

    /// Made of numbers alone.
    fn is_constant(&self) -> bool {
        matches!(self.identity, Identity::Number(_) | Identity::Constant)
    }

    /// The line behind the operand: its own, or `1·v + 0` for a plain value.
    fn line(&self) -> Option<(Place, &'a Rational, &'a Rational)> {
        match self.identity {
            Identity::Plain => Some((self.place, Rational::ONE, Rational::ZERO)),
            Identity::Line { base, p, q } => Some((*base, p, q)),
            _ => None,
        }
    }

    /// The operand's identity as another value's identity: a plain value becomes the line `1·v + 0` of itself.
    pub fn canonical(&self) -> Identity {
        match self.identity {
            Identity::Plain => Identity::Line {
                base: self.place,
                p: Rational::one(),
                q: Rational::zero(),
            },
            other => other.clone(),
        }
    }
}

/// A value as it is kept for the rest of the cell's evaluation. Where it is defined on the whole cell and is a
/// constant there, it gets the claim of a constant: `dac`, or its own decoration if that is stronger, and
/// differentiable. It is a constant when it is known to be made of numbers alone, or when its enclosure is one
/// number (K1 specification G5, the constant rule): every value it takes lies in the enclosure, and it has a value
/// at every point. The decoration is not raised to `com`, which IEEE 1788 keeps for continuity at each point
/// without the restriction to the cell.
pub fn settled<I: Enclosure>(mut known: Known<I>) -> Known<I> {
    settle(&mut known);
    known
}

/// [`settled`], in place.
pub fn settle<I: Enclosure>(known: &mut Known<I>) {
    let constant = matches!(known.identity, Identity::Number(_) | Identity::Constant) || known.value.is_one_value();
    if constant && known.value.decoration() >= Decoration::Def {
        known.value = known.value.as_constant();
    }
}

/// The weakest of the operands' claims.
fn claim<I: Enclosure>(operands: &[&I]) -> (Decoration, bool) {
    operands
        .iter()
        .fold((Decoration::Com, true), |(decoration, differentiable), x| {
            (decoration.min(x.decoration()), differentiable && x.is_differentiable())
        })
}

fn capped<I: Enclosure>(value: I, operands: &[&I]) -> I {
    let (decoration, differentiable) = claim(operands);
    value.capped(decoration, differentiable)
}

fn plain<I>(value: I) -> Known<I> {
    Known {
        value,
        identity: Identity::Plain,
    }
}

/// A value made of numbers alone and not kept exactly: it depends on no point of the cell, so where it is defined
/// it is a constant. Where its enclosure is one number it *is* that number (`sign(√5/√5)` is 1): a shortened tape
/// writes such a step as the number, and the full tape must know as much.
fn constant<I: Enclosure>(value: I) -> Known<I> {
    if value.decoration() < Decoration::Def {
        return Known {
            value,
            identity: Identity::Constant,
        };
    }
    let value = value.as_constant();
    let identity = value.single_value().map_or(Identity::Constant, Identity::Number);
    Known { value, identity }
}

/// A fraction that may be part of an identity: within the length limit.
fn short(value: Rational) -> Option<Rational> {
    (exact::length(&value) <= MAX_EXACT_BITS).then_some(value)
}

/// What an exact operation on numbers gave, as a value of the cell.
pub fn outcome<I: Enclosure>(outcome: Outcome, operands: &[&I]) -> Known<I> {
    match outcome {
        Outcome::Number(number) => Known {
            value: capped(I::number(&number), operands),
            identity: Identity::Number(number),
        },
        Outcome::Nowhere => constant(I::nowhere()),
        // Too long to keep, or not a fraction: its tightest enclosure, once.
        Outcome::Long(number) => constant(capped(I::number(&number), operands)),
        Outcome::Root(number) => constant(capped(I::number_sqrt(&number), operands)),
        Outcome::Power(number, n) => constant(capped(I::number_pown(&number, n), operands)),
    }
}

fn interval_unary<I: Enclosure>(operation: Unary, x: &I) -> I {
    match operation {
        Unary::Neg => x.neg(),
        Unary::Sqrt => x.sqrt(),
        Unary::Abs => x.abs(),
        Unary::Floor => x.floor(),
        Unary::Ceil => x.ceil(),
        Unary::Round => x.round(),
        Unary::Sign => x.sign(),
    }
}

fn interval_binary<I: Enclosure>(operation: Binary, x: &I, y: &I) -> I {
    match operation {
        Binary::Add => x.add(y),
        Binary::Sub => x.sub(y),
        Binary::Mul => x.mul(y),
        Binary::Div => x.div(y),
        Binary::Min => x.min(y),
        Binary::Max => x.max(y),
        Binary::Mod => x.modulo(y),
    }
}

/// The identity of `p·v + q`: the number `q` where the factor is zero and the value is defined on the whole cell.
fn identity_of(base: Place, p: Rational, q: Rational, defined: bool) -> Identity {
    if p.is_zero() && defined {
        Identity::Number(q)
    } else {
        Identity::Line { base, p, q }
    }
}

/// The value `p·v + q` for the plain value `v` at `base`: its exact ends, each rounded once, with the weakest claim
/// of the operands it was made from.
fn line<I: Enclosure>(cell: &Cell<'_, I>, base: Place, p: Rational, q: Rational, operands: &[&I]) -> Known<I> {
    let x = cell.at(base);
    let (decoration, differentiable) = claim(operands);
    // The tightest enclosure of each end where the type gives it at once; the exact ends otherwise (the same bits).
    let value = match x.tight_ends(&p, &q, Of::Itself) {
        Some((lo, hi)) => I::span(&lo, &hi, decoration, differentiable),
        None => match exact::form_ends(x, &p, &q) {
            Some((lo, hi)) => I::between(&lo, &hi, decoration, differentiable),
            None => return plain(I::nowhere()),
        },
    };
    let defined = value.decoration() >= Decoration::Def;
    Known {
        value,
        identity: identity_of(base, p, q, defined),
    }
}

/// The opposite of a value that is the line `p·v + q`: the line `−p·v − q`.
///
/// Its ends are the opposites of the value's own ends: the value of a line is the tightest enclosure of the line's
/// exact ends (every line's value is made so), and the opposite of a value of the type is a value of the type. So
/// nothing is computed from the base again.
fn opposite<I: Enclosure>(a: Operand<'_, I>, base: Place, p: &Rational, q: &Rational) -> Known<I> {
    if a.value.is_nowhere() {
        return plain(I::nowhere());
    }
    let value = a.value.neg();
    let defined = value.decoration() >= Decoration::Def;
    Known {
        value,
        identity: identity_of(base, -p, -q, defined),
    }
}

/// An operation of one operand.
pub fn unary<I: Enclosure>(cell: &Cell<'_, I>, operation: Unary, a: Operand<'_, I>) -> Known<I> {
    if let Some(c) = a.number() {
        return outcome(exact::unary(operation, c), &[a.value]);
    }
    if a.is_constant() {
        return constant(interval_unary(operation, a.value));
    }
    let (base, p, q) = a.line().expect("a value that is not made of numbers alone has a line");
    let x = cell.at(base);
    match operation {
        Unary::Neg => opposite(a, base, p, q),
        Unary::Sqrt => plain(a.value.sqrt()),
        // The sign of the line on the cell is read from the value: it is the tightest enclosure of the line's exact
        // ends, and zero is a value of every type, so an end of the value is negative exactly when the line's is.
        Unary::Abs => {
            if a.value.is_nowhere() {
                plain(I::nowhere())
            } else if a.value.is_not_negative() {
                // The value itself: its own ends, its own claim.
                Known {
                    value: a.value.clone(),
                    identity: a.canonical(),
                }
            } else if a.value.is_not_positive() {
                opposite(a, base, p, q)
            } else {
                plain(a.value.abs())
            }
        }
        Unary::Floor | Unary::Ceil | Unary::Round | Unary::Sign => {
            let (value, one) = match exact::step(operation, x, p, q, a.value) {
                Some(stepped) => (stepped.value, stepped.one),
                None => (interval_unary(operation, a.value), None),
            };
            // One value on a cell where the step is defined everywhere: that whole number. It is the condition
            // under which shortening writes the step as a number. The exact ends give the number also where no
            // double holds it; otherwise the enclosure does, when it is one number.
            let number = if value.decoration() >= Decoration::Def {
                one.and_then(short).or_else(|| value.single_value())
            } else {
                None
            };
            Known {
                value,
                identity: number.map_or(Identity::Plain, Identity::Number),
            }
        }
    }
}

/// A whole power.
pub fn pown<I: Enclosure>(a: Operand<'_, I>, n: i64) -> Known<I> {
    if let Some(c) = a.number() {
        return outcome(exact::pown(c, n), &[a.value]);
    }
    if a.is_constant() {
        return constant(a.value.pown(n));
    }
    plain(a.value.pown(n))
}

/// An operation of two operands.
pub fn binary<I: Enclosure>(cell: &Cell<'_, I>, operation: Binary, a: Operand<'_, I>, b: Operand<'_, I>) -> Known<I> {
    if let (Some(x), Some(y)) = (a.number(), b.number()) {
        return outcome(exact::binary(operation, x, y), &[a.value, b.value]);
    }
    // A minimum or maximum is decided before anything else: its winner keeps what it is, also among numbers.
    let arithmetic = !matches!(operation, Binary::Min | Binary::Max);
    if arithmetic && a.is_constant() && b.is_constant() {
        return constant(interval_binary(operation, a.value, b.value));
    }
    match operation {
        Binary::Add => sum(cell, false, a, b),
        Binary::Sub => sum(cell, true, a, b),
        Binary::Mul => product(cell, a, b),
        Binary::Div => quotient(cell, a, b),
        Binary::Mod => remainder(cell, a, b),
        Binary::Min => extreme(cell, true, a, b),
        Binary::Max => extreme(cell, false, a, b),
    }
}

/// A sum or a difference: a line with a number, or two lines of the same value, is a line.
fn sum<I: Enclosure>(cell: &Cell<'_, I>, difference: bool, a: Operand<'_, I>, b: Operand<'_, I>) -> Known<I> {
    let made = match (a.line(), b.line(), a.number(), b.number()) {
        (Some((base, p, q)), _, _, Some(c)) => Some((base, p.clone(), if difference { q - c } else { q + c })),
        (_, Some((base, p, q)), Some(c), _) if difference => Some((base, -p, c - q)),
        (_, Some((base, p, q)), Some(c), _) => Some((base, p.clone(), c + q)),
        (Some((base, p, q)), Some((other, r, s)), ..) if base == other => Some(if difference {
            (base, p - r, q - s)
        } else {
            (base, p + r, q + s)
        }),
        _ => None,
    };
    match made.and_then(|(base, p, q)| Some((base, short(p)?, short(q)?))) {
        Some((base, p, q)) => line(cell, base, p, q, &[a.value, b.value]),
        None if difference => plain(a.value.sub(b.value)),
        None => plain(a.value.add(b.value)),
    }
}

/// A product: a line times a number is a line.
fn product<I: Enclosure>(cell: &Cell<'_, I>, a: Operand<'_, I>, b: Operand<'_, I>) -> Known<I> {
    let made = match (a.line(), b.line(), a.number(), b.number()) {
        (Some((base, p, q)), _, _, Some(c)) | (_, Some((base, p, q)), Some(c), _) => Some((base, p * c, q * c)),
        _ => None,
    };
    match made.and_then(|(base, p, q)| Some((base, short(p)?, short(q)?))) {
        Some((base, p, q)) => line(cell, base, p, q, &[a.value, b.value]),
        None => plain(a.value.mul(b.value)),
    }
}

/// A quotient: a line divided by a number is a line; a number divided by a line takes the line's exact ends.
fn quotient<I: Enclosure>(cell: &Cell<'_, I>, a: Operand<'_, I>, b: Operand<'_, I>) -> Known<I> {
    match (a.line(), b.line(), a.number(), b.number()) {
        (Some((base, p, q)), _, _, Some(c)) => {
            let (Some(scale), Some(shift)) = (p.checked_div(c), q.checked_div(c)) else {
                // A division by the number zero has no value.
                return plain(I::nowhere());
            };
            match (short(scale), short(shift)) {
                (Some(scale), Some(shift)) => line(cell, base, scale, shift, &[a.value, b.value]),
                _ => plain(a.value.div(b.value)),
            }
        }
        (_, Some((base, p, q)), Some(c), _) => {
            let value = exact::quotient_of(c, cell.at(base), p, q, b.value).unwrap_or_else(|| a.value.div(b.value));
            plain(capped(value, &[a.value]))
        }
        _ => plain(a.value.div(b.value)),
    }
}

/// A floored remainder: of a line by a number (on one tooth it is a line), or of a number by a line.
fn remainder<I: Enclosure>(cell: &Cell<'_, I>, a: Operand<'_, I>, b: Operand<'_, I>) -> Known<I> {
    match (a.line(), b.line(), a.number(), b.number()) {
        (Some((base, p, q)), _, _, Some(c)) => {
            let remainder = exact::remainder_by(cell.at(base), p, q, c, b.value, a.value);
            let value = capped(remainder.value, &[b.value]);
            // One tooth on a cell where the remainder is defined everywhere: the line less a multiple of c.
            let shifted = remainder
                .addend
                .filter(|_| value.decoration() >= Decoration::Def)
                .and_then(short);
            let identity = shifted.map_or(Identity::Plain, |shifted| identity_of(base, p.clone(), shifted, true));
            Known { value, identity }
        }
        (_, Some((base, p, q)), Some(c), _) => {
            let value = exact::remainder_of(c, cell.at(base), p, q, b.value).unwrap_or_else(|| a.value.modulo(b.value));
            plain(capped(value, &[a.value]))
        }
        _ => plain(a.value.modulo(b.value)),
    }
}

/// Whether `a` is nowhere above `b`, and whether it is nowhere below, decided exactly where both are known well
/// enough: a line against a number, or two lines of the same value. `None` where they are not; `Some(None)` where
/// the line has no value on the cell.
#[allow(clippy::type_complexity)]
fn exact_order<I: Enclosure>(
    cell: &Cell<'_, I>,
    a: &Operand<'_, I>,
    b: &Operand<'_, I>,
) -> Option<Option<(bool, bool)>> {
    match (a.line(), b.line(), a.number(), b.number()) {
        (Some((base, p, q)), _, _, Some(c)) => Some(exact::order(cell.at(base), p, q, c, b.value)),
        (_, Some((base, p, q)), Some(c), _) => {
            Some(exact::order(cell.at(base), p, q, c, a.value).map(|(below, above)| (above, below)))
        }
        (Some((base, p, q)), Some((other, r, s)), ..) if base == other => {
            // Their difference is a line of the same value, against zero.
            let (scale, shift) = (short(p - r)?, short(q - s)?);
            let zero = I::number(Rational::ZERO);
            Some(exact::order(cell.at(base), &scale, &shift, Rational::ZERO, &zero))
        }
        _ => None,
    }
}

/// The smaller or the larger of two values. Where one side wins on the whole cell and the other is defined on all
/// of it, the result is the winning side, as what that side is.
fn extreme<I: Enclosure>(cell: &Cell<'_, I>, smaller: bool, a: Operand<'_, I>, b: Operand<'_, I>) -> Known<I> {
    let (below, above) = match exact_order(cell, &a, &b) {
        Some(Some(order)) => order,
        Some(None) => return plain(I::nowhere()),
        None => (a.value.is_never_above(b.value), b.value.is_never_above(a.value)),
    };
    let (a_wins, b_wins) = if smaller { (below, above) } else { (above, below) };
    let kept = |winner: &Operand<'_, I>, dropped: &Operand<'_, I>| Known {
        value: winner
            .value
            .capped(dropped.value.decoration(), dropped.value.is_differentiable()),
        identity: winner.canonical(),
    };
    // Where both win they are equal on the cell; the first operand is taken, as shortening takes it.
    if a_wins && b.value.decoration() >= Decoration::Def {
        return kept(&a, &b);
    }
    if b_wins && a.value.decoration() >= Decoration::Def {
        return kept(&b, &a);
    }
    // Not decided, or the side that would be dropped is not defined everywhere: an enclosure, with the exact ends
    // of a line against a number where there are such.
    let operation = if smaller { Binary::Min } else { Binary::Max };
    let value = match (a.line(), b.line(), a.number(), b.number()) {
        (Some((base, p, q)), _, _, Some(c)) => capped(
            exact::extreme(operation, cell.at(base), p, q, c, b.value, a.value),
            &[b.value],
        ),
        (_, Some((base, p, q)), Some(c), _) => capped(
            exact::extreme(operation, cell.at(base), p, q, c, a.value, b.value),
            &[a.value],
        ),
        _ => interval_binary(operation, a.value, b.value),
    };
    if a.is_constant() && b.is_constant() {
        constant(value)
    } else {
        plain(value)
    }
}

/// The loader's form `scale · value + shift` (K1 specification G8) on the cell: the line of the value, composed,
/// rounded once.
pub fn affine<I: Enclosure>(
    cell: &Cell<'_, I>,
    value: Operand<'_, I>,
    scale: Operand<'_, I>,
    shift: Operand<'_, I>,
) -> Known<I> {
    let claims = [value.value, scale.value, shift.value];
    if let (Some((base, r, s)), Some(p), Some(q)) = (value.line(), scale.number(), shift.number()) {
        // Of a plain value the form is the line itself.
        if matches!(value.identity, Identity::Plain) {
            return line(cell, base, p.clone(), q.clone(), &claims);
        }
        // p·(r·v + s) + q.
        return match (short(p * r), short(&(p * s) + q)) {
            (Some(factor), Some(addend)) => line(cell, base, factor, addend, &claims),
            _ => plain(value.value.mul(scale.value).add(shift.value)),
        };
    }
    if value.is_constant() && scale.is_constant() && shift.is_constant() {
        // Numbers alone: the product, then the sum, each by the one rule for such values.
        let product = binary(cell, Binary::Mul, value, scale);
        let product = Operand {
            place: value.place,
            value: &product.value,
            identity: &product.identity,
        };
        return binary(cell, Binary::Add, product, shift);
    }
    // A factor or an addend that is not kept exactly: the same form with their enclosures.
    plain(value.value.mul(scale.value).add(shift.value))
}
