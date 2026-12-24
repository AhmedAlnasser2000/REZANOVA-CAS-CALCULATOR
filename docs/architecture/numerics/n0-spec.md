# N0: foundations and the proof tool (`rezanova-numerics`)

Date: 2026-12-24. Status: **approved by the owner on 2026-12-24; built, waiting for the reviews of the meter.** Plan: [numerics-roadmap.md](numerics-roadmap.md). Kind: `backend`. Route: critical, with one subagent per tool for the trials (owner, 2026-12-24).

## 1. What N0 delivers

1. **The proof tool, chosen by the owner** from trials on real code.
2. **A decision by the owner on `rezanova-bigint`:** prove its basic operations first, or name them as a stated assumption.
3. **The empty crate, ready to build in:** the work meter, the check crate, the CI steps, the place for proofs and the layout for frozen data.

Not in N0: exact numbers, rounding or balls as product code (N1, N2), any change to `rezanova-bigint`, anything the app loads.

## 2. The owner's rules for the proof tools (2026-12-24)

**A. Outside libraries are allowed for proofs, and only there.** In the owner's words: "i allow you to install external libraries to run lean, only if you never include them in our src code because we use them for internal testing and records not to be shipped with us". The owner confirmed that this covers the second tool too (hax with Rocq and its libraries).
- They never enter our source code. Nothing in `src/`, `crates/` or `src-tauri/` includes, links or depends on them, or refers to `proofs/`.
- They are never shipped: not in the web app, the desktop app or a published crate.
- They only check proofs. No value in our tests is computed with them.
- They are not saved in the repository. They are downloaded at pinned versions.
- What we do save, in `proofs/numerics/`, outside `crates/`: our proofs, the translation of our own Rust code, and the version file.
- The core's own rules stay as they are, and their check is not loosened. A new check enforces the first point.

**B. Proofs are checked in a CI job of their own.** It runs only when the numerics crate, its proofs or the parts of bigint they rely on change, so other sessions never wait for it. N0 measures its time and download size before adding it.

**C. Both tools are tried at once,** one subagent per tool.

**D. If the ready-built Mathlib cannot be downloaded,** the session stops the Lean trial and asks which site to allow. It does not build Mathlib from source. The rest of N0 goes on.

## 3. Part 1: the proof-tool study

**Candidates**

| | Aeneas with Lean 4 (first) | hax with Rocq (second) |
|---|---|---|
| How it works | Translates safe Rust into Lean functions; we prove facts about them | Translates Rust into Rocq |
| Strength | Its most mature output; Mathlib has real analysis | Flocq, Gappa and CoqInterval for rounding and error bounds |
| Known weakness | Mathlib's interval tactic covers exp in simple cases, not sin or log (corrected after the trial); no early exit from nested loops | hax calls this output experimental |
| Seen on 2026-12-24 | Pinned to Lean and Mathlib 4.36.0; its compiler is a dated nightly Rust | Its compiler is a nightly Rust of November 2025 |

If hax cannot translate a sample to Rocq, Aeneas's own Rocq output is tried once in its place. That is what happened, for all four samples (results: `.memory/sessions/2026-12/2026-12-24/2026-12-24__numerics-n0/proof-tool-trials.md`).

**Samples:** the same small Rust files for both, written for the study only.

| | Sample | What must be proved |
|---|---|---|
| S1 | The rounding function on 64-bit words, to nearest with ties to even | The result is within half a unit of the exact value; exact values stay exact |
| S2 | One 30-bit radius product, rounded up | Never below the exact product, at most a stated factor above; nothing overflows |
| S3 | A short fixed-point series for exp on one word | The distance to the real e^x is at most the stated number of units. This joins code to real analysis, which every function in N6 needs |
| S4 | `rezanova-bigint`'s own `mul_basecase_into` and `karatsuba::mul_into`, unchanged | The basic product proved. For Karatsuba, only whether the tool accepts the code |

**Why S4 stops there:** the bigint session answered on 2026-12-24 that schoolbook multiplication, shifts, comparison and Knuth division are not planned to change in BIGINT5, while the add and subtract loops that Karatsuba calls may. The proof of Karatsuba waits until BIGINT5 is settled.

**Rules of the trial**
- One subagent per tool, with the same instructions, working apart. The session leads, and re-runs every proof itself from a clean start.
- **A proof must fail when the code is wrong.** For each proved sample one fault is planted (a dropped +1, a wrong tie), and the check must reject it.
- No gap may hide: no `sorry`, `admit` or unlisted axiom. The tool's own list of assumptions is printed and recorded.
- A sample that is not finished is reported as unfinished, with the point where it stopped.
- Installing comes first, outside the repository (§2 D).

**The owner's choices (2026-12-24, after the trials):**
- **The tool: Lean 4 with Aeneas and Mathlib.** Both sides proved all four samples. Lean needs none of our own definitions of Rust's functions; the Rocq side needed about 230 lines of them, to be trusted and kept up by us.
- **Bigint: prove small, state the rest,** with a deadline for every remaining part (roadmap §5, steps B1 to B5).

**Reported for each tool:** samples accepted and proved; changes the tool forced on our Rust; lines of proof per line of code; time and memory to check from clean; download size; what must be trusted (translator, models of Rust's own functions, checker); licences; how often its versions break old proofs.

**The outcome** is a table and one recommendation. The owner chooses the tool and decides about bigint. The owner then knows the real cost of proving basic multiplication, and only an estimate for Karatsuba, so that part can also be left until BIGINT5 is finished.

## 4. Part 2: the crate

Starts beside the study, because it does not depend on the tool.

- **`crates/rezanova-numerics`:** `no_std` with `alloc`, no `unsafe`, depends on `rezanova-bigint` only, with a `limb32` feature passed through. In N0 it holds the work meter and the cost module, and nothing else.
- **The meter:** the trait `fn charge(&mut self, cost: Cost) -> Result<(), Stop>`, on bigint's `Cost`, with `Stop::Work` and `Stop::Memory`. It is `rezanova-bigint`'s, shared by every crate that counts work (BIGINT8, #167); until that was merged, ours was its own in the same shape. Our crate offers the trait and its three meters under its own name, and proves them.
- **The cost module:** `COST_MODEL_VERSION = 0` (provisional) and the size function in 64-bit words. Each later gate adds the figures of its own operations.
- **`crates/rezanova-numerics-check`:** test-only and never shipped, the pattern of the bigint and primes check crates. Raw exports run the cases of `golden/cases.txt` and compare results and work counts with `golden/expected.txt`, on both digit sizes natively and in both WebAssembly builds.
- **Frozen data:** `crates/rezanova-numerics/tests/data/`, with a README that names for each file the program and version, the command, the seed and the SHA-256. The generators stay outside the repository. N0 adds the rules, not data: the first data comes with N6.
- **Proofs:** `proofs/numerics/` (guide: `proofs/README.md`), checked by `tools/proofs-check.mjs`. It fails if:
  - the translated code does not match today's Rust, so a proof cannot speak about old code;
  - a proof fails or has a gap;
  - a proof assumes something that is not in `proved.txt` and in plain words in `ASSUMPTIONS.md`;
  - a public function of the crate has no proof.
  `--faults` plants one mistake for each of these; each must be caught. The CI job `proofs` runs both.
- **By the owner's rule, N0's own code is proved too:** an accepted charge takes exactly its cost, so a budget never goes below zero; a refused charge takes nothing; totals stop at the top; a size is the number of whole 64-bit words, whatever the digit size.
- **What the proofs assume about bigint** is tested on all four builds: `tests/bigint_contract.rs`, and the `bits` cases of the golden files. N0 assumes one thing: the bit length (A1).

**Order:** the crate (this part) starts beside the study. `proofs/numerics/`, its checks and the CI job come after the owner has chosen the tool.

**Files touched outside the new folders:** `crates/Cargo.toml` and its lock file, `crates/README.md`, `tools/rust-core-steps.mjs`, `tools/rust-core-scope.mjs`, `tools/rust-core-policy-core.mjs` with its tests, a new `tools/numerics-wasm-check.mjs`, the CI workflow and its alignment check, and `AGENTS.md` (the check crate in the list of crates that may use `unsafe`). The primes branch edits several of the same lines, so whichever merges second resolves them.

## 5. Done when

- The owner has chosen the tool and decided about bigint.
- Every planted fault was caught, by the proofs and by the golden files.
- `npm run test:rust-core` passes for the new crates on all four builds, and the proof job passes in CI.
- N0's code is machine-checked, with no unlisted assumption.
- Graphing and Integration have reviewed the meter's interface, through the owner. (Done 2026-12-24: both "fine".)
- The records are complete. One pull request, on the owner's word.

## 6. Risks

- **Neither tool may prove S3 at a fair price.** Then the owner gets the numbers and the choices: a third tool, or a different split between machine-checked code and written analysis. The second would change a rule of the owner, so it is the owner's decision.
- **The tools move fast.** Versions are pinned and raised only on purpose, in their own pull request.
- **Checking in CI may be slow or large.** It is measured before the job is added.
- **Bigint may change the functions we study.** BIGINT11, only proposed, would rework division. If a proof rests on Knuth division, the bigint session is told before that gate is planned.
