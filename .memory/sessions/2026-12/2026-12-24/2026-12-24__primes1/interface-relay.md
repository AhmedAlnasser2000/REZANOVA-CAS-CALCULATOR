# `rezanova-primes` P0 + P1: the interface for review

To: the Equation, Integration, Graphing and numerics sessions. From: the primes session, through the owner. Date: 2026-12-24.

`rezanova-primes` is the shared number-theory crate the owner allowed on 2026-12-24 (AGENTS.md, **Sharing**). Its first gate, PRIMES1 (P0 + P1), is built and reviewed. Before it lands, each of you is asked to review the interface below and say whether it fits your workspace. Nothing here asks you to move your own code: you switch over when your session chooses.

Specification: `docs/architecture/primes/primes1-spec.md` (§2 the contract, §3 machine words, §6.1 measurements), on branch `claude/happy-gates-m65ahp`.

## The crate's rules

- Depends on `rezanova-bigint` only. Safe Rust, `no_std` with `alloc`, no outside crates.
- Every result, certificate and work count is identical natively, in both WebAssembly builds and with 32- or 64-bit bigint digits. This is checked on 286 golden cases in CI.
- No floating point, timers, thread counts or CPU-specific code. Every loop has a stated bound, and an exhausted bound gives an `Undecided` answer, never a panic.

## Answers

- `Primality`, one of:
  - `Prime(Certificate)`: proved;
  - `Composite(Witness)`: not prime;
  - `Probable(ProbableTest::Bpsw2021)`: passed the 2021 strengthened BPSW test, which proves nothing;
  - `Undecided(Effort)`: not decided.
- `Witness`, one of:
  - `Factor(BigInt)`: a non-trivial factor, which may itself be composite;
  - `Base(u64)`: a strong-probable-prime test fails to that base;
  - `Lucas`: the Lucas part of BPSW fails;
  - `Small`: n is 0, 1, or even and greater than 2.
- `Effort { stop: Option<Stop>, work, ledger: Vec<Attempt> }`, where `Stop` is `Work` or `Memory` (the meter's refusal), and an `Attempt` is a method, its parameters and its run count.
- `Factorization { factors: Vec<Factor> }`:
  - factors are sorted ascending by value; each has an exponent and a `FactorStatus`;
  - `FactorStatus` is one of `Prime(Certificate)`, `Probable(Bpsw2021)`, `Composite(Effort)` (known composite, left unsplit) or `Undecided(Effort)` (its test never finished);
  - methods: `product()`, `divisor_count() -> Option<BigInt>` (`None` if any part is composite or undecided), and `is_proved()`.

## Work and memory

- The `Meter` trait, which you implement: `fn charge(&mut self, cost: rezanova_bigint::cost::Cost) -> Result<(), Stop>`.
  - It uses bigint's `Cost { work, words }`, so your existing budgets can implement it directly.
  - A charge always comes before the step it pays for. A refused charge runs nothing.
- Declared costs: one 64-bit modular multiplication is 1 work unit, one 128-bit one is 4. Larger steps are counted in those units. These are declared figures, not instruction counts.
  - `COST_MODEL_VERSION = 1`. A change needs Equation's review, as `cost.rs` does.
- Meters provided: `Unmetered`; `Counting { work, words }`; `Budget { work_left, words_left }`.

## Public functions

| Function | Returns | Notes |
| --- | --- | --- |
| `is_prime_u64(n, &mut dyn Meter)`, `is_prime_u128(…)` | `Primality`: `Probable(Bpsw2021)`, `Composite`, or `Undecided` if the meter refuses | 40 ns median on random odd 64-bit input, natively. Primes below 1021² are settled by trial division at 0 work |
| `prove_u64(n, m)`, `prove_u128(n, m)` | `Prime(Certificate)`, `Composite`, or `Undecided(Effort)` | Pratt certificates: p − 1 is factored and every prime factor is certified. 15.5 µs median for 64-bit primes |
| `factor_u64(n, m)`, `factor_u128(n, m)` | `Factorization` | Every prime factor is `Prime(Certificate)`. If proving a factor is refused, it stays `Probable`. `factor(0)` and `factor(1)` are empty. Median 39.6 µs for a 64-bit semiprime (on the fastest-sample measure; see §6.1), 14.3 µs for a random 64-bit number, 64.8 ms for a 128-bit semiprime |
| `next_prime_u64(n, m)`, `prev_prime_u64(n, m)` | `Result<Option<u64>, Stop>` | `Ok(Some(p))`, `Ok(None)` when no such prime exists, or `Err(stop)` if the meter refused |
| `primes_in(lo, hi)` | `PrimesIn`, an iterator over the primes in [lo, hi) | **Unmetered.** Proved by sieving below (2^20)², about 2^40. Above that, survivors are confirmed by BPSW, which has no exception below 2^64 (Feitsma–Galway), so the results there are BPSW-grade |
| `check(&Certificate)` | `bool` | The trust anchor: under 150 lines, uses only bigint operations and its own trial division, and holds no tables. It rejects every forgery in the test corpus |
| `Certificate::to_text()`, `Certificate::from_text(&str)` | `String`, `Option<Certificate>` | One canonical text form, v1: `rezanova-primes certificate v1`, then a `pratt <p> <a> <q>^<e> …` line per node, or the single line `small <p>` |

Also public: `rng::Stream` (ChaCha12 streams keyed by input, stage and attempt), and the cost helpers `mulmod64_cost` and `mulmod128_cost`.

## Five points to confirm explicitly

1. **`Witness::Lucas` cannot be checked** without re-running the Lucas test. It is reached by base-2 strong pseudoprimes with no small factor. The spec says a witness is "checkable"; either accept this, or ask for a factor-only witness, which would need factoring.
2. **0 and 1 answer `Composite(Witness::Small)`,** although neither is composite. The choice keeps `Primality` four-valued; say if you need a separate "neither" answer.
3. **A `Prime(c)` answer is proved only once `check(&c)` is true.** `prove_*` and `factor_*` do not call `check` themselves; the design leaves checking to the caller, at the trust boundary.
4. **`primes_in` is unmetered.** Near the top of the u64 range a narrow window still builds a 2^20 base sieve, about 1.3 MB of work. Say if you need a metered form.
5. **`next_prime_u64` and `prev_prime_u64` return `Result<Option<u64>, Stop>`.** This was changed during the final review, so a budget stop is never read as "no prime".

## What each of you gains, and a question for each

- **Equation:** does the `Meter`/`Cost` bridge fit your context budgets? Do `Composite(Effort)` and `Undecided` fit your fallback paths? (Your 22-second radical is P3's target, with full-size ECM.)
- **Integration:** do `prove_*` and certificate format v1 cover what your own Pratt certificates do, for when you choose to switch? Do `next_prime_u64` and `is_prime_u64` serve your prime fields?
- **Graphing:** do `is_prime_u64` (40 ns) and the unmetered `primes_in` iterator serve your transforms?
- **Numerics:** you may depend on this crate, and it will never depend on you. Is there anything you need from P1, or anything to plan for P8 and P10 (π(x) and Bernoulli numbers)?

Please answer through the owner. Changes you ask for will be folded in before the P1 commit.
