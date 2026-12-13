// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2a: a profile of the work meter for measurements (feature `profile`, never in the product). The slow-runs plan
//! (user, 2026-12-09) has each wave profile the runs it claims at its start; W2 claims L430 over ℂ.
//!
//! - **Work by file:** every unit charged to a context, by the source file that called the charge (`Ctx::tick` and
//!   the charges built on it are `#[track_caller]` under this feature).
//! - **Factorizations over ℤ:** each square-free factorization's degree, number of modular factors, the subsets
//!   Zassenhaus's recombination tried, and the work it took.
//!
//! The records are kept per thread; [`take`] returns and clears them. Without the feature nothing here is compiled,
//! and with it no result and no work count changes: the profile only observes.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::finite_field::{fp_distinct_degree, fp_from_big, fp_is_square_free, fp_monic};
use crate::core::algebra::integer::irem;
use crate::core::algebra::modular::word_prime;
use crate::core::execution::{Ctx, Res};

/// One square-free factorization over ℤ.
#[derive(Clone, Debug, Default)]
pub struct FactorRecord {
    /// The polynomial's degree.
    pub degree: usize,
    /// The number of modular factors at the chosen prime (1 when the polynomial is irreducible there).
    pub modular: usize,
    /// The subsets Zassenhaus's recombination tried.
    pub subsets: u64,
    /// The work the whole factorization took.
    pub work: u64,
    /// Whether it finished (false when the budget stopped it).
    pub finished: bool,
    /// The largest k with f(x) = g(x^k) (1 when f cannot be deflated).
    pub deflation: u64,
    /// The modular factor counts at the first ten suitable primes (observed on a separate context).
    pub counts: Vec<usize>,
    /// The degrees a factor over ℤ could have, by Musser's intersection of the degree sets at those primes (0 and n
    /// included): 2 means irreducibility is proved by them.
    pub possible_degrees: usize,
}

/// The records taken by [`take`].
#[derive(Debug, Default)]
pub struct Profile {
    /// Work by the source file of the charge's caller.
    pub work_by_file: BTreeMap<&'static str, u64>,
    /// Every factorization over ℤ, in order.
    pub factors: Vec<FactorRecord>,
    /// W2b: every search for the zeros of a polynomial with algebraic coefficients, in order.
    pub algebraic: Vec<AlgebraicRecord>,
    /// W2b: every norm over the tensor product (`norm_polynomial`): its degree n, the tensor dimension ∏dᵢ, its work
    /// and whether a zero search was open (false for CAD's fibers).
    pub norms: Vec<(usize, usize, u64, bool)>,
    /// W2b: every exact zero decision by certified disks and Liouville's bound (`decide_value`): its work and whether
    /// the value was zero (the costly case, refined down to the bound).
    pub liouville: Vec<(u64, bool)>,
    /// W2c: every polynomial in several variables met where a multivariate factorizer would be wired, in order.
    pub shapes: Vec<ShapeRecord>,
    /// W2d: calls and inclusive work by section.
    pub sections: BTreeMap<&'static str, (u64, u64)>,
    /// W2d Gate 0: exclusive work by section (a section's work less that of the sections opened inside it).
    pub exclusive: BTreeMap<&'static str, u64>,
    /// W2d Gate 0: counted events by key: calls, work, and how many were flagged (a key's own meaning).
    pub counts: BTreeMap<&'static str, (u64, u64, u64)>,
    /// W2d Gate 0: the heaviest fibres over sample points with an algebraic coordinate (at most [`FIBRES_KEPT`]).
    pub fibres: Vec<FibreCapture>,
    /// W2d Gate 0: the homogeneity of every decomposition's atoms, in order.
    pub homogeneity: Vec<Homogeneity>,
    /// W2d Gate 0: the verifier's legal orders tried on their own contexts: the order, its work, whether it finished,
    /// its projection's sotd and number of polynomials.
    pub orders: Vec<(String, u64, bool, u64, usize)>,
    /// W2e Gate 0: every pass over a zero-dimensional quotient, in order, as far as each got.
    pub systems: Vec<SystemsRecord>,
}

/// W2e Gate 0: one pass over a zero-dimensional quotient: "solver" (`zero_dimensional_points`) or "verifier"
/// (`verify_polynomial_certificate`). Values are noted as the pass reaches them, so a stopped pass shows how far it
/// got: "width" (variables, an exclusion's included), "basis" (the Gröbner basis's polynomials), "basis_terms",
/// "basis_bits" (the largest bit length of a numerator or denominator in it), "d" (the normal set's size),
/// "matrix_bits", "hermite_bits", "rank", "real" (the signature), "eliminant_degree", "eliminant_bits" and "rur_bits".
#[derive(Clone, Debug, Default)]
pub struct SystemsRecord {
    /// "solver" or "verifier".
    pub site: &'static str,
    /// The values noted, by key.
    pub values: BTreeMap<&'static str, u64>,
}

/// W2d Gate 0: how many of the heaviest fibres a profile keeps.
pub const FIBRES_KEPT: usize = 12;

/// W2d Gate 0: one fibre over a sample point with an algebraic coordinate, kept for replay.
#[derive(Clone, Debug)]
pub struct FibreCapture {
    /// Its inclusive work in the run.
    pub work: u64,
    /// The level-k polynomial.
    pub f: crate::core::cad::recursive::RPoly,
    /// Its level.
    pub k: usize,
    /// The sample point's k − 1 coordinates.
    pub alpha: Vec<crate::core::representation::evaluate::ExactValue>,
}

/// W2d Gate 0: whether a decomposition's atoms are homogeneous (each atom's monomials of one degree in a set S of
/// variables, and some atom of positive degree in S).
#[derive(Clone, Copy, Debug, Default)]
pub struct Homogeneity {
    /// The number of variables.
    pub n: usize,
    /// The number of free variables (the first ones).
    pub free: usize,
    /// The largest set of bound variables the atoms are homogeneous in (0 for none).
    pub bound: usize,
    /// The largest set of free variables (at least two) the atoms are homogeneous in (0 for none).
    pub free_set: usize,
    /// Whether the atoms are weighted-homogeneous in the bound variables with weights in 1…4, not all equal, when
    /// they are not homogeneous in them.
    pub weighted: bool,
}

/// W2c: one polynomial at a wiring point of the multivariate factorizer: "cad" (a primitive part in Lazard's
/// projection), "cells" (a primitive part in the one-parameter cells) or "product" (a polynomial side the zero-product
/// split sees, in the target and the parameters, not written as a product).
#[derive(Clone, Debug, Default)]
pub struct ShapeRecord {
    /// The wiring point.
    pub site: &'static str,
    /// The partial degrees of the variables present, the main variable first.
    pub degrees: Vec<usize>,
    /// The total degree.
    pub total: usize,
    /// The number of terms.
    pub terms: usize,
    /// The largest bit length of a coefficient's numerator or denominator.
    pub bits: u64,
    /// The number of irreducible factors over ℚ of a univariate image in the main variable, at the first of eight
    /// points that keeps the degree with a square-free image (observed on a separate context). It bounds the
    /// polynomial's own number of factors of positive degree in the main variable; 1 proves it irreducible. None when
    /// no point qualified.
    pub image_factors: Option<usize>,
    /// The terms as text, to count distinct polynomials.
    pub key: String,
}

/// W2b: one search for the zeros of a polynomial with algebraic coefficients (`decision/univariate.rs::zeros_of`).
#[derive(Clone, Debug, Default)]
pub struct AlgebraicRecord {
    /// "one generator" (dynamic evaluation in ℚ(γ)) or "tensor" (the tensor-product norm with Liouville's filter).
    pub path: &'static str,
    /// The polynomial's degree.
    pub degree: usize,
    /// The minimal polynomials of its non-rational coefficients, distinct, as text.
    pub generators: Vec<String>,
    /// The norm's degree (n times the tensor dimension).
    pub norm_degree: usize,
    /// Work by phase: "norm", "factor", "gcd", "roots", "assign".
    pub phases: BTreeMap<&'static str, u64>,
    /// The whole search's work.
    pub work: u64,
    /// Roots of the norm's factors examined.
    pub candidates: usize,
    /// Of those, the ones decided one by one (by disks or Liouville's bound).
    pub decided: usize,
    /// The zeros found.
    pub zeros: usize,
    /// deg(γ₁ + 2γ₂ + 3γ₃ + …) over the non-rational coefficients, observed on a separate context: at most [K:ℚ],
    /// equal when that sum is primitive (None when not observed).
    pub field_degree: Option<usize>,
}

thread_local! {
    static PROFILE: RefCell<Profile> = RefCell::new(Profile::default());
    static OPEN: RefCell<Vec<FactorRecord>> = const { RefCell::new(Vec::new()) };
    static OPEN_ALGEBRAIC: RefCell<Vec<AlgebraicRecord>> = const { RefCell::new(Vec::new()) };
    /// Set while the profile observes on its own context, so that work is not tallied as the run's.
    static OBSERVING: RefCell<bool> = const { RefCell::new(false) };
    /// W2d Gate 0: the open sections' children's inclusive work, innermost last.
    static STACK: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
    /// W2d Gate 0: whether the verifier tries every legal order on its own context.
    static TRY_ORDERS: RefCell<bool> = const { RefCell::new(false) };
    /// W2d: decomposition settings every new context of this thread takes instead of the default.
    static CAD: RefCell<Option<crate::core::cad::CadSettings>> = const { RefCell::new(None) };
    /// Factoring settings every new context of this thread takes instead of the default (measurements only).
    static FACTORING: RefCell<Option<crate::core::algebra::factor::Factoring>> = const { RefCell::new(None) };
    /// W2e (decision 81): a wall-clock cut for measurements, never in the product: when it comes, the work charged
    /// since the clock was last read, and whether it came.
    static DEADLINE: Cell<Option<std::time::Instant>> = const { Cell::new(None) };
    static SINCE_CLOCK: Cell<u64> = const { Cell::new(0) };
    static CUT: Cell<bool> = const { Cell::new(false) };
}

/// W2e (decision 81): every context on this thread stops once `deadline` has passed (or never again with `None`), as
/// if its work had run out. A measurement's ceiling only: the product never builds the `profile` feature.
pub fn set_deadline(deadline: Option<std::time::Instant>) {
    DEADLINE.set(deadline);
    SINCE_CLOCK.set(0);
    CUT.set(false);
}

/// Whether the deadline stopped the run since it was set.
pub fn was_cut() -> bool {
    CUT.get()
}

/// Whether the deadline has passed; the clock is read once per 2²⁰ units charged.
pub fn past_deadline(units: u64) -> bool {
    let Some(deadline) = DEADLINE.get() else {
        return false;
    };
    if CUT.get() {
        return true;
    }
    let since = SINCE_CLOCK.get() + units;
    if since < 1 << 20 {
        SINCE_CLOCK.set(since);
        return false;
    }
    SINCE_CLOCK.set(0);
    if std::time::Instant::now() >= deadline {
        CUT.set(true);
        return true;
    }
    false
}

/// Makes every new context on this thread use `f` (or the default again with `None`), so a whole service run can be
/// measured with other factoring settings.
pub fn set_factoring_override(f: Option<crate::core::algebra::factor::Factoring>) {
    FACTORING.with(|o| *o.borrow_mut() = f);
}

/// W2d: makes every new context on this thread use `c` for the decomposition (or the default again with `None`).
pub fn set_cad_override(c: Option<crate::core::cad::CadSettings>) {
    CAD.with(|o| *o.borrow_mut() = c);
}

/// The decomposition override, if any.
pub fn cad_override() -> Option<crate::core::cad::CadSettings> {
    CAD.with(|o| *o.borrow())
}

/// The override, if any.
pub fn factoring_override() -> Option<crate::core::algebra::factor::Factoring> {
    FACTORING.with(|o| *o.borrow())
}

/// Records `units` of work charged from `file`.
pub fn charge(file: &'static str, units: u64) {
    if OBSERVING.with(|o| *o.borrow()) {
        return;
    }
    PROFILE.with(|p| *p.borrow_mut().work_by_file.entry(file).or_default() += units);
}

/// A factorization of `f` (primitive, square-free, degree ≥ 1) begins. What deflation and more primes would give is
/// observed here on a separate context, so the run's own work is not touched.
pub fn factor_begin(f: &[BigInt]) {
    if OBSERVING.with(|o| *o.borrow()) {
        return;
    }
    let degree = f.len().saturating_sub(1);
    let deflation = f
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(_, c)| !c.is_zero())
        .fold(0u64, |g, (i, _)| gcd(g, i as u64))
        .max(1);
    OBSERVING.with(|o| *o.borrow_mut() = true);
    let (counts, possible_degrees) = observe_primes(f).unwrap_or_default();
    OBSERVING.with(|o| *o.borrow_mut() = false);
    OPEN.with(|o| {
        o.borrow_mut().push(FactorRecord {
            degree,
            deflation,
            counts,
            possible_degrees,
            ..FactorRecord::default()
        })
    });
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// Modular factor counts at the first ten suitable primes, and the size of Musser's degree-set intersection.
fn observe_primes(f: &[BigInt]) -> Res<(Vec<usize>, usize)> {
    let n = f.len() - 1;
    let mut ctx = Ctx::new(u64::MAX / 4, u64::MAX / 4);
    let lc = &f[n];
    let mut possible = vec![true; n + 1];
    let mut counts = Vec::new();
    let mut index = 0;
    while counts.len() < 10 {
        let Some(p) = word_prime(&mut ctx, index)? else { break };
        index += 1;
        if irem(&mut ctx, lc, &BigInt::from(p))?.is_zero() {
            continue;
        }
        let raw = fp_from_big(&mut ctx, f, p)?;
        let fp = fp_monic(&mut ctx, &raw, p)?;
        if fp.len() - 1 != n || !fp_is_square_free(&mut ctx, &fp, p)? {
            continue;
        }
        let mut sums = vec![false; n + 1];
        sums[0] = true;
        let mut count = 0;
        for (poly, d) in fp_distinct_degree(&mut ctx, &fp, p)? {
            for _ in 0..(poly.len() - 1) / d {
                count += 1;
                for s in (d..=n).rev() {
                    sums[s] = sums[s] || sums[s - d];
                }
            }
        }
        for (k, ok) in possible.iter_mut().enumerate() {
            *ok = *ok && sums[k];
        }
        counts.push(count);
    }
    Ok((counts, possible.iter().filter(|&&b| b).count()))
}

/// The open factorization found `count` modular factors.
pub fn factor_modular(count: usize) {
    if OBSERVING.with(|o| *o.borrow()) {
        return;
    }
    OPEN.with(|o| {
        if let Some(r) = o.borrow_mut().last_mut() {
            r.modular = count;
        }
    });
}

/// The open factorization's recombination tried one more subset.
pub fn factor_subset() {
    if OBSERVING.with(|o| *o.borrow()) {
        return;
    }
    OPEN.with(|o| {
        if let Some(r) = o.borrow_mut().last_mut() {
            r.subsets += 1;
        }
    });
}

/// The open factorization ends, after `work` units, finished or stopped.
pub fn factor_end(work: u64, finished: bool) {
    if OBSERVING.with(|o| *o.borrow()) {
        return;
    }
    let Some(mut record) = OPEN.with(|o| o.borrow_mut().pop()) else {
        return;
    };
    record.work = work;
    record.finished = finished;
    PROFILE.with(|p| p.borrow_mut().factors.push(record));
}

/// W2b: a zero search for a polynomial with algebraic coefficients begins. The degree of γ₁ + 2γ₂ + … is observed
/// here on a separate context (only when ∏ deg γᵢ ≤ 64), so the run's own work and refinements are not touched.
pub fn algebraic_begin(coefficients: &[crate::core::representation::evaluate::ExactValue]) {
    use crate::core::representation::evaluate::ExactValue;
    let mut generators: Vec<String> = Vec::new();
    let mut values = Vec::new();
    for c in coefficients {
        if let ExactValue::Algebraic(r) = c {
            let text = r.poly().iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",");
            if !generators.contains(&text) {
                generators.push(text);
            }
            values.push(r.clone());
        }
    }
    let product: usize = values.iter().map(|r| r.poly().len() - 1).product();
    OBSERVING.with(|o| *o.borrow_mut() = true);
    let field_degree = if values.is_empty() || product > 64 {
        None
    } else {
        observe_field_degree(&values).ok()
    };
    OBSERVING.with(|o| *o.borrow_mut() = false);
    OPEN_ALGEBRAIC.with(|o| {
        o.borrow_mut().push(AlgebraicRecord {
            degree: coefficients.len().saturating_sub(1),
            generators,
            field_degree,
            ..AlgebraicRecord::default()
        })
    });
}

fn observe_field_degree(values: &[crate::core::algebraic::root_of::RootOf]) -> Res<usize> {
    use crate::core::algebraic::arithmetic::{add, scale};
    let mut ctx = Ctx::new(2_000_000_000, u64::MAX / 4);
    let mut theta = values[0].clone();
    for (i, v) in values.iter().enumerate().skip(1) {
        let c = crate::core::algebra::rational::rational(&mut ctx, BigInt::from(i as u64 + 1), BigInt::ONE)?;
        let term = scale(&mut ctx, v, &c)?;
        theta = add(&mut ctx, &theta, &term)?;
    }
    Ok(theta.poly().len() - 1)
}

/// W2b: the open zero search took the given path.
pub fn algebraic_path(path: &'static str) {
    OPEN_ALGEBRAIC.with(|o| {
        if let Some(r) = o.borrow_mut().last_mut() {
            r.path = path;
        }
    });
}

/// W2b: the open zero search spent `units` in a phase.
pub fn algebraic_phase(phase: &'static str, units: u64) {
    OPEN_ALGEBRAIC.with(|o| {
        if let Some(r) = o.borrow_mut().last_mut() {
            *r.phases.entry(phase).or_default() += units;
        }
    });
}

/// W2b: the open zero search examined `candidates` roots and decided `decided` of them one by one.
pub fn algebraic_roots(candidates: usize, decided: usize) {
    OPEN_ALGEBRAIC.with(|o| {
        if let Some(r) = o.borrow_mut().last_mut() {
            r.candidates += candidates;
            r.decided += decided;
        }
    });
}

/// W2b: the open zero search ends with `zeros` zeros after `work` units.
pub fn algebraic_end(zeros: usize, work: u64) {
    let Some(mut record) = OPEN_ALGEBRAIC.with(|o| o.borrow_mut().pop()) else {
        return;
    };
    record.zeros = zeros;
    record.work = work;
    PROFILE.with(|p| p.borrow_mut().algebraic.push(record));
}

/// W2b: a norm over the tensor product of degree n·size took `work` units.
pub fn norm(n: usize, size: usize, work: u64) {
    if OBSERVING.with(|o| *o.borrow()) {
        return;
    }
    let open = OPEN_ALGEBRAIC.with(|o| {
        let mut o = o.borrow_mut();
        if let Some(r) = o.last_mut() {
            r.norm_degree = n * size;
        }
        !o.is_empty()
    });
    PROFILE.with(|p| p.borrow_mut().norms.push((n, size, work, open)));
}

/// W2b: an exact zero decision by Liouville's bound took `work` units; `zero` when the value was zero.
pub fn liouville(work: u64, zero: bool) {
    if OBSERVING.with(|o| *o.borrow()) {
        return;
    }
    PROFILE.with(|p| p.borrow_mut().liouville.push((work, zero)));
}

/// W2c: marks work charged from now on as the profile's own observation (true) or the run's again (false).
pub fn observe(on: bool) {
    OBSERVING.with(|o| *o.borrow_mut() = on);
}

/// W2c: a polynomial met at a wiring point, as terms over ℤ (exponents per variable) with `main` its main variable.
pub fn shape_int(site: &'static str, main: usize, terms: &[(Vec<usize>, BigInt)]) {
    if OBSERVING.with(|o| *o.borrow()) {
        return;
    }
    OBSERVING.with(|o| *o.borrow_mut() = true);
    let mut ctx = Ctx::new(u64::MAX / 4, u64::MAX / 4);
    let rational: Option<Vec<(Vec<usize>, crate::core::algebra::rational::Rational)>> = terms
        .iter()
        .map(|(e, c)| {
            crate::core::algebra::rational::r_from_integer(&mut ctx, c)
                .ok()
                .map(|q| (e.clone(), q))
        })
        .collect();
    OBSERVING.with(|o| *o.borrow_mut() = false);
    if let Some(rational) = rational {
        shape(site, main, &rational);
    }
}

/// W2c: a polynomial met at a wiring point, as terms over ℚ (exponents per variable) with `main` its main variable.
/// Its shape and a univariate image's factor count are observed on a separate context.
pub fn shape(site: &'static str, main: usize, terms: &[(Vec<usize>, crate::core::algebra::rational::Rational)]) {
    if OBSERVING.with(|o| *o.borrow()) || terms.is_empty() {
        return;
    }
    let width = terms.iter().map(|(e, _)| e.len()).max().unwrap_or(0);
    let mut partial = vec![0usize; width];
    let mut total = 0usize;
    let mut bits = 0u64;
    for (e, c) in terms {
        for (i, &k) in e.iter().enumerate() {
            partial[i] = partial[i].max(k);
        }
        total = total.max(e.iter().sum());
        bits = bits.max(c.num.bit_len()).max(c.den.bit_len());
    }
    let mut degrees = vec![partial.get(main).copied().unwrap_or(0)];
    degrees.extend(
        partial
            .iter()
            .enumerate()
            .filter(|&(i, &d)| i != main && d > 0)
            .map(|(_, &d)| d),
    );
    let mut key: Vec<String> = terms
        .iter()
        .map(|(e, c)| format!("{e:?}:{}/{}", c.num, c.den))
        .collect();
    key.sort();
    OBSERVING.with(|o| *o.borrow_mut() = true);
    let image_factors = observe_image(main, width, terms).ok().flatten();
    OBSERVING.with(|o| *o.borrow_mut() = false);
    PROFILE.with(|p| {
        p.borrow_mut().shapes.push(ShapeRecord {
            site,
            degrees,
            total,
            terms: terms.len(),
            bits,
            image_factors,
            key: key.join(" "),
        })
    });
}

/// The factor count over ℚ of the image in the main variable at the first of eight points (the other variables set
/// to 2 + 3a + 5i) that keeps the main degree and gives a square-free image.
fn observe_image(
    main: usize,
    width: usize,
    terms: &[(Vec<usize>, crate::core::algebra::rational::Rational)],
) -> Res<Option<usize>> {
    use crate::core::algebra::rational::{r_add, r_multiply, rational};
    let mut ctx = Ctx::new(u64::MAX / 4, u64::MAX / 4);
    let d = terms
        .iter()
        .map(|(e, _)| e.get(main).copied().unwrap_or(0))
        .max()
        .unwrap_or(0);
    if d == 0 {
        return Ok(None);
    }
    for a in 0..8u64 {
        let mut values = Vec::with_capacity(width);
        for i in 0..width as u64 {
            values.push(rational(&mut ctx, BigInt::from(2 + 3 * a + 5 * i), BigInt::ONE)?);
        }
        let zero = rational(&mut ctx, BigInt::ZERO, BigInt::ONE)?;
        let mut image = vec![zero; d + 1];
        for (e, c) in terms {
            let mut t = c.clone();
            for (i, &k) in e.iter().enumerate() {
                if i == main {
                    continue;
                }
                for _ in 0..k {
                    t = r_multiply(&mut ctx, &t, &values[i])?;
                }
            }
            let m = e.get(main).copied().unwrap_or(0);
            image[m] = r_add(&mut ctx, &image[m], &t)?;
        }
        if image[d].num.is_zero() {
            continue;
        }
        let f = crate::core::algebra::factor::factor_q(&mut ctx, &image)?;
        if f.factors.iter().any(|(_, m)| *m > 1) {
            continue;
        }
        return Ok(Some(f.factors.iter().filter(|(g, _)| g.len() > 1).count()));
    }
    Ok(None)
}

/// Returns this thread's records and clears them.
pub fn take() -> Profile {
    OPEN.with(|o| o.borrow_mut().clear());
    OPEN_ALGEBRAIC.with(|o| o.borrow_mut().clear());
    STACK.with(|s| s.borrow_mut().clear());
    PROFILE.with(|p| std::mem::take(&mut *p.borrow_mut()))
}

fn observing() -> bool {
    OBSERVING.with(|o| *o.borrow())
}

/// Runs `f` as an observation: nothing it does is tallied as the run's (nests).
pub fn observing_in<T>(f: impl FnOnce() -> T) -> T {
    let before = OBSERVING.with(|o| std::mem::replace(&mut *o.borrow_mut(), true));
    let r = f();
    OBSERVING.with(|o| *o.borrow_mut() = before);
    r
}

/// W2d Gate 0: a section opens; [`close`] must follow with the same observation state.
pub fn open() {
    if observing() {
        return;
    }
    STACK.with(|s| s.borrow_mut().push(0));
}

/// W2d: the innermost open section closes after `units` of work, inclusive: its calls and inclusive work, and its
/// exclusive work (less its children's), are recorded under `name`.
pub fn close(name: &'static str, units: u64) {
    if observing() {
        return;
    }
    let children = STACK.with(|s| {
        let mut s = s.borrow_mut();
        let c = s.pop().unwrap_or(0);
        if let Some(top) = s.last_mut() {
            *top += units;
        }
        c
    });
    PROFILE.with(|p| {
        let mut p = p.borrow_mut();
        let e = p.sections.entry(name).or_default();
        e.0 += 1;
        e.1 += units;
        *p.exclusive.entry(name).or_default() += units.saturating_sub(children);
    });
}

/// W2e Gate 0: a pass over a zero-dimensional quotient begins at `site`.
pub fn systems_begin(site: &'static str) {
    if observing() {
        return;
    }
    PROFILE.with(|p| {
        p.borrow_mut().systems.push(SystemsRecord {
            site,
            values: BTreeMap::new(),
        })
    });
}

/// W2e Gate 0: a value of the current pass over a zero-dimensional quotient.
pub fn systems_note(key: &'static str, value: u64) {
    if observing() {
        return;
    }
    PROFILE.with(|p| {
        if let Some(r) = p.borrow_mut().systems.last_mut() {
            r.values.insert(key, value);
        }
    });
}

/// W2e Gate 0: the largest bit length of a numerator or denominator among `values` (0 for none).
pub fn bits<'a>(values: impl IntoIterator<Item = &'a crate::core::algebra::rational::Rational>) -> u64 {
    values
        .into_iter()
        .map(|c| c.num.bit_len().max(c.den.bit_len()))
        .max()
        .unwrap_or(0)
}

/// W2d Gate 0: one event under `key`, with its work and whether it is flagged.
pub fn count(key: &'static str, work: u64, flagged: bool) {
    if observing() {
        return;
    }
    PROFILE.with(|p| {
        let mut p = p.borrow_mut();
        let e = p.counts.entry(key).or_default();
        e.0 += 1;
        e.1 += work;
        e.2 += u64::from(flagged);
    });
}

/// W2d Gate 0: a fibre over a sample point with an algebraic coordinate took `work`; the heaviest are kept.
pub fn fibre(
    work: u64,
    f: &crate::core::cad::recursive::RPoly,
    k: usize,
    alpha: &[crate::core::representation::evaluate::ExactValue],
) {
    if observing() {
        return;
    }
    PROFILE.with(|p| {
        let mut p = p.borrow_mut();
        if p.fibres.len() >= FIBRES_KEPT && p.fibres.last().is_some_and(|x| x.work >= work) {
            return;
        }
        p.fibres.push(FibreCapture {
            work,
            f: f.clone(),
            k,
            alpha: alpha.to_vec(),
        });
        p.fibres.sort_by_key(|x| std::cmp::Reverse(x.work));
        p.fibres.truncate(FIBRES_KEPT);
    });
}

/// The exponent vectors of each atom (level n), the variables numbered from 0.
fn exponents(atoms: &[&crate::core::cad::recursive::RPoly], n: usize) -> Vec<Vec<Vec<usize>>> {
    atoms
        .iter()
        .map(|a| {
            crate::core::cad::recursive::terms(a, n)
                .into_iter()
                .map(|(e, _)| e)
                .collect()
        })
        .collect()
}

/// Whether every atom is homogeneous for the weights `w` (index → weight, 0 outside the set), and some atom has
/// positive weighted degree.
fn homogeneous(atoms: &[Vec<Vec<usize>>], w: &[usize]) -> bool {
    let mut positive = false;
    for monomials in atoms {
        let mut degree = None;
        for e in monomials {
            let d: usize = e.iter().zip(w).map(|(a, b)| a * b).sum();
            match degree {
                None => degree = Some(d),
                Some(x) if x != d => return false,
                _ => {}
            }
        }
        positive |= degree.is_some_and(|d| d > 0);
    }
    positive
}

/// The largest subset (by size, at least `min`) of `vars` the atoms are homogeneous in, 0 for none.
fn largest_set(atoms: &[Vec<Vec<usize>>], n: usize, vars: &[usize], min: usize) -> usize {
    if vars.len() > 8 {
        return 0;
    }
    let mut best = 0;
    for mask in 1u32..(1 << vars.len()) {
        let size = mask.count_ones() as usize;
        if size < min || size <= best {
            continue;
        }
        let mut w = vec![0; n];
        for (i, v) in vars.iter().enumerate() {
            if mask & (1 << i) != 0 {
                w[*v] = 1;
            }
        }
        if homogeneous(atoms, &w) {
            best = size;
        }
    }
    best
}

/// W2d Gate 0: a decomposition of the atoms `atoms` (level n, the first `free` variables free) begins.
pub fn homogeneity(atoms: &[&crate::core::cad::recursive::RPoly], n: usize, free: usize) {
    if observing() {
        return;
    }
    let e = exponents(atoms, n);
    let bound_vars: Vec<usize> = (free..n).collect();
    let free_vars: Vec<usize> = (0..free).collect();
    let bound = largest_set(&e, n, &bound_vars, 1);
    let free_set = largest_set(&e, n, &free_vars, 2);
    let mut weighted = false;
    if bound < bound_vars.len() && (2..=5).contains(&bound_vars.len()) {
        let m = bound_vars.len();
        'search: for code in 0..4usize.pow(m as u32) {
            let mut w = vec![0; n];
            let mut c = code;
            for v in &bound_vars {
                w[*v] = c % 4 + 1;
                c /= 4;
            }
            let first = w[bound_vars[0]];
            if bound_vars.iter().all(|v| w[*v] == first) {
                continue;
            }
            if homogeneous(&e, &w) {
                weighted = true;
                break 'search;
            }
        }
    }
    PROFILE.with(|p| {
        p.borrow_mut().homogeneity.push(Homogeneity {
            n,
            free,
            bound,
            free_set,
            weighted,
        })
    });
}

/// W2d Gate 0: makes the verifier try every legal order on its own context (measurements only).
pub fn set_try_orders(on: bool) {
    TRY_ORDERS.with(|t| *t.borrow_mut() = on);
}

/// Whether the verifier tries every legal order.
pub fn try_orders() -> bool {
    TRY_ORDERS.with(|t| *t.borrow())
}

/// W2d Gate 0: the verifier tried `order` on its own context.
pub fn order_tried(order: String, work: u64, finished: bool, sotd: u64, polys: usize) {
    PROFILE.with(|p| p.borrow_mut().orders.push((order, work, finished, sotd, polys)));
}

/// W2d Gate 0: the shape of W2b's field for the algebraic coordinates of a sample point (decision 45).
#[derive(Clone, Debug, Default)]
pub struct FieldShape {
    /// The distinct algebraic coordinates.
    pub generators: usize,
    /// Their degrees over ℚ.
    pub degrees: Vec<usize>,
    /// [ℚ(θ):ℚ].
    pub degree: usize,
    /// The largest bit length of a numerator or denominator in θ's minimal polynomial.
    pub defining_bits: u64,
    /// The largest bit length of a numerator or denominator in a coordinate's image in θ.
    pub image_bits: u64,
    /// The work the build took on its own context.
    pub work: u64,
    /// Whether it finished within the context's budget.
    pub finished: bool,
}

fn bits_of(list: &[crate::core::algebra::rational::Rational]) -> u64 {
    list.iter()
        .map(|q| {
            crate::core::algebra::integer::bit_length(&q.num).max(crate::core::algebra::integer::bit_length(&q.den))
        })
        .max()
        .unwrap_or(0)
}

/// W2d Gate 0: builds W2b's field for the algebraic coordinates of `alpha` on its own context (`work` units at
/// most), as an observation.
pub fn field_shape(alpha: &[crate::core::representation::evaluate::ExactValue], work: u64) -> FieldShape {
    use crate::core::algebraic::root_of::RootOf;
    use crate::core::representation::evaluate::ExactValue;
    let mut gens: Vec<RootOf> = Vec::new();
    for v in alpha {
        if let ExactValue::Algebraic(r) = v
            && !gens.iter().any(|g| g.poly() == r.poly())
        {
            gens.push(r.clone());
        }
    }
    let mut shape = FieldShape {
        generators: gens.len(),
        degrees: gens.iter().map(|g| g.poly().len() - 1).collect(),
        ..FieldShape::default()
    };
    if gens.is_empty() {
        return shape;
    }
    observing_in(|| {
        let mut ctx = Ctx::new(work, u64::MAX / 4);
        ctx.skip_root_ids_to(top_root_id(alpha));
        let mut store = crate::core::representation::expression::ExpressionStore::new(ctx);
        let r = crate::core::decision::primitive_element::primitive_element(&mut store, &gens);
        shape.work = store.ctx.usage().0;
        if let Ok(p) = r {
            shape.finished = true;
            shape.degree = p.field.m.len() - 1;
            shape.defining_bits = bits_of(&p.field.m);
            shape.image_bits = p.images.iter().map(|i| bits_of(i)).max().unwrap_or(0);
        }
    });
    shape
}

/// W2d Gate 0: today's fibre of a captured case again, on its own context (`work` units at most), as an
/// observation: its work and whether it finished.
pub fn replay_fibre(c: &FibreCapture, work: u64) -> (u64, bool) {
    observing_in(|| {
        let mut ctx = Ctx::new(work, u64::MAX / 4);
        ctx.skip_root_ids_to(top_root_id(&c.alpha));
        let mut store = crate::core::representation::expression::ExpressionStore::new(ctx);
        let r = crate::core::cad::fiber::fiber_roots(&mut store, &c.f, c.k, &c.alpha);
        (store.ctx.usage().0, r.is_ok())
    })
}

/// The largest root identity among a point's algebraic coordinates.
fn top_root_id(alpha: &[crate::core::representation::evaluate::ExactValue]) -> u64 {
    use crate::core::algebraic::root_of::RootOf;
    use crate::core::representation::evaluate::ExactValue;
    alpha
        .iter()
        .map(|v| match v {
            ExactValue::Algebraic(RootOf::Real(r)) => r.id,
            _ => 0,
        })
        .max()
        .unwrap_or(0)
}
