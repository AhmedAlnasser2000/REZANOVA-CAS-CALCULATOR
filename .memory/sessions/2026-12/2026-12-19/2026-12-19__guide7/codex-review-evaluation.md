# GUIDE7: evaluation of the outside editorial review

[agent: claude | model: claude-opus-5-5 | agent_family: opus-5.5 | primary_agent: claude | primary_agent_model: claude-opus-5-5 | primary_agent_family: opus-5.5 | recorded_by_agent: claude | recorded_by_agent_model: claude-opus-5-5 | recorded_by_agent_family: opus-5.5 | verified_by_agent: claude | verified_by_agent_model: claude-opus-5-5 | verified_by_agent_family: opus-5.5 | attribution_basis: live]

The owner passed Codex's editorial handoff (GPT 6.3 Astra, written for the owner and Claude, dated 20 December 2026) to Claude Opus 5.5 to evaluate and discuss. The handoff is kept as written in `codex-editorial-review.md`. It reviewed the read pack at `cd7eeb50`; every finding below was checked against the code at that commit.

## Findings, checked

| Handoff § | Finding | Reproduces | Evidence |
|---|---|---|---|
| 3.1 | "branch geometry not determined; 0 branch cuts in view" for ln(z²+1) | Yes | `GraphComplexViewport.tsx` appended the count whatever the analyticity. In `sampling/complex.ts`, `unknown` means an operator's branch geometry was not resolved, so the count covers only resolved operators. Wording fault; the drawing is unchanged. |
| 3.1 | "holomorphic" for z³/(z²+1); "Each input point has a complex output" | Yes | `holomorphic` only means no non-holomorphic operator (Abs, Arg, Conjugate, Re, Im) and resolved branch geometry; it says nothing about poles. The article's first sentence is false at ±i. |
| 3.2 | Link text "Solve for a name and keep parameters" | Yes | The article is titled "Unknowns, parameters and assumptions"; the old title was also in `guide-plan.md`. |
| 3.3 | Rational example: roots i, −i against a² + 1/4 = 0 and x + 2a | Yes | The substitution a = ±i/2 → x ± i is right (checked by hand: Σ a·log(x + 2a) = (log(x − i) − log(x + i))/(2i)). |
| 3.3 | cancelled-pole Conditions collapsed in the capture | Closed by evidence | Opened in Chromium at `cd7eeb50`: Conditions shows Source exclusion x − 1 ≠ 0. |
| 3.4 | Logic and quantifiers shows "Guide / Equation" when reached from another chapter | Not a fault | The breadcrumb names the article's home chapter by design; opened from Logic and sets, Back returns to Logic and sets (checked in Chromium). |

Found while checking, not in the handoff: Integration's Conditions show internal provenance labels ("Source exclusion (division:7)") and Original condition entries repeats `1 ≠ 0` five times. That is the workspace's presentation, not Guide wording.

The pilots' mathematics (the parabola table, completing the square, the interval −2 < a < 2, b > a²/4, the zero of order three and the simple poles of z³/(z²+1), the logarithmic branch points of ln(z²+1), the partial fractions of 1/(x²+1)) was checked and is correct.

## Where Claude agreed and disagreed

- Agreed: GUIDE7 closes on these corrections, the chapter read and CI; it does not grow into a rewrite. The handoff's "what to protect" list matches the project's decisions.
- Qualified: the low score for exploration is fair, but exploration was always GUIDE9's ("Deeper learning"); GUIDE7 is acceptance of the reference.
- Disagreed in part: much of the requested evidence exists already (the jump's endpoints in `guide-reference3`, the region and assumption examples run in the browser). What is missing is close-up captures for the owner's read, not new tests.
- Recommended Pilot A first if pilots were wanted (GUIDE8 starts with the parabola).

## The owner's decisions (dialog answers)

- **GUIDE7 fixes:** "All of them". The three Guide text faults and the status wording, each with a test.
- **Status wording:** "Codex's sentence": "The graph could not determine the branch cuts. A cut may still be present." With some cuts found: "The graph could not determine all the branch cuts; N detected in view. A cut may still be present." Determined: "holomorphic on its domain; N branch cuts in view". Not chosen: the shorter status.
- **Integration's condition labels:** "Record for Integration". Not chosen: fix now in GUIDE7.
- **Editorial pilots:** "Leave it to GUIDE9". Not chosen: one pilot after GUIDE7; all three pilots.

## Done in GUIDE7

- `src/app/graphing/graph-complex-status.ts` (new): the status line, with `graph-complex-status.test.ts`; the route now matches "A cut may still be present."
- Guide text: the complex article's opening and the complex-map example name the poles; the counts section explains the new status; the investigation names "Unknowns, parameters and assumptions" and the example "Keep an entire parabola above zero" with Codex's question; the rational example shows the substitution. Test: `content.test.ts` "keeps the wording the GUIDE7 outside review corrected".
- Five mutations, each caught. Browser: `graphing-sampler-correctness` (branch cuts) and the five affected Guide examples pass.
