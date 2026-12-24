# Verification summary: NUMERICS N0

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: one subagent per proof tool (same session, same model)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

Specification: `docs/architecture/numerics/n0-spec.md`. Kind: `backend`.

## Part B, the empty crate (2026-12-24): built

- **Contents:** `rezanova-numerics` holds the work meter and the cost module (version 0). `rezanova-numerics-check` is test-only. Nothing loads either of them.
- **For the two new crates,** on Rust 1.100.1: format; clippy with 64-bit digits, 32-bit digits and wasm32; 11 native tests at each digit size; the plain and the SIMD WebAssembly build against 92 golden cases in Node 26.15.0. All pass.
- **Planted faults,** one at a time, each caught by the unit tests and by the golden files: a refused charge that still takes the work; a budget that refuses its last unit; memory named before work; 64 bits counted as two words; totals that wrap around.
- **The library rule** (specification §2 A): the policy check now fails if a file in `src/`, `crates/` or `src-tauri/` refers to `proofs/`. Its test was written first and failed first.
- **Repository checks:** policy, scope and gate tests (22), file sizes, license headers, CI alignment, dead code, the memory check.
- **Not run here:** the other crates' suites. The workspace file changed, so the pull request's CI runs every crate.
- **Found on the way:** one expected value in a new test was wrong (the size of 2^64 − 64 bits is 2^58 − 1 words). The code was right.

## Part A, the proof-tool trials: done (2026-12-24)

Results, the session's own checks and the corrections: `proof-tool-trials.md`. The owner allowed `cache.mathlib.org`, and Mathlib's ready-built files came in 37 seconds.

## Part C, the proofs and their check: done (2026-12-24)

The owner chose Lean with Aeneas, and a deadline for every part of bigint (`decisions.md`, NUMERICS N0).

**What is proved** (`proofs/numerics/proved.txt`): 8 theorems.
- Every public function of `rezanova-numerics` (6): sizes, sums of costs, and the three meters.
- `rezanova-bigint`'s `mul_basecase_into` with 64-bit and with 32-bit digits, code unchanged.
- They rest on Lean's three standard axioms. The size of an integer also rests on A1, bigint's bit length (`ASSUMPTIONS.md`).

**The check** (`node tools/proofs-check.mjs`), measured in the session's container (4 cores, 15 GB of memory):

| | From nothing, as in CI | With the tools in place |
|---|---|---|
| Time | 111 s | 12 s |
| Downloaded | 1.3 GB | nothing |
| Disk at the peak | 8.6 GB, the dated nightly Rust included | |

- Fetching all of Mathlib took 120 s, 1.6 GB and 13.1 GB of disk, too near GitHub's promised 14 GB. The script now fetches only the parts that Aeneas and our proofs import.
- Memory: 10.3 GB summed over all processes, which counts shared pages more than once. The runner has 16 GB.

**Planted mistakes** (`--faults`, 61 s): seven, all caught. The Rust changed without the translation; a budget that refuses its last unit; a skipped digit in a product; a gap; one more assumption; an assumption missing from `ASSUMPTIONS.md`; a new public function without a proof.

**Other checks:** `run-rust-core.mjs` for the two crates (formatting, clippy, tests at both digit sizes, both WebAssembly builds against 195 golden cases, 103 of them new with expected values from Python's integers); policy and proof boundary; CI alignment; zizmor; licence headers; file sizes; memory protocol.

**One change in the crate:** `charge`'s parameter is named `amount`, because a parameter named `cost` hid the module `cost` in the translation. No behaviour changed.

**Not checked:** the job `proofs` has not run on GitHub yet; it runs first in N0's pull request. The other crates' suites were not run here, because nothing they read has changed.

## After `main` was merged and the shared meter taken (2026-12-24)

- `node tools/proofs-check.mjs` passes: 8 theorems, all 3 public functions. The three meters are bigint's now, read through `proofs/numerics/door`.
- `--faults`: all seven planted mistakes are caught.
- The crate's tests pass natively at both digit sizes, and all golden cases match in both WebAssembly builds.
- Policy, CI alignment, licence headers, file sizes and the memory protocol pass.
- The words of a cost are a running total, not the memory in use at one time; the documentation says so (Graphing's note).

## Open before N0's pull request

- The owner's word. (Given 2026-12-24.)
