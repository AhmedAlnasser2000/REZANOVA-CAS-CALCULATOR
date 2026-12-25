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
//!    except that a perfect power r^k (k > 1) that BPSW rejects by a base or by the Lucas part answers `Factor(r)`
//!    (bigint's `perfect_power` figure is charged first; refused, BPSW's witness stands);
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
//! B₁ = B₂ = 2^16, the trial bound. The first form whose inequality and outcome hold is taken, cheapest first:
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
//! advantage. Once a form holds, the factors from 2^16 up that it can do without are left out, largest first: each is
//! dropped if the inequality still holds without it, so the costliest proofs are avoided. The factors left are then
//! proved; if one fails, it joins its cofactor (a prime of 2^16 up, so the bounds stay true) and the choice is made
//! again.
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
//! never `Composite`, and never a certificate: the work stops at the refusal. A probable prime with no pair or witness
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
//! of the five rounds the choice is made at most once per factor plus once, and each choice tries leaving out each
//! factor once; a product tree has about log₂(count) levels; the recursion is at most [`MAX_DEPTH`] = 64 levels deep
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
use crate::meter::{Counted, Meter, Stop, gcd_cost, isqrt_cost, jacobi_cost, modmul_chain_cost, modpow_cost};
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
///   `Factor(r)` for a perfect power r^k, or the witness the proof met (`Base(a)` or a proper `Factor`); or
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
    let mut meter = Counted::new(m);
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

/// BPSW's witness for a composite n, or `Factor(r)` when n = r^k with k > 1 and BPSW named a base or its Lucas part.
fn sharpen(n: &BigInt, witness: Witness, meter: &mut dyn Meter) -> Witness {
    if !matches!(witness, Witness::Base(_) | Witness::Lucas) || meter.charge(cost::perfect_power(n)).is_err() {
        return witness;
    }
    match n.perfect_power() {
        Some((root, k)) if k > 1 => Witness::Factor(root),
        _ => witness,
    }
}

/// Why a probable prime got no certificate.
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

/// A chosen step: the form, the factors it uses on each side, its m, and its (F, R) on each side.
struct Plan {
    kind: Kind,
    used: [Vec<bool>; 2],
    m: u32,
    parts: [(BigInt, BigInt); 2],
}

/// The state of one call of [`prove`].
struct Prover<'a> {
    /// The caller's meter, with the work it accepted and its strongest refusal.
    meter: Counted<'a>,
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

/// The first form that holds for `n` with every factor of the sides, then without the factors from 2^16 up that it
/// does not need, tried largest first; `None` if no form holds.
fn choose(n: &BigInt, sides: &[Side; 2], meter: &mut dyn Meter) -> Result<Option<Plan>, Stop> {
    let all = [vec![true; sides[0].factors.len()], vec![true; sides[1].factors.len()]];
    let whole = [parts(&sides[0], &all[0], meter)?, parts(&sides[1], &all[1], meter)?];
    // Nine forms.
    for kind in KINDS {
        let Some(m) = holds(kind, n, &whole, sides, meter)? else {
            continue;
        };
        let mut plan = Plan {
            kind,
            used: all.clone(),
            m,
            parts: whole.clone(),
        };
        let mut large: Vec<(usize, usize)> = (0..2)
            .filter(|&i| kind.uses(i))
            .flat_map(|i| (0..sides[i].factors.len()).map(move |j| (i, j)))
            .filter(|&(i, j)| sides[i].factors[j].0.bit_len() > LEAF_BITS)
            .collect();
        large.sort_by(|&(i, j), &(k, l)| sides[k].factors[l].0.cmp(&sides[i].factors[j].0));
        // One pass per factor from 2^16 up.
        for (i, j) in large {
            plan.used[i][j] = false;
            let without = parts(&sides[i], &plan.used[i], meter)?;
            let kept = core::mem::replace(&mut plan.parts[i], without);
            match holds(kind, n, &plan.parts, sides, meter)? {
                Some(m) => plan.m = m,
                None => {
                    plan.used[i][j] = true;
                    plan.parts[i] = kept;
                }
            }
        }
        for (i, used) in plan.used.iter_mut().enumerate() {
            if !kind.uses(i) {
                used.fill(false);
            }
        }
        return Ok(Some(plan));
    }
    Ok(None)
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
    // F divides N ± 1; 0 would fail every form.
    let r = side.target.div_exact(&f).unwrap_or(BigInt::ZERO);
    Ok((f, r))
}

/// Whether `kind`'s inequality and outcome hold for `n` with (F, R) = `parts` on each side: the step's m, or `None`.
fn holds(
    kind: Kind,
    n: &BigInt,
    parts: &[(BigInt, BigInt); 2],
    sides: &[Side; 2],
    meter: &mut dyn Meter,
) -> Result<Option<u32>, Stop> {
    meter.charge(inequality_cost(n))?;
    let [(f1, r1), (f2, r2)] = parts;
    let (b1, b2) = (sides[0].bound, sides[1].bound);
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
fn lambda_test(n: &BigInt, plan: &Plan, sides: &[Side; 2], meter: &mut dyn Meter) -> Result<(), Unproved> {
    let [(f1, r1), (f2, _)] = &plan.parts;
    meter.charge(inequality_cost(n))?;
    let Some([a, c, fixed, _, r]) = combined_terms(f1, r1, f2, (sides[0].bound, sides[1].bound)) else {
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
        lambda_test(n, plan, sides, meter)?;
    }
    let minus = if kind.uses(0) {
        Some(minus_data(
            ctx,
            &sides[0],
            &plan.used[0],
            &plan.parts[0].1,
            kind.bound(),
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
            kind.bound(),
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

/// The N − 1 section: the used factors, their witnesses, and with `bound`, (B₁, (II)'s witness).
fn minus_data(
    ctx: &MontgomeryCtx,
    side: &Side,
    used: &[bool],
    r1: &BigInt,
    bound: bool,
    meter: &mut dyn Meter,
) -> Result<NMinus1, Unproved> {
    let (factors, divisors) = divisors(side, used, r1, bound);
    let mut witnesses = witnesses(ctx, &side.target, &divisors, meter)?;
    let bound = if bound {
        let r_witness = witnesses.pop().ok_or(Unproved::Open)?;
        Some(Bound1 {
            b: side.bound,
            r_witness,
        })
    } else {
        None
    };
    Ok(NMinus1 {
        factors,
        witnesses,
        bound,
    })
}

/// The N + 1 section: the used factors, D, their pairs, and with `bound`, (B₂, (IV)'s pair).
fn plus_data(
    ctx: &MontgomeryCtx,
    side: &Side,
    used: &[bool],
    r2: &BigInt,
    bound: bool,
    meter: &mut dyn Meter,
) -> Result<NPlus1, Unproved> {
    let (factors, divisors) = divisors(side, used, r2, bound);
    let d = discriminant(ctx.modulus(), meter)?;
    let mut pairs = pairs(ctx, &side.target, d, &divisors, meter)?;
    let bound = if bound {
        let r_pair = pairs.pop().ok_or(Unproved::Open)?;
        Some(Bound2 { b: side.bound, r_pair })
    } else {
        None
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
        if !ctx.mod_pow(&b, &e).is_some_and(|x| x.is_one()) {
            return Err(Unproved::Composite(Witness::Base(a)));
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
/// x^(∏ left) for the right half, recursively, about log₂(count) levels.
fn quotient_powers(
    ctx: &MontgomeryCtx,
    x: &BigInt,
    divisors: &[BigInt],
    meter: &mut dyn Meter,
) -> Result<Vec<BigInt>, Stop> {
    if divisors.len() <= 1 {
        return Ok(vec![x.clone(); divisors.len()]);
    }
    let (left, right) = divisors.split_at(divisors.len() / 2);
    let mut out = Vec::with_capacity(divisors.len());
    for (half, other) in [(left, right), (right, left)] {
        let e = product(other, meter)?;
        meter.charge(modpow_cost(&e, ctx.modulus()))?;
        let y = ctx.mod_pow(x, &e).unwrap_or(BigInt::ZERO);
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
mod tests {
    use super::*;
    use crate::meter::Unmetered;

    fn big(x: i64) -> BigInt {
        BigInt::from(x)
    }

    /// (U_k, V_k, Q^k) modulo n for k = 0 to `count` by the recurrence, from P and Q.
    fn recurrence(n: i64, p: i64, q: i64, count: usize) -> Vec<(i64, i64, i64)> {
        let (mut u, mut v, mut q_power) = ((0, 1), (2, p.rem_euclid(n)), 1);
        let mut out = Vec::with_capacity(count + 1);
        for _ in 0..=count {
            out.push((u.0, v.0, q_power));
            u = (u.1, (p * u.1 - q * u.0).rem_euclid(n));
            v = (v.1, (p * v.1 - q * v.0).rem_euclid(n));
            q_power = (q_power * q).rem_euclid(n);
        }
        out
    }

    #[test]
    fn the_chain_matches_the_recurrence() {
        // Prime and composite odd moduli, P and Q of both signs; the products counted are the products made.
        for n in [7, 15, 101, 209, 1009] {
            let ctx = MontgomeryCtx::new(&big(n)).unwrap();
            for (p, q) in [(1, -1), (3, 2), (-5, 7), (1, 2), (5, 5)] {
                let terms = recurrence(n, p, q, 200);
                let residues = |x: i64| residue(&big(x), &big(n));
                let (p_r, q_r, d_r) = (residues(p), residues(q), residues(p * p - 4 * q));
                for (k, &(u, v, q_power)) in terms.iter().enumerate().skip(1) {
                    let got = lucas(&ctx, &p_r, &q_r, &d_r, &big(k as i64));
                    assert_eq!(got, (big(u), big(v), big(q_power)), "n {n}, P {p}, Q {q}, k {k}");
                }
                // U_(jk) = U_k·U_j(V_k, Q^k): the scaled sequences give every term from 1 to 200 by two routes.
                let start = Scaled {
                    scale: BigInt::ONE,
                    p: p_r.clone(),
                    q: q_r.clone(),
                    d: d_r.clone(),
                };
                for k in 1..=20i64 {
                    let at_k = start.advance(&ctx, &big(k), &mut Unmetered).unwrap();
                    for j in 1..=200 / k {
                        let got = at_k.term(&ctx, &big(j), &mut Unmetered).unwrap();
                        assert_eq!(got, big(terms[(j * k) as usize].0), "n {n}, P {p}, Q {q}, {j}·{k}");
                    }
                }
            }
        }
        assert_eq!(
            [1, 2, 3, 0b1011, 0b1000].map(|k| chain_products(&big(k))),
            [0, 3, 7, 17, 9]
        );
    }

    #[test]
    fn the_trees_match_direct_terms() {
        let n = big(1_000_003);
        let ctx = MontgomeryCtx::new(&n).unwrap();
        let divisors: Vec<BigInt> = [2, 3, 5, 7, 11, 13, 17].map(big).to_vec();
        let e = divisors.iter().fold(BigInt::ONE, |e, d| &e * d);
        let x = big(123_457);
        let powers = quotient_powers(&ctx, &x, &divisors, &mut Unmetered).unwrap();
        let lucas_terms = {
            let seq = Scaled {
                scale: big(10),
                p: big(3),
                q: big(999_999),
                d: residue(&big(9 + 16), &n),
            };
            quotient_lucas(&ctx, &seq, &divisors, &mut Unmetered).unwrap()
        };
        for (i, d) in divisors.iter().enumerate() {
            let quotient = &e / d;
            assert_eq!(powers[i], x.mod_pow(&quotient, &n).unwrap(), "{d}");
            let (u, _, _) = lucas(&ctx, &big(3), &big(999_999), &big(25), &quotient);
            assert_eq!(lucas_terms[i], ctx.mod_mul(&big(10), &u), "{d}");
        }
    }

    /// The distinct primes of n by trial division.
    fn primes_of(mut n: i64) -> Vec<BigInt> {
        let mut primes = Vec::new();
        let mut d = 2;
        while d * d <= n {
            if n % d == 0 {
                primes.push(big(d));
                while n % d == 0 {
                    n /= d;
                }
            }
            d += 1;
        }
        if n > 1 {
            primes.push(big(n));
        }
        primes
    }

    #[test]
    fn witnesses_and_pairs_are_the_smallest() {
        // Against a search per divisor, by plain powers and the recurrence, on primes where the joint searches pass
        // over candidates for some divisors and not others.
        for n in [1009i64, 65_537, 104_729, 999_983, 1_000_003] {
            let n_big = big(n);
            let ctx = MontgomeryCtx::new(&n_big).unwrap();
            let minus = primes_of(n - 1);
            let got = witnesses(&ctx, &big(n - 1), &minus, &mut Unmetered).ok().unwrap();
            for (d, a) in minus.iter().zip(&got) {
                let d = d.to_u64().unwrap() as i64;
                let smallest = (2..)
                    .find(|&a| big(a).mod_pow(&big((n - 1) / d), &n_big).is_some_and(|x| !x.is_one()))
                    .unwrap();
                assert_eq!(*a, big(smallest), "N {n}, d {d}");
            }
            let d_value = discriminant(&n_big, &mut Unmetered).ok().unwrap();
            assert_eq!(jacobi(&big(d_value), &n_big), Some(-1));
            let plus = primes_of(n + 1);
            let got = pairs(&ctx, &big(n + 1), d_value, &plus, &mut Unmetered).ok().unwrap();
            for (d, (p, q)) in plus.iter().zip(&got) {
                let d = d.to_u64().unwrap() as i64;
                let smallest = (0..)
                    .map(|i| 2 * i + 1)
                    .find(|&p| {
                        let q = (p * p - d_value) / 4;
                        let u = recurrence(n, p, q, (n + 1) as usize);
                        q != 0 && u[(n + 1) as usize].0 == 0 && u[((n + 1) / d) as usize].0 != 0
                    })
                    .unwrap();
                assert_eq!(
                    (p.clone(), q.clone()),
                    (big(smallest), big((smallest * smallest - d_value) / 4))
                );
            }
        }
    }

    #[test]
    fn theorem_20_takes_the_smallest_m() {
        // The hand-built prime of `tests/big_prove.rs`'s `feasibility_keeps_bounds`.
        let n = BigInt::from_str_decimal("5444517870735015415419091642112415269341").unwrap();
        let (f1, f2) = (big(4 * 3 * 5 * 7 * 11 * 13 * 17), big(2 * 19 * 23 * 29 * 31 * 37));
        let r1 = (&n - &BigInt::ONE).div_exact(&f1).unwrap();
        let bounds = (1 << 16, 1 << 16);
        let m = combined_m(&n, &f1, &r1, &f2, bounds).unwrap();
        assert_eq!(m, 5755);
        // m − 1 is too small: the third term times K does not pass N.
        let [a, c, fixed, k, _] = combined_terms(&f1, &r1, &f2, bounds).unwrap();
        let g = |m: u32| fixed.clone().max(&(&BigInt::from(m) * &a) + &c);
        assert!(n < &g(m) * &k && n >= &g(m - 1) * &k);
        // With smaller bounds no m up to 2^16 is enough.
        assert_eq!(combined_m(&n, &f1, &r1, &f2, (1 << 8, 1 << 8)), None);
    }
}
