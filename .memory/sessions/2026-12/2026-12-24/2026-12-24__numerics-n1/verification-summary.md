# Verification summary: NUMERICS N1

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

Specification: `docs/architecture/numerics/n1-spec.md`. Kind: `backend`. Nothing loads the crate yet, so nothing changes in the app.

## Built

- **`Dyadic`,** exact numbers m·2^e in one shortest form, up to 2^28 bits: made from an integer, from (m, e) or from an exact fraction; +, −, ×, × a machine integer, × 2^k, midpoint, comparison, conversion to a fraction. Each operation has a twin that only gives its cost.
- **Costs** (version 0): checked for range, then charged once, then computed. The figures for plain integers are public.
- **The proofs** in `proofs/numerics/`, and a check that writes the 32-bit proofs from the 64-bit ones.

## Proved

`node tools/proofs-check.mjs`: 78 theorems, in about 140 s.
- **All 32 public functions** of the crate do what their reference says, for every valid input and every meter that answers. A refusal comes before any work.
- **Step B1,** with 64-bit and with 32-bit digits: bigint's constants, copies, zero, odd, sign, length, trailing zeros, equality, order and both shifts, from the number down to its digits; and basic squaring.
- **Still assumed** (`proofs/numerics/ASSUMPTIONS.md`): bigint's sum, difference, negative, product and division on `BigInt`; that memory does not run out; and one detail of Rust, `&` on a reference.

## Tested

- `node tools/run-rust-core.mjs` for the two crates: format; clippy for 64-bit digits, 32-bit digits, wasm32 and wasm32 with SIMD; the tests at both digit sizes. All pass.
- **1,566 golden cases** with answers and costs from a separate Python program, sizes to 120,000 bits: they match natively at both digit sizes and in both WebAssembly builds, in Node 26.15.0.
- **36 mistakes planted in the Rust,** one at a time: the proofs caught all 36 (`planted-in-proofs.txt`). The crate's code has not changed since.
- **11 faults planted in the check itself** (`--faults`): all 11 are caught. The first full run stopped at the seventh, because the meter's move into bigint had changed two lines the list relied on. Both are corrected, and the faults it had not judged were run again.

## Speed in Chrome

`speed-chrome.md`. Products meet the target. **Sums of short numbers miss it:** 4.3 to 4.5 times the plain sum at 53 bits with equal exponents, where the target is 2.5, and up to 1.34 times with different exponents, where it is 1.25. From about 256 bits sums meet it. At 128 bits with equal exponents the plain build misses it slightly (2.74). The main cause is in bigint; the remedy comes with BIGINT9 part A (`bigint-request-short-shifts.md`). **The owner let the pull request open with this target missed (2026-12-24). It stays open until it is measured again.**

## Not checked

- The other crates' suites were not run here: this branch does not change them. The pull request's CI runs what it selects.
- The longer `proofs` job has not run on GitHub yet. Judging by N0's times there it needs about 25 minutes, most of them for the 11 planted faults; the limit is 45.
- On `main`, `ci-linux` passes again since #169. `e2e-linux` failed there in the run after #169: `new-equation-large.spec.ts`, "the largest answer never freezes the page", desktop and narrow. That is Equation's test; nothing of this branch is in it.
