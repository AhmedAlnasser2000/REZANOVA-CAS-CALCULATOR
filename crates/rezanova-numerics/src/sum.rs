// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Long sums of products, rounded once at the end (`docs/architecture/numerics/n2-spec.md` §5 and §6).

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::ball::{self, Ball};
use crate::cost::{self, Cost};
use crate::dyadic::{Dyadic, MAX_BITS};
use crate::meter::{Meter, Refusal};
use crate::radius::{self, Radius};
use crate::round::{self, Exact, in_range, is_precision};
use crate::rounded::{self, Rounded};
use crate::window::{Narrow, Wide, Window};

/// The most products one sum may have, the start included.
pub const MAX_PRODUCTS: usize = 1 << 26;
/// No product, or no part of a radius, is there. Every real top is higher.
const NONE: i64 = i64::MIN;

/// Numbers read in place: `items[start]`, `items[start + step]`, `items[start + 2 · step]` and so on.
#[derive(Debug)]
pub struct Strided<'a, T> {
    /// Where the numbers lie.
    pub items: &'a [T],
    /// The index of the first one.
    pub start: usize,
    /// From one index to the next. It may be negative, or 0.
    pub step: i64,
}

impl<T> Strided<'_, T> {
    /// Whether `count` numbers lie in the array.
    fn holds(&self, count: usize) -> bool {
        if count == 0 {
            return true;
        }
        if self.start >= self.items.len() {
            return false;
        }
        if count == 1 {
            return true;
        }
        // How far the last number may be from the first, and how far one step may go.
        let (room, step) = if self.step < 0 {
            (self.start, 0u64.wrapping_sub(self.step as u64))
        } else {
            (self.items.len() - 1 - self.start, self.step as u64)
        };
        step <= (room / (count - 1)) as u64
    }

    /// Number `i`, for `i` below the checked count.
    fn at(&self, i: usize) -> &T {
        &self.items[(self.start as i64 + i as i64 * self.step) as usize]
    }
}

/// What balls and rounded numbers have in common here.
pub(crate) trait Factor {
    /// The number, or the middle of the ball.
    fn middle(&self) -> &Dyadic;
    /// Whether it is exactly 0.
    fn is_nothing(&self) -> bool;
}

impl Factor for Ball {
    fn middle(&self) -> &Dyadic {
        self.mid()
    }

    fn is_nothing(&self) -> bool {
        self.is_exact() && self.mid().is_zero()
    }
}

impl Factor for Rounded {
    fn middle(&self) -> &Dyadic {
        self.value()
    }

    fn is_nothing(&self) -> bool {
        self.value().is_zero()
    }
}

/// The products of a sum. Number 0 is the start times 1; the lists follow from number 1.
struct Terms<'a, T> {
    start: &'a T,
    one: &'a T,
    xs: &'a Strided<'a, T>,
    ys: &'a Strided<'a, T>,
    /// 1 if the start is exactly 0 and does not count, else 0.
    first: usize,
    /// One more than the last number.
    end: usize,
}

impl<'a, T: Factor> Terms<'a, T> {
    /// # Errors
    /// `Range`: the precision, an index outside its array, or too many products.
    fn new(
        ends: (&'a T, &'a T),
        xs: &'a Strided<'a, T>,
        ys: &'a Strided<'a, T>,
        pairs: usize,
        precision: u64,
    ) -> Result<Terms<'a, T>, Refusal> {
        let (start, one) = ends;
        if !is_precision(precision) || pairs > MAX_PRODUCTS {
            return Err(Refusal::Range);
        }
        if !xs.holds(pairs) || !ys.holds(pairs) {
            return Err(Refusal::Range);
        }
        let first = if start.is_nothing() { 1 } else { 0 };
        if pairs + 1 - first > MAX_PRODUCTS {
            return Err(Refusal::Range);
        }
        Ok(Terms {
            start,
            one,
            xs,
            ys,
            first,
            end: pairs + 1,
        })
    }

    /// The number of products.
    fn count(&self) -> usize {
        self.end - self.first
    }

    fn factors(&self, i: usize) -> (&T, &T) {
        if i == 0 {
            (self.start, self.one)
        } else {
            (self.xs.at(i - 1), self.ys.at(i - 1))
        }
    }
}

/// What the sizes of the products say, before any work.
struct Plan {
    price: Cost,
    /// Every product is cut to a multiple of 2^low.
    low: i64,
    /// The most bits of a factor, or the precision if that is more.
    bits: u64,
}

/// The number of bits of a small count.
fn length(count: usize) -> u64 {
    64 - u64::from((count as u64).leading_zeros())
}

/// Reads the sizes of two or more products. `call` is what each costs beyond a plain product.
///
/// # Errors
/// `Range`: the length of a product, or the highest top.
fn plan<T: Factor>(terms: &Terms<'_, T>, precision: u64, call: u64) -> Result<Plan, Refusal> {
    let count = length(terms.count());
    let window = cost::words_of_bits(precision + 2 * count + 3);
    let mut price = Cost {
        work: cost::CALL + window,
        words: window,
    };
    let (mut top, mut bits) = (NONE, precision);
    let mut i = terms.first;
    while i < terms.end {
        let (x, y) = terms.factors(i);
        let (a, b) = (x.middle(), y.middle());
        let (m, n) = (a.mantissa().bit_len(), b.mantissa().bit_len());
        if m + n > MAX_BITS {
            return Err(Refusal::Range);
        }
        if m != 0 && n != 0 {
            let here = a.exponent() + m as i64 + (b.exponent() + n as i64);
            if here > top {
                top = here;
            }
        }
        if m > bits {
            bits = m;
        }
        if n > bits {
            bits = n;
        }
        let product = cost::product(m, n);
        let one = Cost {
            work: product.work.saturating_add(call + product.words + window),
            words: product.words + window,
        };
        price = cost::plus(price, one);
        i += 1;
    }
    let low = if top == NONE {
        0
    } else if in_range(top) {
        top - (precision + count + 2) as i64
    } else {
        return Err(Refusal::Range);
    };
    Ok(Plan { price, low, bits })
}

/// The sum in units of 2^low, and how many products lost something.
struct Filled {
    sum: BigInt,
    cut: u64,
    /// Every partial sum, rounded, if they were asked for.
    parts: Vec<Rounded>,
}

fn fill<T: Factor, W: Window>(terms: &Terms<'_, T>, low: i64, precision: u64, every: bool) -> Filled {
    let mut window = W::empty();
    let mut cut = 0;
    let mut parts = Vec::new();
    if every && terms.first == 1 {
        parts.push(Rounded::ZERO);
    }
    let mut i = terms.first;
    while i < terms.end {
        let (x, y) = terms.factors(i);
        let (a, b) = (x.middle(), y.middle());
        if !a.is_zero() && !b.is_zero() {
            let lost = if a.top() + b.top() <= low {
                true
            } else {
                window.add(a, b, low)
            };
            if lost {
                cut += 1;
            }
        }
        if every {
            parts.push(rounded::nearest(
                &Exact {
                    mant: window.total(),
                    exp: low,
                },
                precision,
            ));
        }
        i += 1;
    }
    Filled {
        sum: window.total(),
        cut,
        parts,
    }
}

/// The sum in the smallest window that holds it.
fn filled<T: Factor>(terms: &Terms<'_, T>, plan: &Plan, precision: u64, every: bool) -> Filled {
    if plan.bits <= 64 {
        fill::<T, Narrow<2, 4, 6>>(terms, plan.low, precision, every)
    } else if plan.bits <= 128 {
        fill::<T, Narrow<4, 8, 10>>(terms, plan.low, precision, every)
    } else if plan.bits <= 256 {
        fill::<T, Narrow<8, 16, 18>>(terms, plan.low, precision, every)
    } else if plan.bits <= 512 {
        fill::<T, Narrow<16, 32, 34>>(terms, plan.low, precision, every)
    } else {
        fill::<T, Wide>(terms, plan.low, precision, every)
    }
}

/// The higher of two tops.
fn higher(a: i64, b: i64) -> i64 {
    if a >= b { a } else { b }
}

/// The top of the product of a number with this top and a radius, or `NONE`.
fn part_top(is_zero: bool, top: i64, rad: Radius) -> i64 {
    if is_zero || rad.is_zero() {
        NONE
    } else {
        top + rad.top()
    }
}

/// The highest top of a part of the radius, or `NONE` if every ball is exact.
fn spread_top(terms: &Terms<'_, Ball>) -> i64 {
    let mut top = NONE;
    let mut i = terms.first;
    while i < terms.end {
        let (x, y) = terms.factors(i);
        if !x.is_exact() || !y.is_exact() {
            top = higher(top, part_top(x.mid().is_zero(), x.mid().top(), y.rad()));
            top = higher(top, part_top(y.mid().is_zero(), y.mid().top(), x.rad()));
            top = higher(top, part_top(x.is_exact(), x.rad().top(), y.rad()));
        }
        i += 1;
    }
    top
}

/// The parts |a|·s + |b|·r + r·s of every product, each rounded up to a multiple of 2^unit, and the sum to 30 bits.
fn spread(terms: &Terms<'_, Ball>, unit: i64) -> Radius {
    let mut units = 0;
    let mut i = terms.first;
    while i < terms.end {
        let (x, y) = terms.factors(i);
        let (r, s) = (x.rad(), y.rad());
        if !s.is_zero() {
            units += radius::above(x.mid()).units(s, unit) + r.units(s, unit);
        }
        if !r.is_zero() {
            units += radius::above(y.mid()).units(r, unit);
        }
        i += 1;
    }
    Radius::from_units(units, unit)
}

/// What a sum will do, or refuses to do.
fn plan_rounded(terms: &Terms<'_, Rounded>, precision: u64) -> Result<Plan, Refusal> {
    match terms.count() {
        0 => Ok(Plan::single(cost::fixed())),
        1 if terms.first == 0 => Ok(Plan::single(Rounded::new_cost(terms.start.value(), precision)?)),
        1 => {
            let (x, y) = terms.factors(1);
            Ok(Plan::single(x.mul_cost(y, precision)?))
        }
        _ => plan(terms, precision, 0),
    }
}

/// The same for balls, and the unit of the radii.
fn plan_balls(terms: &Terms<'_, Ball>, precision: u64) -> Result<(Plan, i64), Refusal> {
    match terms.count() {
        0 => Ok((Plan::single(cost::fixed()), NONE)),
        1 if terms.first == 0 => Ok((Plan::single(terms.start.round_cost(precision)?), NONE)),
        1 => {
            let (x, y) = terms.factors(1);
            Ok((Plan::single(x.mul_cost(y, precision)?), NONE))
        }
        _ => {
            let plan = plan(terms, precision, cost::CALL)?;
            let top = spread_top(terms);
            if top == NONE {
                return Ok((plan, NONE));
            }
            if !in_range(top) {
                return Err(Refusal::Range);
            }
            // Three parts below 2^35 units for each of 2^26 products fit in 64 bits.
            Ok((plan, top - 35))
        }
    }
}

impl Plan {
    /// A sum of at most one product.
    fn single(price: Cost) -> Plan {
        Plan { price, low: 0, bits: 0 }
    }
}

/// The price of all partial sums: the sum's, and one more rounding for each.
fn price_of_parts(plan: &Plan, terms: &Terms<'_, Rounded>, precision: u64) -> Cost {
    let count = terms.count();
    if count < 2 {
        return plan.price;
    }
    let window = cost::words_of_bits(precision + 2 * length(count) + 3);
    let parts = terms.end as u64;
    cost::plus(
        plan.price,
        Cost {
            work: parts * (cost::CALL + window),
            words: parts * window,
        },
    )
}

impl Rounded {
    /// The cost of [`sum_of_products`](Self::sum_of_products).
    ///
    /// # Errors
    /// `Range`: the precision, an index outside its array, more than [`MAX_PRODUCTS`], the length of a product or the
    /// highest top.
    pub fn sum_of_products_cost(
        start: &Rounded,
        xs: &Strided<'_, Rounded>,
        ys: &Strided<'_, Rounded>,
        pairs: usize,
        precision: u64,
    ) -> Result<Cost, Refusal> {
        let one = Rounded::ONE;
        let terms = Terms::new((start, &one), xs, ys, pairs, precision)?;
        Ok(plan_rounded(&terms, precision)?.price)
    }

    /// `start` + x₀·y₀ + x₁·y₁ + … with `pairs` products, added in one window and rounded once. **It is not the exact sum
    /// rounded once:** with n products (the start counts unless it is 0) it is off by at most
    /// 2^(E − `precision` − 2) and the last rounding, for the highest top E of a product.
    ///
    /// # Errors
    /// See [`sum_of_products_cost`](Self::sum_of_products_cost), and the meter's refusals.
    pub fn sum_of_products<M: Meter + ?Sized>(
        start: &Rounded,
        xs: &Strided<'_, Rounded>,
        ys: &Strided<'_, Rounded>,
        pairs: usize,
        precision: u64,
        budget: &mut M,
    ) -> Result<Rounded, Refusal> {
        let one = Rounded::ONE;
        let terms = Terms::new((start, &one), xs, ys, pairs, precision)?;
        let plan = plan_rounded(&terms, precision)?;
        budget.charge(plan.price)?;
        Ok(match terms.count() {
            0 => Rounded::ZERO,
            1 => single(&terms, precision),
            _ => {
                let filled = filled(&terms, &plan, precision, false);
                rounded::nearest(
                    &Exact {
                        mant: filled.sum,
                        exp: plan.low,
                    },
                    precision,
                )
            }
        })
    }

    /// The cost of [`partial_sums_of_products`](Self::partial_sums_of_products).
    ///
    /// # Errors
    /// See [`sum_of_products_cost`](Self::sum_of_products_cost).
    pub fn partial_sums_of_products_cost(
        start: &Rounded,
        xs: &Strided<'_, Rounded>,
        ys: &Strided<'_, Rounded>,
        pairs: usize,
        precision: u64,
    ) -> Result<Cost, Refusal> {
        let one = Rounded::ONE;
        let terms = Terms::new((start, &one), xs, ys, pairs, precision)?;
        Ok(price_of_parts(&plan_rounded(&terms, precision)?, &terms, precision))
    }

    /// Every partial sum of [`sum_of_products`](Self::sum_of_products) in one pass: first the start alone, then one more
    /// after each product, `pairs` + 1 in all. The last one is the sum. Each is within the sum's bound.
    ///
    /// # Errors
    /// See [`sum_of_products_cost`](Self::sum_of_products_cost), and the meter's refusals.
    pub fn partial_sums_of_products<M: Meter + ?Sized>(
        start: &Rounded,
        xs: &Strided<'_, Rounded>,
        ys: &Strided<'_, Rounded>,
        pairs: usize,
        precision: u64,
        budget: &mut M,
    ) -> Result<Vec<Rounded>, Refusal> {
        let one = Rounded::ONE;
        let terms = Terms::new((start, &one), xs, ys, pairs, precision)?;
        let plan = plan_rounded(&terms, precision)?;
        budget.charge(price_of_parts(&plan, &terms, precision))?;
        if terms.count() > 1 {
            return Ok(filled(&terms, &plan, precision, true).parts);
        }
        let mut parts = Vec::new();
        if terms.first == 1 {
            parts.push(Rounded::ZERO);
        }
        if terms.count() == 1 {
            parts.push(single(&terms, precision));
        }
        Ok(parts)
    }
}

/// The only product, rounded once.
fn single(terms: &Terms<'_, Rounded>, precision: u64) -> Rounded {
    let (x, y) = terms.factors(terms.first);
    rounded::nearest(&round::product(x.value(), y.value()), precision)
}

impl Ball {
    /// The cost of [`sum_of_products`](Self::sum_of_products).
    ///
    /// # Errors
    /// `Range`: the precision, an index outside its array, more than [`MAX_PRODUCTS`], the length of a product, or the
    /// highest top of a product or of a part of the radius.
    pub fn sum_of_products_cost(
        start: &Ball,
        xs: &Strided<'_, Ball>,
        ys: &Strided<'_, Ball>,
        pairs: usize,
        precision: u64,
    ) -> Result<Cost, Refusal> {
        let one = Ball::exact(Dyadic::ONE);
        let terms = Terms::new((start, &one), xs, ys, pairs, precision)?;
        Ok(plan_balls(&terms, precision)?.0.price)
    }

    /// A ball that contains every u + v₀·w₀ + v₁·w₁ + … with `pairs` products, for u in `start` and each v and w in its
    /// ball. The products are added in one window and rounded once.
    ///
    /// # Errors
    /// See [`sum_of_products_cost`](Self::sum_of_products_cost), and the meter's refusals.
    pub fn sum_of_products<M: Meter + ?Sized>(
        start: &Ball,
        xs: &Strided<'_, Ball>,
        ys: &Strided<'_, Ball>,
        pairs: usize,
        precision: u64,
        budget: &mut M,
    ) -> Result<Ball, Refusal> {
        let one = Ball::exact(Dyadic::ONE);
        let terms = Terms::new((start, &one), xs, ys, pairs, precision)?;
        let (plan, unit) = plan_balls(&terms, precision)?;
        budget.charge(plan.price)?;
        Ok(match terms.count() {
            0 => Ball::ZERO,
            1 => {
                let (x, y) = terms.factors(terms.first);
                x.product(y, precision)
            }
            _ => {
                let filled = filled(&terms, &plan, precision, false);
                let radii = if unit == NONE {
                    Radius::ZERO
                } else {
                    spread(&terms, unit)
                };
                // Each cut is less than one unit of the window.
                let cuts = Radius::from_units(filled.cut, plan.low);
                ball::around(
                    &Exact {
                        mant: filled.sum,
                        exp: plan.low,
                    },
                    radii.add_up(cuts),
                    precision,
                )
            }
        })
    }
}
