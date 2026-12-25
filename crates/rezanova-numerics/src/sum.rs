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

// By hand: the numbers themselves need not be `Copy`.
impl<T> Clone for Strided<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Strided<'_, T> {}

impl<'a, T> Strided<'a, T> {
    /// How far one step goes, in either direction.
    fn width(self) -> u64 {
        if self.step < 0 {
            0u64.wrapping_sub(self.step as u64)
        } else {
            self.step as u64
        }
    }

    /// Whether `count` numbers lie in the array.
    fn holds(self, count: usize) -> bool {
        if count == 0 {
            return true;
        }
        if self.start >= self.items.len() {
            return false;
        }
        if count == 1 {
            return true;
        }
        // How far the last number may be from the first.
        let room = if self.step < 0 {
            self.start
        } else {
            self.items.len() - 1 - self.start
        };
        self.width() <= (room / (count - 1)) as u64
    }

    /// Number `i`, for `i` below the checked count.
    fn at(self, i: usize) -> &'a T {
        let far = (i as u64 * self.width()) as usize;
        let index = if self.step < 0 {
            self.start - far
        } else {
            self.start + far
        };
        &self.items[index]
    }
}

/// What balls and rounded numbers have in common here.
pub(crate) trait Factor {
    /// The number, or the middle of the ball.
    fn middle(&self) -> &Dyadic;
    /// The radius; 0 for a rounded number.
    fn radius(&self) -> Radius;
    /// What a product of its own costs.
    ///
    /// # Errors
    /// `Range`.
    fn single_cost(&self, other: &Self, precision: u64) -> Result<Cost, Refusal>;
    /// What rounding costs.
    ///
    /// # Errors
    /// `Range`.
    fn rounding_cost(&self, precision: u64) -> Result<Cost, Refusal>;
    /// The product alone, rounded once. Its price has not been refused.
    fn single(&self, other: &Self, precision: u64) -> Self;
    /// This number rounded. Its price has not been refused.
    fn rounding(&self, precision: u64) -> Self;
    /// What a product in a long sum costs beyond a plain one.
    const EXTRA: u64;
}

impl Factor for Ball {
    const EXTRA: u64 = cost::CALL;

    fn middle(&self) -> &Dyadic {
        self.mid()
    }

    fn radius(&self) -> Radius {
        self.rad()
    }

    fn single_cost(&self, other: &Ball, precision: u64) -> Result<Cost, Refusal> {
        self.mul_cost(other, precision)
    }

    fn rounding_cost(&self, precision: u64) -> Result<Cost, Refusal> {
        self.round_cost(precision)
    }

    fn single(&self, other: &Ball, precision: u64) -> Ball {
        self.product(other, precision)
    }

    fn rounding(&self, precision: u64) -> Ball {
        self.rounded(precision)
    }
}

impl Factor for Rounded {
    const EXTRA: u64 = 0;

    fn middle(&self) -> &Dyadic {
        self.value()
    }

    fn radius(&self) -> Radius {
        Radius::ZERO
    }

    fn single_cost(&self, other: &Rounded, precision: u64) -> Result<Cost, Refusal> {
        self.mul_cost(other, precision)
    }

    fn rounding_cost(&self, precision: u64) -> Result<Cost, Refusal> {
        Rounded::new_cost(self.value(), precision)
    }

    fn single(&self, other: &Rounded, precision: u64) -> Rounded {
        rounded::nearest(&round::product(self.value(), other.value()), precision)
    }

    fn rounding(&self, precision: u64) -> Rounded {
        rounded::nearest(&round::exact(self.value(), false), precision)
    }
}

/// The products of a sum. Number 0 is the start times 1; the lists follow from number 1.
struct Terms<'a, T> {
    start: &'a T,
    one: &'a T,
    xs: Strided<'a, T>,
    ys: Strided<'a, T>,
    /// 1 if the start is exactly 0 and does not count, else 0.
    first: usize,
    /// One more than the last number.
    end: usize,
}

impl<T> Clone for Terms<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Terms<'_, T> {}

impl<'a, T: Factor> Terms<'a, T> {
    /// # Errors
    /// `Range`: the precision, an index outside its array, or too many products.
    fn new(
        ends: (&'a T, &'a T),
        xs: Strided<'a, T>,
        ys: Strided<'a, T>,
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
        // A start that is exactly 0 is no product.
        let first = if start.middle().is_zero() && start.radius().is_zero() {
            1
        } else {
            0
        };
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
    fn count(self) -> usize {
        self.end - self.first
    }

    fn factors(self, i: usize) -> (&'a T, &'a T) {
        if i == 0 {
            (self.start, self.one)
        } else {
            (self.xs.at(i - 1), self.ys.at(i - 1))
        }
    }
}

/// What a sum will do, from the sizes of its products alone.
struct Plan {
    price: Cost,
    /// Every product is cut to a multiple of 2^low.
    low: i64,
    /// Every part of the radius is rounded up to a multiple of 2^unit.
    unit: i64,
    /// The most bits of a factor, or the precision if that is more.
    bits: u64,
}

/// The sizes of one product, or the highest of several and their price.
struct Sizes {
    /// The top of the product, or [`NONE`].
    top: i64,
    /// The highest top of a part of the radius, or [`NONE`].
    spread: i64,
    /// The bits of the longer factor.
    bits: u64,
    /// The bits of the product.
    length: u64,
    price: Cost,
}

/// The number of bits of a small count.
fn length(count: usize) -> u64 {
    64 - u64::from((count as u64).leading_zeros())
}

/// The words of the window for a sum of `count` products.
fn window_words(precision: u64, count: usize) -> u64 {
    cost::words_of_bits(precision + 2 * length(count) + 3)
}

/// The higher of two tops.
fn higher(a: i64, b: i64) -> i64 {
    if a >= b { a } else { b }
}

/// The top of a radius, or [`NONE`].
fn radius_top(rad: Radius) -> i64 {
    if rad.is_zero() { NONE } else { rad.top() }
}

/// The top of a product, or [`NONE`] if one factor has none. Two factors at the limit of the exponents have a top too large
/// for 64 bits: it stays at the largest number, which [`place`] refuses.
fn product_top(a: i64, b: i64) -> i64 {
    if a == NONE || b == NONE {
        NONE
    } else {
        a.saturating_add(b)
    }
}

/// `top - below`, or 0 if there is no top.
///
/// # Errors
/// `Range`: the top is too near the limit.
fn place(top: i64, below: u64) -> Result<i64, Refusal> {
    if top == NONE {
        Ok(0)
    } else if in_range(top) {
        Ok(top - below as i64)
    } else {
        Err(Refusal::Range)
    }
}

/// The higher of two lengths.
fn longer(a: u64, b: u64) -> u64 {
    if a >= b { a } else { b }
}

/// The top of a number of `bits` bits, or [`NONE`] for 0.
fn number_top(x: &Dyadic, bits: u64) -> i64 {
    if bits == 0 { NONE } else { x.exponent() + bits as i64 }
}

impl Sizes {
    /// The sizes of x · y, and its price in a window of `window` words.
    fn of<T: Factor>(x: &T, y: &T, window: u64) -> Sizes {
        let (m, n) = (x.middle().mantissa().bit_len(), y.middle().mantissa().bit_len());
        let (a, b) = (number_top(x.middle(), m), number_top(y.middle(), n));
        let (r, s) = (radius_top(x.radius()), radius_top(y.radius()));
        let product = cost::product(m, n);
        Sizes {
            top: product_top(a, b),
            spread: higher(higher(product_top(a, s), product_top(b, r)), product_top(r, s)),
            bits: longer(m, n),
            length: m + n,
            price: Cost {
                work: product.work.saturating_add(T::EXTRA + product.words + window),
                words: product.words + window,
            },
        }
    }

    fn join(self, other: Sizes) -> Sizes {
        Sizes {
            top: higher(self.top, other.top),
            spread: higher(self.spread, other.spread),
            bits: longer(self.bits, other.bits),
            length: longer(self.length, other.length),
            price: cost::plus(self.price, other.price),
        }
    }
}

impl<T: Factor> Terms<'_, T> {
    fn sizes(self, i: usize, window: u64) -> Sizes {
        let (x, y) = self.factors(i);
        Sizes::of(x, y, window)
    }

    /// The sizes of all products together.
    fn all_sizes(self, precision: u64, window: u64) -> Sizes {
        let mut all = Sizes {
            top: NONE,
            spread: NONE,
            bits: precision,
            length: 0,
            price: Cost {
                work: cost::CALL + window,
                words: window,
            },
        };
        let mut i = self.first;
        while i < self.end {
            all = all.join(self.sizes(i, window));
            i += 1;
        }
        all
    }

    /// The price of a sum of at most one product.
    ///
    /// # Errors
    /// `Range`, as for that one operation.
    fn short_price(self, precision: u64) -> Result<Cost, Refusal> {
        if self.count() == 0 {
            return Ok(cost::fixed());
        }
        if self.first == 0 {
            return self.start.rounding_cost(precision);
        }
        let (x, y) = self.factors(1);
        x.single_cost(y, precision)
    }

    /// The only product.
    fn short(self, precision: u64) -> T {
        if self.first == 0 {
            return self.start.rounding(precision);
        }
        let (x, y) = self.factors(1);
        x.single(y, precision)
    }
}

/// Reads the sizes of all products.
///
/// # Errors
/// `Range`: the length of a product, or the highest top of a product or of a part of the radius.
fn plan<T: Factor>(terms: Terms<'_, T>, precision: u64) -> Result<Plan, Refusal> {
    let count = terms.count();
    if count < 2 {
        return Ok(Plan {
            price: terms.short_price(precision)?,
            low: 0,
            unit: 0,
            bits: 0,
        });
    }
    let all = terms.all_sizes(precision, window_words(precision, count));
    if all.length > MAX_BITS {
        return Err(Refusal::Range);
    }
    Ok(Plan {
        price: all.price,
        low: place(all.top, precision + length(count) + 2)?,
        // Three parts below 2^35 units for each of 2^26 products fit in 64 bits.
        unit: place(all.spread, 35)?,
        bits: all.bits,
    })
}

/// The parts of the radius that one product gives.
fn spread<T: Factor>(x: &T, y: &T, unit: i64) -> u64 {
    let (r, s) = (x.radius(), y.radius());
    let first = if s.is_zero() {
        0
    } else {
        radius::above(x.middle()).units(s, unit) + r.units(s, unit)
    };
    let second = if r.is_zero() {
        0
    } else {
        radius::above(y.middle()).units(r, unit)
    };
    first + second
}

/// A pass over the products, up to one of them.
struct Pass<W> {
    window: W,
    /// How many products lost something.
    cut: u64,
    /// The parts |a|·s + |b|·r + r·s, each rounded up to a multiple of 2^unit.
    units: u64,
}

impl<W: Window> Pass<W> {
    fn take<T: Factor>(&mut self, terms: Terms<'_, T>, i: usize, plan: &Plan) {
        let (x, y) = terms.factors(i);
        if self.lose(x.middle(), y.middle(), plan.low) {
            self.cut += 1;
        }
        self.units += spread(x, y, plan.unit);
    }

    /// Adds a · b; says whether something was lost.
    fn lose(&mut self, a: &Dyadic, b: &Dyadic, low: i64) -> bool {
        if a.is_zero() || b.is_zero() {
            return false;
        }
        // Below the window's end nothing is left of it.
        if a.top() + b.top() <= low {
            true
        } else {
            self.window.add(a, b, low)
        }
    }

    /// The sum so far, rounded.
    fn rounded(&self, low: i64, precision: u64) -> Rounded {
        rounded::nearest(
            &Exact {
                mant: self.window.total(),
                exp: low,
            },
            precision,
        )
    }
}

/// What a pass over all products gives.
struct Filled {
    /// The sum in units of 2^low.
    sum: BigInt,
    cut: u64,
    units: u64,
    /// Every partial sum, rounded, if they were asked for.
    parts: Vec<Rounded>,
}

fn fill<T: Factor, W: Window>(terms: Terms<'_, T>, plan: &Plan, precision: u64, every: bool) -> Filled {
    let mut pass = Pass {
        window: W::empty(),
        cut: 0,
        units: 0,
    };
    let mut parts = Vec::new();
    if every && terms.first == 1 {
        parts.push(Rounded::ZERO);
    }
    let mut i = terms.first;
    while i < terms.end {
        pass.take(terms, i, plan);
        if every {
            parts.push(pass.rounded(plan.low, precision));
        }
        i += 1;
    }
    Filled {
        sum: pass.window.total(),
        cut: pass.cut,
        units: pass.units,
        parts,
    }
}

/// The pass with the smallest window that holds the sum.
fn filled<T: Factor>(terms: Terms<'_, T>, plan: &Plan, precision: u64, every: bool) -> Filled {
    if plan.bits <= 64 {
        fill::<T, Narrow<2, 4, 6>>(terms, plan, precision, every)
    } else if plan.bits <= 128 {
        fill::<T, Narrow<4, 8, 10>>(terms, plan, precision, every)
    } else if plan.bits <= 256 {
        fill::<T, Narrow<8, 16, 18>>(terms, plan, precision, every)
    } else if plan.bits <= 512 {
        fill::<T, Narrow<16, 32, 34>>(terms, plan, precision, every)
    } else {
        fill::<T, Wide>(terms, plan, precision, every)
    }
}

/// The price of all partial sums: the sum's, and one more rounding for each.
fn price_of_parts(plan: &Plan, terms: Terms<'_, Rounded>, precision: u64) -> Cost {
    let count = terms.count();
    if count < 2 {
        return plan.price;
    }
    let window = window_words(precision, count);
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
        xs: Strided<'_, Rounded>,
        ys: Strided<'_, Rounded>,
        pairs: usize,
        precision: u64,
    ) -> Result<Cost, Refusal> {
        let one = Rounded::ONE;
        let terms = Terms::new((start, &one), xs, ys, pairs, precision)?;
        Ok(plan(terms, precision)?.price)
    }

    /// `start` + x₀·y₀ + x₁·y₁ + … with `pairs` products, added in one window and rounded once. **It is not the exact sum
    /// rounded once:** with n products (the start counts unless it is 0) it is off by at most
    /// 2^(E − `precision` − 2) and the last rounding, for the highest top E of a product.
    ///
    /// # Errors
    /// See [`sum_of_products_cost`](Self::sum_of_products_cost), and the meter's refusals.
    pub fn sum_of_products<M: Meter + ?Sized>(
        start: &Rounded,
        xs: Strided<'_, Rounded>,
        ys: Strided<'_, Rounded>,
        pairs: usize,
        precision: u64,
        budget: &mut M,
    ) -> Result<Rounded, Refusal> {
        let one = Rounded::ONE;
        let terms = Terms::new((start, &one), xs, ys, pairs, precision)?;
        let plan = plan(terms, precision)?;
        budget.charge(plan.price)?;
        Ok(match terms.count() {
            0 => Rounded::ZERO,
            1 => terms.short(precision),
            _ => {
                let filled = filled(terms, &plan, precision, false);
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
        xs: Strided<'_, Rounded>,
        ys: Strided<'_, Rounded>,
        pairs: usize,
        precision: u64,
    ) -> Result<Cost, Refusal> {
        let one = Rounded::ONE;
        let terms = Terms::new((start, &one), xs, ys, pairs, precision)?;
        Ok(price_of_parts(&plan(terms, precision)?, terms, precision))
    }

    /// Every partial sum of [`sum_of_products`](Self::sum_of_products) in one pass: first the start alone, then one more
    /// after each product, `pairs` + 1 in all. The last one is the sum. Each is within the sum's bound.
    ///
    /// # Errors
    /// See [`sum_of_products_cost`](Self::sum_of_products_cost), and the meter's refusals.
    pub fn partial_sums_of_products<M: Meter + ?Sized>(
        start: &Rounded,
        xs: Strided<'_, Rounded>,
        ys: Strided<'_, Rounded>,
        pairs: usize,
        precision: u64,
        budget: &mut M,
    ) -> Result<Vec<Rounded>, Refusal> {
        let one = Rounded::ONE;
        let terms = Terms::new((start, &one), xs, ys, pairs, precision)?;
        let plan = plan(terms, precision)?;
        budget.charge(price_of_parts(&plan, terms, precision))?;
        if terms.count() > 1 {
            return Ok(filled(terms, &plan, precision, true).parts);
        }
        let mut parts = Vec::new();
        if terms.first == 1 {
            parts.push(Rounded::ZERO);
        }
        if terms.count() == 1 {
            parts.push(terms.short(precision));
        }
        Ok(parts)
    }
}

impl Ball {
    /// The cost of [`sum_of_products`](Self::sum_of_products).
    ///
    /// # Errors
    /// `Range`: the precision, an index outside its array, more than [`MAX_PRODUCTS`], the length of a product, or the
    /// highest top of a product or of a part of the radius.
    pub fn sum_of_products_cost(
        start: &Ball,
        xs: Strided<'_, Ball>,
        ys: Strided<'_, Ball>,
        pairs: usize,
        precision: u64,
    ) -> Result<Cost, Refusal> {
        let one = Ball::exact(Dyadic::ONE);
        let terms = Terms::new((start, &one), xs, ys, pairs, precision)?;
        Ok(plan(terms, precision)?.price)
    }

    /// A ball that contains every u + v₀·w₀ + v₁·w₁ + … with `pairs` products, for u in `start` and each v and w in its
    /// ball. The products are added in one window and rounded once.
    ///
    /// # Errors
    /// See [`sum_of_products_cost`](Self::sum_of_products_cost), and the meter's refusals.
    pub fn sum_of_products<M: Meter + ?Sized>(
        start: &Ball,
        xs: Strided<'_, Ball>,
        ys: Strided<'_, Ball>,
        pairs: usize,
        precision: u64,
        budget: &mut M,
    ) -> Result<Ball, Refusal> {
        let one = Ball::exact(Dyadic::ONE);
        let terms = Terms::new((start, &one), xs, ys, pairs, precision)?;
        let plan = plan(terms, precision)?;
        budget.charge(plan.price)?;
        Ok(match terms.count() {
            0 => Ball::ZERO,
            1 => terms.short(precision),
            _ => {
                let filled = filled(terms, &plan, precision, false);
                let radii = Radius::from_units(filled.units, plan.unit);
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
