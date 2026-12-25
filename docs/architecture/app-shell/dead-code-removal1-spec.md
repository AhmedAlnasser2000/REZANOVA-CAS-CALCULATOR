# DEAD-CODE-REMOVAL1: the app's zombie code removed, and kept from coming back

**Status (2026-12-23):** complete, merged as #142 (`e4a8bceea`, 2026-12-20). G0 (the map), G1 (dead files and names), G2 (test-only leftovers), G3 (export clutter outside Graphing), G4 (two unused packages), G5 (the permanent check) and G6 (the full verification) built on `claude/dead-code-removal1` from main
`613476ee5`. A removal across workspaces, so it follows OLD-CODE-REMOVAL's rule: the map first, nothing
deleted without the owner's go. Dossier: `.memory/sessions/2026-12/2026-12-20/2026-12-20__dead-code-removal1/` (the
full map is its `g0-map.md`).

## 1. Decisions (owner, 2026-12-20)

1. **Who and when:** Claude, one milestone on its own branch once #140 merged, before Integration's 9A; one pull
   request.
2. **Removed:** the dead files and names; test-only leftovers with the tests that only exercise them; the export
   clutter; the unused packages (`decimal.js`, `@typescript-eslint/eslint-plugin`).
3. **Kept:** `NotebookPictureFormatControls.tsx` (Notebook's unwired toolbar, for its rebuild); staged test-only code
   (built and tested first, wired later), each with its reason; the on-purpose code (the surface-protocol spine, the
   Node adapters, the validators' support files, the MathLive prototype's CSS, the reset-for-tests hooks).
4. **The permanent check fails only on dead code:** a `src/` file nothing reaches, an export nothing imports and its
   own file does not use; an allow-list holds on-purpose cases with reasons; test-only code is reported, never failing.
5. **The printer-migration validator's stale entries are cleaned,** and its parts left with nothing to do are trimmed:
   exempt lanes, result builders, function contexts and migration wrappers.
6. **Notebook's dead names go** like the others; its toolbar and its 6 staged names stay.
7. **Graphing keeps its export clutter** (its 160 files are under active work); its dead names and the dead helpers in
   its kept complex-sampling code go.
8. **The test-only list** (36 leftovers to remove, 21 staged and 35 test infrastructure to keep) is approved as G0
   listed it.

## 2. Method

The import graph from `src/main.tsx` with TypeScript's resolution (static, dynamic and re-exports, workers through
`new URL(...)` and Vite's `?worker&url`, WebAssembly `?url` imports, CSS `@import`), over `src/`, `e2e/`, `tools/`,
`tests/`, `playground/`, `prototypes/`, `benchmarks/`, `website/` and the root configs. A name is dead when no file
imports it and its own file does not use it; every one was then searched for by text in the whole repository.

## 3. Gates

### G0: the map (built, read-only)

On main `613476ee5`: 3 dead files (plus the kept toolbar); 60 dead names (42 values, 18 types); 92 test-only names; 144
unused re-exports (71 imported by nothing); 672 needless `export` keywords (485 imported by nothing else); 2 unused
packages; the printer-migration validator's stale entries. The sorting and the decisions above came from the owner's
review of it.

### G1: dead files and names (built)

- **Deleted files:** `src/lib/display/printer/equation.ts` and its test (Equation's old printer, ported to
  `rezanova-display`), `src/lib/display/printer/producer-profile.ts` and its test (profiles of removed producers),
  `src/lib/virtual-keyboard/lessons.ts`.
- **Deleted names:** the 59 dead names (60 less the kept toolbar), each with its comment; then, until nothing new was
  dead, what only they had used: 4 unused imports and 4 local helpers in the first pass, 2 more in Graphing's
  validation, and 16 names in four waves of the sweep (Notebook's `moveNotebookTopLevelNode`, the result contract's
  `validateCanonicalAnswer`, and the whole LaTeX-formatting half of Graphing's kept complex-sampling `exact.ts`).
- **The printer-migration validator:** 12 registrations of removed producers and one missing reference folder gone;
  the exempt lanes, result-builder rule, function contexts and migration wrappers removed with the 5 tests that
  exercised them; the other tests moved from deleted paths to the live `src/lib/calculus/` lane; registry 282 → 109
  lines, core 664 → 617, tests 11 → 6; the baseline accepted with its reason. It still classifies every result field
  and fails on an unregistered one.
- **In all:** 36 files, 1,757 lines removed and 19 added (`src/` and `tools/`).
- **Checked:** `tsc -b`; ESLint on every changed file; the affected unit tests (144 files, 1,056 tests) and UI tests
  (44 files, 287 and 4 skipped); the printer-migration, compartments, result-contract, MathJSON-coverage, file-size and
  license-header validators; the sweep shows no dead name left but the kept toolbar. Only two provenance comments in
  `rezanova-display` still name the deleted printer, as the file it was ported from.

### G2: test-only leftovers (built)

- **Removed:** the 25 leftovers still in place after G1 (the 11 profiles went with their file): the old calculator's
  request types (4), the old Equation's complex root readback (2), its canonical diagnostics reader, the removed
  shell's mode check, the first Guide's back and move helpers, a never-wired editor spacing trim, unused timer
  labels (2), the clipboard audit (2), OoE listings and controls the app never calls (8), a compartment lookup and the
  page singleton table; then what only they used (5 imports, 2 local helpers, 6 types in two waves).
- **Their tests:** 12 cases that tested only removed code and the clipboard audit's test file deleted; in mixed cases
  only the removed lines went. Two live behaviours kept their tests by moving to live calls: the event buffer's
  eviction now records one event past the default limit (300) instead of lowering it, and the coordinator's
  cancellation test cancels its own job by ID (`requestOoeJobCancellation`) instead of the latest job of a capability.
- **Found on the way:** the page singleton table only duplicated what `workspace-instances.ts` enforces through
  `SingletonAppPageWorkspaceKind`; the table was never read, the enforcement stays. The OoE plan and host listings
  wrapped Tauri commands (`ooe_list_builtin_plans`, `ooe_list_builtin_hosts`) that the desktop side keeps; the
  desktop app's Rust is outside this sweep.
- **In all:** 34 files, 712 lines removed and 26 added.
- **Checked:** `tsc -b`; ESLint on the changed files; the unit tests (83 files, 653) and UI tests (43 files, 277 and
  4 skipped) related to the changed files; the OoE, surface-protocol, compartments and file-size validators; the
  sweep shows no dead name left but the kept toolbar.

### G3: export clutter outside Graphing (built)

- **Changed:** `export` dropped from 296 names only their own file uses, and 56 re-exports nothing imports removed;
  then, until nothing changed, what that exposed: 6 names whose only use had been an unused re-export or a call to
  themselves (`getNumericOutputSettings`, `getDefaultLanguageMetadata`, `multiplyLatex`, `divideByNumericCoefficient`,
  `addTerms`, and `exactArithmeticLatex`, which only called itself), 24 more needless `export`s, 4 more re-exports and
  2 imports.
- **Graphing left to its session (decision 7):** `src/lib/graphing/`, `src/app/graphing/` and its kept complex-sampling
  code keep 169 needless `export`s and 15 unused re-exports; nothing there is dead.
- **A test made timing-proof (owner: "Fix the test's typing"):** `NotebookPage.ui.test.tsx` cleared the "Starting
  page number" box and then typed 4; the box keeps its typed text only while it stays mounted, so a rebuild between
  the two steps reset it to 1 and saved 14. G3's type-only edits shifted the timing on this machine so that it lost the
  race every time (reverting any of several unrelated type-only edits made it pass). The test now sets the value in
  one change. **The race stays in Notebook** for its rebuild: a typed value can reset if the toolbar is rebuilt
  mid-edit.
- **For G5:** a function that only calls itself is unused; the sweep had counted its recursive calls as uses.
- **In all:** 123 files, 326 lines added and 449 removed (most changes are one keyword on a line).
- **Checked:** `tsc -b`; ESLint on the changed files; the unit tests (183 files, 1,293) and UI tests (50 files, 319 and
  4 skipped) related to the changed files; the OoE, surface-protocol, compartments, printer-migration, result-contract,
  MathJSON-coverage and file-size validators; the sweep outside Graphing: nothing dead, no needless export, no unused
  re-export.

### G4: two unused packages (built)

- `decimal.js` (a dependency nothing imports) and `@typescript-eslint/eslint-plugin` (a development dependency the lint
  configuration takes through `typescript-eslint`) leave `package.json` and the lock file's root entries
  (`npm uninstall --package-lock-only`). Both stay installed as dependencies of Compute Engine and jsdom, and of
  `typescript-eslint`, at the same versions (`npm ls --package-lock-only`); nothing installed changes. npm also
  refreshed its own index of the existing install (`node_modules/.package-lock.json`), which still lists both.
- **Checked:** the lock file's change is exactly the two root entries; `npm run test:ci-gate-alignment` (64) passes;
  ESLint loads its configuration and passes.

### G5: the permanent check (built)

- **`npm run test:dead-code`** (`tools/dead-code-core.mjs`, `tools/validate-dead-code.mjs`, its test, and
  `tools/dead-code-allowlist.json`), in `test:gate`, CI's static checks and the Linux release workflow (the alignment
  validator requires all three). It runs in about a second on TypeScript 7's native parser, like the other tools.
- **Graph:** the sweep's, with its own bundler-style resolver (no path aliases exist), `import.meta.glob`, and named
  re-exports that pass a use on only when someone asks for the name (so a dead name cannot hide behind an unused
  re-export, which G3 had shown).
- **Fails on:** a `src/` file nothing reaches; an export nothing imports and its own file does not use, where uses
  inside the name's own declaration (recursion) do not count; an allow-list entry that matches nothing; an entry
  without a reason. **Reports:** files and exports only tests or tools use (17 and 249), and re-exports nothing imports
  (81: the surface-protocol spine's index and Graphing's complex-sampling index among them).
- **Allow-list:** one entry, Notebook's picture toolbar (decision 3).
- **Found by it:** `nodeEquationEngine` in Equation's Node adapter, which only tests and tools reach, so the sweep had
  not looked; removed with its import.
- **A G2–G3 slip, fixed here:** the removal tool cut a file's first statement from its full start, which took the
  license header along in 5 files (`runtimeElapsedTime.ts`, `math-notation-context.ts`, `numeric-output.ts`, and two
  files the removals had emptied). The three are restored; the two empty files (`clipboard/capabilities.ts`,
  `types/calculator/abs-types.ts`) are deleted with the lines re-exporting them. The license-header check had not run
  at G2 and G3; it passes now (2,092 files).
- **AGENTS.md:** a Dead-Code Policy section.
- **Checked:** the check's 5 tests (reach through workers, URLs, globs, lazy imports and CSS; dead and recursion-only
  exports; test-only code and unused re-exports reported, `export *` forwarded; the allow-list and its stale entries;
  test files); planted faults on the real tree, all caught (an unreached file, an unused export, a function that only
  calls itself, a dead name behind an unused re-export, the toolbar without its entry, a stale entry); `tsc -b`;
  ESLint; `test:ci-gate-alignment` (64), `test:license-headers`, `test:codex-agent-workflow`, zizmor.

### G6: the full verification (done; recorded 2026-12-23, after the merge)

- **Merged before these results were pushed:** the owner merged #142 with G0–G5 on it, 17 seconds after its CI began;
  the results below came later and were recorded with Integration's 9A C0.
- **Locally, once on the final code (`e30d7f85e`):** 35 of the 36 steps of `test:gate` pass, each run whatever the
  others did: every static check, the unit tests (226 files, 1,474), the UI tests (61 files, 446 and 4 skipped), lint,
  the desktop crate's `cargo check` and tests. The production build passes. The browser step: 232 pass and 2 fail,
  both Graphing's (`graphing-minimum-visible.spec.ts:74`, `graphing-performance.spec.ts:90`), which fail on this
  machine only.
- **On GitHub:** the pull request's run (50548841320) and main's (50548875006, `e4a8bceea`): every job a success,
  the browser tests included.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
