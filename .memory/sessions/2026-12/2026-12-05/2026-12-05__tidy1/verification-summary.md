# Verification summary — TIDY1 (with CANONICAL-RESULT-RETIREMENT1)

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

## Checks for TIDY1 (2026-12-05, Node 24)

| Check | Result |
| --- | --- |
| Equation, display, golden and contract suites after steps 1–4 | 97 files, 1,237 tests pass |
| Printer, layout, service and parameters tests after the corpus corrections | 204 tests pass |
| Corpus before/after, 3,080 runs a side (`tidy1-corpus-diff.md`) | 0 outcome kinds changed; 183 texts changed, each read; `-(-` 30 → 0; no "Otherwise" beside a root definition |
| Playwright, Chromium, built app at `2216bcab`: `new-equation.spec.ts` declaration rows (the diode) | pass: "If I > -I_s:" and "Otherwise:" copied and shown |
| Mutation checks: a factor of unknown sign dropped; a flip without a proven sign; isolation by a negative coefficient not flipping; "Otherwise" without the complement check or the one-condition guard; the verifier's equivalence always true | all caught |

## Checks for the retirement and the whole branch (2026-12-05, Node 24, Rust 1.100.1)

| Check | Result |
| --- | --- |
| `tsc -b` | pass |
| ESLint | pass (one existing Graphing warning) |
| Unit tests (`vitest run`, Integration's slow lanes excluded by config), on the final tree | 266 files, 2,318 tests pass (2 skipped) |
| `test:ui` | 46 files, 269 tests pass |
| Result contract, current contract (40 tests incl. the carried-over cases), MathJSON coverage, golden, print hygiene | pass |
| App-state, runtime and History shell tests after the cleanup fix | 108 tests pass |
| `cargo test --lib` in `src-tauri` (`test:desktop-rust`) | 78 tests pass |
| Printer migration (baseline unchanged), CI alignment (17 static gates), seam-impact selector (20), compartments, OOE, surface-protocol boundaries, codex workflow, source mirrors, memory protocol, file sizes | pass |
| Playwright, Chromium, built app: new-equation (5), History persistence (5), canonical-current-persistence (1), guide page (2), canaries (2) | 15 of 15 pass |
| Theme screenshot, `history-entries` scene (schema-7 seed) | captured, three rows render |
| Bundle report against `main` built the same way | eager JS 1,359.37 → 1,323.82 kB raw; gzip 384.51 → 377.61 kB; workers 4,993.42 → 4,978.22 kB |
| Mutation checks: a V1 row kept by History; a version-8 row dropped; the desktop accepting a V3 append; the full write-back restored | all caught |

`cargo test` without `--lib` also runs `tests/clipboard_linux.rs`, which needs a display server; it fails in this container for that reason and is not part of `test:desktop-rust`. `cargo fmt --check` in `src-tauri` reports 8 older diffs in code this branch did not touch; the changed code is formatted.

## Not run

- Integration's slow lanes, Notebook suites and crusher cases (the owner's rules).
