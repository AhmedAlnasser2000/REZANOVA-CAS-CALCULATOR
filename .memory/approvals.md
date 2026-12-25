# Approvals

## Scope
- This ledger is for governance-level approvals, workflow-policy approvals, and major roadmap-sequencing approvals.
- Do not use it for routine feature tasks or ordinary commit approvals.

## Required Fields
- approved_at_local
- approver
- decision
- recorded_by_agent
- recorded_by_agent_model
- recorded_by_agent_family (required for entries dated `2026-07-09` or later)
- source
- canonical_targets
- notes

## Entries
- approved_at_local: 2026-04-09 22:18:00 +03:00
  approver: user
  decision: Adopt the Calcwiz agent-governance and memory-attribution protocol, including full historical backfill and validator enforcement.
  recorded_by_agent: codex
  recorded_by_agent_model: gpt-5.4
  source: chat-2026-04-09-agent-governance-plan
  canonical_targets: AGENTS.md; docs/workflow/commit-first-gates.md; .memory/PROTOCOL.md; .memory/current-state.md; .memory/decisions.md
  notes: Historical ownership is user-confirmed as Codex-only, with the primary-agent model split at 2026-03-12.
- approved_at_local: 2026-07-09 +03:00
  approver: user
  decision: Execute the Calcwiz anti-regression program as one attribution-governance prerequisite, four Incident Closure milestones, a mandatory review checkpoint, and five Behavioral Ratchets, with one verified commit per named milestone.
  recorded_by_agent: codex
  recorded_by_agent_model: gpt-5.6
  recorded_by_agent_family: sol
  source: chat-2026-07-09-anti-regression-program-approval
  canonical_targets: .memory/research/roadmaps/anti-regression-nine-move-roadmap.md; .memory/sessions/2026-07/2026-07-09/2026-07-09__anti-regression-nine-move-program/
  notes: Explicit user approval remains required before every commit and push; Behavioral Ratchets cannot start before the Incident Closure review is accepted.
- approved_at_local: 2026-07-10 +03:00
  approver: user
  decision: Lock independent Matrix and Vector runtime topology prospectively before remaining Linear Algebra capability work, while preserving the truthful failed current-risk audit and completing Anti-Regression Moves 5-9 first.
  recorded_by_agent: codex
  recorded_by_agent_model: gpt-5.6
  recorded_by_agent_family: sol
  source: chat-2026-07-10-linear-algebra-topology-lock
  canonical_targets: .memory/research/readiness/linear-algebra-topology-lock-recap.md; .memory/research/audits/linear-algebra-shell-split0.md; .memory/research/roadmaps/anti-regression-nine-move-roadmap.md; .memory/research/roadmaps/linear-algebra-vector-matrix-roadmap.md
  notes: Anti-Regression Moves 5-9 remain unimplemented repository work, not completed Git history. Explicit approval is still required before each commit or push.
- approved_at_local: 2026-07-11 +03:00
  approver: user
  decision: Grant standing commit approval for all remaining anti-regression milestones, Behavioral Ratchets 6-9, while preserving one separately verified commit per named move.
  recorded_by_agent: codex
  recorded_by_agent_model: gpt-5.6
  recorded_by_agent_family: sol
  source: chat-2026-07-11-anti-regression-remaining-commit-approval
  canonical_targets: .memory/research/roadmaps/anti-regression-nine-move-roadmap.md; .memory/sessions/2026-07/2026-07-09/2026-07-09__anti-regression-nine-move-program/
  notes: This approval covers commits only. No push is authorized; `test-results/` remains excluded from staging.
- approved_at_local: 2026-07-11 03:22:39 +03:00
  approver: user
  decision: Approve the Calcwiz Printer, canonical Clipboard, and typed detail-segment program, including its risk-sliced migrations and all named commits in this session.
  recorded_by_agent: codex
  recorded_by_agent_model: gpt-5.6
  recorded_by_agent_family: sol
  source: chat-2026-07-11-printer-clipboard-detail-program-approval
  canonical_targets: .memory/research/roadmaps/printer-detail-clipboard-roadmap.md; .memory/sessions/2026-07/2026-07-11/2026-07-11__printer-detail-clipboard-roadmap0/
  notes: Standing approval covers the named commits only. The mandatory contract review still blocks pedagogical profile migration, scope-changing commits require renewed approval, no push is authorized, and `test-results/` remains excluded.
- approved_at_local: 2026-07-11 +03:00
  approver: user
  decision: Approve the structured-History and Display-contract-inversion program and grant standing commit approval for its named roadmap milestones.
  recorded_by_agent: codex
  recorded_by_agent_model: gpt-5.6
  recorded_by_agent_family: sol
  source: chat-2026-07-11-history-display-contract-program-approval
  canonical_targets: .memory/research/roadmaps/history-display-contract-roadmap.md; .memory/sessions/2026-07/2026-07-11/2026-07-11__history-display-contract-program/
  notes: Newly inserted prerequisites, combined milestones, scope changes, or intentional output changes require fresh approval. No push is authorized; `test-results/` and the parallel Notebook lane remain excluded.
- approved_at_local: 2026-07-12 +03:00
  approver: user
  decision: Insert and implement `RESULT-INTENT-DECLARATION-CLOSURE1` before the canonical-result document, including correction of the malformed numeric Equation replay fixture.
  recorded_by_agent: codex
  recorded_by_agent_model: gpt-5.6
  recorded_by_agent_family: sol
  source: chat-2026-07-12-result-intent-prerequisite-approval
  canonical_targets: .memory/research/roadmaps/history-display-contract-roadmap.md; .memory/sessions/2026-07/2026-07-12/2026-07-12__history-display-contract-program/
  notes: Approval covers the inserted prerequisite commit only; it preserves visible wording and mathematics, excludes Notebook and test-results, and authorizes no push.
- approved_at_local: 2026-07-12 +03:00
  approver: user
  decision: Execute the proven-MathJSON and physical legacy-result-removal program as an expandable sequence of named gates while preserving native solver representations and rejecting a universal solver AST.
  recorded_by_agent: codex
  recorded_by_agent_model: gpt-5.6
  recorded_by_agent_family: sol
  source: chat-2026-07-12-canonical-mathjson-legacy-program-approval
  canonical_targets: .memory/research/roadmaps/canonical-mathjson-legacy-removal-roadmap.md; .memory/sessions/2026-07/2026-07-12/2026-07-12__canonical-mathjson-legacy-program/
  notes: The user subsequently granted standing commit approval for all 19 numbered program moves, including paired named subgates inside the producer-lane moves. No push is authorized; concurrent Notebook files and test-results remain excluded.
- approved_at_local: 2026-07-14 +03:00
  approver: user
  decision: Approve the clean Canonical Result V2 program and grant standing commit approval for all eight named gates.
  recorded_by_agent: codex
  recorded_by_agent_model: gpt-5.6
  recorded_by_agent_family: sol
  source: chat-2026-07-14-canonical-result-v2-program-approval
  canonical_targets: .memory/research/audits/canonical-result-v2-audit0.md; .memory/research/roadmaps/canonical-result-v2-roadmap.md; .memory/sessions/2026-07/2026-07-14/2026-07-14__canonical-result-v2-program/
  notes: Standing approval covers only the eight named commits and the single approved derivative-at-point output correction. Scope changes or other visible output changes require renewed approval. No push is authorized; test-results remains excluded.
- approved_at_local: 2026-07-14 +03:00
  approver: user
  decision: Approve the Canonical Result V2 enforcement ratchet and its single named local commit.
  recorded_by_agent: codex
  recorded_by_agent_model: gpt-5.6
  recorded_by_agent_family: sol
  source: chat-2026-07-14-canonical-result-v2-enforcement-approval
  canonical_targets: AGENTS.md; tools/canonical-result-v2-enforcement-baseline.json; tools/canonical-result-v2-enforcement-core.mjs; .github/workflows/ci.yml; .memory/sessions/2026-07/2026-07-14/2026-07-14__canonical-result-v2-enforcement/
  notes: Approval covers the named local commit only. No push or GitHub branch-protection mutation is authorized; concurrent Rust OOE files and test-results remain excluded.
- approved_at_local: 2026-08-13 +03:00
  approver: user
  decision: Implement `CODEX-TASK-MODE-RECOMMENDATION1` and use the already-selected `CONTROLLED` route for the current CI Linear Algebra repair.
  recorded_by_agent: codex
  recorded_by_agent_model: gpt-5.6
  recorded_by_agent_family: sol
  source: chat-2026-08-13-ci-linear-algebra-task-mode-plan
  canonical_targets: AGENTS.md; .codex/README.md; tools/codex-agent-workflow-core.mjs; tools/validate-codex-agent-workflow.test.mjs; .memory/sessions/2026-08/2026-08-13/2026-08-13__codex-task-mode-recommendation1/
  notes: The user authorized CONTROLLED execution for this task and two selective commits remain separately approval-gated. No push is authorized; role models, permissions, concurrency, runtime code, and test-results remain unchanged.
- approved_at_local: 2026-08-14 +03:00
  approver: user
  decision: Commit both `CODEX-TASK-MODE-RECOMMENDATION1` and `CI-LINEAR-ALGEBRA-PLAYWRIGHT-DRIVER-REPAIR1`, then begin Gate 2.
  recorded_by_agent: codex
  recorded_by_agent_model: gpt-5.6
  recorded_by_agent_family: sol
  source: chat-2026-08-14-two-gate-commit-approval
  canonical_targets: .memory/sessions/2026-08/2026-08-13/2026-08-13__codex-task-mode-recommendation1/; .memory/sessions/2026-08/2026-08-11/2026-08-11__ci-ui-readiness-proof-watchdog-closeout/
  notes: Approval covers the two named local commits only. No push is authorized; protected test-results remain excluded.

- approved_at_local: 2026-09-08 +03:00
  approver: user
  decision: Officially allow astra in attribution metadata and its validator; retain actual model identifiers and all delegated role assignments and permissions.
  recorded_by_agent: codex
  recorded_by_agent_model: gpt-6-astra
  recorded_by_agent_family: astra
  source: chat-2026-09-08-symbolica-recon-astra-attribution-approval
  canonical_targets: AGENTS.md; .memory/PROTOCOL.md; tools/validate-memory-protocol.mjs; tools/validate-memory-protocol.test.mjs
  notes: User answered yes, reserve your seat officially from now on to the attribution-only proposal. No model-assignment migration, spawning authority, commit, or push is approved. Later user explicitly said not to commit.
- approved_at_local: 2026-09-27 +03:00
  approver: user
  decision: Approve the CRITICAL Graph GPU visual-evaluation program as inserted Moves 27-33 with renumbered Moves 34-37, root-only execution directly on main, and one commit per verified move without stopping between gates; register attribution family opus-5.5 for claude / claude-opus-5-5.
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-5
  recorded_by_agent_family: opus-5.5
  source: chat-2026-09-27-graphing-gpu-program-plan-approval
  canonical_targets: docs/architecture/graphing/graph-arc-terra-program.md; .memory/sessions/2026-09/2026-09-27/2026-09-27__graphing-gpu-feasibility1/program-plan.md; AGENTS.md; .memory/PROTOCOL.md; tools/validate-memory-protocol.mjs
  notes: The user approved the plan in plan mode, then said "i allow commiting, so dont stop at each gate". Push remains unapproved. The Move 27 stop condition (no hardware WebGL2 in the packaged app) did not trigger.
- approved_at_local: 2026-09-28
  approver: user
  decision: Approve the REZANOVA Agent Attention v1 plan, including the new AGENTS.md "Agent Attention Signals" workflow section, developed on branch rezanova-agent-attention rather than main.
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-5
  recorded_by_agent_family: opus-5.5
  source: chat-2026-09-28-agent-attention-plan-approval
  canonical_targets: AGENTS.md; tools/agent-attention/; docs/workflow/agent-attention-brief.md
  notes: Decided by questionnaire: notify-only, Claude Code plus Codex CLI, Pushover on the iPhone, re-alert 30 min / stop 2 h, the marker plus AGENTS.md rule, a tmux launcher, user-level hook install. Sound design is deferred at the user's request.
- approved_at_local: 2026-12-15 +03:00
  approver: user
  decision: Approve JOURNAL-COVERAGE1: the memory check fails when a day with a commit on a branch has no journal entry added by that branch, and missing journal entries are filled only after the owner reviews and approves them (historical-user-confirmed).
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-5
  recorded_by_agent_family: opus-5.5
  source: chat-2026-12-15-journal-coverage-approval
  canonical_targets: AGENTS.md; .memory/PROTOCOL.md; tools/validate-journal-coverage.mjs; package.json
  notes: Decided by questionnaire after Integration PORT4's journal gap (G2a to G15e) was found: its own pull request; the check by commit day rather than by dossier entry; the PORT4 entries drafted in #116 reviewed by him first.
- approved_at_local: 2026-12-15 +03:00
  approver: user
  decision: Approve the policy that the memory-protocol check stays green: no agent commits, pushes or leaves its branch with it red without the owner's explicit approval for that case, enforced by repository git hooks before every commit and push.
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-5
  recorded_by_agent_family: opus-5.5
  source: chat-2026-12-15-memory-check-green-policy
  canonical_targets: AGENTS.md; .memory/PROTOCOL.md; .githooks/; tools/install-git-hooks.mjs; tools/validate-journal-coverage.mjs; package.json
  notes: "No agent shall let this validator be red without my approval, so it should be a policy"; then "Policy + commit hook" by questionnaire. Exceptions are approved case by case and recorded here.

- approved_at_local: 2026-12-14
  approver: user
  decision: Require corresponding Guide documentation before any user-facing mathematical capability is considered complete.
  recorded_by_agent: codex
  recorded_by_agent_model: gpt-6-astra
  recorded_by_agent_family: astra
  source: chat-2026-12-14-guide-policy1
  canonical_targets: AGENTS.md; .memory/decisions.md
  notes: The user endorsed the full coverage rule and chose direction C for Guide. Notebook work is out of scope.

- approved_at_local: 2026-12-23 +03:00
  approver: user
  decision: Approve the attribution family `opus-5.6` for agent `claude` with model `claude-opus-5-6`, from 2026-12-23.
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-6
  recorded_by_agent_family: opus-5.6
  source: chat-2026-12-23-equation-check1
  canonical_targets: AGENTS.md; .memory/PROTOCOL.md; tools/validate-memory-protocol.mjs; tools/validate-memory-protocol.test.mjs
  notes: "Reserve your seat as opus 5.6 in agents". Records of earlier agents keep their own attribution.
- approved_at_local: 2026-12-23 +03:00
  approver: user
  decision: Two Equation gates and one Guide change come before W3, in this order: EQUATION-CHECK1, EQUATION-TIDY2, GUIDE-LINKS1.
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-6
  recorded_by_agent_family: opus-5.6
  source: chat-2026-12-23-equation-check1
  canonical_targets: docs/architecture/equation/equation-phase2-roadmap.md; .memory/decisions.md
  notes: "if needed will do early whatever is required" for the simplifier's first tier; "After this gates before W3" for the Guide links.
- approved_at_local: 2026-12-23 +03:00
  approver: user
  decision: Approve the design of EQUATION-CHECK1, with its six parts; the proofs for regions and for degree 3 and above with several letters are in this gate.
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-6
  recorded_by_agent_family: opus-5.6
  source: chat-2026-12-23-equation-check1
  canonical_targets: docs/architecture/equation/check1-spec.md
  notes: "Approve the design". The recorded outputs that change from "Verified" to "Tested" are shown to the owner before they are re-recorded.

- approved_at_local: 2026-12-24
  approver: user
  decision: Approve the bigint session's plans CORE-BENCH1 and BIGINT5, with BIGINT6 folded into BIGINT5 and its number not reused.
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-6
  recorded_by_agent_family: opus-5.6
  source: chat-2026-12-24-bigint-session
  canonical_targets: docs/architecture/bigint/bigint-roadmap.md; .memory/decisions.md; .memory/sessions/2026-12/2026-12-24/2026-12-24__core-bench1/; .memory/sessions/2026-12/2026-12-24/2026-12-24__bigint5/
  notes: "Approve both, fold BIGINT6 into BIGINT5"; critical route, one agent, two pull requests, the owner asked before each commit.

- approved_at_local: 2026-12-24
  approver: user
  decision: The bigint session commits and pushes to its own branch freely. It asks before every pull request, and wherever a decision is the owner's.
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-6
  recorded_by_agent_family: opus-5.6
  source: chat-2026-12-24-bigint-session
  canonical_targets: .memory/decisions.md; .memory/sessions/2026-12/2026-12-24/2026-12-24__core-bench1/
  notes: "commit and push to your branch freely, ask before pull requests. ask me also where needed". It covers this session's own branch (`claude/zen-keller-ydb5is` and its later gate branches), not `main`, and replaces "asked before each commit" in the plans' approval above.

- approved_at_local: 2026-12-24
  approver: user
  decision: CORE-ALLOC1 (a small-block allocator) comes before BIGINT5, in one small shared crate owned by the bigint session. The crate may use `unsafe`. The design itself is not approved yet.
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-6
  recorded_by_agent_family: opus-5.6
  source: chat-2026-12-24-bigint-session
  canonical_targets: .memory/decisions.md; docs/architecture/bigint/bigint-roadmap.md; .memory/sessions/2026-12/2026-12-24/2026-12-24__core-alloc1/
  notes: Two dialog answers, "Allocator first" and "One small shared crate". The second question said that an allocator cannot be written without `unsafe`.

- approved_at_local: 2026-12-24
  approver: user
  decision: The CORE-ALLOC1 plan is approved and building starts - the shared crate `rezanova-alloc` (simple free lists with the review's sizes) and the engines' warm-up solve, in one pull request.
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-6
  recorded_by_agent_family: opus-5.6
  source: chat-2026-12-24-bigint-session
  canonical_targets: .memory/sessions/2026-12/2026-12-24/2026-12-24__core-alloc1/core-alloc1-plan.md; docs/architecture/bigint/bigint-roadmap.md
  notes: "Yes approved and start building"; earlier the same day "Option 1 and in the same pr not a separate one" for the warm-up.

- approved_at_local: 2026-12-24
  approver: user
  decision: Close BIGINT5 without building it and start BIGINT8. The bigint session makes the fraction fix in rezanova-integration (rational.rs) itself, in the same pull request as its next work.
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-6
  recorded_by_agent_family: opus-5.6
  source: chat-2026-12-24-bigint-session
  canonical_targets: docs/architecture/bigint/bigint-roadmap.md; .memory/decisions.md; .memory/sessions/2026-12/2026-12-24/2026-12-24__bigint5/
  notes: Dialog answers, then "I meant not on a new pr because it is small". BIGINT8's plan still needs its own approval.

- approved_at_local: 2026-12-24
  approver: user
  decision: The BIGINT8 plan is approved and building starts. Part B takes BIGINT5's add and subtract loops back in, only if no problem of the core benchmark gets more than 2% slower.
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-6
  recorded_by_agent_family: opus-5.6
  source: chat-2026-12-24-bigint-session
  canonical_targets: .memory/sessions/2026-12/2026-12-24/2026-12-24__bigint8/bigint8-plan.md; docs/architecture/bigint/bigint-roadmap.md
  notes: Two dialog answers. Integration's fraction fix is in the same pull request.

- approved_at_local: 2026-12-24
  approver: user
  decision: BIGINT8 keeps part B although the core benchmark's condition was not met by the letter, fixes the shift defect in WebAssembly, and takes in the numerics session's rewording.
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-6
  recorded_by_agent_family: opus-5.6
  source: chat-2026-12-24-bigint-session
  canonical_targets: .memory/sessions/2026-12/2026-12-24/2026-12-24__bigint8/verification-summary.md; .memory/decisions.md
  notes: Three dialog answers, each with the measured numbers in the question.

- approved_at_local: 2026-12-24
  approver: user
  decision: BIGINT9 is planned next. Its part A is the short cuts for trivial numbers; it adds every function on its list but faster decimal reading. The inside of `rezanova-bigint`'s public functions may change when every result stays identical.
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-6
  recorded_by_agent_family: opus-5.6
  source: chat-2026-12-24-bigint-session
  canonical_targets: .memory/sessions/2026-12/2026-12-24/2026-12-24__bigint9/bigint9-plan.md; AGENTS.md
  notes: Three dialog answers. The plan itself is a draft and not approved; an outside review comes first.

- approved_at_local: 2026-12-24
  approver: user
  decision: The BIGINT9 plan is approved. Part A, speed, comes first in a pull request of its own and includes the fractions of Integration and Equation; part B, the functions, follows in a second one.
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-6
  recorded_by_agent_family: opus-5.6
  source: chat-2026-12-24-bigint-session
  canonical_targets: .memory/sessions/2026-12/2026-12-24/2026-12-24__bigint9/bigint9-plan.md
  notes: Given on the condition that the plan had gone to Gemini, which it had. The fractions are Gemini's suggestion; the final plan with them was not sent to him again.

- approved_at_local: 2026-12-25
  approver: user
  decision: The BIGINT11 plan is approved. Part A, modular products that stay in Montgomery form, is built first; part B, division, follows. Each part is a pull request of its own, opened only on the owner's word.
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-6
  recorded_by_agent_family: opus-5.6
  source: chat-2026-12-25-bigint-session
  canonical_targets: .memory/sessions/2026-12/2026-12-25/2026-12-25__bigint11/bigint11-plan.md
  notes: Given after the reviews by Fable 5.2 and Gemini and the answers of all five other sessions. Earlier the same day the owner chose the simple version (today's product code) and that a mix-up of two moduli is always refused.

- approved_at_local: 2026-12-25
  approver: user
  decision: Open the bigint pull request with BIGINT11 part A and watch it until all checks are green (it became #180).
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-5
  recorded_by_agent_family: opus-5.5
  source: chat-2026-12-25-bigint-session
  canonical_targets: .memory/sessions/2026-12/2026-12-25/2026-12-25__bigint11/verification-summary-part-a.md
  notes: Asked twice: the owner first asked whether the question meant this pull request or the primes session's; it meant this one.

- approved_at_local: 2026-12-25
  approver: user
  decision: Open the bigint pull request with BIGINT11 part B (division in a form the numerics session proves, and checked_div_trunc_cmp).
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-5
  recorded_by_agent_family: opus-5.5
  source: chat-2026-12-25-bigint-session
  canonical_targets: .memory/sessions/2026-12/2026-12-25/2026-12-25__bigint11/measurements-part-b.md
  notes: Given after all four interface reviews (numerics, Integration, Graphing, Equation) said fine, while the independent review and the core benchmark were still running. Earlier the owner merged part A (#180) before its checks ran and asked to be told of any error from that.

- approved_at_local: 2026-12-25
  approver: user
  decision: The native transform with 62-bit primes (native multiplication of large numbers) will be built later in the bigint roadmap. It is no longer conditional on a planned desktop build; the Newton division rework still is.
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-5
  recorded_by_agent_family: opus-5.5
  source: chat-2026-12-25-bigint-session
  canonical_targets: docs/architecture/bigint/bigint-roadmap.md
  notes: Given while the session is paused after BIGINT11; recorded on the branch without a pull request, by the owner's word.

- approved_at_local: 2026-12-25
  approver: user
  decision: The bigint roadmap is weighed for a workstation. Large numbers (up to about 100,000 digits) are worth good speed; BIGINT10, BIGINT12, the native 62-bit transform and the comparison with GMP weigh more. Gigantic numbers are not tuned for.
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-6
  recorded_by_agent_family: opus-5.6
  source: chat-2026-12-25-bigint-session
  canonical_targets: docs/architecture/bigint/bigint-roadmap.md
  notes: A weighting, not an order; the owner chooses the next gate when the session resumes. Recorded on the branch without a pull request.

- approved_at_local: 2026-12-25
  approver: user
  decision: Processor-tuned code for rezanova-bigint, for later. Intel and AMD (x86-64) only, ARM when the owner sees ARM devices, in a separate small crate that may use `unsafe`; rezanova-bigint itself stays free of it.
  recorded_by_agent: claude
  recorded_by_agent_model: claude-opus-5-6
  recorded_by_agent_family: opus-5.6
  source: chat-2026-12-25-bigint-session
  canonical_targets: .memory/decisions.md; docs/architecture/bigint/bigint-roadmap.md
  notes: Only recorded; nothing is to be built now. It replaces the ban of 2026-12-24 for bigint.
