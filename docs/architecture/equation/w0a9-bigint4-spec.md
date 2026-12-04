# W0A-9 BIGINT4: directed rounding and an early-stopping extended GCD

Date: 2026-12-04. Status: **built (2026-12-04).** The Graphing session accepted the interface with no signature change; its three documentation and test requests are folded in (§2.3, §3, §5) and its speed question is answered (§4). This is the first extension of `rezanova-bigint` asked for by another workspace. It is part of the [Phase 2 roadmap](equation-phase2-roadmap.md)'s Wave 0 and follows [W0A-7 BIGINT3](w0a7-bigint3-spec.md).

## 1. Decisions

**Background:**
- The Graphing session asked whether five gaps in the crate's public surface were real, in a handoff of 2026-12-04.
- The Equation session answered, and the owner decided the same day.

**The owner's decisions (2026-12-04):**
- **The Equation session builds; the Graphing session reviews the interface.** This specification goes to Graphing before any code is written.
- **Two gates.**
  - **Gate 1, this one:** the three items both sessions accept without measurement (§2).
  - **Gate 2, before Graphing's any-precision part:**
    - an opaque magnitude type sized in bits, for storage reuse;
    - an exact `mul_shr_round`.

    Each comes only if Graphing's measurement asks for it.
- **Not built:**
  - a truncated high-half product, because its result would depend on the digit size;
  - `isqrt_rem`, because it saves nothing;
  - public `nat` slices;
  - workspace mathematics: prime fields, floats, intervals, polynomials.

  Packing coefficients goes through `to_le_bytes`/`from_le_bytes` unless a measurement says otherwise.
- **Interface details:**
  - `to_f64_scaled` returns `None` when it is given too few mantissa bits to round (§2.2).
  - `ext_gcd_until` returns both cofactors.
  - A second stopping rule (Monagan's largest quotient, ISSAC 2004) would be its own function later.
- **Equation's `sign.rs` is unchanged here.** W0A-6 SIGNREFINE1 adopts `shr_round` when it rewrites that path.
- **Rules for any change to this crate** (also in `AGENTS.md`):
  1. Additions only. Existing public functions keep their signatures, meaning and bodies.
  2. Existing paths may not slow down. A change to shared kernels, thresholds or the representation re-runs the SPIKE1 cases and the tier sweeps.
  3. Existing `cost.rs` figures change only with Equation's review.
  4. The usual proof: checks against JavaScript `BigInt` in both WebAssembly builds and natively, both digit sizes, no outside crates, `forbid(unsafe_code)`, the file-size policy.
  5. One owner per gate, with both sessions reviewing the interface.

**Who needs what:**

| Item | First user | Also |
| --- | --- | --- |
| `to_f64_scaled`, `to_f64_round` | Graphing K1: interval endpoints from decimal literals and exact rationals; later, endpoints from any-precision values | any workspace converting exact values to doubles |
| `shr_round` | Graphing X2 and X3a: dyadic arithmetic with directed rounding | Equation's exact-sign evaluation (SIGNREFINE1) |
| `ext_gcd_until` | Graphing X1: rebuilding fractions after modular computation | Equation later, if W0C adds modular algorithms over ℚ |

## 2. Interface

```rust
/// A rounding direction for a result that is not exact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Round {
    /// Toward −∞ (floor).
    Down,
    /// Toward +∞ (ceiling).
    Up,
    /// Toward zero (truncation).
    TowardZero,
    /// To nearest, ties to even.
    Nearest,
}

impl BigInt {
    pub fn shr_round(&self, bits: u64, dir: Round) -> (BigInt, bool);
    pub fn to_f64_scaled(&self, exp2: i64, sticky: bool, dir: Round) -> Option<f64>;
    pub fn to_f64_round(&self, dir: Round) -> f64;
    pub fn ext_gcd_until(&self, other: &BigInt, bound: &BigInt) -> Option<EuclidStop>;
}

/// Where Euclid's remainder sequence crossed the bound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EuclidStop {
    /// rₖ₋₁ (at least the bound).
    pub r_prev: BigInt,
    /// rₖ (below the bound).
    pub r: BigInt,
    /// sₖ, with sₖ·self + tₖ·other = rₖ.
    pub s: BigInt,
    /// tₖ.
    pub t: BigInt,
}
```

`Round` and `EuclidStop` are exported from the crate root.

### 2.1 `shr_round(bits, dir) -> (q, inexact)`

`q` is self / 2^bits rounded in `dir`, on the signed value:
- **Down** is ⌊x⌋;
- **Up** is ⌈x⌉;
- **TowardZero** truncates;
- **Nearest** rounds to the nearest integer, with ties to the even one.

`inexact` is true exactly when self is not a multiple of 2^bits, that is, when a discarded bit was set.

| Case | Result |
| --- | --- |
| `bits = 0` | `(self, false)` |
| `bits` ≥ the bit length | −1, 0 or 1 by direction and sign, with `inexact` true whenever self ≠ 0 |

`shr_round(k, Round::Down).0` equals `shr_floor(k)`.

### 2.2 `to_f64_scaled(exp2, sticky, dir) -> Option<f64>`

**The value converted** has the sign of self and the magnitude (|self| + δ)·2^exp2:
- δ = 0 when `sticky` is false;
- 0 < δ < 1 when `sticky` is true, meaning the true magnitude lies strictly between |self|·2^exp2 and (|self| + 1)·2^exp2, with the exact position unknown.

**The result** is the binary64 value next to it in `dir`:
- **Down:** the largest double ≤ value.
- **Up:** the smallest double ≥ value.
- **TowardZero:** Down for positive values, Up for negative ones.
- **Nearest:** ties to even.

It is computed with integer operations only and rounded **once**. Subnormal results are exact to their reduced precision.

**Overflow:**
- Down of a positive value above the largest finite double gives that largest finite double; Up gives +∞.
- Mirrored for negative values: Up gives the most negative finite double, and Down gives −∞.
- Nearest overflows to ±∞ at 2^1024 − 2^970, as binary64 does.

**Underflow:**
- A nonzero value below the smallest subnormal goes to ±0 or to the smallest subnormal, by direction.
- Nearest rounds the halfway point 2^−1075 to zero (ties to even).

**Zero:**
- self = 0 with `sticky` false gives +0.0.
- A zero result keeps the sign of self.

**Refusal (`None`)**, only when `sticky` is set. Let L = bit length of |self|. The value's leading bit sits at E = L − 1 + exp2, and the result can hold p = 53 bits there, or p = E + 1075 bits in the subnormal range (E < −1022). The function refuses when the given bits can't decide the rounding:
- self = 0;
- or E ≤ 1023 and L < p;
- or E ≤ 1023, L = p and `dir` is Nearest.

In those cases representable doubles lie strictly inside the unknown interval, so no direction can be answered.

Two cases are never refused, because the direction alone decides:
- **E ≥ 1024:** the value is at least 2^1024, above every finite double.
- **Far below the smallest subnormal:** p ≤ 0, so L > p always holds.

**The caller's obligation,** stated in the documentation: when converting a fraction n/d, compute a quotient of at least 55 bits, q = ⌊|n|·2^s/|d|⌋ with s = max(0, 55 + bitlen(d) − bitlen(n)), then pass `sticky` = (remainder ≠ 0) and `exp2` = −s. That is never refused. (54 bits already suffice outside the subnormal range; 55 leaves a margin. Fewer suffice in the subnormal range.) `inexact` information is not returned: a value is exactly representable when Down equals Up.

**`to_f64_round(dir)`** is `to_f64_scaled(0, false, dir)`, which is never `None`. `to_f64_round(Round::Nearest)` equals `to_f64()`.

### 2.3 `ext_gcd_until(other, bound) -> Option<EuclidStop>`

**The sequence:** Euclid's remainder sequence on magnitudes:
- r₀ = |self| and r₁ = |other|;
- rᵢ₊₁ = rᵢ₋₁ mod rᵢ until a remainder is 0.

**The cofactors** are Euclid's: s₀ = 1, t₀ = 0; s₁ = 0, t₁ = 1; sᵢ₊₁ = sᵢ₋₁ − qᵢ·sᵢ and tᵢ₊₁ = tᵢ₋₁ − qᵢ·tᵢ.

**The result** is the first k ≥ 1 with rₖ < `bound`:
- `r_prev` = rₖ₋₁ ≥ `bound`, which holds whenever k ≥ 2;
- `r` = rₖ;
- `s` = sₖ and `t` = tₖ, each negated only when its input is negative, so that s·self + t·other = rₖ. A zero input counts as non-negative, so its cofactor is Euclid's own (the Graphing review asked for one fixed value): with `other` = 0, t = 1; with self = 0 and |other| ≥ `bound`, s = 1 and t = 0.

**Size of the cofactors**, for every k ≥ 1 (from rₖ₋₁·|tₖ| + rₖ·|tₖ₋₁| = r₀ and rₖ₋₁·|sₖ| + rₖ·|sₖ₋₁| = r₁): r_prev·|t| ≤ |self| and r_prev·|s| ≤ |other|. The first bounds the denominator in rational reconstruction.

**Cases:**
- **`bound` ≤ 0:** `None`, because no remainder is negative.
- **|self| < |other|:** Euclid's first quotient is 0 and r₂ = |self|. No special case is needed.
- **`other` = 0:** stops at k = 1 with r = 0.
- **k = 1:** r_prev = |self| even if it is below the bound.

**Rational reconstruction of u mod m with bounds N, D**, for callers. **Precondition: 2·N·D < m**; only then is the fraction unique, and a caller who breaks it can get a fraction that passes every check below and is wrong.
```
stop = m.ext_gcd_until(u, N + 1)
n = stop.r, d = stop.t
accept if d ≠ 0, |d| ≤ D, gcd(n, d) = 1
then n/d = sign(d)·n / |d|
```

## 3. Edge cases the tests fix

- **`shr_round`:**
  - 0, ±1, ±2^63, ±(2^64 − 1);
  - values one digit long and many digits long on both digit sizes;
  - `bits` at 0, below, at and above every digit boundary, and beyond the bit length;
  - exact halves with odd and even quotients, for ties.
- **`to_f64_scaled`:**
  - 2^53 − 1, 2^53, 2^53 + 1 and 2^54 + 2, with and without `sticky`;
  - ties to even in both directions;
  - the largest finite double and the step past it;
  - 2^1024 − 2^970 (Nearest's overflow point);
  - the smallest normal double (2^−1022), the smallest subnormal (2^−1074), and 2^−1075 with and without `sticky`;
  - values whose rounding crosses from subnormal to normal;
  - `exp2` at the extremes of `i64`;
  - self = 0 with `sticky`;
  - L = p with `sticky`, in every direction.
- **`ext_gcd_until`:**
  - `bound` 1 (runs to the GCD's successor 0) and `bound` above |self| (k = 1);
  - |self| < |other|;
  - `other` = 0;
  - negative inputs;
  - Fibonacci pairs (the longest sequences);
  - sizes on both sides of `GCDEXT_HGCD` (364 digits natively);
  - a zero input on either side, with the cofactor values of §2.3;
  - reconstruction of random fractions n/d modulo random m with |n|, |d| ≤ √(m/2), so 2·N·D < m.

## 4. Construction

**`src/round.rs` (new): `Round` and `shr_round`.**
- The magnitude is shifted with `nat::shift::shr`.
- The round bit is `nat::bit` and the rest is `nat::shift::low_bits_nonzero`: the same pieces `to_f64` uses.
- The direction is applied by the sign: on a negative value, Down rounds the magnitude up, and so on.

**`src/float.rs`: `to_f64_scaled` and `to_f64_round`.** These sit beside `to_f64`, which is not changed.
1. The target precision p comes from E.
2. The kept bits, the round bit and the combined sticky (discarded bits or the `sticky` argument) come from one shift.
3. One directional increment follows, with the carry into the exponent handled as `to_f64` handles it, and overflow and underflow by direction.

No floating-point operation is used.

**`src/gcd.rs`: `ext_gcd_until` and `EuclidStop`.** It uses the tracked unimodular `Matrix` that `ext_mag` uses:
1. **Half-GCD steps** (`nat::hgcd::hgcd_at`), above `GCDEXT_HGCD`, but only while the reduced pair stays more than two digits above the bound. A half-GCD step on the full pair lands at about half its size, so it runs only when the bound is well below the square root of the inputs. **In rational reconstruction the bound is about √m, so the whole distance is covered by Lehmer steps** (the Graphing review's reading, which is right). Below `GCDEXT_HGCD` (364 digits natively, where Graphing's X1 sizes sit) that is the same path `ext_gcd` takes. A half-GCD on the top part, stopping just above the bound, is recorded for later (§6) and is a speed change only.
2. **`nat::lehmer::reduce(u, v, stop)`** with `stop` = the bound's digit count + 2. One cosequence step removes fewer than two digits (its window is below 2·digit-width bits), so no remainder below the bound is skipped.
3. **Exact Euclid steps** (`div_rem` and `Matrix::push_quotient`) until rₖ < bound.

The cofactors (sₖ, tₖ) come from the matrix. They are fixed by the quotient sequence, so every tier gives the same result, and no normalization is needed (unlike `ext_gcd`, which stops at different final states). Step 1's plain Euclid stays as the reference, `ext_gcd_until_euclid` (`pub(crate)`).

**`src/tiers.rs`:** `ext_gcd_until_with(tier, a, b, bound)` forces a tier at the top, for the tests and the check harness.

**Cost:** existing figures, documented on each function. `shr_round` charges `cost::shift`; the conversions charge `cost::float`; `ext_gcd_until` charges `cost::ext_gcd`, an upper bound for it. No formula changes and the model's version stays.

**Unchanged:** the existing functions, `nat` kernels, thresholds, the representation and the cost formulas. So SPIKE1 is not re-run (rule 2).

## 5. Proof

**Native tests, `crates/rezanova-bigint/tests/rounding.rs` (new)**, run on 64-bit and 32-bit digits:
- **`shr_round`** against `div_rem_floor`, ceiling (from `div_rem_floor`) and `div_rem_trunc` by 2^k, and against ties to even worked out from the remainder. Random values from the shared `tests/common` generator, plus §3.
- **The conversions:**
  - Each result is decoded from its bits into m·2^e and compared exactly with the value.
  - The checks: Down ≤ value ≤ Up; Up is the next double after Down unless the value is exact; TowardZero by sign; Nearest is one of the two and the closer, ties to even.
  - Nearest with `exp2 = 0` and no `sticky` equals `to_f64`.
  - Refusals happen exactly where §2.2 says.
  - Plus §3.
- **`ext_gcd_until`:**
  - every tier forced at the top equals `ext_gcd_until_euclid`;
  - the identity, r_prev ≥ bound > r, and the cofactor sizes r_prev·|t| ≤ |self| and r_prev·|s| ≤ |other| hold;
  - rational reconstruction recovers random fractions;
  - plus §3.

**WebAssembly against JavaScript `BigInt`:** `crates/rezanova-bigint-check` gains four operations:
- 37 `shr_round`;
- 38 `to_f64_scaled`;
- 39 `ext_gcd_until`;
- 40 `ext_gcd_until` with a tier forced.

`tools/bigint-wasm-check.mjs` checks them in the plain and SIMD builds:
- `shr_round` exactly, against BigInt division by 2^k;
- `ext_gcd_until` exactly, against a plain BigInt Euclid;
- the conversions: Nearest against `Number(bigint)` when `exp2 = 0` without `sticky`, and every direction by the exact property checks above.

**The gate:** `npm run test:rust-core` runs:
- clippy and tests on both digit sizes;
- the optimized fast tiers;
- both WebAssembly checks;
- the policy, outside-crate and file-size checks.

## 6. Not in BIGINT4

- **Gate 2:** the opaque magnitude type and the exact `mul_shr_round`, each only if Graphing's measurement asks.
- **A largest-quotient stop for rational reconstruction:** its own function, if Graphing's reading of Monagan (2004) asks.
- **Equation's adoption of `shr_round`** in `sign.rs`: W0A-6 SIGNREFINE1.
- **A half-GCD on the top part for `ext_gcd_until`**, so rational reconstruction above `GCDEXT_HGCD` digits runs subquadratically: when a measurement shows sizes past that crossover.

## 7. Evidence

All on 2026-12-04, with the pinned Rust 1.100.1 in `crates/`.

- **Native tests**, `cargo test -p rezanova-bigint -p rezanova-bigint-check`: 97 passed, 5 ignored (the large fast-tier sizes, which run optimized below), on both 64-bit and 32-bit digits.
  - `tests/rounding.rs` holds 9 tests:
    - `shr_round`: 20,000 random cases plus the edges, against the division modes.
    - `to_f64_scaled`: 30,000 random cases plus the edges and 5,000 fractions, by exact checks on the decoded doubles.
    - `ext_gcd_until`: 3,000 random cases plus Fibonacci pairs and sizes at the half-GCD crossover, in every tier, against the Euclid reference.
    - Rational reconstruction: 2,000 fractions.
- **The optimized fast tiers** (`fast_mul`, `fast_div`, `fast_gcd`, `fast_radix`, ignored sizes included): pass on both digit sizes.
- **WebAssembly against JavaScript BigInt:**
  - the plain build passes 211,728 checks;
  - the SIMD build passes 212,033 checks.

  Both include ops 37–40: 24,000 `shr_round` cases, 3,000 `ext_gcd_until` cases with every tier on a third of them, and the conversion checks on 4,000 random and 258 edge triples, mirrored for negative values.
- **The rest of the gate:** policy (no outside crates), `cargo fmt --check`, and clippy with `-D warnings` on 64-bit, 32-bit, wasm32 and wasm32 SIMD all pass.
- **Mutation checks**, each caught by `tests/rounding.rs`:
  - Nearest without ties to even (5 tests fail);
  - `reduce_until` applying a Lehmer step that crosses the bound (3 fail);
  - the refusal rule losing its Nearest case (2 fail).
- **Two slips, both in the tests:**
  - +∞ was taken as 2^1024 when checking Down at the largest finite double and Up past it. +∞ is above every value, so those checks don't apply there.
  - A hand-worked expectation in the check crate's shape test was wrong: Euclid gives s = −4, t = 21 for (240, 46) stopped below 10.
- **Not run:** the Equation, Input and Integration suites of the workspace (their code and the integer paths they call are unchanged), and the slow Integration lanes, by the owner's rule. CI runs `test:rust-core` in full.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
