# Verification summary — Integration PORT4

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
- attribution_basis: live

## G0

- **Read-only:** neither run touched a tracked file; the capture wrapped the kernel's functions in memory as the tests loaded them (a Vite plugin in the scratch config), so no kernel file was edited or reverted. The scripts, coverage data and captured cases stay in `.task_tmp/port4-g0/`.
- **The measurement run:** 216 test files (the three slow cases never run), 211 pass and the five `*-measurements` files are skipped unless asked for; 1,787 tests, 45 minutes.
- **The capture run:** the same 216 files once more, 211 pass and the five measurement files skipped, 1,787 tests, 15 minutes; 17,446 distinct cases kept (47 problems), counted by gate in the spec's G0 section; `git status` afterwards lists only the records.
- **Records:** `npm run test:memory-protocol` and `npm run test:file-sizes` pass.

## G1

- **Parity:** 334 typed integrals answered by TypeScript's page service once each (its own process, 3-minute ceiling; none reached it): Rust's documents and early answers identical on 331 natively and in the plain and SIMD WebAssembly builds (`page.tsv`, kind 21), better on 3 (TypeScript's integer cap), and the Compute Engine's own overflow handled on the page as before. The record corpora unchanged (175 + 3 better, 108), their full-result digests re-pinned for the failure reason.
- **Rust:** the crate tests (page, saved files, the exports); `npm run test:rust-core` passes: format, clippy (both digit sizes and both WebAssembly targets), the tests at both digit sizes, and the plain and SIMD modules (the product module imports only its memory and the preview listener and exports only the convention's functions; the harness module replays every vector file and the page vectors: 331 identical, 3 better).
- **The page:** `npx tsc -b`, ESLint on the changed files, the runtime, drafts, page-isolation, goldens (16, now on Rust), runtime-probe and UI tests; the regular unit lane (2,373 tests; one TypeScript-referee test fixed to check its preview with the page's two limits); the UI lane (47 files, 286 tests); `npm run build`; Playwright on the built app: the 11 New Integration specs and the persistence spec pass.
- **Records:** `npm run test:memory-protocol` and `npm run test:file-sizes` pass.

