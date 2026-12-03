# Completion report: CI-LANES3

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
- Gate label: backend (test setup only; no kernel code)

## Outcome

- **The problem:** after CI-LANES2 (PR #48, `b3e75a0d`), `ci-linux` is green (19 minutes), but both `integration-heavy` shards failed on PR #48 (run 47042333236) and on `main` (run 47042458180). 212 of the lane's 220 files passed; both shards finished inside their 60-minute limits.
  - **Folder:** `algebraic-decision-order29.test.ts` and `algebraic-decision-divisors.test.ts` write observation files into `.task_tmp/2026-10-13__integration-algebraic-decision1/`. That folder is git-ignored, so a fresh checkout lacks it (ENOENT after 16–21 minutes of correct computation). Before CI-LANES2, `ci-linux` was killed before reaching them.
  - **Limits:** on CI's 4-vCPU runners, four workers slow CPU-bound tests about 1.5×. A divisors test took 779 s against its own 500 s limit, and `algebraic-geometric-replay` took 333 s against the lane's 300 s default.
- **The fix** (test setup only):
  - both tests create their output folder (`mkdirSync`, recursive);
  - the two 500 s limits in `algebraic-decision-divisors.test.ts` become 1,800 s, as its third test already has;
  - `vitest.integration-heavy.config.ts`'s default rises from 300 s to 900 s, with a comment naming the stopgap.
- **User decisions:**
  - A separate gate before PORT1's G2, delivered as its own small pull request from `main`.
  - The raised limits are a stopgap; the slow cases must be fixed later. They are listed with their CI times in `.memory/open-questions.md` ("slow referee tests") and tracked by the roadmap's SLOW-CASES row.
- **Records:**
  - The `ci-linux` open question is closed: green since CI-LANES2.
  - Also updated: the roadmap's CI-LANES3 and SLOW-CASES rows, the decision, the journal and current-state.

## Handoff

- **Report this pull request's CI result** (both `integration-heavy` shards and `ci-linux`).
- **After the merge:** rebase PORT1's branch onto `main`, and note in PORT1's dossier that its CI gate was delivered here.
- **SLOW-CASES** needs a plan with the owner.
