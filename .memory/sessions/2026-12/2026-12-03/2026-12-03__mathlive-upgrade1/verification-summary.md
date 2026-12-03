# Verification summary — MATHLIVE-UPGRADE1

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

- **Static:** `tsc -b`, and ESLint on the changed file.
- **Unit:** the 24 test files (206 tests) that load MathLive pass.
- **UI** (Integration's excluded): 373 passed and 4 skipped.
  - One Notebook test failed: "keeps the inspector contextual…". It also fails in 3 of 4 runs on 0.108.3.
  - Notebook is out of scope until it is reconstructed (user).
- **Playwright** (Chromium, launched from `/opt/pw-browsers/chromium` through a local config, because the repository's Playwright looks for another build): 128 of 130 passed.
  - Covered: the canaries, Graphing, Equation, the guide, History, and persistence.
  - The two failures (`graphing-ptx2` z-map dot, `graphing-performance` throttled checkpoint) fail the same way on a 0.108.3 build.
- **Behaviour probe** on the built app, both versions: typing, the context menu, the virtual keyboard, and the textbox label.
- **Phantom bracket** (Playwright on a bare `math-field`, one fresh field per fence): `x=\left<fence>`, then `''`, then `y=2`. On 0.108.3 all ten fences stay stuck; on 0.111.4 none does. Through the Equation row on a built app it reproduces on 0.108.3, and on 0.111.4 the field never sticks.
- **Gates:** `test:mathfield-placeholders`, `test:file-sizes`, `test:ci-gate-alignment`, `test:memory-protocol` and `test:app-identity` (Node 24).
- **Not run:** Integration tests (user's standing instruction), Notebook's (user), and WebKitGTK, which the desktop app uses (not installed here; the user is asked to type in the desktop build once).
