# Independent review of the branch

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-6
- primary_agent_family: opus-5.6
- contributors: none
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-6
- recorded_by_agent_family: opus-5.6
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-6
- verified_by_agent_family: opus-5.6
- attribution_basis: live

A reader without this session's reasoning reviewed the whole branch on 2026-12-24 (code as of `ccd796c7`). **No wrong answer, lost carry, moved budget stop or reachable misuse was found.** Seven small findings, all fixed the same day:

| # | Finding | What was done |
|---|---|---|
| 1 | The tight-limit test did not notice when `inverse` negates in another order | A negative, long numerator over a short denominator added; the swap now fails the test |
| 2 | No test covered the size checks made while building | Five examples that must not compile, and the same calls with sizes that fit. Four weakened checks are each caught |
| 3 | The specification claimed more tests than there were | Every named size, 1 to 25 words, natively and against JavaScript; `add_shl`, `sub_shl`, `resize`, `from_u64` and `to_u64` against JavaScript too |
| 4 | The reason for the Karatsuba limit pointed to the wrong files | The numbers are in the specification, §3 |
| 5 | "Toom-3 pays from about 243 digits" did not match the recorded data | Now: between 124 and 243, close to the noise |
| 6 | The note on too long left shifts was only partly true | It names the abort too |
| 7 | An old sentence in `rational.rs`; `verification-summary.md` missing | Corrected; written at the end of the gate |

**What the reviewer tried,** beyond reading: all 64 pairs of operand sizes with tight and loose accumulators at the edge shifts; old against new code on random numbers of up to 9,000 bytes on both digit sizes; 18,576 cases of the fraction code at every work and memory limit; length checks added to all four loops in place; 17 deliberate mistakes, of which 15 were caught before the fixes.

**Not checked by the reviewer:** speed, and the full suites of Integration, Equation and Graphing.
