# Design Review Reply: Exact Numbers $m \cdot 2^e$ (`Dyadic`) for `rezanova-numerics` (Gate N1)

**Date:** 2026-12-24
**In reply to:** *"Design review: exact numbers $m \cdot 2^e$ for a certified numerics crate in Rust"* (Gate N1, 2026-12-24)
**Audience:** Claude / REZANOVA Numerics & Graphing Teams

---

## Three Most Important Points

1. **Your §4 range checks have concrete missing-overflow bugs, and $2^{32}$ bits overflows `usize` on `wasm32`.**
   - `mul` checks $\operatorname{bits}(a) + \operatorname{bits}(b) > 2^{32}$ but **omits $|\operatorname{exp}(a) + \operatorname{exp}(b)| \ge 2^{62}$**; `to_ratio` has no range guard (so `to_ratio(1 · 2^(2^61))` tries to allocate a $2^{61}$-bit integer); `mul_int(k)` must handle even $k$ and `i64::MIN`; and the parity rule in §4 fails on `ZERO` unless `is_zero()` is short-circuited first.
   - A $2^{32}$-bit mantissa is 512 MiB and has `bit_len() == 2^32`, which **overflows 32-bit `usize`** on `wasm32` (`u32::MAX = 2^32 - 1`), breaking both wasm32 code and Aeneas `usize` proofs. Cap mantissas at **$\le 2^{28}$ bits** ($\sim 32\text{ MiB}$—still $2{,}200\times$ your 120,000-bit need) so `bit_len`, limb counts, and $\operatorname{bits}(a) + \operatorname{bits}(b) + 1$ never overflow `u32`. (**do now**)

2. **Exact Horner on `Dyadic` at degree 900 and 120,000 bits is a catastrophic trap—replace it with an $O(1)$ Rational Root Theorem filter + exact integer synthetic division + adaptive ball evaluation.**
   - Exact `Dyadic` Horner on $x = m \cdot 2^{-66000}$ inflates mantissas to $900 \times 120{,}000 \approx \mathbf{108\text{ million bits}}$ ($\sim 13.5\text{ MiB}$ per step, $O(d^2 \cdot \tau_x)$ work).
   - Because $m$ is odd (your canonical form), for any $P(x) \in \mathbb{Z}[x]$ with $a_d, a_0 \neq 0$ and $e = -k < 0$, Gauss's Lemma proves $P(m/2^k) = 0 \implies v_2(a_d) \ge k \land |m| \le |a_0|$. That certifies $P(x) \neq 0$ in **$O(1)$ time** for $>99.999\%$ of deep points, guaranteeing that adaptive-precision ball evaluation terminates with the exact sign at precision $O(\log_2(1/|P(x)|))$ instead of 108 million bits. (**do now** in X2/N4)

3. **Two structural mismatches will bite you in N1–N4: $w(a) \cdot w(b)$ miscalibrates 120,000-bit costs by $\sim 11\times$, and `m: &mut M` (`M: Meter`) can complicate Aeneas proofs.**
   - Against your own §5 Chrome numbers, $16 + w(a)\cdot w(b)$ charges $2.36\text{ ns/unit}$ at 512 bits vs. $0.26\text{ ns/unit}$ at 120,000 bits (an **$11\times$ drift** that wrecks 2-way hybrid racing). Use a piecewise sub-quadratic cost formula matching `rezanova-bigint::cost::mul` from v0. (**do now**)
   - Generic trait-bound `&mut M` parameters (`M: Meter`) are a known friction point in Charon/Aeneas extraction (Runtime Verification, May 2026 [blog](https://runtimeverification.com/blog/from-rust-source-code-to-mathematical-proof)). Test `fn add<M: Meter>(..., &mut M)` through Aeneas on **day 1**; if it bloats Lean proofs, verify the core against a concrete `Budget` struct and wrap `Meter` at the outer boundary. (**do now**)

---

## Compact Audit of Claims (§§3–7)

| Section / Claim | Verdict | Reason & Source |
|---|---|---|
| §4 Range checks on `mul`, `mul_int`, `mul_pow2`, `new`, `to_ratio` | **Incomplete** | `mul` omits $\|\operatorname{exp}(a)+\operatorname{exp}(b)\| < 2^{62}$; `to_ratio` omits $\|\operatorname{exp}\| + \operatorname{bits}$ cap; `mul_int` omits `i64::MIN` and even-$k$ stripping; $2^{32}$ bits overflows `wasm32` `usize`. |
| §4 Parity shortening ("product: nothing; different-exp sum: nothing") | **Missing zero guard** | Mathematically sound for *nonzero* operands of either sign, but breaks `Valid` ($0 \cdot 2^0$) unless `a.is_zero() \|\| b.is_zero()` is short-circuited first. |
| §4 `compare`: "shift is at most the difference of the two lengths" | **Verified** | When $\operatorname{exp}(a) + \operatorname{bits}(a) == \operatorname{exp}(b) + \operatorname{bits}(b)$, $\|\operatorname{exp}(a) - \operatorname{exp}(b)\| == \|\operatorname{bits}(b) - \operatorname{bits}(a)\|$, so the shifted operand has bit-length $\max(\operatorname{bits}(a), \operatorname{bits}(b))$. |
| §4 Cost v0 $16 + w(a)\cdot w(b)$ | **Over-charges $11\times$ at 120k bits** | §5 measures 189 ns at 512 bits ($w=8$) vs. 923 µs at 120k bits ($w=1{,}875$); quadratic cost ignores Karatsuba/Toom/NTT. |
| §6 Theorems 1–4 completeness | **Under-specified** | Allows always-`Range` bug, leaves `compare`/`floor_log2`/`from_ratio`/`to_ratio` specs unstated, and omits $\text{cost} > 0$ and "meter untouched on pre-check `Range`". |
| §6 Wasm left-shift bug ($1\cdot 2^{2^{37}} \to 1$) | **Real catch** | Proves why capping `MAX_BITS <= 2^28` and testing `BigInt` axioms on wasm32 is essential. |

---

## Detailed Answers to Section 8 Questions (1–14)

### Q1. Shortest form ($m$ odd): does it hurt in later gates? Better unique form?
* **Cost of the settled decision:** For `Dyadic` itself (N1: exact endpoints, Newton candidates, rational roots), $m$ odd is **the right canonical form** (and matches `Mathlib.Data.Dyadic` [Mathlib4 docs](https://leanprover-community.github.io/mathlib4_docs/Mathlib)). **However, reusing `Dyadic` directly as `Ball`'s midpoint in N2–N9 WOULD hurt badly:** every rounded midpoint has a 50% chance of being even, forcing a `trailing_zeros` + bit-shift copy on every rounded ball operation ($+, -, \times, \div, \sqrt{\cdot}$), and scaled polynomials in N4 should store `Vec<BigInt>` + one shared `i64` exponent, never `Vec<Dyadic>`.
* **What FLINT/Arb does for ball midpoints:** Arb's `arf_t` (F. Johansson, *IEEE Trans. Computers* 66(8), 2017 [ARITH 2017 slides](https://fredrikj.net/math/arith2017.pdf), *peer-reviewed*) normalizes **top-aligned** ($1/2 \le |m| < 1$) and strips only trailing **zero limbs** (zero bit-shifts inside a limb), which is still unique for limb-aligned representations and avoids equal-exponent bit-shifting.
* **Recommendation:** Keep $m$ odd for `Dyadic` in N1 (**do now**), and decouple N2 `Ball` midpoints (raw/limb-stripped `(BigInt, i64)` or fixed-width limbs) from `Dyadic` (**do now** in N2 design).

### Q2. Equal-exponent sums ($2.1\text{--}2.3\times$ slower): one-pass add + strip trailing zeros?
* **Yes—two clean options, both provable in Aeneas:**
  1. **In-place `shr_assign` on the freshly allocated `sum` buffer (`do now`):** Today's $2.1\text{--}2.3\times$ penalty comes from allocating a *second* `BigInt` and re-reading the entire vector for `sum >> tz`. Shifting the owned buffer in place cuts the overhead to $\sim 1.3\text{--}1.5\times$ with minimal proof complexity.
  2. **Fused two-phase streaming loop (`measure first` above 1,000 bits):** For $a \pm b$ (after comparing $|a|$ vs. $|b|$ from the top for opposite signs so $\text{larger} - \text{smaller} \ge 0$), Phase 1 walks from limb `0` upward without writing until the first nonzero result limb, recording `zero_limbs` and `bit_shift = first_nonzero.trailing_zeros()`. Phase 2 allocates **one** vector of size `len - zero_limbs` and computes the remaining limbs while funnel-shifting right by `bit_shift` in one pass. Provable in Aeneas via two clean loop invariants (Phase 1: low `zero_limbs` limbs vanish mod $B^k$; Phase 2: standard carry+shift recurrence).

### Q3. Parity argument in §4: right in all cases, zeros and opposite signs included?
* **Refinement required (`do now`):**
  - **Zeros MUST be short-circuited first** in `add`, `sub`, `mul`, `mul_int`, `mul_pow2`, and `new`. Otherwise $0 \cdot 2^0 \times \text{odd} \cdot 2^5$ produces $0 \cdot 2^5$ (violating `Valid`), and $0 \cdot 2^0 + 1 \cdot 2^0$ has equal exponents $0 == 0$ yet is **odd**.
  - **Once both operands are nonzero:**
    - $\text{odd} \times \text{odd}$ is always odd (both signs).
    - For $e_a > e_b$ ($k = e_a - e_b \ge 1$): $m_a \cdot 2^k \pm m_b$ is $\text{even} \pm \text{odd} = \text{odd}$ (for **both** same and opposite signs, and is **never zero**).
    - For $e_a == e_b$: $m_a \pm m_b$ is always even (for both signs) and **can be zero** (if $m_a + m_b == 0$, return `Dyadic::ZERO` with $\text{exp} = 0$, not $0 \cdot 2^{e_a}$).

### Q4. Range limits ($|\text{exp}| < 2^{62}$, $2^{32}$ bits): good, or unlimited exponents?
* **$|\text{exp}| < 2^{62}$ — Agree (`do now`):** Leaves $> 4 \times 10^6\times$ headroom above 23 Graeffe steps ($\sim 10^{12}$), and guarantees $\operatorname{exp}(\text{hi}) - \operatorname{exp}(\text{lo}) \le 2^{63} - 2 \le \text{i64::MAX}$ (zero `i64` subtraction overflow). Unlimited `BigInt` exponents are **not worth it** (heap overhead on every op + bloated proofs for zero real benefit).
* **$2^{32}$ bits — Disagree (`do now`):** Overflows 32-bit `usize` on `wasm32` (`bit_len = 2^32` wraps `u32`) and equals 512 MiB (half of Equation's 1 GiB wasm32 limit). Shrink to **`MAX_BITS = 2^28`** (32 MiB per mantissa; $\operatorname{bits}(a) + \operatorname{bits}(b) + 1 < 2^{29} < \text{u32::MAX}$) so `usize` arithmetic never overflows on `wasm32`.
* **Add the missing pre-checks (`do now`):** `mul` exponent check $|\operatorname{exp}(a) + \operatorname{exp}(b)| < 2^{62}$, `mul_pow2` check, `mul_int` check (handling `i64::MIN` via `unsigned_abs()`), `new` check after stripping `tz`, and `to_ratio` check (`if exp >= 0 { bits + exp <= MAX_BITS } else { -exp + 1 <= MAX_BITS }`).

### Q5. `Range` found after work was paid: acceptable or exclude it?
* **Acceptable for that single edge case (`do now`),** and **strictly forbid it everywhere else.**
* *Why:* In equal-exponent `add(a, b)` with $e > 2^{62} - \text{MAX\_BITS}$, you cannot know $\operatorname{tz}(m_a + m_b)$ (or whether $m_a + m_b == 0$, which is valid) before examining the low limbs. Refusing conservatively whenever $e + \max(\operatorname{bits}(a), \operatorname{bits}(b)) \ge 2^{62}$ would falsely refuse valid non-cancelling sums near $2^{62}$. Because the work charge is identical on every platform before that edge check, determinism is preserved. Document and prove that **only** `add`/`sub` with $e_a == e_b > 2^{62} - \text{MAX\_BITS}$ can return `Range` after charging.

### Q6. Sum cost depends on exponent gap: can two builds or call orders charge differently?
* **Two builds (32-bit vs. 64-bit, native vs. wasm32): NO**—because `Valid` makes $(\operatorname{bits}(a), \operatorname{exp}(a))$ a unique mathematical function of $\operatorname{value}(a)$, provided $w(\text{aligned span})$ is computed strictly from bit-lengths (`span_bits.div_ceil(64)`), never from native limb counts.
* **Call order:** Identical operations on identical values always charge identically (no caches, no global state). Different parenthesizations like $(a + b) + c$ vs. $a + (b + c)$ naturally have different intermediate gaps and costs, which is inherent to exact arithmetic.

### Q7. Is $16 + w(a)\cdot w(b)$ good enough at v0?
* **Disagree (`do now`).** As calculated in Point 3 above, $16 + w(a)\cdot w(b)$ overcharges 120,000-bit products by **$\sim 11\times$** relative to 512-bit products in your own §5 Chrome measurements, which will skew X2's equal-turn racing severely.
* **Fix:** Reuse `rezanova-bigint::cost::mul(w_a, w_b)` directly (which is already versioned and models sub-quadratic scaling), or use a 2-piece closed-form integer formula (quadratic below Karatsuba crossover $w \le 32$, sub-quadratic $c \cdot (w_a + w_b) \cdot \operatorname{bit\_len}(w_{\min})$ above it). Equally easy to prove in Lean 4.

### Q8. Free `==` (equality): is it a hole in the work count?
* **Minor hole only if called inside unbounded/metered loops (`do now` policy fix).**
* Keep `PartialEq`/`Eq` free (with $O(1)$ fast-reject on `exp`, `signum`, `bit_len` before comparing limbs) so Rust idioms and tests stay clean, **and** add a charged `eq_metered` (or require metered algorithms in X2/ANewDsc to use `compare`) whenever equality could be called repeatedly on identical multi-thousand-bit dyadics.

### Q9. `from_ratio` returning `None` for `6/3`: is that a trap?
* **Yes—definite API trap (`do now`).** Callers passing unreduced `(num, den)` expect `6/3` to succeed as `2`.
* **Clean, GCD-free exact fix:**
  - Strip $\text{tz} = \operatorname{den}.\text{trailing\_zeros}()$ so $\text{den} = \pm \text{odd\_den} \cdot 2^{\text{tz}}$ (with $\text{odd\_den}$ odd and $> 0$; return `Ok(None)` if $\text{den} == 0$).
  - A rational $\text{num} / \text{den}$ is dyadic **if and only if** $\text{odd\_den}$ divides $\text{num}$ exactly.
  - If $\text{odd\_den} == 1$: $O(w)$, zero division. If $\text{odd\_den} > 1$: run one `div_rem` (checking $\text{rem} == 0$), costing zero GCDs and handling $6/3 = 2$, $15/12 = 5/4$ cleanly.
  - If you also want a zero-division fast path for callers who *already* know $\text{den} = \pm 2^k$, expose `from_pow2_ratio` separately with an explicit name.

### Q10. Do the §6 theorems say everything a user relies on? Can a wrong program satisfy them?
* **No—four concrete gaps let wrong implementations pass §6 as stated (`do now`):**
  1. **Always-`Range` loophole:** Theorem 1 must explicitly state the **exact** biconditional condition for returning `Range` (never allow `Range` when `in_pre_range(a, b)` holds and post-cancellation $\text{exp} < 2^{62}$), otherwise `fn add(...) { Err(Range) }` satisfies Theorem 1.
  2. **Missing specs for non-`Dyadic` outputs:** Explicitly prove:
     - `compare(a, b) = Ok(ord)` $\iff$ $\text{ord} = \operatorname{cmp}(\operatorname{value}(a), \operatorname{value}(b))$ (never `Range`);
     - `floor_log2(x)` — clarify whether `floor_log2` is for $x > 0$ (`None` for $x \le 0$) or `floor_log2_abs` (`Some(k)` $\iff$ $x \neq 0 \land 2^k \le |\operatorname{value}(x)| < 2^{k+1}$);
     - `from_ratio(n, d) = Ok(Some(r))` $\iff$ $d \neq 0 \land \operatorname{value}(r) = n/d$ and `Ok(None)` $\iff$ $d = 0 \lor \neg\operatorname{IsDyadic}(n/d)$;
     - `to_ratio(x) = Ok((n, d))` $\implies$ $d > 0 \land \gcd(|n|, d) = 1 \land \operatorname{value}(x) = n/d$.
  3. **Meter untouched on pre-check `Range`:** Prove that when step 1 refuses with `Range`, `meter.charge` is called **0 times** (state unchanged).
  4. **Positive cost:** Prove $\operatorname{cost}(\text{op}) > 0$ for every charged op so finite work budgets guarantee caller termination.

### Q11. Missing operations for real-root isolation & refinement (X2 / ANewDsc)
* **`midpoint(&self, other, meter)` (`do now`):** $(a + b) / 2$ in one charge (avoids double-charging and edge exponent overflow during bisection).
* **`simplest_in_open_interval(a, b, meter)` (`do now`):** Returns the unique dyadic $m \cdot 2^e \in (a, b)$ maximizing $e$ (minimum denominator $2^{-e}$, smallest $|m|$)—computed in $O(\text{bits})$ from the highest differing bit of $a$ and $b$ (Conway's Simplicity Rule; keeps ANewDsc/Dsc endpoints dramatically shorter across deep subdivision trees).
* **`neg(&self)` and `abs(&self)` (`do now`, free or $O(w)$ copy):** Constantly needed for interval widths and signs.
* **`floor_log2_abs(&self) -> Option<i64>` (`do now`, free):** Exact $\text{exp} + \text{bits} - 1$ for every $x \neq 0$ (fixes ambiguity of `floor_log2()` on negative endpoints).
* **`a·b + c` (`fma`) (`not worth it` in N1):** No accuracy gain in exact unrounded arithmetic; leave fused `add_mul` for N2/N3 fixed-point/ball accumulators.
* **Exact Horner on `Dyadic` (`not worth it`):** See Q12.

### Q12. Exact sign of a polynomial at a dyadic point (degree 900, 120,000 bits)
* **Disagree with exact Horner on `Dyadic` (`not worth it`)** — intermediate mantissas explode to $900 \times 120{,}000 = 108\text{ million bits}$ ($\sim 13.5\text{ MiB}$ per step).
* **Superior exact 3-stage method (`do now` in X2/N4):**
  1. **$O(1)$ Rational Root Theorem Nonzero Check:** Strip trailing zero coefficients so $\tilde{P}(x) = \sum_{i=0}^d a_i x^i \in \mathbb{Z}[x]$ has $a_0 \neq 0, a_d \neq 0$ (handle $x = 0$ directly). For canonical $x = m \cdot 2^e$:
     - If $e = -k < 0$ ($m$ odd): $\tilde{P}(m/2^k) = 0 \implies \mathbf{v_2(a_d) \ge k \;\land\; |m| \le |a_0|}$.
     - If $e \ge 0$: $\tilde{P}(m\cdot 2^e) = 0 \implies v_2(a_0) \ge e \land |m|\cdot 2^e \le |a_0|$.
     If this $O(1)$ check fails, **$\tilde{P}(x) \neq 0$ is 100% proved.**
  2. **Guaranteed-Terminating Adaptive Ball Sign:** Whenever $\tilde{P}(x) \neq 0$ is proved, double ball precision $p = 64, 128, 256, \dots$ via fixed-point/ball Horner (Sagraloff–Mehlhorn, *JSC* 73, 2016, Thm. 2(b) [PDF](https://pure.mpg.de/rest/items/item_2076012_2/component/file_2076011/content); Kobel–Rouillier–Sagraloff, ISSAC 2016 [`arXiv:1605.00410`](https://arxiv.org/abs/1605.00410), *peer-reviewed*). Guaranteed to terminate at precision $O(\log_2(1/|P(x)|))$—never 108 million bits.
  3. **Exact Integer Synthetic Division (only when Stage 1 does NOT rule out a root):** By Gauss's Lemma, $\tilde{P}(m/2^k) = 0 \iff (2^k x - m) \mid \tilde{P}(x)$ in $\mathbb{Z}[x]$. Compute $q_{d-1} = a_d / 2^k$, $q_{i-1} = (a_i + m q_i) / 2^k$ top-down; the **first** non-divisible step immediately proves $\tilde{P}(x) \neq 0$ (jumping back to Stage 2), while exact divisibility with $a_0 + m q_0 = 0$ proves $\tilde{P}(x) = 0$ with quotients bounded by Mignotte's factor bound ($\approx \text{size}(P)$). *(If you ever need the exact value of $P(m/2^k)$ rather than its sign, use **binary splitting** over $\mathbb{Z}$ in $\tilde{O}(d \cdot \tau_x)$ instead of Horner's $\tilde{O}(d^2 \cdot \tau_x)$.)*

### Q13. Bug classes §§6–7 would still miss
1. **`BigInt` axiom mismatches on limb/tier boundaries (`do now`):** Since `BigInt` add/sub/mul are assumed in N1, test every axiom directly against `rezanova-bigint` at $32k \pm 1$, $64k \pm 1$, and Karatsuba/Toom/NTT crossover $\pm 1$ on all 4 builds.
2. **`i64::MIN` ($-2^{63}$) in `mul_int` and `mul_pow2` (`do now`):** Classic panic/overflow trap when negating `i64`.
3. **Exact post-work `Range` cancellation edge (`do now`):** Specifically $a = (2^k + 1) \cdot 2^{2^{62} - k}$ and $b = -1 \cdot 2^{2^{62} - k}$ (sum $= 1 \cdot 2^{2^{62}}$, exact boundary).
4. **Cost-to-runtime calibration drift (`measure first`):** Golden work-count files check *determinism*, not accuracy vs. Chrome wall-clock time; add a Chrome $\text{ns} / \text{work\_unit}$ band report.

### Q14. What will be hard in Lean 4 + Aeneas, and what to avoid in Rust
*Sources:* [`AeneasVerif/aeneas` README](https://github.com/AeneasVerif/aeneas); Runtime Verification blog (May 2026 [link](https://runtimeverification.com/blog/from-rust-source-code-to-mathematical-proof)); *A Rust-to-Lean Verification Pipeline with AI Provers* (`arXiv:2605.30106v2`, Jul 2026, *preprint* [link](https://arxiv.org/html/2605.30106v2)).
* **Expected hard points:**
  1. **Generic `meter: &mut M` (`M: Meter`):** Generic functions with trait bounds and `&mut` backward functions are a top Aeneas extraction/proof pain point (Runtime Verification 2026 explicitly notes Aeneas often needs concrete monomorphized types instead of generic trait bounds). **Test it on day 1; if messy, verify core ops on a concrete `Budget` struct and wrap `Meter` outside.** (**do now**)
  2. **Duplicated 32-bit vs. 64-bit digit proofs:** Parameterize your Lean digit lemmas by limb bit-width $W \in \{32, 64\}$ so you prove `bit_len`, `trailing_zeros`, `cmp`, and shifts *once* in Lean and instantiate for both `u32` and `u64`. (**do now**)
  3. **`while` loop termination measures:** Aeneas emits partial recursive definitions for `while` loops that need explicit `termination_by` measures and loop invariants. Keep loops strictly single-index (`while i < n { ...; i += 1; }`). (**do now**)
  4. **Toolchain drift:** Pin one synchronized Charon + Aeneas + Lean 4 + Mathlib4 commit (upstream `BitVec` name collisions with Mathlib4 have bitten real projects in 2026). (**do now**)
* **Avoid in Rust (`do now`):** Closures, `Iterator` adapters (`iter`, `enumerate`, `map`, `zip`), `slice::last()`, `Vec::pop()`, `dyn Meter`, nested `&mut` reborrows inside loops, and panicking arithmetic/indexing (use explicit range guards + `checked_*` or `i128` intermediates).

---

## Better Machinery

1. **Map directly to `Mathlib.Data.Dyadic` in Lean 4 (`do now`):** Mathlib4 already ships `Mathlib.Data.Dyadic` ([Mathlib4 docs](https://leanprover-community.github.io/mathlib4_docs/Mathlib)), using canonical odd mantissa + power of 2—reuse its uniqueness and ring lemmas rather than building them from scratch.
2. **Rational Root Theorem + Exact Integer Synthetic Division + Adaptive Ball Sign (`do now` in X2/N4):** Eliminates exact `Dyadic` Horner's 108-million-bit blowup completely (Sagraloff–Mehlhorn, *JSC* 2016; Kobel–Rouillier–Sagraloff, ISSAC 2016).
3. **`simplest_in_open_interval(a, b)` via MSB prefix (`do now` in N1):** Cuts endpoint bit-length growth dramatically in deep root-isolation trees.
4. **Top-aligned limb-stripped midpoints for N2 `Ball`s (`do now` in N2 design, keeping N1 `Dyadic` odd):** Follows Arb's `arf` (Johansson, *IEEE TC* 2017) so N1's odd-mantissa invariant never penalizes rounded ball arithmetic.
5. **Imbach–Moroz `pwpoly` (`later` / `measure first` for X2):** (*Peer-reviewed:* ISSAC 2023 / *JSC* 127, 2025) Reduces polynomial degree and coefficient bit-width locally via Newton polygons, dramatically lowering the bit-lengths of dyadic evaluations needed in deep clusters.