# W3a: completion report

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

Tasks 1 to 3 were built while claude-opus-5-5 served, task 4 mostly and task 5 wholly while claude-opus-5-6 did; the times are in `task1.md` and the journals.

**Status, 2026-12-26: finished, with `main` brought in; the pull request waits for the owner's merge** (decision 38).

## What is built

1. Systems with letters: x + y = s, xy = p; a circle and a line; Vieta's system in three unknowns.
2. Conditions as signs: x³ + ax + b = 0 in four cases with 4a³ + 27b², and the same answer whatever the letters are called.
3. Constants beside letters: A = πr², πx² + ex + a = 0, sin(πx) = a, the pendulum solved for L.
4. The checker proves these answers, or says that they are tested or not checked. It looks further for letter values before it calls a case not checked (decision 37).
5. The Guide's sections on all three, with three worked examples; 26 benchmark problems with answers worked out by hand.

## Checks on the branch (2026-12-26)

| Check | Result |
|---|---|
| Recorded answers, 5,695, on 64-bit and 32-bit digits, plain and SIMD WebAssembly | all as recorded; the same work total on all four (94,561,145,594) |
| The app's engine loader, in Node (both builds) and in Chromium | all 5,695 answers as recorded; 3,503 previews (3,472 before: the 31 entries that were refused and are now answered) |
| Benchmark | W3: 43 pass (23 before), 9 in a longer form, 1 gap (4 before); grades equal in both WebAssembly builds |
| Planted mistakes, letter names, tidy and unfold tests | pass; no wrong answer is proven |
| Library tests | pass, optimised and as CI runs them |
| Fuzz inputs | the saved ones replayed; all recorded requests under the address sanitizer; 350,046 random inputs in seven minutes: no crash |
| Unit tests of the result format, the Equation page and the Guide | 213 pass |
| Browser tests | the Guide's 80 and the Equation page's 19 pass, with the freeze test that is red on `main` |
| By hand on the page | the design's eight problems, three with constants and L879: ten "Verified exactly"; Vieta's system and L879 "Tested, not proven" |

## Again on the joined code, with `main` at `8563254c1`

- Only four record files conflicted; both sides' entries are kept. `main` brought 14 pull requests, among them bigint's new division.
- All 5,695 recorded answers and the same work total on the four builds; the loader, the benchmark, the planted mistakes, letter names, tidy and unfold tests: as above.
- All 1,696 unit tests of the app, and the 99 browser tests of the Guide and the Equation page, pass.
- The fuzz run and the check by hand on the page were made before `main` came in.

## Found by these checks, and fixed

- **A crash without an unknown.** The new constants route read the first unknown of a problem that has none. The page never sends such a problem (Solve is off), but the engine must refuse it, as before. Fixed, with a test.
- **Five stray spaces** in front of each answer recorded on 2026-12-25, from the recording script. The answers were right.

## What stays open

- Vieta's system is tested, not proven: the proof in six variables passes its limit (since task 3).
- One problem's proof depends on what its unknowns are called: W3b (decision 33).
- Boundaries where two solutions meet, and ten notes on how answers are written: W5 (decisions 34 and 36).
- L879 takes about 17 seconds and its conditions are long.
