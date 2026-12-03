# Completion report — W0A-4 INPUT1 part 4c-2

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

## Outcome

- **Decisions (user, 2026-12-03):**
  - seam 1 goes through the TypeScript engine's expression store;
  - it is enforced by a tool and a pinned report, with no CI job;
  - a difference is explained by a rule only when the rule's switch or fix closes it.
- **The tool** (`tools/input-parity/`, tool code only):
  - `contract.ts`, the strict decoder of contract version 1;
  - `to-mathjson.ts`, the bound tree as the engine's MathJSON;
  - `compare.ts`, both readings in one store, the classes, the explanations, the report and a decoder self-check;
  - npm scripts `report:input-seam1` (check) and `update:input-seam1` (write).
- **Result on 1,540 rows:**
  - 1,397 same, and 110 unread on both sides;
  - 9 explained by a rule (5 plain logs, 2 dy/dx, 2 `\quad+\quad`);
  - 11 read by the new reader only, and 13 by today's only, each named;
  - 0 unexplained.
- **The report** is `docs/architecture/input/seam1-report.md`, with `tools/input-parity/report.json`.
- **A binder bug found and fixed:** `\sin(x)^2` bound as sin(x²); a power on a function's argument brackets is now on the function's value. There are tests in `binding_rules.rs` and `binding.rs`, and the corpus contract digest is re-pinned.
- **Taken while building, for the user to confirm** (spec §15):
  - both sides are read again after a fix;
  - one-sided rows are named by the rule behind the reading, from a pinned table;
  - Re, Im and conj are named by the registry rule;
  - `<=` and `\ln_{3}` stay errors;
  - the comparison reads one row at a time;
  - the scripts build the module first.
- **Records:**
  - the INPUT1 spec (header, §1, §2, the §9 owner list, §10, new §15);
  - the roadmap;
  - `AGENTS.md` (seam 1 runs on every pull request that changes `rezanova-input` until W0B-1);
  - memory;
  - the 4c-1 commit log gains its records, `AGENTS.md` and merge commits.
