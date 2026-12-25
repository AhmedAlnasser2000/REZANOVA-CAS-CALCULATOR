// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The cases of gate N2's long sums and logarithms.
//!
//! - `bsum`, `rsum`, `rparts` `<precision> <start> <pairs> <index> <step> <list> <index> <step> <list>`: the sum with balls
//!   and with `Rounded`, and every partial sum. A list is written with commas; `-` is an empty one, and `=` as the second
//!   list is the first one again. The partial sums are written with semicolons.
//! - `blow`, `bhigh` `<places> <ball>`: the bounds of log₂.

use rezanova_numerics::{Ball, Rounded, Strided};

use crate::balls::{ball, rounded, show, show_rounded};
use crate::{metered, number, shown};

type Read<T> = fn(&str) -> Result<T, &'static str>;

fn list<T>(text: &str, read: Read<T>) -> Result<Vec<T>, &'static str> {
    if text == "-" {
        Ok(Vec::new())
    } else {
        text.split(',').map(read).collect()
    }
}

fn index<T: std::str::FromStr>(text: &str) -> Result<T, &'static str> {
    text.parse().map_err(|_| "bad index")
}

/// Runs `sum` with the start and the two lists, read in place.
fn with_lists<T>(
    args: &[&str; 8],
    read: Read<T>,
    sum: impl FnOnce(&T, &Strided<'_, T>, &Strided<'_, T>, usize) -> String,
) -> Result<String, &'static str> {
    let [start, pairs, at_x, step_x, xs, at_y, step_y, ys] = args;
    let first = list(xs, read)?;
    let second = if *ys == "=" { None } else { Some(list(ys, read)?) };
    let xs = Strided {
        items: &first,
        start: index(at_x)?,
        step: index(step_x)?,
    };
    let ys = Strided {
        items: second.as_ref().unwrap_or(&first),
        start: index(at_y)?,
        step: index(step_y)?,
    };
    Ok(sum(&read(start)?, &xs, &ys, index(pairs)?))
}

pub fn case(op: &str, args: &[&str]) -> Result<String, &'static str> {
    if let ("blow" | "bhigh", [places, x]) = (op, args) {
        let (places, x) = (number(places)?, ball(x)?);
        return Ok(metered(|m| {
            let bound = if op == "blow" {
                x.log2_low(places, m)
            } else {
                x.log2_high(places, m)
            };
            bound.map(|x| x.map_or_else(|| "none".to_owned(), |x| shown(&x)))
        }));
    }
    let [precision, rest @ ..] = args else {
        return Err("arguments expected");
    };
    let precision = number(precision)?;
    let rest: &[&str; 8] = rest.try_into().map_err(|_| "a start and two lists expected")?;
    match op {
        "bsum" => with_lists(rest, ball, |start, xs, ys, pairs| {
            metered(|m| Ball::sum_of_products(start, xs, ys, pairs, precision, m).map(|x| show(&x)))
        }),
        "rsum" => with_lists(rest, rounded, |start, xs, ys, pairs| {
            metered(|m| Rounded::sum_of_products(start, xs, ys, pairs, precision, m).map(|x| show_rounded(&x)))
        }),
        "rparts" => with_lists(rest, rounded, |start, xs, ys, pairs| {
            metered(|m| {
                Rounded::partial_sums_of_products(start, xs, ys, pairs, precision, m)
                    .map(|parts| parts.iter().map(show_rounded).collect::<Vec<_>>().join(";"))
            })
        }),
        _ => Err("unknown operation"),
    }
}
