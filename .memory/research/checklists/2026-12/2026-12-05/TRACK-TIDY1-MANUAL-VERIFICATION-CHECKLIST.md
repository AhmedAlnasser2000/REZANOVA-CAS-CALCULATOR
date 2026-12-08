# TIDY1 Manual Verification Checklist (with CANONICAL-RESULT-RETIREMENT1)

Date: 2026-12-05. Written before the next track starts, as `.memory/PROTOCOL.md` requires. TIDY1 merged as #78 (`ef10a4c0`).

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

## What Is Achieved Now

- **Tidier Equation answers,** with no change to any value, case or outcome:
  - signs and double negatives;
  - factors whose sign the assumptions fix dropped from case conditions;
  - a linear condition read for one name;
  - "Otherwise" for two complementary cases.
- **One result format:** every result is schema 7 with typed answer kinds.
- **History:**
  - History reads schema 7 only, in the web app and the desktop store;
  - older rows are removed on first load, with a notice;
  - rows newer than 7 are kept unread;
  - an Equation answer in History shows "This result can't be shown in History yet." until W0B-2.

## Manual App Steps

1. **The diode** (Equation page, Example ▾ → the diode with its constants):
   - Solve in Real mode.
   - Expected:
     - "Assuming q > 0 and k > 0 and Iₛ > 0 and T > 0";
     - "If I > −Iₛ: V = kT·ln((I + Iₛ)/Iₛ)/q", then "Otherwise: No solution";
     - no "−(−" anywhere.
2. **A parameter with a where clause:**
   - Rows: `param a, b` with `where a + b > 0`, and `(a + b)x = 1`. Solve.
   - Expected: "Assuming a + b > 0" (not "−a − b < 0") and x = 1/(a + b).
3. **A parametric quadratic:**
   - Rows: `param a`, `ax^2 + 2x + 1 = 0`. Solve in Real, then in Complex.
   - Expected:
     - Real: three cases (a = 0; a ≠ 0 and a ≤ 1; a > 1 with No solution);
     - Complex: two cases (a = 0; a ≠ 0).
     - The common factor 2 is still shown; SIMPLIFY-DESIGN1 takes it.
4. **History:**
   - Solve an equation and open History.
   - Expected: the row is there with its replay, and the answer area reads "This result can't be shown in History yet."
5. **Old History rows** (only with a profile that has History from before December 2026):
   - Open the app.
   - Expected: a notice that old-format results were removed; the remaining rows open normally.

## Expected Results

- Every answer reads as listed above, and Copy text gives the same text.
- No console errors.
- No answer is lost compared with before: the corpus report (`docs/architecture/equation/tidy1-corpus-diff.md`) showed no outcome change across 3,080 runs.
- **Known, not TIDY1's:** the page defects found in the live testing (`.memory/research/audits/equation-live-testing-2026-12-05.md`), for example the jumping rows and the empty "Solve for" list. They are the PAGE-FIX gate's.
