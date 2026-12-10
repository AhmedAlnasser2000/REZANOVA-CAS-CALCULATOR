// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact numbers inside operations (K1 specification G8), written once for any interval type.
//!
//! A typed number, a slider's value, and what the fraction-closed operations make of them are *exact numbers*:
//! fractions, computed without rounding. Where one meets a value that depends on a cell, the operation uses the
//! number itself and rounds once, at the end:
//!
//! - **The form `p·x + q`** with exact `p` and `q` is one operation on the value `x`: its two ends over a cell are
//!   the exact numbers `p·a + q` and `p·b + q`, and the enclosure is the tightest one of those.
//! - **A step, a sign, an absolute value and a remainder of a form, and its comparison with an exact number,** are
//!   decided from those exact ends: whether a floor takes one value on the cell, on which side of a remainder's
//!   jump the cell ends, which of two values is the smaller.
//!
//! Every function here returns an enclosure of the operation's range over the cell, with a claim that is true of
//! it; the claims follow the rules of the interval operations (K1 specification G4): a step that takes one value is
//! continuous on the cell (`com`, or `dac` when a jump of the step sits on the cell's edge), and across a jump it is
//! defined only (`def`).
//!
//! **Ends from the base, claim from the form.** An operation that reads a form takes the form's exact ends from
//! the base `x` (with `p` and `q`), and what is true of the form as a function from `formed`, the form's own value
//! as the evaluator holds it. The two differ: a form whose enclosure has overflowed is at most `dac` although its
//! base is `com`, and `0·x` is a constant, differentiable also where `x` is not. With the claim taken from the
//! form's value there is one rule of propagation for these operations and for the interval operations: the weakest
//! of the operands' claims and the operation's own. For a plain value, `formed` is `x` itself.
//!
//! **The length limit.** An exact number is kept while its numerator and denominator together have at most
//! [`MAX_EXACT_BITS`] bits. A longer result is not refused: it is handed back to be enclosed once ([`Outcome`]), and
//! only exactness after it is lost. Without a limit a tape that uses one value twice could square a number again
//! and again, doubling its length each time.

use super::interval::{Decoration, Enclosure};
use super::rational::Rational;
use super::tape::{Binary, Unary};

/// The most bits an exact number may have, numerator and denominator together (the user's limit of 2026-12-10,
/// final after the benchmark gate, G10): a limit on what a document may ask to be kept, not on work.
pub const MAX_EXACT_BITS: u64 = 65_536;

/// One end of an enclosure, exactly.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum End {
    /// Unbounded below.
    MinusInfinity,
    /// A number.
    Number(Rational),
    /// Unbounded above.
    PlusInfinity,
}

/// What an operation on exact numbers gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// An exact number within the length limit.
    Number(Rational),
    /// No value: a division or a remainder by zero, the root of a negative number, zero to a negative power.
    Nowhere,
    /// The exact result, too long to keep: to be enclosed once.
    Long(Rational),
    /// The square root of this positive number, which is not a fraction: to be enclosed.
    Root(Rational),
    /// This number to this power, too long to form: to be enclosed.
    Power(Rational, i64),
}

/// The length of an exact number: the bits of its numerator and of its denominator.
pub fn length(value: &Rational) -> u64 {
    value.numerator().bit_len() + value.denominator().bit_len()
}

/// A number as an exact number, or as a number too long to be one. A typed number goes through here as well: the
/// limit holds for every exact number, wherever it comes from.
pub fn kept(value: Rational) -> Outcome {
    if length(&value) <= MAX_EXACT_BITS {
        Outcome::Number(value)
    } else {
        Outcome::Long(value)
    }
}

fn whole(value: i64) -> Rational {
    Rational::from(value)
}

/// The nearest whole number, a half going to the even one.
fn round(value: &Rational) -> Rational {
    Rational::from_integer(value.round_ties_even())
}

fn stepped(operation: Unary, value: &Rational) -> Rational {
    match operation {
        Unary::Floor => Rational::from_integer(value.floor()),
        Unary::Ceil => Rational::from_integer(value.ceil()),
        Unary::Round => round(value),
        _ => whole(i64::from(value.signum())),
    }
}

/// An operation of one operand on an exact number.
pub fn unary(operation: Unary, x: &Rational) -> Outcome {
    match operation {
        Unary::Neg => Outcome::Number(-x),
        Unary::Abs => Outcome::Number(x.abs()),
        Unary::Floor | Unary::Ceil | Unary::Round | Unary::Sign => kept(stepped(operation, x)),
        Unary::Sqrt => {
            if x.is_negative() {
                return Outcome::Nowhere;
            }
            // A fraction in lowest terms is a square exactly when its numerator and its denominator are.
            let roots = (x.numerator().isqrt(), x.denominator().isqrt());
            match roots {
                (Some(n), Some(d)) if &(&n * &n) == x.numerator() && &(&d * &d) == x.denominator() => {
                    Outcome::Number(Rational::new(n, d).expect("the root of a denominator is not zero"))
                }
                _ => Outcome::Root(x.clone()),
            }
        }
    }
}

/// An operation of two operands on exact numbers.
pub fn binary(operation: Binary, x: &Rational, y: &Rational) -> Outcome {
    match operation {
        Binary::Add => kept(x + y),
        Binary::Sub => kept(x - y),
        Binary::Mul => kept(x * y),
        Binary::Div => x.checked_div(y).map_or(Outcome::Nowhere, kept),
        Binary::Min => Outcome::Number(if y < x { y.clone() } else { x.clone() }),
        Binary::Max => Outcome::Number(if y > x { y.clone() } else { x.clone() }),
        Binary::Mod => match x.checked_div(y) {
            // x − y·⌊x/y⌋, the floored remainder.
            Some(quotient) => kept(x - &(y * &Rational::from_integer(quotient.floor()))),
            None => Outcome::Nowhere,
        },
    }
}

/// A whole power of an exact number. `0⁰` is 1; zero to a negative power has no value.
pub fn pown(x: &Rational, n: i64) -> Outcome {
    if n == 0 {
        return Outcome::Number(Rational::one());
    }
    if x.is_zero() {
        return if n > 0 {
            Outcome::Number(Rational::zero())
        } else {
            Outcome::Nowhere
        };
    }
    if x.abs() == Rational::one() {
        return Outcome::Number(if x.is_negative() && n % 2 != 0 {
            -Rational::one()
        } else {
            Rational::one()
        });
    }
    // A whole number of b bits to the power k has more than (b − 1)·k bits. Where that alone is beyond the limit
    // the power is not formed; otherwise it is formed (it has fewer than three times the limit's bits) and measured.
    let least = u128::from(length(x) - 2) * u128::from(n.unsigned_abs()) + 2;
    if least > u128::from(MAX_EXACT_BITS) {
        Outcome::Power(x.clone(), n)
    } else {
        kept(x.pow(n).expect("the base is not zero"))
    }
}

/// The exact ends of the form `p·x + q` over the enclosure `x`; `None` where `x` has no value.
pub fn form_ends<I: Enclosure>(x: &I, p: &Rational, q: &Rational) -> Option<(End, End)> {
    let (a, b) = x.ends()?;
    if p.is_zero() {
        // 0·x + q is q wherever x has a value, also for an unbounded x.
        return Some((End::Number(q.clone()), End::Number(q.clone())));
    }
    let image = |end: End| match end {
        End::Number(value) => End::Number(&(p * &value) + q),
        End::MinusInfinity if p.is_positive() => End::MinusInfinity,
        End::PlusInfinity if p.is_positive() => End::PlusInfinity,
        End::MinusInfinity => End::PlusInfinity,
        End::PlusInfinity => End::MinusInfinity,
    };
    let (first, second) = (image(a), image(b));
    Some(if p.is_positive() {
        (first, second)
    } else {
        (second, first)
    })
}

/// The form `p·x + q` over the enclosure `x`: the tightest enclosure of its range, with the claim of `x`.
pub fn affine<I: Enclosure>(x: &I, p: &Rational, q: &Rational) -> I {
    match form_ends(x, p, q) {
        Some((lo, hi)) => I::between(&lo, &hi, x.decoration(), x.is_differentiable()),
        None => I::nowhere(),
    }
}

fn number(value: &Rational) -> End {
    End::Number(value.clone())
}

fn is_a_half(value: &Rational) -> bool {
    // m + 1/2 for a whole m: twice the value is an odd whole number.
    let twice = value + value;
    twice.is_integer() && !value.is_integer()
}

/// A floor, ceiling, rounding or sign of the form `p·x + q`, decided from its exact ends. `None` when an end is
/// unbounded: the caller then takes the step of the form's enclosure.
pub fn step<I: Enclosure>(operation: Unary, x: &I, p: &Rational, q: &Rational, formed: &I) -> Option<I> {
    let Some(ends) = form_ends(x, p, q) else {
        return Some(I::nowhere());
    };
    let (End::Number(lo), End::Number(hi)) = ends else {
        return None;
    };
    let (first, last) = (stepped(operation, &lo), stepped(operation, &hi));
    if first != last {
        // Across a jump: defined, and nothing more.
        return Some(I::between(
            &End::Number(first),
            &End::Number(last),
            formed.decoration().min(Decoration::Def),
            false,
        ));
    }
    // One value on the whole cell. A jump of the step can then lie only on the cell's edge, on the side from which
    // the step is continuous; the step is continuous on the cell, though not across that edge.
    let on_a_jump = match operation {
        Unary::Floor => lo.is_integer(),
        Unary::Ceil => hi.is_integer(),
        Unary::Round => is_a_half(&lo) || is_a_half(&hi),
        _ => lo.is_zero(),
    };
    let local = if on_a_jump { Decoration::Dac } else { Decoration::Com };
    Some(I::between(
        &number(&first),
        &number(&first),
        formed.decoration().min(local),
        formed.is_differentiable(),
    ))
}

/// The one value that a floor, ceiling, rounding or sign of the form `p·x + q` takes on the cell, when it takes one
/// (K1 specification G9): the step is the same whole number at both exact ends.
pub fn one_step<I: Enclosure>(operation: Unary, x: &I, p: &Rational, q: &Rational) -> Option<Rational> {
    let (End::Number(lo), End::Number(hi)) = form_ends(x, p, q)? else {
        return None;
    };
    let (first, last) = (stepped(operation, &lo), stepped(operation, &hi));
    (first == last).then_some(first)
}

/// The multiple `k·c` of the tooth on which the form `p·x + q` lies on the whole cell, when it lies on one (K1
/// specification G9): there the floored remainder by `c` is the form less this multiple.
pub fn tooth<I: Enclosure>(x: &I, p: &Rational, q: &Rational, c: &Rational) -> Option<Rational> {
    let (End::Number(lo), End::Number(hi)) = form_ends(x, p, q)? else {
        return None;
    };
    let first = lo.checked_div(c)?.floor();
    (first == hi.checked_div(c)?.floor()).then(|| c * &Rational::from_integer(first))
}

/// The absolute value of the form `p·x + q` where the form has one sign on the cell, by its exact ends. `None`
/// where it changes sign: the caller then takes the absolute value of the form's enclosure.
pub fn absolute<I: Enclosure>(x: &I, p: &Rational, q: &Rational, formed: &I) -> Option<I> {
    let Some((lo, hi)) = form_ends(x, p, q) else {
        return Some(I::nowhere());
    };
    let zero = number(&Rational::zero());
    let (below, above) = if lo >= zero {
        (lo, hi)
    } else if hi <= zero {
        // The ends of the opposite form.
        form_ends(x, &-p, &-q).expect("a form with ends has an opposite with ends")
    } else {
        return None;
    };
    Some(I::between(
        &below,
        &above,
        formed.decoration(),
        formed.is_differentiable(),
    ))
}

/// The floored remainder of the form `p·x + q` by the exact number `c`.
///
/// The two quotients `⌊(p·a + q)/c⌋` and `⌊(p·b + q)/c⌋` are exact. Equal: one tooth, on which the remainder is
/// the form minus a whole multiple of `c`. Different: the whole tooth, `[0, c]` or `[c, 0]` by the sign of `c`.
pub fn remainder_by<I: Enclosure>(x: &I, p: &Rational, q: &Rational, c: &Rational, formed: &I) -> I {
    if c.is_zero() {
        return I::nowhere();
    }
    let Some(ends) = form_ends(x, p, q) else {
        return I::nowhere();
    };
    let zero = Rational::zero();
    let tooth = |decoration: Decoration| {
        let (lo, hi) = if c.is_positive() { (&zero, c) } else { (c, &zero) };
        I::between(&number(lo), &number(hi), decoration.min(Decoration::Def), false)
    };
    let (End::Number(lo), End::Number(hi)) = ends else {
        return tooth(formed.decoration());
    };
    let quotient = |value: &Rational| value.checked_div(c).expect("c is not zero").floor();
    let first = quotient(&lo);
    if first != quotient(&hi) {
        return tooth(formed.decoration());
    }
    let shift = c * &Rational::from_integer(first);
    let (below, above) = (&lo - &shift, &hi - &shift);
    // A remainder of zero is a jump of the remainder; with one quotient it can lie only at an end of the cell.
    let local = if below.is_zero() || above.is_zero() {
        Decoration::Dac
    } else {
        Decoration::Com
    };
    I::between(
        &End::Number(below),
        &End::Number(above),
        formed.decoration().min(local),
        formed.is_differentiable(),
    )
}

/// The floored remainder of the exact number `c` by the form `p·y + q`, where the form has one sign on the cell and
/// bounded ends. `None` otherwise: the caller then takes the remainder of the enclosures.
///
/// A negative divisor is answered as a positive one, because `c mod y = −((−c) mod (−y))`. For a divisor `y` in
/// `[lo, hi]` with `0 < lo`, the quotient `⌊c/y⌋` is monotone in `y`, so its values at the two ends bracket every
/// quotient.
///
/// - **Equal quotients `k`:** the remainder is `c − k·y` on the whole cell, and its range is between its values at
///   the two ends.
/// - **Different quotients:** the remainder jumps inside the cell, at the divisors `c/k` for whole `k`, where it is
///   zero. Its range is from zero to its supremum, which is known exactly:
///   - `c > 0`: between jumps the remainder falls as `y` grows, and to the right of the jump at `c/k` it starts
///     from `c/k`. The supremum is the largest jump below `hi`, which is `c/(⌊c/hi⌋ + 1)`.
///   - `c < 0`: between jumps the remainder grows with `y`, and to the left of the jump at `|c|/j` it ends at
///     `|c|/j`. With `j = −⌊c/hi⌋`, the supremum is the larger of the value at `hi`, `j·hi − |c|`, and the largest
///     jump not above `hi`, `|c|/j`.
pub fn remainder_of<I: Enclosure>(c: &Rational, y: &I, p: &Rational, q: &Rational, formed: &I) -> Option<I> {
    let Some(ends) = form_ends(y, p, q) else {
        return Some(I::nowhere());
    };
    let (End::Number(lo), End::Number(hi)) = ends else {
        return None;
    };
    if !(lo.is_positive() || hi.is_negative()) {
        return None;
    }
    let mirrored = hi.is_negative();
    let (c, lo, hi) = if mirrored {
        (-c, -&hi, -&lo)
    } else {
        (c.clone(), lo, hi)
    };
    let quotient = |value: &Rational| c.checked_div(value).expect("the divisor is not zero").floor();
    let (first, last) = (quotient(&lo), Rational::from_integer(quotient(&hi)));
    let (below, above, local, differentiable) = if Rational::from_integer(first) == last {
        let (one, other) = (&c - &(&last * &lo), &c - &(&last * &hi));
        // Where c/y is a whole number the remainder jumps (unless c is zero, when it is zero everywhere); with
        // one quotient on the cell that can only be at an end, on the side from which the remainder is continuous.
        let on_a_jump = !c.is_zero() && (one.is_zero() || other.is_zero());
        let local = if on_a_jump { Decoration::Dac } else { Decoration::Com };
        let (below, above) = if one <= other { (one, other) } else { (other, one) };
        (below, above, local, formed.is_differentiable())
    } else {
        let no_zero = "a divisor of one sign with two quotients: the dividend is not zero";
        let supremum = if c.is_positive() {
            c.checked_div(&(&last + &Rational::one())).expect(no_zero)
        } else {
            let j = -&last;
            let (at_the_end, at_a_jump) = (&(&j * &hi) + &c, (-&c).checked_div(&j).expect(no_zero));
            if at_the_end >= at_a_jump { at_the_end } else { at_a_jump }
        };
        (Rational::zero(), supremum, Decoration::Def, false)
    };
    let (below, above) = if mirrored { (-&above, -&below) } else { (below, above) };
    Some(I::between(
        &End::Number(below),
        &End::Number(above),
        formed.decoration().min(local),
        differentiable,
    ))
}

/// The exact number `c` divided by the form `p·y + q`, where the form has one sign on the cell. `None` where the
/// form reaches zero: the caller then divides the enclosures.
pub fn quotient_of<I: Enclosure>(c: &Rational, y: &I, p: &Rational, q: &Rational, formed: &I) -> Option<I> {
    let Some((lo, hi)) = form_ends(y, p, q) else {
        return Some(I::nowhere());
    };
    let zero = number(&Rational::zero());
    if !(lo > zero || hi < zero) {
        return None;
    }
    // c/y at an end; at an unbounded end the quotient tends to zero.
    let at = |end: &End| match end {
        End::Number(value) => c.checked_div(value).expect("the divisor is not zero"),
        _ => Rational::zero(),
    };
    let (one, other) = (at(&lo), at(&hi));
    let (below, above) = if one <= other { (one, other) } else { (other, one) };
    Some(I::between(
        &End::Number(below),
        &End::Number(above),
        formed.decoration(),
        formed.is_differentiable(),
    ))
}

/// The smaller (`Binary::Min`) or the larger (`Binary::Max`) of the form `p·x + q` and the exact number `c`,
/// compared exactly: the form itself where it wins on the whole cell, the number where it wins, and otherwise
/// their hull, with a possible corner.
pub fn extreme<I: Enclosure>(operation: Binary, x: &I, p: &Rational, q: &Rational, c: &Rational, formed: &I) -> I {
    let Some((lo, hi)) = form_ends(x, p, q) else {
        return I::nowhere();
    };
    let bound = number(c);
    let smaller = operation == Binary::Min;
    let (form_wins, number_wins) = if smaller {
        (hi <= bound, lo >= bound)
    } else {
        (lo >= bound, hi <= bound)
    };
    if form_wins {
        I::between(&lo, &hi, formed.decoration(), formed.is_differentiable())
    } else if number_wins {
        I::between(&bound, &bound, formed.decoration(), formed.is_differentiable())
    } else if smaller {
        I::between(&lo, &bound, formed.decoration(), false)
    } else {
        I::between(&bound, &hi, formed.decoration(), false)
    }
}
