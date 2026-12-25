// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The prover for integers of any size (PRIMES2 §6, `big/prove.rs`): certificates built from the partial
//! factorizations of N − 1 and N + 1, with the steps of Brillhart, Lehmer and Selfridge, "New primality criteria and
//! factorizations of 2^m ± 1", *Math. Comp.* 29 (1975) ("BLS"), and Morrison, *Math. Comp.* 29 (1975), that
//! [`check`](fn@crate::check) accepts. This is untrusted search: [`check`](fn@crate::check) decides.
//!
//! [`prove`]:
//! 1. below 2^128 it is [`prove_u128`], with its answers and its work; a negative n is `Composite(Small)`;
//! 2. from 2^128 up, strengthened BPSW ([`is_prime`]) first, whose `Composite` and `Undecided` answers are passed on,
//!    except that a composite rejected by the base-2 test gets `Factor(g)` when g = gcd(2^(n−1) − 1, n) is proper.
//!    This catches the odd prime powers n = p^k that pass BPSW's square check: (p − 1) | (n − 1), so 2^(n−1) ≡ 1
//!    (mod p) and p | g; g = n would need 2^(p−1) ≡ 1 (mod p^k), that is a Wieferich prime p (1093, 3511), and
//!    then BPSW's witness stands. One power and one gcd, charged first (refused, BPSW's witness stands), so about
//!    one more base-2 test. Any other BPSW witness means n passed the base-2 strong test, so 2^(n−1) ≡ 1 and g = n:
//!    nothing is computed for it;
//! 3. a probable prime N is certified as below. A factor of N ± 1 that the chosen step uses, from 2^16 up, is proved
//!    first: below 2^128 by [`prove_u128`] (a Pratt tree), from 2^128 up by the same procedure, recursively (`split`
//!    already ran BPSW on it). Each prime is proved at most once and its nodes reused, and one whose proof fails is
//!    remembered as failed.
//!
//! **Splitting N ± 1** (`big/partial.rs`), in rounds; after each round that changed a side, the steps are tried:
//! - round 0: trial division only (`split` with a target of 0 bits), on both sides;
//! - round 1: the side whose cofactor is smaller (N − 1 on a tie), split until t = ⌈(bits(N) − 16)/3⌉ bits of
//!   probable primes are found: with B = 2^16 and F ≥ 2^t, B·F³ > N, so Theorem 7 or 19 holds once they are proved;
//! - round 2: the other side, likewise;
//! - rounds 3 and 4: the same sides with no early stop, for a side whose split may have stopped early (it found t bits
//!   with a cofactor left), which matters once a factor's proof has failed.
//!
//! A round whose side was not cut short (a cofactor of 1, or a split that ran to the end) is skipped.
//!
//! **The step.** F₁ | N − 1 and F₂ | N + 1 are the products of the probable primes found, without those known to
//! fail; every prime below 2^16 is among them, so R₁ = (N − 1)/F₁ and R₂ = (N + 1)/F₂ have no prime factor below
//! B₁ = B₂ = 2^16, the trial bound. The first form whose inequality and outcome hold with all of them is taken,
//! cheapest first:
//! 1. `pocklington`: Corollary 1 (F₁² > N), then Corollary 3 ((B₁F₁)² > N, R₁ > 1);
//! 2. `morrison`: Corollary 8 ((F₂ − 1)² > N), then Corollary 10 ((B₂F₂ − 1)² > N, R₂ > 1);
//! 3. `bls-cube`: Theorem 5 with m = 1, then Theorem 7 with B₁ (both with R₁ > 1);
//! 4. `bls-cube-plus`: Theorem 17 with m = 1, then Theorem 19 with B₂ (both with R₂ > 1);
//! 5. `bls-combined`: Theorem 20, with R₁, R₂ > 1 and m as BLS's Remark 3 to Theorem 5 chooses it: large enough that
//!    the inequality holds and no larger, since each step of m costs a λ division, so the smallest m ≥ 1 with
//!    N < G(B₁B₂F₁F̄₂ + 1), if it is at most 2^16.
//!
//! The steps with a bound carry m = 1, as the checker requires. Theorems 5 and 17 run with m = 1 only, which needs no
//! λ test: their right sides grow with m up to m = F + r/2 (Remark 3), so for an R > 1 the bound forms with
//! B = 2^16 cover what a larger m would, and a step with F < 2^16 cannot reach N ≥ 2^128 at any m.
//!
//! This choice is also spec §6's feasibility test: it uses the theorems' own inequalities, Theorem 20's last, and it
//! is made before any factor is proved. FLINT's lcm(F₁, F₂)³ > N is not used, as it would discard the bounds'
//! advantage. Once a form holds with every factor, it lists as few primes as its inequality allows ([`fewest`]): each
//! listed prime costs a modular power of N's size in `prove` and again in `check`. 2 is always listed; the others go
//! whole into F or into R, and a form with a bound takes B as the smallest prime of its side left out (the trial
//! bound if there is none below it), so that R keeps no prime factor below B. The factors listed are then proved; if
//! one fails, it joins its cofactor (a prime of 2^16 up, so the bounds stay true) and the choice is made again.
//!
//! **Witnesses** (conditions (I) and (II)): for each divisor d of N − 1 (the primes of F₁, then R₁ for (II)), the
//! smallest a ≥ 2 with a^(N−1) ≡ 1 and (a^((N−1)/d) − 1, N) = 1, never N − 1 (a ≤ 2^16 + 1 < N − 1). Candidates run
//! a = 2, 3, … for all the divisors still open at once: with E their product, b = a^((N−1)/E), b^E ≡ 1 is the Fermat
//! test, and the powers b^(E/d) come from a product tree (b^(∏ right half) for the left half, and so on), in about
//! log₂ of the count powers of E's size. For the divisor 2, a with (a/N) = 1 is passed over: for a prime N,
//! a^((N−1)/2) ≡ (a/N) (Euler's criterion). The gcds are taken together: one gcd of the product of the
//! a^((N−1)/d) − 1 modulo N, and one each only when that one is not 1, which a prime N never needs.
//!
//! **Lucas pairs** (conditions (III) and (IV)), sharing one D, the smallest of 5, −7, 9, −11, … with (D/N) = −1; then,
//! for each divisor d of N + 1 (the primes of F₂, then R₂ for (IV)), the first P = 1, 3, 5, … (P ≡ D (mod 2), so
//! Q = (P² − D)/4 is an integer) with Q ≠ 0, N | U_(N+1) and (U_((N+1)/d), N) = 1. For d = 2 the pair needs
//! (Q/N) = −1: for a prime N, U_((N+1)/2) ≡ 0 exactly when (Q/N) = 1. As for the witnesses, each P serves all the
//! divisors still open, through U_(jk)(P, Q) = U_k(P, Q)·U_j(V_k, Q^k): one chain to k = (N + 1)/E, then a tree over
//! the divisors, by the chain of p. 628 of BLS (doubling, and a side-step with halving modulo the odd N); the gcds
//! are taken together, as for the witnesses.
//!
//! **Answers** for a probable prime N: `Prime` with the certificate; `Composite` with `Base(a)` when a^(N−1) ≢ 1, or
//! `Factor(g)` for a proper divisor met on the way (a gcd with a^((N−1)/d) − 1, with Q, with D, with a U term, or a
//! λ divisor of Theorem 20); otherwise `Undecided`, with one ledger entry, [`Method::PartialFactor`], whose `params`
//! are the bits of the products of the probable primes the last splits of N − 1 and N + 1 found, and the bits of N.
//! A refused charge gives `Undecided` with the stop and that entry (or BPSW's own answer if it came during BPSW),
//! never `Composite`, and never a certificate. After a refusal the prover starts no further step of its own, and
//! nothing more reaches the caller's meter: PRIMES1's word cascade inside `split` carries on after a refused charge
//! (to its next certification, and `split` to its next part), so the prover's meter refuses every later charge
//! itself, without passing it on, and those stop at their next charge. A probable prime with no pair or witness
//! within the bounds, one for which N ∤ U_(N+1), or one above [`MAX_PROOF_BITS`] is `Undecided`. In debug builds a
//! certificate is run through [`check`](fn@crate::check) before it is returned (`debug_assert!`).
//!
//! **Charges**, each before its step, on the caller's meter: BPSW, `split` and `prove_u128` charge themselves; the
//! Montgomery set-up of each N as `split` charges it; forming F and R (a power and a product per factor and one
//! division) as `parts_cost`; each theorem's inequality as `inequality_cost`, and its square test as `isqrt_cost`;
//! every product of divisors as bigint's `mul`, every exact division as `div_rem`, every power as `modpow_cost`,
//! every gcd and Jacobi symbol as `gcd_cost` and `jacobi_cost`; each Lucas chain as `modmul_chain_cost` with its exact
//! count of products (3 per doubling, 4 per side-step, and those of the step beside it), and the product before a
//! joint gcd likewise; Theorem 20's λ test as an inequality and its divisions as one block; and moving a failed
//! factor to its cofactor as bigint's `pow` and `mul`.
//!
//! **Bounds.** Each search tries at most [`SEARCH_BOUND`] = 2^16 candidates; m and the λ test at most 2^16; in each
//! of the five rounds the choice is made at most once per factor plus once, and each choice tests at most two families
//! of lists by two bisections each, about 2·log₂(count + 1) + 2 lists a family; a product tree has about log₂(count) levels; the recursion is at most [`MAX_DEPTH`] = 64 levels deep
//! (a factor deeper than that counts as failed), and each prime is proved at most once.
//!
//! `split` returns its probable primes without the certificates its word cascade made for some of them below 2^128,
//! so `prove_u128` makes them again when a step uses those factors.

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::cost::{self, Cost};
use rezanova_bigint::{BigInt, MontgomeryCtx};

use super::partial::split;
use super::prime::is_prime;
use super::symbols::jacobi;
use crate::cert::{Bound1, Bound2, Certificate, MAX_PROOF_BITS, NMinus1, NPlus1, Node};
use crate::meter::{Meter, Stop, gcd_cost, isqrt_cost, jacobi_cost, modmul_chain_cost, modpow_cost};
use crate::outcome::{Attempt, Effort, Method, Primality, Witness};
use crate::word::pratt::prove_u128;

/// Factors below 2^`LEAF_BITS` are proved by the checker's trial division and need no node.
const LEAF_BITS: u64 = 16;

/// The most candidates any search tries: witnesses, discriminants and Lucas pairs.
const SEARCH_BOUND: u32 = 1 << 16;

/// The largest m of a `bls-combined` step, the checker's limit.
const MAX_M: u32 = 1 << 16;

/// The levels of recursion: numbers are certified at depths 0 to `MAX_DEPTH` − 1, and a factor from 2^128 up of a
/// number at the last depth counts as failed.
const MAX_DEPTH: u32 = 64;

/// Proves `n` prime with a certificate that [`check`](fn@crate::check) accepts, or shows it composite (see the module
/// documentation).
///
/// - Below 2^128: [`prove_u128`], with the same answer and the same work.
/// - From 2^128 up: `Prime` with a certificate of `pocklington`, `morrison`, `bls-cube`, `bls-cube-plus` and
///   `bls-combined` steps over the factors' own certificates (Pratt below 2^128); `Composite` with BPSW's witness, or
///   `Factor(g)` with g = gcd(2^(n−1) − 1, n) when BPSW named base 2 and g is proper (odd prime powers among them),
///   or the witness the proof met (`Base(a)` or a proper `Factor`); or
///   `Undecided` with the effort spent, its ledger holding a [`Method::PartialFactor`] entry once N ± 1 were split.
///   A refused charge never gives `Composite` or `Prime`. n < 0 gives `Composite(Small)`.
///
/// A `Prime(c)` result counts as proved only once [`check(&c)`](fn@crate::check) is true and `c.prime()` is n. This
/// function checks it only in debug builds, so checking belongs to the caller, at the trust boundary.
pub fn prove(n: &BigInt, m: &mut dyn Meter) -> Primality {
    if n.is_negative() {
        return Primality::Composite(Witness::Small);
    }
    if let Some(word) = n.to_u128() {
        return prove_u128(word, m);
    }
    let mut meter = Latched {
        inner: m,
        work: 0,
        stop: None,
    };
    match is_prime(n, &mut meter) {
        // The prime test never proves; the certificate is made here.
        Primality::Probable(_) | Primality::Prime(_) => {}
        Primality::Composite(witness) => return Primality::Composite(sharpen(n, witness, &mut meter)),
        undecided @ Primality::Undecided(_) => return undecided,
    }
    let mut prover = Prover {
        meter,
        proofs: BTreeMap::new(),
        found: [0, 0],
    };
    let result = prover.certify(n, 0);
    let Prover { meter, found, .. } = prover;
    match result {
        Ok(nodes) if meter.stop.is_none() => {
            let c = Certificate { nodes };
            debug_assert!(
                crate::check::check(&c) && c.prime() == Some(n),
                "a failing certificate for {n}"
            );
            Primality::Prime(c)
        }
        Err(Unproved::Composite(witness)) if meter.stop.is_none() => Primality::Composite(witness),
        _ => Primality::Undecided(Effort {
            stop: meter.stop,
            work: meter.work,
            ledger: vec![Attempt {
                method: Method::PartialFactor,
                params: [found[0], found[1], n.bit_len()],
                runs: 1,
            }],
        }),
    }
}

/// BPSW's witness for a composite n, or `Factor(g)` with g = gcd(2^(n−1) − 1, n) when BPSW named base 2 and
/// 1 < g < n (see the module documentation: this catches odd prime powers). Charged as `modpow_cost(n − 1, n)` and
/// `gcd_cost` first; refused, BPSW's witness stands.
fn sharpen(n: &BigInt, witness: Witness, meter: &mut dyn Meter) -> Witness {
    // Every other witness came after a passed base-2 strong test, so 2^(n−1) ≡ 1 and the gcd would be n.
    if witness != Witness::Base(2) {
        return witness;
    }
    let n_minus_1 = n - &BigInt::ONE;
    if meter.charge(modpow_cost(&n_minus_1, n)).is_err() {
        return witness;
    }
    // n is odd, so 2^(n−1) mod n is not 0, and x − 1 ≥ 0.
    let Some(x) = BigInt::from(2).mod_pow(&n_minus_1, n) else {
        return witness;
    };
    let x_minus_1 = &x - &BigInt::ONE;
    if meter.charge(gcd_cost(&x_minus_1, n)).is_err() {
        return witness;
    }
    let g = x_minus_1.gcd(n);
    if g > BigInt::ONE && g < *n {
        Witness::Factor(g)
    } else {
        witness
    }
}

/// The caller's meter behind a latch: it adds up the work accepted, and once a charge is refused it refuses every
/// later one itself, with the same stop, without passing it on. Code that carries on after a refused charge (PRIMES1's
/// word cascade inside `split` goes on to its next certification, and `split` to its next part) so stops at its next
/// charge, and the caller's meter sees nothing after the refusal.
struct Latched<'a> {
    inner: &'a mut dyn Meter,
    /// Work units accepted, saturating.
    work: u64,
    /// The refusal, once there is one.
    stop: Option<Stop>,
}

impl Meter for Latched<'_> {
    fn charge(&mut self, cost: Cost) -> Result<(), Stop> {
        if let Some(stop) = self.stop {
            return Err(stop);
        }
        let result = self.inner.charge(cost);
        match result {
            Ok(()) => self.work = self.work.saturating_add(cost.work),
            Err(stop) => self.stop = Some(stop),
        }
        result
    }
}

/// Why a probable prime got no certificate.
#[derive(Debug)]
enum Unproved {
    /// The meter refused a charge: everything stops.
    Stop,
    /// The number is composite, with this witness.
    Composite(Witness),
    /// No proof within the bounds.
    Open,
}

impl From<Stop> for Unproved {
    fn from(_: Stop) -> Unproved {
        Unproved::Stop
    }
}

/// A form of step, in the order they are tried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// Corollary 1.
    Pocklington,
    /// Corollary 3.
    PocklingtonBound,
    /// Corollary 8.
    Morrison,
    /// Corollary 10.
    MorrisonBound,
    /// Theorem 5 with m = 1.
    Cube,
    /// Theorem 7.
    CubeBound,
    /// Theorem 17 with m = 1.
    CubePlus,
    /// Theorem 19.
    CubePlusBound,
    /// Theorem 20.
    Combined,
}

/// The forms, cheapest first.
const KINDS: [Kind; 9] = [
    Kind::Pocklington,
    Kind::PocklingtonBound,
    Kind::Morrison,
    Kind::MorrisonBound,
    Kind::Cube,
    Kind::CubeBound,
    Kind::CubePlus,
    Kind::CubePlusBound,
    Kind::Combined,
];

impl Kind {
    /// Whether the form uses side `i`: 0 for N − 1, 1 for N + 1.
    fn uses(self, i: usize) -> bool {
        match self {
            Kind::Combined => true,
            Kind::Pocklington | Kind::PocklingtonBound | Kind::Cube | Kind::CubeBound => i == 0,
            Kind::Morrison | Kind::MorrisonBound | Kind::CubePlus | Kind::CubePlusBound => i == 1,
        }
    }

    /// Whether the form has a bound (a `b` section) on each side it uses.
    fn bound(self) -> bool {
        matches!(
            self,
            Kind::PocklingtonBound | Kind::MorrisonBound | Kind::CubeBound | Kind::CubePlusBound | Kind::Combined
        )
    }
}

/// What is known of N − 1 or N + 1.
struct Side {
    /// N − 1 or N + 1.
    target: BigInt,
    /// The probable primes found and not known to fail, with exponents, ascending.
    factors: Vec<(BigInt, u32)>,
    /// The rest: coprime to every factor, with no prime factor below `bound`.
    cofactor: BigInt,
    /// Every prime below this was divided out: the B of the bound forms.
    bound: u32,
    /// Whether the split may have stopped early, leaving parts it did not work on in the cofactor.
    limited: bool,
}

/// A chosen step: the form, the factors it uses on each side, its m, its (F, R) on each side, and its bounds.
struct Plan {
    kind: Kind,
    used: [Vec<bool>; 2],
    m: u32,
    parts: [(BigInt, BigInt); 2],
    /// B on each side: the trial bound, or the smallest prime of the side left out.
    bounds: [u32; 2],
}

/// The state of one call of [`prove`].
struct Prover<'a> {
    /// The caller's meter, with the work it accepted and its strongest refusal.
    meter: Latched<'a>,
    /// Each prime from 2^16 up met as a factor: its certificate's nodes, or `None` if its proof failed.
    proofs: BTreeMap<BigInt, Option<Vec<Node>>>,
    /// The bits of the factored parts of N − 1 and N + 1 found by their last splits, for the ledger.
    found: [u64; 2],
}

impl Prover<'_> {
    /// The certificate's nodes for `n`, a probable prime from 2^16 up, at recursion `depth` (0 for the number asked
    /// about).
    fn certify(&mut self, n: &BigInt, depth: u32) -> Result<Vec<Node>, Unproved> {
        if n.bit_len() > u64::from(MAX_PROOF_BITS) {
            return Err(Unproved::Open);
        }
        self.meter.charge(setup_cost(n))?;
        let ctx = MontgomeryCtx::new(n).ok_or(Unproved::Open)?;
        let mut sides = [
            self.side(n - &BigInt::ONE, 0, depth, 0)?,
            self.side(n + &BigInt::ONE, 0, depth, 1)?,
        ];
        let first = usize::from(sides[1].cofactor < sides[0].cofactor);
        let t = split_target(n);
        let rounds = [
            None,
            Some((first, t)),
            Some((1 - first, t)),
            Some((first, u32::MAX)),
            Some((1 - first, u32::MAX)),
        ];
        // Five rounds.
        for round in rounds {
            if let Some((i, bits)) = round {
                if !sides[i].limited {
                    continue;
                }
                let target = sides[i].target.clone();
                sides[i] = self.side(target, bits, depth, i)?;
            }
            if let Some(nodes) = self.attempt(n, &ctx, &mut sides, depth)? {
                return Ok(nodes);
            }
        }
        Err(Unproved::Open)
    }

    /// Splits `target` (side `index` of a number at `depth`) until `bits` bits are found, and moves the factors known
    /// to fail to the cofactor.
    fn side(&mut self, target: BigInt, bits: u32, depth: u32, index: usize) -> Result<Side, Unproved> {
        let partial = split(&target, bits, &mut self.meter)?;
        // The word cascade inside `split` can meet a refusal and still return: nothing more is started after it.
        if self.meter.stop.is_some() {
            return Err(Unproved::Stop);
        }
        // `split`'s own measure of what it found: it stops once this reaches `bits`.
        let found = partial.factors.iter().fold(0u64, |sum, (q, e)| {
            sum.saturating_add(q.bit_len().saturating_sub(1).saturating_mul(u64::from(*e)))
        });
        let mut side = Side {
            target,
            limited: !partial.cofactor.is_one() && found >= u64::from(bits),
            factors: partial.factors,
            cofactor: partial.cofactor,
            bound: partial.trial_bound,
        };
        if depth == 0 {
            let all = vec![true; side.factors.len()];
            self.found[index] = parts(&side, &all, &mut self.meter)?.0.bit_len();
        }
        self.drop_failed(&mut side)?;
        Ok(side)
    }

    /// Moves every factor whose proof failed to the cofactor.
    fn drop_failed(&mut self, side: &mut Side) -> Result<(), Stop> {
        let mut factors = Vec::with_capacity(side.factors.len());
        let mut cofactor = side.cofactor.clone();
        // One pass per factor.
        for (q, e) in &side.factors {
            if matches!(self.proofs.get(q), Some(None)) {
                let e = u64::from(*e);
                self.meter.charge(cost::pow(q, e))?;
                let power = q.pow(e);
                self.meter.charge(cost::mul(&cofactor, &power))?;
                cofactor = &cofactor * &power;
            } else {
                factors.push((q.clone(), *e));
            }
        }
        side.factors = factors;
        side.cofactor = cofactor;
        Ok(())
    }

    /// Chooses a step for `n` from the sides as they are, proves the factors it uses and builds it; `None` if no step
    /// holds. A factor whose proof fails is moved to its cofactor and the choice is made again.
    fn attempt(
        &mut self,
        n: &BigInt,
        ctx: &MontgomeryCtx,
        sides: &mut [Side; 2],
        depth: u32,
    ) -> Result<Option<Vec<Node>>, Unproved> {
        // Each pass returns, or moves a factor out.
        for _ in 0..=sides[0].factors.len() + sides[1].factors.len() {
            let Some(plan) = choose(n, sides, &mut self.meter)? else {
                return Ok(None);
            };
            let mut nodes = Vec::new();
            let mut failed = false;
            'prove: for (side, used) in sides.iter().zip(&plan.used) {
                for ((q, _), _) in side.factors.iter().zip(used).filter(|(_, used)| **used) {
                    if q.bit_len() <= LEAF_BITS {
                        continue;
                    }
                    match self.factor(q, depth)? {
                        Some(proof) => nodes.extend(proof),
                        None => {
                            failed = true;
                            break 'prove;
                        }
                    }
                }
            }
            if failed {
                for side in sides.iter_mut() {
                    self.drop_failed(side)?;
                }
                continue;
            }
            nodes.push(step(n, ctx, &plan, sides, &mut self.meter)?);
            // Equal primes have equal nodes: each prime is proved once.
            nodes.sort_by(|a, b| a.prime().cmp(b.prime()));
            nodes.dedup_by(|later, kept| later.prime() == kept.prime());
            return Ok(Some(nodes));
        }
        Ok(None)
    }

    /// The nodes of the certificate of the factor `q` (from 2^16 up) of a number at `depth`, or `None` if they could
    /// not be made.
    fn factor(&mut self, q: &BigInt, depth: u32) -> Result<Option<Vec<Node>>, Unproved> {
        if let Some(known) = self.proofs.get(q) {
            return Ok(known.clone());
        }
        let proof = if let Some(word) = q.to_u128() {
            match prove_u128(word, &mut self.meter) {
                Primality::Prime(c) => Some(c.nodes),
                _ => None,
            }
        } else if depth + 1 >= MAX_DEPTH {
            None
        } else {
            match self.certify(q, depth + 1) {
                Ok(nodes) => Some(nodes),
                Err(Unproved::Stop) => return Err(Unproved::Stop),
                Err(Unproved::Composite(_) | Unproved::Open) => None,
            }
        };
        if self.meter.stop.is_some() {
            return Err(Unproved::Stop);
        }
        self.proofs.insert(q.clone(), proof.clone());
        Ok(proof)
    }
}

/// The first form that holds for `n` with every factor of the sides (and B the trial bound on each), then the fewest
/// factors it can list (see [`fewest`]); `None` if no form holds.
fn choose(n: &BigInt, sides: &[Side; 2], meter: &mut dyn Meter) -> Result<Option<Plan>, Stop> {
    let all = [vec![true; sides[0].factors.len()], vec![true; sides[1].factors.len()]];
    let whole = [parts(&sides[0], &all[0], meter)?, parts(&sides[1], &all[1], meter)?];
    let bounds = [sides[0].bound, sides[1].bound];
    // Nine forms.
    for kind in KINDS {
        if holds(kind, n, &whole, bounds, meter)?.is_some()
            && let Some(plan) = fewest(kind, n, sides, meter)?
        {
            return Ok(Some(plan));
        }
    }
    Ok(None)
}

/// A factor of a side: its side (0 for N − 1, 1 for N + 1) and its index there.
type Slot = (usize, usize);

/// For a form that holds with every factor, the factors to list: as few primes as the inequality allows, since each
/// listed prime costs a modular power of N's size in `prove` and again in `check`.
///
/// The prime 2 is always listed (F₁ and F₂ are even). The others are taken whole (q^e, so F and R stay coprime) in
/// descending order of q^e, and two families of lists are tried:
/// - every other prime optional. A form with a bound then takes B, on each side, as the smallest prime of that side
///   left out (or the trial bound, if none below it is), so that R has no prime factor below B;
/// - for a form with a bound only: every prime below the trial bound listed as well, so that B stays the trial bound,
///   and only the primes from 2^16 up optional.
///
/// In each family the fewest optional factors k is found by bisection over the k largest, and then, among lists of k,
/// the one whose largest is smallest, by bisection over runs of k consecutive factors in that order. With every factor
/// the form holds, so a list is always found. Where the inequality only grows with F (Corollaries 1, 3, 8 and 10 at
/// a fixed B) this gives the fewest factors and, among those, the smallest largest one; the cube theorems and
/// Theorem 20 also depend on r and on B, and there it gives a valid list that is the fewest in practice. The family
/// with fewer primes is taken, then the one whose largest listed q^e is smaller, then the first.
fn fewest(kind: Kind, n: &BigInt, sides: &[Side; 2], meter: &mut dyn Meter) -> Result<Option<Plan>, Stop> {
    let small = |slot: &Slot| sides[slot.0].factors[slot.1].0.bit_len() <= LEAF_BITS;
    let two = BigInt::from(2);
    let slots: Vec<Slot> = (0..2)
        .filter(|&i| kind.uses(i))
        .flat_map(|i| (0..sides[i].factors.len()).map(move |j| (i, j)))
        .collect();
    let mut powers: Vec<(BigInt, Slot)> = Vec::with_capacity(slots.len());
    for &(i, j) in &slots {
        let (q, e) = &sides[i].factors[j];
        meter.charge(cost::pow(q, u64::from(*e)))?;
        powers.push((q.pow(u64::from(*e)), (i, j)));
    }
    // Descending q^e; equal powers (only across the two sides) by side.
    powers.sort_by(|(a, x), (b, y)| b.cmp(a).then(x.cmp(y)));
    let families: &[bool] = if kind.bound() { &[false, true] } else { &[false] };
    let mut best: Option<(usize, BigInt, Plan)> = None;
    // One or two families.
    for &keep_small in families {
        let mandatory = |slot: &Slot| sides[slot.0].factors[slot.1].0 == two || (keep_small && small(slot));
        let fixed: Vec<Slot> = slots.iter().copied().filter(|slot| mandatory(slot)).collect();
        let optional: Vec<&(BigInt, Slot)> = powers.iter().filter(|(_, slot)| !mandatory(slot)).collect();
        // The list of the fixed factors and the optional ones from `from` to `from + k`, if the form holds for it.
        let try_list = |from: usize, k: usize, meter: &mut dyn Meter| -> Result<Option<Plan>, Stop> {
            let mut used = [vec![false; sides[0].factors.len()], vec![false; sides[1].factors.len()]];
            for &(i, j) in fixed
                .iter()
                .chain(optional[from..from + k].iter().map(|(_, slot)| slot))
            {
                used[i][j] = true;
            }
            let bounds = [left_out_bound(&sides[0], &used[0]), left_out_bound(&sides[1], &used[1])];
            let mut parts = [(BigInt::ONE, BigInt::ONE), (BigInt::ONE, BigInt::ONE)];
            for (i, part) in parts.iter_mut().enumerate().filter(|(i, _)| kind.uses(*i)) {
                *part = self::parts(&sides[i], &used[i], meter)?;
            }
            Ok(holds(kind, n, &parts, bounds, meter)?.map(|m| Plan {
                kind,
                used,
                m,
                parts,
                bounds,
            }))
        };
        // The fewest optional factors, by bisection: all of them make the form hold. At most log₂ steps.
        let Some(mut plan) = try_list(0, optional.len(), meter)? else {
            continue;
        };
        let (mut lo, mut k) = (0, optional.len());
        while lo < k {
            let mid = lo + (k - lo) / 2;
            match try_list(0, mid, meter)? {
                Some(found) => (k, plan) = (mid, found),
                None => lo = mid + 1,
            }
        }
        // The latest run of k consecutive factors that holds, by bisection: the run from 0 does.
        let (mut from, mut last) = (0, optional.len() - k);
        while from < last {
            let mid = from + (last - from).div_ceil(2);
            match try_list(mid, k, meter)? {
                Some(found) => (from, plan) = (mid, found),
                None => last = mid - 1,
            }
        }
        let count = fixed.len() + k;
        let largest = plan_largest(&plan, sides);
        let better = best
            .as_ref()
            .is_none_or(|(c, l, _)| count < *c || (count == *c && largest < *l));
        if better {
            best = Some((count, largest, plan));
        }
    }
    // The first family always finds a list, as every factor makes the form hold.
    Ok(best.map(|(_, _, plan)| plan))
}

/// The largest q^e a plan lists.
fn plan_largest(plan: &Plan, sides: &[Side; 2]) -> BigInt {
    (0..2)
        .flat_map(|i| sides[i].factors.iter().zip(&plan.used[i]).filter(|(_, used)| **used))
        .map(|((q, e), _)| q.pow(u64::from(*e)))
        .max()
        .unwrap_or(BigInt::ONE)
}

/// B for a side listing the factors marked in `used`: the trial bound, or the smallest prime of the side left out if
/// it is below that, so that R has no prime factor below B.
fn left_out_bound(side: &Side, used: &[bool]) -> u32 {
    side.factors
        .iter()
        .zip(used)
        .filter(|(_, used)| !**used)
        .filter_map(|((q, _), _)| q.to_u64())
        .fold(u64::from(side.bound), u64::min)
        .try_into()
        .unwrap_or(side.bound)
}

/// F, the product of the factors of `side` marked in `used`, and R = (N ± 1)/F.
fn parts(side: &Side, used: &[bool], meter: &mut dyn Meter) -> Result<(BigInt, BigInt), Stop> {
    let count = used.iter().filter(|&&used| used).count() as u64;
    meter.charge(parts_cost(&side.target, count))?;
    let f = side
        .factors
        .iter()
        .zip(used)
        .filter(|(_, used)| **used)
        .fold(BigInt::ONE, |f, ((q, e), _)| &f * &q.pow(u64::from(*e)));
    // F divides N ± 1; if it did not, R = 0 fails every form (`holds`).
    let r = side.target.div_exact(&f).unwrap_or(BigInt::ZERO);
    Ok((f, r))
}

/// Whether `kind`'s inequality and outcome hold for `n` with (F, R) = `parts` on each side: the step's m, or `None`.
fn holds(
    kind: Kind,
    n: &BigInt,
    parts: &[(BigInt, BigInt); 2],
    [b1, b2]: [u32; 2],
    meter: &mut dyn Meter,
) -> Result<Option<u32>, Stop> {
    meter.charge(inequality_cost(n))?;
    let [(f1, r1), (f2, r2)] = parts;
    // R ≥ 1 on every side the form uses: an R of 0 (an F that does not divide N ± 1) fails it.
    if (kind.uses(0) && !r1.is_positive()) || (kind.uses(1) && !r2.is_positive()) {
        return Ok(None);
    }
    let one = &BigInt::ONE;
    let bounded = |b: u32, r: &BigInt| b >= 2 && r > one;
    let holds = match kind {
        Kind::Pocklington => f1.square() > *n,
        Kind::PocklingtonBound => bounded(b1, r1) && (&BigInt::from(b1) * f1).square() > *n,
        Kind::Morrison => (f2 - one).square() > *n,
        Kind::MorrisonBound => bounded(b2, r2) && (&(&BigInt::from(b2) * f2) - one).square() > *n,
        Kind::Cube => r1 > one && cube(n, f1, r1, 1, meter)?,
        Kind::CubeBound => bounded(b1, r1) && cube(n, f1, r1, b1, meter)?,
        Kind::CubePlus => r2 > one && cube_plus(n, f2, r2, 1, meter)?,
        Kind::CubePlusBound => bounded(b2, r2) && cube_plus(n, f2, r2, b2, meter)?,
        Kind::Combined => {
            let m = (bounded(b1, r1) && bounded(b2, r2))
                .then(|| combined_m(n, f1, r1, f2, (b1, b2)))
                .flatten();
            return Ok(m);
        }
    };
    Ok(holds.then_some(1))
}

/// Theorem 5's (4) with k = m, or Theorem 7's (10) with k = B₁, and their outcome: with R₁ = 2F₁s + r, 1 ≤ r < 2F₁,
/// N < (kF₁ + 1)[2F₁² + (r − k)F₁ + 1], and s = 0 or r² − 8s not a square.
fn cube(n: &BigInt, f1: &BigInt, r1: &BigInt, k: u32, meter: &mut dyn Meter) -> Result<bool, Stop> {
    let Some((s, r)) = r1.checked_div_rem_euclid(&f1.shl(1)) else {
        return Ok(false);
    };
    let k = BigInt::from(k);
    let bracket = &(&f1.square().shl(1) + &(&(&r - &k) * f1)) + &BigInt::ONE;
    if *n >= &(&(&k * f1) + &BigInt::ONE) * &bracket {
        return Ok(false);
    }
    outcome(&s, &(&r.square() - &s.shl(3)), meter)
}

/// Theorem 17's inequality with k = m, or Theorem 19's (22) with k = B₂, and their outcome: with R₂ = 2F₂s + r, r the
/// absolutely least remainder, N < (kF₂ − 1)[2F₂² + (k − |r|)F₂ + 1], and s = 0 or r² + 8s not a square.
fn cube_plus(n: &BigInt, f2: &BigInt, r2: &BigInt, k: u32, meter: &mut dyn Meter) -> Result<bool, Stop> {
    let two_f2 = f2.shl(1);
    let Some((s, r)) = r2.checked_div_rem_euclid(&two_f2) else {
        return Ok(false);
    };
    let (s, r) = if r > *f2 {
        (&s + &BigInt::ONE, &r - &two_f2)
    } else {
        (s, r)
    };
    let r_abs = r.abs();
    if r_abs >= *f2 {
        return Ok(false);
    }
    let k = BigInt::from(k);
    let bracket = &(&f2.square().shl(1) + &(&(&k - &r_abs) * f2)) + &BigInt::ONE;
    if *n >= &(&(&k * f2) - &BigInt::ONE) * &bracket {
        return Ok(false);
    }
    outcome(&s, &(&r.square() + &s.shl(3)), meter)
}

/// The outcome "N is prime" of Theorems 5, 7, 17 and 19: s = 0, or t (r² ∓ 8s) not a square. A prime N always has
/// it; a composite that fails it is left to the other forms.
fn outcome(s: &BigInt, t: &BigInt, meter: &mut dyn Meter) -> Result<bool, Stop> {
    if s.is_zero() {
        return Ok(true);
    }
    meter.charge(isqrt_cost(t))?;
    Ok(t.isqrt().is_none_or(|root| root.square() != *t))
}

/// Theorem 20's quantities: F₁F̄₂, rF₁ + 1 (with R₁ = F̄₂s + r, 0 ≤ r < F̄₂), max(B₁F₁ + 1, B₂F₂ − 1), and
/// K = B₁B₂F₁F̄₂ + 1.
fn combined_terms(f1: &BigInt, r1: &BigInt, f2: &BigInt, (b1, b2): (u32, u32)) -> Option<[BigInt; 5]> {
    let half = f2.shr_floor(1);
    let (_, r) = r1.checked_div_rem_euclid(&half)?;
    let (b1, b2) = (BigInt::from(b1), BigInt::from(b2));
    let a = f1 * &half;
    let c = &(&r * f1) + &BigInt::ONE;
    let fixed = (&(&b1 * f1) + &BigInt::ONE).max(&(&b2 * f2) - &BigInt::ONE);
    let k = &(&(&b1 * &b2) * &a) + &BigInt::ONE;
    Some([a, c, fixed, k, r])
}

/// Theorem 20's m (BLS Remark 3 to Theorem 5): the smallest m ≥ 1 with N < G(B₁B₂F₁F̄₂ + 1), where
/// G = max(B₁F₁ + 1, B₂F₂ − 1, mF₁F̄₂ + rF₁ + 1), if it is at most 2^16.
fn combined_m(n: &BigInt, f1: &BigInt, r1: &BigInt, f2: &BigInt, bounds: (u32, u32)) -> Option<u32> {
    let [a, c, fixed, k, _] = combined_terms(f1, r1, f2, bounds)?;
    let m = if *n < &fixed * &k {
        BigInt::ONE
    } else {
        // The third term must exceed ⌊N/K⌋: mF₁F̄₂ ≥ ⌊N/K⌋ + 1 − (rF₁ + 1).
        let (quotient, _) = n.checked_div_rem_euclid(&k)?;
        let need = &(&quotient + &BigInt::ONE) - &c;
        if need.is_positive() {
            need.div_ceil(&a).max(BigInt::ONE)
        } else {
            BigInt::ONE
        }
    };
    let m = m.to_u64().and_then(|m| u32::try_from(m).ok()).filter(|&m| m <= MAX_M)?;
    let g = fixed.max(&(&BigInt::from(m) * &a) + &c);
    (*n < &g * &k).then_some(m)
}

/// Theorem 20's λ test, when G is the third term: (λF₁F̄₂ + rF₁ + 1) ∤ N for δ₀^r ≤ λ < m. A divisor between 1 and
/// N is a factor.
fn lambda_test(n: &BigInt, plan: &Plan, meter: &mut dyn Meter) -> Result<(), Unproved> {
    let [(f1, r1), (f2, _)] = &plan.parts;
    meter.charge(inequality_cost(n))?;
    let Some([a, c, fixed, _, r]) = combined_terms(f1, r1, f2, (plan.bounds[0], plan.bounds[1])) else {
        return Err(Unproved::Open);
    };
    let third = &(&BigInt::from(plan.m) * &a) + &c;
    if fixed > third {
        return Ok(());
    }
    let first = u32::from(r.is_zero());
    let count = u64::from(plan.m.saturating_sub(first));
    let one = cost::div_rem(n, &third);
    meter.charge(Cost {
        work: count.saturating_mul(one.work.saturating_add(cost::mul(&a, &third).work)),
        words: one.words,
    })?;
    // At most 2^16 divisions.
    for lambda in first..plan.m {
        let divisor = &(&BigInt::from(lambda) * &a) + &c;
        if n.is_multiple_of(&divisor) {
            let proper = divisor > BigInt::ONE && divisor < *n;
            return Err(if proper {
                Unproved::Composite(Witness::Factor(divisor))
            } else {
                Unproved::Open
            });
        }
    }
    Ok(())
}

/// The planned step for `n`, with its witnesses and pairs.
fn step(
    n: &BigInt,
    ctx: &MontgomeryCtx,
    plan: &Plan,
    sides: &[Side; 2],
    meter: &mut dyn Meter,
) -> Result<Node, Unproved> {
    let kind = plan.kind;
    if kind == Kind::Combined {
        lambda_test(n, plan, meter)?;
    }
    let minus = if kind.uses(0) {
        Some(minus_data(
            ctx,
            &sides[0],
            &plan.used[0],
            &plan.parts[0].1,
            kind.bound().then_some(plan.bounds[0]),
            meter,
        )?)
    } else {
        None
    };
    let plus = if kind.uses(1) {
        Some(plus_data(
            ctx,
            &sides[1],
            &plan.used[1],
            &plan.parts[1].1,
            kind.bound().then_some(plan.bounds[1]),
            meter,
        )?)
    } else {
        None
    };
    let p = n.clone();
    Ok(match (kind, minus, plus) {
        (Kind::Pocklington | Kind::PocklingtonBound, Some(minus), _) => Node::Pocklington { p, minus },
        (Kind::Cube | Kind::CubeBound, Some(minus), _) => Node::BlsCube { p, minus, m: 1 },
        (Kind::Morrison | Kind::MorrisonBound, _, Some(plus)) => Node::Morrison { p, plus },
        (Kind::CubePlus | Kind::CubePlusBound, _, Some(plus)) => Node::BlsCubePlus { p, plus, m: 1 },
        (Kind::Combined, Some(minus), Some(plus)) => Node::BlsCombined {
            p,
            minus,
            plus,
            m: plan.m,
        },
        _ => return Err(Unproved::Open),
    })
}

/// The used factors of a side, and the divisors their witnesses or pairs are for: their primes, then R if `bound`.
fn divisors(side: &Side, used: &[bool], r: &BigInt, bound: bool) -> (Vec<(BigInt, u32)>, Vec<BigInt>) {
    let factors: Vec<(BigInt, u32)> = side
        .factors
        .iter()
        .zip(used)
        .filter(|(_, used)| **used)
        .map(|(factor, _)| factor.clone())
        .collect();
    let mut divisors: Vec<BigInt> = factors.iter().map(|(q, _)| q.clone()).collect();
    if bound {
        divisors.push(r.clone());
    }
    (factors, divisors)
}

/// The N − 1 section: the used factors, their witnesses, and with a bound B₁, (B₁, (II)'s witness).
fn minus_data(
    ctx: &MontgomeryCtx,
    side: &Side,
    used: &[bool],
    r1: &BigInt,
    bound: Option<u32>,
    meter: &mut dyn Meter,
) -> Result<NMinus1, Unproved> {
    let (factors, divisors) = divisors(side, used, r1, bound.is_some());
    let mut witnesses = witnesses(ctx, &side.target, &divisors, meter)?;
    let bound = match bound {
        Some(b) => Some(Bound1 {
            b,
            r_witness: witnesses.pop().ok_or(Unproved::Open)?,
        }),
        None => None,
    };
    Ok(NMinus1 {
        factors,
        witnesses,
        bound,
    })
}

/// The N + 1 section: the used factors, D, their pairs, and with a bound B₂, (B₂, (IV)'s pair).
fn plus_data(
    ctx: &MontgomeryCtx,
    side: &Side,
    used: &[bool],
    r2: &BigInt,
    bound: Option<u32>,
    meter: &mut dyn Meter,
) -> Result<NPlus1, Unproved> {
    let (factors, divisors) = divisors(side, used, r2, bound.is_some());
    let d = discriminant(ctx.modulus(), meter)?;
    let mut pairs = pairs(ctx, &side.target, d, &divisors, meter)?;
    let bound = match bound {
        Some(b) => Some(Bound2 {
            b,
            r_pair: pairs.pop().ok_or(Unproved::Open)?,
        }),
        None => None,
    };
    Ok(NPlus1 {
        factors,
        d: BigInt::from(d),
        pairs,
        bound,
    })
}

/// For each divisor d of N − 1 = `n_minus_1`, coprime in pairs and multiplying to a divisor of N − 1: the smallest
/// a ≥ 2 with a^(N−1) ≡ 1 and (a^((N−1)/d) − 1, N) = 1 (see the module documentation).
fn witnesses(
    ctx: &MontgomeryCtx,
    n_minus_1: &BigInt,
    divisors: &[BigInt],
    meter: &mut dyn Meter,
) -> Result<Vec<BigInt>, Unproved> {
    let n = ctx.modulus();
    let two = BigInt::from(2);
    let mut found: Vec<Option<BigInt>> = vec![None; divisors.len()];
    // At most 2^16 candidates.
    for a in (2u64..).take(SEARCH_BOUND as usize) {
        if found.iter().all(Option::is_some) {
            break;
        }
        let base = BigInt::from(a);
        // Euler's criterion: for a prime N, (a/N) = 1 makes a^((N−1)/2) ≡ 1.
        let mut skip_two = false;
        if divisors.iter().zip(&found).any(|(d, f)| f.is_none() && *d == two) {
            meter.charge(jacobi_cost(&base, n))?;
            skip_two = jacobi(&base, n) == Some(1);
        }
        let pending: Vec<usize> = (0..divisors.len())
            .filter(|&i| found[i].is_none() && !(skip_two && divisors[i] == two))
            .collect();
        if pending.is_empty() {
            continue;
        }
        let list: Vec<BigInt> = pending.iter().map(|&i| divisors[i].clone()).collect();
        let e = product(&list, meter)?;
        meter.charge(cost::div_rem(n_minus_1, &e))?;
        let exponent = n_minus_1.div_exact(&e).ok_or(Unproved::Open)?;
        meter.charge(modpow_cost(&exponent, n))?;
        let b = ctx.mod_pow(&base, &exponent).ok_or(Unproved::Open)?;
        meter.charge(modpow_cost(&e, n))?;
        // `None` (no power) proves nothing either way; only a computed a^(N−1) ≢ 1 shows N composite.
        match ctx.mod_pow(&b, &e) {
            None => return Err(Unproved::Open),
            Some(x) if !x.is_one() => return Err(Unproved::Composite(Witness::Base(a))),
            Some(_) => {}
        }
        let powers = quotient_powers(ctx, &b, &list, meter)?;
        // x ≡ 1 leaves d open; x^d ≡ 1, so x is not 0, and x − 1 is in [1, N − 2].
        let tested: Vec<(usize, BigInt)> = pending
            .iter()
            .zip(powers)
            .filter(|(_, x)| !x.is_one())
            .map(|(&i, x)| (i, &x - &BigInt::ONE))
            .collect();
        coprime(ctx, &tested, meter)?;
        for (i, _) in tested {
            found[i] = Some(base.clone());
        }
    }
    found.into_iter().collect::<Option<Vec<_>>>().ok_or(Unproved::Open)
}

/// Whether every value (each in [1, N − 1]) is coprime to N, `ctx`'s modulus: one gcd of their product modulo N,
/// and, only when it is not 1, one gcd each, the first above 1 being a proper factor. For a prime N every value is.
fn coprime(ctx: &MontgomeryCtx, values: &[(usize, BigInt)], meter: &mut dyn Meter) -> Result<(), Unproved> {
    let n = ctx.modulus();
    let Some(((_, first), rest)) = values.split_first() else {
        return Ok(());
    };
    meter.charge(modmul_chain_cost(n, rest.len() as u64))?;
    let all = rest.iter().fold(first.clone(), |all, (_, x)| ctx.mod_mul(&all, x));
    meter.charge(gcd_cost(&all, n))?;
    if all.gcd(n).is_one() {
        return Ok(());
    }
    // At most one gcd per value.
    for (_, x) in values {
        meter.charge(gcd_cost(x, n))?;
        let g = x.gcd(n);
        if !g.is_one() {
            return Err(Unproved::Composite(Witness::Factor(g)));
        }
    }
    // The product of values coprime to N is coprime to N.
    Err(Unproved::Open)
}

/// The product of `list`, each product charged.
fn product(list: &[BigInt], meter: &mut dyn Meter) -> Result<BigInt, Stop> {
    let mut p = BigInt::ONE;
    for d in list {
        meter.charge(cost::mul(&p, d))?;
        p = &p * d;
    }
    Ok(p)
}

/// x^(E/d) modulo N for each d of `divisors`, E their product, by a product tree: x^(∏ right) for the left half and
/// x^(∏ left) for the right half, recursively, about log₂(count) levels. A power that cannot be made leaves the
/// question open.
fn quotient_powers(
    ctx: &MontgomeryCtx,
    x: &BigInt,
    divisors: &[BigInt],
    meter: &mut dyn Meter,
) -> Result<Vec<BigInt>, Unproved> {
    if divisors.len() <= 1 {
        return Ok(vec![x.clone(); divisors.len()]);
    }
    let (left, right) = divisors.split_at(divisors.len() / 2);
    let mut out = Vec::with_capacity(divisors.len());
    for (half, other) in [(left, right), (right, left)] {
        let e = product(other, meter)?;
        meter.charge(modpow_cost(&e, ctx.modulus()))?;
        let y = ctx.mod_pow(x, &e).ok_or(Unproved::Open)?;
        out.extend(quotient_powers(ctx, &y, half, meter)?);
    }
    Ok(out)
}

/// The first D of 5, −7, 9, −11, … with (D/N) = −1. (D/N) = 0 shows a factor, as |D| < N.
fn discriminant(n: &BigInt, meter: &mut dyn Meter) -> Result<i64, Unproved> {
    // At most 2^16 candidates.
    for i in 0..i64::from(SEARCH_BOUND) {
        let size = 5 + 2 * i;
        let d = if i % 2 == 0 { size } else { -size };
        let big_d = BigInt::from(d);
        meter.charge(jacobi_cost(&big_d, n))?;
        match jacobi(&big_d, n) {
            Some(-1) => return Ok(d),
            Some(0) => {
                let size = BigInt::from(size);
                meter.charge(gcd_cost(&size, n))?;
                let g = size.gcd(n);
                if g > BigInt::ONE && g < *n {
                    return Err(Unproved::Composite(Witness::Factor(g)));
                }
            }
            _ => {}
        }
    }
    Err(Unproved::Open)
}

/// For each divisor d of N + 1 = `n_plus_1`, coprime in pairs and multiplying to a divisor of N + 1: the first pair
/// (P, Q) of discriminant `d_value` with Q ≠ 0, N | U_(N+1) and (U_((N+1)/d), N) = 1, and (Q/N) = −1 for d = 2 (see
/// the module documentation).
fn pairs(
    ctx: &MontgomeryCtx,
    n_plus_1: &BigInt,
    d_value: i64,
    divisors: &[BigInt],
    meter: &mut dyn Meter,
) -> Result<Vec<(BigInt, BigInt)>, Unproved> {
    let n = ctx.modulus();
    let two = BigInt::from(2);
    let d = residue(&BigInt::from(d_value), n);
    let mut found: Vec<Option<(BigInt, BigInt)>> = vec![None; divisors.len()];
    // At most 2^16 candidates; D is odd, so P is, and P² ≡ 1 ≡ D (mod 4) for every D of the search.
    for i in 0..i64::from(SEARCH_BOUND) {
        if found.iter().all(Option::is_some) {
            break;
        }
        let p_value = 2 * i + 1;
        let q_value = (p_value * p_value - d_value) / 4;
        if q_value == 0 {
            continue;
        }
        let q = BigInt::from(q_value);
        meter.charge(gcd_cost(&q, n))?;
        let g = q.gcd(n);
        if !g.is_one() {
            // |Q| < N, so the gcd is proper.
            return Err(Unproved::Composite(Witness::Factor(g)));
        }
        let mut skip_two = false;
        if divisors.iter().zip(&found).any(|(d, f)| f.is_none() && *d == two) {
            meter.charge(jacobi_cost(&q, n))?;
            skip_two = jacobi(&q, n) != Some(-1);
        }
        let pending: Vec<usize> = (0..divisors.len())
            .filter(|&i| found[i].is_none() && !(skip_two && divisors[i] == two))
            .collect();
        if pending.is_empty() {
            continue;
        }
        let list: Vec<BigInt> = pending.iter().map(|&i| divisors[i].clone()).collect();
        let e = product(&list, meter)?;
        meter.charge(cost::div_rem(n_plus_1, &e))?;
        let k = n_plus_1.div_exact(&e).ok_or(Unproved::Open)?;
        let start = Scaled {
            scale: BigInt::ONE,
            p: residue(&BigInt::from(p_value), n),
            q: residue(&q, n),
            d: d.clone(),
        };
        let at_k = start.advance(ctx, &k, meter)?;
        // N | U_(N+1), U_(N+1) = U_k·U_E(V_k, Q^k). A prime N always has it.
        if !at_k.term(ctx, &e, meter)?.is_zero() {
            return Err(Unproved::Open);
        }
        let terms = quotient_lucas(ctx, &at_k, &list, meter)?;
        // U ≡ 0 leaves d open.
        let tested: Vec<(usize, BigInt)> = pending
            .iter()
            .zip(terms)
            .filter(|(_, u)| !u.is_zero())
            .map(|(&j, u)| (j, u))
            .collect();
        coprime(ctx, &tested, meter)?;
        for (j, _) in tested {
            found[j] = Some((BigInt::from(p_value), q.clone()));
        }
    }
    found.into_iter().collect::<Option<Vec<_>>>().ok_or(Unproved::Open)
}

/// A Lucas sequence modulo N, scaled: its j-th term is `scale`·U_j(P, Q), with residues P, Q and D = P² − 4Q.
struct Scaled {
    scale: BigInt,
    p: BigInt,
    q: BigInt,
    d: BigInt,
}

impl Scaled {
    /// The sequence whose j-th term is this one's (jk)-th: P' = V_k, Q' = Q^k, D' = V_k² − 4Q^k, and the scale times
    /// U_k, since U_(jk)(P, Q) = U_k(P, Q)·U_j(V_k, Q^k).
    fn advance(&self, ctx: &MontgomeryCtx, k: &BigInt, meter: &mut dyn Meter) -> Result<Scaled, Stop> {
        let n = ctx.modulus();
        meter.charge(modmul_chain_cost(n, chain_products(k).saturating_add(2)))?;
        let (u, v, q) = lucas(ctx, &self.p, &self.q, &self.d, k);
        let double = add(n, &q, &q);
        let d = sub(n, &ctx.mod_mul(&v, &v), &add(n, &double, &double));
        Ok(Scaled {
            scale: ctx.mod_mul(&self.scale, &u),
            p: v,
            q,
            d,
        })
    }

    /// The k-th term, `scale`·U_k.
    fn term(&self, ctx: &MontgomeryCtx, k: &BigInt, meter: &mut dyn Meter) -> Result<BigInt, Stop> {
        meter.charge(modmul_chain_cost(ctx.modulus(), chain_products(k).saturating_add(1)))?;
        let (u, _, _) = lucas(ctx, &self.p, &self.q, &self.d, k);
        Ok(ctx.mod_mul(&self.scale, &u))
    }
}

/// The (E/d)-th term of `seq` for each d of `divisors`, E their product, by a product tree as in [`quotient_powers`].
fn quotient_lucas(
    ctx: &MontgomeryCtx,
    seq: &Scaled,
    divisors: &[BigInt],
    meter: &mut dyn Meter,
) -> Result<Vec<BigInt>, Stop> {
    // The first term is the scale: U₁ = 1.
    if divisors.len() <= 1 {
        return Ok(vec![seq.scale.clone(); divisors.len()]);
    }
    let (left, right) = divisors.split_at(divisors.len() / 2);
    let mut out = Vec::with_capacity(divisors.len());
    for (half, other) in [(left, right), (right, left)] {
        let e = product(other, meter)?;
        let next = seq.advance(ctx, &e, meter)?;
        out.extend(quotient_lucas(ctx, &next, half, meter)?);
    }
    Ok(out)
}

/// The products of the chain to k ≥ 1: 3 per doubling and 4 more per side-step.
fn chain_products(k: &BigInt) -> u64 {
    let doublings = k.bit_len().saturating_sub(1);
    let side_steps = k.count_ones().unwrap_or(0).saturating_sub(1);
    doublings.saturating_mul(3).saturating_add(side_steps.saturating_mul(4))
}

/// (U_k, V_k, Q^k) modulo N, `ctx`'s modulus, for residues P, Q and D = P² − 4Q and k ≥ 1, by the chain of BLS
/// p. 628: from U₁ = 1, V₁ = P, Q¹ = Q, one doubling per bit of k after its top bit, U₂ⱼ = UⱼVⱼ, V₂ⱼ = Vⱼ² − 2Qʲ,
/// Q²ʲ = (Qʲ)², and where the bit is 1 the side-step U₂ⱼ₊₁ = (PU₂ⱼ + V₂ⱼ)/2, V₂ⱼ₊₁ = (DU₂ⱼ + PV₂ⱼ)/2,
/// Q²ʲ⁺¹ = Q²ʲ·Q, halving modulo the odd N. [`chain_products`] counts its products.
fn lucas(ctx: &MontgomeryCtx, p: &BigInt, q: &BigInt, d: &BigInt, k: &BigInt) -> (BigInt, BigInt, BigInt) {
    let n = ctx.modulus();
    let (mut u, mut v, mut q_power) = (BigInt::ONE, p.clone(), q.clone());
    // bits(k) − 1 steps.
    for i in (0..k.bit_len().saturating_sub(1)).rev() {
        let u2 = ctx.mod_mul(&u, &v);
        let v2 = sub(n, &ctx.mod_mul(&v, &v), &add(n, &q_power, &q_power));
        let q2 = ctx.mod_mul(&q_power, &q_power);
        (u, v, q_power) = if k.bit(i) {
            let u_side = half(n, add(n, &ctx.mod_mul(p, &u2), &v2));
            let v_side = half(n, add(n, &ctx.mod_mul(d, &u2), &ctx.mod_mul(p, &v2)));
            (u_side, v_side, ctx.mod_mul(&q2, q))
        } else {
            (u2, v2, q2)
        };
    }
    (u, v, q_power)
}

/// x modulo n, in [0, n).
fn residue(x: &BigInt, n: &BigInt) -> BigInt {
    x.checked_rem_euclid(n).unwrap_or(BigInt::ZERO)
}

/// a + b modulo n, for residues.
fn add(n: &BigInt, a: &BigInt, b: &BigInt) -> BigInt {
    let sum = a + b;
    if sum >= *n { &sum - n } else { sum }
}

/// a − b modulo n, for residues.
fn sub(n: &BigInt, a: &BigInt, b: &BigInt) -> BigInt {
    if a >= b { a - b } else { &(a + n) - b }
}

/// x/2 modulo the odd n, for a residue.
fn half(n: &BigInt, x: BigInt) -> BigInt {
    if x.is_odd() {
        (&x + n).shr_floor(1)
    } else {
        x.shr_floor(1)
    }
}

/// t: enough bits of probable primes for Theorem 7 or 19 with B = 2^16: ⌈(bits(N) − 16)/3⌉.
fn split_target(n: &BigInt) -> u32 {
    let bits = n.bit_len().saturating_sub(LEAF_BITS).div_ceil(3);
    u32::try_from(bits).unwrap_or(u32::MAX)
}

/// The cost of preparing a Montgomery context for the odd `n`, as `split` charges it: the remainder of 2·bits by bits
/// that gives R².
fn setup_cost(n: &BigInt) -> Cost {
    let w = cost::words(n);
    Cost {
        work: w.saturating_add(1).saturating_mul(w),
        words: w.saturating_mul(2).saturating_add(2),
    }
}

/// The declared cost of forming F from `count` factors and R = (N ± 1)/F, for `target` = N ± 1 of w words: a power
/// and a product per factor and one division, each at most bigint's `mul` figure at that size (w² work).
fn parts_cost(target: &BigInt, count: u64) -> Cost {
    let w = cost::words(target);
    Cost {
        work: count
            .saturating_mul(2)
            .saturating_add(1)
            .saturating_mul(w.saturating_mul(w)),
        words: w.saturating_mul(2).saturating_add(2),
    }
}

/// The declared cost of one theorem's inequality for N of w words: eight products of numbers of at most 2·bits(N)
/// bits, each (2w)² work in bigint's `mul` figure, which also covers its divisions; its square test is charged
/// beside it, as `isqrt_cost`.
fn inequality_cost(n: &BigInt) -> Cost {
    let w = cost::words(n);
    Cost {
        work: w.saturating_mul(w).saturating_mul(32),
        words: w.saturating_mul(6),
    }
}

#[cfg(test)]
#[path = "prove_tests.rs"]
mod tests;
