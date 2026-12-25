# BIGINT11 part B: measurements

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- contributors: the numerics session (proofs of the new form and four changes for its tool)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

Old is `rezanova-bigint` 0.1.1, whose division is that of `main`. Commit measured: the branch from `ac1d3760` on (`636f9ce7` for the one-digit remainder).

## WebAssembly instructions (exact; SIMD build, wasmtime fuel)

Short times in Chromium move by up to ±10% (even where no changed code runs, by up to 30%), so the short cases are decided by instructions.

| a / b bits | new / old instructions | | a / b bits | new / old |
|---|---|---|---|---|
| 128 / 64 | 1.000 | | 64 / 1, 31, 32 (one digit) | 0.94 to 0.95 |
| 256 / 128 | 0.99 | | 2,048 / 31, 32 | 0.98, 0.94 |
| 512 / 256 | 0.99 | | 8,192 / 31, 32 | 0.99, 0.95 |
| 1,024 / 512 | 1.00 | | 512 / 63, 64 | 0.97, 0.96 |
| 2,000 / 1,000 | 1.008 | | 2,048 / 63, 64 | 0.95, 0.95 |
| 4,000 / 2,000 | 1.014 | | 64 / 63 | 1.02 |
| 8,000 / 4,000 | 1.011 | | | |
| 16,000 / 8,000 | 1.007 | | | |
| 33,000 / 16,500 | 1.003 | | | |

- The inlining hints `#[inline(always)]` changed nothing here (the compiler folds the new functions anyway), so there are none.
- **The new function against `checked_div_rem_trunc`**, divisor p bits, dividend 2p + 2: 0.85 (p = 64), 0.89 (128), 0.91 (256), 0.92 (512), 0.90 (1,000), 0.91 (2,000) of the instructions.
- **The one-digit loop** (the numerics session's change 4): `push(r)` onto an empty vector cost 5–7% more for short numbers by one-digit divisors; `vec![r; 1]` costs what `vec![r]` cost. `rem_euclid_u64` by a full 32-bit word (no shift) of a long number takes 1.0% (512 bits) to 3.8% (8,192 bits) more instructions; by shorter words 0.2 to 11% fewer. A separate unshifted loop and the old `for` form were tried; neither changed it.

## Time

- **Chromium, SIMD build, fine clock:** long divisions 1.07× (512/256 bits) to 1.2× (4,000/2,000) faster, 33,000/16,500 bits 1.05–1.08×; one repeat on a disturbed machine gave 1.00–1.12×. Short cases within the noise (0.88 to 1.10× in repeats).
- **Natively** (64-bit and 32-bit digits): balanced divisions 0.92 to 1.27× in four runs, the case without changed code (a one-digit divisor) moving between 0.92 and 1.03×: noise. Long ones 1.00–1.09×.

## The engines

- All 617 counted problems: identical answers. Instructions: Equation typed and heavy 0.13% and 0.16% fewer on average, Integration 0.06% and 0.00%; no problem more than 0.06% more. Modules: Equation −514 bytes, Integration −620.

## Checks

- Tests: 200 with 64-bit digits, 201 with 32-bit; Clippy (64-bit and wasm32) and rustfmt clean; the documentation example runs.
- JavaScript check (op 57 against JavaScript's BigInt): 323,187 checks plain, 323,492 SIMD, passed.
- The proof tool (Charon and Aeneas of `proofs/numerics`) reads `nat::div::div_rem` and `div_left` with both digit sizes, assumptions only the two recursive tiers; the numerics session proved `add_back`, `quotient_digit` and `knuth_digits` as written, and its full check passes on `360deba2`.
- **Planted mistakes:** 18, all noticed: 15 by an assertion in the full run; 3 (no decrement after the add-back, the add-back's carry dropped, the lowest quotient digit skipped) make other tests run endlessly in the full run, and the division's unit tests catch them by assertion with both digit sizes.


## After `main` moved (Integration 9A part 1 #182, numerics B2 #183)

- Merged as `867add2e`; only the journal conflicted, both sides kept. The translation half writes the stored files byte for byte; bigint tests 201 and 202 (both digit sizes); Integration's 660 tests pass in release.
- **The numerics session proved part B's division exact,** from `checked_div_rem_trunc` and `checked_div_trunc_cmp` down to single digits, with both digit sizes: without assumption for divisors up to 3,008 bits or dividends up to 2,976 bits longer (`DIV_BZ = 95`), otherwise on the assumption that `nat::bz::div_rem` is exact; `nat::newton::div_rem` is proved never chosen (`DIV_NEWTON` is `NEVER`). Its full check passes on `58c4fe4e` with its branch: 230 theorems.

## The core benchmark (after the merge, against `a949dd24`, Chromium, all 630 problems)

- `benchmarks/core/results-bigint11b-2026-12.json`: equation typed 1.006×, heavy 1.000×; integration typed 1.001×, heavy 0.993×; graphing 1.021×. Four flags make it read FAILED: two single problems (`w5-cubic-001` 0.912×, `w5-implicit-002` 0.946×) and the group rule for many slower-looking problems in both heavy groups.
- **Noise, checked three ways:**
  - the two single problems execute 0.007% more and 0.25% fewer instructions; no problem of the heavy groups executes more than 0.04% more;
  - the benchmark's noise check, the same code against itself (heavy groups): 1.013× both, one problem flagged (0.969×), no group rule;
  - a repeat of the heavy groups against `a949dd24`: equation heavy 1.023×, integration heavy 1.009×, no group rule, two other single problems flagged (0.975×, 0.959×).
