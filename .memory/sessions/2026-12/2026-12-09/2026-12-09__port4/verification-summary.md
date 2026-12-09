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

## G2a

- **Parity:** 1,384 distinct captured calls (`port4-g2a.jsonl`): 1,188 identical, 2 better, 3 both stop, none worse, 184 deferred to G2b, 7 not replayed by kind; natively (`tests/vectors_port4_g2a.rs`, counts pinned in `records-digest.txt`) and inside the plain WebAssembly harness module (`tools/integration-port/wasm-parity.mjs`, kind 22, 199 ms, every other vector file unchanged).
- **Rust:** 17 new unit tests (fields, the one-extension ring against exact arithmetic on Q(√2)(√3), zero divisors and bad primes, the GCD over Q, a quadratic field, a two-level tower and with large coefficients, coprime and trivial inputs, tampered certificates); format; clippy with 64-bit and 32-bit digits and for wasm32; the two Integration crates' tests at both digit sizes (31 test binaries, 259 tests each; the WebAssembly crate's kind test now finds 23 unknown and 22 the G2a vectors); `npm run test:file-sizes`.
- **Measured:** three stress GCDs in the WebAssembly harness module and natively (spec, G2a result); scratch tools in `.task_tmp/port4-g2/bench/`.

## G2b

- **Parity:** G2a's vectors replay in full (1,372 identical, 2 better, 3 both stop, none deferred); G2b's 4,131 distinct captured calls (`port4-g2b.jsonl`): 4,101 identical, 10 better, 10 both stop, none worse, 10 counted by kind; natively (`tests/vectors_port4_g2b.rs`, counts pinned in `records-digest.txt`) and inside the plain and SIMD WebAssembly harness modules (kind 23, about 1.65 s; kind 22, about 0.54 s).
- **Rust:** 27 more unit tests (Kronecker products against schoolbook over Q, a monic and a non-monic field, byte-boundary values; resultants against Sylvester determinants; norms over Q(√2) and Q(x)(√x); Trager's factorization, levels over algebraic fields, tampering; matrices with a singularity certificate; derivatives; TypeScript's Hermite cases; subresultant specialization); format; clippy with 64-bit and 32-bit digits and for wasm32; the two Integration crates' tests at both digit sizes (32 test binaries, 280 tests each); `npm run test:file-sizes`; `npm run test:memory-protocol`.
- **Measured:** the stress GCDs with Kronecker products natively (spec, G2b result); scratch tools in `.task_tmp/port4-g2/bench/`.


## G3

- **Parity:**
  - G0's capture: 1,520 of 1,520 distinct calls identical (`port4-g3.jsonl`).
  - TypeScript's recorded solves: 2,395 of 2,395 distinct calls identical (`port4-g3r.jsonl`). TypeScript solved G0's 47 saved problems once each, in its own process with the 180 s ceiling; 8 of them reach G3.
  - Both checked natively (`tests/vectors_port4_g3.rs` and `tests/vectors_port4_g3r.rs`, counts pinned in `records-digest.txt`) and inside the plain and SIMD WebAssembly harness modules (kinds 24 and 25, about 80 ms and 2.8 s), with every earlier vector file unchanged.
- **The ceiling incident:** the first recording run killed only `vite-node`'s launcher, and two problems ran past 180 s. The runner now kills the process group, and both problems re-ran alone within the ceiling (129 s and 175 s).
- **Rust:**
  - 27 new unit tests;
  - format;
  - clippy with 64-bit and 32-bit digits and for wasm32;
  - the two Integration crates' tests at both digit sizes (34 test binaries, 308 tests each);
  - `npm run test:file-sizes` and `npm run test:memory-protocol`.
- **Measured:**
  - root finding against TypeScript's field-element loop, both in Rust (spec, G3 result): 12× on F_101 and about 1,050× on F_10007;
  - the recorded calls replay in 2.0 s natively, spread across kinds;
  - scratch tools in `.task_tmp/port4-g3/bench/`.
