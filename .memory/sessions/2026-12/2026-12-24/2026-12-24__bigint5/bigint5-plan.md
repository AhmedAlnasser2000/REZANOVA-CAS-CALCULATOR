# BIGINT5 plan: faster GCD, faster add/subtract loops

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Status: **closed on 2026-12-24 without being built** (owner: "Option 1", close it and start BIGINT8). Kind: `backend`.

**What changed in this plan, and why:**
1. Approved with Part B included (the former BIGINT6).
2. Moved after CORE-ALLOC1 the same day ("Allocator first"), because the core benchmark showed memory work as the larger cost.
3. Every part was measured again on top of the allocator: at most 1.06×, and two problems more than 2% slower. So nothing below is built. The numbers are in `docs/architecture/bigint/bigint-roadmap.md` §3.
4. The add and subtract loops are taken up again with BIGINT9, on the large numbers they help. The GCD and division parts are dropped.

**The plan below is kept as it was approved.** Its table of gains is out of date.

**Goal:** make `rezanova-bigint` faster where real problems spend their time, without changing any result, interface or cost figure.

**Why GCD first:** a profile of real problems puts 48–61% of Gröbner time and 51–68% of heavy Integration time in GCD.

**What to expect** (prototypes, Chromium 159, SIMD build, every answer identical):

| | Gain |
|---|---|
| GCD of 32 to 256 digits (1,000–8,000 bits) | 1.3–1.9× |
| GCD of 3 to 16 digits | 1.03–1.15× |
| Gröbner, medium and heavy | 1.10× and 1.14× |
| Integration, 298 problems in total | 1.03× |
| Multiplication of 64 to 3,700 digits (Part B) | 1.18–1.30× |
| Half-GCD (Part B) | 1.4–1.5× |
| Equation's factoring and CAD problems (Part B) | 1.0–1.1× |
| Graphing's exact cases (Part B) | 1.03–1.10× |

These are useful, not dramatic. The largest gain found is in Integration's own code (see `integration-fractions-note.md`), not here.

## 1. Limits that bind every task

- Internal kernels only. Public functions keep their signatures, meaning and bodies. `cost.rs` is untouched.
- `#![forbid(unsafe_code)]`, no outside crates, `no_std`, and Rust 1.88 as the published crate promises (so no `carrying_add`, which needs 1.91).
- No CPU-specific code. No result depends on the digit size.
- Every step is kept only if it measures faster. A step that does not is removed and recorded.

## 2. Tried and rejected

- **Binary `divsteps` GCD for short numbers.** The two earlier reviews suggested it. In Chromium it ran at 0.67–1.03× of today's speed up to 48 digits, so it is out.
- **Copying the old and new build folders for comparison.** It silently reused old code once. CORE-BENCH1 guards against it.

## Part A: GCD

### Task 1: no work when the answer is easy
**File:** `src/gcd.rs`, inside `gcd_mag` (so `BigInt::gcd` keeps its body).
**Add:** `fn small_operand(a: &[Limb], b: &[Limb]) -> Option<Vec<Limb>>`: the other number when one is zero; 1 when one is 1; a word remainder and `gcd_u64` when one fits 64 bits; `None` otherwise. Skipped when a tier is forced, so the tests still reach every tier.
- [ ] Tests, against Euclid, in both orders: (x, 0), (0, 0), (x, 1), (x, a word), (x, 2⁶⁴ − 1), (x, 2⁶⁴), x of 1, 2, 3 and 200 digits.
- [ ] Implement, run, measure (x, 1) and (x, a word) at 2, 8 and 64 digits.

### Task 2: both Lehmer numbers in one pass
**File:** `src/nat/lehmer.rs`.
**Add:** `fn lin_comb_pair(u: &[Limb], v: &[Limb], k: [SWide; 4], nu: &mut [Limb], nv: &mut [Limb]) -> bool`, writing a·u + b·v and c·u + d·v together into slices of `u`'s length; `false` if either would be negative or too long. `gcd` keeps four buffers of one length and swaps them.
- [ ] Tests: `lin_comb_pair` equals today's `lin_comb_into` called twice, on random digits, all-ones digits and rows with a zero entry; it returns `false` on a negative result.
- [ ] Use it in `gcd`. All of `tests/fast_gcd.rs` and the unit tests pass in both digit sizes.
- [ ] Use it in `reduce` and `reduce_until` (extended GCD, inverses, rational reconstruction). Keep only if they measure faster.

### Task 3: the one-word GCD without an unpredictable branch
**File:** `src/gcd.rs`, `gcd_u64`.
- [ ] Test every pair up to 300 × 300 and random 64-bit pairs against Euclid, including equal numbers and powers of two.
- [ ] Replace the swap with a minimum and an absolute difference. Keep only if faster in Chromium.

## Part B: add/subtract loops and half-GCD

This was to be BIGINT6. The owner folded it in here on 2026-12-24, so all switch points are measured **once** instead of twice. The number BIGINT6 is not reused (`docs/architecture/bigint/bigint-roadmap.md`).

### Task 4: the loops
**Files:** `src/nat/add.rs` (new shared loop; `add`, `sub`, `add_in_place`), with `sub_in_place` moved from `karatsuba.rs` and `rsub_in_place` from `toom.rs`; `abs_diff_into` built on them.
**Method:** 64 bits per step on every build, so WebAssembly handles two 32-bit digits at once, four steps per block.
- [ ] Tests, against a plain digit-by-digit reference: lengths 0–40 and 200; a carry and a borrow running through every digit; unequal lengths; zero digits on top.
- [ ] Implement, then run all of the crate's tests in both digit sizes, long ones included.

### Task 5: half-GCD keeps its own results
**File:** `src/nat/hgcd.rs`.
**Add:** `apply_low(m, (ta, tb), (u, v), p) -> Option<(Vec<Limb>, Vec<Limb>)>`: applies the matrix to the low `p` digits and joins the reduced tops the recursion already returned. It gives `None` exactly when `Matrix::apply_inverse` does.
- [ ] Test: equal to `apply_inverse` on 8–700 digits, five operand styles, both determinant signs.
- [ ] Use it in both recursion steps. `apply_inverse` stays only as the test's reference.

## Part C: measure, prove, record

### Task 6: switch points
**Files:** `tools/bigint-tune.mjs` (set `5`), `src/nat/thresholds.rs`, `benchmarks/bigint5/`.
- [ ] Set `5` sweeps every constant except `TFT_FILL`, with BIGINT3's confirmation-window rule (owner, 2026-12-24). The two GCD sweeps now go to 16,384 digits; the old ones stopped at 3,391, which is why plain half-GCD reads `NEVER`.
- [ ] Two passes, native, Node 26 and Chromium, plain and SIMD builds. Chromium decides for WebAssembly.

### Task 7: proof
- [ ] `npm run test:rust-core` (Equation, Graphing, Integration, input and display are in scope because they use bigint).
- [ ] Add to `tools/bigint-wasm-check.mjs`: GCD of (x, 0), (x, 1), (x, a word), a number and its multiple, and equal sizes from 2 to 64 digits, against JavaScript's BigInt.
- [ ] Break the code on purpose, once each, and confirm a test fails: a dropped carry between steps; a dropped borrow; `apply_low` with the determinant's sign flipped; the word remainder swapped; `lin_comb_pair` accepting a negative result.
- [ ] Core benchmark against the base commit, recorded as `bigint5`.

### Task 8: records and delivery
- [ ] `docs/architecture/bigint/bigint5-spec.md` and the roadmap's status, decisions, journal, current state, dossier.
- [ ] Report to the owner; pull request on the owner's word. Commits go to the session's own branch freely (2026-12-24). Publishing to crates.io stays the owner's.

## 3. It passes when

- every answer in the core benchmark is identical and no problem is more than 2% slower;
- GCD of 64 to 256 digits is at least 1.3× faster in Chromium, and Gröbner heavy at least 1.08×;
- every check in Task 7 is green.

If a target is missed, I stop and bring the numbers before going on.

## 4. Not in this gate

- Integration's fraction arithmetic (its own session).
- Roots, the 1–8 word path, the standard functions, the browser transform: later gates, ordered by what the benchmark shows.

## 5. Interface review

None needed: no public interface changes. The Equation, Graphing and Integration sessions get the benchmark result.
