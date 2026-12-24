# N0: foundations and the proof tool (`rezanova-numerics`)

Date: 2026-12-24. Status: **proposed; waits for the owner's approval.** Plan: [numerics-roadmap.md](numerics-roadmap.md). Kind: `backend`. Route: critical, with subagents for the tool trials (the owner allowed subagents where they help, 2026-12-24).

## 1. What N0 delivers

1. **The proof tool, chosen by the owner** from trials on real code.
2. **A decision by the owner on `rezanova-bigint`:** prove its basic operations first, or name them as a stated assumption.
3. **The empty crate, ready to build in:** the work meter, the check crate, the CI steps, the place for proofs and the layout for frozen data.

Not in N0: exact numbers, rounding or balls as product code (N1, N2), any change to `rezanova-bigint`, anything the app loads.

## 2. Two approvals N0 needs

**A. An exception for proof tools.** Today's rules allow no outside library in the core, and no outside math library even in automated tests. A proof tool cannot meet that: the Lean route needs Lean and Mathlib, a mathematics library of proofs. Proposed exception, like the one for `fuzz/`:
- everything lives in `proofs/numerics/`, outside `crates/`, pinned to exact versions;
- it only checks proofs. Nothing in it is shipped, linked into our code, or used to compute a value in our tests;
- the core's own rules stay as they are.

**B. Where proofs are checked.** Proposed: a CI job of its own that runs only when the numerics crate, its proofs or the parts of bigint they rely on change. Other sessions never wait for it. N0 measures its time and download size first.

## 3. Part 1: the proof-tool study

**Candidates**

| | Aeneas with Lean 4 (first) | hax with Rocq (second) |
|---|---|---|
| How it works | Translates safe Rust into Lean functions; we prove facts about them | Translates Rust into Rocq |
| Strength | Its most mature output; Mathlib has real analysis | Flocq, Gappa and CoqInterval for rounding and error bounds |
| Known weakness | Mathlib has no ready tactic for bounds of exp and sin yet (on its roadmap for late 2026); no early exit from nested loops | hax calls this output experimental |
| Seen on 2026-12-24 | Pinned to Lean and Mathlib 4.36.0; its compiler is a dated nightly Rust | Its compiler is a nightly Rust of November 2025 |

If hax cannot translate a sample to Rocq, Aeneas's own Rocq output is tried once in its place.

**Samples:** the same small Rust files for both, written for the study only.

| | Sample | What must be proved |
|---|---|---|
| S1 | The rounding function on 64-bit words, to nearest with ties to even | The result is within half a unit of the exact value; exact values stay exact |
| S2 | One 30-bit radius product, rounded up | Never below the exact product, at most a stated factor above; nothing overflows |
| S3 | A short fixed-point series for exp on one word | The distance to the real e^x is at most the stated number of units. This joins code to real analysis, which every function in N6 needs |
| S4 | `rezanova-bigint`'s own `mul_basecase_into` and `karatsuba::mul_into`, unchanged | Whether the tool accepts them; the basic product proved; for Karatsuba, the statement and a first attempt |

**Rules of the trial**
- One subagent per tool, with the same instructions, working apart. The session leads, and re-runs every proof itself from a clean start.
- **A proof must fail when the code is wrong.** For each proved sample one fault is planted (a dropped +1, a wrong tie), and the check must reject it.
- No gap may hide: no `sorry`, `admit` or unlisted axiom. The tool's own list of assumptions is printed and recorded.
- A sample that is not finished is reported as unfinished, with the point where it stopped.
- Installing comes first. If a tool or its library cannot be installed here without building for hours, the trial stops there and the owner is asked.

**Reported for each tool:** samples accepted and proved; changes the tool forced on our Rust; lines of proof per line of code; time and memory to check from clean; download size; what must be trusted (translator, models of Rust's own functions, checker); licences; how often its versions break old proofs.

**The outcome** is a table and one recommendation. The owner chooses the tool and decides about bigint. That decision also answers how much of WhyMP's experience (four person-years) applies to us.

## 4. Part 2: the crate

Starts beside the study, because it does not depend on the tool.

- **`crates/rezanova-numerics`:** `no_std` with `alloc`, no `unsafe`, depends on `rezanova-bigint` only, with a `limb32` feature passed through. In N0 it holds the work meter and the cost module, and nothing else.
- **The meter:** the trait `fn charge(&mut self, cost: Cost) -> Result<(), Stop>`, on bigint's `Cost`, with `Stop::Work` and `Stop::Memory`. If bigint has the shared trait by then, we use it. Otherwise ours has the same shape as the primes crate's and is replaced later without changing its users.
- **The cost module:** `COST_MODEL_VERSION = 0` (provisional) and the size function in 64-bit words. Each later gate adds the figures of its own operations.
- **`crates/rezanova-numerics-check`:** test-only and never shipped, the pattern of the bigint and primes check crates. Raw exports run the cases of `golden/cases.txt` and compare results and work counts with `golden/expected.txt`, on both digit sizes natively and in both WebAssembly builds.
- **Frozen data:** `crates/rezanova-numerics/tests/data/`, with a README that names for each file the program and version, the command, the seed and the SHA-256. The generators stay outside the repository. N0 adds the rules, not data: the first data comes with N6.
- **Proofs:** `proofs/numerics/`, with three automatic checks:
  - the translated code matches today's Rust, so a proof cannot speak about old code;
  - the assumptions used are exactly the listed ones;
  - every public function of the crate has a proof.
- **By the owner's rule, N0's own code is proved too:** a budget never goes below zero, a refused charge takes nothing, and sizes do not depend on the digit size.

**Files touched outside the new folders:** `crates/Cargo.toml` and its lock file, `crates/README.md`, `tools/rust-core-steps.mjs`, `tools/rust-core-scope.mjs`, `tools/rust-core-policy-core.mjs` with its tests, a new `tools/numerics-wasm-check.mjs`, the CI workflow and its alignment check, and `AGENTS.md` (the check crate in the list of crates that may use `unsafe`, and exception A). The primes branch edits several of the same lines, so whichever merges second resolves them.

## 5. Done when

- The owner has chosen the tool and decided about bigint.
- Every planted fault was caught, by the proofs and by the golden files.
- `npm run test:rust-core` passes for the new crates on all four builds, and the proof job passes in CI.
- N0's code is machine-checked, with no unlisted assumption.
- Graphing and Integration have reviewed the meter's interface, through the owner.
- The records are complete. One pull request, on the owner's word.

## 6. Risks

- **Neither tool may prove S3 at a fair price.** Then the owner gets the numbers and the choices: a third tool, or a different split between machine-checked code and written analysis. The second would change his rule, so it is his decision.
- **The tools move fast.** Versions are pinned and raised only on purpose, in their own pull request.
- **Checking in CI may be slow or large.** It is measured before the job is added.
- **Bigint may change the functions we study.** The bigint session was asked on 2026-12-24.
