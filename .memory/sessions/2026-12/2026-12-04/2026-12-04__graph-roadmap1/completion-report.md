# Completion report — GRAPH-ROADMAP1

## Attribution

- primary_agent: claude
- primary_agent_model: claude-fable-5-2
- primary_agent_family: fable-5.2
- recorded_by_agent: claude
- recorded_by_agent_model: claude-fable-5-2
- recorded_by_agent_family: fable-5.2
- verified_by_agent: claude
- verified_by_agent_model: claude-fable-5-2
- verified_by_agent_family: fable-5.2
- attribution_basis: live

## Outcome

Records only (`backend`); no code. Route DIRECT, no subagents. The user decided every choice in planning rounds on 2026-12-04; this gate writes them down.

- **New:** `docs/architecture/graphing/graphing-roadmap.md` (three tracks, the order, what other sessions provide, what is not built and why, leads, open items).
- **New:** `docs/architecture/graphing/graphing-outcome-ladder.md` (seven states, the finishing rule, what may show before proof, coordinates, required evidence, the mapping from today's eight levels).
- **New:** `docs/architecture/graphing/graphing-exact-tier-research.md` (what 23 papers agree on, the verdict per paper, the outside review checked against its own sources, corrections, sources).
- **Corrected:** `docs/architecture/graphing/graph-kernel-roadmap.md` (status note, §1.6, §3.4, §3.6, §3.7, §3.8, the §5 table, §7, §8) and `docs/architecture/graphing/graphing-research-handoff.md` (rule 3 and two decisions marked superseded or amended).
- **Policy:** `AGENTS.md` gains one Graphing-only bullet after the timing rule. The existing sentence is unchanged, and the note names memory as a remaining limit (the Equation session's two conditions, passed on by the user).

## Decisions recorded

See `.memory/decisions.md`, entry "GRAPH-ROADMAP1" of 2026-12-04.

## Handoffs (cross-agent)

- **To Gemini, 2026-12-04:** "Graphing handoff 2", the findings of the 23 papers, the proposal and 15 questions. **From Gemini, same day:** a review proposing five changes. Its 14 sources were then read in full; the check of each claim is in the research record §5. Adopted: the earlier app switch, the corrections to our three inferences, the pole-free condition, per-cell tape shortening, coordinates independent of pixels. Not adopted where its own sources disagreed (research record §5.3).
- **To the Equation session, 2026-12-04:** a question on five gaps in `rezanova-bigint`'s public surface. **From the Equation session, same day:** three items accepted (a rounded shift, a rounded scaled conversion to a double, an extended gcd with a stopping bound), storage reuse left to a measurement, a truncated product and `isqrt_rem` declined, and rules for changing the shared crate. **User decision:** the Equation session builds, in two gates; the Graphing session reviews the interface. A note with that decision and four interface details went back through the user. The Equation session recorded the decision, the gate's name (W0A-9 BIGINT4) and the settled details in `.memory/decisions.md` before this gate was committed; this gate's records refer to that entry.
- **To the Equation session, 2026-12-04, the interface review of W0A-9 BIGINT4:** the interface is accepted as specified; three requests for documentation and tests (the cofactors when an input is zero; the uniqueness condition 2·N·D < m; a test on the cofactors' size) and one question about whether the half-GCD tier runs when the bound is near √m. Full text: `bigint4-interface-review.md` in this dossier.
- The other handoff texts are working files outside the repository.

## What the Graphing session owes next

1. Done on 2026-12-04: the interface review of the Equation session's gate 1 specification (`bigint4-interface-review.md`).
2. A reading of Monagan's 2004 paper, to say whether X1 needs a second stopping rule; if so it is its own function, not a change to `ext_gcd_until`.
3. The measurement for gate 2 (any-precision interval multiply and add on the public `BigInt` against a fixed-array stand-in), before X3a; the user sets the bar.
4. Planning of K1, X1 and E0 (roadmap step 1). Each kernel and exact part is route CRITICAL and needs the user's explicit go (kernel roadmap §1.8).

## Durable memory updated

`.memory/decisions.md`, `.memory/journal/2026-12/2026-12-04.md`, `.memory/current-state.md` (the Graphing direction line, replaced in place), `.memory/open-questions.md`, this dossier.

## Resync with `main` before the commit

At the user's request the branch, which had no commits, was moved from `316bb728` to `main` `1e9cc3c3` (PORT2 #69, OLD-CODE-REMOVAL #70, TOOLCHAIN1 #68: 900 files) with the uncommitted work reapplied. Nothing under `src/lib/graphing`, `crates/rezanova-bigint` or `docs/architecture/graphing` had changed on `main`. Two append-only records conflicted (`decisions.md`, the journal) and were resolved by keeping both sides, `main`'s first. The records were then aligned with what `main` already says about the big-integer gate.

## Not done here

- No manual verification checklist: nothing a user can see or run changed.
- No Playwright evidence: no visible output changed.
