# Calcwiz Agent Policy

## Authority And Read Order
- `AGENTS.md` is the authoritative workflow and agent-governance file for this repository.
- `CLAUDE.md` and `GEMINI.md` are compatibility stubs only; they must defer to `AGENTS.md` and must not define competing policy.
- Before substantial work, every agent must read in this order:
  - `AGENTS.md`
  - `.memory/PROTOCOL.md`
  - `.memory/current-state.md`
  - the active `.memory/sessions/<task-id>/...` dossier when one exists
- If any workflow or memory file conflicts with `AGENTS.md`, follow `AGENTS.md` and update the lower-priority file afterward.

## Memory Policy
- After finishing any task that changes code, architecture, tooling, UX behavior, or project workflow, append a concise dated note to `.memory/journal/YYYY-MM-DD.md` before sending the final response.
- If the task locks in a durable product or engineering decision, also append a dated bullet to `.memory/decisions.md`.
- If the task leaves an unresolved design or roadmap choice, append a dated bullet to `.memory/open-questions.md`.
- Durable memory under `.memory/` is expected to be tracked in git; temporary task tracking belongs in `.task_tmp/` and must stay ignored.
- Update `.memory/current-state.md` and the active `.memory/sessions/<task-id>/...` dossier whenever a meaningful task or verified gate completes.
- Memory completeness is a commit gate for meaningful work: before committing code, tooling, UX, architecture, or workflow changes, either stage the required durable-memory updates or record a short explicit reason in the active session/verification note explaining why no durable memory update was required.
- Do not mark a milestone complete when `.memory/current-state.md`, `.memory/decisions.md`, session dossier, or journal updates required by the change are missing.
- `.memory/current-state.md` is a current operating snapshot, not an append-only milestone log. The memory-protocol validator enforces this and the gate fails if any rule is broken:
  - Keep it under the 500-line protocol cap and at most 14 level-2 (`##`) headings.
  - No milestone-id headings (e.g. `## OOE-RS12`, `## DISPLAY-SCHEDULER-POLISH1`); finished-milestone records belong in the journal, `.memory/decisions.md`, session dossiers, or the `.memory/research/milestones/` archive.
  - Refresh the `Last updated: YYYY-MM-DD` line on every meaningful update.
- Daily current-state catch-up is mandatory: if a journal or session dossier exists for a newer date than `.memory/current-state.md`, `npm run test:memory-protocol` fails. Before committing the first meaningful work of a new day, refresh `.memory/current-state.md` so it reflects the current repo posture for that day.
- When updating `.memory/current-state.md`, **replace or trim superseded postures in place rather than appending**. When a section grows stale or the file nears the cap, move the oldest superseded content into the current month's `.memory/research/milestones/current-state-milestone-archive-YYYY-MM.md` (create the monthly file if absent) — never let history accumulate in the snapshot.
- Keep memory updates short, factual, and human-readable. Prefer bullets.
- Do not make runtime behavior depend on `.memory/`.
- If `.memory/` is missing, recreate the existing structure before writing notes.
- Follow `.memory/PROTOCOL.md` for the durable-memory schema, attribution fields, journal format, and handoff rules.

## Agent Attribution Policy
- Every durable memory artifact for a meaningful task or verified gate must record ownership and provenance.
- Required durable-memory fields are defined in `.memory/PROTOCOL.md`, including:
  - `primary_agent`
  - `primary_agent_model`
  - `primary_agent_family`
  - `recorded_by_agent`
  - `recorded_by_agent_model`
  - `recorded_by_agent_family`
  - `verified_by_agent`
  - `verified_by_agent_model`
  - `verified_by_agent_family`
  - `attribution_basis`
- Add `contributors`, `committed_by_agent`, `committed_by_agent_model`, and `committed_by_agent_family` when they materially apply.
- Allowed agent-family values are lowercase `sol`, `terra`, `luna`, `k3`, `astra`, `opus-5.5`, `sonnet-5.5`, and `fable-5.2`.
- `astra` is approved for attribution from 2026-09-08; record the actual model identifier (for example, `gpt-6-astra`). This does not change delegated role assignments or spawning authority.
- `opus-5.5` is approved for attribution from 2026-09-27 for agent `claude` with model `claude-opus-5-5`. It likewise does not change delegated role assignments or spawning authority.
- `sonnet-5.5` is approved for attribution from 2026-09-29 for agent `claude` with model `claude-sonnet-5-5`. It likewise does not change delegated role assignments or spawning authority.
- `fable-5.2` is approved for attribution from 2026-12-02 for agent `claude` with model `claude-fable-5-2`. It likewise does not change delegated role assignments or spawning authority.
- Family fields are prospective from `2026-07-09`. Do not infer or backfill a family for older artifacts.
- The user-confirmed attribution correction maps exact model-field values `gpt-5` and `gpt-5-codex` to `gpt-5.5`. Explicit `gpt-5.4`, `gpt-5.3-codex`, and lower/versioned historical values are protected and must not be rewritten by that correction.
- `primary_agent` means milestone owner, not merely the last editor.
- If an agent only updates memory, verification, or commit metadata, do not overwrite `primary_agent`.
- Every cross-agent handoff must be recorded in durable memory with a short dated note in the active session dossier.

## Workflow Policy
- Default workflow is commit-first, not worktree-first.
- Commit after each meaningful verified gate instead of after every tiny edit.
- When a milestone is sliced internally, treat slices as gates/checkpoints first, not automatic commit boundaries. Verify each slice, record evidence, and keep the final commit aligned to the user-approved milestone or explicitly requested commit split.
- Do not create alphabet-suffix commits such as `MILESTONE1a`, `MILESTONE1b`, or `MILESTONE1c` unless the user explicitly requested separate commits for those slices. Prefer one commit for one named milestone after all slice gates pass.
- Keep explicit user approval before `git commit` and `git push`.
- When a task is being committed, update session commit metadata as part of that same checkpoint whenever possible; do not create a second metadata-only commit just to record the hash unless recovery is unavoidable.
- Before any commit for meaningful work, verify the staged diff includes the expected durable-memory updates or an explicit no-memory-needed note. Do not rely on a later cleanup agent to reconstruct decisions from git history.
- Use `.task_tmp/<task-id>/` for multi-step or UI-heavy tasks that need gate notes, verification logs, or recovery artifacts.
- Label gates as `ui` or `backend` and record verification evidence before considering them complete.
- Worktrees or extra branches are exceptions for parallel isolation, risky rewrites, or recovery scenarios; they are not the default model for this repo.
- Do not make runtime behavior depend on workflow artifacts in `.task_tmp/`, `docs/checkpoints/`, or `.memory/`.
- Every meaningful gate must be labeled `ui` or `backend`.
- Every verified gate must record evidence before commit.
- Every completed task handoff must list which durable memory files were updated.
- Follow `docs/workflow/commit-first-gates.md` for the detailed gate contract and wrong-branch recovery procedure.

## Task Mode Recommendation Policy
- Before substantive work on a new meaningful repository task, root performs only enough read-only grounding to classify the task, then states the recommended route, the main reason, and whether subagents would be used.
- `DIRECT`: explain briefly and proceed automatically without waiting for approval. Use it for cohesive, low-risk work with no useful independent delegation.
- `CONTROLLED`: pause for explicit task-specific approval before spawning agents. Use it for multiple independent investigation, testing, or review lanes with one bounded writer.
- `CRITICAL`: pause for explicit task-specific approval before spawning agents or beginning critical execution. Use it for unresolved high-risk correctness, schema or persistence, security, destructive recovery, or architecture work requiring stricter stops.
- Do not repeat the recommendation for status checks, simple questions, or clear continuations of the current task.
- A material scope change, newly discovered independent task, or completed-task transition requires a fresh recommendation.
- If the user already names a route, explain the assessment and honor that route without reconfirmation.

## Controlled Codex Subagent Policy
- `DIRECT` root-only work is the default. The existence of `.codex/` configuration does not authorize delegation.
- `CONTROLLED` and `CRITICAL` routes require explicit user permission for the specific current task. Permission expires when that task completes or its material scope changes; prior permission never carries forward.
- Root is the sole orchestrator. Only root may spawn, steer, interrupt, or close subagents, and root owns final decisions and the user-facing handoff.
- At most three subagents may be open concurrently. At most one writable role may be active, and `calcwiz_implementer` is the only writable role.
- Explorer, CAS Researcher, Tester, and Reviewer are read-only. Tester must never edit tests, baselines, snapshots, configuration, production code, or durable memory.
- Child agents must not spawn subagents. Recursive delegation is forbidden even when the parent task is authorized.
- Every delegated task requires a bounded context packet naming goal, role need, architecture, execution path, inspect paths, allowed write paths, forbidden paths, invariants, expected output, verification, and stop conditions.
- After one failed remediation cycle, delegated remediation stops and control returns to root. Scope expansion, conflicting ownership, unclassified regressions, or missing authority also return control to root.
- Root or Implementer owns required durable-memory changes. Do not add a Documentation role.
- Role purpose, permissions, output contracts, and stop conditions are model-independent. Current model assignments live only in the reviewed enforcement baseline.
- A model assignment change requires an explicitly approved model-migration gate that checks the installed Codex model catalog and current official OpenAI documentation, updates the baseline and affected agent files together, validates configuration and workflow, and records user approval and rationale in durable memory.
- Never silently replace a retired model, automatically select `latest`, or assume future model families or reasoning levels. Model migration must not widen permissions, concurrency, responsibilities, or spawning authority.

## Visual Output Verification Policy
- For any task that changes, validates, benchmarks, or discusses app-visible mathematical output, agents must use Playwright to inspect the real app output visually before calling the gate complete.
- Unit tests, engine tests, and DOM assertions are necessary but not sufficient for app-visible output gates. They may support the work, but they do not replace Playwright visual verification.
- Playwright evidence must cover the rendered answer/error card, visible facts or assumptions, relevant detail/boundary cards, and obvious overflow/readability problems for the changed or benchmarked surface.
- If Playwright cannot run, the agent must record the blocker, the command attempted, and the missing visual risk in the active session dossier and final handoff. Do not present the output as visually verified.

## Resource-Safe Verification Policy
- After an ordinary implementation or repair, run only the affected tests and relevant contract ratchets. Do not substitute the full unit, UI, or canary suite for impact analysis.
- Before a milestone commit, use focused workspace tests, incremental TypeScript, memory validation, file-size validation, and diff hygiene. Add broader gates only when the milestone's actual blast radius requires them.
- Run complete unit, UI, or canary suites only at a major program closeout, release preparation, or after a genuinely cross-cutting change invalidates broad evidence. `npm run test:gate` is a closeout-scale command, not a routine per-edit gate.
- Any necessary full Vitest run must use at most four workers, run without another heavy gate concurrently, and be announced to the user before launch. The repository Vitest configs and full-suite scripts must retain this four-worker cap.
- A small correction after a successful full run invalidates only its affected evidence when it does not change shared runtime contracts, worker topology, global test infrastructure, or broad behavior. Run targeted regression tests and record that delta; never restart the entire suite automatically.
- A lost terminal transcript, interrupted reporter, or uncertainty about a still-running process is not automatic permission to rerun a full suite. Inspect process state and retained evidence first; if a new full run is still necessary, explain why before starting it.
- Stop orphaned Vitest, Playwright, preview, or dev-server processes when their evidence is complete. Do not leave heavy verification running across a handoff or final response.

## File-Size Ratchet Policy
- `tools/validate-file-sizes.mjs` is a hard anti-regrowth gate for TypeScript source files in `src/` and Rust files in `crates/`.
- Caps count code lines only (FILESIZE-CODELINES1, user decisions 2026-12-02 and 2026-12-03). Comments (including JSDoc, JSX comments and Rust doc comments) and blank lines never count; a line holding code and a trailing comment counts once; string and template contents are code. The checker counts with TypeScript's own parser and a small Rust lexer, never with text patterns.
- The default cap is 1,300 code lines for production files and 1,500 for test files (`*.test.*`, `*.spec.*`, files under `__tests__/`, and `crates/*/tests/`). Existing committed baseline entries above the applicable default remain exact caps.
- Do not park code in comments, or comment code out, to get under a cap.
- Baseline caps must ratchet to the current code-line count after slimming; do not add percentage headroom or soft buffers.
- A file may exceed the default cap only through an existing baseline entry or a deliberate reviewed baseline edit.
- When a large file shrinks, run `node tools/validate-file-sizes.mjs --update-baseline` so the cap lowers in the same change.
- Frozen entries (user decision, 2026-12-02): `src/AppMain.tsx`, `src/AppMain.ui.test.tsx`, `src/lib/guide/content/selectors.ts` and `src/app/logic/appFlowHandlers.ts` keep their caps until the user discusses them. The checker's `FROZEN_BASELINE_ENTRIES` makes `--update-baseline` skip them; do not lower them by hand either.
- Do not bypass the ratchet by moving active code into generated-looking files or excluded paths unless the milestone explicitly creates generated output.

## Math Editor Placeholder Policy
- MathLive parses a math-field placeholder as LaTeX. Plain words written as LaTeX render as italic math with their spaces removed (for example "Enteranexpression").
- Pass readable words through `placeholder` on `MathEditor` or `NotebookMathField`; the component wraps them in `\text{}`. Pass a math example (such as `x^2`) or words mixed with math (such as `\text{Enter }\frac{d}{dz}f(z)`) through `placeholderLatex`.
- Never put LaTeX in `placeholder`, never put words outside `\text{}` in `placeholderLatex`, and never set a math field's `placeholder` or `data-placeholder` directly outside those two components. Write LaTeX in JSX as ``{String.raw`…`}``, not as a `"\\…"` attribute string, which passes a literal double backslash.
- `npm run test:mathfield-placeholders` enforces this in CI. Check a changed placeholder in Playwright, because the UI-test math-field stub does not render placeholders.

## Architecture Drift Guardrails
- Do not turn cleanup, slimming, deduplication, or glue extraction into a new architecture unless the milestone explicitly asks for it.
- Before implementing or widening a nontrivial algorithm, declare the prerequisite infrastructure and logic it depends on, such as representation, symbolic primitives, facts/assumptions, validation, route evidence, readback/presentation, and tests. Those prerequisites must already exist, be built in a prior milestone, or be built in parallel inside the same approved milestone. If a prerequisite is missing, stop and document the gap instead of embedding route-local mini-infrastructure that later algorithms will duplicate.
- No shared math logic between workspaces (user decision, 2026-10-16). Each workspace (Equation, Integration, Graphing, Notebook, and every workspace rebuilt later) keeps its own private solver and math code, even when another workspace has the same algorithm; the logic is rebuilt natively in that workspace, never copy-pasted from another workspace (user decision, 2026-11-30: the user never meant "copy it rather than import it"). Copying is allowed only where it is needed and only after a discussion with the user and their approval. Sharing that predates this policy is rewritten natively in each workspace (user decision, 2026-11-30): Graphing's imports of `src/lib/symbolic-engine/equation/numeric/complex-sampling/` (complex evaluator, sampling, locus, trace and roots) become Graphing's own code, and Equation replaces that temporary module with its certified complex roots (C5). Equation does not wait for Graphing (user decision, 2026-12-02): the link is dropped when Equation's TypeScript engine is retired, even if Graphing's complex features stop working until Graphing is rebuilt. Parallel agents work one workspace each, and logic shared between workspaces would be changed by several of them at once and drift. Shared code is extracted later only in a deliberate, user-approved rewrite once the private versions are stable. App infrastructure (canonical result contract, display, OOE runtime, app state, input reading) is not workspace logic.
- Locked workspaces stay off the startup path (W0-PREP, user decision, 2026-12-02): `AppMain` runs typed inert stand-ins from `src/app/runtime/dormant/` instead of their runtime hooks, and `npm run test:startup-closure` (a CI gate) fails if a listed dormant module becomes statically reachable from `src/main.tsx`. A rebuilt workspace hooks in its new runtime and removes its entries from `tools/startup-closure-core.mjs` in the same change.
- Never run Integration test files (`src/lib/symbolic-engine/integration/`, `src/lib/calculus/new-integration/`, `src/app/new-integration/` and other Integration suites) unless the change touches or affects them (user decision, 2026-12-02). Verify a change with the tests its edits can reach, not the whole unit suite.
- The Rust core lives in `crates/` (W0A-1 BIGINT1, user decisions 2026-12-02): its own Cargo workspace, separate from `src-tauri`; the toolchain is pinned to one exact version in `crates/rust-toolchain.toml` (raised only in its own pull request); no outside crates, not even in tests (`npm run test:rust-core` checks `Cargo.lock` and the manifests); library crates `#![forbid(unsafe_code)]`, except the boundary crates the policy lists (`rezanova-bigint-check` and `rezanova-spike`, not shipped: raw WebAssembly exports and the spike's counting allocator; `rezanova-input-wasm` and `rezanova-integration-wasm`: the input language's and Integration's raw exports, which the app will load); `rezanova-equation` (seeded by W0A-2 SPIKE1) must keep byte-identical parity with TypeScript on the spike cases (`benchmarks/spike1/`); `rezanova-bigint`'s tier thresholds change only speed and are set from measured sweeps (`tools/bigint-tune.mjs`, evidence in `benchmarks/bigint2/`), never guessed (a tier never ahead in the measured range is `NEVER`, not chosen); timing never runs in CI, and the timing tools refuse any Node but `package.json`'s `engines` version (W0A-3 part 2c); WebAssembly ships as two builds, plain and SIMD (`-C target-feature=+simd128`, built into `crates/target/simd/`; `tools/wasm-builds.mjs`), chosen at load time by `WebAssembly.validate`, with results identical in both, and the SIMD build's crossovers differ from the plain build's only where its own kernels run; `rezanova-input` (W0A-4 INPUT1, `docs/architecture/input/w0a4-input1-spec.md`) reads MathLive LaTeX into a lossless surface tree and back, where unknown input is always a typed error with its byte range (never dropped or guessed), reading the printed LaTeX must give the same tree, nesting is bounded (`MAX_DEPTH`, 32 levels) so no input can overflow the stack, and the parity corpus's error classes are pinned in its `tests/corpus.rs`; the bound rises to 256 levels with an 8 MiB stack for every WebAssembly module at Phase 2's close-out, tested once then (user decision, 2026-12-03), so until then every crate that walks a user's tree (the binder, the solver, the Graphing and Integration kernels) keeps its stack use per level small and writes its depth tests against `MAX_DEPTH`, never a literal; files follow the file-size rule (1,300 code lines, 1,500 for tests). Run its checks with `npm run test:rust-core` (CI job `rust-core`; it builds and checks both WebAssembly builds).
- Approved exception (user decision, 2026-11-17): Equation's ODE solving uses the Integration workspace's indefinite integration instead of rebuilding it. Integration (Codex) stays the only owner: Equation calls its public service as a read-only consumer, never edits `src/lib/calculus/new-integration/` or `src/app/new-integration/`, and never copies or forks its code. A change Equation needs is requested from the Integration owner. No other cross-workspace sharing follows from this exception.
- The showcase website in `website/` is not a workspace and holds no math code. Its examples are generated by running the engines with `tools/website-examples.ts` (by hand, never in CI), and its app screenshots by `website/scripts/capture-app.mjs`; never hand-write an answer on the site. English and Arabic copy are edited together.
- Timing figures in benchmarks, the README or the website (for example "under 0.5 s typical, under 5 s for the heaviest cases") are performance targets for comparing REZANOVA with other systems, never limits (user decision, 2026-11-16). They must never become a time cap, timeout or early stop in code: long runs end only at the typed work, memory or Stop limits, and the 60-second rule applies to development probes only. The same holds for the line that splits Equation's olympiad tests into per-PR and weekly runs (10 s per case on the CI runner, user decision 2026-11-30): it schedules tests and never limits the engine, and no test fails for being slow, only for a wrong answer, a crash, or a step down the benchmark outcome ladder.
- No partial answers, ever (user decision, 2026-11-30). An Equation problem is decided completely or ends with a typed refusal (or a proof that no answer of the requested kind exists). Never add a "found these; completeness not proven" outcome, opt-in or otherwise.
- Math input language (user decision, 2026-12-01; `docs/architecture/input/math-input-language-spec.md`): the declaration grammar, typed symbol table, built-in function registry and name-binding rules are shared language infrastructure and must never evaluate, simplify or solve. Every inferred reading is a visible, switchable default recorded with its origin, never a silent guess. Completion suggestions are prefix lookups in declared names, keywords and the registry, never AI prediction. Equation's input pipeline does not use Compute Engine (it reorders letters); Compute Engine elsewhere is undecided.
- Seam 1 (user decision, 2026-12-03; W0A-4 INPUT1 spec §15): until W0B-1 retires the Compute Engine reading, every pull request that changes `crates/rezanova-input` runs `npm run report:input-seam1`. It fails on any difference between the two readings that no rule explains, or on a change to the pinned report (`docs/architecture/input/seam1-report.md`); a reviewed change is written with `npm run update:input-seam1`. It is not a CI job.
- Symbol meanings and angles (user decision, 2026-12-01; specification §15):
  - **No modes:** there is no subject mode (Mathematics/Physics/Chemistry) and no remembered choice. A letter's meaning belongs to each occurrence, is chosen in the meaning menu, and is stored inside the token's own LaTeX, never as a position.
  - **No limits:** a letter may have several meanings in one problem.
  - **Answers:** never print two different objects that look the same.
  - **Defaults:** a plain log is the natural logarithm. An undeclared single letter (with or without a subscript) before brackets is a product with a switch.
  - **Angles:** ° means multiplication by π/180. The global angle setting never affects Equation.
  - **Constants:** physical constants stay symbols until the units infrastructure exists.
- Units and dimensions (user decision, 2026-12-01; `docs/architecture/input/units-dimensions-spec.md`):
  - **Activation:** units apply only when a problem contains unit tokens; otherwise nothing changes.
  - **Sharing:** the unit registry and the dimension check are shared language infrastructure; each workspace converts values with its own exact arithmetic.
  - **Typing:** units are explicit upright tokens, and italic letters are always names.
  - **Deduction:** dimensions are deduced by exact linear algebra, never guessed. Kinds are only declared. Declaration rows are never written automatically.
  - **Answers:** they keep their units inside the formula. °C/°F are points and Δ°C/Δ°F are differences.
  - **Uncertainty:** it is an explicit token, and a plain ± keeps its maths meaning. Bounds propagate by exact range; standard uncertainties by the GUM first-order law, always labelled as an estimate. Monte Carlo is not used.
- Native core (user decision, 2026-12-01; revises 2026-10-07):
  - **Order and target:** the Rust core comes first, before Phase 2, starting with a measured speed spike; it is compiled to WebAssembly and run in the worker on web and desktop, with native desktop later.
  - **Sharing:** only big integers are shared between workspaces (the replacement for JavaScript's BigInt).
  - **Graphing (user decision, 2026-12-02):** Graphing's private numeric kernel (evaluators, intervals, elementary functions, finders, proofs) moves to Rust as its own crate in `crates/`, depending only on `rezanova-bigint`, `rezanova-input` when it exists, and pure-data contracts; it never imports another workspace's math. Nothing new is built for that kernel in TypeScript: the TypeScript engine stays as the parity referee until the Rust kernel replaces it. The scene, renderers, GPU path and UI stay in TypeScript. WebAssembly has no directed rounding, so outward rounding is done in software there.
  - **Integration (user decision, 2026-12-03; revises 2026-10-15):** Integration's reconstruction kernel (`src/lib/symbolic-engine/integration/core/`) moves to Rust as its own crate in `crates/`, because every TypeScript line written now must be rewritten in Rust later. Nothing new is built for that kernel in TypeScript: the TypeScript engine stays as the parity referee and keeps serving the app until the Rust kernel replaces it. Exceptions: fixes to wrong answers users can see; `ci-linux` repairs change test lanes, not kernel code. The existing kernel is ported bottom-up to parity first; stage 9 (9A–9D) is then built in Rust. Adapters, presentation, UI and the result contract stay in TypeScript.
  - **No outside libraries:** big integers are our own, with no outside math library at runtime or in tests; they are checked against JavaScript's BigInt.
  - **Parity:** the port must reach it on the 3,080 corpus runs: the same mathematics, never worse on the outcome ladder, with the TypeScript engine as referee until done.
  - Rust files follow the file-size rule like all others: 1,300 code lines, 1,500 for tests.
  - Determinism: work ticks count size-normalized work, so WebAssembly and native stop at the same point. Never use randomly seeded hash maps where order can affect an answer.
- MathLive is extended through our own package, never by editing its source. Use its public API first. Any access to its internals sits in one adapter file, with the MathLive version pinned and upgrade tests covering every internal touched. The package is `src/lib/mathlive-ext/` (W0A-5 MATHLIVE1), and its one adapter is `src/lib/mathlive-ext/adapter.ts` (W0A-8: MathLive's cached element boxes); `npm run test:mathlive-ext` checks it on real MathLive and runs on every change to it and on every MathLive upgrade (MathLive is pinned exactly, 0.111.4 since 2026-12-03).
- No heuristic methods without the user's approval (user decision, 2026-11-16). Where only heuristics seem available (methods that may find answers but cannot prove they found all of them, as for most nonlinear ODEs and PDEs), do not implement them: first search the recent literature (arXiv, ISSAC and journal proceedings) for a decision procedure or a newer complete method, then bring the findings to the user and wait for their decision. A newly published paper can remove a limit that looked permanent.
- Shared helpers may remove duplicated wiring, but they must not merge independently owned workers, hosts, capabilities, solvers, seeds, replay contracts, or user-facing workspace responsibilities.
- The locked runtime-shell model is: one shared OOE contract, multiple per-workspace shells. A generic helper may file the shared paperwork, but each workspace keeps its own host descriptor, capability IDs, request shape, result handler, fallback host, diagnostics evidence, and replay seed.
- Do not collapse runtime hosts such as `equation-worker-runtime`, `calculate-worker-runtime`, `geometry-worker-runtime`, `trigonometry-worker-runtime`, `statistics-worker-runtime`, `calculus-worker-runtime`, `table-worker-runtime`, or `linear-algebra-worker-runtime` into one generic worker unless a dedicated architecture milestone explicitly reverses the model.
- Do not rename, merge, or broaden capability IDs while refactoring glue. Capability identity is product/runtime contract, not boilerplate.
- OOE remains the compute traffic controller: launch, host selection, cancellation, stale gates, commit/drop legality, diagnostics, and history tickets. Display render policy, workspace taxonomy, solver math, and future external protocols must not be smuggled into OOE refactors.
- Do not implement future roadmap concepts unless explicitly in scope and already grounded in repo code. This includes Surface Protocol, Supercarrier compartments, public SDKs, plugin systems, remote compute protocols, broad event buses, and Progressive Solver.
- Before extracting a shared helper, verify the duplicated code is truly the same ritual with different configuration. If any lane has different stale semantics, cancellation behavior, history finalization, replay payload, worker lifecycle, or visible commit rule, preserve that difference explicitly.
- Behavior-invisible refactors must prove invisibility with tests or focused evidence: same worker host, same capability id, same request snapshot, same stale/cancel semantics, same history finalization, same diagnostics meaning, and same visible result behavior.
- If a cleanup exposes a design gap, document the gap and stop at the agreed boundary rather than inventing an adjacent subsystem.

## Canonical Result And MathJSON Authority Policy
- The reviewed exponential adoption uses existing schema-7 kinds and the Integration-owned adapters in `src/lib/calculus/new-integration/`; only the exact files enumerated by `integration/core/isolation.test.ts` may cross that private kernel boundary. Lowering, source/target correspondence, projection and current-artifact replay preserve native ownership and verification. The kernel must not import result-contract or UI code.
- The user's 2026-10-06 scope revision defers unfinished migrations of old Equation, Calculus, Geometry, Trigonometry and Table, and defers full historical-contract retirement. Finish current authority for New Equation, New Integration and Graphing analysis; Notebook changes apply only at a real shared dependency. Already verified modern migrations remain. Deferred routes retain their bounded existing result paths and enforcement; they are not a reason to postpone exponential adoption after the focused authority, consumer and persistence checks pass. Do not add new historical producers or historical conversion/recomputation migrations.
- The user-approved 2026-10-06 consolidation program replaces historical V1–V6 production with one `CanonicalResultDocument` API, wire schema 7, using typed answer kinds. Its current implementation is `src/lib/result-contract/current/`; it validates directly, without converting through a historical format. Ordinary math requires producer-owned standard MathJSON; Equation sets, units, named functions, formal rational/exponential antiderivatives and verified non-elementarity retain dedicated typed semantics. Native mathematical verification remains mandatory. Exponential adapters/UI activate only after the user-revised focused authority, consumer and persistence gates pass.
- During the ordered migration only, existing unmigrated routes retain the historical rules below. Migrated routes use current authority and explicit kind-based consumers; they may not add V1 fallbacks or new historical producers. Remove obsolete APIs, version selectors and temporary coexistence at `CANONICAL-RESULT-RETIREMENT1`. Before v0.5.0, historical result/artifact compatibility is not required: reject superseded imports explicitly and remove only incompatible persisted results with notice and dependent answer invalidation. Preserve unrelated settings, drafts and documents. Do not create historical conversion/recomputation migrations. Mathematical coverage exemptions remain empty.
- Every new successful result producer, new math-bearing controlled-error producer, and materially changed result producer must build a validated `CanonicalResultDocumentV2` through its workspace-owned adapter before the final runtime boundary. The approved V3 widening is the typed angle-quantity primary for an angle magnitude plus `deg`, `rad`, or `grad`; V2 remains the default for every route, and only a reviewed selector that genuinely needs that unit semantic may emit `CanonicalResultDocumentV3`. The bounded V4 extension represents the approved named special functions; V5 represents only formal local-complex rational antiderivatives with all-roots logarithmic binding and retained conditions; V6 represents only typed Equation outcomes and solution sets (the six outcomes, the thirteen solution-set kinds (including Reduce-style regions of several variables, `cylindrical`), root binders with isolation data (including certified isolated real zeros of non-polynomial expressions, `isolated-real-root`, and certified solutions of square systems, `isolated-real-point`), integer and free parameters with constraints, and optional assumptions on the parameters) from the Equation adapter. V2 remains the ordinary-result default. Every genuine V2, V3, V4, V5 or V6 math leaf requires producer-proven standard MathJSON. It must pass `requireCanonicalResultAuthority`, `npm run test:canonical-result-v2-enforcement`, `npm run test:display-contract-inversion`, and `npm run test:result-contract`. Do not add a compatibility registration, broad forwarding exemption, or string-only result path to make a producer pass.
- V1 is permitted only inside the exact files recorded by `tools/canonical-result-v2-enforcement-baseline.json` while those files remain byte-identical to their accepted SHA-256 fingerprints. Any edit to a frozen file, including formatting or imports, requires every V1 route owned by that file to default to V2 and the obsolete baseline entry to be removed. Frozen-file additions, digest rewrites, route-ownership rewrites, and growth of the 57-route V1 inventory are forbidden.
- MathJSON coverage exemptions remain permanently empty. If producer-owned proof is unavailable or none of V2 or the approved V3 angle, V4 named-function, V5 rational-antiderivative and V6 Equation-outcome structures can express the required semantics, stop and obtain approval for a new canonical-result contract version; never encode the missing semantics in titles, prose, labels, metadata, detail strings, or canonical LaTeX.
- Every new semantic result consumer must read through `resolveCanonicalResultForConsumer` or an established canonical-derived read model. Never reparse rendered Display LaTeX, compatibility `exactLatex`, detail strings, clipboard text, or legacy History `resultLatex` as mathematical truth. Existing legacy readers may remain only in their registered compatibility boundaries, and their per-lane floor may not grow.
- Attach MathJSON only when the producer owns the proven answer tree. Route-specific tests must prove that the payload is the answer rather than normalized input, is structured-clone-safe and within the committed bounds, and serializes to the same canonical mathematical value. Never promote `normalizedMathJson` by name or proximity, reuse an input equation tree as an answer, or manufacture answer MathJSON by reparsing formatted output.
- Untouched frozen V1 producers may retain canonical LaTeX without inventing a tree only within their byte-identical accepted boundary. V2 and V3 producers fail closed when required producer proof is missing; they never fall back to V1.
- A capability milestone may use the solver's established native representation, but it must declare that representation and its conversion boundary. Do not force Equation, Calculus, Symbolic Integration, Linear Algebra, Statistics, or other independent solvers into one universal AST during ordinary capability work.
- A universal solver AST or shared mathematical interchange IR requires a dedicated approved architecture milestone with inventories, semantic-loss analysis, branch/assumption/proof requirements, conversion laws, performance evidence, and per-domain migration gates. It must not merge worker, host, capability, OOE, or replay ownership.
- If a new capability needs result structure not representable by `CanonicalResultDocumentV2` or the approved V3 angle, V4 named-function, V5 rational-antiderivative and V6 Equation-outcome structures, extend and version the canonical result contract first. Do not smuggle new semantics through titles, prose, detail strings, metadata labels, or canonical LaTeX alone.

## Agent Attention Signals
- The user does not watch agents while they work. `tools/agent-attention/` reads the end of each agent turn and alerts the user only when their attention is needed. See `docs/workflow/agent-attention-brief.md`.
- When a decision must not be made by the agent alone, end the turn with a final line `ATTENTION: critical — <one-sentence question>` and stop. Critical means irreversible or destructive actions, data loss, security, credentials, history rewrites, or approval to start a controlled or critical task route.
- For an ordinary blocking question, such as commit or push approval or a choice between reasonable options, end the turn with `ATTENTION: question — <one-sentence question>` and stop.
- Decide minor, reversible choices yourself, note them in the handoff, and continue without a marker.
- Silence is never approval. An unanswered critical question is never treated as consent. Do not continue past it; after expiry the user resumes the agent.
- A turn without a marker is reported as finished, so put the marker only on turns that truly block.

## Scope
- This policy is project-local and should be followed automatically in future sessions for this repository.
