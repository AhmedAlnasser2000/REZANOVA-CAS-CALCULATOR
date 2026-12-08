# Completion report — W0C-1 PORT2b

Date: 2026-12-08. Specification: `docs/architecture/equation/w0c1-port-spec.md` (§6 the boundary, §7 the loader, §9 findings, §10 results, §12 PORT2b).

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

Port the Equation response around PORT2a's decision, as the second of PORT2's two pull requests. The user decided (2026-12-08):
- Rust checks the whole request, the stored problem's shape included ("Rust checks it all");
- PORT2b is one pull request, on a new branch `claude/w0c1-port2b` from `main`;
- the wrong display found while porting the printer (x^(−1/2) shown as 1/x) is fixed in both engines ("Fix in both now").

## What was built

1. **`rezanova-contract`:** the size bounds and the document builder (TypeScript's order and messages), the stored problem's check (the problem schema, the input language's row, kind and origin rules, the binder-text rule).
2. **`rezanova-display`** (new crate): the Equation printer and the canonical LaTeX. It depends on `rezanova-contract` and `rezanova-bigint` (the plan said the first only; the printer needs JavaScript's `BigInt` and `Number` semantics).
3. **`rezanova-equation`:** the request and the rows with their notes, reading formulas, the router's shell, the answer document and its replay, `periodic/rectangular`, the display (values, layout, sets) and the service. Partial modules (`assume`, `constants`, `cad/solve`) say what they port; everything outside the share answers "Not solved by the Rust engine yet.".
4. **The boundary and the loader:** `req_solve` answers with the engine; previews go out through the imported `env.req_preview`; the host gives the import only to a module that declares it, the worker posts the preview before the answer, the pool hands it to `onPreview`.
5. **The vectors:** `tools/equation-port/responses.ts` writes 1,040 responses (the 1,002 share runs and 38 request checks) and 2,904 routes. The harness replays them in the referee and product modes, natively and in both WebAssembly builds. The Node and Chromium engine checks run every response through the product module.
6. **The x^(−1/2) display fix** in TypeScript's printer and Rust's, with three new TypeScript printer cases.
7. **Records:** the spec's §6, §7, §9, §10 and §12, the roadmap row, decisions, current state, the journal and this dossier.

## Results

- Responses: 1,039 byte for byte, 1 by meaning (L1257/complex, one V8 float); all 1,040 equal by meaning in the product mode.
- Work 390,004,162, allocation 178,451,247 and the outputs' digest `2a153d00ebd78035` are equal natively with 64-bit and 32-bit digits and in both WebAssembly builds.
- Routes: 2,261 the same as TypeScript; 643 need the CAD check first (553 parametric, 61 CAD, 28 systems, 1 formulas).
- Every Rust document passes TypeScript's schema-7 validator, in Node (both builds) and Chromium; every preview arrives before its answer.
- 8 of 8 mutation checks caught.

## Found in TypeScript (spec §9)

- The printer's x^(−1/2) as 1/x: a wrong display, fixed in both engines (user).
- "stopped: result-size" is unreachable: the builder throws first (W1).
- A glued control word before a named atom (`\pir_{1}`), reached by no corpus run (W1).
- A request whose rows are not an array makes `executeEquation` throw; Rust answers "Invalid request" (W0C-2).
- A complex root binder is read back by its exact disk, which follows the float guesses, so a TypeScript document is not readable where Rust's disk differs (one corpus run; W0C-2, for History).

## What is next

PORT3 on a new branch from `main` after this merges: certified numerics, the closed-form routes and constants.
