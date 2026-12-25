# BIGINT11 part B: the independent review

## Attribution

- primary_agent: claude
- primary_agent_model: claude-opus-5-5
- primary_agent_family: opus-5.5
- contributors: Fable 5.2 (independent review, allowed by the owner)
- recorded_by_agent: claude
- recorded_by_agent_model: claude-opus-5-5
- recorded_by_agent_family: opus-5.5
- verified_by_agent: claude
- verified_by_agent_model: claude-opus-5-5
- verified_by_agent_family: opus-5.5
- attribution_basis: live

Fable 5.2 read `127e1612..effd6e8f`, tested it on a copy with both digit sizes, fuzzed it and planted mistakes. It changed nothing in the repository.

**Its verdict: no wrong result, no wrong `Ordering`, no panic and no difference between the digit sizes.** Evidence: 20 million Knuth divisions per digit size with adversarial digits (4.3 million add-backs, 2.1 million q̂ = B − 1, no failure); the new `LimbDivisor` against the old `walk` on 20 million inputs per digit size, identical; `checked_div_trunc_cmp` in 60,000 rounds of about 23 divisions and a 22 × 22 grid of edges against two oracles, with one hash of all results for both digit sizes; the JavaScript check (323,187 checks); 25 planted mistakes, 23 caught, one equivalent (`s > 1` for the zero digits), one not run.

| Note | What was done |
|---|---|
| A divisor that breaks the precondition (several digits, all zero) now panics with "index out of bounds" instead of "division by zero"; no caller can pass one | Left as it is: the loop is the form the numerics session proved, and only the message for a broken precondition differs |
| A zero dividend with a long divisor, the divisor-1 shortcut and both ends of the remainder in `knuth_left` were caught only by the random tests | Explicit cases in `truncated_quotient_with_its_comparison`: 0 / ±2^700, ±2^700 / ±1, and remainders with bits only at the bottom or only at the top. The four planted mistakes are now caught by this test with both digit sizes |
| The unit test of `knuth_digits` said its crafted cases take the rare paths without counting them | It counts them now, as its two neighbours do |

It also filled the disk for about three minutes (12:26–12:29 UTC) by copying a build folder; none of this session's runs in that window failed.
