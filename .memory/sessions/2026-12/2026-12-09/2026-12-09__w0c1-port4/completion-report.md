# Completion report — W0C-1 PORT4

Date: 2026-12-09. Specification: `docs/architecture/equation/w0c1-port-spec.md` (§9 findings, §10 results, §14 PORT4).

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- committed_by_agent: claude
- committed_by_agent_model: claude-opus-5-5
- committed_by_agent_family: opus-5.5
- attribution_basis: live

## What was asked

Port W0C-1's last part: CAD, parameters, systems with their certified points (the Krawczyk test), formulas, the real restriction and the full router, matching TypeScript byte for byte. After it, Rust answers every run that reaches the solver; the page keeps TypeScript until W0C-2.

The user decided (2026-12-09):
- **The plan:** one pull request on a new branch, `claude/w0c1-port4`, from `main`. The vector tests run in an optimised build with overflow checks and debug assertions. INPUT1's group-8 gaps go to W3, W4, W5 and U1. The one-member union bug is fixed in both engines. PORT4's runs over 1 s are checked once, then parked.
- **The slow runs' plan:** recorded in the first commit (`slow-runs-evaluation.md` in this folder).
- **While building:**
  - the zero product of 13 factors runs only in the optimised lane;
  - the slow file's one-time check runs to the end, then no more;
  - a typed refusal in the product mode where TypeScript stopped counts as equal.

## What was built

1. **Certified system points:** `numeric/interval`, `floats`, `krawczyk`, `identity`, `contract`, `systems` and `cover_box`, with correctly rounded `exp`, `log`, `tan`, `pow`, `asin`, `acos` and `atan` in `core/float.rs`. The referee records V8's values for them.
2. **The leaves:**
   - CAD's projection, fiber, decomposition, region, locate, feasible and atoms;
   - `parameters/bivariate`, `shift` and `tidy`;
   - `systems/zero-dim` and `verify-zero-dim`;
   - the real restriction;
   - checked against TypeScript on 55 calls with node counts (`core/leaf_cases4.rs`).
3. **The routing cycle:**
   - the 18 files that import one another, and the rest of `assume`;
   - the full router and every verifier, in TypeScript's order;
   - certified points in the document, read back through their certificate and shown by the display;
   - `specialize`'s call into the systems solver.
4. **The vectors:**
   - every route's runs, INPUT1's group 8 read as the page reads it, and 9 seeded certified systems;
   - the harness's refusal category;
   - parity natively and in both WebAssembly builds, the Node and Chromium engine checks, and a PORT4 benchmark set.
5. **TypeScript's own suites,** ported with their cases (about 120 tests), and two new cases from the mutation checks.
6. **Records:**
   - spec §9, §10 and §14;
   - the roadmap row, decisions, open questions, current state and the journal;
   - this dossier.

## Results

- **Parity:** all 1,203 runs, group 8's 36 requests and the 9 seeded systems match TypeScript byte for byte in the referee mode. With PORT2b's and PORT3's, there are 2,987 response vectors: 2,986 byte for byte and 1 by meaning (L1257/complex, PORT2b's).
- **Routes:** every run takes TypeScript's route.
- **Builds:** the same work and digests natively with 64-bit and 32-bit digits and in both WebAssembly builds. PORT1–PORT3's recorded lines are unchanged.
- **The product mode:**
  - every ordinary line is equal by meaning;
  - 4 slow CAD runs that TypeScript stopped give a typed refusal, counted equal (user).
- **Better answers:** 0. No run stops where TypeScript answered.
- **Engine checks:** every Rust document passes the schema-7 validator in Node (both builds, 2,921 responses, 1,753 previews) and Chromium (2,921 in 66.9 s).
- **Speed** (best of 3), PORT4's 1,195 ordinary runs:
  - TypeScript 46.3 s, native 17.1 s, WebAssembly 26.6 s;
  - median 2.75× faster in WebAssembly;
  - 22 runs slower in WebAssembly.
- **The slow file's whole passes:** they suggest Rust is slower than TypeScript on PORT4's 53 slow runs taken together. There are no per-run times (open questions).
- **Mutation checks:** 8 of 8 caught.

## Fixed while porting (Rust only)

- **The stop is sticky,** as TypeScript's is. Before, a stopped solve still listed domain conditions in 4 slow runs, where TypeScript lists none.

## Found in TypeScript (spec §9)

- **The one-member union** (`parameters/cells.ts`): a wrong response. It is fixed in both engines (user) and pinned by a TypeScript test.
- **`holdsAt` in `systems/verify-nonlinear.ts`:** it reads `complexIsZero`'s strings as truthy, so they would count as zero. The branch cannot reach them (W1).

## Port notes (spec §14)

- **Failure texts:** seven verifier failure texts keep only their fixed part in Rust. A correct answer never reaches them.

## What is next

1. The pull request, watched until it merges. The user merges.
2. **W0C-2 PARITY1:** the page moves to Rust, and the TypeScript engine is deleted.
3. **Before re-keying the slow runs:** decide how PORT4's 53 get per-run WebAssembly times (open questions).
