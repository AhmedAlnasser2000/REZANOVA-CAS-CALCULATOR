# Completion report — PAGE-FIX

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

Every defect from the user's live testing is fixed (`docs/architecture/equation/page-fix-spec.md`), within the MathLive freeze:
- **Solve for:**
  - an empty list is allowed and asks for an unknown, and no row errors appear;
  - deleting a row drops the chosen letters that no longer appear, never back to Automatic;
  - after a failed binding no unknown is reported missing.
- **Rows keep their place:**
  - no "Reading…" line;
  - notes stay until the new reading and follow their rows;
  - an empty declaration row is named beside Solve, not under the row.

  Measured frame by frame: every existing row moves at most once per edit.
- **Messages:**
  - no gate IDs or roadmap wording;
  - "the imaginary unit", never "i";
  - the binder explains `sequence` and `function` rows in sentences.
- **The page:**
  - the picker renders symbols as maths;
  - the red border goes on the field the error names;
  - the constant-name field has no icons.
- **The freeze's check** keeps the 23 MathLive importers from growing.

## Not done here

- Complex mode with real parameters and constants: left as it is (user decision).
- `sequence a_n` as syntax and `var` with `let` on one name: open questions.
- Three Graphing Playwright tests that fail on `main` too (the Graphing session's).
