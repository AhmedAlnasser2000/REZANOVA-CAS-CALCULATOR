# BIGINT11: Fable 5.2's review of draft 1, and what became of it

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

The owner allowed Fable 5.2 as a reviewer (2026-12-25). It read the plan, the requests, the sources, `AGENTS.md` and today's code, and changed nothing.

| # | Its point | In draft 2 |
|---|---|---|
| 1 | The 4× target was not derived from anything; "digits" was ambiguous | Taken: lengths in bits, the primes session's ladder as the yardstick, and a second condition against the product inside `mod_pow`. 4× stays, because primes estimates 4.9 and 5.3× |
| 2 | No condition for short chains, small sizes, a single `mod_mul`, or preparing a context | Taken (§6) |
| 3 | Part B had no tests, and its speed condition could fail good work. A "left over" flag that looks only at the high part would be wrong | Taken (§5, §4); the numerics session was asked |
| 4 | The new division function was not specified | Taken as a proposal; numerics was asked |
| 5 | A silent wrong number on a mix-up breaks the rule of identical results | Taken; the owner decided: always refused |
| 6 | `x = x + b` could not be written; the working memory had no name; a negative exponent was not covered | Taken (§3) |
| 7 | Reviewers, comparison with the old version and sweeps against `AGENTS.md` | Taken (§5, §6) |
| 8 | The measurements needed code before approval | Gone: the owner chose the simple version |
| 9 | The 5× of the source is one length, in Node, from C | Taken: nothing in this gate rests on it |
| 10 | More cases for the tests | Taken, apart from those about 29- and 30-bit digits |
| 11 | The two sentences of documentation, and halving | Taken |
| 12 | The recursive division, separated reduction and a square of its own could be left out | Taken: left out |
| 13 | Owner decisions that were not marked | Taken (§2) |
