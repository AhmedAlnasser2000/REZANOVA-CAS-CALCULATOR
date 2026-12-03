# Verification summary — DEPS-SECURITY1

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

## Gate 1 (`ui`)

Baseline on `origin/main` `484e0f1b` (Tiptap 3.27.3), then the same checks after the bump. Logs are in the ignored `.task_tmp/deps-security1/gate1/`.

| Check | Before | After |
| --- | --- | --- |
| Notebook unit tests (`vitest`, 40 files) | 188 pass | 188 pass |
| Notebook UI tests (`vitest.ui.config.ts`, 18 files, 2 workers) | 88 pass, 4 skipped | 80 pass, **8 fail**, 4 skipped |
| Notebook browser specs (Playwright Chromium, 10 files) | 29 pass | 29 pass |
| `npm run build` (`tsc -b`, Vite) | pass | pass |
| `node --test src/lib/notebook/dependency-licenses.test.mjs` | pass | pass |
| `npm run test:ci-gate-alignment` | — | pass |
| `npm run test:notebook-schema-compatibility`, `test:notebook-gesture-ratchet` | — | pass |
| ESLint on the changed test | — | clean |

- The after-build bundle contains code found only in the new versions (`selectionInside`, `lineboundary`), so the browser run used them.
- A clean `npm ci` from the new lockfile installs Tiptap 3.35.1 and `prosemirror-view` 1.44.0.
- Isolation: Tiptap 3.35.1 with `prosemirror-view` 1.42.9 (installed with `--no-save`, then reverted by `npm ci`) leaves 3 of the 8 UI failures.

## Gate 2 (`backend`)

Logs are in the ignored `.task_tmp/deps-security1/gate2/`.

| Check | `zip` 3.0.0 | `zip` 9.9.0 |
| --- | --- | --- |
| `cargo test` on `src-tauri` (all targets) | 77 pass | 79 pass (77 + the two fixture tests) |
| Notebook storage tests (filter `notebook_storage`) | 21 pass | 23 pass |
| Import fixture test | pass | pass |
| Byte-exact export test | — | pass |
| `cargo check` on `src-tauri` | pass | pass, no warnings |
| `rustfmt --check` on the two edited files | — | clean |
| `npm run test:file-sizes`, `git diff --check` | — | pass |

- **Reverse direction:** a package exported by the 9.9.0 build from the fixture's record is byte-identical to the 3.0.0 fixture (`cmp`); its layout is three stored entries with ZIP64 extra fields, no data descriptors and no ZIP64 end record.
- **Mutation check:** one byte changed inside the fixture's document makes the fixture test fail (hash mismatch); restoring the file (SHA-256 `b3403933…`) makes it pass. Turning `large_file` off in `package.rs` makes the export test fail while the import test passes; reverted.
