# DEAD-CODE-REMOVAL1: the app's zombie code removed, and kept from coming back

**Status (2026-12-20):** G0 (the map) and G1 (dead files and names) built on `claude/dead-code-removal1` from main
`613476ee5`; G2–G6 follow. A removal across workspaces, so it follows OLD-CODE-REMOVAL's rule: the map first, nothing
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

### G2–G6 (planned)

G2 the test-only leftovers with their tests; G3 the export clutter (outside Graphing); G4 the packages; G5 the
permanent check; G6 the records, the full verification once and the pull request.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
