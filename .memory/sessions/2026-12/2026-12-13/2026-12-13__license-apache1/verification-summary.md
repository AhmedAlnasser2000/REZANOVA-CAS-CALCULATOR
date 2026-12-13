# LICENSE-APACHE1 verification summary

## Attribution
- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live
- commit_hash: recorded in the pull request (a commit cannot hold its own hash)

## Scope
- License files, manifests, docs, the website's footer and license file, 2,636 code-file headers, and the new header check.

## Commands
- The new check: `node --test tools/validate-license-headers.test.mjs` (7 of 7) and `node tools/validate-license-headers.mjs` (2,657 code files valid). Two planted faults (a header removed, a header set back to MIT) each fail it.
- Passed, run directly with Node 22 because npm refuses to start under its `devEngines` (Node 24): `test:memory-protocol`, `test:ci-gate-alignment` (19 static gates, the new check among them), `test:codex-agent-workflow`, `test:app-identity`, `test:source-mirrors`, `test:file-sizes`, `test:pillars`, `test:seam-impact-selector`, `test:workspace-freshness`, `test:ooe-boundaries`, `test:compartments-boundaries`, `test:area-studies`, `test:mathfield-placeholders`, and `tools/rust-core-policy` (its test and the check).
- `cargo check --offline --workspace --all-targets` in `crates/` with stable 1.97 (the pinned 1.100.1 was not installed here): every crate builds.
- `git diff --check` on the staged change: clean.

## Manual Checks
- No MIT header is left (`git grep`). The MIT mentions left are records, third-party licenses and the lines that say past releases stay MIT.
- Spot checks: a shebang file, a `@vitest-environment` test, a Rust crate root with `#![...]`, a Python script and `eslint.config.js`.

## Outcome
- Ready for the pull request's CI, which runs the full sets (AGENTS.md: "Full sets run once, in the pull request's CI").

## Outstanding Gaps
- Not run here because they need `node_modules` (installing them needs the owner's yes in this environment): lint, TypeScript, the unit, UI and end-to-end tests, `test:printer-migration`, `test:result-intent`, `test:result-contract`, `test:colour-literals`, the website's build and test, and the desktop crate. CI runs them.
- The binder's build identity (an FNV-1a hash over its Rust sources) changes with the headers, from `fnv1a64:7ad0ae5e6d88c4a7` to `fnv1a64:5fe0daaf40ab568b`. The first CI run failed `requests.ts --check` (e2e-linux) and `page-reading.test.ts` (ci-linux): both compare a fresh reading with stored requests through a `withoutBuild` helper that removed `problem.build`, while the identity sits at `problem.binder.build`, so the identity was compared against their own documented intent. The follow-up commit makes both helpers remove `problem.binder.build`. A replay with the new identity written into the stored requests shows the old helpers flag all 344 benchmark requests and all 2,764 page vectors, the fixed ones none, and a changed reading is still caught. No stored request, vector or pin changes.
- CodeQL flagged `tools/license-headers-core.mjs` for escaping only `/`; the follow-up commit escapes every special character. Its eight other alerts are code that only gained the header.
