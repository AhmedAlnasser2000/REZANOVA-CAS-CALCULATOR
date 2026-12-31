# RELEASE4: what is built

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

Design: `docs/architecture/app-shell/release4-updater-spec.md`. The owner's steps: `docs/release/update-signing.md` and `docs/release/release-process.md`.

- **Optional updates** in the desktop app: a bar, a card in Settings, four Rust commands (`src-tauri/src/updates/`), the version file `public/desktop/latest.json` with `tools/desktop-version-file.mjs`, and an optional signing job in the release workflow.
- **The packages** replace v0.3.0's, which had another name.
- **Closing the window** waits for the page to save (`src-tauri/src/closing.rs`, `src/app/runtime/desktop-close.ts`). Before, a closing WebKitGTK window lost what was typed last.
- **Settings:** the desktop app stores all 28; a test compares its list with the web side's.
- **Version 0.4.0,** changelog, release notes, README (with the note of 2026-12-21 removed at the owner's word), security policy.

## Before the tag (2026-12-31, `claude/release4-docs`)

The owner's list of 2026-12-30, with one fault found on the way.

- **Function keys** start a function of their own (`#0` in place of `#@`). `a/b`, nCr, nPr and Notebook's cancel keys still take in what stands before the caret.
- **Brackets** (`keepBracketsWhole`, `src/lib/mathlive-ext/adapter.ts`): the on-screen `)` leaves the open bracket, and Backspace and Delete never leave half of one.
- **Half-typed formulas** (`src/lib/input/bounded-latex-parse.ts`): Compute Engine's parser is stopped after 300 dead ends. Finished formulas meet none (278 from our tests), and a row that is stopped says "Keep typing to finish the expression."
- **Freezes** (`src/lib/freeze-watch/`, `src-tauri/src/freezing.rs`): after eight seconds without an answer the desktop app asks Reload or Wait in the system's own window; Chrome, Edge and Firefox show a notice over the page. A frozen page hears no button, so the notice has none.
- **Notebook:** a new formula in the text keeps all its keys (`NotebookViewportMathField.tsx`). The fault dates from NOTEBOOK-LARGE-DOCUMENT-READINESS1 (2026-07-14).
- **SVG pictures** (`src/lib/notebook/media/svg-check.ts`): one strict pass over the tags, with the desktop app's limits. Closes code scanning #58 and #59 once merged.
- **Checksums:** `SHA256SUMS` uses the names GitHub gives the files (dots for spaces).
- **Release documents:** the order of the owner's steps, the version of GitHub's command-line tool that `gh attestation` needs, and the checklists.

## Open

- The rehearsal of the release workflow has to pass before the tag. The first one, on `53c71329f`, found two faults (verification summary). That workflow last succeeded for v0.2.0.
- The three packages carry `LICENSE` and `NOTICE` (owner, 2026-12-31). A list of the notices of the libraries the app uses is not made yet.
- Safari and iPhones show nothing while a page is frozen.
- minimatch 11.0.25 (a tool, not in the app) can be taken once it is seven days old.

- Closed 2026-12-29: the owner's public key is in `src-tauri/tauri.conf.json`, and v0.4.0 has its date in the changelog.
- The blank graph the owner reported on 2026-12-20 is still not reproduced. Graphing draws in the real desktop app and in the browser tests.
- The first real update is the version after 0.4.0.
- `CITATION.cff` follows after the release, with the new DOI.
