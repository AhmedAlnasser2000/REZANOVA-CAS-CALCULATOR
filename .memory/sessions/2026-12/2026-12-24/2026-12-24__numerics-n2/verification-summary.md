# Verification summary: NUMERICS N2, part 1

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Specification: `docs/architecture/numerics/n2-spec.md`. Kind: `backend`. Nothing loads the crate yet, so nothing changes in the app.

## Built

- **`Ball`,** a middle and a 30-bit radius: + − × ÷, −x, x·2^k, from a fraction or two end points, rounding, sign, comparison, "contains", size from below and above.
- **`Rounded`,** without a bound: + − × ÷, fractions, x·2^k, comparison, nearest integer, ⌊log₂⌋.
- **`Radius`,** 30 bits rounded up. One rounding function serves all of it.
- Each operation has a twin that only gives its cost, checks its range first, and charges once before the work.

## Proved

`node tools/proofs-check.mjs`: 162 theorems from a clean start.
- **All 87 public functions** of the crate do what their reference says, for every valid input and every meter that answers.
- **The exact value is always inside:** for all real numbers in the operands' balls, for + − × ÷, rounding and end points.
- **The answers are right and not evasive:** the sign is decided whenever all numbers in the ball share one.
- **Not too wide:** a radius is at most 1 + 2^−20 times the bound without rounding it. A single rounding is right to half a unit.
- **Step B2 so far,** with 64-bit and 32-bit digits: adding and subtracting digit lists, and `to_i64`. The basic division is the next step of B2 and not in this part.
- **Still assumed** (`proofs/numerics/ASSUMPTIONS.md`): bigint's product and division on `BigInt` (its sum, difference and negative were still assumed after part 1, and are proved since); that memory does not run out; and `&` on a reference.

## Found by the proofs

`Ball::mul_pow2` could push a radius past the exponent limit (as an exact number it drops up to 29 zeros). No test had found it. Fixed, with a test and 390 golden cases, of which 74 fail with the old rule.

## Tested

- `node tools/run-rust-core.mjs` for the two crates: format; clippy for 64-bit digits, 32-bit digits, wasm32 and wasm32 with SIMD; the tests at both digit sizes. All pass.
- **6,998 golden cases** with answers and costs from a separate Python program, 5,432 of them for N2: they match natively at both digit sizes and in both WebAssembly builds.
- **53 mistakes planted in the Rust,** one at a time (`planted-in-proofs.txt`): the proofs caught all 53. With nothing planted every proof passes. The crate's code has not changed since.
- **15 mistakes planted in the check itself** (`--faults`, three of them new): all 15 are caught, in 25 minutes beside other work.

## Speed in Chrome

`speed-chrome.md`. The target for one product of balls, at most 1.5 times the bare product from 1,000 bits, is met from 1,500 bits and **missed at 1,000 bits by 3 to 7%**. With bigint's `top_bits` (BIGINT9 part B) it is 1.46 to 1.47 there in a trial. N1's missed target was measured again with BIGINT9 part A: met at 53 bits, at the limit at 128 bits in the plain build.

## Not checked

- The other crates' suites were not run here: this branch does not change them. The pull request's CI runs what it selects.
- On `main`, `e2e-linux` fails since #169 in Equation's `new-equation-large.spec.ts`. Nothing of this branch is in it.

## After part 1's pull request: `top_bits` (2026-12-25, `claude/numerics-n2-division`)

- `node tools/proofs-check.mjs --update`: passed in 239 s, 162 theorems, all 87 public functions. bigint's own `top_bits` is proved at both digit sizes and replaces `to_i64` among the facts; no new assumption.
- Six mistakes planted in `size`, one at a time: all caught by the tests, and all caught by the proof (control without a mistake passes both). The first run of the proof trial was worthless, because its control failed too; the script lacked a line, and the run was repeated.
- `node tools/run-rust-core.mjs`: all 16 steps pass, 6,998 golden cases on all four builds. **Not run yet for this change:** `--faults`; it comes before the second pull request.

## Step B2, basic division (2026-12-25, `claude/numerics-n2-division`)

- `node tools/proofs-check.mjs --update`: passed in 198 s, 172 theorems. New: `reciprocal_word`, `div_2by1`, `reciprocal_3by2`, `div_3by2` and `submul`, each with 64-bit and with 32-bit digits, from one text (`Div64.lean`).
- `--faults 'three digits'`: caught. The planted mistake leaves out a correction that needs two equal digits by chance, so random tests do not meet it.
- `tools/proofs-core.test.mjs`: 10 tests pass, with the double digit in the twin's test.
- `DivisionLoop.lean` (one add-back is enough, any digit size) is checked by itself; the full check with it follows with the next change.

## Part 2, the code (2026-12-25, `claude/numerics-n2-division`): tested, not proved yet

- **The Python reference against exact fractions** (`check-sums.py.txt`): 956 long sums and 88 logarithms, none wrong. Its first version printed a radius for rounded sums; found by the comparison with the Rust and corrected.
- `node tools/run-rust-core.mjs`: all 16 steps pass, 8,659 golden cases on all four builds, 1,661 of them new: sums of 0 to 1,000 products, exponents up to 10^12 apart, full cancellation, steps forwards, backwards and 0, one array for both lists, indexes just outside, the window's end from both sides, the unit of the radii, the range from both sides, log₂ from 1 to 1,024 places. After that run the loops were split for the proof tool; the native cases and all unit tests pass again on the final code, **the other three builds not yet.**
- Both kinds of window give the same sum (a unit test, 13 precisions).
- The proof tool translates all of it without a gap. **`proofs-check` is red on this branch until the new public functions are proved.**

## Found by the proofs of part 2 (2026-12-25): a wrong answer at the limit of the exponents

- **The mistake:** the top of a product was the plain sum of two tops. Two factors at the limit 2^62 make it 2^63 or more, which does not fit in an `i64`. A debug build panicked; **a release build wrapped round and answered 0 ± 2 for 2 · 2^(2^63 − 2)** instead of refusing with `Range`. It was only on this branch, never on `main`.
- **Why the tests missed it:** they had numbers at the limit only times 1. Long sums had no case with two factors there.
- **The correction:** the sum of the tops stays at the largest `i64`, which `place` refuses. A step of a list also keeps its size and its direction apart now, for the proof.
- **The cases:** 1,056 new ones, 9,715 in all: two factors at the limit, long numbers there, and radii there. The code before the correction gets 102 of them wrong, the corrected code none (native, release build). The check program now makes numbers and radii near the limit by `mul_pow2`; before, it could not make them.
- **A second one, at the lower end:** `units` added the exponents of two tiny radii, and the sum could fall below every `i64`. A debug build panicked; a release build made the radius a few units too wide, never too small. Same correction. 68 more cases, **9,783 in all**; without the correction 15 of them differ. The debug build now gives the same answers as Python for all cases too.
- The operations of part 1 cannot have this kind of mistake: a sum that does not fit is a failure in the proofs, and those are complete.

## Part 2, the proofs (2026-12-25, `claude/numerics-n2-division`)

- **`node tools/proofs-check.mjs --update`: passed in 337 s, 205 theorems, all 98 public functions.** New: sums with balls and with rounded numbers, all partial sums, the bounds of log₂, their costs, and everything they use of bigint's `Fixed`, with 64-bit and 32-bit digits. No new assumption: `Fixed` is proved. The run before it failed on one missing theorem (`Terms::clone`, a plain copy).
- After that run came the theorem on the width of long sums (`long_width`): the radius is at most 1 + 2^−20 times the bound without radius rounding, for up to 1,000 products. Checked by itself; the next full run includes it.
- The references of sums and logarithms have examples written by hand (`ReferenceExamples.lean`), with the prices of fixed cases.
- **45 mistakes planted in the Rust, one at a time** (`mutate-sums.py.txt`), judged by the tests: 38 caught, 7 not. One of the seven was dangerous: a start that is 0 with a radius did not count, so the ball could miss the exact value. New tests and 186 new fixed cases (9,969 in all) catch six of them. The seventh, one step of a logarithm rounded to the wrong side, changes no answer that a test can see.
- **The same 45 mistakes judged by the proofs: all 45 caught,** and with nothing planted every file passes (the control).
- **The `proofs` job on GitHub is split:** the check stays in `proofs`, and its planted mistakes, now 20, run in two halves side by side (`proofs-faults`). `test:ci-gate-alignment` guards both halves (79 tests pass), and the workflow checker has no finding.
- `node tools/run-rust-core.mjs`: all steps pass, 9,969 golden cases on all four builds, with the final code.
- **`BigInt`'s own sum** is proved for bigint's code on `main` (#177), in both builds, and no longer assumed (`Signed64.lean`). **The negative and the difference followed** with bigint's three changed lines (#180, `127e1612`): the proof tool did not know `i64::checked_neg`, `i64::try_from` and `!` on a reference. All of A5 has left the assumptions; the full check passes with 212 theorems (259 s).
- **Step B2 is done: bigint's division is exact, proved** for its new form (BIGINT11 part B), with 64-bit and 32-bit digits, from `checked_div_rem_trunc` and `checked_div_trunc_cmp` down to three digits by two.
  - Without any assumption when the divisor has at most 3,008 bits, or the dividend at most 2,976 bits more than the divisor. Longer divisions rest on one assumption: the recursive method (Burnikel and Ziegler) is exact.
  - The third method (Newton) is switched off in every build, and `choose_div` is proved never to choose it.
  - The full check passes with 230 theorems (290 s). A new planted mistake, a division that forgets to add the divisor back, is caught; the check has 21 now.
  - **Our crate divides with `checked_div_trunc_cmp` now:** it needs the quotient and the side of the exact value, not the remainder. Both places are proved again, the contract test covers the new function on all four builds, and division is 1 to 6% faster (`speed-chrome.md`).
- Speed: every target of N2 is met (`speed-chrome.md`, final measurement).
- **The last full run on the final code:** `node tools/proofs-check.mjs --update` passed in 227 s with 208 theorems, all 98 public functions among them. **All 20 mistakes planted in the check were caught:** 10 in the half `1/2` (20 minutes), 10 in `2/2`.
