// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Partial factorization of N − 1 and N + 1 (PRIMES2, `big/partial.rs`): as much of the number factored, as cheaply as
//! possible, for the provers of Pocklington, Morrison and Brillhart–Lehmer–Selfridge (BLS). [`split`] takes the number
//! M = N ± 1, and every prime it returns is a probable prime (`is_prime`, or the word cascade's own BPSW), to be
//! proved later by the prover.
//!
//! The steps, each bounded:
//! 1. the powers of 2, then trial division by the odd primes below 2^16 ([`TRIAL_BOUND`]); a cofactor below the
//!    square of the next prime to try is prime;
//! 2. each part left, from 2^128 up: perfect powers (`BigInt::perfect_power`; below 2^128 the word cascade does this);
//! 3. a part below 2^128: `word::factor::factor_u128`, which tests, splits and certifies it;
//! 4. a part from 2^128 up: strengthened BPSW (`is_prime`); a probable prime is a factor;
//! 5. Pollard's P−1, stage 1 only: a = 2^E mod part, with E the product of the prime powers p^k ≤ 2^16
//!    ([`P_MINUS_1_BITS`] bits), one gcd(a − 1, part) at the end. A gcd of 1 or of the whole part gives nothing, and
//!    the part falls through to rho;
//! 6. Pollard–Brent rho, f(x) = x² + c from x₀ = 2 for c = 1, 2, 3, 4, with a gcd every [`RHO_BATCH`] = 128 products
//!    and at most [`RHO_ITERATIONS`] = 2^16 iterations per c. A batch whose product is 0 modulo the part is walked
//!    again one step at a time.
//!
//! A part that a step splits goes back through steps 2 to 6, as two parts. A part that every step fails to split is
//! left in the cofactor. The loop over parts is bounded: each pass finishes a part, splits one in two, or replaces
//! a perfect power by its root, which takes at most 3·bits(M) passes.
//!
//! **Stopping early.** `bound_bits` is the size of the factored part wanted: once the probable primes found multiply
//! to at least 2^`bound_bits` (counted as the sum of (bits(p) − 1)·e, a lower bound on the bits of their product), the
//! parts not yet worked on go to the cofactor. `u32::MAX` factors as far as the steps go. Trial division always runs
//! to the end first.
//!
//! **Charges.** Every step is charged before it runs, and the budget never gives anything back, so a chain or a
//! loop is charged once before it runs, with [`modmul_chain_cost`] for k products (work × k, words once, and memory
//! is never charged per product):
//! - trial division, per block of 1,024 primes at the size of the cofactor then: `trial_cost`, which is bigint's
//!   `rem_word` figure (the words of the cofactor, 1 word of memory) per prime, so [`trial_division_cost`]
//!   (6,541 primes) at most for the whole of it; each division that finds a factor is charged as `cost::div_rem`;
//! - the powers of 2: `cost::shift`;
//! - perfect powers: `cost::perfect_power`; BPSW and the word cascade charge themselves;
//! - P−1: the product E once per call of [`split`], the first time it is needed (`E_WORDS`² work, `E_WORDS` words, the
//!   schoolbook figure of a product of 6,542 prime powers into [`P_MINUS_1_BITS`] bits); then, per part, the
//!   Montgomery set-up (a remainder of 2·bits by bits), `modpow_cost(E, part)`, and `gcd_cost(a − 1, part)`;
//! - rho, per c: the set-up as above, once per part; the 128-product blocks of the first run, charged each as
//!   `modmul_chain_cost(part, 128)`; a block of the second run as `modmul_chain_cost(part, 2·128)` plus one
//!   `gcd_cost`; the backtracking, as `modmul_chain_cost(part, k)` plus k gcds, for the k ≤ 128 steps of the batch it
//!   walks again. The additions of c and subtractions in f are of the order of a word-pass each, under the cost of
//!   the product they sit in, and are not charged separately;
//! - dividing a part by a factor, and building the cofactor from what is left open: `cost::div_rem`, `cost::pow`,
//!   `cost::mul`.
//!
//! A refusal never yields a wrong `Partial`. It normally ends [`split`] with `Err(Stop)`, dropping what was found. With
//! some budgets below the total of an unrefused run the work still gets through, and [`split`] then gives the full
//! answer.
//!
//! The N ± 1 prover is the caller.

use alloc::vec::Vec;

use rezanova_bigint::cost::{self, Cost};
use rezanova_bigint::{BigInt, MontScratch, MontgomeryCtx, Residue};

use crate::factored::FactorStatus;
use crate::meter::{Meter, Stop, gcd_cost, modmul_chain_cost, modpow_cost, trial_cost};
use crate::outcome::{Primality, Witness};
use crate::word::factor::factor_u128;
use crate::word::small_primes::{TRIAL_COUNT, TRIAL_PRIMES};

/// Every prime below this is tried by trial division; the same figure as the checker's `B` limit.
const TRIAL_BOUND: u32 = 1 << 16;

/// Trial division is charged per block of this many primes.
const TRIAL_BLOCK: usize = 1 << 10;

/// The smallest prime above the trial primes.
const NEXT_PRIME: u64 = 65_537;

/// A part below this has no prime factor below 2^16 and is below the square of the next prime, so it is prime.
const PRIME_BELOW: u64 = NEXT_PRIME * NEXT_PRIME;

/// An upper bound of the bits of E, the product of the prime powers p^k ≤ 2^16 (94,449 bits, about 2^16/ln 2; a test
/// pins the exact value against this).
const P_MINUS_1_BITS: u64 = 94_464;

/// The words of E: 94,464 / 64 = 1,476.
const E_WORDS: u64 = P_MINUS_1_BITS / 64;

/// Rho takes a gcd every this many products.
const RHO_BATCH: u64 = 128;

/// Rho's iteration bound per c.
const RHO_ITERATIONS: u64 = 1 << 16;

/// Rho's values of c in f(x) = x² + c, in order.
const RHO_CS: [u64; 4] = [1, 2, 3, 4];

/// What [`split`] finds of M.
#[allow(dead_code, reason = "Task 10's prover consumes it")]
#[derive(Debug)]
pub(crate) struct Partial {
    /// Probable primes with exponents, ascending, merged.
    pub(crate) factors: Vec<(BigInt, u32)>,
    /// What is left: the product of the parts no step split (or not worked on), 1 if nothing is left. M is the
    /// product of the factors' powers and the cofactor, and no factor divides the cofactor.
    pub(crate) cofactor: BigInt,
    /// Every prime below this was divided out of M (2^16 once trial division ran, 0 when M < 2 gave no work).
    pub(crate) trial_bound: u32,
}

/// The work of trial division by every odd prime below 2^16 on a number the size of `n`: bigint's `rem_word` figure
/// times the 6,541 primes.
#[allow(dead_code, reason = "the tests state the figure")]
pub(crate) fn trial_division_cost(n: &BigInt) -> Cost {
    trial_cost(n, TRIAL_COUNT as u64)
}

/// The work and the larger of the two memory figures: two steps run one after the other.
fn plus(a: Cost, b: Cost) -> Cost {
    Cost {
        work: a.work.saturating_add(b.work),
        words: a.words.max(b.words),
    }
}

/// The cost of preparing a Montgomery context for the odd `n`: the remainder of 2·bits by bits that gives R².
fn setup_cost(n: &BigInt) -> Cost {
    let w = cost::words(n);
    Cost {
        work: w.saturating_add(1).saturating_mul(w),
        words: w.saturating_mul(2).saturating_add(2),
    }
}

/// The cost of one block of the product phase of rho: 2 products per iteration and a gcd.
fn block_cost(n: &BigInt, len: u64) -> Cost {
    plus(modmul_chain_cost(n, 2 * len), gcd_cost(n, n))
}

/// E, the product of the prime powers p^k ≤ 2^16, by a product tree.
fn p_minus_1_exponent() -> BigInt {
    let mut powers: Vec<BigInt> = Vec::with_capacity(TRIAL_COUNT + 1);
    // The largest power of each prime that is at most 2^16.
    for p in core::iter::once(2u64).chain(TRIAL_PRIMES.iter().map(|&p| u64::from(p))) {
        let mut power = p;
        // At most 16 steps.
        while power * p <= u64::from(TRIAL_BOUND) {
            power *= p;
        }
        powers.push(BigInt::from(power));
    }
    // The tree has about 13 levels.
    while powers.len() > 1 {
        powers = powers
            .chunks(2)
            .map(|pair| {
                if pair.len() == 2 {
                    &pair[0] * &pair[1]
                } else {
                    pair[0].clone()
                }
            })
            .collect();
    }
    powers.pop().unwrap_or(BigInt::ONE)
}

/// What the loop over parts has found so far.
struct State {
    /// Probable primes found, unmerged.
    factors: Vec<(BigInt, u32)>,
    /// Parts no step split, and parts not worked on, with exponents.
    open: Vec<(BigInt, u32)>,
    /// Parts still to work on, with exponents.
    stack: Vec<(BigInt, u32)>,
    /// A lower bound on the bits of the primes found.
    bits: u64,
    /// E, once built.
    exponent: Option<BigInt>,
}

impl State {
    /// A probable prime `p` to the power `e`.
    fn prime(&mut self, p: BigInt, e: u32) {
        let bits = p.bit_len().saturating_sub(1).saturating_mul(u64::from(e));
        self.bits = self.bits.saturating_add(bits);
        self.factors.push((p, e));
    }

    /// The part `whole` = `factor` · other, as two parts of exponent `e`.
    fn two_parts(&mut self, factor: BigInt, whole: &BigInt, e: u32, m: &mut dyn Meter) -> Result<(), Stop> {
        m.charge(cost::div_rem(whole, &factor))?;
        // `factor` divides `whole`: it came from a gcd, a remainder of 0 or the root of a square. If it did not, the
        // part stays whole in the cofactor rather than give a wrong split.
        let Some(other) = whole.div_exact(&factor) else {
            self.open.push((whole.clone(), e));
            return Ok(());
        };
        self.stack.push((factor, e));
        self.stack.push((other, e));
        Ok(())
    }
}

/// Splits the part `c` (odd, with no prime factor below 2^16) raised to `e`.
fn work_on(c: BigInt, e: u32, state: &mut State, m: &mut dyn Meter) -> Result<(), Stop> {
    if c.is_one() {
        return Ok(());
    }
    // 1. A part below 65537² with no factor below 2^16 is prime.
    if c.to_u64().is_some_and(|small| small < PRIME_BELOW) {
        state.prime(c, e);
        return Ok(());
    }
    // 3. Below 2^128: BPSW first, which spares a prime part the cascade's certificate; then the word cascade, which
    // takes perfect powers itself.
    if let Some(word) = c.to_u128() {
        match crate::is_prime(&c, m) {
            Primality::Probable(_) => {
                state.prime(c, e);
                return Ok(());
            }
            Primality::Composite(Witness::Factor(f)) if f > BigInt::ONE && f < c => {
                return state.two_parts(f, &c, e, m);
            }
            Primality::Undecided(effort) => {
                if let Some(stop) = effort.stop {
                    return Err(stop);
                }
            }
            _ => {}
        }
        let factorization = factor_u128(word, m);
        for f in factorization.factors {
            let exponent = f.exponent.saturating_mul(e);
            match f.status {
                FactorStatus::Prime(_) | FactorStatus::Probable(_) => state.prime(f.value, exponent),
                FactorStatus::Composite(effort) | FactorStatus::Undecided(effort) => {
                    if let Some(stop) = effort.stop {
                        return Err(stop);
                    }
                    state.open.push((f.value, exponent));
                }
            }
        }
        return Ok(());
    }
    // 2. Perfect powers.
    m.charge(cost::perfect_power(&c))?;
    if let Some((root, k)) = c.perfect_power()
        && k > 1
    {
        let k = u32::try_from(k).unwrap_or(u32::MAX);
        state.stack.push((root, e.saturating_mul(k)));
        return Ok(());
    }
    // 4. Strengthened BPSW.
    match crate::is_prime(&c, m) {
        Primality::Probable(_) => {
            state.prime(c, e);
            return Ok(());
        }
        Primality::Composite(Witness::Factor(f)) if f > BigInt::ONE && f < c => return state.two_parts(f, &c, e, m),
        Primality::Undecided(effort) => {
            if let Some(stop) = effort.stop {
                return Err(stop);
            }
        }
        _ => {}
    }
    // 5 and 6 share one Montgomery context.
    m.charge(setup_cost(&c))?;
    let Some(ctx) = MontgomeryCtx::new(&c) else {
        state.open.push((c, e));
        return Ok(());
    };
    if let Some(g) = p_minus_1(&c, &ctx, state, m)? {
        return state.two_parts(g, &c, e, m);
    }
    for k in RHO_CS {
        if let Some(g) = rho(&c, &ctx, k, m)? {
            return state.two_parts(g, &c, e, m);
        }
    }
    state.open.push((c, e));
    Ok(())
}

/// Pollard's P−1, stage 1: gcd(2^E − 1, c), if it is neither 1 nor c.
fn p_minus_1(c: &BigInt, ctx: &MontgomeryCtx, state: &mut State, m: &mut dyn Meter) -> Result<Option<BigInt>, Stop> {
    if state.exponent.is_none() {
        m.charge(Cost {
            work: E_WORDS * E_WORDS,
            words: E_WORDS,
        })?;
        state.exponent = Some(p_minus_1_exponent());
    }
    let Some(e) = state.exponent.as_ref() else {
        return Ok(None);
    };
    m.charge(modpow_cost(e, c))?;
    let Some(a) = ctx.mod_pow(&BigInt::from(2), e) else {
        return Ok(None);
    };
    let a_minus_1 = &a - &BigInt::ONE;
    m.charge(gcd_cost(&a_minus_1, c))?;
    let g = a_minus_1.gcd(c);
    Ok((!g.is_one() && g != *c).then_some(g))
}

/// y ← y² + k, in Montgomery form.
fn step(ctx: &MontgomeryCtx, k: &Residue, y: &mut Residue, scratch: &mut MontScratch) {
    ctx.square_assign(y, scratch);
    ctx.add_assign(y, k);
}

/// Pollard–Brent rho with f(x) = x² + k from x₀ = 2: the factor found, if it is neither 1 nor c.
///
/// y runs ahead r steps, then the differences x − y over the next r steps are multiplied together with a gcd every
/// [`RHO_BATCH`] products; r doubles each round. A gcd of c backtracks one step at a time over the last batch.
///
/// x, y and the product of the differences are residues of `ctx`; a number leaves the form only for a gcd.
fn rho(c: &BigInt, ctx: &MontgomeryCtx, k: u64, m: &mut dyn Meter) -> Result<Option<BigInt>, Stop> {
    let mut scratch = MontScratch::default();
    let k = ctx.enter(&BigInt::from(k));
    let mut y = ctx.enter(&BigInt::from(2));
    let (mut x, mut ys) = (y.clone(), y.clone());
    let mut q = ctx.one();
    let mut difference = ctx.zero();
    let mut g = BigInt::ONE;
    let (mut last, mut iterations, mut r) = (0, 0, 1u64);
    // The bound covers the first run and the product phase. The backtracking, not counted in it, walks the last batch
    // again, so a c can take 2^16 + 128 steps.
    let bound = RHO_ITERATIONS;
    // At most 2^16 rounds: each runs at least one iteration, or ends the search.
    'search: for _ in 0..bound {
        x.clone_from(&y);
        let mut ahead = r;
        // At most 2^9 passes per round: r < 2^16 and each pass runs up to 128 iterations, or ends the search.
        while ahead > 0 {
            let len = ahead.min(RHO_BATCH).min(bound - iterations);
            if len == 0 {
                break 'search;
            }
            m.charge(modmul_chain_cost(c, len))?;
            for _ in 0..len {
                step(ctx, &k, &mut y, &mut scratch);
            }
            ahead -= len;
            iterations += len;
        }
        let mut done = 0;
        // As above, at most 2^9 passes.
        while done < r {
            let len = (r - done).min(RHO_BATCH).min(bound - iterations);
            if len == 0 {
                break 'search;
            }
            m.charge(block_cost(c, len))?;
            ys.clone_from(&y);
            for _ in 0..len {
                step(ctx, &k, &mut y, &mut scratch);
                ctx.sub_into(&mut difference, &x, &y);
                ctx.mul_assign(&mut q, &difference, &mut scratch);
            }
            iterations += len;
            done += len;
            last = len;
            g = ctx.leave(&q).gcd(c);
            if !g.is_one() {
                break 'search;
            }
        }
        r = r.saturating_mul(2);
    }
    if g == *c && last > 0 {
        // The batch's product reached 0 modulo c: walk it again one step at a time.
        m.charge(plus(
            modmul_chain_cost(c, last),
            Cost {
                work: gcd_cost(c, c).work.saturating_mul(last),
                words: gcd_cost(c, c).words,
            },
        ))?;
        // At most 128 steps.
        for _ in 0..last {
            step(ctx, &k, &mut ys, &mut scratch);
            ctx.sub_into(&mut difference, &x, &ys);
            g = ctx.leave(&difference).gcd(c);
            if !g.is_one() {
                break;
            }
        }
    }
    Ok((!g.is_one() && g != *c).then_some(g))
}

/// Trial division of the odd `n` by the odd primes below 2^16, block by block, with the primes found going to
/// `state`. What is left: 1, or a part with no prime factor below 2^16.
fn trial_division(n: BigInt, state: &mut State, m: &mut dyn Meter) -> Result<BigInt, Stop> {
    let mut rest = n;
    for primes in TRIAL_PRIMES.chunks(TRIAL_BLOCK) {
        if rest.is_one() {
            break;
        }
        // The next prime to try: a part below its square has no factor to find.
        let next = u64::from(primes[0]);
        if rest.to_u64().is_some_and(|small| small < next * next) {
            state.prime(rest, 1);
            return Ok(BigInt::ONE);
        }
        m.charge(trial_cost(&rest, primes.len() as u64))?;
        for &p in primes {
            let p = u64::from(p);
            let mut e = 0u32;
            // At most bits(n) divisions over all the primes.
            while rest.rem_euclid_u64(p) == Some(0) {
                let divisor = BigInt::from(p);
                m.charge(cost::div_rem(&rest, &divisor))?;
                rest = &rest / &divisor;
                e += 1;
            }
            if e > 0 {
                state.prime(BigInt::from(p), e);
            }
        }
    }
    if rest.to_u64().is_some_and(|small| small < PRIME_BELOW) && rest > BigInt::ONE {
        state.prime(rest, 1);
        return Ok(BigInt::ONE);
    }
    Ok(rest)
}

/// Splits `n` = N ± 1 as far as the steps in the module documentation go. `bound_bits` is the number of bits of
/// factored part wanted (`u32::MAX` for as much as the steps find).
///
/// # Errors
/// The meter's refusal, from the first charge it refuses.
#[allow(dead_code, reason = "Task 10's prover consumes it")]
pub(crate) fn split(n: &BigInt, bound_bits: u32, m: &mut dyn Meter) -> Result<Partial, Stop> {
    if *n <= BigInt::ONE {
        return Ok(Partial {
            factors: Vec::new(),
            cofactor: n.clone(),
            trial_bound: 0,
        });
    }
    let mut state = State {
        factors: Vec::new(),
        open: Vec::new(),
        stack: Vec::new(),
        bits: 0,
        exponent: None,
    };
    let mut rest = n.clone();
    // 1. The powers of 2.
    if let Some(twos) = rest.trailing_zeros()
        && twos > 0
    {
        m.charge(cost::shift(&rest, twos))?;
        rest = rest.shr_floor(twos);
        state.prime(BigInt::from(2), u32::try_from(twos).unwrap_or(u32::MAX));
    }
    let rest = trial_division(rest, &mut state, m)?;
    state.stack.push((rest, 1));
    let target = u64::from(bound_bits);
    // At most 3·bits(n) passes (see the module documentation).
    for _ in 0..n.bit_len().saturating_mul(3).saturating_add(3) {
        if state.bits >= target {
            break;
        }
        let Some((part, e)) = state.stack.pop() else {
            break;
        };
        work_on(part, e, &mut state, m)?;
    }
    // Parts not worked on go to the cofactor with the parts no step split.
    let mut left = core::mem::take(&mut state.open);
    left.append(&mut state.stack);
    let mut cofactor = BigInt::ONE;
    for (part, e) in left {
        if e > 1 {
            m.charge(cost::pow(&part, u64::from(e)))?;
        }
        let power = part.pow(u64::from(e));
        m.charge(cost::mul(&cofactor, &power))?;
        cofactor = &cofactor * &power;
    }
    let mut found = core::mem::take(&mut state.factors);
    found.sort_by(|a, b| a.0.cmp(&b.0));
    let mut factors: Vec<(BigInt, u32)> = Vec::with_capacity(found.len());
    for (p, e) in found {
        match factors.last_mut() {
            Some((last, total)) if *last == p => *total = total.saturating_add(e),
            _ => factors.push((p, e)),
        }
    }
    // Parts from one split are not coprime: a prime found in one part can divide another that stayed open (an early
    // stop, or an unsplit part). Move every such copy from the cofactor to the exponent, so that no factor divides it.
    // Trial division took every prime below 2^16 out already. At most bits(n) divisions, and one failed test a factor.
    for (p, e) in &mut factors {
        if cofactor.is_one() {
            break;
        }
        if p.bit_len() <= 16 {
            continue;
        }
        loop {
            m.charge(cost::div_rem(&cofactor, p))?;
            let (quotient, rest) = cofactor.div_rem_trunc(p);
            if !rest.is_zero() {
                break;
            }
            cofactor = quotient;
            *e = e.saturating_add(1);
        }
    }
    Ok(Partial {
        factors,
        cofactor,
        trial_bound: TRIAL_BOUND,
    })
}

#[cfg(test)]
#[path = "partial_tests.rs"]
mod tests;
