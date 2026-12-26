// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The cases of gate N2. A ball is `<number>`, or `<number>+<number>` with a radius, which is rounded up to 30 bits.
//!
//! - `badd`, `bsub`, `bmul`, `bdiv` `<precision> <ball> <ball>`, `bnew <precision> <ball>` (rounding a ball), `bratio
//!   <precision> <integer> <integer>`, `bends <precision> <number> <number>`, `bneg <ball>`, `bmul2 <ball> <machine
//!   integer>`, `bsign <ball>`, `bcmp <ball> <ball>`, `bin <ball> <number>`, `bbelow <ball>`, `babove <ball>`;
//! - `radd`, `rsub`, `rmul`, `rdiv`, `rnew`, `rratio`, `rmul2`, `rcmp`: the same for `Rounded`; `rint <number>`, the
//!   nearest integer.
//!
//! Answers: a refusal is `range` or `zero divisor`; what a ball does not decide is `unknown`.

use rezanova_numerics::{Ball, Meter, Radius, Refusal, Rounded, Unmetered};

use crate::{dyadic, integer, metered, number, order, plain, shown, written};

fn radius(text: &str) -> Result<Radius, &'static str> {
    let x = dyadic(text)?;
    Radius::not_below(&x)
        .ok()
        // Too near the limit to be rounded: by the exponent of a ball.
        .or_else(|| {
            let start = Radius::not_below(&at_one(&x)?).ok()?;
            let ball = Ball::new(rezanova_numerics::Dyadic::ZERO, start);
            Some(ball.mul_pow2(x.exponent(), &mut Unmetered).ok()?.rad())
        })
        .ok_or("radius out of range")
}

/// The mantissa alone.
fn at_one(x: &rezanova_numerics::Dyadic) -> Option<rezanova_numerics::Dyadic> {
    rezanova_numerics::Dyadic::new(x.mantissa().clone(), 0, &mut Unmetered).ok()
}

pub(crate) fn ball(text: &str) -> Result<Ball, &'static str> {
    Ok(match text.split_once('+') {
        Some((mid, rad)) => Ball::new(dyadic(mid)?, radius(rad)?),
        None => Ball::exact(dyadic(text)?),
    })
}

/// A number as `Rounded` holds it: at the highest precision, which loses nothing here.
pub(crate) fn rounded(text: &str) -> Result<Rounded, &'static str> {
    let x = dyadic(text)?;
    let bits = x.mantissa().bit_len().max(2);
    Rounded::new(&x, bits, &mut Unmetered)
        .ok()
        // Too near the limit to be rounded: by the exponent alone.
        .or_else(|| {
            let start = Rounded::new(&at_one(&x)?, bits, &mut Unmetered).ok()?;
            start.mul_pow2(x.exponent(), &mut Unmetered).ok()
        })
        .ok_or("number out of range")
}

fn size(x: Radius) -> String {
    format!("{}@{}", x.mantissa(), x.exponent())
}

pub(crate) fn show(x: &Ball) -> String {
    let mid = shown(x.mid());
    if x.is_exact() {
        mid
    } else {
        format!("{mid}+{}", size(x.rad()))
    }
}

pub(crate) fn show_rounded(x: &Rounded) -> String {
    shown(x.value())
}

type Answer = Result<String, Refusal>;

/// One operation with a precision and two operands.
fn with_precision(op: &str, precision: u64, a: &str, b: &str) -> Result<String, &'static str> {
    let ends = (dyadic(a), dyadic(b));
    let run: Box<dyn FnOnce(&mut rezanova_numerics::Counting) -> Answer> = match op {
        "badd" | "bsub" | "bmul" | "bdiv" => {
            let (a, b, op) = (ball(a)?, ball(b)?, op.to_owned());
            Box::new(move |m| {
                match op.as_str() {
                    "badd" => a.add(&b, precision, m),
                    "bsub" => a.sub(&b, precision, m),
                    "bmul" => a.mul(&b, precision, m),
                    _ => a.div(&b, precision, m),
                }
                .map(|x| show(&x))
            })
        }
        "radd" | "rsub" | "rmul" | "rdiv" => {
            let (a, b, op) = (rounded(a)?, rounded(b)?, op.to_owned());
            Box::new(move |m| {
                match op.as_str() {
                    "radd" => a.add(&b, precision, m),
                    "rsub" => a.sub(&b, precision, m),
                    "rmul" => a.mul(&b, precision, m),
                    _ => a.div(&b, precision, m),
                }
                .map(|x| show_rounded(&x))
            })
        }
        "bends" => {
            let (low, high) = (ends.0?, ends.1?);
            Box::new(move |m| {
                Ball::from_ends(&low, &high, precision, m).map(|x| x.map_or_else(|| "none".to_owned(), |x| show(&x)))
            })
        }
        "bratio" | "rratio" => {
            let (n, d, is_ball) = (integer(a)?, integer(b)?, op == "bratio");
            Box::new(move |m| {
                if is_ball {
                    Ball::from_ratio(&n, &d, precision, m).map(|x| show(&x))
                } else {
                    Rounded::from_ratio(&n, &d, precision, m).map(|x| show_rounded(&x))
                }
            })
        }
        _ => return Err("unknown operation"),
    };
    Ok(metered(run))
}

pub fn case(op: &str, args: &[&str]) -> Result<String, &'static str> {
    let word = |text: &str| text.parse::<i64>().map_err(|_| "bad machine integer");
    Ok(match (op, args) {
        (_, [precision, a, b]) => with_precision(op, number(precision)?, a, b)?,
        ("bnew", [precision, x]) => {
            let (precision, x) = (number(precision)?, ball(x)?);
            metered(|m| x.round(precision, m).map(|x| show(&x)))
        }
        ("rnew", [precision, x]) => {
            let (precision, x) = (number(precision)?, dyadic(x)?);
            metered(|m| Rounded::new(&x, precision, m).map(|x| show_rounded(&x)))
        }
        ("bneg", [x]) => {
            let x = ball(x)?;
            metered(|m| x.neg(m).map(|x| show(&x)))
        }
        ("bmul2", [x, k]) => {
            let (x, k) = (ball(x)?, word(k)?);
            metered(|m| x.mul_pow2(k, m).map(|x| show(&x)))
        }
        ("rmul2", [x, k]) => {
            let (x, k) = (rounded(x)?, word(k)?);
            metered(|m| x.mul_pow2(k, m).map(|x| show_rounded(&x)))
        }
        ("bsign", [x]) => plain(
            ball(x)?
                .sign()
                .map_or_else(|| "unknown".to_owned(), |sign| sign.to_string()),
        ),
        ("bcmp", [a, b]) => {
            let (a, b) = (ball(a)?, ball(b)?);
            metered(|m| {
                a.compare(&b, m)
                    .map(|answer| answer.map_or("unknown", order).to_owned())
            })
        }
        ("rcmp", [a, b]) => {
            let (a, b) = (rounded(a)?, rounded(b)?);
            metered(|m| a.compare(&b, m).map(|answer| order(answer).to_owned()))
        }
        ("bin", [x, y]) => {
            let (x, y) = (ball(x)?, dyadic(y)?);
            metered(|m| x.contains(&y, m).map(|yes| if yes { "yes" } else { "no" }.to_owned()))
        }
        ("bbelow", [x]) => sized(&ball(x)?, false),
        ("babove", [x]) => sized(&ball(x)?, true),
        ("rint", [x]) => {
            let x = rounded(x)?;
            metered(|m| x.nearest_integer(m).map(|n| written(&n)))
        }
        _ => return Err("unknown operation"),
    })
}

fn sized(x: &Ball, above: bool) -> String {
    metered(|m| {
        let meter: &mut dyn Meter = m;
        if above {
            x.size_above(meter)
        } else {
            x.size_below(meter)
        }
        .map(size)
    })
}
