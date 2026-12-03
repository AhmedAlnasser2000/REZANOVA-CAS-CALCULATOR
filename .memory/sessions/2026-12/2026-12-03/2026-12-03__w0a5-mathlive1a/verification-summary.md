# Verification summary — W0A-5 MATHLIVE1 part 5a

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

## Checks

- **Unit:** `src/lib/mathlive-ext/mathlive-ext.test.ts`, 5 tests.
- **Playwright** (`npm run test:mathlive-ext`; locally Chromium launched from `/opt/pw-browsers/chromium` through a config outside the repository): 9 checks pass on MathLive 0.111.4.
  - **Fences:** the phantom fence stays fixed for ten fence spellings.
  - **Meaning tokens:**
    - a token round-trips and reports its meaning;
    - without the guard, MathLive edits inside a token;
    - with the guard, the caret never rests inside one (arrow keys, code moves, real mouse clicks);
    - typing beside a token stays outside, and Backspace removes the token whole;
    - copy and paste keep it;
    - the binder reads the stored meaning, with the two-meanings hint.
  - **Snapping:** declared names snap, and the binder reads `\mathit{massive}` as the declared name.
- **Mutation checks:** 4, each caught (spec §3).
- **Gates:**
  - `tsc -b` (with the prototypes) and ESLint;
  - `test:file-sizes`, `test:ci-gate-alignment`, `test:memory-protocol` and `test:app-identity` (Node 24).
- **Not run:** Integration tests (the user's standing instruction) and Notebook's (user). No app code changed, since the package is not wired in until W0B-1.
