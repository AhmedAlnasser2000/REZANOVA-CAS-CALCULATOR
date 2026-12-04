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

## Gate 3 (`backend`)

Logs are in the ignored `.task_tmp/deps-security1/gate3/`. The focused set is every zod user and its consumers: `src/lib/result-contract`, `src/lib/graphing/contracts`, `src/lib/graphing/ooe`, `src/lib/ooe`, `src/lib/app-state`, `src/lib/compartments`, `src/lib/display/printer` and `src/lib/symbolic-engine/equation/result.test.ts`.

| Check | `zod` 4.3.6 | `zod` 4.6.7 |
| --- | --- | --- |
| Focused tests (`vitest`, 4 workers, 61 files) | 535 pass | 535 pass |
| `npm run test:canonical-result-v2-enforcement` | pass (12 vitest, 29 node) | pass (12 vitest, 29 node) |
| `npm run build` (`tsc -b`, Vite) | pass (after gate 1's rebase) | pass |
| `npm run test:ci-gate-alignment` | — | pass |
| `npm audit signatures` | — | 710 signatures verified, 123 attestations (zod among them), none invalid or missing |

- **The fix, measured:** `z.array(z.string()).max(10).safeParse` on 1,000,000 numbers gives 1,000,001 issues in 1,242 ms on 4.3.6 and one `too_big` issue in 4 ms on 4.6.7 (4.3.6 installed with `--no-save`, then reverted by `npm ci`; the lockfile was unchanged).
- **The full unit suite** runs on the pull request's CI (user decision).

## Gate 4 (`backend`, desktop)

Logs are in the ignored `.task_tmp/deps-security1/gate4/`.

| Check | Tauri 2.10.2 | Tauri 2.13.0 |
| --- | --- | --- |
| `cargo test` on `src-tauri` | 79 pass | 79 pass, no source change |
| `npm run test:clipboard-tauri` | 1 pass | 1 pass |
| `npm run test:clipboard-contract` | 19 + 33 pass, audit pass | 19 + 33 pass, audit pass |
| `cargo check` | pass | pass, no warnings |
| `npx tauri build --debug --no-bundle` (includes the npm/crate mismatch check) | pass | pass |
| `npm run test:desktop-smoke` (WebGL2, field shader, 3D surface, complex and real GPU paths) | 2 layout failures | 0 failures |
| `test:ci-gate-alignment`, `npm audit signatures` (709 verified), `test:file-sizes`, `git diff --check` | — | pass |
| User's hand check: window, package import, clipboard | — | pass |
| User's hand check: export | freezes (probe) | freezes (probe and by hand) |

- **Lockfile versions:** `tauri` 2.13.0, `cookie` 0.18.3, `serde_with` 3.22.0, `glib` 0.22.11, no `rand`, `zip` 9.9.0, each past its advisory's fixed version.
- **Export freeze probe** (`.task_tmp/deps-security1/gate4/export-hang-probe.mjs`, WebDriver, own `XDG_DATA_HOME` per run): the page answers before the call (7–76 ms); the script that only starts `notebook_begin_export_save` never returns on either 2.10 (a separate worktree at gate 3, `75a3a714`) or 2.13.

## Gate 5 (`backend`, desktop)

Logs are in the ignored `.task_tmp/deps-security1/gate5/`.

| Check | Before the fix | After the fix |
| --- | --- | --- |
| Export probe (WebDriver, own `XDG_DATA_HOME`): does the page answer 4 s after the save command starts? | never (2.10 and 2.13) | yes, in 3–6 ms; the command waits on the open dialog |
| Guard test `synchronous_commands_never_wait_for_a_dialog` | fails, naming `notebook_begin_export_save` | passes |
| `cargo test` on `src-tauri` | 79 pass | 80 pass |
| `cargo check` | — | pass, no warnings |
| `rustfmt --check` on `command_threads.rs` and `notebook_storage/mod.rs` | — | clean |
| `npm run test:desktop-smoke -- --env XDG_DATA_HOME=<scratch>` | — | pass; the real profile's `calculator-state.json` unchanged |
| `npm run test:clipboard-tauri` | — | pass |
| User's hand check: Word export, cancel, `.cwiznb` export and import | freezes | pass |

## Gate 6 (`backend`, CI)

| Check | Result |
| --- | --- |
| `cargo test --lib` with no display (`DISPLAY`, `WAYLAND_DISPLAY`, `XDG_SESSION_TYPE` unset) | 79 pass; the app binary untouched |
| `npm run test:desktop-rust` | 79 pass |
| `npm run test:ci-gate-alignment` | 20 tests pass; 20 static gates |
| Mutation: the `ci.yml` step removed | the validator fails: "CI ci-linux job must include run: npm run test:desktop-rust"; restored |
| ESLint on `tools/ci-gate-alignment-core.mjs`, `git diff --check`, memory validator, file sizes | pass |
| The step on GitHub's runners | not yet run (the branch is not pushed) |
