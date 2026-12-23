# EQUATION-CHECK1 · verification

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

| Check | Result |
| --- | --- |
| Engine unit tests, optimised | 468 passed, 0 failed (the parked slow ones left out) |
| Recorded answers (`--test vectors`, 7 tests) | passed after the approved change |
| Wrong answers against the real checker (`--test planted`) | 370 problems, 4,644 changed answers: 4,458 refused, 158 equal to the right answer, 20 stopped, 8 "Tested"; no wrong one proven. 365 of 370 right answers proven |
| Letter names | 314 renamed problems: 312 as before, 2 refused by the solver and pinned |
| Benchmark, native and in both WebAssembly builds | as pinned (292 cases run in WebAssembly) |
| The 14 new problems | equal to answers derived by hand at every small value of the letters |
| Page and Guide tests | 189 unit and 43 page tests in the touched folders; type check, lint |
| Browser, Chromium | 10 Equation tests, the four statuses at 1280 and 390 pixels, the diode, 76 Guide and status tests |
| Mutations | page: 5 of 5 caught. Engine, Part 7: 5 of 7 caught at first; the other two (only the first member of a repeat put back; a root set that meets an excluded value over ℂ) now have tests, and both are caught |
| Affected tests (`vitest --changed` from the merge base) | 468 unit and 259 page tests passed, 4 skipped |
| Static gates | dead code, compartments, colour literals, result intent, OOE boundaries, source mirrors, CI alignment, security policy, pillars, file sizes, licence headers, Rust policy: passed |

**Not real in the browser test:** "Verification failed" and "Not checked" are drawn from a changed delivery, because no recorded problem ends in either.

Not verified here: CI on GitHub (runs on the pull request), WebKit, the desktop app, a physical phone.
