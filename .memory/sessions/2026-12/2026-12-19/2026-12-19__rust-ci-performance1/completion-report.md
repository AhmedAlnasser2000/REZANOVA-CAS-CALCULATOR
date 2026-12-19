# RUST-CI-PERFORMANCE1 — handoff to the next agent

## Attribution
- primary_agent: codex
- primary_agent_model: gpt-6
- primary_agent_family: sol
- recorded_by_agent: codex
- recorded_by_agent_model: gpt-6
- recorded_by_agent_family: sol
- verified_by_agent: codex
- verified_by_agent_model: gpt-6
- verified_by_agent_family: sol
- attribution_basis: live

## Start here

2026-12-19 · backend · Planning and historical CI diagnosis complete. Implementation has not started. The owner requested this handoff to continue with another agent. No suite was launched, no CI or Rust files changed, and no commit, push, PR or merge was authorized for this milestone.

**Goal** — shorten the full Rust check without losing verification. Under 30 minutes is an experimental target. Never make elapsed time a test failure, solver budget or cutoff.

**First action once asked to start** — read AGENTS.md, .memory/PROTOCOL.md, .memory/current-state.md and this dossier. Verify the latest main and the active checkout. The planning checkout at /home/ahmed/Documents/Calculator was on codex/guide-reference1 at a92d7218e with local origin/main at d37967248. GitHub main was already at c77c4b2e0 when inspected. Use an up-to-date base for CI work, preserve local handoff notes and unrelated edits including tsconfig.tsbuildinfo, and keep the old Guide branch separate. The previous Guide push permission was specific to Guide.

## Owner choices — A / A / A

1. **Integration** — benchmark optimized native test compilation with debug assertions and overflow checks enabled. Adopt only if coverage and results match and measured time improves. Keep Integration test sources, fixtures, proof checks, record grouping and mathematical code untouched. The Integration agent owns slow-case fixes. Report any issue to that agent.
2. **Coverage** — keep full Rust checks on every PR and every push to main. Preserve local affected-crate selection and the full local command. No PR path filters, post-merge deduplication or moving slow tests to weekly runs.
3. **Parallelism** — start with at most four concurrent Rust workers and one final status named `rust-core`. Measure elapsed time and total runner minutes. The main ruleset required this exact check name when inspected. Do not edit branch protection.

## Evidence from GitHub Actions

| Successful Rust job | Job elapsed | Check the Rust core |
| --- | ---: | ---: |
| [#136 main, 18f07d78c](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/actions/runs/50505711455/job/155838660236) | 2h 51m 27s | 2h 50m 26s |
| [#136 PR, 316592211](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/actions/runs/50498510305/job/155816376944) | 4h 18m 40s | 4h 17m 22s |
| [#133 main, fac665d47](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/actions/runs/50489215673/job/155787934069) | 2h 50m 18s | 2h 49m 15s |

The baseline below uses #136 main. Derive phase times from consecutive timestamped `==` markers in the job log through `Rust core checks passed.`. Cargo's per-binary `test result` times sit inside those phases. Avoid counting overlapping individual tests twice.

| Stage | Wall time |
| --- | ---: |
| Native 32-bit digits | 67m 08s |
| Native 64-bit digits | 44m 45s |
| WebAssembly plain / SIMD, builds and checks | 18m 14s / 18m 11s |
| Optimized Graphing / Equation / BigInt | 11m 46s / 8m 44s / 39s |
| Policy, format, toolchain and Clippy | 59s |

Integration native test binaries accounted for 104m 10s and its WebAssembly parity runs took 18m 17s combined, about 72% of the core step. Native compilation itself took about a minute per digit width. Caching alone has limited upside. The variation between machines has no confirmed cause.

[PR #118](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/actions/runs/49599941153/job/152740146413) introduced G16–G17. Observed Rust duration grew from [about 122 minutes](https://github.com/AhmedAlnasser2000/REZANOVA-CAS-CALCULATOR/actions/runs/49528854864/job/152487509432) to about 166 minutes. On #136 main, `records_alg.rs` took 35m 03s across both widths. On 32-bit digits, `records_part_1` finished 20m 40s after the preceding part. The last library test was `alg_rupture::tests::two_factors_elementary`. That case also appears at line 50 of `records-alg.jsonl`. The logs do not time individual records. The 2026-12-15 G16/G17 decisions in .memory/decisions.md document the earlier measurements and full coverage requirement.

## Implementation sequence — all gates are backend

1. **G1 · Baseline.** Inspect .github/workflows/ci.yml, tools/run-rust-core.mjs, tools/rust-core-scope.mjs and its tests, tools/wasm-builds.mjs and crates/Cargo.toml. Begin with `npm run test:rust-core -- --all --print-scope` to list checks without executing them. Save the inventory and stage timings under .task_tmp/rust-ci-performance1/. The historical runner ran 43 sequential stages plus the separate Rust 1.88 BigInt check. Verify the current list. Record build and test times separately, including failures.
2. **G2 · Optimized build experiment.** Evaluate the existing Cargo `vectors` profile as a candidate for native Integration tests only. Verify debug assertions, overflow checks, test discovery, feature selection and both digit widths. Compare the same revision with and without optimization. Compare identities, ignored sets, pass/fail results, doctests, proof and digest checks, and end-to-end time including compilation. Avoid running the same tests twice in the permanent workflow. Retain the existing profile if equivalence or benefit is unproven.
3. **G3 · Parallel jobs.** Start by considering native 64, native 32, plain Wasm and SIMD Wasm. Balance the remaining stages using G2 data. Keep each build with its consumers on the same runner and preserve separate product and harness targets. Use one authoritative step list. Prove that the jobs together cover the full inventory exactly once per intended configuration. A 67-minute native stage alone would miss the target without additional improvement.
4. **G4 · Cache experiment.** Compare cold and warm runs including restore and save overhead. Separate incompatible toolchains, targets, features, flags, profiles and harness builds. Retain caching only if it provides a measured benefit. Preserve repository workflow security and action pinning requirements.
5. **G5 · CI contract.** Preserve PR and main triggers, all policies, format, Clippy variants, native tests, optimized suites, product and harness checks for both Wasm builds, and BigInt on Rust 1.88. Keep `rust-core` as the final check. Require success from every expected worker, including handling failures, cancellations, skipped workers and missing results. Test these paths and preserve the existing local scope behavior.
6. **G6 · Acceptance.** Run focused runner, scope and workflow checks. Use the authorized PR CI for full verification. Compare named checks and results against the original inventory. Report the slowest worker, elapsed time from first job start to final status, queue delay separately, and the sum of all job durations including setup and aggregation. Compare like-for-like runs and describe variance. Record evidence in the dossier and journal. Follow the repository's commit and push approval rules.

## Exit conditions

No lost checks, altered mathematical results, disabled assertions, reduced configurations or weaker merge requirements. Report residual bottlenecks and any missed target honestly. Leave slow mathematical cases with Integration. No new scope decision is needed to begin the approved investigation when the owner requests it.

## Completion (2026-12-20)

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live

Taken over by Claude on 2026-12-19 at the owner's word; the plan above was followed with the owner's later choices
(spec §2). Built on `claude/rust-ci-performance1`, pull request #140:
- **G2:** Integration's native tests in the `vectors` profile: 20.2 min on CI for both digit sizes, against 104.
- **G3:** four workers from one step list and a final `rust-core` that passes only if all four do.
- **G4:** dropped after measuring that a checkout makes Cargo rebuild every crate.
- **G5:** the contract in the gate tests; 10 of 10 planted faults caught.
- **G6:** two CI runs: 27 min 04 s, then 25 min 49 s after one step moved to even the workers, against 2 h 51 min on
  #136 main; every check once in both. Spec `docs/architecture/engine/rust-ci-performance1-spec.md` §4 G6.
- **Left with Integration:** its optimized 32-bit tests and WebAssembly parity are now the longest steps, for its speed
  pass before wiring.
