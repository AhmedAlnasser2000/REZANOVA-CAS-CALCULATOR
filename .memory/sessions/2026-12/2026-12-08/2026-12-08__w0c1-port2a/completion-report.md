# Completion report — W0C-1 PORT2a

Date: 2026-12-08. Specification: `docs/architecture/equation/w0c1-port-spec.md` (§4 the parts, §7 the loader, §9 findings, §10 results, §11 PORT2a).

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

Port the polynomial route's maths to Rust as the first of PORT2's two pull requests. The user decided (2026-12-08):
- PORT2 is two pull requests: PORT2a the maths (the representation, the polynomial decision and its verifier), PORT2b the response (rows with their notes, the router's shell, the document, replay, the LaTeX printer, the display);
- the LaTeX printer goes in a new crate `rezanova-display` (PORT2b);
- CodeQL's two alerts on the loader are fixed in PORT2a's first commit, and PORT1's speed against TypeScript is recorded with it;
- each port gets a new branch from `main` holding only its own commits.

## What was built

1. **The loader calls only listed names:** each workspace lists the names its pages may call (Equation: `solve`); the pool refuses any other before posting, and the worker's call table comes from the module's own exports. PORT1's speed note and the benchmark `npm run bench:equation-port`.
2. **The representation** in `crates/rezanova-equation/src/core/representation/`, one module per TypeScript file: the store, SHA-256, relations, MathJSON, transforms and proof logs, solution sets, exact evaluation, enclosures, real order, angles, the unit circle, arc units, kernel identity, log zero, defined folds, root identity. Also `parameters/mpoly.rs`, `cad/recursive.rs` completed, an insertion-ordered map, and `js_sort` (V8's comparator order).
3. **The polynomial decision** in `core/decision/`: rational forms, the univariate decision, real sets, radical forms, algebraic coefficients, number-field zeros, the rules, solve and verify.
4. **The vectors:** the referee `tools/equation-port/outcomes.ts` writes the 532 runs; the harness replays them in the referee mode and the product mode, natively and in both WebAssembly builds; the tally and outputs digest are pinned. The benchmark adds whole decisions.
5. **Records:** the spec's §9–§11, the roadmap row, current state, the journal, this dossier.

## Results

- 531 runs byte for byte, 1 by meaning (L1257/complex); all 532 equal in the product mode (in fact byte for byte: answers show the catalog's isolating regions).
- Work 44,005,939, allocation 29,228,473 and the outputs' digest `a832dd02bc6600f3` are equal natively with 64-bit and 32-bit digits and in the plain and SIMD WebAssembly builds.
- Whole decisions: TypeScript 1,315 ms, native 551 ms, WebAssembly 941 ms; median run 2.4× faster in WebAssembly; 23 complex runs slower (our own correctly rounded float guesses).

## What is next

PORT2b on a new branch from `main` after this merges: reading the rows with their notes, the router's shell, the answer document and replay, the LaTeX printer in `rezanova-display`, the display and the preview, checked on whole responses.
