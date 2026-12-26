# INTEGRATION 9A verification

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

## Handoffs
- The research and the plan are by claude / claude-opus-5-5 / opus-5.5 (2026-12-15 and 2026-12-16), in the branch's
  git-ignored `.task_tmp/integration-9a/`; claude / claude-opus-5-6 / opus-5.6 continues from 2026-12-23.
- The outside review handoff was reread against `main` `33591108d` on 2026-12-23: Integration's Rust code has not changed
  since it was written. The owner then put the study first: it is held, and refined with G0a's results before it is sent.

## backend
- **C0 (2026-12-23), records only:** `npm run test:memory-protocol`, and `git diff --check`.

- **G0a (2026-12-23 and 2026-12-24), study only, in scratch:**
  - the survey of code sizes;
  - the compiler experiment on a scratch copy (470 library errors; 386 crate places classified);
  - the constants of 7 curves over Q(c), checked exactly (sympy, throwaway environment);
  - 19 fixtures checked by exact differentiation (all pass);
  - five literature batches read in full.
  - Records: `npm run test:memory-protocol` and `git diff --check`.

- **G0b (2026-12-24), study only, in scratch:**
  - the reviewer's fixtures F1–F3, P1 and N3 checked exactly (sympy, throwaway environment);
  - Gao's kernel dimension mod p compared with the true constant degree on G0a's seven curves (agrees);
  - papers read in full: Gao 2001 preprint, Chèze–Lecerf 2007, Masser–Zannier 2020, Babai et al. 1995, Zheng and Xia 2018, Zheng 2019, Kreuzer–Walsh 2023, Voutier 1996.
  - Records: `npm run test:memory-protocol` and `git diff --check`.

- **G1 (2026-12-24), run once on the final code:**
  - G1's 48 tests (debug, and the optimized `vectors` profile on 64- and 32-bit digits);
  - the PORT3 tower vectors `vectors_g3a`–`g5c`, `records_tower`, `proof` and `proof_negative` (13 files, 25 tests, optimized, 46 s);
  - PORT4's `vectors_port4_g15a`–`g15e` for the proof-reader change (10 passed, 1 ignored);
  - the edited modules' unit tests (33 passed, 1 ignored);
  - clippy with `-D warnings`; `cargo fmt --check`; `npm run test:file-sizes`; `npm run test:license-headers` (Node 26);
  - six planted faults, all caught after one missing tamper test (a substitution image of the wrong kind) was added;
  - `npm run test:memory-protocol`.

- **G2a (2026-12-24), once on the final code:**
  - frozen data, optimized: 22 binaries, 45 tests (`vectors_factor_g1`, `vectors_g3a`–`g5c`, `records_tower`, `records`, `records_alg`, `proof`, `proof_negative`, `stops`, `vectors_g2a`, `vectors_port4_g2a`/`g2b`/`g4`/`g4r`);
  - G2a's, G1's and the edited modules' tests on 64- and 32-bit digits;
  - clippy `-D warnings`, `cargo fmt --check`, `npm run test:file-sizes`, `npm run test:license-headers`;
  - seven planted faults (all caught after two tamper tests were added; one guard redundant);
  - `npm run test:memory-protocol`.

## Not checked yet
- Everything built: G1 on.
