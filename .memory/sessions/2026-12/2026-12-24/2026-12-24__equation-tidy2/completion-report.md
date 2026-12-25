# EQUATION-TIDY2 · 2026-12-24

## Attribution
- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

## Built
1. **Shorter answers in one order** (parts 1, 2 and 4; PR 164): values, conditions and lists of cases, each with a proof that both forms say the same.
2. **A proof that nothing is missing** for nested functions, by unfolding the problem (part 3; PR 164).
3. **Large answers** (part 5; the second pull request):
   - An answer stores each polynomial once, in a strict list. Eight solved problems that were thrown away for their size now show their answers, within today's limit.
   - The rows call a long shared polynomial p₁ and lead to it. A very long one is folded behind Show.
   - The page draws a large answer in steps and stays usable.
   - A run does not prove or compute again what it has already proven. Up to 6 times less work, with the same answers.
   - An answer that is still too large says so: "Solved, but too large to show".

## Found and fixed on the way
- `main`'s `ci-linux`: two golden texts in the old order of terms (also reported by the primes session on 2026-12-24).
- `test:affected` did not select the tests that use the built engine when a Rust crate changes.
- The app made its notation setting anew at every render, so every formula on the page was drawn again.
- A step of drawing could grow to twice what it should be (131 ms). Steps are now sized by the speed of the one before.
- The picture test of GUIDE8 (`e2e/guide8.spec.ts`) could fail on a busy computer: it took a drawing for finished when two looks half a second apart agreed. It now waits until the drawing matches.

## Calls of mine the owner may overturn
- A polynomial of more than 300 characters gets a name also when only one row uses it.
- The refreshed list of printed fragments (`print-hygiene-baseline.json`): four entries are gone, because a root no longer carries its polynomial as a formula. No printed answer changed.
- The freeze test counts the processor time of the page's own work, not the time in which it waits. The limit is 100 ms, and 200 ms on CI's slower computers.

## Remaining
- Merged by the owner on 2026-12-24 (PR 169, `cbf191c0`), before its CI had finished; `main`'s own run follows.
- Later gates: three shifts of large numbers that charge no work, cheaper factoring, and the points in `open-questions.md`.
- The 56 parked slow runs keep their old records until their own gate. The website's stored examples show the old texts until they are generated again.
