# Commit log — W0B-1 WIRING1 part 1a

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
- committed_by_agent: claude
- committed_by_agent_model: claude-opus-5-5
- committed_by_agent_family: opus-5.5
- attribution_basis: live

## Commits

0. `4084524c` Merge `main` (GRAPH-KERNEL1 K1, #75; GRAPH-MODROUND1, #76) into the branch.
1. `50a3da83` The specification and the user's decisions; the roadmap marks W0A-6 merged and splits W0B-1.
2. `1403a806` The input module is built with the app (`tools/build-input-wasm.mjs`, `tools/cloudflare-build.sh`, CI steps).
3. `3d0c6545` The binder's contract and loader in `src/lib/input-language/`.
4. `c9809b08` The bridge from the bound problem to the solver's rows; seam 1 through it.
5. `3283607e` The page reads with the binder in a worker; the solver takes bridge rows; Compute Engine test-only, with the import check.
6. `ad489274` The binder reads typed `\lbrack` brackets and refuses units until U1 (Rust).
7. `a59c7067` Declaration rows on the Equation page.
8. `ec16c5b7` Playwright checks, the kind list's colours in WebKitGTK, and records (the specification's §8, the roadmap, this dossier, memory).
9. CI fix: `test:ui`, `test:app-runtime-contracts` and `test:feature-probes` build the input module first (`ci-linux`'s seam step ran a UI test before it existed); the bridge strips a name's leading backslash with an anchored pattern (CodeQL).

10. Keys typed at once land in the field meant for them: `takeFocusAtOnce` in the MathLive adapter, used by MathEditor; a Playwright test that types with no pause; the records.

One pull request (part 1a), merged with a merge commit. Parts 1b and 1c follow as their own pull requests.
