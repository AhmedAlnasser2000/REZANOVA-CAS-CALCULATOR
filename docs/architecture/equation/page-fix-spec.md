# PAGE-FIX: the Equation page's defects from live testing

Date: 2026-12-05. Status: **approved plan, in progress.** A Wave 0 gate of the [Phase 2 roadmap](equation-phase2-roadmap.md). Its root causes come from the user's live testing of W0B-1 part 1a (`.memory/research/audits/equation-live-testing-2026-12-05.md`). Everything here lies within the MathLive freeze (AGENTS.md):
- no new MathLive features;
- no internals;
- fixes only for what blocks Wave 0 testing.

## 1. Decisions (user, 2026-12-05)

| Topic | Decision |
|---|---|
| Solve for | Removing a chip drops only that letter, never back to Automatic. An empty list is allowed. Deleting a row drops the chosen letters that no longer appear in any row. |
| Rows while the binder reads | No "Reading…" indicator. Rows keep their last notes until the new reading arrives. |
| Complex mode with real parameters and constants | Left as it is: a capability gate, designed when it is reached. |
| The constant-name field | Its keyboard and menu icons are hidden. |

## 2. The changes

1. **Solve for.**
   - With no unknowns, only declared rows count as assumptions. A Math row is never called an assumption for lack of unknowns.
   - An empty list stops Solve with "Choose an unknown to solve for.", with no errors on the rows.
   - Deleting a row drops the chosen letters that no longer appear. The check runs on the first clean reading after the deletion, never while the binding is failing.
2. **No missing-unknown message after a failed binding.** The rows' own errors explain it.
3. **Rows keep their place.**
   - No "Reading…" line.
   - Notes stay until the new reading. After an insertion or a removal they follow their rows by content.
   - An empty declaration row shows no note until Solve is pressed with it still empty.
4. **Messages:**
   - no gate IDs or roadmap wording;
   - the Real-mode restriction names "the imaginary unit";
   - the binder explains `sequence` and `function` rows in plain words.
5. **Small page fixes:**
   - the constant picker renders its symbols as maths;
   - the red border goes on the field the error names;
   - the constant-name field has no icons. They are hidden through MathLive's documented `::part` selectors, as Graphing and Notebook already do.
6. **The freeze's check:** a unit test lists every source file that imports `mathlive`. The list only shrinks.

## 3. Results

Recorded when the gate is done.

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- attribution_basis: live
